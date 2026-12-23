//! `kcu_overlay`: KColorUtils' overlay, a source-over paint of one colour on an opaque other,
//! through Qt's 8-bit premultiplied raster image.

use super::kde_color_common::{QtColor, Rgba, enter, q16, read};

/// `(x + 128 - ((x + 128) >> 8)) >> 8`: a 16-bit value to 8 bits, rounded.
fn div257(x: u64) -> Option<u64> {
    let y = x.checked_add(128)?;
    Some(y.checked_sub(y >> 8)? >> 8)
}

/// `(x + (x >> 16) + 0x8000) >> 16`: a product of two 16-bit values back to 16 bits, rounded.
fn div65535(x: u64) -> Option<u64> {
    Some(x.checked_add(x >> 16)?.checked_add(0x8000)? >> 16)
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
    let base = [div257(ur)?, div257(ug)?, div257(ub)?];
    if va == 0 {
        return Some(base);
    }
    if va == 65535 && !extended_over {
        return Some([div257(vr)?, div257(vg)?, div257(vb)?]);
    }
    let sa = div257(va)?;
    let keep = 255_u64.checked_sub(sa)?;
    let blend = |v: u64, d: u64| -> Option<u64> {
        let s = div257(div65535(v.checked_mul(va)?)?)?;
        s.checked_add(bytemul(d, keep)?)
    };
    let [dr, dg, db] = base;
    Some([blend(vr, dr)?, blend(vg, dg)?, blend(vb, db)?])
}

/// The source Qt's raster lays for `over` painted source-over, as [`paint`] computes it: the
/// 8-bit premultiplied pixel `(s, sa)` of `over` as Qt holds it (16 bits), given as the straight
/// colour `[s / sa, sa / 255]`, unrounded. A source-over composite of it in floating point over
/// any opaque 8-bit ground, rounded once, is `s + bytemul(ground, 255 - sa)`, Qt's pixel; held
/// in 8 bits it is not. Transparent where `sa` is 0; an opaque standard colour is its own 8-bit
/// pixel, opaque. `None` only where the arithmetic overflows, which no 16-bit channel makes.
pub(crate) fn raster_source(over: Rgba) -> Option<Rgba> {
    let (v, extended) = channels16(enter(over));
    let [vr, vg, vb, va] = v.map(u64::from);
    let unit = |x: u64| u8::try_from(x).ok().map(f32::from);
    if va == 65535 && !extended {
        let byte = |x: u64| Some(unit(div257(x)?)? / 255.0_f32);
        return Some([byte(vr)?, byte(vg)?, byte(vb)?, 1.0]);
    }
    let sa = div257(va)?;
    if sa == 0 {
        return Some([0.0; 4]);
    }
    let alpha = unit(sa)?;
    let straight = |x: u64| Some(unit(div257(div65535(x.checked_mul(va)?)?)?)? / alpha);
    Some([
        straight(vr)?,
        straight(vg)?,
        straight(vb)?,
        alpha / 255.0_f32,
    ])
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

    /// Qt's raster sources of a hovered row's fills, 0.3 of the Inactive Highlight (16 bits),
    /// the Highlight and the Disabled Highlight (8 bits as Qt holds them), and composited in
    /// floating point over every grey ground, rounded once, give [`kcu_overlay`]'s pixel.
    #[test]
    fn the_raster_source_composited_in_floats_is_qt_s_pixel() -> TestResult {
        let sixteen = |c: [u16; 3]| c.map(|x| f32::from(x) / 65535.0_f32);
        let eight = |c: [u8; 3]| c.map(|x| f32::from(x) / 255.0_f32);
        for ([r, g, b], source) in [
            (sixteen([49797, 57489, 62894]), [58, 67, 73]),
            (sixteen([6925, 16757, 21966]), [8, 20, 26]),
            (eight([0x3d, 0xae, 0xe9]), [18, 52, 70]),
            (eight([0xe3, 0xe5, 0xe7]), [68, 69, 69]),
            (eight([0x1f, 0x21, 0x24]), [9, 10, 11]),
        ] {
            let over = [r, g, b, 0.3];
            let straight = raster_source(over).ok_or("overflow")?;
            let [sr, sg, sb, sa] = straight;
            assert_eq!(
                [sr * sa, sg * sa, sb * sa, sa].map(|x| (x * 255.0).round() as u8),
                [source[0], source[1], source[2], 77],
                "{over:?}"
            );
            for ground in 0..=255_u8 {
                let under = [f32::from(ground) / 255.0_f32; 3];
                let [ur, ug, ub] = under;
                let composite = [sr, sg, sb]
                    .iter()
                    .zip(under)
                    .map(|(c, d)| ((d * (1.0 - sa) + c * sa) * 255.0).round() as u8)
                    .collect::<Vec<_>>();
                let qt = kcu_overlay([ur, ug, ub, 1.0], over);
                let qt = qt[..3]
                    .iter()
                    .map(|x| (x * 255.0).round() as u8)
                    .collect::<Vec<_>>();
                assert_eq!(composite, qt, "{over:?} over {ground}");
            }
        }
        assert_eq!(raster_source([0.2, 0.4, 0.6, 0.0]), Some([0.0; 4]));
        assert_eq!(
            raster_source([0x3d as f32 / 255.0, 1.0, 0.0, 1.0]),
            Some([0x3d as f32 / 255.0, 1.0, 0.0, 1.0])
        );
        Ok(())
    }
}
