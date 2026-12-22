//! The width KDE's Qt gives a text, `QFontMetrics::boundingRect(text).width()`, computed from a
//! shaped text and the face it is drawn in (`docs/todo_v0.8.3_correct-values-facts/kde-more.md`
//! K251; measured on Qt 6.12.1 against 21 600 strings in Noto Sans and 25 002 in Fira Mono).
//!
//! All lengths are integers in 1/64 px (26.6 fixed point), each step rounded as FreeType and
//! HarfBuzz round it.

mod autofit;
mod glyf;
mod gsub;

use std::fmt;
use std::sync::{Arc, OnceLock};

use ttf_parser::{Face, GlyphId, Tag};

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
/// `None` where the rule cannot be followed: a face that does not parse, has no `glyf` and
/// `loca` tables (an outline the measurement did not cover), or has variation axes (`fvar`:
/// FreeType's varied outlines and advances are rounded in steps this does not follow, and
/// whether it reads a face as varied at all depends on how Qt opens it); a size that does not
/// round to a positive number of pixels FreeType can hold (an `FT_UShort`) or a `scale` that is
/// not a positive number; a glyph `0` (`.notdef`, a character the face lacks) or an id beyond
/// the face's glyphs; a glyph with an advance whose advance is not in `hmtx`, whose outline
/// FreeType would read differently or refuse (a `loca` entry missing, running backwards or past
/// `glyf`'s end; glyph data that does not read; a component past the face's glyphs or inside
/// itself, or nested more than 100 deep; more points or contours than FreeType holds; more than
/// 65,535 component records read for one glyph; a scaled component whose offset is
/// scaled with it, `SCALED_COMPONENT_OFFSET`, whose arithmetic is not followed), or a
/// composite that takes another glyph's advance (`USE_MY_METRICS`) of another length than its
/// own; at a `scale` of `1`, a glyph with an advance not hinted as Latin (above); a sum beyond
/// `i64` or a width beyond `u32`.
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
    /// it: a face that does not parse, has no `glyf` and `loca` tables, or has variation axes.
    #[must_use]
    pub fn new(data: D, index: u32) -> Option<Self> {
        let face = Face::parse(data.as_ref(), index).ok()?;
        if face.raw_face().table(Tag::from_bytes(b"fvar")).is_some() {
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
        let px = pixel_size(size_px)?;
        let load = load(scale)?;
        let face = Face::parse(self.data.as_ref(), self.index).ok()?;
        let outlines = Outlines::new(&face)?;
        let scale = Scale::new(px, i64::from(face.units_per_em()))?;
        let count = face.number_of_glyphs();
        let gsub = face.raw_face().table(Tag::from_bytes(b"GSUB"));

        let (mut pen, mut left, mut right) = (0_i64, None::<i64>, 0_i64);
        for glyph in glyphs {
            if glyph.glyph_id == 0 || glyph.glyph_id >= count {
                return None;
            }
            if glyph.x_advance == 0 {
                // a mark, which takes no room
                continue;
            }
            let id = GlyphId(glyph.glyph_id);
            let own = face.glyph_hor_advance(id)?;
            let outline = outlines.glyph(glyph.glyph_id, load, scale.x_scale)?;
            if outline.metrics != glyph.glyph_id
                && face.glyph_hor_advance(GlyphId(outline.metrics))? != own
            {
                return None;
            }
            let own = i64::from(own);
            let kerning = i64::from(glyph.x_advance).checked_sub(own)?;
            let advance = scale.advance(own)?.checked_add(scale.shaped(kerning)?)?;
            if advance != 0 {
                if load == Load::FontUnits
                    && !self
                        .coverage
                        .get_or_init(|| Coverage::new(&face))
                        .latin(glyph.glyph_id, gsub)
                {
                    return None;
                }
                let (low, high) = whole_pixels(outline.extent)?;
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
}
