//! Optional native OS vibrancy helpers, enabled by the `vibrancy` feature.
//!
//! Wraps [`window_vibrancy`] so applications can enable Windows Mica/Acrylic/blur
//! or macOS `NSVisualEffectView` through a single cross-platform enum.
//!
//! `eframe::Frame` and `eframe::CreationContext` implement
//! [`raw_window_handle::HasWindowHandle`], so they can be passed directly.
//!
//! ```ignore
//! // Inside eframe::CreationContext setup, once per window:
//! egui_next::vibrancy::apply(&cc, VibrancyEffect::Mica, Some(true))?;
//! ```

use raw_window_handle::HasWindowHandle;

/// Native backdrop effect to apply to a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VibrancyEffect {
    /// Windows blur-behind effect.
    Blur,
    /// Windows Acrylic effect.
    Acrylic,
    /// Windows 11 Mica effect.
    Mica,
    /// Windows 11 tabbed Mica effect.
    Tabbed,
    /// macOS `NSVisualEffectView` vibrancy.
    MacosVibrancy,
}

/// Applies a native backdrop effect to `window`.
///
/// `dark` is used by Mica/Tabbed (and ignored by the other effects); `None`
/// follows the system preference.
pub fn apply(
    window: impl HasWindowHandle,
    effect: VibrancyEffect,
    dark: Option<bool>,
) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        match effect {
            VibrancyEffect::Blur => window_vibrancy::apply_blur(window, None),
            VibrancyEffect::Acrylic => window_vibrancy::apply_acrylic(window, None),
            VibrancyEffect::Mica => window_vibrancy::apply_mica(window, dark),
            VibrancyEffect::Tabbed => window_vibrancy::apply_tabbed(window, dark),
            VibrancyEffect::MacosVibrancy => {
                return Err("Window vibrancy effect is only supported on macOS".to_owned());
            }
        }
        .map_err(|err| err.to_string())
    }

    #[cfg(target_os = "macos")]
    {
        let _ = dark;
        match effect {
            VibrancyEffect::MacosVibrancy => window_vibrancy::apply_vibrancy(
                window,
                window_vibrancy::NSVisualEffectMaterial::Sidebar,
                Some(window_vibrancy::NSVisualEffectState::Active),
                None,
            ),
            _ => Err(window_vibrancy::Error::UnsupportedPlatform(
                "This window vibrancy effect is only supported on Windows",
            )),
        }
        .map_err(|err| err.to_string())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = (window, effect, dark);
        Err("Native vibrancy is only supported on Windows and macOS".to_owned())
    }
}

/// Clears a previously applied native backdrop effect from `window`.
pub fn clear(window: impl HasWindowHandle, effect: VibrancyEffect) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        match effect {
            VibrancyEffect::Blur => window_vibrancy::clear_blur(window),
            VibrancyEffect::Acrylic => window_vibrancy::clear_acrylic(window),
            VibrancyEffect::Mica => window_vibrancy::clear_mica(window),
            VibrancyEffect::Tabbed => window_vibrancy::clear_tabbed(window),
            VibrancyEffect::MacosVibrancy => {
                return Err("Window vibrancy effect is only supported on macOS".to_owned());
            }
        }
        .map_err(|err| err.to_string())
    }

    #[cfg(target_os = "macos")]
    {
        match effect {
            VibrancyEffect::MacosVibrancy => window_vibrancy::clear_vibrancy(window)
                .map(|_| ())
                .map_err(|err| err.to_string()),
            _ => Err("This window vibrancy effect is only supported on Windows".to_owned()),
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = (window, effect);
        Err("Native vibrancy is only supported on Windows and macOS".to_owned())
    }
}
