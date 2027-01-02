//! The frame of a single-line and of a multi-line field where iced's fill
//! and border cannot hold it: each side its own, and its shadows.

use iced_widget::text_editor::Content;
use native_theme::{
    InputRule, Paint, PartPatch, Preset, Stroke, StrokeAlign, StrokeSide, Theme as Model,
    ThemeContext, ThemePatch,
};

use super::tests::{El, TestResult, Window};
use super::*;
use crate::widgets::{TextArea, window_scale};

const SIZE: Size = Size::new(200.0, 80.0);
/// The column the fields are read along, off their corners.
const COLUMN: u32 = 100;

/// Adwaita, light, its text field and its text area each patched by `rule`.
fn patched(rule: &InputRule) -> ResolvedTheme {
    let patch = ThemePatch::new()
        .input(rule.clone())
        .text_area(rule.clone());
    Model::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// The pixels down [`COLUMN`] of the text field and of the text area of
/// `r`, each 10 in from the window's edges.
fn columns(r: &ResolvedTheme) -> Result<[Vec<[u8; 3]>; 2], Box<dyn std::error::Error>> {
    let content = Content::with_text("");
    // As high as the theme states, a whole number of pixels.
    let field: El<'_> = (TextField::new(r, "", "")?.on_input(|_| ()))
        .in_theme_text(r, crate::input_padding(r)?)
        .into();
    let area: El<'_> = (TextArea::new(r, &content)?.on_action(|_| ()))
        .height(Length::Fixed(50.0))
        .into();
    let [field, area] = [field, area].map(|element| {
        let inset = iced_widget::container(element).padding(10.0);
        let mut window = Window::new(window_scale(Some(1.0), inset), SIZE)?;
        let _ = window.redraw_at(Instant::now());
        let shot = window.shot(1.0);
        (0..SIZE.height as u32)
            .map(|y| {
                window
                    .pixel(&shot, 1.0, COLUMN, y)
                    .ok_or_else(|| "no such pixel".to_owned())
            })
            .collect::<Result<Vec<_>, String>>()
    });
    Ok([field?, area?])
}

/// WinUI's line under a focused field, here at rest: 2 px of one colour
/// below and 1 px of another on the other sides, on a text field and on a
/// text area. Without the frame's form both had one line all round.
#[test]
fn a_fields_heavier_bottom_line_is_drawn() -> TestResult {
    let side = |width, color| StrokeSide {
        width,
        paint: Paint::Solid(color),
    };
    let red = native_theme::Color::new(1.0, 0.0, 0.0, 1.0);
    let green = native_theme::Color::new(0.0, 1.0, 0.0, 1.0);
    let thin = side(1.0, green);
    let stroke = Stroke::sides(
        thin.clone(),
        thin.clone(),
        side(2.0, red),
        thin,
        StrokeAlign::Inside,
    );
    let r = patched(&InputRule::new().field(PartPatch::new().stroke(stroke)));
    for (what, column) in ["field", "area"].into_iter().zip(columns(&r)?) {
        let count = |color: [u8; 3]| column.iter().filter(|pixel| **pixel == color).count();
        assert_eq!(count([0, 255, 0]), 1, "{what}: the top line, {column:?}");
        assert_eq!(count([255, 0, 0]), 2, "{what}: the bottom line, {column:?}");
    }
    Ok(())
}

/// The bottom line of its own of a disabled field, which the theme states
/// no other line for, fades with the field. It was drawn at full strength.
#[test]
fn a_disabled_fields_sides_fade_with_it() -> TestResult {
    let side = |width, color| StrokeSide {
        width,
        paint: Paint::Solid(color),
    };
    let blue = native_theme::Color::new(0.0, 0.0, 1.0, 1.0);
    let thin = side(1.0, native_theme::Color::new(0.0, 1.0, 0.0, 1.0));
    let stroke = Stroke::sides(
        thin.clone(),
        thin.clone(),
        side(2.0, blue),
        thin,
        StrokeAlign::Inside,
    );
    let white = Paint::Solid(native_theme::Color::WHITE);
    let part = PartPatch::new().fill(white).stroke(stroke);
    let mut r = patched(&InputRule::new().field(part));
    r.input.disabled_opacity = Some(0.5);
    let field: TextField<'_, (), iced::Renderer> = TextField::new(&r, "", "")?;
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(150.0, 30.0));
    let foot = |state: WidgetState| {
        let look = box_look(
            &field.style,
            &field.fades,
            &field.aligns,
            &Theme::Light,
            &PartFade::default(),
            state,
        );
        let mut recorder = crate::paint::tests::Recorder::default();
        crate::scale::with_scale(Some(1.0), || paint_part(&mut recorder, bounds, &look));
        let at = Point::new(85.5, 39.5);
        (recorder.0.iter())
            .rev()
            .find(|(quad, _)| quad.bounds.contains(at))
            .and_then(|(_, fill)| match fill {
                Background::Color(color) => Some(color.a),
                Background::Gradient(_) => None,
            })
            .ok_or("no line")
    };
    assert_eq!(foot(WidgetState::NONE)?, 1.0);
    let off = foot(WidgetState::DISABLED)?;
    assert!((off - 0.5).abs() < 1.0 / 255.0, "{off}");
    Ok(())
}

/// A field's and an area's gradient runs from its first colour at the top
/// to its last at the foot. Both were filled in the colour halfway along.
#[test]
fn a_fields_gradient_is_drawn() -> TestResult {
    let stops = [(0.0, [1.0, 0.0]), (1.0, [0.0, 1.0])].map(|(offset, [r, b])| {
        let color = native_theme::Color::new(r, 0.0, b, 1.0);
        native_theme::GradientStop { offset, color }
    });
    let down = Paint::layers(vec![native_theme::PaintLayer::LinearGradient {
        angle_deg: 180.0,
        stops: Arc::from(stops),
        blend: Default::default(),
    }]);
    let part = PartPatch::new().fill(down).stroke(Stroke::None);
    let r = patched(&InputRule::new().field(part));
    for (what, column) in ["field", "area"].into_iter().zip(columns(&r)?) {
        // The window's ground has green, the gradient none.
        let filled: Vec<[u8; 3]> = (column.iter().copied())
            .filter(|[_, green, _]| *green == 0)
            .collect();
        let (first, last) = (filled.first(), filled.last());
        assert!(
            first.is_some_and(|[r, _, b]| r > b && *r > 220),
            "{what}: red at the top, {filled:?}"
        );
        assert!(
            last.is_some_and(|[r, _, b]| b > r && *b > 220),
            "{what}: blue at the foot, {filled:?}"
        );
    }
    Ok(())
}

/// A shadow a theme states for its fields lies under both. iced's own field
/// and editor take none.
#[test]
fn a_fields_shadow_is_drawn() -> TestResult {
    let shadow = ShadowLayer {
        offset_x: 0.0,
        offset_y: 0.0,
        blur: 0.0,
        spread: 3.0,
        color: native_theme::Color::new(0.0, 0.0, 1.0, 1.0),
        inset: false,
    };
    let layers = Arc::from([shadow]);
    let r = patched(&InputRule::new().field(PartPatch::new().shadows(Some(layers))));
    for (what, column) in ["field", "area"].into_iter().zip(columns(&r)?) {
        let blue = column.iter().filter(|pixel| **pixel == [0, 0, 255]).count();
        assert_eq!(blue, 6, "{what}: 3 above and 3 below, {column:?}");
    }
    Ok(())
}

/// Under every preset that states no such frame the area stays iced's own
/// drawing, and the field has no shadow.
#[test]
fn a_silent_theme_keeps_iceds_area() -> TestResult {
    for &preset in Preset::ALL {
        let r = Model::preset(preset).resolve(&ThemeContext::light());
        let plain = |field: &native_theme::PartStyle| {
            Form::of(field).is_plain() && field.shadows.as_deref().is_none_or(<[_]>::is_empty)
        };
        let silent = AREA_STATES
            .iter()
            .all(|(state, _)| plain(&r.text_area.field(*state)));
        assert_eq!(area_lines(&r)?.is_none(), silent, "{preset:?}");
    }
    let kde = Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    assert!(area_lines(&kde)?.is_none(), "kde-breeze's field is plain");
    Ok(())
}
