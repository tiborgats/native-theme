//! `kcu_overlay`: KColorUtils' overlay, a source-over paint of one colour on an opaque other,
//! through Qt's 8-bit premultiplied raster image.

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

/// The painted pixel's red, green and blue, 8-bit.
fn paint(under: [u16; 4], over: [u16; 4], extended_over: bool) -> Option<[u64; 3]> {
    let [ur, ug, ub, _] = under.map(u64::from);
    let [vr, vg, vb, va] = over.map(u64::from);
    let base = [div257(ur), div257(ug), div257(ub)];
    if va == 0 {
        return Some(base);
    }
    if va == 65535 && !extended_over {
        return Some([div257(vr), div257(vg), div257(vb)]);
    }
    let sa = div257(va);
    let keep = 255_u64.checked_sub(sa)?;
    let blend = |v: u64, d: u64| -> Option<u64> {
        let s = div257(div65535(v.checked_mul(va)?));
        s.checked_add(bytemul(d, keep)?)
    };
    let [dr, dg, db] = base;
    Some([blend(vr, dr)?, blend(vg, dg)?, blend(vb, db)?])
}

/// The source Qt's raster lays for `over` painted source-over, as [`paint`] computes it: the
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
    let (v, extended) = channels16(enter(over));
    let [vr, vg, vb, va] = v.map(u64::from);
    if va == 65535 && !extended {
        let byte = |x: u64| div257(x) as f32 / 255.0_f32;
        return [byte(vr), byte(vg), byte(vb), 1.0];
    }
    let sa = div257(va);
    if sa == 0 {
        return [0.0; 4];
    }
    let alpha = sa as f32;
    let straight = |x: u64| div257(div65535(x.saturating_mul(va))) as f32 / alpha;
    [straight(vr), straight(vg), straight(vb), alpha / 255.0_f32]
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

/// Paints `over` source-over on `under` made opaque, as `KColorUtils::overlayColors` does
/// through a one-pixel 8-bit premultiplied image; the result is opaque and 8-bit.
pub(crate) fn kcu_overlay(under: Rgba, over: Rgba) -> Rgba {
    let (u, _) = channels16(enter(under));
    let (v, extended_over) = channels16(enter(over));
    let pixel = paint(u, v, extended_over).and_then(|[r, g, b]| {
        let to16 = |x: u64| u16::try_from(x.checked_mul(257)?).ok();
        Some([to16(r)?, to16(g)?, to16(b)?, 65535])
    });
    match pixel {
        Some(s) => read(QtColor::Standard(s)),
        None => {
            let [r, g, b, _] = read(QtColor::Standard(u));
            [r, g, b, 1.0]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::vectors::{TestResult, assert_color, color, output, rows};
    use super::*;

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
