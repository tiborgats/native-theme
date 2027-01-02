//! One weight of a variable font file, as a font file of its own.

use std::borrow::Cow;
use std::collections::BTreeMap;

use ttf_parser::{Face, GlyphId, OutlineBuilder, Tag};

/// The axis of the weight.
const WEIGHT: Tag = Tag::from_bytes(b"wght");
const HEAD: Tag = Tag::from_bytes(b"head");
const HHEA: Tag = Tag::from_bytes(b"hhea");
const HMTX: Tag = Tag::from_bytes(b"hmtx");
const MAXP: Tag = Tag::from_bytes(b"maxp");
const OS2: Tag = Tag::from_bytes(b"OS/2");
const GLYF: Tag = Tag::from_bytes(b"glyf");
const LOCA: Tag = Tag::from_bytes(b"loca");

/// What the file of one weight does not take over: the variations, other
/// outlines than the ones written here, and what the source computed of its
/// own outlines or bytes.
const LEFT_OUT: [Tag; 16] = [
    Tag::from_bytes(b"fvar"),
    Tag::from_bytes(b"gvar"),
    Tag::from_bytes(b"avar"),
    Tag::from_bytes(b"cvar"),
    Tag::from_bytes(b"HVAR"),
    Tag::from_bytes(b"VVAR"),
    Tag::from_bytes(b"MVAR"),
    Tag::from_bytes(b"STAT"),
    Tag::from_bytes(b"CFF "),
    Tag::from_bytes(b"CFF2"),
    Tag::from_bytes(b"VORG"),
    Tag::from_bytes(b"VARC"),
    Tag::from_bytes(b"hdmx"),
    Tag::from_bytes(b"LTSH"),
    Tag::from_bytes(b"VDMX"),
    Tag::from_bytes(b"DSIG"),
];

/// The length of a `maxp` table of version 1.0, the one of a font with
/// TrueType outlines (OpenType, `maxp`).
const MAXP_LENGTH: usize = 32;

/// The points a glyph can have: `maxp` counts them in two bytes.
const MOST_POINTS: usize = u16::MAX as usize;

/// The `OS/2` weight a face is marked bold from (`fsSelection`, `macStyle`).
const BOLD: u16 = 700;

/// Whether the face `index` of the font file `data` is drawn at more than
/// one weight.
pub(super) fn has_weights(data: &[u8], index: u32) -> bool {
    Face::parse(data, index).is_ok_and(|face| {
        face.variation_axes()
            .into_iter()
            .any(|axis| axis.tag == WEIGHT)
    })
}

/// The face `index` of the font file `data` at `weight` on its weight axis
/// and at the default of its others, as a font file without variations;
/// `None` where it has no such axis, the axis does not reach `weight`, or a
/// table is not what the format says.
///
/// Every outline is written as quadratic curves without hints, each
/// coordinate rounded to the font's unit, with the advances of that weight.
/// What the layout tables state by the axes, such as a kerning pair's
/// change by weight, stays at the default weight's.
pub(super) fn instance(data: &[u8], index: u32, weight: u16) -> Option<Vec<u8>> {
    let source = Face::parse(data, index).ok()?;
    let at = f32::from(weight);
    let axis = source
        .variation_axes()
        .into_iter()
        .find(|axis| axis.tag == WEIGHT)?;
    if !(axis.min_value..=axis.max_value).contains(&at) {
        return None;
    }
    // Without either, the outlines of the default weight would come out under
    // this one's name.
    let tables = source.tables();
    if tables.gvar.is_none() && tables.cff2.is_none() {
        return None;
    }
    let mut face = source.clone();
    face.set_variation(WEIGHT, at)?;

    let count = face.number_of_glyphs();
    let mut glyphs = Glyphs::default();
    for id in 0..count {
        glyphs.add(&source, &face, GlyphId(id))?;
    }
    glyphs.end()?;

    let raw = face.raw_face();
    let own = |tag: Tag| raw.table(tag).map(<[u8]>::to_vec);
    let bold = weight >= BOLD;

    let mut head = own(HEAD)?;
    // `checkSumAdjustment`, set over the whole file last.
    write(&mut head, 8, &[0; 4])?;
    for (place, bound) in [36, 38, 40, 42].into_iter().zip(glyphs.bounds?) {
        write(&mut head, place, &bound.to_be_bytes())?;
    }
    let style = read(&head, 44)? & !1 | u16::from(bold);
    write(&mut head, 44, &style.to_be_bytes())?;
    // `indexToLocFormat`: four bytes each.
    write(&mut head, 50, &1_u16.to_be_bytes())?;

    let mut hhea = own(HHEA)?;
    write(&mut hhea, 10, &glyphs.widest.to_be_bytes())?;
    write(&mut hhea, 34, &count.to_be_bytes())?;

    // The source's own, so its hinting program runs as in the source.
    let mut maxp = own(MAXP)?;
    if maxp.len() < MAXP_LENGTH {
        maxp = [0; MAXP_LENGTH].to_vec();
        write(&mut maxp, 0, &0x0001_0000_u32.to_be_bytes())?;
        write(&mut maxp, 4, &count.to_be_bytes())?;
        // `maxZones`: no twilight zone.
        write(&mut maxp, 14, &1_u16.to_be_bytes())?;
    }
    write(&mut maxp, 6, &glyphs.most_points.to_be_bytes())?;
    write(&mut maxp, 8, &glyphs.most_contours.to_be_bytes())?;
    // No glyph is composed of others.
    for place in [10, 12, 28, 30] {
        write(&mut maxp, place, &[0; 2])?;
    }

    let mut os2 = own(OS2)?;
    write(&mut os2, 4, &weight.to_be_bytes())?;
    // `fsSelection`: bit 5 is BOLD, bit 6 REGULAR.
    let selection = read(&os2, 62)? & !0b0110_0000 | (u16::from(bold) << 5);
    write(&mut os2, 62, &selection.to_be_bytes())?;

    let mut tables: BTreeMap<Tag, Cow<'_, [u8]>> = raw
        .table_records
        .into_iter()
        .filter(|record| !LEFT_OUT.contains(&record.tag))
        .filter_map(|record| Some((record.tag, Cow::Borrowed(raw.table(record.tag)?))))
        .collect();
    tables.extend(
        [
            (HEAD, head),
            (HHEA, hhea),
            (HMTX, glyphs.hmtx),
            (MAXP, maxp),
            (OS2, os2),
            (GLYF, glyphs.glyf),
            (LOCA, glyphs.loca),
        ]
        .map(|(tag, table)| (tag, Cow::Owned(table))),
    );
    file(&tables)
}

/// The font file of `tables` (OpenType, *Organization of an OpenType Font*):
/// the directory, then each table on a multiple of four bytes.
pub(super) fn file(tables: &BTreeMap<Tag, Cow<'_, [u8]>>) -> Option<Vec<u8>> {
    let count = u16::try_from(tables.len()).ok()?;
    let selector = u16::try_from(count.checked_ilog2()?).ok()?;
    let range = 16_u16.checked_shl(u32::from(selector))?;
    let shift = count.checked_mul(16)?.checked_sub(range)?;
    let mut file = Vec::new();
    file.extend(0x0001_0000_u32.to_be_bytes());
    for number in [count, range, selector, shift] {
        file.extend(number.to_be_bytes());
    }
    let mut offset = tables.len().checked_mul(16)?.checked_add(file.len())?;
    for (tag, table) in tables {
        for number in [
            tag.0,
            checksum(table),
            u32::try_from(offset).ok()?,
            u32::try_from(table.len()).ok()?,
        ] {
            file.extend(number.to_be_bytes());
        }
        offset = offset
            .checked_add(table.len())?
            .checked_next_multiple_of(4)?;
    }
    let mut head = None;
    for (tag, table) in tables {
        if *tag == HEAD {
            head = Some(file.len());
        }
        file.extend_from_slice(table);
        file.resize(file.len().checked_next_multiple_of(4)?, 0);
    }
    let adjustment = 0xB1B0_AFBA_u32.wrapping_sub(checksum(&file));
    write(&mut file, head?.checked_add(8)?, &adjustment.to_be_bytes())?;
    Some(file)
}

/// The sum of `data`'s big-endian words, its end filled with zeros.
fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0, |sum: u32, chunk| {
        let mut word = [0; 4];
        for (to, from) in word.iter_mut().zip(chunk) {
            *to = *from;
        }
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

/// The number at `place` of `table`.
fn read(table: &[u8], place: usize) -> Option<u16> {
    let bytes = table.get(place..place.checked_add(2)?)?;
    Some(u16::from_be_bytes(bytes.try_into().ok()?))
}

/// `bytes` in the place of those at `place` of `table`, which has them.
fn write(table: &mut [u8], place: usize, bytes: &[u8]) -> Option<()> {
    table
        .get_mut(place..place.checked_add(bytes.len())?)?
        .copy_from_slice(bytes);
    Some(())
}

/// The tables of the outlines and the advances, glyph after glyph.
#[derive(Default)]
struct Glyphs {
    glyf: Vec<u8>,
    loca: Vec<u8>,
    hmtx: Vec<u8>,
    /// The box round all: the least x and y, the greatest x and y.
    bounds: Option<[i16; 4]>,
    widest: u16,
    most_points: u16,
    most_contours: u16,
}

impl Glyphs {
    /// Adds the glyph `id` as `face` draws it, a weight of `source`.
    fn add(&mut self, source: &Face<'_>, face: &Face<'_>, id: GlyphId) -> Option<()> {
        self.end()?;
        let mut outline = Outline::default();
        let drawn = face.outline_glyph(id, &mut outline).is_some();
        // A glyph without an outline has none in the source; one that lost
        // it here has variations that could not be read.
        if outline.broken || (!drawn && outlined(source, id)) {
            return None;
        }
        let bearing = match outline.write(&mut self.glyf)? {
            Some(bounds) => {
                let [x0, y0, x1, y1] = bounds;
                self.bounds = Some(match self.bounds {
                    Some([a0, b0, a1, b1]) => [a0.min(x0), b0.min(y0), a1.max(x1), b1.max(y1)],
                    None => bounds,
                });
                x0
            }
            None => 0,
        };
        self.most_points = self
            .most_points
            .max(u16::try_from(outline.points.len()).ok()?);
        self.most_contours = self
            .most_contours
            .max(u16::try_from(outline.ends.len()).ok()?);
        let advance = face.glyph_hor_advance(id)?;
        self.widest = self.widest.max(advance);
        self.hmtx.extend(advance.to_be_bytes());
        self.hmtx.extend(bearing.to_be_bytes());
        Some(())
    }

    /// Where the outlines written so far end, for the glyph that follows or
    /// as the last one's end.
    fn end(&mut self) -> Option<()> {
        let end = u32::try_from(self.glyf.len()).ok()?;
        self.loca.extend(end.to_be_bytes());
        Some(())
    }
}

/// Whether `id` has an outline in `source`, as its tables draw it without
/// any variation.
fn outlined(source: &Face<'_>, id: GlyphId) -> bool {
    let mut outline = Outline::default();
    match source.tables().glyf {
        Some(glyf) => glyf.outline(id, &mut outline).is_some(),
        None => source.outline_glyph(id, &mut outline).is_some(),
    }
}

/// A point of an outline, on the curve or the middle one of a quadratic.
#[derive(Clone, Copy, PartialEq)]
struct Point {
    x: i16,
    y: i16,
    on: bool,
}

/// A glyph's outline as a `glyf` table states it.
#[derive(Default)]
struct Outline {
    points: Vec<Point>,
    /// The last point of each contour.
    ends: Vec<u16>,
    /// The first point of the contour being drawn.
    start: usize,
    /// Where the pen stands, unrounded.
    pen: (f32, f32),
    /// A coordinate or a count the table cannot state.
    broken: bool,
}

impl Outline {
    /// Adds a point; none once the outline is broken, so a file whose glyph
    /// has no end of points takes no more memory than one that is stated.
    fn point(&mut self, x: f32, y: f32, on: bool) {
        match (coordinate(x), coordinate(y)) {
            (Some(x), Some(y)) if !self.broken && self.points.len() < MOST_POINTS => {
                self.points.push(Point { x, y, on });
            }
            _ => self.broken = true,
        }
    }

    /// Writes the glyph to `glyf` and gives its box: the inner `None` where
    /// it has no point and takes no bytes, the outer where it cannot be
    /// stated.
    fn write(&self, glyf: &mut Vec<u8>) -> Option<Option<[i16; 4]>> {
        let xs = self.points.iter().map(|point| point.x);
        let ys = self.points.iter().map(|point| point.y);
        let (Some(x0), Some(y0), Some(x1), Some(y1)) = (
            xs.clone().min(),
            ys.clone().min(),
            xs.clone().max(),
            ys.clone().max(),
        ) else {
            return Some(None);
        };
        let bounds = [x0, y0, x1, y1];
        glyf.extend(i16::try_from(self.ends.len()).ok()?.to_be_bytes());
        for number in bounds {
            glyf.extend(number.to_be_bytes());
        }
        for end in &self.ends {
            glyf.extend(end.to_be_bytes());
        }
        // No instructions.
        glyf.extend([0; 2]);
        // A point's flags: on the curve or not, each coordinate two bytes.
        glyf.extend(self.points.iter().map(|point| u8::from(point.on)));
        steps(xs, glyf)?;
        steps(ys, glyf)?;
        glyf.resize(glyf.len().checked_next_multiple_of(4)?, 0);
        Some(Some(bounds))
    }
}

/// Writes each of `numbers` to `glyf` as its step from the one before.
fn steps(numbers: impl Iterator<Item = i16>, glyf: &mut Vec<u8>) -> Option<()> {
    let mut before = 0_i16;
    for number in numbers {
        glyf.extend(number.checked_sub(before)?.to_be_bytes());
        before = number;
    }
    Some(())
}

/// `v` rounded to the font's unit, where a `glyf` table can state it.
fn coordinate(v: f32) -> Option<i16> {
    let v = v.round();
    (f32::from(i16::MIN)..=f32::from(i16::MAX))
        .contains(&v)
        .then_some(v as i16)
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.pen = (x, y);
        self.point(x, y, true);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.pen = (x, y);
        self.point(x, y, true);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.pen = (x, y);
        self.point(x1, y1, false);
        self.point(x, y, true);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let across = Cubic([self.pen.0, x1, x2, x]);
        let up = Cubic([self.pen.1, y1, y2, y]);
        let parts = parts(across, up);
        let mut from = 0.;
        for part in 1..=parts {
            let to = f32::from(part) / f32::from(parts);
            self.point(across.middle(from, to), up.middle(from, to), false);
            self.point(across.at(to), up.at(to), true);
            from = to;
        }
        self.pen = (x, y);
    }

    fn close(&mut self) {
        let contour = self.points.get(self.start..).unwrap_or_default();
        // A contour of the table closes by itself, without its first point
        // stated again.
        if matches!(contour, [first, .., last] if first == last) {
            self.points.pop();
        }
        if self.points.len() > self.start {
            match u16::try_from(self.points.len().saturating_sub(1)) {
                Ok(end) => self.ends.push(end),
                Err(_) => self.broken = true,
            }
        }
        self.start = self.points.len();
    }
}

/// One coordinate of a cubic curve, by its four points.
#[derive(Clone, Copy)]
struct Cubic([f32; 4]);

impl Cubic {
    fn at(self, t: f32) -> f32 {
        let (Self([a, b, c, d]), u) = (self, 1. - t);
        u * u * u * a + 3. * u * u * t * b + 3. * u * t * t * c + t * t * t * d
    }

    fn slope(self, t: f32) -> f32 {
        let (Self([a, b, c, d]), u) = (self, 1. - t);
        3. * (u * u * (b - a) + 2. * u * t * (c - b) + t * t * (d - c))
    }

    /// The middle point of the quadratic in the place of the part from
    /// `from` to `to`: of the part's own four points, three quarters of the
    /// inner two less a quarter of the outer two.
    fn middle(self, from: f32, to: f32) -> f32 {
        let (start, end) = (self.at(from), self.at(to));
        let third = (to - from) / 3.;
        let inner = start + self.slope(from) * third + end - self.slope(to) * third;
        (3. * inner - start - end) / 4.
    }

    /// The curve's third difference, 0 for a quadratic.
    fn bend(self) -> f32 {
        let Self([a, b, c, d]) = self;
        d - 3. * c + 3. * b - a
    }
}

/// How many quadratics stand in a cubic's place, each within half a font
/// unit of it, which rounding a coordinate costs already: split in `n`, the
/// distance is `√3/36` of the third difference over `n³`.
fn parts(across: Cubic, up: Cubic) -> u16 {
    const WITHIN: f32 = 0.5;
    let distance = 3_f32.sqrt() / 36. * across.bend().hypot(up.bend());
    // No curve whose points the table can state needs more than 33.
    (distance / WITHIN).cbrt().ceil().clamp(1., 64.) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An outline takes as many points as the table counts, and the next
    /// one breaks it for good. Without the bound each point of a damaged
    /// file's glyph was kept until the glyph's end.
    #[test]
    fn an_outline_keeps_no_more_points_than_the_table_counts() {
        let mut outline = Outline::default();
        for _ in 0..MOST_POINTS {
            outline.line_to(0., 0.);
        }
        assert!(!outline.broken);
        outline.line_to(0., 0.);
        assert!(outline.broken);
        assert_eq!(outline.points.len(), MOST_POINTS);

        let mut outline = Outline::default();
        outline.line_to(f32::MAX, 0.);
        outline.line_to(0., 0.);
        assert!(outline.broken && outline.points.is_empty());
    }
}
