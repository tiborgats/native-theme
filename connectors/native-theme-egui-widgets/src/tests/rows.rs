//! The row of pixels a widget's text stands on (`TextStyle::centre_baseline`, K188).

use super::*;

use native_theme_egui::native_theme::{FontSize, OsFont, SystemOverrides, TextStyle};

const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

/// kde-breeze on a system whose font is `points` large.
pub(super) fn breeze(points: f32) -> NtTheme {
    let mut system = SystemOverrides::default();
    let size = Some(FontSize::Pt(points));
    system.ui_font = Some(OsFont::new(None, size, None, None, None));
    NtTheme::preset(Preset::KdeBreeze).with_system_overrides(system)
}

/// The physical row the baseline of the painted `text` is on: epaint paints a galley from the
/// whole pixel its top is nearest to.
pub(super) fn row_of(text: &egui::epaint::TextShape, ppp: f32) -> f32 {
    let row = &text.galley.rows[0];
    (text.pos.y * ppp).round() + (row.pos.y + row.glyphs[0].pos.y) * ppp
}

/// The third pass of `add` under `theme` at `ppp` pixels per point.
pub(super) fn settled(
    theme: &NtTheme,
    ppp: f32,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
) -> (egui::FullOutput, egui::Response) {
    let ctx = installed_still(theme);
    ctx.set_pixels_per_point(ppp);
    let _ = response(&ctx, at(1.0), &mut add);
    let _ = response(&ctx, at(1.1), &mut add);
    response(&ctx, at(1.2), &mut add)
}

/// The text `words` of the widget `add` shows, drawn in `style` round `middle`, has its baseline
/// on `floor(scale x (middle + centre_baseline) + 0.5)` at 9, 10 and 13.5 pt and every scale; and
/// where the theme states no baseline (adwaita) its line lies with its own middle there.
pub(super) fn on_the_row(
    style: impl Fn(&Resolved) -> TextStyle,
    words: &str,
    mut add: impl FnMut(&mut egui::Ui) -> egui::Response,
    middle: impl Fn(&Resolved, &egui::Response) -> f32,
) -> TestResult {
    let mut moved = 0;
    for points in [9.0, 10.0, 13.5] {
        let theme = breeze(points);
        let resolved = light(&theme);
        let drawn = style(&resolved);
        let below = drawn.centre_baseline.ok_or("no baseline stated")?;
        for ppp in SCALES {
            let (out, r) = settled(&theme, ppp, &mut add);
            let text = painted_text(&out, words)?;
            let size = text.galley.job.sections[0].format.font_id.size;
            assert_eq!(size, drawn.size_px, "{points} pt: not this style's text");
            let middle = middle(&resolved, &r);
            let want = (ppp * (middle + below) + 0.5).floor();
            let row = row_of(&text, ppp);
            assert!(
                (row - want).abs() < 0.01,
                "{points} pt at {ppp}: on row {row}, not {want}; {middle} and {below}, {text:?}"
            );
            let own = middle - 0.5 * text.galley.size().y;
            moved += usize::from((text.pos.y - own).abs() * ppp > 0.51);
        }
    }
    assert!(moved > 0, "egui's own rows all along");
    let theme = NtTheme::preset(Preset::Adwaita);
    let resolved = light(&theme);
    assert_eq!(style(&resolved).centre_baseline, None);
    for ppp in SCALES {
        let (out, r) = settled(&theme, ppp, &mut add);
        let text = painted_text(&out, words)?;
        let own = middle(&resolved, &r) - 0.5 * text.galley.size().y;
        assert!(
            (text.pos.y - own).abs() * ppp < 0.51,
            "moved at {ppp}: {} from {own}",
            text.pos.y
        );
    }
    Ok(())
}
