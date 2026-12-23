//! `kcu_overlay`: KColorUtils' overlay, a source-over paint of one colour on an opaque other,
//! through Qt's 8-bit premultiplied raster image, and that raster's compositing of a solid colour
//! at a painter opacity in passes of a coverage each ([`raster_source8`], [`raster_composite`]).
//!
//! The painter opacity, the coverage and the passes are implemented from a behavioural description
//! of Qt 6.12.1 qtbase (LGPL-3.0) written in the project's clean room (D10), and from that
//! description's vector table (`tests/vectors/qt_composite.txt`) alone; no code copied from Qt.

use super::kde_color_common::{QtColor, Rgba, enter, q16, read};

/// `(x + 128 - ((x + 128) >> 8)) >> 8`: a 16-bit value to 8 bits, rounded. The sums saturate
/// only beyond any product of two 16-bit values, which no caller passes.
fn div257(x: u64) -> u64 {
    let y = x.saturating_add(128);
    y.saturating_sub(y >> 8) >> 8
}

/// `(x + (x >> 16) + 0x8000) >> 16`: a product of two 16-bit values back to 16 bits, rounded.
/// The sums saturate only beyond any such product.
fn div65535(x: u64) -> u64 {
    x.saturating_add(x >> 16).saturating_add(0x8000) >> 16
}

/// `(x·k + ((x·k) >> 8) + 128) >> 8`: an 8-bit value times `k / 255`, rounded.
fn bytemul(x: u64, k: u64) -> Option<u64> {
    let p = x.checked_mul(k)?;
    Some(p.checked_add(p >> 8)?.checked_add(128)? >> 8)
}

/// The 16-bit channels Qt paints with; a half value is clamped to `[0, 1]` first.
fn channels16(c: QtColor) -> ([u16; 4], bool) {
    match c {
        QtColor::Standard(s) => (s, false),
        QtColor::Extended(h) => (h.map(|x| q16(x.clamp(0.0, 1.0))), true),
        QtColor::Invalid => ([0; 4], false),
    }
}

/// The integer opacity Qt's raster takes for the painter opacity `opacity`: ⌊256 · o⌋ of `o`
/// clamped to `[0, 1]`, 0 to 256; `None` for an opacity that is not a number.
fn opacity256(opacity: f32) -> Option<u64> {
    if opacity.is_nan() {
        return None;
    }
    let k = (f64::from(opacity.clamp(0.0, 1.0)) * 256.0).floor();
    Some(k as u64)
}

/// The 16-bit alpha Qt's raster lays for the 16-bit alpha `a` at the integer opacity `k`
/// ([`opacity256`]): ⌊a · k / 256⌋.
fn alpha16(a: u64, k: u64) -> u64 {
    a.saturating_mul(k) >> 8
}

/// The 8-bit premultiplied source `[r, g, b, a]` Qt's raster lays for the straight 16-bit colour
/// `over` at the integer opacity `k` ([`opacity256`]): the alpha [`alpha16`], the colour
/// premultiplied by it in 16 bits, each channel rounded to 8 bits once; all zeros where nothing
/// is drawn (`k` or the alpha 0), which a pass lays as no change.
fn source8(over: [u16; 4], k: u64) -> [u64; 4] {
    let [r, g, b, a] = over.map(u64::from);
    let alpha = alpha16(a, k);
    if alpha == 0 {
        return [0; 4];
    }
    let premultiplied = |x: u64| {
        if alpha == 65535 {
            x
        } else {
            div65535(x.saturating_mul(alpha))
        }
    };
    [
        div257(premultiplied(r)),
        div257(premultiplied(g)),
        div257(premultiplied(b)),
        div257(alpha),
    ]
}

/// One source-over pass of the 8-bit premultiplied `source` over `coverage` of 255 of the opaque
/// 8-bit pixel `ground`: the source scaled by the coverage, all four channels, unless it covers
/// the whole pixel, then each channel `s + bytemul(d, 255 - sa)`, with no further rounding.
fn composite(ground: [u64; 3], source: [u64; 4], coverage: u64) -> Option<[u64; 3]> {
    let [sr, sg, sb, sa] = if coverage == 255 {
        source
    } else {
        let [r, g, b, a] = source;
        [
            bytemul(r, coverage)?,
            bytemul(g, coverage)?,
            bytemul(b, coverage)?,
            bytemul(a, coverage)?,
        ]
    };
    let keep = 255_u64.checked_sub(sa)?;
    let [dr, dg, db] = ground;
    Some([
        sr.checked_add(bytemul(dr, keep)?)?,
        sg.checked_add(bytemul(dg, keep)?)?,
        sb.checked_add(bytemul(db, keep)?)?,
    ])
}

/// The 8-bit premultiplied source `[r, g, b, a]` Qt's raster lays for `over`, the colour as Qt
/// holds it (16 bits, a half value clamped to `[0, 1]`), at the painter opacity `opacity`: the
/// opacity as ⌊256 · o⌋ folded into the alpha, the 16-bit premultiplication, one rounding to 8
/// bits; all zeros where nothing is drawn. `None` for an opacity that is not a number.
pub(crate) fn raster_source8(over: Rgba, opacity: f32) -> Option<[u8; 4]> {
    let (v, _) = channels16(enter(over));
    let [r, g, b, a] = source8(v, opacity256(opacity)?);
    let byte = |x: u64| u8::try_from(x).ok();
    Some([byte(r)?, byte(g)?, byte(b)?, byte(a)?])
}

/// The opaque 8-bit pixel `ground` after Qt's raster lays the 8-bit premultiplied `source`
/// ([`raster_source8`]) source-over in `coverages` passes, in their order, each over that many
/// 255ths of the pixel and landing in 8 bits before the next: a pass of coverage `c` lays
/// `bytemul(source, c)` (all four channels) as `s + bytemul(d, 255 - sa)`; one of 255 the source
/// itself; one of 0 nothing. `None` for a source whose colour exceeds its alpha.
pub(crate) fn raster_composite(
    ground: [u8; 3],
    source: [u8; 4],
    coverages: &[u8],
) -> Option<[u8; 3]> {
    let [r, g, b, a] = source.map(u64::from);
    if r > a || g > a || b > a {
        return None;
    }
    let laid = coverages
        .iter()
        .try_fold(ground.map(u64::from), |pixel, &coverage| {
            composite(pixel, [r, g, b, a], u64::from(coverage))
        })?;
    let byte = |x: u64| u8::try_from(x).ok();
    let [r, g, b] = laid;
    Some([byte(r)?, byte(g)?, byte(b)?])
}

/// The source Qt's raster lays for `over` painted source-over, as [`source8`] computes it: the
/// 8-bit premultiplied pixel `(s, sa)` of `over` as Qt holds it (16 bits), given as the straight
/// colour `[s / sa, sa / 255]`, unrounded. A source-over composite of it in floating point over
/// an opaque 8-bit ground, rounded once, is Qt's pixel `s + bytemul(ground, 255 - sa)` wherever
/// `bytemul` rounds to the nearest: at every ground for every `sa` from 1 to 254 but one ground
/// for each of 24 alphas, `sa` 2, 4, 8, 11, 14, 16, 19, 22, 23, 26, 28, 29, 32, 41, 43, 47, 58,
/// 59, 61, 64, 67, 82, 86 and 103, where `ground · (255 - sa) / 255` lies 128/255 above a whole
/// number and `bytemul` gives the step below (`sa` 26, ground 152: 136.502, `bytemul` 136). The
/// KDE preset lays `sa` 26, 32, 51, 77, 153, 179, 204 and 230, and a system's `frameContrast`
/// any other; of those 26 and 32 have such a ground, 152 and 251. Held in 8 bits the source is not
/// Qt's pixel. Transparent where `sa` is 0; an opaque standard colour is its own 8-bit pixel,
/// opaque.
pub(crate) fn raster_source(over: Rgba) -> Rgba {
    let (v, _) = channels16(enter(over));
    let [r, g, b, sa] = source8(v, 256).map(|x| x as f32);
    if sa == 0.0 {
        return [0.0; 4];
    }
    [r / sa, g / sa, b / sa, sa / 255.0_f32]
}

/// The alpha of an opaque colour after `setAlphaF(alphaF() * factor)` for each of `factors` in
/// turn, each result stored in Qt's 16 bits (`qRound(x * 65535)` in single precision), read back
/// as `alphaF()`: an alpha Breeze sets in several steps.
pub(crate) fn alpha_in_steps(factors: &[f32]) -> f32 {
    let stored = factors.iter().fold(u16::MAX, |alpha, &factor| {
        q16(f32::from(alpha) / 65535.0_f32 * factor)
    });
    f32::from(stored) / 65535.0_f32
}

/// Paints `over` source-over on the whole of `under` made opaque, both as Qt holds them, at the
/// painter opacity `opacity`, through Qt's 8-bit premultiplied raster ([`raster_source8`],
/// [`raster_composite`]): `under` rounded to 8 bits, then one pass; the result is opaque and
/// 8-bit. `None` for an opacity that is not a number.
pub(crate) fn raster_over(under: Rgba, over: Rgba, opacity: f32) -> Option<Rgba> {
    let (u, _) = channels16(enter(under));
    let byte = |x: u16| u8::try_from(div257(u64::from(x))).ok();
    let [ur, ug, ub, _] = u;
    let ground = [byte(ur)?, byte(ug)?, byte(ub)?];
    let [r, g, b] = raster_composite(ground, raster_source8(over, opacity)?, &[255])?;
    let to16 = |x: u8| u16::from(x).checked_mul(257);
    Some(read(QtColor::Standard([
        to16(r)?,
        to16(g)?,
        to16(b)?,
        65535,
    ])))
}

/// Paints `over` source-over on `under` made opaque, as `KColorUtils::overlayColors` does
/// through a one-pixel 8-bit premultiplied image ([`raster_over`] at opacity 1); the result is
/// opaque and 8-bit.
pub(crate) fn kcu_overlay(under: Rgba, over: Rgba) -> Rgba {
    match raster_over(under, over, 1.0) {
        Some(painted) => painted,
        None => {
            let (u, _) = channels16(enter(under));
            let [r, g, b, _] = read(QtColor::Standard(u));
            [r, g, b, 1.0]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::vectors::{TestResult, assert_color, color, output, rows};
    use super::*;

    /// The fields of a row of `tests/vectors/qt_composite.txt`, split at ` | `, as integers.
    fn numbers(field: &str) -> Result<Vec<u64>, String> {
        field
            .split(',')
            .map(|x| x.parse::<u64>().map_err(|e| format!("`{field}`: {e}")))
            .collect()
    }

    /// An 8-bit `rrggbb` field.
    fn rgb(field: &str) -> Result<[u8; 3], String> {
        let byte = |i: usize| {
            field
                .get(i..i.saturating_add(2))
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .ok_or_else(|| format!("no colour `{field}`"))
        };
        Ok([byte(0)?, byte(2)?, byte(4)?])
    }

    /// The clean room's vector table of Qt 6.12.1's raster compositing (D10): each row's colour
    /// at its opacity laid in its passes over its ground gives the row's pixel, and its integer
    /// opacity, alpha and 8-bit source are the description's. All 432 rows, the rows of a thin
    /// pen's pixel reached by two pieces of its path among them (probe H4 (a), passes the
    /// description's Appendix A derives from Qt's rasteriser): they alone pin the passes' order
    /// and that each pass lands in 8 bits before the next.
    #[test]
    fn the_clean_room_s_compositing_vectors() -> TestResult {
        let mut laid = 0;
        for line in include_str!("../../tests/vectors/qt_composite.txt").lines() {
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            let fields: Vec<&str> = line.split(" | ").collect();
            let [
                id,
                colour,
                opacity,
                k,
                alpha,
                source,
                coverages,
                ground,
                result,
                _,
            ] = fields[..]
            else {
                return Err(format!("not ten fields: `{line}`").into());
            };
            let coverages = numbers(coverages)?
                .into_iter()
                .map(u8::try_from)
                .collect::<Result<Vec<u8>, _>>()?;
            let colour = numbers(colour)?;
            let held: [u16; 4] = colour
                .into_iter()
                .map(u16::try_from)
                .collect::<Result<Vec<u16>, _>>()?
                .try_into()
                .map_err(|_| format!("not four channels: `{line}`"))?;
            let opacity: f32 = opacity.parse()?;
            let integer = opacity256(opacity).ok_or("no opacity")?;
            assert_eq!(vec![integer], numbers(k)?, "{id}: the integer opacity");
            assert_eq!(
                vec![alpha16(u64::from(held[3]), integer)],
                numbers(alpha)?,
                "{id}: the alpha"
            );
            let over = read(QtColor::Standard(held));
            let s = raster_source8(over, opacity).ok_or("no source")?;
            assert_eq!(
                s.map(u64::from).to_vec(),
                numbers(source)?,
                "{id}: the source"
            );
            assert_eq!(
                raster_composite(rgb(ground)?, s, &coverages),
                Some(rgb(result)?),
                "{id}"
            );
            laid += 1;
        }
        assert_eq!(laid, 432, "rows laid");
        Ok(())
    }

    /// A ground under a source of no alpha, an opacity that is not a number and a source whose
    /// colour exceeds its alpha: the ground itself, no source, and no pixel.
    #[test]
    fn the_raster_s_edges() {
        let ground = [10, 20, 30];
        assert_eq!(raster_source8([1.0, 0.5, 0.0, 1.0], 0.0), Some([0; 4]));
        assert_eq!(raster_source8([1.0, 0.5, 0.0, 0.0], 1.0), Some([0; 4]));
        assert_eq!(raster_composite(ground, [0; 4], &[255, 128]), Some(ground));
        assert_eq!(raster_composite(ground, [9, 9, 9, 9], &[]), Some(ground));
        assert_eq!(raster_source8([1.0, 0.5, 0.0, 1.0], f32::NAN), None);
        assert_eq!(raster_over([0.1; 4], [0.2; 4], f32::NAN), None);
        assert_eq!(raster_composite(ground, [10, 0, 0, 9], &[255]), None);
        assert_eq!(raster_source8([1.0, 1.0, 1.0, 1.0], 2.0), Some([255; 4]));
    }

    /// Qt's painter opacity is not the colour's alpha: probe H4 (b)'s dark Error, disabled, the
    /// status colour (23788, 11404, 13168) over the Disabled Window #1f2124, lays #2b2327 at the
    /// opacity 0.2 and #2c2327 at the alpha 0.2 (the description's worked example).
    #[test]
    fn the_painter_opacity_is_not_the_colour_s_alpha() -> TestResult {
        let window = read(QtColor::Standard([7839, 8574, 9309, 65535]));
        let [r, g, b, _] = read(QtColor::Standard([23788, 11404, 13168, 65535]));
        let pixel = |c: Rgba| c.map(|x| (x * 255.0).round() as u8);
        let at_opacity = raster_over(window, [r, g, b, 1.0], 0.2).ok_or("no pixel")?;
        assert_eq!(pixel(at_opacity), [0x2b, 0x23, 0x27, 255]);
        let at_alpha = raster_over(window, [r, g, b, 13107.0 / 65535.0], 1.0).ok_or("no pixel")?;
        assert_eq!(pixel(at_alpha), [0x2c, 0x23, 0x27, 255]);
        assert_eq!(kcu_overlay(window, [r, g, b, 13107.0 / 65535.0]), at_alpha);
        Ok(())
    }

    #[test]
    fn vectors() -> TestResult {
        let rows = rows(include_str!("../../tests/vectors/kcu_overlay.tsv"))?;
        assert_eq!(rows.len(), 44, "row count");
        for row in &rows {
            let got = kcu_overlay(color(row.get("under")?)?, color(row.get("over")?)?);
            assert_color(got, output(row.get("result")?)?, row);
        }
        Ok(())
    }

    /// The pixel a raster source composited in floating point over an opaque grey ground gives,
    /// rounded once.
    fn float_pixel([sr, sg, sb, sa]: Rgba, ground: u8) -> [u8; 3] {
        let d = f32::from(ground) / 255.0_f32;
        [sr, sg, sb].map(|c| ((d * (1.0 - sa) + c * sa) * 255.0).round() as u8)
    }

    /// [`kcu_overlay`]'s pixel of `over` on an opaque grey ground.
    fn qt_pixel(over: Rgba, ground: u8) -> [u8; 3] {
        let d = f32::from(ground) / 255.0_f32;
        let [r, g, b, _] = kcu_overlay([d, d, d, 1.0], over);
        [r, g, b].map(|x| (x * 255.0).round() as u8)
    }

    /// The alphas `sa` at which `bytemul(ground, 255 - sa)` is not the nearest whole number,
    /// each with its one ground: `ground · (255 - sa) / 255` lies 128/255 above a whole number
    /// and `bytemul` gives the step below.
    const NOT_NEAREST: [(u64, u8); 24] = [
        (2, 191),
        (4, 223),
        (8, 239),
        (11, 197),
        (14, 173),
        (16, 247),
        (19, 208),
        (22, 226),
        (23, 194),
        (26, 152),
        (28, 214),
        (29, 233),
        (32, 251),
        (41, 227),
        (43, 169),
        (47, 236),
        (58, 244),
        (59, 188),
        (61, 232),
        (64, 253),
        (67, 196),
        (82, 241),
        (86, 212),
        (103, 229),
    ];

    /// Qt's raster sources of the preset's see-through paints, 0.3 of the Inactive Highlight
    /// (16 bits), the Highlight and the Disabled Highlight (8 bits as Qt holds them) and 0.8 of
    /// the Highlight, give their premultiplied pixels and Qt's pixel over every grey ground; and
    /// at every alpha `sa` of 1 to 254 a source composited in floating point over every grey
    /// ground, rounded once, gives [`kcu_overlay`]'s pixel but at the 24 pairs of
    /// [`NOT_NEAREST`], where it is one step above.
    #[test]
    fn the_raster_source_composited_in_floats_is_qt_s_pixel() {
        let sixteen = |c: [u16; 3]| c.map(|x| f32::from(x) / 65535.0_f32);
        let eight = |c: [u8; 3]| c.map(|x| f32::from(x) / 255.0_f32);
        for ([r, g, b], alpha, source) in [
            (sixteen([49797, 57489, 62894]), 0.3, [58, 67, 73, 77]),
            (sixteen([6925, 16757, 21966]), 0.3, [8, 20, 26, 77]),
            (eight([0x3d, 0xae, 0xe9]), 0.3, [18, 52, 70, 77]),
            (eight([0xe3, 0xe5, 0xe7]), 0.3, [68, 69, 69, 77]),
            (eight([0x1f, 0x21, 0x24]), 0.3, [9, 10, 11, 77]),
            (eight([0x3d, 0xae, 0xe9]), 0.8, [49, 139, 186, 204]),
        ] {
            let over = [r, g, b, alpha];
            let straight = raster_source(over);
            let [sr, sg, sb, sa] = straight;
            assert_eq!(
                [sr * sa, sg * sa, sb * sa, sa].map(|x| (x * 255.0).round() as u8),
                source,
                "{over:?}"
            );
            for ground in 0..=255_u8 {
                assert_eq!(
                    float_pixel(straight, ground),
                    qt_pixel(over, ground),
                    "{over:?} over {ground}"
                );
            }
        }
        let grey = 128.0_f32 / 255.0;
        for sa in 1..=254_u64 {
            let over = [grey, grey, grey, sa as f32 / 255.0];
            let straight = raster_source(over);
            assert_eq!((straight[3] * 255.0).round() as u64, sa);
            for ground in 0..=255_u8 {
                let [qt, ..] = qt_pixel(over, ground);
                let [float, ..] = float_pixel(straight, ground);
                let step = u8::from(NOT_NEAREST.contains(&(sa, ground)));
                assert_eq!(float, qt + step, "sa {sa} over {ground}");
            }
        }
        assert_eq!(raster_source([0.2, 0.4, 0.6, 0.0]), [0.0; 4]);
        assert_eq!(
            raster_source([0x3d as f32 / 255.0, 1.0, 0.0, 1.0]),
            [0x3d as f32 / 255.0, 1.0, 0.0, 1.0]
        );
    }
}
