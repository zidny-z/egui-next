//! Theme application: font installation, visuals/style setup, and active token storage.

use std::cell::RefCell;
use std::sync::Arc;

use egui::{
    Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Id, Margin, Stroke,
    TextStyle, Theme, Vec2, Visuals,
};

use crate::tokens::Tokens;

/// Named font family for Inter Medium.
pub const FAMILY_MEDIUM: &str = "medium";
/// Named font family for Inter SemiBold.
pub const FAMILY_SEMIBOLD: &str = "semibold";
/// Named font family for the Lucide icon font.
pub const FAMILY_ICONS: &str = "icons";

fn tokens_id() -> Id {
    Id::unique("egui_next::tokens")
}

thread_local! {
    /// Active theme tokens for this UI thread, used by `Text` helpers that
    /// build `RichText` without access to the egui context.
    static ACTIVE_TOKENS: RefCell<Tokens> = RefCell::new(Tokens::dark());
}

/// Returns the most recently applied tokens on the current thread.
pub fn active_tokens() -> Tokens {
    ACTIVE_TOKENS.with(|tokens| tokens.borrow().clone())
}

/// Installs bundled Inter, JetBrains Mono, and Lucide fonts into the context.
pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "inter_regular".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "inter_medium".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-Medium.ttf"
        ))),
    );
    fonts.font_data.insert(
        "inter_semibold".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-SemiBold.ttf"
        ))),
    );
    fonts.font_data.insert(
        "jetbrains_mono_regular".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/JetBrainsMono-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "jetbrains_mono_medium".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/JetBrainsMono-Medium.ttf"
        ))),
    );
    fonts.font_data.insert(
        "lucide".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/lucide.ttf"
        ))),
    );

    // Proportional: Inter Regular first, egui's default fonts as script fallback, Lucide last.
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.insert(0, "inter_regular".to_owned());
    proportional.push("lucide".to_owned());

    // Monospace: JetBrains Mono first.
    let monospace = fonts.families.entry(FontFamily::Monospace).or_default();
    monospace.insert(0, "jetbrains_mono_regular".to_owned());
    monospace.push("lucide".to_owned());

    fonts.families.insert(
        FontFamily::Name(FAMILY_MEDIUM.into()),
        vec!["inter_medium".to_owned(), "inter_regular".to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name(FAMILY_SEMIBOLD.into()),
        vec!["inter_semibold".to_owned(), "inter_regular".to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name(FAMILY_ICONS.into()),
        vec!["lucide".to_owned()],
    );

    ctx.set_fonts(fonts);
}

/// Installs fonts and applies the given tokens (visuals, spacing, and active token store).
pub fn apply_theme(ctx: &Context, tokens: &Tokens) {
    install_fonts(ctx);
    apply_tokens(ctx, tokens);
}

/// Applies tokens without reinstalling fonts (used for live theme editing).
pub fn apply_tokens(ctx: &Context, tokens: &Tokens) {
    let mut visuals = if tokens.dark_mode {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = tokens.bg_base;
    visuals.window_fill = tokens.bg_surface;
    visuals.window_stroke = Stroke::new(1.0, tokens.border);
    visuals.override_text_color = Some(tokens.text_primary);
    visuals.extreme_bg_color = tokens.bg_input;
    visuals.text_edit_bg_color = Some(tokens.bg_input);
    visuals.faint_bg_color = tokens.bg_surface;
    visuals.window_corner_radius = CornerRadius::same(tokens.radius_lg);
    visuals.selection.bg_fill = tokens.selection;
    visuals.selection.stroke = Stroke::new(1.0, tokens.accent);
    visuals.hyperlink_color = tokens.accent;

    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, tokens.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, tokens.text_muted);

    visuals.widgets.inactive.bg_fill = tokens.bg_elevated;
    visuals.widgets.inactive.weak_bg_fill = tokens.bg_elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, tokens.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, tokens.text_secondary);

    visuals.widgets.hovered.bg_fill = tokens.bg_hover;
    visuals.widgets.hovered.weak_bg_fill = tokens.bg_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, tokens.border_hover);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, tokens.text_primary);

    visuals.widgets.active.bg_fill = tokens.bg_active;
    visuals.widgets.active.weak_bg_fill = tokens.bg_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, tokens.border_hover);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, tokens.text_primary);

    let theme = if tokens.dark_mode {
        Theme::Dark
    } else {
        Theme::Light
    };
    ctx.set_theme(theme);
    ctx.set_visuals_of(theme, visuals);
    ctx.style_mut_of(theme, |style| {
        style.spacing.item_spacing = Vec2::new(tokens.space_sm, tokens.space_sm);
        style.spacing.button_padding = Vec2::new(tokens.space_md, tokens.space_sm);
        style.spacing.window_margin = Margin::same(tokens.space_lg as i8);
        style.spacing.interact_size.y = 30.0;
        style.animation_time = tokens.anim_fast;
        style.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(
                    tokens.font_size_xl,
                    FontFamily::Name(FAMILY_SEMIBOLD.into()),
                ),
            ),
            (TextStyle::Body, FontId::proportional(tokens.font_size_md)),
            (
                TextStyle::Button,
                FontId::new(tokens.font_size_sm, FontFamily::Name(FAMILY_MEDIUM.into())),
            ),
            (TextStyle::Small, FontId::proportional(tokens.font_size_xs)),
            (
                TextStyle::Monospace,
                FontId::new(tokens.font_size_sm, FontFamily::Monospace),
            ),
        ]
        .into();
    });

    ctx.data_mut(|d| d.insert_temp(tokens_id(), tokens.clone()));
    ACTIVE_TOKENS.with(|active| *active.borrow_mut() = tokens.clone());
}

/// Returns the tokens currently stored in the context, or the default dark tokens.
pub fn tokens(ctx: &Context) -> Tokens {
    ctx.data(|d| d.get_temp::<Tokens>(tokens_id()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_tokens_follow_apply_tokens() {
        let ctx = Context::default();
        apply_theme(&ctx, &Tokens::light());
        assert!(!active_tokens().dark_mode);
        assert_eq!(active_tokens().bg_base, Tokens::light().bg_base);
        apply_theme(&ctx, &Tokens::dark());
        assert!(active_tokens().dark_mode);
    }
}
