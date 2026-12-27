//! Where KDE's Qt draws a mnemonic's line and how thick, from the face's own tables
//! (kde-more.md K667 to K674, probe QU; K707 to K710, probe Q26; K1020 to K1030, probe Q46,
//! K674's open items): the line's band in device
//! pixels, where a label's rect cuts it, and whether it is antialiased, for the piece
//! [`crate::fonts::qt_mnemonic_pieces`] splits off for the marked character.

use std::ops::Range;

use ttf_parser::{Face, Tag};

use super::{PIXEL, Scale, ceil_pixel, mul_fix, pixel_size, round_pixel, tags_rise};
use crate::FontHinting;
use crate::fonts::qt_line_pair::{LinePair, outline_pair};

/// Where a mnemonic's line is drawn, which decides whether KDE's Qt antialiases it (K639, K671).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MnemonicLineHost {
    /// A menu bar's title: the line is antialiased (K612, K639, K671).
    MenuBarTitle,
    /// A menu's entry, a context menu's among them: not antialiased (K613, K639, K671).
    MenuEntry,
    /// A control's label: not antialiased. QU measured push buttons and check boxes (K667 to
    /// K669), Q26 radio buttons and left-aligned labels with a buddy too (K709, K710); K627 saw
    /// one solid row, as a band that is not antialiased gives, under group boxes and a tab bar,
    /// whose rows were not checked against the rule (K674); K1029 (probe Q46) checked them, and
    /// a menu's entries, light and dark at 1, 1.25, 1.5 and 2: the rule's rows in 97 or 98 of 98
    /// lines on 11 controls in 7 faces.
    Control,
    /// A text-only tool button's label: not antialiased, its rows and columns the rule's (K1029,
    /// probe Q46). Where its button's rect would cut its line was not measured (K1028: no line
    /// built passed the button's edge), so [`QtMnemonicLine::cut_to_label`] refuses a cut that
    /// takes anything off it.
    ToolButton,
}

/// A mnemonic's line as KDE's Qt draws it ([`qt_mnemonic_line`]): a band across the device
/// pixels, each edge in device pixels from the window's top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct QtMnemonicLine {
    /// The band's top edge.
    pub top: f32,
    /// The band's height: the line's thickness times the scale.
    pub height: f32,
    /// The band's left edge.
    pub left: f32,
    /// The band's right edge.
    pub right: f32,
    /// Whether Qt antialiases the band (a menu bar's title, K671): each device row is covered by
    /// the band's overlap with it, the text's colour over the fill at that coverage, every column
    /// the band overlaps painted. Where not, the band is painted solid in the text's colour on
    /// the rows and columns [`QtMnemonicLine::aliased_rows`] and
    /// [`QtMnemonicLine::aliased_columns`] give.
    pub antialiased: bool,
    /// Whether the face's line is thicker than 1 logical pixel (`QFontMetricsF::lineWidth`).
    wide: bool,
    /// Whether the line's pixel size, scale and pen are among those probe Q38 read a wide line's
    /// first column at (K856, K857): [`HALF_READ_PIXEL_SIZES`], [`HALF_READ_SCALES`] and a pen
    /// of at most [`HALF_READ_LAST_RUN_PEN`] or one of [`HALF_READ_HIGH_PENS`].
    half_read: bool,
    /// Where the line is drawn.
    host: MnemonicLineHost,
}

/// The pixel sizes probe Q38 read a wide line starting on a device half at: kde-breeze's caption,
/// body and fixed font, the calendar's title, the section heading and the dialog's title, 8, 10,
/// 11, 12 and 13.5 pt at 96 dpi, `QFontInfo::pixelSize` 11, 13, 15, 16 and 18 (K856, K857).
const HALF_READ_PIXEL_SIZES: [i64; 5] = [11, 13, 15, 16, 18];

/// The scales probe Q38 read a wide line starting on a device half at (K857).
const HALF_READ_SCALES: [f32; 3] = [1.25, 1.5, 1.75];

/// The last whole logical pen of the run of pens probe Q38 read a wide line starting on a device
/// half at, every such pen from the first (K857: 2 to 254 at 1.25 and 1.75, 1 to 255 at 1.5).
const HALF_READ_LAST_RUN_PEN: f64 = 255.0;

/// The whole logical pens probe Q38 read past that run (K857); the pens between were not read.
const HALF_READ_HIGH_PENS: [f64; 6] = [510.0, 511.0, 1022.0, 1023.0, 2046.0, 2047.0];

/// The device x from which probe Q38 read a wide line's first column at an exact half never
/// painted (K857); below it the column was painted in some lines and not in others (K858).
const HALF_READ_FROM: f32 = 16.0;

impl QtMnemonicLine {
    /// The device rows Qt paints a band that is not antialiased on: those whose centre lies
    /// below its top and not below its bottom, `top < k + 0.5 <= top + height` (K668: the 71
    /// images whose band edge fell on a half pixel all follow it). `None` for an antialiased band.
    #[must_use]
    pub fn aliased_rows(&self) -> Option<Range<i64>> {
        if self.antialiased {
            return None;
        }
        centres_within(self.top, self.top + self.height)
    }

    /// The device columns Qt paints a band that is not antialiased on: those whose centre lies
    /// right of its left edge and not right of its right edge, `left < k + 0.5 <= right` (K669).
    /// `None` for an antialiased band, and where the left edge lies exactly on a half pixel and
    /// the line is thicker than 1 logical pixel, but for the inputs probe Q38 read there: the
    /// first column was seen both painted and not (K669, at a scale of 1.25; with a line of 1
    /// pixel it is never painted, as the rule gives), and no rule was found for it (K785: painted
    /// or not by the face and the size, and sometimes the pen's x; Qt's own line of widths 3, 5,
    /// 6 and 7 device pixels is painted there or not by its length and its start's binary
    /// magnitude, of widths 1, 2 and 4 never at 1.25). Q38 read 25 families at the pixel sizes
    /// 11, 13, 15, 16 and 18 and the scales 1.25, 1.5 and 1.75 with whole pens up to 255 and at
    /// 510, 511, 1022, 1023, 2046 and 2047: from
    /// a device x of 16 the first column was never painted (K857: 132155 lines), as the rule
    /// gives, so the rule answers there; below it some lines painted it and others did not, with
    /// no rule found (K858), and at 24 pt and above it was painted at 17.5 (K785), so it stays
    /// `None` there and at sizes, scales and pens not read; probe Q46 read 21 faces more and found
    /// no rule either (K1030: a wide line's left end on a half at 1.25 painted in 965 images and
    /// not in 1185). A right end on a half is painted, as the rule gives, in 3546 of 3562 images
    /// (K1030).
    #[must_use]
    pub fn aliased_columns(&self) -> Option<Range<i64>> {
        let on_half = (f64::from(self.left) - 0.5).fract() == 0.0;
        let read = self.half_read && self.left >= HALF_READ_FROM;
        if self.antialiased || (self.wide && on_half && !read) {
            return None;
        }
        centres_within(self.left, self.right)
    }

    /// This line cut at its label's rect, whose left and right edges `start` and `end` are in
    /// device pixels (the scale times the logical edges), as KDE's Qt cuts it where the label's
    /// marked character kerns with a neighbour: the pieces the label is drawn in
    /// ([`crate::fonts::qt_mnemonic_pieces`]) have advances that sum to more than the unsplit
    /// text's (K637, K638), whether or not they still fit the rect (K670: Liberation Sans
    /// `&View`'s title at a scale of 1.25, pieces 28.125 wide in a content rect of 29, its band
    /// from 242.5 cut to 243, a tie this cut refuses, below). Where the pieces sum to the unsplit
    /// advance, or to less, the line is
    /// not cut, and this is not to be called ([`qt_mark_kerns`] says which, within half a font
    /// unit): Noto Sans `&File` at a scale of 1.25 keeps its line's first
    /// column, 137, where a title edge at 137.5 lies; a mark whose pieces sum narrower keeps its
    /// line whole in every host and at scales 1, 1.25 and 2 (K727). That the kerning makes Qt cut
    /// is the reading of QU's lines (every cut line's glyphs moved, no uncut one's did; K670) and
    /// of probe Q35's titles, whose 8 bands of a mark that does not kern (Noto Sans `&File` at
    /// 1.25) keep the column a cut at the rect would take (K786). The cut takes off only what
    /// passes the rect: every cut band of Q35's titles passes the content's edge and none was cut
    /// inside it (K787, which reads those titles' cuts as the overflow's; the two readings hold
    /// together, a kerning mark's band cut where it passes the rect).
    ///
    /// The cut applies only at an edge the band passes, its start left of `start` or its end
    /// right of `end`; a band that ends exactly at an edge keeps its own column there (K1027,
    /// probe Q46: 510 of 512 titles, light and dark at 1, 1.25, 1.5 and 2). A title's band
    /// (antialiased) is cut at the edge rounded to a whole pixel, halves up, and painted whole up
    /// to it (DejaVu Sans `&File`'s title edge at 137.5: from 138; 222.5 and 247.5 likewise;
    /// K1027 at both edges). A band that is not antialiased is cut at the edge rounded so too,
    /// where K1028's lines tell the rounding from the edge's floor and ceiling: a check box's, a
    /// radio button's or a menu entry's label rect ends at its start plus the label's laid-out
    /// width rounded up to a whole logical pixel (DejaVu Sans `T&o`, 13.6875 wide from 24, ends
    /// at 38, K670, K709); a `QLabel`'s line is cut at the widget's rect, a centred label's on
    /// both sides and a left-aligned one's on the right, the device edge the scale times the
    /// logical one rounded, halves up (K1028, probe Q46: every line that passes an edge, at 1,
    /// 1.25, 1.5 and 2, the edge's fraction 0, a quarter, a half or three quarters; floored or
    /// ceiled edges fit fewer lines; K710's 20 lines in wider labels passed none); a checkable
    /// group box's line at its title's left (K1028: Fira Sans `&Checkable`, the "C" at 823.98,
    /// its line from 824, where rounding and ceiling agree). An infinite edge is no edge: `start`
    /// of minus infinity, `end` of plus infinity.
    ///
    /// A push button's line is cut by [`QtMnemonicLine::cut_to_push_button`], not here (K708).
    ///
    /// Where nothing of the band is left the band comes back of no width, no line drawn. `None`
    /// where the cut is of a kind that was not measured: an antialiased band that starts exactly
    /// at `start` on a device half (K1027: of 46 such bands, the 38 whose mark does not kern by
    /// [`qt_mark_kerns`] keep the column, uncut; of the 8 whose mark kerns 4 drop it, Noto Sans
    /// `&AV` at 20 pt and Liberation Sans `&View` at 10 pt, light and dark at 1.25, as K670's
    /// `&View` title, from 242.5 cut to 243, and 4 keep it, Fira Sans `&File` at 1.25 and
    /// `&Edit` at 1.5, light and dark; no known input tells the 4 that drop from the 4 that
    /// keep, so K670's measured 243 is a case this cut does not predict), a tool button's band the
    /// cut would shorten
    /// ([`MnemonicLineHost::ToolButton`]), and a band that is not antialiased passing an edge
    /// whose rounding against its ceiling K1028 left open (a fraction below a half, not 0 or a
    /// quarter); and where an edge is not a number, or `start` is plus infinity or `end` minus
    /// infinity.
    #[must_use]
    pub fn cut_to_label(self, start: f32, end: f32) -> Option<Self> {
        let no_edge = start.is_nan()
            || end.is_nan()
            || (start.is_infinite() && start > 0.0)
            || (end.is_infinite() && end < 0.0);
        if no_edge {
            return None;
        }
        let passes_start = self.left < start;
        let passes_end = self.right > end;
        if self.host == MnemonicLineHost::ToolButton && (passes_start || passes_end) {
            return None;
        }
        #[allow(
            clippy::float_cmp,
            reason = "the tie K1027 read is a band starting exactly at the edge"
        )]
        let tie = self.left == start && (f64::from(start) - 0.5).fract() == 0.0;
        if self.antialiased && tie {
            return None;
        }
        let mut cut = self;
        if passes_start {
            cut.left = cut.left.max(cut_edge(start, self.antialiased)?);
        }
        if passes_end {
            cut.right = cut.right.min(cut_edge(end, self.antialiased)?);
        }
        cut.right = cut.right.max(cut.left);
        Some(cut)
    }

    /// This line cut at a push button's rect less 2 logical pixels on each side, as KDE's Qt cuts
    /// a push button's line (K708): `left` and `right` the button's left and right edges in device
    /// pixels (the scale times the logical edges), `scale` the device-pixel ratio; the band keeps
    /// what lies from `left + 2 × scale` to `right − 2 × scale`. Qt cuts so whether or not the
    /// label's mark kerns: Noto Sans `&Apply`, whose mark kerns with nothing, in a button 35 wide
    /// is cut 2 pixels at its left; at a button's natural width nothing is cut (the rule gives
    /// 350 of 352 lines of push buttons, light, at scales 1 and 2, 52 of them cut; the 2 others,
    /// Hebrew `&קובץ` at scale 2, whose `ק`'s descender crosses the line, have the rule's ends).
    ///
    /// Not measured: scales 1.25 and 1.5, dark, whether the glyphs of a label wider than the
    /// button are cut there too, an antialiased band (a push button's is not), a push button cut
    /// right to left (every cut measured was left to right; the right-to-left buttons were too
    /// wide to cut), and a push button with an icon, whose text's rect is not the button's.
    ///
    /// Where nothing of the band is left the band comes back of no width, no line drawn. `None`
    /// for an antialiased band (a menu bar title's), where an edge or the scale is not a finite
    /// number, the scale is not positive, or `right` lies left of `left`.
    #[must_use]
    pub fn cut_to_push_button(self, left: f32, right: f32, scale: f32) -> Option<Self> {
        let valid = left.is_finite()
            && right.is_finite()
            && scale.is_finite()
            && scale > 0.0
            && right >= left;
        if self.antialiased || !valid {
            return None;
        }
        let inset = 2.0 * f64::from(scale);
        let mut cut = self;
        cut.left = cut.left.max((f64::from(left) + inset) as f32);
        cut.right = cut.right.min((f64::from(right) - inset) as f32);
        cut.right = cut.right.max(cut.left);
        Some(cut)
    }
}

/// The device column a label's edge at `value` cuts a band at ([`QtMnemonicLine::cut_to_label`]):
/// the edge rounded to a whole pixel, halves up (K1027, K1028). For a band that is not
/// antialiased, `None` where the edge's fraction is below a half and not 0 or a quarter: K1028
/// told rounding from flooring and ceiling on edges of a scale times a whole logical pixel at 1,
/// 1.25, 1.5 and 2 (fractions 0, a quarter, a half and three quarters), and its one other edge,
/// the checkable group box's title at 823.98, lies where rounding and ceiling agree; `None` where
/// `value` is not finite.
fn cut_edge(value: f32, antialiased: bool) -> Option<f32> {
    let value = f64::from(value);
    if !value.is_finite() {
        return None;
    }
    let rounded = (value + 0.5).floor() as f32;
    let fraction = value - value.floor();
    #[allow(
        clippy::float_cmp,
        reason = "the fractions K1028 measured are exact in binary"
    )]
    let measured = fraction == 0.0 || fraction == 0.25 || fraction >= 0.5;
    (antialiased || measured).then_some(rounded)
}

/// The whole pixels whose centre lies in `(low, high]`; `None` where an edge is not finite or
/// beyond `i64`.
fn centres_within(low: f32, high: f32) -> Option<Range<i64>> {
    let first = whole(f64::from(low) - 0.5)?.checked_add(1)?;
    let end = whole(f64::from(high) - 0.5)?.checked_add(1)?;
    Some(first..end.max(first))
}

/// `value` rounded down to a whole number; `None` where it is not finite or beyond `i64`.
fn whole(value: f64) -> Option<i64> {
    let floor = value.floor();
    // i64's range as f64: its ends are powers of two and exact
    (floor.is_finite() && floor >= -(2.0_f64.powi(63)) && floor < 2.0_f64.powi(63))
        .then_some(floor as i64)
}

/// The figures of a face that place its mnemonic's line, in font units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Underline {
    /// `head`'s `unitsPerEm`.
    units_per_em: i64,
    /// `post`'s `underlinePosition`, negative below the baseline.
    position: i64,
    /// `post`'s `underlineThickness`.
    thickness: i64,
    /// The descent Qt lays a line by, positive below the baseline (K175).
    descent: i64,
}

impl Underline {
    /// A face's figures; `None` as [`qt_mnemonic_line`] says.
    fn of(face: &Face<'_>) -> Option<Self> {
        let metrics = face.underline_metrics()?;
        let thickness = i64::from(metrics.thickness);
        if thickness < 0 {
            return None;
        }
        Some(Self {
            units_per_em: i64::from(face.units_per_em()),
            position: i64::from(metrics.position),
            thickness,
            descent: i64::from(qt_pair(face)?.descent),
        })
    }
}

/// The ascent and descent Qt takes from a face's tables to lay a line, in font units: the KDE
/// reader's pick (kde-more.md K175) for a face without embedded bitmaps: OS/2's pair where the
/// table has 78 bytes, its typo ascender and descender where `fsSelection` has
/// `USE_TYPO_METRICS` (bit 7), else its win ascent and descent, else `hhea`'s ascender and
/// descender where the table has 10 bytes, each pair taken only where it is not 0 and 0
/// (K1023, probe Q46: Roboto's tables without OS/2 and with a 68-byte OS/2 take hhea's pair at
/// 44 of 44 sizes, the line's rule exact at 1, 1.25, 1.5 and 2). `None`
/// for a face with embedded bitmaps (an `EBLC`, `CBLC` or `bdat` table that is not empty: Qt
/// keeps FreeType's metrics there, with which no line was measured) and where the pair taken
/// sums to 0 or less or none is.
fn qt_pair(face: &Face<'_>) -> Option<LinePair> {
    let raw = face.raw_face();
    let table = |tag: &[u8; 4]| raw.table(Tag::from_bytes(tag));
    if [b"EBLC", b"CBLC", b"bdat"]
        .into_iter()
        .any(|tag| table(tag).is_some_and(|bytes| !bytes.is_empty()))
    {
        return None;
    }
    outline_pair(table(b"hhea"), table(b"OS/2"))
}

/// `units` font units at the whole pixel size `px` of a face of `units_per_em`, in 1/64 px, cut
/// toward zero as Qt cuts a face's ascent and descent (K173); `None` where there are no units
/// per em or the figure leaves `i64`.
fn cut_units(units: i64, px: i64, units_per_em: i64) -> Option<i64> {
    if units_per_em <= 0 {
        return None;
    }
    let fixed = (units as f64 * px as f64 / units_per_em as f64 * PIXEL as f64).trunc();
    // i64's range as f64: its ends are powers of two and exact
    (!fixed.is_nan() && fixed.abs() < 2.0_f64.powi(63)).then_some(fixed as i64)
}

/// `units` font units at the whole pixel size `px` of a face of `units_per_em`, rounded to a
/// whole pixel, halves up, in 1/64 px: `round(units × px / unitsPerEm)`, as Qt takes a face's
/// ascent and descent under hinting medium or full at a scale of 1 (kde-more.md K783); `None`
/// where there are no units per em or a figure leaves `i64`.
fn round_units(units: i64, px: i64, units_per_em: i64) -> Option<i64> {
    if units_per_em <= 0 {
        return None;
    }
    let twice = units.checked_mul(px)?.checked_mul(2)?;
    let whole = twice
        .checked_add(units_per_em)?
        .checked_div_euclid(units_per_em.checked_mul(2)?)?;
    whole.checked_mul(PIXEL)
}

/// Whether Qt takes a face's ascent and descent in whole pixels: under the hint style medium or
/// full at a scale of exactly 1 (kde-more.md K783: medium and full alike, slight as with no
/// hinting set; K1024: the style `Xft.hintstyle` sets, which KDE's default preference follows,
/// none unhinted; K175, K176: at 1.25 and 2 nothing is rounded). `None` where `hinting` is
/// `None`: a hinting not read is not taken for one.
fn whole_metrics(hinting: Option<FontHinting>, scale: f32) -> Option<bool> {
    #[allow(clippy::float_cmp, reason = "Qt hints at a ratio of exactly 1 only")]
    let one = scale == 1.0;
    let hinted = matches!(hinting?, FontHinting::Medium | FontHinting::Full);
    Some(one && hinted)
}

/// A face's ascent or descent of `units` at the whole pixel size `px`, in 1/64 px: rounded to a
/// whole pixel where `whole` ([`round_units`]), else cut to 1/64 px ([`cut_units`]).
fn line_metric(units: i64, px: i64, units_per_em: i64, whole: bool) -> Option<i64> {
    if whole {
        round_units(units, px, units_per_em)
    } else {
        cut_units(units, px, units_per_em)
    }
}

/// Qt's ascent of a face at a size (`QFontMetricsF::ascent`), in logical pixels: how far below
/// the top of the line box Qt lays a text in the face draws its baseline, unrounded (kde-more.md
/// K672, probe QU: every one of 9856 images of seven faces at 44 sizes, drawn from tops of 0,
/// 0.25, 0.5 and 0.75 logical pixels at scales 1, 1.25, 1.5 and 2, has its baseline at the top
/// plus this ascent, the same at every scale). A connector that lays a label's line box at a
/// top `y` takes `y` plus this as the label's unrounded baseline, the one
/// [`qt_mnemonic_line`] takes, whatever device row it then draws the glyphs on (K673).
///
/// The ascent is the face's, from its tables as the KDE reader takes a face's line metrics
/// (K175: OS/2's typo or win pair, by its `USE_TYPO_METRICS` bit, else `hhea`'s), scaled to the
/// size and cut to 1/64 px toward zero (K173; QU's seven faces each one whole number of units so
/// cut at all their sizes). It is the one Qt takes at KDE's default hinting, light, and where
/// the probe's session had no fonts.conf of its own (K783: the same at 70 of 70 sizes): with
/// hinting medium or full at a scale of 1
/// Qt rounds a face's line metrics to whole pixels (K175; K783: the ascent and the descent each
/// `round(units × px / unitsPerEm)`, Noto Sans and DejaVu Sans at 70 of 70 sizes), which this
/// does not give: [`qt_line_ascent_hinted`] takes the hinting and gives it.
/// A face with variation axes is read at its default instance; the caller answers for drawing
/// it there ([`crate::fonts::TextWidthFace::at_default_instance`]).
///
/// `face` and `index` are the face's file and its index in it, `size_px` the size as
/// [`crate::fonts::qt_bounding_width`] takes it. `None` where the face does not parse or its
/// table directory's tags do not rise strictly, has embedded bitmaps, no ascent and descent
/// pair or one that sums to 0 or less, or 0 units per em; where the size is refused as
/// [`crate::fonts::qt_bounding_width`] refuses it.
#[must_use]
pub fn qt_line_ascent(face: &[u8], index: u32, size_px: f32) -> Option<f32> {
    let face = Face::parse(face, index).ok()?;
    if !tags_rise(&face) {
        return None;
    }
    let px = pixel_size(size_px)?;
    let ascent = cut_units(
        i64::from(qt_pair(&face)?.ascent),
        px,
        i64::from(face.units_per_em()),
    )?;
    Some((ascent as f64 / PIXEL as f64) as f32)
}

/// [`qt_line_ascent`] under the system's font hinting `hinting`
/// ([`crate::TextRendering::hinting`]) at the device-pixel ratio `scale`: where the hint style is
/// medium or full and the scale exactly 1, Qt takes the face's ascent rounded to a whole pixel,
/// halves up, `round(units × px / unitsPerEm)` (kde-more.md K783, probe Q35: Noto Sans and DejaVu
/// Sans at 70 of 70 sizes, medium and full alike; K1024, probe Q46: QU's seven faces, the hint
/// style set by `Xft.hintstyle`, 308 of 308 face sizes); elsewhere (slight, none or another
/// scale: K783, K175, K176) [`qt_line_ascent`]'s. The baseline lies this far below the line
/// box's top under hinting too (K1024: the rule's rows hold in 9856 of 9856 images with the
/// hinted metrics).
///
/// `None` as [`qt_line_ascent`] says, where `scale` is not a positive number, and where
/// `hinting` is `None`: a hinting the reader did not read is not taken for light.
#[must_use]
pub fn qt_line_ascent_hinted(
    face: &[u8],
    index: u32,
    size_px: f32,
    scale: f32,
    hinting: Option<FontHinting>,
) -> Option<f32> {
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    let face = Face::parse(face, index).ok()?;
    if !tags_rise(&face) {
        return None;
    }
    let px = pixel_size(size_px)?;
    let ascent = line_metric(
        i64::from(qt_pair(&face)?.ascent),
        px,
        i64::from(face.units_per_em()),
        whole_metrics(hinting, scale)?,
    )?;
    Some((ascent as f64 / PIXEL as f64) as f32)
}

/// Qt's font height of a face at a size (`QFontMetrics::height`), in whole logical pixels: the
/// ascent and the descent as [`qt_line_ascent`] takes them, each cut to 1/64 px, then each
/// rounded to a whole pixel, halves up, and summed (kde-more.md K173: `((a64 + 32) div 64) +
/// ((d64 + 32) div 64)`; measured, Noto Sans 15, 17, 18, 19, 20, 22, 24, 26 and 28 at 11, 12,
/// 13, 14, 15, 16, 18, 19 and 21 px, Hack 13, 14, 15, 16, 18, 19, 21, 22 and 24). It is not the
/// text line Qt lays a line at (`QTextLine::height`, the sum rounded up), which is one more at
/// some sizes (Noto Sans 20 at 14 px). A rich-text bullet's size is a third of it
/// ([`crate::RichTextLayout::bullet_size`], K793: 13 to 43 read beside the discs).
///
/// Taken at KDE's default hinting, light, as [`qt_line_ascent`]: with hinting medium or full at a
/// scale of 1 Qt rounds the face's line metrics to whole pixels first (K173, K783), where the
/// two roundings may part; the font height was not measured so.
///
/// `None` where [`qt_line_ascent`] refuses the face or the size; where the height is below 0
/// or beyond `u32`.
#[must_use]
pub fn qt_font_height(face: &[u8], index: u32, size_px: f32) -> Option<u32> {
    let face = Face::parse(face, index).ok()?;
    if !tags_rise(&face) {
        return None;
    }
    let px = pixel_size(size_px)?;
    let units_per_em = i64::from(face.units_per_em());
    let pair = qt_pair(&face)?;
    let whole = |units: i32| round_pixel(cut_units(i64::from(units), px, units_per_em)?);
    let height = whole(pair.ascent)?.checked_add(whole(pair.descent)?)?;
    u32::try_from(height).ok()
}

/// Whether a label's marked character kerns, so that KDE's Qt cuts its mnemonic's line at the
/// label's rect ([`QtMnemonicLine::cut_to_label`], K670): whether the widths of the pieces the
/// label is drawn in ([`crate::fonts::qt_mnemonic_pieces`]), summed, exceed the unsplit text's
/// width. `pieces` and `unsplit` are those widths in logical pixels, measured from 0 (not pen
/// positions), at `size_px` in the face `face` and `index`.
///
/// A kern is a whole number of the face's units, so two sums that differ by half a unit at the
/// whole pixel size Qt uses or less are the same width summed in another order, not a kern: a
/// connector's sums of floating-point advances differ so by a rounding (a title whose mark does
/// not kern, at a fractional x, is then not cut, as K670's Noto Sans `&File` keeps its line's
/// first column). `Some(true)` where `pieces` exceeds `unsplit` by more than half a unit,
/// `Some(false)` where it does not: within half a unit, or less (K727, measured: where the pieces
/// sum narrower Qt draws the line whole in push buttons, check boxes, radio buttons, labels with
/// a buddy, menu bar titles and menu entries at scales 1, 1.25 and 2). `None` where a width is
/// not finite or is negative, and where the face or the size is refused as [`qt_line_ascent`]
/// refuses them.
#[must_use]
pub fn qt_mark_kerns(
    face: &[u8],
    index: u32,
    size_px: f32,
    pieces: f32,
    unsplit: f32,
) -> Option<bool> {
    if !(pieces.is_finite() && unsplit.is_finite() && pieces >= 0.0 && unsplit >= 0.0) {
        return None;
    }
    let face = Face::parse(face, index).ok()?;
    if !tags_rise(&face) {
        return None;
    }
    let px = pixel_size(size_px)?;
    let units_per_em = face.units_per_em();
    if units_per_em == 0 {
        return None;
    }
    let half_unit = 0.5 * px as f64 / f64::from(units_per_em);
    let over = f64::from(pieces) - f64::from(unsplit);
    Some(over > half_unit)
}

/// Where KDE's Qt draws the mnemonic's line under a marked character, and how thick
/// (kde-more.md K667 to K673, probe QU: Qt 6.12.1, Breeze; every one of 9856 images of seven
/// faces at 44 sizes, four sub-pixel tops, antialiased and not, at scales 1, 1.25, 1.5 and 2;
/// 160 of 160 lines under menu bar titles, menu entries, push buttons and check boxes, the 9 of
/// them a kerned label moves cut with [`QtMnemonicLine::cut_to_label`]; and 144 of 144 lines
/// under titles, check boxes and entries whose marked letter kerns, and their twins).
///
/// `face` and `index` are the face the marked piece is shaped in, which is the label's own
/// face, or the face Qt falls back to for its script (K640: Hebrew and Arabic labels in Noto
/// Sans draw their marked letter, and its line, in DejaVu Sans, a row higher), `size_px` the
/// size as [`crate::fonts::qt_bounding_width`] takes it, `scale` the device-pixel ratio, `host`
/// what the label belongs to; `baseline` is the label's baseline, unrounded
/// ([`qt_line_ascent`] gives it from the line box's top), and `piece` the left and right edges
/// of the piece holding the marked character, whatever its direction
/// ([`crate::fonts::qt_mnemonic_pieces`], its advance [`crate::fonts::qt_advance`]; K639: a
/// right-to-left `ק` from 580.4062 to 589.625 is lined from 580 to 589), in logical pixels from
/// the window's top left corner. A face with variation axes is read at its default instance;
/// the caller answers for drawing it there
/// ([`crate::fonts::TextWidthFace::at_default_instance`]).
///
/// The rule, in logical pixels: the face's line is `lineWidth` thick, its `post` table's
/// `underlineThickness` scaled to the size and rounded to 1/64 px as FreeType scales a length,
/// at least 1 (245 of 245 face sizes, K672); at a scale of 1 without antialiasing it is rounded
/// to a whole pixel, halves up, at least 1. Its top lies below the baseline by
/// `t = min(ceil(underlinePos), descent − thickness)`, `underlinePos` the face's underline
/// position less half its thickness, scaled so and negated, less half the scaled thickness
/// rounded down to 1/64 px (QU recorded `QFontMetricsF::underlinePos`; this reproduces 245 of
/// 245, K672), and `descent` the face's
/// descent cut to 1/64 px as Qt cuts it (K173, K175; QU's descents are each face's one whole
/// number of units so cut at all its sizes). The band runs from the integer part of the piece's
/// start to the integer part of its end (K669). The device band is the logical one times
/// `scale`. Under KDE's default face the line is 1 pixel at the baseline plus 2 (Noto Sans
/// `ceil(1.2969)`); DejaVu Sans' smaller position puts it at plus 1 (K640). The bound by the
/// descent decides for small sizes of some faces (Adwaita Sans at most sizes, Cantarell up to
/// 13 px, Hack up to 12 px), never for Noto Sans from 6 to 48 pt.
///
/// The glyphs stand on the baseline rounded to the device grid, the line on the unrounded one,
/// so the gap between a letter's foot and its line can differ by a device pixel between two
/// labels (K673).
///
/// The descent is taken from the face's tables as the KDE reader takes a face's line metrics
/// (K175): OS/2's typo or win pair, by its `USE_TYPO_METRICS` bit, else `hhea`'s. It is the one
/// Qt takes at KDE's default hinting, light, and where K783's session had no fonts.conf of its
/// own: with hinting medium or
/// full at a scale of 1 Qt rounds the descent to a whole pixel, `round(units × px /
/// unitsPerEm)`, and leaves the position and `lineWidth` as they are; the rule's rows and
/// columns hold with that descent (K783: 704 of 704 lines, Noto Sans and DejaVu Sans; K1024,
/// probe Q46: 9856 of 9856 images of QU's seven faces, the hinting set by `Xft.hintstyle`,
/// which KDE's default preference follows, medium and full giving the full preference's
/// metrics), which this does not take: [`qt_mnemonic_line_hinted`] takes the hinting.
///
/// `face` is the face that draws the marked character: where a fallback face draws it, the
/// line takes that face's position, thickness and descent, the baseline staying the label's
/// (K1025, probe Q46: 108 of 108 marks drawn by another face than the label's, at 1 and 2 and
/// hinted; the label's own face fits 39). A face whose `post` underline thickness is 0 draws a
/// line 1 pixel thick at its position, as the rule gives (K1020, K1021, probe Q46: FontAwesome
/// and icomoon, their own glyphs marked, 704 of 704 images a scale). A line whose pen lies
/// left of the window's edge is cut there, at device 0 (K1026, probe Q46).
///
/// `None` where the face does not parse or its table directory's tags do not rise strictly
/// (as [`crate::fonts::TextWidthFace::new`]), has no `post` table, a negative underline
/// thickness (no installed face has one, K1020), embedded bitmaps (an `EBLC`, `CBLC` or `bdat`
/// table that is not empty: Qt keeps FreeType's metrics there; K784's and K1022's AR PL New
/// Sung, which has them beside outlines, follows the rule with Qt's own metrics, but how Qt
/// takes its ascent and descent there was not read, and Noto Color Emoji's line cannot be
/// read, its colour glyph drawn otherwise under the line), no ascent and descent pair, or
/// one that sums to 0 or less, or 0 units per em; where the size is refused as
/// [`crate::fonts::qt_bounding_width`] refuses it,
/// `scale` is not a positive number, `baseline` is not finite, the piece's start is not
/// finite or its end is not a finite number of at least its start; a figure beyond `i64`.
#[must_use]
pub fn qt_mnemonic_line(
    face: &[u8],
    index: u32,
    size_px: f32,
    scale: f32,
    host: MnemonicLineHost,
    baseline: f32,
    piece: Range<f32>,
) -> Option<QtMnemonicLine> {
    let face = Face::parse(face, index).ok()?;
    if !tags_rise(&face) {
        return None;
    }
    let px = pixel_size(size_px)?;
    line(Underline::of(&face)?, px, scale, host, baseline, piece)
}

/// [`qt_mnemonic_line`] under the system's font hinting `hinting`
/// ([`crate::TextRendering::hinting`]): where the hint style is medium or full and `scale` is
/// exactly 1, the face's descent, which bounds the line's place, is rounded to a whole pixel,
/// `round(units × px / unitsPerEm)`, the position and `lineWidth` unchanged, and the rule's rows
/// and columns hold with it (kde-more.md K783, probe Q35: 704 of 704 lines, Noto Sans and DejaVu
/// Sans, medium and full; K1024, probe Q46: 9856 of 9856 images of QU's seven faces, the hint
/// style set by `Xft.hintstyle`; K1025: a fallback face's lines under both); elsewhere (slight,
/// none or another scale) [`qt_mnemonic_line`]'s. `baseline` is the label's, under the same
/// hinting ([`qt_line_ascent_hinted`] gives it from the line box's top).
///
/// `None` as [`qt_mnemonic_line`] says, and where `hinting` is `None`: a hinting the reader did
/// not read is not taken for light.
#[must_use]
#[allow(
    clippy::too_many_arguments,
    reason = "qt_mnemonic_line's inputs and the hinting, which is the system's, not the face's"
)]
pub fn qt_mnemonic_line_hinted(
    face: &[u8],
    index: u32,
    size_px: f32,
    scale: f32,
    hinting: Option<FontHinting>,
    host: MnemonicLineHost,
    baseline: f32,
    piece: Range<f32>,
) -> Option<QtMnemonicLine> {
    let face = Face::parse(face, index).ok()?;
    if !tags_rise(&face) {
        return None;
    }
    let px = pixel_size(size_px)?;
    let whole = whole_metrics(hinting, scale)?;
    line_hinted(
        Underline::of(&face)?,
        px,
        whole,
        scale,
        host,
        baseline,
        piece,
    )
}

/// [`qt_mnemonic_line`]'s rule for a face of the figures `underline` at the whole pixel size
/// `px`.
fn line(
    underline: Underline,
    px: i64,
    scale: f32,
    host: MnemonicLineHost,
    baseline: f32,
    piece: Range<f32>,
) -> Option<QtMnemonicLine> {
    line_hinted(underline, px, false, scale, host, baseline, piece)
}

/// [`line()`] with the face's descent rounded to a whole pixel where `whole`
/// ([`Underline::at_hinted`]).
fn line_hinted(
    underline: Underline,
    px: i64,
    whole: bool,
    scale: f32,
    host: MnemonicLineHost,
    baseline: f32,
    piece: Range<f32>,
) -> Option<QtMnemonicLine> {
    if !(scale.is_finite() && scale > 0.0 && baseline.is_finite()) {
        return None;
    }
    if !(piece.start.is_finite() && piece.end.is_finite() && piece.end >= piece.start) {
        return None;
    }
    let antialiased = host == MnemonicLineHost::MenuBarTitle;
    let at = underline.at_hinted(px, whole)?;
    #[allow(
        clippy::float_cmp,
        reason = "Qt rounds the line at a ratio of exactly 1 only"
    )]
    let one = scale == 1.0;
    let thickness = if one && !antialiased {
        round_pixel(at.line_width)?.checked_mul(PIXEL)?.max(PIXEL)
    } else {
        at.line_width
    };
    let below = ceil_pixel(at.position)?.min(at.descent.checked_sub(thickness)?);
    let pen = f64::from(piece.start).trunc();
    let half_read = HALF_READ_PIXEL_SIZES.contains(&px)
        && HALF_READ_SCALES.contains(&scale)
        && (pen <= HALF_READ_LAST_RUN_PEN || HALF_READ_HIGH_PENS.contains(&pen));
    let logical = |fixed: i64| fixed as f64 / PIXEL as f64;
    let scale = f64::from(scale);
    let device = |logical: f64| (scale * logical) as f32;
    Some(QtMnemonicLine {
        top: device(f64::from(baseline) + logical(below)),
        height: device(logical(thickness)),
        // K1026: a line that starts left of the window is cut at its edge, device 0
        left: device(f64::from(piece.start).trunc()).max(0.0),
        right: device(f64::from(piece.end).trunc()).max(0.0),
        antialiased,
        wide: at.line_width > PIXEL,
        half_read,
        host,
    })
}

/// A face's line figures at one pixel size as Qt reports them, in 1/64 px.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LineFigures {
    /// `QFontMetricsF::underlinePos`.
    position: i64,
    /// `QFontMetricsF::lineWidth`.
    line_width: i64,
    /// `QFontMetricsF::descent`.
    descent: i64,
}

impl Underline {
    /// The figures at the whole pixel size `px` (K672): the thickness and the position less half
    /// the thickness each scaled as FreeType scales a length (`FT_MulFix` by
    /// `FT_DivFix(px × 64, unitsPerEm)`), the position negated less half the scaled thickness,
    /// taken down; the line's width the scaled thickness, at least 1 px; the descent cut toward
    /// zero (K173), or where `whole` rounded to a whole pixel, the position and the line's width
    /// unchanged (K783: 70 of 70 face sizes under hinting medium and full). Half an odd thickness
    /// is taken down (K784). `None` where a figure leaves `i64` or there are no units per em.
    fn at_hinted(self, px: i64, whole: bool) -> Option<LineFigures> {
        let half = self.thickness.checked_div_euclid(2)?;
        let y_scale = Scale::new(px, self.units_per_em)?.x_scale;
        let thickness = mul_fix(self.thickness, y_scale)?;
        let position = mul_fix(self.position.checked_sub(half)?, y_scale)?
            .checked_neg()?
            .checked_sub(thickness.checked_div_euclid(2)?)?;
        Some(LineFigures {
            position,
            line_width: thickness.max(PIXEL),
            descent: line_metric(self.descent, px, self.units_per_em, whole)?,
        })
    }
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
    use std::collections::BTreeMap;

    /// The check of a fixture line, shared with `tests/text_width.rs`.
    mod replay {
        include!("../../../tests/support/qt_mnemonic_line_replay.rs");
    }

    use replay::painted;

    /// Probe QU's records (kde-more.md K667 to K673): its faces' tables, the figures Qt gave at
    /// each face size and every line it read.
    const FIXTURE: &str = include_str!("../../../tests/fixtures/qt-mnemonic-line.txt");

    /// A face's `head` and `post` figures as the fixture gives them.
    type Tables = (i64, i64, i64);

    /// The fixture's faces, its figures by face and size with Qt's ascent there (1/64 px), and its
    /// lines' fields.
    type Fixture = (
        BTreeMap<&'static str, Tables>,
        BTreeMap<(&'static str, i64), (LineFigures, i64)>,
        Vec<Vec<&'static str>>,
    );

    /// The fixture's records.
    fn fixture() -> Fixture {
        let (mut faces, mut figures, mut lines) = (BTreeMap::new(), BTreeMap::new(), Vec::new());
        let number = |field: &str| field.parse::<i64>().unwrap();
        for record in FIXTURE.lines().filter(|line| !line.starts_with('#')) {
            let fields: Vec<&str> = record.split('\t').collect();
            match fields[0] {
                "face" => {
                    faces.insert(
                        fields[1],
                        (number(fields[2]), number(fields[3]), number(fields[4])),
                    );
                }
                "figures" => {
                    figures.insert(
                        (fields[1], number(fields[2])),
                        (
                            LineFigures {
                                position: number(fields[3]),
                                line_width: number(fields[4]),
                                descent: number(fields[5]),
                            },
                            number(fields[6]),
                        ),
                    );
                }
                "line" => lines.push(fields),
                other => panic!("a record of the kind {other}"),
            }
        }
        (faces, figures, lines)
    }

    /// Each face's figures with the one whole number of descent units whose cut gives the
    /// descent Qt reported at every size QU measured it at.
    fn underlines() -> BTreeMap<&'static str, Underline> {
        let (faces, figures, _) = fixture();
        faces
            .into_iter()
            .map(|(face, (units_per_em, position, thickness))| {
                let underline = |descent| Underline {
                    units_per_em,
                    position,
                    thickness,
                    descent,
                };
                let fits: Vec<i64> = (0..=2 * units_per_em)
                    .filter(|descent| {
                        figures.iter().filter(|((name, _), _)| *name == face).all(
                            |((_, px), (qt, _))| {
                                underline(*descent)
                                    .at_hinted(*px, false)
                                    .map(|at| at.descent)
                                    == Some(qt.descent)
                            },
                        )
                    })
                    .collect();
                assert_eq!(fits.len(), 1, "{face}: descents {fits:?}");
                (face, underline(fits[0]))
            })
            .collect()
    }

    /// Each face's one whole number of ascent units whose cut gives the ascent Qt reported at
    /// every size QU measured it at.
    fn ascents() -> BTreeMap<&'static str, i64> {
        let (faces, figures, _) = fixture();
        faces
            .into_iter()
            .map(|(face, (units_per_em, _, _))| {
                let fits: Vec<i64> = (0..=3 * units_per_em)
                    .filter(|ascent| {
                        figures.iter().filter(|((name, _), _)| *name == face).all(
                            |((_, px), (_, qt))| cut_units(*ascent, *px, units_per_em) == Some(*qt),
                        )
                    })
                    .collect();
                assert_eq!(fits.len(), 1, "{face}: ascents {fits:?}");
                (face, fits[0])
            })
            .collect()
    }

    /// QU's 245 face sizes (seven faces, 8 to 64 px): `underlinePos`, `lineWidth`, `descent`
    /// and `ascent` as `QFontMetricsF` gave them follow from the face's `post` table and one
    /// whole number of descent units and one of ascent units, each cut toward zero (K672).
    #[test]
    fn qu_s_figures_follow_the_tables() {
        let (_, figures, _) = fixture();
        let underlines = underlines();
        assert_eq!(underlines.len(), 7);
        assert_eq!(ascents().len(), 7);
        assert_eq!(figures.len(), 245);
        for ((face, px), (qt, _)) in figures {
            assert_eq!(
                underlines[face].at_hinted(px, false),
                Some(qt),
                "{face} at {px} px"
            );
        }
    }

    /// Every sweep image QU drew from a top of 0, 0.25, 0.5 or 0.75 logical pixels has its
    /// baseline at the top plus the face's ascent at its size ([`qt_line_ascent`]'s rule), at
    /// every scale.
    #[test]
    fn qu_s_baselines_lie_an_ascent_below_the_top() {
        let (faces, _, lines) = fixture();
        let ascents = ascents();
        let mut sweep = 0;
        for fields in lines.iter().filter(|fields| fields[1].starts_with("sweep")) {
            let (face, px) = (fields[3], fields[4].parse::<i64>().unwrap());
            let top: f64 = fields[1].rsplit(' ').next().unwrap().parse().unwrap();
            let ascent = cut_units(ascents[face], px, faces[face].0).unwrap();
            let baseline: i64 = fields[6].parse().unwrap();
            assert_eq!(top * 64.0 + ascent as f64, baseline as f64, "{}", fields[1]);
            sweep += 1;
        }
        assert_eq!(sweep, 9856);
    }

    /// Every line QU read follows the rule: 9856 sweep images (seven faces at 44 sizes, four
    /// sub-pixel tops, antialiased and not, at scales 1, 1.25, 1.5 and 2), 160 lines under menu
    /// bar titles, menu entries, push buttons and check boxes (the 12 titles whose glyphs the
    /// split moved cut at their label, 9 of them where the cut moves the line), and 144 lines of
    /// the kern case under titles, check boxes and entries, those whose pieces sum to more than
    /// the unsplit text cut at their label (K667 to K671). Rows within 0.02 of the coverage; a
    /// row of coverage 0.5 or more spans the rule's columns, a fainter one lies within them; the
    /// 752 images whose first column lies on a half pixel under a line thicker than 1 pixel take
    /// either first column and the rule's last.
    #[test]
    fn qu_s_lines_are_the_rule_s() -> Result<(), String> {
        let (_, _, lines) = fixture();
        let underlines = underlines();
        let (mut kinds, mut either, mut refused) = (BTreeMap::new(), 0, Vec::new());
        for fields in &lines {
            let at = replay::Drawing::of(fields);
            let what = format!("{} at {}", fields[1], at.scale);
            let drawn = line(
                underlines[at.face],
                at.px,
                at.scale,
                at.host,
                at.baseline,
                at.piece,
            )
            .ok_or_else(|| format!("{what}: no line"))?;
            match replay::check(fields, drawn) {
                Some(true) => {
                    assert!(drawn.wide, "{what}: a tie of a 1-pixel line");
                    either += 1;
                }
                Some(false) => {}
                None => refused.push(what),
            }
            *kinds.entry(replay::kind(fields)).or_insert(0) += 1;
        }
        assert_eq!(
            kinds,
            BTreeMap::from([("kern", 144), ("sweep", 9856), ("widget", 160)])
        );
        assert_eq!(either, 752);
        // K670's Liberation Sans `&View` title, its band starting at its edge on a half (K1027)
        assert_eq!(refused, ["widget title V at 1.25"]);
        Ok(())
    }

    /// Noto Sans' tables as QU read them (1000 units per em, underline position -100, thickness
    /// 50) and the descent its figures give (293 units, [`qu_s_figures_follow_the_tables`]).
    const NOTO_SANS: Underline = Underline {
        units_per_em: 1000,
        position: -100,
        thickness: 50,
        descent: 293,
    };

    /// DejaVu Sans' as QU read them (2048, -40, 90) and its descent (483 units).
    const DEJAVU_SANS: Underline = Underline {
        units_per_em: 2048,
        position: -40,
        thickness: 90,
        descent: 483,
    };

    /// K612 and K613: under a menu bar's title in Noto Sans 10 pt (13 px), the baseline 20.0469
    /// below the title's top, the line is the band 22.0469 to 23.0469, antialiased: rows 22 and
    /// 23 at 0.953 and 0.047 (#f2f2f2 and #33363a on #292c30); at scale 2 rows 44, 45 and 46 at
    /// 0.906, 1 and 0.094. A menu entry's band of the same place holds one row centre at scale
    /// 1 and two at scale 2, solid (K671).
    #[test]
    fn k612_k613_a_title_s_line_is_antialiased_and_an_entry_s_not() {
        let baseline = 20.0 + 3.0 / 64.0;
        let title = line(
            NOTO_SANS,
            13,
            1.0,
            MnemonicLineHost::MenuBarTitle,
            baseline,
            10.0..16.0,
        )
        .unwrap();
        assert_eq!((title.top, title.height), (22.046_875, 1.0));
        assert!(title.antialiased);
        let (rows, _) = painted(title);
        assert_eq!(rows, BTreeMap::from([(22, 0.953_125), (23, 0.046_875)]));
        let title = line(
            NOTO_SANS,
            13,
            2.0,
            MnemonicLineHost::MenuBarTitle,
            baseline,
            10.0..16.0,
        )
        .unwrap();
        let (rows, columns) = painted(title);
        assert_eq!(
            rows,
            BTreeMap::from([(44, 0.906_25), (45, 1.0), (46, 0.093_75)])
        );
        assert_eq!(columns, Some((20, 31)));
        for (scale, rows) in [(1.0, 22..23), (2.0, 44..46)] {
            let entry = line(
                NOTO_SANS,
                13,
                scale,
                MnemonicLineHost::MenuEntry,
                baseline,
                16.0..24.875,
            )
            .unwrap();
            assert!(!entry.antialiased);
            assert_eq!(entry.aliased_rows(), Some(rows));
        }
    }

    /// K640: a Hebrew or Arabic label in Noto Sans 10 pt, its marked letter shaped in DejaVu Sans,
    /// has its line a row higher than a Latin one, DejaVu Sans' underline position 0.2656 rounding
    /// up to 1 where Noto Sans' 1.2969 rounds up to 2 (K667), on K639's baselines: a title's
    /// 20.0469 in the bar, an entry's 19.0469 in its rect (23.0469 in the menu, whose entries
    /// start 4 down), a push button's 22.0469. The rows K640 recorded, at scales 1 and 2.
    #[test]
    fn k640_a_fallback_face_s_line_lies_a_row_higher() {
        let fraction = 3.0 / 64.0;
        let rows = |underline, scale, host, baseline: f32| {
            let drawn = line(underline, 13, scale, host, baseline, 0.0..9.0).unwrap();
            painted(drawn).0.into_keys().collect::<Vec<i64>>()
        };
        for (host, baseline, latin, fallback) in [
            (
                MnemonicLineHost::MenuBarTitle,
                20.0 + fraction,
                [vec![22, 23], vec![44, 45, 46]],
                [vec![21, 22], vec![42, 43, 44]],
            ),
            (
                MnemonicLineHost::MenuEntry,
                19.0 + fraction,
                [vec![21], vec![42, 43]],
                [vec![20], vec![40, 41]],
            ),
            (
                MnemonicLineHost::Control,
                22.0 + fraction,
                [vec![24], vec![48, 49]],
                [vec![23], vec![46, 47]],
            ),
        ] {
            for (n, scale) in [1.0, 2.0].into_iter().enumerate() {
                assert_eq!(
                    rows(NOTO_SANS, scale, host, baseline),
                    latin[n],
                    "{host:?} {scale}"
                );
                assert_eq!(
                    rows(DEJAVU_SANS, scale, host, baseline),
                    fallback[n],
                    "{host:?} {scale}"
                );
            }
        }
    }

    /// K639: a right-to-left piece is lined from the integer part of its left edge to that of its
    /// right: `ק` from 580.4062 to 589.625, from 580 to 589.
    #[test]
    fn k639_a_right_to_left_piece_is_lined_by_its_edges() {
        let drawn = line(
            DEJAVU_SANS,
            13,
            1.0,
            MnemonicLineHost::MenuEntry,
            23.0 + 3.0 / 64.0,
            (580.0 + 26.0 / 64.0)..589.625,
        )
        .unwrap();
        assert_eq!((drawn.left, drawn.right), (580.0, 589.0));
        assert_eq!(drawn.aliased_columns(), Some(580..589));
    }

    /// K708: a push button's line is cut at the button's rect less 2 logical pixels on each side,
    /// whether or not the mark kerns, Noto Sans 10 pt: `&Apply` (no kerning at its mark), its
    /// `A` from 130.375 in a button from 130, 35 wide, at scale 1: the band 130 to 138 cut to
    /// 132, columns 132 to 137; `A&V`'s `V` from 138.25 to 146.0469 in a button from 130, 16
    /// wide, at scale 2: the band 276 to 292 cut to 288, columns 276 to 287; at the natural
    /// width 84 `&AV`'s `A` from 33.9531 is not cut, nor K711's Hebrew `ק` in a button 280 wide.
    /// K709: a check box's or a radio button's label laid from 24, DejaVu Sans `T&o` (13.6875
    /// wide unsplit) drawn split, its line 31 to 39 cut at 24 + 14 = 38, columns 31 to 37; at
    /// scale 2 76, columns 62 to 75.
    #[test]
    fn k708_k709_a_push_button_cuts_its_line_inside_its_edge_a_check_box_at_its_label() {
        let control = |scale, piece| {
            line(
                NOTO_SANS,
                13,
                scale,
                MnemonicLineHost::Control,
                22.0 + 3.0 / 64.0,
                piece,
            )
            .unwrap()
        };
        let apply = control(1.0, 130.375..(130.375 + 531.0 / 64.0));
        assert_eq!(apply.aliased_columns(), Some(130..138));
        let cut = apply.cut_to_push_button(130.0, 165.0, 1.0);
        assert_eq!(cut.and_then(|l| l.aliased_columns()), Some(132..138));
        let v = control(2.0, 138.25..(138.25 + 499.0 / 64.0));
        assert_eq!(v.aliased_columns(), Some(276..292));
        let cut = v.cut_to_push_button(260.0, 292.0, 2.0);
        assert_eq!(cut.and_then(|l| l.aliased_columns()), Some(276..288));
        let natural = control(1.0, (33.0 + 61.0 / 64.0)..(42.0 + 16.0 / 64.0));
        assert_eq!(natural.cut_to_push_button(0.0, 84.0, 1.0), Some(natural));
        let hebrew = line(
            DEJAVU_SANS,
            13,
            1.0,
            MnemonicLineHost::Control,
            22.0 + 3.0 / 64.0,
            144.0..153.0,
        )
        .unwrap();
        assert_eq!(hebrew.cut_to_push_button(0.0, 280.0, 1.0), Some(hebrew));
        for (scale, columns) in [(1.0, 31..38), (2.0, 62..76)] {
            let to = line(
                DEJAVU_SANS,
                13,
                scale,
                MnemonicLineHost::Control,
                14.5,
                31.0..39.0,
            )
            .unwrap();
            let cut = to.cut_to_label(scale * 24.0, scale * (24.0 + 14.0));
            assert_eq!(cut.and_then(|l| l.aliased_columns()), Some(columns));
        }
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

    /// The fixture face Fira Mono Medium: `post` states the position -75 and the thickness 50,
    /// OS/2 (96 bytes, `USE_TYPO_METRICS` set) the typo pair 935 and -265, `hhea` the same.
    fn fira_mono() -> Vec<u8> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fonts/FiraMono-Medium.ttf");
        std::fs::read(path).expect("the fixture face")
    }

    /// The face's tables are read as Qt reads them: `post`'s line, OS/2's typo pair where it
    /// sets `USE_TYPO_METRICS`, its win pair where not; a face with embedded bitmaps or no
    /// thickness refused, an odd thickness's half taken down.
    #[test]
    fn the_face_s_tables_are_read_as_qt_reads_them() {
        let face = fira_mono();
        let read = |face: &[u8]| Underline::of(&Face::parse(face, 0).unwrap());
        let fira = Underline {
            units_per_em: 1000,
            position: -75,
            thickness: 50,
            descent: 265,
        };
        assert_eq!(read(&face), Some(fira));
        assert_eq!(
            qt_mnemonic_line(
                &face,
                0,
                13.0,
                1.25,
                MnemonicLineHost::Control,
                20.0,
                2.0..9.5
            ),
            line(fira, 13, 1.25, MnemonicLineHost::Control, 20.0, 2.0..9.5)
        );
        let (os2, _) = table(&face, b"OS/2");
        let mut typo = face.clone();
        typo[os2 + 70..os2 + 72].copy_from_slice(&(-300_i16).to_be_bytes());
        assert_eq!(read(&typo).map(|u| u.descent), Some(300));
        typo[os2 + 63] &= !0x80;
        typo[os2 + 76..os2 + 78].copy_from_slice(&280_u16.to_be_bytes());
        assert_eq!(read(&typo).map(|u| u.descent), Some(280));
        let (post, _) = table(&face, b"post");
        // K1020, K1021: a thickness of 0 is read, its line 1 pixel thick; a negative one refused
        let mut zero = face.clone();
        zero[post + 10..post + 12].copy_from_slice(&0_i16.to_be_bytes());
        assert_eq!(read(&zero).map(|u| u.thickness), Some(0));
        let line_width = read(&zero)
            .and_then(|u| u.at_hinted(13, false))
            .map(|at| at.line_width);
        assert_eq!(line_width, Some(PIXEL));
        let mut negative = face.clone();
        negative[post + 10..post + 12].copy_from_slice(&(-50_i16).to_be_bytes());
        assert_eq!(read(&negative), None);
        // an odd thickness, its half taken down (K784): at 40 px 25 units of 51 put the line at
        // the baseline plus 3 (ceil(191 / 64)), where 26 would put it at plus 4
        let mut odd = face.clone();
        odd[post + 10..post + 12].copy_from_slice(&51_i16.to_be_bytes());
        let odd_line =
            |px| qt_mnemonic_line(&odd, 0, px, 1.0, MnemonicLineHost::Control, 40.0, 2.0..9.0);
        assert!(odd_line(13.0).is_some());
        assert_eq!(odd_line(40.0).map(|l| (l.top, l.height)), Some((43.0, 2.0)));
        // OS/2 of fewer than 78 bytes: hhea's pair, its descender changed to -270
        let mut short = face.clone();
        let records: Vec<usize> = (0..usize::from(u16::from_be_bytes([face[4], face[5]])))
            .map(|i| 12 + 16 * i)
            .filter(|at| &face[*at..at + 4] == b"OS/2")
            .collect();
        assert_eq!(records.len(), 1);
        let length = records[0] + 12;
        short[length..length + 4].copy_from_slice(&77_u32.to_be_bytes());
        let (hhea, _) = table(&face, b"hhea");
        short[hhea + 6..hhea + 8].copy_from_slice(&(-270_i16).to_be_bytes());
        assert_eq!(read(&short).map(|u| u.descent), Some(270));
        // the records' tags no longer rising: refused
        let mut unsorted = face.clone();
        unsorted[12..16].copy_from_slice(b"zzzz");
        assert_eq!(
            qt_mnemonic_line(
                &unsorted,
                0,
                13.0,
                1.0,
                MnemonicLineHost::Control,
                20.0,
                2.0..9.0
            ),
            None
        );
        assert_eq!(qt_line_ascent(&unsorted, 0, 13.0), None);
        // the ascent: 935 units at 13 px, 777.92 in 1/64 px cut to 777; hhea's 935 likewise
        assert_eq!(qt_line_ascent(&face, 0, 13.0), Some(777.0 / 64.0));
        assert_eq!(qt_line_ascent(&short, 0, 13.0), Some(777.0 / 64.0));
        assert_eq!(qt_line_ascent(&face, 0, 0.0), None);
        // the font height: 777 rounds to 12, the descent's 265 units, 220.48 cut to 220, to 3;
        // 15, where the text line, ceil(997 / 64), is 16. hhea's pair (900 and -90 here, OS/2
        // cut to 77 bytes): 748 to 12, 74 to 1
        assert_eq!(qt_font_height(&face, 0, 13.0), Some(15));
        let mut hhea_only = short.clone();
        hhea_only[hhea + 4..hhea + 6].copy_from_slice(&900_i16.to_be_bytes());
        hhea_only[hhea + 6..hhea + 8].copy_from_slice(&(-90_i16).to_be_bytes());
        assert_eq!(qt_font_height(&hhea_only, 0, 13.0), Some(13));
        assert_eq!(qt_font_height(&unsorted, 0, 13.0), None);
        assert_eq!(qt_font_height(&face, 0, 0.0), None);
        // the first record, DSIG, named EBLC: the tags still rise, and a face with embedded
        // bitmaps is refused
        let mut bitmaps = face.clone();
        bitmaps[12..16].copy_from_slice(b"EBLC");
        assert_eq!(read(&bitmaps), None);
        assert!(
            qt_mnemonic_line(
                &bitmaps,
                0,
                13.0,
                1.0,
                MnemonicLineHost::Control,
                20.0,
                2.0..9.0
            )
            .is_none()
        );
        assert_eq!(qt_font_height(&bitmaps, 0, 13.0), None);
    }

    /// K783 (probe Q35, `QFontMetricsF` under fontconfig's hint style medium, the same under
    /// full): Noto Sans' and DejaVu Sans' ascent and descent at the sweep's 35 pixel sizes are
    /// `round(units × px / unitsPerEm)` whole pixels of QU's units (each face's one ascent and
    /// descent, [`ascents`], [`underlines`]); at 13 px light gives 13.890625 and 12.0625 where
    /// medium gives 14 and 12 (one rounded up, one down), the descents 3.796875 and 3.0625 where
    /// medium gives 4 and 3. Medium and full alike at a scale of 1 alone; slight, none and an
    /// unstated hinting light's (K783, K1024, K175).
    #[test]
    fn k783_hinting_medium_or_full_rounds_the_ascent_and_the_descent() {
        const PX: [i64; 35] = [
            8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
            31, 32, 33, 35, 36, 37, 39, 40, 41, 43, 48, 53, 64,
        ];
        const NOTO: ([i64; 35], [i64; 35]) = (
            [
                9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 24, 25, 26, 27, 28, 29, 30,
                31, 33, 34, 35, 37, 38, 40, 42, 43, 44, 46, 51, 57, 68,
            ],
            [
                2, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 8, 8, 8, 8, 9, 9, 10, 10, 11,
                11, 11, 12, 12, 13, 14, 16, 19,
            ],
        );
        const DEJAVU: ([i64; 35], [i64; 35]) = (
            [
                7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 23, 24, 25, 26,
                27, 29, 30, 31, 32, 33, 34, 36, 37, 38, 40, 45, 49, 59,
            ],
            [
                2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 4, 5, 5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 8, 8, 8, 8, 9,
                9, 9, 10, 10, 11, 12, 15,
            ],
        );
        let (ascents, underlines) = (ascents(), underlines());
        for (face, (hinted_ascents, hinted_descents)) in
            [("noto-sans", NOTO), ("dejavu-sans", DEJAVU)]
        {
            let underline = underlines[face];
            let upem = underline.units_per_em;
            for (i, px) in PX.into_iter().enumerate() {
                let at = format!("{face} {px}");
                let ascent = line_metric(ascents[face], px, upem, true);
                assert_eq!(ascent, Some(hinted_ascents[i] * PIXEL), "{at}");
                let descent = underline.at_hinted(px, true).map(|at| at.descent);
                assert_eq!(descent, Some(hinted_descents[i] * PIXEL), "{at}");
                // K783: the position and the line's width unchanged
                let (light, hinted) = (
                    underline.at_hinted(px, false),
                    underline.at_hinted(px, true),
                );
                assert_eq!(
                    light.map(|at| (at.position, at.line_width)),
                    hinted.map(|at| (at.position, at.line_width)),
                    "{at}"
                );
            }
        }
        // 13 px light against medium
        for (face, light, hinted) in [("noto-sans", 889, 896), ("dejavu-sans", 772, 768)] {
            let units = (ascents[face], underlines[face].units_per_em);
            assert_eq!(cut_units(units.0, 13, units.1), Some(light), "{face}");
            assert_eq!(
                line_metric(units.0, 13, units.1, true),
                Some(hinted),
                "{face}"
            );
        }
        assert_eq!(whole_metrics(Some(FontHinting::Medium), 1.0), Some(true));
        assert_eq!(whole_metrics(Some(FontHinting::Full), 1.0), Some(true));
        for hinting in [FontHinting::Slight, FontHinting::None] {
            assert_eq!(
                whole_metrics(Some(hinting), 1.0),
                Some(false),
                "{hinting:?}"
            );
        }
        for scale in [1.25, 2.0, 0.75] {
            assert_eq!(
                whole_metrics(Some(FontHinting::Full), scale),
                Some(false),
                "{scale}"
            );
            assert_eq!(whole_metrics(None, scale), None, "{scale}");
        }
        assert_eq!(whole_metrics(None, 1.0), None);
    }

    /// The hinted functions on the fixture face Fira Mono (935 ascent and 265 descent units of
    /// 1000, `post` -75 and 50): at 13 px the ascent 12.15 rounds to 12 under medium or full at
    /// scale 1 (777 / 64 light); at 6 px the descent 1.59 rounds to 2, so the line's descent
    /// bound no longer decides and its top lies 1 below the baseline, where light's cut
    /// descent 101 / 64 bounds it at 37 / 64. Slight and scale 1.25 give the light functions'
    /// results; a hinting not read (review 82, minor 4) and a scale that is not a positive
    /// number are refused.
    #[test]
    fn the_hinted_functions_take_whole_metrics_under_medium_and_full_at_1() {
        let face = fira_mono();
        let ascent = |scale, hinting| qt_line_ascent_hinted(&face, 0, 13.0, scale, hinting);
        assert_eq!(ascent(1.0, Some(FontHinting::Medium)), Some(12.0));
        assert_eq!(ascent(1.0, Some(FontHinting::Full)), Some(12.0));
        assert_eq!(ascent(1.0, None), None);
        assert_eq!(ascent(1.25, None), None);
        for (scale, hinting) in [
            (1.0, Some(FontHinting::Slight)),
            (1.25, Some(FontHinting::Full)),
        ] {
            assert_eq!(
                ascent(scale, hinting),
                qt_line_ascent(&face, 0, 13.0),
                "{scale} {hinting:?}"
            );
        }
        assert_eq!(ascent(0.0, Some(FontHinting::Full)), None);
        assert_eq!(ascent(f32::NAN, None), None);
        let host = MnemonicLineHost::Control;
        let hinted = |scale, hinting| {
            qt_mnemonic_line_hinted(&face, 0, 6.0, scale, hinting, host, 20.0, 2.0..9.0)
                .map(|l| l.top)
        };
        let light = |scale| qt_mnemonic_line(&face, 0, 6.0, scale, host, 20.0, 2.0..9.0);
        assert_eq!(hinted(1.0, Some(FontHinting::Medium)), Some(21.0));
        assert_eq!(light(1.0).map(|l| l.top), Some(20.0 + 37.0 / 64.0));
        assert_eq!(
            hinted(1.0, Some(FontHinting::Slight)),
            Some(20.0 + 37.0 / 64.0)
        );
        assert_eq!(
            hinted(1.25, Some(FontHinting::Full)),
            light(1.25).map(|l| l.top)
        );
        assert_eq!(hinted(1.0, None), None);
        assert_eq!(hinted(1.25, None), None);
    }

    /// A mark kerns where its pieces' widths sum to more than the unsplit text's by more than
    /// half a font unit at the size: Fira Mono, 1000 units per em, at 13 px half a unit is
    /// 0.0065 px. A title whose mark does not kern, at a fractional x, its widths summed in two
    /// orders a few ulps apart, is not cut; a kern of one unit is. A sum one unit less, or less
    /// still, is no cut (K727: Qt draws the line whole where the pieces sum narrower), and inputs
    /// that are not finite or are negative are refused.
    #[test]
    fn a_mark_kerns_by_more_than_half_a_font_unit() {
        let face = fira_mono();
        let unsplit = 30.0_f32;
        let ulp_above = f32::from_bits(unsplit.to_bits() + 1);
        let kerns = |pieces| qt_mark_kerns(&face, 0, 13.0, pieces, unsplit);
        assert_eq!(kerns(unsplit), Some(false));
        assert_eq!(kerns(ulp_above), Some(false));
        assert_eq!(kerns(unsplit + 0.006), Some(false));
        assert_eq!(kerns(unsplit + 0.013), Some(true));
        assert_eq!(kerns(unsplit - 0.006), Some(false));
        assert_eq!(kerns(unsplit - 0.013), Some(false));
        assert_eq!(kerns(unsplit - 0.9), Some(false));
        assert_eq!(kerns(f32::NAN), None);
        assert_eq!(qt_mark_kerns(&face, 0, 13.0, 30.0, f32::INFINITY), None);
        assert_eq!(qt_mark_kerns(&face, 0, 0.0, 30.0, 30.0), None);
        assert_eq!(qt_mark_kerns(&face, 0, 13.0, -5.0, -5.0), None);
        assert_eq!(qt_mark_kerns(&face, 0, 13.0, 30.0, -0.001), None);
        assert_eq!(kerns(-0.001), None);
        // "&File" titled at x 137.4: the pieces "F" and "ile", Fira Mono's advance of 600 units
        // at 13 px, 7.8 px, each piece's width its pens' difference; their sum exceeds the
        // unsplit width by a rounding, and the mark does not kern
        let advance = 7.8_f32;
        let start = 137.4_f32;
        let mark_end = start + advance;
        let end = mark_end + 3.0 * advance;
        let summed = (mark_end - start) + (end - mark_end);
        let whole = 4.0 * advance;
        assert!(summed > whole, "{summed} {whole}");
        assert_eq!(qt_mark_kerns(&face, 0, 13.0, summed, whole), Some(false));
        // the title at 137.4 at a scale of 1.25 keeps its line's first column, where a cut at
        // its content edge, 1.25 x 137.4 = 171.75, would move it to 172
        let title = qt_mnemonic_line(
            &face,
            0,
            13.0,
            1.25,
            MnemonicLineHost::MenuBarTitle,
            20.0,
            137.4..145.2,
        )
        .ok_or("no line");
        assert_eq!(title.map(|line| line.left), Ok(171.25));
        assert_eq!(
            title
                .ok()
                .and_then(|line| line.cut_to_label(171.75, f32::INFINITY))
                .map(|line| line.left),
            Some(172.0)
        );
    }

    /// K857, K858 (probe Q38): a wide line starting on an exact device half has its first column
    /// unpainted from a device x of 16 at the pixel sizes, scales and pens Q38 read, so the rule
    /// answers there; below 16, at a size, scale or pen Q38 did not read, it stays refused. The
    /// figures are a face of 1000 units per em and a thickness of 100, a line of 1.5 px at 15 px,
    /// wide.
    #[test]
    fn k857_a_wide_line_on_a_half_from_device_x_16_skips_its_first_column() {
        const THICK: Underline = Underline {
            units_per_em: 1000,
            position: -100,
            thickness: 100,
            descent: 293,
        };
        let columns = |px, scale, piece: Range<f32>| {
            line(THICK, px, scale, MnemonicLineHost::Control, 20.0, piece)
                .and_then(|line| line.aliased_columns())
        };
        // 1.25 x 14 = 17.5 to 1.25 x 22 = 27.5; 1.5 x 11 = 16.5 to 1.5 x 19 = 28.5; 1.75 x 2046
        // = 3580.5 to 1.75 x 2054 = 3594.5
        assert_eq!(columns(15, 1.25, 14.0..22.0), Some(18..28));
        assert_eq!(columns(15, 1.5, 11.0..19.0), Some(17..29));
        assert_eq!(columns(18, 1.75, 2046.0..2054.0), Some(3581..3595));
        // below device x 16 (1.25 x 10 = 12.5), at 17 px, at 2.5, past the pen 2047
        assert_eq!(columns(15, 1.25, 10.0..18.0), None);
        assert_eq!(columns(17, 1.25, 14.0..22.0), None);
        assert_eq!(columns(15, 2.5, 7.0..15.0), None);
        assert_eq!(columns(15, 1.5, 2049.0..2057.0), None);
        // the last pen of the run read (1.5 x 255 = 382.5), and one between the pens read (1.5 x
        // 1001 = 1501.5)
        assert_eq!(columns(15, 1.5, 255.0..263.0), Some(383..395));
        assert_eq!(columns(15, 1.5, 1001.0..1009.0), None);
        // not on a half: the rule as before
        assert_eq!(columns(15, 1.25, 12.0..20.0), Some(15..25));
    }

    /// The pixels of a band that is not antialiased are those whose centre lies in
    /// `(top, bottom]`; a cut of a kind not measured, inputs out of range, refused.
    #[test]
    fn a_line_s_pixels_cuts_and_refusals() {
        let band = |top, left, wide, antialiased| QtMnemonicLine {
            top,
            height: 1.0,
            left,
            right: left + 8.0,
            antialiased,
            wide,
            half_read: false,
            host: if antialiased {
                MnemonicLineHost::MenuBarTitle
            } else {
                MnemonicLineHost::Control
            },
        };
        assert_eq!(band(10.5, 2.0, false, false).aliased_rows(), Some(11..12));
        assert_eq!(band(10.25, 2.0, false, false).aliased_rows(), Some(10..11));
        assert_eq!(band(10.5, 2.5, false, false).aliased_columns(), Some(3..11));
        assert_eq!(band(10.5, 2.5, true, false).aliased_columns(), None);
        assert_eq!(band(10.5, 2.0, true, true).aliased_rows(), None);
        let title = band(10.0, 136.25, false, true);
        assert_eq!(
            title.cut_to_label(137.5, f32::INFINITY).map(|l| l.left),
            Some(138.0)
        );
        // K1027: the right edge too, rounded, where the band passes it
        assert_eq!(
            title.cut_to_label(137.5, 140.0).map(|l| (l.left, l.right)),
            Some((138.0, 140.0))
        );
        assert_eq!(
            title.cut_to_label(130.0, 150.0).map(|l| (l.left, l.right)),
            Some((136.25, 144.25))
        );
        // K1027: a title band starting exactly at the edge on a half whose mark kerns: kept 4
        // times, dropped 4, nothing known to tell them apart: refused, K670's Liberation Sans
        // `&View` at 1.25 (measured from 243) included; a band that passes that edge is cut at
        // the rounded edge, 243
        let view = band(10.0, 242.5, false, true);
        assert_eq!(view.cut_to_label(242.5, f32::INFINITY), None);
        let passing = band(10.0, 242.25, false, true);
        assert_eq!(
            passing.cut_to_label(242.5, f32::INFINITY).map(|l| l.left),
            Some(243.0)
        );
        // K1027: an edge the band does not pass leaves its column, at either end, where a cut
        // there would take it
        let at_start = band(10.0, 136.75, false, true);
        assert_eq!(
            at_start
                .cut_to_label(136.75, 150.0)
                .map(|l| (l.left, l.right)),
            Some((136.75, 144.75))
        );
        assert_eq!(
            title.cut_to_label(130.0, 144.25).map(|l| (l.left, l.right)),
            Some((136.25, 144.25))
        );
        // on a whole edge the band keeps its own column
        let whole = band(10.0, 242.0, false, true);
        assert_eq!(
            whole.cut_to_label(242.0, f32::INFINITY).map(|l| l.left),
            Some(242.0)
        );
        assert_eq!(
            title
                .cut_to_label(150.0, f32::INFINITY)
                .map(|l| (l.left, l.right)),
            Some((150.0, 150.0))
        );
        for (start, end) in [
            (f32::NAN, f32::INFINITY),
            (137.5, f32::NAN),
            (f32::INFINITY, f32::INFINITY),
            (137.5, f32::NEG_INFINITY),
        ] {
            assert_eq!(title.cut_to_label(start, end), None, "{start} {end}");
        }
        let entry = band(10.0, 311.25, false, false);
        assert_eq!(
            entry.cut_to_label(300.0, 320.0).map(|l| l.right),
            Some(319.25)
        );
        assert_eq!(
            entry
                .cut_to_label(f32::NEG_INFINITY, f32::INFINITY)
                .map(|l| l.right),
            Some(319.25)
        );
        // K1028: a label's line cut at its rect's left too
        assert_eq!(
            entry.cut_to_label(312.0, 330.0).map(|l| (l.left, l.right)),
            Some((312.0, 319.25))
        );
        // K1028: the edge rounded, halves up, at the fractions measured; a line ending exactly
        // at an edge keeps its last column
        assert_eq!(
            entry
                .cut_to_label(312.75, 318.25)
                .map(|l| (l.left, l.right)),
            Some((313.0, 318.0))
        );
        assert_eq!(
            entry.cut_to_label(300.0, 319.25).map(|l| l.right),
            Some(319.25)
        );
        // a wide line cut at an edge on a half starts on a whole pixel, its first column the
        // rule's
        let wide = band(10.5, 136.25, true, false);
        let cut = wide.cut_to_label(137.5, f32::INFINITY);
        assert_eq!(cut.map(|l| l.left), Some(138.0));
        assert_eq!(cut.and_then(|l| l.aliased_columns()), Some(138..144));
        // an edge whose rounding K1028 did not tell from its ceiling: refused
        assert_eq!(entry.cut_to_label(312.3, 330.0), None);
        assert_eq!(entry.cut_to_label(300.0, 318.125), None);
        // a tool button's cut was not measured: refused where it would take anything off
        let tool = QtMnemonicLine {
            host: MnemonicLineHost::ToolButton,
            ..entry
        };
        assert_eq!(tool.cut_to_label(312.0, 330.0), None);
        assert_eq!(tool.cut_to_label(300.0, 319.0), None);
        assert_eq!(tool.cut_to_label(300.0, 330.0), Some(tool));
        let empty = entry.cut_to_label(300.0, 311.0);
        assert_eq!(empty.map(|l| (l.left, l.right)), Some((311.25, 311.25)));
        assert_eq!(empty.and_then(|l| l.aliased_columns()), Some(311..311));
        let button = band(10.0, 0.0, false, false);
        for (left, right, scale) in [
            (f32::NAN, 35.0, 1.0),
            (0.0, f32::INFINITY, 1.0),
            (0.0, 35.0, 0.0),
            (0.0, 35.0, f32::NAN),
            (35.0, 0.0, 1.0),
        ] {
            assert_eq!(
                button.cut_to_push_button(left, right, scale),
                None,
                "{left} {right} {scale}"
            );
        }
        assert_eq!(title.cut_to_push_button(130.0, 165.0, 1.0), None);
        let narrow = button.cut_to_push_button(0.0, 3.0, 1.0);
        assert_eq!(narrow.map(|l| (l.left, l.right)), Some((2.0, 2.0)));
        let at = |scale, piece| line(NOTO_SANS, 13, scale, MnemonicLineHost::Control, 0.0, piece);
        // K1026: a pen left of the window's edge is cut at device 0
        let left_of = at(1.25, -2.25..5.0);
        assert_eq!(left_of.map(|l| (l.left, l.right)), Some((0.0, 6.25)));
        assert_eq!(left_of.and_then(|l| l.aliased_columns()), Some(0..6));
        assert_eq!(
            at(1.0, -9.0..-4.5).map(|l| (l.left, l.right)),
            Some((0.0, 0.0))
        );
        assert!(at(1.0, f32::NEG_INFINITY..5.0).is_none());
        assert!(at(1.0, 5.0..4.0).is_none());
        assert!(at(f32::NAN, 0.0..5.0).is_none());
        assert!(at(0.0, 0.0..5.0).is_none());
        assert!(at(1.0, 0.0..f32::INFINITY).is_none());
    }
}
