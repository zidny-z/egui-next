//! `egui-next` — a modern, lightweight, border-driven UI framework layer built on
//! top of `egui` / `eframe`.
//!
//! Dual-licensed under `MIT OR Apache-2.0`.

#![forbid(unsafe_code)]

pub use eframe;
pub use egui;

pub mod icons;
pub mod inspector;
pub mod layout;
pub mod motion;
pub mod theme;
pub mod tokens;
pub mod typography;

#[cfg(feature = "vibrancy")]
pub mod vibrancy;

pub mod widgets {
    pub mod badge;
    pub mod button;
    pub mod card;
    pub mod command_palette;
    pub mod hud;
    pub mod input;
    pub mod loading_overlay;
    pub mod progress;
    pub mod searchable_picker;
    pub mod toast;
}

/// Convenient re-exports for application code: `use egui_next::prelude::*;`
pub mod prelude {
    pub use crate::icons;
    pub use crate::inspector::ThemeInspector;
    pub use crate::layout::{between, card, divider, grid_cards, row, spacer, stack, virtual_list};
    pub use crate::motion::{ease_out_cubic, lerp_color, presence, pulse_dot, skeleton_block};
    pub use crate::theme::{apply_theme, apply_tokens, tokens};
    pub use crate::tokens::{Density, Tokens};
    pub use crate::typography::{icon, Text};
    #[cfg(feature = "vibrancy")]
    pub use crate::vibrancy::VibrancyEffect;
    pub use crate::widgets::badge::{Badge, BadgeTone};
    pub use crate::widgets::button::{Button, ButtonSize, ButtonVariant};
    pub use crate::widgets::card::{CardState, InteractiveCard};
    pub use crate::widgets::command_palette::{CommandItem, CommandPalette};
    pub use crate::widgets::hud::WindowPreset;
    pub use crate::widgets::input::Input;
    pub use crate::widgets::loading_overlay::LoadingOverlay;
    pub use crate::widgets::progress::ProgressBar;
    pub use crate::widgets::searchable_picker::{
        PickerChoice, PickerGroup, PickerItem, PickerOptions, SearchablePicker,
    };
    pub use crate::widgets::toast::{ToastKind, ToastManager};
    pub use eframe;
    pub use egui;
}

#[cfg(test)]
mod tests {
    use super::prelude::*;
    use egui::{Context, RawInput, Rect};

    #[test]
    fn widgets_render_in_headless_context() {
        let ctx = Context::default();
        apply_theme(&ctx, &Tokens::dark());

        let mut query = String::new();
        let mut toasts = ToastManager::new();
        let mut palette = CommandPalette::new();
        let mut picker = SearchablePicker::new();
        picker.open();
        let picker_groups = [PickerGroup {
            id: "group",
            label: "Group",
            meta: Some("meta".to_string()),
            items: vec![PickerItem {
                id: "item",
                label: "Item",
                detail: Some("detail"),
            }],
        }];
        let mut card_clicked = false;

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
                    card(ui, |ui| {
                        between(
                            ui,
                            |ui| {
                                ui.label(Text::h1("Title"));
                            },
                            |ui| {
                                Button::primary("Start").icon(icons::MIC).show(ui);
                                Badge::success("Ready").dot().show(ui);
                            },
                        );
                        let _ = Input::search(&mut query, "Search...").show(ui);
                        let resp = InteractiveCard::new("smoke-card").show(ui, |ui, state| {
                            ui.label(Text::body(format!("hover={:.2}", state.hover_t)));
                        });
                        card_clicked = resp.clicked();
                    });
                    row(ui, 8.0, |ui| {
                        ui.label(Text::mono("mono"));
                    });
                    stack(ui, 4.0, |ui| {
                        ui.label(Text::muted("muted"));
                    });
                    divider(ui);
                    pulse_dot(ui, Tokens::default().success, true, 4.0);
                    skeleton_block(ui, 120.0, 12.0);
                    grid_cards(ui, 2, 8.0, 3, |ui, i| {
                        ui.label(format!("cell {i}"));
                    });
                    virtual_list(ui, 20.0, 50, |ui, i| {
                        ui.label(format!("row {i}"));
                    });
                });

                let commands = [CommandItem {
                    id: "alpha",
                    label: "Alpha",
                    shortcut: None,
                }];
                let _ = palette.show(&frame_ctx, &commands);
                let _ = picker.show(
                    &frame_ctx,
                    &picker_groups,
                    Some(PickerChoice {
                        group_id: "group",
                        item_id: "item",
                    }),
                    &PickerOptions::new("Choose").description("smoke picker"),
                );
                toasts.info("smoke toast");
                toasts.show(&frame_ctx);
            });
            output.drop_without_applying_deltas();
        }

        assert!(!card_clicked);
        assert_eq!(crate::theme::tokens(&ctx), Tokens::dark());
    }
}
