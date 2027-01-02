// Linux freedesktop icon theme lookup
//
// Resolves IconRole variants to SVG bytes from the user's active desktop
// icon theme (Adwaita, Breeze, Papirus, etc.) using the freedesktop-icons
// crate. Returns None when the role has no freedesktop mapping or the
// icon is not found in the active theme or a theme it inherits from;
// hicolor, loose files and pixmaps never stand in for a missing icon.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

use crate::IconData;
use crate::animated::{AnimatedIcon, TransformAnimation};
use crate::icons::{
    MAX_ICON_DECODE_BYTES, has_theme_index, icon_base_dirs, ini_value, installed_themes,
    theme_index,
};
use std::path::{Component, Path, PathBuf};

/// Frame duration for freedesktop sprite sheet animations (80ms per frame).
const FREEDESKTOP_FRAME_DURATION_MS: u32 = 80;

/// Spin duration for single-frame icons animated with rotation (1 second).
const FREEDESKTOP_SPIN_DURATION_MS: u32 = 1000;

/// The icon theme whose spinner is its still cog, turned: KDE's busy
/// indicator turns `process-working-symbolic` (KDE spec §2.2; K68 of
/// `docs/todo_v0.8.3_correct-values-facts/kde-more.md`).
const BREEZE: &str = "breeze";

/// One turn of Breeze's cog: 2000 ms, linear (K68).
const BREEZE_SPIN_DURATION_MS: u32 = 2000;

/// The themes listed by the `Inherits=` key of an `index.theme`'s
/// `[Icon Theme]` group, in order.
fn inherits(index: &str) -> Vec<&str> {
    ini_value(index, "Icon Theme", "Inherits").map_or_else(Vec::new, |value| {
        value
            .split(',')
            .map(str::trim)
            .filter(|parent| !parent.is_empty())
            .collect()
    })
}

/// The parents `theme` declares in the `Inherits=` of its
/// [`theme_index`] in `bases`, the one `index.theme` the specification
/// reads.
fn declared_parents(theme: &str, bases: &[PathBuf]) -> Vec<String> {
    theme_index(theme, bases).map_or_else(Vec::new, |index| {
        inherits(&index).into_iter().map(str::to_string).collect()
    })
}

/// The themes an icon for `theme` may come from, in the order the Icon
/// Theme Specification's `FindIconHelper` searches them: `theme`, then
/// each parent it declares in `Inherits=`, in declared order, each
/// followed depth-first by its own parents. A theme reached twice is
/// searched once, so a cycle ends. `hicolor` is left out unless it is
/// `theme` itself, and so is a parent that is not installed.
///
/// `None` when `theme` is not installed: nothing may stand in for it.
fn theme_chain(theme: &str, bases: &[PathBuf]) -> Option<Vec<String>> {
    if !has_theme_index(theme, bases) {
        return None;
    }
    let mut chain: Vec<String> = Vec::new();
    let mut pending = vec![theme.to_string()];
    while let Some(name) = pending.pop() {
        if chain.contains(&name) {
            continue;
        }
        let parents = declared_parents(&name, bases);
        chain.push(name);
        pending.extend(
            parents
                .into_iter()
                .rev()
                .filter(|parent| parent != "hicolor" && has_theme_index(parent, bases)),
        );
    }
    Some(chain)
}

/// [`theme_chain`] over [`icon_base_dirs`] for a theme of the
/// [`installed_themes`] snapshot, kept per theme name for the life of the
/// process, as freedesktop-icons keeps its theme list.
fn cached_theme_chain(theme: &str) -> Option<Vec<String>> {
    if !installed_themes().contains(theme) {
        return None;
    }
    type Chains = Mutex<HashMap<String, Option<Vec<String>>>>;
    static CHAINS: OnceLock<Chains> = OnceLock::new();
    let chains = CHAINS.get_or_init(Chains::default);
    if let Ok(known) = chains.lock()
        && let Some(chain) = known.get(theme)
    {
        return chain.clone();
    }
    let chain = theme_chain(theme, icon_base_dirs());
    if let Ok(mut known) = chains.lock() {
        known.insert(theme.to_string(), chain.clone());
    }
    chain
}

/// Whether the `index.theme` text `index` sets `FollowsColorScheme` in its
/// `[Icon Theme]` group, read as KIconThemes v6.33.0 reads it
/// (`src/kicontheme.cpp`, `KIconTheme::KIconTheme`: a KConfig boolean,
/// false where it is missing): false for `false`, `no`, `off` and `0` in
/// any case, true for every other value (KConfig v6.33.0
/// `src/core/kconfiggroup.cpp`, `KConfigGroup::convertToQVariant`). An empty
/// value counts as a missing one; how KConfig reads an empty value was not
/// checked.
fn follows_color_scheme_in(index: &str) -> bool {
    ini_value(index, "Icon Theme", "FollowsColorScheme").is_some_and(|value| {
        !["false", "no", "off", "0"]
            .iter()
            .any(|negative| value.eq_ignore_ascii_case(negative))
    })
}

/// Whether the icon theme `theme` follows the colour scheme: its
/// [`theme_index`] in [`icon_base_dirs`] sets `FollowsColorScheme`
/// ([`follows_color_scheme_in`]); false where it has none. Read at the
/// theme's first lookup and kept for the life of the process, as its
/// `Inherits=` chain is ([`cached_theme_chain`]).
pub(crate) fn follows_color_scheme(theme: &str) -> bool {
    type Follows = Mutex<HashMap<String, bool>>;
    static FOLLOWS: OnceLock<Follows> = OnceLock::new();
    let known = FOLLOWS.get_or_init(Follows::default);
    if let Ok(known) = known.lock()
        && let Some(follows) = known.get(theme)
    {
        return *follows;
    }
    let follows =
        theme_index(theme, icon_base_dirs()).is_some_and(|index| follows_color_scheme_in(&index));
    if let Ok(mut known) = known.lock() {
        known.insert(theme.to_string(), follows);
    }
    follows
}

/// The files of a theme directory whose change [`theme_files_in`] reports:
/// the theme's index and the cache `gtk-update-icon-cache` writes.
const THEME_FILES: [&str; 2] = ["index.theme", "icon-theme.cache"];

/// The [`THEME_FILES`] of each theme of `chain` in each of `bases`, in
/// that order, that are there now, each with its modification time (`None`
/// where the file system gives none).
fn theme_files_in(chain: &[String], bases: &[PathBuf]) -> Vec<(PathBuf, Option<SystemTime>)> {
    chain
        .iter()
        .flat_map(|theme| bases.iter().map(move |base| base.join(theme)))
        .flat_map(|dir| THEME_FILES.iter().map(move |file| dir.join(file)))
        .filter_map(|path| {
            let modified = std::fs::metadata(&path).ok()?.modified().ok();
            Some((path, modified))
        })
        .collect()
}

/// [`theme_files_in`] for the [`cached_theme_chain`] of `theme`, the
/// system's icon theme where `None`, in [`icon_base_dirs`]; empty where
/// that theme is not installed or cannot be detected.
pub(crate) fn theme_files(theme: Option<&str>) -> Vec<(PathBuf, Option<SystemTime>)> {
    let detected;
    let theme: &str = match theme {
        Some(theme) => theme,
        None => match crate::system_icon_theme() {
            Ok(name) => {
                detected = name;
                &detected
            }
            Err(_) => return Vec::new(),
        },
    };
    cached_theme_chain(theme)
        .map_or_else(Vec::new, |chain| theme_files_in(&chain, icon_base_dirs()))
}

/// Whether `path` lies inside `theme`'s own directory under one of
/// `bases`, compared by path component, so `breeze` does not take a file
/// of `breeze-dark`. The path is not canonicalized: the theme directory
/// freedesktop-icons searched is what decides, even where it links into
/// another theme. A path with a `..` component is refused, as it could
/// leave the directory it names.
fn is_in_theme_dir(path: &Path, theme: &str, bases: &[PathBuf]) -> bool {
    if path
        .components()
        .any(|component| component == Component::ParentDir)
    {
        return false;
    }
    bases.iter().any(|base| {
        let Ok(rest) = path.strip_prefix(base) else {
            return false;
        };
        let mut rest = rest.components();
        let in_theme = matches!(
            rest.next(),
            Some(Component::Normal(dir)) if dir == OsStr::new(theme)
        );
        in_theme && rest.next().is_some()
    })
}

/// The first icon `lookup` finds for a theme of `chain`, in chain order,
/// counting only a file in the directory of the theme it was looked up
/// in.
///
/// freedesktop-icons, asked for one theme, goes on to its direct parents
/// (not theirs), then to `hicolor`, loose files in the icon base dirs and
/// `/usr/share/pixmaps` (`freedesktop-icons-0.4.0/src/lib.rs:297-347`).
/// Asking it for each theme of the chain in turn and keeping only that
/// theme's own files reaches every depth of the chain in the
/// specification's order, and none of those fallbacks.
fn first_in_chain(
    chain: &[String],
    bases: &[PathBuf],
    mut lookup: impl FnMut(&str) -> Option<PathBuf>,
) -> Option<PathBuf> {
    chain
        .iter()
        .find_map(|theme| lookup(theme).filter(|path| is_in_theme_dir(path, theme, bases)))
}

/// The file name endings freedesktop-icons 0.4.0 tries for a name in a
/// theme directory: `.svg`, `.png` and `.xmp` (sic,
/// `freedesktop-icons-0.4.0/src/theme/mod.rs:107-150`). It never tries
/// `.xpm`, the extension the Icon Theme Specification names, so a name a
/// theme has only as `.xpm` cannot be found there.
const ICON_FILE_ENDINGS: [&str; 3] = [".svg", ".png", ".xmp"];

/// Every name an icon file in `theme`'s directories under `bases` could be
/// found by: the file name of each `.svg`, `.png` or `.xmp` file at any
/// depth, without that ending.
///
/// freedesktop-icons builds a theme's candidates as `<base>/<theme>/
/// <index.theme section>/<name>.<ending>`, and [`first_in_chain`] keeps a
/// candidate only inside `<base>/<theme>`, so every file it can return for
/// `theme` lies under one of the directories walked here: the set is a
/// superset of the names it can find there, and a name missing from it
/// cannot be found in `theme`. Symlinked directories are followed, as
/// freedesktop-icons' path joins follow them, each directory once by its
/// canonical path, so a link cycle ends; a directory that cannot be
/// canonicalized or read is skipped.
///
/// Two cases fall outside the superset: a directory that can be entered
/// but not listed, and a case-insensitive filesystem (where `Name.SVG`
/// answers for `name.svg`), could each hide a file the unfiltered lookup
/// would find.
fn theme_icon_stems(theme: &str, bases: &[PathBuf]) -> HashSet<String> {
    let mut stems = HashSet::new();
    let mut visited: HashSet<PathBuf> = HashSet::new();
    let mut pending: Vec<PathBuf> = bases.iter().map(|base| base.join(theme)).collect();
    while let Some(dir) = pending.pop() {
        let Ok(canonical) = std::fs::canonicalize(&dir) else {
            continue;
        };
        if !visited.insert(canonical) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let is_dir = match entry.file_type() {
                Ok(kind) if kind.is_symlink() => path.is_dir(),
                Ok(kind) => kind.is_dir(),
                Err(_) => path.is_dir(),
            };
            if is_dir {
                pending.push(path);
            } else if let Some(stem) = entry.file_name().to_str().and_then(|file| {
                ICON_FILE_ENDINGS
                    .iter()
                    .find_map(|ending| file.strip_suffix(ending))
            }) {
                stems.insert(stem.to_string());
            }
        }
    }
    stems
}

/// [`theme_icon_stems`] over [`icon_base_dirs`], kept per theme name for
/// the life of the process, as [`cached_theme_chain`] keeps the chains.
///
/// An icon added to an installed theme while the process runs is therefore
/// not found until it restarts, where freedesktop-icons alone re-checked
/// the filesystem on every lookup.
fn cached_theme_icon_stems(theme: &str) -> Arc<HashSet<String>> {
    type Stems = Mutex<HashMap<String, Arc<HashSet<String>>>>;
    static STEMS: OnceLock<Stems> = OnceLock::new();
    let known_stems = STEMS.get_or_init(Stems::default);
    if let Ok(known) = known_stems.lock()
        && let Some(stems) = known.get(theme)
    {
        return Arc::clone(stems);
    }
    let stems = Arc::new(theme_icon_stems(theme, icon_base_dirs()));
    if let Ok(mut known) = known_stems.lock() {
        known.insert(theme.to_string(), Arc::clone(&stems));
    }
    stems
}

/// The themes of `chain`, in order, that may have an icon called `name`:
/// those whose [`theme_icon_stems`] (from `stems`) contain it. A name with
/// a `/` reaches below the directory a stem is read from, so for it every
/// theme is kept.
fn themes_that_may_have(
    name: &str,
    chain: &[String],
    mut stems: impl FnMut(&str) -> Arc<HashSet<String>>,
) -> Vec<String> {
    if name.contains('/') {
        return chain.to_vec();
    }
    chain
        .iter()
        .filter(|theme| stems(theme).contains(name))
        .cloned()
        .collect()
}

/// Look `name` up at `size` in the themes of `chain` (see
/// [`theme_chain`] and [`first_in_chain`]).
///
/// freedesktop-icons is asked only for the themes whose files include
/// `name` (see [`themes_that_may_have`]): asked for a name a theme lacks,
/// it re-reads every `index.theme` and searches the theme's parents,
/// `hicolor`, the base dirs and `/usr/share/pixmaps`, testing three
/// endings per directory, a search [`first_in_chain`] then discards: a
/// missing name's load took 47-66 ms against 0.02-0.07 ms for a hit
/// (medians of 20 `FreedesktopLoader` loads in a dev build, on Breeze and
/// Adwaita).
fn lookup_in_chain(name: &str, size: u16, chain: &[String]) -> Option<PathBuf> {
    let themes = themes_that_may_have(name, chain, cached_theme_icon_stems);
    first_in_chain(&themes, icon_base_dirs(), |theme| {
        freedesktop_icons::lookup(name)
            .with_theme(theme)
            .with_size(size)
            .force_svg()
            .find()
    })
}

/// Look up an icon by freedesktop name using a two-pass strategy.
///
/// First tries the `-symbolic` suffix (single-frame static icons), then
/// falls back to the plain name. This order avoids animation sprite
/// sheets (e.g. Breeze's `animations/process-working.svg` is a 15-frame
/// vertical strip) which render incorrectly as static images.
///
/// The symbolic-first order also naturally handles Adwaita, which stores
/// most action icons only as `*-symbolic.svg`.
///
/// Each pass searches `theme` and the themes of its `Inherits=` chain, in
/// the specification's order, never `hicolor` unless `theme` is `hicolor`
/// (see [`theme_chain`]); the symbolic pass searches the whole chain
/// before the plain pass starts. `None` when `theme` is not installed.
fn find_icon(name: &str, theme: &str, size: u16) -> Option<(PathBuf, bool)> {
    find_icon_with(name, theme, size, lookup_in_chain)
}

/// [`find_icon`], with `lookup_in_chain` looking a name up in the chain.
fn find_icon_with(
    name: &str,
    theme: &str,
    size: u16,
    lookup_in_chain: impl Fn(&str, u16, &[String]) -> Option<PathBuf>,
) -> Option<(PathBuf, bool)> {
    let chain = cached_theme_chain(theme)?;
    first_of_name(name, &chain, |n, c| lookup_in_chain(n, size, c))
}

/// The two passes of [`find_icon`]: `<name>-symbolic` through the whole
/// chain, then `<name>`; with whether the icon is symbolic.
fn first_of_name(
    name: &str,
    chain: &[String],
    mut lookup: impl FnMut(&str, &[String]) -> Option<PathBuf>,
) -> Option<(PathBuf, bool)> {
    // First try: symbolic variant (e.g., "edit-copy-symbolic")
    // Symbolic icons are always single-frame, avoiding sprite sheets
    // in themes like Breeze that put animation strips under plain names.
    let symbolic = format!("{name}-symbolic");
    if let Some(path) = lookup(&symbolic, chain) {
        return Some((path, true));
    }
    // Second try: plain name (e.g., "edit-copy")
    // If the name itself already ends with "-symbolic" (caller passed it
    // explicitly via load_freedesktop_icon_by_name), mark as symbolic.
    lookup(name, chain).map(|path| (path, name.ends_with("-symbolic")))
}

/// The first icon of [`first_of_name`]'s order that loads and that `accept`
/// passes: an icon found and refused, or a file that does not load, is
/// passed over for the next one that order comes to, through the same
/// theme's chain.
fn first_accepted_of_name(
    name: &str,
    chain: &[String],
    mut lookup: impl FnMut(&str, &String) -> Option<PathBuf>,
    mut load: impl FnMut(&Path, bool) -> Option<IconData>,
    accept: &mut dyn FnMut(&IconData) -> bool,
) -> Option<IconData> {
    let mut found = None;
    first_of_name(name, chain, |name, chain| {
        chain.iter().find_map(|theme| {
            let path = lookup(name, theme)?;
            let icon = load(&path, name.ends_with("-symbolic"))?;
            accept(&icon).then(|| {
                found = Some(icon);
                path
            })
        })
    })?;
    found
}

/// The first icon of [`first_of_names`]'s order that loads and that `accept`
/// passes: an icon found and refused, or a file that does not load, is
/// passed over for the next one that order comes to, through the same
/// theme's chain.
fn first_accepted_of_names(
    names: &[&str],
    chain: &[String],
    mut lookup: impl FnMut(&str, &String) -> Option<PathBuf>,
    mut load: impl FnMut(&Path, bool) -> Option<IconData>,
    accept: &mut dyn FnMut(&IconData) -> bool,
) -> Option<IconData> {
    let mut found = None;
    first_of_names(names, chain, |name, theme| {
        let path = lookup(name, theme)?;
        let icon = load(&path, name.ends_with("-symbolic"))?;
        accept(&icon).then(|| {
            found = Some(icon);
            path
        })
    })?;
    found
}

/// [`find_icon`] for the first of several names: each theme of `theme`'s
/// chain is searched for every name, in order, before the next theme of
/// the chain, so the theme's own icon under a later name wins over a
/// parent's icon under an earlier one (Adwaita has `starred-symbolic`, its
/// parent AdwaitaLegacy the raster `emblem-favorite`). Within a theme each
/// name is tried as `<name>-symbolic`, then as itself, as [`find_icon`]
/// tries it.
///
/// GTK 3.24.41's lookup of several names searches theme by theme in the
/// same way, names in order within a theme (`gtk/gtkicontheme.c:1752-1762`,
/// `real_choose_icon`); it first searches every theme for the names that
/// end in `-symbolic` (`:1740-1750`). Here a name's symbolic form is tried
/// with the name, so a later name's symbolic icon does not displace an
/// earlier name's icon in the same theme: Breeze's `cpu` stays the `Cpu`
/// icon over its `computer-symbolic`. With one name the order differs from
/// [`find_icon`]'s only where a theme has the plain name and a parent the
/// symbolic one: [`find_icon`] takes the parent's.
fn find_any_icon(names: &[&str], theme: &str, size: u16) -> Option<(PathBuf, bool)> {
    let chain = cached_theme_chain(theme)?;
    first_of_names(names, &chain, |name, theme| {
        lookup_in_chain(name, size, std::slice::from_ref(theme))
    })
}

/// The first icon `lookup` finds in a theme of `chain` for one of `names`,
/// in [`find_any_icon`]'s order, with whether it is symbolic.
fn first_of_names(
    names: &[&str],
    chain: &[String],
    mut lookup: impl FnMut(&str, &String) -> Option<PathBuf>,
) -> Option<(PathBuf, bool)> {
    chain.iter().find_map(|theme| {
        names.iter().find_map(|&name| {
            lookup(&format!("{name}-symbolic"), theme)
                .map(|path| (path, true))
                .or_else(|| lookup(name, theme).map(|path| (path, name.ends_with("-symbolic"))))
        })
    })
}

/// [`load_freedesktop_icon_by_name`] for the first of `names` the theme
/// has, in [`find_any_icon`]'s order.
#[must_use]
pub(crate) fn load_freedesktop_icon_by_names(
    names: &[&str],
    theme: &str,
    size: u32,
    fg_color: Option<[u8; 4]>,
) -> Option<IconData> {
    let (path, is_symbolic) = find_any_icon(names, theme, lookup_size(size))?;
    load_icon_file(&path, is_symbolic, fg_color)
}

/// Load a freedesktop icon by name from the given theme.
///
/// Looks up the name in the specified theme directory (with `-symbolic`
/// suffix fallback for Adwaita-style themes), then dispatches on file
/// extension:
///
/// - `.svg` → returns [`IconData::Svg`]. For GTK-convention symbolic
///   icons (Adwaita, Yaru, elementary), hardcoded foreground placeholders
///   are replaced with `fg_color` so the SVG renders correctly on both
///   light and dark themes. Pass `None` to fall back to `currentColor`
///   (requires connector colorization).
/// - `.png` → decodes the PNG to RGBA and returns [`IconData::Rgba`]
///   (raster-only legacy themes like `AdwaitaLegacy`).
/// - Any other extension → `None`.
///
/// Returns `None` if the icon is not found in the theme or if the
/// decoded file cannot be parsed.
///
/// `size` is clamped to [`lookup_size`]'s bound before the lookup.
///
/// **Performance note:** Each call reads the icon file from disk. Callers
/// that load the same icon repeatedly should cache the returned `IconData`.
#[must_use]
pub(crate) fn load_freedesktop_icon_by_name(
    name: &str,
    theme: &str,
    size: u32,
    fg_color: Option<[u8; 4]>,
) -> Option<IconData> {
    let (path, is_symbolic) = find_icon(name, theme, lookup_size(size))?;
    load_icon_file(&path, is_symbolic, fg_color)
}

/// [`load_freedesktop_icon_by_name`] for the first icon that `accept`
/// passes (see [`first_accepted_of_name`]).
#[must_use]
pub(crate) fn load_freedesktop_icon_by_name_where(
    name: &str,
    theme: &str,
    size: u32,
    fg_color: Option<[u8; 4]>,
    accept: &mut dyn FnMut(&IconData) -> bool,
) -> Option<IconData> {
    let chain = cached_theme_chain(theme)?;
    let size = lookup_size(size);
    first_accepted_of_name(
        name,
        &chain,
        |n, t| lookup_in_chain(n, size, std::slice::from_ref(t)),
        |path, symbolic| load_icon_file(path, symbolic, fg_color),
        accept,
    )
}

/// [`load_freedesktop_icon_by_names`] for the first icon that `accept`
/// passes (see [`first_accepted_of_names`]).
#[must_use]
pub(crate) fn load_freedesktop_icon_by_names_where(
    names: &[&str],
    theme: &str,
    size: u32,
    fg_color: Option<[u8; 4]>,
    accept: &mut dyn FnMut(&IconData) -> bool,
) -> Option<IconData> {
    let chain = cached_theme_chain(theme)?;
    let size = lookup_size(size);
    first_accepted_of_names(
        names,
        &chain,
        |n, t| lookup_in_chain(n, size, std::slice::from_ref(t)),
        |path, symbolic| load_icon_file(path, symbolic, fg_color),
        accept,
    )
}

/// The size freedesktop-icons looks `size` up at: its `with_size` takes a
/// `u16` (freedesktop-icons-0.4.0 `src/lib.rs:192`) that it casts to `i16`
/// to compare with each directory's size (`src/theme/directories.rs:15`,
/// `:35`), so a size past `i16::MAX` would wrap negative and overflow its
/// distance arithmetic (`:39`); it looks up as `i16::MAX`, past the
/// largest directory.
fn lookup_size(size: u32) -> u16 {
    const LARGEST: u16 = i16::MAX.unsigned_abs();
    u16::try_from(size).map_or(LARGEST, |size| size.min(LARGEST))
}

/// Read and decode an icon file, branching on its extension.
///
/// Split out from [`load_freedesktop_icon_by_name`] so format handling
/// is testable without the freedesktop-icons lookup and is easy to
/// extend (e.g. future XPM support).
fn load_icon_file(path: &Path, is_symbolic: bool, fg_color: Option<[u8; 4]>) -> Option<IconData> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("svg") => {
            let bytes = std::fs::read(path).ok()?;
            let bytes = if is_symbolic {
                let replacement = fg_to_replacement(fg_color);
                normalize_gtk_symbolic(bytes, &replacement)
            } else {
                bytes
            };
            Some(IconData::Svg(Cow::Owned(bytes)))
        }
        Some("png") => {
            let bytes = std::fs::read(path).ok()?;
            decode_png_to_rgba(&bytes)
        }
        _ => None,
    }
}

/// Decode a PNG byte slice to an 8-bit RGBA [`IconData`].
///
/// Uses `png` crate transformations to normalise palette, grayscale, and
/// 16-bit inputs to 8-bit. Non-RGBA outputs (RGB, Grayscale, GrayscaleAlpha)
/// are expanded to RGBA in-place so downstream renderers only ever see
/// 4-byte-per-pixel data.
///
/// Returns `None` if the input is not a valid PNG, decoding fails, the
/// decoded or RGBA buffer would exceed [`MAX_ICON_DECODE_BYTES`], or the
/// output buffer shape does not match `width * height * 4`.
fn decode_png_to_rgba(bytes: &[u8]) -> Option<IconData> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(
        png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info().ok()?;
    let buf_len = reader.output_buffer_size()?;
    if buf_len > MAX_ICON_DECODE_BYTES {
        return None;
    }
    let mut buf = Vec::new();
    buf.try_reserve_exact(buf_len).ok()?;
    buf.resize(buf_len, 0);
    let info = reader.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());

    let (width, height) = (info.width, info.height);
    let pixel_count = (width as usize).checked_mul(height as usize)?;
    let rgba_len = pixel_count.checked_mul(4)?;
    if rgba_len > MAX_ICON_DECODE_BYTES {
        return None;
    }

    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => expand_to_rgba(&buf, 3, |p, out| {
            // `expand_to_rgba` passes chunks of exactly `sample_stride` bytes (3 here).
            if let [r, g, b] = p {
                out.extend_from_slice(&[*r, *g, *b, 0xff]);
            }
        })?,
        png::ColorType::GrayscaleAlpha => expand_to_rgba(&buf, 2, |p, out| {
            if let [gray, alpha] = p {
                out.extend_from_slice(&[*gray, *gray, *gray, *alpha]);
            }
        })?,
        png::ColorType::Grayscale => expand_to_rgba(&buf, 1, |p, out| {
            if let [gray] = p {
                out.extend_from_slice(&[*gray, *gray, *gray, 0xff]);
            }
        })?,
        // Indexed is converted to RGB/RGBA by EXPAND + ALPHA transformations,
        // so we should never see it here. Treat as unsupported if we do.
        png::ColorType::Indexed => return None,
    };

    IconData::rgba(width, height, rgba)
}

/// Expand a packed pixel buffer to RGBA using the caller-provided per-pixel writer.
///
/// `sample_stride` is the number of bytes per pixel in the input (1 for
/// Grayscale, 2 for GrayscaleAlpha, 3 for Rgb). Returns `None` if `buf`
/// length is not a multiple of `sample_stride`.
fn expand_to_rgba<F>(buf: &[u8], sample_stride: usize, mut write: F) -> Option<Vec<u8>>
where
    F: FnMut(&[u8], &mut Vec<u8>),
{
    if sample_stride == 0 || !buf.len().is_multiple_of(sample_stride) {
        return None;
    }
    // sample_stride > 0 verified above; checked_div cannot return None here.
    let pixel_count = buf.len().checked_div(sample_stride)?;
    let mut out = Vec::with_capacity(pixel_count.saturating_mul(4));
    for chunk in buf.chunks_exact(sample_stride) {
        write(chunk, &mut out);
    }
    Some(out)
}

/// Convert an optional foreground color to a replacement string for GTK
/// symbolic icon normalization ([`svg_hex`](crate::icons::svg_hex)).
fn fg_to_replacement(fg_color: Option<[u8; 4]>) -> String {
    match fg_color {
        Some(color) => crate::icons::svg_hex(color),
        None => "currentColor".to_string(),
    }
}

/// Parse a vertical SVG sprite sheet into individual frame SVGs.
///
/// Detection: if the viewBox height > width and is an exact multiple,
/// the SVG is treated as a sprite sheet with `height/width` frames.
/// Each frame's SVG is the original with viewBox rewritten to window
/// into the correct vertical slice.
///
/// Returns `None` if the SVG is not a sprite sheet (single-frame,
/// non-multiple dimensions, a non-finite viewBox or a width below 1, or
/// parse error), or if its frames would exceed [`MAX_ICON_DECODE_BYTES`].
fn parse_sprite_sheet(svg_bytes: &[u8]) -> Option<Vec<Vec<u8>>> {
    let svg_str = std::str::from_utf8(svg_bytes).ok()?;

    // Find viewBox attribute (handle both double and single quotes)
    let (vb_attr_start, vb_val_start, quote) = svg_str
        .find("viewBox=\"")
        .map(|i| (i, i.saturating_add(9), '"'))
        .or_else(|| {
            svg_str
                .find("viewBox='")
                .map(|i| (i, i.saturating_add(9), '\''))
        })?;

    let tail = svg_str.get(vb_val_start..)?;
    let vb_val_end = tail.find(quote)?.saturating_add(vb_val_start);
    let vb_value = svg_str.get(vb_val_start..vb_val_end)?;

    // Split on whitespace or commas
    let parts: Vec<f64> = vb_value
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect();

    let [_, _, width, height] = parts.as_slice() else {
        return None;
    };
    if !parts.iter().all(|v| v.is_finite()) {
        return None;
    }
    let (width, height) = (*width, *height);
    if width < 1.0 || height <= width {
        return None; // Degenerate, or single-frame: not a sprite sheet
    }

    let frames_exact = height / width;
    let frame_count = frames_exact.round() as usize;
    if frame_count < 2 {
        return None;
    }

    // Verify exact division (within floating-point tolerance, in frames)
    if (frames_exact - frame_count as f64).abs() > 0.01 {
        return None;
    }

    if frame_count.checked_mul(svg_bytes.len())? > MAX_ICON_DECODE_BYTES {
        return None;
    }

    // Build the full original viewBox attribute string for replacement
    let original_vb_attr = svg_str.get(vb_attr_start..vb_val_end.saturating_add(1))?; // includes closing quote

    let frames = (0..frame_count)
        .map(|i| {
            let y_offset = width * i as f64;
            let new_vb = format!("viewBox={quote}0 {y_offset} {width} {width}{quote}");
            svg_str.replacen(original_vb_attr, &new_vb, 1).into_bytes()
        })
        .collect();

    Some(frames)
}

/// Load the freedesktop loading spinner from the active icon theme.
///
/// Strategy:
/// 0. Where the theme is `breeze` or inherits from it: "process-working-symbolic"
///    at size 22 -> Transform::Spin, one turn in 2000 ms, as KDE turns it
/// 1. Try "process-working" (plain) at size 22 -- may be a sprite sheet -> Frames
/// 2. If found but single-frame (parse_sprite_sheet returns None) -> Transform::Spin
/// 3. Try "process-working-symbolic" at size 22 -- single frame -> Transform::Spin,
///    its GTK foreground placeholders turned into `currentColor` as for any
///    symbolic icon ([`normalize_gtk_symbolic`])
/// 4. Return None if neither found; no other icon set stands in
///
/// Each pass searches the theme and the themes of its `Inherits=` chain,
/// in the specification's order, never `hicolor` unless the theme is
/// `hicolor` (see [`theme_chain`]); the plain pass searches the whole
/// chain before the symbolic pass starts.
///
/// A `theme` of `None` is the system's icon theme, and where that cannot be
/// detected there is no spinner.
pub(crate) fn load_freedesktop_spinner(theme: Option<&str>) -> Option<AnimatedIcon> {
    load_freedesktop_spinner_with(theme, crate::system_icon_theme)
}

/// [`load_freedesktop_spinner`], with `detect` giving the system's icon
/// theme where `theme` is `None`.
fn load_freedesktop_spinner_with(
    theme: Option<&str>,
    detect: impl FnOnce() -> crate::Result<String>,
) -> Option<AnimatedIcon> {
    let detected;
    let theme: &str = match theme {
        Some(t) => t,
        None => {
            detected = detect().ok()?;
            &detected
        }
    };
    let chain = cached_theme_chain(theme)?;
    spinner_in_chain(&chain, lookup_in_chain)
}

/// The spinner [`load_freedesktop_spinner`] finds in the themes of
/// `chain`, with `lookup_in_chain` looking a name up in it.
fn spinner_in_chain(
    chain: &[String],
    lookup_in_chain: impl Fn(&str, u16, &[String]) -> Option<PathBuf>,
) -> Option<AnimatedIcon> {
    // Breeze, or a theme inheriting from it: its still cog, turned as KDE
    // turns it, before the sheet of the first pass.
    if chain.iter().any(|theme| theme == BREEZE)
        && let Some(path) = lookup_in_chain("process-working-symbolic", 22, chain)
    {
        return spun_symbolic(&path, BREEZE_SPIN_DURATION_MS);
    }

    // First pass: plain name (finds sprite sheets in animations/ dirs)
    if let Some(path) = lookup_in_chain("process-working", 22, chain) {
        let bytes = std::fs::read(&path).ok()?;
        let frame_dur = NonZeroU32::new(FREEDESKTOP_FRAME_DURATION_MS)?;
        let spin_dur = NonZeroU32::new(FREEDESKTOP_SPIN_DURATION_MS)?;
        if let Some(frames) = parse_sprite_sheet(&bytes) {
            let frame_icons: Vec<IconData> = frames
                .into_iter()
                .map(|b| IconData::Svg(Cow::Owned(b)))
                .collect();
            return AnimatedIcon::frames(frame_icons, frame_dur).ok();
        }
        // Not a sprite sheet -- treat as single frame with spin
        return Some(AnimatedIcon::transform(
            IconData::Svg(Cow::Owned(bytes)),
            TransformAnimation::Spin {
                duration_ms: spin_dur,
            },
        ));
    }

    // Second pass: symbolic name (always single frame)
    if let Some(path) = lookup_in_chain("process-working-symbolic", 22, chain) {
        return spun_symbolic(&path, FREEDESKTOP_SPIN_DURATION_MS);
    }

    None
}

/// The symbolic icon at `path`, its GTK foreground placeholders turned into
/// `currentColor`, spun once per `duration_ms`; `None` where it cannot be
/// read.
fn spun_symbolic(path: &Path, duration_ms: u32) -> Option<AnimatedIcon> {
    let bytes = normalize_gtk_symbolic(std::fs::read(path).ok()?, "currentColor");
    Some(AnimatedIcon::transform(
        IconData::Svg(Cow::Owned(bytes)),
        TransformAnimation::Spin {
            duration_ms: NonZeroU32::new(duration_ms)?,
        },
    ))
}

/// The GTK symbolic icon foreground placeholder colors.
///
/// GTK's icon rendering pipeline replaces these at paint time with the
/// widget's CSS `color` property (the text/foreground color). We replace
/// them with the caller-provided foreground color so the SVG is
/// self-contained and renders correctly without connector colorization.
///
/// Measured from `/usr/share/icons/Adwaita/symbolic/`:
/// - `#2e3436`: 483 fill attrs + 8 CSS style fills + 1 stroke (Tango Aluminium 6)
/// - `#2e3434`: 118 files (68 primary, 50 with fill-opacity)
/// - `#222222`: 27 occurrences (primary + dimmed)
/// - `#474747`: 50 emote/legacy icons (monochrome, never mixed with above)
///
/// Measured from Breeze's own `pan-start-symbolic` and `pan-end-symbolic`, as
/// drawn under a light and a dark theme: `#bebebe` in both.
const GTK_FG_COLORS: &[&str] = &["#2e3436", "#2e3434", "#222222", "#474747", "#bebebe"];

/// Recolor a GTK-convention symbolic SVG by replacing foreground placeholders.
///
/// GTK symbolic icons use hardcoded dark fill colors (e.g., `#2e3436`)
/// that GTK replaces at render time with the widget's CSS text color.
/// This function does the same: it replaces those placeholders with
/// `replacement`, which should be either a hex color (e.g., `#ffffff`)
/// or `currentColor` as a fallback.
///
/// Handles three placement patterns found in Adwaita:
/// - XML attributes: `fill="#2e3436"`, `stroke="#2e3436"`
/// - CSS style attributes: `style="fill:#2e3436;..."`
///
/// Only foreground placeholder colors are replaced. Semantic colors
/// (success green `#33d17a`, warning orange `#ff7800`, error red
/// `#e01b24`/`#ed333b`) are preserved.
///
/// Returns the original bytes unchanged if the SVG already uses
/// `currentColor` (Breeze-style) or is not valid UTF-8.
fn normalize_gtk_symbolic(svg_bytes: Vec<u8>, replacement: &str) -> Vec<u8> {
    let Ok(svg_str) = std::str::from_utf8(&svg_bytes) else {
        return svg_bytes;
    };

    // Already uses currentColor (Breeze convention) -- no normalization needed
    if svg_str.contains("currentColor") {
        return svg_bytes;
    }

    // Check if any GTK foreground colors are present
    if !GTK_FG_COLORS.iter().any(|c| svg_str.contains(c)) {
        return svg_bytes;
    }

    let mut result = svg_str.to_string();
    for color in GTK_FG_COLORS {
        // XML attributes: fill="..." and stroke="..."
        result = result.replace(
            &format!("fill=\"{color}\""),
            &format!("fill=\"{replacement}\""),
        );
        result = result.replace(
            &format!("stroke=\"{color}\""),
            &format!("stroke=\"{replacement}\""),
        );
        // CSS style attributes: fill:#2e3436 (8 icons use this form)
        result = result.replace(&format!("fill:{color}"), &format!("fill:{replacement}"));
        result = result.replace(&format!("stroke:{color}"), &format!("stroke:{replacement}"));
    }
    result.into_bytes()
}

#[cfg(test)]
#[cfg(feature = "system-icons")]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::{IconRole, IconSet, icon_name};

    /// `FollowsColorScheme` is a KConfig boolean of the `[Icon Theme]`
    /// group: its four negative words are false in any case, every other
    /// value true, and a missing or empty key, or one in another group,
    /// false.
    #[test]
    fn follows_color_scheme_is_a_kconfig_boolean() {
        let index = |value: &str| format!("[Icon Theme]\nName=t\nFollowsColorScheme={value}\n");
        for value in ["true", "True", "yes", "on", "1", "anything"] {
            assert!(follows_color_scheme_in(&index(value)), "{value}");
        }
        for value in ["false", "FALSE", "No", "off", "0", ""] {
            assert!(!follows_color_scheme_in(&index(value)), "{value}");
        }
        assert!(!follows_color_scheme_in("[Icon Theme]\nName=t\n"));
        assert!(!follows_color_scheme_in(
            "[Icon Theme]\nName=t\n\n[scalable]\nFollowsColorScheme=true\n"
        ));
    }

    #[test]
    fn lookup_size_clamps_to_i16() {
        const LARGEST: u16 = i16::MAX as u16;
        assert_eq!(lookup_size(24), 24);
        assert_eq!(lookup_size(u32::from(LARGEST)), LARGEST);
        assert_eq!(lookup_size(32_768), LARGEST);
        assert_eq!(lookup_size(u32::from(u16::MAX)), LARGEST);
        assert_eq!(lookup_size(u32::MAX), LARGEST);
    }

    /// A size past `i16::MAX` misses every Breeze directory, so
    /// freedesktop-icons measures its distance to each: in a debug build
    /// that subtraction overflowed `i16` and panicked. Breeze is looked for
    /// where the lookup searches, [`icon_base_dirs`].
    #[test]
    fn a_size_past_i16_loads_without_overflow() {
        if !has_theme_index("breeze", icon_base_dirs()) {
            eprintln!("skipped: the breeze theme is not installed");
            return;
        }
        for size in [32_768, 32_784, u32::from(u16::MAX)] {
            let _ = load_freedesktop_icon_by_name("edit-copy", "breeze", size, None);
        }
    }

    /// `dialog-error.svg` and `edit-copy.svg` of the icon theme `fixture`.
    const FIXTURE_DIALOG_ERROR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><circle fill="#da4453" cx="8" cy="8" r="7"/></svg>"##;
    const FIXTURE_EDIT_COPY: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#232629" d="M2 2h9v9H2zM5 5h9v9H5z"/></svg>"##;

    /// Writes the icon theme `fixture`, which holds `dialog-error.svg` and
    /// `edit-copy.svg`, into `icons`.
    fn write_fixture_theme(icons: &Path) -> std::io::Result<()> {
        native_theme_test_fixtures::write_scalable_theme(
            icons,
            "fixture",
            &[
                ("dialog-error", FIXTURE_DIALOG_ERROR),
                ("edit-copy", FIXTURE_EDIT_COPY),
            ],
        )
    }

    /// Runs the test `test_path` again in a child process whose system icon
    /// theme is `fixture` ([`write_fixture_theme`],
    /// [`native_theme_test_fixtures`]).
    fn in_fixture_theme(test_path: &str) -> std::io::Result<()> {
        let child = native_theme_test_fixtures::Child::kde("fixture");
        native_theme_test_fixtures::run(test_path, child, write_fixture_theme)
    }

    #[test]
    fn load_icon_returns_some_for_dialog_error() -> std::io::Result<()> {
        if !native_theme_test_fixtures::in_child() {
            return in_fixture_theme("freedesktop::tests::load_icon_returns_some_for_dialog_error");
        }
        let theme = crate::system_icon_theme().expect("the fixture names the icon theme");
        assert_eq!(theme, "fixture");
        let name = icon_name(IconRole::DialogError, IconSet::Freedesktop).unwrap();
        let result = load_freedesktop_icon_by_name(name, &theme, 24, None);
        assert_eq!(
            result,
            Some(IconData::Svg(Cow::Borrowed(
                FIXTURE_DIALOG_ERROR.as_bytes()
            ))),
            "DialogError should resolve to the theme's SVG"
        );
        Ok(())
    }

    /// Notification is looked up as `notification-active` (KDE's name): a
    /// theme holding it gives its SVG, and `fixture`, which lacks it, gives
    /// `None`, not Material's icon. Both themes are fixtures in a child
    /// process ([`native_theme_test_fixtures`]).
    #[test]
    fn load_icon_notification_attempts_native_lookup() -> std::io::Result<()> {
        const NAME: &str = "freedesktop::tests::load_icon_notification_attempts_native_lookup";
        const NOTIFICATION: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#232629" d="M3 3h10v10H3z"/></svg>"##;
        if native_theme_test_fixtures::in_child() {
            let name = icon_name(IconRole::Notification, IconSet::Freedesktop).unwrap();
            assert_eq!(name, "notification-active");
            assert_eq!(
                load_freedesktop_icon_by_name(name, "notifying", 24, None),
                Some(IconData::Svg(Cow::Borrowed(NOTIFICATION.as_bytes())))
            );
            assert_eq!(
                load_freedesktop_icon_by_name(name, "fixture", 24, None),
                None,
                "a theme without notification-active"
            );
            return Ok(());
        }
        let child = native_theme_test_fixtures::Child::kde("fixture");
        native_theme_test_fixtures::run(NAME, child, |icons| {
            write_fixture_theme(icons)?;
            native_theme_test_fixtures::write_scalable_theme(
                icons,
                "notifying",
                &[("notification-active", NOTIFICATION)],
            )
        })
    }

    #[test]
    fn load_icon_returns_svg_variant() -> std::io::Result<()> {
        if !native_theme_test_fixtures::in_child() {
            return in_fixture_theme("freedesktop::tests::load_icon_returns_svg_variant");
        }
        let theme = crate::system_icon_theme().expect("the fixture names the icon theme");
        let name = icon_name(IconRole::ActionCopy, IconSet::Freedesktop).unwrap();
        let result = load_freedesktop_icon_by_name(name, &theme, 24, None);
        assert!(result.is_some(), "ActionCopy should resolve to an icon");
        assert!(
            matches!(result.unwrap(), IconData::Svg(_)),
            "Expected Svg variant"
        );
        Ok(())
    }

    /// With no theme given and no icon theme detected, there is no spinner:
    /// no theme stands in for the one that could not be detected.
    #[test]
    fn spinner_without_a_detected_theme_is_none() {
        let spinner = load_freedesktop_spinner_with(None, || {
            Err(crate::Error::PlatformUnsupported {
                platform: "the test's failing detection",
            })
        });
        assert!(
            spinner.is_none(),
            "a spinner loaded though no icon theme was detected"
        );
    }

    #[test]
    fn find_icon_nonexistent_returns_none() {
        let result = find_icon("totally-nonexistent-icon-xyz", "hicolor", 24);
        assert!(result.is_none(), "Nonexistent icon should return None");
    }

    #[test]
    fn load_icon_by_name_finds_edit_copy() -> std::io::Result<()> {
        if !native_theme_test_fixtures::in_child() {
            return in_fixture_theme("freedesktop::tests::load_icon_by_name_finds_edit_copy");
        }
        let theme = crate::system_icon_theme().expect("the fixture names the icon theme");
        let result = load_freedesktop_icon_by_name("edit-copy", &theme, 24, None);
        assert_eq!(
            result,
            Some(IconData::Svg(Cow::Borrowed(FIXTURE_EDIT_COPY.as_bytes()))),
            "edit-copy should be found in system theme"
        );
        Ok(())
    }

    // === Theme directory filter (fixture base dirs) ===

    /// A throwaway tree of icon base dirs, removed on drop:
    ///
    /// - `share/icons/`: `child` (`Inherits=parent,hicolor`), `parent`
    ///   (`Inherits=grand`), `grand`, `hicolor`, `breeze`, `breeze-dark`,
    ///   `cycle-a` and `cycle-b` (each inheriting the other), `fork`
    ///   (`Inherits=left,right`), `left` (`Inherits=deep`), `right`,
    ///   `deep`, and a loose `loose.svg`;
    /// - `home/.icons/`: `child/` again, without an `index.theme`;
    /// - `share/pixmaps/`: `pixmap.svg`, outside every base dir.
    struct Fixture {
        root: PathBuf,
        bases: Vec<PathBuf>,
    }

    impl Fixture {
        fn new(tag: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "native-theme-icon-dirs-{}-{tag}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&root);
            let icons = root.join("share/icons");
            let home_icons = root.join("home/.icons");
            let theme = |base: &Path, name: &str, inherits: Option<&str>| {
                let dir = base.join(name);
                std::fs::create_dir_all(dir.join("actions")).unwrap();
                let inherits = inherits.map_or(String::new(), |i| format!("Inherits={i}\n"));
                std::fs::write(
                    dir.join("index.theme"),
                    format!("[Icon Theme]\nName={name}\n{inherits}Directories=actions\n"),
                )
                .unwrap();
            };
            theme(&icons, "child", Some("parent,hicolor"));
            theme(&icons, "parent", Some("grand"));
            theme(&icons, "grand", None);
            theme(&icons, "fork", Some("left,right"));
            theme(&icons, "left", Some("deep"));
            theme(&icons, "right", None);
            theme(&icons, "deep", None);
            theme(&icons, "hicolor", None);
            theme(&icons, "breeze", None);
            theme(&icons, "breeze-dark", None);
            theme(&icons, "cycle-a", Some("cycle-b"));
            theme(&icons, "cycle-b", Some("cycle-a"));
            std::fs::create_dir_all(home_icons.join("child/actions")).unwrap();
            std::fs::write(icons.join("loose.svg"), "<svg/>").unwrap();
            std::fs::create_dir_all(root.join("share/pixmaps")).unwrap();
            std::fs::write(root.join("share/pixmaps/pixmap.svg"), "<svg/>").unwrap();
            Self {
                bases: vec![icons, home_icons],
                root,
            }
        }

        fn icons(&self, rest: &str) -> PathBuf {
            self.root.join("share/icons").join(rest)
        }

        /// Whether `path` lies in the own directory of a theme of
        /// `theme`'s chain.
        fn accepts(&self, theme: &str, path: &Path) -> bool {
            theme_chain(theme, &self.bases).is_some_and(|names| {
                names
                    .iter()
                    .any(|name| is_in_theme_dir(path, name, &self.bases))
            })
        }

        /// Put `<name>.svg` in `theme`'s `actions` directory.
        fn add_icon(&self, theme: &str, name: &str) -> PathBuf {
            let path = self.icons(&format!("{theme}/actions/{name}.svg"));
            std::fs::write(&path, "<svg/>").unwrap();
            path
        }

        /// What freedesktop-icons 0.4.0 returns for `name` asked of
        /// `theme`: the file in `theme`, else in a theme it names in
        /// `Inherits=` (not their parents), else in `hicolor`.
        fn freedesktop_icons_lookup(&self, name: &str, theme: &str) -> Option<PathBuf> {
            let mut searched = vec![theme.to_string()];
            searched.extend(declared_parents(theme, &self.bases));
            searched.push("hicolor".to_string());
            searched
                .iter()
                .flat_map(|t| {
                    self.bases
                        .iter()
                        .map(move |base| base.join(t).join("actions").join(format!("{name}.svg")))
                })
                .find(|path| path.exists())
        }

        /// [`first_in_chain`] for `name` over `theme`'s chain, with
        /// [`Self::freedesktop_icons_lookup`] as the lookup.
        fn find(&self, name: &str, theme: &str) -> Option<PathBuf> {
            let chain = theme_chain(theme, &self.bases)?;
            first_in_chain(&chain, &self.bases, |t| {
                self.freedesktop_icons_lookup(name, t)
            })
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn theme_dirs_accept_the_theme_itself() {
        let fx = Fixture::new("own");
        assert!(fx.accepts("child", &fx.icons("child/actions/edit-copy.svg")));
        assert!(fx.accepts(
            "child",
            &fx.root.join("home/.icons/child/actions/edit-copy.svg")
        ));
    }

    #[test]
    fn theme_dirs_accept_a_declared_parent() {
        let fx = Fixture::new("parent");
        assert!(fx.accepts("child", &fx.icons("parent/actions/edit-copy.svg")));
    }

    #[test]
    fn theme_dirs_reject_hicolor_even_when_declared() {
        let fx = Fixture::new("hicolor");
        assert!(!fx.accepts("child", &fx.icons("hicolor/actions/edit-copy.svg")));
        assert!(!fx.accepts("parent", &fx.icons("hicolor/actions/edit-copy.svg")));
    }

    #[test]
    fn theme_dirs_accept_hicolor_when_it_is_the_theme() {
        let fx = Fixture::new("hicolor-chosen");
        assert!(fx.accepts("hicolor", &fx.icons("hicolor/actions/edit-copy.svg")));
    }

    #[test]
    fn theme_dirs_reject_loose_and_pixmaps_files() {
        let fx = Fixture::new("loose");
        assert!(!fx.accepts("child", &fx.icons("loose.svg")));
        assert!(!fx.accepts("child", &fx.root.join("home/.icons/loose.svg")));
        assert!(!fx.accepts("child", &fx.root.join("share/pixmaps/pixmap.svg")));
        assert!(!fx.accepts(
            "child",
            &fx.root.join("share/pixmaps/child/actions/edit-copy.svg")
        ));
    }

    #[test]
    fn theme_dirs_match_whole_components() {
        let fx = Fixture::new("components");
        assert!(!fx.accepts("breeze", &fx.icons("breeze-dark/actions/edit-copy.svg")));
        assert!(!fx.accepts("breeze-dark", &fx.icons("breeze/actions/edit-copy.svg")));
        assert!(fx.accepts("breeze", &fx.icons("breeze/actions/edit-copy.svg")));
    }

    #[test]
    fn theme_dirs_reject_a_path_climbing_out_of_the_theme() {
        let fx = Fixture::new("climb");
        assert!(!fx.accepts("child", &fx.icons("child/../hicolor/actions/edit-copy.svg")));
    }

    #[test]
    fn theme_chain_is_depth_first_in_declared_order() {
        let fx = Fixture::new("order");
        assert_eq!(
            theme_chain("child", &fx.bases).unwrap(),
            ["child", "parent", "grand"]
        );
        assert_eq!(
            theme_chain("fork", &fx.bases).unwrap(),
            ["fork", "left", "deep", "right"]
        );
    }

    #[test]
    fn chain_lookup_reaches_a_grandparent() {
        let fx = Fixture::new("grand");
        let grand = fx.add_icon("grand", "grand-only");
        fx.add_icon("hicolor", "grand-only");
        assert_eq!(fx.find("grand-only", "child"), Some(grand));
    }

    #[test]
    fn chain_lookup_takes_a_theme_s_own_file_only() {
        let fx = Fixture::new("own-file");
        fx.add_icon("parent", "parent-only");
        fx.add_icon("hicolor", "hicolor-only");
        let child_only = ["child".to_string()];
        let lookup = |t: &str| fx.freedesktop_icons_lookup("parent-only", t);
        assert_eq!(first_in_chain(&child_only, &fx.bases, lookup), None);
        let lookup = |t: &str| fx.freedesktop_icons_lookup("hicolor-only", t);
        assert_eq!(first_in_chain(&child_only, &fx.bases, lookup), None);
        assert_eq!(fx.find("hicolor-only", "child"), None);
    }

    #[test]
    fn chain_lookup_takes_the_nearer_theme() {
        let fx = Fixture::new("nearer");
        let parent = fx.add_icon("parent", "both");
        fx.add_icon("grand", "both");
        assert_eq!(fx.find("both", "child"), Some(parent));
        let deep = fx.add_icon("deep", "split");
        fx.add_icon("right", "split");
        assert_eq!(fx.find("split", "fork"), Some(deep));
    }

    /// `name` looked up over `theme`'s chain as [`lookup_in_chain`] does,
    /// with the fixture's stem index and [`Fixture::freedesktop_icons_lookup`]
    /// as the library; the themes the library was asked for go to `asked`.
    fn find_indexed(
        fx: &Fixture,
        name: &str,
        theme: &str,
        asked: &mut Vec<String>,
    ) -> Option<PathBuf> {
        let chain = theme_chain(theme, &fx.bases)?;
        let candidates =
            themes_that_may_have(name, &chain, |t| Arc::new(theme_icon_stems(t, &fx.bases)));
        first_in_chain(&candidates, &fx.bases, |t| {
            asked.push(t.to_string());
            fx.freedesktop_icons_lookup(name, t)
        })
    }

    #[test]
    fn chain_lookup_never_asks_a_theme_without_the_name() {
        let fx = Fixture::new("indexed-miss");
        let mut asked = Vec::new();
        assert_eq!(find_indexed(&fx, "nowhere", "child", &mut asked), None);
        assert!(asked.is_empty(), "asked {asked:?}");
        fx.add_icon("hicolor", "hicolor-only");
        assert_eq!(find_indexed(&fx, "hicolor-only", "child", &mut asked), None);
        assert!(asked.is_empty(), "asked {asked:?}");
    }

    #[test]
    fn chain_lookup_asks_only_the_themes_with_the_name() {
        let fx = Fixture::new("indexed-hit");
        let grand = fx.add_icon("grand", "grand-only");
        let mut asked = Vec::new();
        assert_eq!(
            find_indexed(&fx, "grand-only", "child", &mut asked),
            Some(grand)
        );
        assert_eq!(asked, ["grand"]);
        let parent = fx.add_icon("parent", "both");
        fx.add_icon("grand", "both");
        let mut asked = Vec::new();
        let found = find_indexed(&fx, "both", "child", &mut asked);
        assert_eq!(found, Some(parent));
        assert_eq!(found, fx.find("both", "child"));
        assert_eq!(asked, ["parent"]);
    }

    #[test]
    fn chain_lookup_asks_every_theme_for_a_name_with_a_separator() {
        let fx = Fixture::new("indexed-separator");
        let mut asked = Vec::new();
        assert_eq!(find_indexed(&fx, "actions/x", "child", &mut asked), None);
        assert_eq!(asked, ["child", "parent", "grand"]);
    }

    #[cfg(unix)]
    #[test]
    fn theme_icon_stems_walk_nested_and_linked_dirs() {
        use std::os::unix::fs::symlink;
        let fx = Fixture::new("stems");
        let child = fx.icons("child");
        fx.add_icon("child", "flat");
        std::fs::create_dir_all(child.join("16x16/apps/deeper")).unwrap();
        std::fs::write(child.join("16x16/apps/deeper/nested.png"), "").unwrap();
        std::fs::write(child.join("actions/pixmap.xpm"), "").unwrap();
        std::fs::write(child.join("actions/upstream.xmp"), "").unwrap();
        std::fs::write(child.join("actions/notes.txt"), "").unwrap();
        std::fs::write(child.join("actions/backup.svg.bak"), "").unwrap();
        std::fs::write(child.join("icon-theme.cache"), "").unwrap();
        let elsewhere = fx.root.join("elsewhere");
        std::fs::create_dir_all(elsewhere.join("linked")).unwrap();
        std::fs::write(elsewhere.join("linked/via-dir.svg"), "").unwrap();
        std::fs::write(elsewhere.join("target.svg"), "").unwrap();
        symlink(elsewhere.join("linked"), child.join("linked")).unwrap();
        symlink(
            elsewhere.join("target.svg"),
            child.join("actions/via-file.svg"),
        )
        .unwrap();
        symlink(&child, child.join("actions/loop")).unwrap();
        symlink("..", child.join("16x16/up")).unwrap();
        symlink(child.join("missing"), child.join("dangling")).unwrap();
        std::fs::write(fx.root.join("home/.icons/child/actions/home.svg"), "").unwrap();
        let mut stems: Vec<String> = theme_icon_stems("child", &fx.bases).into_iter().collect();
        stems.sort();
        assert_eq!(
            stems,
            ["flat", "home", "nested", "upstream", "via-dir", "via-file"]
        );
        assert!(theme_icon_stems("no-such-theme", &fx.bases).is_empty());
    }

    /// A theme installed both for the user (in `~/.local/share/icons`, as
    /// "Get New Icons" installs it) and system-wide is read from the system's
    /// copy, the first `index.theme` in the order the icon lookup searches
    /// (freedesktop-icons 0.4.0: the data dirs first), the copy its icons
    /// come from: its `Inherits=` alone decides the chain.
    #[test]
    fn the_lookup_s_copy_of_a_theme_decides_its_chain() {
        let root = std::env::temp_dir().join(format!(
            "native-theme-icon-user-copy-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("home");
        let system = root.join("usr/share");
        let theme = |base: &Path, name: &str, inherits: &str| {
            std::fs::create_dir_all(base.join(name)).unwrap();
            std::fs::write(
                base.join(name).join("index.theme"),
                format!("[Icon Theme]\nName={name}\nInherits={inherits}\nDirectories=actions\n"),
            )
            .unwrap();
        };
        theme(&home.join(".local/share/icons"), "copied", "user-parent");
        theme(&system.join("icons"), "copied", "system-parent");
        theme(&system.join("icons"), "user-parent", "");
        theme(&system.join("icons"), "system-parent", "");
        let bases = crate::icons::icon_base_dirs_in(Some(&home), None, Some(system.as_os_str()));
        let chain = theme_chain("copied", &bases);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(
            chain.as_deref(),
            Some(&["copied".to_owned(), "system-parent".to_owned()][..])
        );
    }

    #[test]
    fn theme_chain_terminates_on_a_cycle() {
        let fx = Fixture::new("cycle");
        let mut names = theme_chain("cycle-a", &fx.bases).unwrap();
        names.sort();
        assert_eq!(names, ["cycle-a", "cycle-b"]);
    }

    #[test]
    fn theme_chain_of_a_missing_theme_is_none() {
        let fx = Fixture::new("missing");
        assert_eq!(theme_chain("no-such-theme", &fx.bases), None);
        assert_eq!(theme_chain("../share/icons/child", &fx.bases), None);
    }

    /// A loose file in an icon base directory (`/usr/share/icons/cachyos.svg`
    /// on CachyOS) belongs to no theme, so a theme lookup must not return it.
    /// The file and breeze are looked for where the lookup searches,
    /// [`icon_base_dirs`].
    #[test]
    fn find_icon_rejects_a_loose_base_dir_file() {
        let bases = icon_base_dirs();
        let loose = bases.iter().any(|base| base.join("cachyos.svg").is_file());
        if !loose || !has_theme_index("breeze", bases) {
            eprintln!("skipped: needs cachyos.svg in an icon base directory and the breeze theme");
            return;
        }
        assert_eq!(find_icon("cachyos", "breeze", 24), None);
    }

    /// An icon breeze lacks is not taken from `hicolor`. hicolor's
    /// `scalable/apps` and breeze are looked for where the lookup searches,
    /// [`icon_base_dirs`], and a found path is refused in hicolor's
    /// directory under any of them.
    #[test]
    fn find_icon_never_returns_hicolor_for_another_theme() {
        let bases = icon_base_dirs();
        let entries = bases
            .iter()
            .find_map(|base| std::fs::read_dir(base.join("hicolor/scalable/apps")).ok());
        let (Some(entries), true) = (entries, has_theme_index("breeze", bases)) else {
            eprintln!("skipped: needs hicolor's scalable/apps and the breeze theme");
            return;
        };
        let names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let path = e.path();
                (path.extension()? == "svg").then_some(())?;
                Some(path.file_stem()?.to_str()?.to_string())
            })
            .take(20)
            .collect();
        for name in &names {
            if let Some((path, _)) = find_icon(name, "breeze", 24) {
                assert!(
                    !is_in_theme_dir(&path, "hicolor", bases),
                    "{name} for breeze came from hicolor: {}",
                    path.display()
                );
            }
        }
    }

    /// A lookup over `files`, the (theme, name) pairs a fake chain has, that
    /// answers with the path `theme/name`.
    fn fake_lookup<'a>(
        files: &'a [(&'a str, &'a str)],
    ) -> impl FnMut(&str, &String) -> Option<PathBuf> + 'a {
        move |name, theme| {
            files
                .iter()
                .any(|&(t, n)| t == theme && n == name)
                .then(|| PathBuf::from(theme).join(name))
        }
    }

    /// The theme's own icon under a later name wins over its parent's under
    /// an earlier name: Adwaita's shape, whose parent AdwaitaLegacy has
    /// Breeze's `emblem-favorite` as a raster.
    #[test]
    fn first_of_names_searches_a_theme_for_every_name_before_its_parent() {
        let chain = ["Adwaita".to_string(), "AdwaitaLegacy".to_string()];
        let files = [
            ("AdwaitaLegacy", "emblem-favorite"),
            ("Adwaita", "starred-symbolic"),
        ];
        assert_eq!(
            first_of_names(&["emblem-favorite", "starred"], &chain, fake_lookup(&files)),
            Some((PathBuf::from("Adwaita/starred-symbolic"), true))
        );
        assert_eq!(
            first_of_names(&["emblem-favorite", "no-such"], &chain, fake_lookup(&files)),
            Some((PathBuf::from("AdwaitaLegacy/emblem-favorite"), false))
        );
        assert_eq!(first_of_names(&[], &chain, fake_lookup(&files)), None);
    }

    /// Within a theme the names keep their order, each tried as its
    /// symbolic form and then as itself: a later name's symbolic icon does
    /// not displace an earlier name's plain one (Breeze has both `cpu` and
    /// `computer-symbolic`), and a name's own symbolic form wins over it.
    #[test]
    fn first_of_names_keeps_the_names_order_within_a_theme() {
        let chain = ["breeze".to_string()];
        let files = [
            ("breeze", "cpu"),
            ("breeze", "computer-symbolic"),
            ("breeze", "edit-copy"),
            ("breeze", "edit-copy-symbolic"),
        ];
        assert_eq!(
            first_of_names(&["cpu", "computer"], &chain, fake_lookup(&files)),
            Some((PathBuf::from("breeze/cpu"), false))
        );
        assert_eq!(
            first_of_names(&["edit-copy"], &chain, fake_lookup(&files)),
            Some((PathBuf::from("breeze/edit-copy-symbolic"), true))
        );
        assert_eq!(
            first_of_names(&["computer-symbolic"], &chain, fake_lookup(&files)),
            Some((PathBuf::from("breeze/computer-symbolic"), true))
        );
    }

    /// A lookup over `files` for a whole chain: the first theme of the chain,
    /// in order, that has the name, answered as [`fake_lookup`] answers.
    fn fake_chain_lookup<'a>(
        files: &'a [(&'a str, &'a str)],
    ) -> impl FnMut(&str, &[String]) -> Option<PathBuf> + 'a {
        move |name, chain| {
            chain
                .iter()
                .find(|theme| files.iter().any(|&(t, n)| t == *theme && n == name))
                .map(|theme| PathBuf::from(theme).join(name))
        }
    }

    /// The icon a fake load gives for `path`: an SVG of the path's text.
    fn fake_icon(path: &str) -> IconData {
        IconData::Svg(Cow::Owned(path.as_bytes().to_vec()))
    }

    /// A fake load: the path's text as an SVG.
    fn fake_load(path: &Path, _symbolic: bool) -> Option<IconData> {
        Some(fake_icon(&path.to_string_lossy()))
    }

    /// Refused icons are passed over in [`first_of_names`]'s order: the
    /// theme's own later name before its parent's earlier one, and a file
    /// that does not load counts as refused.
    #[test]
    fn first_accepted_of_names_goes_on_in_its_order() {
        let chain = ["Adwaita".to_string(), "AdwaitaLegacy".to_string()];
        let files = [
            ("Adwaita", "a"),
            ("Adwaita", "b-symbolic"),
            ("AdwaitaLegacy", "a-symbolic"),
        ];
        let names = ["a", "b"];
        let first = |accept: &mut dyn FnMut(&IconData) -> bool| {
            first_accepted_of_names(&names, &chain, fake_lookup(&files), fake_load, accept)
        };
        assert_eq!(first(&mut |_| true), Some(fake_icon("Adwaita/a")));
        assert_eq!(
            first_of_names(&names, &chain, fake_lookup(&files)),
            Some((PathBuf::from("Adwaita/a"), false))
        );
        assert_eq!(
            first(&mut |icon| *icon != fake_icon("Adwaita/a")),
            Some(fake_icon("Adwaita/b-symbolic"))
        );
        assert_eq!(
            first(&mut |icon| {
                *icon != fake_icon("Adwaita/a") && *icon != fake_icon("Adwaita/b-symbolic")
            }),
            Some(fake_icon("AdwaitaLegacy/a-symbolic"))
        );
        assert_eq!(first(&mut |_| false), None);
        let fails_on_a = |path: &Path, symbolic: bool| {
            (path != Path::new("Adwaita/a"))
                .then(|| fake_load(path, symbolic))
                .flatten()
        };
        assert_eq!(
            first_accepted_of_names(&names, &chain, fake_lookup(&files), fails_on_a, &mut |_| {
                true
            }),
            Some(fake_icon("Adwaita/b-symbolic"))
        );
    }

    /// Refused icons are passed over in [`first_of_name`]'s order: the
    /// symbolic form through the whole chain, then the plain name through
    /// it.
    #[test]
    fn first_accepted_of_name_goes_on_in_its_order() {
        let chain = ["child".to_string(), "parent".to_string()];
        let files = [("parent", "x-symbolic"), ("child", "x"), ("parent", "x")];
        let first = |accept: &mut dyn FnMut(&IconData) -> bool| {
            first_accepted_of_name("x", &chain, fake_lookup(&files), fake_load, accept)
        };
        assert_eq!(first(&mut |_| true), Some(fake_icon("parent/x-symbolic")));
        assert_eq!(
            first_of_name("x", &chain, fake_chain_lookup(&files)),
            Some((PathBuf::from("parent/x-symbolic"), true))
        );
        assert_eq!(
            first(&mut |icon| *icon != fake_icon("parent/x-symbolic")),
            Some(fake_icon("child/x"))
        );
        assert_eq!(
            first(&mut |icon| {
                *icon != fake_icon("parent/x-symbolic") && *icon != fake_icon("child/x")
            }),
            Some(fake_icon("parent/x"))
        );
        assert_eq!(first(&mut |_| false), None);
    }

    /// On the installed Adwaita, `Heart`'s names in the gpui connector's
    /// order, Breeze's `emblem-favorite` first, load Adwaita's own
    /// `starred-symbolic`, not AdwaitaLegacy's `emblem-favorite` raster.
    /// Skipped where the two themes are not installed; the hermetic test of
    /// the order is the gpui connector's fixture test
    /// (`the_theme_s_own_name_wins_in_each_convention_s_theme`).
    #[test]
    fn find_any_icon_takes_adwaita_s_own_icon_over_adwaita_legacy_s() {
        let bases = icon_base_dirs();
        if !has_theme_index("Adwaita", bases)
            || !theme_icon_stems("AdwaitaLegacy", bases).contains("emblem-favorite")
            || !theme_icon_stems("Adwaita", bases).contains("starred-symbolic")
        {
            eprintln!(
                "skipped: needs Adwaita's starred-symbolic and AdwaitaLegacy's emblem-favorite"
            );
            return;
        }
        let (path, symbolic) = find_any_icon(&["emblem-favorite", "starred"], "Adwaita", 24)
            .expect("Adwaita has starred-symbolic");
        assert!(
            symbolic && is_in_theme_dir(&path, "Adwaita", bases),
            "loaded {}",
            path.display()
        );
        assert!(
            find_icon("emblem-favorite", "Adwaita", 24).is_some_and(|(path, _)| is_in_theme_dir(
                &path,
                "AdwaitaLegacy",
                bases
            )),
            "the name-by-name lookup this replaces takes AdwaitaLegacy's raster"
        );
    }

    /// Adwaita inherits AdwaitaLegacy: an icon only AdwaitaLegacy has is
    /// found for Adwaita. `default` inherits Adwaita but lists no
    /// `Directories`, so it is no icon theme, and nothing is found for it.
    /// The themes are looked for where the lookup searches,
    /// [`icon_base_dirs`], so the test runs exactly where the lookup can
    /// find them.
    #[test]
    fn find_icon_reaches_a_parent_theme_and_not_through_default() {
        let bases = icon_base_dirs();
        let inherits_adwaita = theme_index("default", bases)
            .is_some_and(|index| inherits(&index).contains(&"Adwaita"));
        if !inherits_adwaita || !has_theme_index("AdwaitaLegacy", bases) {
            eprintln!("skipped: needs `default` inheriting Adwaita, and AdwaitaLegacy");
            return;
        }
        fn stems(dir: &Path, out: &mut std::collections::BTreeSet<String>) {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stems(&path, out);
                } else if let (Some(stem), Some("png" | "svg")) = (
                    path.file_stem().and_then(|s| s.to_str()),
                    path.extension().and_then(|e| e.to_str()),
                ) {
                    out.insert(stem.to_string());
                }
            }
        }
        let mut legacy_names = std::collections::BTreeSet::new();
        let mut adwaita_names = std::collections::BTreeSet::new();
        for base in bases {
            stems(&base.join("AdwaitaLegacy"), &mut legacy_names);
            stems(&base.join("Adwaita"), &mut adwaita_names);
            stems(&base.join("default"), &mut adwaita_names);
        }
        let legacy_only: Vec<&String> = legacy_names
            .iter()
            .filter(|name| {
                !name.ends_with("-symbolic")
                    && !adwaita_names.contains(name.as_str())
                    && !adwaita_names.contains(&format!("{name}-symbolic"))
            })
            .take(20)
            .collect();
        assert!(!legacy_only.is_empty(), "no AdwaitaLegacy-only icon found");
        for name in legacy_only {
            let found = find_icon(name, "Adwaita", 24);
            assert!(
                found.as_ref().is_some_and(|(path, _)| is_in_theme_dir(
                    path,
                    "AdwaitaLegacy",
                    bases
                )),
                "{name} for Adwaita: {found:?}"
            );
            assert_eq!(find_icon(name, "default", 24), None, "{name} for default");
        }
    }

    /// The fix must not lose an icon the theme has. Breeze is looked for
    /// where the lookup searches, [`icon_base_dirs`].
    #[test]
    fn find_icon_still_finds_breeze_edit_copy() {
        let bases = icon_base_dirs();
        if !has_theme_index("breeze", bases) {
            eprintln!("skipped: the breeze theme is not installed");
            return;
        }
        let (path, _) = find_icon("edit-copy", "breeze", 24).expect("breeze has edit-copy");
        assert!(
            is_in_theme_dir(&path, "breeze", bases),
            "{}",
            path.display()
        );
    }

    /// [`lookup_in_chain`] before the stem index: freedesktop-icons asked
    /// for every theme of the chain.
    fn lookup_in_chain_unfiltered(name: &str, size: u16, chain: &[String]) -> Option<PathBuf> {
        first_in_chain(chain, icon_base_dirs(), |theme| {
            freedesktop_icons::lookup(name)
                .with_theme(theme)
                .with_size(size)
                .force_svg()
                .find()
        })
    }

    /// Over the installed Breeze and Adwaita themes, the indexed lookup
    /// returns exactly what asking freedesktop-icons for every theme of the
    /// chain returns: for every name an `IconRole` maps to, the spinner's
    /// names, a spread of the theme's own names, names no theme has, and
    /// each of those with `-symbolic`.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "slow (~30-50 s): compares the indexed lookup with freedesktop-icons' unfiltered one on the installed icon themes; run with --ignored"]
    fn indexed_lookup_matches_the_unfiltered_lookup_on_installed_themes() {
        const SIZES: [u16; 4] = [16, 22, 24, 32];
        let mut checked = 0;
        for theme in ["breeze", "breeze-dark", "Adwaita"] {
            if !has_theme_index(theme, icon_base_dirs()) {
                eprintln!("skipped {theme}: not installed");
                continue;
            }
            let mut names: std::collections::BTreeSet<String> = IconRole::ALL
                .iter()
                .filter_map(|role| icon_name(*role, IconSet::Freedesktop))
                .chain(
                    IconRole::ALL
                        .iter()
                        .filter_map(|role| crate::icons::types::freedesktop_names(*role))
                        .flatten()
                        .copied(),
                )
                .chain(["process-working", "process-working-symbolic"])
                .map(str::to_string)
                .collect();
            let mut own: Vec<String> = theme_icon_stems(theme, icon_base_dirs())
                .into_iter()
                .collect();
            own.sort();
            let step = own.len().div_ceil(300).max(1);
            names.extend(own.into_iter().step_by(step));
            names.extend((0..20).map(|i| format!("nt-test-missing-{i}")));
            let symbolic: Vec<String> = names.iter().map(|n| format!("{n}-symbolic")).collect();
            names.extend(symbolic);
            let names: Vec<String> = names.into_iter().collect();
            let mismatches: Vec<String> = std::thread::scope(|scope| {
                let workers: Vec<_> = SIZES
                    .iter()
                    .map(|&size| {
                        let names = &names;
                        scope.spawn(move || {
                            names
                                .iter()
                                .filter_map(|name| {
                                    let new = find_icon(name, theme, size);
                                    let old = find_icon_with(
                                        name,
                                        theme,
                                        size,
                                        lookup_in_chain_unfiltered,
                                    );
                                    (new != old).then(|| {
                                        format!("{theme} {name}@{size}: {new:?} != {old:?}")
                                    })
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                workers
                    .into_iter()
                    .flat_map(|worker| worker.join().unwrap())
                    .collect()
            });
            assert!(mismatches.is_empty(), "{mismatches:#?}");
            eprintln!(
                "{theme}: {} names x {} sizes compared",
                names.len(),
                SIZES.len()
            );
            checked += 1;
        }
        if checked == 0 {
            eprintln!("skipped: none of breeze, breeze-dark, Adwaita is installed");
        }
    }

    #[test]
    fn load_icon_by_name_returns_none_for_nonexistent() {
        let result = load_freedesktop_icon_by_name("zzz-nonexistent-icon", "hicolor", 24, None);
        assert!(result.is_none());
    }

    // === Sprite sheet parser tests ===

    #[test]
    fn test_parse_sprite_sheet_two_frames() {
        // 10x20 viewBox = 2 frames of 10x10
        let svg = br#"<svg viewBox="0 0 10 20" xmlns="http://www.w3.org/2000/svg">
            <rect x="0" y="0" width="10" height="10" fill="red"/>
            <rect x="0" y="10" width="10" height="10" fill="blue"/>
        </svg>"#;

        let frames = parse_sprite_sheet(svg).expect("should parse 2-frame sprite sheet");
        assert_eq!(frames.len(), 2);

        let frame0 = std::str::from_utf8(&frames[0]).unwrap();
        assert!(
            frame0.contains(r#"viewBox="0 0 10 10""#),
            "frame 0 viewBox: {frame0}"
        );

        let frame1 = std::str::from_utf8(&frames[1]).unwrap();
        assert!(
            frame1.contains(r#"viewBox="0 10 10 10""#),
            "frame 1 viewBox: {frame1}"
        );
    }

    #[test]
    fn test_parse_sprite_sheet_fifteen_frames() {
        // 22x330 viewBox = 15 frames (Breeze-like)
        let svg = br#"<svg viewBox="0 0 22 330" xmlns="http://www.w3.org/2000/svg">
            <path d="M0 0"/>
        </svg>"#;

        let frames = parse_sprite_sheet(svg).expect("should parse 15-frame sprite sheet");
        assert_eq!(frames.len(), 15);

        // Verify first and last frame viewBox values
        let first = std::str::from_utf8(&frames[0]).unwrap();
        assert!(first.contains(r#"viewBox="0 0 22 22""#));

        let last = std::str::from_utf8(&frames[14]).unwrap();
        assert!(last.contains(r#"viewBox="0 308 22 22""#));
    }

    #[test]
    fn test_parse_sprite_sheet_single_frame_returns_none() {
        // 22x22 = single frame, not a sprite sheet
        let svg = br#"<svg viewBox="0 0 22 22" xmlns="http://www.w3.org/2000/svg">
            <circle cx="11" cy="11" r="10"/>
        </svg>"#;
        assert!(parse_sprite_sheet(svg).is_none());
    }

    #[test]
    fn test_parse_sprite_sheet_non_multiple_returns_none() {
        // 22x33: height is not an exact multiple of width
        let svg = br#"<svg viewBox="0 0 22 33" xmlns="http://www.w3.org/2000/svg">
            <path d="M0 0"/>
        </svg>"#;
        assert!(parse_sprite_sheet(svg).is_none());
    }

    #[test]
    fn test_parse_sprite_sheet_invalid_svg_returns_none() {
        assert!(parse_sprite_sheet(b"not svg at all").is_none());
    }

    #[test]
    fn test_parse_sprite_sheet_comma_separated_viewbox() {
        // viewBox with commas instead of spaces
        let svg = br#"<svg viewBox="0,0,10,20" xmlns="http://www.w3.org/2000/svg">
            <rect x="0" y="0" width="10" height="10" fill="red"/>
        </svg>"#;

        let frames = parse_sprite_sheet(svg).expect("should parse comma-separated viewBox");
        assert_eq!(frames.len(), 2);

        let frame0 = std::str::from_utf8(&frames[0]).unwrap();
        assert!(frame0.contains(r#"viewBox="0 0 10 10""#));
    }

    #[test]
    fn test_parse_sprite_sheet_preserves_svg_content() {
        let svg = br#"<svg viewBox="0 0 10 20" xmlns="http://www.w3.org/2000/svg">
            <rect x="0" y="0" width="10" height="10" fill="red" id="unique-marker"/>
            <rect x="0" y="10" width="10" height="10" fill="blue"/>
        </svg>"#;

        let frames = parse_sprite_sheet(svg).unwrap();
        // Both frames should preserve the full SVG content
        for frame in &frames {
            let s = std::str::from_utf8(frame).unwrap();
            assert!(
                s.contains("unique-marker"),
                "SVG content should be preserved in all frames"
            );
            assert!(s.contains("<rect"), "rect elements should be preserved");
            assert!(s.contains("xmlns="), "namespace should be preserved");
        }
    }

    #[test]
    fn test_parse_sprite_sheet_zero_width_returns_none() {
        assert!(parse_sprite_sheet(br#"<svg viewBox="0 0 0 0.005"/>"#).is_none());
    }

    #[test]
    fn test_parse_sprite_sheet_frames_over_decode_bound_returns_none() {
        assert!(parse_sprite_sheet(br#"<svg viewBox="0 0 1 1000000000"/>"#).is_none());
    }

    #[test]
    fn test_parse_sprite_sheet_non_finite_viewbox_returns_none() {
        assert!(parse_sprite_sheet(br#"<svg viewBox="0 0 1 inf"/>"#).is_none());
        assert!(parse_sprite_sheet(br#"<svg viewBox="0 0 NaN 20"/>"#).is_none());
    }

    /// A GTK-convention theme's symbolic spinner fills with a placeholder
    /// (`#2e3436`); it comes back as `currentColor`, as every other symbolic
    /// icon does, for the connectors to colour.
    #[test]
    fn a_symbolic_spinner_s_placeholder_becomes_current_color() {
        let dir = std::env::temp_dir().join(format!(
            "native-theme-symbolic-spinner-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("process-working-symbolic.svg");
        std::fs::write(
            &path,
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#2e3436" d="M0 0h16v16H0z"/></svg>"##,
        )
        .unwrap();
        let spinner = spinner_in_chain(&["gtk-like".to_string()], |name, _, _| {
            (name == "process-working-symbolic").then(|| path.clone())
        });
        let _ = std::fs::remove_dir_all(&dir);
        let spinner = spinner.expect("the symbolic spinner loads");
        let IconData::Svg(bytes) = spinner.first_frame() else {
            panic!("the symbolic spinner is not an SVG");
        };
        let svg = std::str::from_utf8(bytes).unwrap();
        assert!(
            svg.contains(r#"fill="currentColor""#) && !svg.contains("#2e3436"),
            "{svg}"
        );
    }

    /// Where `breeze` is in the chain the still cog wins over the sheet and
    /// turns once in 2000 ms; another theme keeps the sheet's first pass.
    #[test]
    fn breeze_s_spinner_is_its_cog_turned_in_two_seconds() {
        let dir = std::env::temp_dir().join(format!(
            "native-theme-breeze-spinner-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let cog = dir.join("process-working-symbolic.svg");
        let sheet = dir.join("process-working.svg");
        std::fs::write(
            &cog,
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22"><path d="M0 0h22v22H0z"/></svg>"##,
        )
        .unwrap();
        std::fs::write(
            &sheet,
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 44"><path d="M0 0h22v44H0z"/></svg>"##,
        )
        .unwrap();
        let lookup = |name: &str, _: u16, _: &[String]| match name {
            "process-working-symbolic" => Some(cog.clone()),
            "process-working" => Some(sheet.clone()),
            _ => None,
        };
        let breeze_dark =
            spinner_in_chain(&["breeze-dark".to_string(), "breeze".to_string()], lookup);
        let other = spinner_in_chain(&["oxygen".to_string()], lookup);
        let _ = std::fs::remove_dir_all(&dir);
        let Some(AnimatedIcon::Transform(cog)) = breeze_dark else {
            panic!("Breeze's spinner is not a turned icon: {breeze_dark:?}");
        };
        assert_eq!(
            cog.animation(),
            &TransformAnimation::Spin {
                duration_ms: NonZeroU32::new(2000).unwrap()
            }
        );
        let Some(AnimatedIcon::Frames(frames)) = other else {
            panic!("another theme's spinner is not the sheet's frames: {other:?}");
        };
        assert_eq!(frames.frames().len(), 2);
    }

    #[test]
    fn test_load_freedesktop_spinner_no_panic() {
        // Just verify the function doesn't panic -- result is theme-dependent
        let _result = load_freedesktop_spinner(None);
    }

    // === GTK symbolic icon normalization tests ===

    #[test]
    fn normalize_gtk_symbolic_replaces_2e3436() {
        let svg = br##"<svg><path fill="#2e3436" d="M0 0"/></svg>"##.to_vec();
        let result = normalize_gtk_symbolic(svg, "#ffffff");
        let s = std::str::from_utf8(&result).unwrap();
        assert!(s.contains(r##"fill="#ffffff""##));
        assert!(!s.contains("#2e3436"));
    }

    #[test]
    fn normalize_gtk_symbolic_replaces_2e3434_preserves_opacity() {
        let svg = br##"<svg><path fill="#2e3434" fill-opacity="0.35" d="M0 0"/></svg>"##.to_vec();
        let result = normalize_gtk_symbolic(svg, "#ffffff");
        let s = std::str::from_utf8(&result).unwrap();
        assert!(s.contains(r##"fill="#ffffff""##));
        assert!(s.contains(r#"fill-opacity="0.35""#));
    }

    #[test]
    fn normalize_gtk_symbolic_replaces_222222() {
        let svg = br##"<svg><path fill="#222222" d="M0 0"/></svg>"##.to_vec();
        let result = normalize_gtk_symbolic(svg, "#ffffff");
        let s = std::str::from_utf8(&result).unwrap();
        assert!(s.contains(r##"fill="#ffffff""##));
        assert!(!s.contains("#222222"));
    }

    #[test]
    fn normalize_gtk_symbolic_replaces_474747() {
        let svg = br##"<svg><path fill="#474747" d="M0 0"/></svg>"##.to_vec();
        let result = normalize_gtk_symbolic(svg, "#ffffff");
        let s = std::str::from_utf8(&result).unwrap();
        assert!(s.contains(r##"fill="#ffffff""##));
        assert!(!s.contains("#474747"));
    }

    #[test]
    fn normalize_gtk_symbolic_replaces_bebebe() {
        let svg = br##"<svg><path fill="#bebebe" d="M0 0"/></svg>"##.to_vec();
        let result = normalize_gtk_symbolic(svg, "#ffffff");
        let s = std::str::from_utf8(&result).unwrap();
        assert!(s.contains(r##"fill="#ffffff""##));
        assert!(!s.contains("#bebebe"));
    }

    /// Breeze's chevrons are drawn in the colour asked for, not in the grey
    /// their files hold.
    #[test]
    fn breezes_chevrons_take_the_foreground() {
        if !has_theme_index("breeze", icon_base_dirs()) {
            eprintln!("skipped: the breeze theme is not installed");
            return;
        }
        for name in ["pan-start-symbolic", "pan-end-symbolic"] {
            let color = Some([0x12, 0x34, 0x56, 0xff]);
            let icon = load_freedesktop_icon_by_name(name, "breeze", 16, color);
            let Some(IconData::Svg(svg)) = icon else {
                eprintln!("skipped: this breeze has no {name}");
                continue;
            };
            let svg = std::str::from_utf8(&svg).unwrap().to_ascii_lowercase();
            assert!(!svg.contains("bebebe"), "{name} keeps its grey");
            assert!(svg.contains("#123456"), "{name} takes no colour");
        }
    }

    #[test]
    fn normalize_gtk_symbolic_replaces_stroke() {
        let svg = br##"<svg><path stroke="#2e3436" fill="none" d="M1 1l14 14"/></svg>"##.to_vec();
        let result = normalize_gtk_symbolic(svg, "#ffffff");
        let s = std::str::from_utf8(&result).unwrap();
        assert!(s.contains(r##"stroke="#ffffff""##));
        assert!(!s.contains("#2e3436"));
    }

    #[test]
    fn normalize_gtk_symbolic_replaces_css_style_fill() {
        let svg = br##"<svg><path style="fill:#2e3436;fill-opacity:1" d="M0 0"/></svg>"##.to_vec();
        let result = normalize_gtk_symbolic(svg, "#ffffff");
        let s = std::str::from_utf8(&result).unwrap();
        assert!(s.contains("fill:#ffffff"));
        assert!(!s.contains("#2e3436"));
    }

    #[test]
    fn normalize_gtk_symbolic_preserves_semantic_colors() {
        let svg = br##"<svg><path fill="#2e3436"/><path fill="#ff7800"/><path fill="#33d17a"/><path fill="#e01b24"/></svg>"##.to_vec();
        let result = normalize_gtk_symbolic(svg, "#ffffff");
        let s = std::str::from_utf8(&result).unwrap();
        assert!(s.contains("#ffffff"));
        assert!(s.contains("#ff7800"), "warning color must be preserved");
        assert!(s.contains("#33d17a"), "success color must be preserved");
        assert!(s.contains("#e01b24"), "error color must be preserved");
    }

    #[test]
    fn normalize_gtk_symbolic_skips_currentcolor_svgs() {
        let svg = br##"<svg><defs><style>.ColorScheme-Text{color:#232629}</style></defs><path fill="currentColor"/></svg>"##.to_vec();
        let original = svg.clone();
        let result = normalize_gtk_symbolic(svg, "#ffffff");
        assert_eq!(
            result, original,
            "Breeze-style SVGs should pass through unchanged"
        );
    }

    #[test]
    fn normalize_gtk_symbolic_skips_non_gtk_svgs() {
        let svg = br#"<svg><path fill="red"/></svg>"#.to_vec();
        let original = svg.clone();
        let result = normalize_gtk_symbolic(svg, "#ffffff");
        assert_eq!(
            result, original,
            "non-GTK SVGs should pass through unchanged"
        );
    }

    // === PNG decode path (for raster-only legacy themes like AdwaitaLegacy) ===

    /// Encode a minimal in-memory PNG with a known pixel pattern for
    /// round-trip tests. Returns `None` on encode error.
    fn encode_test_png(
        width: u32,
        height: u32,
        color: png::ColorType,
        pixels: &[u8],
    ) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(color);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(pixels).ok()?;
        drop(writer);
        Some(out)
    }

    #[test]
    fn decode_png_to_rgba_roundtrips_2x2_rgba() {
        // Known pixel pattern: 4 distinct RGBA pixels
        let pixels: [u8; 16] = [
            0xff, 0x00, 0x00, 0xff, // red, opaque
            0x00, 0xff, 0x00, 0x80, // green, half-alpha
            0x00, 0x00, 0xff, 0xff, // blue, opaque
            0x11, 0x22, 0x33, 0x44, // arbitrary
        ];
        let bytes = encode_test_png(2, 2, png::ColorType::Rgba, &pixels).expect("test PNG encode");

        let result = decode_png_to_rgba(&bytes);
        match result {
            Some(IconData::Rgba(rgba)) => {
                assert_eq!(rgba.width(), 2);
                assert_eq!(rgba.height(), 2);
                assert_eq!(rgba.data(), pixels.as_slice());
            }
            other => panic!("expected Rgba, got {other:?}"),
        }
    }

    #[test]
    fn decode_png_to_rgba_expands_rgb_to_rgba() {
        // RGB (no alpha) input must come out as RGBA with alpha=0xff.
        let pixels: [u8; 6] = [
            0xab, 0xcd, 0xef, // pixel 0
            0x11, 0x22, 0x33, // pixel 1
        ];
        let bytes = encode_test_png(2, 1, png::ColorType::Rgb, &pixels).expect("test PNG encode");

        match decode_png_to_rgba(&bytes) {
            Some(IconData::Rgba(rgba)) => {
                assert_eq!((rgba.width(), rgba.height()), (2, 1));
                assert_eq!(
                    rgba.into_data(),
                    vec![0xab, 0xcd, 0xef, 0xff, 0x11, 0x22, 0x33, 0xff]
                );
            }
            other => panic!("expected Rgba, got {other:?}"),
        }
    }

    #[test]
    fn decode_png_to_rgba_expands_grayscale_to_rgba() {
        let pixels: [u8; 2] = [0x40, 0xc0];
        let bytes =
            encode_test_png(2, 1, png::ColorType::Grayscale, &pixels).expect("test PNG encode");

        match decode_png_to_rgba(&bytes) {
            Some(IconData::Rgba(rgba)) => {
                assert_eq!(
                    rgba.into_data(),
                    vec![0x40, 0x40, 0x40, 0xff, 0xc0, 0xc0, 0xc0, 0xff]
                );
            }
            other => panic!("expected Rgba, got {other:?}"),
        }
    }

    #[test]
    fn decode_png_to_rgba_rejects_non_png_bytes() {
        assert!(decode_png_to_rgba(b"not a png at all").is_none());
        assert!(decode_png_to_rgba(&[]).is_none());
    }

    /// CRC-32 (ISO 3309, as PNG chunks use it), bitwise.
    fn png_crc32(bytes: &[u8]) -> u32 {
        let mut crc = 0xffff_ffff_u32;
        for &byte in bytes {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    /// Append a PNG chunk (length, type, data, CRC over type and data).
    fn push_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
        let start = out.len();
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let crc = png_crc32(&out[start..]);
        out.extend_from_slice(&crc.to_be_bytes());
    }

    #[test]
    fn decode_png_to_rgba_rejects_huge_ihdr_dimensions() {
        // A few bytes whose IHDR declares 1 000 000 x 1 000 000 8-bit RGBA.
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&1_000_000_u32.to_be_bytes());
        ihdr.extend_from_slice(&1_000_000_u32.to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        push_png_chunk(&mut bytes, b"IHDR", &ihdr);
        push_png_chunk(&mut bytes, b"IDAT", &[]);
        push_png_chunk(&mut bytes, b"IEND", &[]);

        assert!(decode_png_to_rgba(&bytes).is_none());
    }

    #[test]
    fn png_crc32_matches_encoder_output() {
        let bytes = encode_test_png(1, 1, png::ColorType::Rgba, &[1, 2, 3, 4]).unwrap();
        // The IHDR chunk follows the 8-byte signature: length (4), type and data (17), CRC (4).
        let crc = u32::from_be_bytes(bytes[29..33].try_into().unwrap());
        assert_eq!(png_crc32(&bytes[12..29]), crc);
    }

    /// A raster-only theme's icon, laid out as AdwaitaLegacy's
    /// (`24x24/legacy`), decodes to RGBA, not raw PNG bytes inside
    /// `IconData::Svg`. The theme is a fixture in a child process
    /// ([`native_theme_test_fixtures`]) whose `edit-copy` is
    /// [`encode_test_png`]'s.
    #[test]
    fn load_icon_from_png_only_theme_returns_rgba() -> std::io::Result<()> {
        const NAME: &str = "freedesktop::tests::load_icon_from_png_only_theme_returns_rgba";
        let pixels: [u8; 16] = [
            0xff, 0x00, 0x00, 0xff, // red, opaque
            0x00, 0xff, 0x00, 0x80, // green, half-alpha
            0x00, 0x00, 0xff, 0xff, // blue, opaque
            0x11, 0x22, 0x33, 0x44, // arbitrary
        ];
        if native_theme_test_fixtures::in_child() {
            let result = load_freedesktop_icon_by_name("edit-copy", "raster-only", 24, None);
            let data = result.expect("edit-copy exists in raster-only 24x24/legacy");
            match data {
                IconData::Rgba(rgba) => {
                    assert_eq!((rgba.width(), rgba.height()), (2, 2));
                    assert_eq!(rgba.data(), &pixels[..]);
                }
                IconData::Svg(bytes) => {
                    let head: Vec<u8> = bytes.iter().take(8).copied().collect();
                    panic!(
                        "expected Rgba, got Svg with {} bytes starting {:x?} \
                         (PNG magic is 89 50 4e 47)",
                        bytes.len(),
                        head
                    );
                }
            }
            return Ok(());
        }
        let child = native_theme_test_fixtures::Child {
            desktop: "KDE",
            icon_theme: None,
        };
        native_theme_test_fixtures::run(NAME, child, |icons| {
            let theme = icons.join("raster-only");
            std::fs::create_dir_all(theme.join("24x24/legacy"))?;
            std::fs::write(
                theme.join("index.theme"),
                "[Icon Theme]\nName=raster-only\nDirectories=24x24/legacy\n\n\
                 [24x24/legacy]\nSize=24\nType=Fixed\n",
            )?;
            let png = encode_test_png(2, 2, png::ColorType::Rgba, &pixels)
                .ok_or_else(|| std::io::Error::other("test PNG encode"))?;
            std::fs::write(theme.join("24x24/legacy/edit-copy.png"), png)
        })
    }
}
