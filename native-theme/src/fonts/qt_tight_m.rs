//! The height of an "M" as KDE's Qt hints it, `QFontMetrics(font).tightBoundingRect("M")`'s
//! height T, the input KWin's Breeze title bar is laid out by (K1107: g = 2 · ceil(T / 2)), from
//! the face's own tables. A fit to measurements, probe Q54 (to be K-rows), traced in no source.

use ttf_parser::{Face, OutlineBuilder, Tag};

/// One pixel in 26.6 fixed point.
const PIXEL: u64 = 64;
/// Half of [`PIXEL`], added before a division by it rounds halves up.
const HALF_PIXEL: u64 = 32;
/// Added to the "o"'s top in 1/64 px before it is cut to a whole pixel: a fraction of 24/64 or
/// more goes up (Q54, to be K-rows: of 289 pairs of thresholds tried, 16 to 32 for the "o" and 24
/// to 40 for the "M", only 24 and [`HALF_PIXEL`] reproduce every reading).
const O_UP: u64 = 40;
/// One in 16.16 fixed point.
const FIXED_ONE: u64 = 65_536;
/// Half of [`FIXED_ONE`], added before a division by it rounds halves up.
const FIXED_HALF: u64 = 32_768;
/// The logical DPI Qt draws a point size at (Q54, to be K-rows: offscreen and on Xvfb).
const DPI: f64 = 96.0;
/// Points per inch.
const POINTS_PER_INCH: f64 = 72.0;
/// The largest magnitude to which an `f32` holds every whole number, 2^24.
const F32_WHOLE: f32 = 16_777_216.0;

/// Qt's T of the face at `index` in `face` at the whole pixel size `px`: the height in whole
/// pixels of `QFontMetrics(font).tightBoundingRect("M")`, a fit to measurements (Q54, to be
/// K-rows: 2418 of 2418 readings, at 6 to 48 px and 6 to 24 pt, of the 39 faces of 20 families
/// of the class below; the fixture `tests/fixtures/qt-tight-m-height.txt` holds them).
///
/// The fit, in 64-bit integers, every division a floor division of non-negative integers, with
/// U the face's units per em and the tops those of the glyph boxes of "o" and "M" in font units:
/// `scale = (px · 64 · 65536 + U / 2) / U` (font units to 1/64 px, 16.16); the "o"'s top
/// `v = (o_top · scale + 32768) / 65536`; to a whole pixel, up from a fraction of 24/64,
/// `fit = (v + 40) / 64 · 64`; the adjusted scale `ns = (scale · fit + v / 2) / v`; the "M"'s top
/// `cap = (M_top · ns + 32768) / 65536`; and T = `(cap + 32) / 64`. The "o" stands for whatever
/// the hinter measures, which was not traced; the face's TrueType hinting tables play no part.
///
/// Valid where Q54 measured it alone: Qt 6.12.1 with fontconfig's slight hinting (hinting on,
/// autohint off) at a scale of 1. Under other hinting, another Qt or FreeType, or another scale,
/// the rule was not measured, and the caller does not take it there.
///
/// `None` unless the face is of the class the fit reproduces: TrueType outlines (a `glyf` table,
/// no `CFF ` or `CFF2` table); the glyphs of "o", "M" and "H" present; the "M" box's bottom 0 and
/// its top the "H" box's top. `None` where `emboldened`, the face drawn emboldened for a bold
/// request it has no bold face for: Q54 saw such an "M" stand ceil(px / 24) higher, but did not
/// trace when Qt emboldens. `None` for a face with variation axes (an `fvar` table): the boxes of
/// the instance Qt draws were not checked against these. `None` where the face does not parse or
/// its table directory's tags do not rise strictly, where a box is not whole font units or its
/// outline's control points pass its on-curve points (the outline's own box, which Q54 read, is
/// then not the box of its points), and where the figures leave 64 bits or `px` is 0.
pub(crate) fn qt_tight_m_height(face: &[u8], index: u32, px: u32, emboldened: bool) -> Option<u32> {
    if emboldened {
        return None;
    }
    let face = Face::parse(face, index).ok()?;
    let raw = face.raw_face();
    let has = |tag: &[u8; 4]| raw.table(Tag::from_bytes(tag)).is_some();
    if !tags_rise(&face) || !has(b"glyf") || has(b"CFF ") || has(b"CFF2") || has(b"fvar") {
        return None;
    }
    let (_, o_top) = extent(&face, 'o')?;
    let m = extent(&face, 'M')?;
    let (_, h_top) = extent(&face, 'H')?;
    tight_m_height_of(face.units_per_em(), o_top, m, h_top, px)
}

/// The whole pixel size Qt draws `points` at at 96 DPI: `round(points × 96 / 72)`, halves up
/// (Q54, to be K-rows: 6 to 24 pt at 8, 9, 11, 12, 13, 15, 16, 17, 19, 20, 21, 23, 24, 25, 27, 28,
/// 29, 31 and 32 px, each reading the same as at that pixel size). `None` where `points` is not
/// finite or not above 0, or the size is below 1 px or beyond `u32`.
pub(crate) fn qt_pixel_size_of_points(points: f32) -> Option<u32> {
    if !(points.is_finite() && points > 0.0) {
        return None;
    }
    let px = (f64::from(points) * DPI / POINTS_PER_INCH).round();
    (1.0..=f64::from(u32::MAX))
        .contains(&px)
        .then_some(px as u32)
}

/// T from the units per em, the "o" box's top, the "M" box's bottom and top and the "H" box's
/// top, at `px`: [`fit`] where the "M" stands on the baseline and is as high as the "H", `None`
/// elsewhere.
fn tight_m_height_of(
    units_per_em: u16,
    o_top: i64,
    (m_bottom, m_top): (i64, i64),
    h_top: i64,
    px: u32,
) -> Option<u32> {
    if m_bottom != 0 || m_top != h_top {
        return None;
    }
    fit(
        u64::from(units_per_em),
        u64::try_from(o_top).ok()?,
        u64::try_from(m_top).ok()?,
        u64::from(px),
    )
}

/// Q54's fit ([`qt_tight_m_height`]) from the units per em, the "o"'s and the "M"'s tops and the
/// pixel size; `None` where a figure leaves `u64`, a divisor is 0 or T leaves `u32`.
fn fit(units_per_em: u64, o_top: u64, m_top: u64, px: u64) -> Option<u32> {
    let scale = px
        .checked_mul(PIXEL)?
        .checked_mul(FIXED_ONE)?
        .checked_add(units_per_em.checked_div(2)?)?
        .checked_div(units_per_em)?;
    let o = fixed_round(o_top.checked_mul(scale)?)?;
    let whole = o
        .checked_add(O_UP)?
        .checked_div(PIXEL)?
        .checked_mul(PIXEL)?;
    let adjusted = scale
        .checked_mul(whole)?
        .checked_add(o.checked_div(2)?)?
        .checked_div(o)?;
    let cap = fixed_round(m_top.checked_mul(adjusted)?)?;
    u32::try_from(cap.checked_add(HALF_PIXEL)?.checked_div(PIXEL)?).ok()
}

/// `value` in 16.16 fixed point to a whole number, halves up.
fn fixed_round(value: u64) -> Option<u64> {
    value.checked_add(FIXED_HALF)?.checked_div(FIXED_ONE)
}

/// Whether the face's table records' tags rise strictly, as ttf-parser's look-up of a table by
/// its tag needs.
fn tags_rise(face: &Face<'_>) -> bool {
    let records = face.raw_face().table_records;
    records
        .into_iter()
        .zip(records.into_iter().skip(1))
        .all(|(before, after)| before.tag < after.tag)
}

/// The bottom and top in font units of the box of the glyph `c` maps to, from its outline
/// ([`VerticalExtent::whole`]); `None` where the face maps no glyph to `c` or the glyph has no
/// outline.
fn extent(face: &Face<'_>, c: char) -> Option<(i64, i64)> {
    let glyph = face.glyph_index(c)?;
    let mut extent = VerticalExtent::default();
    face.outline_glyph(glyph, &mut extent)?;
    extent.whole()
}

/// The lowest and the highest y of an outline's on-curve points (those a TrueType outline
/// implies between two control points included), and of its control points.
#[derive(Debug, Default)]
struct VerticalExtent {
    on_curve: Option<(f32, f32)>,
    control: Option<(f32, f32)>,
}

impl VerticalExtent {
    /// The outline's bottom and top, where no control point lies below or above its on-curve
    /// points, so that the outline's own box is that of its on-curve points, and both are whole
    /// font units.
    fn whole(&self) -> Option<(i64, i64)> {
        let (bottom, top) = self.on_curve?;
        if self
            .control
            .is_some_and(|(low, high)| low < bottom || high > top)
        {
            return None;
        }
        Some((whole_units(bottom)?, whole_units(top)?))
    }
}

/// `range` widened to hold `y`.
fn widen(range: &mut Option<(f32, f32)>, y: f32) {
    *range = Some(match *range {
        Some((low, high)) => (low.min(y), high.max(y)),
        None => (y, y),
    });
}

impl OutlineBuilder for VerticalExtent {
    fn move_to(&mut self, _x: f32, y: f32) {
        widen(&mut self.on_curve, y);
    }

    fn line_to(&mut self, _x: f32, y: f32) {
        widen(&mut self.on_curve, y);
    }

    fn quad_to(&mut self, _x1: f32, y1: f32, _x: f32, y: f32) {
        widen(&mut self.control, y1);
        widen(&mut self.on_curve, y);
    }

    fn curve_to(&mut self, _x1: f32, y1: f32, _x2: f32, y2: f32, _x: f32, y: f32) {
        widen(&mut self.control, y1);
        widen(&mut self.control, y2);
        widen(&mut self.on_curve, y);
    }

    fn close(&mut self) {}
}

/// `y` as a whole number of font units, where it is one, finite and within the range in which
/// an `f32` holds every whole number.
fn whole_units(y: f32) -> Option<i64> {
    (y.is_finite() && y.fract() == 0.0 && y.abs() <= F32_WHOLE).then_some(y as i64)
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

    /// Q54's readings of its group A faces (to be K-rows).
    const READINGS: &str = include_str!("../../tests/fixtures/qt-tight-m-height.txt");

    /// One face of [`READINGS`].
    struct Measured {
        family: &'static str,
        weight: u16,
        fingerprint: &'static str,
        units_per_em: u16,
        o_top: i64,
        m_top: i64,
        h_top: i64,
        /// T at 6 to 48 px.
        by_px: Vec<u32>,
        /// T at 6 to 24 pt.
        by_points: Vec<u32>,
    }

    fn measured() -> Vec<Measured> {
        READINGS
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| {
                let fields: Vec<&'static str> = line.split('\t').collect();
                assert_eq!(fields.len(), 9, "{line}");
                let units = |at: usize| fields[at].parse::<i64>().expect("font units");
                let heights = |at: usize| {
                    fields[at]
                        .split(' ')
                        .map(|t| t.parse::<u32>().expect("a height"))
                        .collect::<Vec<u32>>()
                };
                Measured {
                    family: fields[0],
                    weight: fields[1].parse().expect("a weight"),
                    fingerprint: fields[2],
                    units_per_em: fields[3].parse().expect("units per em"),
                    o_top: units(4),
                    m_top: units(5),
                    h_top: units(6),
                    by_px: heights(7),
                    by_points: heights(8),
                }
            })
            .collect()
    }

    /// The worked checks of Q54 (to be K-rows): Noto Sans (U 1000, the "o"'s top 546, the "M"'s
    /// and the "H"'s 714) at 10 pt, 13 px, has T 9 (the bar 28, K1107); at 12 pt, 16 px, T 12.
    #[test]
    fn noto_sans_at_10_and_12_pt_is_9_and_12_high() {
        assert_eq!(qt_pixel_size_of_points(10.0), Some(13));
        assert_eq!(qt_pixel_size_of_points(12.0), Some(16));
        assert_eq!(tight_m_height_of(1000, 546, (0, 714), 714, 13), Some(9));
        assert_eq!(tight_m_height_of(1000, 546, (0, 714), 714, 16), Some(12));
    }

    /// Q54's point sizes 6 to 24 at their pixel sizes, a half up, and no size where there is none.
    #[test]
    fn a_point_size_is_drawn_at_its_96_dpi_pixel_size_rounded_half_up() {
        let pixels: Vec<Option<u32>> = (6_u8..=24)
            .map(|points| qt_pixel_size_of_points(f32::from(points)))
            .collect();
        let measured: [u32; 19] = [
            8, 9, 11, 12, 13, 15, 16, 17, 19, 20, 21, 23, 24, 25, 27, 28, 29, 31, 32,
        ];
        assert_eq!(pixels, measured.map(Some));
        // 9.375 pt is 12.5 px, a half: up
        assert_eq!(qt_pixel_size_of_points(9.375), Some(13));
        assert_eq!(qt_pixel_size_of_points(10.5), Some(14));
        for none in [0.0, -10.0, 0.3, f32::NAN, f32::INFINITY] {
            assert_eq!(qt_pixel_size_of_points(none), None, "{none}");
        }
    }

    /// Every one of Q54's 2418 readings of its group A faces, at 6 to 48 px and at 6 to 24 pt,
    /// from the units per em and the boxes the probe read from each face.
    #[test]
    fn every_reading_of_q54_s_group_a_faces_is_reproduced() {
        let faces = measured();
        assert_eq!(faces.len(), 39);
        let mut readings = 0;
        for face in &faces {
            assert_eq!(face.fingerprint.len(), 12, "{}", face.family);
            assert_eq!(face.by_px.len(), 43, "{}", face.family);
            assert_eq!(face.by_points.len(), 19, "{}", face.family);
            let t = |px: u32| {
                tight_m_height_of(
                    face.units_per_em,
                    face.o_top,
                    (0, face.m_top),
                    face.h_top,
                    px,
                )
            };
            for (px, measured) in (6_u32..=48).zip(&face.by_px) {
                assert_eq!(
                    t(px),
                    Some(*measured),
                    "{} {} at {px} px",
                    face.family,
                    face.weight
                );
                readings += 1;
            }
            for (points, measured) in (6_u8..=24).zip(&face.by_points) {
                let px = qt_pixel_size_of_points(f32::from(points)).expect("a pixel size");
                assert_eq!(
                    t(px),
                    Some(*measured),
                    "{} {} at {points} pt",
                    face.family,
                    face.weight
                );
                readings += 1;
            }
        }
        assert_eq!(readings, 2418);
    }

    /// An "M" below the baseline, or not as high as the "H", is outside the class the fit holds
    /// for: Linux Biolinum (Q54, to be K-rows: U 2048, the "o"'s top 899, the "M" from -6 to
    /// 1356, the "H"'s top 1327), where the fit gives 9 at 13 px and Qt drew 10, is refused; so is
    /// Noto Sans with its "M" lowered or below the baseline, and a face with no units per em, an
    /// "o" not above the baseline, or no pixel size.
    #[test]
    fn an_m_off_the_baseline_or_not_as_high_as_the_h_is_refused() {
        assert_eq!(tight_m_height_of(2048, 899, (-6, 1356), 1327, 13), None);
        assert_eq!(tight_m_height_of(2048, 899, (0, 1356), 1327, 13), None);
        assert_eq!(tight_m_height_of(1000, 546, (0, 700), 714, 13), None);
        assert_eq!(tight_m_height_of(1000, 546, (-1, 714), 714, 13), None);
        assert_eq!(tight_m_height_of(1000, 546, (0, 714), 714, 13), Some(9));
        assert_eq!(tight_m_height_of(0, 546, (0, 714), 714, 13), None);
        assert_eq!(tight_m_height_of(1000, 0, (0, 714), 714, 13), None);
        assert_eq!(tight_m_height_of(1000, -546, (0, 714), 714, 13), None);
        assert_eq!(tight_m_height_of(1000, 546, (0, 714), 714, 0), None);
    }

    /// An outline's box is that of its on-curve points, where its control points stay within
    /// them, in whole font units; a control point beyond them, or a fraction, is refused.
    #[test]
    fn a_box_is_its_on_curve_points_in_whole_units() {
        let mut extent = VerticalExtent::default();
        assert_eq!(extent.whole(), None);
        extent.move_to(0.0, 0.0);
        extent.quad_to(5.0, 10.0, 10.0, 10.0);
        extent.curve_to(12.0, 8.0, 12.0, 2.0, 10.0, 0.0);
        extent.close();
        assert_eq!(extent.whole(), Some((0, 10)));
        extent.quad_to(12.0, 11.0, 14.0, 10.0);
        assert_eq!(extent.whole(), None);
        let mut below = VerticalExtent::default();
        below.move_to(0.0, 0.0);
        below.line_to(0.0, 10.0);
        below.curve_to(1.0, 10.0, 2.0, -1.0, 3.0, 5.0);
        assert_eq!(below.whole(), None);
        let mut half = VerticalExtent::default();
        half.move_to(0.0, 0.5);
        half.line_to(1.0, 3.0);
        assert_eq!(half.whole(), None);
    }

    /// The fixture face Fira Mono Medium (SIL Open Font License 1.1,
    /// `tests/fixtures/fonts/FiraMono-LICENSE`).
    fn fira_mono() -> Vec<u8> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fonts/FiraMono-Medium.ttf");
        std::fs::read(path).expect("the fixture face")
    }

    /// `face` with its table record tagged `from` tagged `to`.
    fn renamed(face: &[u8], from: &[u8; 4], to: &[u8; 4]) -> Vec<u8> {
        let count = usize::from(u16::from_be_bytes([face[4], face[5]]));
        let at = (0..count)
            .map(|i| 12 + 16 * i)
            .find(|at| &face[*at..at + 4] == from)
            .expect("the table");
        let mut renamed = face.to_vec();
        renamed[at..at + 4].copy_from_slice(to);
        renamed
    }

    /// The fixture face Fira Mono Medium, which Q54 did not measure, is of the class the fit
    /// holds for: its boxes read from its outlines as fontTools 4.69.1 reads them (the "o"'s top
    /// 542, the "M" from 0 to 690, the "H" from 0 to 690, U 1000), and T the fit's from them
    /// (9 at 13 px, 11 at 16 px), not a measurement; refused emboldened and at 0 px.
    #[test]
    fn a_face_s_boxes_are_read_from_its_outlines() {
        let face = fira_mono();
        let parsed = Face::parse(&face, 0).unwrap();
        assert_eq!(extent(&parsed, 'o').map(|(_, top)| top), Some(542));
        assert_eq!(extent(&parsed, 'M'), Some((0, 690)));
        assert_eq!(extent(&parsed, 'H'), Some((0, 690)));
        assert_eq!(parsed.units_per_em(), 1000);
        assert_eq!(qt_tight_m_height(&face, 0, 13, false), Some(9));
        assert_eq!(qt_tight_m_height(&face, 0, 16, false), Some(11));
        assert_eq!(qt_tight_m_height(&face, 0, 13, true), None);
        assert_eq!(qt_tight_m_height(&face, 0, 0, false), None);
        assert_eq!(qt_tight_m_height(&face, 1, 13, false), None);
    }

    /// A face with a `CFF ` or a `CFF2` table, with an `fvar` table or with no `glyf` table, and
    /// one whose table records' tags do not rise, are refused: the fixture face with one record
    /// renamed, each new tag at a place where the records still rise (Fira Mono Medium's records:
    /// DSIG, GDEF, GPOS, GSUB, OS/2, cmap, cvt, fpgm, gasp, glyf, head and on), but `zzzz`.
    #[test]
    fn a_cff_variable_or_glyf_less_face_is_refused() {
        let face = fira_mono();
        assert_eq!(qt_tight_m_height(&face, 0, 13, false), Some(9));
        for (from, to) in [
            (b"DSIG", b"CFF "),
            (b"DSIG", b"CFF2"),
            (b"fpgm", b"fvar"),
            (b"glyf", b"glyg"),
            (b"DSIG", b"zzzz"),
        ] {
            assert_eq!(
                qt_tight_m_height(&renamed(&face, from, to), 0, 13, false),
                None,
                "{} renamed {}",
                String::from_utf8_lossy(from),
                String::from_utf8_lossy(to)
            );
        }
    }

    /// SHA-1 (FIPS 180-4) of `data`.
    #[cfg(feature = "system-fonts")]
    fn sha1(data: &[u8]) -> [u8; 20] {
        let mut state: [u32; 5] = [
            0x6745_2301,
            0xEFCD_AB89,
            0x98BA_DCFE,
            0x1032_5476,
            0xC3D2_E1F0,
        ];
        let mut message = data.to_vec();
        let bits = (data.len() as u64).wrapping_mul(8);
        message.push(0x80);
        while message.len() % 64 != 56 {
            message.push(0);
        }
        message.extend(bits.to_be_bytes());
        for block in message.chunks(64) {
            let mut w = [0_u32; 80];
            for (word, bytes) in w.iter_mut().zip(block.chunks(4)) {
                *word = u32::from_be_bytes(bytes.try_into().unwrap());
            }
            for i in 16..80 {
                w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
            }
            let [mut a, mut b, mut c, mut d, mut e] = state;
            for (i, word) in w.iter().enumerate() {
                let (f, k): (u32, u32) = match i {
                    0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                    20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                    40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                    _ => (b ^ c ^ d, 0xCA62_C1D6),
                };
                let next = a
                    .rotate_left(5)
                    .wrapping_add(f)
                    .wrapping_add(e)
                    .wrapping_add(k)
                    .wrapping_add(*word);
                e = d;
                d = c;
                c = b.rotate_left(30);
                b = a;
                a = next;
            }
            for (kept, value) in state.iter_mut().zip([a, b, c, d, e]) {
                *kept = kept.wrapping_add(value);
            }
        }
        let mut digest = [0_u8; 20];
        for (bytes, word) in digest.chunks_mut(4).zip(state) {
            bytes.copy_from_slice(&word.to_be_bytes());
        }
        digest
    }

    /// The face's fingerprint as Q54 took it: the first 12 hexadecimal digits of the SHA-1 of
    /// its `head`, `name` and `OS/2` tables, in that order; `None` where one is missing.
    #[cfg(feature = "system-fonts")]
    fn fingerprint(data: &[u8], index: u32) -> Option<String> {
        let raw = ttf_parser::RawFace::parse(data, index).ok()?;
        let mut tables = Vec::new();
        for tag in [b"head", b"name", b"OS/2"] {
            tables.extend_from_slice(raw.table(Tag::from_bytes(tag))?);
        }
        Some(
            sha1(&tables)
                .iter()
                .take(6)
                .map(|byte| format!("{byte:02x}"))
                .collect(),
        )
    }

    /// Q54's group A faces the system has, the same file as the probe measured (the fingerprint
    /// the probe recorded), each skipped with a line where not: their boxes read as the probe
    /// read them, and T at 6 to 48 px as Qt drew it; a face with variation axes refused.
    #[cfg(feature = "system-fonts")]
    #[test]
    fn q54_s_faces_on_this_system_have_the_measured_heights() {
        assert_eq!(
            sha1(b"abc")
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>(),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        for face in measured() {
            let Some(system) =
                crate::fonts::system_face(face.family, face.weight, crate::FontStyle::Normal)
            else {
                println!("skipped: no {} {}", face.family, face.weight);
                continue;
            };
            let found = fingerprint(&system.data, system.index);
            if found.as_deref() != Some(face.fingerprint) {
                println!(
                    "skipped: the system's {} {} has the fingerprint {found:?}, not {}",
                    face.family, face.weight, face.fingerprint
                );
                continue;
            }
            let parsed = Face::parse(&system.data, system.index).unwrap();
            if parsed.raw_face().table(Tag::from_bytes(b"fvar")).is_some() {
                assert_eq!(
                    qt_tight_m_height(&system.data, system.index, 13, false),
                    None,
                    "{} {}",
                    face.family,
                    face.weight
                );
                continue;
            }
            let label = format!("{} {}", face.family, face.weight);
            assert_eq!(
                extent(&parsed, 'o').map(|(_, top)| top),
                Some(face.o_top),
                "{label}"
            );
            assert_eq!(extent(&parsed, 'M'), Some((0, face.m_top)), "{label}");
            assert_eq!(
                extent(&parsed, 'H').map(|(_, top)| top),
                Some(face.h_top),
                "{label}"
            );
            assert_eq!(parsed.units_per_em(), face.units_per_em, "{label}");
            for (px, measured) in (6_u32..=48).zip(&face.by_px) {
                assert_eq!(
                    qt_tight_m_height(&system.data, system.index, px, false),
                    Some(*measured),
                    "{label} at {px} px"
                );
            }
        }
    }
}
