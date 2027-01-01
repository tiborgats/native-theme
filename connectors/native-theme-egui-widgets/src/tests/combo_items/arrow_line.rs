//! The line between an editable drop-down's text and its arrow, one side of
//! `combo_box.edit_arrow_button`.

use super::models::rest;
use super::*;

use native_theme_egui::native_theme::{
    Color, ComboBoxRule, Paint, PartPatch, Stroke, StrokeAlign, StrokeSide, ThemePatch,
};

/// adwaita with the arrow's box 36 wide, a line 2 wide in red at its side to the text alone, and
/// no fill at rest.
fn lined() -> NtTheme {
    let red = StrokeSide {
        width: 2.0,
        paint: Paint::Solid(Color::new(1.0, 0.0, 0.0, 1.0)),
    };
    let none = StrokeSide::default;
    let line = Stroke::sides(none(), none(), none(), red, StrokeAlign::Inside);
    let arrow = PartPatch::new().stroke(line).min_size([Some(36.0), None]);
    let rule = ComboBoxRule::new().edit_arrow_button(arrow);
    NtTheme::preset(Preset::Adwaita).with_patch(ThemePatch::new().combo_box(rule))
}

/// Where `out` paints a line of its own in pure red, and the most opaque red of it.
fn red_line(out: &egui::FullOutput) -> Option<(egui::Rect, u8)> {
    flat(&out.shapes).into_iter().find_map(|shape| {
        let egui::Shape::Mesh(mesh) = shape else {
            return None;
        };
        let colors = || mesh.vertices.iter().map(|vertex| vertex.color);
        let red = colors().all(|c| c.g() == 0 && c.b() == 0);
        let most = colors().map(|c| c.r()).max().filter(|most| *most > 0)?;
        red.then(|| (mesh.calc_bounds(), most))
    })
}

/// The line stands at the start of the arrow's part at rest, with no fill beside it, as high as
/// the field, and a disabled field's is as faint as the field. Without the code a part that
/// states a line on one side alone and no fill draws nothing.
#[test]
fn the_arrows_part_has_its_line_at_rest() -> TestResult {
    let theme = lined();
    let mut field = Combo::of(installed_still(&theme), true);
    rest(&mut field);
    let (line, whole) = red_line(&field.out).ok_or("no line")?;
    let start = field.rect.right() - 36.0;
    assert!(
        (line.left() - start).abs() <= 1.5 && (line.right() - start - 2.0).abs() <= 1.5,
        "{line:?} at {start}"
    );
    let high = line.height() - field.rect.height();
    assert!(high.abs() <= 2.0, "{line:?} in {:?}", field.rect);
    assert_eq!(whole, 255);

    field.enabled = false;
    rest(&mut field);
    let (_, faint) = red_line(&field.out).ok_or("no line of a disabled field")?;
    assert!((1..255).contains(&faint), "disabled: {faint}");
    Ok(())
}
