//! Typography scale helpers and icon rendering.

use egui::{Color32, FontFamily, FontId, Response, RichText, Ui};

use crate::theme::{FAMILY_ICONS, FAMILY_MEDIUM, FAMILY_SEMIBOLD};
use crate::tokens::Tokens;

fn named_font(size: f32, family: &str) -> FontId {
    FontId::new(size, FontFamily::Name(family.into()))
}

/// Text style helpers that keep sizes and weights consistent across the app.
pub struct Text;

impl Text {
    /// Page / section heading (24px SemiBold).
    pub fn h1(text: impl Into<String>) -> RichText {
        RichText::new(text).font(named_font(24.0, FAMILY_SEMIBOLD))
    }

    /// Sub-heading (18px SemiBold).
    pub fn h2(text: impl Into<String>) -> RichText {
        RichText::new(text).font(named_font(18.0, FAMILY_SEMIBOLD))
    }

    /// Default body text (13.5px Regular).
    pub fn body(text: impl Into<String>) -> RichText {
        RichText::new(text).font(FontId::proportional(13.5))
    }

    /// Medium-weight label text (12.5px Medium).
    pub fn label(text: impl Into<String>) -> RichText {
        RichText::new(text).font(named_font(12.5, FAMILY_MEDIUM))
    }

    /// Muted secondary text (12.5px).
    pub fn muted(text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(FontId::proportional(12.5))
            .color(Tokens::default().text_muted)
    }

    /// Monospace technical text (12.5px JetBrains Mono).
    pub fn mono(text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(FontId::new(12.5, FontFamily::Monospace))
            .color(Tokens::default().text_secondary)
    }

    /// Small caption text (11px).
    pub fn caption(text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(FontId::proportional(11.0))
            .color(Tokens::default().text_subtle)
    }
}

/// Renders a Lucide glyph with the icons font family.
pub fn icon(ui: &mut Ui, glyph: &str, size: f32, color: Color32) -> Response {
    ui.label(
        RichText::new(glyph)
            .font(named_font(size, FAMILY_ICONS))
            .color(color),
    )
}
