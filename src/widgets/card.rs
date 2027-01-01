//! Interactive card whose hover/pressed state is propagated to its contents.

use egui::{CornerRadius, Frame, Id, Margin, Response, Sense, Stroke, Ui};

use crate::motion::{animate_bool, lerp_color};
use crate::theme::tokens;

/// Interaction state passed to the card content closure.
#[derive(Clone, Copy, Debug, Default)]
pub struct CardState {
    /// Whether the pointer is currently over the card.
    pub hovered: bool,
    /// Whether a pointer button is held down on the card.
    pub pressed: bool,
    /// Whether the card is the active/selected item.
    pub selected: bool,
    /// Smoothly interpolated hover value (`0.0` idle → `1.0` hovered).
    pub hover_t: f32,
}

/// Fluent interactive card builder.
pub struct InteractiveCard {
    id: Id,
    padding: Option<f32>,
    radius: Option<u8>,
    selected: bool,
}

impl InteractiveCard {
    /// Creates a new interactive card with a stable ID source.
    pub fn new(id_source: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(id_source),
            padding: None,
            radius: None,
            selected: false,
        }
    }

    /// Overrides the inner padding (defaults to `tokens.space_md`).
    pub fn padding(mut self, px: f32) -> Self {
        self.padding = Some(px);
        self
    }

    /// Overrides the corner radius (defaults to `tokens.radius_lg`).
    pub fn radius(mut self, px: u8) -> Self {
        self.radius = Some(px);
        self
    }

    /// Marks the card as the active/selected item.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Renders the card, passing [`CardState`] to `content`, and returns the card response.
    pub fn show(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, CardState)) -> Response {
        let t = tokens(ui.ctx());

        let hovered_key = self.id.with("hovered");
        let pressed_key = self.id.with("pressed");
        let prev_hovered = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(hovered_key))
            .unwrap_or(false);
        let prev_pressed = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(pressed_key))
            .unwrap_or(false);

        let hover_t = animate_bool(
            ui.ctx(),
            self.id.with("hover_anim"),
            prev_hovered,
            t.anim_fast,
        );

        let base_bg = if self.selected {
            t.bg_elevated
        } else {
            t.bg_surface
        };
        let base_border = if self.selected {
            t.border_strong
        } else {
            t.border
        };
        let bg = lerp_color(base_bg, t.bg_hover, hover_t);
        let border = lerp_color(base_border, t.border_hover, hover_t);
        let padding = self.padding.unwrap_or(t.space_md) as i8;
        let radius = self.radius.unwrap_or(t.radius_lg);

        let inner = Frame::new()
            .fill(bg)
            .stroke(Stroke::new(1.0, border))
            .corner_radius(CornerRadius::same(radius))
            .inner_margin(Margin::same(padding))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.push_id(self.id, |ui| {
                    content(
                        ui,
                        CardState {
                            hovered: prev_hovered,
                            pressed: prev_pressed,
                            selected: self.selected,
                            hover_t,
                        },
                    );
                });
            });

        let resp = inner.response.interact(Sense::click());
        let hovered = resp.hovered();
        let pressed = resp.is_pointer_button_down_on();
        ui.ctx().data_mut(|d| d.insert_temp(hovered_key, hovered));
        ui.ctx().data_mut(|d| d.insert_temp(pressed_key, pressed));

        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        resp
    }
}
