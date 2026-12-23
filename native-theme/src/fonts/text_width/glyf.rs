//! A face's TrueType outlines (`glyf`, `loca`) read for one glyph's horizontal extent the way
//! FreeType loads them under Qt: the glyph's place from `loca`, a simple glyph's points, and a
//! composite's components put together as FreeType puts them in each of the two loads Qt asks
//! for (K251). Written from FreeType 2.15.0's behaviour (`ttpload.c` `tt_face_get_location`,
//! `ttgload.c` `load_truetype_glyph`, `TT_Load_Simple_Glyph`, `TT_Load_Composite_Glyph`,
//! `TT_Process_Simple_Glyph`, `TT_Process_Composite_Component`, `ftgloadr.c`
//! `FT_GlyphLoader_CheckPoints`, `afloader.c` `af_loader_load_glyph`); no code taken from it.
//!
//! What FreeType would read differently, or refuse, is `None` here: a face with a `GLYF` table;
//! a `loca` entry that is
//! missing, runs backwards or past the end of `glyf`; glyph data that does not read; a
//! component that names a glyph past the face's or one of the composites it lies in, or that is
//! nested deeper than FreeType loads; an outline of more points or contours than FreeType
//! holds; and, FreeType's reading aside, more component records than this reads for one glyph
//! ([`COMPONENTS_MAX`]) and the one case whose arithmetic is not followed, a scaled component
//! whose offset is scaled with it (`SCALED_COMPONENT_OFFSET`). A composite's records are read
//! one at a time, as its components are loaded, so the work and the memory of one glyph are
//! bounded by those limits whatever the face holds.

use ttf_parser::{Face, Tag, head::IndexToLocationFormat};

use super::mul_fix;

/// The most points, and the most contours, FreeType holds in one outline (`FT_OUTLINE_POINTS_MAX`
/// and `FT_OUTLINE_CONTOURS_MAX`, `USHRT_MAX`, FreeType 2.15.0 `ftimage.h`), compared with the
/// outline's count and the count to add before any rounding up (`ftgloadr.c`
/// `FT_GlyphLoader_CheckPoints`).
const OUTLINE_MAX: usize = 65_535;
/// The points FreeType adds to each simple glyph it loads (its phantom points), counted against
/// [`OUTLINE_MAX`].
const PHANTOM_POINTS: usize = 4;
/// A simple glyph's contour count from which FreeType refuses it (`TT_Load_Simple_Glyph`).
const SIMPLE_CONTOURS_REFUSED: usize = 0x0FFF;
/// The deepest a component is nested in the glyph loaded: FreeType refuses a glyph loaded at a
/// nesting level over 100 (FreeType 2.15.0 `ttgload.c` `load_truetype_glyph`, "arbitrary
/// recursion limit"), the glyph asked for being at level 0.
const NESTING_MAX: usize = 100;
/// The most component records this reads for one glyph, a nested composite's read each time it
/// is met: this reader's own bound on the work a malformed face can ask for, past which it
/// gives `None`; FreeType has none. Set at the most points FreeType 2.15.0 holds in one outline
/// (`FT_OUTLINE_POINTS_MAX`, `USHRT_MAX`): a record of a simple glyph that brings points brings
/// at least one, but the records of nested composites bring none of their own (a chain of 100
/// nested records brings the one point at its end), so a glyph past it may hold no more points
/// than FreeType holds and still be refused here, as one of over 65,535 records that bring at
/// most 65,535 points, many of them nested composites or empty glyphs, which no face made to be
/// drawn needs.
const COMPONENTS_MAX: u32 = 65_535;

// A simple glyph's point flags.
const REPEAT: u8 = 0x08;
const X_SHORT: u8 = 0x02;
const X_SAME_OR_POSITIVE: u8 = 0x10;
const Y_SHORT: u8 = 0x04;
const Y_SAME_OR_POSITIVE: u8 = 0x20;

// A component's flags.
const ARGS_ARE_WORDS: u16 = 0x0001;
const ARGS_ARE_XY_VALUES: u16 = 0x0002;
const WE_HAVE_A_SCALE: u16 = 0x0008;
const MORE_COMPONENTS: u16 = 0x0020;
const WE_HAVE_AN_XY_SCALE: u16 = 0x0040;
const WE_HAVE_A_2X2: u16 = 0x0080;
const USE_MY_METRICS: u16 = 0x0200;
const SCALED_COMPONENT_OFFSET: u16 = 0x0800;

/// How FreeType loads a glyph's outline under Qt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Load {
    /// The auto-hinter's load, Qt's at a device-pixel ratio of 1 (light hinting): the outline
    /// read in font units, a composite's components put together in font units, and then each
    /// point scaled.
    FontUnits,
    /// The unhinted load, Qt's at any other ratio: each simple glyph's points scaled to 1/64 px
    /// as it is read, and a component's offset scaled on its own before it is added.
    Scaled,
}

/// One glyph as FreeType loads it: its extent and the glyph whose advance it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Glyph {
    /// The least and the greatest x of the outline's points, on and off the curve, in 1/64 px;
    /// `None` for a glyph without an outline.
    pub(super) extent: Option<(i64, i64)>,
    /// The glyph whose own advance FreeType gives this one: itself, or for a composite the last
    /// component marked `USE_MY_METRICS`, followed down.
    pub(super) metrics: u16,
}

/// A point of an outline, in font units or in 1/64 px, as the [`Load`] has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
}

/// The outline built up while one glyph loads.
#[derive(Debug, Default)]
struct Outline {
    points: Vec<Point>,
    contours: usize,
}

/// One component of a composite glyph, as FreeType reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Component {
    flags: u16,
    glyph: u16,
    /// The offset (signed) or the two point numbers (unsigned) the arguments hold.
    arguments: (i32, i32),
    /// The transform in 16.16, in FreeType's order: `xx`, `yx`, `xy`, `yy`, where
    /// `x' = xx x + xy y` and `y' = yx x + yy y`; `None` without a scale flag.
    matrix: Option<[i64; 4]>,
}

/// A composite being put together: its component records still to read, the component loaded
/// last and where its points start.
struct Frame<'a> {
    glyph: u16,
    /// Its data past the records read so far; `None` once its last record is read.
    records: Option<Bytes<'a>>,
    /// The component loaded last.
    current: Option<Component>,
    /// The outline's point count when this composite began.
    start: usize,
    /// The outline's point count when its current component began.
    base: usize,
    /// The glyph whose advance it takes so far.
    metrics: u16,
}

/// What one glyph's data holds.
enum Read<'a> {
    /// No outline, or a simple glyph, whose points are now in the outline.
    Done,
    /// A composite, its data past its header, where its component records start.
    Composite(Bytes<'a>),
}

/// A face's `glyf` and `loca` tables.
#[derive(Clone, Copy, Debug)]
pub(super) struct Outlines<'a> {
    glyf: &'a [u8],
    loca: &'a [u8],
    long: bool,
    count: u16,
}

impl<'a> Outlines<'a> {
    /// The tables of `face`; `None` for a face without `glyf` or `loca`, and for one with a
    /// `GLYF` table, whose outlines FreeType reads from it and `LOCA` instead, in a form this
    /// does not read (FreeType 2.15.0 `sfobjs.c` `sfnt_load_face`, `is_extended_glyf`).
    pub(super) fn new(face: &Face<'a>) -> Option<Self> {
        let raw = face.raw_face();
        if raw.table(Tag::from_bytes(b"GLYF")).is_some() {
            return None;
        }
        Some(Self {
            glyf: raw.table(Tag::from_bytes(b"glyf"))?,
            loca: raw.table(Tag::from_bytes(b"loca"))?,
            long: face.tables().head.index_to_location_format == IndexToLocationFormat::Long,
            count: face.number_of_glyphs(),
        })
    }

    /// Glyph `id` as FreeType loads it the `load` way at FreeType's `x_scale` (16.16); `None`
    /// where FreeType would read it differently or refuse it.
    pub(super) fn glyph(&self, id: u16, load: Load, x_scale: i64) -> Option<Glyph> {
        let mut outline = Outline::default();
        let mut metrics = id;
        let mut stack = Vec::new();
        if let Read::Composite(records) = self.read(id, load, x_scale, &mut outline)? {
            stack.push(Frame::new(id, records, 0));
        }
        let mut read: u32 = 0;
        while let Some(top) = stack.last_mut() {
            let Some(records) = top.records.as_mut() else {
                let Some(done) = stack.pop() else {
                    break;
                };
                match stack.last_mut() {
                    Some(parent) => parent.place(done.metrics, &mut outline, load, x_scale)?,
                    None => metrics = done.metrics,
                }
                continue;
            };
            read = read.checked_add(1)?;
            if read > COMPONENTS_MAX {
                return None;
            }
            let component = component(records, self.count)?;
            if component.flags & MORE_COMPONENTS == 0 {
                top.records = None;
            }
            top.current = Some(component);
            top.base = outline.points.len();
            // the component is loaded one level below the frame on top
            if stack.len() > NESTING_MAX {
                return None;
            }
            match self.read(component.glyph, load, x_scale, &mut outline)? {
                Read::Done => {
                    stack
                        .last_mut()?
                        .place(component.glyph, &mut outline, load, x_scale)?
                }
                Read::Composite(records) => {
                    // FreeType refuses a composite met again inside itself
                    if stack.iter().any(|frame| frame.glyph == component.glyph) {
                        return None;
                    }
                    let start = outline.points.len();
                    stack.push(Frame::new(component.glyph, records, start));
                }
            }
        }
        let extent = outline.points.iter().map(|point| point.x).fold(
            None,
            |range: Option<(i64, i64)>, x| {
                Some(range.map_or((x, x), |(low, high)| (low.min(x), high.max(x))))
            },
        );
        let extent = match (load, extent) {
            // the auto-hinter scales each point; the least and the greatest stay so
            (Load::FontUnits, Some((low, high))) => {
                Some((mul_fix(low, x_scale)?, mul_fix(high, x_scale)?))
            }
            (_, extent) => extent,
        };
        Some(Glyph { extent, metrics })
    }

    /// Glyph `id`'s `xMin` as FreeType takes it, the left of the box its header states; `0` for
    /// a glyph without an outline, its data empty or its header stating no contour (FreeType
    /// takes the box of such a glyph as 0, `load_truetype_glyph`, whatever its header states);
    /// `None` where its data does not read.
    pub(super) fn x_min(&self, id: u16) -> Option<i16> {
        let data = self.data(id)?;
        if data.is_empty() {
            return Some(0);
        }
        let mut bytes = Bytes { data, at: 0 };
        if bytes.i16()? == 0 {
            return Some(0);
        }
        bytes.i16()
    }

    /// Glyph `id`'s data in `glyf`: empty where its two `loca` entries are equal (no outline),
    /// `None` where an entry is missing, the second lies before the first or past `glyf`'s end.
    fn data(&self, id: u16) -> Option<&'a [u8]> {
        let at = |index: usize| -> Option<usize> {
            if self.long {
                let start = index.checked_mul(4)?;
                let bytes = self.loca.get(start..start.checked_add(4)?)?;
                usize::try_from(u32::from_be_bytes(bytes.try_into().ok()?)).ok()
            } else {
                let start = index.checked_mul(2)?;
                let bytes = self.loca.get(start..start.checked_add(2)?)?;
                usize::from(u16::from_be_bytes(bytes.try_into().ok()?)).checked_mul(2)
            }
        };
        let index = usize::from(id);
        let (start, end) = (at(index)?, at(index.checked_add(1)?)?);
        if start > end {
            return None;
        }
        self.glyf.get(start..end)
    }

    /// Reads glyph `id`: a simple glyph's points into `outline`, or where a composite's component
    /// records start.
    fn read(&self, id: u16, load: Load, x_scale: i64, outline: &mut Outline) -> Option<Read<'a>> {
        let data = self.data(id)?;
        if data.is_empty() {
            return Some(Read::Done);
        }
        let mut bytes = Bytes { data, at: 0 };
        let contours = bytes.i16()?;
        // the rest of the header, the glyph's box, which FreeType does not take for the extent
        bytes.skip(8)?;
        match usize::try_from(contours) {
            Ok(0) => Some(Read::Done),
            Ok(contours) => {
                simple(&mut bytes, contours, load, x_scale, outline)?;
                Some(Read::Done)
            }
            Err(_) => Some(Read::Composite(bytes)),
        }
    }
}

/// Reads the component record at `bytes` of a face of `count` glyphs.
fn component(bytes: &mut Bytes<'_>, count: u16) -> Option<Component> {
    let flags = bytes.u16()?;
    let glyph = bytes.u16()?;
    if glyph >= count {
        return None;
    }
    let words = flags & ARGS_ARE_WORDS != 0;
    let arguments = match (flags & ARGS_ARE_XY_VALUES != 0, words) {
        (true, true) => (i32::from(bytes.i16()?), i32::from(bytes.i16()?)),
        (true, false) => (i32::from(bytes.i8()?), i32::from(bytes.i8()?)),
        (false, true) => (i32::from(bytes.u16()?), i32::from(bytes.u16()?)),
        (false, false) => (i32::from(bytes.u8()?), i32::from(bytes.u8()?)),
    };
    let matrix = if flags & WE_HAVE_A_SCALE != 0 {
        let scale = bytes.f2dot14()?;
        Some([scale, 0, 0, scale])
    } else if flags & WE_HAVE_AN_XY_SCALE != 0 {
        let (x, y) = (bytes.f2dot14()?, bytes.f2dot14()?);
        Some([x, 0, 0, y])
    } else if flags & WE_HAVE_A_2X2 != 0 {
        Some([
            bytes.f2dot14()?,
            bytes.f2dot14()?,
            bytes.f2dot14()?,
            bytes.f2dot14()?,
        ])
    } else {
        None
    };
    Some(Component {
        flags,
        glyph,
        arguments,
        matrix,
    })
}

impl<'a> Frame<'a> {
    fn new(glyph: u16, records: Bytes<'a>, start: usize) -> Self {
        Self {
            glyph,
            records: Some(records),
            current: None,
            start,
            base: start,
            metrics: glyph,
        }
    }

    /// Puts the component just loaded, whose advance is `metrics`'s, in place: its transform,
    /// then its offset, as FreeType does in the `load` way.
    fn place(
        &mut self,
        metrics: u16,
        outline: &mut Outline,
        load: Load,
        x_scale: i64,
    ) -> Option<()> {
        let component = self.current?;
        if component.flags & USE_MY_METRICS != 0 {
            self.metrics = metrics;
        }
        let count = outline.points.len();
        if count == self.base {
            return Some(());
        }
        if let Some([xx, yx, xy, yy]) = component.matrix {
            for point in outline.points.get_mut(self.base..)? {
                let x = mul_fix(point.x, xx)?.checked_add(mul_fix(point.y, xy)?)?;
                let y = mul_fix(point.x, yx)?.checked_add(mul_fix(point.y, yy)?)?;
                *point = Point { x, y };
            }
        }
        let (first, second) = component.arguments;
        let (dx, dy) = if component.flags & ARGS_ARE_XY_VALUES == 0 {
            // point `second` of the component onto point `first` of the composite so far
            let to = self.start.checked_add(usize::try_from(first).ok()?)?;
            let from = self.base.checked_add(usize::try_from(second).ok()?)?;
            if to >= self.base || from >= count {
                return None;
            }
            let (to, from) = (outline.points.get(to)?, outline.points.get(from)?);
            (to.x.checked_sub(from.x)?, to.y.checked_sub(from.y)?)
        } else {
            let (x, y) = (i64::from(first), i64::from(second));
            if x == 0 && y == 0 {
                return Some(());
            }
            if component.matrix.is_some() && component.flags & SCALED_COMPONENT_OFFSET != 0 {
                return None;
            }
            match load {
                Load::FontUnits => (x, y),
                // Qt sets one size for both axes, so y scales as x does
                Load::Scaled => (mul_fix(x, x_scale)?, mul_fix(y, x_scale)?),
            }
        };
        for point in outline.points.get_mut(self.base..)? {
            point.x = point.x.checked_add(dx)?;
            point.y = point.y.checked_add(dy)?;
        }
        Some(())
    }
}

/// Reads a simple glyph of `contours` contours from `bytes` (past its header) into `outline`.
fn simple(
    bytes: &mut Bytes<'_>,
    contours: usize,
    load: Load,
    x_scale: i64,
    outline: &mut Outline,
) -> Option<()> {
    if contours >= SIMPLE_CONTOURS_REFUSED {
        return None;
    }
    // each contour's last point, unsigned, past the one before
    let mut count: usize = 0;
    for _ in 0..contours {
        let end = usize::from(bytes.u16()?);
        if end < count {
            return None;
        }
        count = end.checked_add(1)?;
    }
    outline.contours = outline.contours.checked_add(contours)?;
    let points = outline
        .points
        .len()
        .checked_add(count)?
        .checked_add(PHANTOM_POINTS)?;
    if outline.contours > OUTLINE_MAX || points > OUTLINE_MAX {
        return None;
    }
    let instructions = bytes.u16()?;
    bytes.skip(usize::from(instructions))?;
    let mut flags = Vec::with_capacity(count);
    while flags.len() < count {
        let flag = bytes.u8()?;
        flags.push(flag);
        if flag & REPEAT != 0 {
            let repeat = usize::from(bytes.u8()?);
            if flags.len().checked_add(repeat)? > count {
                return None;
            }
            flags.extend(std::iter::repeat_n(flag, repeat));
        }
    }
    let xs = coordinates(bytes, &flags, X_SHORT, X_SAME_OR_POSITIVE)?;
    let ys = coordinates(bytes, &flags, Y_SHORT, Y_SAME_OR_POSITIVE)?;
    for (x, y) in xs.into_iter().zip(ys) {
        let point = match load {
            Load::FontUnits => Point { x, y },
            Load::Scaled => Point {
                x: mul_fix(x, x_scale)?,
                y: mul_fix(y, x_scale)?,
            },
        };
        outline.points.push(point);
    }
    Some(())
}

/// One axis of a simple glyph's points, each the sum of the deltas so far.
fn coordinates(
    bytes: &mut Bytes<'_>,
    flags: &[u8],
    short: u8,
    same_or_positive: u8,
) -> Option<Vec<i64>> {
    let mut value: i64 = 0;
    let mut values = Vec::with_capacity(flags.len());
    for flag in flags {
        let delta = if flag & short != 0 {
            let delta = i64::from(bytes.u8()?);
            if flag & same_or_positive != 0 {
                delta
            } else {
                delta.checked_neg()?
            }
        } else if flag & same_or_positive == 0 {
            i64::from(bytes.i16()?)
        } else {
            0
        };
        value = value.checked_add(delta)?;
        values.push(value);
    }
    Some(values)
}

/// A big-endian reader over glyph data.
struct Bytes<'a> {
    data: &'a [u8],
    at: usize,
}

impl Bytes<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let end = self.at.checked_add(N)?;
        let bytes = self.data.get(self.at..end)?.try_into().ok()?;
        self.at = end;
        Some(bytes)
    }

    fn skip(&mut self, count: usize) -> Option<()> {
        let end = self.at.checked_add(count)?;
        if end > self.data.len() {
            return None;
        }
        self.at = end;
        Some(())
    }

    fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(u8::from_be_bytes)
    }

    fn i8(&mut self) -> Option<i8> {
        self.take::<1>().map(i8::from_be_bytes)
    }

    fn u16(&mut self) -> Option<u16> {
        self.take::<2>().map(u16::from_be_bytes)
    }

    fn i16(&mut self) -> Option<i16> {
        self.take::<2>().map(i16::from_be_bytes)
    }

    /// A 2.14 number as FreeType widens it to 16.16: times 4.
    fn f2dot14(&mut self) -> Option<i64> {
        i64::from(self.i16()?).checked_mul(4)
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

    /// An `x_scale` of 40000 (16.16): MulFix(10) = 6, MulFix(110) = 67 (67.14), MulFix(60) =
    /// 37 (36.62), MulFix(200) = 122 (122.07), MulFix(30) = 18 (18.31).
    const X_SCALE: i64 = 40_000;

    fn words(values: &[i16]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect()
    }

    /// A triangle of one contour, its points (10, 0), (110, 0) and (60, 200), its flags as
    /// `flags`.
    fn triangle(flags: &[u8]) -> Vec<u8> {
        let mut data = words(&[1, 10, 0, 110, 200, 2, 0]);
        data.extend_from_slice(flags);
        data.extend(words(&[10, 100, -50, 0, 0, 200]));
        data
    }

    /// A composite of `records`, each its flags, glyph and the bytes after them.
    fn composite(records: &[(u16, u16, &[u8])]) -> Vec<u8> {
        let mut data = words(&[-1, 0, 0, 0, 0]);
        let last = records.len() - 1;
        for (i, (flags, glyph, rest)) in records.iter().enumerate() {
            let more = if i == last { 0 } else { MORE_COMPONENTS };
            data.extend((flags | more).to_be_bytes());
            data.extend(glyph.to_be_bytes());
            data.extend_from_slice(rest);
        }
        data
    }

    /// The test face's glyphs, `loca` in the long form:
    /// 0 empty; 1 the triangle; 2 the triangle under the 2x2 transform (0.5, 0, 0.25, 1), so
    /// x' = x / 2 + y / 4, then 30 units right; 3 the triangle, and the triangle again with its
    /// point 0 matched onto the first's point 2; 4 itself; 5 the triangle scaled 1 with its
    /// offset scaled too, 10 units right; 6 the same at no offset; 7 glyph 2, 5 units right,
    /// taking its advance; 8 a point match onto a point not yet loaded; 9 glyph 10, and 10 glyph
    /// 9; 11 two contours ending at the same point; 12 the triangle, its flags repeated; 13 a
    /// component past the face's 14 glyphs.
    fn face() -> (Vec<u8>, Vec<u8>) {
        const XY_WORDS: u16 = ARGS_ARE_XY_VALUES | ARGS_ARE_WORDS;
        let one = 0x4000_i16.to_be_bytes();
        let transform = words(&[30, 0, 0x2000, 0, 0x1000, 0x4000]);
        let scaled_offset = [&words(&[10, 0])[..], &one].concat();
        let unscaled_offset = [&words(&[0, 0])[..], &one].concat();
        let scale = XY_WORDS | WE_HAVE_A_SCALE | SCALED_COMPONENT_OFFSET;
        let glyphs = [
            Vec::new(),
            triangle(&[1, 1, 1]),
            composite(&[(XY_WORDS | WE_HAVE_A_2X2, 1, &transform)]),
            composite(&[(ARGS_ARE_XY_VALUES, 1, &[0, 0]), (0, 1, &[2, 0])]),
            composite(&[(ARGS_ARE_XY_VALUES, 4, &[0, 0])]),
            composite(&[(scale, 1, &scaled_offset)]),
            composite(&[(scale, 1, &unscaled_offset)]),
            composite(&[(ARGS_ARE_XY_VALUES | USE_MY_METRICS, 2, &[5, 0])]),
            composite(&[(ARGS_ARE_XY_VALUES, 1, &[0, 0]), (0, 1, &[3, 0])]),
            composite(&[(ARGS_ARE_XY_VALUES, 10, &[0, 0])]),
            composite(&[(ARGS_ARE_XY_VALUES, 9, &[0, 0])]),
            [&words(&[2, 10, 0, 110, 200, 2, 2, 0])[..], &[1, 1, 1]].concat(),
            triangle(&[1 | REPEAT, 2]),
            composite(&[(ARGS_ARE_XY_VALUES, 14, &[0, 0])]),
        ];
        let mut glyf = Vec::new();
        let mut loca = Vec::new();
        for glyph in &glyphs {
            loca.extend(u32::try_from(glyf.len()).unwrap().to_be_bytes());
            glyf.extend_from_slice(glyph);
        }
        loca.extend(u32::try_from(glyf.len()).unwrap().to_be_bytes());
        (glyf, loca)
    }

    fn extent(id: u16, load: Load) -> Option<(Option<(i64, i64)>, u16)> {
        let (glyf, loca) = face();
        let outlines = Outlines {
            glyf: &glyf,
            loca: &loca,
            long: true,
            count: 14,
        };
        outlines
            .glyph(id, load, X_SCALE)
            .map(|glyph| (glyph.extent, glyph.metrics))
    }

    /// A simple glyph: its points scaled each, or its least and greatest x scaled; the same
    /// here. Its flags repeated read as written out; contours that do not end further on each
    /// are `None`.
    #[test]
    fn a_simple_glyph_is_read_as_freetype_reads_it() {
        for load in [Load::FontUnits, Load::Scaled] {
            assert_eq!(extent(0, load), Some((None, 0)));
            assert_eq!(extent(1, load), Some((Some((6, 67)), 1)));
            assert_eq!(extent(12, load), Some((Some((6, 67)), 12)));
            assert_eq!(extent(11, load), None);
        }
    }

    /// A 2x2 transform: in font units the points become 5, 55 and 30 + 50 = 80, then 35, 85
    /// and 110 with the offset, scaled 21 and 67; scaled first they are 6, 67 and 37 (y 122),
    /// transformed term by term to 3, 34 (33.5) and 19 + 31 = 50 (18.5 and 30.5), then 21, 52
    /// and 68 with the offset scaled on its own, 18.
    #[test]
    fn a_transform_rounds_term_by_term() {
        assert_eq!(extent(2, Load::FontUnits), Some((Some((21, 67)), 2)));
        assert_eq!(extent(2, Load::Scaled), Some((Some((21, 68)), 2)));
    }

    /// A point match moves the second triangle by the first's point 2 less its own point 0:
    /// (50, 200) units, so its x runs 60..160 and the glyph's 10..160, scaled 6..98; scaled
    /// first, by (37 - 6, 122 - 0), its x 37..98. A point not loaded yet is `None`.
    #[test]
    fn a_point_match_moves_the_component() {
        assert_eq!(extent(3, Load::FontUnits), Some((Some((6, 98)), 3)));
        assert_eq!(extent(3, Load::Scaled), Some((Some((6, 98)), 3)));
        assert_eq!(extent(8, Load::Scaled), None);
    }

    /// A nested composite is put together inside out, and one marked `USE_MY_METRICS` gives
    /// its advance: glyph 7 is glyph 2's 35..110 units 5 right, scaled 24..70, or glyph 2's
    /// scaled 21..68 and 3 (MulFix(5) = 3.05).
    #[test]
    fn a_nested_composite_and_its_metrics() {
        assert_eq!(extent(7, Load::FontUnits), Some((Some((24, 70)), 2)));
        assert_eq!(extent(7, Load::Scaled), Some((Some((24, 71)), 2)));
    }

    /// What FreeType refuses, or what is not followed, is `None`: a composite inside itself,
    /// directly or through another, a component past the face's glyphs, and a scaled offset of
    /// a scaled component; at no offset there is nothing to scale.
    #[test]
    fn what_freetype_refuses_is_none() {
        for load in [Load::FontUnits, Load::Scaled] {
            assert_eq!(extent(4, load), None);
            assert_eq!(extent(9, load), None);
            assert_eq!(extent(13, load), None);
            assert_eq!(extent(5, load), None);
            assert_eq!(extent(6, load), Some((Some((6, 67)), 6)));
        }
    }

    /// `glyf` and `loca` (long) of `glyphs`, each its data, the first at the table's start.
    fn tables(glyphs: &[Vec<u8>]) -> (Vec<u8>, Vec<u8>) {
        let mut glyf = Vec::new();
        let mut loca = Vec::new();
        for glyph in glyphs {
            loca.extend(u32::try_from(glyf.len()).unwrap().to_be_bytes());
            glyf.extend_from_slice(glyph);
        }
        loca.extend(u32::try_from(glyf.len()).unwrap().to_be_bytes());
        (glyf, loca)
    }

    fn load(glyf: &[u8], loca: &[u8], count: u16, id: u16) -> Option<Glyph> {
        let outlines = Outlines {
            glyf,
            loca,
            long: true,
            count,
        };
        outlines.glyph(id, Load::FontUnits, X_SCALE)
    }

    /// An offset in bytes is signed: -10 in a byte moves the triangle as -10 in a word does.
    #[test]
    fn an_offset_in_a_byte_moves_back_too() {
        const XY_WORDS: u16 = ARGS_ARE_XY_VALUES | ARGS_ARE_WORDS;
        let back = (-10_i8).to_be_bytes();
        let (glyf, loca) = tables(&[
            triangle(&[1, 1, 1]),
            composite(&[(ARGS_ARE_XY_VALUES, 0, &[back[0], 0])]),
            composite(&[(XY_WORDS, 0, &words(&[-10, 0]))]),
        ]);
        for load in [Load::FontUnits, Load::Scaled] {
            let outlines = Outlines {
                glyf: &glyf,
                loca: &loca,
                long: true,
                count: 3,
            };
            let at = |id| outlines.glyph(id, load, X_SCALE).unwrap().extent.unwrap();
            assert_eq!(at(1), at(2));
            assert!(at(1).0 < at(0).0 && at(1).1 < at(0).1);
        }
    }

    /// A point number in a byte is unsigned: point 129 of a line of 130 points in a byte matches
    /// as in a word.
    #[test]
    fn a_point_number_in_a_byte_reaches_past_127() {
        // one contour of 130 points, (1, 0) to (130, 0), each a byte to the right of the last
        let mut line = words(&[1, 1, 0, 130, 0, 129, 0]);
        line.extend([0x37 | REPEAT, 129]);
        line.extend([1; 130]);
        line.extend([0; 130]);
        let (glyf, loca) = tables(&[
            triangle(&[1, 1, 1]),
            line,
            composite(&[(ARGS_ARE_XY_VALUES, 1, &[0, 0]), (0, 0, &[129, 0])]),
            composite(&[
                (ARGS_ARE_XY_VALUES, 1, &[0, 0]),
                (ARGS_ARE_WORDS, 0, &words(&[129, 0])),
            ]),
        ]);
        for load in [Load::FontUnits, Load::Scaled] {
            let outlines = Outlines {
                glyf: &glyf,
                loca: &loca,
                long: true,
                count: 4,
            };
            let at = |id| outlines.glyph(id, load, X_SCALE).unwrap().extent.unwrap();
            assert_eq!(at(2), at(3));
            assert_eq!(at(2).0, at(1).0);
            assert!(at(2).1 > at(1).1 && at(2).1 > at(0).1);
        }
    }

    /// A chain of composites, each of the one before, over an empty glyph 0: loaded from glyph
    /// `n`, glyph 0 is at nesting level `n`, which FreeType refuses over 100.
    #[test]
    fn a_component_nested_deeper_than_freetype_loads_is_none() {
        let chain = |n: u16| {
            let mut glyphs = vec![Vec::new()];
            glyphs.extend((1..=n).map(|id| composite(&[(ARGS_ARE_XY_VALUES, id - 1, &[0, 0])])));
            tables(&glyphs)
        };
        let (glyf, loca) = chain(100);
        assert_eq!(
            load(&glyf, &loca, 101, 100),
            Some(Glyph {
                extent: None,
                metrics: 100
            })
        );
        let (glyf, loca) = chain(101);
        assert_eq!(load(&glyf, &loca, 102, 101), None);
    }

    /// A composite of 65,535 empty components reads; one of 65,536 is past this reader's bound.
    #[test]
    fn more_component_records_than_the_bound_are_none() {
        let records = |n: usize| {
            let record: (u16, u16, &[u8]) = (ARGS_ARE_XY_VALUES, 0, &[0, 0]);
            tables(&[Vec::new(), composite(&vec![record; n])])
        };
        let (glyf, loca) = records(65_535);
        assert_eq!(
            load(&glyf, &loca, 2, 1),
            Some(Glyph {
                extent: None,
                metrics: 1
            })
        );
        let (glyf, loca) = records(65_536);
        assert_eq!(load(&glyf, &loca, 2, 1), None);
    }

    /// The review's face of overlapping `loca` ranges (`glyf_model.py`): glyph `2j`'s data runs
    /// from its own header to `glyf`'s end, its 10-byte header (flags `0x802B`, glyph 0) read
    /// as a record by each composite before it, its one record naming glyph `2j + 2`; the odd
    /// glyphs and glyph `2d` empty. Read as FreeType reads it, each composite's records one at
    /// a time, the chain is refused at FreeType's nesting limit, or where a header read as a
    /// record names glyph 0 inside itself, at once and without holding the records.
    #[test]
    fn overlapping_records_are_refused_at_once() {
        let face = |d: u16| {
            let count = 2 * d + 2;
            let mut glyf = Vec::new();
            let mut starts = Vec::new();
            for j in 0..d {
                starts.push(u32::try_from(glyf.len()).unwrap());
                glyf.extend(0x802B_u16.to_be_bytes());
                glyf.extend([0; 8]);
                let next = if j < d - 1 { 2 * (j + 1) } else { 2 * d };
                glyf.extend(0x0022_u16.to_be_bytes());
                glyf.extend(next.to_be_bytes());
                glyf.extend([0, 0]);
            }
            glyf.extend(0x0002_u16.to_be_bytes());
            glyf.extend((2 * d).to_be_bytes());
            glyf.extend([0, 0]);
            let end = u32::try_from(glyf.len()).unwrap();
            let loca: Vec<u8> = (0..=count)
                .flat_map(|g| {
                    let at = if g % 2 == 0 && g / 2 < d {
                        starts[usize::from(g / 2)]
                    } else {
                        end
                    };
                    at.to_be_bytes()
                })
                .collect();
            (glyf, loca, count)
        };
        for d in [50, 1_000, 32_766] {
            let (glyf, loca, count) = face(d);
            let start = std::time::Instant::now();
            assert_eq!(load(&glyf, &loca, count, 0), None, "{d}");
            println!(
                "{d} composites, {} bytes of glyf: {:?}",
                glyf.len(),
                start.elapsed()
            );
        }
    }
}
