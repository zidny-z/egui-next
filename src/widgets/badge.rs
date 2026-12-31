//! Status pill badge widget.

use egui::{Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Response, Sense, Stroke, Ui};

use crate::theme::{tokens, FAMILY_ICONS, FAMILY_SEMIBOLD};

/// Semantic tone of a [`Badge`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeTone {
    Neutral,
    Success,
    Warning,
    Danger,
    Info,
}

/// Fluent status pill builder.
pub struct Badge<'a> {
    label: &'a str,
    tone: BadgeTone,
    dot: bool,
    icon: Option<&'a str>,
}

impl<'a> Badge<'a> {
    /// Neutral badge.
    pub fn neutral(label: &'a str) -> Self {
        Self::new(label, BadgeTone::Neutral)
    }

    /// Success badge.
    pub fn success(label: &'a str) -> Self {
        Self::new(label, BadgeTone::Success)
    }

    /// Warning badge.
    pub fn warning(label: &'a str) -> Self {
        Self::new(label, BadgeTone::Warning)
    }

    /// Danger badge.
    pub fn danger(label: &'a str) -> Self {
        Self::new(label, BadgeTone::Danger)
    }

    /// Info badge.
    pub fn info(label: &'a str) -> Self {
        Self::new(label, BadgeTone::Info)
    }

    fn new(label: &'a str, tone: BadgeTone) -> Self {
        Self {
            label,
            tone,
            dot: false,
            icon: None,
        }
    }

    /// Shows a small indicator dot on the left.
    pub fn dot(mut self) -> Self {
        self.dot = true;
        self
    }

    /// Shows an icon glyph on the left.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Renders the badge.
    pub fn show(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());

        let (bg, fg, border) = match self.tone {
            BadgeTone::Neutral => (
                Color32::from_rgba_unmultiplied(63, 63, 70, 110),
                t.text_secondary,
                Color32::from_rgba_unmultiplied(82, 82, 91, 140),
            ),
            BadgeTone::Success => (
                with_alpha(t.success, 36),
                t.success,
                with_alpha(t.success, 90),
            ),
            BadgeTone::Warning => (
                with_alpha(t.warning, 36),
                t.warning,
                with_alpha(t.warning, 90),
            ),
            BadgeTone::Danger => (with_alpha(t.danger, 36), t.danger, with_alpha(t.danger, 90)),
            BadgeTone::Info => (with_alpha(t.info, 36), t.info, with_alpha(t.info, 90)),
        };

        Frame::new()
            .fill(bg)
            .stroke(Stroke::new(1.0, border))
            .corner_radius(CornerRadius::same(255))
            .inner_margin(Margin::symmetric(9, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;

                    if self.dot {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(6.0, 6.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 3.0, fg);
                    }

                    if let Some(ic) = self.icon {
                        ui.label(
                            egui::RichText::new(ic)
                                .font(FontId::new(11.0, FontFamily::Name(FAMILY_ICONS.into())))
                                .color(fg),
                        );
                    }

                    ui.label(
                        egui::RichText::new(self.label)
                            .font(FontId::new(11.5, FontFamily::Name(FAMILY_SEMIBOLD.into())))
                            .color(fg),
                    );
                });
            })
            .response
    }
}

fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}
