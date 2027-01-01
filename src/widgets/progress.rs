//! Progress bar with determinate fill and indeterminate sweep states.

use std::time::Duration;

use egui::{CornerRadius, Response, Sense, Ui, Vec2};

use crate::theme::tokens;

/// Linear progress bar bound to the active accent/track tokens.
pub struct ProgressBar {
    fraction: Option<f32>,
    height: f32,
}

impl ProgressBar {
    /// Creates a progress bar. `None` renders an animated indeterminate sweep.
    pub fn new(fraction: Option<f32>) -> Self {
        Self {
            fraction,
            height: 8.0,
        }
    }

    /// Sets the bar height in points (default 8).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Renders the bar at full available width.
    pub fn show(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let width = ui.available_width().max(1.0);
        let height = self.height.max(2.0);
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        let radius = CornerRadius::same((height / 2.0).round().max(1.0) as u8);
        ui.painter().rect_filled(rect, radius, t.bg_elevated);

        let (fill_fraction, x_fraction) = match self.fraction {
            Some(fraction) => (fraction.clamp(0.0, 1.0), 0.0),
            None => {
                let time = ui.ctx().input(|i| i.time) as f32;
                let sweep = (time * 0.55).fract();
                let band = 0.32_f32;
                let start = (sweep * (1.0 + band) - band).clamp(0.0, 1.0);
                let end = (start + band).min(1.0);
                (end - start, start)
            }
        };

        if fill_fraction > 0.0 {
            let filled = egui::Rect::from_min_size(
                egui::pos2(rect.left() + rect.width() * x_fraction, rect.top()),
                Vec2::new(rect.width() * fill_fraction, rect.height()),
            );
            ui.painter().rect_filled(filled, radius, t.accent);
        }
        if self.fraction.is_none() {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::apply_theme;
    use crate::tokens::Tokens;
    use egui::{Context, RawInput, Rect};

    #[test]
    fn renders_determinate_and_indeterminate_in_headless_context() {
        let ctx = Context::default();
        apply_theme(&ctx, &Tokens::dark());
        for _ in 0..2 {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(640.0, 480.0),
                )),
                ..Default::default()
            };
            let output = ctx.run_ui(input, |root_ui| {
                egui::CentralPanel::default().show(root_ui, |ui| {
                    ProgressBar::new(Some(0.4)).height(10.0).show(ui);
                    ProgressBar::new(None).show(ui);
                });
            });
            output.drop_without_applying_deltas();
        }
    }
}
