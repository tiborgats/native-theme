//! A tool button as wide as it is high, its radius half its side (`toolbar.button`).

use super::*;

use native_theme_egui::native_theme::{
    Color, Corners, Edges, Paint, PartPatch, ThemePatch, ToolbarRule,
};

/// The boxes egui's rectangle alone draws red round a tool button of `text`, at least 36 each
/// way, its corners continuous of `radius` under the theme, and that button's place.
fn red(text: &str, radius: f32) -> (Vec<egui::epaint::RectShape>, egui::Rect) {
    let part = PartPatch::new()
        .fill(Paint::Solid(Color::new(1.0, 0.0, 0.0, 1.0)))
        .corners(Corners::continuous(radius))
        .padding(Edges::all(4.0))
        .min_size([Some(36.0), Some(36.0)]);
    let patch = ThemePatch::new().toolbar(ToolbarRule::new().button(part));
    // adwaita draws one that shows a text alone as a push button
    let theme = NtTheme::preset(Preset::Adwaita)
        .with_patch(patch)
        .with_transform(|r| r.toolbar.text_button_as_push_button = Some(false));
    let ctx = installed_still(&theme);
    let mut place = egui::Rect::NOTHING;
    let mut drawn = Vec::new();
    for _ in 0..3 {
        let out = pass(&ctx, idle(), |ui| {
            let bar = ui.native_scope(Role::Toolbar, RoleVariant::Normal, |ui| {
                ui.horizontal(|ui| ui.add(Button::new(text).kind(ButtonKind::Tool)).rect)
            });
            place = bar.inner.inner;
        });
        let own = flat(&out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect) => Some(rect),
                _ => None,
            });
        drawn = own.collect();
    }
    drawn.retain(|shape| shape.fill == egui::Color32::RED);
    (drawn, place)
}

/// A square one is a circle though the theme states the continuous curve: egui's rectangle with
/// corners of half its side. One with a longer text, and a square one of a smaller radius, keep
/// the curve, which no rectangle of egui's draws. Without the code the first is none either.
#[test]
fn a_square_tool_button_of_half_its_side_is_a_circle() -> TestResult {
    let (circle, place) = red("i", 18.0);
    assert!((place.width() - 36.0).abs() < 0.01, "{place:?}");
    assert!((place.height() - 36.0).abs() < 0.01, "{place:?}");
    let [shape] = &circle[..] else {
        return Err(format!("one circle: {circle:?}").into());
    };
    assert_eq!(shape.corner_radius, egui::CornerRadius::same(18));

    let (wide, place) = red("A longer label", 18.0);
    assert!(place.width() > 40.0, "the premise: {place:?}");
    assert!(wide.is_empty(), "the curve: {wide:?}");
    let (square, _) = red("i", 8.0);
    assert!(square.is_empty(), "the curve: {square:?}");
    Ok(())
}
