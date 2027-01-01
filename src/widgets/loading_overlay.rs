//! Modal loading overlay for long-running local jobs with stage, progress, and elapsed time.

use std::time::Duration;

use egui::{
    Align2, Area, Color32, Context, CornerRadius, Frame, Id, Layout, Margin, Order, Sense, Stroke,
    Vec2,
};

use crate::motion::pulse_dot;
use crate::theme::tokens;
use crate::typography::Text;
use crate::widgets::progress::ProgressBar;

/// Blocking loading dialog that communicates what is running and how far along it is.
pub struct LoadingOverlay<'a> {
    title: &'a str,
    stage: &'a str,
    detail: Option<&'a str>,
    fraction: Option<f32>,
    elapsed_ms: Option<u64>,
}

impl<'a> LoadingOverlay<'a> {
    /// Creates an overlay with a title and current stage line.
    pub fn new(title: &'a str, stage: &'a str) -> Self {
        Self {
            title,
            stage,
            detail: None,
            fraction: None,
            elapsed_ms: None,
        }
    }

    /// Adds a secondary detail line such as a file name.
    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    /// Sets determinate progress (`None` shows an animated indeterminate sweep).
    pub fn fraction(mut self, fraction: Option<f32>) -> Self {
        self.fraction = fraction;
        self
    }

    /// Shows elapsed time in the footer.
    pub fn elapsed_ms(mut self, elapsed_ms: u64) -> Self {
        self.elapsed_ms = Some(elapsed_ms);
        self
    }

    /// Renders the modal overlay, dimming and blocking the app behind it.
    pub fn show(self, ctx: &Context) {
        let t = tokens(ctx);
        let screen_rect = ctx.content_rect();

        Area::new(Id::unique("egui_next_loading_backdrop"))
            .order(Order::Foreground)
            .fixed_pos(screen_rect.min)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(screen_rect.size(), Sense::click());
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(0),
                    Color32::from_rgba_unmultiplied(0, 0, 0, 150),
                );
            });

        Area::new(Id::unique("egui_next_loading_overlay"))
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .order(Order::Tooltip)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(t.bg_surface)
                    .stroke(Stroke::new(1.0, t.border_strong))
                    .corner_radius(CornerRadius::same(t.radius_lg))
                    .inner_margin(Margin::same(t.space_lg as i8))
                    .show(ui, |ui| {
                        ui.set_width(460.0);

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = t.space_sm;
                            pulse_dot(ui, t.accent, true, 4.0);
                            ui.label(Text::h2(self.title));
                        });

                        if let Some(detail) = self.detail {
                            ui.add_space(t.space_xs);
                            ui.add(egui::Label::new(Text::muted(detail)).truncate())
                                .on_hover_text(detail);
                        }

                        ui.add_space(t.space_md);
                        ui.label(Text::body(self.stage).color(t.text_secondary));
                        ui.add_space(t.space_sm);
                        ProgressBar::new(self.fraction).height(8.0).show(ui);
                        ui.add_space(t.space_sm);

                        ui.horizontal(|ui| {
                            ui.label(Text::caption("Runs locally on this device"));
                            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                if let Some(elapsed_ms) = self.elapsed_ms {
                                    ui.label(Text::mono(format_elapsed(elapsed_ms)));
                                }
                            });
                        });
                    });
            });

        if self.elapsed_ms.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

fn format_elapsed(ms: u64) -> String {
    let total_secs = ms / 1000;
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::apply_theme;
    use crate::tokens::Tokens;
    use egui::{Context, RawInput, Rect};

    #[test]
    fn formats_elapsed_time() {
        assert_eq!(format_elapsed(0), "00:00");
        assert_eq!(format_elapsed(65_000), "01:05");
        assert_eq!(format_elapsed(3_661_000), "01:01:01");
    }

    #[test]
    fn renders_in_headless_context() {
        let ctx = Context::default();
        apply_theme(&ctx, &Tokens::dark());
        for _ in 0..2 {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(1024.0, 768.0),
                )),
                ..Default::default()
            };
            let output = ctx.run_ui(input, |root_ui| {
                let frame_ctx = root_ui.ctx().clone();
                egui::CentralPanel::default().show(root_ui, |ui| {
                    ui.label("loading overlay test");
                });
                LoadingOverlay::new("Importing audio", "Transcribing (120s)")
                    .detail("meeting-recording.mp4")
                    .fraction(None)
                    .elapsed_ms(42_000)
                    .show(&frame_ctx);
            });
            output.drop_without_applying_deltas();
        }
    }
}
