//! The KDE reads (the `kde` feature, Linux): the kdeglobals INI files as
//! KConfig cascades them, and the values the KDE reader takes from them.
//!
//! # Sources
//!
//! The files the reader reads that the user's settings write, each a path in
//! the user's config directory (`$XDG_CONFIG_HOME`, else `~/.config`); the
//! watcher observes each of them:
//!
//! - `kdeglobals`: the colours, fonts, icon theme, accessibility flags and caret blink rate.
//! - `kdedefaults/kdeglobals`: the defaults Plasma keeps beneath the user's
//!   file, read under it as KConfig cascades them, where `$XDG_CONFIG_DIRS`
//!   names the folder, as Plasma's session does.
//! - `kwinrc`: the window decoration's border size (`[org.kde.kdecoration2]`).
//! - `kdedefaults/kwinrc`: the defaults beneath the user's `kwinrc`, read
//!   under it as kdeglobals' are.
//! - `breezerc`: Breeze's animations and busy progress bars (`[Style]`).
//! - `kdedefaults/breezerc`: the defaults beneath the user's `breezerc`,
//!   read under it as kdeglobals' are.
//! - `kcminputrc`: the pointer's theme and size (`[Mouse]`).
//! - `kdedefaults/kcminputrc`: the defaults beneath the user's `kcminputrc`,
//!   a global theme's pointer among them, read under it as kdeglobals' are.
//! - `org.freedesktop.appearance accent-color`: the portal's accent colour,
//!   with the `portal` feature, which lays it over the kdeglobals theme's
//!   accent, selection and focus-ring colours where the portal gives one:
//!   xdg-desktop-portal-kde gives the application palette's highlight
//!   colour (`src/settings.cpp:279-283` at v6.7.5), which the colour scheme
//!   in kdeglobals sets.
//!
//! # Sources not watched
//!
//! - `$XDG_CONFIG_DIRS/kdeglobals` (`/etc/xdg/kdeglobals`): the system's
//!   files, which the distribution or an administrator writes, not the user's
//!   settings.
//! - The icon theme's `index.theme`: its sizes, which the icon theme's
//!   package writes.

/// KDE color group parsing.
pub(crate) mod colors;

use crate::detect::kconfig_files_pure;
use crate::reader::kde_color_scheme::{Scheme, kde_color_scheme};
use crate::{IconSizes, Srgb8};

/// Parse icon sizes from an icon theme's index.theme already loaded into a
/// parser: the `[Icon Theme]` group's `<Group>Default` keys, which KIconTheme
/// reads as each KIconLoader group's default size (kiconthemes
/// `src/kicontheme.cpp:468-473` at v6.31.0), mapped as
/// `docs/platform-facts.md` §2.1.8 maps the groups:
/// - `small`: `SmallDefault`
/// - `toolbar`: `MainToolbarDefault`
/// - `large`: `DesktopDefault`
/// - `dialog`: `DialogDefault`
/// - `panel`: `PanelDefault`
///
/// A key the theme omits, or one that is not a size, has KIconTheme's own
/// fallback for the group ([`KICONTHEME_DEFAULT_SIZES`]), as KConfig returns
/// the default for a missing key or one it cannot convert. That fallback is
/// KDE's, not the preset's, and can differ from it: a theme without
/// `DesktopDefault` is drawn at 32 where Breeze states 48.
pub(crate) fn parse_icon_sizes_from_content(ini: &configparser::ini::Ini) -> IconSizes {
    let [small, toolbar, large, dialog, panel] = KICONTHEME_DEFAULT_SIZES.map(|(key, fallback)| {
        Some(
            ini.get("Icon Theme", key)
                .and_then(|s| s.trim().parse::<u32>().ok())
                .map_or(fallback, |sz| sz as f32),
        )
    });
    IconSizes {
        small,
        toolbar,
        large,
        dialog,
        panel,
    }
}

/// The `[Icon Theme]` key of each size [`parse_icon_sizes_from_content`]
/// reads (`small`, `toolbar`, `large`, `dialog`, `panel`, in that order) and
/// KIconTheme's fallback for its group: `Small` 16, `MainToolbar` 22,
/// `Desktop` 32, `Dialog` 32, `Panel` 48 (kiconthemes `src/kicontheme.cpp:160-167`
/// at v6.31.0), the size it keeps when `readEntry` finds no key
/// (kconfig `src/core/kconfiggroup.cpp:690-693` at v6.31.0) or cannot
/// convert the value (:256-269).
const KICONTHEME_DEFAULT_SIZES: [(&str, f32); 5] = [
    ("SmallDefault", 16.0),
    ("MainToolbarDefault", 22.0),
    ("DesktopDefault", 32.0),
    ("DialogDefault", 32.0),
    ("PanelDefault", 48.0),
];

/// Parse icon sizes from the active icon theme's index.theme file
/// ([`parse_icon_sizes_from_content`]), the copy the icon lookup reads the
/// theme's icons from ([`crate::icons::icon_base_dirs`]), so the sizes, the
/// index and the icons come from one copy.
///
/// Returns `IconSizes::default()` (all None) if no index.theme is found or
/// the file cannot be read.
pub(crate) fn parse_icon_sizes_from_index_theme(theme_name: &str) -> IconSizes {
    icon_sizes_in_bases(theme_name, crate::icons::icon_base_dirs())
}

/// [`parse_icon_sizes_from_index_theme`] over the icon base directories
/// `bases`: the first `<base>/<theme_name>/index.theme` in their order, for a
/// `theme_name` that names a theme directory ([`crate::icons::is_theme_name`]).
fn icon_sizes_in_bases(theme_name: &str, bases: &[std::path::PathBuf]) -> IconSizes {
    if !crate::icons::is_theme_name(theme_name) {
        return IconSizes::default();
    }
    let Some(bytes) = bases
        .iter()
        .find_map(|base| std::fs::read(base.join(theme_name).join("index.theme")).ok())
    else {
        return IconSizes::default();
    };
    let mut ini = create_kde_parser();
    read_kconfig(&mut ini, &String::from_utf8_lossy(&bytes));
    parse_icon_sizes_from_content(&ini)
}

/// kdeglobals as KConfig reads it: the files of [`kdeglobals_files`] layered
/// in order ([`read_kconfig_files`]); `None` when none of them can be read.
pub(crate) fn read_kdeglobals() -> Option<configparser::ini::Ini> {
    read_kconfig_files(&kdeglobals_files())
}

/// Whether `ini` asks for reduced motion: `[KDE] AnimationDurationFactor`
/// is 0 or below, which Breeze and Qt Quick take as 0 (K511, K528;
/// `-inf`, which no probe read, as -1).
pub(crate) fn reduce_motion(ini: &configparser::ini::Ini) -> bool {
    ini.get("KDE", "AnimationDurationFactor")
        .and_then(|value| value.trim().parse::<f32>().ok())
        .is_some_and(|factor| factor <= 0.0)
}

/// [`reduce_motion`] of kdeglobals ([`read_kdeglobals`]), as the KDE reader
/// reads it, for [`crate::detect::detect_reduced_motion`].
pub(crate) fn kdeglobals_reduce_motion() -> bool {
    reduce_motion(&read_kdeglobals().unwrap_or_else(create_kde_parser))
}

/// The caret's blink `ini` states: `[KDE] CursorBlinkRate`, the cycle in
/// milliseconds, read as an `i32`. A rate above 0 is bounded to 200..=2000
/// (plasma-integration 6.8.2 `qt6/src/platformtheme/khintssettings.cpp:79-80`)
/// and halved, the caret shown and hidden half the cycle each (qtbase 6.12.0
/// `src/widgets/widgets/qwidgetlinecontrol.cpp:1497-1509`), so both
/// durations are 100 to 1000; a rate of 0 or less states a caret that does
/// not blink (`caret_blink_off` 0 alone). Text that is not an `i32` (which
/// the KDE reader reports, `reader::kde`'s `unread_values`), or no
/// key, states nothing, and the preset's 500 / 500 applies, which is Qt's at
/// the unset rate's default of 1000. Qt's caret never stops blinking: no
/// time-out is written. The settings returned state the caret's fields
/// (`caret_blink_on_ms`, `caret_blink_off_ms`) and nothing else.
pub(crate) fn caret_blink(ini: &configparser::ini::Ini) -> crate::SystemOverrides {
    let mut caret = crate::SystemOverrides::default();
    let Some(rate) = ini
        .get("KDE", "CursorBlinkRate")
        .and_then(|value| value.trim().parse::<i32>().ok())
    else {
        return caret;
    };
    if rate > 0 {
        let half = u32::try_from(rate.clamp(200, 2000))
            .ok()
            .and_then(|cycle| cycle.checked_div(2));
        caret.caret_blink_on_ms = half;
        caret.caret_blink_off_ms = half;
    } else {
        caret.caret_blink_off_ms = Some(0);
    }
    caret
}

/// The icon theme `ini` names: `[Icons] Theme`, `None` where it is absent or
/// empty. In KConfig's cascade ([`read_kconfig_files`]) an empty value is a
/// value: it hides a name in the files below it (K548, measured), so the
/// reader states no icon theme and reads the value as written empty
/// (`SystemOverrides::kde_icon_theme_empty`): Qt reports `hicolor` and draws
/// its fallback `breeze`'s icons in their files' own colours, in the dark
/// scheme too (K726, measured), as `kde-breeze` then lays them.
pub(crate) fn icon_theme(ini: &configparser::ini::Ini) -> Option<String> {
    ini.get("Icons", "Theme").filter(|s| !s.is_empty())
}

/// The icon theme of kdeglobals ([`read_kdeglobals`]), the one the KDE
/// reader states, for `detect`'s icon-theme detection; the error says why
/// there is none.
pub(crate) fn kdeglobals_icon_theme() -> Result<String, String> {
    kconfig_files_icon_theme(&kdeglobals_files())
}

/// [`icon_theme`] of the KConfig files `files` layered
/// ([`read_kconfig_files`]); the error names the files.
fn kconfig_files_icon_theme(files: &[std::path::PathBuf]) -> Result<String, String> {
    let listed = || {
        files
            .iter()
            .map(|file| file.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let ini =
        read_kconfig_files(files).ok_or_else(|| format!("no file is readable: {}", listed()))?;
    icon_theme(&ini).ok_or_else(|| format!("`[Icons] Theme` is absent or empty in {}", listed()))
}

/// Whether kdeglobals ([`read_kdeglobals`]) states a dark theme
/// ([`window_background_is_dark`]); `None` when no kdeglobals file states a
/// window background, where the KDE reader takes Breeze Light's.
pub(crate) fn kdeglobals_is_dark() -> Option<bool> {
    kconfig_files_are_dark(&kdeglobals_files())
}

/// [`window_background_is_dark`] over the KConfig files `files` layered
/// ([`read_kconfig_files`]).
fn kconfig_files_are_dark(files: &[std::path::PathBuf]) -> Option<bool> {
    read_kconfig_files(files)
        .as_ref()
        .and_then(window_background_is_dark)
}

/// The kdeglobals files KConfig reads, lowest priority first
/// ([`kconfig_files_pure`] for `$XDG_CONFIG_DIRS` and [`kdeglobals_path`]).
fn kdeglobals_files() -> Vec<std::path::PathBuf> {
    kconfig_files_pure(
        "kdeglobals",
        std::env::var("XDG_CONFIG_DIRS").ok().as_deref(),
        kdeglobals_path(),
    )
}

/// `kwinrc` as KConfig reads it: the `kwinrc` files cascaded as kdeglobals
/// is ([`kconfig_files_pure`]: the config dirs, `kdedefaults` where they name
/// it, then the user's file in the user's config directory); `None` when
/// none of them can be read.
pub(crate) fn read_kwinrc() -> Option<configparser::ini::Ini> {
    read_kconfig_files(&kconfig_files_pure(
        "kwinrc",
        std::env::var("XDG_CONFIG_DIRS").ok().as_deref(),
        crate::detect::xdg_config_home().map(|dir| dir.join("kwinrc")),
    ))
}

/// `breezerc` as KConfig reads it, cascaded as [`read_kwinrc`] cascades
/// `kwinrc`; `None` when none of the files can be read. Breeze names the file
/// (`kcfgfile name="breezerc"` in breeze.kcfg at breeze v6.8.4) and reads it
/// from the user's config directory (K489, measured); the files beneath it
/// are KConfig's cascade of every file ([`kconfig_files_pure`]; K513,
/// K530, measured: a key in a config dir's `breezerc` alone is read, the
/// user's wins over it, and a `kdedefaults/breezerc` no config dir names is
/// not read).
pub(crate) fn read_breezerc() -> Option<configparser::ini::Ini> {
    read_kconfig_files(&kconfig_files_pure(
        "breezerc",
        std::env::var("XDG_CONFIG_DIRS").ok().as_deref(),
        crate::detect::xdg_config_home().map(|dir| dir.join("breezerc")),
    ))
}

/// `kcmfonts` (no `rc`: the fonts KCM binds its DPI setting to that file,
/// docs/platform-facts.md §1.3.7), where Plasma 6.7's font settings write a
/// forced font DPI, as KConfig reads it, cascaded as [`read_kwinrc`]
/// cascades `kwinrc`; `None` when none of the files can be read.
pub(crate) fn read_kcmfonts() -> Option<configparser::ini::Ini> {
    read_kcmfonts_in(
        std::env::var("XDG_CONFIG_DIRS").ok().as_deref(),
        crate::detect::xdg_config_home().as_deref(),
    )
}

/// [`read_kcmfonts`] over the config dirs `config_dirs` and the user's
/// config directory `config_home`.
fn read_kcmfonts_in(
    config_dirs: Option<&str>,
    config_home: Option<&std::path::Path>,
) -> Option<configparser::ini::Ini> {
    read_kconfig_files(&kconfig_files_pure(
        KCMFONTS,
        config_dirs,
        config_home.map(|dir| dir.join(KCMFONTS)),
    ))
}

/// The name of the file [`read_kcmfonts`] reads: `kcmfonts`, not
/// `kcmfontsrc`, which Plasma never writes (docs/platform-facts.md §1.3.7;
/// CHANGELOG 0.7.1).
const KCMFONTS: &str = "kcmfonts";

/// `kcminputrc`, where Plasma keeps the pointer's theme and size, as KConfig
/// reads it, cascaded as [`read_kwinrc`] cascades `kwinrc`; `None` when none
/// of the files can be read. A global theme's pointer is in
/// `kdedefaults/kcminputrc`, the user's own in `kcminputrc` (kde-more.md
/// K1291).
pub(crate) fn read_kcminputrc() -> Option<configparser::ini::Ini> {
    read_kcminputrc_in(
        std::env::var("XDG_CONFIG_DIRS").ok().as_deref(),
        crate::detect::xdg_config_home().as_deref(),
    )
}

/// [`read_kcminputrc`] over the config dirs `config_dirs` and the user's
/// config directory `config_home`.
fn read_kcminputrc_in(
    config_dirs: Option<&str>,
    config_home: Option<&std::path::Path>,
) -> Option<configparser::ini::Ini> {
    read_kconfig_files(&kconfig_files_pure(
        KCMINPUTRC,
        config_dirs,
        config_home.map(|dir| dir.join(KCMINPUTRC)),
    ))
}

/// The name of the file [`read_kcminputrc`] reads.
const KCMINPUTRC: &str = "kcminputrc";

/// The KConfig files `files` layered in order, later files overriding
/// earlier keys ([`read_kconfig`]). A file that cannot be read is skipped,
/// and its bytes are decoded lossily; `None` when no file can be read.
fn read_kconfig_files(files: &[std::path::PathBuf]) -> Option<configparser::ini::Ini> {
    let mut ini = create_kde_parser();
    let mut any = false;
    for bytes in files.iter().filter_map(|path| std::fs::read(path).ok()) {
        read_kconfig(&mut ini, &String::from_utf8_lossy(&bytes));
        any = true;
    }
    any.then_some(ini)
}

/// Parse KConfig `content` into `ini`, over the keys it already holds.
///
/// The lines KConfig skips are skipped (kconfig `src/core/kconfigini.cpp` at
/// a4e32e9d): a group header without `]` (`:100-112`, the group before it
/// stays current) and an entry with an empty key (`:168-171`). They are the
/// only lines configparser rejects, so one stray line no longer loses the
/// whole file.
pub(crate) fn read_kconfig(ini: &mut configparser::ini::Ini, content: &str) {
    let valid: String = content
        .lines()
        .filter(|line| {
            let line = line.trim();
            !(line.starts_with('[') && !line.contains(']')) && !line.starts_with('=')
        })
        .flat_map(|line| [line, "\n"])
        .collect();
    // Cannot fail: the filter above drops every line configparser rejects.
    let _ = ini.read_and_append(valid);
}

/// Create a configparser Ini instance configured for KDE files.
///
/// Uses case-sensitive mode and equals-only delimiter to correctly
/// handle KDE's PascalCase keys and colon-containing section names.
/// Only a line starting with `#` is a comment, as in KConfig (kconfig
/// `src/core/kconfigini.cpp:95-98` at a4e32e9d): a `#` or `;` inside a value,
/// as in `ColorScheme=My#Scheme`, is part of it.
pub(crate) fn create_kde_parser() -> configparser::ini::Ini {
    let tmp = configparser::ini::Ini::new_cs();
    let mut defaults = tmp.defaults();
    defaults.delimiters = vec!['='];
    defaults.comment_symbols = vec!['#'];
    defaults.enable_inline_comments = false;
    configparser::ini::Ini::new_from_defaults(defaults)
}

/// Parse a KDE "R,G,B" color string into its 8-bit channels (opaque).
///
/// Returns None for malformed values (never panics).
/// Exactly 3 comma-separated u8 components required.
pub(crate) fn parse_rgb(value: &str) -> Option<Srgb8> {
    let parts: Vec<&str> = value.split(',').collect();
    let [r_s, g_s, b_s] = parts.as_slice() else {
        return None;
    };
    let r = r_s.trim().parse::<u8>().ok()?;
    let g = g_s.trim().parse::<u8>().ok()?;
    let b = b_s.trim().parse::<u8>().ok()?;
    Some(Srgb8 { r, g, b })
}

/// The user's kdeglobals file, in the user's config directory
/// ([`crate::detect::xdg_config_home`]); `None` without one.
pub(crate) fn kdeglobals_path() -> Option<std::path::PathBuf> {
    crate::detect::xdg_config_home().map(|dir| dir.join("kdeglobals"))
}

/// Whether `[Colors:Window] BackgroundNormal` is dark by the KDE reader's
/// rule ([`kde_color_scheme`]: Plasma's grey below 192, a value KConfig
/// reads as unset taken as Breeze Light's window); `None` where the key is
/// absent.
fn window_background_is_dark(ini: &configparser::ini::Ini) -> Option<bool> {
    ini.get("Colors:Window", "BackgroundNormal")
        .map(|value| kde_color_scheme(Some(&value)) == Scheme::Dark)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    /// The 8-bit channels `(r, g, b)`.
    fn rgb(r: u8, g: u8, b: u8) -> Srgb8 {
        Srgb8 { r, g, b }
    }

    // === parse_rgb tests ===

    #[test]
    fn parse_rgb_valid_breeze_accent() {
        assert_eq!(parse_rgb("61,174,233"), Some(rgb(61, 174, 233)));
    }

    #[test]
    fn parse_rgb_handles_whitespace() {
        assert_eq!(parse_rgb("0, 0, 0"), Some(rgb(0, 0, 0)));
    }

    #[test]
    fn parse_rgb_white() {
        assert_eq!(parse_rgb("255,255,255"), Some(rgb(255, 255, 255)));
    }

    #[test]
    fn parse_rgb_invalid_text() {
        assert_eq!(parse_rgb("invalid"), None);
    }

    #[test]
    fn parse_rgb_too_few_components() {
        assert_eq!(parse_rgb("1,2"), None);
    }

    #[test]
    fn parse_rgb_too_many_components() {
        assert_eq!(parse_rgb("1,2,3,4"), None);
    }

    #[test]
    fn parse_rgb_out_of_u8_range() {
        assert_eq!(parse_rgb("256,0,0"), None);
    }

    #[test]
    fn parse_rgb_empty_string() {
        assert_eq!(parse_rgb(""), None);
    }

    // === window_background_is_dark tests ===

    #[test]
    fn window_background_is_dark_detects_breeze_dark() {
        let mut ini = create_kde_parser();
        ini.read("[Colors:Window]\nBackgroundNormal=20,22,24\n".to_string())
            .unwrap();
        assert_eq!(window_background_is_dark(&ini), Some(true));
    }

    #[test]
    fn window_background_is_dark_detects_breeze_light() {
        let mut ini = create_kde_parser();
        ini.read("[Colors:Window]\nBackgroundNormal=239,240,241\n".to_string())
            .unwrap();
        assert_eq!(window_background_is_dark(&ini), Some(false));
    }

    #[test]
    fn window_background_is_dark_is_none_when_missing() {
        let ini = create_kde_parser();
        assert_eq!(window_background_is_dark(&ini), None);
    }

    /// `detect` answers as the reader does for the same window colour: at
    /// Plasma's grey threshold, for `#rrggbb`, and for a form KConfig reads as unset.
    #[test]
    fn detect_and_the_reader_agree_at_the_threshold() {
        for (background, dark) in [
            ("192,192,192", false),
            ("191,191,191", true),
            ("#313a3f", true),
            ("1,2", false),
        ] {
            let mut ini = create_kde_parser();
            read_kconfig(
                &mut ini,
                &format!("[Colors:Window]\nBackgroundNormal={background}\n"),
            );
            assert_eq!(
                kde_color_scheme(Some(background)) == Scheme::Dark,
                dark,
                "{background}"
            );
            assert_eq!(window_background_is_dark(&ini), Some(dark), "{background}");
        }
    }

    // === create_kde_parser tests ===

    #[test]
    fn create_kde_parser_is_case_sensitive() {
        let mut ini = create_kde_parser();
        ini.read("[Colors:View]\nBackgroundNormal=255,255,255\n".to_string())
            .unwrap();
        assert!(ini.get("Colors:View", "BackgroundNormal").is_some());
    }

    #[test]
    fn create_kde_parser_preserves_section_colons() {
        let mut ini = create_kde_parser();
        ini.read("[Colors:Window]\nForegroundNormal=0,0,0\n".to_string())
            .unwrap();
        assert!(ini.get("Colors:Window", "ForegroundNormal").is_some());
    }

    #[test]
    fn create_kde_parser_equals_only_delimiter() {
        let mut ini = create_kde_parser();
        ini.read("[Test]\nsome:value=actual\n".to_string()).unwrap();
        assert_eq!(ini.get("Test", "some:value"), Some("actual".to_string()));
    }

    // === KConfig parsing ===

    /// `content` read as one kdeglobals file.
    fn kconfig(content: &str) -> configparser::ini::Ini {
        let mut ini = create_kde_parser();
        read_kconfig(&mut ini, content);
        ini
    }

    /// The colour scheme `content` names.
    fn scheme_name(content: &str) -> Option<String> {
        kconfig(content).get("General", "ColorScheme")
    }

    /// KConfig skips a group header without `]` and keeps the group before
    /// it; the rest of the file is still read.
    #[test]
    fn a_stray_group_line_is_skipped() {
        let name = scheme_name(
            "[Colors:Window\nBackgroundNormal=49,54,59\n\n[General]\nColorScheme=BreezeDark\n",
        );
        assert_eq!(name.as_deref(), Some("BreezeDark"));
    }

    /// KConfig skips an entry with an empty key.
    #[test]
    fn a_line_with_an_empty_key_is_skipped() {
        let name = scheme_name("[General]\n=stray\nColorScheme=BreezeDark\n");
        assert_eq!(name.as_deref(), Some("BreezeDark"));
    }

    /// KConfig has no inline comments: a `#` in a value is part of it.
    #[test]
    fn a_hash_in_a_value_is_kept() {
        let name = scheme_name("[General]\nColorScheme=My#Scheme\n");
        assert_eq!(name.as_deref(), Some("My#Scheme"));
    }

    // === KConfig cascade ===

    /// A fresh directory for one test's kdeglobals files, removed on drop.
    struct TempConfigDir(std::path::PathBuf);

    impl std::ops::Deref for TempConfigDir {
        type Target = std::path::Path;

        fn deref(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl Drop for TempConfigDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn temp_config_dir(tag: &str) -> TempConfigDir {
        let dir = std::env::temp_dir().join(format!(
            "native-theme-kdeglobals-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("kdedefaults")).unwrap();
        TempConfigDir(dir)
    }

    fn paths(paths: &[&str]) -> Vec<std::path::PathBuf> {
        paths.iter().map(std::path::PathBuf::from).collect()
    }

    /// The kdeglobals files of [`kconfig_files_pure`].
    fn kdeglobals_files_pure(
        config_dirs: Option<&str>,
        user_file: Option<std::path::PathBuf>,
    ) -> Vec<std::path::PathBuf> {
        kconfig_files_pure("kdeglobals", config_dirs, user_file)
    }

    /// Review 78, M1: the forced font DPI is read from `kcmfonts`, the file
    /// the fonts KCM binds it to (docs/platform-facts.md §1.3.7), not from
    /// `kcmfontsrc`.
    #[test]
    fn the_forced_font_dpi_s_file_is_kcmfonts() {
        let dir = temp_config_dir("kcmfonts");
        let home = dir.join("home");
        let etc = dir.join("etc");
        for folder in [&home, &etc] {
            std::fs::create_dir_all(folder).unwrap();
        }
        let dirs = etc.to_str().unwrap();
        let forced = |config_dirs: &str| {
            read_kcmfonts_in(Some(config_dirs), Some(&home))
                .and_then(|ini| ini.get("General", "forceFontDPI"))
        };
        std::fs::write(home.join("kcmfontsrc"), "[General]\nforceFontDPI=144\n").unwrap();
        assert_eq!(forced(dirs), None);
        std::fs::write(home.join("kcmfonts"), "[General]\nforceFontDPI=120\n").unwrap();
        assert_eq!(forced(dirs).as_deref(), Some("120"));
        std::fs::write(etc.join("kcmfonts"), "[General]\nforceFontDPI=168\n").unwrap();
        std::fs::remove_file(home.join("kcmfonts")).unwrap();
        assert_eq!(forced(dirs).as_deref(), Some("168"));
    }

    /// kde-more.md K1291: a global theme's pointer, written into
    /// `kdedefaults/kcminputrc`, is read where the config dirs name that
    /// folder, as Plasma's session does, and the user's own `kcminputrc` lies
    /// over it, key by key.
    #[test]
    fn the_pointer_s_file_is_kcminputrc() {
        let home = temp_config_dir("kcminputrc");
        let defaults = home.join("kdedefaults");
        let dirs = defaults.to_str().unwrap();
        let read = |key: &str| {
            read_kcminputrc_in(Some(dirs), Some(&home)).and_then(|ini| ini.get("Mouse", key))
        };
        assert_eq!(read("cursorTheme"), None);
        std::fs::write(
            defaults.join("kcminputrc"),
            "[Mouse]\ncursorTheme=breeze_cursors\n",
        )
        .unwrap();
        assert_eq!(read("cursorTheme").as_deref(), Some("breeze_cursors"));
        assert_eq!(read("cursorSize"), None);
        std::fs::write(home.join("kcminputrc"), "[Mouse]\ncursorSize=36\n").unwrap();
        assert_eq!(read("cursorTheme").as_deref(), Some("breeze_cursors"));
        assert_eq!(read("cursorSize").as_deref(), Some("36"));
        std::fs::write(home.join("kcminputrc"), "[Mouse]\ncursorTheme=Bibata\n").unwrap();
        assert_eq!(read("cursorTheme").as_deref(), Some("Bibata"));
    }

    /// `kwinrc` cascades as kdeglobals does, `kdedefaults` beside the user's
    /// file where the config dirs name it, as Plasma's session does.
    #[test]
    fn kwinrc_files_cascade_as_kdeglobals() {
        let files = kconfig_files_pure(
            "kwinrc",
            Some("/home/u/.config/kdedefaults:/etc/xdg"),
            Some("/home/u/.config/kwinrc".into()),
        );
        assert_eq!(
            files,
            paths(&[
                "/etc/xdg/kwinrc",
                "/home/u/.config/kdedefaults/kwinrc",
                "/home/u/.config/kwinrc",
            ])
        );
    }

    #[test]
    fn kdeglobals_files_follow_plasmas_config_dirs() {
        let files = kdeglobals_files_pure(
            Some("/home/u/.config/kdedefaults:/etc/xdg"),
            Some("/home/u/.config/kdeglobals".into()),
        );
        assert_eq!(
            files,
            paths(&[
                "/etc/xdg/kdeglobals",
                "/home/u/.config/kdedefaults/kdeglobals",
                "/home/u/.config/kdeglobals",
            ])
        );
    }

    /// Without `$XDG_CONFIG_DIRS`, or with only relative entries, the config
    /// dirs are `/etc/xdg`; `kdedefaults`, which no path names, is not read
    /// (K530).
    #[test]
    fn kdeglobals_files_default_to_etc_xdg() {
        let expected = paths(&["/etc/xdg/kdeglobals", "/home/u/.config/kdeglobals"]);
        for config_dirs in [None, Some(""), Some("relative:")] {
            let files =
                kdeglobals_files_pure(config_dirs, Some("/home/u/.config/kdeglobals".into()));
            assert_eq!(files, expected, "{config_dirs:?}");
        }
    }

    #[test]
    fn kdeglobals_files_read_the_config_dirs_last_first_once_each() {
        let files = kdeglobals_files_pure(
            Some("/opt/a:/opt/b:/opt/a"),
            Some("/home/u/.config/kdeglobals".into()),
        );
        assert_eq!(
            files,
            paths(&[
                "/opt/b/kdeglobals",
                "/opt/a/kdeglobals",
                "/home/u/.config/kdeglobals",
            ])
        );
    }

    /// Without a config directory there is no user file and no
    /// `kdedefaults` beside it: only the config dirs' files.
    #[test]
    fn kdeglobals_files_without_a_config_directory_are_the_config_dirs() {
        assert_eq!(
            kdeglobals_files_pure(None, None),
            paths(&["/etc/xdg/kdeglobals"])
        );
        assert_eq!(
            kdeglobals_files_pure(Some("/opt/a:/opt/b"), None),
            paths(&["/opt/b/kdeglobals", "/opt/a/kdeglobals"])
        );
    }

    /// A ColorScheme set only in `kdedefaults/kdeglobals`, as Plasma 6 writes
    /// it, names the theme where the config dirs name the folder, as Plasma's
    /// session does; each file overrides the keys of the ones before.
    #[test]
    fn the_scheme_name_and_icon_theme_cascade_from_kdedefaults()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_config_dir("cascade");
        std::fs::create_dir_all(dir.join("xdg"))?;
        std::fs::write(
            dir.join("xdg/kdeglobals"),
            "[General]\nColorScheme=SystemScheme\n\n[KDE]\nAnimationDurationFactor=0\n",
        )?;
        std::fs::write(
            dir.join("kdedefaults/kdeglobals"),
            "[General]\nColorScheme=BreezeDark\n\n[Icons]\nTheme=breeze-dark\n",
        )?;
        std::fs::write(
            dir.join("kdeglobals"),
            "[Colors:Window]\nBackgroundNormal=49,54,59\n",
        )?;
        let config_dirs = format!(
            "{}:{}",
            dir.join("kdedefaults").to_str().ok_or("a UTF-8 path")?,
            dir.join("xdg").to_str().ok_or("a UTF-8 path")?
        );
        let files = kdeglobals_files_pure(Some(&config_dirs), Some(dir.join("kdeglobals")));
        let ini = read_kconfig_files(&files).ok_or("the files are readable")?;
        assert_eq!(
            ini.get("General", "ColorScheme").as_deref(),
            Some("BreezeDark")
        );
        assert!(reduce_motion(&ini));
        assert_eq!(window_background_is_dark(&ini), Some(true));
        assert_eq!(icon_theme(&ini).as_deref(), Some("breeze-dark"));
        Ok(())
    }

    /// kde-more.md K548 (measured): KConfig takes an empty `[Icons] Theme` as a value, so an
    /// empty one in the user's file hides the system's name and names no theme, and an empty one
    /// in the system's file under the user's name leaves the user's name.
    #[test]
    fn an_empty_icon_theme_hides_the_files_below() -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_config_dir("empty-icons");
        std::fs::create_dir_all(dir.join("xdg"))?;
        let xdg = dir.join("xdg");
        let files = kdeglobals_files_pure(
            Some(xdg.to_str().ok_or("a UTF-8 path")?),
            Some(dir.join("kdeglobals")),
        );
        let layered = |user: &str, system: &str| -> Result<_, Box<dyn std::error::Error>> {
            std::fs::write(dir.join("kdeglobals"), user)?;
            std::fs::write(xdg.join("kdeglobals"), system)?;
            Ok(kconfig_files_icon_theme(&files))
        };
        assert!(layered("[Icons]\nTheme=\n", "[Icons]\nTheme=breeze-dark\n")?.is_err());
        assert_eq!(
            layered("[Icons]\nTheme=breeze-dark\n", "[Icons]\nTheme=\n")?,
            Ok("breeze-dark".to_owned())
        );
        assert_eq!(
            layered("[Icons]\n", "[Icons]\nTheme=breeze-dark\n")?,
            Ok("breeze-dark".to_owned())
        );
        Ok(())
    }

    /// Probe Q9 (K530): the user's `breezerc` and kdeglobals win over a
    /// config dir's, a key a config dir's file alone holds is read, and a
    /// `kdedefaults` folder the config dirs do not name is not read.
    #[test]
    fn the_user_s_file_wins_and_an_unnamed_kdedefaults_is_not_read()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_config_dir("folders");
        std::fs::create_dir_all(dir.join("xdg"))?;
        let xdg = dir.join("xdg");
        let config_dirs = xdg.to_str().ok_or("a UTF-8 path")?;
        std::fs::write(xdg.join("breezerc"), "[Style]\nAnimationsDuration=400\n")?;
        std::fs::write(dir.join("breezerc"), "[Style]\nAnimationsDuration=200\n")?;
        std::fs::write(
            dir.join("kdedefaults/breezerc"),
            "[Style]\nAnimationSteps=5\n",
        )?;
        std::fs::write(xdg.join("kdeglobals"), "[KDE]\nAnimationDurationFactor=2\n")?;
        std::fs::write(
            dir.join("kdeglobals"),
            "[KDE]\nAnimationDurationFactor=0.5\n",
        )?;
        let read = |name: &str| {
            read_kconfig_files(&kconfig_files_pure(
                name,
                Some(config_dirs),
                Some(dir.join(name)),
            ))
            .ok_or("the files are readable")
        };
        let breezerc = read("breezerc")?;
        assert_eq!(
            breezerc.get("Style", "AnimationsDuration").as_deref(),
            Some("200")
        );
        assert_eq!(breezerc.get("Style", "AnimationSteps"), None);
        assert_eq!(
            read("kdeglobals")?
                .get("KDE", "AnimationDurationFactor")
                .as_deref(),
            Some("0.5")
        );
        std::fs::write(dir.join("kdeglobals"), "[General]\n")?;
        assert_eq!(
            read("kdeglobals")?
                .get("KDE", "AnimationDurationFactor")
                .as_deref(),
            Some("2")
        );
        Ok(())
    }

    /// kdeglobals files that state no window background say nothing about
    /// darkness, so detect's fallback goes on to the next source; a window
    /// background of any form is read as the reader reads it.
    #[test]
    fn a_kdeglobals_without_a_window_background_is_not_light() {
        let dir = temp_config_dir("colourless");
        std::fs::write(dir.join("kdeglobals"), "[General]\nColorScheme=Custom\n").unwrap();
        std::fs::write(dir.join("kdedefaults/kdeglobals"), "[General]\n").unwrap();
        let files = [dir.join("kdedefaults/kdeglobals"), dir.join("kdeglobals")];
        assert_eq!(kconfig_files_are_dark(&files), None);
        std::fs::write(
            dir.join("kdedefaults/kdeglobals"),
            "[Colors:Window]\nBackgroundNormal=not,a,colour\n",
        )
        .unwrap();
        assert_eq!(
            kconfig_files_are_dark(&files),
            Some(kde_color_scheme(Some("not,a,colour")) == Scheme::Dark)
        );
        std::fs::write(
            dir.join("kdeglobals"),
            "[Colors:Window]\nBackgroundNormal=49,54,59\n",
        )
        .unwrap();
        assert_eq!(kconfig_files_are_dark(&files), Some(true));
    }

    /// The icon theme `detect` reports is the cascade's, as the reader's: a
    /// file without the key leaves the one before it; the failures name the
    /// files.
    #[test]
    fn the_detected_icon_theme_is_the_cascades() -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_config_dir("icon-theme");
        let files = [dir.join("kdedefaults/kdeglobals"), dir.join("kdeglobals")];
        let failure = kconfig_files_icon_theme(&files)
            .err()
            .ok_or("no file is readable yet")?;
        assert!(failure.contains("no file is readable"), "got: {failure}");
        assert!(failure.contains("kdedefaults/kdeglobals"), "got: {failure}");

        std::fs::write(dir.join("kdeglobals"), "[General]\nColorScheme=Custom\n")?;
        let failure = kconfig_files_icon_theme(&files)
            .err()
            .ok_or("no file names an icon theme yet")?;
        assert!(
            failure.contains("`[Icons] Theme` is absent or empty"),
            "got: {failure}"
        );

        std::fs::write(
            dir.join("kdedefaults/kdeglobals"),
            "[Icons]\nTheme=breeze-dark\n",
        )?;
        assert_eq!(
            kconfig_files_icon_theme(&files),
            Ok("breeze-dark".to_string())
        );
        let ini = read_kconfig_files(&files).ok_or("the files are readable")?;
        assert_eq!(icon_theme(&ini).as_deref(), Some("breeze-dark"));
        Ok(())
    }

    /// A missing file, here the user's, reads as empty; with no file at all
    /// there is nothing.
    #[test]
    fn a_missing_kdeglobals_file_reads_as_empty() {
        let dir = temp_config_dir("missing");
        std::fs::write(
            dir.join("kdeglobals"),
            "[General]\nColorScheme=BreezeDark\n",
        )
        .unwrap();
        let ini = read_kconfig_files(&[dir.join("kdeglobals"), dir.join("absent")])
            .expect("one file is readable");
        assert_eq!(
            ini.get("General", "ColorScheme").as_deref(),
            Some("BreezeDark")
        );
        assert!(read_kconfig_files(&[dir.join("absent")]).is_none());
    }

    /// A byte that is not UTF-8 is replaced; the rest of the theme is read.
    #[test]
    fn a_non_utf8_byte_keeps_the_theme() -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_config_dir("non-utf8");
        std::fs::write(
            dir.join("kdeglobals"),
            b"[General]\nColorScheme=Caf\xe9\n\n[Colors:Window]\nBackgroundNormal=49,54,59\n",
        )?;
        let ini = read_kconfig_files(&[dir.join("kdeglobals")]).ok_or("the file is readable")?;
        assert_eq!(
            ini.get("General", "ColorScheme").as_deref(),
            Some("Caf\u{fffd}")
        );
        assert_eq!(
            colors::get_color(&ini, "Colors:Window", "BackgroundNormal"),
            Some(crate::Color::from_srgb8(49, 54, 59, 255))
        );
        Ok(())
    }

    /// KConfig has no `;` comments: a `;` in a value is part of it, and a
    /// line starting with `;` is an entry.
    #[test]
    fn a_semicolon_is_not_a_comment() {
        let mut ini = create_kde_parser();
        read_kconfig(
            &mut ini,
            "[General]\n;ColorScheme=Hidden\nColorScheme=My;Scheme\n",
        );
        assert_eq!(
            ini.get("General", "ColorScheme").as_deref(),
            Some("My;Scheme")
        );
        assert_eq!(
            ini.get("General", ";ColorScheme").as_deref(),
            Some("Hidden")
        );
    }

    /// `[KDE] CursorBlinkRate` is bounded to 200..=2000 and halved into both
    /// durations; 0 or less states no blink; text that is not an integer, or
    /// no key, states nothing; no time-out is ever written.
    #[test]
    fn the_blink_rate_is_halved_within_qts_bound() {
        let cases: [(&str, Option<u32>, Option<u32>); 8] = [
            ("[KDE]\nCursorBlinkRate=1000\n", Some(500), Some(500)),
            ("[KDE]\nCursorBlinkRate=1001\n", Some(500), Some(500)),
            ("[KDE]\nCursorBlinkRate=100\n", Some(100), Some(100)),
            ("[KDE]\nCursorBlinkRate=5000\n", Some(1000), Some(1000)),
            ("[KDE]\nCursorBlinkRate=0\n", None, Some(0)),
            ("[KDE]\nCursorBlinkRate=-1\n", None, Some(0)),
            ("[KDE]\nCursorBlinkRate=fast\n", None, None),
            ("[Colors:Window]\nBackgroundNormal=49,54,59\n", None, None),
        ];
        for (content, on, off) in cases {
            let caret = caret_blink(&kconfig(content));
            assert_eq!(
                (
                    caret.caret_blink_on_ms,
                    caret.caret_blink_off_ms,
                    caret.caret_blink_timeout_ms
                ),
                (on, off, None),
                "{content:?}"
            );
        }
    }

    // === KDE-05: Icon sizes from index.theme ===

    /// Breeze's index.theme from breeze-icons 6.30.0
    /// (`/usr/share/icons/breeze/index.theme`): its `[Icon Theme]` group
    /// (:1-145), `[actions/12]` (:146-150) and `[apps/32]` (:329-332).
    const BREEZE_INDEX_THEME: &str = include_str!("../../tests/fixtures/kde/breeze-index.theme");

    /// The sizes are the `[Icon Theme]` group's `*Default` keys, as
    /// KIconTheme reads them, not the smallest directories the theme lists.
    #[test]
    fn icon_sizes_are_the_icon_themes_default_keys() {
        let mut ini = create_kde_parser();
        read_kconfig(&mut ini, BREEZE_INDEX_THEME);
        assert_eq!(
            parse_icon_sizes_from_content(&ini),
            IconSizes {
                toolbar: Some(22.0),
                small: Some(16.0),
                large: Some(48.0),
                dialog: Some(32.0),
                panel: Some(48.0),
            }
        );
    }

    #[test]
    fn test_parse_icon_sizes_missing_theme() {
        let sizes =
            parse_icon_sizes_from_index_theme("nonexistent_theme_that_does_not_exist_12345");
        assert!(
            sizes.small.is_none(),
            "small should be None for missing theme"
        );
        assert!(
            sizes.toolbar.is_none(),
            "toolbar should be None for missing theme"
        );
        assert!(
            sizes.large.is_none(),
            "large should be None for missing theme"
        );
        assert!(
            sizes.dialog.is_none(),
            "dialog should be None for missing theme"
        );
        assert!(
            sizes.panel.is_none(),
            "panel should be None for missing theme"
        );
    }

    /// A theme that states no default sizes has KIconTheme's fallbacks,
    /// whatever directories it lists.
    #[test]
    fn an_icon_theme_without_default_keys_has_kiconthemes_fallbacks() {
        let content = "\
[Icon Theme]
Name=sizeless
Directories=actions/12

[actions/12]
Size=12
Context=Actions
Type=Fixed
";
        let mut ini = create_kde_parser();
        read_kconfig(&mut ini, content);
        assert_eq!(
            parse_icon_sizes_from_content(&ini),
            IconSizes {
                toolbar: Some(22.0),
                small: Some(16.0),
                large: Some(32.0),
                dialog: Some(32.0),
                panel: Some(48.0),
            }
        );
    }

    /// The index.theme is found in any base directory, `~/.icons` among
    /// them, the first base holding it winning.
    #[test]
    fn the_index_theme_is_found_in_any_icon_base_dir() {
        let dir = temp_config_dir("icon-bases");
        let data_icons = dir.join("share/icons");
        let dot_icons = dir.join("home/.icons");
        std::fs::create_dir_all(dot_icons.join("dotted")).unwrap();
        std::fs::create_dir_all(data_icons.join("both")).unwrap();
        std::fs::create_dir_all(dot_icons.join("both")).unwrap();
        std::fs::write(
            dot_icons.join("dotted/index.theme"),
            "[Icon Theme]\nSmallDefault=24\n",
        )
        .unwrap();
        std::fs::write(
            data_icons.join("both/index.theme"),
            "[Icon Theme]\nDesktopDefault=64\n",
        )
        .unwrap();
        std::fs::write(
            dot_icons.join("both/index.theme"),
            "[Icon Theme]\nDesktopDefault=32\n",
        )
        .unwrap();
        let bases = [data_icons, dot_icons];

        let dotted = icon_sizes_in_bases("dotted", &bases);
        assert_eq!(dotted.small, Some(24.0));
        assert_eq!(icon_sizes_in_bases("both", &bases).large, Some(64.0));
        assert_eq!(icon_sizes_in_bases("absent", &bases), IconSizes::default());
    }

    /// A theme in `~/.icons` and in the data home gives its sizes from the
    /// copy the icon lookup reads ([`crate::icons::icon_base_dirs`]), the
    /// data home's, whose `index.theme` is also the one the lookup's index
    /// comes from.
    #[test]
    fn the_sizes_come_from_the_copy_the_icons_come_from() {
        let dir = temp_config_dir("icon-copies");
        let home = dir.join("home");
        let system = dir.join("usr/share");
        std::fs::create_dir_all(system.join("icons")).unwrap();
        for (base, small) in [(".icons", 22), (".local/share/icons", 16)] {
            std::fs::create_dir_all(home.join(base).join("copied")).unwrap();
            std::fs::write(
                home.join(base).join("copied/index.theme"),
                format!("[Icon Theme]\nSmallDefault={small}\nDirectories=actions\n"),
            )
            .unwrap();
        }
        let bases = crate::icons::icon_base_dirs_in(Some(&home), None, Some(system.as_os_str()));
        assert_eq!(icon_sizes_in_bases("copied", &bases).small, Some(16.0));
        assert!(
            crate::icons::theme_index("copied", &bases)
                .is_some_and(|index| index.contains("SmallDefault=16"))
        );
    }

    /// A key a found theme omits, or one that is no size, has KIconTheme's
    /// own fallback for its group.
    #[test]
    fn a_key_the_icon_theme_omits_has_kiconthemes_fallback() {
        let mut ini = create_kde_parser();
        read_kconfig(
            &mut ini,
            "[Icon Theme]\nName=partial\nSmallDefault=24\nPanelDefault=big\n",
        );
        assert_eq!(
            parse_icon_sizes_from_content(&ini),
            IconSizes {
                toolbar: Some(22.0),
                small: Some(24.0),
                large: Some(32.0),
                dialog: Some(32.0),
                panel: Some(48.0),
            }
        );
    }

    /// A name that is not one directory, as `../dotted`, is no theme: the
    /// search never leaves the base directories.
    #[test]
    fn an_icon_theme_name_with_a_path_is_not_searched() {
        let dir = temp_config_dir("icon-name");
        std::fs::create_dir_all(dir.join("icons")).unwrap();
        std::fs::create_dir_all(dir.join("dotted")).unwrap();
        std::fs::write(
            dir.join("dotted/index.theme"),
            "[Icon Theme]\nSmallDefault=24\n",
        )
        .unwrap();
        let bases = [dir.join("icons")];
        assert_eq!(
            icon_sizes_in_bases("../dotted", &bases),
            IconSizes::default()
        );
    }

    #[test]
    fn test_parse_icon_sizes_no_icon_theme_section() {
        let content = "\
[General]
Name=whatever
";
        let mut ini = create_kde_parser();
        ini.read(content.to_string()).unwrap();
        let sizes = parse_icon_sizes_from_content(&ini);
        assert_eq!(sizes.small, Some(16.0));
        assert_eq!(sizes.toolbar, Some(22.0));
        assert_eq!(sizes.large, Some(32.0));
    }
}
