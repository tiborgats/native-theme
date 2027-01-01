//! GTK's slider, `slider.interaction` `GtkScale`, row by row of
//! gnome-rows.md GN-93.1 to GN-93.3: a range of 0 to 100 at 50, its step 1
//! and its page 10 as GTK makes them, unless a test says otherwise. Along
//! [`WIDE`] and [`TALL`] a step is 2 px, the middle 110 from the start.

use iced_core::keyboard::key::Named::{
    ArrowDown, ArrowLeft, ArrowRight, ArrowUp, End, Home, PageDown, PageUp,
};
use iced_core::keyboard::{Key, Modifiers};
use iced_core::mouse::Button::{Left, Middle, Right};
use native_theme::SliderInteraction;

use super::*;

/// kde-breeze with GTK's slider, from right to left where `rtl`.
fn gtk(rtl: bool) -> ResolvedTheme {
    let direction = if rtl {
        native_theme::Direction::Rtl
    } else {
        native_theme::Direction::Ltr
    };
    let context = ThemeContext::light().with_direction(direction);
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
    r.slider.interaction = Some(SliderInteraction::GtkScale);
    r
}

/// The slider of `r` at `value`, which `seen` starts at and follows.
fn scale(r: &ResolvedTheme, value: f32, seen: &Rc<Cell<f32>>) -> Mapped<Ours> {
    seen.set(value);
    let seen = Rc::clone(seen);
    Ok(Slider::new(r, 0.0..=100.0, value, move |v| seen.set(v))?.id(ID))
}

/// The press of `key` with `modifiers` held.
fn press(key: Key, modifiers: Modifiers) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        modified_key: key.clone(),
        key,
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    })
}

fn held(modifiers: Modifiers) -> Event {
    Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers))
}

fn wheel(x: f32, y: f32) -> Event {
    Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x, y },
    })
}

fn typed(text: &str) -> Key {
    Key::Character(text.into())
}

/// Presses each key on the focused slider `make` gives, whose value the key
/// leaves at the one written, `None` where it is not the slider's and goes
/// on.
fn keys(
    make: impl Fn(&Rc<Cell<f32>>) -> Mapped<Ours>,
    size: Size,
    pressed: &[(Key, Modifiers, Option<f32>)],
) -> TestResult {
    for (key, modifiers, want) in pressed {
        let seen = Rc::new(Cell::new(0.0));
        let mut window = Window::new(framed(make(&seen)?), size)?;
        let from = seen.get();
        window.operate_chained(focusable::focus_next());
        let got = window.event(press(key.clone(), *modifiers), mouse::Cursor::Unavailable);
        assert_eq!(got.captured, want.is_some(), "{key:?} with {modifiers:?}");
        assert_eq!(
            seen.get(),
            want.unwrap_or(from),
            "{key:?} with {modifiers:?}"
        );
        assert!(window.holds_focus(), "{key:?} keeps the focus");
    }
    Ok(())
}

/// GN-93.1, from left to right: each key alone, with Ctrl, by the page in
/// place of the step and the page keys by the side, and with Shift, nothing
/// but the `+` typed with it. As iced's own, or with the arrows alone, most of
/// them would go on.
#[test]
fn the_keys_go_by_step_page_and_ends() -> TestResult {
    let (none, ctrl, shift) = (Modifiers::empty(), Modifiers::CTRL, Modifiers::SHIFT);
    let r = gtk(false);
    keys(
        |seen| scale(&r, 50.0, seen),
        WIDE,
        &[
            (Key::Named(ArrowRight), none, Some(51.0)),
            (Key::Named(ArrowUp), none, Some(51.0)),
            (typed("+"), none, Some(51.0)),
            (Key::Named(ArrowLeft), none, Some(49.0)),
            (Key::Named(ArrowDown), none, Some(49.0)),
            (typed("-"), none, Some(49.0)),
            (Key::Named(PageUp), none, Some(60.0)),
            (Key::Named(PageDown), none, Some(40.0)),
            (Key::Named(Home), none, Some(0.0)),
            (Key::Named(End), none, Some(100.0)),
            (Key::Named(ArrowRight), ctrl, Some(60.0)),
            (Key::Named(ArrowUp), ctrl, Some(60.0)),
            (typed("+"), ctrl, Some(60.0)),
            (Key::Named(ArrowLeft), ctrl, Some(40.0)),
            (Key::Named(ArrowDown), ctrl, Some(40.0)),
            (typed("-"), ctrl, Some(40.0)),
            (Key::Named(PageUp), ctrl, Some(40.0)),
            (Key::Named(PageDown), ctrl, Some(60.0)),
            (Key::Named(Home), ctrl, None),
            (Key::Named(End), ctrl, None),
            (typed("+"), shift, Some(51.0)),
            (Key::Named(ArrowRight), shift, None),
            (Key::Named(PageUp), shift, None),
            (Key::Named(End), shift, None),
        ],
    )
}

/// GN-93.1, from right to left: Left raises and Right lowers, with Ctrl too,
/// Ctrl with a page key goes to its side, and the other keys stay as they
/// are. Unmirrored each of the first six would go the other way; with all
/// mirrored the last six would.
#[test]
fn from_right_to_left_the_sides_change_over() -> TestResult {
    let (none, ctrl) = (Modifiers::empty(), Modifiers::CTRL);
    let r = gtk(true);
    keys(
        |seen| scale(&r, 50.0, seen),
        WIDE,
        &[
            (Key::Named(ArrowLeft), none, Some(51.0)),
            (Key::Named(ArrowRight), none, Some(49.0)),
            (Key::Named(ArrowLeft), ctrl, Some(60.0)),
            (Key::Named(ArrowRight), ctrl, Some(40.0)),
            (Key::Named(PageUp), ctrl, Some(60.0)),
            (Key::Named(PageDown), ctrl, Some(40.0)),
            (Key::Named(ArrowUp), none, Some(51.0)),
            (Key::Named(ArrowDown), none, Some(49.0)),
            (Key::Named(PageUp), none, Some(60.0)),
            (Key::Named(PageDown), none, Some(40.0)),
            (Key::Named(Home), none, Some(0.0)),
            (Key::Named(End), none, Some(100.0)),
        ],
    )
}

/// GN-93.1, upright: the least value is at the top, where a press gives it
/// too, so the keys that go up lower the value and those that go down raise
/// it. As iced's vertical slider, its least value at the bottom, each would be
/// the other way round.
#[test]
fn upright_the_least_value_is_at_the_top() -> TestResult {
    let (none, ctrl) = (Modifiers::empty(), Modifiers::CTRL);
    let r = gtk(false);
    keys(
        |seen| Ok(scale(&r, 50.0, seen)?.vertical()),
        TALL,
        &[
            (Key::Named(ArrowUp), none, Some(49.0)),
            (Key::Named(ArrowDown), none, Some(51.0)),
            (Key::Named(ArrowLeft), none, Some(49.0)),
            (Key::Named(ArrowRight), none, Some(51.0)),
            (Key::Named(PageUp), none, Some(40.0)),
            (Key::Named(PageDown), none, Some(60.0)),
            (Key::Named(PageUp), ctrl, Some(40.0)),
            (Key::Named(Home), none, Some(0.0)),
            (Key::Named(End), none, Some(100.0)),
        ],
    )?;
    let seen = Rc::new(Cell::new(0.0));
    let mut window = Window::new(framed(scale(&r, 50.0, &seen)?.vertical()), TALL)?;
    let b = bounds(&window).ok_or("no slider")?;
    let over = mouse::Cursor::Available(b.center());
    let _ = window.event(wheel(0.0, 1.0), over);
    assert_eq!(seen.get(), 40.0, "the wheel up");
    let top = mouse::Cursor::Available(Point::new(b.center_x(), b.y + 30.0));
    let _ = window.event(button(Left, true), top);
    assert!((seen.get() - 10.0).abs() < 0.01, "{}", seen.get());
    Ok(())
}

/// GN-93.1, the ends and the amounts: the value stops at an end, and a key
/// that changes nothing there, or whose amount is 0, is used up all the
/// same; the application's step and page are the amounts, ten steps the page
/// where it sets none. Handed on, the key at the end would move the view
/// round the slider.
#[test]
fn a_key_that_changes_nothing_is_used_up() -> TestResult {
    let none = Modifiers::empty();
    let r = gtk(false);
    keys(
        |seen| Ok(scale(&r, 97.0, seen)?.step(5.0_f32).page_step(20.0_f32)),
        WIDE,
        &[
            (Key::Named(ArrowRight), none, Some(100.0)),
            (Key::Named(PageUp), none, Some(100.0)),
            (Key::Named(ArrowLeft), none, Some(92.0)),
            (Key::Named(PageDown), none, Some(77.0)),
        ],
    )?;
    keys(
        |seen| Ok(scale(&r, 50.0, seen)?.step(2.0_f32)),
        WIDE,
        &[(Key::Named(PageUp), none, Some(70.0))],
    )?;
    keys(
        |seen| scale(&r, 100.0, seen),
        WIDE,
        &[(Key::Named(ArrowRight), none, Some(100.0))],
    )?;
    keys(
        |seen| Ok(scale(&r, 50.0, seen)?.step(0.0_f32)),
        WIDE,
        &[
            (Key::Named(ArrowRight), none, Some(50.0)),
            (Key::Named(PageDown), none, Some(50.0)),
            (Key::Named(End), none, Some(100.0)),
        ],
    )
}

/// GN-93.2: each step of the wheel over the slider moves it by the page, up
/// raising it, from right to left too, whatever is held, with no focus and
/// giving none; at the end of the range it is used up, so a view round the
/// slider stays; the sideways wheel goes on. As iced's own it would move with
/// Ctrl alone, by the step.
#[test]
fn the_wheel_goes_by_the_page() -> TestResult {
    for rtl in [false, true] {
        let r = gtk(rtl);
        let seen = Rc::new(Cell::new(0.0));
        let mut window = Window::new(framed(scale(&r, 50.0, &seen)?), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let over = mouse::Cursor::Available(b.center());
        for (modifiers, y, want) in [
            (Modifiers::empty(), 1.0, 60.0),
            (Modifiers::CTRL, 1.0, 70.0),
            (Modifiers::SHIFT, 1.0, 80.0),
            (Modifiers::empty(), -1.0, 70.0),
            (Modifiers::empty(), 3.0, 100.0),
            (Modifiers::empty(), 1.0, 100.0),
        ] {
            let _ = window.event(held(modifiers), over);
            assert!(window.event(wheel(0.0, y), over).captured);
            assert_eq!(seen.get(), want, "{y} with {modifiers:?}, rtl {rtl}");
        }
        assert!(!window.holds_focus(), "the wheel gives no focus");
        assert!(!window.event(wheel(1.0, 0.0), over).captured);
        assert_eq!(seen.get(), 100.0, "the sideways wheel");
    }
    Ok(())
}

/// GN-93.3: the left button beside the handle puts the handle at the pointer,
/// on no step, and drags it on; on the handle it moves nothing and the drag
/// keeps the pointer's place on it. As iced's own the first would be rounded
/// to 81 and the press on the handle would move it.
#[test]
fn a_press_jumps_and_a_handle_is_held_where_it_was_taken() -> TestResult {
    for rtl in [false, true] {
        let r = gtk(rtl);
        let seen = Rc::new(Cell::new(0.0));
        let mut window = Window::new(framed(scale(&r, 50.0, &seen)?), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let at = |along: f32| {
            let x = if rtl {
                b.x + b.width - along
            } else {
                b.x + along
            };
            mouse::Cursor::Available(Point::new(x, b.center_y()))
        };
        let near = |want: f32, what: &str| {
            let got = seen.get();
            assert!((got - want).abs() < 0.01, "{what}: {got} for {want}");
        };
        let _ = window.event(button(Left, true), at(171.0));
        near(80.5, "the jump");
        let _ = window.event(moved(at(51.0)), at(51.0));
        near(20.5, "the drag");
        let _ = window.event(button(Left, false), at(51.0));
        let _ = window.event(moved(at(110.0)), at(110.0));
        near(20.5, "let go");

        let _ = window.event(button(Left, true), at(56.0));
        near(20.5, "on the handle, 5 beside its middle");
        let _ = window.event(moved(at(76.0)), at(76.0));
        near(30.5, "dragged by 20 px");
    }
    Ok(())
}

/// GN-93.3: a slider of whole numbers takes the nearest one to the pointer,
/// as GTK's rounds to its digits. Cut off, 80.7 would be 80.
#[test]
fn a_press_gives_the_nearest_whole_number() -> TestResult {
    let r = gtk(false);
    let seen = Rc::new(Cell::new(50));
    let into = Rc::clone(&seen);
    let ours = Slider::new(&r, 0..=100, 50_i32, move |v| into.set(v))?;
    let mut window = Window::new(
        iced_widget::container(Element::from(ours))
            .padding(20.0)
            .into(),
        WIDE,
    )?;
    let b = bounds(&window).ok_or("no slider")?;
    let at = mouse::Cursor::Available(Point::new(b.x + 171.4, b.center_y()));
    let _ = window.event(button(Left, true), at);
    assert_eq!(seen.get(), 81);
    Ok(())
}

/// GN-93.3: a press with any of the three buttons, on the handle or beside it,
/// gives the slider the focus, which no key gave. As iced's own none would.
#[test]
fn a_press_of_any_button_gives_the_focus() -> TestResult {
    let r = gtk(false);
    for pressed in [Left, Middle, Right] {
        for along in [110.0, 190.0] {
            let seen = Rc::new(Cell::new(0.0));
            let mut window = Window::new(framed(scale(&r, 50.0, &seen)?), WIDE)?;
            let b = bounds(&window).ok_or("no slider")?;
            let at = mouse::Cursor::Available(Point::new(b.x + along, b.center_y()));
            assert!(window.event(button(pressed, true), at).captured);
            assert!(window.holds_focus(), "{pressed:?} at {along}");
        }
    }
    Ok(())
}

/// GN-93.3: the focus a press gives shows its ring only where a key was
/// pressed last before it: after Tab, the pointer moved to the slider since,
/// and not after a second press, which takes the ring away. Without the rule
/// no press shows one, and one shown stays; were a move the last input, none
/// would show after it.
#[test]
fn a_press_shows_the_ring_where_a_key_was_before_it() -> TestResult {
    let r = gtk(false);
    let seen = Rc::new(Cell::new(0.0));
    let mut window = Window::new(framed(scale(&r, 50.0, &seen)?), WIDE)?;
    let b = bounds(&window).ok_or("no slider")?;
    let at = mouse::Cursor::Available(Point::new(b.x + 110.0, b.center_y()));
    let by_key = |window: &Window<'_>| {
        state_of::<State>(&window.tree).map(|state| (state.focus.field, state.focus.by_key))
    };
    let _ = window.event(button(Left, true), at);
    let _ = window.event(button(Left, false), at);
    assert_eq!(by_key(&window), Some((true, false)), "no key before it");
    let _ = window.event(press(Key::Named(key::Named::Tab), Modifiers::empty()), at);
    let _ = window.event(moved(at), at);
    let _ = window.event(button(Left, true), at);
    let _ = window.event(button(Left, false), at);
    assert_eq!(by_key(&window), Some((true, true)), "a key before it");
    let _ = window.event(button(Left, true), at);
    assert_eq!(by_key(&window), Some((true, false)), "a press before it");
    Ok(())
}

/// GN-93.3: Shift with the left button, and the middle button, beside the
/// handle move the value one page towards the pointer; held with Shift, again
/// after 750 ms and then every 250 ms, up to the range's end and past the
/// pointer, until the release. Without the rule each would put the handle at
/// the pointer, or do nothing.
#[test]
fn a_press_with_shift_goes_by_pages_and_repeats() -> TestResult {
    let r = gtk(false);
    let seen = Rc::new(Cell::new(0.0));
    let mut window = Window::new(framed(scale(&r, 50.0, &seen)?), WIDE)?;
    let b = bounds(&window).ok_or("no slider")?;
    let at = |along: f32| mouse::Cursor::Available(Point::new(b.x + along, b.center_y()));
    let _ = window.event(button(Middle, true), at(20.0));
    let _ = window.event(button(Middle, false), at(20.0));
    assert_eq!(seen.get(), 40.0, "the middle button, towards the start");
    let _ = window.event(button(Middle, true), at(150.0));
    let _ = window.event(button(Middle, false), at(150.0));
    assert_eq!(seen.get(), 50.0, "the middle button, towards the end");

    let _ = window.event(held(Modifiers::SHIFT), at(150.0));
    let before = Instant::now();
    let _ = window.event(button(Left, true), at(150.0));
    assert_eq!(seen.get(), 60.0, "the press's own page");
    let start = match window.frame(before, at(150.0)).asked {
        window::RedrawRequest::At(due) => due - Duration::from_millis(750),
        other => return Err(format!("the first repeat asked {other:?}").into()),
    };
    assert!(before <= start, "the first repeat asked for 750 ms later");
    for (ms, want) in [
        (749, 60.0),
        (750, 70.0),
        (999, 70.0),
        (1000, 80.0),
        (1250, 90.0),
        (1500, 100.0),
        (1750, 100.0),
    ] {
        let _ = window.frame(start + Duration::from_millis(ms), at(150.0));
        assert_eq!(seen.get(), want, "{ms} ms after the press");
    }
    let _ = window.event(button(Left, false), at(150.0));

    let _ = window.event(button(Left, true), at(20.0));
    assert_eq!(seen.get(), 90.0, "towards the start");
    let _ = window.event(button(Left, false), at(20.0));
    let _ = window.frame(start + Duration::from_secs(60), at(20.0));
    assert_eq!(seen.get(), 90.0, "the release ends the repeat");
    Ok(())
}

/// GN-93.3: the right button held beside the handle creeps the value towards
/// the pointer, a twentieth of the step in each frame, and no further than
/// it; the release stops it. Without the rule it would do nothing.
#[test]
fn the_right_button_creeps() -> TestResult {
    let r = gtk(false);
    let seen = Rc::new(Cell::new(0.0));
    let mut window = Window::new(framed(scale(&r, 50.0, &seen)?), WIDE)?;
    let b = bounds(&window).ok_or("no slider")?;
    let at = |along: f32| mouse::Cursor::Available(Point::new(b.x + along, b.center_y()));
    let now = Instant::now();
    let _ = window.event(button(Right, true), at(190.0));
    assert_eq!(seen.get(), 50.0, "the press alone moves nothing");
    for _ in 0..20 {
        let _ = window.frame(now, at(190.0));
    }
    assert!((seen.get() - 51.0).abs() < 0.01, "{}", seen.get());
    for _ in 0..5 {
        let _ = window.frame(now, at(112.0));
    }
    assert!((seen.get() - 51.0).abs() < 0.01, "at the pointer");
    let _ = window.event(button(Right, false), at(190.0));
    let _ = window.frame(now, at(190.0));
    assert!((seen.get() - 51.0).abs() < 0.01, "let go");
    Ok(())
}

/// GN-93.3: a handle held still for 1.2 s goes 13 to 14 px for 60 of the
/// pointer's, one moved before goes them all. Without the wait both would go
/// 60, 30 of the range.
#[test]
fn a_handle_held_still_goes_slower() -> TestResult {
    let r = gtk(false);
    for (waits, least, most) in [(false, 79.9, 80.1), (true, 56.5, 57.0)] {
        let seen = Rc::new(Cell::new(0.0));
        let mut window = Window::new(framed(scale(&r, 50.0, &seen)?), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let at = |along: f32| mouse::Cursor::Available(Point::new(b.x + along, b.center_y()));
        let _ = window.event(button(Left, true), at(110.0));
        let held = Instant::now() + Duration::from_millis(if waits { 1200 } else { 0 });
        let _ = window.frame(held, at(110.0));
        let _ = window.event(moved(at(170.0)), at(170.0));
        let got = seen.get();
        assert!((least..=most).contains(&got), "{got}, held {waits}");
    }
    Ok(())
}
