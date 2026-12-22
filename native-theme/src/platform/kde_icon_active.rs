//! `kde_icon_active`: the KDE icon engine's `QIcon::Active` pixmap, channel by
//! channel, the mode Breeze draws an auto-raised tool button's icon in under
//! the pointer and pressed.
//!
//! Written in a clean room from the measurement alone (kde-more.md K268,
//! offscreen Breeze 6.8.4, Qt 6.12.1, light and dark): the 256-value table
//! `tests/fixtures/kde-icon-active.txt`, which a theme icon of every grey gave,
//! one function for R, G and B alike, the alpha kept. No line of KDE's or Qt's
//! code is in it, and none was read for it.

/// The measured table's exponent: each channel `v` becomes
/// `⌊255 (v / 255)^(1 / 1.9)⌋` (kde-more.md K268: equal to the table at all
/// 256 values).
const ACTIVE_GAMMA: f64 = 1.9;

/// One 8-bit channel of an icon's pixel in the KDE icon engine's Active mode;
/// the alpha is not one of them, it is kept.
pub(crate) fn kde_icon_active(v: u8) -> u8 {
    let max = f64::from(u8::MAX);
    let lifted = max * (f64::from(v) / max).powf(ACTIVE_GAMMA.recip());
    // `v / 255` is in 0..=1, so its power is too, and the product a byte.
    lifted.floor() as u8
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    /// The measured table, `v | light R G B A | dark R G B A`.
    const TABLE: &str = include_str!("../../tests/fixtures/kde-icon-active.txt");

    /// Every value of the table, in light and in dark, in each of R, G and B.
    #[test]
    fn each_channel_is_the_measured_table() {
        let mut seen = Vec::new();
        for line in TABLE.lines().filter(|line| !line.starts_with('#')) {
            let columns: Vec<Vec<u8>> = line
                .split('|')
                .map(|column| {
                    column
                        .split_whitespace()
                        .map(|value| value.parse().unwrap())
                        .collect()
                })
                .collect();
            let [input, light, dark] = columns.as_slice() else {
                panic!("not three columns: {line}");
            };
            let v = input[0];
            for scheme in [light, dark] {
                let [r, g, b, a] = scheme.as_slice() else {
                    panic!("not four channels: {line}");
                };
                assert_eq!([*r, *g, *b], [kde_icon_active(v); 3], "{line}");
                assert_eq!(*a, u8::MAX, "{line}");
            }
            seen.push(v);
        }
        assert_eq!(seen, (0..=u8::MAX).collect::<Vec<_>>());
    }

    /// K268's pairs: Breeze's icon colours in light and in dark, and an
    /// own-colour icon's.
    #[test]
    fn breeze_s_icons_lighten_as_measured() {
        for (normal, active) in [
            ([0x23, 0x26, 0x29], [0x59, 0x5d, 0x61]),
            ([0xfc, 0xfc, 0xfc], [0xfd, 0xfd, 0xfd]),
            ([0xf6, 0x74, 0x00], [0xfa, 0xa8, 0x00]),
            ([0xff, 0xff, 0xff], [0xff, 0xff, 0xff]),
        ] {
            assert_eq!(normal.map(kde_icon_active), active, "{normal:x?}");
        }
    }
}
