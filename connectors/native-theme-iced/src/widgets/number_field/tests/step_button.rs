//! The boxes of the step buttons (`input.step_button`), as GNOME's two have
//! them (gnome.md E22, gnome-rows.md GN-39).

use native_theme::{Paint, PartPatch, StepButtons, Stroke, StrokeAlign, StrokeSide};

use super::*;

const RED: native_theme::Color = native_theme::Color::rgb(1.0, 0.0, 0.0);
const GREEN: native_theme::Color = native_theme::Color::rgb(0.0, 1.0, 0.0);
const BLUE: native_theme::Color = native_theme::Color::rgb(0.0, 0.0, 1.0);
const BLACK: native_theme::Color = native_theme::Color::rgb(0.0, 0.0, 0.0);

/// Two buttons beside each other, `inset` off the field's trailing edge, 33
/// wide and `button_height` high.
fn in_a_row([inset, button_height]: [f32; 2]) -> InputPatch {
    InputPatch::new().step_buttons(StepButtons::Row {
        inset,
        button_width: 33.0,
        button_height,
    })
}

/// kde-breeze with the two buttons beside each other at `place`
/// ([`in_a_row`]), and, where `boxed`, a
/// green line at each one's start side, a red fill under the pointer, a
/// black one pressed and a blue one disabled.
fn theme(direction: Direction, place: [f32; 2], boxed: bool) -> ResolvedTheme {
    let button = || InputRule::new();
    let fill = |color| PartPatch::new().fill(Paint::Solid(color));
    let line = Stroke::sides(
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeSide {
            width: 1.0,
            paint: Paint::Solid(GREEN),
        },
        StrokeAlign::Inside,
    );
    let mut patch = ThemePatch::new().widget_rules(WidgetPatchMap::new().input(in_a_row(place)));
    if boxed {
        patch = patch
            .input(button().step_button(PartPatch::new().stroke(line)))
            .input(button().step_button(fill(RED)).states(WidgetState::HOVER))
            .input(
                button()
                    .step_button(fill(BLACK))
                    .states(WidgetState::PRESSED),
            )
            .input(
                button()
                    .step_button(fill(BLUE))
                    .states(WidgetState::DISABLED),
            );
    }
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light().with_direction(direction))
}

/// The colour `right` and `down` of `button`'s top left corner.
fn at(app: &mut App<i32>, button: Rectangle, right: f32, down: f32) -> Option<[u8; 3]> {
    let shot = app.window.shot(1.0);
    let (x, y) = (button.x + right, button.y + down);
    app.window.pixel(&shot, 1.0, x as u32, y as u32)
}

/// Each button's box is filled by its own state, and its line stands on its
/// start side, the left one from left to right and the right one from right
/// to left: the decrease button's against the number and the increase
/// button's between the two. Without the reader no pixel is in those
/// colours.
#[test]
fn a_step_button_has_the_stated_box() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = theme(direction, [2.0, 28.0], true);
        let mut app = App::new(&r, 99, 0..=100, |field| field.width(140.0))?;
        let [up, down] = app.arrows();
        let (start, end) = if direction == Direction::Rtl {
            (32.0, 0.0)
        } else {
            (0.0, 32.0)
        };
        let is = |color, pixel| near(pixel, crate::to_color(color), 2.0);
        let _ = app.at(0, NONE)?;
        for button in [up, down] {
            assert!(
                is(GREEN, at(&mut app, button, start, 14.0)),
                "{direction:?}"
            );
            assert!(!is(GREEN, at(&mut app, button, end, 14.0)), "{direction:?}");
            assert!(!is(RED, at(&mut app, button, 4.0, 4.0)), "{direction:?}");
        }
        let _ = app.at(100, over(up))?;
        assert!(is(RED, at(&mut app, up, 4.0, 4.0)), "{direction:?}");
        assert!(!is(RED, at(&mut app, down, 4.0, 4.0)), "{direction:?}");
        let _ = app.event(press(), over(down))?;
        let _ = app.at(200, over(down))?;
        assert!(is(BLACK, at(&mut app, down, 4.0, 4.0)), "{direction:?}");
        let _ = app.event(release(), over(down))?;
        // Two steps reach the range's end, where the increase button steps
        // no further.
        for _ in 0..2 {
            let _ = app.event(press(), over(up))?;
            let _ = app.event(release(), over(up))?;
        }
        assert_eq!(app.value, 100, "{direction:?}");
        let _ = app.at(5000, over(up))?;
        assert!(is(BLUE, at(&mut app, up, 4.0, 4.0)), "{direction:?}");
    }
    Ok(())
}

/// A box goes from white to the red it has under the pointer by
/// `input.step_button`'s transition, 100 ms, and asks for frames only until
/// it is there; the other button stays white. At once, it would be red at
/// the first frame.
#[test]
fn a_box_goes_along_its_transition() -> TestResult {
    let mut r = crate::widgets::text_field::tests::reddened(
        Preset::KdeBreeze,
        WidgetState::HOVER,
        |patch, states, part| patch.input(InputRule::new().states(states).step_button(part)),
    );
    r.input.step_buttons = Some(StepButtons::Row {
        inset: 2.0,
        button_width: 33.0,
        button_height: 28.0,
    });
    let mut app = App::new(&r, 5, 0..=100, |field| field.width(140.0))?;
    let [up, down] = app.arrows();
    for (ms, cursor, share, runs) in [
        (0, NONE, 1.0, false),
        (1000, over(up), 1.0, true),
        (1050, over(up), 0.5, true),
        (1200, over(up), 0.0, false),
    ] {
        let handled = app.at(ms, cursor)?;
        let want = Color::from_rgb(1.0, share, share);
        let got = at(&mut app, up, 4.0, 4.0);
        assert!(near(got, want, 2.0), "{ms}: {got:?}, not {want:?}");
        assert!(near(at(&mut app, down, 4.0, 4.0), Color::WHITE, 2.0));
        if share < 1.0 {
            assert_eq!(handled.redraw, runs, "{ms}");
        }
    }
    Ok(())
}

/// A box that fills the field's end stays inside its round corner.
#[test]
fn a_box_keeps_inside_the_field_s_corner() -> TestResult {
    let r = theme(Direction::Ltr, [1.0, 30.0], true);
    let mut app = App::new(&r, 5, 0..=100, |field| field.width(140.0))?;
    let [up, _] = app.arrows();
    let _ = app.at(0, over(up))?;
    let red = crate::to_color(RED);
    assert!(near(at(&mut app, up, 32.0, 15.0), red, 2.0), "its edge");
    for down in [0.0, 29.0] {
        assert!(!near(at(&mut app, up, 32.0, down), red, 60.0), "{down}");
    }
    Ok(())
}

/// Where the theme states no box the pointer fills nothing.
#[test]
fn an_unstated_box_is_none() -> TestResult {
    let r = theme(Direction::Ltr, [2.0, 28.0], false);
    let mut app = App::new(&r, 5, 0..=100, |field| field.width(140.0))?;
    let [up, _] = app.arrows();
    let _ = app.at(0, NONE)?;
    let rest = at(&mut app, up, 4.0, 4.0);
    assert_eq!(rest, at(&mut app, up, 0.0, 14.0), "a line");
    let _ = app.at(100, over(up))?;
    assert_eq!(at(&mut app, up, 4.0, 4.0), rest);
    Ok(())
}

/// A disabled button whose box the theme states no other look for is drawn
/// at `input.disabled_opacity`, the field's own, and as at rest where the
/// field has none. With `colors.disabled_opacity` in its place the first is
/// drawn whole and the second faded.
#[test]
fn a_disabled_box_fades_as_the_field_does() -> TestResult {
    let patch = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().input(in_a_row([2.0, 28.0])))
        .input(InputRule::new().step_button(PartPatch::new().fill(Paint::Solid(BLUE))));
    let boxed = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let corner = |r: &ResolvedTheme,
                  own: Option<f32>,
                  general: f32|
     -> Result<Option<[u8; 3]>, Box<dyn std::error::Error>> {
        let mut r = r.clone();
        r.input.disabled_opacity = own;
        r.colors.disabled_opacity = general;
        // At the range's end, where the increase button steps no further.
        let mut app = App::new(&r, 100, 0..=100, |field| field.width(140.0))?;
        let _ = app.at(0, NONE)?;
        let [up, _] = app.arrows();
        Ok(at(&mut app, up, 4.0, 4.0))
    };
    let bare = theme(Direction::Ltr, [2.0, 28.0], false);
    let [red, green, blue] = corner(&bare, Some(1.0), 1.0)?.ok_or("no pixel")?;
    let ground = iced_core::Color::from_rgb8(red, green, blue);
    let fill = crate::to_color(BLUE);
    let half = crate::widgets::drop_down::tests::over(ground, fill.scale_alpha(0.5));
    let faded = corner(&boxed, Some(0.5), 1.0)?;
    assert!(near(faded, half, 2.0), "{faded:?}, not {half:?}");
    let whole = corner(&boxed, None, 0.5)?;
    assert!(near(whole, fill, 2.0), "{whole:?}");
    Ok(())
}

/// GN-89.31: an opacity the theme states for an arrow that cannot step is
/// the button's own, 0.3 at the range's end, and the field's 0.5 comes over
/// it in a disabled field. An arrow in a disabled colour of its own is at no
/// other opacity than it states, and one that looks as at rest at the
/// field's. Were the stated one final everywhere, the disabled field's
/// arrow would be at 0.3.
#[test]
fn an_arrows_own_opacity_is_dimmed_in_a_disabled_field() {
    use crate::widgets::steps::StepPaints;
    let none = IconPatch::new;
    for (rest, disabled, at_end, field_disabled) in [
        (none(), none().opacity(0.3), Some(0.3), Some(0.3 * 0.5)),
        (none(), none(), Some(0.5), Some(0.5)),
        (none(), none().color(BLUE), None, None),
        (
            none(),
            none().color(BLUE).opacity(0.3),
            Some(0.3),
            Some(0.3),
        ),
        (
            none().opacity(0.8),
            none().opacity(0.8),
            Some(0.8 * 0.5),
            Some(0.8 * 0.5),
        ),
    ] {
        let what = format!("{rest:?}, {disabled:?}");
        let patch = ThemePatch::new()
            .input(InputRule::new().step_arrow(rest.color(RED)))
            .input(
                InputRule::new()
                    .step_arrow(none().color(RED))
                    .states(WidgetState::DISABLED),
            )
            .input(
                InputRule::new()
                    .step_arrow(disabled)
                    .states(WidgetState::DISABLED),
            );
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        r.input.disabled_opacity = Some(0.5);
        let paints = StepPaints::of(&r);
        for (off, opacity) in [(false, at_end), (true, field_disabled)] {
            let paint = paints.at(WidgetState::DISABLED, off);
            assert_eq!(paint.opacity, opacity, "{what}, a disabled field: {off}");
        }
    }
}

/// The same of a button's box (GN-89.31). Did the box not read its own
/// opacity, the theme would be one iced cannot draw.
#[test]
fn a_boxs_own_opacity_is_dimmed_in_a_disabled_field() -> TestResult {
    let plain = ThemePatch::new().widget_rules(WidgetPatchMap::new().input(in_a_row([2.0, 28.0])));
    let boxed = (plain.clone())
        .input(InputRule::new().step_button(PartPatch::new().fill(Paint::Solid(BLUE))))
        .input(
            InputRule::new()
                .step_button(PartPatch::new().opacity(0.3))
                .states(WidgetState::DISABLED),
        );
    let fill = crate::to_color(BLUE);
    for (off, opacity) in [(false, 0.3), (true, 0.3 * 0.5)] {
        let change: Change<i32> = if off {
            |field| field.width(140.0).enabled(false)
        } else {
            |field| field.width(140.0)
        };
        let corner = |patch: &ThemePatch| -> Result<Option<[u8; 3]>, Box<dyn std::error::Error>> {
            let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
                .with_patch(patch.clone())
                .resolve(&ThemeContext::light());
            r.input.disabled_opacity = Some(0.5);
            // At the range's end, where the increase button steps no
            // further.
            let mut app = App::new(&r, 100, 0..=100, change)?;
            let _ = app.at(0, NONE)?;
            let [up, _] = app.arrows();
            Ok(at(&mut app, up, 4.0, 4.0))
        };
        let [red, green, blue] = corner(&plain)?.ok_or("no pixel")?;
        let ground = Color::from_rgb8(red, green, blue);
        let want = crate::widgets::drop_down::tests::over(ground, fill.scale_alpha(opacity));
        let got = corner(&boxed)?;
        assert!(
            near(got, want, 2.0),
            "a disabled field: {off}: {got:?}, not {want:?}"
        );
    }
    Ok(())
}

/// iced_aw's number input has the boxes under its glyphs too.
#[cfg(feature = "iced_aw")]
#[test]
fn iced_aw_s_step_buttons_have_the_box_too() -> TestResult {
    use iced_aw::widget::NumberInput;

    let r = theme(Direction::Ltr, [2.0, 28.0], true);
    let input = NumberInput::new(&5_i32, 0..=10, |_| ())
        .padding(8.0)
        .width(140.0);
    let mut window = Window::new(crate::widgets::number_arrows(&r, input)?, SIZE)?;
    let whole = Layout::new(&window.node);
    let steps = whole.children().nth(1).ok_or("no buttons")?;
    let up = steps.children().next().ok_or("no button")?.bounds();
    let cursor = over(up);
    let _ = window.frame(Instant::now(), cursor);
    let shot = window.shot_under(1.0, cursor);
    let pixel = |x: f32| window.pixel(&shot, 1.0, x as u32, up.center_y() as u32);
    assert!(near(pixel(up.x), crate::to_color(GREEN), 2.0), "its line");
    assert!(
        near(pixel(up.x + 4.0), crate::to_color(RED), 2.0),
        "its fill"
    );
    Ok(())
}
