//! The macOS reader (spec §8, "The macOS part"): `read` reads what the 0.7.2
//! reader reads, through its own reading function
//! (`macos::read_macos_settings`: the semantic `NSColor`s under Aqua and Dark
//! Aqua, the five `NSFont`s, the scroller's style and width, the three
//! accessibility flags, `AppleInterfaceStyle` and the running version); the
//! rest of this module takes the settings of such a read (`MacosSettings`, as
//! 0.7.2's `reader_result` takes them), each as read and parsed by the 0.7.2
//! reader's functions. Nothing but `read` calls AppKit, and nothing is
//! derived for a widget: what the 0.7.2 reader derives from these settings
//! (the copies of `labelColor` and `alternateSelectedControlTextColor`, the
//! disabled on switch's fade) the macOS builders derive.

use std::sync::Arc;

use super::{
    OsColors, OsFont, OsSelectionColors, OsSurfaceOverrides, SystemOverrides, SystemSnapshot,
};
use crate::detect::OsVersion;
#[cfg(all(target_os = "macos", feature = "macos"))]
use crate::error::Error;
use crate::macos::{AppearanceColors, MacosSettings};
use crate::preset::Preset;
use crate::query::{Contrast, MotionPreference, Scheme, ThemeContext};
use crate::roles::SurfaceColors;

/// The theme's name, as the 0.7.2 reader names it (`macos::build_theme`).
const THEME_NAME: &str = "macOS";

/// The source a diagnostic of this reader names.
#[cfg(all(target_os = "macos", feature = "macos"))]
const SOURCE: &str = "macos";

/// The macOS system's settings, read as 0.7.2's `MacosReader` reads them
/// (`macos::read_macos_settings`), as [`snapshot_from_settings`] takes them;
/// the read's error where neither appearance can be created, as 0.7.2's
/// reader fails.
#[cfg(all(target_os = "macos", feature = "macos"))]
pub(crate) fn read() -> Result<SystemSnapshot, Error> {
    crate::macos::read_macos_settings()
        .map(|settings| snapshot_from_settings(&settings))
        .map_err(|error| Error::ReaderFailed {
            reader: SOURCE,
            message: error.to_string(),
        })
}

/// The preset of the running version `version`: the one 0.7.2's generation
/// table (`detect::macos_generation`) names. Every row of the table names one
/// (`every_generation_is_a_bundled_preset`), so the fallback, the oldest
/// row's, is never taken.
pub(crate) fn preset_of(version: OsVersion) -> Preset {
    Preset::from_name(crate::detect::macos_generation(version).0.name)
        .unwrap_or(Preset::MacosMonterey)
}

/// The snapshot of the settings `settings` states: the preset of the
/// running version ([`preset_of`]), [`context_from_settings`] and
/// [`overrides_from_settings`], with the OS-version diagnostic where the
/// version lies outside its generation's verified versions
/// ([`super::os_version_diagnostic`]).
pub(crate) fn snapshot_from_settings(settings: &MacosSettings) -> SystemSnapshot {
    let mut overrides = overrides_from_settings(settings);
    let (generation, matched) = crate::detect::macos_generation(settings.version);
    overrides.diagnostics.extend(super::os_version_diagnostic(
        settings.version,
        generation.name,
        matched,
    ));
    SystemSnapshot::new(
        preset_of(settings.version),
        context_from_settings(settings),
        overrides,
    )
}

/// The OS-version diagnostic of `preset` pinned on the running version
/// `version` (`Theme::from_system_with_preset`): `version` against
/// `preset`'s generation ([`super::os_version_diagnostic`]), as 0.7.2's
/// `pinned_pipeline` matched the pinned row; `None` where `preset` is no
/// macOS generation's or the match is exact.
pub(crate) fn pinned_version_diagnostic(
    version: OsVersion,
    preset: Preset,
) -> Option<super::DiagnosticEntry> {
    let (generation, matched) = crate::detect::pinned_macos_generation(preset.as_str(), version)?;
    super::os_version_diagnostic(version, generation.name, matched)
}

/// The context the system is in by the settings `settings` states (spec §8,
/// "The macOS part", *Context*): the scheme of `AppleInterfaceStyle`;
/// `Contrast::Increased` where `accessibilityDisplayShouldIncreaseContrast`,
/// `MotionPreference::Reduced` where `accessibilityDisplayShouldReduceMotion`,
/// `reduced_transparency` from `accessibilityDisplayShouldReduceTransparency`;
/// the text scale 1.0, as the 0.7.2 reader leaves it. A flag that was not
/// read leaves its field at the default.
pub(crate) fn context_from_settings(settings: &MacosSettings) -> ThemeContext {
    let mut context = ThemeContext::default().with_scheme(scheme(settings));
    if settings.increase_contrast == Some(true) {
        context.contrast = Contrast::Increased;
    }
    if settings.reduce_motion == Some(true) {
        context.motion = MotionPreference::Reduced;
    }
    if settings.reduce_transparency == Some(true) {
        context.reduced_transparency = true;
    }
    context
}

/// The settings `settings` states (spec §8, "The macOS part", *Colours* and
/// *Scheme-independent*): each appearance read as its entry of
/// `color_schemes` at `Contrast::Normal` ([`appearance_colors`]); the five
/// fonts; the scroller's style as `overlay_scrollbars` and its width as
/// `scrollbar_width_px`, where read; and the three the 0.7.2 reader always
/// sets: `scheme`, `theme_name` ([`THEME_NAME`]) and `font_dpi`
/// (`macos::FONT_DPI`).
pub(crate) fn overrides_from_settings(settings: &MacosSettings) -> SystemOverrides {
    let color_schemes = [
        (Scheme::Light, settings.light.as_ref()),
        (Scheme::Dark, settings.dark.as_ref()),
    ]
    .into_iter()
    .filter_map(|(scheme, colors)| {
        colors.map(|colors| ((scheme, Contrast::Normal), appearance_colors(colors)))
    })
    .collect();
    let scrollbar = settings.scrollbar;
    SystemOverrides {
        color_schemes,
        scheme: Some(scheme(settings)),
        theme_name: Some(Arc::from(THEME_NAME)),
        ui_font: font(&settings.font),
        monospace_font: font(&settings.mono_font),
        menu_font: font(&settings.widget_fonts.menu_font),
        tooltip_font: font(&settings.widget_fonts.tooltip_font),
        title_bar_font: font(&settings.widget_fonts.title_bar_font),
        font_dpi: Some(crate::macos::FONT_DPI),
        overlay_scrollbars: scrollbar.map(|s| s.overlay_mode),
        scrollbar_width_px: scrollbar.map(|s| s.groove_width),
        ..SystemOverrides::default()
    }
}

/// The entry of the colours read under one appearance (spec §8, "The macOS
/// part", *Colours*): `labelColor`, `windowBackgroundColor`,
/// `secondaryLabelColor` and `separatorColor` as the window's foreground,
/// background, muted text and border; `controlBackgroundColor` as the
/// view's background; `windowFrameTextColor` as the title bar's foreground;
/// `controlAccentColor` as the accent; `selectedContentBackgroundColor`,
/// `alternateSelectedControlTextColor` and
/// `unemphasizedSelectedContentBackgroundColor` as the selection's
/// background, text and unfocused background; `selectedTextBackgroundColor`
/// and `selectedTextColor` as the text selection's; `linkColor`,
/// `keyboardFocusIndicatorColor`, the four system colours, the disabled
/// text, the placeholder, the caret, the alternate row, the table header's
/// text and the grid each in its slot.
fn appearance_colors(colors: &AppearanceColors) -> OsColors {
    OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: Some(SurfaceColors::new(
                colors.window_background,
                colors.label,
                colors.secondary_label,
                colors.separator,
                None,
            )),
            view: Some(SurfaceColors::new(
                colors.control_background,
                None,
                None,
                None,
                None,
            )),
            title_bar: Some(SurfaceColors::new(
                None,
                colors.window_frame_text,
                None,
                None,
                None,
            )),
            ..OsSurfaceOverrides::default()
        }),
        selection: Some(OsSelectionColors::new(
            colors.selected_content_background,
            colors.alternate_selected_control_text,
            colors.unemphasized_selected_content_background,
            None,
        )),
        text_selection: Some(OsSelectionColors::new(
            colors.selected_text_background,
            colors.selected_text,
            None,
            None,
        )),
        accent: colors.control_accent,
        focus_ring: colors.keyboard_focus_indicator,
        link: colors.link,
        status: Some([
            colors.system_red,
            colors.system_orange,
            colors.system_green,
            colors.system_blue,
        ]),
        disabled_text: colors.disabled_control_text,
        placeholder: colors.placeholder_text,
        caret: colors.text_insertion_point,
        list_header_foreground: colors.header_text,
        grid: colors.grid,
        alternate_row_background: colors.alternate_row,
        ..OsColors::default()
    }
}

/// The scheme of `settings`: dark where `AppleInterfaceStyle` is dark, else
/// light.
fn scheme(settings: &MacosSettings) -> Scheme {
    if settings.is_dark {
        Scheme::Dark
    } else {
        Scheme::Light
    }
}

/// A system font as read (`macos::fontspec_from_nsfont`: its family, its
/// size in points, its weight by the reader's buckets of AppKit's weight,
/// and no style); `None` where the read states none of them.
fn font(read: &OsFont) -> Option<OsFont> {
    if read.family.is_none() && read.size.is_none() && read.weight.is_none() {
        return None;
    }
    Some(read.clone())
}

#[cfg(test)]
mod tests;
