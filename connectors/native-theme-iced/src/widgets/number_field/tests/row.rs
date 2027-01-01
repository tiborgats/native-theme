//! The step buttons beside each other, as GNOME's (gnome.md E22).

use native_theme::StepButtons;

use super::*;

/// GNOME's two buttons, 33 wide each (GN-39), here at 2 from the field's
/// trailing edge and 28 high, as kde-breeze's field is 32.
const PLACE: [f32; 3] = [2.0, 33.0, 28.0];

fn in_a_row(direction: Direction, place: Option<[f32; 3]>) -> ResolvedTheme {
    let patch = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().input(InputPatch::new().step_buttons(StepButtons::Row)))
        // Large enough to tell the two signs apart by their pixels.
        .input(InputRule::new().step_arrow(IconPatch::new().size(24.0)));
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light().with_direction(direction));
    r.input.step_column = place;
    r
}

/// The columns and rows `button` has ink in, against the pixel in its
/// corner.
fn ink(app: &mut App<i32>, button: Rectangle) -> Option<[u32; 4]> {
    let shot = app.window.shot(1.0);
    let window = &app.window;
    let (x0, y0) = (button.x.ceil() as u32, button.y.ceil() as u32);
    let (x1, y1) = (
        (button.x + button.width).floor() as u32,
        (button.y + button.height).floor() as u32,
    );
    let ground = window.pixel(&shot, 1.0, x0 + 4, y0 + 4);
    let inked: Vec<(u32, u32)> = (y0 + 4..y1 - 4)
        .flat_map(|y| (x0 + 4..x1 - 4).map(move |x| (x, y)))
        .filter(|(x, y)| window.pixel(&shot, 1.0, *x, *y) != ground)
        .collect();
    Some([
        inked.iter().map(|at| at.0).min()?,
        inked.iter().map(|at| at.0).max()?,
        inked.iter().map(|at| at.1).min()?,
        inked.iter().map(|at| at.1).max()?,
    ])
}

/// The two touch, the decrease button first in the reading direction, each
/// as large as the theme says and centred in the field's height; a press
/// on each steps its way; the text ends where the row starts. Without the
/// reader they stand one above the other, half as high.
#[test]
fn the_step_buttons_stand_beside_each_other() -> TestResult {
    let [gap, width, height] = PLACE;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = in_a_row(direction, Some(PLACE));
        let mut app = App::new(&r, 5, 0..=100, |field| field.width(140.0))?;
        let field = app.bounds();
        let [up, down] = app.arrows();
        for button in [up, down] {
            assert_eq!(button.size(), Size::new(width, height), "{direction:?}");
            assert_eq!(button.center_y(), field.center_y(), "{direction:?}");
        }
        let text = Layout::new(&app.window.node)
            .children()
            .next()
            .and_then(|field| field.children().next())
            .ok_or("no text")?
            .bounds();
        if direction == Direction::Rtl {
            assert_eq!([up.x, down.x], [gap, gap + width]);
            assert!(text.x >= down.x + width, "{text:?}");
        } else {
            let end = field.width - gap;
            assert_eq!([down.x, up.x], [end - width - width, end - width]);
            assert!(text.x + text.width <= down.x, "{text:?}");
        }
        for (button, now) in [(up, 6), (down, 5)] {
            let _ = app.event(press(), over(button))?;
            let _ = app.event(release(), over(button))?;
            assert_eq!(app.value, now, "{direction:?}");
        }
    }
    Ok(())
}

/// A plus and a minus stand on the two, in the middle of each: the plus
/// about as high as wide, the minus flat. kde-breeze's arrows, which would
/// stand there without the signs, are both about half as high as wide.
#[test]
fn a_plus_and_a_minus_stand_on_them() -> TestResult {
    let r = in_a_row(Direction::Ltr, Some(PLACE));
    let mut app = App::new(&r, 5, 0..=100, |field| field.width(140.0))?;
    let _ = app.at(0, NONE)?;
    let [up, down] = app.arrows();
    let plus = ink(&mut app, up).ok_or("no plus")?;
    let minus = ink(&mut app, down).ok_or("no minus")?;
    let size = |[left, right, top, foot]: [u32; 4]| (right - left + 1, foot - top + 1);
    let (wide, high) = size(plus);
    assert!(wide.abs_diff(high) <= 2, "the plus is {wide} x {high}");
    let (wide, high) = size(minus);
    assert!(high * 3 <= wide, "the minus is {wide} x {high}");
    for (button, [left, right, ..]) in [(up, plus), (down, minus)] {
        let middle = (left + right + 1) as f32 / 2.0;
        assert!((middle - button.center_x()).abs() <= 1.0, "{middle}");
    }
    Ok(())
}

/// Where the theme states no place they stand at the field's own padding,
/// as the one column does.
#[test]
fn a_row_with_no_stated_place_stands_at_the_padding() -> TestResult {
    let r = in_a_row(Direction::Ltr, None);
    let mut app = App::new(&r, 5, 0..=100, |field| field.width(140.0))?;
    let width = r.input.step_arrow(WidgetState::NONE).size;
    let end = 140.0 - crate::input_padding(&r)?.right;
    let middle = app.bounds().center_y();
    for (x, now) in [(end - width * 0.5, 6), (end - width * 1.5, 5)] {
        let at = mouse::Cursor::Available(Point::new(x, middle));
        let _ = app.event(press(), at)?;
        let _ = app.event(release(), at)?;
        assert_eq!(app.value, now);
    }
    Ok(())
}

/// A theme that states no arrangement has the column kde-breeze states.
#[test]
fn no_stated_arrangement_is_the_column() -> TestResult {
    let stated = App::new(&kde(), 5, 0..=100, |field| field)?;
    let silent = without(|r| r.input.step_buttons = None);
    let mut silent = App::new(&silent, 5, 0..=100, |field| field)?;
    assert_eq!(silent.arrows(), stated.arrows());
    let mut stated = stated;
    assert!(silent.window.shot(1.0) == stated.window.shot(1.0));
    Ok(())
}

/// iced_aw's number input has its buttons in the same places, in the place
/// the theme states and, where it states none, at the field's own padding,
/// both ways. Without the reader a plus stands over a minus in iced_aw's own
/// place there.
#[cfg(feature = "iced_aw")]
#[test]
fn iced_aw_s_buttons_stand_beside_each_other_too() -> TestResult {
    use iced_aw::widget::NumberInput;

    for direction in [Direction::Ltr, Direction::Rtl] {
        for place in [Some(PLACE), None] {
            let what = format!("{direction:?}, {place:?}");
            let r = in_a_row(direction, place);
            let padding = crate::input_padding(&r)?;
            let (gap, width) = match place {
                Some([gap, width, _]) => (gap, width),
                None => (
                    if direction == Direction::Rtl {
                        padding.left
                    } else {
                        padding.right
                    },
                    r.input.step_arrow(WidgetState::NONE).size,
                ),
            };
            let input = NumberInput::new(&5_i32, 0..=10, |_| ())
                .padding(8.0)
                .width(140.0);
            let mut window = Window::new(crate::widgets::number_arrows(&r, input)?, SIZE)?;
            let whole = Layout::new(&window.node);
            let field = whole.children().next().ok_or("no field")?.bounds();
            let steps = whole.children().nth(1).ok_or("no buttons")?;
            let at: Vec<Rectangle> = steps.children().map(|button| button.bounds()).collect();
            assert_eq!(at.len(), 2, "{what}");
            let xs = if direction == Direction::Rtl {
                let start = field.x + gap;
                [start, start + width]
            } else {
                let end = field.x + field.width - gap;
                [end - width, end - width - width]
            };
            for (button, x) in at.into_iter().zip(xs) {
                assert!(
                    (button.x - x).abs() < 0.01
                        && (button.width - width).abs() < 0.01
                        && (button.center_y() - field.center_y()).abs() < 0.01,
                    "{what}: {button:?} in {field:?}, not at {x}, {width} wide"
                );
                let pressed = window.event(press(), over(button));
                assert_eq!(pressed.published, 1, "{what}");
                let _ = window.event(release(), over(button));
            }
        }
    }
    Ok(())
}
