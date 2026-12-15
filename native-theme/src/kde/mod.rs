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
//!   file, read under it as KConfig cascades them.
//! - `kwinrc`: the window decoration's border size (`[org.kde.kdecoration2]`).
//! - `kdedefaults/kwinrc`: the defaults beneath the user's `kwinrc`, read
//!   under it as kdeglobals' are.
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
/// ([`parse_icon_sizes_from_content`]), found where KIconTheme finds it
/// ([`kde_icon_base_dirs`]).
///
/// Returns `IconSizes::default()` (all None) if no index.theme is found or
/// the file cannot be read.
pub(crate) fn parse_icon_sizes_from_index_theme(theme_name: &str) -> IconSizes {
    let bases = kde_icon_base_dirs(
        std::env::home_dir().as_deref(),
        std::env::var_os("XDG_DATA_HOME").as_deref(),
        std::env::var_os("XDG_DATA_DIRS").as_deref(),
    );
    icon_sizes_in_bases(theme_name, &bases)
}

/// The icon base directories KIconTheme searches for a theme's index.theme,
/// in its order: `QStandardPaths::locateAll(GenericDataLocation, "icons")`
/// (kiconthemes `src/kicontheme.cpp:382` at v6.31.0, the first holding the
/// theme's index.theme winning, :395-405), which is the data home
/// (`$XDG_DATA_HOME`, `data_home`), then each data dir (`$XDG_DATA_DIRS`,
/// `data_dirs`; qtbase `src/corelib/io/qstandardpaths_unix.cpp:452` at
/// v6.11.2), each joined with `icons`. `~/.icons`, which the freedesktop icon
/// lookup also searches ([`crate::icons::icon_base_dirs`]) and KIconTheme
/// does not, comes last. Without a home directory the data dirs are still
/// searched.
fn kde_icon_base_dirs(
    home: Option<&std::path::Path>,
    data_home: Option<&std::ffi::OsStr>,
    data_dirs: Option<&std::ffi::OsStr>,
) -> Vec<std::path::PathBuf> {
    crate::icons::xdg_data_home(data_home, home)
        .into_iter()
        .chain(crate::icons::xdg_data_dirs(data_dirs))
        .map(|dir| dir.join("icons"))
        .chain(home.map(|home| home.join(".icons")))
        .collect()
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
/// is 0.
pub(crate) fn reduce_motion(ini: &configparser::ini::Ini) -> bool {
    ini.get("KDE", "AnimationDurationFactor")
        .and_then(|value| value.trim().parse::<f32>().ok())
        == Some(0.0)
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
/// not blink (`caret_blink_off` 0 alone). Text that is not an `i32`, or no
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
/// empty.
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
/// is ([`kconfig_files_pure`]: the config dirs, `kdedefaults`, then the
/// user's file in the user's config directory); `None` when none of them can
/// be read.
pub(crate) fn read_kwinrc() -> Option<configparser::ini::Ini> {
    read_kconfig_files(&kconfig_files_pure(
        "kwinrc",
        std::env::var("XDG_CONFIG_DIRS").ok().as_deref(),
        crate::detect::xdg_config_home().map(|dir| dir.join("kwinrc")),
    ))
}

/// The file `name` in each of `config_dirs` (`$XDG_CONFIG_DIRS`), last
/// first, then the user's `user_file`, which is `None` without a config
/// directory.
///
/// KConfig reads every `kdeglobals` `QStandardPaths::locateAll` finds, in
/// reverse, so the user's file comes last and wins (kconfig
/// `src/core/kconfig.cpp:740`, `:761-766` at a4e32e9d). The config dirs are
/// `$XDG_CONFIG_DIRS`'s absolute entries without duplicates, `/etc/xdg` when
/// none is left (qtbase `src/corelib/io/qstandardpaths_unix.cpp:370-389`,
/// `:403-413` at 512d45ad). Plasma puts `kdedefaults` beside the user's file
/// first in `$XDG_CONFIG_DIRS` (plasma-workspace
/// `startkde/startplasma.cpp:419-426` at 8bd4f86a); it is added there when
/// `config_dirs` lacks it, for a process started outside Plasma's session;
/// without a `user_file` there is no `kdedefaults` either. Every KConfig file
/// of the user's settings, `kwinrc` too, is found so.
fn kconfig_files_pure(
    name: &str,
    config_dirs: Option<&str>,
    user_file: Option<std::path::PathBuf>,
) -> Vec<std::path::PathBuf> {
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    for dir in config_dirs
        .unwrap_or_default()
        .split(':')
        .filter(|dir| dir.starts_with('/'))
    {
        let dir = std::path::PathBuf::from(dir);
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    if dirs.is_empty() {
        dirs.push(std::path::PathBuf::from("/etc/xdg"));
    }
    if let Some(defaults) = user_file
        .as_deref()
        .and_then(std::path::Path::parent)
        .map(|dir| dir.join("kdedefaults"))
        && !dirs.contains(&defaults)
    {
        dirs.insert(0, defaults);
    }
    let mut files: Vec<std::path::PathBuf> = dirs.iter().rev().map(|dir| dir.join(name)).collect();
    if let Some(user_file) = user_file
        && !files.contains(&user_file)
    {
        files.push(user_file);
    }
    files
}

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
    /// Plasma's grey threshold, and for a form KConfig reads as unset.
    #[test]
    fn detect_and_the_reader_agree_at_the_threshold() {
        for (background, dark) in [
            ("192,192,192", false),
            ("191,191,191", true),
            ("#313a3f", false),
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

    /// `kwinrc` cascades as kdeglobals does, `kdedefaults` beside the user's
    /// file.
    #[test]
    fn kwinrc_files_cascade_as_kdeglobals() {
        let files = kconfig_files_pure(
            "kwinrc",
            Some("/etc/xdg"),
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
    /// dirs are `/etc/xdg`, and `kdedefaults` is read as Plasma adds it.
    #[test]
    fn kdeglobals_files_default_to_etc_xdg_and_kdedefaults() {
        let expected = paths(&[
            "/etc/xdg/kdeglobals",
            "/home/u/.config/kdedefaults/kdeglobals",
            "/home/u/.config/kdeglobals",
        ]);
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
                "/home/u/.config/kdedefaults/kdeglobals",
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
    /// it, names the theme; each file overrides the keys of the ones before.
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
        let files = kdeglobals_files_pure(
            Some(dir.join("xdg").to_str().ok_or("a UTF-8 path")?),
            Some(dir.join("kdeglobals")),
        );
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

    /// KIconTheme's order: the user's data home, then each data dir, then
    /// `~/.icons`, which KDE does not search, last; with no home directory
    /// the data dirs are still searched.
    #[test]
    fn kde_icon_base_dirs_follow_kiconthemes_order() {
        use std::ffi::OsStr;
        use std::path::Path;

        assert_eq!(
            kde_icon_base_dirs(Some(Path::new("/h")), None, Some(OsStr::new("/a:rel:/b"))),
            paths(&["/h/.local/share/icons", "/a/icons", "/b/icons", "/h/.icons"])
        );
        assert_eq!(
            kde_icon_base_dirs(
                Some(Path::new("/h")),
                Some(OsStr::new("/data")),
                Some(OsStr::new(""))
            ),
            paths(&[
                "/data/icons",
                "/usr/local/share/icons",
                "/usr/share/icons",
                "/h/.icons"
            ])
        );
        assert_eq!(
            kde_icon_base_dirs(None, Some(OsStr::new("rel")), Some(OsStr::new("/a"))),
            paths(&["/a/icons"])
        );
    }

    /// A theme the user installed over a system one, as "Get New Icons"
    /// does into `~/.local/share/icons`, gives the user copy's sizes, the
    /// copy KIconTheme reads.
    #[test]
    fn the_users_copy_of_an_icon_theme_wins() {
        let dir = temp_config_dir("icon-user-copy");
        let home = dir.join("home");
        let system = dir.join("usr/share");
        std::fs::create_dir_all(home.join(".local/share/icons/copied")).unwrap();
        std::fs::create_dir_all(system.join("icons/copied")).unwrap();
        std::fs::write(
            home.join(".local/share/icons/copied/index.theme"),
            "[Icon Theme]\nDesktopDefault=64\n",
        )
        .unwrap();
        std::fs::write(
            system.join("icons/copied/index.theme"),
            "[Icon Theme]\nDesktopDefault=48\n",
        )
        .unwrap();
        let bases = kde_icon_base_dirs(Some(&home), None, Some(system.as_os_str()));
        assert_eq!(icon_sizes_in_bases("copied", &bases).large, Some(64.0));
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
