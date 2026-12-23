//! Where KDE's Qt draws a mnemonic's line and how thick, from the face's own tables
//! (kde-more.md K667 to K674, probe QU): the line's band in device pixels and whether it is
//! antialiased, for the piece [`crate::fonts::qt_mnemonic_pieces`] splits off for the marked
//! character.

use std::ops::Range;

use ttf_parser::{Face, Tag};

use super::{PIXEL, Scale, ceil_pixel, mul_fix, pixel_size, round_pixel, tags_rise};

/// Where a mnemonic's line is drawn, which decides whether KDE's Qt antialiases it (K639, K671).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MnemonicLineHost {
    /// A menu bar's title: the line is antialiased (K612, K639, K671).
    MenuBarTitle,
    /// A menu's entry, a context menu's among them: not antialiased (K613, K639, K671).
    MenuEntry,
    /// A control's label: not antialiased. QU measured push buttons and check boxes (K667 to
    /// K669); K627 saw one solid row, as a band that is not antialiased gives, under radio
    /// buttons, group boxes, labels and a tab bar, whose rows were not checked against the rule
    /// (K674).
    Control,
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
}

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
    /// the line is thicker than 1 logical pixel: the first column was seen both painted and not
    /// there (K669, at a scale of 1.25; with a line of 1 pixel it is never painted, as the rule
    /// gives).
    #[must_use]
    pub fn aliased_columns(&self) -> Option<Range<i64>> {
        let on_half = (f64::from(self.left) - 0.5).fract() == 0.0;
        if self.antialiased || (self.wide && on_half) {
            return None;
        }
        centres_within(self.left, self.right)
    }

    /// This line cut at its label's rect, whose left and right edges `start` and `end` are in
    /// device pixels (the scale times the logical edges), as KDE's Qt cuts it where the label is
    /// drawn wider than its rect (K670): a label whose marked character kerns with a neighbour
    /// is drawn in pieces wider than the unsplit text it is laid out by (K637, K638). Where the
    /// label fits its rect the line is not cut, and this is not to be called: Noto Sans `&File`
    /// at a scale of 1.25 keeps its line's first column, 137, where a title edge at 137.5 lies.
    ///
    /// A title's band (antialiased) starts no further left than `start` rounded to a whole
    /// pixel, halves up, painted whole from there (DejaVu Sans `&File`'s title edge at 137.5:
    /// from 138); a left-aligned label's band (not antialiased) ends no further right than
    /// `end` (a check box's or a menu entry's label rect ends at its start plus the label's
    /// laid-out width rounded up to a whole logical pixel: DejaVu Sans `T&o`, 13.6875 wide from
    /// 24, ends at 38). `None` where the cut is of a kind that was not measured: the right end
    /// of an antialiased band, the left end of a band that is not (a centred push button whose
    /// label kerns at the mark), or where nothing of the band is left.
    #[must_use]
    pub fn cut_to_label(self, start: f32, end: f32) -> Option<Self> {
        let mut cut = self;
        if self.antialiased {
            if end < self.right {
                return None;
            }
            let edge = (f64::from(start) + 0.5).floor() as f32;
            cut.left = cut.left.max(edge);
        } else {
            if start > self.left {
                return None;
            }
            cut.right = cut.right.min(end);
        }
        (cut.left < cut.right).then_some(cut)
    }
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
        if thickness <= 0 || thickness.checked_rem_euclid(2)? != 0 {
            return None;
        }
        Some(Self {
            units_per_em: i64::from(face.units_per_em()),
            position: i64::from(metrics.position),
            thickness,
            descent: qt_descent(face)?,
        })
    }
}

/// The descent Qt takes from a face's tables to lay a line, in font units, positive below the
/// baseline: the KDE reader's pick (`reader::kde::qt_line_metrics`, kde-more.md K175) for a face
/// without embedded bitmaps: OS/2's pair where the table has 78 bytes, its typo ascender and
/// descender where `fsSelection` has `USE_TYPO_METRICS` (bit 7), else its win ascent and
/// descent, else `hhea`'s ascender and descender where the table has 10 bytes, each pair taken
/// only where it is not 0 and 0. `None` for a face with embedded bitmaps (an `EBLC`, `CBLC` or
/// `bdat` table that is not empty: Qt keeps FreeType's metrics there, which no underline was
/// measured with) and where the pair taken sums to 0 or less or none is.
fn qt_descent(face: &Face<'_>) -> Option<i64> {
    /// `fsSelection`'s `USE_TYPO_METRICS` bit.
    const USE_TYPO_METRICS: u16 = 0x80;
    let raw = face.raw_face();
    let table = |tag: &[u8; 4]| raw.table(Tag::from_bytes(tag));
    if [b"EBLC", b"CBLC", b"bdat"]
        .into_iter()
        .any(|tag| table(tag).is_some_and(|bytes| !bytes.is_empty()))
    {
        return None;
    }
    let pair =
        |ascent: i64, descent: i64| (ascent != 0 || descent != 0).then_some((ascent, descent));
    let from_os2 = table(b"OS/2")
        .filter(|os2| os2.len() >= 78)
        .and_then(|os2| {
            if be_u16(os2, 62)? & USE_TYPO_METRICS != 0 {
                pair(be_i16(os2, 68)?, be_i16(os2, 70)?.checked_neg()?)
            } else {
                pair(i64::from(be_u16(os2, 74)?), i64::from(be_u16(os2, 76)?))
            }
        });
    let from_hhea = table(b"hhea")
        .filter(|hhea| hhea.len() >= 10)
        .and_then(|hhea| pair(be_i16(hhea, 4)?, be_i16(hhea, 6)?.checked_neg()?));
    let (ascent, descent) = from_os2.or(from_hhea)?;
    (ascent.checked_add(descent)? > 0).then_some(descent)
}

/// The big-endian `u16` at `at` in `table`.
fn be_u16(table: &[u8], at: usize) -> Option<u16> {
    let bytes = table.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes(bytes.try_into().ok()?))
}

/// The big-endian `i16` at `at` in `table`, widened.
fn be_i16(table: &[u8], at: usize) -> Option<i64> {
    be_u16(table, at).map(|value| i64::from(i16::from_be_bytes(value.to_be_bytes())))
}

/// Where KDE's Qt draws the mnemonic's line under a marked character, and how thick
/// (kde-more.md K667 to K673, probe QU: Qt 6.12.1, Breeze; every one of 9856 images of seven
/// faces at 44 sizes, four sub-pixel tops, antialiased and not, at scales 1, 1.25, 1.5 and 2,
/// and 160 of 160 lines under menu bar titles, menu entries, push buttons and check boxes, the
/// 9 of them a kerned label cuts with [`QtMnemonicLine::cut_to_label`]).
///
/// `face` and `index` are the face the label is drawn in, `size_px` its size as
/// [`crate::fonts::qt_bounding_width`] takes it, `scale` the device-pixel ratio, `host` what
/// the label belongs to; `baseline` is the label's baseline, unrounded, and `piece` the pen's
/// start and end of the piece holding the marked character ([`crate::fonts::qt_mnemonic_pieces`],
/// its advance [`crate::fonts::qt_advance`]), in logical pixels from the window's top left corner.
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
/// Qt takes at KDE's default hinting, light: with hinting medium or full at a scale of 1 Qt
/// rounds the descent to a whole pixel, and the line was not measured so.
///
/// `None` where the face does not parse or its table directory's tags do not rise strictly
/// (as [`crate::fonts::TextWidthFace::new`]), has no `post` table, an underline thickness of 0
/// or less, or an odd one (the half of it the position takes was not measured off a whole
/// number), embedded bitmaps (an `EBLC`, `CBLC` or `bdat` table that is not empty: Qt keeps
/// FreeType's metrics there, with which no line was measured), no ascent and descent pair, or
/// one that sums to 0 or less, or 0 units per em; where the size is refused as
/// [`crate::fonts::qt_bounding_width`] refuses it,
/// `scale` is not a positive number, `baseline` is not finite, the piece's start is not a
/// number of 0 or more (a pen left of the window's edge was not measured: the integer part is
/// taken of positions of 0 or more) or its end is not a finite number of at least its start;
/// a figure beyond `i64`.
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
    if !(scale.is_finite() && scale > 0.0 && baseline.is_finite()) {
        return None;
    }
    if !(piece.start >= 0.0 && piece.end.is_finite() && piece.end >= piece.start) {
        return None;
    }
    let antialiased = host == MnemonicLineHost::MenuBarTitle;
    let at = underline.at(px)?;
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
    let logical = |fixed: i64| fixed as f64 / PIXEL as f64;
    let scale = f64::from(scale);
    let device = |logical: f64| (scale * logical) as f32;
    Some(QtMnemonicLine {
        top: device(f64::from(baseline) + logical(below)),
        height: device(logical(thickness)),
        left: device(f64::from(piece.start).trunc()),
        right: device(f64::from(piece.end).trunc()),
        antialiased,
        wide: at.line_width > PIXEL,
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
    /// zero (K173). `None` where a figure leaves `i64` or there are no units per em.
    fn at(self, px: i64) -> Option<LineFigures> {
        let y_scale = Scale::new(px, self.units_per_em)?.x_scale;
        let thickness = mul_fix(self.thickness, y_scale)?;
        let position = mul_fix(
            self.position.checked_sub(self.thickness.checked_div(2)?)?,
            y_scale,
        )?
        .checked_neg()?
        .checked_sub(thickness.checked_div_euclid(2)?)?;
        let descent =
            (self.descent as f64 * px as f64 / self.units_per_em as f64 * PIXEL as f64).trunc();
        // i64's range as f64: its ends are powers of two and exact
        if descent.is_nan() || descent.abs() >= 2.0_f64.powi(63) {
            return None;
        }
        Some(LineFigures {
            position,
            line_width: thickness.max(PIXEL),
            descent: descent as i64,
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

    /// Probe QU's records (kde-more.md K667 to K673): its faces' tables, the figures Qt gave at
    /// each face size and every line it read.
    const FIXTURE: &str = include_str!("../../../tests/fixtures/qt-mnemonic-line.txt");

    /// A face's `head` and `post` figures as the fixture gives them.
    type Tables = (i64, i64, i64);

    /// The fixture's faces, its figures by face and size, and its lines' fields.
    type Fixture = (
        BTreeMap<&'static str, Tables>,
        BTreeMap<(&'static str, i64), LineFigures>,
        Vec<Vec<&'static str>>,
    );

    /// A row a line was read in: its row and coverage (none where only the columns were read)
    /// and its first and last column.
    type ReadRow = (Option<i64>, Option<f64>, (i64, i64));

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
                        LineFigures {
                            position: number(fields[3]),
                            line_width: number(fields[4]),
                            descent: number(fields[5]),
                        },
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
                            |((_, px), qt)| {
                                underline(*descent).at(*px).unwrap().descent == qt.descent
                            },
                        )
                    })
                    .collect();
                assert_eq!(fits.len(), 1, "{face}: descents {fits:?}");
                (face, underline(fits[0]))
            })
            .collect()
    }

    /// QU's 245 face sizes (seven faces, 8 to 64 px): `underlinePos`, `lineWidth` and `descent`
    /// as `QFontMetricsF` gave them follow from the face's `post` table and one whole number of
    /// descent units (K672).
    #[test]
    fn qu_s_figures_follow_the_tables() {
        let (_, figures, _) = fixture();
        let underlines = underlines();
        assert_eq!(underlines.len(), 7);
        assert_eq!(figures.len(), 245);
        for ((face, px), qt) in figures {
            assert_eq!(underlines[face].at(px), Some(qt), "{face} at {px} px");
        }
    }

    /// The rows and columns of a line as the rule paints them: each row with its coverage, and
    /// the columns; `None` for the columns where the rule leaves the first one open.
    fn painted(line: QtMnemonicLine) -> (BTreeMap<i64, f64>, Option<(i64, i64)>) {
        let (top, bottom) = (f64::from(line.top), f64::from(line.top + line.height));
        if line.antialiased {
            let rows = (top.floor() as i64..bottom.ceil() as i64)
                .map(|row| {
                    let covered = bottom.min(row as f64 + 1.0) - top.max(row as f64);
                    (row, covered)
                })
                .collect();
            let columns = (
                f64::from(line.left).floor() as i64,
                f64::from(line.right).ceil() as i64 - 1,
            );
            (rows, Some(columns))
        } else {
            let rows = line.aliased_rows().unwrap().map(|row| (row, 1.0)).collect();
            let columns = line
                .aliased_columns()
                .map(|columns| (columns.start, columns.end - 1));
            (rows, columns)
        }
    }

    /// Every line QU read follows the rule: 9856 sweep images (seven faces at 44 sizes, four
    /// sub-pixel tops, antialiased and not, at scales 1, 1.25, 1.5 and 2), 160 lines under menu
    /// bar titles, menu entries, push buttons and check boxes (12 of the titles cut at a label
    /// whose mark kerns, 9 of them where the cut moves the line), and 12 lines of the kern case
    /// cut at their label (K667 to K671). Rows within 0.02 of the coverage; a row of coverage
    /// 0.5 or more spans the rule's columns, a fainter one lies within them; the 752 images
    /// whose first column lies on a half pixel under a line thicker than 1 pixel take either.
    #[test]
    fn qu_s_lines_are_the_rule_s() {
        let (_, _, lines) = fixture();
        let underlines = underlines();
        let number = |field: &str| field.parse::<i64>().unwrap();
        let (mut sweep, mut widget, mut kern, mut either) = (0, 0, 0, 0);
        for fields in &lines {
            let what = fields[1];
            let scale: f32 = fields[2].parse().unwrap();
            let host = match fields[5] {
                "title" => MnemonicLineHost::MenuBarTitle,
                "entry" => MnemonicLineHost::MenuEntry,
                "control" => MnemonicLineHost::Control,
                other => panic!("{what}: the host {other}"),
            };
            let logical = |field: &str| number(field) as f32 / 64.0;
            let mut drawn = line(
                underlines[fields[3]],
                number(fields[4]),
                scale,
                host,
                logical(fields[6]),
                logical(fields[7])..logical(fields[8]),
            )
            .unwrap();
            if fields[9] != "-" || fields[10] != "-" {
                let edge = |field: &str, none: f32| {
                    if field == "-" {
                        none
                    } else {
                        scale * field.parse::<f32>().unwrap()
                    }
                };
                drawn = drawn
                    .cut_to_label(
                        edge(fields[9], f32::NEG_INFINITY),
                        edge(fields[10], f32::INFINITY),
                    )
                    .unwrap();
            }
            let (rows, columns) = painted(drawn);
            if columns.is_none() {
                either += 1;
            }
            let read: Vec<ReadRow> = fields[11]
                .split(',')
                .map(|row| {
                    let parts: Vec<&str> = row.split(':').collect();
                    let (first, last) = parts[parts.len() - 1].split_once("..").unwrap();
                    let span = (number(first), number(last));
                    match parts.as_slice() {
                        ["-", _] => (None, None, span),
                        [row, coverage, _] => {
                            (Some(number(row)), Some(coverage.parse().unwrap()), span)
                        }
                        _ => panic!("{what}: the row {row}"),
                    }
                })
                .collect();
            for (row, coverage, span) in &read {
                if let (Some(row), Some(coverage)) = (row, coverage) {
                    assert!(
                        rows.contains_key(row),
                        "{what} at {scale}: row {row} drawn, not the rule's"
                    );
                    let rule = rows[row];
                    assert!(
                        (rule - coverage).abs() <= 0.02,
                        "{what} at {scale}: row {row} {coverage}, the rule's {rule}"
                    );
                }
                let Some(columns) = columns else {
                    let first = (f64::from(drawn.left) - 0.5).floor() as i64 + 1;
                    assert!(drawn.wide, "{what} at {scale}: a tie of a 1-pixel line");
                    assert!(span.0 == first || span.0 == first - 1, "{what} at {scale}");
                    continue;
                };
                match (row, coverage) {
                    (Some(row), Some(coverage)) => {
                        if *coverage >= 0.5 {
                            assert_eq!(*span, columns, "{what} at {scale}: row {row}");
                        } else {
                            assert!(
                                columns.0 <= span.0 && span.1 <= columns.1,
                                "{what} at {scale}: row {row} {span:?}, the rule's {columns:?}"
                            );
                        }
                    }
                    _ => assert_eq!(*span, columns, "{what} at {scale}"),
                }
            }
            if read.iter().all(|(row, _, _)| row.is_some()) {
                for (row, coverage) in &rows {
                    assert!(
                        *coverage <= 0.02 || read.iter().any(|(read, _, _)| *read == Some(*row)),
                        "{what} at {scale}: row {row} not drawn"
                    );
                }
            }
            match what.split(' ').next() {
                Some("sweep") => sweep += 1,
                Some("widget") => widget += 1,
                Some("kern") => kern += 1,
                _ => panic!("the line {what}"),
            }
        }
        assert_eq!((sweep, widget, kern), (9856, 160, 12));
        assert_eq!(either, 752);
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

    /// K640: a label in DejaVu Sans lies a row higher than one in Noto Sans at the same
    /// baseline: its underline position 0.2656 rounds up to 1 where Noto Sans' 1.2969 rounds up
    /// to 2 (K667).
    #[test]
    fn k640_dejavu_sans_line_lies_a_row_higher() {
        let at = |underline| {
            line(
                underline,
                13,
                1.0,
                MnemonicLineHost::MenuEntry,
                20.0,
                0.0..9.0,
            )
            .unwrap()
            .aliased_rows()
        };
        assert_eq!(at(NOTO_SANS), Some(22..23));
        assert_eq!(at(DEJAVU_SANS), Some(21..22));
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
    /// sets `USE_TYPO_METRICS`, its win pair where not; a face with embedded bitmaps, an odd or
    /// no thickness refused.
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
        for thickness in [51_i16, 0, -50] {
            let mut odd = face.clone();
            odd[post + 10..post + 12].copy_from_slice(&thickness.to_be_bytes());
            assert_eq!(read(&odd), None, "thickness {thickness}");
        }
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
        assert_eq!(title.cut_to_label(137.5, 140.0), None);
        let entry = band(10.0, 311.25, false, false);
        assert_eq!(
            entry.cut_to_label(300.0, 320.0).map(|l| l.right),
            Some(319.25)
        );
        assert_eq!(entry.cut_to_label(312.0, 330.0), None);
        assert_eq!(entry.cut_to_label(300.0, 311.0), None);
        let at = |scale, piece| line(NOTO_SANS, 13, scale, MnemonicLineHost::Control, 0.0, piece);
        assert!(at(1.0, -1.0..5.0).is_none());
        assert!(at(1.0, 5.0..4.0).is_none());
        assert!(at(f32::NAN, 0.0..5.0).is_none());
        assert!(at(0.0, 0.0..5.0).is_none());
        assert!(at(1.0, 0.0..f32::INFINITY).is_none());
    }
}
