//! Lucide icon glyph constants.
//!
//! Codepoints are verified against `codepoints.json` from the Lucide 1.98.0
//! font release (`lucide-font-1.98.0.zip`). Render these glyphs with the
//! `"icons"` named font family installed by [`crate::theme::install_fonts`].

/// Microphone icon.
pub const MIC: &str = "\u{e118}";
/// X / close icon.
pub const CLOSE: &str = "\u{e1b2}";
/// Magnifying glass / search icon.
pub const SEARCH: &str = "\u{e151}";
/// Command key / command palette icon.
pub const COMMAND: &str = "\u{e09a}";
/// Plus icon.
pub const PLUS: &str = "\u{e13d}";
/// Check icon.
pub const CHECK: &str = "\u{e06c}";
/// Circle with exclamation mark.
pub const CIRCLE_ALERT: &str = "\u{e077}";
/// Info icon.
pub const INFO: &str = "\u{e0f9}";
/// Triangle alert icon.
pub const TRIANGLE_ALERT: &str = "\u{e193}";
/// Radio / broadcast icon.
pub const RADIO: &str = "\u{e142}";
/// Settings gear icon.
pub const SETTINGS: &str = "\u{e154}";
/// Monitor / screen icon.
pub const MONITOR: &str = "\u{e11d}";
/// Download icon.
pub const DOWNLOAD: &str = "\u{e0b2}";
/// Trash icon.
pub const TRASH: &str = "\u{e18e}";
/// File text icon.
pub const FILE_TEXT: &str = "\u{e0cc}";
/// Sparkles icon.
pub const SPARKLES: &str = "\u{e412}";
/// Play icon.
pub const PLAY: &str = "\u{e13c}";
/// Pause icon.
pub const PAUSE: &str = "\u{e12e}";
/// Copy icon.
pub const COPY: &str = "\u{e09e}";
/// Edit / pencil icon.
pub const EDIT: &str = "\u{e172}";
/// Refresh icon.
pub const REFRESH: &str = "\u{e145}";
/// Circle with center dot.
pub const CIRCLE_DOT: &str = "\u{e345}";
/// Activity / waveform icon.
pub const ACTIVITY: &str = "\u{e038}";
/// Chevron down icon.
pub const CHEVRON_DOWN: &str = "\u{e06d}";
/// Chevron right icon.
pub const CHEVRON_RIGHT: &str = "\u{e06f}";
/// Folder icon.
pub const FOLDER: &str = "\u{e0d7}";
/// Panel left icon.
pub const PANEL_LEFT: &str = "\u{e12a}";
/// Keyboard icon.
pub const KEYBOARD: &str = "\u{e284}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_icon_glyphs_are_in_pua_range() {
        let all = [
            MIC,
            CLOSE,
            SEARCH,
            COMMAND,
            PLUS,
            CHECK,
            CIRCLE_ALERT,
            INFO,
            TRIANGLE_ALERT,
            RADIO,
            SETTINGS,
            MONITOR,
            DOWNLOAD,
            TRASH,
            FILE_TEXT,
            SPARKLES,
            PLAY,
            PAUSE,
            COPY,
            EDIT,
            REFRESH,
            CIRCLE_DOT,
            ACTIVITY,
            CHEVRON_DOWN,
            CHEVRON_RIGHT,
            FOLDER,
            PANEL_LEFT,
            KEYBOARD,
        ];
        for glyph in all {
            let ch = glyph.chars().next().expect("icon glyph is non-empty");
            assert_eq!(glyph.chars().count(), 1, "icon glyph must be a single char");
            assert!((ch as u32) >= 0xe000, "icon glyph must be in the PUA range");
        }
    }
}
