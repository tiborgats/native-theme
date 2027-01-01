//! The Windows settings: light or dark, the accent color and its shades,
//! per-widget fonts from NONCLIENTMETRICSW, accessibility from UISettings and
//! SystemParametersInfoW, icon sizes from GetSystemMetricsForDpi, the
//! scrollbar and border metrics, the caret's blink time from
//! GetCaretBlinkTime and, under high contrast, the GetSysColor colours WinUI
//! 3's HighContrast theme dictionaries draw with, read into
//! [`WindowsSettings`], which the 0.8.0 reader (`reader::windows`)
//! turns into the system's settings. Every system metric is read
//! in logical pixels (see `logical_system_metric`), and the fonts are read at
//! 96 DPI and reported with a `font_dpi` of 96, so their points resolve to
//! logical pixels too (see `LOGICAL_DPI`).
//!
//! # Sources
//!
//! What the reader reads that the user's settings change and a WinRT event
//! reports; the watcher subscribes to each event:
//!
//! - `UISettings.GetColorValue`: the accent colour and its shades, and the
//!   foreground, which tells light from dark (`UISettings::ColorValuesChanged`).
//! - `UISettings.TextScaleFactor`: the text scale
//!   (`UISettings::TextScaleFactorChanged`).
//! - `SPI_GETCLIENTAREAANIMATION`: reduced motion
//!   (`UISettings::AnimationsEnabledChanged`, Windows 10 2004 and later).
//!   No Microsoft page says `UISettings.AnimationsEnabled` is the same
//!   setting; it read the same as `SPI_GETCLIENTAREAANIMATION` on the three
//!   Windows probe images (`docs/platform-facts.md`, `reduce_motion`).
//! - `UISettings.AdvancedEffectsEnabled`: reduced transparency, the
//!   *Transparency effects* setting turned off
//!   (`UISettings::AdvancedEffectsEnabledChanged`, Windows 10 1703 and later,
//!   <https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.advancedeffectsenabled>).
//!
//! # Sources not watched
//!
//! Each but the last is reported by a message Windows sends to top-level
//! windows, which the watcher, without a window, does not receive:
//! `WM_SETTINGCHANGE` with the `SPI_SET*` action in `wParam` for the
//! `SystemParametersInfo` one
//! (<https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-settingchange>)
//! and `WM_SYSCOLORCHANGE`
//! (<https://learn.microsoft.com/en-us/windows/win32/gdi/wm-syscolorchange>).
//!
//! - `SPI_GETNONCLIENTMETRICS`: the fonts.
//! - `SPI_GETHIGHCONTRAST`: high contrast. Its WinRT event,
//!   `AccessibilitySettings::HighContrastChanged`, "never fires" outside UWP:
//!   it relies on the `CoreWindow` to handle `WM_THEMECHANGED`, and a Win32
//!   process has none
//!   (<https://github.com/microsoft/WindowsAppSDK/blob/main/specs/themes/ThemeSettings.md>);
//!   the watcher subscribes to it where Windows accepts the registration
//!   (GitHub's `windows-latest` image refuses it with "Element not found").
//! - `GetSysColor`: the high-contrast colours.
//! - `GetCaretBlinkTime`: the caret's blink time. No message or event
//!   that reports its change was read, and the watcher hears none, so a
//!   change shows at the next read.

#[cfg(all(target_os = "windows", feature = "windows"))]
use ::windows::UI::ViewManagement::{UIColorType, UISettings};
#[cfg(all(target_os = "windows", feature = "windows"))]
use ::windows::Win32::UI::HiDpi::{GetSystemMetricsForDpi, SystemParametersInfoForDpi};
#[cfg(all(target_os = "windows", feature = "windows"))]
use ::windows::Win32::UI::WindowsAndMessaging::{
    GetCaretBlinkTime, NONCLIENTMETRICSW, SM_CXBORDER, SM_CXICON, SM_CXSMICON, SM_CXVSCROLL,
    SM_CYVTHUMB, SPI_GETNONCLIENTMETRICS, SYSTEM_METRICS_INDEX,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW, USER_DEFAULT_SCREEN_DPI,
};

use crate::{Color, FontSize, OsFont, Srgb8};

/// The running Windows version, from the `windows-version` crate's safe
/// `OsVersion::current()` (`RtlGetVersion`), for the generation table:
/// Windows 11 still reports major version 10, and its build tells the
/// generations apart.
#[cfg(all(target_os = "windows", feature = "windows"))]
pub(crate) fn os_version() -> crate::detect::OsVersion {
    let v = ::windows_version::OsVersion::current();
    crate::detect::OsVersion::new(v.major, v.minor, v.build)
}

/// Per-widget fonts extracted from NONCLIENTMETRICSW.
///
/// Windows exposes four named LOGFONTW fields:
/// - `lfMessageFont` -- default UI font (messages, dialogs)
/// - `lfCaptionFont` -- title bar font
/// - `lfMenuFont` -- menu item font
/// - `lfStatusFont` -- status bar and tooltip font
#[derive(Clone, Debug)]
pub(crate) struct AllFonts {
    pub(crate) msg: OsFont,
    pub(crate) caption: OsFont,
    pub(crate) menu: OsFont,
    pub(crate) status: OsFont,
}

/// The GetSysColor colours WinUI 3's HighContrast dictionaries draw with,
/// each the `SystemColor*Color` resource of its index (`COLOR_WINDOW` is
/// `SystemColorWindowColor`; the `windows-11` builder maps them).
///
/// COLORREF format: 0x00BBGGRR (blue in high byte, red in low byte).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SysColors {
    pub(crate) window_bg: Color,
    pub(crate) window_text: Color,
    pub(crate) btn_face: Color,
    pub(crate) btn_text: Color,
    pub(crate) highlight: Color,
    pub(crate) highlight_text: Color,
    pub(crate) hotlight: Color,
    pub(crate) gray_text: Color,
}

/// Accessibility data from UISettings and SystemParametersInfoW.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AccessibilityData {
    pub(crate) text_scaling_factor: Option<f32>,
    pub(crate) high_contrast: Option<bool>,
    pub(crate) reduce_motion: Option<bool>,
    /// `UISettings.AdvancedEffectsEnabled`: the *Transparency effects* setting.
    pub(crate) advanced_effects_enabled: Option<bool>,
}

/// The scrollbar and border metrics, in logical pixels (see
/// `logical_system_metric`): `SM_CXVSCROLL`, `SM_CYVTHUMB` and `SM_CXBORDER`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WidgetSizing {
    pub(crate) scrollbar_width: f32,
    pub(crate) min_thumb_length: f32,
    pub(crate) border_width: f32,
}

/// Everything the reader reads, each as read: what the 0.8.0 reader builds
/// its snapshot from
/// (`reader::windows`).
#[derive(Clone, Debug)]
pub(crate) struct WindowsSettings {
    /// `UIColorType::Accent`.
    pub(crate) accent: Color,
    /// `UIColorType::Foreground`, which tells light from dark ([`is_dark_mode`]).
    pub(crate) foreground: Color,
    /// `[AccentDark1, AccentDark2, AccentDark3, AccentLight1, AccentLight2,
    /// AccentLight3]`, each `None` where its read failed.
    pub(crate) accent_shades: [Option<Color>; 6],
    /// The four `NONCLIENTMETRICSW` fonts.
    pub(crate) fonts: AllFonts,
    /// The scrollbar and border metrics.
    pub(crate) sizing: WidgetSizing,
    /// `SM_CXSMICON` and `SM_CXICON`.
    pub(crate) icon_sizes: Option<(f32, f32)>,
    /// The accessibility settings.
    pub(crate) accessibility: Option<AccessibilityData>,
    /// The high-contrast colours, read only under high contrast.
    pub(crate) sys_colors: Option<SysColors>,
    /// What `GetCaretBlinkTime` returned ([`caret_blink`]).
    pub(crate) caret_blink_time: u32,
}

/// Convert a `windows::UI::Color` to a [`Color`], each 8-bit channel as read.
#[cfg(all(target_os = "windows", feature = "windows"))]
pub(crate) fn win_color_to_rgba(c: ::windows::UI::Color) -> Color {
    Color::from_srgb8(c.R, c.G, c.B, c.A)
}

/// Detect dark mode from the system foreground color luminance.
///
/// Uses BT.601 luminance coefficients. A light foreground (luminance > 128)
/// indicates a dark background, i.e., dark mode.
pub(crate) fn is_dark_mode(fg: &Srgb8) -> bool {
    let luma = 0.299 * (fg.r as f32) + 0.587 * (fg.g as f32) + 0.114 * (fg.b as f32);
    luma > 128.0
}

/// Read accent shade colors from UISettings with graceful per-shade fallback.
///
/// Returns `[AccentDark1, AccentDark2, AccentDark3, AccentLight1, AccentLight2, AccentLight3]`.
/// Each shade is individually wrapped in `.ok()` so a failure on one shade does not
/// prevent reading the others (PLAT-05 graceful fallback).
#[cfg(all(target_os = "windows", feature = "windows"))]
fn read_accent_shades(settings: &UISettings) -> [Option<Color>; 6] {
    let variants = [
        UIColorType::AccentDark1,
        UIColorType::AccentDark2,
        UIColorType::AccentDark3,
        UIColorType::AccentLight1,
        UIColorType::AccentLight2,
        UIColorType::AccentLight3,
    ];
    variants.map(|ct| settings.GetColorValue(ct).ok().map(win_color_to_rgba))
}

/// The reader's `font_dpi`: 96, `USER_DEFAULT_SCREEN_DPI` (100 % scaling).
///
/// The model's sizes are logical pixels, and WinUI's effective pixels are
/// logical pixels, at 96 per inch: a point is 96/72 of them at any display
/// scale. The fonts are read at this DPI too, so their points are the
/// unscaled ones.
pub(crate) const LOGICAL_DPI: u32 = 96;

/// Convert a LOGFONTW read at [`LOGICAL_DPI`] to an [`OsFont`].
///
/// Extracts font family from `lfFaceName` (null-terminated UTF-16),
/// size in points from `abs(lfHeight) * 72 / 96`, and weight from `lfWeight`
/// (already CSS 100-900 scale, clamped), with `FW_DONTCARE` (0) no weight.
#[cfg(all(target_os = "windows", feature = "windows"))]
fn logfont_to_fontspec(lf: &::windows::Win32::Graphics::Gdi::LOGFONTW) -> OsFont {
    logfont_to_fontspec_raw(&lf.lfFaceName, lf.lfHeight, lf.lfWeight)
}

/// Testable core of logfont_to_fontspec: takes raw field values.
fn logfont_to_fontspec_raw(face_name: &[u16; 32], lf_height: i32, lf_weight: i32) -> OsFont {
    // Truncate at the NUL terminator without panic-prone slicing: `slice::split`
    // on the sentinel yields the pre-NUL prefix as its first item, fallback to
    // the full name if there is no NUL (per LOGFONTW's 32-char fixed buffer).
    let trimmed = face_name.split(|&c| c == 0).next().unwrap_or(face_name);
    let family = String::from_utf16_lossy(trimmed);
    let points = lf_height.unsigned_abs() as f32 * 72.0 / LOGICAL_DPI as f32;
    // FW_DONTCARE is 0 (windows 0.62.2 Win32/Graphics/Gdi/mod.rs:4998): the
    // default weight, which the preset states.
    let weight = (lf_weight > 0).then(|| lf_weight.clamp(100, 900) as u16);
    OsFont::new(
        Some(family.into()),
        Some(FontSize::Pt(points)),
        weight,
        None,
        None,
    )
}

/// Read all system fonts from NONCLIENTMETRICSW (WIN-01), at [`LOGICAL_DPI`].
///
/// Extracts lfMessageFont, lfCaptionFont, lfMenuFont, and lfStatusFont
/// as [`OsFont`] values. `SystemParametersInfoForDpi` at 96 DPI gives the
/// unscaled fonts; `SystemParametersInfoW` in a DPI-aware process would give
/// them at the system DPI. Returns default fonts if the system call fails.
#[cfg(all(target_os = "windows", feature = "windows"))]
#[allow(unsafe_code)]
fn read_all_system_fonts() -> AllFonts {
    let mut ncm = NONCLIENTMETRICSW {
        cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };

    // SAFETY: `ncm` is a live NONCLIENTMETRICSW whose `cbSize` is its size, as
    // SPI_GETNONCLIENTMETRICS requires of `uiParam`, and `pvParam` points to it; the
    // DPI is passed explicitly, so no process awareness is read
    // (https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfofordpi).
    let success = unsafe {
        SystemParametersInfoForDpi(
            SPI_GETNONCLIENTMETRICS.0,
            ncm.cbSize,
            Some(&mut ncm as *mut _ as *mut _),
            0,
            USER_DEFAULT_SCREEN_DPI,
        )
    };

    if success.is_ok() {
        AllFonts {
            msg: logfont_to_fontspec(&ncm.lfMessageFont),
            caption: logfont_to_fontspec(&ncm.lfCaptionFont),
            menu: logfont_to_fontspec(&ncm.lfMenuFont),
            status: logfont_to_fontspec(&ncm.lfStatusFont),
        }
    } else {
        AllFonts {
            msg: OsFont::default(),
            caption: OsFont::default(),
            menu: OsFont::default(),
            status: OsFont::default(),
        }
    }
}

/// The family of the system's own UI font, `lfMessageFont`
/// ([`read_all_system_fonts`]); `None` where the system call fails.
#[cfg(all(target_os = "windows", feature = "windows", feature = "system-fonts"))]
pub(crate) fn message_font_family() -> Option<String> {
    read_all_system_fonts()
        .msg
        .family
        .map(|family| family.to_string())
}

/// Read a system metric in logical pixels, the unit of every length in the
/// model.
///
/// `GetSystemMetricsForDpi` scales a metric to the DPI it is given. At
/// `USER_DEFAULT_SCREEN_DPI` (96, 100 % scaling) that is the unscaled metric,
/// in logical pixels; at the system DPI of a DPI-aware process it would be
/// device pixels (26 instead of 17 for `SM_CXVSCROLL` at 150 %).
#[cfg(all(target_os = "windows", feature = "windows"))]
#[allow(unsafe_code)]
fn logical_system_metric(index: SYSTEM_METRICS_INDEX) -> f32 {
    // SAFETY: GetSystemMetricsForDpi takes the index and the DPI by value, with
    // no pointer; 96 is a valid DPI and an unknown index returns 0
    // (https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getsystemmetricsfordpi).
    unsafe { GetSystemMetricsForDpi(index, USER_DEFAULT_SCREEN_DPI) as f32 }
}

/// Read the scrollbar and border metrics, in logical pixels.
///
/// `SM_CXBORDER` is the Windows source of `layout.border_width`
/// (`docs/platform-facts.md:1118`). The focus ring's width is not read:
/// `SM_CXFOCUSBORDER` is 1, and WinUI 3 draws a 2 px ring, which the preset
/// states.
#[cfg(all(target_os = "windows", feature = "windows"))]
fn read_widget_sizing() -> WidgetSizing {
    WidgetSizing {
        scrollbar_width: logical_system_metric(SM_CXVSCROLL),
        min_thumb_length: logical_system_metric(SM_CYVTHUMB),
        border_width: logical_system_metric(SM_CXBORDER),
    }
}

/// The scrollbar and border metrics at 96 DPI (non-Windows testable version).
#[cfg(not(all(target_os = "windows", feature = "windows")))]
fn read_widget_sizing() -> WidgetSizing {
    WidgetSizing {
        scrollbar_width: 17.0,
        // SM_CYVTHUMB at 96 DPI on the OS probe's three Windows images (platform-facts.md:386)
        min_thumb_length: 17.0,
        border_width: 1.0, // SM_CXBORDER default, platform-facts.md:382
    }
}

/// Convert a Win32 COLORREF (0x00BBGGRR) to an opaque [`Color`].
///
/// COLORREF stores colors as blue in the high byte, red in the low byte.
/// This is the inverse of typical RGB ordering.
pub(crate) fn colorref_to_rgba(c: u32) -> Color {
    let r = (c & 0xFF) as u8;
    let g = ((c >> 8) & 0xFF) as u8;
    let b = ((c >> 16) & 0xFF) as u8;
    Color::from_srgb8(r, g, b, 255)
}

/// Read the GetSysColor colours WinUI 3's HighContrast dictionaries use.
#[cfg(all(target_os = "windows", feature = "windows"))]
#[allow(unsafe_code)]
fn read_sys_colors() -> SysColors {
    use ::windows::Win32::Graphics::Gdi::*;

    fn sys_color(index: SYS_COLOR_INDEX) -> Color {
        // SAFETY: GetSysColor takes a colour index by value and touches no
        // memory of the caller's.
        let c = unsafe { GetSysColor(index) };
        colorref_to_rgba(c)
    }

    SysColors {
        window_bg: sys_color(COLOR_WINDOW),
        window_text: sys_color(COLOR_WINDOWTEXT),
        btn_face: sys_color(COLOR_BTNFACE),
        btn_text: sys_color(COLOR_BTNTEXT),
        highlight: sys_color(COLOR_HIGHLIGHT),
        highlight_text: sys_color(COLOR_HIGHLIGHTTEXT),
        hotlight: sys_color(COLOR_HOTLIGHT),
        gray_text: sys_color(COLOR_GRAYTEXT),
    }
}

/// Read accessibility settings (WIN-04).
#[cfg(all(target_os = "windows", feature = "windows"))]
#[allow(unsafe_code)]
fn read_accessibility(settings: &UISettings) -> AccessibilityData {
    // TextScaleFactor from UISettings
    let text_scaling_factor = settings.TextScaleFactor().ok().map(|f| f as f32);

    // SPI_GETHIGHCONTRAST
    let high_contrast = {
        use ::windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
        use ::windows::Win32::UI::WindowsAndMessaging::*;
        let mut hc = HIGHCONTRASTW {
            cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        // SAFETY: `hc` is a live HIGHCONTRASTW whose `cbSize` is its size, as
        // SPI_GETHIGHCONTRAST requires of `uiParam`, and `pvParam` points to it; only
        // `dwFlags` is read afterwards
        // (https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow).
        let success = unsafe {
            SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                hc.cbSize,
                Some(&mut hc as *mut _ as *mut _),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        if success.is_ok() {
            Some(hc.dwFlags.contains(HCF_HIGHCONTRASTON))
        } else {
            None
        }
    };

    AccessibilityData {
        text_scaling_factor,
        high_contrast,
        reduce_motion: read_reduce_motion(),
        advanced_effects_enabled: settings.AdvancedEffectsEnabled().ok(),
    }
}

/// Whether the user asks for reduced motion: client-area animations are off
/// (`SPI_GETCLIENTAREAANIMATION`), as the reader reads it, for
/// [`crate::detect::detect_reduced_motion`]; `None` when the call fails.
#[cfg(all(target_os = "windows", feature = "windows"))]
#[allow(unsafe_code)]
pub(crate) fn read_reduce_motion() -> Option<bool> {
    use ::windows::Win32::UI::WindowsAndMessaging::SPI_GETCLIENTAREAANIMATION;
    let mut animation_enabled = ::windows::core::BOOL(1);
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL through `pvParam`,
    // which points to `animation_enabled`, a live BOOL for the whole call.
    let success = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut animation_enabled as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    success.is_ok().then(|| !animation_enabled.as_bool())
}

/// Read icon sizes from GetSystemMetricsForDpi, in logical pixels (WIN-05).
#[cfg(all(target_os = "windows", feature = "windows"))]
fn read_icon_sizes() -> (f32, f32) {
    (
        logical_system_metric(SM_CXSMICON),
        logical_system_metric(SM_CXICON),
    )
}

/// What `GetCaretBlinkTime` returns where it fails: 0
/// (<https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getcaretblinktime>).
pub(crate) const CARET_BLINK_FAILED: u32 = 0;

/// What `GetCaretBlinkTime` returns where the caret does not blink: Win32's
/// `INFINITE`, 4294967295
/// (<https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getcaretblinktime>).
pub(crate) const CARET_BLINK_NONE: u32 = 4_294_967_295;

/// The caret's blink the `time` `GetCaretBlinkTime` returned states:
/// [`CARET_BLINK_FAILED`] states nothing, and the preset's blink applies;
/// [`CARET_BLINK_NONE`] states a caret that does not blink
/// (`caret_blink_off_ms` 0 alone); any other value states both durations, as
/// WinUI shows and hides the caret one blink time each (microsoft-ui-xaml
/// 2.5.1 `src/dxaml/xcp/core/text/TextBox/TextBoxHelpers.cpp:55-89`). No
/// time-out is written. The settings returned state the caret's fields and
/// nothing else. The watcher is not told of a change of the blink time: it
/// shows at the next read.
pub(crate) fn caret_blink(time: u32) -> crate::SystemOverrides {
    let mut caret = crate::SystemOverrides::default();
    match time {
        CARET_BLINK_FAILED => {}
        CARET_BLINK_NONE => caret.caret_blink_off_ms = Some(0),
        _ => {
            caret.caret_blink_on_ms = Some(time);
            caret.caret_blink_off_ms = Some(time);
        }
    }
    caret
}

/// Read every setting the reader reads ([`WindowsSettings`]): what the
/// 0.8.0 reader builds its snapshot from (`reader::windows::read`).
///
/// Returns `Error::ReaderFailed` if UISettings cannot be created, or the
/// accent or the foreground cannot be read.
#[cfg(all(target_os = "windows", feature = "windows"))]
pub(crate) fn read_windows_settings() -> crate::Result<WindowsSettings> {
    let settings = UISettings::new().map_err(|e| crate::Error::ReaderFailed {
        reader: crate::reader_names::WINDOWS,
        message: format!("UISettings unavailable: {e}"),
    })?;

    let accent = settings
        .GetColorValue(UIColorType::Accent)
        .map(win_color_to_rgba)
        .map_err(|e| crate::Error::ReaderFailed {
            reader: crate::reader_names::WINDOWS,
            message: format!("GetColorValue(Accent) failed: {e}"),
        })?;
    let fg = settings
        .GetColorValue(UIColorType::Foreground)
        .map(win_color_to_rgba)
        .map_err(|e| crate::Error::ReaderFailed {
            reader: crate::reader_names::WINDOWS,
            message: format!("GetColorValue(Foreground) failed: {e}"),
        })?;

    let accent_shades = read_accent_shades(&settings);
    let fonts = read_all_system_fonts();
    let (small, large) = read_icon_sizes();
    let accessibility = read_accessibility(&settings);
    let sys_colors = (accessibility.high_contrast == Some(true)).then(read_sys_colors);

    Ok(WindowsSettings {
        accent,
        foreground: fg,
        accent_shades,
        fonts,
        sizing: read_widget_sizing(),
        icon_sizes: Some((small, large)),
        accessibility: Some(accessibility),
        sys_colors,
        caret_blink_time: read_caret_blink_time(),
    })
}

/// Read the caret's blink time, in milliseconds, with `GetCaretBlinkTime`:
/// [`CARET_BLINK_NONE`] (`INFINITE`) where the caret does not blink and
/// [`CARET_BLINK_FAILED`] (0) where the call fails, which [`caret_blink`]
/// maps.
#[cfg(all(target_os = "windows", feature = "windows"))]
#[allow(unsafe_code)]
pub(crate) fn read_caret_blink_time() -> u32 {
    // SAFETY: GetCaretBlinkTime takes no argument, and Microsoft's page states
    // no precondition for it
    // (https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getcaretblinktime).
    unsafe { GetCaretBlinkTime() }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    // === caret blink tests ===

    /// What `caret_blink` states of `time`.
    fn blink_from_time(time: u32) -> (Option<u32>, Option<u32>, Option<u32>) {
        let caret = caret_blink(time);
        (
            caret.caret_blink_on_ms,
            caret.caret_blink_off_ms,
            caret.caret_blink_timeout_ms,
        )
    }

    #[test]
    fn a_blink_time_states_both_durations() {
        assert_eq!(blink_from_time(530), (Some(530), Some(530), None));
    }

    #[test]
    fn the_no_blink_value_states_no_blink() {
        assert_eq!(blink_from_time(CARET_BLINK_NONE), (None, Some(0), None));
    }

    #[test]
    fn a_failed_read_keeps_the_presets() {
        assert_eq!(blink_from_time(CARET_BLINK_FAILED), (None, None, None));
    }

    // === is_dark_mode tests ===

    #[test]
    fn is_dark_mode_white_foreground_returns_true() {
        let fg = Color::from_srgb8(255, 255, 255, 255).into();
        assert!(is_dark_mode(&fg));
    }

    #[test]
    fn is_dark_mode_black_foreground_returns_false() {
        let fg = Color::from_srgb8(0, 0, 0, 255).into();
        assert!(!is_dark_mode(&fg));
    }

    #[test]
    fn is_dark_mode_mid_gray_boundary_returns_false() {
        let fg = Color::from_srgb8(128, 128, 128, 255).into();
        assert!(!is_dark_mode(&fg));
    }

    // === logfont_to_fontspec_raw tests ===

    #[test]
    fn logfont_to_fontspec_extracts_family_size_weight() {
        // "Segoe UI" in UTF-16 + null terminator
        let mut face: [u16; 32] = [0; 32];
        for (i, ch) in "Segoe UI".encode_utf16().enumerate() {
            face[i] = ch;
        }
        let fs = logfont_to_fontspec_raw(&face, -16, 400);
        assert_eq!(fs.family.as_deref(), Some("Segoe UI"));
        assert_eq!(fs.size, Some(FontSize::Pt(12.0))); // abs(16) * 72 / 96 = 12
        assert_eq!(fs.weight, Some(400));
    }

    #[test]
    fn logfont_to_fontspec_bold_weight_700() {
        let face: [u16; 32] = [0; 32];
        let fs = logfont_to_fontspec_raw(&face, -16, 700);
        assert_eq!(fs.weight, Some(700));
    }

    #[test]
    fn logfont_to_fontspec_weight_clamped_to_range() {
        let face: [u16; 32] = [0; 32];
        // Weight below 100 gets clamped
        let fs = logfont_to_fontspec_raw(&face, -16, 50);
        assert_eq!(fs.weight, Some(100));
        // Weight above 900 gets clamped
        let fs = logfont_to_fontspec_raw(&face, -16, 1000);
        assert_eq!(fs.weight, Some(900));
    }

    /// `FW_DONTCARE` (0) states no weight, so the preset's stands.
    #[test]
    fn logfont_to_fontspec_weight_dontcare_is_no_weight() {
        let face: [u16; 32] = [0; 32];
        let fs = logfont_to_fontspec_raw(&face, -16, 0);
        assert_eq!(fs.weight, None);
        let fs = logfont_to_fontspec_raw(&face, -16, -400);
        assert_eq!(fs.weight, None);
    }

    // === colorref_to_rgba tests ===

    #[test]
    fn colorref_to_rgba_correct_rgb_extraction() {
        // COLORREF 0x00BBGGRR: blue=0xAA, green=0xBB, red=0xCC
        let rgba = colorref_to_rgba(0x00AABBCC);
        // Red, green, blue as the low, middle and high byte; opaque.
        assert_eq!(rgba.to_srgb8(), [0xCC, 0xBB, 0xAA, 255]);
    }

    #[test]
    fn colorref_to_rgba_black() {
        let rgba = colorref_to_rgba(0x00000000);
        assert_eq!(rgba, Color::from_srgb8(0, 0, 0, 255));
    }

    #[test]
    fn colorref_to_rgba_white() {
        let rgba = colorref_to_rgba(0x00FFFFFF);
        assert_eq!(rgba, Color::from_srgb8(255, 255, 255, 255));
    }

    // === Logical system metrics ===

    /// The model states lengths in logical pixels. `GetSystemMetricsForDpi`
    /// at 96 DPI (100 % scaling) is the unscaled metric; at the system DPI it
    /// would be device pixels, twice as large at 200 % scaling.
    #[cfg(all(target_os = "windows", feature = "windows"))]
    #[allow(unsafe_code)]
    #[test]
    fn system_metrics_are_logical_at_any_system_dpi() {
        let at_96 =
            |index| unsafe { GetSystemMetricsForDpi(index, USER_DEFAULT_SCREEN_DPI) } as f32;

        // A per-monitor-aware process is told the real system DPI; an unaware
        // one is told 96 and would pass whatever the reader does.
        //
        // The awareness is the process's, so it holds for every test in this
        // binary from here on, and it cannot be undone. No other test depends
        // on it: the reader asks for its metrics and fonts at an explicit
        // 96 DPI (`GetSystemMetricsForDpi`, `SystemParametersInfoForDpi`),
        // which awareness does not change, its `SystemParametersInfoW` calls
        // read accessibility flags, which have no size, and the icon tests in
        // `winicons.rs` check that an icon loads, not its pixel size.
        let _ = unsafe {
            ::windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
                ::windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
            )
        };

        let sizing = read_widget_sizing();
        assert_eq!(sizing.scrollbar_width, at_96(SM_CXVSCROLL));
        assert_eq!(sizing.min_thumb_length, at_96(SM_CYVTHUMB));
        assert_eq!(sizing.border_width, at_96(SM_CXBORDER));

        let (small, large) = read_icon_sizes();
        assert_eq!(small, at_96(SM_CXSMICON));
        assert_eq!(large, at_96(SM_CXICON));
    }

    /// The fonts' point sizes resolve, at the reader's `font_dpi`, to logical
    /// pixels: the message font's `lfHeight` at 96 DPI (100 % scaling). At the
    /// system DPI they would be device pixels, 1.5 times as large at 150 %.
    #[cfg(all(target_os = "windows", feature = "windows"))]
    #[allow(unsafe_code)]
    #[test]
    fn fonts_resolve_to_logical_pixels_at_any_system_dpi() {
        // Per-monitor aware, as in `system_metrics_are_logical_at_any_system_dpi`,
        // which says why setting it for the whole test binary is safe.
        let _ = unsafe {
            ::windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
                ::windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
            )
        };
        let mut ncm = NONCLIENTMETRICSW {
            cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
            ..Default::default()
        };
        unsafe {
            ::windows::Win32::UI::HiDpi::SystemParametersInfoForDpi(
                SPI_GETNONCLIENTMETRICS.0,
                ncm.cbSize,
                Some(&mut ncm as *mut _ as *mut _),
                0,
                USER_DEFAULT_SCREEN_DPI,
            )
        }
        .unwrap();
        let logical = ncm.lfMessageFont.lfHeight.unsigned_abs() as f32;
        assert!(logical > 0.0, "no message font at 96 DPI");
        assert_eq!(LOGICAL_DPI, USER_DEFAULT_SCREEN_DPI);

        // The 0.8.0 reader states the fonts at `font_dpi` LOGICAL_DPI
        // (`reader::windows::snapshot_from_settings`).
        let font_dpi = LOGICAL_DPI as f32;
        let size = read_all_system_fonts()
            .msg
            .size
            .map(|size| size.to_logical_px(font_dpi));
        assert!(size.is_some(), "the message font has no size");
        let size = size.unwrap_or_default();
        assert!(
            (size - logical).abs() < 1e-3,
            "message font resolves to {size}px at font_dpi {font_dpi}; logical is {logical}px"
        );
    }
}
