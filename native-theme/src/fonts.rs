//! Font matching, and the platform's own typeface for a family.
//!
//! [`select_face`] is the one matcher — CSS Fonts Module Level 4 §5.1
//! "Localized name matching" and §5.2 "Matching font styles" over a list of
//! face descriptions — and needs no font database, so it is compiled
//! unconditionally; [`select_face_with_width`] is the same matcher for a
//! desired width other than normal. Behind the `system-fonts` feature, `system_face` runs
//! it over the system font database, loaded once per process, and returns
//! the chosen face's bytes; on macOS the system UI font is found by its file
//! through Core Text, because no font database files it under the name the
//! platform documents, and the system monospaced font under the family its
//! files record. `system_face` substitutes no family; `substitute_family`,
//! behind the same feature, names the family the platform draws in place of
//! one it has no face of — on Linux and the other fontconfig platforms,
//! fontconfig's best match, which `system_face` then finds by name.
//! Behind the `text-width` feature, `qt_bounding_width` gives the width KDE's
//! Qt gives a text a toolkit's shaper laid out, from the face's own tables
//! (`qt_bounding_width_items` for a text Qt lays out as several items, which
//! `qt_text_items` gives),
//! `qt_natural_width` the natural width a tab, a tool button and a menu item
//! size their label by, `qt_space_advance` the space's advance, `qt_text_end` how a
//! text ends and `qt_is_space` the white space Qt adds no overhang after;
//! `qt_advance` a text's advance, on which `qt_centred_pen_x` starts the pen
//! of a centred text, and `qt_push_button_with_icon_x` and
//! `qt_tool_button_with_icon_x` lay a button's icon and text;
//! `qt_mnemonic_line` places a mnemonic's line under the piece `qt_mnemonic_pieces` splits off,
//! below the baseline `qt_line_ascent` gives from the line box's top
//! (`qt_mnemonic_line_hinted` and `qt_line_ascent_hinted` under the system's hinting);
//! `TextWidthFace` keeps a face read for them, and `qt_shaping_language` is the
//! language Qt shapes in. Compiled unconditionally: [`qt_strip_mnemonics`] the
//! text Qt shows of a label with mnemonics, [`qt_mnemonic`] its key,
//! [`qt_mnemonic_underlines`] its underlined characters and [`qt_mnemonic_pieces`]
//! the pieces Qt draws it in while the line shows; [`mnemonic_on_closed_bar`] and
//! [`mnemonic_in_open_menu`] say what a key does to a menu bar and its menus whose
//! labels carry mnemonics, [`mnemonic_in_context_menu`] to a context menu, [`mnemonic_in_window`] what Alt and a letter do to a
//! window's controls and its menu bar, [`menu_bar_key_on_lit_title`] what the arrows,
//! Return and Escape do to a title a click or its Alt+letter lit,
//! [`mnemonic_keys_active`] whether a theme's mnemonics take keys at all and
//! [`mnemonic_line_shown`] whether a mnemonic's line shows, as KDE's Qt does.

use crate::FontStyle;

/// The logical DPI KDE's Qt draws a point size at (kde-more.md K1119:
/// offscreen and on Xvfb).
const QT_DPI: f64 = 96.0;
/// Points per inch.
const POINTS_PER_INCH: f64 = 72.0;

/// The whole pixel size KDE's Qt draws `points` at at 96 DPI:
/// `round(points × 96 / 72)`, halves up (kde-more.md K1119: 6 to 24 pt at 8,
/// 9, 11, 12, 13, 15, 16, 17, 19, 20, 21, 23, 24, 25, 27, 28, 29, 31 and 32
/// px, each reading the same as at that pixel size). `None` where `points`
/// is not finite or not above 0, or the size is below 1 px or beyond `u32`.
pub(crate) fn qt_pixel_size_of_points(points: f32) -> Option<u32> {
    if !(points.is_finite() && points > 0.0) {
        return None;
    }
    let px = (f64::from(points) * QT_DPI / POINTS_PER_INCH).round();
    (1.0..=f64::from(u32::MAX))
        .contains(&px)
        .then_some(px as u32)
}

#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
mod fc_languages;
mod mnemonic_label;
mod mnemonics;
#[cfg(any(
    feature = "text-width",
    all(
        target_os = "linux",
        feature = "kde",
        any(test, feature = "system-fonts")
    )
))]
pub(crate) mod qt_line_pair;
#[cfg(all(
    any(feature = "system-fonts", feature = "text-width"),
    any(
        test,
        all(feature = "system-fonts", target_os = "linux", feature = "kde")
    )
))]
pub(crate) mod qt_tight_m;
#[cfg(feature = "text-width")]
mod shaping_language;
#[cfg(feature = "text-width")]
mod text_width;

pub use mnemonic_label::{
    qt_mnemonic, qt_mnemonic_pieces, qt_mnemonic_underlines, qt_strip_mnemonics,
};
pub use mnemonics::{
    BarKey, MenuBarAction, MnemonicAction, MnemonicControl, MnemonicControlKind, MnemonicEffect,
    MnemonicItem, MnemonicKey, MnemonicTarget, menu_bar_key_on_lit_title, mnemonic_in_context_menu,
    mnemonic_in_open_menu, mnemonic_in_window, mnemonic_keys_active, mnemonic_line_shown,
    mnemonic_on_closed_bar,
};
#[cfg(feature = "text-width")]
pub use shaping_language::qt_shaping_language;
#[cfg(feature = "text-width")]
pub use text_width::{
    MnemonicLineHost, QtMnemonicLine, ShapedGlyph, TextWidthFace, qt_advance, qt_bounding_width,
    qt_bounding_width_items, qt_centred_pen_x, qt_font_height, qt_is_space, qt_line_ascent,
    qt_line_ascent_hinted, qt_mark_kerns, qt_mnemonic_line, qt_mnemonic_line_hinted,
    qt_natural_width, qt_push_button_with_icon_x, qt_space_advance, qt_text_end, qt_text_items,
    qt_tool_button_with_icon_x, units_per_em,
};

/// What [`select_face`] knows about one candidate face.
#[derive(Clone, Copy, Debug)]
pub struct FaceTraits<'a> {
    /// Every family name the face records.
    pub families: &'a [&'a str],
    /// OS/2 `usWidthClass`, `1..=9`; `5` is normal.
    pub width: u16,
    /// The face's style.
    pub style: FontStyle,
    /// OS/2 `usWeightClass`, the CSS weight.
    pub weight: u16,
}

/// The index in `faces` of the face CSS Fonts Module Level 4 selects for
/// `family`, `weight` and `style`, or `None` where no face records `family`.
///
/// Only faces one of whose family names equals `family` under Unicode
/// default caseless matching (§5.1 "Localized name matching"; `unicase`)
/// are candidates, and **no other family is ever substituted**: an empty
/// candidate set is `None`. Among the candidates the three steps of §5.2
/// "Matching font styles" narrow the set in order, with the model's
/// normal width — `font-width`: normal first, then narrower widths
/// descending, then wider ascending; `font-style`: `Italic` takes italic,
/// then oblique, then normal, `Oblique` oblique, italic, normal, and
/// `Normal` normal, oblique, italic; `font-weight`: for a desired weight
/// inclusively between 400 and 500, weights at or above it ascending up to
/// and including 500, then below it descending, then above 500; below 400,
/// weights at or below it descending, then above it ascending; above 500,
/// weights at or above it ascending, then below it descending — and the
/// first face in `faces` order among those left is returned.
///
/// fontdb's own `query` is deliberately not used: it compares family names
/// case-sensitively, and its weight step follows Level 3 with a `450`
/// cut-off, which picks `300` where Level 4 picks `450` for a desired `400`.
#[must_use]
pub fn select_face(
    faces: &[FaceTraits<'_>],
    family: &str,
    weight: u16,
    style: FontStyle,
) -> Option<usize> {
    let mut candidates = family_candidates(faces, family);
    if candidates.is_empty() {
        return None;
    }
    keep_best(&mut candidates, |face| width_rank(face.width));
    keep_best(&mut candidates, |face| style_rank(face.style, style));
    keep_best(&mut candidates, |face| weight_rank(face.weight, weight));
    candidates.first().map(|(index, _)| *index)
}

/// The index in `faces` of the face CSS Fonts Module Level 4 selects for
/// `family`, `weight`, `style` and the desired `width`, or `None` where no
/// face records `family`.
///
/// [`select_face`] with a desired width in place of the normal one: the
/// candidates are those of §5.1 "Localized name matching", as there, and
/// the three steps of §5.2 "Matching font styles" narrow them in the order
/// that section sets, `font-width` first, then `font-style` and
/// `font-weight` as in [`select_face`]. `width` and [`FaceTraits::width`]
/// are OS/2 `usWidthClass` values, `5` being normal (100 %); the classes
/// rise with the width percentage, so the §5.2 `font-width` rule is applied
/// to them unchanged: the desired width first; for a desired width at or
/// below normal, narrower widths descending, then wider ascending; above
/// normal, wider widths ascending, then narrower descending.
#[must_use]
pub fn select_face_with_width(
    faces: &[FaceTraits<'_>],
    family: &str,
    weight: u16,
    style: FontStyle,
    width: u16,
) -> Option<usize> {
    let mut candidates = family_candidates(faces, family);
    if candidates.is_empty() {
        return None;
    }
    keep_best(&mut candidates, |face| width_rank_for(face.width, width));
    keep_best(&mut candidates, |face| style_rank(face.style, style));
    keep_best(&mut candidates, |face| weight_rank(face.weight, weight));
    candidates.first().map(|(index, _)| *index)
}

/// §5.1: the faces one of whose family names equals `family` under Unicode
/// default caseless matching, with their indices in `faces`.
fn family_candidates<'f, 'a>(
    faces: &'f [FaceTraits<'a>],
    family: &str,
) -> Vec<(usize, &'f FaceTraits<'a>)> {
    let wanted = unicase::UniCase::new(family);
    faces
        .iter()
        .enumerate()
        .filter(|(_, face)| {
            face.families
                .iter()
                .any(|name| unicase::UniCase::new(*name) == wanted)
        })
        .collect()
}

/// Keep the candidates of the lowest rank.
fn keep_best(
    candidates: &mut Vec<(usize, &FaceTraits<'_>)>,
    rank: impl Fn(&FaceTraits<'_>) -> (u8, u16),
) {
    if let Some(best) = candidates.iter().map(|(_, face)| rank(face)).min() {
        candidates.retain(|(_, face)| rank(face) == best);
    }
}

/// §5.2 `font-width` for the normal width: `(group, distance)`, lower first.
fn width_rank(width: u16) -> (u8, u16) {
    const NORMAL: u16 = 5;
    match width.cmp(&NORMAL) {
        std::cmp::Ordering::Equal => (0, 0),
        std::cmp::Ordering::Less => (1, NORMAL.saturating_sub(width)),
        std::cmp::Ordering::Greater => (2, width),
    }
}

/// §5.2 `font-width` for the desired width `wanted`: `(group, distance)`,
/// lower first.
fn width_rank_for(face: u16, wanted: u16) -> (u8, u16) {
    const NORMAL: u16 = 5;
    let narrower = wanted.saturating_sub(face);
    let wider = face.saturating_sub(wanted);
    match face.cmp(&wanted) {
        std::cmp::Ordering::Equal => (0, 0),
        std::cmp::Ordering::Less if wanted <= NORMAL => (1, narrower),
        std::cmp::Ordering::Less => (2, narrower),
        std::cmp::Ordering::Greater if wanted <= NORMAL => (2, wider),
        std::cmp::Ordering::Greater => (1, wider),
    }
}

/// §5.2 `font-style`: the position of `face` in the order `wanted` sets.
fn style_rank(face: FontStyle, wanted: FontStyle) -> (u8, u16) {
    let rank = match (wanted, face) {
        (w, f) if w == f => 0,
        (FontStyle::Italic, FontStyle::Oblique)
        | (FontStyle::Oblique, FontStyle::Italic)
        | (FontStyle::Normal, FontStyle::Oblique) => 1,
        _ => 2,
    };
    (rank, 0)
}

/// §5.2 `font-weight`: the three quoted rules as `(group, distance)`.
fn weight_rank(face: u16, wanted: u16) -> (u8, u16) {
    let below = wanted.saturating_sub(face);
    match wanted {
        400..=500 if face >= wanted && face <= 500 => (0, face),
        400..=500 if face < wanted => (1, below),
        400..=500 => (2, face),
        0..=399 if face <= wanted => (0, below),
        0..=399 => (1, face),
        _ if face >= wanted => (0, face),
        _ => (1, below),
    }
}

/// Whether `family` names the macOS system UI font: caselessly equal to
/// `"SF Pro"`, the name the macOS presets state for the system UI font. A pure
/// predicate, on every platform, with no font database: `system_face`'s macOS
/// branch uses it alongside Core Text family matching, and the gpui connector
/// uses it to map `"SF Pro"` to gpui's system UI font alias.
#[must_use]
pub fn is_macos_system_ui_family(family: &str) -> bool {
    unicase::UniCase::new(family) == unicase::UniCase::new("SF Pro")
}

/// Whether `family` names the macOS system monospaced font: caselessly equal
/// to `"SF Mono"`, the name the macOS presets state for the system
/// monospaced font, whose family name macOS 26 reports as
/// `.AppleSystemUIFontMonospaced`. A pure predicate, on every platform, with
/// no font database: `system_face`'s macOS branch uses it, and the gpui
/// connector maps the family to that font by it.
#[must_use]
pub fn is_macos_system_mono_family(family: &str) -> bool {
    unicase::UniCase::new(family) == unicase::UniCase::new("SF Mono")
}

/// A face [`system_face`] chose: its bytes, and what fontdb records for it.
#[cfg(feature = "system-fonts")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemFace {
    /// The face's file, whole: for a face of a collection (`.ttc`), the
    /// collection, addressed by `index`.
    pub data: std::sync::Arc<[u8]>,
    /// The face's index in `data`.
    pub index: u32,
    /// The face's family name as recorded by fontdb (preferring English US).
    /// Toolkits that look up fonts by name draw with this family.
    pub family: std::sync::Arc<str>,
    /// The face's own weight, OS/2 `usWeightClass`.
    pub weight: u16,
    /// The face's own style.
    pub style: FontStyle,
}

/// The system font database, loaded once per process and shared by every
/// [`system_face`] call. A font installed while the process runs is seen
/// after a restart, as with iced's own font system.
#[cfg(feature = "system-fonts")]
fn database() -> &'static fontdb::Database {
    static DB: std::sync::OnceLock<fontdb::Database> = std::sync::OnceLock::new();
    DB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        db
    })
}

#[cfg(feature = "system-fonts")]
fn style_of(style: fontdb::Style) -> FontStyle {
    match style {
        fontdb::Style::Normal => FontStyle::Normal,
        fontdb::Style::Italic => FontStyle::Italic,
        fontdb::Style::Oblique => FontStyle::Oblique,
    }
}

/// [`select_face`] over `db`'s faces; the chosen face's bytes copied once.
#[cfg(feature = "system-fonts")]
fn face_in(
    db: &fontdb::Database,
    family: &str,
    weight: u16,
    style: FontStyle,
) -> Option<SystemFace> {
    let infos: Vec<&fontdb::FaceInfo> = db.faces().collect();
    let names: Vec<Vec<&str>> = infos
        .iter()
        .map(|info| {
            info.families
                .iter()
                .map(|(name, _)| name.as_str())
                .collect()
        })
        .collect();
    let traits: Vec<FaceTraits<'_>> = infos
        .iter()
        .zip(&names)
        .map(|(info, names)| FaceTraits {
            families: names,
            width: info.stretch.to_number(),
            style: style_of(info.style),
            weight: info.weight.0,
        })
        .collect();
    let chosen = select_face(&traits, family, weight, style)?;
    let info = infos.get(chosen)?;
    let (data, index) = db.with_face_data(info.id, |data, index| {
        (std::sync::Arc::<[u8]>::from(data), index)
    })?;
    let (recorded, _) = info.families.first()?;
    Some(SystemFace {
        data,
        index,
        family: std::sync::Arc::from(recorded.as_str()),
        weight: info.weight.0,
        style: style_of(info.style),
    })
}

/// The system's own face for `family`, `weight` and `style`, or `None`.
///
/// The first call in a process loads the system font database
/// (`fontdb::Database::load_system_fonts`), which every later call shares;
/// each call runs [`select_face`] over its faces and copies the chosen
/// face's file into the returned [`SystemFace`], so call it when a theme
/// changes, not per frame. A family the system has no face of is `None`:
/// nothing is substituted here; [`substitute_family`] names the family the
/// platform draws in its place, to ask this function for next. On macOS
/// fontdb files the system fonts under names of their own, not under the
/// platform's. A `family` that names the system UI font —
/// [`is_macos_system_ui_family`], or caselessly Core Text's own family name
/// for it — is found by its file: Core Text is asked which file its font is
/// (upright, or its italic for an `Italic` or `Oblique` style), that file
/// alone is loaded, and [`select_face`] picks among its faces by width,
/// style and weight under the family the file itself records (`.SF NS`); a
/// file that yields no face is `None` here too. One that names the system
/// monospaced font — [`is_macos_system_mono_family`], or caselessly
/// `.AppleSystemUIFontMonospaced`, the family AppKit gives it — is looked up
/// under the family its files record, `.SF NS Mono`. Every other family, on
/// macOS as elsewhere, and one the system has no such font for, is looked up
/// by its own name.
#[cfg(feature = "system-fonts")]
#[must_use]
pub fn system_face(family: &str, weight: u16, style: FontStyle) -> Option<SystemFace> {
    #[cfg(target_os = "macos")]
    {
        let asked = unicase::UniCase::new(family);
        let italic = matches!(style, FontStyle::Italic | FontStyle::Oblique);
        if let Some(font) = crate::macos::system_ui_font(italic)
            && (is_macos_system_ui_family(family)
                || asked == unicase::UniCase::new(font.family.as_str()))
        {
            return face_in_file(&font.path, weight, style);
        }
        if (is_macos_system_mono_family(family)
            || asked == unicase::UniCase::new(MACOS_SYSTEM_MONO_FAMILY))
            && let Some(face) = face_in(database(), MACOS_SYSTEM_MONO_RECORDED, weight, style)
        {
            return Some(face);
        }
    }
    face_in(database(), family, weight, style)
}

/// The family AppKit gives the macOS system monospaced font
/// (`docs/platform-facts.md`, `+monospacedSystemFontOfSize:weight:`), which
/// the macOS reader therefore states.
#[cfg(all(feature = "system-fonts", target_os = "macos"))]
const MACOS_SYSTEM_MONO_FAMILY: &str = ".AppleSystemUIFontMonospaced";

/// The family the two files of the macOS system monospaced font record,
/// upright and italic, and fontdb lists them under (macOS 15.8.3, 26.7.3
/// and 27.0.1). Core Text names no file of that font there: it has a
/// monospaced variant of the system UI font, which carries no
/// `kCTFontURLAttribute`.
#[cfg(all(feature = "system-fonts", target_os = "macos"))]
const MACOS_SYSTEM_MONO_RECORDED: &str = ".SF NS Mono";

/// A face as Qt finds it on Linux by a `QFont` string's style name: a face
/// fontconfig lists, a named instance of a variable font included, with the
/// style name fontconfig gives it ([`fc_style_names`]) and its weight, style
/// and width class.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NamedFace {
    /// The family names Qt finds the face under by its style name: its
    /// first family and the further ones Qt takes as other names of it
    /// ([`qt_names`]).
    pub(crate) families: Vec<String>,
    /// The face's style name, fontconfig's first `FC_STYLE`.
    pub(crate) style_name: String,
    /// The further (family, style name) pairs Qt registers the face under as
    /// a face of its own ([`qt_names`]).
    pub(crate) own_names: Vec<(String, String)>,
    /// The weight, OpenType `usWeightClass`'s scale.
    pub(crate) weight: u16,
    /// The style.
    pub(crate) style: FontStyle,
    /// The width class, OS/2 `usWidthClass` `1..=9`.
    pub(crate) width: u16,
}

/// The face in `faces` of the family `family` (compared as [`select_face`]
/// compares families) whose style name is exactly `style_name`, case
/// included, as Qt takes it whatever weight and style the string holds
/// (kde-more.md K100: qfontdatabase.cpp `bestStyle`): by one of its
/// families and its style name, or by one of the pairs Qt registers it under
/// as a face of its own. Where several faces have the name, the first in
/// `faces`' order: how Qt orders them was not read.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
pub(crate) fn face_named<'f>(
    faces: &'f [NamedFace],
    family: &str,
    style_name: &str,
) -> Option<&'f NamedFace> {
    let wanted = unicase::UniCase::new(family);
    let is_wanted = |name: &str| unicase::UniCase::new(name) == wanted;
    faces.iter().find(|face| {
        (face.style_name == style_name && face.families.iter().any(|name| is_wanted(name)))
            || face
                .own_names
                .iter()
                .any(|(name, style)| style == style_name && is_wanted(name))
    })
}

/// One record of a face's `name` table: its platform, encoding, language
/// and name ids, and its text where [`decode_name`] decodes it.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NameRecord {
    /// The platform id.
    pub(crate) platform: u16,
    /// The platform's encoding id.
    pub(crate) encoding: u16,
    /// The language id.
    pub(crate) language: u16,
    /// The name id.
    pub(crate) name_id: u16,
    /// The text, `None` where it is not decoded.
    pub(crate) text: Option<String>,
}

/// The platforms in the order fontconfig takes a face's names from:
/// Microsoft, Apple Unicode, Macintosh, ISO (`platform_order`, fcfreetype.c
/// at fontconfig 2.17.1).
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
const FC_PLATFORM_ORDER: [u16; 4] = [3, 0, 1, 2];

/// The style name ids in the order fontconfig takes them: WWS subfamily 22,
/// typographic subfamily 17, subfamily 2 (`nameid_order`, fcfreetype.c at
/// fontconfig 2.17.1).
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
const FC_STYLE_NAME_IDS: [u16; 3] = [22, 17, 2];

/// Whether a record of `platform` in `language` is English to fontconfig:
/// Macintosh English (0) or Microsoft English (United States) (0x0409)
/// (`_is_english`, fcfreetype.c at fontconfig 2.17.1).
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
fn fc_is_english(platform: u16, language: u16) -> bool {
    matches!((platform, language), (1, 0) | (3, 0x0409))
}

/// The family name ids in the order fontconfig takes them: WWS family 21,
/// typographic family 16, family 1 (`nameid_order`, fcfreetype.c at
/// fontconfig 2.17.1).
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
const FC_FAMILY_NAME_IDS: [u16; 3] = [21, 16, 1];

/// The names fontconfig lists for a face from `records` under the name ids
/// `name_ids`, in its order, each with its language tag
/// ([`fc_languages::fc_language`]): by platform in [`FC_PLATFORM_ORDER`],
/// then by name id in `name_ids`, then by encoding id, English first, by
/// language id, and by the record's place (`name_mapping_cmp`); each decoded
/// record, its spaces trimmed as fontconfig trims them, unless the list
/// holds it already, compared without spaces and case
/// (`FcStringInPatternElement`, `FcStrCmpIgnoreBlanksAndCase`; fcfreetype.c
/// `FcFreeTypeQueryFaceInternal` at fontconfig 2.17.1). fontconfig's own
/// case folding is compared here by Unicode's.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
fn fc_names(records: &[NameRecord], name_ids: &[u16]) -> Vec<(String, &'static str)> {
    let folded = |text: &str| {
        text.chars()
            .filter(|c| *c != ' ')
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let mut names: Vec<(String, &'static str)> = Vec::new();
    for platform in FC_PLATFORM_ORDER {
        for name_id in name_ids {
            let mut found: Vec<(usize, &NameRecord)> = records
                .iter()
                .enumerate()
                .filter(|(_, record)| record.platform == platform && record.name_id == *name_id)
                .collect();
            found.sort_by_key(|(place, record)| {
                (
                    record.encoding,
                    !fc_is_english(record.platform, record.language),
                    record.language,
                    *place,
                )
            });
            for (_, record) in found {
                let Some(text) = record.text.as_deref() else {
                    continue;
                };
                let text = text
                    .trim_start_matches(' ')
                    .trim_end_matches([' ', '\r', '\n']);
                let key = folded(text);
                if names.iter().any(|(name, _)| folded(name) == key) {
                    continue;
                }
                names.push((
                    text.to_owned(),
                    fc_languages::fc_language(record.platform, record.language),
                ));
            }
        }
    }
    names
}

/// The style names fontconfig lists for a face, its `FC_STYLE`s in order
/// ([`fc_names`]): under the WWS subfamily, the typographic subfamily and
/// the subfamily ([`FC_STYLE_NAME_IDS`]); for a variable font's named
/// instance, under its own `instance_name_id` alone. The first is the
/// face's style name to Qt (qfontconfigdatabase.cpp at qtbase v6.11.0);
/// where none is decoded fontconfig takes FreeType's style name, else
/// "Regular", which this does not.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
fn fc_style_names(records: &[NameRecord], instance_name_id: Option<u16>) -> Vec<String> {
    let own;
    let name_ids: &[u16] = match instance_name_id {
        Some(id) => {
            own = [id];
            &own
        }
        None => &FC_STYLE_NAME_IDS,
    };
    fc_names(records, name_ids)
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

/// The names Qt registers a face under, from fontconfig's lists of its
/// families `families` (each with its language tag) and of its styles
/// `styles`: the first family with the first style; each further family
/// whose language is the first's and whose style at its place (else the
/// first style) is not the first style, a face of its own of that family
/// and style; every further family else, another name of the first
/// (qfontconfigdatabase.cpp `QFontconfigDatabase::populateFromPattern` at
/// qtbase v6.11.0). Returned: the first family and those other names, and
/// the pairs of the faces of their own.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
fn qt_names(
    families: &[(String, &'static str)],
    styles: &[String],
) -> (Vec<String>, Vec<(String, String)>) {
    let Some(((first, first_language), first_style)) = families.first().zip(styles.first()) else {
        return (Vec::new(), Vec::new());
    };
    let mut names = vec![first.clone()];
    let mut own = Vec::new();
    for (k, (family, language)) in families.iter().enumerate().skip(1) {
        let style = styles.get(k).unwrap_or(first_style);
        if language == first_language && style != first_style {
            own.push((family.clone(), style.clone()));
        } else {
            names.push(family.clone());
        }
    }
    (names, own)
}

/// A `name` record's text: UTF-16BE where fontconfig reads it so (Apple
/// Unicode; Microsoft Symbol, Unicode BMP and UCS-4; ISO 10646), ASCII
/// (ISO 7-bit ASCII), ISO-8859-1 (ISO 8859-1), and Macintosh Roman where
/// every byte is ASCII, which Mac Roman shares (`fcFtEncoding`, fcfreetype.c
/// at fontconfig 2.17.1). `None` for the other encodings fontconfig reads
/// (Mac Roman beyond ASCII, the CJK code pages) and for bytes that are no
/// text in their encoding.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
pub(crate) fn decode_name(platform: u16, encoding: u16, bytes: &[u8]) -> Option<String> {
    let utf16 = || {
        let (pairs, rest) = bytes.as_chunks::<2>();
        if !rest.is_empty() {
            return None;
        }
        let units: Vec<u16> = pairs.iter().map(|pair| u16::from_be_bytes(*pair)).collect();
        String::from_utf16(&units).ok()
    };
    match (platform, encoding) {
        (0, _) | (3, 0 | 1 | 10) | (2, 1) => utf16(),
        (2, 0) | (1, 0) => bytes
            .is_ascii()
            .then(|| bytes.iter().map(|b| char::from(*b)).collect()),
        (2, 2) => Some(bytes.iter().map(|b| char::from(*b)).collect()),
        _ => None,
    }
}

/// A variable font's axis: its tag and its default value.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
#[derive(Clone, Debug, PartialEq)]
struct VariationAxis {
    tag: [u8; 4],
    default: f64,
}

/// A variable font's named instance: its subfamily name id and its value
/// on each axis, in the axes' order.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
#[derive(Clone, Debug, PartialEq)]
struct NamedInstance {
    name_id: u16,
    coordinates: Vec<f64>,
}

/// The big-endian `u16` at `at` in `data`.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
fn be_u16(data: &[u8], at: usize) -> Option<u16> {
    let bytes: [u8; 2] = data.get(at..at.checked_add(2)?)?.try_into().ok()?;
    Some(u16::from_be_bytes(bytes))
}

/// The OpenType `Fixed` (16.16) at `at` in `data`.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
fn be_fixed(data: &[u8], at: usize) -> Option<f64> {
    let bytes: [u8; 4] = data.get(at..at.checked_add(4)?)?.try_into().ok()?;
    Some(f64::from(i32::from_be_bytes(bytes)) / 65536.0)
}

/// The axes and named instances of an `fvar` table, read from its bytes
/// with checked reads, by the table's layout in the OpenType specification
/// (`fvar`: the header's axes offset, axis count and size, instance count
/// and size; an axis record's tag and default value; an instance record's
/// subfamily name id and coordinates). `None` where the table is shorter
/// than its counts say, or an axis or instance record is shorter than its
/// fields.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
fn fvar_instances(fvar: &[u8]) -> Option<(Vec<VariationAxis>, Vec<NamedInstance>)> {
    let axes_at = usize::from(be_u16(fvar, 4)?);
    let axis_count = usize::from(be_u16(fvar, 8)?);
    let axis_size = usize::from(be_u16(fvar, 10)?);
    let instance_count = usize::from(be_u16(fvar, 12)?);
    let instance_size = usize::from(be_u16(fvar, 14)?);
    let coordinates_size = axis_count.checked_mul(4)?;
    if axis_size < 20 || instance_size < coordinates_size.checked_add(4)? {
        return None;
    }
    let axes = (0..axis_count)
        .map(|i| {
            let at = axes_at.checked_add(i.checked_mul(axis_size)?)?;
            let tag: [u8; 4] = fvar.get(at..at.checked_add(4)?)?.try_into().ok()?;
            Some(VariationAxis {
                tag,
                default: be_fixed(fvar, at.checked_add(8)?)?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let instances_at = axes_at.checked_add(axis_count.checked_mul(axis_size)?)?;
    let instances = (0..instance_count)
        .map(|i| {
            let at = instances_at.checked_add(i.checked_mul(instance_size)?)?;
            let coordinates = (0..axis_count)
                .map(|axis| be_fixed(fvar, at.checked_add(4)?.checked_add(axis.checked_mul(4)?)?))
                .collect::<Option<Vec<_>>>()?;
            Some(NamedInstance {
                name_id: be_u16(fvar, at)?,
                coordinates,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((axes, instances))
}

/// The width in percent of normal of each OS/2 `usWidthClass`, 1 to 9
/// (the OpenType specification's OS/2 table, `usWidthClass`; skrifa 0.50.0
/// `src/attribute.rs` `Stretch` holds the same).
#[cfg(any(
    test,
    feature = "text-width",
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
const WIDTH_CLASS_PERCENT: [f64; 9] = [50.0, 62.5, 75.0, 87.5, 100.0, 112.5, 125.0, 150.0, 200.0];

/// The weight and width class of a named instance of a face whose own are
/// `weight` and `width`, as fontconfig takes them: each scaled by the
/// instance's value over the default on the `wght` and `wdth` axes (1 where
/// the font has no such axis or its default is 0); the width, a percentage
/// then, as the nearest class of [`WIDTH_CLASS_PERCENT`], the narrower on a
/// tie (fcfreetype.c `FcFreeTypeQueryFaceInternal`, "Pull out weight and
/// width from named-instance", at fontconfig 2.17.1). The weight is bounded
/// to OpenType's 1 to 1000.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
fn instance_weight_and_width(
    weight: u16,
    width: u16,
    axes: &[VariationAxis],
    instance: &NamedInstance,
) -> (u16, u16) {
    let mut weight_scale = 1.0;
    let mut width_scale = 1.0;
    for (axis, value) in axes.iter().zip(&instance.coordinates) {
        let scale = if axis.default == 0.0 {
            1.0
        } else {
            value / axis.default
        };
        match &axis.tag {
            b"wght" => weight_scale = scale,
            b"wdth" => width_scale = scale,
            _ => {}
        }
    }
    let scaled_weight = (f64::from(weight) * weight_scale)
        .round()
        .clamp(1.0, 1000.0);
    let instance_weight = u16::try_from(scaled_weight as i64).unwrap_or(weight);
    let instance_width = usize::from(width)
        .checked_sub(1)
        .and_then(|class| WIDTH_CLASS_PERCENT.get(class))
        .map(|percent| percent * width_scale)
        .and_then(|percent| {
            WIDTH_CLASS_PERCENT
                .iter()
                .zip(1u16..)
                .min_by(|(a, _), (b, _)| (*a - percent).abs().total_cmp(&(*b - percent).abs()))
                .map(|(_, class)| class)
        })
        .unwrap_or(width);
    (instance_weight, instance_width)
}

/// The faces fontconfig lists for one face of a font file, by their style
/// names ([`NamedFace`]): the face itself, named by `records`
/// ([`fc_style_names`]), with its `weight`, `style` and `width`; and, for a
/// variable font (`fvar`, its `fvar` table), each named instance that is not
/// the default one, named by its subfamily name id, with its weight and
/// width ([`instance_weight_and_width`]) and the face's style
/// (`FcFreeTypeQueryAll`, "Skip named-instance that coincides with base
/// instance", fcfreetype.c at fontconfig 2.17.1). A face or an instance with
/// no decoded name is left out. Each is found under the names Qt registers
/// it under ([`qt_names`]) from the families fontconfig lists from `records`
/// ([`FC_FAMILY_NAME_IDS`]), else from `families`, the face's family names
/// as the font database records them, in English, as fontconfig takes
/// FreeType's family where the records give none.
#[cfg(any(
    test,
    all(feature = "system-fonts", target_os = "linux", feature = "kde")
))]
pub(crate) fn named_faces_of(
    records: &[NameRecord],
    fvar: Option<&[u8]>,
    families: &[String],
    weight: u16,
    style: FontStyle,
    width: u16,
) -> Vec<NamedFace> {
    let mut fc_families = fc_names(records, &FC_FAMILY_NAME_IDS);
    if fc_families.is_empty() {
        fc_families = families.iter().map(|name| (name.clone(), "en")).collect();
    }
    let face = |styles: Vec<String>, weight, width| {
        let (families, own_names) = qt_names(&fc_families, &styles);
        styles.into_iter().next().map(|style_name| NamedFace {
            families,
            style_name,
            own_names,
            weight,
            style,
            width,
        })
    };
    let mut faces: Vec<NamedFace> = face(fc_style_names(records, None), weight, width)
        .into_iter()
        .collect();
    if let Some((axes, instances)) = fvar.and_then(fvar_instances) {
        for instance in &instances {
            let is_default = axes
                .iter()
                .zip(&instance.coordinates)
                .all(|(axis, value)| *value == axis.default);
            if is_default {
                continue;
            }
            let (weight, width) = instance_weight_and_width(weight, width, &axes, instance);
            faces.extend(face(
                fc_style_names(records, Some(instance.name_id)),
                weight,
                width,
            ));
        }
    }
    faces
}

/// The system font database's face of `family` whose style name is exactly
/// `style_name` ([`face_named`]), its named instances included
/// ([`named_faces_of`]); `None` where none has the name. The faces are
/// read from their files once per process ([`system_named_faces`]), as the
/// families Qt finds a face under are fontconfig's, which the database does
/// not record.
#[cfg(all(feature = "system-fonts", target_os = "linux", feature = "kde"))]
pub(crate) fn face_by_style_name(family: &str, style_name: &str) -> Option<NamedFace> {
    face_named(system_named_faces(), family, style_name).cloned()
}

/// Every face of the system font database with the names its file gives it
/// (`name` and `fvar` through ttf-parser, [`named_faces_in_db`]), read once
/// per process beside [`database`] and shared by every
/// [`face_by_style_name`] call.
#[cfg(all(feature = "system-fonts", target_os = "linux", feature = "kde"))]
fn system_named_faces() -> &'static [NamedFace] {
    static FACES: std::sync::OnceLock<Vec<NamedFace>> = std::sync::OnceLock::new();
    FACES.get_or_init(|| named_faces_in_db(database()))
}

/// Every face of `db` with its named instances ([`named_faces_in`]), in the
/// database's order.
#[cfg(all(feature = "system-fonts", target_os = "linux", feature = "kde"))]
fn named_faces_in_db(db: &fontdb::Database) -> Vec<NamedFace> {
    db.faces()
        .flat_map(|info| {
            db.with_face_data(info.id, |data, index| named_faces_in(info, data, index))
                .unwrap_or_default()
        })
        .collect()
}

/// [`named_faces_of`] for the face `info` of the font file `data` (the face
/// at `index` in it).
#[cfg(all(feature = "system-fonts", target_os = "linux", feature = "kde"))]
fn named_faces_in(info: &fontdb::FaceInfo, data: &[u8], index: u32) -> Vec<NamedFace> {
    let Ok(raw) = ttf_parser::RawFace::parse(data, index) else {
        return Vec::new();
    };
    let records: Vec<NameRecord> = raw
        .table(ttf_parser::Tag::from_bytes(b"name"))
        .and_then(ttf_parser::name::Table::parse)
        .map(|table| {
            (0..table.names.len())
                .filter_map(|i| table.names.get(i))
                .map(|name| {
                    let platform = match name.platform_id {
                        ttf_parser::PlatformId::Unicode => 0,
                        ttf_parser::PlatformId::Macintosh => 1,
                        ttf_parser::PlatformId::Iso => 2,
                        ttf_parser::PlatformId::Windows => 3,
                        ttf_parser::PlatformId::Custom => 4,
                    };
                    NameRecord {
                        platform,
                        encoding: name.encoding_id,
                        language: name.language_id,
                        name_id: name.name_id,
                        text: decode_name(platform, name.encoding_id, name.name),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let families: Vec<String> = info.families.iter().map(|(name, _)| name.clone()).collect();
    named_faces_of(
        &records,
        raw.table(ttf_parser::Tag::from_bytes(b"fvar")),
        &families,
        info.weight.0,
        style_of(info.style),
        info.stretch.to_number(),
    )
}

/// The face of one font file — a macOS system font's — selected by width,
/// style and weight under the family the file's first face records.
#[cfg(all(feature = "system-fonts", target_os = "macos"))]
fn face_in_file(path: &std::path::Path, weight: u16, style: FontStyle) -> Option<SystemFace> {
    let mut db = fontdb::Database::new();
    db.load_font_file(path).ok()?;
    let recorded = db.faces().next()?.families.first()?.0.clone();
    face_in(&db, &recorded, weight, style)
}

/// The family the platform draws in place of `family`, or `None` where the
/// platform has that family, gives no answer, or its fallback is not
/// implemented here.
///
/// On Linux and the other fontconfig platforms — Unix other than macOS, iOS
/// and Android — fontconfig is asked through its own `fc-match` tool, run as
/// `fc-match --format=%{family[0]} <pattern>`: `fc-match` parses the pattern
/// with `FcNameParse`, runs `FcConfigSubstitute` and `FcDefaultSubstitute`
/// on it and prints `FcFontMatch`'s best match (fontconfig 2.15.0
/// `fc-match/fc-match.c` lines 169, 188–189 and 218), which is the font
/// every native application of the system gets for that family, and
/// `%{family[0]}` is that match's first family name (`FcPatternFormat(3)`).
/// The pattern is `family` with the characters fontconfig's name syntax
/// reserves in a family — `\`, `-`, `:` and `,` — each preceded by a `\`
/// (fontconfig user's guide, "Font Names"). `None` when `fc-match` cannot be
/// run, fails, does not finish within 2 s, prints nothing, or prints a family
/// caselessly equal to `family`: the system has that family, and
/// [`system_face`] finds it by name. Each call starts a process, so call it
/// when a theme changes, not per frame; [`substitute_family_cached`] asks
/// once per family and keeps the answer for the process.
///
/// On macOS and Windows a family the system has no face of is drawn in the
/// system's own font, whatever the family: on macOS the system UI font, by
/// the family name Core Text gives it, which [`system_face`] finds (as it
/// finds the system monospaced font under "SF Mono", so neither system font
/// has a substitute there); on Windows, with feature `windows`, the message
/// font of `SPI_GETNONCLIENTMETRICS`. `None` where the system does not name
/// that font, on Windows without the feature, and on every other platform.
#[cfg(feature = "system-fonts")]
#[must_use]
pub fn substitute_family(family: &str) -> Option<String> {
    platform_substitute(family)
}

/// [`substitute_family`]'s answer for `family`, asked of the platform once
/// per family and kept for the process, so a caller may ask every frame.
///
/// The first call for a family runs [`substitute_family`] on the calling
/// thread: on Linux and the other fontconfig platforms one `fc-match`
/// process, about 12.5 ms measured on one Linux machine, with a 2 s timeout.
/// A thread asking for another family, or for one already answered, does not
/// wait for it. Two first callers for one family may both ask; the answer is
/// the same, and the last one is kept. A family installed after its first
/// ask keeps the answer that ask gave for the rest of the process.
#[cfg(feature = "system-fonts")]
#[must_use]
pub fn substitute_family_cached(family: &str) -> Option<String> {
    static ASKED: std::sync::OnceLock<AskedFamilies> = std::sync::OnceLock::new();
    asked_once(
        ASKED.get_or_init(AskedFamilies::default),
        family,
        substitute_family,
    )
}

/// Each family asked, with the platform's answer.
#[cfg(feature = "system-fonts")]
type AskedFamilies = std::sync::Mutex<std::collections::HashMap<String, Option<String>>>;

/// `ask`'s answer for `family`, kept in `asked`. The lock is held for the
/// look-up and the insert only, not across `ask`: the platform's ask starts
/// a process ([`substitute_family`]: `fc-match` on Linux and the other
/// fontconfig platforms, bounded by `SUBPROCESS_TIMEOUT`, 2 s,
/// `src/detect.rs:20`), and a thread building any other theme must not wait
/// for it. The 12.5 ms per ask the public docs state was measured by M6-03's
/// verifier with a logging `fc-match` shim first on `PATH` over the gpui
/// connector's release `timings` binary: two asks of about 12.5 ms in each
/// preset's first call that brings two new families
/// (docs/archive/todo_v0.7.0_code-review-findings.md, M6-03).
#[cfg(feature = "system-fonts")]
fn asked_once(
    asked: &AskedFamilies,
    family: &str,
    ask: impl FnOnce(&str) -> Option<String>,
) -> Option<String> {
    let lock = || {
        asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    };
    let kept = lock().get(family).cloned();
    if let Some(answer) = kept {
        return answer;
    }
    let answer = ask(family);
    lock().insert(family.to_owned(), answer.clone());
    answer
}

#[cfg(all(
    feature = "system-fonts",
    unix,
    not(target_os = "macos"),
    not(target_os = "ios"),
    not(target_os = "android")
))]
fn platform_substitute(family: &str) -> Option<String> {
    let printed = crate::detect::stdout_with_timeout(
        "fc-match",
        &["--format=%{family[0]}", &fontconfig_family(family)],
        crate::detect::SUBPROCESS_TIMEOUT,
    )?;
    let matched = printed.trim();
    if matched.is_empty() || unicase::UniCase::new(matched) == unicase::UniCase::new(family) {
        return None;
    }
    Some(matched.to_owned())
}

#[cfg(all(
    feature = "system-fonts",
    any(target_os = "macos", all(target_os = "windows", feature = "windows"))
))]
fn platform_substitute(family: &str) -> Option<String> {
    #[cfg(target_os = "macos")]
    let system = crate::macos::system_ui_font(false).map(|font| font.family);
    #[cfg(target_os = "windows")]
    let system = crate::windows::system_ui_font_family();
    let has = |family: &str| system_face(family, 400, FontStyle::Normal).is_some();
    system.filter(|system| !has(family) && has(system))
}

#[cfg(all(
    feature = "system-fonts",
    any(
        target_os = "ios",
        target_os = "android",
        all(target_os = "windows", not(feature = "windows")),
        not(any(unix, target_os = "windows"))
    )
))]
fn platform_substitute(_family: &str) -> Option<String> {
    None
}

/// `family` as a fontconfig pattern's family: "The '\\', '-', ':' and ','
/// characters in family names must be preceded by a '\\' character to avoid
/// having them misinterpreted" (fontconfig user's guide, "Font Names";
/// `FcNameParse` reads the families up to an unescaped `-`, `,` or `:`, and
/// takes the character after a `\` as it is, fontconfig 2.15.0
/// `src/fcname.c` lines 415–443 and 467).
#[cfg(any(
    all(
        feature = "system-fonts",
        unix,
        not(target_os = "macos"),
        not(target_os = "ios"),
        not(target_os = "android")
    ),
    all(feature = "kde", target_os = "linux")
))]
pub(crate) fn fontconfig_family(family: &str) -> String {
    let mut pattern = String::with_capacity(family.len());
    for c in family.chars() {
        if matches!(c, '\\' | '-' | ':' | ',') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;

    const N: FontStyle = FontStyle::Normal;
    const I: FontStyle = FontStyle::Italic;

    /// A `name` record of `platform`, `encoding`, `language` and `name_id`
    /// whose text is `text`.
    fn record(platform: u16, encoding: u16, language: u16, name_id: u16, text: &str) -> NameRecord {
        NameRecord {
            platform,
            encoding,
            language,
            name_id,
            text: Some(text.to_owned()),
        }
    }

    /// fontconfig's first `FC_STYLE` of `records`.
    fn fc_style_name(records: &[NameRecord], instance_name_id: Option<u16>) -> Option<String> {
        fc_style_names(records, instance_name_id).into_iter().next()
    }

    /// fontconfig's first `FC_STYLE`: the Microsoft platform first, there the
    /// WWS subfamily, else the typographic subfamily, else the subfamily, an
    /// English record first; a named instance by its own name id alone.
    #[test]
    fn the_style_name_is_fontconfig_s_first() {
        let mac = record(1, 0, 0, 2, "Mac Regular");
        // German's language id sorts before English's, so only the English-first rule puts
        // "Regular" before it.
        let german = record(3, 1, 0x0407, 2, "Standard");
        let english = record(3, 1, 0x0409, 2, "Regular");
        let typographic = record(3, 1, 0x0409, 17, "Light");
        let wws = record(3, 1, 0x0409, 22, "Light Narrow");
        let instance = record(3, 1, 0x0409, 256, " Bold \r\n");
        assert_eq!(
            fc_style_name(&[mac.clone(), german.clone(), english.clone()], None).as_deref(),
            Some("Regular")
        );
        assert_eq!(
            fc_style_name(&[english.clone(), typographic.clone()], None).as_deref(),
            Some("Light")
        );
        assert_eq!(
            fc_style_name(&[english.clone(), typographic, wws], None).as_deref(),
            Some("Light Narrow")
        );
        assert_eq!(
            fc_style_name(std::slice::from_ref(&mac), None).as_deref(),
            Some("Mac Regular")
        );
        assert_eq!(
            fc_style_name(&[english, instance.clone()], Some(256)).as_deref(),
            Some("Bold")
        );
        assert_eq!(fc_style_name(&[mac], Some(256)), None);
        let undecoded = NameRecord {
            text: None,
            ..german.clone()
        };
        assert_eq!(
            fc_style_name(&[undecoded, german], None).as_deref(),
            Some("Standard")
        );
    }

    /// Names in UTF-16BE where fontconfig reads them so, ASCII Mac Roman, and
    /// none in an encoding not decoded here.
    #[test]
    fn names_are_decoded_as_fontconfig_reads_them() {
        let utf16: Vec<u8> = "Light".encode_utf16().flat_map(u16::to_be_bytes).collect();
        assert_eq!(decode_name(3, 1, &utf16).as_deref(), Some("Light"));
        assert_eq!(decode_name(0, 3, &utf16).as_deref(), Some("Light"));
        assert_eq!(decode_name(3, 1, &utf16[1..]), None);
        assert_eq!(decode_name(1, 0, b"Light").as_deref(), Some("Light"));
        assert_eq!(decode_name(1, 0, &[0x4c, 0x8e]), None);
        assert_eq!(decode_name(3, 2, b"Light"), None);
    }

    /// An `fvar` table of the axes `(tag, default)` and the instances
    /// `(name id, coordinates)`, in the layout of the OpenType specification.
    fn fvar(axes: &[(&[u8; 4], f64)], instances: &[(u16, &[f64])]) -> Vec<u8> {
        let fixed = |value: f64| ((value * 65536.0) as i32).to_be_bytes();
        let axis_count = u16::try_from(axes.len()).unwrap();
        let instance_size = 4 + 4 * axis_count;
        let mut table = Vec::new();
        for value in [
            1,
            0,
            16,
            2,
            axis_count,
            20,
            u16::try_from(instances.len()).unwrap(),
            instance_size,
        ] {
            table.extend(u16::to_be_bytes(value));
        }
        for (tag, default) in axes {
            table.extend(*tag);
            table.extend(fixed(*default));
            table.extend(fixed(*default));
            table.extend(fixed(*default));
            table.extend([0, 0, 1, 0]);
        }
        for (name_id, coordinates) in instances {
            table.extend(name_id.to_be_bytes());
            table.extend([0, 0]);
            for value in *coordinates {
                table.extend(fixed(*value));
            }
        }
        table
    }

    /// A variable font's named instances are faces of their own, each by its
    /// name, with its weight and width scaled from the face's by the
    /// instance's `wght` and `wdth` over the defaults; the instance at the
    /// defaults is the face itself.
    #[test]
    fn a_named_instance_is_a_face_with_its_own_name_weight_and_width() {
        let records = [
            record(3, 1, 0x0409, 2, "Regular"),
            record(3, 1, 0x0409, 256, "Light"),
            record(3, 1, 0x0409, 257, "Regular"),
            record(3, 1, 0x0409, 258, "Bold Condensed"),
        ];
        let table = fvar(
            &[(b"wght", 400.0), (b"wdth", 100.0)],
            &[
                (256, &[300.0, 100.0]),
                (257, &[400.0, 100.0]),
                (258, &[700.0, 75.0]),
            ],
        );
        let families = ["Noto Sans".to_owned()];
        let faces = named_faces_of(&records, Some(&table), &families, 400, N, 5);
        let found: Vec<(&str, u16, u16)> = faces
            .iter()
            .map(|face| (face.style_name.as_str(), face.weight, face.width))
            .collect();
        assert_eq!(
            found,
            [
                ("Regular", 400, 5),
                ("Light", 300, 5),
                ("Bold Condensed", 700, 3)
            ]
        );
        assert_eq!(
            face_named(&faces, "noto sans", "Light").map(|face| face.weight),
            Some(300)
        );
        assert!(face_named(&faces, "Noto Sans", "light").is_none());
        assert_eq!(fvar_instances(&table[..20]), None);
    }

    /// A static face with legacy names, as Noto Sans Light's: fontconfig lists the families
    /// "Noto Sans", "Noto Sans Light" and the styles "Light", "Regular" (`fc-list -v`), and Qt
    /// registers the face as Noto Sans Light and as Noto Sans Light Regular, a face of its own
    /// (qfontconfigdatabase.cpp `populateFromPattern` at qtbase v6.11.0).
    #[test]
    fn a_legacy_family_with_its_own_style_is_a_face_of_its_own() {
        let records = [
            record(1, 0, 0, 1, "Noto Sans Light"),
            record(3, 1, 0x0409, 1, "Noto Sans Light"),
            record(3, 1, 0x0409, 2, "Regular"),
            record(3, 1, 0x0409, 16, "Noto Sans"),
            record(3, 1, 0x0409, 17, "Light"),
            record(1, 0, 0, 2, "Regular"),
        ];
        assert_eq!(
            fc_names(&records, &FC_FAMILY_NAME_IDS),
            [
                ("Noto Sans".to_owned(), "en"),
                ("Noto Sans Light".to_owned(), "en")
            ]
        );
        assert_eq!(fc_style_names(&records, None), ["Light", "Regular"]);
        let faces = named_faces_of(&records, None, &[], 300, N, 5);
        assert_eq!(faces.len(), 1);
        assert_eq!(faces[0].families, ["Noto Sans"]);
        assert_eq!(
            faces[0].own_names,
            [("Noto Sans Light".to_owned(), "Regular".to_owned())]
        );
        let weight = |family, style| face_named(&faces, family, style).map(|face| face.weight);
        assert_eq!(weight("Noto Sans", "Light"), Some(300));
        assert_eq!(weight("noto sans light", "Regular"), Some(300));
        assert_eq!(weight("Noto Sans Light", "Light"), None);
        assert_eq!(weight("Noto Sans", "Regular"), None);
    }

    /// A further family in another language, or with the first style at its place, is another
    /// name of the first family: the face is found under it by its first style.
    #[test]
    fn a_further_family_in_another_language_is_another_name() {
        let records = [
            record(3, 1, 0x0409, 1, "Sample"),
            record(3, 1, 0x0411, 1, "サンプル"),
            record(3, 1, 0x0409, 2, "Bold"),
        ];
        let faces = named_faces_of(&records, None, &[], 700, N, 5);
        assert_eq!(faces[0].families, ["Sample", "サンプル"]);
        assert!(faces[0].own_names.is_empty());
        assert!(face_named(&faces, "サンプル", "Bold").is_some());
        assert_eq!(fc_languages::fc_language(3, 0x0411), "ja");
        assert_eq!(fc_languages::fc_language(3, 0x0809), "en");
        assert_eq!(fc_languages::fc_language(0, 0), "und");
        assert_eq!(fc_languages::fc_language(3, 0x7777), "und");
        // A name that differs from one listed only in spaces and case is not listed again.
        let records = [
            record(3, 1, 0x0409, 16, "Sample Sans"),
            record(3, 1, 0x0409, 1, "samplesans"),
        ];
        assert_eq!(fc_names(&records, &FC_FAMILY_NAME_IDS).len(), 1);
    }
    const O: FontStyle = FontStyle::Oblique;

    fn face(
        families: &'static [&'static str],
        width: u16,
        style: FontStyle,
        weight: u16,
    ) -> FaceTraits<'static> {
        FaceTraits {
            families,
            width,
            style,
            weight,
        }
    }

    /// CSS Fonts Level 4 §5.1: names match case-insensitively by Unicode
    /// default caseless matching; a family with no face is `None`, never
    /// another family.
    #[test]
    fn the_family_is_matched_caselessly_and_never_substituted() {
        let faces = [face(&["Inter"], 5, N, 400), face(&["Roboto"], 5, N, 400)];
        assert_eq!(select_face(&faces, "inter", 400, N), Some(0));
        assert_eq!(select_face(&faces, "INTER", 400, N), Some(0));
        assert_eq!(select_face(&faces, "Helvetica", 400, N), None);
        assert_eq!(select_face(&[], "Inter", 400, N), None);
    }

    /// Any of the names a face records matches, not only the first.
    #[test]
    fn any_recorded_family_name_matches() {
        let faces = [face(&["Segoe UI", "Segoe UI Regular"], 5, N, 400)];
        assert_eq!(select_face(&faces, "segoe ui regular", 400, N), Some(0));
    }

    /// §5.2 `font-width`, with the model's normal width `5`: normal first,
    /// then narrower widths descending, then wider ascending.
    #[test]
    fn width_prefers_normal_then_narrower_descending_then_wider_ascending() {
        let normal = [
            face(&["F"], 3, N, 400),
            face(&["F"], 7, N, 400),
            face(&["F"], 5, N, 400),
        ];
        assert_eq!(select_face(&normal, "F", 400, N), Some(2));
        let narrow = [
            face(&["F"], 2, N, 400),
            face(&["F"], 7, N, 400),
            face(&["F"], 3, N, 400),
        ];
        assert_eq!(select_face(&narrow, "F", 400, N), Some(2));
        let wide = [face(&["F"], 8, N, 400), face(&["F"], 6, N, 400)];
        assert_eq!(select_face(&wide, "F", 400, N), Some(1));
    }

    /// §5.2 `font-style`: italic → italic, oblique, normal; oblique →
    /// oblique, italic, normal; normal → normal, oblique, italic.
    #[test]
    fn style_falls_back_in_the_css_order() {
        let no_italic = [face(&["F"], 5, N, 400), face(&["F"], 5, O, 400)];
        assert_eq!(select_face(&no_italic, "F", 400, I), Some(1));
        let no_oblique = [face(&["F"], 5, N, 400), face(&["F"], 5, I, 400)];
        assert_eq!(select_face(&no_oblique, "F", 400, O), Some(1));
        let no_normal = [face(&["F"], 5, I, 400), face(&["F"], 5, O, 400)];
        assert_eq!(select_face(&no_normal, "F", 400, N), Some(1));
        let exact = [face(&["F"], 5, O, 400), face(&["F"], 5, I, 400)];
        assert_eq!(select_face(&exact, "F", 400, I), Some(1));
    }

    /// §5.2 `font-weight`, desired weight inclusively between 400 and 500:
    /// weights at or above the target ascending up to and including 500,
    /// then below descending, then above 500 ascending. Level 4 picks 450
    /// for 400 from {300, 450}, where fontdb's Level 3 rule picks 300
    /// (fontdb 0.23.0 `src/lib.rs` lines 1207–1208).
    #[test]
    fn weight_between_400_and_500_climbs_to_500_first() {
        let faces = [face(&["F"], 5, N, 300), face(&["F"], 5, N, 450)];
        assert_eq!(select_face(&faces, "F", 400, N), Some(1));
        let faces = [face(&["F"], 5, N, 600), face(&["F"], 5, N, 300)];
        assert_eq!(select_face(&faces, "F", 400, N), Some(1));
        let faces = [face(&["F"], 5, N, 400), face(&["F"], 5, N, 500)];
        assert_eq!(select_face(&faces, "F", 450, N), Some(1));
        let faces = [face(&["F"], 5, N, 700), face(&["F"], 5, N, 400)];
        assert_eq!(select_face(&faces, "F", 500, N), Some(1));
    }

    /// Desired weight below 400: at or below the target descending, then
    /// above ascending.
    #[test]
    fn weight_below_400_descends_first() {
        let faces = [face(&["F"], 5, N, 350), face(&["F"], 5, N, 200)];
        assert_eq!(select_face(&faces, "F", 300, N), Some(1));
        let faces = [face(&["F"], 5, N, 700), face(&["F"], 5, N, 350)];
        assert_eq!(select_face(&faces, "F", 300, N), Some(1));
    }

    /// Desired weight above 500: at or above the target ascending, then
    /// below descending.
    #[test]
    fn weight_above_500_ascends_first() {
        let faces = [face(&["F"], 5, N, 600), face(&["F"], 5, N, 800)];
        assert_eq!(select_face(&faces, "F", 700, N), Some(1));
        let faces = [face(&["F"], 5, N, 500), face(&["F"], 5, N, 600)];
        assert_eq!(select_face(&faces, "F", 700, N), Some(1));
    }

    /// The three steps narrow in order, and a tie keeps the first face.
    #[test]
    fn width_outranks_style_which_outranks_weight() {
        let faces = [
            face(&["F"], 3, N, 400),
            face(&["F"], 5, I, 700),
            face(&["F"], 5, I, 400),
        ];
        assert_eq!(select_face(&faces, "F", 400, N), Some(2));
        let tie = [face(&["F"], 5, N, 400), face(&["F"], 5, N, 400)];
        assert_eq!(select_face(&tie, "F", 400, N), Some(0));
    }

    /// §5.2 `font-width`, desired width at or below normal: the desired
    /// width, then narrower widths descending, then wider ascending.
    #[test]
    fn a_narrow_width_looks_narrower_first_then_wider() {
        let faces = [
            face(&["F"], 5, N, 400),
            face(&["F"], 3, N, 400),
            face(&["F"], 1, N, 400),
        ];
        assert_eq!(select_face_with_width(&faces, "F", 400, N, 3), Some(1));
        assert_eq!(select_face_with_width(&faces, "F", 400, N, 4), Some(1));
        let wider_only = [face(&["F"], 7, N, 400), face(&["F"], 5, N, 400)];
        assert_eq!(select_face_with_width(&wider_only, "F", 400, N, 3), Some(1));
        let narrower_or_wider = [face(&["F"], 5, N, 400), face(&["F"], 2, N, 400)];
        assert_eq!(
            select_face_with_width(&narrower_or_wider, "F", 400, N, 4),
            Some(1)
        );
    }

    /// §5.2 `font-width`, desired width above normal: the desired width,
    /// then wider widths ascending, then narrower descending.
    #[test]
    fn a_wide_width_looks_wider_first_then_narrower() {
        let faces = [
            face(&["F"], 9, N, 400),
            face(&["F"], 5, N, 400),
            face(&["F"], 7, N, 400),
        ];
        assert_eq!(select_face_with_width(&faces, "F", 400, N, 7), Some(2));
        assert_eq!(select_face_with_width(&faces, "F", 400, N, 6), Some(2));
        let narrower_only = [face(&["F"], 3, N, 400), face(&["F"], 5, N, 400)];
        assert_eq!(
            select_face_with_width(&narrower_only, "F", 400, N, 7),
            Some(1)
        );
        let wider_or_narrower = [face(&["F"], 6, N, 400), face(&["F"], 9, N, 400)];
        assert_eq!(
            select_face_with_width(&wider_or_narrower, "F", 400, N, 8),
            Some(1)
        );
    }

    /// The width step narrows before style and weight, as in `select_face`.
    #[test]
    fn a_desired_width_outranks_style_and_weight() {
        let faces = [
            face(&["F"], 5, N, 400),
            face(&["F"], 3, I, 700),
            face(&["F"], 3, I, 400),
        ];
        assert_eq!(select_face_with_width(&faces, "F", 400, N, 3), Some(2));
        assert_eq!(select_face_with_width(&faces, "Other", 400, N, 3), None);
    }

    /// At the normal width the width-aware matcher picks what `select_face`
    /// picks, on the inputs of the tests above.
    #[test]
    fn at_normal_width_both_matchers_agree() {
        let normal = |weight| face(&["F"], 5, N, weight);
        let sets: Vec<Vec<FaceTraits<'static>>> = vec![
            vec![face(&["Inter"], 5, N, 400), face(&["Roboto"], 5, N, 400)],
            vec![],
            vec![face(&["Segoe UI", "Segoe UI Regular"], 5, N, 400)],
            vec![
                face(&["F"], 3, N, 400),
                face(&["F"], 7, N, 400),
                face(&["F"], 5, N, 400),
            ],
            vec![
                face(&["F"], 2, N, 400),
                face(&["F"], 7, N, 400),
                face(&["F"], 3, N, 400),
            ],
            vec![face(&["F"], 8, N, 400), face(&["F"], 6, N, 400)],
            vec![face(&["F"], 5, N, 400), face(&["F"], 5, O, 400)],
            vec![face(&["F"], 5, N, 400), face(&["F"], 5, I, 400)],
            vec![face(&["F"], 5, I, 400), face(&["F"], 5, O, 400)],
            vec![face(&["F"], 5, O, 400), face(&["F"], 5, I, 400)],
            vec![normal(300), normal(450)],
            vec![normal(600), normal(300)],
            vec![normal(400), normal(500)],
            vec![normal(700), normal(400)],
            vec![normal(350), normal(200)],
            vec![normal(700), normal(350)],
            vec![normal(600), normal(800)],
            vec![normal(500), normal(600)],
            vec![
                face(&["F"], 3, N, 400),
                face(&["F"], 5, I, 700),
                face(&["F"], 5, I, 400),
            ],
            vec![normal(400), normal(400)],
        ];
        let families = ["inter", "INTER", "Helvetica", "segoe ui regular", "F"];
        for faces in &sets {
            for family in families {
                for weight in [300, 400, 450, 500, 700] {
                    for style in [N, I, O] {
                        assert_eq!(
                            select_face_with_width(faces, family, weight, style, 5),
                            select_face(faces, family, weight, style),
                            "{family} {weight} {style:?}"
                        );
                    }
                }
            }
        }
    }

    /// The macOS system UI font's documented name, caselessly, and nothing
    /// else (`docs/platform-facts.md:63-71`).
    #[test]
    fn the_macos_system_ui_family_is_sf_pro_caselessly() {
        assert!(is_macos_system_ui_family("SF Pro"));
        assert!(is_macos_system_ui_family("sf pro"));
        assert!(!is_macos_system_ui_family("SF Mono"));
        assert!(!is_macos_system_ui_family("SF Pro Text"));
        assert!(!is_macos_system_ui_family("Inter"));
    }

    /// The macOS system monospaced font's stated name, caselessly, and
    /// nothing else (`docs/platform-facts.md:65`).
    #[test]
    fn the_macos_system_mono_family_is_sf_mono_caselessly() {
        assert!(is_macos_system_mono_family("SF Mono"));
        assert!(is_macos_system_mono_family("sf mono"));
        assert!(!is_macos_system_mono_family("SF Pro"));
        assert!(!is_macos_system_mono_family("SF Mono Text"));
        assert!(!is_macos_system_mono_family("Menlo"));
    }

    /// fontconfig's name-syntax specials in a family — `\`, `-`, `:` and `,` —
    /// are each preceded by a `\`; every other character, a space included,
    /// is kept as it is (fontconfig user's guide, "Font Names").
    #[cfg(all(
        feature = "system-fonts",
        unix,
        not(target_os = "macos"),
        not(target_os = "ios"),
        not(target_os = "android")
    ))]
    #[test]
    fn a_fontconfig_family_escapes_the_name_syntax_specials() {
        assert_eq!(fontconfig_family("JetBrains Mono"), "JetBrains Mono");
        assert_eq!(fontconfig_family("sans-serif"), r"sans\-serif");
        assert_eq!(fontconfig_family(r"a\b:c,d-e"), r"a\\b\:c\,d\-e");
        assert_eq!(fontconfig_family(r"\\"), r"\\\\");
        assert_eq!(fontconfig_family(""), "");
        assert_eq!(
            fontconfig_family("Noto Sans CJK 日本"),
            "Noto Sans CJK 日本"
        );
    }

    /// M6-03: the platform's ask runs a subprocess (`fc-match` on Linux,
    /// with a 2 s timeout), so a look-up of a cached family, and the ask for
    /// another one, must not wait for an ask in flight. The first asker
    /// blocks until the test releases it; the other two must finish first.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn a_family_ask_in_flight_blocks_no_other_look_up() {
        use std::sync::mpsc;
        use std::time::Duration;
        const GENEROUS: Duration = Duration::from_secs(10);

        let asked = std::sync::Arc::new(AskedFamilies::default());
        asked
            .lock()
            .unwrap()
            .insert("Cached".to_owned(), Some("Cached substitute".to_owned()));

        let (started_tx, started) = mpsc::channel();
        let (release, release_rx) = mpsc::channel::<()>();
        let first = std::thread::spawn({
            let asked = asked.clone();
            move || {
                asked_once(&asked, "First", |_| {
                    let _ = started_tx.send(());
                    let _ = release_rx.recv();
                    Some("First substitute".to_owned())
                })
            }
        });
        started
            .recv_timeout(GENEROUS)
            .expect("the first ask never started");

        let (done_tx, done) = mpsc::channel();
        let others = std::thread::spawn({
            let asked = asked.clone();
            move || {
                let cached = asked_once(&asked, "Cached", |_| Some("asked again".to_owned()));
                let _ = done_tx.send(("Cached", cached));
                let second = asked_once(&asked, "Second", |_| Some("Second substitute".to_owned()));
                let _ = done_tx.send(("Second", second));
            }
        });
        let while_in_flight: Vec<_> = (0..2)
            .map_while(|_| done.recv_timeout(GENEROUS).ok())
            .collect();

        release.send(()).unwrap();
        assert_eq!(first.join().unwrap().as_deref(), Some("First substitute"));
        others.join().unwrap();
        assert_eq!(
            while_in_flight,
            [
                ("Cached", Some("Cached substitute".to_owned())),
                ("Second", Some("Second substitute".to_owned())),
            ],
            "a look-up waited for another family's ask"
        );
        assert_eq!(
            asked_once(&asked, "First", |_| None).as_deref(),
            Some("First substitute"),
            "the first ask's answer is kept"
        );
    }

    #[cfg(feature = "system-fonts")]
    mod system {
        use super::super::*;

        /// A family no system has is drawn in a family the system has, so its
        /// substitute is itself `None`: fontconfig's best match, and on macOS
        /// and, with feature `windows`, on Windows the system's own font. On
        /// a fontconfig platform where `fc-match` cannot be run, on Windows
        /// without the feature, and on every other platform, there is no
        /// substitute.
        #[test]
        fn a_missing_family_has_a_substitute_the_system_has() {
            let missing = format!("native-theme-no-such-family-{}", std::process::id());
            let substitute = substitute_family(&missing);
            let fontconfig_platform = cfg!(all(
                unix,
                not(target_os = "macos"),
                not(target_os = "ios"),
                not(target_os = "android")
            ));
            let fc_match_runs = std::process::Command::new("fc-match")
                .arg("--version")
                .output()
                .is_ok_and(|output| output.status.success());
            let system_names_one = cfg!(any(
                target_os = "macos",
                all(target_os = "windows", feature = "windows")
            ));
            if !(system_names_one || fontconfig_platform && fc_match_runs) {
                println!(
                    "a_missing_family_has_a_substitute_the_system_has: no substitute asked of \
                     this system, substitute {substitute:?}"
                );
                assert_eq!(substitute, None);
                return;
            }
            let substitute = substitute.expect("the system names a substitute");
            assert!(
                system_face(&substitute, 400, FontStyle::Normal).is_some(),
                "the substitute {substitute:?} has a system face"
            );
            assert_eq!(substitute_family(&substitute), None);
        }

        /// "SF Mono", the macOS presets' family for code, is drawn on macOS in
        /// the system's monospaced font, which it names (backlog 5520), as is
        /// the family AppKit gives that font, which the reader states, upright
        /// and italic; and on Windows in the system's font as any family that
        /// is not there, where no font of that name is installed.
        #[cfg(any(target_os = "macos", all(target_os = "windows", feature = "windows")))]
        #[test]
        fn sf_mono_is_drawn_in_a_system_font() {
            #[cfg(target_os = "macos")]
            {
                println!("fontdb's system faces and those named Mono:");
                for info in database().faces() {
                    let of_the_system = info
                        .families
                        .iter()
                        .any(|(name, _)| name.starts_with('.') || name.contains("Mono"));
                    if of_the_system {
                        let file = match &info.source {
                            fontdb::Source::File(path) | fontdb::Source::SharedFile(path, _) => {
                                Some(path)
                            }
                            fontdb::Source::Binary(_) => None,
                        };
                        let names: Vec<&str> = info
                            .families
                            .iter()
                            .map(|(name, _)| name.as_str())
                            .collect();
                        println!(
                            "  {names:?} {:?} {} monospaced {}: {file:?}",
                            info.style, info.weight.0, info.monospaced
                        );
                    }
                }
                let ui = crate::macos::system_ui_font(false).map(|font| (font.family, font.path));
                println!("Core Text's system UI font: {ui:?}");
                for family in ["SF Mono", MACOS_SYSTEM_MONO_FAMILY] {
                    for style in [FontStyle::Normal, FontStyle::Italic] {
                        let face = system_face(family, 400, style);
                        let substitute = substitute_family(family);
                        println!(
                            "{family} {style:?}: face {:?}, substitute {substitute:?}",
                            face.as_ref()
                                .map(|face| (&face.family, face.weight, face.style))
                        );
                        let face = face.expect("the database holds the system's monospaced font");
                        assert_eq!(substitute, None);
                        assert_eq!(face.family.as_ref(), MACOS_SYSTEM_MONO_RECORDED);
                        assert_eq!(face.style, style);
                        let parsed = ttf_parser::Face::parse(&face.data, face.index)
                            .expect("the system's monospaced font parses");
                        let weights = parsed
                            .variation_axes()
                            .into_iter()
                            .find(|axis| axis.tag == ttf_parser::Tag::from_bytes(b"wght"))
                            .map(|axis| axis.min_value..=axis.max_value);
                        println!("  its wght axis: {weights:?}");
                        assert!(
                            face.weight == 400 || weights.is_some_and(|it| it.contains(&400.0)),
                            "the face is drawn at the weight asked for"
                        );
                        let advance = |c| {
                            parsed
                                .glyph_index(c)
                                .and_then(|glyph| parsed.glyph_hor_advance(glyph))
                        };
                        assert!(advance('i').is_some());
                        assert_eq!(advance('i'), advance('M'), "{:?}", face.family);
                    }
                }
            }
            #[cfg(target_os = "windows")]
            {
                let face = system_face("SF Mono", 400, FontStyle::Normal);
                let substitute = substitute_family("SF Mono");
                println!(
                    "SF Mono: face {:?}, substitute {substitute:?}",
                    face.as_ref().map(|face| &face.family)
                );
                assert_eq!(face.is_none(), substitute.is_some());
            }
        }

        /// Never substituted: a family no system has is `None`.
        #[test]
        fn a_family_no_system_has_is_none() {
            assert_eq!(
                system_face("native-theme-no-such-family-7f3c1a", 400, FontStyle::Normal),
                None
            );
        }

        /// A name that differs only in case matches, and the face reports
        /// the family as fontdb records it, not as asked. The family is
        /// taken from the loaded database itself, so the clause holds on
        /// every runner that has a font with a lower-case letter in its
        /// family name; a runner with none fails here, and says so.
        #[test]
        fn a_family_matches_caselessly_and_reports_its_recorded_name() {
            let db = database();
            let (recorded, weight, style) = db
                .faces()
                .find_map(|info| {
                    let (name, _) = info.families.first()?;
                    name.chars()
                        .any(char::is_lowercase)
                        .then(|| (name.clone(), info.weight.0, style_of(info.style)))
                })
                .expect("the font database holds a face whose family has a lower-case letter");
            let asked = recorded.to_uppercase();
            assert_ne!(asked, recorded);
            let face = system_face(&asked, weight, style)
                .expect("the upper-cased family name finds the face");
            assert_ne!(
                face.family.as_ref(),
                asked.as_str(),
                "not the spelling asked for"
            );
            let recorded_by_a_face_of_that_family = db.faces().any(|info| {
                info.families
                    .first()
                    .is_some_and(|(first, _)| **first == *face.family)
                    && info.families.iter().any(|(name, _)| {
                        unicase::UniCase::new(name.as_str())
                            == unicase::UniCase::new(recorded.as_str())
                    })
            });
            assert!(
                recorded_by_a_face_of_that_family,
                "the family fontdb records for the face"
            );
        }

        /// A face fontconfig lists under a further family with a style of its own is found by
        /// that pair, as Qt registers it (Noto Sans Light: the family "Noto Sans Light", the
        /// style "Regular"). The face is the fixture Fira Mono Medium (SIL Open Font License
        /// 1.1, `tests/fixtures/fonts/FiraMono-LICENSE`), whose Windows names are the family
        /// "Fira Mono" with the style "Medium" and "Fira Mono Medium" with "Regular", in a
        /// database of its own, so the test does not depend on the system's fonts.
        #[cfg(all(target_os = "linux", feature = "kde"))]
        #[test]
        fn a_face_is_found_by_a_further_family_and_its_own_style() {
            let mut db = fontdb::Database::new();
            let loaded = db.load_font_file(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/fixtures/fonts/FiraMono-Medium.ttf"),
            );
            assert!(loaded.is_ok(), "{loaded:?}");
            let faces = named_faces_in_db(&db);
            let named = faces.iter().find(|face| !face.own_names.is_empty());
            let pair = named.and_then(|face| face.own_names.first());
            assert_eq!(
                pair.map(|(family, style)| (family.as_str(), style.as_str())),
                Some(("Fira Mono Medium", "Regular"))
            );
            assert_eq!(
                named.map(|face| face.families.iter().any(|f| f == "Fira Mono Medium")),
                Some(false)
            );
            let found = face_named(&faces, "Fira Mono Medium", "Regular");
            assert_eq!(
                found.map(|face| (&face.own_names, face.weight)),
                named.map(|face| (&face.own_names, face.weight))
            );
        }

        /// Two calls with the same arguments return the same face.
        #[test]
        fn the_same_query_gives_the_same_face() {
            let info = database()
                .faces()
                .next()
                .expect("the font database holds a face");
            let (name, _) = info.families.first().expect("a face records a family");
            let a = system_face(name, info.weight.0, style_of(info.style));
            let b = system_face(name, info.weight.0, style_of(info.style));
            assert!(a.is_some());
            assert_eq!(a, b);
        }

        /// The file route: "SF Pro" and Core Text's family name both give
        /// the face whose family is the first family the Core Text file's
        /// first face records. The repository holds no font file a unit test
        /// could load in the Core Text file's place, so this is the route's
        /// only check; the screenshot workflow (`.github/workflows/screenshots.yml`)
        /// runs the egui connector's `system_faces_resolve` on the macOS
        /// runner too.
        #[cfg(target_os = "macos")]
        #[test]
        fn the_macos_system_ui_font_is_found_by_its_file() {
            let ui = crate::macos::system_ui_font(false)
                .expect("Core Text names the system UI font's file");
            let expected = {
                let mut db = fontdb::Database::new();
                db.load_font_file(&ui.path)
                    .expect("the system UI font's file loads");
                db.faces()
                    .next()
                    .and_then(|face| face.families.first().map(|(name, _)| name.clone()))
                    .expect("the file records a family")
            };
            for asked in ["SF Pro", ui.family.as_str()] {
                let face = system_face(asked, 400, FontStyle::Normal)
                    .unwrap_or_else(|| panic!("{asked} resolves through Core Text"));
                assert_eq!(face.family.as_ref(), expected.as_str());
            }
        }
    }
}
