//! The corners of an editable drop-down's frame: `combo_box.edit_field`'s, else the plain one's.

use super::models::rest;
use super::*;

use native_theme_egui::native_theme::{Color, ComboBoxRule, Corners, Paint, PartPatch, ThemePatch};

/// adwaita whose editable drop-down's field has corners of 4, where its text field's are 9.
fn of_four() -> NtTheme {
    let field = PartPatch::new().corners(Corners::uniform(4.0));
    let rule = ComboBoxRule::new().edit_field(field);
    NtTheme::preset(Preset::Adwaita).with_patch(ThemePatch::new().combo_box(rule))
}

/// The corners of the frame of `field`, the first box drawn at its place.
fn frame(field: &Combo) -> Result<egui::CornerRadius, String> {
    let place = on_pixels(field.rect);
    let drawn = rects(&field.out);
    let frame = drawn.iter().find(|shape| on_pixels(shape.rect) == place);
    frame
        .map(|shape| shape.corner_radius)
        .ok_or_else(|| format!("no frame at {place:?}"))
}

/// The frame of an editable drop-down has the corners `combo_box.edit_field` states, and the focus
/// ring 2 inside it theirs less the 2; the plain drop-down keeps its own. Without the code the
/// frame has the text field's 9 and the ring 7.
#[test]
fn an_editable_drop_down_has_its_own_corners() -> TestResult {
    let theme = of_four();
    let mut field = Combo::of(installed_still(&theme), true).focused();
    rest(&mut field);
    assert_eq!(frame(&field)?, egui::CornerRadius::same(4));
    let ring = rects(&field.out)
        .into_iter()
        .find(|s| {
            s.stroke.width == 2.0
                && s.fill == egui::Color32::TRANSPARENT
                && field.rect.expand(1.0).contains_rect(s.rect)
        })
        .ok_or("no ring")?;
    let of_text = egui::CornerRadius {
        nw: 2,
        sw: 2,
        ne: 0,
        se: 0,
    };
    assert_eq!(ring.corner_radius, of_text);

    let plain = Combo::of(installed_still(&theme), false);
    assert_ne!(frame(&plain)?, egui::CornerRadius::same(4), "the plain one");
    Ok(())
}

/// Where `combo_box.edit_field` states no corners they are `combo_box.field`'s, which the theme
/// may give others than the text field's. Without the code they are the text field's.
#[test]
fn an_editable_drop_down_else_has_the_plain_ones_corners() -> TestResult {
    let field = PartPatch::new().corners(Corners::uniform(3.0));
    let rule = ComboBoxRule::new().field(field);
    let theme = NtTheme::preset(Preset::Adwaita).with_patch(ThemePatch::new().combo_box(rule));
    let field = Combo::of(installed_still(&theme), true);
    assert_eq!(frame(&field)?, egui::CornerRadius::same(3));
    Ok(())
}

/// The box behind the arrow at the field's end that states no corners of its own has the field's
/// there and square ones at the text, the other way round from right to left; one that states its
/// own keeps them, each corner its own. Without the code every corner is square.
#[test]
fn the_arrows_box_follows_the_field_s_corners() -> TestResult {
    let red = Paint::Solid(Color::new(1.0, 0.0, 0.0, 1.0));
    let arrow = PartPatch::new().fill(red).min_size([Some(30.0), None]);
    let rule = |arrow| {
        ComboBoxRule::new()
            .edit_field(PartPatch::new().corners(Corners::uniform(6.0)))
            .edit_arrow_button(arrow)
    };
    let drawn = |rule, rtl| -> Result<egui::CornerRadius, String> {
        let theme = NtTheme::preset(Preset::KdeBreeze)
            .with_patch(ThemePatch::new().combo_box(rule))
            .with_transform(move |r| {
                if rtl {
                    r.context.direction = Direction::Rtl;
                }
            });
        let field = Combo::of(installed_still(&theme), true);
        let found = rects(&field.out)
            .into_iter()
            .find(|shape| shape.fill == egui::Color32::RED);
        found
            .map(|shape| shape.corner_radius)
            .ok_or_else(|| "no box behind the arrow".to_owned())
    };
    let (left, right) = (
        egui::CornerRadius {
            nw: 6,
            sw: 6,
            ne: 0,
            se: 0,
        },
        egui::CornerRadius {
            nw: 0,
            sw: 0,
            ne: 6,
            se: 6,
        },
    );
    assert_eq!(drawn(rule(arrow.clone()), false)?, right);
    assert_eq!(drawn(rule(arrow.clone()), true)?, left);
    let own = arrow.corners(Corners::uniform(2.0));
    assert_eq!(drawn(rule(own), false)?, egui::CornerRadius::same(2));
    Ok(())
}

/// The frame of a field whose corners the theme draws on the continuous curve is drawn on it, no
/// plain rectangle. Without the code it is egui's, its corners circular.
#[test]
fn an_editable_drop_down_s_corners_take_their_curve() {
    let field = PartPatch::new().corners(Corners::continuous(6.0));
    let rule = ComboBoxRule::new().edit_field(field);
    let theme = NtTheme::preset(Preset::Adwaita).with_patch(ThemePatch::new().combo_box(rule));
    let field = Combo::of(installed_still(&theme), true);
    let plain = flat(&field.out.shapes).into_iter().any(
        |shape| matches!(shape, egui::Shape::Rect(r) if on_pixels(r.rect) == on_pixels(field.rect)),
    );
    assert!(!plain, "the frame is egui's rectangle");
}
