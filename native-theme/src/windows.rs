//! The Windows settings: light or dark, the accent color and its shades, the
//! family WinUI draws text in ([`ui_font_family`]), accessibility from
//! UISettings and SystemParametersInfoW, whether scroll bars hide, the
//! settings no event reports ([`UnwatchedWindowsSettings`]) and, under high
//! contrast, the GetSysColor colours WinUI 3's HighContrast theme
//! dictionaries draw with, read into [`WindowsSettings`], which the 0.8.0
//! reader (`reader::windows`) turns into the system's settings. Every system
//! metric is read in logical pixels (see `logical_system_metric`). Besides
//! the reads, [`set_title_bar_scheme`] gives a window's title bar a scheme.
//!
//! # Sources
//!
//! What the reader reads that the user's settings change and a WinRT event
//! reports; the watcher subscribes to each event:
//!
//! - `UISettings.GetColorValue`: the accent colour and its shades, and the
//!   foreground, which tells light from dark (`UISettings::ColorValuesChanged`).
//! - `UISettings.TextScaleFactor`: the text scale
//!   (`UISettings::TextScaleFactorChanged`). That event did not come within
//!   120 s after a script had written the setting to the registry and sent
//!   `WM_SETTINGCHANGE` (GitHub's Windows Server 2025 image, run 53284239913).
//!   Windows' own Settings app may send it; that was not tried. So the setting
//!   is one of [`UnwatchedWindowsSettings`] too.
//! - `UISettings.AdvancedEffectsEnabled`: reduced transparency, the
//!   *Transparency effects* setting turned off
//!   (`UISettings::AdvancedEffectsEnabledChanged`, Windows 10 1703 and later,
//!   <https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.advancedeffectsenabled>).
//! - `UISettings.AutoHideScrollBars`: whether scroll bars hide
//!   (`UISettings::AutoHideScrollBarsChanged`). Its event did not come in that
//!   run either, so what the text scale's entry says holds of it.
//! - `SPI_GETHIGHCONTRAST`: high contrast. Its own event,
//!   `AccessibilitySettings::HighContrastChanged`, "never fires" outside UWP:
//!   it relies on the `CoreWindow` to handle `WM_THEMECHANGED`, and a Win32
//!   process has none
//!   (<https://github.com/microsoft/WindowsAppSDK/blob/main/specs/themes/ThemeSettings.md>).
//!   A contrast theme changes the system's colours, and the watcher was
//!   called back for it on both images measured (row W-100 of the 0.8.3
//!   facts' `measured/windows-rows.md`), for `ColorValuesChanged` by
//!   inference: the run did not record which event came.
//! - `GetSysColor`: the high-contrast colours, as high contrast.
//!
//! # Sources not watched
//!
//! What the reader reads that the user's settings change and no event is
//! known to report: with the text scale and the hiding of scroll bars, the
//! fields of [`UnwatchedWindowsSettings`]. An application compares them at
//! each activation of a window of its own (`watch::UnwatchedSettings`).
//!
//! - `SPI_GETCLIENTAREAANIMATION`: reduced motion. Windows announces the
//!   switch to top-level windows, and the watcher has none. The watcher
//!   subscribes to `UISettings::AnimationsEnabledChanged` where Windows has
//!   it (Windows 10 2004 and later), but in an unpackaged process the event
//!   did not come on either image measured (row W-100).
//! - `GetCaretBlinkTime` and `SM_CARETBLINKINGENABLED`: the caret's blink.
//!   Windows announces a change of the time to nobody (row W-100).
//! - `UISettings.MouseHoverTime`, `UISettings.DoubleClickTime`, `SM_CXDRAG`,
//!   `SM_CXDOUBLECLK`, `SM_CXBORDER`, `SM_CXSMICON` and `SM_CXICON`.
//! - `HKCU\Software\Microsoft\Windows\DWM` `ColorPrevalence`: the accent on
//!   title bars.
//! - `HKCU\Control Panel\Desktop` `MenuShowDelay`: a submenu's delay.
//! - `ApplicationLanguages.Languages`: the language the family follows.

#[cfg(all(target_os = "windows", feature = "windows"))]
use ::windows::UI::ViewManagement::{UIColorType, UISettings};
#[cfg(all(target_os = "windows", feature = "windows"))]
use ::windows::Win32::UI::HiDpi::GetSystemMetricsForDpi;
#[cfg(all(target_os = "windows", feature = "windows"))]
use ::windows::Win32::UI::WindowsAndMessaging::{
    GetCaretBlinkTime, SM_CARETBLINKINGENABLED, SM_CXBORDER, SM_CXDOUBLECLK, SM_CXDRAG, SM_CXICON,
    SM_CXSMICON, SYSTEM_METRICS_INDEX, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    USER_DEFAULT_SCREEN_DPI,
};

use crate::{Color, Scheme, Srgb8};

/// The running Windows version, from the `windows-version` crate's safe
/// `OsVersion::current()` (`RtlGetVersion`), for the generation table:
/// Windows 11 still reports major version 10, and its build tells the
/// generations apart.
#[cfg(all(target_os = "windows", feature = "windows"))]
pub(crate) fn os_version() -> crate::detect::OsVersion {
    let v = ::windows_version::OsVersion::current();
    crate::detect::OsVersion::new(v.major, v.minor, v.build)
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
    pub(crate) high_contrast: Option<bool>,
    /// `UISettings.AdvancedEffectsEnabled`: the *Transparency effects* setting.
    pub(crate) advanced_effects_enabled: Option<bool>,
}

/// The settings the reader reads that no event reports, or none that is
/// known to come (the module's "Sources not watched", and
/// `UISettings.TextScaleFactor` and `UISettings.AutoHideScrollBars`), each as
/// read: the reader takes them from here alone, and
/// `watch::UnwatchedSettings` holds the same value, so that a setting the one
/// follows the other compares.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UnwatchedWindowsSettings {
    /// Client-area animations are off ([`read_reduce_motion`]).
    pub(crate) reduce_motion: Option<bool>,
    /// `UISettings.TextScaleFactor`; `None` where the call fails.
    pub(crate) text_scaling_factor: Option<f32>,
    /// `UISettings.AutoHideScrollBars`, or the error's text.
    pub(crate) auto_hide_scroll_bars: Result<bool, String>,
    /// `SM_CARETBLINKINGENABLED`; a failed call answers 0, which cannot be
    /// told from the switch off.
    pub(crate) caret_blinking: bool,
    /// What `GetCaretBlinkTime` returned ([`caret_blink`]).
    pub(crate) caret_blink_time: u32,
    /// `UISettings.MouseHoverTime`, in milliseconds, or the error's text.
    pub(crate) hover_time: Result<u32, String>,
    /// `UISettings.DoubleClickTime`, in milliseconds, or the error's text.
    pub(crate) double_click_time: Result<u32, String>,
    /// `SM_CXDRAG`, in logical pixels; 0 where the call fails.
    pub(crate) drag_distance: f32,
    /// `SM_CXDOUBLECLK`, the width of the rectangle round the first click in
    /// which the second makes a double click, in logical pixels; 0 where the
    /// call fails.
    pub(crate) double_click_width: f32,
    /// `SM_CXBORDER`, in logical pixels; 0 where the call fails.
    pub(crate) border_width: f32,
    /// `SM_CXSMICON` and `SM_CXICON`, in logical pixels; 0 where the call
    /// fails.
    pub(crate) icon_sizes: (f32, f32),
    /// `ColorPrevalence` under [`DWM_KEY`].
    pub(crate) accent_on_title_bars: RegistryRead<u32>,
    /// `MenuShowDelay` under [`DESKTOP_KEY`].
    pub(crate) menu_show_delay: RegistryRead<String>,
    /// The first of the application's languages ([`FALLBACK_LANGUAGE`] where
    /// the call fails), which [`ui_font_family`] follows.
    pub(crate) language: String,
}

/// A registry value as read: `None` where it or its key is missing, and the
/// error's text where it is there and cannot be read.
pub(crate) type RegistryRead<T> = Result<Option<T>, String>;

/// The current user's key of the window manager's settings, whose
/// `ColorPrevalence` is *Show accent colour on title bars and windows
/// borders* (0 off; row W-86 of the 0.8.3 facts' `measured/windows-rows.md`).
#[cfg(all(target_os = "windows", feature = "windows"))]
const DWM_KEY: &str = r"Software\Microsoft\Windows\DWM";

/// The current user's key whose `MenuShowDelay` WinUI waits before it opens a
/// submenu, in milliseconds (row W-5 of the 0.8.3 facts'
/// `measured/windows-rows.md`; microsoft-ui-xaml 2.7.2
/// `src/dxaml/xcp/dxaml/lib/CascadingMenuHelper.cpp`).
#[cfg(all(target_os = "windows", feature = "windows"))]
const DESKTOP_KEY: &str = r"Control Panel\Desktop";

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
    /// The family of WinUI's text ([`ui_font_family`]), or why it is not
    /// known.
    pub(crate) ui_font_family: Result<String, String>,
    /// The accessibility settings.
    pub(crate) accessibility: Option<AccessibilityData>,
    /// The high-contrast colours, read only under high contrast.
    pub(crate) sys_colors: Option<SysColors>,
    /// The settings no event reports.
    pub(crate) unwatched: UnwatchedWindowsSettings,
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
/// scale.
pub(crate) const LOGICAL_DPI: u32 = 96;

/// The language WinUI takes where the application's languages cannot be read
/// (microsoft-ui-xaml 2.7.2
/// `src/dxaml/xcp/core/text/RichTextServices/xcp/PALFontAndScriptServices.cpp`).
pub(crate) const FALLBACK_LANGUAGE: &str = "en-US";

/// The languages whose family WinUI asks Windows for, exactly these names
/// (microsoft-ui-xaml 2.7.2, `GetDefaultFontNameString`).
const FONT_GROUP_LANGUAGES: [&str; 4] = ["ja", "ja-JP", "ko", "ko-KR"];

/// The first build of Windows 11, whose images have "Segoe UI Variable".
const WINDOWS_11_BUILD: u32 = 22_000;

/// The ISO 15924 code `Language::Script` answers with for a language whose
/// script it does not know.
const SCRIPT_UNKNOWN: &str = "Zyyy";

/// The locales whose script `Language::Script` does not know and that are not
/// written in Latin script alone: the 37 of Windows' 927 (row W-82 of the
/// 0.8.3 facts' `measured/windows-rows.md`, whose readings are
/// `tests/fixtures/windows-locales.txt`).
const UNKNOWN_SCRIPT_NOT_LATIN: [&str; 37] = [
    "ba", "bgc", "bho", "bo", "bo-IN", "brx", "byn", "ccp", "ce", "chr", "cu", "cv", "doi", "ii",
    "ks", "ku", "ky", "lrc", "mn", "mni", "mzn", "os", "raj", "sa", "sah", "sat", "sd", "shi",
    "syr", "tg", "tig", "tt", "ug", "vai", "wal", "zgh", "zh",
];

/// `language` without its sort order: `Language` rejects such a name
/// (`zh-CN_stroke`), and it is written as its language is.
fn without_sort_order(language: &str) -> &str {
    language
        .split_once('_')
        .map_or(language, |(language, _)| language)
}

/// Whether the language `language` is written in Latin script alone, `script`
/// giving the script `Language::Script` names for it (`None` where it names
/// none). A language whose script is not known counts as Latin unless
/// [`UNKNOWN_SCRIPT_NOT_LATIN`] lists it.
fn is_latin_alone(language: &str, script: impl FnOnce(&str) -> Option<String>) -> bool {
    let language = without_sort_order(language);
    match script(language).as_deref() {
        Some("Latn") => true,
        None | Some(SCRIPT_UNKNOWN) => !UNKNOWN_SCRIPT_NOT_LATIN.contains(&language),
        Some(_) => false,
    }
}

/// The family WinUI draws its text in where nothing names another, by its own
/// rule (`GetDefaultFontNameString`, microsoft-ui-xaml 2.7.2
/// `src/dxaml/xcp/core/text/RichTextServices/xcp/PALFontAndScriptServices.cpp`), for the
/// application's first language `language` on the Windows build `build`: for
/// Japanese and Korean the family `font_group` gives (an error's text where it
/// gives none), else "Segoe UI Variable" on Windows 11 where the language is
/// written in Latin script alone ([`is_latin_alone`] of `script`), else
/// "Segoe UI".
pub(crate) fn ui_font_family(
    language: &str,
    build: u32,
    script: impl FnOnce(&str) -> Option<String>,
    font_group: impl FnOnce(&str) -> Result<String, String>,
) -> Result<String, String> {
    if FONT_GROUP_LANGUAGES.contains(&language) {
        return font_group(language);
    }
    let family = if build >= WINDOWS_11_BUILD && is_latin_alone(language, script) {
        "Segoe UI Variable"
    } else {
        "Segoe UI"
    };
    Ok(family.to_owned())
}

/// The first of the application's languages, [`FALLBACK_LANGUAGE`] where the
/// call fails.
#[cfg(all(target_os = "windows", feature = "windows"))]
fn read_language() -> String {
    ::windows::Globalization::ApplicationLanguages::Languages()
        .and_then(|languages| languages.GetAt(0))
        .map_or_else(
            |_| FALLBACK_LANGUAGE.to_owned(),
            |language| language.to_string_lossy(),
        )
}

/// The ISO 15924 code of the script Windows names for `language`, `None`
/// where it makes no `Language` of the name.
#[cfg(all(target_os = "windows", feature = "windows"))]
fn read_script(language: &str) -> Option<String> {
    ::windows::Globalization::Language::CreateLanguage(&language.into())
        .and_then(|language| language.Script())
        .ok()
        .map(|script| script.to_string_lossy())
}

/// The family of the user-interface text of `language`'s `LanguageFontGroup`.
#[cfg(all(target_os = "windows", feature = "windows"))]
fn read_font_group_family(language: &str) -> Result<String, String> {
    ::windows::Globalization::Fonts::LanguageFontGroup::CreateLanguageFontGroup(&language.into())
        .and_then(|group| group.UITextFont())
        .and_then(|font| font.FontFamily())
        .map(|family| family.to_string_lossy())
        .map_err(|e| format!("LanguageFontGroup({language}).UITextFont.FontFamily failed: {e}"))
}

/// The family of the system's own UI font for the application's first language
/// ([`read_font_group_family`]); `None` where Windows gives none.
#[cfg(all(target_os = "windows", feature = "windows", feature = "system-fonts"))]
pub(crate) fn system_ui_font_family() -> Option<String> {
    read_font_group_family(&read_language()).ok()
}

/// Read a system metric in logical pixels, the unit of every length in the
/// model.
///
/// `GetSystemMetricsForDpi` scales a metric to the DPI it is given. At
/// `USER_DEFAULT_SCREEN_DPI` (96, 100 % scaling) that is the unscaled metric,
/// in logical pixels; at the system DPI of a DPI-aware process it would be
/// device pixels (48 instead of 32 for `SM_CXICON` at 150 %).
#[cfg(all(target_os = "windows", feature = "windows"))]
#[allow(unsafe_code)]
fn logical_system_metric(index: SYSTEM_METRICS_INDEX) -> f32 {
    // SAFETY: GetSystemMetricsForDpi takes the index and the DPI by value, with
    // no pointer; 96 is a valid DPI and an unknown index returns 0
    // (https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getsystemmetricsfordpi).
    unsafe { GetSystemMetricsForDpi(index, USER_DEFAULT_SCREEN_DPI) as f32 }
}

/// Read the settings no event reports, `settings` giving the text scale,
/// whether scroll bars hide, the hover time and the double-click time, or why
/// there is none.
///
/// `SM_CXBORDER` is the Windows source of `layout.border_width`
/// (`docs/platform-facts.md`, the layout table). The focus ring's width is not
/// read: `SM_CXFOCUSBORDER` is 1, and WinUI 3 draws a 2 px ring, which the
/// preset states.
#[cfg(all(target_os = "windows", feature = "windows"))]
fn read_unwatched(settings: Result<&UISettings, String>) -> UnwatchedWindowsSettings {
    UnwatchedWindowsSettings {
        reduce_motion: read_reduce_motion(),
        text_scaling_factor: settings
            .as_ref()
            .ok()
            .and_then(|settings| settings.TextScaleFactor().ok())
            .map(|factor| factor as f32),
        auto_hide_scroll_bars: settings
            .clone()
            .and_then(|settings| settings.AutoHideScrollBars().map_err(|e| e.to_string())),
        caret_blinking: logical_system_metric(SYSTEM_METRICS_INDEX(
            SM_CARETBLINKINGENABLED.cast_signed(),
        )) != 0.0,
        caret_blink_time: read_caret_blink_time(),
        hover_time: settings
            .clone()
            .and_then(|settings| settings.MouseHoverTime().map_err(|e| e.to_string())),
        double_click_time: settings
            .and_then(|settings| settings.DoubleClickTime().map_err(|e| e.to_string())),
        drag_distance: logical_system_metric(SM_CXDRAG),
        double_click_width: logical_system_metric(SM_CXDOUBLECLK),
        border_width: logical_system_metric(SM_CXBORDER),
        icon_sizes: read_icon_sizes(),
        accent_on_title_bars: read_registry(DWM_KEY, |key| key.get_u32("ColorPrevalence")),
        menu_show_delay: read_registry(DESKTOP_KEY, |key| key.get_string("MenuShowDelay")),
        language: read_language(),
    }
}

/// [`read_unwatched`] on a `UISettings` of its own, for
/// `watch::UnwatchedSettings`.
#[cfg(all(target_os = "windows", feature = "windows", feature = "watch"))]
pub(crate) fn read_unwatched_settings() -> UnwatchedWindowsSettings {
    match UISettings::new() {
        Ok(settings) => read_unwatched(Ok(&settings)),
        Err(e) => read_unwatched(Err(e.to_string())),
    }
}

/// The value `read` reads from the current user's registry key `path`.
#[cfg(all(target_os = "windows", feature = "windows"))]
fn read_registry<T>(
    path: &str,
    read: impl FnOnce(&::windows_registry::Key) -> ::windows_registry::Result<T>,
) -> RegistryRead<T> {
    use ::windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    match ::windows_registry::CURRENT_USER
        .open(path)
        .and_then(|key| read(&key))
    {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.code().0 == ERROR_FILE_NOT_FOUND.to_hresult().0 => Ok(None),
        Err(e) => Err(e.to_string()),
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
        high_contrast,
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

/// The longest blink time WinUI takes, in milliseconds; a longer one counts as
/// this (`CTextBoxHelpers::GetCaretBlinkingPeriod`, microsoft-ui-xaml 2.7.2
/// `src/dxaml/xcp/core/text/TextBox/TextBoxHelpers.cpp`; row V9 of the 0.8.3
/// facts' `windows.md`).
const CARET_BLINK_LONGEST_MS: u32 = 10_000;

/// How long WinUI's caret blinks without input, in milliseconds, before the
/// whole-period rule of [`caret_blink_timeout`] (`m_rCaretBlinkTimeout`,
/// microsoft-ui-xaml 2.7.2 `src/dxaml/xcp/core/text/common/TextSelectionSettings.cpp`).
const CARET_BLINK_SPAN_MS: u32 = 5_000;

/// The periods WinUI's caret blinks where not one fits in
/// [`CARET_BLINK_SPAN_MS`].
const CARET_LONG_PERIODS: u32 = 3;

/// After how long WinUI's caret stops blinking, at the blink time `time` (not
/// 0): the whole periods, one blink time shown and one hidden, that fit in
/// 5 s, and three periods where none fits (`CTextBoxView::CheckCaretBlinkTimeout`,
/// microsoft-ui-xaml 2.7.2
/// `src/dxaml/xcp/core/native/text/Controls/TextBoxView.cpp`).
fn caret_blink_timeout(time: u32) -> u32 {
    let period = time.saturating_mul(2);
    let periods = match CARET_BLINK_SPAN_MS.checked_div(period) {
        None | Some(0) => CARET_LONG_PERIODS,
        Some(periods) => periods,
    };
    period.saturating_mul(periods)
}

/// The caret's blink, by what `GetCaretBlinkTime` returned (`time`) and by
/// `SM_CARETBLINKINGENABLED` (`blinking`): a caret that does not blink, by
/// the switch or by [`CARET_BLINK_NONE`], states `caret_blink_off_ms` 0 alone;
/// [`CARET_BLINK_FAILED`] states nothing, and the preset's blink applies; any
/// other value, at most [`CARET_BLINK_LONGEST_MS`], states both durations, as
/// WinUI shows and hides the caret one blink time each
/// (`CTextBoxHelpers::GetCaretBlinkingPeriod`, microsoft-ui-xaml 2.7.2
/// `src/dxaml/xcp/core/text/TextBox/TextBoxHelpers.cpp`),
/// and [`caret_blink_timeout`]. The settings returned state the caret's fields
/// and nothing else.
pub(crate) fn caret_blink(blinking: bool, time: u32) -> crate::SystemOverrides {
    let mut caret = crate::SystemOverrides::default();
    match (blinking, time) {
        (false, _) | (_, CARET_BLINK_NONE) => caret.caret_blink_off_ms = Some(0),
        (_, CARET_BLINK_FAILED) => {}
        _ => {
            let time = time.min(CARET_BLINK_LONGEST_MS);
            caret.caret_blink_on_ms = Some(time);
            caret.caret_blink_off_ms = Some(time);
            caret.caret_blink_timeout_ms = Some(caret_blink_timeout(time));
        }
    }
    caret
}

/// The delay before a submenu opens, in milliseconds, that `MenuShowDelay`
/// states as read: `None` where it is missing, an error's text where it is no
/// whole number of milliseconds from 0. WinUI takes its own default for a
/// missing or a negative one
/// (microsoft-ui-xaml 2.7.2 `src/dxaml/xcp/dxaml/lib/CascadingMenuHelper.cpp`);
/// here the preset's stands.
pub(crate) fn menu_show_delay(read: &RegistryRead<String>) -> Result<Option<u32>, String> {
    match read {
        Ok(None) => Ok(None),
        Ok(Some(text)) => text
            .trim()
            .parse()
            .map(Some)
            .map_err(|_| format!("MenuShowDelay \"{text}\" is not a number of milliseconds")),
        Err(e) => Err(format!("MenuShowDelay cannot be read: {e}")),
    }
}

/// Gives the title bar Windows draws for the window `window` (its `HWND`, as
/// `raw-window-handle`'s `Win32WindowHandle` holds it) the scheme `scheme`.
///
/// For an application that shows a scheme of its own, not the system's. A
/// toolkit may set the title bar back to the system's scheme when the
/// system's settings change, so call this again after each such change, at a
/// window's activation, and when the application's scheme changes.
///
/// `window` must be a window that still exists. Windows uses the handles of
/// closed windows again: one it has given to another window since names that
/// window, whose title bar is then set, and this is no error.
///
/// # Errors
///
/// - [`Error::TitleBar`](crate::Error::TitleBar) where Windows refuses the
///   call: `window` is no window, or Windows does not know the attribute
///   (Microsoft supports it from Windows 11, build 22000,
///   <https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute>).
/// - [`Error::FeatureDisabled`](crate::Error::FeatureDisabled) on Windows
///   without the feature `windows`.
/// - [`Error::PlatformUnsupported`](crate::Error::PlatformUnsupported) on
///   every other platform.
pub fn set_title_bar_scheme(window: std::num::NonZeroIsize, scheme: Scheme) -> crate::Result<()> {
    #[cfg(all(target_os = "windows", feature = "windows"))]
    return write_title_bar_scheme(window, scheme);

    #[cfg(all(target_os = "windows", not(feature = "windows")))]
    return Err(crate::Error::FeatureDisabled {
        feature: "windows",
        needed_for: "the title bar's scheme",
    });

    #[cfg(not(target_os = "windows"))]
    return Err(crate::Error::PlatformUnsupported {
        platform: std::env::consts::OS,
    });
}

/// [`set_title_bar_scheme`]'s call, `DwmSetWindowAttribute` with
/// `DWMWA_USE_IMMERSIVE_DARK_MODE`.
#[cfg(all(target_os = "windows", feature = "windows"))]
#[allow(unsafe_code)]
fn write_title_bar_scheme(window: std::num::NonZeroIsize, scheme: Scheme) -> crate::Result<()> {
    use ::windows::Win32::Foundation::HWND;
    use ::windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
    let dark = ::windows::core::BOOL::from(scheme == Scheme::Dark);
    let window = HWND(std::ptr::with_exposed_provenance_mut(
        window.get().cast_unsigned(),
    ));
    // SAFETY: DWMWA_USE_IMMERSIVE_DARK_MODE reads one BOOL through
    // `pvAttribute`, which points to `dark`, a live BOOL for the whole call,
    // and `cbAttribute` is its size; the window's handle is a value Windows
    // looks up, and a wrong one is an error it returns
    // (https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmsetwindowattribute).
    unsafe {
        DwmSetWindowAttribute(
            window,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            std::mem::size_of_val(&dark) as u32,
        )
    }
    .map_err(|e| crate::Error::TitleBar {
        hresult: e.code().0,
        reason: e.message(),
    })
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
    let accessibility = read_accessibility(&settings);
    let sys_colors = (accessibility.high_contrast == Some(true)).then(read_sys_colors);
    let unwatched = read_unwatched(Ok(&settings));

    Ok(WindowsSettings {
        accent,
        foreground: fg,
        accent_shades,
        ui_font_family: ui_font_family(
            &unwatched.language,
            os_version().build,
            read_script,
            read_font_group_family,
        ),
        accessibility: Some(accessibility),
        sys_colors,
        unwatched,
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

    /// What `caret_blink` states of `time` under the blink switch `blinking`.
    fn blink(blinking: bool, time: u32) -> (Option<u32>, Option<u32>, Option<u32>) {
        let caret = caret_blink(blinking, time);
        (
            caret.caret_blink_on_ms,
            caret.caret_blink_off_ms,
            caret.caret_blink_timeout_ms,
        )
    }

    /// Both durations, and the whole periods that fit in 5 s; 2500 ms is the
    /// last time one period fits at, and above it three run on.
    #[test]
    fn a_blink_time_states_both_durations_and_the_whole_periods() {
        for (time, timeout) in [
            (200, 4_800),
            (500, 5_000),
            (530, 4_240),
            (1_200, 4_800),
            (1_300, 2_600),
            (2_500, 5_000),
            (2_501, 15_006),
            (2_600, 15_600),
            (10_000, 60_000),
        ] {
            assert_eq!(
                blink(true, time),
                (Some(time), Some(time), Some(timeout)),
                "{time}"
            );
        }
    }

    /// A time above 10000 ms is 10000 ms, in all three.
    #[test]
    fn a_blink_time_above_the_longest_is_the_longest() {
        for time in [10_001, CARET_BLINK_NONE - 1] {
            assert_eq!(
                blink(true, time),
                (Some(10_000), Some(10_000), Some(60_000)),
                "{time}"
            );
        }
    }

    /// A caret that does not blink, by its time or by the switch, states no
    /// time-out.
    #[test]
    fn a_caret_that_does_not_blink_states_an_off_time_of_0_alone() {
        assert_eq!(blink(true, CARET_BLINK_NONE), (None, Some(0), None));
        for time in [530, CARET_BLINK_NONE, CARET_BLINK_FAILED] {
            assert_eq!(blink(false, time), (None, Some(0), None), "{time}");
        }
    }

    #[test]
    fn a_failed_read_keeps_the_presets() {
        assert_eq!(blink(true, CARET_BLINK_FAILED), (None, None, None));
    }

    // === font family tests ===

    /// `tests/fixtures/windows-locales.txt`'s rows: the name, whether its
    /// scripts are Latin alone, and the script `Language::Script` names
    /// (`None`: the name was rejected).
    fn locales() -> Vec<(&'static str, bool, Option<&'static str>)> {
        include_str!("../tests/fixtures/windows-locales.txt")
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(|line| {
                let mut fields = line.split(" | ");
                let mut field = || fields.next().unwrap();
                let (name, scripts, script) = (field(), field(), field());
                (
                    name,
                    scripts == "Latn;",
                    (script != "rejected").then_some(script),
                )
            })
            .collect()
    }

    /// WinUI's family rule on every locale of Windows, each script as Windows
    /// names it: on Windows 11 "Segoe UI Variable" exactly where the locale is
    /// written in Latin alone, "Segoe UI" for every other and for all on
    /// Windows 10; the four names of Japanese and Korean ask for their group.
    #[test]
    fn the_family_follows_winuis_rule_on_every_locale() {
        let locales = locales();
        assert_eq!(locales.len(), 927);
        let script = |language: &str| {
            locales
                .iter()
                .find(|(name, ..)| *name == language)
                .and_then(|(_, _, script)| script.map(str::to_owned))
        };
        let mut groups = Vec::new();
        for (name, latin, _) in &locales {
            let family = |build| {
                ui_font_family(name, build, script, |language| {
                    Ok(format!("the group's of {language}"))
                })
            };
            if FONT_GROUP_LANGUAGES.contains(name) {
                groups.push(*name);
                assert_eq!(family(26100), Ok(format!("the group's of {name}")));
                continue;
            }
            let want = if *latin {
                "Segoe UI Variable"
            } else {
                "Segoe UI"
            };
            assert_eq!(family(26100).as_deref(), Ok(want), "{name}");
            assert_eq!(family(22000).as_deref(), Ok(want), "{name}");
            assert_eq!(family(19045).as_deref(), Ok("Segoe UI"), "{name}");
        }
        assert_eq!(groups, ["ja", "ja-JP", "ko", "ko-KR"]);
    }

    /// The table of unknown scripts is the readings': exactly the locales
    /// Windows answers `Zyyy` for that are not written in Latin alone.
    #[test]
    fn the_table_of_unknown_scripts_is_the_readings() {
        let mut want: Vec<&str> = locales()
            .into_iter()
            .filter(|(_, latin, script)| !latin && *script == Some(SCRIPT_UNKNOWN))
            .map(|(name, ..)| name)
            .collect();
        let mut table = UNKNOWN_SCRIPT_NOT_LATIN.to_vec();
        table.sort_unstable();
        want.sort_unstable();
        assert_eq!(table, want);
    }

    /// A family Windows does not give is an error, not another family.
    #[test]
    fn a_failed_font_group_is_an_error() {
        let family = ui_font_family("ja", 26100, |_| None, |_| Err("no group".to_owned()));
        assert_eq!(family, Err("no group".to_owned()));
    }

    // === registry value tests ===

    #[test]
    fn the_menu_delay_is_a_number_of_milliseconds() {
        let delay = |text: &str| menu_show_delay(&Ok(Some(text.to_owned())));
        assert_eq!(delay("400"), Ok(Some(400)));
        assert_eq!(delay("0"), Ok(Some(0)));
        assert_eq!(delay(" 250 "), Ok(Some(250)));
        assert!(delay("-1").is_err());
        assert!(delay("").is_err());
        assert!(delay("soon").is_err());
        assert_eq!(menu_show_delay(&Ok(None)), Ok(None));
        assert!(menu_show_delay(&Err("access denied".to_owned())).is_err());
    }

    // === title bar tests ===

    /// A handle that is no window's is an error, and so is the call where
    /// there is no such title bar.
    #[test]
    fn a_wrong_window_handle_is_an_error() {
        let window = std::num::NonZeroIsize::MIN;
        for scheme in [Scheme::Light, Scheme::Dark] {
            let result = set_title_bar_scheme(window, scheme);
            #[cfg(all(target_os = "windows", feature = "windows"))]
            assert!(
                matches!(result, Err(crate::Error::TitleBar { hresult, .. }) if hresult < 0),
                "{result:?}"
            );
            #[cfg(all(target_os = "windows", not(feature = "windows")))]
            assert!(
                matches!(result, Err(crate::Error::FeatureDisabled { .. })),
                "{result:?}"
            );
            #[cfg(not(target_os = "windows"))]
            assert!(
                matches!(result, Err(crate::Error::PlatformUnsupported { .. })),
                "{result:?}"
            );
        }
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
        // SAFETY: as in `logical_system_metric`.
        let at_96 =
            |index| unsafe { GetSystemMetricsForDpi(index, USER_DEFAULT_SCREEN_DPI) } as f32;

        // A per-monitor-aware process is told the real system DPI; an unaware
        // one is told 96 and would pass whatever the reader does.
        //
        // The awareness is the process's, so it holds for every test in this
        // binary from here on, and it cannot be undone. No other test depends
        // on it: the reader asks for its metrics at an explicit 96 DPI
        // (`GetSystemMetricsForDpi`), which awareness does not change, its
        // `SystemParametersInfoW` calls
        // read accessibility flags, which have no size, and the icon tests in
        // `winicons.rs` check that an icon loads, not its pixel size.
        //
        // SAFETY: the context is one of Windows' own constants, passed by
        // value; a refused call changes nothing.
        let _ = unsafe {
            ::windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
                ::windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
            )
        };

        assert_eq!(LOGICAL_DPI, USER_DEFAULT_SCREEN_DPI);
        let read = read_unwatched(Err("not needed".to_owned()));
        assert_eq!(read.border_width, at_96(SM_CXBORDER));
        assert_eq!(read.drag_distance, at_96(SM_CXDRAG));
        assert_eq!(read.double_click_width, at_96(SM_CXDOUBLECLK));
        assert_eq!(read.icon_sizes, (at_96(SM_CXSMICON), at_96(SM_CXICON)));
    }

    /// What the reader reads of this system: every call answers, none is an
    /// error. The caret blinks, as on both images measured (row W-70 of the
    /// 0.8.3 facts' `measured/windows-rows.md`).
    #[cfg(all(target_os = "windows", feature = "windows"))]
    #[test]
    fn every_setting_is_read() {
        let read = read_windows_settings().unwrap();
        assert_eq!(
            read.ui_font_family.as_ref().map(String::is_empty),
            Ok(false)
        );
        let unwatched = &read.unwatched;
        assert!(unwatched.text_scaling_factor.is_some(), "{unwatched:?}");
        assert!(unwatched.auto_hide_scroll_bars.is_ok(), "{unwatched:?}");
        assert!(unwatched.caret_blinking);
        assert_ne!(unwatched.caret_blink_time, CARET_BLINK_FAILED);
        assert!(
            unwatched.hover_time.as_ref().is_ok_and(|t| *t > 0),
            "{unwatched:?}"
        );
        assert!(
            unwatched.double_click_time.as_ref().is_ok_and(|t| *t > 0),
            "{unwatched:?}"
        );
        assert!(unwatched.drag_distance > 0.0);
        assert!(unwatched.double_click_width > 0.0);
        assert!(unwatched.border_width > 0.0);
        let (small, large) = unwatched.icon_sizes;
        assert!(small > 0.0 && large > 0.0);
        assert!(!unwatched.language.is_empty());
        assert!(unwatched.accent_on_title_bars.is_ok(), "{unwatched:?}");
        assert!(
            menu_show_delay(&unwatched.menu_show_delay).is_ok(),
            "{unwatched:?}"
        );
        assert!(read_font_group_family("ja-JP").is_ok_and(|family| !family.is_empty()));
        assert_eq!(read_script("en-US").as_deref(), Some("Latn"));
    }

    /// The script of a language's full name, as `ApplicationLanguages` gives
    /// it: the one the name states.
    #[cfg(all(target_os = "windows", feature = "windows"))]
    #[test]
    fn a_language_that_names_its_script_has_that_script() {
        assert_eq!(read_script("zh-Hans-CN").as_deref(), Some("Hans"));
    }
}
