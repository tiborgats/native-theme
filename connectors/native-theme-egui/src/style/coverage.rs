//! How a glyph's coverage becomes its alpha (`typography.rendering.coverage`), as the one curve
//! egui has for a whole colour scheme, `Visuals::text_options`' `color_transfer_function`.
//!
//! [`ratios`] and [`direct_write_alpha`] are ported from the Windows Terminal, at
//! <https://github.com/microsoft/terminal/tree/1283c0f5b99a2961673249fa77c6b986efb5086c>
//! `src/renderer/atlas/dwrite.cpp` (`DWrite_GetGammaRatios`) and `dwrite.hlsl`
//! (`DWrite_GrayscaleBlend` and what it calls), Copyright (c) Microsoft Corporation, under the MIT
//! licence (this crate's NOTICE).

use egui::epaint::FontColorTransferFunction;
use native_theme::TextCoverage;

/// egui's curve for `coverage` under text of the colour `text` (red, green and blue): the
/// coverage itself where it is linear, else the power of it that lays as much ink as DirectWrite
/// does, every coverage counted alike. `None` for a coverage this connector does not know.
pub(crate) fn transfer(coverage: TextCoverage, text: [u8; 3]) -> Option<FontColorTransferFunction> {
    match coverage {
        TextCoverage::Linear => Some(FontColorTransferFunction::Gamma(1.0)),
        TextCoverage::DirectWrite {
            gamma_level,
            contrast_level,
        } => {
            // the mean alpha over the coverages 0 to 1, at the middles of 256 steps; a power p's is
            // 1 / (p + 1)
            let mean = (0..=u8::MAX)
                .map(|n| {
                    let coverage = (f32::from(n) + 0.5) / 256.0;
                    direct_write_alpha(coverage, text, gamma_level, contrast_level)
                })
                .sum::<f32>()
                / 256.0;
            (mean > 0.0 && mean < 1.0).then_some(FontColorTransferFunction::Gamma(1.0 / mean - 1.0))
        }
        _ => None,
    }
}

/// The alpha DirectWrite lays `text` with where a glyph covers the share `coverage` of a pixel
/// (`dwrite.hlsl`): the coverage raised by the contrast, which fades out for a light colour, then
/// corrected by the gamma. The two weigh the colour's channels each in its own way, as the source
/// does.
fn direct_write_alpha(coverage: f32, text: [u8; 3], gamma_level: u16, contrast_level: u16) -> f32 {
    let [r, g, b] = text.map(|channel| f32::from(channel) / 255.0);
    let lightness = 0.30 * r + 0.59 * g + 0.11 * b;
    let contrast = f32::from(contrast_level) / 100.0 * (3.0 - 4.0 * lightness).clamp(0.0, 1.0);
    let raised = coverage * (contrast + 1.0) / (coverage * contrast + 1.0);
    let intensity = 0.25 * r + 0.5 * g + 0.25 * b;
    let [x, y, z, w] = ratios(gamma_level);
    let correction = (x * intensity + y) * raised + (z * intensity + w);
    raised + raised * (1.0 - raised) * correction
}

/// The correction's four ratios for a gamma (`dwrite.cpp`): the table's row of the gamma rounded
/// to a tenth, from 1.0 to 2.2.
#[rustfmt::skip]
fn ratios(gamma_level: u16) -> [f32; 4] {
    let [x, y, z, w] = match gamma_level {
        ..=1049     => [0.0000,  0.0000, 0.0000,  0.0000], // 1.0
        1050..=1149 => [0.0166, -0.0807, 0.2227, -0.0751], // 1.1
        1150..=1249 => [0.0350, -0.1760, 0.4325, -0.1370], // 1.2
        1250..=1349 => [0.0543, -0.2821, 0.6302, -0.1876], // 1.3
        1350..=1449 => [0.0739, -0.3963, 0.8167, -0.2287], // 1.4
        1450..=1549 => [0.0933, -0.5161, 0.9926, -0.2616], // 1.5
        1550..=1649 => [0.1121, -0.6395, 1.1588, -0.2877], // 1.6
        1650..=1749 => [0.1300, -0.7649, 1.3159, -0.3080], // 1.7
        1750..=1849 => [0.1469, -0.8911, 1.4644, -0.3234], // 1.8
        1850..=1949 => [0.1627, -1.0170, 1.6051, -0.3347], // 1.9
        1950..=2049 => [0.1773, -1.1420, 1.7385, -0.3426], // 2.0
        2050..=2149 => [0.1908, -1.2652, 1.8650, -0.3476], // 2.1
        2150..      => [0.2031, -1.3864, 1.9851, -0.3501], // 2.2
    };
    // the source's norms, 0x10000 / (255 * 255) and 0x100 / 255; its 4 cancels the table's / 4
    let (norm13, norm24) = (65_536.0 / 65_025.0, 256.0 / 255.0);
    [x * norm13, y * norm24, z * norm13, w * norm24]
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: [u8; 3] = [0; 3];
    const WHITE: [u8; 3] = [255; 3];

    /// The values are worked out by hand from the formula.
    #[test]
    fn half_coverage_gets_direct_writes_alpha() {
        // black at gamma 1.8 and contrast 1: half coverage is raised to 0.5 * 2 / 1.5 = 2/3, then
        // 2/3 + 2/9 * (-0.8911 * 2/3 - 0.3234) * 256/255 = 0.461986; white takes no contrast:
        // 0.5 + 1/4 * ((0.1469 / 2 + 1.4644) * 65536/65025 - (0.8911 / 2 + 0.3234) * 256/255)
        // = 0.694492
        for (text, gamma, contrast, alpha) in [
            (BLACK, 1800, 100, 0.461_986),
            (WHITE, 1800, 100, 0.694_492),
            (BLACK, 1800, 50, 0.393_258),
            (WHITE, 1800, 50, 0.694_492),
            (BLACK, 1400, 0, 0.392_869),
            (BLACK, 1000, 100, 0.666_667),
            (BLACK, 1000, 0, 0.5),
            (BLACK, 2200, 100, 0.382_364),
            // green: the contrast by its 0.59, the gamma by its 0.5
            ([0, 255, 0], 1800, 100, 0.598_514),
            // outside the table: its ends
            (BLACK, 0, 0, 0.5),
            (BLACK, u16::MAX, 100, 0.382_364),
        ] {
            let got = direct_write_alpha(0.5, text, gamma, contrast);
            assert!(
                (got - alpha).abs() < 1e-5,
                "{text:?}, gamma {gamma}, contrast {contrast}: {got}, want {alpha}"
            );
        }
    }

    /// DirectWrite's alpha has the mean 0.481291 for black text and 0.629663 for white (computed
    /// from the formula, apart from this code), so the exponents are 1 / 0.481291 - 1 = 1.07775
    /// and 1 / 0.629663 - 1 = 0.58815: a little lighter than straight in light, heavier in dark.
    #[test]
    fn the_curve_lays_direct_writes_ink() {
        let winui = TextCoverage::DirectWrite {
            gamma_level: 1800,
            contrast_level: 100,
        };
        for (text, exponent) in [(BLACK, 1.077_75), (WHITE, 0.588_15)] {
            let got = transfer(winui, text);
            assert!(
                matches!(got, Some(FontColorTransferFunction::Gamma(g)) if (g - exponent).abs() < 1e-3),
                "{text:?}: {got:?}, want an exponent of {exponent}"
            );
            assert_eq!(
                transfer(TextCoverage::Linear, text),
                Some(FontColorTransferFunction::Gamma(1.0))
            );
        }
    }
}
