//! The number field under `input.interaction` `GtkEntry`, GTK's spin button
//! (gnome-rows.md GN-89.27 to GN-89.31).

use native_theme::InputInteraction;

use super::*;

/// kde-breeze, whose step column has a place for each button and whose
/// wheel steps, with GTK's interaction.
fn gtk() -> ResolvedTheme {
    let mut r = kde();
    r.input.interaction = Some(InputInteraction::GtkEntry);
    r
}

/// Reads where the one text input has its caret, `None` while it has a
/// selection.
#[derive(Default)]
struct Caret(Option<usize>);

impl Operation for Caret {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _: Option<&widget::Id>, _: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(place) = state.downcast_ref::<crate::widgets::text_field::CaretPlace>() {
            self.0 = match place.now {
                cursor::State::Index(at) => Some(at),
                cursor::State::Selection { .. } => None,
            };
        }
    }
}

fn caret(app: &mut App<i32>) -> Option<usize> {
    let mut caret = Caret::default();
    app.window.operate(&mut caret);
    caret.0
}

/// What is done to a field.
type Act = fn(&mut App<i32>) -> TestResult;

/// A press of `button` on the up arrow and its release over `to`, or over
/// the arrow.
fn click_up(
    app: &mut App<i32>,
    button: mouse::Button,
    to: Option<mouse::Cursor>,
) -> Result<[i32; 2], Box<dyn std::error::Error>> {
    let [up, _] = app.arrows();
    let on = over(up);
    let pressed = app.event(Event::Mouse(mouse::Event::ButtonPressed(button)), on)?;
    assert!(pressed.captured, "{button:?}: the press is the arrow's");
    let at_press = app.value;
    let release = Event::Mouse(mouse::Event::ButtonReleased(button));
    let _ = app.event(release, to.unwrap_or(on))?;
    Ok([at_press, app.value])
}

/// After every step, by a key, an arrow or a notch of the wheel, nothing is
/// selected and the caret stands before the number, entered by Tab, all of it
/// selected, or with the caret at its end (GN-89.27). Without it the
/// selection or the caret would stay, and an arrow's focus would put the
/// caret at the end; under `QLineEdit` the step selects the number.
#[test]
fn after_a_step_the_caret_stands_before_the_number() -> TestResult {
    let steps: [(&str, Act); 5] = [
        ("Up", |app| app.key(Named::ArrowUp).map(|_| ())),
        ("Page Up", |app| app.key(Named::PageUp).map(|_| ())),
        ("the arrow", |app| {
            click_up(app, mouse::Button::Left, None).map(|_| ())
        }),
        ("the middle button", |app| {
            click_up(app, mouse::Button::Middle, None).map(|_| ())
        }),
        ("a notch", |app| app.parts(120.0).map(|_| ())),
    ];
    for (what, step) in steps {
        for by_tab in [true, false] {
            let what = format!("{what}, by Tab: {by_tab}");
            let mut app = App::new(&gtk(), 50, 0..=100, |field| field)?;
            app.window.operate_chained(focusable::focus_next::<()>());
            assert!(app.shown().1, "{what}: Tab selects the number");
            if !by_tab {
                let _ = app.key(Named::End)?;
                assert_eq!(caret(&mut app), Some(2), "{what}: precondition");
            }
            step(&mut app)?;
            assert_ne!(app.value, 50, "{what}: it steps");
            assert_eq!(caret(&mut app), Some(0), "{what}");
        }
        let mut app = App::new(&kde(), 50, 0..=100, |field| field)?;
        app.window.focus(ID);
        if what != "the middle button" && what != "a notch" {
            step(&mut app)?;
            assert!(app.shown().1, "{what}: Qt's selects it");
        }
    }
    Ok(())
}

/// Control with Page Up and Page Down goes to the range's largest and
/// smallest number and is used up; Control with Up, and each of Shift, Alt
/// and Super with the four, steps nothing and goes on (GN-89.28). Without it
/// Control with a page key would go on. Under `QLineEdit` it steps by ten.
#[test]
fn control_and_a_page_key_go_to_the_ends() -> TestResult {
    let control = Modifiers::COMMAND;
    for (r, named, modifiers, value) in [
        (gtk(), Named::PageUp, control, 90),
        (gtk(), Named::PageDown, control, 10),
        (gtk(), Named::ArrowUp, control, 50),
        (gtk(), Named::ArrowDown, control, 50),
        (gtk(), Named::PageUp, Modifiers::SHIFT, 50),
        (gtk(), Named::PageDown, Modifiers::ALT, 50),
        (gtk(), Named::PageUp, control | Modifiers::SHIFT, 50),
        (kde(), Named::PageUp, control, 60),
    ] {
        let what = format!("{:?}, {named:?}, {modifiers:?}", r.input.interaction);
        let mut app = App::new(&r, 50, 10..=90, |field| field)?;
        app.window.focus(ID);
        let pressed = held_key(Key::Named(named), None, false, modifiers);
        let pressed = app.event(pressed, NONE)?;
        assert_eq!(app.value, value, "{what}");
        assert_eq!(pressed.captured, value != 50, "{what}: whose the key is");
    }
    Ok(())
}

/// The middle button on an arrow steps ten at the press, the secondary one
/// goes to the range's end at its release over the arrow, and the primary
/// steps one with Control too (GN-89.28). Without it the two other buttons
/// would do nothing, as under `QLineEdit` they still do.
#[test]
fn the_other_buttons_step_ten_and_go_to_the_end() -> TestResult {
    let away = mouse::Cursor::Available(Point::new(2.0, 2.0));
    for (button, to, values) in [
        (mouse::Button::Middle, None, [60, 60]),
        (mouse::Button::Right, None, [50, 90]),
        (mouse::Button::Right, Some(away), [50, 50]),
        (mouse::Button::Left, None, [51, 51]),
    ] {
        let mut app = App::new(&gtk(), 50, 10..=90, |field| field)?;
        app.ctrl(true)?;
        let got = click_up(&mut app, button, to)?;
        assert_eq!(got, values, "{button:?}, let go at {to:?}");
    }
    for button in [mouse::Button::Middle, mouse::Button::Right] {
        let mut app = App::new(&kde(), 50, 10..=90, |field| field)?;
        let [up, _] = app.arrows();
        for event in [
            mouse::Event::ButtonPressed(button),
            mouse::Event::ButtonReleased(button),
        ] {
            let _ = app.event(Event::Mouse(event), over(up))?;
        }
        assert_eq!(app.value, 50, "Qt's {button:?}");
    }
    Ok(())
}

/// The middle and the secondary button on an arrow give the focus under
/// `window_scale` alone, which takes it from another field: iced's own give
/// it up at the primary button's press only, and both would take the keys.
#[test]
fn the_other_buttons_focus_only_under_window_scale() -> TestResult {
    for button in [mouse::Button::Middle, mouse::Button::Right] {
        let mut app = App::new(&gtk(), 50, 10..=90, |field| field)?;
        let _ = click_up(&mut app, button, None)?;
        assert_ne!(app.value, 50, "{button:?}: it steps");
        assert!(!app.focused(), "{button:?}: without window_scale");
        let mut app = App::scaled(&gtk(), 50, 10..=90, |field| field)?;
        let _ = click_up(&mut app, button, None)?;
        assert!(app.focused(), "{button:?}: under window_scale");
    }
    Ok(())
}

/// What is typed is sent only as it is taken, at Return, as the focus leaves
/// and at a step, which goes on from it (GN-89.29): the number the text
/// begins with, blanks before it skipped, else zero, brought into the range,
/// the caret before it (GN-89.30). Read as WinUI's the number before, 42 or
/// -42, would come back for a text that is none; checked as where no
/// interaction is stated, each number would be sent as it is typed and the
/// letter refused.
#[test]
fn what_is_typed_is_read_as_it_is_taken() -> TestResult {
    let enter: Act = |app| {
        let enter = app.key(Named::Enter)?;
        assert!(!enter.captured, "Return goes on");
        Ok(())
    };
    let leave: Act = |app| {
        app.window.operate(&mut focusable::unfocus::<()>());
        app.at(0, NONE).map(|_| ())
    };
    let up: Act = |app| app.key(Named::ArrowUp).map(|_| ());
    let arrow: Act = |app| click_up(app, mouse::Button::Left, None).map(|_| ());
    let down: Act = |app| app.key(Named::ArrowDown).map(|_| ());
    for (typed, value, range, [read, above, below]) in [
        ("27", 42, -50..=50, [27, 28, 26]),
        ("", 42, -50..=50, [0, 1, -1]),
        ("", 42, 10..=50, [10, 11, 10]),
        ("", -42, -50..=-10, [-10, -10, -11]),
        ("", 42, 0..=100, [0, 1, 0]),
        ("x", 42, -50..=50, [0, 1, -1]),
        ("x", 42, 10..=50, [10, 11, 10]),
        ("x", -42, -50..=-10, [-10, -10, -11]),
        ("427x", 42, -50..=1000, [427, 428, 426]),
        ("427x9", 42, -50..=1000, [427, 428, 426]),
        ("x7", 42, -50..=1000, [0, 1, -1]),
        ("-", 42, -50..=1000, [0, 1, -1]),
        (" 7", 42, -50..=1000, [7, 8, 6]),
    ] {
        for (by, take, want) in [
            ("Return", enter, read),
            ("the focus gone", leave, read),
            ("Up", up, above),
            ("the arrow", arrow, above),
            ("Down", down, below),
        ] {
            let what = format!("{typed:?} on {range:?}, {by}");
            let mut app = App::new(&gtk(), value, range.clone(), |field| field)?;
            app.cleared()?;
            app.typed(typed)?;
            assert_eq!(app.shown().0, typed, "{what}: it stands");
            assert!(app.sent().is_empty(), "{what}: not sent as it is typed");
            take(&mut app)?;
            assert_eq!(app.value, want, "{what}");
            assert_eq!(app.shown().0, want.to_string(), "{what}: shown");
            if by != "the focus gone" {
                assert_eq!(caret(&mut app), Some(0), "{what}: the caret");
            }
        }
    }
    let mut app = App::new(&kde(), 20, 10..=90, |field| field)?;
    app.cleared()?;
    app.typed("42")?;
    assert_eq!(app.sent(), [42], "Qt's sends it as it is typed");
    Ok(())
}

/// Tab into the field selects the number and a press places the caret,
/// selecting nothing (GN-89.29). Without it Tab would leave the caret at the
/// end.
#[test]
fn tab_selects_the_number_and_a_press_does_not() -> TestResult {
    let mut app = App::new(&gtk(), 42, 0..=100, |field| field)?;
    app.window.operate_chained(focusable::focus_next::<()>());
    assert_eq!(app.shown(), ("42".into(), true), "Tab");
    let mut app = App::new(&gtk(), 42, 0..=100, |field| field)?;
    let _ = app.event(press(), mouse::Cursor::Available(Point::new(12.0, 16.0)))?;
    assert!(app.focused(), "the press gives the focus");
    assert!(!app.shown().1, "and selects nothing");
    Ok(())
}
