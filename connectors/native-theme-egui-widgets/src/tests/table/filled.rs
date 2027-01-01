//! A highlight that fills its row (`list.striped_highlight_fills_row`).

use super::*;

/// The red highlight of the selected third row of a table, striped or not.
fn lit(theme: &NtTheme, striped: bool) -> Result<egui::epaint::RectShape, String> {
    let ctx = installed_still(theme);
    let mut shapes = Vec::new();
    for _ in 0..3 {
        let out = pass(&ctx, idle(), |ui| {
            let t = Table::new(ui).focused(true).striped(striped);
            table(t, None, Some(2), &mut Drawn::default());
        });
        shapes = rects(&out);
    }
    shapes.retain(|shape| shape.fill == egui::Color32::RED);
    match &shapes[..] {
        [shape] => Ok(shape.clone()),
        _ => Err(format!("one highlight: {shapes:?}")),
    }
}

/// Where the theme says so, the highlight of a view that shows alternate rows, or lines between its
/// columns, is the row's whole box with square corners; in any other view, and where the theme
/// says `false` or nothing, it keeps its margin and its corners (MAC-60.58). Without the code it
/// keeps them in every view.
#[test]
fn a_highlight_among_stripes_fills_its_row() -> TestResult {
    let theme = |own: &str| {
        let patch = format!(
            "[widgets.list]\n{own}\n[[widgets.list.rules]]\nstates = []\n\
             highlight.margin = {{ top = 3.0, right = 3.0, bottom = 3.0, left = 3.0 }}\n\
             highlight.corners = 6.0\n[[widgets.list.rules]]\nstates = [\"selected\"]\n\
             highlight.fill = \"#ff0000\"\n"
        );
        patched_theme(Preset::Adwaita, &patch)
    };
    let fills = "striped_highlight_fills_row = true\n";
    let plain = lit(&theme(""), true)?;
    assert_eq!(plain.corner_radius, egui::CornerRadius::same(6));
    let whole = lit(&theme(fills), true)?;
    assert_eq!(whole.corner_radius, egui::CornerRadius::ZERO);
    let (inside, place) = (whole.rect.shrink(3.0), plain.rect);
    // either can be laid on whole pixels
    let off = (inside.min - place.min).abs() + (inside.max - place.max).abs();
    assert!(off.max_elem() <= 1.0, "{place:?} in {:?}", whole.rect);
    for (own, striped, filled) in [
        (fills, false, false),
        ("striped_highlight_fills_row = false\n", true, false),
        (
            "striped_highlight_fills_row = true\ngrid_shown = true\ngrid_width = 1.0\n",
            false,
            true,
        ),
    ] {
        let corners = lit(&theme(own), striped)?.corner_radius;
        let square = corners == egui::CornerRadius::ZERO;
        assert_eq!(square, filled, "{own} striped {striped}: {corners:?}");
    }
    Ok(())
}
