//! The KDE reader (spec §8, "The KDE part"): [`read`] reads what the 0.7.2
//! reader reads, through its own reading functions (`crate::kde`, and
//! `crate::gnome` for the portal's accent); the rest of this module takes
//! the settings of a parsed `kdeglobals`, each as read, parsed by the 0.7.2
//! reader's functions, but the fonts by the clean-room `QFont` parser
//! ([`qfont_from_string`]) and the scheme by the clean-room dark/light rule
//! ([`kde_color_scheme()`]) (plan, Appendix B). Nothing but [`read`] reads a
//! file, D-Bus or the font database, and nothing is derived: what the 0.7.2
//! reader derives from these settings the `kde-breeze` builder derives.
//! Beside `kdeglobals`, [`read`] reads `kwinrc`'s window border size
//! ([`decoration_border_size`]), `breezerc`'s animations and busy bars
//! ([`breeze_style`]), `kcminputrc`'s pointer ([`pointer`]), with
//! `system-fonts`, the face a font
//! string's style name names ([`name_faces`]) and each font's face's line
//! metrics ([`measure_faces`]), and the colour scheme files:
//! the one in use and, with the automatic switch of global themes on, the
//! other global theme's ([`lay_scheme_files`]), whose colours take the
//! system's accent as Plasma lays it when it switches.

use std::sync::Arc;

use configparser::ini::Ini;

#[cfg(any(test, feature = "system-fonts"))]
use super::StrikeLineMetrics;
use super::kde_color_scheme::{self, kde_color_scheme};
use super::qfont_from_string::{QtFontFields, qfont_from_string};
use super::{
    DiagnosticEntry, KdeColorEffect, KdeColorEffects, KdeContrastEffect, KdeIntensityEffect,
    KdeSchemeFile, KdeStateEffects, OsColors, OsFont, OsSelectionColors, OsSurfaceOverrides,
    SystemOverrides, SystemSnapshot,
};
use crate::color::Color;
use crate::error::Error;
use crate::icons::IconSizes;
use crate::kde::colors::{get_color, kconfig_bool, kconfig_colour};
use crate::kde::{
    caret_blink, create_kde_parser, icon_theme, parse_icon_sizes_from_index_theme, read_breezerc,
    read_kcmfonts, read_kcminputrc, read_kconfig, read_kdeglobals, read_kwinrc,
};
use crate::platform::KdeRoleKind;
use crate::platform::kde_accent::DEFAULT_TINT_FACTOR;
use crate::platform::kde_effects::{KdeGroup, kde_effects};
use crate::preset::Preset;
use crate::presets::kde::{
    CHANGE_SELECTION_COLOR_DEFAULT, FONT_FAMILY, MONO_FAMILY, eight_bit, kde_scheme_under_accent,
    rgba,
};
use crate::query::{Contrast, MotionPreference, Scheme, ThemeContext};
use crate::roles::SurfaceColors;
use crate::style::{FontSize, FontStyle};
use crate::typography::MnemonicUnderline;
use crate::typography::{Antialiasing, FontHinting, SubpixelOrder, TextRendering};
use crate::window::{CaptionButtonKind, CaptionLayout};

/// The theme's name where kdeglobals states no `[General] ColorScheme`, as
/// the 0.7.2 reader names it (`kde::read_kde_ini`).
const UNNAMED_SCHEME: &str = "KDE";

/// The KDE system's settings: kdeglobals as KConfig cascades it
/// (`kde::read_kdeglobals`; no file reads as an empty one, as in 0.7.2's
/// `KdeReader`), the named icon theme's default sizes from its `index.theme`
/// (`kde::parse_icon_sizes_from_index_theme`) and, with `portal`, the XDG
/// portal's accent (`gnome::portal_accent`, 0.7.2's
/// `GnomePortalKdeReader`) where `with_portal_accent` (else none, 0.7.2's
/// plain `KdeReader`), as [`snapshot_from_kdeglobals`] takes them; and
/// `kwinrc` as KConfig cascades it (`kde::read_kwinrc`), its window border
/// size ([`decoration_border_size`]) and title bar layout
/// ([`caption_layout`]); `breezerc` as KConfig cascades it
/// (`kde::read_breezerc`), the decoration's button size
/// ([`decoration_button_size`]), Breeze's animations and busy bars
/// ([`breeze_style`]); `kcminputrc` as KConfig cascades it
/// (`kde::read_kcminputrc`), the pointer's theme and size ([`pointer`]); the
/// environment's session type and Qt's double-click distance
/// ([`lay_environment`]); fontconfig's hint style for the UI
/// font ([`fontconfig_hinting`]); with `system-fonts`, the system font
/// database's face of each font string's style name ([`name_faces`],
/// `fonts::face_by_style_name`) and each font's face's line metrics
/// ([`measure_faces`], [`system_line_metrics`]). An icon theme whose `index.theme` is
/// not found states no sizes. No read fails: what cannot be read is not
/// stated, and a font without its face's line metrics is reported, as is a
/// kdeglobals value the reader does not read as written
/// ([`double_click_interval`], [`unread_values`]).
#[cfg_attr(not(feature = "portal"), allow(unused_variables))]
pub(crate) fn read(with_portal_accent: bool) -> Result<SystemSnapshot, Error> {
    let ini = read_kdeglobals().unwrap_or_else(create_kde_parser);
    let icon_sizes = icon_theme(&ini)
        .map(|theme| parse_icon_sizes_from_index_theme(&theme))
        .filter(|sizes| *sizes != IconSizes::default());
    #[cfg(feature = "portal")]
    let portal_accent = if with_portal_accent {
        pollster::block_on(crate::gnome::portal_accent())
    } else {
        None
    };
    #[cfg(not(feature = "portal"))]
    let portal_accent = None;
    let mut snapshot = snapshot_from_kdeglobals(&ini, icon_sizes, portal_accent);
    lay_hinting(&mut snapshot.overrides, &fontconfig_hinting);
    #[cfg(feature = "system-fonts")]
    {
        snapshot.overrides.kde_title_font_m_height =
            title_m_height(&ini, &snapshot.overrides, &system_m_height);
    }
    #[cfg(feature = "system-fonts")]
    name_faces(
        &ini,
        &mut snapshot.overrides,
        &crate::fonts::face_by_style_name,
    );
    measure_faces(&mut snapshot.overrides, &system_line_metrics);
    if let Some(kwinrc) = read_kwinrc() {
        let (border_size_auto, border_size) = decoration_border_size(&kwinrc);
        snapshot.overrides.kde_decoration_border_size_auto = border_size_auto;
        snapshot.overrides.kde_decoration_border_size = border_size;
        let read = caption_layout(&kwinrc);
        snapshot.overrides.caption_layout = read.layout;
        snapshot.overrides.caption_layout_unread = read.unread;
        snapshot.overrides.diagnostics.extend(read.reports);
    }
    if let Some(breezerc) = read_breezerc() {
        breeze_style(&breezerc, &ini, &mut snapshot.overrides);
        snapshot.overrides.kde_decoration_button_size = decoration_button_size(&breezerc);
    }
    if let Some(kcmfonts) = read_kcmfonts() {
        snapshot.overrides.kde_forced_font_dpi = forced_font_dpi(&kcmfonts);
    }
    if let Some(kcminputrc) = read_kcminputrc() {
        pointer(&kcminputrc, &mut snapshot.overrides);
    }
    lay_environment(&mut snapshot.overrides, |name| std::env::var_os(name));
    let data_dirs = data_dirs();
    let in_use = ini
        .get("General", "ColorScheme")
        .and_then(|name| scheme_file_of(&name, &data_dirs))
        .and_then(|path| std::fs::read_to_string(path).ok());
    let other = other_look_and_feel(&ini).map(|(other, id)| {
        let files = look_and_feel_files(&id, &data_dirs, |theme| {
            Some(parse_icon_sizes_from_index_theme(theme))
                .filter(|sizes| *sizes != IconSizes::default())
        });
        (other, files)
    });
    lay_scheme_files(&mut snapshot.overrides, &ini, in_use.as_deref(), other);
    Ok(snapshot)
}

/// The snapshot of the settings `ini` states: the `kde-breeze` preset,
/// [`context_from_kdeglobals`] and [`overrides_from_kdeglobals`] with
/// `icon_sizes` and `portal_accent`.
// `allow`, not `expect`, for the reason given on `context_from_kdeglobals`.
#[cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "called by the KDE reader's `read()` and the reader parity test"
    )
)]
pub(crate) fn snapshot_from_kdeglobals(
    ini: &Ini,
    icon_sizes: Option<IconSizes>,
    portal_accent: Option<Color>,
) -> SystemSnapshot {
    SystemSnapshot::new(
        Preset::KdeBreeze,
        context_from_kdeglobals(ini),
        overrides_from_kdeglobals(ini, icon_sizes, portal_accent),
    )
}

/// The context the system is in by the settings `ini` states: the scheme of
/// [`overrides_from_kdeglobals`], and `MotionPreference::None` where
/// `[KDE] AnimationDurationFactor` is 0 or below (K511), the 0.7.2 reader's
/// `accessibility.reduce_motion` (`kde::reduce_motion`). Every other field is
/// the default, as the 0.7.2 reader leaves the rest of its `accessibility`
/// block: a text scale of 1.0, no high contrast, no reduced transparency.
// `allow`, not `expect`: rustc 1.88 (the MSRV) does not report a function
// that only an unused function calls, so an expectation here is unfulfilled
// there and fulfilled on the current toolchain.
#[cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "called by the KDE reader's `read()` (plan, M2) and the reader parity test"
    )
)]
pub(crate) fn context_from_kdeglobals(ini: &Ini) -> ThemeContext {
    let mut context = ThemeContext::default().with_scheme(scheme(ini));
    if animation_duration_factor(ini) == Some(0.0) {
        context.motion = MotionPreference::None;
    }
    context
}

/// The settings `ini` states, with the icon theme's default sizes
/// `icon_sizes` (read from its `index.theme` by the caller) and the XDG
/// portal's accent `portal_accent`, each where given.
///
/// Every slot is `Some` only where the file states its setting in a form its
/// parser accepts, except the three the 0.7.2 reader always sets: `scheme`
/// (by the clean-room rule of [`scheme`]),
/// `font_dpi` (96) and `theme_name` (`[General] ColorScheme`, else
/// [`UNNAMED_SCHEME`]). The colours, the two contrast scalars and the colour
/// effects form the entry of `color_schemes` for `(scheme, Contrast::Normal)`,
/// which is left out where the file states none of them. The motion
/// preference that `[KDE] AnimationDurationFactor = 0` means is the
/// snapshot's context ([`context_from_kdeglobals`]). A stated value the
/// reader does not read as written is reported in `diagnostics`
/// ([`double_click_interval`], [`start_drag_distance`], [`unread_values`]).
// `allow`, not `expect`, for the reason given on `context_from_kdeglobals`.
#[cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "called by the KDE reader's `read()` (plan, M2) and the kde-breeze builder's tests"
    )
)]
pub(crate) fn overrides_from_kdeglobals(
    ini: &Ini,
    icon_sizes: Option<IconSizes>,
    portal_accent: Option<Color>,
) -> SystemOverrides {
    let scheme = scheme(ini);
    let colors = os_colors(ini);
    let icon_theme = icon_theme(ini).map(Arc::from);
    // The sizes are the named theme's: without a theme they are dropped with it.
    let icon_sizes = icon_sizes.filter(|_| icon_theme.is_some());
    let (double_click_ms, mut diagnostics) = match double_click_interval(ini) {
        Ok(interval) => (interval, Vec::new()),
        Err(diagnostic) => (None, vec![diagnostic]),
    };
    let drag_threshold_px = start_drag_distance(ini).unwrap_or_else(|diagnostic| {
        diagnostics.push(diagnostic);
        None
    });
    diagnostics.extend(unread_values(ini, KDEGLOBALS_SOURCE, &[]));
    diagnostics.extend(negative_factor_report(ini));
    SystemOverrides {
        color_schemes: stated(colors)
            .map(|colors| ((scheme, Contrast::Normal), colors))
            .into_iter()
            .collect(),
        scheme: Some(scheme),
        theme_name: Some(Arc::from(
            ini.get("General", "ColorScheme")
                .as_deref()
                .unwrap_or(UNNAMED_SCHEME),
        )),
        accent: portal_accent,
        ui_font: font(ini, "General", "font"),
        monospace_font: font(ini, "General", "fixed"),
        caption_font: font(ini, "General", "smallestReadableFont"),
        menu_font: font(ini, "General", "menuFont"),
        toolbar_font: font(ini, "General", "toolBarFont"),
        title_bar_font: font(ini, "WM", "activeFont"),
        kde_title_bar_font_unread: ini.get("WM", "activeFont").is_some()
            && font(ini, "WM", "activeFont").is_none(),
        font_dpi: Some(crate::detect::LINUX_FONT_DPI),
        text_rendering: text_rendering(ini),
        kde_icon_theme_empty: ini
            .get("Icons", "Theme")
            .is_some_and(|theme| theme.is_empty()),
        icon_theme,
        icon_sizes,
        // A non-finite factor refused.
        animation_scale: animation_duration_factor(ini).filter(|value| value.is_finite()),
        double_click_ms,
        drag_threshold_px,
        diagnostics,
        ..caret_blink(ini)
    }
}

/// `[KDE] AutomaticLookAndFeel` where unset: off (lookandfeelsettings.kcfg at
/// plasma-workspace v6.8.4; kde-more.md K102).
const AUTOMATIC_LOOK_AND_FEEL_DEFAULT: bool = false;

/// `[KDE] DefaultLightLookAndFeel` where unset (lookandfeelsettings.kcfg at
/// plasma-workspace v6.8.4; kde-more.md K102).
const DEFAULT_LIGHT_LOOK_AND_FEEL: &str = "org.kde.breeze.desktop";

/// `[KDE] DefaultDarkLookAndFeel` where unset (lookandfeelsettings.kcfg at
/// plasma-workspace v6.8.4; kde-more.md K102).
const DEFAULT_DARK_LOOK_AND_FEEL: &str = "org.kde.breezedark.desktop";

/// The scheme other than `ini`'s and the global theme Plasma's automatic
/// switch takes for it, `[KDE] DefaultDarkLookAndFeel` for a light scheme and
/// `DefaultLightLookAndFeel` for a dark one; `None` where
/// `AutomaticLookAndFeel` is off: then nothing says the user wants them
/// (kde-more.md K102, K104 (1)). The other scheme is the opposite of
/// [`scheme`], not of the theme `LookAndFeelPackage` names.
fn other_look_and_feel(ini: &Ini) -> Option<(Scheme, String)> {
    let automatic = kconfig_bool(ini.get("KDE", "AutomaticLookAndFeel"))
        .unwrap_or(AUTOMATIC_LOOK_AND_FEEL_DEFAULT);
    if !automatic {
        return None;
    }
    let (other, key, default) = match scheme(ini) {
        Scheme::Light => (
            Scheme::Dark,
            "DefaultDarkLookAndFeel",
            DEFAULT_DARK_LOOK_AND_FEEL,
        ),
        Scheme::Dark => (
            Scheme::Light,
            "DefaultLightLookAndFeel",
            DEFAULT_LIGHT_LOOK_AND_FEEL,
        ),
    };
    Some((
        other,
        ini.get("KDE", key).unwrap_or_else(|| default.to_owned()),
    ))
}

/// The data folders Plasma looks in, the data home first, then
/// `$XDG_DATA_DIRS` (`QStandardPaths::GenericDataLocation`).
fn data_dirs() -> Vec<std::path::PathBuf> {
    crate::icons::xdg_data_home(
        std::env::var_os("XDG_DATA_HOME").as_deref(),
        std::env::home_dir().as_deref(),
    )
    .into_iter()
    .chain(crate::icons::xdg_data_dirs(
        std::env::var_os("XDG_DATA_DIRS").as_deref(),
    ))
    .collect()
}

/// The end of a scheme file's name for the scheme name `name`: without `'`,
/// each run of signs other than ASCII letters, digits and `_` dropped and the
/// letter after it made a capital, the first letter a capital (kde-more.md
/// K103; klookandfeel.cpp `resolveColorSchemeFilePath` at plasma-workspace
/// v6.8.4); `None` where nothing is left.
fn scheme_file_stem(name: &str) -> Option<String> {
    let mut stem = String::new();
    let mut capital = true;
    for c in name.chars().filter(|c| *c != '\'') {
        if c.is_ascii_alphanumeric() || c == '_' {
            if capital {
                stem.extend(c.to_uppercase());
            } else {
                stem.push(c);
            }
            capital = false;
        } else {
            capital = true;
        }
    }
    (!stem.is_empty()).then_some(stem)
}

/// The colour scheme file the scheme name `name` names: in the
/// `color-schemes` folders of `data_dirs`, in order, the first `*.colors`
/// file whose name ends with [`scheme_file_stem`] and `.colors`, the files of
/// a folder in the order of their names, case ignored, hidden files left out
/// as Qt's listing leaves them (kde-more.md K103; klookandfeel.cpp
/// `resolveColorSchemeFilePath` at plasma-workspace v6.8.4).
fn scheme_file_named(name: &str, data_dirs: &[std::path::PathBuf]) -> Option<std::path::PathBuf> {
    let ending = format!("{}.colors", scheme_file_stem(name)?);
    data_dirs.iter().find_map(|dir| {
        let folder = dir.join("color-schemes");
        let mut names: Vec<String> = std::fs::read_dir(&folder)
            .ok()?
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|file| file.ends_with(".colors") && !file.starts_with('.'))
            .collect();
        names.sort_by_key(|file| file.to_lowercase());
        names
            .into_iter()
            .find(|file| file.ends_with(&ending))
            .map(|file| folder.join(file))
    })
}

/// The colour scheme file of the scheme in use, whose `[General]
/// ColorScheme` is `name`: `color-schemes/<name>.colors` in the first of
/// `data_dirs` that has it, the data home first, as Plasma's Colours page
/// and `plasma-apply-colorscheme` look it up (colors.cpp,
/// plasma-apply-colorscheme.cpp at plasma-workspace v6.8.4); `None` for an
/// empty name.
fn scheme_file_of(name: &str, data_dirs: &[std::path::PathBuf]) -> Option<std::path::PathBuf> {
    if name.is_empty() {
        return None;
    }
    let file = format!("{name}.colors");
    data_dirs
        .iter()
        .map(|dir| dir.join("color-schemes").join(&file))
        .find(|path| path.is_file())
}

/// What a global theme names for its scheme: its scheme file's text and the
/// icon theme its `defaults` names, with that theme's default sizes.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct LookAndFeelFiles {
    /// The scheme file's text.
    pub(crate) colors: Option<String>,
    /// `[kdeglobals][Icons] Theme` of the theme's `defaults`.
    pub(crate) icon_theme: Option<String>,
    /// The default sizes of `icon_theme`.
    pub(crate) icon_sizes: Option<IconSizes>,
}

/// The files of the global theme `id` in `data_dirs`, the first folder that
/// has `plasma/look-and-feel/<id>/`: its scheme file, `contents/colors`,
/// else the one its `contents/defaults` names in `[kdeglobals][General]
/// ColorScheme` ([`scheme_file_named`]), and the icon theme that file names
/// in `[kdeglobals][Icons] Theme`, its sizes read by `icon_sizes` (kde-more.md
/// K103; klookandfeel.cpp `colorSchemeFilePath` at plasma-workspace v6.8.4).
fn look_and_feel_files(
    id: &str,
    data_dirs: &[std::path::PathBuf],
    icon_sizes: impl Fn(&str) -> Option<IconSizes>,
) -> LookAndFeelFiles {
    if !crate::icons::is_theme_name(id) {
        return LookAndFeelFiles::default();
    }
    let Some(contents) = data_dirs
        .iter()
        .map(|dir| dir.join("plasma/look-and-feel").join(id))
        .find(|package| package.is_dir())
        .map(|package| package.join("contents"))
    else {
        return LookAndFeelFiles::default();
    };
    let defaults = std::fs::read_to_string(contents.join("defaults"))
        .ok()
        .map(|text| {
            let mut ini = create_kde_parser();
            read_kconfig(&mut ini, &text);
            ini
        });
    let named = |key: &str, group: &str| {
        defaults
            .as_ref()
            .and_then(|ini| ini.get(group, key))
            .filter(|value| !value.is_empty())
    };
    let colors = std::fs::read_to_string(contents.join("colors"))
        .ok()
        .or_else(|| {
            let name = named("ColorScheme", "kdeglobals][General")?;
            std::fs::read_to_string(scheme_file_named(&name, data_dirs)?).ok()
        });
    let icon_theme = named("Theme", "kdeglobals][Icons");
    LookAndFeelFiles {
        colors,
        icon_sizes: icon_theme.as_deref().and_then(icon_sizes),
        icon_theme,
    }
}

/// The colour scheme file `text` as Plasma writes it into `kdeglobals`
/// without an accent (kde-more.md K156 to K158; colorsapplicator.cpp
/// `applyScheme` at plasma-workspace v6.8.4): its colours as [`os_colors`]
/// reads them, but `[Colors:Header][Inactive]` the `[Colors:Window]` keys,
/// `[Colors:Window][Inactive]` not read (K1249, measured, probe Q75),
/// where the file has both groups and no `TintFactor` (with one, Plasma tints
/// the file's own, which the colours keep: K157); where it has the Header
/// group alone, the file as it is, Plasma writing no subgroup and KWin
/// drawing the Header group, its close Header's own negative, else
/// Window's (K1256, K1257, measured, probe Q76); and the title bars from
/// `[WM]`, which Plasma writes, where it has no Header group; with `[General]
/// TintFactor` where the key is there (a value that is no number reads as
/// KConfig's default, `DefaultTintFactor`: kconfiggroup.cpp
/// `convertToQVariant` at kconfig v6.33.0) and `TitlebarIsAccentColored`, else
/// `accentActiveTitlebar`, else false. With it the diagnostics of the values
/// the file states that the reader does not read as written
/// ([`unread_values`] over the file as Plasma writes it, the source
/// [`SCHEME_FILE_SOURCE`]), whose colours are left to the preset: only values
/// that reach the colours, so not `[Colors:Header][Inactive]`'s where Plasma
/// writes the `[Colors:Window]` keys over them (those reported as the Window
/// group's), nor `[Colors:Window][Inactive]`'s, which is not read, where the
/// file has neither a Header group nor `[WM]`.
fn read_scheme_file(text: &str) -> (KdeSchemeFile, Vec<DiagnosticEntry>) {
    let mut file = create_kde_parser();
    read_kconfig(&mut file, text);
    let has_header = has_group(&file, HEADER);
    let tint_factor = file.get("General", "TintFactor").map(|value| {
        value
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|factor| factor.is_finite())
            .unwrap_or(DEFAULT_TINT_FACTOR)
    });
    let mut written = file.clone();
    let header_inactive_replaced =
        has_header && has_group(&file, HEADER_INACTIVE) && tint_factor.is_none();
    let window_set_to_wm = !has_header && !has_group(&file, "WM");
    let skip: &[&str] = match (header_inactive_replaced, window_set_to_wm) {
        (true, _) => &[HEADER_INACTIVE],
        (false, true) => &[WINDOW_INACTIVE],
        (false, false) => &[],
    };
    if header_inactive_replaced {
        written.remove_section(HEADER_INACTIVE);
        for key in COLOUR_SET_KEYS {
            if let Some(value) = file.get(WINDOW, key) {
                written.set(HEADER_INACTIVE, key, Some(value));
            }
        }
    }
    let mut colors = os_colors(&written);
    colors.kde_title_bars_from_wm = !has_header;
    // Neither a Header group nor `[WM]`: Plasma writes KColorScheme's Header colours into `[WM]`,
    // which are the Window set's active keys, the inactive pair through the Inactive effects
    // (`[Colors:Window][Inactive]` not read); KWin takes `[WM]` as written (kde-more.md K1245,
    // measured, probe Q74: `plasma-apply-colorscheme` writes `[WM]` from the Window set, through
    // the effects where they are on, and no negative). The close button's negative then as under
    // `[WM]`: the Window group's key raw (K1152, K1191), 237,21,2 where it is missing (K1245).
    // With both Header groups the tool writes `[WM]` from them, which KWin does not draw: it
    // draws the Header groups as written, the subgroup Window's, the close Window's negative or
    // 218,68,83 (K1249, K1250, probe Q75).
    if window_set_to_wm {
        let background = window_title_value(&file, WINDOW, "BackgroundNormal");
        let foreground = window_title_value(&file, WINDOW, "ForegroundNormal");
        let [invalid, _] = title_text_invalid(&file);
        colors.kde_title_text_invalid = [invalid; 2];
        let [[bar_unread, _], text_unread] = title_bars_unread(
            &file,
            [surface(background, foreground, None); 2],
            [background_with_alpha(&file, WINDOW, false); 2],
        );
        colors.kde_title_bar_unread = [bar_unread; 2];
        colors.kde_title_text_unread = text_unread;
        colors.kde_title_bar_inactive_negative = wm_close_negative(&file);
        let effects = colors.kde_effects.and_then(|e| e.inactive);
        let inactive = |own: Option<Color>, kind| match (own, background, effects) {
            (Some(own), Some(set_bg), Some(effects)) => Some(eight_bit(kde_effects(
                rgba(own),
                rgba(set_bg),
                KdeGroup::Inactive,
                kind,
                &effects,
            ))),
            _ => own,
        };
        let mut surfaces = colors.surfaces.clone().unwrap_or_default();
        surfaces.title_bar = surface(background, foreground, None);
        surfaces.title_bar_inactive = surface(
            inactive(background, KdeRoleKind::Background),
            inactive(foreground, KdeRoleKind::Foreground),
            None,
        );
        colors.surfaces = stated(surfaces);
    }
    let titlebar_is_accent_colored = kconfig_bool(file.get("General", "TitlebarIsAccentColored"))
        .or_else(|| kconfig_bool(file.get("General", "accentActiveTitlebar")))
        .unwrap_or(false);
    (
        KdeSchemeFile::new(colors, tint_factor, titlebar_is_accent_colored),
        unread_values(&written, SCHEME_FILE_SOURCE, skip),
    )
}

/// The colour scheme file `text` as [`read_scheme_file`] reads it, without
/// its diagnostics.
#[cfg(test)]
pub(crate) fn scheme_file(text: &str) -> KdeSchemeFile {
    let (file, _) = read_scheme_file(text);
    file
}

/// The twelve colour keys of a colour set.
const COLOUR_SET_KEYS: [&str; 12] = [
    "BackgroundNormal",
    "BackgroundAlternate",
    "ForegroundNormal",
    "ForegroundInactive",
    "ForegroundActive",
    "ForegroundLink",
    "ForegroundVisited",
    "ForegroundNegative",
    "ForegroundNeutral",
    "ForegroundPositive",
    "DecorationFocus",
    "DecorationHover",
];

/// `overrides`, read from `ini`, with the scheme files: `in_use`, the text of
/// the file `[General] ColorScheme` names, for the scheme read; and where the
/// automatic switch is on ([`other_look_and_feel`]), `other`, the other global
/// theme's files ([`look_and_feel_files`]): its scheme file for the other
/// scheme, its colours with `[General] AccentColor` laid in as Plasma lays it
/// when it switches ([`kde_scheme_under_accent`]; kde-more.md K104 (3), K156),
/// as the other scheme's entry of `color_schemes`, the values of that file
/// the reader does not read in `diagnostics` ([`read_scheme_file`]), and
/// the icon theme it names with its sizes as the other scheme's (backlog
/// 1671). The values of `in_use` the reader does not read are reported too,
/// as an explicit accent is laid into that file's colours, not into
/// kdeglobals' ([`kde_scheme_under_accent`]), each entry saying that it
/// applies only under an explicit accent, which the reader cannot know of;
/// a report kdeglobals already gives, the same value, once.
pub(crate) fn lay_scheme_files(
    overrides: &mut SystemOverrides,
    ini: &Ini,
    in_use: Option<&str>,
    other: Option<(Scheme, LookAndFeelFiles)>,
) {
    if let Some(text) = in_use {
        let (file, reports) = read_scheme_file(text);
        for entry in reports {
            if !overrides
                .diagnostics
                .iter()
                .any(|reported| reported.message == entry.message)
            {
                overrides.diagnostics.push(DiagnosticEntry::new(
                    entry.source,
                    format!("{}{IN_USE_UNDER_AN_ACCENT}", entry.message),
                ));
            }
        }
        overrides.kde_scheme_files.push((scheme(ini), file));
    }
    let Some((other, files)) = other else {
        return;
    };
    if let Some(text) = files.colors.as_deref() {
        let (file, reports) = read_scheme_file(text);
        overrides.diagnostics.extend(reports);
        let colors = match get_color(ini, "General", "AccentColor") {
            Some(accent) => kde_scheme_under_accent(&file, accent),
            None => file.colors.clone(),
        };
        if let Some(colors) = stated(colors) {
            overrides
                .color_schemes
                .push(((other, Contrast::Normal), colors));
        }
        overrides.kde_scheme_files.push((other, file));
    }
    if let Some(theme) = files.icon_theme {
        overrides.other_scheme_icon_theme = Some(Arc::from(theme));
        overrides.other_scheme_icon_sizes = files.icon_sizes;
    }
}

/// The scheme Plasma reports for `ini` by the clean-room rule
/// ([`kde_color_scheme()`], its table `tests/vectors/reader.kde_color_scheme.tsv`):
/// dark where the grey of `[Colors:Window] BackgroundNormal` is below 192,
/// else light, Breeze Light's window colour standing in where the entry is
/// absent or not a colour the rule reads. It replaces 0.7.2's
/// `kde::is_dark_theme` (plan, Appendix B).
fn scheme(ini: &Ini) -> Scheme {
    match kde_color_scheme(ini.get("Colors:Window", "BackgroundNormal").as_deref()) {
        kde_color_scheme::Scheme::Dark => Scheme::Dark,
        kde_color_scheme::Scheme::Light => Scheme::Light,
    }
}

/// `[KDE] AnimationDurationFactor` as the 0.7.2 reader parses it
/// (`kde::reduce_motion`), a value below 0 as 0, as Breeze and Qt Quick take
/// it (K511, K528: -1 and -0.5 end a fade at once, as 0 and 0.0 do;
/// `-inf`, which no probe read, as -1); `None` for a value written empty or
/// not a number, which Breeze takes as no key (K511: 100 ms, the factor 1).
fn animation_duration_factor(ini: &Ini) -> Option<f32> {
    ini.get("KDE", "AnimationDurationFactor")
        .and_then(|value| value.trim().parse::<f32>().ok())
        .map(|factor| if below_zero(factor) { 0.0 } else { factor })
}

/// Whether `factor` is below 0, `-inf` too (not NaN).
fn below_zero(factor: f32) -> bool {
    factor < 0.0
}

/// The report of a `[KDE] AnimationDurationFactor` below 0, which the reader
/// reads as 0 ([`animation_duration_factor`]).
fn negative_factor_report(ini: &Ini) -> Option<DiagnosticEntry> {
    let value = ini.get("KDE", "AnimationDurationFactor")?;
    value.trim().parse::<f32>().is_ok_and(below_zero).then(|| {
        DiagnosticEntry::new(
            KDEGLOBALS_SOURCE,
            format!(
                "[KDE] AnimationDurationFactor {value:?} is below 0, which Breeze takes as 0 \
                     (measured); it is read as 0"
            ),
        )
    })
}

/// The double-click interval `ini` states, `[KDE] DoubleClickInterval` in
/// milliseconds, which Plasma's platform theme hands to Qt (kde-more.md K361,
/// measured: the key absent 400, `250` 250, `900` 900 in
/// `QStyleHints.mouseDoubleClickInterval()`; K83 names the key's source). No
/// key states nothing (the preset's 400 applies). A whole number from 0 to
/// 2147483647, a sign `+` and spaces around it allowed, is read as written,
/// as Qt reads it (K361, P20: 0, 1, 100000, 2147483647, `+250`, ` 250` and
/// `250 `). Any other value states nothing and is reported: one that is no
/// whole number, which Qt takes as no key (`250ms`, `2.5e2` and `0x10` gave
/// 400); a negative one, which Qt holds as it is (`-1` gave -1), an interval
/// whose effect was not measured; and one past 2147483647, which Qt wraps
/// into its 32-bit integer (2147483648 gave -2147483648, 4294967546 gave
/// 250).
fn double_click_interval(ini: &Ini) -> Result<Option<u32>, DiagnosticEntry> {
    let Some(value) = ini.get("KDE", "DoubleClickInterval") else {
        return Ok(None);
    };
    let why = match value.trim().parse::<i64>() {
        Ok(ms) => match u32::try_from(ms) {
            Ok(ms) if i32::try_from(ms).is_ok() => return Ok(Some(ms)),
            _ if ms < 0 => {
                "is negative, which Qt holds as an interval whose effect was not measured"
            }
            _ => "is past 2147483647, which Qt wraps into its 32-bit integer",
        },
        Err(_) => "is not a whole number of milliseconds",
    };
    Err(DiagnosticEntry::new(
        KDEGLOBALS_SOURCE,
        format!("[KDE] DoubleClickInterval {value:?} {why}; the double-click interval is not read"),
    ))
}

/// The distance a press moves to start a drag that `ini` states, `[KDE]
/// StartDragDist` in logical pixels, which Plasma's platform theme hands to
/// Qt (probe Q8, K521, measured: `QStyleHints.startDragDistance()` 2, 5
/// and 12 at the key's 2, 5 and 12, and 10 with no key; no other key tried
/// changed it; K544, measured: 0, 20 and 100 read as written, a list's drag
/// starting at a move of 1, 21 and 101 px). No key states nothing (the preset's 10 applies). A whole
/// number from 0 to 2147483647, spaces around it allowed, is read as written,
/// as KConfig reads a whole number ([`double_click_interval`]). Any other
/// value states nothing and is reported: one that is no whole number, and a
/// negative one or one past 2147483647, whose effect was not measured.
fn start_drag_distance(ini: &Ini) -> Result<Option<f32>, DiagnosticEntry> {
    let Some(value) = ini.get("KDE", "StartDragDist") else {
        return Ok(None);
    };
    let why = match value.trim().parse::<i64>() {
        Ok(px) => match i32::try_from(px) {
            Ok(px) if px >= 0 => return Ok(Some(f64::from(px) as f32)),
            _ if px < 0 => "is negative, a distance whose effect was not measured",
            _ => "is past 2147483647, a distance whose effect was not measured",
        },
        Err(_) => "is not a whole number of pixels",
    };
    Err(DiagnosticEntry::new(
        KDEGLOBALS_SOURCE,
        format!("[KDE] StartDragDist {value:?} {why}; the drag distance is not read"),
    ))
}

/// The environment variable that sets Qt's double-click distance, in logical
/// pixels (kde-more.md K543, measured: Qt reads `mouseDoubleClickDistance` 12
/// and 2 at 12 and 2 under Plasma's platform theme, and real presses follow
/// it; no kdeglobals or `kcminputrc` key tried changes it).
const QT_DBL_CLICK_DIST: &str = "QT_DBL_CLICK_DIST";

/// The double-click distance `value` of [`QT_DBL_CLICK_DIST`] states, in
/// logical pixels, as Qt reads it (kde-more.md K545, K547, K561, measured): a
/// C integer literal with an optional sign and spaces before and after it,
/// its base from its prefix: `0x` or `0X` hexadecimal (`"0x10"` as 16,
/// `"0X1f"` as 31), a leading 0 octal (`"010"` and `"0010"` as 8, `"07"` as
/// 7, `"-010"` as -8), else decimal (`" 7"`, `"7 "`, `"+7"` as 7, `"-3"` as
/// -3, 1000 as 1000, `"-0"` as 0), and 2147483647 as written. A negative one
/// is stated 0, as Qt acts on it (K725, measured at -3: only a press at the
/// same point is a double click); 1000 acts as written (a move of 999 is a
/// double click). Not set states nothing (the preset's 5 applies). A value Qt
/// does not take states nothing, as Qt keeps its 5, and is reported: one that
/// is not a number in its base (`"7.5"`, `"7abc"`, `"08"`, empty) or lies
/// outside -2147483648 to 2147483647 (`"2147483648"`, `"-2147483649"`). A
/// value that is not Unicode, whose effect was not measured, is reported too.
/// Qt reads the variable itself, under any platform theme (K725: as written
/// with none). A value above 1000, and the ends of an `i32`, were read back,
/// not tried with input.
fn qt_double_click_distance(
    value: Option<&std::ffi::OsStr>,
) -> Result<Option<f32>, DiagnosticEntry> {
    let Some(value) = value else {
        return Ok(None);
    };
    let why = match value.to_str().map(|text| c_integer(text.trim_matches(' '))) {
        None => "is not Unicode, a value whose effect was not measured",
        Some(Some(Ok(px))) => return Ok(Some(f64::from(px.max(0)) as f32)),
        Some(None) => {
            "is not a whole number in its base, which Qt does not take: the double-click \
             distance stays Qt's 5 (K545, K561)"
        }
        Some(Some(Err(_))) => {
            "is outside -2147483648 to 2147483647, which Qt does not take: the double-click \
             distance stays Qt's 5 (K561)"
        }
    };
    Err(DiagnosticEntry::new(
        ENVIRONMENT_SOURCE,
        format!("${QT_DBL_CLICK_DIST} {value:?} {why}; the double-click distance is not read"),
    ))
}

/// `text` as a C integer literal (kde-more.md K561): an optional sign, then
/// `0x` or `0X` and hexadecimal digits, or a 0 and octal digits, or decimal
/// digits; `None` where it is not one, an error where it lies outside an
/// `i32`.
fn c_integer(text: &str) -> Option<Result<i32, std::num::TryFromIntError>> {
    let (negative, unsigned) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let hex = unsigned
        .strip_prefix("0x")
        .or_else(|| unsigned.strip_prefix("0X"));
    let octal = unsigned.strip_prefix('0').filter(|rest| !rest.is_empty());
    let (radix, digits) = match (hex, octal) {
        (Some(digits), _) => (16, digits),
        (None, Some(digits)) => (8, digits),
        (None, None) => (10, unsigned),
    };
    if digits.is_empty() {
        return None;
    }
    let mut magnitude: i128 = 0;
    for c in digits.chars() {
        let digit = c.to_digit(radix)?;
        magnitude = magnitude
            .saturating_mul(i128::from(radix))
            .saturating_add(i128::from(digit));
    }
    let value = if negative {
        0_i128.saturating_sub(magnitude)
    } else {
        magnitude
    };
    Some(i32::try_from(value))
}

/// The source of the diagnostics of an environment variable the reader cannot
/// read ([`qt_double_click_distance`]).
const ENVIRONMENT_SOURCE: &str = "environment";

/// The source of the diagnostics of a kdeglobals setting the reader cannot
/// read ([`double_click_interval`], [`start_drag_distance`], [`unread_values`]).
const KDEGLOBALS_SOURCE: &str = "kdeglobals";

/// The source of the diagnostics of a colour scheme file, the one in use or
/// the other global theme's ([`read_scheme_file`]).
const SCHEME_FILE_SOURCE: &str = "colour scheme file";

/// The end of a report of the scheme file in use ([`lay_scheme_files`]):
/// its colours reach the theme only under an explicit accent, given at
/// resolve time, kdeglobals' otherwise.
const IN_USE_UNDER_AN_ACCENT: &str = " (the scheme file in use: this applies only under an \
explicit accent, which is laid into this file's colours; without one the colours are \
kdeglobals')";

/// How the reader reads a kdeglobals value, each kind as the read that takes
/// it parses it.
#[derive(Clone, Copy)]
enum ValueKind {
    /// A whole number in an `i32`, trimmed (`CursorBlinkRate`,
    /// `kde::caret_blink`; `contrast`, [`os_colors`]).
    Whole32,
    /// A whole number in an `i64`, trimmed (an effect, [`state_effects`]).
    Whole64,
    /// A finite `f32`, trimmed ([`animation_duration_factor`], an effect's
    /// amount, [`state_effects`]).
    Finite32,
    /// A finite `f64`, trimmed (`frameContrast`, [`os_colors`]).
    Finite64,
    /// Red, green and blue, each 0 to 255, comma-separated
    /// (`kde::parse_rgb`, [`color`]).
    Colour,
    /// A KConfig boolean ([`kconfig_bool`]).
    Bool,
    /// A `QFont` string that states a font ([`font`]).
    Font,
    /// One of the words, trimmed, or empty, which states nothing
    /// ([`text_rendering`]).
    OneOf(&'static [&'static str]),
}

/// The four words KConfig reads as false, the last four, and their
/// counterparts: KConfig knows only the false ones ([`kconfig_bool`] reads
/// every other value as true); a value outside the eight is reported.
const KCONFIG_BOOL_WORDS: [&str; 8] = ["true", "yes", "on", "1", "false", "no", "off", "0"];

impl ValueKind {
    /// Why the reader cannot read `value` as this kind, with what it does
    /// then; `None` where it reads it.
    fn refusal(self, value: &str) -> Option<String> {
        let trimmed = value.trim();
        let reads = match self {
            Self::Whole32 => trimmed.parse::<i32>().is_ok(),
            Self::Whole64 => trimmed.parse::<i64>().is_ok(),
            Self::Finite32 => trimmed.parse::<f32>().is_ok_and(f32::is_finite),
            Self::Finite64 => trimmed.parse::<f64>().is_ok_and(f64::is_finite),
            Self::Colour => crate::kde::parse_rgb(value).is_some(),
            Self::Bool => KCONFIG_BOOL_WORDS
                .iter()
                .any(|word| trimmed.eq_ignore_ascii_case(word)),
            Self::Font => qfont_from_string(value)
                .as_ref()
                .and_then(font_of)
                .is_some(),
            Self::OneOf(words) => trimmed.is_empty() || words.contains(&trimmed),
        };
        if reads {
            return None;
        }
        Some(match self {
            Self::Whole32 => {
                "is not a whole number from -2147483648 to 2147483647; it is not read".to_owned()
            }
            Self::Whole64 => "is not a whole number; it is not read".to_owned(),
            Self::Finite32 | Self::Finite64 => "is not a finite number; it is not read".to_owned(),
            Self::Colour => "is not a colour the reader reads (red, green and blue, each 0 to \
                             255, comma-separated); it is not read"
                .to_owned(),
            Self::Bool => "is none of false, no, off, 0 nor their counterparts true, yes, on, \
                           1; it is read as true, as KConfig reads every value but the four \
                           false words"
                .to_owned(),
            Self::Font => "is not a QFont string that states a font; it is not read".to_owned(),
            Self::OneOf(words) => format!("is not one of {}; it is not read", words.join(", ")),
        })
    }
}

/// The diagnostics of the values `ini` states that the reader does not read
/// as written: each key [`overrides_from_kdeglobals`] reads, but
/// `DoubleClickInterval` ([`double_click_interval`]), whose value is not of
/// its kind ([`ValueKind`]), one entry each, in the order of the list; `[WM]`'s
/// title bar colours where KWin takes the title bars from it
/// ([`title_bar_source`]), and `[General] AccentColor` where the automatic
/// switch is on ([`other_look_and_feel`]), as the reader reads them only then.
/// A key the file does not state, and a string the reader takes as written
/// (a theme's or a scheme's name), is not checked; a colour of the Window
/// or the Header groups the reader reads in one of the other forms measured
/// there ([`SchemeKey::Colour`]: `#rrggbb`, a name, four numbers) is read as
/// written, and a value with a comma in a form measured as a missing key
/// ([`SchemeKey::Missing`]: KConfig's default, which the reader states, as
/// kde-more.md K1234 and K1241 measured) is read as KDE reads it: neither is
/// reported. A key of the sections `skip`, whose values never reach the
/// colours, is not checked either. This is the channel that reports a key
/// whose value the preset stands in for where the model requires one
/// (`SystemOverrides::diagnostics`, source `source`: `kdeglobals`, or a
/// colour scheme file's, [`SCHEME_FILE_SOURCE`]).
fn unread_values(ini: &Ini, source: &'static str, skip: &[&str]) -> Vec<DiagnosticEntry> {
    const HINT_STYLES: &[&str] = &["hintnone", "hintslight", "hintmedium", "hintfull"];
    const SUBPIXEL_ORDERS: &[&str] = &["none", "rgb", "bgr", "vrgb", "vbgr"];
    const EFFECT_KEYS: [(&str, ValueKind); 8] = [
        ("Enable", ValueKind::Bool),
        ("IntensityEffect", ValueKind::Whole64),
        ("IntensityAmount", ValueKind::Finite32),
        ("ColorEffect", ValueKind::Whole64),
        ("ColorAmount", ValueKind::Finite32),
        ("Color", ValueKind::Colour),
        ("ContrastEffect", ValueKind::Whole64),
        ("ContrastAmount", ValueKind::Finite32),
    ];
    let mut keys: Vec<(&str, &str, ValueKind)> = vec![
        ("KDE", "CursorBlinkRate", ValueKind::Whole32),
        ("KDE", "AnimationDurationFactor", ValueKind::Finite32),
        ("KDE", "contrast", ValueKind::Whole32),
        ("KDE", "frameContrast", ValueKind::Finite64),
        ("KDE", "AutomaticLookAndFeel", ValueKind::Bool),
        ("General", "XftAntialias", ValueKind::Bool),
        ("General", "XftHintStyle", ValueKind::OneOf(HINT_STYLES)),
        ("General", "XftSubPixel", ValueKind::OneOf(SUBPIXEL_ORDERS)),
        ("General", "font", ValueKind::Font),
        ("General", "fixed", ValueKind::Font),
        ("General", "smallestReadableFont", ValueKind::Font),
        ("General", "menuFont", ValueKind::Font),
        ("General", "toolBarFont", ValueKind::Font),
        ("WM", "activeFont", ValueKind::Font),
        ("WM", "frame", ValueKind::Colour),
        ("WM", "inactiveFrame", ValueKind::Colour),
        (
            "ColorEffects:Inactive",
            "ChangeSelectionColor",
            ValueKind::Bool,
        ),
    ];
    const PAIR: &[&str] = &["BackgroundNormal", "ForegroundNormal"];
    const DECORATIONS: &[&str] = &[
        "BackgroundNormal",
        "ForegroundNormal",
        "ForegroundInactive",
        "BackgroundAlternate",
        "DecorationFocus",
        "DecorationHover",
    ];
    for (section, set_keys) in [
        (WINDOW, DECORATIONS),
        (
            WINDOW,
            &[
                "ForegroundNegative",
                "ForegroundNeutral",
                "ForegroundPositive",
                "ForegroundActive",
            ][..],
        ),
        ("Colors:View", DECORATIONS),
        ("Colors:View", &["ForegroundLink", "ForegroundVisited"][..]),
        (HEADER, PAIR),
        (HEADER_INACTIVE, PAIR),
        (HEADER_INACTIVE, &["ForegroundNegative"][..]),
        ("Colors:Tooltip", PAIR),
        ("Colors:Button", PAIR),
        ("Colors:Button", &["DecorationHover"][..]),
        ("Colors:Selection", PAIR),
    ] {
        keys.extend(
            set_keys
                .iter()
                .map(|key| (section, *key, ValueKind::Colour)),
        );
    }
    if title_bar_source(ini) == TitleBarSource::Window {
        keys.extend(
            PAIR.iter()
                .map(|key| (WINDOW_INACTIVE, *key, ValueKind::Colour)),
        );
    }
    if !has_group(ini, HEADER_INACTIVE) {
        keys.push((HEADER, "ForegroundNegative", ValueKind::Colour));
    }
    for section in ["ColorEffects:Inactive", "ColorEffects:Disabled"] {
        keys.extend(EFFECT_KEYS.map(|(key, kind)| (section, key, kind)));
    }
    if title_bar_source(ini) == TitleBarSource::Wm {
        keys.extend(
            [
                "activeBackground",
                "activeForeground",
                "inactiveBackground",
                "inactiveForeground",
            ]
            .map(|key| ("WM", key, ValueKind::Colour)),
        );
    }
    if other_look_and_feel(ini).is_some() {
        keys.push(("General", "AccentColor", ValueKind::Colour));
    }
    // The Window and the Header groups' colours in every form the reader reads there
    let read_as_written = |section: &str, key: &str| {
        matches!(section, WINDOW | HEADER | HEADER_INACTIVE)
            && matches!(
                scheme_key(ini, section, key),
                SchemeKey::Colour(_) | SchemeKey::Missing
            )
    };
    keys.into_iter()
        .filter_map(|(section, key, kind)| {
            let value = ini.get(section, key)?;
            if skip.contains(&section) || read_as_written(section, key) {
                return None;
            }
            let why = kind.refusal(&value)?;
            Some(DiagnosticEntry::new(
                source,
                format!("[{section}] {key} {value:?} {why}"),
            ))
        })
        .collect()
}

/// The font rendering `ini` states in `[General]`, where Plasma's font
/// settings write the user's choice before handing it to fontconfig
/// (plasma-workspace v6.8.4 `kcms/fonts/fontsaasettings.cpp`
/// `FontAASettingsStore::save`), each key in the spelling of
/// `kcms/fonts/kxftconfig.cpp` `KXftConfig::toStr`: `XftAntialias` (a
/// KConfig boolean), `XftHintStyle` (`hintnone`, `hintslight`, `hintmedium`,
/// `hintfull`) and `XftSubPixel` (`none`, `rgb`, `bgr`, `vrgb`, `vbgr`). A
/// key that is missing, empty (the settings' "vendor default") or spelt
/// otherwise states nothing. Antialiasing is `None` where `XftAntialias` is
/// false, else greyscale where `XftSubPixel` is `none` and by subpixel where
/// it names an order. A missing key stays unstated, as the two kinds of
/// program get different values for it: an X11 program under XWayland gets
/// what `plasma-setup-xwayland` fills in (plasma-workspace v6.8.4
/// `startkde/plasma-setup-xwayland/main.cpp`, `main`: antialiasing on,
/// `hintslight`, `rgb`), a native Wayland Qt program fontconfig's own
/// settings, which Plasma's font settings write
/// (`kcms/fonts/kxftconfig.cpp`). A written key is read as written: every
/// Apply of the Fonts page writes what the page shows, and the page shows
/// `none` and `hintnone` also where no fontconfig file, the system's or the
/// user's, sets the value (`FontAASettingsStore::load`, `save`). An X11
/// program that reads the X resources then gets exactly these values; Qt
/// under KDE takes fontconfig's under every platform plug-in, so [`read`]
/// lays fontconfig's hint style over the one read here
/// ([`fontconfig_hinting`]). `None` where no field is stated.
fn text_rendering(ini: &Ini) -> Option<TextRendering> {
    let subpixel_order = ini
        .get("General", "XftSubPixel")
        .and_then(|value| match value.trim() {
            "none" => Some(SubpixelOrder::None),
            "rgb" => Some(SubpixelOrder::Rgb),
            "bgr" => Some(SubpixelOrder::Bgr),
            "vrgb" => Some(SubpixelOrder::Vrgb),
            "vbgr" => Some(SubpixelOrder::Vbgr),
            _ => None,
        });
    let antialiasing = match kconfig_bool(ini.get("General", "XftAntialias")) {
        Some(false) => Some(Antialiasing::None),
        Some(true) => subpixel_order.map(|order| match order {
            SubpixelOrder::None => Antialiasing::Grayscale,
            _ => Antialiasing::Subpixel,
        }),
        None => None,
    };
    let hinting = ini
        .get("General", "XftHintStyle")
        .and_then(|value| match value.trim() {
            "hintnone" => Some(FontHinting::None),
            "hintslight" => Some(FontHinting::Slight),
            "hintmedium" => Some(FontHinting::Medium),
            "hintfull" => Some(FontHinting::Full),
            _ => None,
        });
    stated(TextRendering::new(
        antialiasing,
        hinting,
        subpixel_order,
        None,
        None,
    ))
}

/// The hint style fontconfig gives the font `family`, as Qt under KDE takes
/// it (design run 15, Q2: qfontconfigdatabase.cpp `defaultHintStyleFromMatch`
/// at qtbase v6.12.1, which reads the desktop's own setting on no KDE
/// platform), asked through its `fc-match` tool; `None` where that cannot be
/// run or says none ([`hint_style`]).
fn fontconfig_hinting(family: &str) -> Option<FontHinting> {
    hint_style(&crate::detect::stdout_with_timeout(
        "fc-match",
        &[
            "--format=%{hintstyle}",
            &crate::fonts::fontconfig_family(family),
        ],
        crate::detect::SUBPROCESS_TIMEOUT,
    )?)
}

/// The hint style of fontconfig's `hintstyle` value: 0 none, 1 slight, 2
/// medium, 3 full (fontconfig.h `FC_HINT_NONE` to `FC_HINT_FULL`); `None` for
/// anything else.
fn hint_style(value: &str) -> Option<FontHinting> {
    match value.trim() {
        "0" => Some(FontHinting::None),
        "1" => Some(FontHinting::Slight),
        "2" => Some(FontHinting::Medium),
        "3" => Some(FontHinting::Full),
        _ => None,
    }
}

/// `overrides` with the hint style `hinting` gives for the UI font's family,
/// the preset's where the system states none, over the one of
/// [`text_rendering`], which stays where `hinting` gives none; and the title
/// bar font's the same way (`SystemOverrides::kde_title_font_hinting`): the
/// one `hinting` gives for its family, KWin's default ([`FONT_FAMILY`],
/// kde-more.md K1106) where kdeglobals states no `[WM] activeFont`, over
/// [`text_rendering`]'s.
fn lay_hinting(overrides: &mut SystemOverrides, hinting: &impl Fn(&str) -> Option<FontHinting>) {
    let family_of = |font: Option<&OsFont>| {
        font.and_then(|font| font.family.clone())
            .unwrap_or_else(|| Arc::from(FONT_FAMILY))
    };
    let family = family_of(overrides.ui_font.as_ref());
    let title_family = family_of(overrides.title_bar_font.as_ref());
    let written = overrides
        .text_rendering
        .as_ref()
        .and_then(|rendering| rendering.hinting);
    let style = hinting(&family);
    let title_style = if title_family == family {
        style
    } else {
        hinting(&title_family)
    };
    overrides.kde_title_font_hinting = title_style.or(written);
    if let Some(style) = style {
        overrides.text_rendering.get_or_insert_default().hinting = Some(style);
    }
}

/// The colours, contrast scalars and colour effects `ini` states.
fn os_colors(ini: &Ini) -> OsColors {
    let view = |key: &str| color(ini, "Colors:View", key);
    // Of the Window set, where Kirigami's message and badge stand, as they set no `colorSet` of
    // their own (platformtheme.cpp `PlatformThemeData`, controls/InlineMessage.qml,
    // controls/Badge.qml at kirigami v6.33.0); a missing key the client's default
    // (`WINDOW_DEFAULTS`, kde-more.md K1231).
    let status = [
        "ForegroundNegative",
        "ForegroundNeutral",
        "ForegroundPositive",
        "ForegroundActive",
    ]
    .map(|key| window_group_value(ini, key));
    let (title_bar, title_bar_inactive) = title_bars(ini);
    let [kde_title_bar_unread, kde_title_text_unread] = title_bars_unread(
        ini,
        [title_bar, title_bar_inactive],
        title_bars_with_alpha(ini),
    );
    let [
        kde_header_inactive_background_unread,
        kde_header_inactive_foreground_unread,
    ] = header_inactive_unread(ini);
    let surfaces = OsSurfaceOverrides {
        window: window_set(ini),
        view: set(ini, "Colors:View", true),
        header: header_set(ini),
        tooltip: set(ini, "Colors:Tooltip", false),
        title_bar,
        title_bar_inactive,
        button: set(ini, "Colors:Button", false),
        ..OsSurfaceOverrides::default()
    };
    let selection = OsSelectionColors {
        background: color(ini, "Colors:Selection", "BackgroundNormal"),
        foreground: color(ini, "Colors:Selection", "ForegroundNormal"),
        ..OsSelectionColors::default()
    };
    OsColors {
        surfaces: stated(surfaces),
        selection: stated(selection),
        link: view("ForegroundLink"),
        link_visited: view("ForegroundVisited"),
        status: status.iter().any(Option::is_some).then_some(status),
        alternate_row_background: view("BackgroundAlternate"),
        kde_decoration_focus: view("DecorationFocus"),
        kde_decoration_hover: view("DecorationHover"),
        // Parsed as `kde::colors::frame_contrast` and `contrast` parse them,
        // without the defaults those functions put where the setting is
        // unset or not a number (the builder's, spec §8).
        kde_frame_contrast: ini
            .get("KDE", "frameContrast")
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|v| v.is_finite())
            .map(|v| v.clamp(0.0, 1.0)),
        kde_contrast: ini
            .get("KDE", "contrast")
            .and_then(|v| v.trim().parse::<i32>().ok()),
        kde_effects: color_effects(ini),
        kde_button_decoration_hover: color(ini, "Colors:Button", "DecorationHover"),
        kde_window_alternate_background: window_group_value(ini, "BackgroundAlternate"),
        kde_window_decoration_focus: window_group_value(ini, "DecorationFocus"),
        kde_window_decoration_hover: window_group_value(ini, "DecorationHover"),
        kde_title_bars_from_wm: title_bar_source(ini) == TitleBarSource::Wm,
        kde_wm_frame: color(ini, "WM", "frame"),
        kde_wm_inactive_frame: color(ini, "WM", "inactiveFrame"),
        // With the inactive effects on, the preset takes the close colour through them against the
        // inactive bar, in both states (K1190, K1232): none where that bar is unknown (K1254: the
        // close translucent over a bar of four numbers, not measured on the screen)
        kde_title_bar_inactive_negative: inactive_header_negative(ini).filter(|_| {
            let [_, inactive_bar] = kde_title_bar_unread;
            !(inactive_bar && inactive_effects_on(ini))
        }),
        kde_title_text_invalid: title_text_invalid(ini),
        kde_header_unread: ["BackgroundNormal", "ForegroundNormal"]
            .map(|key| header_unknown(ini, HEADER, key)),
        kde_title_bar_unread,
        kde_title_text_unread,
        kde_header_inactive_background_unread,
        kde_header_inactive_foreground_unread,
        kde_view_foreground_unread: states_a_scheme(ini) && view("ForegroundNormal").is_none(),
        // A file that states no scheme leaves the preset's, which has a Header group
        kde_no_header_group: states_a_scheme(ini) && !has_group(ini, HEADER),
        ..OsColors::default()
    }
}

/// The group of the Header colour set.
const HEADER: &str = "Colors:Header";

/// The `[Inactive]` subgroup of the Header colour set, `[Colors:Header][Inactive]`,
/// which the parser names so.
const HEADER_INACTIVE: &str = "Colors:Header][Inactive";

/// KColorScheme's `defaultHeaderColors` `Background` and `Normal`, the Header
/// set's `BackgroundNormal` and `ForegroundNormal` where neither its group nor
/// `[Colors:Window]` states them (kcolorscheme.cpp:201, :203, :330-333 at
/// v6.31.0; rc1 `kde_config/defaults.rs`, `HEADER`).
const HEADER_DEFAULTS: [(&str, [u8; 3]); 2] = [
    ("BackgroundNormal", [222, 224, 226]),
    ("ForegroundNormal", [35, 38, 41]),
];

/// The group of the Window colour set.
const WINDOW: &str = "Colors:Window";

/// The `[Inactive]` subgroup of the Window colour set.
const WINDOW_INACTIVE: &str = "Colors:Window][Inactive";

/// The Window set's twelve keys where its group does not state them, as the
/// client and KWin take them, light and dark alike: `BackgroundNormal` and
/// `ForegroundNormal` KColorScheme's `defaultWindowColors` `Background` and
/// `Normal` (kcolorscheme.cpp `defaultWindowColors`, `loadSerializedColors`
/// at kcolorscheme v6.33.0; kde-more.md K1227, measured, probe Q70: a Breeze
/// Dark file whose Window group lacks both, KWin's title bar and the
/// client's Window and WindowText #eff0f1 and #232629, Breeze Light's); the
/// `ForegroundNegative` KWin's Breeze close button is lit from where the
/// Window group or its `[Inactive]` subgroup lacks it without `[WM]`, and
/// the client's, 218,68,83 (K1225, K1226, measured, probe Q70, light and
/// dark: no colour of the file within 131 of it, nor a scheme file the file
/// names, moving it; K1231, probe Q73, the client); the other nine the
/// client's, each read missing alone in a dark and a light file (K1231,
/// measured, probe Q73): `BackgroundAlternate`, `ForegroundInactive` and
/// `ForegroundLink` Breeze Light's, `ForegroundActive`,
/// `ForegroundVisited`, `ForegroundNeutral`, `ForegroundPositive` and
/// `DecorationFocus` the value both Breezes hold, `DecorationHover` 147,206,233
/// in both, neither Breeze's. Which library holds them not traced (D10).
const WINDOW_DEFAULTS: [(&str, [u8; 3]); 12] = [
    ("BackgroundNormal", [239, 240, 241]),
    ("ForegroundNormal", [35, 38, 41]),
    ("ForegroundNegative", [218, 68, 83]),
    ("BackgroundAlternate", [227, 229, 231]),
    ("ForegroundInactive", [112, 125, 138]),
    ("ForegroundLink", [41, 128, 185]),
    ("ForegroundActive", [61, 174, 233]),
    ("ForegroundVisited", [155, 89, 182]),
    ("ForegroundNeutral", [246, 116, 0]),
    ("ForegroundPositive", [39, 174, 96]),
    ("DecorationFocus", [61, 174, 233]),
    ("DecorationHover", [147, 206, 233]),
];

/// The `ForegroundNegative` KWin's Breeze close button is lit from where the
/// title bars are `[WM]`'s and the Window group lacks the key, 237,21,2, as
/// written, light and dark, the inactive effects on or off, a
/// `[Colors:Window][Inactive]` subgroup's key or none changing nothing,
/// under two `[WM]` sets (kde-more.md K1236, measured, probe Q73: no input
/// file holds it; which library holds it not traced, D10). The client's is
/// 218,68,83 there ([`WINDOW_DEFAULTS`]).
const WM_CLOSE_NEGATIVE: [u8; 3] = [237, 21, 2];

/// The title text KWin draws where the Window set's `ForegroundNormal` is an
/// invalid colour ([`SchemeKey::Invalid`]): black, light and dark, active
/// and inactive (kde-more.md K1235, measured, probe Q73, the inactive
/// effects off).
const INVALID_TITLE_TEXT: [u8; 3] = [0, 0, 0];

/// A colour key of a colour set as KConfig and KColorScheme take it, in the
/// forms measured; every other value the reader does not read is
/// [`SchemeKey::Unread`].
#[derive(Clone, Copy, PartialEq)]
enum SchemeKey {
    /// The colour written: in `[Colors:Window]` and `[Colors:Header]` in
    /// each form [`kconfig_colour`] reads (kde-more.md K1243, K1244,
    /// measured, probe Q74), in `[Colors:Header][Inactive]` its
    /// `ForegroundNormal` too (K1252, probe Q76) and its `BackgroundNormal`
    /// in three numbers, `#rrggbb` or four numbers (K1254), elsewhere three
    /// numbers.
    Colour(Color),
    /// Not there, or, in `[Colors:Window]`, and in `[Colors:Header]` and
    /// `[Colors:Header][Inactive]` where the file has both, a value with a
    /// comma that is no colour in one of the shapes measured on that key
    /// ([`CommaShape`]), which the client and KWin fill as a missing key
    /// (kde-more.md K1234, probe Q73; K1241, probe Q74: a Header value
    /// Window's, for the subgroup too; K1252, K1253, K1255, probe Q76;
    /// measured, light and dark); under a lone `[Colors:Header]` its
    /// `ForegroundNormal` alike (K1251).
    Missing,
    /// In the same groups, an empty value or a lower-case word that names
    /// no colour ([`is_invalid_word`]): an invalid colour to the client
    /// (`isValid()` false) and to KWin, which draws the title black and the
    /// caption buttons' glyphs and fills it lights from it not at all
    /// (K1235, probe Q73: Window's "abc" and empty; K1242, probe Q74: the
    /// same in the Header groups, a bar black where it is the background;
    /// K1251, K1252, probe Q76: a lone Header's `ForegroundNormal` and the
    /// subgroup's; measured, light and dark).
    Invalid,
    /// A value the reader does not read in any other form, such as `#f00`,
    /// an upper-case word, two numbers with spaces or four with a sign, a
    /// comma shape not measured in its group and key
    /// ([`is_measured_comma_form`]); under a lone
    /// `[Colors:Header]` a value no colour in a key other than
    /// `ForegroundNormal`; in the Window set's `[Inactive]` subgroup a value
    /// no three numbers; in `[Colors:Header][Inactive]` a colour form not
    /// measured there (not measured: none, and no other key stands in for
    /// it).
    Unread,
}

/// A shape of a value with a comma that is no colour, which KWin and the
/// client took as a missing key where it was measured ([`SchemeKey::Missing`]).
#[derive(Clone, Copy, PartialEq)]
enum CommaShape {
    /// Two fields of digits ("10,20": kde-more.md K1234 in `[Colors:Window]`;
    /// K1241 in the Header groups).
    TwoNumbers,
    /// Three fields, one a single lower-case ASCII letter and two of digits
    /// ("300,x,12": K1234, K1241).
    LowerLetterAmongNumbers,
    /// Three fields, one a single upper-case ASCII letter and two of digits
    /// ("300,X,12": K1251 to K1253, K1255).
    UpperLetterAmongNumbers,
    /// Three fields of digits, a number past 255 among them ("300,40,12":
    /// K1234, in `[Colors:Window]`).
    NumberPast255,
    /// Three fields of a single lower-case ASCII letter each ("a,b,c":
    /// K1251 to K1253, K1255).
    ThreeLetters,
    /// Five fields of digits ("1,2,3,4,5": K1255, in `[Colors:Window]`).
    FiveNumbers,
}

/// The shape of `value`, a value with a comma that is no colour, where it is
/// one of [`CommaShape`]'s.
fn comma_shape(value: &str) -> Option<CommaShape> {
    let fields: Vec<&str> = value.split(',').collect();
    let digits = |field: &&str| !field.is_empty() && field.bytes().all(|b| b.is_ascii_digit());
    let lower = |field: &&str| field.len() == 1 && field.bytes().all(|b| b.is_ascii_lowercase());
    let upper = |field: &&str| field.len() == 1 && field.bytes().all(|b| b.is_ascii_uppercase());
    let count = |of: &dyn Fn(&&str) -> bool| fields.iter().filter(|field| of(field)).count();
    match fields.len() {
        2 if count(&digits) == 2 => Some(CommaShape::TwoNumbers),
        3 if count(&digits) == 2 && count(&lower) == 1 => Some(CommaShape::LowerLetterAmongNumbers),
        3 if count(&digits) == 2 && count(&upper) == 1 => Some(CommaShape::UpperLetterAmongNumbers),
        3 if count(&digits) == 3 && crate::kde::parse_rgb(value).is_none() => {
            Some(CommaShape::NumberPast255)
        }
        3 if count(&lower) == 3 => Some(CommaShape::ThreeLetters),
        5 if count(&digits) == 5 => Some(CommaShape::FiveNumbers),
        _ => None,
    }
}

/// Whether `value` has a comma shape ([`comma_shape`]) measured as a missing
/// key in `section`'s `key`, each shape on the keys its row read, every other
/// key unread ([`SchemeKey::Unread`]):
///
/// * `[Colors:Window]`: two numbers and a lower-case letter among numbers
///   in every key (kde-more.md K1234: on `BackgroundNormal`,
///   `ForegroundNormal` and `ForegroundNegative` in KWin and the client, on
///   all twelve keys in the client); three numbers, one past 255, in
///   `BackgroundNormal` (K1234); an upper-case letter among numbers, three
///   letters and five numbers in `ForegroundNormal` and `ForegroundNegative`
///   (K1255);
/// * the Header groups where the file has both (`both_headers`): two numbers
///   and a lower-case letter among numbers in `BackgroundNormal`,
///   `ForegroundNormal` and `ForegroundNegative` (K1241); an upper-case
///   letter among numbers and three letters in `ForegroundNormal` (K1252,
///   K1253);
/// * a lone `[Colors:Header]`: an upper-case letter among numbers and three
///   letters in `ForegroundNormal` (K1251).
fn is_measured_comma_form(section: &str, key: &str, value: &str, both_headers: bool) -> bool {
    use CommaShape::{
        FiveNumbers, LowerLetterAmongNumbers, NumberPast255, ThreeLetters, TwoNumbers,
        UpperLetterAmongNumbers,
    };
    let Some(shape) = comma_shape(value) else {
        return false;
    };
    let foreground = key == "ForegroundNormal";
    let foreground_or_negative = foreground || key == "ForegroundNegative";
    let numeric_keys = foreground_or_negative || key == "BackgroundNormal";
    match (section, shape) {
        (WINDOW, TwoNumbers | LowerLetterAmongNumbers) => true,
        (WINDOW, NumberPast255) => key == "BackgroundNormal",
        (WINDOW, UpperLetterAmongNumbers | ThreeLetters | FiveNumbers) => foreground_or_negative,
        (HEADER | HEADER_INACTIVE, TwoNumbers | LowerLetterAmongNumbers) => {
            both_headers && numeric_keys
        }
        (HEADER | HEADER_INACTIVE, UpperLetterAmongNumbers | ThreeLetters) => foreground,
        _ => false,
    }
}

/// Whether `value` is no colour that KWin and the client hold as an invalid
/// one (kde-more.md K1235, K1242): empty, or a word of lower-case ASCII
/// letters that is no colour name
/// ([`SVG_COLOUR_KEYWORDS`](crate::kde::colors::SVG_COLOUR_KEYWORDS); "abc" measured,
/// the rest by the cited list, whose names doc.qt.io's `QColor` gives as
/// valid, an unknown one invalid) and not `transparent`, which that page
/// names too (not measured).
fn is_invalid_word(value: &str) -> bool {
    value.is_empty()
        || (value.bytes().all(|b| b.is_ascii_lowercase())
            && value != "transparent"
            && kconfig_colour(value).is_none())
}

/// The colour set's `key` in `section` (`[Colors:Window]`, the Header set's
/// groups or an `[Inactive]` subgroup) as [`SchemeKey`] sorts it, by the
/// forms measured in each.
fn scheme_key(ini: &Ini, section: &str, key: &str) -> SchemeKey {
    let Some(value) = ini.get(section, key) else {
        return SchemeKey::Missing;
    };
    let both_headers = has_group(ini, HEADER) && has_group(ini, HEADER_INACTIVE);
    let foreground = key == "ForegroundNormal";
    // (every colour form read, malformed values sorted as measured)
    let (forms, sorted) = match section {
        WINDOW => (true, true),
        HEADER => (true, both_headers || foreground),
        // K1252: ForegroundNormal in every form; K1254: BackgroundNormal as `#rrggbb` and as four
        // numbers
        HEADER_INACTIVE => (
            foreground
                || (key == "BackgroundNormal"
                    && (value.starts_with('#') || value.split(',').count() == 4)),
            true,
        ),
        _ => (false, false),
    };
    let colour = if forms {
        kconfig_colour(&value)
    } else {
        color(ini, section, key)
    };
    let measured_comma = is_measured_comma_form(section, key, &value, both_headers);
    match colour {
        Some(colour) => SchemeKey::Colour(colour),
        None if sorted && measured_comma => SchemeKey::Missing,
        None if sorted && is_invalid_word(&value) => SchemeKey::Invalid,
        None => SchemeKey::Unread,
    }
}

/// Whether the file states a colour scheme, a `[Colors:*]` group: where it
/// lacks `[Colors:Window]` then, KWin and the client take the Window set's
/// defaults, Breeze Light's in a dark scheme too ([`WINDOW_DEFAULTS`];
/// kde-more.md K1239, with both Header groups, K1240, with neither,
/// measured, probe Q74, light and dark). A file without one states no
/// scheme (not measured as such: the preset's).
fn states_a_scheme(ini: &Ini) -> bool {
    ini.get_map_ref()
        .iter()
        .any(|(section, keys)| section.starts_with("Colors:") && !keys.is_empty())
}

/// The Window set's `key` in `section` as KColorScheme reads it: the
/// section's colour, else, where the key is missing ([`SchemeKey::Missing`]),
/// the default ([`WINDOW_DEFAULTS`]), so a key the `[Inactive]` subgroup
/// lacks is not the active group's; none where it is an invalid colour, which
/// the client holds as no colour (kde-more.md K1235), or unread.
fn window_value(ini: &Ini, section: &str, key: &str) -> Option<Color> {
    match scheme_key(ini, section, key) {
        SchemeKey::Colour(colour) => Some(colour),
        SchemeKey::Missing => default_of(&WINDOW_DEFAULTS, key),
        SchemeKey::Invalid | SchemeKey::Unread => None,
    }
}

/// [`window_value`] where the file states a scheme ([`states_a_scheme`]),
/// its Window group or not, none without one, as no window colour is stated
/// then.
fn window_group_value(ini: &Ini, key: &str) -> Option<Color> {
    states_a_scheme(ini)
        .then(|| window_value(ini, WINDOW, key))
        .flatten()
}

/// The colour KWin draws for an invalid colour where it is a title bar's
/// text or, in the Header groups, its background, with the inactive effects
/// off ([`INVALID_TITLE_TEXT`]; kde-more.md K1235, K1242); with them on not
/// measured, none.
fn invalid_title_colour(ini: &Ini) -> Option<Color> {
    let [r, g, b] = INVALID_TITLE_TEXT;
    (!inactive_effects_on(ini)).then(|| Color::from_srgb8(r, g, b, u8::MAX))
}

/// Whether the `BackgroundNormal` the title bar takes from `section` is
/// written as four numbers, a colour with its alpha: the section's own, or,
/// where `header` and the section lacks the key, `[Colors:Window]`'s, which
/// the Header set takes then ([`header_value`]). KWin's window capture held
/// such a bar at another alpha than the key's (#c00000ff for alpha 128) and
/// what it shows on the screen was not measured (kde-more.md K1254, probe
/// Q76), so the title bar's fill is unknown ([`title_bars_unread`]); the
/// client's Window or Header background is the colour with its alpha
/// (K1254: Kirigami's `backgroundColor` #800000ff, active and inactive), so
/// the title bar's colours keep it for the client's side.
fn background_with_alpha(ini: &Ini, section: &str, header: bool) -> bool {
    const KEY: &str = "BackgroundNormal";
    let four = |section: &str| {
        matches!(scheme_key(ini, section, KEY), SchemeKey::Colour(_))
            && ini
                .get(section, KEY)
                .is_some_and(|value| value.split(',').count() == 4)
    };
    four(section) || (header && scheme_key(ini, section, KEY) == SchemeKey::Missing && four(WINDOW))
}

/// The title bar's colour `key` KWin takes from the Window set's `section`:
/// [`window_value`]'s, but black for an invalid `ForegroundNormal` with the
/// inactive effects off ([`invalid_title_colour`]); a background of four
/// numbers the colour with its alpha, KWin's bar then unknown
/// ([`background_with_alpha`]).
fn window_title_value(ini: &Ini, section: &str, key: &str) -> Option<Color> {
    match scheme_key(ini, section, key) {
        SchemeKey::Invalid if key == "ForegroundNormal" => invalid_title_colour(ini),
        _ => window_value(ini, section, key),
    }
}

/// The title bar's colour `key` KWin takes from the Header set's `section`:
/// [`header_value`]'s, but black for an invalid `BackgroundNormal` with the
/// inactive effects off, the state's bar (kde-more.md K1242, measured, probe
/// Q74, light and dark, both Header groups; [`invalid_title_colour`]), and
/// for an invalid `ForegroundNormal` the effects off or on, the state's title
/// (K1242; K1251 to K1253, probe Q76: under the lone Header group and both,
/// the active title black with the effects on too, and the inactive one,
/// with them on, black taken through the effects as a valid colour); a
/// background of four numbers the colour with its alpha, KWin's bar then
/// unknown ([`background_with_alpha`]).
fn header_title_value(ini: &Ini, section: &str, key: &str) -> Option<Color> {
    match scheme_key(ini, section, key) {
        SchemeKey::Invalid if key == "ForegroundNormal" => {
            let [r, g, b] = INVALID_TITLE_TEXT;
            Some(Color::from_srgb8(r, g, b, u8::MAX))
        }
        SchemeKey::Invalid => invalid_title_colour(ini),
        _ => header_value(ini, section, key),
    }
}

/// Whether the active and the inactive title text of `ini` is an invalid
/// `ForegroundNormal` ([`SchemeKey::Invalid`]) of the set KWin reads the
/// title bars from ([`title_bar_source`]), the inactive effects on or off:
/// KWin draws its glyphs and the fills it lights from it not at all, and the
/// title black with the effects off ([`window_title_value`],
/// [`header_title_value`]; kde-more.md K1235, measured, probe Q73, the
/// Window set without its `[Inactive]` subgroup; K1242, probe Q74, the
/// Header group for the active state and `[Colors:Header][Inactive]` for the
/// inactive one; under the Window set with the effects on not measured, the
/// title's colour then not stated). Under the Header set the title is black
/// with the effects on too, and the inactive one, with them on, is no
/// invalid one: KWin draws the black taken through the effects, a valid
/// colour, with its glyphs and fills (K1251 to K1253, probe Q76, the lone
/// Header group and both). The inactive one is the set's `[Inactive]` subgroup's where
/// the file has it; the Window set's subgroup's values the reader sorts as
/// missing or unread alone, never invalid ([`SchemeKey::Unread`]), so that
/// it is false there, and the active one with that subgroup there was not
/// measured either.
fn title_text_invalid(ini: &Ini) -> [bool; 2] {
    let invalid =
        |section: &str| scheme_key(ini, section, "ForegroundNormal") == SchemeKey::Invalid;
    let (group, sub, header) = match title_bar_source(ini) {
        TitleBarSource::Header => (HEADER, HEADER_INACTIVE, true),
        TitleBarSource::Window if states_a_scheme(ini) => (WINDOW, WINDOW_INACTIVE, false),
        TitleBarSource::Window | TitleBarSource::Wm => return [false; 2],
    };
    let inactive = if has_group(ini, sub) { sub } else { group };
    // K1251, K1252: under the Header set with the effects on, the inactive title is the black
    // taken through them, a valid colour whose glyphs and fills KWin draws
    [
        invalid(group),
        invalid(inactive) && !(header && inactive_effects_on(ini)),
    ]
}

/// Whether `ini`'s `[ColorEffects:Inactive]` effects are on, off where the
/// group or its `Enable` is missing (KColorScheme's default).
fn inactive_effects_on(ini: &Ini) -> bool {
    state_effects(ini, "ColorEffects:Inactive", &INACTIVE_DEFAULTS, false)
        .is_some_and(|e| e.enabled)
}

/// Where the title bars `ini` states come from, as KWin chooses (kwin v6.8.4
/// decorationpalette.cpp, `DecorationPalette::update`; kde.md R1).
#[derive(Clone, Copy, PartialEq, Eq)]
enum TitleBarSource {
    /// The Header colour set, the file having its group.
    Header,
    /// The Window colour set, the file having neither the Header's group nor
    /// `[WM]`.
    Window,
    /// `[WM]`'s legacy colours, which KWin takes through no inactive effect.
    Wm,
}

/// Whether KConfig counts the group `name` of `ini` as there: a key in it or
/// in one of its subgroups (`[name][sub]`, which the parser names
/// `name][sub`), an empty group none (kconfig.cpp
/// `KConfigPrivate::hasNonDeletedEntries` at kconfig v6.33.0).
fn has_group(ini: &Ini, name: &str) -> bool {
    let sub = format!("{name}][");
    ini.get_map_ref()
        .iter()
        .any(|(section, keys)| (section == name || section.starts_with(&sub)) && !keys.is_empty())
}

/// The source KWin takes the title bars of `ini` from: the Header set where
/// the file has its group, else the Window set where it has no `[WM]`, else
/// `[WM]`.
fn title_bar_source(ini: &Ini) -> TitleBarSource {
    if has_group(ini, HEADER) {
        TitleBarSource::Header
    } else if has_group(ini, "WM") {
        TitleBarSource::Wm
    } else {
        TitleBarSource::Window
    }
}

/// The title bars `ini` states, active and inactive, as KWin reads them
/// ([`title_bar_source`]): the Header set's or the Window set's
/// `BackgroundNormal` and `ForegroundNormal`, the inactive ones from the
/// set's `[Inactive]` subgroup where the file has it, else the active ones
/// ([`header_title_value`], [`window_title_value`]); else `[WM]`'s four
/// keys, each where stated. Where KWin takes the Window set and the file
/// has no group of it, the Window set's defaults, Breeze Light's (kde-more.md
/// K1240, measured, probe Q74, light and dark); where the file states no
/// scheme ([`states_a_scheme`]), no title bar. KWin's bar reads none of the
/// Window set's other keys, written or missing (K1230, measured, probe Q73,
/// light and dark).
fn title_bars(ini: &Ini) -> (Option<SurfaceColors>, Option<SurfaceColors>) {
    let pairs = |group: &str, inactive: &str, value: fn(&Ini, &str, &str) -> Option<Color>| {
        let inactive = if has_group(ini, inactive) {
            inactive
        } else {
            group
        };
        let pair = |section: &str| {
            surface(
                value(ini, section, "BackgroundNormal"),
                value(ini, section, "ForegroundNormal"),
                None,
            )
        };
        (pair(group), pair(inactive))
    };
    match title_bar_source(ini) {
        TitleBarSource::Header => pairs(HEADER, HEADER_INACTIVE, header_title_value),
        TitleBarSource::Window if states_a_scheme(ini) => {
            pairs(WINDOW, WINDOW_INACTIVE, window_title_value)
        }
        TitleBarSource::Window => (None, None),
        TitleBarSource::Wm => (
            surface(
                color(ini, "WM", "activeBackground"),
                color(ini, "WM", "activeForeground"),
                None,
            ),
            surface(
                color(ini, "WM", "inactiveBackground"),
                color(ini, "WM", "inactiveForeground"),
                None,
            ),
        ),
    }
}

/// Whether the title bars `bars` (active, inactive) that [`title_bars`] read
/// from `ini` leave their background and their text unknown, each by state
/// ([`OsColors::kde_title_bar_unread`], [`OsColors::kde_title_text_unread`]):
/// where KWin reads them from the Header set or the Window set, every colour
/// it draws is one the reader states ([`header_title_value`],
/// [`window_title_value`]: a key missing the default, an invalid text black
/// with the inactive effects off), so one stated none is unread or, with the
/// effects on, invalid (not measured); a background is unknown also where
/// `four`, by state, says it is written as four numbers
/// ([`background_with_alpha`], [`title_bars_with_alpha`]), and under the
/// Header set where the state's Header group and `[Colors:Window]` both lack
/// it (KColorScheme's default, not measured there). Under the Header set
/// without its `[Inactive]` subgroup, the inactive background and text are
/// each unknown also where the Header group lacks the key, the file has
/// `[Colors:Window][Inactive]` and the inactive effects are off (which
/// Window group KWin reads then not measured). With the inactive
/// effects on, the inactive title text, which they take against the inactive
/// bar, is unknown where that bar is. Under `[WM]` none, a missing key being
/// the preset's as before; none where the file states no scheme.
fn title_bars_unread(
    ini: &Ini,
    bars: [Option<SurfaceColors>; 2],
    four: [bool; 2],
) -> [[bool; 2]; 2] {
    let from_a_set = match title_bar_source(ini) {
        TitleBarSource::Header => true,
        TitleBarSource::Window => states_a_scheme(ini),
        TitleBarSource::Wm => false,
    };
    let unread = |of: fn(SurfaceColors) -> Option<Color>| {
        bars.map(|bar| from_a_set && bar.and_then(of).is_none())
    };
    let [[active_bar, inactive_bar], [active_text, inactive_text]] =
        [unread(|bar| bar.background), unread(|bar| bar.foreground)];
    // A Header background the set's group and `[Colors:Window]` both lack: KColorScheme's default,
    // which no row measured under the Header set
    let [active_default, inactive_default] = match title_bar_source(ini) {
        TitleBarSource::Header => {
            let missing =
                |section: &str| scheme_key(ini, section, "BackgroundNormal") == SchemeKey::Missing;
            let inactive = if has_group(ini, HEADER_INACTIVE) {
                HEADER_INACTIVE
            } else {
                HEADER
            };
            [HEADER, inactive].map(|section| missing(section) && missing(WINDOW))
        }
        TitleBarSource::Window | TitleBarSource::Wm => [false; 2],
    };
    // The Header group without its `[Inactive]` subgroup, `[Colors:Window][Inactive]` there and the
    // inactive effects off: a key the Header group lacks, which KWin takes from the Window set,
    // not measured there, as for the client ([`header_inactive_unread`])
    let window_subgroup = |key: &str| {
        title_bar_source(ini) == TitleBarSource::Header
            && !has_group(ini, HEADER_INACTIVE)
            && has_group(ini, WINDOW_INACTIVE)
            && !inactive_effects_on(ini)
            && scheme_key(ini, HEADER, key) == SchemeKey::Missing
    };
    let [active_four, inactive_four] = four.map(|four| from_a_set && four);
    let inactive_bar =
        inactive_bar || inactive_four || inactive_default || window_subgroup("BackgroundNormal");
    [
        [active_bar || active_four || active_default, inactive_bar],
        [
            active_text,
            inactive_text
                || (inactive_bar && inactive_effects_on(ini))
                || window_subgroup("ForegroundNormal"),
        ],
    ]
}

/// Whether the active and the inactive title bar's `BackgroundNormal`, as
/// [`title_bars`] reads it from `ini`, is written as four numbers
/// ([`background_with_alpha`]): the Header group's and the
/// `[Colors:Header][Inactive]` subgroup's where the file has it, else the
/// Header group's, under the Header set; the Window group's and its
/// `[Inactive]` subgroup's alike under the Window set; none under `[WM]`.
fn title_bars_with_alpha(ini: &Ini) -> [bool; 2] {
    let pair = |group: &str, inactive: &str, header: bool| {
        let inactive = if has_group(ini, inactive) {
            inactive
        } else {
            group
        };
        [
            background_with_alpha(ini, group, header),
            background_with_alpha(ini, inactive, header),
        ]
    };
    match title_bar_source(ini) {
        TitleBarSource::Header => pair(HEADER, HEADER_INACTIVE, true),
        TitleBarSource::Window => pair(WINDOW, WINDOW_INACTIVE, false),
        TitleBarSource::Wm => [false; 2],
    }
}

/// Whether the Header set's `key` in `section` (its group or its `[Inactive]`
/// subgroup) is a colour the client has that the reader does not know, where
/// the file states a scheme ([`OsColors::kde_header_unread`]): none as
/// [`header_value`] reads it (invalid, the client's Kirigami property
/// invalid, kde-more.md K1242, measured, probe Q74; or unread), or a
/// `BackgroundNormal` the section and `[Colors:Window]` both lack: with the
/// Header group there not measured, without it the client's Breeze Light's
/// Header colour (K1240), not the Window set's the preset lays in its place.
fn header_unknown(ini: &Ini, section: &str, key: &str) -> bool {
    let missing = |section: &str| scheme_key(ini, section, key) == SchemeKey::Missing;
    states_a_scheme(ini)
        && (header_value(ini, section, key).is_none()
            || (key == "BackgroundNormal" && missing(section) && missing(WINDOW)))
}

/// Whether the Header set's background and text in the Inactive group,
/// which the tools area and the Header colours of an inactive window take,
/// are unknown to the client ([`OsColors::kde_header_inactive_background_unread`],
/// [`OsColors::kde_header_inactive_foreground_unread`]): with the Header
/// group, the `[Colors:Header][Inactive]` subgroup's where the file has it,
/// else the Header group's ([`header_unknown`]); without it the active ones,
/// the client's Header set then the Window set's in both groups, through the
/// inactive effects where they are on (measured, probe Q73, its
/// `analysis/client.txt`, light and dark: under `[WM]`, K1236's
/// `wmnn_raw_nosub_<s>` and `wmnn_fx_nosub_<s>`; with
/// `[Colors:Window][Inactive]` and the effects on, `wmnn_fx_<s>` and, without
/// `[WM]`, `fxpart_<s>`, the subgroup not read); with that subgroup and the
/// effects off not measured, both unknown; likewise, with the Header group
/// and without its `[Inactive]` subgroup, a key the Header group lacks, which
/// the client takes from the Window set, not measured with that subgroup and
/// the effects off. Where the file states no scheme ([`states_a_scheme`]) and
/// has `[WM]`, each where `[WM]` states the inactive title bar's
/// (`inactiveBackground`, `inactiveForeground`), which the inactive Header
/// set takes there but the client does not read for it (probe Q73), the
/// client's Header set then the one it has without a scheme, not measured;
/// both with the inactive effects on, which the title bar's colours under
/// `[WM]` do not take. With the inactive effects on, the text, which they
/// take against the background, is unknown also where the background is.
fn header_inactive_unread(ini: &Ini) -> [bool; 2] {
    if !states_a_scheme(ini) && title_bar_source(ini) == TitleBarSource::Wm {
        // With the inactive effects on, both: the title bar's colours under `[WM]` take no effect,
        // so the preset's kept there would not be taken through them (not measured either)
        let fx = inactive_effects_on(ini);
        let [background, foreground] =
            ["inactiveBackground", "inactiveForeground"].map(|key| color(ini, "WM", key).is_some());
        return [background || fx, foreground || fx];
    }
    let window_subgroup_unknown = has_group(ini, WINDOW_INACTIVE) && !inactive_effects_on(ini);
    let section = if !has_group(ini, HEADER) {
        if window_subgroup_unknown {
            return [true; 2];
        }
        HEADER
    } else if has_group(ini, HEADER_INACTIVE) {
        HEADER_INACTIVE
    } else {
        HEADER
    };
    let unknown = |key: &str| {
        header_unknown(ini, section, key)
            || (section == HEADER
                && window_subgroup_unknown
                && scheme_key(ini, HEADER, key) == SchemeKey::Missing)
    };
    let background = unknown("BackgroundNormal");
    let foreground = unknown("ForegroundNormal") || (background && inactive_effects_on(ini));
    [background, foreground]
}

/// The `ForegroundNegative` KWin's Breeze close button is lit from, in an
/// active window too, as `ini` states it, by the title bars' source
/// ([`title_bar_source`]):
///
/// * the Header set: `[Colors:Header][Inactive]`'s where the file has that
///   subgroup, else the Header group's, as the inactive title bar is
///   ([`title_bars`]) (kde-more.md K1150); where the chosen group lacks the
///   key, the Window set's, never the Header group's (K1168 the subgroup
///   without the key; K1248, probe Q75, the same with the Header group's key
///   there, the effects off and on; K1169 the Header group without the key and without
///   the subgroup, light and dark; K1233, probe Q73, the same with the
///   inactive effects on); the Header group's own key without the subgroup,
///   the inactive effects on or off (K1213 to K1215, probe Q71, light and
///   dark); where the Window group lacks it too, the built-in 218,68,83
///   ([`WINDOW_DEFAULTS`]): with both Header groups the effects on or off
///   (K1237, measured with Breeze's `[WM]` in the file; without `[WM]`
///   extrapolated, as `[WM]` changed nothing under the Header groups in
///   K1170 and K1211), with the Header group alone the effects on (K1233)
///   or off, `[WM]` there or not (K1238, probe Q74, light and dark); a
///   Header value with a comma in a form measured as a missing key, the
///   subgroup's too (K1241); an invalid one none: an invalid
///   `[Colors:Header][Inactive]` negative draws no close fill (K1242); a
///   Header key the reader does not read ([`SchemeKey::Unread`]) none, the
///   Window set's not standing in for it (not measured);
/// * the Window set: `[Colors:Window][Inactive]`'s where the file has that
///   subgroup (K1189, light and dark), else the Window group's (K1167,
///   K1187); where the subgroup lacks the key, the built-in 218,68,83, not
///   the Window group's (K1189, K1225, K1226, light and dark), and where the
///   Window group lacks it without the subgroup the same (K1226, K1227),
///   the `[ColorEffects:Inactive]` effects on or off (K1232, probe Q73,
///   light and dark);
/// * `[WM]`: the Window group's, a `[Colors:Window][Inactive]` subgroup's
///   changing nothing (K1152; K1191, light and dark); where the Window group
///   lacks it, 237,21,2 ([`WM_CLOSE_NEGATIVE`]; K1236, probe Q73).
///
/// The built-in colours where the file states a scheme ([`states_a_scheme`]),
/// its Window group or not (K1239, K1240, probe Q74: without the Window
/// group 218,68,83, or under `[WM]` 237,21,2); none without one (not read).
/// A Window key that is an invalid colour
/// ([`SchemeKey::Invalid`]) gives none: an empty `[Colors:Window]
/// ForegroundNegative` lights no close fill and draws no close glyph at rest
/// (K1235, measured, probe Q73, without the Header groups and `[WM]`); one
/// with a comma in a form measured counts as missing (K1234); an unread key
/// none.
fn inactive_header_negative(ini: &Ini) -> Option<Color> {
    const KEY: &str = "ForegroundNegative";
    // The section's key, else, where it is missing and the file states a scheme, `missing`.
    let negative = |section: &str, missing: Option<Color>| match scheme_key(ini, section, KEY) {
        SchemeKey::Colour(colour) => Some(colour),
        SchemeKey::Missing => missing.filter(|_| states_a_scheme(ini)),
        SchemeKey::Invalid | SchemeKey::Unread => None,
    };
    // The Header section's key, else, where it is missing, the Window set's.
    let header = |section: &str, missing: Option<Color>| match scheme_key(ini, section, KEY) {
        SchemeKey::Colour(colour) => Some(colour),
        SchemeKey::Missing => negative(WINDOW, missing),
        SchemeKey::Invalid | SchemeKey::Unread => None,
    };
    let built_in = default_of(&WINDOW_DEFAULTS, KEY);
    match title_bar_source(ini) {
        TitleBarSource::Header if has_group(ini, HEADER_INACTIVE) => {
            header(HEADER_INACTIVE, built_in)
        }
        TitleBarSource::Header => header(HEADER, built_in),
        TitleBarSource::Window if has_group(ini, WINDOW_INACTIVE) => {
            negative(WINDOW_INACTIVE, built_in)
        }
        TitleBarSource::Window => negative(WINDOW, built_in),
        TitleBarSource::Wm => wm_close_negative(ini),
    }
}

/// The negative KWin's Breeze close button is lit from where it takes the
/// title bars from `[WM]`: `[Colors:Window] ForegroundNegative` as written,
/// a `[Colors:Window][Inactive]` subgroup's changing nothing (kde-more.md
/// K1152, K1191); where it is missing, 237,21,2 ([`WM_CLOSE_NEGATIVE`];
/// K1236, probe Q73; K1240, probe Q74, without a Window group); an invalid
/// or unread one none; none where the file states no scheme.
fn wm_close_negative(ini: &Ini) -> Option<Color> {
    match scheme_key(ini, WINDOW, "ForegroundNegative") {
        SchemeKey::Colour(colour) => Some(colour),
        SchemeKey::Missing => {
            let [r, g, b] = WM_CLOSE_NEGATIVE;
            states_a_scheme(ini).then(|| Color::from_srgb8(r, g, b, u8::MAX))
        }
        SchemeKey::Invalid | SchemeKey::Unread => None,
    }
}

/// The Window set `ini` states: where the file has a Window group, its
/// `BackgroundNormal`, `ForegroundNormal` and `ForegroundInactive`
/// ([`window_group_value`]), a missing one the default, Breeze Light's
/// ([`WINDOW_DEFAULTS`]; kde-more.md K1227, measured, probe Q70: a Breeze
/// Dark file without the first two gave the client's Window and WindowText
/// #eff0f1 and #232629; K1231, probe Q73: ForegroundInactive #707d8a), an
/// invalid one none (K1235: the client's WindowText invalid, what it draws
/// with it not measured); without the group the defaults alike where the
/// file states a scheme (K1239, K1240, probe Q74: the client's Window
/// #eff0f1 and WindowText #232629 in a dark scheme too), none where it
/// states none ([`states_a_scheme`]).
fn window_set(ini: &Ini) -> Option<SurfaceColors> {
    if !states_a_scheme(ini) {
        return None;
    }
    surface(
        window_group_value(ini, "BackgroundNormal"),
        window_group_value(ini, "ForegroundNormal"),
        window_group_value(ini, "ForegroundInactive"),
    )
}

/// The Header set `ini` states, `[Colors:Header]`'s `BackgroundNormal` and
/// `ForegroundNormal` each where it is a colour ([`SchemeKey::Colour`]: the
/// client's Kirigami Header set took each form read, kde-more.md K1244,
/// probe Q74); a missing one, or one with a comma in a form measured, none,
/// the Window set's standing in for it where the system's colours are laid
/// (K1241, measured, probe Q74: the client's Header set Window's); an
/// invalid or unread one none ([`OsColors::kde_header_unread`]).
fn header_set(ini: &Ini) -> Option<SurfaceColors> {
    let value = |key: &str| match scheme_key(ini, HEADER, key) {
        SchemeKey::Colour(colour) => Some(colour),
        SchemeKey::Missing | SchemeKey::Invalid | SchemeKey::Unread => None,
    };
    surface(value("BackgroundNormal"), value("ForegroundNormal"), None)
}

/// The colour `defaults` holds for `key`.
fn default_of(defaults: &[(&str, [u8; 3])], key: &str) -> Option<Color> {
    defaults
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, [r, g, b])| Color::from_srgb8(*r, *g, *b, u8::MAX))
}

/// The Header set's `key` in `section` (its group or its `[Inactive]`
/// subgroup) as KColorScheme reads it: the section's value, else
/// `[Colors:Window]`'s, else KColorScheme's default ([`HEADER_DEFAULTS`]), so
/// a key the `[Inactive]` subgroup lacks is not the active group's
/// (kcolorscheme.cpp:330-351 at v6.31.0; rc1 `kde_config/mod.rs`,
/// `inactive_value`, `default_value`; kde-more.md K1246 to K1248, measured,
/// probe Q75, light and dark, the effects off and on: Window's
/// `BackgroundNormal`, `ForegroundNormal` and `ForegroundNegative`,
/// `[Colors:Window][Inactive]`'s not used); a
/// value of the section with a comma in a form measured is Window's alike,
/// in the subgroup too (kde-more.md K1241, measured, probe Q74, light and
/// dark). `[Colors:Window]`'s counts as
/// missing where it is a value with a comma in a form measured, as KConfig
/// takes it (K1234), and gives none where it is an invalid colour, which was
/// read under the Window set alone (K1235). A value of the section that is
/// an invalid colour (K1242) or that the reader does not read
/// ([`SchemeKey::Unread`]) gives none, the Window set's not standing in for
/// it.
fn header_value(ini: &Ini, section: &str, key: &str) -> Option<Color> {
    match scheme_key(ini, section, key) {
        SchemeKey::Colour(colour) => Some(colour),
        SchemeKey::Missing => match scheme_key(ini, WINDOW, key) {
            SchemeKey::Colour(colour) => Some(colour),
            SchemeKey::Missing => default_of(&HEADER_DEFAULTS, key),
            SchemeKey::Invalid | SchemeKey::Unread => None,
        },
        SchemeKey::Invalid | SchemeKey::Unread => None,
    }
}

/// One `[ColorEffects:*]` group's keys where unset, as KColorScheme reads
/// them (kcolorscheme.cpp:36-49 at v6.31.0; rc1 `kde_config/defaults.rs`,
/// `DISABLED`, `INACTIVE`): `Enable`, the three effects with their amounts
/// and the colour effect's colour.
struct EffectDefaults {
    enable: bool,
    intensity: KdeIntensityEffect,
    intensity_amount: f32,
    color: KdeColorEffect,
    color_amount: f32,
    color_color: [u8; 3],
    contrast: KdeContrastEffect,
    contrast_amount: f32,
}

/// `[ColorEffects:Disabled]`'s defaults: on, Darken 0.1, no colour effect,
/// Fade 0.65, the colour 56,56,56.
const DISABLED_DEFAULTS: EffectDefaults = EffectDefaults {
    enable: true,
    intensity: KdeIntensityEffect::Darken,
    intensity_amount: 0.1,
    color: KdeColorEffect::None,
    color_amount: 0.0,
    color_color: [56, 56, 56],
    contrast: KdeContrastEffect::Fade,
    contrast_amount: 0.65,
};

/// `[ColorEffects:Inactive]`'s defaults: off, no intensity effect,
/// Desaturate −0.9, Tint 0.25, the colour 112,111,110.
const INACTIVE_DEFAULTS: EffectDefaults = EffectDefaults {
    enable: false,
    intensity: KdeIntensityEffect::None,
    intensity_amount: 0.0,
    color: KdeColorEffect::Desaturate,
    color_amount: -0.9,
    color_color: [112, 111, 110],
    contrast: KdeContrastEffect::Tint,
    contrast_amount: 0.25,
};

/// The colour effects `ini` states: `[ColorEffects:Inactive]` and
/// `[ColorEffects:Disabled]` ([`state_effects`]), each where the file has the
/// group, and `[ColorEffects:Inactive] ChangeSelectionColor`, else its
/// `Enable`, else true, as `kde::colors::inactive_change_selection_color`
/// resolves it; `None` where the file has neither group.
fn color_effects(ini: &Ini) -> Option<KdeColorEffects> {
    let inactive = state_effects(ini, "ColorEffects:Inactive", &INACTIVE_DEFAULTS, false);
    let disabled = state_effects(ini, "ColorEffects:Disabled", &DISABLED_DEFAULTS, true);
    let change = kconfig_bool(ini.get("ColorEffects:Inactive", "ChangeSelectionColor"))
        .or_else(|| kconfig_bool(ini.get("ColorEffects:Inactive", "Enable")));
    (inactive.is_some() || disabled.is_some() || change.is_some()).then(|| {
        KdeColorEffects::new(
            inactive,
            disabled,
            change.unwrap_or(CHANGE_SELECTION_COLOR_DEFAULT),
        )
    })
}

/// The effects of the group `section`, `None` where the file has no such
/// group: each key where stated in a form KConfig converts, else the group's
/// KColorScheme default `defaults`. An effect is KColorScheme's number, 0 to
/// 3 by its enums (rc1 `kde_config/mod.rs`, `effects`); another number is
/// the `None` member. A `disabled` group whose `Enable` is false applies no
/// effect, all three `None`, as KColorScheme then applies none
/// (kcolorscheme.cpp:39-40 at v6.31.0).
fn state_effects(
    ini: &Ini,
    section: &str,
    defaults: &EffectDefaults,
    disabled: bool,
) -> Option<KdeStateEffects> {
    if !ini.get_map_ref().contains_key(section) {
        return None;
    }
    let enabled = kconfig_bool(ini.get(section, "Enable")).unwrap_or(defaults.enable);
    let off = disabled && !enabled;
    let effect = |key: &str| {
        ini.get(section, key)
            .and_then(|value| value.trim().parse::<i64>().ok())
    };
    let amount = |key: &str, default: f32| {
        ini.get(section, key)
            .and_then(|value| value.trim().parse::<f32>().ok())
            .filter(|value| value.is_finite())
            .unwrap_or(default)
    };
    let intensity = match effect("IntensityEffect") {
        None => defaults.intensity,
        Some(1) => KdeIntensityEffect::Shade,
        Some(2) => KdeIntensityEffect::Darken,
        Some(3) => KdeIntensityEffect::Lighten,
        Some(_) => KdeIntensityEffect::None,
    };
    let color_effect = match effect("ColorEffect") {
        None => defaults.color,
        Some(1) => KdeColorEffect::Desaturate,
        Some(2) => KdeColorEffect::Fade,
        Some(3) => KdeColorEffect::Tint,
        Some(_) => KdeColorEffect::None,
    };
    let contrast = match effect("ContrastEffect") {
        None => defaults.contrast,
        Some(1) => KdeContrastEffect::Fade,
        Some(2) => KdeContrastEffect::Tint,
        Some(_) => KdeContrastEffect::None,
    };
    let [r, g, b] = defaults.color_color;
    Some(KdeStateEffects::new(
        enabled,
        if off {
            KdeIntensityEffect::None
        } else {
            intensity
        },
        amount("IntensityAmount", defaults.intensity_amount),
        if off {
            KdeColorEffect::None
        } else {
            color_effect
        },
        amount("ColorAmount", defaults.color_amount),
        color(ini, section, "Color").unwrap_or_else(|| Color::from_srgb8(r, g, b, u8::MAX)),
        if off {
            KdeContrastEffect::None
        } else {
            contrast
        },
        amount("ContrastAmount", defaults.contrast_amount),
    ))
}

/// The window decoration's border size `kwinrc` states, `[org.kde.kdecoration2]`
/// `BorderSizeAuto` (a KConfig boolean as [`kconfig_bool`] reads it) and
/// `BorderSize` (trimmed), each as written, `None` where absent; what they
/// mean for the tools area the `kde-breeze` builder decides.
pub(crate) fn decoration_border_size(kwinrc: &Ini) -> (Option<bool>, Option<Arc<str>>) {
    const GROUP: &str = "org.kde.kdecoration2";
    (
        kconfig_bool(kwinrc.get(GROUP, "BorderSizeAuto")),
        kwinrc
            .get(GROUP, "BorderSize")
            .map(|value| Arc::from(value.trim())),
    )
}

/// The Breeze decoration's button size `breezerc` states, `[Windeco]`
/// `ButtonSize` (trimmed), as written, `None` where absent: the key that
/// sizes the title bar's buttons (kde-more.md K1133, probe Q55); what it
/// means for the title bar the `kde-breeze` builder decides.
pub(crate) fn decoration_button_size(breezerc: &Ini) -> Option<Arc<str>> {
    breezerc
        .get("Windeco", "ButtonSize")
        .map(|value| Arc::from(value.trim()))
}

/// The font DPI Plasma's font settings force, `kcmfonts` `[General]
/// forceFontDPI` (trimmed), as written, `None` where absent; the title bar's
/// sizes were measured at 96 (kde-more.md K1119), and what another value
/// means for them the `kde-breeze` builder decides.
pub(crate) fn forced_font_dpi(kcmfonts: &Ini) -> Option<Arc<str>> {
    kcmfonts
        .get("General", "forceFontDPI")
        .map(|value| Arc::from(value.trim()))
}

/// The pointer `kcminputrc` states, `[Mouse]` `cursorTheme` and `cursorSize`,
/// the size in logical pixels, each by itself (kde-more.md K1291, measured
/// under KWin: a theme named alone is drawn at the size 24, a size written
/// beside it, 36, at that). Where a key is not written nothing is stated (the
/// preset's own applies). A theme's name is read as written, trimmed, and a
/// whole number above 0, spaces around it allowed, as the size
/// ([`start_drag_distance`]). An empty name and any other size state nothing
/// and are reported: what KWin draws for them was not measured.
pub(crate) fn pointer(kcminputrc: &Ini, overrides: &mut SystemOverrides) {
    let report = |message: String| DiagnosticEntry::new(KCMINPUTRC_SOURCE, message);
    if let Some(theme) = kcminputrc.get("Mouse", "cursorTheme") {
        match theme.trim() {
            "" => overrides.diagnostics.push(report(
                "[Mouse] cursorTheme is empty; the pointer's theme is not read".into(),
            )),
            name => overrides.cursor_theme = Some(Arc::from(name)),
        }
    }
    if let Some(size) = kcminputrc.get("Mouse", "cursorSize") {
        match size.trim().parse::<i32>() {
            Ok(px) if px > 0 => overrides.cursor_size_px = Some(f64::from(px) as f32),
            _ => overrides.diagnostics.push(report(format!(
                "[Mouse] cursorSize {size:?} is not a whole number of pixels above 0; the \
                 pointer's size is not read"
            ))),
        }
    }
}

/// The source of the reports [`pointer`] makes.
const KCMINPUTRC_SOURCE: &str = "kcminputrc";

/// The source of the reports [`caption_layout`] makes.
const KWINRC_SOURCE: &str = "kwinrc";

/// The title bar's layout `kwinrc` states, `[org.kde.kdecoration2]`
/// `ButtonsOnLeft` and `ButtonsOnRight`, each laid from its first letter to
/// its last, the left string at the leading end (kde-more.md K986, K987:
/// read under KWin with the keys set): `M` the window's icon, `I` minimise,
/// `A` maximise, `X` close, a letter twice drawn twice; another capital
/// letter and a small one draw nothing (K986: Q, Z, W, m, x) and are passed
/// over; every other character K986 did not read is passed over too and
/// reported, one report each. An empty string lays no buttons. No layout
/// where neither key is written (the preset's layout, K986's unset keys).
/// `_` (a space 14 wide, K986 as corrected 2026-12-25), `F` and `B` (keep above and below) take room no
/// [`CaptionButtonKind`] stands for, and `S`, `H`, `L` and `N` draw buttons
/// where the session offers what they do (K986 read none of them drawn); a
/// string holding one of them, or one key written without the other, states
/// no layout, is reported and marks the layout unread, as the user's differs
/// from the preset's.
pub(crate) fn caption_layout(kwinrc: &Ini) -> KwinLayout {
    const GROUP: &str = "org.kde.kdecoration2";
    let left = kwinrc.get(GROUP, "ButtonsOnLeft");
    let right = kwinrc.get(GROUP, "ButtonsOnRight");
    let refused = |why: String| KwinLayout {
        layout: None,
        unread: true,
        reports: vec![DiagnosticEntry::new(
            KWINRC_SOURCE,
            format!("[{GROUP}] {why}; the title bar's layout is not read"),
        )],
    };
    let (left, right) = match (left, right) {
        (None, None) => return KwinLayout::default(),
        (Some(left), Some(right)) => (left, right),
        (Some(_), None) => {
            return refused("ButtonsOnLeft is written without ButtonsOnRight".into());
        }
        (None, Some(_)) => {
            return refused("ButtonsOnRight is written without ButtonsOnLeft".into());
        }
    };
    let mut unmeasured = Vec::new();
    let mut kinds = |key: &str, value: &str| -> Result<Arc<[CaptionButtonKind]>, String> {
        value
            .chars()
            .filter_map(|letter| match letter {
                'M' => Some(Ok(CaptionButtonKind::WindowIcon)),
                'I' => Some(Ok(CaptionButtonKind::Minimize)),
                'A' => Some(Ok(CaptionButtonKind::Maximize)),
                'X' => Some(Ok(CaptionButtonKind::Close)),
                '_' | 'F' | 'B' | 'S' | 'H' | 'L' | 'N' => Some(Err(format!(
                    "{key} {value:?} holds {letter:?}, which the model does not lay"
                ))),
                // K986: drawn as nothing by KWin
                'Q' | 'Z' | 'W' | 'm' | 'x' => None,
                _ => {
                    unmeasured.push(DiagnosticEntry::new(
                        KWINRC_SOURCE,
                        format!(
                            "[{GROUP}] {key} {value:?} holds {letter:?}, whose drawing was not \
                             measured; passed over"
                        ),
                    ));
                    None
                }
            })
            .collect()
    };
    let leading = kinds("ButtonsOnLeft", &left);
    let trailing = kinds("ButtonsOnRight", &right);
    match (leading, trailing) {
        (Ok(leading), Ok(trailing)) => KwinLayout {
            layout: Some(CaptionLayout::new(leading, trailing)),
            unread: false,
            reports: unmeasured,
        },
        (Err(why), _) | (_, Err(why)) => refused(why),
    }
}

/// What [`caption_layout`] reads from `kwinrc`.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct KwinLayout {
    /// The layout read; `None` where the keys are not written or the layout
    /// is not read.
    pub(crate) layout: Option<CaptionLayout>,
    /// Whether the keys are written and state a layout the model cannot lay.
    pub(crate) unread: bool,
    /// The reports of what was refused or passed over.
    pub(crate) reports: Vec<DiagnosticEntry>,
}

/// The environment `var` gives (`std::env::var_os` in [`read`]) laid into
/// `overrides`: the session's type from `$XDG_SESSION_TYPE` (not Unicode as
/// not set), `$WAYLAND_DISPLAY` and `$DISPLAY` (set where not empty) by
/// [`lay_session`], and the double-click distance [`QT_DBL_CLICK_DIST`]
/// states ([`qt_double_click_distance`]), what it cannot read reported.
fn lay_environment(
    overrides: &mut SystemOverrides,
    var: impl Fn(&str) -> Option<std::ffi::OsString>,
) {
    let set = |name: &str| var(name).is_some_and(|value| !value.is_empty());
    let session_type = var("XDG_SESSION_TYPE").and_then(|value| value.into_string().ok());
    lay_session(
        overrides,
        session_type.as_deref(),
        set("WAYLAND_DISPLAY"),
        set("DISPLAY"),
    );
    overrides.double_click_distance_px =
        qt_double_click_distance(var(QT_DBL_CLICK_DIST).as_deref()).unwrap_or_else(|diagnostic| {
            overrides.diagnostics.push(diagnostic);
            None
        });
}

/// The source of the diagnostic of a session type the reader does not know
/// ([`lay_session`]).
const SESSION_SOURCE: &str = "session type";

/// The running session's type `session_type` (`$XDG_SESSION_TYPE`,
/// [`lay_environment`]) laid into `overrides`: `x11` and
/// `wayland` as `kde_x11_session`, where Qt and KWin Wayland place a
/// submenu differently (K481 to K483). Where the type is `tty` (logind's
/// for a session started from a console, `startx` among them),
/// `unspecified` (logind's where none was given), empty or not set, the
/// displays the session reaches decide: a Wayland display
/// (`wayland_display`, `$WAYLAND_DISPLAY` set) as `wayland`, else an X
/// display (`x_display`, `$DISPLAY` set) as `x11`. Another type, or none
/// with no display, states nothing and is reported: the preset then places
/// a submenu as KWin Wayland does.
fn lay_session(
    overrides: &mut SystemOverrides,
    session_type: Option<&str>,
    wayland_display: bool,
    x_display: bool,
) {
    let unknown = match session_type.filter(|kind| !kind.is_empty()) {
        Some("x11") => {
            overrides.kde_x11_session = Some(true);
            return;
        }
        Some("wayland") => {
            overrides.kde_x11_session = Some(false);
            return;
        }
        Some(other) if !matches!(other, "tty" | "unspecified") => {
            format!("$XDG_SESSION_TYPE {other:?} is neither x11 nor wayland")
        }
        _ if wayland_display || x_display => {
            overrides.kde_x11_session = Some(!wayland_display);
            return;
        }
        Some(other) => format!(
            "$XDG_SESSION_TYPE {other:?} is neither x11 nor wayland, and neither \
             $WAYLAND_DISPLAY nor $DISPLAY is set"
        ),
        None => "$XDG_SESSION_TYPE is not set, nor $WAYLAND_DISPLAY or $DISPLAY".to_owned(),
    };
    overrides.diagnostics.push(DiagnosticEntry::new(
        SESSION_SOURCE,
        format!("{unknown}: a submenu opens where KWin Wayland places it (measured)"),
    ));
}

/// The group of `breezerc` that holds Breeze's settings (breeze.kcfg at
/// breeze v6.8.4; K489).
const BREEZE_STYLE: &str = "Style";

/// The source of the diagnostics of a `breezerc` setting the reader cannot
/// read ([`breeze_style`]).
const BREEZERC_SOURCE: &str = "breezerc";

/// Breeze's settings `breezerc` states in `[Style]`, laid into `overrides`
/// (breeze.kcfg at breeze v6.8.4; K489, K495): `AnimationsEnabled` and
/// `ProgressBarAnimated`, KConfig booleans as [`kconfig_bool`] reads them,
/// `AnimationsDuration` and `ProgressBarBusyStepDuration` in milliseconds
/// ([`animations_ms`], [`busy_step_ms`]), and `AnimationSteps`
/// ([`animation_steps`]). `AnimationsDuration` is read only where
/// `kdeglobals` states `[KDE] AnimationDurationFactor` as no number: with a
/// factor Breeze's animations take 100 ms times it whatever
/// `AnimationsDuration` states (K499, measured with the factor 0.5 and 1),
/// and a factor written empty or not a number Breeze takes as no key
/// (K511). `AnimationSteps` is read whatever the factor (K516: 5 steps at
/// 0.5 too). A value the reader does not read as written is reported.
pub(crate) fn breeze_style(breezerc: &Ini, kdeglobals: &Ini, overrides: &mut SystemOverrides) {
    let factor_stated = animation_duration_factor(kdeglobals).is_some_and(f32::is_finite);
    let (enabled, enabled_report) = style_flag(breezerc, "AnimationsEnabled");
    let (duration, duration_report) = if factor_stated {
        (None, None)
    } else {
        style_whole(breezerc, "AnimationsDuration", animations_ms)
    };
    let (steps, steps_report) = style_whole(breezerc, "AnimationSteps", animation_steps);
    let (animated, animated_report) = style_flag(breezerc, "ProgressBarAnimated");
    let (step, step_report) = style_whole(breezerc, "ProgressBarBusyStepDuration", busy_step_ms);
    let (mnemonics, mnemonics_report) = mnemonics_mode(breezerc);
    overrides.mnemonic_underline = mnemonics;
    overrides.kde_style_animations_enabled = enabled;
    overrides.kde_style_animations_duration_ms = duration;
    overrides.kde_style_animation_steps = steps;
    overrides.kde_progress_bar_animated = animated;
    overrides.kde_progress_bar_busy_step_ms = step;
    overrides.diagnostics.extend(
        [
            enabled_report,
            duration_report,
            steps_report,
            animated_report,
            step_report,
            mnemonics_report,
        ]
        .into_iter()
        .flatten(),
    );
}

/// When a mnemonic's line shows, as `breezerc` states it at `[Style]
/// MnemonicsMode`, trimmed, and the report of a value Breeze does not know:
/// `MN_ALWAYS` always (K594), `MN_NEVER` never (K595), `MN_AUTO` while Alt
/// is held (K593); another value is read as `MN_AUTO`, as Breeze shows the
/// one measured (K593: `XYZ`), and it is reported; `None` where the key is absent. Other
/// spellings of the three names (another case, a number) were not measured
/// and are read as another value.
fn mnemonics_mode(breezerc: &Ini) -> (Option<MnemonicUnderline>, Option<DiagnosticEntry>) {
    const KEY: &str = "MnemonicsMode";
    let Some(value) = breezerc.get(BREEZE_STYLE, KEY) else {
        return (None, None);
    };
    match value.trim() {
        "MN_ALWAYS" => (Some(MnemonicUnderline::Always), None),
        "MN_NEVER" => (Some(MnemonicUnderline::Never), None),
        "MN_AUTO" => (Some(MnemonicUnderline::WhileAltHeld), None),
        _ => (
            Some(MnemonicUnderline::WhileAltHeld),
            Some(style_report(
                KEY,
                &value,
                "is none of MN_AUTO, MN_ALWAYS and MN_NEVER, which Breeze shows as MN_AUTO \
                 (measured for XYZ); it is read as MN_AUTO",
            )),
        ),
    }
}

/// The time Breeze takes for an animation, or a busy bar's period, where
/// `breezerc` states a negative one: 250 ms (K514: `AnimationsDuration`
/// -1, -50 and -1000 fade in 250 ms; K515: `ProgressBarBusyStepDuration`
/// -1, -100 and -1000 move the stripes 28 px in 250 ms). Where the 250 comes
/// from was not read.
const BREEZE_NEGATIVE_MS: u32 = 250;

/// `AnimationsDuration` stated as the whole number `ms`, and why it is not
/// read as written: from 1 up as written (K497: 50 to 400; K514: 1 ends
/// at the first frame); 0 as 0, no fade (K514); below 0 as
/// [`BREEZE_NEGATIVE_MS`].
fn animations_ms(ms: i32) -> (Option<u32>, Option<&'static str>) {
    match u32::try_from(ms) {
        Ok(ms) => (Some(ms), None),
        Err(_) => (
            Some(BREEZE_NEGATIVE_MS),
            Some("is below 0, which Breeze fades in 250 ms (measured); it is read as 250"),
        ),
    }
}

/// `ProgressBarBusyStepDuration` stated as the whole number `ms`, and why it
/// is not read as written: from 0 up as written (K490: 400 to 1600; K515:
/// 0 the stripes standing still; K532: 2 to 30, the period Breeze moves
/// them in, which its 16 ms frames fold, as the preset shows them); below 0
/// as [`BREEZE_NEGATIVE_MS`].
fn busy_step_ms(ms: i32) -> (Option<u32>, Option<&'static str>) {
    match u32::try_from(ms) {
        Ok(ms) => (Some(ms), None),
        Err(_) => (
            Some(BREEZE_NEGATIVE_MS),
            Some(
                "is below 0, with which Breeze moves the stripes one period in 250 ms \
                 (measured); it is read as 250",
            ),
        ),
    }
}

/// `AnimationSteps` stated as the whole number `steps`, and why it is not
/// read as written: from 0 to 65535 as written (K516, K524: 5, 10 and 20
/// measured, the fade's progress shown in multiples of 1 / steps; K526: 1
/// one jump, 0 not digitized, a linear fade); below 0 as 0, as Breeze shows
/// it (K526: -3 and -5 not digitized); past 65535, more than
/// `Timing::Steps` holds, not read.
fn animation_steps(steps: i32) -> (Option<u16>, Option<&'static str>) {
    match u16::try_from(steps) {
        Ok(steps) => (Some(steps), None),
        Err(_) if steps < 0 => (
            Some(0),
            Some("is below 0, which Breeze does not digitize, as 0 (measured); it is read as 0"),
        ),
        Err(_) => (
            None,
            Some(
                "is past 65535, more steps than the model's `Timing::Steps` holds; it is not read",
            ),
        ),
    }
}

/// The boolean `breezerc` states at `[Style]`/`key`, as [`kconfig_bool`]
/// reads it, and the report of a value outside KConfig's words
/// ([`ValueKind::Bool`]).
fn style_flag(breezerc: &Ini, key: &str) -> (Option<bool>, Option<DiagnosticEntry>) {
    let value = breezerc.get(BREEZE_STYLE, key);
    let report = value.as_deref().and_then(|value| {
        ValueKind::Bool
            .refusal(value)
            .map(|why| style_report(key, value, &why))
    });
    (kconfig_bool(value), report)
}

/// The value `breezerc` states at `[Style]`/`key`, a whole number, trimmed,
/// as KConfig's 32-bit integer holds it, laid by `read` (which also says why
/// a value is not read as written), and the report of a value not read as
/// written. A value that is no whole number, or one beyond KConfig's 32-bit
/// integer, states nothing and is reported.
fn style_whole<T>(
    breezerc: &Ini,
    key: &str,
    read: impl Fn(i32) -> (Option<T>, Option<&'static str>),
) -> (Option<T>, Option<DiagnosticEntry>) {
    let Some(value) = breezerc.get(BREEZE_STYLE, key) else {
        return (None, None);
    };
    let trimmed = value.trim();
    let whole = match trimmed.parse::<i64>() {
        Ok(n) => i32::try_from(n).map_err(|_| n < 0),
        Err(_) => match trimmed.strip_prefix('-') {
            Some(digits) if all_digits(digits) => Err(true),
            _ if all_digits(trimmed.strip_prefix('+').unwrap_or(trimmed)) => Err(false),
            _ => {
                return (
                    None,
                    Some(style_report(
                        key,
                        &value,
                        "is not a whole number; it is not read",
                    )),
                );
            }
        },
    };
    let (read, why) = match whole {
        Ok(n) => read(n),
        Err(true) => (
            None,
            Some("is below -2147483648, beyond KConfig's 32-bit integer; it is not read"),
        ),
        Err(false) => (
            None,
            Some("is past 2147483647, beyond KConfig's 32-bit integer; it is not read"),
        ),
    };
    (read, why.map(|why| style_report(key, &value, why)))
}

/// Whether `s` is one or more ASCII digits.
fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// The report of `breezerc`'s `[Style]`/`key` stated as `value`, which the
/// reader does not read as written, for the reason `why`.
fn style_report(key: &str, value: &str, why: &str) -> DiagnosticEntry {
    DiagnosticEntry::new(
        BREEZERC_SOURCE,
        format!("[{BREEZE_STYLE}] {key} {value:?} {why}"),
    )
}

/// `value`, or `None` where it states nothing (equals its default).
fn stated<T: Default + PartialEq>(value: T) -> Option<T> {
    (value != T::default()).then_some(value)
}

/// The colour `ini` states at `section`/`key`.
fn color(ini: &Ini, section: &str, key: &str) -> Option<Color> {
    get_color(ini, section, key)
}

/// The surface of these colours, or `None` where none is stated.
fn surface(
    background: Option<Color>,
    foreground: Option<Color>,
    foreground_muted: Option<Color>,
) -> Option<SurfaceColors> {
    stated(SurfaceColors::new(
        background,
        foreground,
        foreground_muted,
        None,
        None,
    ))
}

/// A colour set's `BackgroundNormal` and `ForegroundNormal`, and where
/// `muted`, its `ForegroundInactive`.
fn set(ini: &Ini, section: &str, muted: bool) -> Option<SurfaceColors> {
    surface(
        color(ini, section, "BackgroundNormal"),
        color(ini, section, "ForegroundNormal"),
        if muted {
            color(ini, section, "ForegroundInactive")
        } else {
            None
        },
    )
}

/// The font `ini` states at `section`/`key`, as Qt reads its `QFont` string
/// ([`qfont_from_string`], [`font_of`]).
fn font(ini: &Ini, section: &str, key: &str) -> Option<OsFont> {
    font_of(&qfont_from_string(&ini.get(section, key)?)?)
}

/// The fonts of `overrides` read from `ini` ([`overrides_from_kdeglobals`])
/// with the face their `QFont` strings' style names name, where `face`, the
/// lookup of a family's face by its style name, finds one
/// ([`with_named_face`]): the UI, monospace, caption, menu, toolbar and
/// title bar fonts.
#[cfg(any(test, feature = "system-fonts"))]
fn name_faces(
    ini: &Ini,
    overrides: &mut SystemOverrides,
    face: &impl Fn(&str, &str) -> Option<crate::fonts::NamedFace>,
) {
    for (slot, section, key) in [
        (&mut overrides.ui_font, "General", "font"),
        (&mut overrides.monospace_font, "General", "fixed"),
        (
            &mut overrides.caption_font,
            "General",
            "smallestReadableFont",
        ),
        (&mut overrides.menu_font, "General", "menuFont"),
        (&mut overrides.toolbar_font, "General", "toolBarFont"),
        (&mut overrides.title_bar_font, "WM", "activeFont"),
    ] {
        let Some(fields) = ini.get(section, key).and_then(|s| qfont_from_string(&s)) else {
            continue;
        };
        if let Some(font) = slot.take() {
            let (font, added) = with_named_face(font, &fields, face);
            *slot = Some(font);
            overrides.diagnostics.extend(added.map(|added| {
                DiagnosticEntry::new(FONT_FACE_SOURCE, format!("[{section}] {key}: {added}"))
            }));
        }
    }
}

/// The source of the diagnostics of a font Qt draws emboldened or slanted
/// artificially ([`with_named_face`]).
#[cfg(any(test, feature = "system-fonts"))]
const FONT_FACE_SOURCE: &str = "font face";

/// The weights of the faces Qt's artificial bold was read over: Thin,
/// ExtraLight, Light, Regular, Medium and SemiBold (K480, K518, K519, K535,
/// K723; no face of 601 to 699 was installed).
#[cfg(any(test, feature = "system-fonts"))]
const EMBOLDENED_FACES_READ: std::ops::RangeInclusive<u16> = 100..=600;

/// The mark of an artificial bold over a face of a weight outside
/// [`EMBOLDENED_FACES_READ`] ([`with_named_face`]).
#[cfg(any(test, feature = "system-fonts"))]
const UNMEASURED_FACE: &str =
    " (not measured: faces of weight 100 to 600 were read, none of 601 to 699)";

/// `font`, read from `fields`, with the weight (bounded to CSS 100..=900 as
/// [`font_of`] bounds it), style and width of the face of its family whose
/// style name is exactly the string's, where the string has one and
/// `face` finds such a face: Qt draws that face whatever weight and style
/// the string holds (kde-more.md K100, K101; S §3.3, backlog 1090). Else
/// `font` as it is. Beside it, what Qt adds to that face that the font
/// cannot state: where the string asks a weight of 700 or more of a face
/// below 700, Qt emboldens the face artificially, one fixed step whatever
/// the weight asked, and where it asks italic or oblique of an upright face,
/// Qt slants it, oblique as italic (K480, K518 to K520, K533 to
/// K535, K723, measured: 700, 800 and 900 the same pixels over Regular, 700
/// and 900 over Thin, 700 over ExtraLight, Light, Medium and SemiBold,
/// nothing at 500 to 699, the Bold face plain at 800 and 900, the ExtraBold
/// face, 800, plain at 700, 800 and 900; the italic and the oblique field
/// the same slant over an upright face, and no second slant over an Italic
/// one). An artificial bold over a face outside [`EMBOLDENED_FACES_READ`],
/// one of 601 to 699, which no probe read (none was installed), is reported
/// marked not measured.
#[cfg(any(test, feature = "system-fonts"))]
fn with_named_face(
    mut font: OsFont,
    fields: &QtFontFields,
    face: &impl Fn(&str, &str) -> Option<crate::fonts::NamedFace>,
) -> (OsFont, Option<String>) {
    let family = fields.family.as_deref().filter(|family| !family.is_empty());
    let style_name = fields.style_name.as_deref().filter(|name| !name.is_empty());
    let Some((family, name, found)) = family
        .zip(style_name)
        .and_then(|(family, name)| face(family, name).map(|found| (family, name, found)))
    else {
        return (font, None);
    };
    let weight = found.weight.clamp(100, 900);
    let mut added = Vec::new();
    if let Some(asked) = font
        .weight
        .filter(|asked| *asked >= QFONT_BOLD_WEIGHT && weight < QFONT_BOLD_WEIGHT)
    {
        added.push(format!(
            "emboldened artificially, as the string asks weight {asked}{}",
            if EMBOLDENED_FACES_READ.contains(&weight) {
                ""
            } else {
                UNMEASURED_FACE
            }
        ));
    }
    if let Some(asked) = font
        .style
        .filter(|asked| *asked != FontStyle::Normal && found.style == FontStyle::Normal)
    {
        let asked = if asked == FontStyle::Italic {
            "italic"
        } else {
            "oblique"
        };
        added.push(format!("slanted artificially, as the string asks {asked}"));
    }
    font.weight = Some(weight);
    font.style = Some(found.style);
    font.width = Some(crate::style::FontWidth::new(found.width));
    let added = (!added.is_empty()).then(|| {
        format!(
            "Qt draws {family} \"{name}\", weight {weight}, {}; the font states the face as it \
             is (K480)",
            added.join(" and ")
        )
    });
    (font, added)
}

/// A font's weight where its string states none: `QFont::Normal`, 400
/// (qfont.h:69, qtbase v6.12.0), the weight a `QFont` keeps.
const QFONT_DEFAULT_WEIGHT: u16 = 400;

/// The weight of a bold font: `QFont::Bold`, 700, which `QFont::setBold`
/// sets (qfont.h, qtbase v6.12.0), as a breadcrumb's last part is drawn
/// (kurlnavigatorbutton.cpp `setBold` at kio v6.33.0; kde-more.md K126).
const QFONT_BOLD_WEIGHT: u16 = 700;

/// The UI, monospace, caption, menu, toolbar and title bar fonts of
/// `overrides`, each with the line metrics `metrics` gives for its family,
/// weight and style (the weight `QFont::Normal` and the style normal where
/// the font states none, as a `QFont` keeps them); a font without a family,
/// or whose face `metrics` does not find, gets none (S §3.3, the system
/// fonts' line metrics). The UI and the menu font also get the line metrics
/// of their bold face, their family and style at [`QFONT_BOLD_WEIGHT`], the
/// same way: a breadcrumb's last part, a badge and a menu's section draw
/// them bold. Where `metrics` gives the cause of there being none, the font
/// is reported with it, once for the same font and cause, its bold face only
/// where the regular one is read; but not a font of the family the preset
/// has for it ([`FONT_FAMILY`], [`MONO_FAMILY`]), as the preset's line
/// metrics are that family's (design run 15, Q1).
fn measure_faces(
    overrides: &mut SystemOverrides,
    metrics: &impl Fn(&str, u16, FontStyle) -> Result<super::FaceLineMetrics, &'static str>,
) {
    for (font, preset_family, has_bold) in [
        (&mut overrides.ui_font, FONT_FAMILY, true),
        (&mut overrides.monospace_font, MONO_FAMILY, false),
        (&mut overrides.caption_font, FONT_FAMILY, false),
        (&mut overrides.menu_font, FONT_FAMILY, true),
        (&mut overrides.toolbar_font, FONT_FAMILY, false),
        (&mut overrides.title_bar_font, FONT_FAMILY, false),
    ] {
        let Some(font) = font else {
            continue;
        };
        let Some(family) = font.family.clone() else {
            continue;
        };
        let style = font.style.unwrap_or(FontStyle::Normal);
        let read = |weight| metrics(&family, weight, style);
        let regular = read(font.weight.unwrap_or(QFONT_DEFAULT_WEIGHT));
        let bold = has_bold.then(|| read(QFONT_BOLD_WEIGHT));
        let unread = match (&regular, &bold) {
            (Err(cause), _) => Some(format!("{family}: no line metrics, {cause}")),
            (Ok(_), Some(Err(cause))) => Some(format!("{family}, bold: no line metrics, {cause}")),
            _ => None,
        };
        if let Some(message) = unread.filter(|_| &*family != preset_family) {
            let entry = DiagnosticEntry::new(FONT_METRICS_SOURCE, message);
            if !overrides.diagnostics.contains(&entry) {
                overrides.diagnostics.push(entry);
            }
        }
        font.line_metrics = regular.ok();
        font.bold_line_metrics = bold.and_then(Result::ok);
    }
}

/// The title bar font's "M" height T (`SystemOverrides::kde_title_font_m_height`):
/// `m_height`'s for the family, the weight and the size `[WM] activeFont`
/// states in `ini`, as `overrides` reads it, before a style name's face is
/// laid ([`name_faces`]); `None` where the font is not read, states no
/// family or size, states a style name (whose face Q54 did not read) or a
/// slant (Q54 read upright fonts alone; kde-more.md K1119). A weight other
/// than [`QFONT_DEFAULT_WEIGHT`] gives T only where its T and the default
/// weight's are one: a bold `activeFont` lays the bar of weight 400 (K1111,
/// read where the two agree), and which of the two KWin takes where they
/// differ was not read.
#[cfg(any(test, feature = "system-fonts"))]
fn title_m_height(
    ini: &Ini,
    overrides: &SystemOverrides,
    m_height: &impl Fn(&str, u16, FontSize) -> Option<u32>,
) -> Option<u32> {
    let fields = qfont_from_string(&ini.get("WM", "activeFont")?)?;
    if fields
        .style_name
        .as_deref()
        .is_some_and(|name| !name.is_empty())
    {
        return None;
    }
    let font = overrides.title_bar_font.as_ref()?;
    if font.style.is_some_and(|style| style != FontStyle::Normal) {
        return None;
    }
    let family = font.family.as_deref()?;
    let size = font.size?;
    let regular = m_height(family, QFONT_DEFAULT_WEIGHT, size)?;
    match font.weight {
        None | Some(QFONT_DEFAULT_WEIGHT) => Some(regular),
        Some(weight) => (m_height(family, weight, size)? == regular).then_some(regular),
    }
}

/// T of the system's upright face for `family` at `weight` and `size`
/// ([`crate::fonts::system_face`], the face of fontconfig's substitute where
/// the family has none, as [`system_line_metrics`] finds it), by Q54's rule
/// ([`crate::fonts::qt_tight_m::qt_tight_m_height`]; kde-more.md K1120): a
/// point size drawn at its 96 DPI pixel size, a pixel size at itself where
/// whole; the face counted emboldened where the weight asked is bold and the
/// face's own is not, as [`with_named_face`] counts it. `None` where no face
/// is found or the rule does not hold for it.
#[cfg(feature = "system-fonts")]
fn system_m_height(family: &str, weight: u16, size: FontSize) -> Option<u32> {
    use crate::fonts::qt_tight_m::{qt_pixel_size_of_points, qt_tight_m_height};
    let px = match size {
        FontSize::Pt(points) => qt_pixel_size_of_points(points)?,
        FontSize::Px(pixels) => {
            let whole = pixels.is_finite() && pixels >= 1.0 && pixels.fract() == 0.0;
            u16::try_from(whole.then_some(pixels as i64)?)
                .ok()
                .map(u32::from)?
        }
    };
    let face = face_or_substitute(
        family,
        &|family| crate::fonts::system_face(family, weight, FontStyle::Normal),
        &crate::fonts::substitute_family_cached,
    )?;
    let own = ttf_parser::Face::parse(&face.data, face.index)
        .ok()?
        .weight()
        .to_number();
    qt_tight_m_height(&face.data, face.index, px, emboldened(weight, own))
}

/// The face `find` gives for `family`, else the one it gives for the family
/// `substitute` names in its place (fontconfig's, as
/// [`system_line_metrics`] finds a face); `None` where neither gives one.
#[cfg(any(test, feature = "system-fonts"))]
fn face_or_substitute<F>(
    family: &str,
    find: &impl Fn(&str) -> Option<F>,
    substitute: &impl Fn(&str) -> Option<String>,
) -> Option<F> {
    find(family).or_else(|| substitute(family).and_then(|other| find(&other)))
}

/// Whether a face whose own weight is `own` is drawn emboldened for the
/// weight `asked`, as [`with_named_face`] counts it: a bold request
/// ([`QFONT_BOLD_WEIGHT`] or more) met by a face lighter than bold.
#[cfg(any(test, feature = "system-fonts"))]
fn emboldened(asked: u16, own: u16) -> bool {
    asked >= QFONT_BOLD_WEIGHT && own < QFONT_BOLD_WEIGHT
}

/// The source of the diagnostics of a font without line metrics
/// ([`measure_faces`]).
const FONT_METRICS_SOURCE: &str = "font metrics";

/// The line metrics of the system's face for `family`, `weight` and
/// `style` ([`crate::fonts::system_face`]), the face of fontconfig's
/// substitute where the family has none ([`crate::fonts::substitute_family_cached`]),
/// read from its tables as Qt reads them ([`qt_line_metrics`]); the cause
/// where no face is found or its tables give none.
#[cfg(feature = "system-fonts")]
fn system_line_metrics(
    family: &str,
    weight: u16,
    style: FontStyle,
) -> Result<super::FaceLineMetrics, &'static str> {
    let face = crate::fonts::system_face(family, weight, style)
        .or_else(|| {
            crate::fonts::substitute_family_cached(family)
                .and_then(|substitute| crate::fonts::system_face(&substitute, weight, style))
        })
        .ok_or("no face was found")?;
    let raw = ttf_parser::RawFace::parse(&face.data, face.index)
        .map_err(|_| "the face's file cannot be parsed")?;
    let table = |tag: &[u8; 4]| raw.table(ttf_parser::Tag::from_bytes(tag));
    qt_line_metrics(
        table(b"head"),
        table(b"hhea"),
        table(b"OS/2"),
        &embedded_bitmaps(table),
    )
}

/// No face is read without the feature.
#[cfg(not(feature = "system-fonts"))]
fn system_line_metrics(
    _family: &str,
    _weight: u16,
    _style: FontStyle,
) -> Result<super::FaceLineMetrics, &'static str> {
    Err("the feature `system-fonts` is off")
}

/// The embedded bitmaps of a face.
#[cfg(any(test, feature = "system-fonts"))]
#[derive(Clone, Debug, PartialEq)]
enum EmbeddedBitmaps {
    /// None.
    Absent,
    /// An `EBLC` table's, or a `bloc` table's beside `bdat`, with these
    /// strikes.
    Strikes(Vec<StrikeLineMetrics>),
    /// A `CBLC` table's, with these strikes, in order of size
    /// ([`cblc_strikes`]).
    ColorStrikes(Vec<StrikeLineMetrics>),
    /// Of a kind for which what FreeType does was not measured: the cause.
    Unmeasured(&'static str),
}

/// The embedded bitmaps of a face whose tables `table` gives, which it has
/// as Qt tells them: an `EBLC`, `CBLC` or `bdat` table that is not empty
/// (`QFontEngine::initializeHeightMetrics` at qtbase v6.12.1 tests
/// `!getSfntTable(…).isEmpty()`), so a table of no bytes counts as absent.
/// A `CBLC` table's strikes, beside an `EBLC` table or not, where the table
/// lists them in rising order of size and each is of the kind measured
/// ([`cblc_strikes`]); a `bdat` table's from its `bloc` table, read as an
/// `EBLC` table, where the face has no `EBLC` table (kde-more.md K321 and
/// K352, measured: each as the face's line, the `bdat` face's as the same
/// face's with `EBLC` and `EBDT`, `CBLC` strikes with gaps between their
/// sizes too). Not measured, so of none: a `CBLC` table with no strike, with
/// a strike of two sizes, of an ascender not above 0 or a descender above 0,
/// with two strikes of one size, its strikes out of order, or fewer whole
/// records than it counts; a `bdat` table without `bloc` or beside `EBLC`.
/// A real colour face of several strikes,
/// and PNG strikes in one, were not measured and are read by the same rule
/// (FaceLineMetrics::color_strikes).
#[cfg(any(test, feature = "system-fonts"))]
fn embedded_bitmaps<'a>(table: impl Fn(&[u8; 4]) -> Option<&'a [u8]>) -> EmbeddedBitmaps {
    let stated = |tag| table(tag).filter(|bytes| !bytes.is_empty());
    if let Some(cblc) = stated(b"CBLC") {
        return cblc_strikes(cblc).map_or_else(EmbeddedBitmaps::Unmeasured, |strikes| {
            EmbeddedBitmaps::ColorStrikes(strikes)
        });
    }
    match (stated(b"bdat"), stated(b"EBLC")) {
        (Some(_), Some(_)) => EmbeddedBitmaps::Unmeasured(
            "the face has embedded bitmaps in a `bdat` and an `EBLC` table",
        ),
        (Some(_), None) => stated(b"bloc").map_or(
            EmbeddedBitmaps::Unmeasured(
                "the face has embedded bitmaps in a `bdat` table without `bloc`",
            ),
            |bloc| EmbeddedBitmaps::Strikes(eblc_strikes(bloc)),
        ),
        (None, Some(eblc)) => EmbeddedBitmaps::Strikes(eblc_strikes(eblc)),
        (None, None) => EmbeddedBitmaps::Absent,
    }
}

/// The horizontal line metrics of the strikes of an `EBLC` table that have
/// the same size in both directions and a height above 0, which are the ones
/// that replace a face's scaled metrics at their size (design run 15, Q1,
/// measured). The table (OpenType, "EBLC"): the number of strikes at 4, then
/// from 8 one `BitmapSize` record of 48 bytes each, with the horizontal
/// `ascender` and `descender` at 16 and 17, `ppemX` and `ppemY` at 44 and 45.
/// A record the table does not hold whole ends the list.
#[cfg(any(test, feature = "system-fonts"))]
fn eblc_strikes(eblc: &[u8]) -> Vec<StrikeLineMetrics> {
    bitmap_size_records(eblc)
        .into_iter()
        .flatten()
        .map_while(|record| record)
        .filter(|&(ascender, descender, ppem_x, ppem_y)| ppem_x == ppem_y && ascender > descender)
        .map(|(ascender, descender, ppem, _)| {
            StrikeLineMetrics::new(ppem, ascender, descender.saturating_neg())
        })
        .collect()
}

/// The strikes of a `CBLC` table (laid out as an `EBLC` table's, [`eblc_strikes`]), each
/// record as it stands: the ones kde-more.md K321 and K352 measured, every strike of one size
/// in both directions, its ascender above 0 and its descender below 0 (a descender of 0 is read
/// by the same rule, not measured: every measured one is -1 to -27), their sizes rising
/// strictly in the table's own order, and every record the table counts held whole. Else the
/// cause: a table that counts no strike, or holds fewer whole records than it counts; a strike
/// of two sizes, or with an ascender or a descender of the other sign; two strikes of one size,
/// or strikes out of order. A strike that is dropped changes which strike FreeType takes at the
/// sizes below it, so none is.
#[cfg(any(test, feature = "system-fonts"))]
fn cblc_strikes(cblc: &[u8]) -> Result<Vec<StrikeLineMetrics>, &'static str> {
    const NONE: &str = "the face has colour bitmaps with no strike";
    let records = bitmap_size_records(cblc).ok_or(NONE)?;
    let mut strikes: Vec<StrikeLineMetrics> = Vec::new();
    for record in records {
        let (ascender, descender, ppem_x, ppem_y) = record
            .ok_or("the face has colour bitmaps whose table holds fewer strikes than it counts")?;
        if ppem_x != ppem_y {
            return Err("the face has colour bitmaps with a strike of two sizes");
        }
        if ascender <= 0 || descender > 0 {
            return Err(
                "the face has colour bitmaps with a strike whose ascender is not above 0 or \
                 whose descender is above 0",
            );
        }
        match strikes.last() {
            Some(last) if last.ppem == ppem_x => {
                return Err("the face has colour bitmaps with two strikes of one size");
            }
            Some(last) if last.ppem > ppem_x => {
                return Err("the face has colour bitmaps whose strikes are not in order of size");
            }
            _ => {}
        }
        strikes.push(StrikeLineMetrics::new(
            ppem_x,
            ascender,
            descender.saturating_neg(),
        ));
    }
    if strikes.is_empty() {
        return Err(NONE);
    }
    Ok(strikes)
}

/// The `BitmapSize` records an `EBLC` (or `CBLC`, `bloc`) table counts, each its horizontal
/// `ascender` and `descender` (at 16 and 17) and its `ppemX` and `ppemY` (at 44 and 45), or
/// `None` for each the table does not hold whole, so the list is as long as the count; `None`
/// where the table holds no count (OpenType, "EBLC": the number of strikes at 4, then from 8
/// one record of 48 bytes each).
#[cfg(any(test, feature = "system-fonts"))]
fn bitmap_size_records(table: &[u8]) -> Option<impl Iterator<Item = Option<(i32, i32, u8, u8)>>> {
    const HEADER: usize = 8;
    const RECORD: usize = 48;
    let count = table
        .get(4..8)
        .and_then(|bytes| bytes.try_into().ok())
        .map(u32::from_be_bytes)?;
    let mut whole = table
        .get(HEADER..)
        .unwrap_or_default()
        .as_chunks::<RECORD>()
        .0
        .iter();
    Some((0..count).map(move |_| {
        let record = whole.next()?;
        let signed = |at: usize| record.get(at).map(|byte| i32::from(byte.cast_signed()));
        Some((signed(16)?, signed(17)?, *record.get(44)?, *record.get(45)?))
    }))
}

/// A face's line metrics from its `head`, `hhea` and OS/2 tables, as Qt
/// takes them (`QFontEngine::initializeHeightMetrics`, `processHheaTable`,
/// `processOS2Table` at qtbase v6.12.1; kde-more.md K175): `hhea`'s
/// ascender and descender where the table has 10 bytes and they are not
/// both 0; then, where OS/2 has 78 bytes, its typo ascender and descender
/// where `fsSelection` has `USE_TYPO_METRICS` (bit 7), else its win ascent
/// and descent, each pair taken only where it is not 0 and 0; the line gap
/// is the one beside the pair taken, `hhea`'s `lineGap` or OS/2's
/// `sTypoLineGap`, and 0 with the win pair. A face with embedded bitmaps
/// (`bitmaps`) keeps FreeType's own metrics in Qt: there `hhea`'s values
/// with the strikes of its `EBLC` (or `bloc`) table (design run 15, Q1,
/// measured on three such faces); OS/2's typo values and typo line gap in
/// their place where `fsSelection` has `USE_TYPO_METRICS` or `hhea`'s
/// ascender and descender are 0 and 0 (kde-more.md K321, measured); and
/// with colour strikes, the pair Qt takes from the tables with the strikes,
/// whose line replaces theirs ([`super::FaceLineMetrics::color_strikes`],
/// K321). Else the cause there are none: bitmaps of the kinds that were not
/// measured, such a face with no typo pair to take, neither table with a
/// pair, a pair that sums to 0 or less, and no units per em in `head`, or 0.
#[cfg(any(test, feature = "system-fonts"))]
fn qt_line_metrics(
    head: Option<&[u8]>,
    hhea: Option<&[u8]>,
    os2: Option<&[u8]>,
    bitmaps: &EmbeddedBitmaps,
) -> Result<super::FaceLineMetrics, &'static str> {
    use crate::fonts::qt_line_pair::{
        LinePair, be_u16, hhea_is_zero, hhea_pair, os2_pair, outline_pair, typo_pair, uses_typo,
    };
    let units_per_em = head
        .and_then(|head| be_u16(head, 18))
        .filter(|units| *units > 0)
        .ok_or("the face states no units per em")?;
    let metrics = |pair: LinePair| {
        super::FaceLineMetrics::new(units_per_em, pair.ascent, pair.descent)
            .with_line_gap(pair.line_gap)
    };
    let from_hhea = hhea_pair(hhea).map(metrics);
    let from_typo = typo_pair(os2).map(metrics);
    let from_os2 = os2_pair(os2).map(metrics);
    let taken = match bitmaps {
        EmbeddedBitmaps::Absent => outline_pair(hhea, os2).map(metrics),
        EmbeddedBitmaps::Strikes(strikes) if os2.is_some_and(uses_typo) || hhea_is_zero(hhea) => {
            Some(
                from_typo
                    .ok_or("the face has embedded bitmaps and no typo pair FreeType can take")?
                    .with_freetype_strikes(strikes.as_slice()),
            )
        }
        EmbeddedBitmaps::Strikes(strikes) => {
            from_hhea.map(|metrics| metrics.with_freetype_strikes(strikes.as_slice()))
        }
        EmbeddedBitmaps::ColorStrikes(strikes) => from_os2
            .or(from_hhea)
            .map(|metrics| metrics.with_color_strikes(strikes.as_slice())),
        EmbeddedBitmaps::Unmeasured(cause) => return Err(cause),
    };
    taken
        .filter(|metrics| metrics.ascent.saturating_add(metrics.descent) > 0)
        .ok_or("the face's tables state no ascent and descent")
}

/// The font of the fields `QFont::fromString` set, `None` where it states
/// none: the family where it is not empty; the size, a pixel size above 0
/// as `FontSize::Px`, else a point size that is finite and above 0 as
/// `FontSize::Pt`; the weight bounded to CSS 100..=900, as 0.7.2's
/// `kde::fonts::parse_qt_font_with_weight` bounds Qt's; the style
/// (`QFont::Style`: 0 normal, 1 italic, 2 oblique; 3, no member, `None`).
fn font_of(fields: &QtFontFields) -> Option<OsFont> {
    let size = fields
        .pixel_size
        .filter(|px| *px > 0)
        .map(|px| FontSize::Px(px as f32))
        .or_else(|| {
            fields
                .point_size
                .map(|pt| pt as f32)
                .filter(|pt| pt.is_finite() && *pt > 0.0)
                .map(FontSize::Pt)
        });
    stated(OsFont {
        family: fields
            .family
            .as_deref()
            .filter(|family| !family.is_empty())
            .map(Arc::from),
        size,
        weight: fields
            .weight
            .and_then(|weight| u16::try_from(weight.clamp(100, 900)).ok()),
        style: fields.style.and_then(|style| match style {
            0 => Some(FontStyle::Normal),
            1 => Some(FontStyle::Italic),
            2 => Some(FontStyle::Oblique),
            _ => None,
        }),
        width: None,
        line_metrics: None,
        bold_line_metrics: None,
    })
}

#[cfg(test)]
mod tests;
