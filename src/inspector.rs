//! Live Theme Inspector: a debug-only window for tuning tokens at runtime.

use egui::Context;

#[cfg(debug_assertions)]
use crate::theme::apply_tokens;
use crate::tokens::Tokens;

/// A debug-only window for tweaking theme tokens in real time.
///
/// In release builds [`ThemeInspector::show`] is compiled to a no-op.
#[derive(Default)]
pub struct ThemeInspector {
    /// Whether the inspector window is open.
    pub open: bool,
    /// Working copy of the tokens being edited.
    pub tokens: Tokens,
}

impl ThemeInspector {
    /// Creates a closed inspector initialized with the default tokens.
    pub fn new() -> Self {
        Self::default()
    }

    /// Toggles the inspector window.
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// Shows the inspector window (debug builds only).
    #[cfg(debug_assertions)]
    pub fn show(&mut self, ctx: &Context) {
        if !self.open {
            return;
        }

        let mut changed = false;
        let open = &mut self.open;
        let tokens = &mut self.tokens;

        egui::Window::new("Live Theme Inspector (Dev)")
            .open(open)
            .resizable(false)
            .default_width(280.0)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("Tweak color and spacing tokens in real time.")
                        .size(12.0)
                        .color(tokens.text_muted),
                );
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label("Base BG");
                    changed |= ui.color_edit_button_srgba(&mut tokens.bg_base).changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Surface BG");
                    changed |= ui.color_edit_button_srgba(&mut tokens.bg_surface).changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Elevated BG");
                    changed |= ui
                        .color_edit_button_srgba(&mut tokens.bg_elevated)
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Border");
                    changed |= ui.color_edit_button_srgba(&mut tokens.border).changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Text Primary");
                    changed |= ui
                        .color_edit_button_srgba(&mut tokens.text_primary)
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Text Muted");
                    changed |= ui.color_edit_button_srgba(&mut tokens.text_muted).changed();
                });

                ui.separator();

                changed |= ui
                    .add(egui::Slider::new(&mut tokens.space_xs, 0.0..=16.0).text("Space XS"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut tokens.space_sm, 0.0..=24.0).text("Space SM"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut tokens.space_md, 4.0..=40.0).text("Space MD"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut tokens.space_lg, 4.0..=48.0).text("Space LG"))
                    .changed();

                ui.separator();

                changed |= ui
                    .add(egui::Slider::new(&mut tokens.radius_sm, 0..=24).text("Radius SM"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut tokens.radius_md, 0..=24).text("Radius MD"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut tokens.radius_lg, 0..=32).text("Radius LG"))
                    .changed();

                ui.separator();

                changed |= ui
                    .add(egui::Slider::new(&mut tokens.anim_fast, 0.02..=0.5).text("Fast Anim (s)"))
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut tokens.anim_medium, 0.05..=1.0)
                            .text("Medium Anim (s)"),
                    )
                    .changed();

                ui.add_space(8.0);
                if ui.button("Reset Default").clicked() {
                    *tokens = Tokens::default();
                    changed = true;
                }
            });

        if changed {
            apply_tokens(ctx, tokens);
        }
    }

    /// No-op in release builds.
    #[cfg(not(debug_assertions))]
    pub fn show(&mut self, _ctx: &Context) {}
}
