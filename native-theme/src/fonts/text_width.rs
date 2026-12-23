//! The widths KDE's Qt gives a text, computed from a shaped text and the face it is drawn in
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md`): its bounding width,
//! `QFontMetrics::boundingRect(text).width()` (K251; measured on Qt 6.12.1 against 21 600
//! strings in Noto Sans and 25 002 in Fira Mono), its natural width,
//! `QFontMetrics::size(Qt::TextShowMnemonic, text).width()` (K257; 64 692 widths in Noto Sans and
//! 8 100 in Fira Mono), and the space's advance, `QFontMetrics::horizontalAdvance(u' ')` (K258).
//! Both widths were also measured in Adwaita Sans, a face with variation axes, at its default
//! instance (M45, K323: [`TextWidthFace::at_default_instance`]).
//!
//! All lengths are integers in 1/64 px (26.6 fixed point), each step rounded as FreeType and
//! HarfBuzz round it.

mod autofit;
mod glyf;
mod gsub;

use std::borrow::Cow;
use std::fmt;
use std::ops::Range;
use std::sync::{Arc, OnceLock};

use ttf_parser::{Face, GlyphId, Tag};
use unicode_general_category::{GeneralCategory, get_general_category};

use crate::FontStyle;
use autofit::Coverage;
use glyf::{Load, Outlines};

/// One 26.6 pixel.
const PIXEL: i64 = 64;
/// Half a 26.6 pixel, added before a division by [`PIXEL`] rounds halves up.
const HALF_PIXEL: i64 = 32;
/// One in 16.16 fixed point.
const FIXED_ONE: i64 = 65_536;
/// Half of [`FIXED_ONE`], added before a division by it rounds halves up.
const FIXED_HALF: i64 = 32_768;
/// What FreeType's linear advance (16.16) is cut by to 26.6.
const LINEAR_TO_26_6: i64 = 1_024;
/// The steps Qt rounds a pixel size to before it rounds it to a whole pixel: hundredths
/// (K251, measured: 12.4951 px is 13, 12.4949 px 12).
const PIXEL_SIZE_STEPS: f64 = 100.0;

/// One glyph of a shaped text as the shaper gives it, in the face's font units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShapedGlyph {
    /// The glyph's id in the face.
    pub glyph_id: u16,
    /// The pen's move after the glyph: the face's own advance plus the shaper's adjustment
    /// (kerning); `0` for a mark the shaper sets on the glyph before it.
    pub x_advance: i32,
    /// The shaper's horizontal placement of the glyph off its pen.
    pub x_offset: i32,
}

/// The units per em of the face at `index` in `face` (its `head` table), to bring a shaper's
/// positions in ems to the font units [`ShapedGlyph`] takes; `None` for a face that does not
/// parse.
#[must_use]
pub fn units_per_em(face: &[u8], index: u32) -> Option<u16> {
    Face::parse(face, index)
        .ok()
        .map(|face| face.units_per_em())
}

/// The width of a shaped text as KDE's Qt gives it, `QFontMetrics::boundingRect(text).width()`,
/// in whole pixels (K251).
///
/// `glyphs` is the text as the shaper laid it out in the face at `index` in `face`, in visual
/// order, in font units; `size_px` the font's pixel size, rounded here as Qt rounds it, to
/// hundredths and then to a whole pixel (a size in points is `pt * dpi / 72`, 10 pt at 96 dpi
/// 13 px); `scale` the device-pixel ratio the text is drawn at, which decides how FreeType
/// loads the outlines (below).
///
/// The rule: the pens are kept in 1/64 px, each glyph's advance its own advance scaled as
/// FreeType scales it (its linear advance, cut to 1/64 px) plus the shaper's adjustment scaled
/// and rounded as HarfBuzz does under Qt. Each glyph with an advance counts as a box in whole
/// pixels, its outline's control box (over all its points, on and off the curve) scaled and
/// widened outwards to whole pixels; a glyph without an outline, a space, as a box of no width
/// at its pen; a glyph without an advance, a mark, not at all. The text's left end is the least
/// of each glyph's pen plus its offset plus its box's left edge, its right end the greatest of
/// each glyph's pen plus its offset, rounded up to a whole pixel, plus its box's right edge,
/// and not less than `0`; the width is the right end less the left end, rounded to a whole
/// pixel, halves up. So it is neither the text's ink nor its advance, and comes out up to a few
/// pixels off either.
///
/// How the outline is scaled follows the hinting Qt asks of FreeType. At a `scale` of exactly
/// `1` Qt takes the desktop's hinting, which on KDE is light, and FreeType hints light through
/// its auto-hinter: it loads the outline in font units, puts a composite's components together
/// there, and scales each point. At any other ratio Qt asks for no hinting whatever the desktop
/// says, and FreeType scales each component's points as it reads them and adds the component's
/// offset scaled on its own, so a composite's box can come out a pixel apart from the first
/// way's (both measured: Fira Mono's composites at 11, 13 and 18 px and scales 1, 1.25 and 2).
/// Light hinting moves no point sideways for the glyphs the auto-hinter files under a script
/// it hints as Latin (Latin, Greek, Cyrillic, among others); where it files a glyph under
/// another (symbols such as arrows and box drawing, which no script's characters reach and it
/// hints as CJK, and the Indic scripts it hints so), it may, and the box is then not this
/// rule's. So at a `scale` of `1` a text is refused that holds a glyph with an advance the
/// auto-hinter does not file under a Latin script for certain, filing the face's glyphs as
/// FreeType 2.15.0 does with HarfBuzz in it: by the characters of each script that the face's
/// Unicode charmap maps, then by the substitutions of each script's `GSUB` lookups, then the
/// rest as CJK (measured: FreeType's own filing of every glyph of Fira Mono and Noto Sans). A
/// glyph whose filing would take more than this reads (one only a substitution in a context
/// reaches, a `GSUB` that does not read or that varies its features, a charmap subtable this
/// cannot read where FreeType might take it) counts as not Latin. Under full hinting Qt also
/// rounds each advance and adjustment to a whole pixel, which this rule does not (K251, tried
/// on one font only).
///
/// Two adjustments the shaper made to one glyph's advance come here as one sum, rounded once,
/// where HarfBuzz rounds each: at most 1/64 px apart, and met in none of the measured texts.
///
/// The text is taken as one item: Qt boxes a text item by item, and a text it splits into
/// several (of more than one script, or holding a run of another direction) is
/// [`qt_bounding_width_items`]'s, whose rule this is for one item. A text holding a bidi control
/// is such a text: Qt lays out U+200F as an item of its own, the space glyph at no advance, and
/// the characters after it in another, so that "a", U+200F, "b" in Noto Sans Regular is 13, 14
/// and 20 px wide at 12, 13 and 18 px, which the three items give and one item does not (M45,
/// K323); other bidi controls than U+200F and U+200E were not measured.
///
/// `None` where the rule cannot be followed: a face that does not parse, whose table
/// directory's tags do not rise strictly (FreeType and the reader here could find different
/// tables in it), has no `glyf` and `loca` tables (an outline the measurement did not cover: in
/// Source Han Sans CN, a CFF face, the rule misses Qt's width by 1 px in 6 of 15, K323), or
/// has variation axes (`fvar`: FreeType's varied outlines and advances are rounded in steps this
/// does not follow, and whether it reads a face as varied at all depends on how Qt opens it; a
/// face drawn at its default instance is [`TextWidthFace::at_default_instance`]'s); a size that
/// does not round to a positive number of pixels FreeType can hold (an `FT_UShort`) or a `scale`
/// that is not a positive number; a glyph `0` (`.notdef`, a character
/// the face lacks) or an id beyond the face's glyphs; a glyph with an advance whose advance is
/// not in `hmtx`, whose outline FreeType would read differently or refuse (a `loca` entry
/// missing, running backwards or past `glyf`'s end; glyph data that does not read; a component
/// past the face's glyphs or inside itself, or nested more than 100 deep; more points or
/// contours than FreeType holds; more than 65,535 component records read for one glyph; a
/// scaled component whose offset is scaled with it, `SCALED_COMPONENT_OFFSET`, whose arithmetic
/// is not followed), or a composite that takes another glyph's advance (`USE_MY_METRICS`) of
/// another length than its own, or with an outline whose `hmtx` left side bearing, or that of
/// the glyph whose advance it takes, is not the `xMin` its `glyf` header states (FreeType moves
/// the outline by the difference, `tt_loader_set_pp`), a glyph whose advance it takes that has
/// no contour having a bearing other than 0 (FreeType takes the box of such a glyph as 0,
/// whatever its header states); at a `scale` of `1`, a glyph with an advance not hinted as
/// Latin (above); a sum beyond `i64` or a width beyond `u32`.
///
/// This reads the face anew on each call, and at a `scale` of `1` files its glyphs anew: a
/// caller measuring more than one text in a face keeps a [`TextWidthFace`] for it, which reads
/// and files them once.
#[must_use]
pub fn qt_bounding_width(
    face: &[u8],
    index: u32,
    size_px: f32,
    scale: f32,
    glyphs: impl IntoIterator<Item = ShapedGlyph>,
) -> Option<u32> {
    TextWidthFace::new(face, index)?.qt_bounding_width(size_px, scale, glyphs)
}

/// The width of a shaped text KDE's Qt lays out as several items,
/// `QFontMetrics::boundingRect(text).width()`, in whole pixels (K251, K323; M45).
///
/// Qt boxes a text item by item: each item's own width is [`qt_bounding_width`]'s rule on its
/// glyphs alone, its pens counted from its start (the pen of its first glyph) and rounded up to
/// a whole pixel from there, its right end less its left end, not rounded; the text's width is
/// the greatest of each item's start plus its own width, rounded to a whole pixel, halves up
/// (measured: Qt's float rect, `QFontMetricsF::boundingRect`, exactly that for 42 texts of
/// Latin, Greek and Cyrillic in Noto Sans Regular, Bold and Italic at 12, 13 and 18 px, 378 of
/// 378 at each of scales 1 and 1.25, from Qt's own pens and glyph boxes; "Echo Ελλάδα" is 77 px
/// at 13 px where one item gives 76, and 67 in Italic at 12 px where one item gives 68). The
/// greatest, not the last item's: in 10 of those widths at each scale an earlier item reaches
/// further.
///
/// `items` are the text's items in visual order, each its glyphs as the shaper laid them out in
/// the face at `index` in `face`, in visual order, in font units; `size_px` and `scale` as for
/// [`qt_bounding_width`]. [`qt_text_items`] gives the items of a text where Qt's split was
/// measured, and `None` elsewhere. The caller shapes each item alone, as Qt does, so that no
/// kerning pair spans two items, and gives U+200F and U+200E the space glyph at no advance, as
/// Qt lays them out. Not measured: right-to-left text, other bidi controls, and a text that falls
/// back to another face for a character (each run of a face is an item of another face, which
/// this does not take). An item of no glyph with an advance adds nothing; a text of none is `0`
/// wide.
///
/// `None` where [`qt_bounding_width`] would refuse the face, the size, the `scale` or a glyph of
/// any item; a sum beyond `i64` or a width beyond `u32`. This reads the face anew on each call: a
/// caller measuring more than one text in a face keeps a [`TextWidthFace`] for it.
#[must_use]
pub fn qt_bounding_width_items<I: IntoIterator<Item = ShapedGlyph>>(
    face: &[u8],
    index: u32,
    size_px: f32,
    scale: f32,
    items: impl IntoIterator<Item = I>,
) -> Option<u32> {
    TextWidthFace::new(face, index)?.qt_bounding_width_items(size_px, scale, items)
}

/// The items KDE's Qt lays a text out in, as [`qt_bounding_width_items`] takes them: each a
/// range of bytes of `text`, in the text's order, which for the texts this answers is the
/// visual order (M45, K323).
///
/// Only what Qt was measured to split: the letters of Latin, Greek and Cyrillic (Latin's in
/// U+0041 to U+005A, U+0061 to U+007A, U+00C0 to U+02AF and U+1E00 to U+1EFF; Greek's in U+0370
/// to U+03FF but Coptic's U+03E2 to U+03EF and U+0374, and in U+1F00 to U+1FFF, and U+0384;
/// Cyrillic's in U+0400 to U+052F), a new item where the script of the letters changes; the
/// space U+0020, the digits and the punctuation of ASCII join the item before them, those at the
/// text's start the item of its first letter (measured between two scripts: the space, `! ( ) ,
/// .` and the digits 1 and 2; that split gave Qt's widths, 378 of 378 at each of scales 1 and
/// 1.25, where joining them to the item after them or making them an item of their own missed, in
/// `'Echo, Ελλάδα!'`, `'Ελλάδα (Echo)'`, `'12 Ελλάδα'` and `'Ελλάδα 12'` among others; the rest
/// of ASCII's punctuation is taken by its class); the symbols `$ + < = > ^ | ~` and U+2026 in a
/// text of one item (K251, `tests/fixtures/qt-bounding-width.txt`: each of its 1198 texts, of one
/// script at most, one item); a combining mark of U+0300 to U+036F joins the item before it
/// (K251's Fira Mono fixture, `tests/fixtures/qt-bounding-width-fira.txt`: 167 of its texts, each
/// of one script, hold such a mark with a letter after it, each, taken as one item, as wide as Qt
/// measured it: a mark does not split a script's item; that it joins the item before it where the
/// script changes after it is the rule, not measured); a modifier
/// letter of U+02B0 to U+02FF joins a Latin item (measured: "f", U+02B9, one item; Latin or of no
/// script, it would join one either way); U+200E splits nothing, joining the item it stands in;
/// and U+200F, after an item that holds a letter, is an item of its own, the characters after it
/// a new one (`'a\u{200f}b'`, `'a\u{200e}b\u{200f}'`, `'ab\u{200f}cd'`, `'Wolf\u{200f} Wolf'`,
/// `'Echo\u{200f}Ελλάδα'`). A text of no letter is one item; a text of no character none.
///
/// `None` for what was not measured: a character of any other script (kana and Han among them),
/// another symbol, space or digit; a symbol in a text of more than one item; a bidi control other
/// than U+200E and U+200F; a mark or a U+200E where no item stands before it (at the text's
/// start, or after a U+200F); a U+200F whose item before it holds no letter (at the text's start,
/// or after a space, digit or punctuation alone); a modifier letter in an item not Latin; after a
/// U+200F, before the next letter, any character but U+0020 (`'a\u{200f}1b'`, `'a\u{200f}-b'`);
/// and a U+0020 after a U+200F where the letter after it is of another script than the item
/// before the U+200F, or where no letter follows it (`'Echo\u{200f} Ελλάδα'`).
///
/// Two things the caller does that this does not see: each item is shaped alone, as Qt shapes it,
/// so that no kerning pair spans two items (shaping the whole text and cutting its glyphs at the
/// items' bounds carries an adjustment across a cut); and U+200F and U+200E are given the space
/// glyph at no advance, as Qt lays them out (the measured fixture's glyphs,
/// `tests/fixtures/qt-bounding-width-items.txt`): a shaper that gives either an advance, or its own
/// glyph, makes an item Qt does not.
#[must_use]
pub fn qt_text_items(text: &str) -> Option<Vec<Range<usize>>> {
    let mut items = Vec::new();
    let mut open: Option<(usize, Option<Script>)> = None;
    let mut after_rtl_mark: Option<Option<Script>> = None;
    let mut symbol = false;
    for (at, c) in text.char_indices() {
        let kind = ItemChar::of(c)?;
        if matches!(kind, ItemChar::Symbol) {
            symbol = true;
        }
        match kind {
            ItemChar::Letter(script) => {
                match open {
                    Some((start, Some(own))) if own != script => {
                        items.push(start..at);
                        open = Some((at, Some(script)));
                    }
                    Some((_, Some(_))) => {}
                    Some((start, None)) => {
                        if after_rtl_mark.is_some_and(|before| before != Some(script)) {
                            return None;
                        }
                        open = Some((start, Some(script)));
                    }
                    None => open = Some((at, Some(script))),
                }
                after_rtl_mark = None;
            }
            ItemChar::Neutral | ItemChar::Symbol => {
                if after_rtl_mark.is_some() && c != ' ' {
                    return None;
                }
                if open.is_none() {
                    open = Some((at, None));
                }
            }
            ItemChar::Joining => {
                if after_rtl_mark.is_some() {
                    return None;
                }
                open?;
            }
            ItemChar::Modifier => {
                if !matches!(open, Some((_, Some(Script::Latin)))) {
                    return None;
                }
            }
            ItemChar::RightToLeftMark => {
                let (start, script) = open.take()?;
                script?;
                items.push(start..at);
                items.push(at..at.checked_add(c.len_utf8())?);
                after_rtl_mark = Some(script);
            }
        }
    }
    if let Some((start, script)) = open {
        if script.is_none() && after_rtl_mark.is_some() {
            return None;
        }
        items.push(start..text.len());
    }
    if symbol && items.len() > 1 {
        return None;
    }
    Some(items)
}

/// The scripts whose letters [`qt_text_items`] tells apart.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Script {
    Latin,
    Greek,
    Cyrillic,
}

/// What a character is to [`qt_text_items`].
enum ItemChar {
    /// A letter of a script, or U+0384.
    Letter(Script),
    /// The space U+0020, an ASCII digit or ASCII punctuation.
    Neutral,
    /// A symbol K251 measured inside a text of one item: `$ + < = > ^ | ~` and U+2026.
    Symbol,
    /// A combining mark of U+0300 to U+036F, or U+200E.
    Joining,
    /// A modifier letter of U+02B0 to U+02FF.
    Modifier,
    /// U+200F.
    RightToLeftMark,
}

impl ItemChar {
    /// `c`'s kind, `None` for a character [`qt_text_items`] was not measured on.
    fn of(c: char) -> Option<Self> {
        let letter = matches!(
            get_general_category(c),
            GeneralCategory::UppercaseLetter
                | GeneralCategory::LowercaseLetter
                | GeneralCategory::TitlecaseLetter
                | GeneralCategory::ModifierLetter
                | GeneralCategory::OtherLetter
        );
        Some(match c {
            '\u{200e}' | '\u{300}'..='\u{36f}' => Self::Joining,
            '\u{200f}' => Self::RightToLeftMark,
            ' ' | '0'..='9' => Self::Neutral,
            '$' | '+' | '<' | '=' | '>' | '^' | '|' | '~' | '\u{2026}' => Self::Symbol,
            '\u{384}' => Self::Letter(Script::Greek),
            _ if c.is_ascii_punctuation()
                && matches!(
                    get_general_category(c),
                    GeneralCategory::ConnectorPunctuation
                        | GeneralCategory::DashPunctuation
                        | GeneralCategory::OpenPunctuation
                        | GeneralCategory::ClosePunctuation
                        | GeneralCategory::InitialPunctuation
                        | GeneralCategory::FinalPunctuation
                        | GeneralCategory::OtherPunctuation
                ) =>
            {
                Self::Neutral
            }
            _ if !letter => return None,
            'A'..='Z' | 'a'..='z' | '\u{c0}'..='\u{2af}' | '\u{1e00}'..='\u{1eff}' => {
                Self::Letter(Script::Latin)
            }
            '\u{2b0}'..='\u{2ff}' => Self::Modifier,
            '\u{374}' | '\u{3e2}'..='\u{3ef}' => return None,
            '\u{370}'..='\u{3ff}' | '\u{1f00}'..='\u{1fff}' => Self::Letter(Script::Greek),
            '\u{400}'..='\u{52f}' => Self::Letter(Script::Cyrillic),
            _ => return None,
        })
    }
}

/// The natural width KDE's Qt gives a shaped text, `QFontMetrics::size(Qt::TextShowMnemonic,
/// text).width()`, in whole pixels (K257): the width by which a tab and a text-only tool button
/// size their label (a tab `max(80, W + 16)` wide under Breeze, a text-only tool button
/// `W + 2s + 12` auto-raised, `s` from [`qt_space_advance`]).
///
/// `glyphs` is the text Qt shows, its mnemonics stripped ([`qt_strip_mnemonics`]: the caller
/// strips them before it shapes the text), as the shaper laid it out in the face at `index` in
/// `face`, in visual order, in font units; `size_px` and `scale` as for [`qt_bounding_width`].
/// The text is taken as Qt lays out one line of one script, left to right: a text that holds,
/// before its end, a tab, a form feed, a carriage return, a line break or a line or paragraph
/// separator (which this does not see), mixes scripts, runs right to left or falls back to
/// another face for a character is not what was measured. A bidi control before the end adds no
/// advance where the shaper gives its glyph none, as Qt gives U+200F the space glyph at no
/// advance: so "a", U+200F, "b" in Noto Sans Regular is Qt's 15, 16 and 22 px at 12, 13 and 18
/// px (M45, K323); a text that ends in one is refused (general category Cf, below).
///
/// `last` is how the text ends, which Qt reads from the text, not the glyphs (K263): the first
/// character of the text's last cluster, the characters the shaper made the last glyphs of (with
/// harfrust, the text from the last glyph's cluster on), where that cluster is one glyph or the
/// character is white space as Qt counts it ([`qt_is_space`]); `None` where the caller cannot
/// say, or the cluster is more than one glyph and does not start with white space.
/// [`qt_text_end`] gives it from the text alone, exactly where the shaper makes one glyph of the
/// last character alone.
///
/// The rule: the sum of every glyph's advance in 1/64 px, each its own advance scaled as FreeType
/// scales it (its linear advance, cut to 1/64 px) plus the shaper's adjustment scaled and
/// rounded as HarfBuzz does under Qt, as [`qt_bounding_width`] takes them, spaces wherever they
/// stand, trailing ones too; plus the overhang of the last cluster's first glyph in whole pixels;
/// the width is that sum rounded up to a whole pixel. The overhang is how far the right edge of
/// the glyph's box in whole pixels (its outline's control box scaled and widened outwards, as
/// [`qt_bounding_width`] boxes it) stands past the glyph's own advance rounded to a whole pixel,
/// halves up, without the shaper's adjustment; `0` where it stands within it, and for a glyph
/// without an outline. Qt adds none where the last cluster starts with white space (measured:
/// U+0020, U+000B, U+0085, U+1680, U+2000, U+2002, U+200A, U+205F and U+3000 add their glyph's
/// advance alone; the no-break spaces U+00A0, U+2007 and U+202F are not white space, and Qt adds
/// their glyph's overhang). Of the white space it measured, Qt gives U+000C and U+2029 no width
/// at all and lays out U+0009 and U+000D as the space, whatever glyph the shaper gave them: the
/// four are refused below. Glyphs the shaper sets on the one before, marks, add nothing, at the
/// end after white space too. A text of no glyph is `0` wide (measured: `""` and `"&"`), but
/// where `last` is one refused below whatever the glyphs. Qt adds the space glyph's overhang to a
/// text of zero-width characters only, which a shaper may drop: that is `0` in every face
/// measured, and wherever the space glyph stands within its advance; a lone U+200D or variation
/// selector, whose `last` [`qt_text_end`] gives as `None`, is `0` where the shaper drops it.
///
/// Hinting enters only the overhang: the advances are the linear ones at every `scale` (Qt reads
/// the design metrics where it hints light or not at all), but the last glyph's box is the one
/// FreeType loads, so at a `scale` of exactly `1` a text is refused whose last glyph has an
/// outline that FreeType's auto-hinter does not file under a Latin script for certain
/// ([`qt_bounding_width`]'s filing), where the last cluster does not start with white space;
/// the glyphs before it are not boxed, and their filing does not matter.
///
/// `None` where [`qt_bounding_width`] refuses the face, the size or the `scale`, or a glyph of
/// the text for any reason but its filing (a CFF face among them: in Source Han Sans CN this rule
/// gave Qt's width in 15 of 15, K323, but its overhang is the last glyph's box, which
/// [`qt_bounding_width`] misses there in 6 of 15); at a `scale` of `1`, as above; a sum beyond
/// `i64` or a width beyond `u32`. Whatever the glyphs, where `last` is U+0009 or U+000D, whose width the
/// glyphs do not show; U+000C or U+2029, which Qt gives no width, where the glyphs do not show
/// which glyph is theirs (a mark the shaper joined to them may follow it); of general category Cf
/// (U+00AD, U+200B, U+200C, U+2060, U+FEFF, U+180E among them), by its category: Qt holds the
/// space glyph at no advance in the place of the zero-width ones and adds its overhang, and lays
/// out U+00AD with the glyph of U+002D, else of U+2010, else its own, where a shaper may drop the
/// character or give it its own glyph (K263); or a character Unicode 16.0.0, which this reads,
/// does not assign (Qt 6.12.1 reads Unicode 17.0, where it may be a mark). Where the text holds a
/// glyph and `last` is not white space: `last` `None`; `last` a character that joins the cluster
/// before it whatever that is, as HarfBuzz joins it (those of [`qt_text_end`]'s list: a combining
/// mark, of general category Mn, Mc or Me, U+200D, U+FF9E, U+FF9F, an emoji modifier, a tag), or
/// U+2028 or U+000A, where Qt ends the line (K263: Qt adds the overhang of the glyph before them,
/// measured for U+0301, U+200D, U+2028 and U+000A, a glyph the list does not mark); a last glyph
/// of no advance (a mark, whose cluster's first glyph is before it).
///
/// This reads the face anew on each call: a caller measuring more than one text in a face keeps a
/// [`TextWidthFace`] for it.
#[must_use]
pub fn qt_natural_width(
    face: &[u8],
    index: u32,
    size_px: f32,
    scale: f32,
    glyphs: impl IntoIterator<Item = ShapedGlyph>,
    last: Option<char>,
) -> Option<u32> {
    TextWidthFace::new(face, index)?.qt_natural_width(size_px, scale, glyphs, last)
}

/// The space's advance as KDE's Qt gives it, `QFontMetrics::horizontalAdvance(u' ')`, in whole
/// pixels (K258): the space's own advance scaled as FreeType scales it (its linear advance, cut
/// to 1/64 px), rounded to a whole pixel, halves up. A text-only tool button adds two of it to
/// its label's natural width ([`qt_natural_width`]); Noto Sans gives 2, 3, 3, 3, 4, 4, 4, 5 and 5
/// at 7, 8, 9, 10, 10.5, 11, 12, 13.5 and 14 pt.
///
/// `space` is the glyph of U+0020 in the face at `index` in `face`, as the shaper that shapes
/// the texts gives it (Qt takes it from the charmap it shapes with); `size_px` as for
/// [`qt_bounding_width`]. The advance does not depend on the device-pixel ratio (measured at
/// 1, 1.25 and 2), as Qt reads the design metrics where it hints light or not at all.
///
/// `None` where [`qt_bounding_width`] refuses the face or the size, or would refuse `space` as a
/// glyph of a text at a ratio other than `1`.
#[must_use]
pub fn qt_space_advance(face: &[u8], index: u32, size_px: f32, space: u16) -> Option<u32> {
    TextWidthFace::new(face, index)?.qt_space_advance(size_px, space)
}

/// The advance of a shaped text as KDE's Qt gives it, `QFontMetricsF::horizontalAdvance(text)`,
/// in 1/64 logical px, not rounded to a pixel (K350): the sum [`qt_natural_width`] takes before
/// it adds the overhang, each glyph's own advance scaled as FreeType scales it (its linear
/// advance, cut to 1/64 px) with the shaper's adjustment; a glyph of no advance (a mark) adds
/// nothing. The pen of a centred text stands on it ([`qt_centred_pen_x`]). It is the logical
/// advance, the same at every device-pixel ratio (Qt reads the design metrics where it hints
/// light or not at all), not the advance of the font at the device size; Noto Sans at 9 pt
/// (12 px) gives "H" 569, "Ok" 1009, "Apply" 2023 and "First" 1557.
///
/// `glyphs` and `size_px` as for [`qt_bounding_width`]. `None` where [`qt_bounding_width`]
/// refuses the face or the size, or would refuse a glyph of the text at a ratio other than `1`;
/// a sum beyond `u32` or below 0.
#[must_use]
pub fn qt_advance(
    face: &[u8],
    index: u32,
    size_px: f32,
    glyphs: impl IntoIterator<Item = ShapedGlyph>,
) -> Option<u32> {
    TextWidthFace::new(face, index)?.qt_advance(size_px, glyphs)
}

/// Where KDE's Qt starts the pen of a line of text it centres across a box, in logical px:
/// `box_x + floor((width × 64 − advance) / 2) / 64`, `box_x` and `width` the box's left edge and
/// width in logical px, `advance` the text's logical advance in 1/64 px ([`qt_advance`])
/// (`qt_format_text`'s `xoff`; kde-more.md K188, K325, K350, measured 2026-12-23 at scales 1,
/// 1.25, 1.5 and 2, 280 of 280 at each: Noto Sans 7 to 14 pt and Hack 9 and 10 pt in a `QLabel`
/// centred, a `QPushButton` without an icon and a `QTabBar` tab).
///
/// The lengths are logical: a connector multiplies the pen by the scale. It takes neither the
/// floor in device pixels (219 of 280 at 1.25, 245 at 1.5, up to 95 px of a text differing) nor
/// the advance of the font at the device size. The floor lies below what a pixel shows: the
/// centre not floored, `box_x + (width − advance / 64) / 2`, draws the same pixels. A text wider
/// than its box starts left of it, the floor taken toward minus infinity (`qt_centred_pen_x(0.0,
/// 10.0, 1001)` is −2.828125): not measured, none of the 280 texts being wider. A `width` that is
/// not a number gives a pen that is not one.
#[must_use]
pub fn qt_centred_pen_x(box_x: f32, width: f32, advance: u32) -> f32 {
    let offset = ((f64::from(width) * 64.0 - f64::from(advance)) / 2.0).floor() / 64.0;
    (f64::from(box_x) + offset) as f32
}

/// Where KDE's Qt lays the icon and starts the pen of a `QPushButton` with an icon and a text,
/// each from the button's left edge, in logical px (K350): the content `icon + gap + Te` wide is
/// centred on whole pixels, `icon_x = floor((width − icon − gap − Te) / 2)`, `Te` the text's
/// natural width `natural_width` ([`qt_natural_width`]) made even upwards, and the text is
/// centred in the `Te` wide rect `gap` right of the icon as [`qt_centred_pen_x`] centres it:
/// `pen = icon_x + icon + gap + floor((Te × 64 − advance) / 2) / 64`, `advance` the text's
/// logical advance in 1/64 px ([`qt_advance`]). The pair is `(icon_x, pen)`.
///
/// Measured 2026-12-23 with a 16 px icon and a gap of 4, left to right, in buttons 80 to 83 and
/// 100 wide: 200 of 200 at scales 1, 1.25, 1.5 and 2 (Noto Sans 7 to 14 pt, Hack 9 and 10 pt);
/// other icon sizes and gaps, and right to left, not measured. So whether Qt makes `Te` even or
/// the whole content `icon + gap + natural_width`, which agree where `icon + gap` is even as
/// `16 + 4` is, is not known where it is odd: this makes `Te` even. A text wider than the button
/// starts its content left of it, as [`qt_centred_pen_x`] says (not measured). The lengths are
/// logical, as for
/// [`qt_centred_pen_x`]; the icon lies on whole device pixels, its run starting at
/// `floor(icon_x × s + 0.5)` at the scale `s`. Lengths that are not numbers give positions that
/// are not.
#[must_use]
pub fn qt_push_button_with_icon_x(
    width: f32,
    icon: f32,
    gap: f32,
    natural_width: u32,
    advance: u32,
) -> (f32, f32) {
    let text = f64::from(natural_width) + f64::from(natural_width % 2);
    let (icon, gap) = (f64::from(icon), f64::from(gap));
    let icon_x = ((f64::from(width) - (icon + gap + text)) / 2.0).floor();
    let centred = ((text * 64.0 - f64::from(advance)) / 2.0).floor() / 64.0;
    (icon_x as f32, (icon_x + icon + gap + centred) as f32)
}

/// Where KDE's Qt lays the icon and starts the pen of a `QToolButton` with its text beside its
/// icon (`Qt::ToolButtonTextBesideIcon`, not auto-raised), each from the button's left edge, in
/// logical px (K350): the content `icon + gap + natural_width` wide is centred on whole pixels,
/// `icon_x = floor((width − icon − gap − natural_width) / 2)`, `natural_width` the text's natural
/// width ([`qt_natural_width`]), and the pen starts `gap` right of the icon, on a whole pixel:
/// `pen = icon_x + icon + gap`, the text not centred by its advance. The pair is `(icon_x, pen)`.
///
/// Measured 2026-12-23 as [`qt_push_button_with_icon_x`] was, 200 of 200 at each of the four
/// scales, with the same bounds and the same icon on whole device pixels.
#[must_use]
pub fn qt_tool_button_with_icon_x(
    width: f32,
    icon: f32,
    gap: f32,
    natural_width: u32,
) -> (f32, f32) {
    let (icon, gap) = (f64::from(icon), f64::from(gap));
    let icon_x = ((f64::from(width) - (icon + gap + f64::from(natural_width))) / 2.0).floor();
    (icon_x as f32, (icon_x + icon + gap) as f32)
}

/// The text Qt shows of a label written with mnemonics, as `Qt::TextShowMnemonic` lays it out
/// (K257): each `&` is dropped and the character after it kept, so `&&` gives `&`; a `&` at the
/// end is dropped. The text a caller shapes for [`qt_natural_width`]; borrowed where it holds no
/// `&`.
#[must_use]
pub fn qt_strip_mnemonics(text: &str) -> Cow<'_, str> {
    if !text.contains('&') {
        return Cow::Borrowed(text);
    }
    let mut shown = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '&' {
            if let Some(next) = chars.next() {
                shown.push(next);
            }
        } else {
            shown.push(c);
        }
    }
    Cow::Owned(shown)
}

/// Every character a label marks with `&`, each with its byte range in the shown text
/// ([`qt_strip_mnemonics`]), in the label's order: `&&` marks nothing and shows `&`, a `&` at the
/// end marks nothing, a `&` before a space marks the space (kde-more.md K599 to K602).
fn qt_mnemonic_marks(text: &str) -> Vec<(char, Range<usize>)> {
    let mut marks = Vec::new();
    let mut shown = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '&' {
            match chars.next() {
                Some('&') => shown.push('&'),
                Some(next) => {
                    let start = shown.len();
                    shown.push(next);
                    marks.push((next, start..shown.len()));
                }
                None => {}
            }
        } else {
            shown.push(c);
        }
    }
    marks
}

/// A label's mnemonic as Qt reads it: the first character the label marks with `&` and its byte
/// range in the shown text ([`qt_strip_mnemonics`]), `None` where it marks none. A label with
/// several marks takes the first as its key (K599: `&Fi&le` opens with Alt+F, Alt+L does nothing;
/// in `N&e&w` e triggers it, w does nothing); `&&` is a literal `&` and marks nothing (K602: `A&&B`
/// has no key, `&&&Copy` marks the C); a `&` at the end marks nothing (K601); a `&` before a space
/// marks the space, whose key is Space (K600). The mark keeps its case: the key matches it in
/// either case (K603), an accented or a non-Latin letter as any other (K604).
#[must_use]
pub fn qt_mnemonic(text: &str) -> Option<(char, Range<usize>)> {
    qt_mnemonic_marks(text).into_iter().next()
}

/// The byte ranges in a label's shown text ([`qt_strip_mnemonics`]) of every character it marks
/// with `&`, each underlined where the line shows, the first the key (K599: `&Fi&le` underlines
/// the F and the l, `N&e&w` the e and the w; `Go& Home` the space, K600). Empty where the label
/// marks none.
#[must_use]
pub fn qt_mnemonic_underlines(text: &str) -> Vec<Range<usize>> {
    qt_mnemonic_marks(text)
        .into_iter()
        .map(|(_, range)| range)
        .collect()
}

/// Whether Qt counts `c` as white space at a line's end, after which it adds no overhang to a
/// text's natural width ([`qt_natural_width`], K263): U+0009, U+000B, U+000C, U+000D and U+0085,
/// and every character of Unicode general category Zs (space separator) or Zp (paragraph
/// separator) but the no-break ones, whose decomposition is tagged `<noBreak>` (U+00A0, U+2007
/// and U+202F). U+000A and U+2028, which end the line, are not. The categories are Unicode
/// 16.0.0's.
#[must_use]
pub fn qt_is_space(c: char) -> bool {
    matches!(c, '\u{9}' | '\u{b}' | '\u{c}' | '\u{d}' | '\u{85}')
        || (matches!(
            get_general_category(c),
            GeneralCategory::SpaceSeparator | GeneralCategory::ParagraphSeparator
        ) && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}'))
}

/// The `last` [`qt_natural_width`] takes for a text Qt shows (its mnemonics stripped,
/// [`qt_strip_mnemonics`]), from the text alone: its last character, taken as the first of a
/// cluster of one glyph. It is exact only where the shaper makes one glyph of the last character
/// alone: a caller that shapes the text knows its clusters and passes the last one's first
/// character itself, by the glyphs' cluster indices, where the shaper made more than one glyph of
/// the last character, or one of more than the last (a conjunct, a ligature).
///
/// `None` for a text of no character; where the last character joins the cluster before it as
/// HarfBuzz joins it, so that the cluster starts before it: a combining mark (general category
/// Mn, Mc or Me), U+200D, the halfwidth katakana sound marks U+FF9E and U+FF9F, an emoji modifier
/// (U+1F3FB to U+1F3FF), a tag (U+E0020 to U+E007F), the second regional indicator of a pair,
/// and a character after U+200D (HarfBuzz joins an extended pictograph there; this does not
/// tell one apart); and where Unicode 16.0.0, which this reads, does not assign it (Qt 6.12.1
/// reads Unicode 17.0, where it may be a mark).
#[must_use]
pub fn qt_text_end(shown: &str) -> Option<char> {
    let mut before = shown.chars().rev();
    let last = before.next()?;
    let joined = joins_before(last)
        || before.clone().next() == Some('\u{200d}')
        || (regional_indicator(last)
            && before.take_while(|&c| regional_indicator(c)).count() % 2 == 1);
    (!joined && get_general_category(last) != GeneralCategory::Unassigned).then_some(last)
}

/// Whether Qt takes the overhang of a glyph before the last cluster where that cluster starts
/// with `c` (K263): `c` joins the cluster before it ([`joins_before`]), or ends the line, U+2028
/// or U+000A.
fn overhang_before(c: char) -> bool {
    joins_before(c) || matches!(c, '\u{2028}' | '\n')
}

/// Whether `c` joins the cluster of the character before it, whatever that is, as HarfBuzz
/// marks it a continuation (harfrust 0.15.0 `shape.rs`, `set_unicode_props`): a combining mark
/// (general category Mn, Mc or Me), U+200D, an emoji modifier (U+1F3FB to U+1F3FF), and the rest
/// of Unicode's `Other_Grapheme_Extend` that is not a mark but U+200C, the halfwidth katakana
/// sound marks U+FF9E and U+FF9F and the tags U+E0020 to U+E007F.
fn joins_before(c: char) -> bool {
    matches!(
        c,
        '\u{200d}' | '\u{ff9e}'..='\u{ff9f}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}'
    ) || matches!(
        get_general_category(c),
        GeneralCategory::NonspacingMark
            | GeneralCategory::SpacingMark
            | GeneralCategory::EnclosingMark
    )
}

/// Whether `c` is a regional indicator (U+1F1E6 to U+1F1FF): HarfBuzz joins the second of each
/// pair to the first.
fn regional_indicator(c: char) -> bool {
    matches!(c, '\u{1f1e6}'..='\u{1f1ff}')
}

/// Whether the width Qt gives a text whose last cluster starts with `c` cannot be told from the
/// glyphs (K263): U+0009 and U+000D, which Qt lays out as the space, whatever glyph the shaper gave
/// them; U+000C and U+2029, which Qt gives no width, where the glyphs do not show which of them is
/// that character's (a mark the shaper joined to it may follow its glyph); every character of
/// general category Cf, by its category: Qt holds the space glyph at no advance in the place of
/// the zero-width ones and adds its overhang, and lays out U+00AD with the glyph of U+002D, else of
/// U+2010, else its own, where a shaper may drop the character or give it its own glyph; and one
/// Unicode 16.0.0 does not assign, which Qt 6.12.1 reads by Unicode 17.0.
fn end_unknown(c: char) -> bool {
    matches!(c, '\t' | '\r' | '\u{c}' | '\u{2029}')
        || matches!(
            get_general_category(c),
            GeneralCategory::Format | GeneralCategory::Unassigned
        )
}

/// A face read once for [`qt_bounding_width`]'s rule: kept by a caller that measures more than
/// one text in it, so that the auto-hinter's filing of its glyphs, which a text at a
/// device-pixel ratio of `1` needs, is computed once, when first needed, and not on each call.
///
/// `D` is the face's bytes, owned (a `Vec<u8>`, an `Arc<[u8]>`, a `Cow<'_, [u8]>`) or borrowed
/// (`&[u8]`). Its `as_ref()` must give the same bytes on each call: the face is read from them
/// anew for each text, and its glyphs' filing, computed once, is kept for the bytes it was
/// computed from.
pub struct TextWidthFace<D> {
    data: D,
    index: u32,
    coverage: OnceLock<Coverage>,
}

impl<D: AsRef<[u8]>> fmt::Debug for TextWidthFace<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TextWidthFace")
            .field("bytes", &self.data.as_ref().len())
            .field("index", &self.index)
            .finish_non_exhaustive()
    }
}

const _: () = {
    const fn send_and_sync<T: Send + Sync>() {}
    send_and_sync::<TextWidthFace<Arc<[u8]>>>();
    send_and_sync::<TextWidthFace<Vec<u8>>>();
};

impl<D: AsRef<[u8]>> TextWidthFace<D> {
    /// The face at `index` in `data`; `None` where [`qt_bounding_width`] can measure no text in
    /// it: a face that does not parse, whose table directory's tags do not rise strictly, has
    /// no `glyf` and `loca` tables (a CFF face among them, [`qt_bounding_width`] says why), or
    /// has variation axes (a face drawn at its default instance is
    /// [`TextWidthFace::at_default_instance`]'s).
    #[must_use]
    pub fn new(data: D, index: u32) -> Option<Self> {
        Self::read(data, index, |face| {
            face.raw_face().table(Tag::from_bytes(b"fvar")).is_none()
        })
    }

    /// The face at `index` in `data`, variation axes (`fvar`) or not, for a caller that draws it
    /// at its default instance, every axis at its default (M45, K323 measured both rules
    /// in Adwaita Sans Regular there, 15 of 15 widths each at scales 1 and 1.25): `weight`,
    /// `width` (a width class, 1 to 9, normal 5) and `style` are the font the caller asks for,
    /// and are to be the face's own. Taken only with the axes the measured face has (Adwaita Sans
    /// Regular: `wght` 100 to 900 by default 400, `opsz` 14 to 32 by default 14): `None` where
    /// [`TextWidthFace::new`] would refuse the face for any reason but its axes, where the face
    /// has no `OS/2` table, where `weight`, `width` or `style` is not its `OS/2` table's
    /// (`usWeightClass`, `usWidthClass`, 1 to 9, the italic and oblique bits of `fsSelection`),
    /// where its `wght` axis stands by default at another weight than `weight`, where its `opsz`
    /// axis stands by default elsewhere than at its least value, where it has any other axis, or
    /// where it has an `fvar` table ttf-parser does not read. The advances and bearings are
    /// `hmtx`'s as written, never varied by `HVAR`; `avar` is not read (a conforming one maps
    /// each default to itself).
    ///
    /// What this cannot see is the instance the caller draws: it answers for a toolkit that draws
    /// the face at its default instance, and the caller answers for that. K323's sizes, 9 to
    /// 13.5 pt, all lie below the measured `opsz`'s least value 14, so whether Qt varies the face
    /// by an optical size above it was not measured.
    #[must_use]
    pub fn at_default_instance(
        data: D,
        index: u32,
        weight: u16,
        width: u16,
        style: FontStyle,
    ) -> Option<Self> {
        Self::read(data, index, |face| {
            default_instance_is(face, weight, width, style)
        })
    }

    /// The face at `index` in `data` where its table directory and outlines are the rules' and
    /// `taken` takes it.
    fn read(data: D, index: u32, taken: impl FnOnce(&Face<'_>) -> bool) -> Option<Self> {
        let face = Face::parse(data.as_ref(), index).ok()?;
        // FreeType finds a table by a scan of the directory, the first record of a tag winning
        // (FreeType 2.15.0 `ttload.c` `tt_face_lookup_table`, `tt_face_load_font_dir`), and
        // ttf-parser by halves, the last of a tag kept: the two find the same tables where the
        // tags rise strictly
        let records = face.raw_face().table_records;
        if records
            .into_iter()
            .zip(records.into_iter().skip(1))
            .any(|(before, after)| before.tag >= after.tag)
        {
            return None;
        }
        if !taken(&face) {
            return None;
        }
        Outlines::new(&face)?;
        Some(Self {
            data,
            index,
            coverage: OnceLock::new(),
        })
    }

    /// The width of a shaped text in this face as KDE's Qt gives it: [`qt_bounding_width`]'s
    /// rule, its arguments and its `None`s but the face's.
    #[must_use]
    pub fn qt_bounding_width(
        &self,
        size_px: f32,
        scale: f32,
        glyphs: impl IntoIterator<Item = ShapedGlyph>,
    ) -> Option<u32> {
        self.qt_bounding_width_items(size_px, scale, [glyphs])
    }

    /// The width of a shaped text of several items in this face as KDE's Qt gives it:
    /// [`qt_bounding_width_items`]'s rule, its arguments and its `None`s but the face's.
    #[must_use]
    pub fn qt_bounding_width_items<I: IntoIterator<Item = ShapedGlyph>>(
        &self,
        size_px: f32,
        scale: f32,
        items: impl IntoIterator<Item = I>,
    ) -> Option<u32> {
        let text = AtSize::new(self.data.as_ref(), self.index, size_px, load(scale)?)?;
        let (mut pen, mut widest) = (0_i64, None::<i64>);
        for item in items {
            let (advance, width) = self.item_width(&text, item)?;
            if let Some(width) = width {
                let end = pen.checked_add(width)?;
                widest = Some(widest.map_or(end, |widest| widest.max(end)));
            }
            pen = pen.checked_add(advance)?;
        }
        let Some(widest) = widest else {
            return Some(0);
        };
        let width = widest.checked_add(HALF_PIXEL)?.checked_div_euclid(PIXEL)?;
        u32::try_from(width).ok()
    }

    /// The advance of one item of a text and its own width by K251's rule, its pens counted
    /// from its start, in 1/64 px, not rounded; its width `None` where it has no glyph with an
    /// advance.
    fn item_width(
        &self,
        text: &AtSize<'_>,
        glyphs: impl IntoIterator<Item = ShapedGlyph>,
    ) -> Option<(i64, Option<i64>)> {
        let (mut pen, mut left, mut right) = (0_i64, None::<i64>, 0_i64);
        for glyph in glyphs {
            text.known(glyph.glyph_id)?;
            if glyph.x_advance == 0 {
                // a mark, which takes no room
                continue;
            }
            let read = text.read(glyph)?;
            if read.advance != 0 {
                if !self.hinted_as_latin(text, glyph.glyph_id) {
                    return None;
                }
                let (low, high) = whole_pixels(read.extent)?;
                let at = pen.checked_add(text.scale.shaped(i64::from(glyph.x_offset))?)?;
                let start = at.checked_add(low.checked_mul(PIXEL)?)?;
                let end = ceil_pixel(at)?.checked_add(high.checked_mul(PIXEL)?)?;
                left = Some(left.map_or(start, |left| left.min(start)));
                right = right.max(end);
            }
            pen = pen.checked_add(read.advance)?;
        }
        let width = match left {
            Some(left) => Some(right.checked_sub(left)?),
            None => None,
        };
        Some((pen, width))
    }

    /// The natural width of a shaped text in this face as KDE's Qt gives it:
    /// [`qt_natural_width`]'s rule, its arguments and its `None`s but the face's.
    #[must_use]
    pub fn qt_natural_width(
        &self,
        size_px: f32,
        scale: f32,
        glyphs: impl IntoIterator<Item = ShapedGlyph>,
        last: Option<char>,
    ) -> Option<u32> {
        let text = AtSize::new(self.data.as_ref(), self.index, size_px, load(scale)?)?;
        let mut end = End::Nothing;
        let sum = text.advance(glyphs, |glyph| end = glyph)?;
        let overhang = match (end, last) {
            (_, Some(last)) if end_unknown(last) => return None,
            (End::Nothing, _) => 0,
            (_, Some(last)) if qt_is_space(last) => 0,
            (_, None) | (End::Mark, _) => return None,
            (_, Some(last)) if overhang_before(last) => {
                return None;
            }
            (End::Glyph(id, read), Some(_)) => match read.extent {
                None => 0,
                Some(_) if !self.hinted_as_latin(&text, id) => return None,
                Some(_) => {
                    let (_, right) = whole_pixels(read.extent)?;
                    let own = round_pixel(mul_fix(read.own, text.scale.x_scale)?)?;
                    right.checked_sub(own)?.max(0)
                }
            },
        };
        let width = ceil_pixel(sum.checked_add(overhang.checked_mul(PIXEL)?)?)?;
        u32::try_from(width.checked_div_euclid(PIXEL)?).ok()
    }

    /// The space's advance in this face as KDE's Qt gives it: [`qt_space_advance`]'s rule, its
    /// arguments and its `None`s but the face's.
    #[must_use]
    pub fn qt_space_advance(&self, size_px: f32, space: u16) -> Option<u32> {
        // the load decides how an outline is scaled, not whether it reads
        let text = AtSize::new(self.data.as_ref(), self.index, size_px, Load::Scaled)?;
        text.known(space)?;
        let (own, _) = text.own(space)?;
        u32::try_from(round_pixel(text.scale.advance(own)?)?).ok()
    }

    /// The advance of a shaped text in this face as KDE's Qt gives it: [`qt_advance`]'s rule,
    /// its arguments and its `None`s but the face's.
    #[must_use]
    pub fn qt_advance(
        &self,
        size_px: f32,
        glyphs: impl IntoIterator<Item = ShapedGlyph>,
    ) -> Option<u32> {
        // the load decides how an outline is scaled, not whether it reads
        let text = AtSize::new(self.data.as_ref(), self.index, size_px, Load::Scaled)?;
        u32::try_from(text.advance(glyphs, |_| {})?).ok()
    }

    /// Whether `glyph` is boxed as the rule boxes it where `text` is loaded: at a device-pixel
    /// ratio of `1`, where the auto-hinter files it under a Latin script for certain.
    fn hinted_as_latin(&self, text: &AtSize<'_>, glyph: u16) -> bool {
        text.load != Load::FontUnits
            || self
                .coverage
                .get_or_init(|| Coverage::new(&text.face))
                .latin(glyph, text.face.raw_face().table(Tag::from_bytes(b"GSUB")))
    }
}

/// Whether `face`'s default instance is the font of `weight`, `width` (a width class) and
/// `style` ([`TextWidthFace::at_default_instance`]).
fn default_instance_is(face: &Face<'_>, weight: u16, width: u16, style: FontStyle) -> bool {
    let (Some(os2), Some(table)) = (
        face.tables().os2,
        face.raw_face().table(Tag::from_bytes(b"OS/2")),
    ) else {
        return false;
    };
    // `usWeightClass` and `usWidthClass` as written: ttf-parser reads a width class out of
    // 1 to 9 as normal
    let class = |at: usize| {
        table
            .get(at..at.saturating_add(2))
            .and_then(|bytes| <[u8; 2]>::try_from(bytes).ok())
            .map(u16::from_be_bytes)
    };
    let own_style = match os2.style() {
        ttf_parser::Style::Normal => FontStyle::Normal,
        ttf_parser::Style::Italic => FontStyle::Italic,
        ttf_parser::Style::Oblique => FontStyle::Oblique,
    };
    if class(4) != Some(weight) || class(6) != Some(width) || own_style != style {
        return false;
    }
    if usize::from(width)
        .checked_sub(1)
        .and_then(|class| super::WIDTH_CLASS_PERCENT.get(class))
        .is_none()
    {
        return false;
    }
    if face.raw_face().table(Tag::from_bytes(b"fvar")).is_some() && face.tables().fvar.is_none() {
        return false;
    }
    // the axes of the measured face, Adwaita Sans Regular: `opsz` 14 to 32, by default 14, and
    // `wght` 100 to 900, by default 400 (`tests/fixtures/qt-width-adwaita.txt`)
    face.variation_axes().into_iter().all(|axis| {
        let default = f64::from(axis.def_value);
        #[allow(
            clippy::float_cmp,
            reason = "an axis's default is a 16.16 number, exact here"
        )]
        match &axis.tag.to_bytes() {
            b"wght" => default == f64::from(weight),
            b"opsz" => axis.def_value == axis.min_value,
            _ => false,
        }
    })
}

/// A face read for the texts of one pixel size at one device-pixel ratio.
struct AtSize<'a> {
    face: Face<'a>,
    outlines: Outlines<'a>,
    scale: Scale,
    load: Load,
}

/// One glyph with an advance, as the rules read it.
#[derive(Clone, Copy, Debug)]
struct Read {
    /// The glyph's own advance, in font units.
    own: i64,
    /// Its advance in the text, its own scaled and the shaper's adjustment, in 1/64 px.
    advance: i64,
    /// Its outline's horizontal extent in 1/64 px; `None` for a glyph without an outline.
    extent: Option<(i64, i64)>,
}

/// What a text ends in, for its natural width.
enum End {
    /// No glyph.
    Nothing,
    /// A glyph without an advance.
    Mark,
    /// A glyph with an advance.
    Glyph(u16, Read),
}

impl<'a> AtSize<'a> {
    /// The face at `index` in `data` at `size_px`, its outlines loaded as `load`; `None` where
    /// the rules refuse the face or the size.
    fn new(data: &'a [u8], index: u32, size_px: f32, load: Load) -> Option<Self> {
        let px = pixel_size(size_px)?;
        let face = Face::parse(data, index).ok()?;
        let outlines = Outlines::new(&face)?;
        let scale = Scale::new(px, i64::from(face.units_per_em()))?;
        Some(Self {
            face,
            outlines,
            scale,
            load,
        })
    }

    /// The sum of the advances of `glyphs` in 1/64 px, each glyph's own advance scaled with the
    /// shaper's adjustment, a mark adding nothing; `each` is given each glyph in turn, as what
    /// the text would end in there. `None` where a glyph is refused or the sum leaves `i64`.
    fn advance(
        &self,
        glyphs: impl IntoIterator<Item = ShapedGlyph>,
        mut each: impl FnMut(End),
    ) -> Option<i64> {
        let mut sum = 0_i64;
        for glyph in glyphs {
            self.known(glyph.glyph_id)?;
            if glyph.x_advance == 0 {
                each(End::Mark);
                continue;
            }
            let read = self.read(glyph)?;
            sum = sum.checked_add(read.advance)?;
            each(End::Glyph(glyph.glyph_id, read));
        }
        Some(sum)
    }

    /// `Some` for a glyph of the face other than glyph `0`.
    fn known(&self, glyph: u16) -> Option<()> {
        (glyph != 0 && glyph < self.face.number_of_glyphs()).then_some(())
    }

    /// The own advance of `glyph` in font units and its outline's extent in 1/64 px; `None`
    /// where its advance is not in `hmtx`, its outline does not read as FreeType reads it, it
    /// takes another glyph's advance of another length than its own, or it has an outline and
    /// the `hmtx` left side bearing of it, or of the glyph whose advance it takes, is not the
    /// `xMin` its header states, 0 for a glyph of no contour: FreeType moves the outline by the
    /// difference between the bearing and the box's left as it loads the glyph, the box's left
    /// 0 for a glyph of no contour (`tt_loader_set_pp`, `TT_Load_Glyph`), which the extent does
    /// not follow.
    /// The difference of the glyph whose advance it takes is that glyph's as loaded, its offset
    /// as a component not in it (`load_truetype_glyph`), so where its bearing is the `xMin` of
    /// its contours nothing moves the outline, whatever the offset.
    /// The advance and the bearing are `hmtx`'s as written, never varied by `HVAR`: the rules
    /// read a face at its default instance.
    fn own(&self, glyph: u16) -> Option<(i64, Option<(i64, i64)>)> {
        let hmtx = self.face.tables().hmtx?;
        let own = hmtx.advance(GlyphId(glyph))?;
        let outline = self.outlines.glyph(glyph, self.load, self.scale.x_scale)?;
        if outline.metrics != glyph && hmtx.advance(GlyphId(outline.metrics))? != own {
            return None;
        }
        if outline.extent.is_some() {
            for read in [glyph, outline.metrics] {
                let bearing = hmtx.side_bearing(GlyphId(read))?;
                if self.outlines.x_min(read) != Some(bearing) {
                    return None;
                }
            }
        }
        Some((i64::from(own), outline.extent))
    }

    /// `glyph` read as the rules read a glyph with an advance; `None` as [`Self::own`].
    fn read(&self, glyph: ShapedGlyph) -> Option<Read> {
        let (own, extent) = self.own(glyph.glyph_id)?;
        let kerning = i64::from(glyph.x_advance).checked_sub(own)?;
        let advance = self
            .scale
            .advance(own)?
            .checked_add(self.scale.shaped(kerning)?)?;
        Some(Read {
            own,
            advance,
            extent,
        })
    }
}

/// The whole pixel size Qt gives FreeType for `size_px`: rounded to hundredths, then to a whole
/// pixel, halves up; `None` outside `1..=65535`.
fn pixel_size(size_px: f32) -> Option<i64> {
    let hundredths = (f64::from(size_px) * PIXEL_SIZE_STEPS).round();
    let px = (hundredths / PIXEL_SIZE_STEPS).round();
    if !(px.is_finite() && px >= 1.0 && px <= f64::from(u16::MAX)) {
        return None;
    }
    // a whole number of pixels in u16's range, so the conversion is exact
    Some(i64::from(px as u16))
}

/// How FreeType loads the outlines under Qt at the device-pixel ratio `scale`.
fn load(scale: f32) -> Option<Load> {
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    #[allow(clippy::float_cmp, reason = "Qt hints at a ratio of exactly 1 only")]
    let one = scale == 1.0;
    Some(if one { Load::FontUnits } else { Load::Scaled })
}

/// A glyph's extent in 1/64 px widened outwards to whole pixels; `(0, 0)` for one without an
/// outline.
fn whole_pixels(extent: Option<(i64, i64)>) -> Option<(i64, i64)> {
    let Some((low, high)) = extent else {
        return Some((0, 0));
    };
    let low = low.checked_div_euclid(PIXEL)?;
    let high = ceil_pixel(high)?.checked_div_euclid(PIXEL)?;
    Some((low, high))
}

/// The scales of one face at one pixel size, as FreeType and HarfBuzz under Qt take them.
#[derive(Clone, Copy, Debug)]
struct Scale {
    /// FreeType's `x_scale`, `DivFix(px * 64, units_per_em)` (16.16).
    x_scale: i64,
    /// HarfBuzz's scale under Qt, `floor(px * 64 * 65536 / units_per_em)`.
    shaper: i64,
}

impl Scale {
    fn new(px: i64, units: i64) -> Option<Self> {
        if units <= 0 {
            return None;
        }
        let size = px.checked_mul(PIXEL)?;
        Some(Self {
            x_scale: div_fix(size, units)?,
            shaper: size.checked_mul(FIXED_ONE)?.checked_div_euclid(units)?,
        })
    }

    /// A glyph's own advance of `units`, FreeType's linear advance cut to 1/64 px.
    fn advance(self, units: i64) -> Option<i64> {
        mul_div(units, self.x_scale, PIXEL)?.checked_div_euclid(LINEAR_TO_26_6)
    }

    /// A shaper's adjustment of `units` (kerning, an offset), scaled and rounded to 1/64 px as
    /// HarfBuzz does.
    fn shaped(self, units: i64) -> Option<i64> {
        units
            .checked_mul(self.shaper)?
            .checked_add(FIXED_HALF)?
            .checked_div_euclid(FIXED_ONE)
    }
}

/// `value` (26.6) rounded to whole pixels, halves up, in whole pixels.
fn round_pixel(value: i64) -> Option<i64> {
    value.checked_add(HALF_PIXEL)?.checked_div_euclid(PIXEL)
}

/// `value` (26.6) rounded up to a whole pixel.
fn ceil_pixel(value: i64) -> Option<i64> {
    let rest = value.checked_rem_euclid(PIXEL)?;
    if rest == 0 {
        Some(value)
    } else {
        value.checked_add(PIXEL.checked_sub(rest)?)
    }
}

/// `a * b / c` rounded half away from zero, FreeType's `FT_MulDiv`.
fn mul_div(a: i64, b: i64, c: i64) -> Option<i64> {
    let negative = (a < 0) != (b < 0);
    let product = a.checked_abs()?.checked_mul(b.checked_abs()?)?;
    let c = c.checked_abs()?;
    let quotient = product.checked_add(c.checked_div(2)?)?.checked_div(c)?;
    if negative {
        quotient.checked_neg()
    } else {
        Some(quotient)
    }
}

/// `a * b / 65536` rounded half away from zero, FreeType's `FT_MulFix`.
fn mul_fix(a: i64, b: i64) -> Option<i64> {
    mul_div(a, b, FIXED_ONE)
}

/// `a * 65536 / b` rounded half away from zero, FreeType's `FT_DivFix`.
fn div_fix(a: i64, b: i64) -> Option<i64> {
    mul_div(a, FIXED_ONE, b)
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

    /// The fixture face Fira Mono Medium (SIL Open Font License 1.1,
    /// `tests/fixtures/fonts/FiraMono-LICENSE`): static, `glyf` with `loca` in the short form,
    /// 1000 units per em, 1485 glyphs.
    fn fira_mono() -> Vec<u8> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fonts/FiraMono-Medium.ttf");
        std::fs::read(path).expect("the fixture face")
    }

    /// The offset and length of table `tag` in a face's table directory.
    fn table(face: &[u8], tag: &[u8; 4]) -> (usize, usize) {
        let count = usize::from(u16::from_be_bytes([face[4], face[5]]));
        (0..count)
            .map(|i| &face[12 + 16 * i..28 + 16 * i])
            .find(|record| &record[..4] == tag)
            .map(|record| {
                let number = |at: usize| {
                    usize::try_from(u32::from_be_bytes(record[at..at + 4].try_into().unwrap()))
                        .unwrap()
                };
                (number(8), number(12))
            })
            .expect("the table")
    }

    /// Fira Mono's `loca` entry `index` (short form: the offset halved).
    fn loca(face: &[u8], index: usize) -> u16 {
        let (at, _) = table(face, b"loca");
        u16::from_be_bytes([face[at + 2 * index], face[at + 2 * index + 1]])
    }

    fn set_loca(face: &mut [u8], index: usize, value: u16) {
        let (at, _) = table(face, b"loca");
        face[at + 2 * index..at + 2 * index + 2].copy_from_slice(&value.to_be_bytes());
    }

    /// Fira Mono's "H" (glyph 43, its control box 71..529 units) and space (glyph 3), at their
    /// `hmtx` advances, and its combining acute (glyph 1406), whose advance is 0.
    const H: ShapedGlyph = ShapedGlyph {
        glyph_id: 43,
        x_advance: 600,
        x_offset: 0,
    };
    const SPACE: ShapedGlyph = ShapedGlyph {
        glyph_id: 3,
        x_advance: 600,
        x_offset: 0,
    };
    const ACUTE: ShapedGlyph = ShapedGlyph {
        glyph_id: 1406,
        x_advance: 0,
        x_offset: -300,
    };

    /// The rounding steps, each half away from zero as FreeType's, and the scales of a face of
    /// 1000 units at 13 px.
    #[test]
    fn the_fixed_point_steps_round_as_freetype() {
        assert_eq!(mul_div(3, 1, 2), Some(2));
        assert_eq!(mul_div(-3, 1, 2), Some(-2));
        assert_eq!(ceil_pixel(65), Some(128));
        assert_eq!(ceil_pixel(-65), Some(-64));
        assert_eq!(ceil_pixel(128), Some(128));
        let scale = Scale::new(13, 1000).map(|s| (s.x_scale, s.shaper));
        // DivFix(832, 1000) = round(54525.952); floor(832 * 65536 / 1000)
        assert_eq!(scale, Some((54_526, 54_525)));
        assert_eq!(Scale::new(13, 0).map(|s| s.x_scale), None);
    }

    /// An advance is cut, a kerning rounded; an extent is widened outwards to whole pixels.
    #[test]
    fn advances_are_cut_and_boxes_widened() {
        let scale = Scale::new(13, 1000).expect("a scale");
        // 572 units at 13 px: 7.436 px, cut to 1/64
        assert_eq!(scale.advance(572), Some(475));
        assert_eq!(scale.shaped(-20), Some(-17));
        // MulFix(-10, x_scale) = -8, MulFix(500, x_scale) = 416: -1 and 7 whole pixels
        assert_eq!(whole_pixels(Some((-8, 416))), Some((-1, 7)));
        assert_eq!(whole_pixels(None), Some((0, 0)));
    }

    /// Qt rounds the pixel size to hundredths first (measured): 12.4951 px is 12.50 and so 13,
    /// 12.4949 px 12.49 and so 12.
    #[test]
    fn a_pixel_size_is_rounded_to_hundredths_first() {
        assert_eq!(pixel_size(12.4951), Some(13));
        assert_eq!(pixel_size(12.4949), Some(12));
        assert_eq!(pixel_size(12.5), Some(13));
        assert_eq!(pixel_size(13.0), Some(13));
        assert_eq!(pixel_size(0.4), None);
        assert_eq!(pixel_size(65_535.4), Some(65_535));
        assert_eq!(pixel_size(65_536.0), None);
    }

    /// Each item boxed from its own start (M45): Fira Mono's "H" at 12 px is 460/64 px wide
    /// (7.1875) and boxed 0..7, so "HH" as one item is 8 + 7 = 15 wide, and as two 7.1875 + 7,
    /// 14; a later item that reaches less far (a space, boxed at its pen) leaves the width the
    /// earlier one's; items of no glyph with an advance are `0` wide, and a glyph refused in any
    /// item refuses the text.
    #[test]
    fn each_item_is_boxed_from_its_own_start() {
        let face = fira_mono();
        for scale in [1.0, 1.25] {
            let items = |items: &[&[ShapedGlyph]]| {
                qt_bounding_width_items(
                    &face,
                    0,
                    12.0,
                    scale,
                    items.iter().map(|item| item.iter().copied()),
                )
            };
            assert_eq!(qt_bounding_width(&face, 0, 12.0, scale, [H, H]), Some(15));
            assert_eq!(items(&[&[H, H]]), Some(15));
            assert_eq!(items(&[&[H], &[H]]), Some(14));
            assert_eq!(items(&[&[H, H], &[SPACE]]), Some(15));
            assert_eq!(items(&[]), Some(0));
            assert_eq!(items(&[&[], &[ACUTE]]), Some(0));
            let unknown = ShapedGlyph { glyph_id: 0, ..H };
            assert_eq!(items(&[&[H], &[unknown]]), None);
        }
    }

    /// An item whose glyph is boxed off its pen (the review of round 23's fonts, should 3):
    /// Fira Mono's period (glyph 987, its control box 203..396 units, 2.436..4.752 px at 12 px)
    /// is boxed 2..5, so its item, started at the pen 460/64 px (7.1875) after "H", is 5 − 2 = 3
    /// wide and "H", "." as two items 7.1875 + 3, 10; as one item the period's pen is rounded up
    /// to 8, and the width 8 + 5 = 13; the pen plus the box's right end, 12, would miss.
    #[test]
    fn an_item_s_own_width_is_its_box_from_its_left_end() {
        const PERIOD: ShapedGlyph = ShapedGlyph {
            glyph_id: 987,
            x_advance: 600,
            x_offset: 0,
        };
        let face = fira_mono();
        let parsed = Face::parse(&face, 0).expect("Fira Mono");
        let period = parsed.glyph_bounding_box(GlyphId(987)).expect("an outline");
        assert_eq!((period.x_min, period.x_max), (203, 396));
        assert_eq!(parsed.glyph_hor_advance(GlyphId(987)), Some(600));
        for scale in [1.0, 1.25] {
            let items = |items: &[&[ShapedGlyph]]| {
                qt_bounding_width_items(
                    &face,
                    0,
                    12.0,
                    scale,
                    items.iter().map(|item| item.iter().copied()),
                )
            };
            assert_eq!(items(&[&[H], &[PERIOD]]), Some(10), "{scale}");
            assert_eq!(items(&[&[H, PERIOD]]), Some(13), "{scale}");
        }
    }

    /// The items of the texts Qt's split was measured on (M45, K323; K251's symbols in a text of
    /// one item) and `None` for what it was not: other scripts, symbols and bidi controls, a symbol
    /// in a text of two items, a mark or a control with no item before it, a U+200F after no
    /// letter, a modifier letter outside a Latin item, any character but a space after U+200F
    /// before the next letter, and a space after U+200F before another script or the text's end
    /// (the review of round 24, M1: the eight texts UAX #9 would split otherwise or nothing
    /// measured covers).
    #[test]
    fn a_text_s_items_are_qt_s_where_they_were_measured() {
        let split = |text: &str| {
            qt_text_items(text).map(|items| {
                items
                    .into_iter()
                    .map(|range| text.get(range).expect("a char boundary").to_owned())
                    .collect::<Vec<_>>()
            })
        };
        let some = |parts: &[&str]| Some(parts.iter().map(|&part| part.to_owned()).collect());
        assert_eq!(split(""), some(&[]));
        assert_eq!(split("12, (3)"), some(&["12, (3)"]));
        assert_eq!(split("Echo"), some(&["Echo"]));
        assert_eq!(split(" Echo Ελλάδα"), some(&[" Echo ", "Ελλάδα"]));
        assert_eq!(split("Echo, Ελλάδα!"), some(&["Echo, ", "Ελλάδα!"]));
        assert_eq!(split("x Ελ x Ελ"), some(&["x ", "Ελ ", "x ", "Ελ"]));
        assert_eq!(split("12 Ελλάδα"), some(&["12 Ελλάδα"]));
        assert_eq!(
            split("Echo\u{301} Привет"),
            some(&["Echo\u{301} ", "Привет"])
        );
        assert_eq!(split("f\u{2b9}"), some(&["f\u{2b9}"]));
        assert_eq!(split("f\u{384}"), some(&["f", "\u{384}"]));
        assert_eq!(split("ϝf"), some(&["ϝ", "f"]));
        assert_eq!(
            split("a\u{200e}b\u{200f}"),
            some(&["a\u{200e}b", "\u{200f}"])
        );
        assert_eq!(
            split("Wolf\u{200f} Wolf"),
            some(&["Wolf", "\u{200f}", " Wolf"])
        );
        assert_eq!(
            split("Echo\u{200f}Ελλάδα"),
            some(&["Echo", "\u{200f}", "Ελλάδα"])
        );
        assert_eq!(split("ab\u{200f}cd"), some(&["ab", "\u{200f}", "cd"]));
        assert_eq!(split("a$b"), some(&["a$b"]));
        assert_eq!(split("Custom…"), some(&["Custom…"]));
        assert_eq!(split("<=> ^|~ +"), some(&["<=> ^|~ +"]));
        for text in [
            "かな",
            "漢字",
            "a漢",
            "a`b",
            "a$Ελ",
            "Ελ a…",
            "a\u{200f}b$",
            "a\u{200f}1b",
            "Wolf\u{200f} 12 Wolf",
            "a\u{200f}-b",
            "a\u{200f}%1b",
            "1\u{200f}a",
            " \u{200f}",
            "(\u{200f}a",
            "12\u{200f}Ελ",
            "a\u{a0}b",
            "a\u{663}",
            "a\u{202b}b",
            "a\u{2067}b",
            "a\u{61c}b",
            "\u{301}a",
            "\u{200e}a",
            "\u{200f}a",
            "a\u{200f}\u{200f}b",
            "a\u{200f}\u{301}b",
            "\u{3b1}\u{2b9}",
            "\u{2b9}a",
            "\u{3e3}",
            "\u{374}",
            "\u{37e}",
            "\u{d7}",
            "Echo\u{200f} Ελλάδα",
            "Echo\u{200f} ",
            "Echo\u{200f} \u{200f}",
            "1\u{200f} a",
            "a\u{200f} \u{200e}b",
            "a\u{200f} \u{301}b",
        ] {
            assert_eq!(qt_text_items(text), None, "{text:?}");
        }
    }

    /// K251 measured each text of `tests/fixtures/qt-bounding-width.txt` as one item (Noto Sans,
    /// `boundingRect` of the whole text): each is one item here too, its symbols among them.
    #[test]
    fn each_text_k251_measured_is_one_item() {
        let fixture = include_str!("../../tests/fixtures/qt-bounding-width.txt");
        let texts: Vec<&str> = fixture
            .lines()
            .filter(|line| !line.starts_with('#') && !line.starts_with("face\t"))
            .filter_map(|line| line.rsplit('\t').next())
            .collect();
        assert_eq!(texts.len(), 2396);
        for text in texts {
            let one = qt_text_items(text)
                .is_some_and(|items| items.len() == 1 && items.first() == Some(&(0..text.len())));
            assert!(one, "{text:?}");
        }
    }

    /// RESULT.md's worked example in K251, "Echo" in Noto Sans Regular at 10 pt (13 px): pens
    /// 0, 7.2188, 13.4531 and 21.4844 px, whole-pixel boxes E 1..7, c 0..6, h 1..7, o 0..8, so
    /// the right end 22 + 8 and the left end 0 + 1, a width of 29 where its advance is 29.34.
    /// The glyphs and advances are Qt's (`tests/fixtures/qt-bounding-width.txt`); the face is
    /// the system's, and where it is not static Noto Sans Regular the example is skipped.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn echo_is_the_worked_example() {
        let Some(system) = crate::fonts::system_face("Noto Sans", 400, crate::FontStyle::Normal)
        else {
            println!("skipped: no Noto Sans");
            return;
        };
        let face = Face::parse(&system.data, system.index).expect("the system face");
        let named = |id| {
            face.names()
                .into_iter()
                .find(|name| name.name_id == id && name.is_unicode())
                .and_then(|name| name.to_string())
        };
        let family = named(ttf_parser::name_id::FAMILY);
        let style = named(ttf_parser::name_id::SUBFAMILY);
        if family.as_deref() != Some("Noto Sans")
            || style.as_deref() != Some("Regular")
            || face.is_variable()
        {
            println!(
                "skipped: the system face is {family:?} {style:?}, not static Noto Sans Regular"
            );
            return;
        }
        let outlines = Outlines::new(&face).expect("glyf");
        let glyphs = [(40_u16, 556_i64), (70, 480), (75, 618), (82, 605)];
        let scale = Scale::new(13, 1000).expect("a scale");
        let mut pen = 0;
        let mut pens = Vec::new();
        let mut boxes = Vec::new();
        for (id, advance) in glyphs {
            pens.push(pen);
            let glyph = outlines.glyph(id, Load::FontUnits, scale.x_scale);
            let extent = glyph.expect("an outline").extent;
            boxes.push(whole_pixels(extent).expect("a whole-pixel box"));
            pen += scale.advance(advance).expect("an advance");
        }
        // 7.21875, 13.453125 and 21.484375 px
        assert_eq!(pens, [0, 462, 861, 1375]);
        assert_eq!(boxes, [(1, 7), (0, 6), (1, 7), (0, 8)]);
        let shaped = glyphs.map(|(glyph_id, x_advance)| ShapedGlyph {
            glyph_id,
            x_advance: i32::try_from(x_advance).expect("an advance"),
            x_offset: 0,
        });
        assert_eq!(
            qt_bounding_width(&system.data, system.index, 13.0, 1.0, shaped),
            Some(29)
        );
    }

    /// The face's own `head`, and nothing for bytes that are no face.
    #[test]
    fn units_per_em_is_the_face_s() {
        assert_eq!(units_per_em(&fira_mono(), 0), Some(1000));
        assert_eq!(units_per_em(b"not a face", 0), None);
        assert_eq!(units_per_em(&fira_mono(), 1), None);
    }

    /// Text without a glyph is no wider than nothing, and so is a space alone: its empty box
    /// stands at its pen, 0. "H" at 13 px is its box, 0..7 px (MulFix(71) = 59, MulFix(529) =
    /// 440 in 1/64 px).
    #[test]
    fn no_outline_is_no_width() {
        let face = fira_mono();
        for scale in [1.0, 2.0] {
            assert_eq!(qt_bounding_width(&face, 0, 13.0, scale, []), Some(0));
            assert_eq!(qt_bounding_width(&face, 0, 13.0, scale, [SPACE]), Some(0));
            assert_eq!(qt_bounding_width(&face, 0, 13.0, scale, [H]), Some(7));
        }
    }

    /// A glyph's offset moves its box, and its start is rounded up to a whole pixel from
    /// there: "H" 100 units right is at 83/64 px (floor((100 * 54525 + 32768) / 65536)), its
    /// right end 2 + 7 px and its left end 83/64, so (576 - 83 + 32) >> 6 = 8; 100 units left,
    /// -83/64, the right end -1 + 7 px, (384 + 83 + 32) >> 6 = 7.
    #[test]
    fn an_offset_moves_the_glyph_s_box() {
        let face = fira_mono();
        let right = ShapedGlyph { x_offset: 100, ..H };
        let left = ShapedGlyph {
            x_offset: -100,
            ..H
        };
        assert_eq!(qt_bounding_width(&face, 0, 13.0, 1.0, [right]), Some(8));
        assert_eq!(qt_bounding_width(&face, 0, 13.0, 1.0, [left]), Some(7));
    }

    /// A glyph without an advance, a mark, counts nowhere, however far it is placed: "H" with a
    /// combining acute 300 units left is as wide as "H", and the acute alone is no width.
    #[test]
    fn a_mark_takes_no_room() {
        let face = fira_mono();
        assert_eq!(qt_bounding_width(&face, 0, 13.0, 1.0, [H, ACUTE]), Some(7));
        assert_eq!(
            qt_bounding_width(&face, 0, 13.0, 2.0, [ACUTE, H, ACUTE]),
            Some(7)
        );
        assert_eq!(qt_bounding_width(&face, 0, 13.0, 1.0, [ACUTE]), Some(0));
    }

    /// A composite's box as Qt gave it (measured): "ŀ" (`ldot`, glyph 200, `l` with
    /// `dotaccent` 264 units right) at 11 px is 0..7 px at scale 1, where FreeType puts it
    /// together in font units (the dot's right end 637 units, 448/64 px), and 0..8 px at scale
    /// 2, where it scales the dot's points and the offset each (MulFix(373) + MulFix(264) = 263
    /// + 186 = 449/64 px); "Ὠ" (glyph 696) at 18 px is -2..11 and -1..11.
    #[test]
    fn a_composite_is_put_together_as_freetype_does_at_each_scale() {
        let data = fira_mono();
        let face = Face::parse(&data, 0).expect("the face");
        let outlines = Outlines::new(&face).expect("glyf");
        let pixels = |id, px, load| {
            let scale = Scale::new(px, 1000).expect("a scale");
            let glyph = outlines.glyph(id, load, scale.x_scale).expect("an outline");
            whole_pixels(glyph.extent).expect("a box")
        };
        assert_eq!(pixels(200, 11, Load::FontUnits), (0, 7));
        assert_eq!(pixels(200, 11, Load::Scaled), (0, 8));
        assert_eq!(pixels(696, 18, Load::FontUnits), (-2, 11));
        assert_eq!(pixels(696, 18, Load::Scaled), (-1, 11));
        let ldot = ShapedGlyph {
            glyph_id: 200,
            x_advance: 600,
            x_offset: 0,
        };
        assert_eq!(qt_bounding_width(&data, 0, 11.0, 1.0, [ldot]), Some(7));
        assert_eq!(qt_bounding_width(&data, 0, 11.0, 1.25, [ldot]), Some(8));
    }

    /// A glyph's place in `loca`: equal entries are a glyph without an outline; entries that
    /// run backwards, past `glyf`'s end or are missing, and data too short for a header, are
    /// `None`, not an empty glyph; a header of no contours is an empty glyph, as FreeType reads
    /// it. A space and "H" at 13 px: "H" at its pen, 499/64 px, its box 0..7, so the right end
    /// 8 + 7 px and (960 + 32) >> 6 = 15; "H" empty, the right end its pen rounded up, 8.
    #[test]
    fn an_unreadable_outline_is_none() {
        let face = fira_mono();
        let (start, end) = (loca(&face, 43), loca(&face, 44));
        assert!(start < end);
        let with = |change: &dyn Fn(&mut Vec<u8>)| {
            let mut face = face.clone();
            change(&mut face);
            qt_bounding_width(&face, 0, 13.0, 1.0, [SPACE, H])
        };
        assert_eq!(with(&|_| {}), Some(15));
        assert_eq!(with(&|face| set_loca(face, 44, start)), Some(8));
        assert_eq!(with(&|face| set_loca(face, 44, start - 1)), None);
        assert_eq!(with(&|face| set_loca(face, 44, start + 2)), None);
        let (_, glyf_length) = table(&face, b"glyf");
        let past = u16::try_from(glyf_length / 2 + 1).unwrap();
        assert_eq!(with(&|face| set_loca(face, 44, past)), None);
        assert_eq!(
            with(&|face| {
                let directory = 12 + 16 * 13;
                assert_eq!(&face[directory..directory + 4], b"loca");
                // 44 entries: glyph 43's second entry is missing
                face[directory + 12..directory + 16].copy_from_slice(&88_u32.to_be_bytes());
            }),
            None
        );
        assert_eq!(
            with(&|face| {
                let (glyf, _) = table(face, b"glyf");
                let at = glyf + 2 * usize::from(start);
                face[at..at + 2].copy_from_slice(&0_i16.to_be_bytes());
            }),
            Some(8)
        );
    }

    /// A composite whose component names a glyph past the face's is `None`.
    #[test]
    fn a_component_past_the_face_is_none() {
        let mut face = fira_mono();
        let (glyf, _) = table(&face, b"glyf");
        // ldot's first component record, after the 10-byte header: flags, then the glyph
        let at = glyf + 2 * usize::from(loca(&face, 200)) + 12;
        assert_eq!(u16::from_be_bytes([face[at], face[at + 1]]), 196);
        face[at..at + 2].copy_from_slice(&1485_u16.to_be_bytes());
        let ldot = ShapedGlyph {
            glyph_id: 200,
            x_advance: 600,
            x_offset: 0,
        };
        assert_eq!(qt_bounding_width(&face, 0, 11.0, 1.0, [ldot]), None);
    }

    /// A face with variation axes is `None`: its table directory naming an `fvar` is enough.
    #[test]
    fn a_variable_face_is_none() {
        let mut face = fira_mono();
        assert!(qt_bounding_width(&face, 0, 13.0, 1.0, [H]).is_some());
        let directory = 12 + 16 * 7;
        assert_eq!(&face[directory..directory + 4], b"fpgm");
        // `fvar` sorts where `fpgm` stood, between `cvt ` and `gasp`
        face[directory..directory + 4].copy_from_slice(b"fvar");
        assert_eq!(qt_bounding_width(&face, 0, 13.0, 1.0, [H]), None);
    }

    /// Fira Mono Medium (`usWeightClass` 500, `usWidthClass` 5, upright) with an `fvar` table of
    /// the one axis `tag` of the least, default and greatest values `values`, written where its
    /// `fpgm` stood (the directory's eighth record, between `cvt ` and `gasp`).
    fn fira_mono_with_axis(tag: &[u8; 4], values: [f64; 3]) -> Vec<u8> {
        let mut face = fira_mono();
        let (at, length) = table(&face, b"fpgm");
        let fixed = |value: f64| ((value * 65_536.0) as i32).to_be_bytes();
        let mut fvar = Vec::new();
        for value in [1_u16, 0, 16, 2, 1, 20, 0, 8] {
            fvar.extend(value.to_be_bytes());
        }
        fvar.extend(tag);
        for value in values {
            fvar.extend(fixed(value));
        }
        fvar.extend([0; 4]);
        assert!(fvar.len() <= length);
        face[at..at + fvar.len()].copy_from_slice(&fvar);
        let directory = 12 + 16 * 7;
        assert_eq!(&face[directory..directory + 4], b"fpgm");
        face[directory..directory + 4].copy_from_slice(b"fvar");
        let fvar_length = u32::try_from(fvar.len()).unwrap();
        face[directory + 12..directory + 16].copy_from_slice(&fvar_length.to_be_bytes());
        face
    }

    /// A face with variation axes is read for a caller that draws its default instance (M45,
    /// K323), where the weight, width and slant asked are its own and its axes are the measured
    /// face's, `wght` at the weight asked by default and `opsz` at its least value: then it
    /// measures as the face without axes; any other axis or default is `None`, and so is an
    /// `fvar` that does not read (here the `fpgm` renamed). A static face is read so too, for its
    /// own weight, width and slant.
    #[test]
    fn a_variable_face_is_read_at_its_default_instance_alone() {
        let plain = fira_mono();
        let at = |face: &[u8], weight, width, style| {
            TextWidthFace::at_default_instance(face, 0, weight, width, style)
                .map(|kept| kept.qt_bounding_width(13.0, 1.25, [H, H]))
        };
        let width = qt_bounding_width(&plain, 0, 13.0, 1.25, [H, H]);
        assert!(width.is_some());
        assert_eq!(at(&plain, 500, 5, FontStyle::Normal), Some(width));
        for (weight, width, style) in [
            (400, 5, FontStyle::Normal),
            (500, 4, FontStyle::Normal),
            (500, 5, FontStyle::Italic),
            (500, 5, FontStyle::Oblique),
            (500, 0, FontStyle::Normal),
        ] {
            assert_eq!(at(&plain, weight, width, style), None, "{weight} {width}");
        }
        for (tag, values, taken) in [
            (b"wght", [100.0, 500.0, 900.0], true),
            (b"wght", [100.0, 400.0, 900.0], false),
            (b"opsz", [14.0, 14.0, 32.0], true),
            (b"opsz", [6.0, 14.0, 32.0], false),
            (b"wdth", [75.0, 100.0, 125.0], false),
            (b"ital", [0.0, 0.0, 1.0], false),
            (b"slnt", [-10.0, 0.0, 0.0], false),
            (b"GRAD", [-50.0, 0.0, 50.0], false),
        ] {
            let face = fira_mono_with_axis(tag, values);
            assert!(TextWidthFace::new(&face[..], 0).is_none());
            assert_eq!(qt_bounding_width(&face, 0, 13.0, 1.25, [H, H]), None);
            let expected = taken.then_some(width);
            assert_eq!(
                at(&face, 500, 5, FontStyle::Normal),
                expected,
                "{tag:?} {values:?}"
            );
        }
        let mut unread = fira_mono();
        let directory = 12 + 16 * 7;
        unread[directory..directory + 4].copy_from_slice(b"fvar");
        assert_eq!(at(&unread, 500, 5, FontStyle::Normal), None);
    }

    /// A face whose table directory's tags do not rise strictly is `None`, as FreeType finds a
    /// table there (by a scan, the first record of a tag winning) where ttf-parser may not (by
    /// halves): a `DMAP` as the last record, which FreeType reads before the charmap and
    /// ttf-parser misses. In its place in the order, the `DMAP` is found: the glyphs' filing is
    /// not known (`None` at scale 1), the rest is measured.
    #[test]
    fn a_face_whose_directory_is_out_of_order_is_none() {
        let renamed = |record: usize, from: &[u8; 4]| {
            let mut face = fira_mono();
            let directory = 12 + 16 * record;
            assert_eq!(&face[directory..directory + 4], from);
            face[directory..directory + 4].copy_from_slice(b"DMAP");
            face
        };
        let last = renamed(17, b"prep");
        assert!(TextWidthFace::new(last.as_slice(), 0).is_none());
        for scale in [1.0, 1.25] {
            assert_eq!(
                qt_bounding_width(&last, 0, 13.0, scale, [H]),
                None,
                "{scale}"
            );
        }
        let first = renamed(0, b"DSIG");
        assert_eq!(qt_bounding_width(&first, 0, 13.0, 1.0, [H]), None);
        assert!(qt_bounding_width(&first, 0, 13.0, 1.25, [H]).is_some());
    }

    /// A kept face gives what each call that reads the face anew gives, at each scale and again
    /// once its glyphs are filed; it is none for a face no text can be measured in.
    #[test]
    fn a_kept_face_measures_as_a_face_read_anew() {
        let data = fira_mono();
        let kept = TextWidthFace::new(data.clone(), 0).expect("the face");
        let arrow = ShapedGlyph {
            glyph_id: Face::parse(&data, 0)
                .expect("the face")
                .glyph_index('→')
                .expect("an arrow")
                .0,
            ..H
        };
        for _ in 0..2 {
            for scale in [1.0, 1.25, 2.0] {
                for glyphs in [vec![H], vec![SPACE, H, ACUTE], vec![H, arrow]] {
                    assert_eq!(
                        kept.qt_bounding_width(13.0, scale, glyphs.clone()),
                        qt_bounding_width(&data, 0, 13.0, scale, glyphs),
                        "{scale}"
                    );
                }
            }
        }
        assert_eq!(kept.qt_bounding_width(13.0, 1.0, [arrow]), None);
        assert!(kept.qt_bounding_width(13.0, 2.0, [arrow]).is_some());
        assert!(TextWidthFace::new(&b"not a face"[..], 0).is_none());
        assert!(TextWidthFace::new(&data[..], 1).is_none());
    }

    /// A kept face shows its bytes' length and its index, not its bytes.
    #[test]
    fn a_kept_face_shows_not_its_bytes() {
        let data = fira_mono();
        let kept = TextWidthFace::new(Arc::<[u8]>::from(data.as_slice()), 0).expect("the face");
        assert_eq!(
            format!("{kept:?}"),
            format!("TextWidthFace {{ bytes: {}, index: 0, .. }}", data.len())
        );
    }

    /// What the rule cannot follow is `None`: bytes that are no face, `.notdef`, a glyph id
    /// beyond the face's, a size of no whole pixel or beyond FreeType's, and a ratio that is no
    /// positive number.
    #[test]
    fn what_cannot_be_measured_is_none() {
        let face = fira_mono();
        assert_eq!(qt_bounding_width(b"not a face", 0, 13.0, 1.0, [H]), None);
        let notdef = ShapedGlyph { glyph_id: 0, ..H };
        assert_eq!(qt_bounding_width(&face, 0, 13.0, 1.0, [H, notdef]), None);
        let beyond = ShapedGlyph {
            glyph_id: 1485,
            ..H
        };
        assert_eq!(qt_bounding_width(&face, 0, 13.0, 1.0, [beyond]), None);
        for size in [0.4, -13.0, f32::NAN, f32::INFINITY, 65_536.0] {
            assert_eq!(qt_bounding_width(&face, 0, size, 1.0, [H]), None, "{size}");
        }
        for scale in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(
                qt_bounding_width(&face, 0, 13.0, scale, [H]),
                None,
                "{scale}"
            );
        }
        assert!(qt_bounding_width(&face, 0, 12.6, 1.0, [H]).is_some());
    }

    /// Fira Mono's box drawing "─" (U+2500, glyph 1232, its control box to 605 units, its
    /// advance 600), which FreeType's auto-hinter files under no Latin script.
    const BOX: ShapedGlyph = ShapedGlyph {
        glyph_id: 1232,
        x_advance: 600,
        x_offset: 0,
    };

    /// The natural width is the advances' sum and the last glyph's overhang, rounded up: at 12
    /// px each advance is 460/64 px (floor(MulDiv(600, 50332, 64) / 1024)); "─" reaches
    /// MulFix(605) = 465/64, 8 px, past its advance rounded, (461 + 32) >> 6 = 7, so "H─" is
    /// ceil((920 + 64) / 64) = 16 where its advances alone are 15; "─H" ends in "H", whose box
    /// (to 406/64, 7 px) stays within its advance, and "─ " in a space: 15. A last glyph
    /// without an outline adds nothing whether the text ends in white space or not (a no-break
    /// space): "─ " and " " are 15 and 8 both ways. At a scale of 1 the overhang of "─", which
    /// the auto-hinter files under no Latin script, is refused; before the last glyph it is not
    /// boxed, nor as the last glyph where the caller says the last cluster starts with white
    /// space (15).
    #[test]
    fn the_last_glyph_s_overhang_is_added() {
        let face = fira_mono();
        for scale in [1.25, 2.0] {
            assert_eq!(
                qt_natural_width(&face, 0, 12.0, scale, [H, BOX], Some('─')),
                Some(16)
            );
        }
        assert_eq!(
            qt_natural_width(&face, 0, 12.0, 1.0, [H, BOX], Some('─')),
            None
        );
        assert_eq!(
            qt_natural_width(&face, 0, 12.0, 1.0, [H, BOX], Some(' ')),
            Some(15)
        );
        assert_eq!(
            qt_natural_width(&face, 0, 12.0, 1.0, [BOX, H], Some('H')),
            Some(15)
        );
        for last in [' ', '\u{a0}'] {
            assert_eq!(
                qt_natural_width(&face, 0, 12.0, 1.0, [BOX, SPACE], Some(last)),
                Some(15),
                "{last:?}"
            );
            assert_eq!(
                qt_natural_width(&face, 0, 12.0, 1.0, [SPACE], Some(last)),
                Some(8),
                "{last:?}"
            );
        }
        assert_eq!(qt_natural_width(&face, 0, 12.0, 1.0, [], None), Some(0));
    }

    /// Fira Mono's `hmtx` left side bearing of `glyph` set to `bearing` (each of its 1485
    /// glyphs has its own metrics).
    fn set_bearing(face: &mut [u8], glyph: usize, bearing: i16) {
        let (at, _) = table(face, b"hmtx");
        face[at + 4 * glyph + 2..at + 4 * glyph + 4].copy_from_slice(&bearing.to_be_bytes());
    }

    /// A glyph whose `hmtx` left side bearing is not its header's `xMin`, which FreeType moves
    /// by the difference, is refused (the fonts review of round 6, must 2): "H" (`xMin` 71)
    /// given a bearing of 21, in both widths; at its own bearing it reads.
    #[test]
    fn a_bearing_other_than_the_box_s_left_is_none() {
        let mut face = fira_mono();
        assert!(qt_bounding_width(&face, 0, 12.0, 2.0, [H]).is_some());
        assert!(qt_natural_width(&face, 0, 12.0, 2.0, [H], Some('H')).is_some());
        set_bearing(&mut face, 43, 21);
        assert_eq!(qt_bounding_width(&face, 0, 12.0, 2.0, [H]), None);
        assert_eq!(qt_natural_width(&face, 0, 12.0, 2.0, [H], Some('H')), None);
        assert_eq!(
            qt_natural_width(&face, 0, 12.0, 2.0, [SPACE, H], Some('H')),
            None
        );
    }

    /// Fira Mono with "H" made a composite of the one component "I" (glyph 46, its box 92..508
    /// units, its bearing 92, its advance H's) moved `dx` units right and marked
    /// `USE_MY_METRICS` (with `ARGS_ARE_WORDS` and `ARGS_ARE_XY_VALUES`, 0x0203), its header's
    /// box I's moved by `dx`, and its `hmtx` bearing `bearing`.
    fn h_of_i_moved(dx: i16, bearing: i16) -> Vec<u8> {
        let mut face = fira_mono();
        let (glyf, _) = table(&face, b"glyf");
        let h = glyf + 2 * usize::from(loca(&face, 43));
        let i = glyf + 2 * usize::from(loca(&face, 46));
        assert_eq!(face[i + 2..i + 4], 92_i16.to_be_bytes());
        assert_eq!(face[i + 6..i + 8], 508_i16.to_be_bytes());
        let mut data = (-1_i16).to_be_bytes().to_vec();
        data.extend((92 + dx).to_be_bytes());
        data.extend_from_slice(&face[i + 4..i + 6]);
        data.extend((508 + dx).to_be_bytes());
        data.extend_from_slice(&face[i + 8..i + 10]);
        data.extend(0x0203_u16.to_be_bytes());
        data.extend(46_u16.to_be_bytes());
        data.extend(dx.to_be_bytes());
        data.extend(0_i16.to_be_bytes());
        assert!(2 * usize::from(loca(&face, 44) - loca(&face, 43)) >= data.len());
        face[h..h + data.len()].copy_from_slice(&data);
        set_bearing(&mut face, 43, bearing);
        face
    }

    /// A composite that takes a component's advance (`USE_MY_METRICS`) is drawn where the
    /// component's offset puts it: FreeType takes the component's phantom points as it loaded
    /// them, before the offset moves its points, so the offset is not in the shift (FreeType
    /// 2.15.0 `ttgload.c` `load_truetype_glyph`, `TT_Process_Composite_Component`). Measured on
    /// Qt 6.12.1, alike at scales 1, 1.25 and 2 (`use_my_metrics.py` in the 0.8.3 work folder's
    /// `kde-measure/text-bounding-width/`): "H" as "I" moved 100 units right is 8, 7 and 8 px
    /// wide at 15, 16 and 18 px, moved 150 left 5, 7 and 11 at 10, 16 and 23 px; unmoved, as a
    /// shift by the offset would draw it, 7, 8 and 9, and 6, 8 and 10. With I's own bearing,
    /// not its new box's left, it is refused.
    #[test]
    fn a_use_my_metrics_component_s_offset_moves_its_outline_alone() {
        for (dx, sizes, widths) in [
            (100, [15.0, 16.0, 18.0], [8, 7, 8]),
            (-150, [10.0, 16.0, 23.0], [5, 7, 11]),
        ] {
            let face = h_of_i_moved(dx, 92 + dx);
            for scale in [1.0, 1.25, 2.0] {
                for (px, width) in sizes.into_iter().zip(widths) {
                    assert_eq!(
                        qt_bounding_width(&face, 0, px, scale, [H]),
                        Some(width),
                        "{dx} {scale} {px}"
                    );
                }
            }
            let face = h_of_i_moved(dx, 92);
            assert_eq!(qt_bounding_width(&face, 0, 13.0, 2.0, [H]), None);
        }
    }

    /// A glyph that takes another glyph's advance is refused where that glyph's `hmtx` bearing
    /// is not its `xMin`, which FreeType's shift then holds (the fonts review of round 7, minor
    /// 1): "H" as "I" unmoved (its bearing 92, its `xMin`) reads, and with I's bearing set to 50
    /// it is refused, H's own bearing still its `xMin`.
    #[test]
    fn a_bearing_other_than_the_box_s_left_of_the_glyph_whose_advance_it_takes_is_none() {
        let mut face = h_of_i_moved(0, 92);
        assert!(qt_bounding_width(&face, 0, 13.0, 2.0, [H]).is_some());
        assert!(qt_natural_width(&face, 0, 13.0, 2.0, [H], Some('H')).is_some());
        set_bearing(&mut face, 46, 50);
        assert_eq!(qt_bounding_width(&face, 0, 13.0, 2.0, [H]), None);
        assert_eq!(qt_natural_width(&face, 0, 13.0, 2.0, [H], Some('H')), None);
    }

    /// A glyph that takes the advance of a component with a header and no contour is refused
    /// where that component's bearing is not 0 (the fonts reviews of rounds 7 and 8, must 2 and
    /// a minor): FreeType takes such a glyph's box as 0, so its `hmtx` bearing alone shifts the
    /// outline (`load_truetype_glyph`, `tt_loader_set_pp`), and its header's `xMin` is no box's
    /// left. "H" made a composite, marked `USE_MY_METRICS`, of glyph 44 cut to a header of no
    /// contour, `xMin` 50, or of the space (glyph 3, no data), and of "I" (glyph 46), H's header
    /// and bearing I's box's left, 92: with that component's bearing 50 FreeType draws I 50
    /// units right, and it is refused; with its bearing 0 nothing moves I, and "H" is as wide as
    /// "I".
    #[test]
    fn a_component_of_no_contour_whose_advance_a_glyph_takes_moves_it_by_its_bearing() {
        let h_of_nothing_and_i = |nothing: u16, bearing: i16| {
            let mut face = fira_mono();
            let (glyf, _) = table(&face, b"glyf");
            let h = glyf + 2 * usize::from(loca(&face, 43));
            if nothing == 44 {
                let m = glyf + 2 * usize::from(loca(&face, 44));
                let mut header = 0_i16.to_be_bytes().to_vec();
                for value in [50_i16, 0, 50, 0] {
                    header.extend(value.to_be_bytes());
                }
                face[m..m + header.len()].copy_from_slice(&header);
            } else {
                let at = usize::from(nothing);
                assert_eq!(loca(&face, at), loca(&face, at + 1));
            }
            set_bearing(&mut face, usize::from(nothing), bearing);
            let mut data = Vec::new();
            for value in [-1_i16, 92, 0, 508, 690] {
                data.extend(value.to_be_bytes());
            }
            for (flags, glyph) in [(0x0223_u16, nothing), (0x0003, 46)] {
                data.extend(flags.to_be_bytes());
                data.extend(glyph.to_be_bytes());
                data.extend([0; 4]);
            }
            assert!(2 * usize::from(loca(&face, 44) - loca(&face, 43)) >= data.len());
            face[h..h + data.len()].copy_from_slice(&data);
            set_bearing(&mut face, 43, 92);
            face
        };
        let i = ShapedGlyph { glyph_id: 46, ..H };
        for nothing in [44, 3] {
            let moved = h_of_nothing_and_i(nothing, 50);
            let unmoved = h_of_nothing_and_i(nothing, 0);
            for scale in [1.0, 2.0] {
                assert_eq!(qt_bounding_width(&moved, 0, 13.0, scale, [H]), None);
                assert_eq!(
                    qt_natural_width(&moved, 0, 13.0, scale, [H], Some('H')),
                    None
                );
                let alone = qt_bounding_width(&unmoved, 0, 13.0, scale, [i]);
                assert!(alone.is_some());
                assert_eq!(qt_bounding_width(&unmoved, 0, 13.0, scale, [H]), alone);
                assert_eq!(
                    qt_natural_width(&unmoved, 0, 13.0, scale, [H], Some('H')),
                    qt_natural_width(&unmoved, 0, 13.0, scale, [i], Some('I'))
                );
            }
        }
    }

    /// Fira Mono with its space given the outline of "─" (and its bearing, -5), so that it
    /// reaches past its advance.
    fn overhanging_space() -> Vec<u8> {
        let mut face = fira_mono();
        let (start, end) = (loca(&face, 1232), loca(&face, 1233));
        set_loca(&mut face, 3, start);
        set_loca(&mut face, 4, end);
        set_bearing(&mut face, 3, -5);
        face
    }

    /// The space of no advance, as a shaper holds a character it shows nothing of.
    const NO_ADVANCE_SPACE: ShapedGlyph = ShapedGlyph {
        x_advance: 0,
        ..SPACE
    };

    /// Qt adds no overhang where the last cluster starts with white space, which the caller says
    /// (K263; the fonts reviews of rounds 7 and 8, must 1): Fira Mono's space given the outline of
    /// "─" reaches past its advance, so "H " ends at the advances' 15 where the last cluster
    /// starts with white space, a space, an ideographic space, and at 16, the overhang added,
    /// where it starts with a no-break space; before the end the space adds no overhang. A
    /// cluster that starts with a space and ends in a mark, the space's glyph then not the last,
    /// adds none either: 15. Where the last cluster starts with a combining mark or U+200D, which
    /// join the cluster before, with U+2028 or a line feed, which end the line, or the caller
    /// cannot say, it is refused; and whatever the glyphs where it starts with a tab or a carriage
    /// return, which Qt lays out as the space whatever their glyph (the hard review of round 9,
    /// must 1), or with a form feed or a paragraph separator, which Qt gives no width, where the
    /// glyphs do not show which is theirs: of no advance, or with an advance and a mark joined to
    /// it, which Qt does not count (the hard review of round 11, must 1).
    #[test]
    fn white_space_at_the_end_adds_no_overhang() {
        let face = overhanging_space();
        for last in [' ', '\u{3000}', '\u{b}', '\u{85}'] {
            assert_eq!(
                qt_natural_width(&face, 0, 12.0, 2.0, [H, SPACE], Some(last)),
                Some(15),
                "{last:?}"
            );
        }
        assert_eq!(
            qt_natural_width(&face, 0, 12.0, 2.0, [H, SPACE], Some('\u{a0}')),
            Some(16)
        );
        assert_eq!(
            qt_natural_width(&face, 0, 12.0, 2.0, [SPACE, H], Some('H')),
            Some(15)
        );
        assert_eq!(
            qt_natural_width(&face, 0, 12.0, 2.0, [H, SPACE, ACUTE], Some(' ')),
            Some(15)
        );
        for last in [
            Some('\u{301}'),
            Some('\u{200d}'),
            Some('\u{2028}'),
            Some('\n'),
            Some('\u{c}'),
            Some('\u{2029}'),
            Some('\t'),
            Some('\r'),
            None,
        ] {
            assert_eq!(
                qt_natural_width(&face, 0, 12.0, 2.0, [H, SPACE], last),
                None,
                "{last:?}"
            );
        }
        for last in ['\t', '\r', '\u{c}', '\u{2029}'] {
            for glyphs in [
                &[H, SPACE, ACUTE][..],
                &[H, NO_ADVANCE_SPACE],
                &[H, NO_ADVANCE_SPACE, ACUTE],
                &[H],
                &[],
            ] {
                assert_eq!(
                    qt_natural_width(&face, 0, 12.0, 2.0, glyphs.iter().copied(), Some(last)),
                    None,
                    "{last:?} {glyphs:?}"
                );
            }
        }
    }

    /// Every white end of the measured table (K263, Qt's made face, after "H" of no overhang and
    /// after "X" of 40 px) replayed in Fira Mono at 12 px, scale 2, its space overhanging
    /// ([`overhanging_space`]) in the place of the character's own glyph, "H" in the place of
    /// Qt's "H" and "─", which overhangs a pixel, in the place of "X" (the hard review of round
    /// 9, should 4). Where Qt added the glyph's advance alone, 40 px, the width is the two
    /// advances, 15, or refused; where Qt added nothing, U+000C and U+2029, it is refused, the
    /// glyph with its advance or at no advance (the hard review of round 11, must 1); a tab and a
    /// carriage return are refused either way.
    #[test]
    fn every_white_end_qt_measured_is_qt_s_width_or_refused() {
        let face = overhanging_space();
        let mut checked = 0_usize;
        for (plain, other, letter) in [("H", "X", H), ("X", "H", BOX)] {
            for (c, width, _) in measured("made", plain, other) {
                if !qt_is_space(c) {
                    continue;
                }
                let added = (width / 40.0).round();
                assert!((width - added * 40.0).abs() < 0.5, "{plain} {c:?} {width}");
                let refused = matches!(c, '\t' | '\r');
                let advance = if added == 1.0 {
                    (!refused).then_some(15)
                } else {
                    assert!(added == 0.0, "{plain} {c:?} {width}");
                    None
                };
                let natural =
                    |glyph| qt_natural_width(&face, 0, 12.0, 2.0, [letter, glyph], Some(c));
                assert_eq!(natural(SPACE), advance, "{plain} {c:?}");
                if added == 0.0 || refused {
                    assert_eq!(natural(NO_ADVANCE_SPACE), None, "{plain} {c:?}");
                }
                checked += 1;
            }
        }
        assert_eq!(checked, 26);
    }

    /// A last cluster that starts with a character of general category Cf is refused, whatever
    /// the glyphs, by its category: Qt holds the space glyph at no advance in the place of the
    /// zero-width ones and adds its overhang, and lays out U+00AD with the glyph of U+002D, else of
    /// U+2010, else its own, where a shaper may drop the character or give it its own glyph, so
    /// the glyphs do not show which (the hard review of round 9, should 2: "f" and U+200B, glyphs
    /// "f" alone, were 7 px against Qt's 5; of round 11, should 2: Noto Sans's U+00AD is glyph 16,
    /// the hyphen-minus); and so is one Unicode 16.0.0 does not assign, which
    /// Qt 6.12.1 reads by Unicode 17.0, where U+1ACF is a mark (its minor).
    #[test]
    fn a_format_character_or_an_unassigned_one_at_the_end_is_refused() {
        let face = fira_mono();
        let natural = |glyphs: &[ShapedGlyph], last: char| {
            qt_natural_width(&face, 0, 12.0, 2.0, glyphs.iter().copied(), Some(last))
        };
        assert_eq!(
            get_general_category('\u{1acf}'),
            GeneralCategory::Unassigned
        );
        for last in [
            '\u{ad}',
            '\u{200b}',
            '\u{200c}',
            '\u{2060}',
            '\u{feff}',
            '\u{180e}',
            '\u{e0001}',
            '\u{1acf}',
            '\u{378}',
        ] {
            for glyphs in [&[BOX][..], &[BOX, SPACE], &[BOX, NO_ADVANCE_SPACE], &[]] {
                assert_eq!(natural(glyphs, last), None, "{last:?} {glyphs:?}");
            }
        }
        assert_eq!(natural(&[BOX], '─'), Some(9));
        assert_eq!(qt_text_end("a\u{1acf}"), None);
        assert_eq!(qt_text_end("a\u{378}"), None);
    }

    /// The half of a pixel rounds up (`(x + 32) >> 6`), below it down, from either side of 0.
    #[test]
    fn a_whole_pixel_rounds_halves_up() {
        assert_eq!(round_pixel(31), Some(0));
        assert_eq!(round_pixel(32), Some(1));
        assert_eq!(round_pixel(96), Some(2));
        assert_eq!(round_pixel(-32), Some(0));
        assert_eq!(round_pixel(-33), Some(-1));
    }

    /// A text wider than its box starts left of it, the floor taken toward minus infinity:
    /// `(640 − 1001) / 2` is −180.5, so −181/64 px (not measured).
    #[test]
    fn a_text_wider_than_its_box_starts_left_of_it() {
        assert_eq!(qt_centred_pen_x(0.0, 10.0, 1001), -2.828_125);
        assert_eq!(qt_centred_pen_x(5.0, 10.0, 1001), 2.171_875);
        // 16 + 4 + 31, made even 32, in 40: floor(-12 / 2) = -6, the pen
        // floor((32 x 64 - 1984) / 2) / 64 = 0.5 right of -6 + 16 + 4
        assert_eq!(
            qt_push_button_with_icon_x(40.0, 16.0, 4.0, 31, 1984),
            (-6.0, 14.5)
        );
    }

    /// A text that ends in a mark is refused, its overhang not measured; a mark before the end
    /// adds nothing. What the bounding width refuses the natural width refuses, the filing
    /// apart.
    #[test]
    fn a_natural_width_refuses_what_it_cannot_follow() {
        let face = fira_mono();
        let natural = |size: f32, scale: f32, glyphs: &[ShapedGlyph]| {
            qt_natural_width(&face, 0, size, scale, glyphs.iter().copied(), Some('H'))
        };
        assert_eq!(natural(13.0, 2.0, &[H, ACUTE]), None);
        assert_eq!(natural(13.0, 2.0, &[ACUTE]), None);
        assert_eq!(natural(13.0, 2.0, &[ACUTE, H]), natural(13.0, 2.0, &[H]));
        assert_eq!(
            qt_natural_width(b"not a face", 0, 13.0, 1.0, [H], Some('H')),
            None
        );
        let notdef = ShapedGlyph { glyph_id: 0, ..H };
        assert_eq!(natural(13.0, 1.0, &[notdef, H]), None);
        let beyond = ShapedGlyph {
            glyph_id: 1485,
            ..H
        };
        assert_eq!(natural(13.0, 1.0, &[beyond]), None);
        assert_eq!(natural(0.4, 1.0, &[H]), None);
        assert_eq!(natural(13.0, f32::NAN, &[H]), None);
        let kept = TextWidthFace::new(&face[..], 0)
            .and_then(|kept| kept.qt_natural_width(13.0, 1.0, [H, SPACE], Some(' ')));
        assert_eq!(kept, Some(16));
    }

    /// The measured table (K263, `tests/fixtures/qt-white-space.txt`) in `face`, each character
    /// after the letter `plain` (no overhang) and after `overhanging`: the character, the width
    /// Qt gave it after `plain` past the letter's own advance in px (`QFontMetricsF`'s), and
    /// whether the overhang Qt added follows the letter before, `overhanging`'s.
    fn measured(face: &str, plain: &str, overhanging: &str) -> Vec<(char, f64, bool)> {
        let fixture = include_str!("../../tests/fixtures/qt-white-space.txt");
        let number = |field: &str| field.parse::<f64>().expect(field);
        let mut advance = std::collections::HashMap::new();
        let mut added = Vec::new();
        for line in fixture.lines().filter(|line| !line.starts_with('#')) {
            let fields: Vec<&str> = line.split('\t').collect();
            let base = fields[2].trim_matches('\'');
            match fields[0] {
                "BASE" => {
                    let lines = fields[10].trim_matches(|c| "[()]".contains(c));
                    let parts: Vec<f64> = lines.split(", ").map(number).collect();
                    advance.insert((fields[1], base), (parts[0], parts[1] - parts[0]));
                }
                "S" => {
                    let code = u32::from_str_radix(&fields[3][2..], 16).unwrap();
                    let c = char::from_u32(code).unwrap();
                    let (before, _) = advance[&(fields[1], base)];
                    added.push((fields[1], base, c, number(fields[12]) - before));
                }
                other => panic!("{other:?}"),
            }
        }
        let (_, overhang) = advance[&(face, overhanging)];
        let after = |letter: &str, c: char| {
            added
                .iter()
                .find(|(at, base, of, _)| *at == face && *base == letter && *of == c)
                .map(|(.., width)| *width)
                .unwrap()
        };
        let chars: Vec<(char, f64, bool)> = added
            .iter()
            .filter(|(at, base, ..)| *at == face && *base == plain)
            .map(|(_, _, c, width)| {
                let follows = (after(overhanging, *c) - width - overhang).abs() < 0.5;
                (*c, *width, follows)
            })
            .collect();
        assert_eq!(chars.len(), 26, "{face}");
        chars
    }

    /// Qt's white space at a line's end is every character of the measured table (K263) after
    /// which it added no overhang in the face it made (the text's advances alone, 0 or 40 px past
    /// "H"'s), and none after which it added the character's own glyph's, the space glyph's, or
    /// the letter's before; in Noto Sans, none after which it added the letter's before. The
    /// characters the table does not hold that are white space by the same rule (U+2001 to
    /// U+2009 but U+2007) are, and the zero-width ones are not.
    #[test]
    fn white_space_is_what_qt_adds_no_overhang_after() {
        for (c, width, follows) in measured("made", "H", "X") {
            let none = !follows && [0.0, 40.0].iter().any(|at: &f64| (width - at).abs() < 0.5);
            assert_eq!(qt_is_space(c), none, "{c:?}");
        }
        for (c, _, follows) in measured("noto", "H", "f") {
            assert!(!(follows && qt_is_space(c)), "{c:?}");
        }
        assert!(qt_is_space('\u{2001}') && qt_is_space('\u{2009}'));
        assert!(!qt_is_space('\u{feff}') && !qt_is_space('\u{200b}') && !qt_is_space('x'));
    }

    /// The end of every text of the measured table (K263): where the overhang Qt added follows
    /// the letter before (X's 40 px, f's 2), the end is refused: [`qt_text_end`] gives none, or
    /// the character it gives [`qt_natural_width`] refuses; elsewhere it gives the character.
    #[test]
    fn the_end_is_qt_s_for_every_measured_character() {
        let refused = |text: &str| qt_text_end(text).is_none_or(overhang_before);
        let mut checked = 0_usize;
        for (face, plain, overhanging) in [("made", "H", "X"), ("noto", "H", "f")] {
            for (c, _, follows) in measured(face, plain, overhanging) {
                for base in [plain, overhanging] {
                    let text = format!("{base}{c}");
                    assert_eq!(refused(&text), follows, "{face} {text:?}");
                    if !follows {
                        assert_eq!(qt_text_end(&text), Some(c), "{face} {text:?}");
                    }
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 104);
    }

    /// The text's end from the text alone: its last character, but one whose cluster starts
    /// before it as HarfBuzz joins it (the hard review of round 9, should 3): a combining mark,
    /// U+200D, a halfwidth katakana sound mark, an emoji modifier, a tag, the second regional
    /// indicator of a pair, and any character after U+200D; and nothing in an empty text.
    #[test]
    fn a_text_ends_in_its_last_character_of_its_own() {
        assert_eq!(qt_text_end("Wolf"), Some('f'));
        assert_eq!(qt_text_end("Wolf "), Some(' '));
        assert_eq!(qt_text_end("e\u{301}"), None);
        assert_eq!(qt_text_end("\u{915}\u{93e}"), None);
        assert_eq!(qt_text_end("f\u{200d}"), None);
        assert_eq!(qt_text_end("f\u{200c}"), Some('\u{200c}'));
        assert_eq!(qt_text_end(""), None);
        assert_eq!(qt_text_end("\u{ff76}\u{ff9e}"), None);
        assert_eq!(qt_text_end("\u{ff76}\u{ff9f}"), None);
        assert_eq!(qt_text_end("\u{ff76}"), Some('\u{ff76}'));
        assert_eq!(qt_text_end("\u{1f44d}\u{1f3fd}"), None);
        assert_eq!(qt_text_end("\u{1f3f4}\u{e0067}\u{e007f}"), None);
        assert_eq!(qt_text_end("\u{1f1ed}"), Some('\u{1f1ed}'));
        assert_eq!(qt_text_end("\u{1f1ed}\u{1f1fa}"), None);
        assert_eq!(
            qt_text_end("\u{1f1ed}\u{1f1fa}\u{1f1e9}"),
            Some('\u{1f1e9}')
        );
        assert_eq!(qt_text_end("\u{1f1ed}\u{1f1fa}\u{1f1e9}\u{1f1ea}"), None);
        assert_eq!(qt_text_end("a\u{1f1e9}"), Some('\u{1f1e9}'));
        assert_eq!(qt_text_end("\u{1f468}\u{200d}\u{1f469}"), None);
        assert_eq!(qt_text_end("a\u{200d}b"), None);
    }

    /// The space's advance at 13 px: floor(MulDiv(600, 54526, 64) / 1024) = 499/64 px, 8 px
    /// rounded; glyph 0 and a glyph beyond the face's are refused.
    #[test]
    fn the_space_s_advance_is_rounded_halves_up() {
        let face = fira_mono();
        assert_eq!(qt_space_advance(&face, 0, 13.0, SPACE.glyph_id), Some(8));
        assert_eq!(qt_space_advance(&face, 0, 13.0, 0), None);
        assert_eq!(qt_space_advance(&face, 0, 13.0, 1485), None);
        assert_eq!(qt_space_advance(&face, 0, 0.4, SPACE.glyph_id), None);
        let kept = TextWidthFace::new(&face[..], 0).expect("the face");
        assert_eq!(kept.qt_space_advance(13.0, SPACE.glyph_id), Some(8));
    }

    /// A label's mnemonics stripped, borrowed where it holds none.
    #[test]
    fn mnemonics_are_stripped() {
        assert!(matches!(qt_strip_mnemonics("Wolf"), Cow::Borrowed("Wolf")));
        assert_eq!(qt_strip_mnemonics("&Datei && Öffnen&"), "Datei & Öffnen");
        assert_eq!(qt_strip_mnemonics("&&&"), "&");
    }

    /// Every label of probe Q17 (kde-more.md K599 to K604, K616 to K626): its key and its
    /// underlines, each range in the text `qt_strip_mnemonics` shows and holding the marked
    /// character.
    #[test]
    fn a_label_s_mnemonic_is_its_first_mark() {
        /// A label, the text shown, its key and the starts and ends of its underlines.
        type Label = (
            &'static str,
            &'static str,
            Option<char>,
            &'static [(usize, usize)],
        );
        let labels: [Label; 21] = [
            ("&Fi&le", "File", Some('F'), &[(0, 1), (2, 3)]),
            ("N&e&w", "New", Some('e'), &[(1, 2), (2, 3)]),
            ("Go& Home", "Go Home", Some(' '), &[(2, 3)]),
            ("Sp& ace", "Sp ace", Some(' '), &[(2, 3)]),
            ("End&", "End", None, &[]),
            ("Last&", "Last", None, &[]),
            ("A&&B", "A&B", None, &[]),
            ("&&&Copy", "&Copy", Some('C'), &[(1, 2)]),
            ("&save", "save", Some('s'), &[(0, 1)]),
            ("x&Y", "xY", Some('Y'), &[(1, 2)]),
            ("&edit", "edit", Some('e'), &[(0, 1)]),
            ("&Édition", "Édition", Some('É'), &[(0, 2)]),
            ("&Öffnen", "Öffnen", Some('Ö'), &[(0, 2)]),
            ("&файл", "файл", Some('ф'), &[(0, 2)]),
            ("Gro&up", "Group", Some('u'), &[(3, 4)]),
            ("&Name:", "Name:", Some('N'), &[(0, 1)]),
            ("&Checkable", "Checkable", Some('C'), &[(0, 1)]),
            ("&Tabs", "Tabs", Some('T'), &[(0, 1)]),
            ("&Wrap", "Wrap", Some('W'), &[(0, 1)]),
            ("Fi&le", "File", Some('l'), &[(2, 3)]),
            ("New", "New", None, &[]),
        ];
        for (label, shown, key, underlines) in labels {
            let underlines: Vec<Range<usize>> =
                underlines.iter().map(|&(start, end)| start..end).collect();
            assert_eq!(qt_strip_mnemonics(label), shown, "{label}");
            let mnemonic = qt_mnemonic(label);
            assert_eq!(mnemonic.as_ref().map(|(c, _)| *c), key, "{label}");
            assert_eq!(
                mnemonic.map(|(_, range)| range),
                underlines.first().cloned(),
                "{label}"
            );
            assert_eq!(qt_mnemonic_underlines(label), underlines, "{label}");
            for range in &underlines {
                let marked = shown.get(range.clone()).and_then(|s| s.chars().next());
                assert!(
                    qt_mnemonic_marks(label)
                        .iter()
                        .any(|(c, r)| r == range && Some(*c) == marked),
                    "{label} {range:?}"
                );
            }
        }
        let others = [
            "&Paste",
            "&Zoom",
            "&Undo",
            "&Redo",
            "&File",
            "&Open",
            "&Close",
            "&Help",
            "&About",
            "&Save",
            "&Send",
            "S&how",
            "&Format",
            "&Favorites",
            "&Bold",
            "&New",
            "&Print",
            "&Delete",
            "&Duplicate",
            "&Tools",
            "&Xray",
            "&Empty",
            "&Handbook",
            "&Apply",
            "&Red",
            "&Green",
            "&Keep",
            "&Pretty",
            "&Mute",
            "&Mirror",
            "&Find",
            "&Visible",
            "&Other",
            "&Hidden",
            "&Visual",
            "&View",
            "&Edit",
        ];
        for label in others {
            let shown = qt_strip_mnemonics(label);
            let (key, range) = qt_mnemonic(label).unwrap_or((' ', 0..0));
            assert_eq!(
                shown.get(range).and_then(|s| s.chars().next()),
                Some(key),
                "{label}"
            );
            assert_eq!(qt_mnemonic_underlines(label).len(), 1, "{label}");
        }
    }
}
