//! Floating HUD window preset and glass surface container.

use egui::{
    Color32, Context, CornerRadius, Frame, Margin, Response, Sense, Stroke, Ui, ViewportBuilder,
    ViewportCommand,
};

/// Viewport presets and HUD surface helpers.
pub struct WindowPreset;

impl WindowPreset {
    /// Preset viewport builder for a frameless, transparent, always-on-top floating HUD.
    pub fn floating_hud(title: &str, width: f32, height: f32) -> ViewportBuilder {
        ViewportBuilder::default()
            .with_title(title)
            .with_inner_size([width, height])
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_resizable(false)
            .with_taskbar(false)
    }

    /// Renders a dark glass HUD surface. Dragging the surface starts a window drag.
    pub fn show_hud_surface(ui: &mut Ui, ctx: &Context, content: impl FnOnce(&mut Ui)) -> Response {
        let frame = Frame::new()
            .fill(Color32::from_rgba_unmultiplied(15, 15, 18, 228))
            .stroke(Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            ))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::symmetric(14, 10));

        let inner = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui);
        });

        let resp = inner.response.interact(Sense::drag());
        if resp.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        resp
    }
}
