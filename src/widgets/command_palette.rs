//! Command palette overlay (Cmd/Ctrl+K) with live filtering and keyboard navigation.

use egui::{
    Align2, Area, Color32, Context, CornerRadius, Frame, Id, Key, Layout, Margin, Modifiers, Order,
    RichText, Sense, Stroke, TextEdit, Vec2,
};

use crate::layout::divider;
use crate::theme::tokens;

/// A single command entry shown in the palette.
#[derive(Clone, Copy, Debug)]
pub struct CommandItem<'a> {
    /// Stable action identifier returned when selected.
    pub id: &'a str,
    /// Human-readable label (used for filtering).
    pub label: &'a str,
    /// Optional shortcut hint.
    pub shortcut: Option<&'a str>,
}

/// Command palette state and renderer.
#[derive(Default)]
pub struct CommandPalette {
    /// Whether the palette is currently open.
    pub open: bool,
    /// Current search query.
    pub query: String,
    /// Index within the filtered list of the selected row.
    pub selected_index: usize,
    just_opened: bool,
}

impl CommandPalette {
    /// Creates a closed command palette.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the palette and resets the query/selection.
    pub fn open(&mut self) {
        if !self.open {
            self.open = true;
            self.query.clear();
            self.selected_index = 0;
            self.just_opened = true;
        }
    }

    /// Closes the palette.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Toggles the palette open/closed.
    pub fn toggle(&mut self) {
        if self.open {
            self.close();
        } else {
            self.open();
        }
    }

    /// Returns indices of commands matching `query` (case-insensitive substring).
    pub fn filtered_indices(commands: &[CommandItem<'_>], query: &str) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        commands
            .iter()
            .enumerate()
            .filter(|(_, c)| q.is_empty() || c.label.to_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect()
    }

    /// Renders the palette and returns the selected command id, if any.
    pub fn show<'a>(&mut self, ctx: &Context, commands: &[CommandItem<'a>]) -> Option<&'a str> {
        // Global Cmd+K (macOS) / Ctrl+K (Windows/Linux) shortcut.
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K)) {
            self.toggle();
        }

        if !self.open {
            return None;
        }

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.open = false;
            return None;
        }

        let t = tokens(ctx);
        let filtered = Self::filtered_indices(commands, &self.query);

        if filtered.is_empty() {
            self.selected_index = 0;
        } else {
            if self.selected_index >= filtered.len() {
                self.selected_index = filtered.len() - 1;
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
                self.selected_index = (self.selected_index + 1) % filtered.len();
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowUp)) {
                self.selected_index = (self.selected_index + filtered.len() - 1) % filtered.len();
            }
        }

        let mut triggered_id: Option<&'a str> = None;
        let mut close_after = false;

        // Dark semi-transparent backdrop.
        let screen_rect = ctx.content_rect();
        Area::new(Id::unique("egui_next_cmd_backdrop"))
            .order(Order::Foreground)
            .fixed_pos(screen_rect.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(screen_rect.size(), Sense::click());
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(0),
                    Color32::from_rgba_unmultiplied(0, 0, 0, 140),
                );
                if resp.clicked() {
                    close_after = true;
                }
            });

        // Centered dialog.
        Area::new(Id::unique("egui_next_cmd_palette"))
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 110.0))
            .order(Order::Tooltip)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(t.bg_surface)
                    .stroke(Stroke::new(1.0, t.border_strong))
                    .corner_radius(CornerRadius::same(t.radius_lg))
                    .inner_margin(Margin::same(t.space_md as i8))
                    .show(ui, |ui| {
                        ui.set_width(480.0);

                        let input_resp = ui.add(
                            TextEdit::singleline(&mut self.query)
                                .hint_text(
                                    RichText::new("Type a command or search...")
                                        .color(t.text_subtle),
                                )
                                .desired_width(f32::INFINITY)
                                .frame(egui::Frame::NONE)
                                .text_color(t.text_primary),
                        );

                        if self.just_opened {
                            input_resp.request_focus();
                            self.just_opened = false;
                        }

                        if input_resp.changed() {
                            self.selected_index = 0;
                        }

                        ui.add_space(t.space_sm);
                        divider(ui);
                        ui.add_space(t.space_xs + 2.0);

                        let enter_pressed = ctx.input(|i| i.key_pressed(Key::Enter));

                        for (pos, &cmd_idx) in filtered.iter().enumerate() {
                            let item = &commands[cmd_idx];
                            let is_selected = pos == self.selected_index;
                            let row_bg = if is_selected {
                                t.bg_elevated
                            } else {
                                Color32::TRANSPARENT
                            };

                            let resp = Frame::new()
                                .fill(row_bg)
                                .corner_radius(CornerRadius::same(t.radius_md))
                                .inner_margin(Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(item.label)
                                                .color(t.text_primary)
                                                .size(13.5),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if let Some(sc) = item.shortcut {
                                                    ui.label(
                                                        RichText::new(sc)
                                                            .color(t.text_muted)
                                                            .size(11.5),
                                                    );
                                                }
                                            },
                                        );
                                    });
                                })
                                .response
                                .interact(Sense::click());

                            if resp.hovered() {
                                self.selected_index = pos;
                            }

                            if resp.clicked() || (is_selected && enter_pressed) {
                                triggered_id = Some(item.id);
                                close_after = true;
                            }
                        }

                        if filtered.is_empty() {
                            ui.add_space(t.space_sm);
                            ui.label(RichText::new("No commands found.").color(t.text_subtle));
                        }
                    });
            });

        if close_after {
            self.open = false;
        }

        triggered_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<CommandItem<'static>> {
        vec![
            CommandItem {
                id: "toggle_rec",
                label: "Start / Stop Recording",
                shortcut: Some("Cmd+R"),
            },
            CommandItem {
                id: "export_md",
                label: "Export Transcript to Markdown",
                shortcut: None,
            },
            CommandItem {
                id: "toggle_hud",
                label: "Toggle Floating HUD",
                shortcut: Some("Cmd+H"),
            },
        ]
    }

    #[test]
    fn empty_query_returns_all() {
        let items = sample();
        let idx = CommandPalette::filtered_indices(&items, "");
        assert_eq!(idx, vec![0, 1, 2]);
    }

    #[test]
    fn filter_is_case_insensitive() {
        let items = sample();
        let idx = CommandPalette::filtered_indices(&items, "RECORDING");
        assert_eq!(idx, vec![0]);
        let idx = CommandPalette::filtered_indices(&items, "  hud ");
        assert_eq!(idx, vec![2]);
    }

    #[test]
    fn no_match_returns_empty() {
        let items = sample();
        assert!(CommandPalette::filtered_indices(&items, "zzzz").is_empty());
    }

    fn key_event(key: Key, modifiers: Modifiers, pressed: bool) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        }
    }

    fn run_palette_frame<'a>(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        palette: &mut CommandPalette,
        commands: &[CommandItem<'a>],
    ) -> Option<&'a str> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(1024.0, 768.0),
            )),
            events,
            ..Default::default()
        };
        let mut picked: Option<&'a str> = None;
        let output = ctx.run_ui(input, |root_ui| {
            let frame_ctx = root_ui.ctx().clone();
            egui::CentralPanel::default().show(root_ui, |ui| {
                ui.label("palette test");
            });
            picked = palette.show(&frame_ctx, commands);
        });
        output.drop_without_applying_deltas();
        picked
    }

    #[test]
    fn palette_keyboard_shortcut_filters_and_selects() {
        let ctx = egui::Context::default();
        crate::theme::apply_theme(&ctx, &crate::tokens::Tokens::dark());
        let mut palette = CommandPalette::new();
        let commands = sample();

        let picked = run_palette_frame(
            &ctx,
            vec![key_event(Key::K, Modifiers::COMMAND, true)],
            &mut palette,
            &commands,
        );
        assert_eq!(picked, None);
        assert!(palette.open);

        let picked = run_palette_frame(
            &ctx,
            vec![egui::Event::Text("hud".to_owned())],
            &mut palette,
            &commands,
        );
        assert_eq!(picked, None);
        assert_eq!(palette.query, "hud");

        let picked = run_palette_frame(
            &ctx,
            vec![key_event(Key::Enter, Modifiers::NONE, true)],
            &mut palette,
            &commands,
        );
        assert_eq!(picked, Some("toggle_hud"));
        assert!(!palette.open);
    }
}
