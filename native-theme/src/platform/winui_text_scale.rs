//! `windows-11`'s text scale: WinUI's own formula
//! (`TextFormatting::GetScaledFontSize`, microsoft-ui-xaml 2.7.2
//! `src/dxaml/xcp/core/text/common/TextFormatting.cpp`), by which a large
//! text grows less than a small one.

/// The size `size` (logical px) at the text scale `factor`:
/// `s + max(18 - e ln s, 0) (factor - 1)`, `s` being `size` and at least 1; a
/// size of 0 or less stays as it is.
pub(crate) fn winui_font_px(size: f32, factor: f32) -> f32 {
    if size <= 0.0 {
        return size;
    }
    let size = f64::from(size.max(1.0));
    let growth = (18.0 - std::f64::consts::E * size.ln()).max(0.0);
    (size + growth * (f64::from(factor) - 1.0)) as f32
}

#[cfg(test)]
mod tests {
    use super::winui_font_px;

    /// The line heights WinUI measured at 150 % (row W-43 of the 0.8.3
    /// facts' `measured/windows-rows.md`), each size times its font's 1.3301.
    #[test]
    fn the_sizes_are_winuis_at_150_percent() {
        for (size, line) in [
            (10.0, 21.11),
            (12.0, 23.44),
            (14.0, 25.82),
            (16.0, 28.24),
            (18.0, 30.69),
            (20.0, 33.16),
            (28.0, 43.19),
            (40.0, 58.51),
            (68.0, 94.79),
        ] {
            let got = winui_font_px(size, 1.5) * 1.3301;
            assert!((got - line).abs() < 0.01, "{size} px: {got}, not {line}");
        }
    }

    /// At 100 % nothing changes, above about 751 px nothing grows, and
    /// neither a size below 1 nor one of 0 runs away.
    #[test]
    fn the_formulas_edges() {
        assert_eq!(winui_font_px(14.0, 1.0), 14.0);
        assert_eq!(winui_font_px(800.0, 2.0), 800.0);
        assert_eq!(winui_font_px(0.0, 2.0), 0.0);
        assert_eq!(winui_font_px(0.5, 2.0), 19.0);
    }
}
