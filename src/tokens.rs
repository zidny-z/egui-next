//! Design tokens: the single source of truth for egui-next styling.

use egui::Color32;

const BASE_SPACE_XS: f32 = 4.0;
const BASE_SPACE_SM: f32 = 8.0;
const BASE_SPACE_MD: f32 = 16.0;
const BASE_SPACE_LG: f32 = 24.0;
const BASE_SPACE_XL: f32 = 32.0;

/// Spacing density preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Density {
    Compact,
    Default,
    Comfortable,
}

impl Density {
    /// Scaling factor applied to spacing tokens.
    pub fn scale(self) -> f32 {
        match self {
            Density::Compact => 0.8,
            Density::Default => 1.0,
            Density::Comfortable => 1.25,
        }
    }
}

/// Central set of visual design tokens.
#[derive(Clone, Debug, PartialEq)]
pub struct Tokens {
    /// Whether the palette is intended for dark mode.
    pub dark_mode: bool,

    // Surfaces
    pub bg_base: Color32,
    pub bg_surface: Color32,
    pub bg_elevated: Color32,
    pub bg_hover: Color32,
    pub bg_active: Color32,
    pub bg_input: Color32,

    // Borders
    pub border: Color32,
    pub border_strong: Color32,
    pub border_hover: Color32,

    // Text
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub text_subtle: Color32,

    // Semantic accents
    pub accent: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub info: Color32,
    pub selection: Color32,

    // Spacing scale
    pub space_xs: f32,
    pub space_sm: f32,
    pub space_md: f32,
    pub space_lg: f32,
    pub space_xl: f32,

    // Corner radii
    pub radius_sm: u8,
    pub radius_md: u8,
    pub radius_lg: u8,

    // Typography scale
    pub font_size_xs: f32,
    pub font_size_sm: f32,
    pub font_size_md: f32,
    pub font_size_lg: f32,
    pub font_size_xl: f32,

    // Motion durations (seconds)
    pub anim_fast: f32,
    pub anim_medium: f32,

    /// Active spacing density.
    pub density: Density,
}

impl Default for Tokens {
    fn default() -> Self {
        Self::dark()
    }
}

impl Tokens {
    /// Zinc dark palette (default).
    pub fn dark() -> Self {
        Self {
            dark_mode: true,

            bg_base: Color32::from_rgb(9, 9, 11),      // #09090b
            bg_surface: Color32::from_rgb(24, 24, 27), // #18181b
            bg_elevated: Color32::from_rgb(39, 39, 42), // #27272a
            bg_hover: Color32::from_rgb(46, 46, 51),   // #2e2e33
            bg_active: Color32::from_rgb(63, 63, 70),  // #3f3f46
            bg_input: Color32::from_rgb(18, 18, 21),   // #121215

            border: Color32::from_rgb(39, 39, 42), // #27272a
            border_strong: Color32::from_rgb(63, 63, 70), // #3f3f46
            border_hover: Color32::from_rgb(82, 82, 91), // #52525b

            text_primary: Color32::from_rgb(250, 250, 250), // #fafafa
            text_secondary: Color32::from_rgb(228, 228, 231), // #e4e4e7
            text_muted: Color32::from_rgb(161, 161, 170),   // #a1a1aa
            text_subtle: Color32::from_rgb(113, 113, 122),  // #71717a

            accent: Color32::from_rgb(96, 165, 250), // blue-400
            success: Color32::from_rgb(52, 211, 153), // emerald-400
            warning: Color32::from_rgb(251, 191, 36), // amber-400
            danger: Color32::from_rgb(248, 113, 113), // red-400
            info: Color32::from_rgb(96, 165, 250),   // blue-400
            selection: Color32::from_rgba_unmultiplied(59, 130, 246, 70),

            space_xs: BASE_SPACE_XS,
            space_sm: BASE_SPACE_SM,
            space_md: BASE_SPACE_MD,
            space_lg: BASE_SPACE_LG,
            space_xl: BASE_SPACE_XL,

            radius_sm: 6,
            radius_md: 8,
            radius_lg: 12,

            font_size_xs: 12.0,
            font_size_sm: 13.0,
            font_size_md: 14.0,
            font_size_lg: 18.0,
            font_size_xl: 24.0,

            anim_fast: 0.12,
            anim_medium: 0.20,

            density: Density::Default,
        }
    }

    /// Light palette with the same layout scales.
    pub fn light() -> Self {
        Self {
            dark_mode: false,

            bg_base: Color32::from_rgb(250, 250, 250),
            bg_surface: Color32::from_rgb(255, 255, 255),
            bg_elevated: Color32::from_rgb(244, 244, 245),
            bg_hover: Color32::from_rgb(228, 228, 231),
            bg_active: Color32::from_rgb(212, 212, 216),
            bg_input: Color32::from_rgb(255, 255, 255),

            border: Color32::from_rgb(228, 228, 231),
            border_strong: Color32::from_rgb(212, 212, 216),
            border_hover: Color32::from_rgb(161, 161, 170),

            text_primary: Color32::from_rgb(9, 9, 11),
            text_secondary: Color32::from_rgb(24, 24, 27),
            text_muted: Color32::from_rgb(82, 82, 91),
            text_subtle: Color32::from_rgb(113, 113, 122),

            accent: Color32::from_rgb(37, 99, 235),
            success: Color32::from_rgb(5, 150, 105),
            warning: Color32::from_rgb(217, 119, 6),
            danger: Color32::from_rgb(220, 38, 38),
            info: Color32::from_rgb(37, 99, 235),
            selection: Color32::from_rgba_unmultiplied(37, 99, 235, 60),

            ..Self::dark()
        }
    }

    /// Returns tokens scaled for the given density preset.
    pub fn with_density(mut self, density: Density) -> Self {
        let s = density.scale();
        self.density = density;
        self.space_xs = BASE_SPACE_XS * s;
        self.space_sm = BASE_SPACE_SM * s;
        self.space_md = BASE_SPACE_MD * s;
        self.space_lg = BASE_SPACE_LG * s;
        self.space_xl = BASE_SPACE_XL * s;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_defaults_are_zinc() {
        let t = Tokens::default();
        assert!(t.dark_mode);
        assert_eq!(t.bg_base, Color32::from_rgb(9, 9, 11));
        assert_eq!(t.bg_surface, Color32::from_rgb(24, 24, 27));
        assert_eq!(t.text_primary, Color32::from_rgb(250, 250, 250));
        assert_eq!(t.density, Density::Default);
        assert_eq!(t.space_md, 16.0);
    }

    #[test]
    fn light_differs_from_dark() {
        let dark = Tokens::dark();
        let light = Tokens::light();
        assert!(!light.dark_mode);
        assert_ne!(dark.bg_base, light.bg_base);
        assert_ne!(dark.text_primary, light.text_primary);
        assert_eq!(dark.space_md, light.space_md);
    }

    #[test]
    fn density_scales_spacing() {
        let compact = Tokens::dark().with_density(Density::Compact);
        let comfort = Tokens::dark().with_density(Density::Comfortable);
        assert_eq!(compact.space_md, 16.0 * 0.8);
        assert_eq!(comfort.space_md, 16.0 * 1.25);
        assert_eq!(compact.density, Density::Compact);
        assert_eq!(comfort.density, Density::Comfortable);
    }
}
