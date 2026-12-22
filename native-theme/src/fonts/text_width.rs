//! The width KDE's Qt gives a text, `QFontMetrics::boundingRect(text).width()`, computed from a
//! shaped text and the face it is drawn in (`docs/todo_v0.8.3_correct-values-facts/kde-more.md`
//! K251; measured on Qt 6.12.1 against 21 600 strings, the rule's description in
//! `scratch-keep/todo_v0.8.3_correct-values/kde-measure/text-bounding-width/RESULT.md`).
//!
//! All lengths are integers in 1/64 px (26.6 fixed point), each step rounded as FreeType and
//! HarfBuzz round it.

use ttf_parser::{Face, GlyphId, OutlineBuilder, Tag};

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
/// order, in font units; `size_px` the font's pixel size, rounded here to a whole pixel as Qt
/// rounds it (a size in points is `pt * dpi / 72`, 10 pt at 96 dpi 13 px).
///
/// The rule: the pens are kept in 1/64 px, each glyph's advance its own advance scaled as
/// FreeType scales it (its linear advance, cut to 1/64 px) plus the shaper's adjustment scaled
/// and rounded as HarfBuzz does under Qt. Each glyph with an advance counts as a box in whole
/// pixels, its outline's control box (over all its points, on and off the curve) scaled and
/// widened outwards to whole pixels; a glyph without an outline, a space, as a box of no width
/// at its pen. The text's left end is the least of each glyph's pen plus its box's left edge, its
/// right end the greatest of each glyph's pen rounded up to a whole pixel plus its box's right
/// edge, and not less than `0`; the width is the right end less the left end, rounded to a whole
/// pixel, halves up. So it is neither the text's ink nor its advance, and comes out up to a few
/// pixels off either.
///
/// The rule is the one of light hinting and of none: Qt hints at no device-pixel ratio other
/// than 1, and at 1 the measured desktop's default gave the same widths. Under full hinting Qt
/// rounds each advance and adjustment to a whole pixel, which this rule does not (K251, tried
/// on one font only).
///
/// `variations` are the face's variation coordinates the text was shaped at, each axis's tag
/// and value in the axis's own units (`wght` `400.0`); a face without variation axes ignores
/// them, and an axis the face lacks is ignored. A varied face is read at those coordinates, its
/// advances and outlines as `gvar` and `HVAR` move them: Qt measures the outline FreeType
/// loaded, which for a varied face is the varied one, and this follows that from Qt's source;
/// it was not measured on a varied face. The varied outline's points, which fall between whole
/// font units, are counted rounded to the nearest unit, halves away from zero, and the varied
/// advance as ttf-parser rounds it; FreeType's own rounding of both was not checked against.
///
/// `None` where the rule cannot be followed: a face that does not parse, has no `glyf` table
/// (an outline the measurement did not cover) or more variation axes than ttf-parser applies;
/// a size that is not a positive number of pixels FreeType can hold (an `FT_UShort`); a glyph
/// `0` (`.notdef`, a character the face lacks) or an id beyond the face's glyphs; a glyph
/// without an advance in `hmtx` or whose outline does not read; a sum beyond `i64` or a width
/// beyond `u32`.
#[must_use]
pub fn qt_bounding_width(
    face: &[u8],
    index: u32,
    variations: &[([u8; 4], f32)],
    size_px: f32,
    glyphs: impl IntoIterator<Item = ShapedGlyph>,
) -> Option<u32> {
    let px = size_px.round();
    if !(px.is_finite() && px >= 1.0 && px <= f32::from(u16::MAX)) {
        return None;
    }
    // a whole number of pixels in u16's range, so the conversion is exact
    let px = i64::from(px as u16);
    let mut face = Face::parse(face, index).ok()?;
    let outlines = face.tables().glyf?;
    if face.is_variable() {
        for (tag, value) in variations {
            face.set_variation(Tag::from_bytes(tag), *value)?;
        }
    }
    let scale = Scale::new(px, i64::from(face.units_per_em()))?;
    let count = face.number_of_glyphs();

    let (mut pen, mut left, mut right) = (0_i64, None::<i64>, 0_i64);
    for glyph in glyphs {
        if glyph.glyph_id == 0 || glyph.glyph_id >= count {
            return None;
        }
        let id = GlyphId(glyph.glyph_id);
        let advance = if glyph.x_advance == 0 {
            // a mark, which takes no room
            0
        } else {
            let own = i64::from(face.glyph_hor_advance(id)?);
            let kerning = i64::from(glyph.x_advance).checked_sub(own)?;
            scale.advance(own)?.checked_add(scale.shaped(kerning)?)?
        };
        if advance != 0 {
            let (x_min, x_max) = control_box(&face, outlines, id)?;
            let (low, high) = scale.whole_pixel_box(x_min, x_max)?;
            let at = pen.checked_add(scale.shaped(i64::from(glyph.x_offset))?)?;
            let start = at.checked_add(low.checked_mul(PIXEL)?)?;
            let end = ceil_pixel(at)?.checked_add(high.checked_mul(PIXEL)?)?;
            left = Some(left.map_or(start, |left| left.min(start)));
            right = right.max(end);
        }
        pen = pen.checked_add(advance)?;
    }
    let Some(left) = left else {
        return Some(0);
    };
    let width = right
        .checked_sub(left)?
        .checked_add(HALF_PIXEL)?
        .checked_div_euclid(PIXEL)?;
    u32::try_from(width).ok()
}

/// The least and the greatest x of all the points of glyph `id`'s outline, on and off the curve,
/// in whole font units; `(0, 0)` for a glyph without an outline; `None` for one whose outline
/// does not read.
fn control_box(
    face: &Face<'_>,
    outlines: ttf_parser::glyf::Table<'_>,
    id: GlyphId,
) -> Option<(i64, i64)> {
    let mut extent = Extent::default();
    if face.outline_glyph(id, &mut extent).is_some() {
        let (low, high) = extent.range?;
        return Some((font_units(low)?, font_units(high)?));
    }
    // ttf-parser reads no outline both for a glyph without one, which has no data in `glyf`,
    // and for one whose data does not read
    let empty = extent.range.is_none() && outlines.bbox(id).is_none();
    empty.then_some((0, 0))
}

/// `value` of an outline's point rounded to whole font units, halves away from zero.
fn font_units(value: f32) -> Option<i64> {
    let whole = value.round();
    if !whole.is_finite() {
        return None;
    }
    // a whole number; a value beyond i64 saturates, which no outline's point reaches
    Some(whole as i64)
}

/// The x extent of the points an outline passes through and is pulled by.
#[derive(Debug, Default)]
struct Extent {
    range: Option<(f32, f32)>,
}

impl Extent {
    fn point(&mut self, x: f32) {
        self.range = Some(match self.range {
            None => (x, x),
            Some((low, high)) => (low.min(x), high.max(x)),
        });
    }
}

impl OutlineBuilder for Extent {
    fn move_to(&mut self, x: f32, _y: f32) {
        self.point(x);
    }

    fn line_to(&mut self, x: f32, _y: f32) {
        self.point(x);
    }

    fn quad_to(&mut self, x1: f32, _y1: f32, x: f32, _y: f32) {
        self.point(x1);
        self.point(x);
    }

    fn curve_to(&mut self, x1: f32, _y1: f32, x2: f32, _y2: f32, x: f32, _y: f32) {
        self.point(x1);
        self.point(x2);
        self.point(x);
    }

    fn close(&mut self) {}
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

    /// The control box from `x_min` to `x_max` font units, widened to whole pixels.
    fn whole_pixel_box(self, x_min: i64, x_max: i64) -> Option<(i64, i64)> {
        let low = mul_fix(x_min, self.x_scale)?.checked_div_euclid(PIXEL)?;
        let high = ceil_pixel(mul_fix(x_max, self.x_scale)?)?.checked_div_euclid(PIXEL)?;
        Some((low, high))
    }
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
    /// `tests/fixtures/fonts/FiraMono-LICENSE`): static, `glyf`, 1000 units per em, 1485 glyphs.
    fn fira_mono() -> Vec<u8> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fonts/FiraMono-Medium.ttf");
        std::fs::read(path).expect("the fixture face")
    }

    /// Fira Mono's "H" (glyph 43) and space (glyph 3), at their `hmtx` advances.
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

    /// An advance is cut, a kerning rounded; a box is widened outwards to whole pixels.
    #[test]
    fn advances_are_cut_and_boxes_widened() {
        let scale = Scale::new(13, 1000).expect("a scale");
        // 572 units at 13 px: 7.436 px, cut to 1/64
        assert_eq!(scale.advance(572), Some(475));
        assert_eq!(scale.shaped(-20), Some(-17));
        assert_eq!(scale.whole_pixel_box(-10, 500), Some((-1, 7)));
    }

    /// RESULT.md's worked example, "Echo" in Noto Sans Regular at 10 pt (13 px): pens 0,
    /// 7.2188, 13.4531 and 21.4844 px, whole-pixel boxes E 1..7, c 0..6, h 1..7, o 0..8, so the
    /// right end 22 + 8 and the left end 0 + 1, a width of 29 where its advance is 29.34. The
    /// glyphs and advances are Qt's (`tests/fixtures/qt-bounding-width.txt`); the face is the
    /// system's, and where it is not static Noto Sans Regular the example is skipped.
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
        let outlines = face.tables().glyf.expect("glyf");
        let glyphs = [(40_u16, 556_i64), (70, 480), (75, 618), (82, 605)];
        let scale = Scale::new(13, 1000).expect("a scale");
        let mut pen = 0;
        let mut pens = Vec::new();
        let mut boxes = Vec::new();
        for (id, advance) in glyphs {
            pens.push(pen);
            let (low, high) = control_box(&face, outlines, GlyphId(id)).expect("a box");
            boxes.push(scale.whole_pixel_box(low, high).expect("a whole-pixel box"));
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
            qt_bounding_width(&system.data, system.index, &[], 13.0, shaped),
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
    /// stands at its pen, 0.
    #[test]
    fn no_outline_is_no_width() {
        let face = fira_mono();
        assert_eq!(qt_bounding_width(&face, 0, &[], 13.0, []), Some(0));
        assert_eq!(qt_bounding_width(&face, 0, &[], 13.0, [SPACE]), Some(0));
        assert!(qt_bounding_width(&face, 0, &[], 13.0, [H]).is_some_and(|w| w > 0));
    }

    /// A face without variation axes ignores the coordinates it is given.
    #[test]
    fn a_static_face_ignores_variations() {
        let face = fira_mono();
        let plain = qt_bounding_width(&face, 0, &[], 13.0, [H, SPACE, H]);
        let varied = qt_bounding_width(&face, 0, &[(*b"wght", 700.0)], 13.0, [H, SPACE, H]);
        assert!(plain.is_some());
        assert_eq!(plain, varied);
    }

    /// What the rule cannot follow is `None`: bytes that are no face, `.notdef`, a glyph id
    /// beyond the face's, and a size of no whole pixel or beyond FreeType's.
    #[test]
    fn what_cannot_be_measured_is_none() {
        let face = fira_mono();
        assert_eq!(qt_bounding_width(b"not a face", 0, &[], 13.0, [H]), None);
        let notdef = ShapedGlyph { glyph_id: 0, ..H };
        assert_eq!(qt_bounding_width(&face, 0, &[], 13.0, [H, notdef]), None);
        let beyond = ShapedGlyph {
            glyph_id: 1485,
            ..H
        };
        assert_eq!(qt_bounding_width(&face, 0, &[], 13.0, [beyond]), None);
        for size in [0.4, -13.0, f32::NAN, f32::INFINITY, 65_536.0] {
            assert_eq!(qt_bounding_width(&face, 0, &[], size, [H]), None, "{size}");
        }
        assert!(qt_bounding_width(&face, 0, &[], 12.6, [H]).is_some());
    }
}
