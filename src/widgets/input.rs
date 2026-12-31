//! Modern text field and search bar with animated focus ring.

use egui::{
    CornerRadius, FontFamily, FontId, Frame, Id, Margin, Response, RichText, Stroke, TextEdit, Ui,
};

use crate::icons;
use crate::motion::{animate_bool, lerp_color};
use crate::theme::{tokens, FAMILY_ICONS};

/// Fluent input builder wrapping `egui::TextEdit`.
pub struct Input<'a> {
    value: &'a mut String,
    placeholder: &'a str,
    icon: Option<&'a str>,
    password: bool,
    clearable: bool,
    full_width: bool,
    id_salt: Option<Id>,
}

impl<'a> Input<'a> {
    /// Creates a plain text field bound to `value`.
    pub fn text(value: &'a mut String) -> Self {
        Self {
            value,
            placeholder: "",
            icon: None,
            password: false,
            clearable: false,
            full_width: true,
            id_salt: None,
        }
    }

    /// Creates a search bar preset with a search icon and a clear button.
    pub fn search(value: &'a mut String, placeholder: &'a str) -> Self {
        Self {
            value,
            placeholder,
            icon: Some(icons::SEARCH),
            password: false,
            clearable: true,
            full_width: true,
            id_salt: None,
        }
    }

    /// Sets placeholder text.
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }

    /// Sets a leading icon glyph.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Masks the input as a password field.
    pub fn password(mut self, is_password: bool) -> Self {
        self.password = is_password;
        self
    }

    /// Enables or disables the clear button.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Sets whether the field stretches to available width.
    pub fn full_width(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    /// Sets an explicit ID salt.
    pub fn id(mut self, id_source: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id_salt = Some(Id::unique(id_source));
        self
    }

    /// Renders the input and returns the underlying `TextEdit` response.
    pub fn show(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());

        let base_id = self.id_salt.unwrap_or_else(|| ui.next_auto_id());
        let focus_mem_id = base_id.with("is_focused");
        let prev_focused = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(focus_mem_id))
            .unwrap_or(false);
        let focus_t = animate_bool(
            ui.ctx(),
            base_id.with("focus_anim"),
            prev_focused,
            t.anim_fast,
        );

        let border_color = lerp_color(t.border, t.text_muted, focus_t);
        let mut cleared = false;

        let inner = Frame::new()
            .fill(t.bg_input)
            .stroke(Stroke::new(1.0, border_color))
            .corner_radius(CornerRadius::same(t.radius_md))
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| {
                if self.full_width {
                    ui.set_width(ui.available_width());
                }

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = t.space_sm;

                    if let Some(ic) = self.icon {
                        let ic_color = lerp_color(t.text_subtle, t.text_secondary, focus_t);
                        ui.label(
                            RichText::new(ic)
                                .font(FontId::new(13.5, FontFamily::Name(FAMILY_ICONS.into())))
                                .color(ic_color),
                        );
                    }

                    let reserve_right = if self.clearable && !self.value.is_empty() {
                        22.0
                    } else {
                        0.0
                    };
                    let input_width = if self.full_width {
                        (ui.available_width() - reserve_right).max(60.0)
                    } else {
                        220.0
                    };

                    let edit = TextEdit::singleline(self.value)
                        .id(base_id.with("edit"))
                        .hint_text(RichText::new(self.placeholder).color(t.text_subtle))
                        .password(self.password)
                        .frame(Frame::NONE)
                        .align(egui::Align2::LEFT_CENTER)
                        .desired_width(input_width)
                        .text_color(t.text_primary);
                    let resp = ui.add(edit);

                    if self.clearable && !self.value.is_empty() {
                        let clear_btn = ui.add(
                            egui::Button::new(
                                RichText::new(icons::CLOSE)
                                    .font(FontId::new(11.0, FontFamily::Name(FAMILY_ICONS.into())))
                                    .color(t.text_muted),
                            )
                            .frame(false),
                        );
                        if clear_btn.clicked() {
                            self.value.clear();
                            cleared = true;
                        }
                    }

                    resp
                })
                .inner
            });

        let mut text_resp = inner.inner;
        if cleared {
            text_resp.mark_changed();
            text_resp.request_focus();
        }

        let focused = text_resp.has_focus();
        ui.ctx().data_mut(|d| d.insert_temp(focus_mem_id, focused));
        text_resp
    }
}
