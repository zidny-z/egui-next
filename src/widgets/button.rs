//! Fluent builder button widget with hover/press animations.

use egui::{Color32, CornerRadius, FontFamily, FontId, Id, Response, Sense, Stroke, Ui, Vec2};

use crate::motion::{animate_bool, lerp_color};
use crate::theme::{tokens, FAMILY_ICONS, FAMILY_MEDIUM};

/// Visual variant of a button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Destructive,
}

/// Size preset of a button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    Md,
    Lg,
}

/// Fluent button builder.
pub struct Button<'a> {
    label: &'a str,
    icon: Option<&'a str>,
    variant: ButtonVariant,
    size: ButtonSize,
    enabled: bool,
    full_width: bool,
    id_salt: Option<Id>,
}

impl<'a> Button<'a> {
    /// Primary (high emphasis) button.
    pub fn primary(label: &'a str) -> Self {
        Self::new(label, ButtonVariant::Primary)
    }

    /// Secondary (medium emphasis) button.
    pub fn secondary(label: &'a str) -> Self {
        Self::new(label, ButtonVariant::Secondary)
    }

    /// Ghost (low emphasis) button.
    pub fn ghost(label: &'a str) -> Self {
        Self::new(label, ButtonVariant::Ghost)
    }

    /// Destructive (danger) button.
    pub fn destructive(label: &'a str) -> Self {
        Self::new(label, ButtonVariant::Destructive)
    }

    fn new(label: &'a str, variant: ButtonVariant) -> Self {
        Self {
            label,
            icon: None,
            variant,
            size: ButtonSize::Md,
            enabled: true,
            full_width: false,
            id_salt: None,
        }
    }

    /// Adds a leading icon glyph (use constants from [`crate::icons`]).
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the size preset.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Enables or disables the button.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Stretches the button to fill available width.
    pub fn full_width(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    /// Sets an explicit ID salt (useful for persistent animation state).
    pub fn id(mut self, id_source: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id_salt = Some(Id::unique(id_source));
        self
    }

    /// Renders the button and returns its response.
    pub fn show(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());

        let (height, pad_x, font_size, icon_size, radius) = match self.size {
            ButtonSize::Sm => (28.0, 10.0, t.font_size_xs, 14.0, t.radius_sm),
            ButtonSize::Md => (36.0, 14.0, t.font_size_sm, 16.0, t.radius_md),
            ButtonSize::Lg => (44.0, 18.0, t.font_size_md, 18.0, 10),
        };

        let text_font = FontId::new(font_size, FontFamily::Name(FAMILY_MEDIUM.into()));
        let icon_font = FontId::new(icon_size, FontFamily::Name(FAMILY_ICONS.into()));
        let icon_gap = if self.icon.is_some() && !self.label.is_empty() {
            8.0
        } else {
            0.0
        };

        let text_galley =
            ui.painter()
                .layout_no_wrap(self.label.to_owned(), text_font, Color32::PLACEHOLDER);
        let icon_galley = self.icon.map(|ic| {
            ui.painter()
                .layout_no_wrap(ic.to_owned(), icon_font, Color32::PLACEHOLDER)
        });

        let content_width =
            text_galley.size().x + icon_galley.as_ref().map_or(0.0, |g| g.size().x) + icon_gap;

        let desired_width = if self.full_width {
            ui.available_width()
        } else {
            content_width + pad_x * 2.0
        };

        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(Vec2::new(desired_width, height), sense);

        let anim_id = self.id_salt.unwrap_or(response.id).with("btn_hover");
        let hovered = self.enabled && response.hovered();
        let pressed = self.enabled && response.is_pointer_button_down_on();
        let hover_t = animate_bool(ui.ctx(), anim_id, hovered, t.anim_fast);

        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        let primary_press = if t.dark_mode {
            Color32::from_rgb(212, 212, 216)
        } else {
            Color32::from_rgb(63, 63, 70)
        };
        let (bg_idle, bg_hover, bg_press, fg, stroke_idle, stroke_hover) = match self.variant {
            ButtonVariant::Primary => (
                t.text_primary,
                t.text_secondary,
                primary_press,
                t.bg_base,
                Color32::TRANSPARENT,
                Color32::TRANSPARENT,
            ),
            ButtonVariant::Secondary => (
                t.bg_elevated,
                t.bg_hover,
                t.bg_active,
                t.text_primary,
                t.border_strong,
                t.border_hover,
            ),
            ButtonVariant::Ghost => (
                Color32::TRANSPARENT,
                t.bg_hover,
                t.bg_active,
                t.text_secondary,
                Color32::TRANSPARENT,
                Color32::TRANSPARENT,
            ),
            ButtonVariant::Destructive => (
                Color32::from_rgb(220, 38, 38),
                Color32::from_rgb(185, 28, 28),
                Color32::from_rgb(153, 27, 27),
                Color32::from_rgb(254, 242, 242),
                Color32::TRANSPARENT,
                Color32::TRANSPARENT,
            ),
        };

        let mut bg = if pressed {
            bg_press
        } else {
            lerp_color(bg_idle, bg_hover, hover_t)
        };
        let mut fg = fg;
        let mut border = lerp_color(stroke_idle, stroke_hover, hover_t);

        if !self.enabled {
            bg = fade(bg, 0.45);
            fg = fade(fg, 0.45);
            border = fade(border, 0.45);
        }

        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(radius),
            bg,
            Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );

        let start_x = rect.center().x - content_width / 2.0;
        let mut cursor_x = start_x;

        if let Some(galley) = icon_galley {
            let pos = egui::pos2(cursor_x, rect.center().y - galley.size().y / 2.0);
            cursor_x += galley.size().x + icon_gap;
            painter.galley(pos, galley, fg);
        }

        if !self.label.is_empty() {
            let pos = egui::pos2(cursor_x, rect.center().y - text_galley.size().y / 2.0);
            painter.galley(pos, text_galley, fg);
        }

        response
    }
}

fn fade(color: Color32, factor: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (color.a() as f32 * factor.clamp(0.0, 1.0)).round() as u8,
    )
}
