//! Searchable modal picker with grouped, filterable items and a selected state.

use egui::{
    Align2, Area, Color32, Context, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Id, Key,
    Layout, Margin, Order, RichText, Sense, Stroke, Vec2,
};

use crate::icons;
use crate::layout::divider;
use crate::theme::{tokens, FAMILY_ICONS};
use crate::tokens::Tokens;
use crate::typography::Text;
use crate::widgets::input::Input;

/// A single selectable row inside a picker group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickerItem<'a> {
    /// Stable identifier returned when this item is selected.
    pub id: &'a str,
    /// Human-readable primary label (used for filtering).
    pub label: &'a str,
    /// Optional short detail shown beside the label, e.g. a language code.
    pub detail: Option<&'a str>,
}

/// A labelled group of picker items.
#[derive(Clone, Debug)]
pub struct PickerGroup<'a> {
    /// Stable identifier returned when an item in this group is selected.
    pub id: &'a str,
    /// Group heading shown above its items.
    pub label: &'a str,
    /// Optional metadata shown right-aligned on the group heading.
    pub meta: Option<String>,
    /// Selectable items in this group.
    pub items: Vec<PickerItem<'a>>,
}

/// The group and item identifiers chosen from a picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickerChoice<'a> {
    pub group_id: &'a str,
    pub item_id: &'a str,
}

/// Content and sizing options for [`SearchablePicker::show`].
#[derive(Clone, Copy, Debug)]
pub struct PickerOptions<'a> {
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub search_placeholder: &'a str,
    pub empty_text: &'a str,
    /// Dialog body width in points.
    pub width: f32,
    /// Maximum height of the scrollable result list in points.
    pub max_height: f32,
}

impl Default for PickerOptions<'static> {
    fn default() -> Self {
        Self {
            title: "Choose an option",
            description: None,
            search_placeholder: "Search...",
            empty_text: "No matches found.",
            width: 520.0,
            max_height: 470.0,
        }
    }
}

impl<'a> PickerOptions<'a> {
    /// Creates options with a dialog title and default sizing/copy.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            description: None,
            search_placeholder: "Search...",
            empty_text: "No matches found.",
            width: 520.0,
            max_height: 470.0,
        }
    }

    /// Sets the muted description shown under the title.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// Sets the search field placeholder.
    pub fn search_placeholder(mut self, placeholder: &'a str) -> Self {
        self.search_placeholder = placeholder;
        self
    }

    /// Sets the message shown when the query matches nothing.
    pub fn empty_text(mut self, empty_text: &'a str) -> Self {
        self.empty_text = empty_text;
        self
    }

    /// Sets the dialog body width.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets the scrollable list's maximum height.
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height;
        self
    }
}

/// Modal searchable picker state and renderer.
#[derive(Default)]
pub struct SearchablePicker {
    /// Whether the picker is currently open.
    pub open: bool,
    /// Current search query.
    pub query: String,
    just_opened: bool,
}

impl SearchablePicker {
    /// Creates a closed picker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns whether the picker is currently open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the picker and resets the query.
    pub fn open(&mut self) {
        if !self.open {
            self.open = true;
            self.query.clear();
            self.just_opened = true;
        }
    }

    /// Closes the picker.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Toggles the picker open/closed.
    pub fn toggle(&mut self) {
        if self.open {
            self.close();
        } else {
            self.open();
        }
    }

    /// Filters groups by a case-insensitive query against group id/label and
    /// item id/label/detail. A matching group includes all of its items.
    fn filter_groups<'a>(groups: &[PickerGroup<'a>], query: &str) -> Vec<PickerGroup<'a>> {
        let q = query.trim().to_lowercase();
        groups
            .iter()
            .filter_map(|group| {
                let group_matches = q.is_empty()
                    || group.label.to_lowercase().contains(&q)
                    || group.id.to_lowercase().contains(&q);
                let items: Vec<PickerItem<'a>> = group
                    .items
                    .iter()
                    .copied()
                    .filter(|item| {
                        group_matches
                            || item.label.to_lowercase().contains(&q)
                            || item.id.to_lowercase().contains(&q)
                            || item
                                .detail
                                .is_some_and(|detail| detail.to_lowercase().contains(&q))
                    })
                    .collect();
                if items.is_empty() {
                    None
                } else {
                    Some(PickerGroup {
                        id: group.id,
                        label: group.label,
                        meta: group.meta.clone(),
                        items,
                    })
                }
            })
            .collect()
    }

    /// Renders the picker when open and returns the chosen group/item ids.
    pub fn show<'a>(
        &mut self,
        ctx: &Context,
        groups: &[PickerGroup<'a>],
        selected: Option<PickerChoice<'_>>,
        options: &PickerOptions<'_>,
    ) -> Option<PickerChoice<'a>> {
        if !self.open {
            return None;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.close();
            return None;
        }

        let t = tokens(ctx);
        let filtered = Self::filter_groups(groups, &self.query);
        let mut chosen: Option<PickerChoice<'a>> = None;
        let mut close_after = false;

        // Semi-transparent backdrop; clicking outside the dialog closes it.
        let screen_rect = ctx.content_rect();
        Area::new(Id::unique("egui_next_picker_backdrop"))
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
        Area::new(Id::unique("egui_next_picker_dialog"))
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .order(Order::Tooltip)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(t.bg_surface)
                    .stroke(Stroke::new(1.0, t.border_strong))
                    .corner_radius(CornerRadius::same(t.radius_lg))
                    .inner_margin(Margin::same(t.space_md as i8))
                    .show(ui, |ui| {
                        ui.set_width(options.width);

                        ui.horizontal(|ui| {
                            ui.label(Text::h2(options.title));
                            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                let close = ui.add(
                                    egui::Button::new(
                                        RichText::new(icons::CLOSE)
                                            .font(FontId::new(
                                                13.0,
                                                FontFamily::Name(FAMILY_ICONS.into()),
                                            ))
                                            .color(t.text_muted),
                                    )
                                    .frame(false),
                                );
                                if close.clicked() {
                                    close_after = true;
                                }
                            });
                        });

                        if let Some(description) = options.description {
                            ui.label(Text::muted(description));
                        }
                        ui.add_space(t.space_sm);

                        let search = Input::search(&mut self.query, options.search_placeholder)
                            .id(("egui_next_picker_search", options.title))
                            .show(ui);
                        if self.just_opened {
                            search.request_focus();
                            self.just_opened = false;
                        }

                        ui.add_space(t.space_sm);
                        divider(ui);
                        ui.add_space(t.space_xs + 2.0);

                        egui::ScrollArea::vertical()
                            .auto_shrink([false, true])
                            .max_height(options.max_height)
                            .min_scrolled_height(options.max_height)
                            .show(ui, |ui| {
                                if filtered.is_empty() {
                                    ui.add_space(t.space_sm);
                                    ui.label(Text::muted(options.empty_text));
                                    return;
                                }

                                for group in &filtered {
                                    ui.horizontal(|ui| {
                                        ui.label(Text::label(group.label));
                                        ui.with_layout(
                                            Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if let Some(meta) = &group.meta {
                                                    ui.label(Text::caption(meta.clone()));
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(t.space_xs);

                                    for item in &group.items {
                                        let is_selected = selected.is_some_and(|s| {
                                            s.group_id == group.id && s.item_id == item.id
                                        });
                                        if picker_row(ui, *item, is_selected, &t) {
                                            chosen = Some(PickerChoice {
                                                group_id: group.id,
                                                item_id: item.id,
                                            });
                                            close_after = true;
                                        }
                                    }
                                    ui.add_space(t.space_sm);
                                }
                            });
                    });
            });

        if close_after {
            self.close();
        }

        chosen
    }
}

fn picker_row(ui: &mut egui::Ui, item: PickerItem<'_>, is_selected: bool, t: &Tokens) -> bool {
    let fill = if is_selected {
        t.selection
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if is_selected {
        Stroke::new(1.0, t.accent)
    } else {
        Stroke::NONE
    };

    let response =
        Frame::new()
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(t.radius_md))
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(item.label).size(t.font_size_md).color(
                        if is_selected {
                            t.text_primary
                        } else {
                            t.text_secondary
                        },
                    ));
                    if let Some(detail) = item.detail {
                        ui.label(
                            RichText::new(format!("({detail})"))
                                .size(t.font_size_sm)
                                .color(t.text_muted),
                        );
                    }
                    if is_selected {
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(icons::CHECK)
                                    .font(FontId::new(13.0, FontFamily::Name(FAMILY_ICONS.into())))
                                    .color(t.accent),
                            );
                        });
                    }
                });
            })
            .response
            .interact(Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);

    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::apply_theme;
    use crate::tokens::Tokens;
    use egui::{Context, Event, Key, Modifiers, RawInput, Rect};

    fn groups() -> Vec<PickerGroup<'static>> {
        vec![
            PickerGroup {
                id: "id-ms",
                label: "Indonesian, Malay",
                meta: Some("~31.3 MB".to_string()),
                items: vec![
                    PickerItem {
                        id: "id",
                        label: "Indonesian (Bahasa Indonesia)",
                        detail: Some("id"),
                    },
                    PickerItem {
                        id: "ms",
                        label: "Malay (Bahasa Melayu)",
                        detail: Some("ms"),
                    },
                ],
            },
            PickerGroup {
                id: "en-ru-uk",
                label: "English, Russian, Ukrainian",
                meta: Some("~33.4 MB".to_string()),
                items: vec![PickerItem {
                    id: "en",
                    label: "English",
                    detail: Some("en"),
                }],
            },
        ]
    }

    #[test]
    fn filters_groups_items_and_codes_case_insensitively() {
        let groups = groups();
        let all = SearchablePicker::filter_groups(&groups, "");
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].items.len(), 2);

        let indo = SearchablePicker::filter_groups(&groups, "  INDONESIA ");
        assert_eq!(indo.len(), 1);
        assert_eq!(indo[0].id, "id-ms");
        assert_eq!(indo[0].items.len(), 2);

        let malay = SearchablePicker::filter_groups(&groups, "melayu");
        assert_eq!(malay.len(), 1);
        assert_eq!(malay[0].items.len(), 1);
        assert_eq!(malay[0].items[0].id, "ms");

        // A code that also appears in a group id ("ms" in "id-ms") shows that pack's items.
        let pack_code = SearchablePicker::filter_groups(&groups, "ms");
        assert_eq!(pack_code.len(), 1);
        assert_eq!(pack_code[0].items.len(), 2);

        let group_id = SearchablePicker::filter_groups(&groups, "en-ru-uk");
        assert_eq!(group_id.len(), 1);
        assert_eq!(group_id[0].items[0].id, "en");

        assert!(SearchablePicker::filter_groups(&groups, "zzzz").is_empty());
    }

    #[test]
    fn open_resets_query_and_escape_closes_without_selection() {
        let ctx = Context::default();
        apply_theme(&ctx, &Tokens::dark());
        let groups = groups();
        let mut picker = SearchablePicker::new();
        picker.query = "old".to_string();
        picker.open();
        assert!(picker.is_open());
        assert!(picker.query.is_empty());

        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(1024.0, 768.0),
            )),
            events: vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut chosen = None;
        let output = ctx.run_ui(input, |root_ui| {
            let frame_ctx = root_ui.ctx().clone();
            egui::CentralPanel::default().show(root_ui, |ui| {
                ui.label("picker test");
            });
            chosen = picker.show(
                &frame_ctx,
                &groups,
                Some(PickerChoice {
                    group_id: "id-ms",
                    item_id: "id",
                }),
                &PickerOptions::new("Choose language").description("Pick one."),
            );
        });
        output.drop_without_applying_deltas();
        assert!(chosen.is_none());
        assert!(!picker.is_open());
    }

    #[test]
    fn open_picker_renders_in_headless_context() {
        let ctx = Context::default();
        apply_theme(&ctx, &Tokens::dark());
        let groups = groups();
        let mut picker = SearchablePicker::new();
        picker.open();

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
                    ui.label("picker render test");
                });
                let _ = picker.show(
                    &frame_ctx,
                    &groups,
                    None,
                    &PickerOptions::new("Choose language")
                        .description("Pick one.")
                        .empty_text("Nothing here."),
                );
            });
            output.drop_without_applying_deltas();
        }
        assert!(picker.is_open());
    }
}
