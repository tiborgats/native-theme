//! The Windows reader (0.8.0's spec §8, "The Windows part"; 0.8.4's §4):
//! `read` reads the settings through `windows::read_windows_settings`
//! (`UISettings`, the family of WinUI's text, the system metrics, two
//! registry values, the accessibility settings, under high contrast the
//! system colours, and the caret's blink time); the rest of this module
//! takes the settings of such a read (`WindowsSettings`), each as read.
//! Nothing but `read` calls Windows, and nothing is derived for a widget but
//! the active title bar's colours: what 0.7.2's reader derives from these
//! settings (the accent's fills, the link's shades, the high-contrast
//! mapping) the `windows-11` builder derives.

use std::sync::Arc;

use super::{
    DiagnosticEntry, OsColors, OsFont, OsSelectionColors, OsSurfaceOverrides, SystemOverrides,
    SystemSnapshot, WindowsAccentRamp,
};
use crate::color::Color;
#[cfg(all(target_os = "windows", feature = "windows"))]
use crate::error::Error;
use crate::icons::IconSizes;
use crate::preset::Preset;
use crate::query::{Contrast, MotionPreference, Scheme, ThemeContext};
use crate::roles::SurfaceColors;
use crate::windows::{
    CARET_BLINK_FAILED, SysColors, WindowsSettings, caret_blink, menu_show_delay,
};

/// The theme's name, as the 0.7.2 reader names it (`windows::build_theme`).
const THEME_NAME: &str = "Windows";

/// The source a diagnostic of this reader names.
const SOURCE: &str = "windows";

/// The Windows system's settings, read as 0.7.2's `WindowsReader` reads them
/// (`windows::read_windows_settings`), as [`snapshot_from_settings`] takes
/// them; the read's error where `UISettings`, the accent or the foreground
/// cannot be read, as 0.7.2's reader fails.
#[cfg(all(target_os = "windows", feature = "windows"))]
pub(crate) fn read() -> Result<SystemSnapshot, Error> {
    crate::windows::read_windows_settings()
        .map(|settings| snapshot_on_version(&settings, crate::windows::os_version()))
        .map_err(|error| Error::ReaderFailed {
            reader: SOURCE,
            message: error.to_string(),
        })
}

/// The snapshot of the settings `settings` states on the running Windows
/// build `version`: [`snapshot_from_settings`], with
/// [`version_diagnostic`]'s entry where `version` lies outside its
/// generation's verified builds.
pub(crate) fn snapshot_on_version(
    settings: &WindowsSettings,
    version: crate::detect::OsVersion,
) -> SystemSnapshot {
    let mut snapshot = snapshot_from_settings(settings);
    snapshot
        .overrides
        .diagnostics
        .extend(version_diagnostic(version));
    snapshot
}

/// The OS-version diagnostic of the running Windows build `version`
/// ([`super::os_version_diagnostic`] over `detect`'s Windows generation
/// table): Windows 10 under `windows-11`, or a build newer than the
/// newest verified one.
#[cfg_attr(
    not(any(test, all(target_os = "windows", feature = "windows"))),
    allow(dead_code)
)]
pub(crate) fn version_diagnostic(
    version: crate::detect::OsVersion,
) -> Option<super::DiagnosticEntry> {
    let (generation, matched) = crate::detect::windows_generation(version);
    super::os_version_diagnostic(version, generation.name, matched)
}

/// The OS-version diagnostic of `preset` pinned on the running Windows build
/// `version` (`Theme::from_system_with_preset`): `version` against
/// `preset`'s generation ([`super::os_version_diagnostic`]), as 0.7.2's
/// `pinned_pipeline` matched the pinned row; `None` where `preset` is no
/// Windows generation's or the match is exact.
#[cfg_attr(
    not(any(test, all(target_os = "windows", feature = "windows"))),
    allow(dead_code)
)]
pub(crate) fn pinned_version_diagnostic(
    version: crate::detect::OsVersion,
    preset: Preset,
) -> Option<super::DiagnosticEntry> {
    let (generation, matched) = crate::detect::pinned_windows_generation(preset.as_str(), version)?;
    super::os_version_diagnostic(version, generation.name, matched)
}

/// The snapshot of the settings `settings` states: the `windows-11` preset,
/// [`context_from_settings`] and [`overrides_from_settings`], with a
/// diagnostic where the text scale is not carried and for each setting that
/// was there and could not be read ([`read_diagnostics`]).
pub(crate) fn snapshot_from_settings(settings: &WindowsSettings) -> SystemSnapshot {
    let (context, diagnostic) = context_from_settings(settings);
    let mut overrides = overrides_from_settings(settings);
    overrides.diagnostics.extend(diagnostic);
    overrides.diagnostics.extend(read_diagnostics(settings));
    SystemSnapshot::new(Preset::Windows11, context, overrides)
}

/// A diagnostic for each of these settings that could not be read, whose
/// preset value stands: the family, `AutoHideScrollBars`, the caret's blink
/// time, `MouseHoverTime`, `DoubleClickTime`, the system metrics,
/// `ColorPrevalence` and `MenuShowDelay`.
fn read_diagnostics(settings: &WindowsSettings) -> impl Iterator<Item = DiagnosticEntry> {
    let unwatched = &settings.unwatched;
    let error = |name: &str, read: Option<&String>| {
        read.map(|error| format!("{name} cannot be read: {error}"))
    };
    let failed = |name: &str, failed: bool| failed.then(|| format!("{name} cannot be read"));
    let (small, large) = unwatched.icon_sizes;
    [
        settings.ui_font_family.as_ref().err().cloned(),
        error(
            "AutoHideScrollBars",
            unwatched.auto_hide_scroll_bars.as_ref().err(),
        ),
        failed(
            "GetCaretBlinkTime",
            unwatched.caret_blink_time == CARET_BLINK_FAILED,
        ),
        error("MouseHoverTime", unwatched.hover_time.as_ref().err()),
        error(
            "DoubleClickTime",
            unwatched.double_click_time.as_ref().err(),
        ),
        failed("SM_CXDRAG", metric(unwatched.drag_distance).is_none()),
        failed(
            "SM_CXDOUBLECLK",
            metric(unwatched.double_click_width).is_none(),
        ),
        failed("SM_CXBORDER", metric(unwatched.border_width).is_none()),
        failed("SM_CXSMICON", metric(small).is_none()),
        failed("SM_CXICON", metric(large).is_none()),
        error(
            "ColorPrevalence",
            unwatched.accent_on_title_bars.as_ref().err(),
        ),
        menu_show_delay(&unwatched.menu_show_delay).err(),
    ]
    .into_iter()
    .flatten()
    .map(|message| DiagnosticEntry::new(SOURCE, message))
}

/// The system metric `read`, `None` for the 0 of a failed call.
fn metric(read: f32) -> Option<f32> {
    (read > 0.0).then_some(read)
}

/// The context the system is in by the settings `settings` states (spec §8,
/// "The Windows part", *Context*): the scheme of [`scheme`];
/// `Contrast::High` under high contrast (`SPI_GETHIGHCONTRAST`);
/// `MotionPreference::None` where `SPI_GETCLIENTAREAANIMATION` is off;
/// `reduced_transparency` where `AdvancedEffectsEnabled` is false; the text
/// scale `UISettings.TextScaleFactor`. A factor that is not a finite number
/// above 0 is not carried: the text scale stays 1.0, and the diagnostic
/// returned says so. A setting that was not read leaves its field at the
/// default, as 0.7.2's `AccessibilityPreferences` (`windows::build_theme`).
pub(crate) fn context_from_settings(
    settings: &WindowsSettings,
) -> (ThemeContext, Option<DiagnosticEntry>) {
    let mut context = ThemeContext::default().with_scheme(scheme(settings));
    if settings.unwatched.reduce_motion == Some(true) {
        context.motion = MotionPreference::None;
    }
    let Some(accessibility) = settings.accessibility else {
        return (context, None);
    };
    if accessibility.high_contrast == Some(true) {
        context.contrast = Contrast::High;
    }
    if accessibility.advanced_effects_enabled == Some(false) {
        context.reduced_transparency = true;
    }
    let mut diagnostic = None;
    match accessibility.text_scaling_factor {
        Some(factor) if factor.is_finite() && factor > 0.0 => {
            context = context.with_text_scale(factor);
        }
        Some(factor) => {
            diagnostic = Some(DiagnosticEntry::new(
                SOURCE,
                format!(
                    "TextScaleFactor {factor} is not a finite number above 0; the text scale stays 1.0"
                ),
            ));
        }
        None => {}
    }
    (context, diagnostic)
}

/// The settings `settings` states (0.8.0's spec §8, "The Windows part",
/// *Scheme-independent* and *High contrast*; 0.8.4's §4), each `Some` only
/// where read, except the three 0.7.2's reader always sets: `scheme`,
/// `theme_name` ([`THEME_NAME`]) and `font_dpi` (96,
/// `windows::LOGICAL_DPI`). The font is the family alone: the size and the
/// weight are the preset's. The caret times are `windows::caret_blink`'s. A
/// tooltip waits two hover times, and one where another was just shown, as
/// WinUI's does (V10 of the 0.8.3 facts' `windows.md`). A double click's
/// second press lies in a rectangle round the first, `SM_CXDOUBLECLK` wide,
/// so at most half of it away (their E131).
/// `color_schemes` holds [`color_schemes`]' entries.
pub(crate) fn overrides_from_settings(settings: &WindowsSettings) -> SystemOverrides {
    let unwatched = &settings.unwatched;
    let (small, large) = unwatched.icon_sizes;
    let (small, large) = (metric(small), metric(large));
    let hover_time = unwatched.hover_time.as_ref().ok().copied();
    let [dark1, dark2, dark3, light1, light2, light3] = settings.accent_shades;
    SystemOverrides {
        color_schemes: color_schemes(settings),
        scheme: Some(scheme(settings)),
        theme_name: Some(Arc::from(THEME_NAME)),
        accent: Some(settings.accent),
        windows_accent_ramp: Some(WindowsAccentRamp {
            light: [light1, light2, light3],
            dark: [dark1, dark2, dark3],
        }),
        ui_font: settings
            .ui_font_family
            .as_ref()
            .ok()
            .map(|family| OsFont::new(Some(Arc::from(family.as_str())), None, None, None, None)),
        font_dpi: Some(crate::windows::LOGICAL_DPI as f32),
        icon_sizes: (small.is_some() || large.is_some())
            .then(|| IconSizes::new(None, small, large, None, None)),
        overlay_scrollbars: unwatched.auto_hide_scroll_bars.as_ref().ok().copied(),
        tooltip_show_ms: hover_time.map(|time| time.saturating_mul(2)),
        tooltip_reshow_delay_ms: hover_time,
        double_click_ms: unwatched.double_click_time.as_ref().ok().copied(),
        menu_hover_open_ms: menu_show_delay(&unwatched.menu_show_delay).ok().flatten(),
        drag_threshold_px: metric(unwatched.drag_distance),
        double_click_distance_px: metric(unwatched.double_click_width).map(|width| width / 2.0),
        border_width_px: metric(unwatched.border_width),
        ..caret_blink(unwatched.caret_blinking, unwatched.caret_blink_time)
    }
}

/// The colours the settings state: under high contrast the entry
/// `(scheme, High)` of the system colours, where they are read
/// ([`high_contrast_colors`]); otherwise, where the user asks for the accent
/// on title bars (`ColorPrevalence` not 0), the active title bar's in both
/// schemes, the accent as it is under white text. Windows draws it so in
/// light and in dark, and leaves the inactive title bar as it is without the
/// setting (rows W-86 and W-97 of the 0.8.3 facts'
/// `measured/windows-rows.md`).
fn color_schemes(settings: &WindowsSettings) -> Vec<((Scheme, Contrast), OsColors)> {
    let high_contrast = settings
        .accessibility
        .is_some_and(|a| a.high_contrast == Some(true));
    if high_contrast {
        return settings
            .sys_colors
            .iter()
            .map(|colors| {
                (
                    (scheme(settings), Contrast::High),
                    high_contrast_colors(colors),
                )
            })
            .collect();
    }
    if !matches!(settings.unwatched.accent_on_title_bars, Ok(Some(on)) if on != 0) {
        return Vec::new();
    }
    let title_bar = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            title_bar: background_and_text(settings.accent, Color::from_srgb8(255, 255, 255, 255)),
            ..OsSurfaceOverrides::default()
        }),
        ..OsColors::default()
    };
    [Scheme::Light, Scheme::Dark]
        .map(|scheme| ((scheme, Contrast::Normal), title_bar.clone()))
        .into()
}

/// A surface of these two colours, nothing else stated.
fn background_and_text(background: Color, foreground: Color) -> Option<SurfaceColors> {
    Some(SurfaceColors::new(
        Some(background),
        Some(foreground),
        None,
        None,
        None,
    ))
}

/// The high-contrast entry of the system colours `colors` (spec §8, "The
/// Windows part", *High contrast*): `COLOR_WINDOW` and `COLOR_WINDOWTEXT` as
/// the window's background and foreground, `COLOR_BTNFACE` and
/// `COLOR_BTNTEXT` as the button's, `COLOR_HIGHLIGHT` and
/// `COLOR_HIGHLIGHTTEXT` as the selection's, `COLOR_HOTLIGHT` as the link
/// and `COLOR_GRAYTEXT` as the disabled text.
fn high_contrast_colors(colors: &SysColors) -> OsColors {
    OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: background_and_text(colors.window_bg, colors.window_text),
            button: background_and_text(colors.btn_face, colors.btn_text),
            ..OsSurfaceOverrides::default()
        }),
        selection: Some(OsSelectionColors::new(
            Some(colors.highlight),
            Some(colors.highlight_text),
            None,
            None,
        )),
        link: Some(colors.hotlight),
        disabled_text: Some(colors.gray_text),
        ..OsColors::default()
    }
}

/// The scheme of `settings`: dark where the foreground is light, by the
/// 0.7.2 reader's luma test (`windows::is_dark_mode`), else light.
fn scheme(settings: &WindowsSettings) -> Scheme {
    if crate::windows::is_dark_mode(&settings.foreground.into()) {
        Scheme::Dark
    } else {
        Scheme::Light
    }
}

#[cfg(test)]
mod tests;
