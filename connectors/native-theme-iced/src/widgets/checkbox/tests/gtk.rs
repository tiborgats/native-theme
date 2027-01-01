//! GTK's check box, radio buttons and switch, `button.interaction`
//! `GtkButton` (gnome-rows.md GN-89.25, GN-89.26).

use native_theme::ButtonInteraction;

use super::*;
use crate::widgets::radio_group;

const LEFT: mouse::Button = mouse::Button::Left;

/// kde-breeze with GTK's buttons.
fn gtk() -> ResolvedTheme {
    let mut r = kde();
    r.button.interaction = Some(ButtonInteraction::GtkButton);
    r
}

fn press(button: mouse::Button) -> Event {
    Event::Mouse(mouse::Event::ButtonPressed(button))
}

fn release(button: mouse::Button) -> Event {
    Event::Mouse(mouse::Event::ButtonReleased(button))
}

/// Brings the pointer to `at`.
fn move_to(window: &mut Window<'_>, at: Point) {
    let moved = Event::Mouse(mouse::Event::CursorMoved { position: at });
    let _ = window.event(moved, mouse::Cursor::Available(at));
}

/// What builds a control of a theme.
type Make = fn(&ResolvedTheme) -> Mapped<El<'static>>;

/// Where the pointer goes with a switch pressed: nowhere; to the other half,
/// `-1` the off half and `1` the on half; there and back; so many pixels to
/// the side; or 60 pixels below.
enum Way {
    Stays,
    To(f32),
    ThereAndBack,
    Past(f32),
    Below,
}

/// Space and Return toggle the focused check box, radio button and switch at
/// the key's press, and the release does nothing (GN-89.26); on the chosen
/// radio button they are taken and do nothing. As iced's own the three would
/// take no key; as Qt's, Space would act at its release and Return go on.
/// Under `QAbstractButton` they still do so.
#[test]
fn the_keys_toggle_at_their_press() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let widgets: [(&str, Make, usize); 4] = [
        (
            "the check box",
            |r| control(r, Control::Checkbox, false, 1.0),
            1,
        ),
        (
            "the radio button",
            |r| control(r, Control::Radio, false, 1.0),
            1,
        ),
        (
            "the chosen radio button",
            |r| control(r, Control::Radio, true, 1.0),
            0,
        ),
        ("the switch", |r| switch(r, false), 1),
    ];
    for (what, make, acts) in widgets {
        for key in [key::Named::Space, key::Named::Enter] {
            let mut window = Window::new(make(&gtk())?, SIZE)?;
            window.operate_chained(focusable::focus_next());
            assert!(window.holds_focus(), "{what}: Tab reaches it");
            let pressed = window.event(key_press(key, false), none);
            assert_eq!(pressed.published, acts, "{what}: {key:?} pressed");
            assert!(pressed.captured, "{what}: {key:?} is used up");
            let repeated = window.event(key_press(key, true), none).published;
            assert_eq!(repeated, 0, "{what}: {key:?} repeated");
            let released = window.event(key_release(key), none).published;
            assert_eq!(released, 0, "{what}: {key:?} released");
        }
        let mut window = Window::new(make(&kde())?, SIZE)?;
        window.operate_chained(focusable::focus_next());
        let space = window.event(key_press(key::Named::Space, false), none);
        assert_eq!(space.published, 0, "{what}: Qt's Space waits");
        let released = window.event(key_release(key::Named::Space), none);
        assert_eq!(released.published, 1, "{what}: Qt's Space released");
        let enter = window.event(key_press(key::Named::Enter, false), none);
        assert!(!enter.captured, "{what}: Qt's Enter goes on");
    }
    Ok(())
}

/// The pointer acts at its release over the control, dragged off and back
/// too, and not let go outside; the press gives the focus to the check box
/// and the radio button; the other buttons do nothing (GN-89.25). As iced's
/// own each would toggle at the press, with no focus.
#[test]
fn a_click_acts_at_the_release() -> TestResult {
    let r = gtk();
    let out = Point::new(1.0, 1.0);
    for which in [Control::Checkbox, Control::Radio] {
        for (button, back, acts) in [
            (LEFT, true, 1),
            (LEFT, false, 0),
            (mouse::Button::Right, true, 0),
            (mouse::Button::Middle, true, 0),
        ] {
            let what = format!("{which:?}, {button:?}, back: {back}");
            let mut window = Window::new(control(&r, which, false, 1.0)?, SIZE)?;
            let (_, b, _) = placed(&window).ok_or("no control")?;
            let on = mouse::Cursor::Available(b.center());
            assert_eq!(window.event(press(button), on).published, 0, "{what}");
            assert_eq!(window.holds_focus(), button == LEFT, "{what}: the focus");
            move_to(&mut window, out);
            let at = if back { b.center() } else { out };
            let at = mouse::Cursor::Available(at);
            assert_eq!(window.event(release(button), at).published, acts, "{what}");
        }
    }
    Ok(())
}

/// A press on the switch gives no focus and a click toggles it at the
/// release. Dragged to its other half, or 90 px past its end, it stands as
/// the half says it is let go on, right on and left off, so that back where
/// it was pressed it stays; 60 px below nothing changes (GN-89.25). From
/// right to left the halves trade places. As iced's own it would toggle at
/// every press. Under `QAbstractButton` it still does, with the focus.
#[test]
fn a_switch_is_clicked_and_dragged() -> TestResult {
    let (in_left, in_right) = (-1.0, 1.0);
    // Where it is pressed and where the pointer goes, in quarters of the
    // width from the middle; whether it was on; whether it changes.
    let cases = [
        ("a click left, off", in_left, Way::Stays, false, true),
        ("a click left, on", in_left, Way::Stays, true, true),
        ("a click right, on", in_right, Way::Stays, true, true),
        ("to the right, off", in_left, Way::To(in_right), false, true),
        ("to the right, on", in_left, Way::To(in_right), true, false),
        ("to the left, on", in_right, Way::To(in_left), true, true),
        ("to the left, off", in_right, Way::To(in_left), false, false),
        ("there and back", in_left, Way::ThereAndBack, false, false),
        ("90 right, off", in_left, Way::Past(90.0), false, true),
        ("90 left, on", in_left, Way::Past(-90.0), true, true),
        ("90 left, off", in_left, Way::Past(-90.0), false, false),
        ("60 below, off", in_left, Way::Below, false, false),
        ("60 below, on", in_left, Way::Below, true, false),
    ];
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        r.button.interaction = Some(ButtonInteraction::GtkButton);
        // The sides from right to left are the other way round.
        let side = if direction == Direction::Rtl {
            -1.0
        } else {
            1.0
        };
        for (what, from, way, on, changes) in &cases {
            let what = format!("{what}, {direction:?}");
            let mut window = Window::new(switch(&r, *on)?, SIZE)?;
            let b = bounds(&window).ok_or("no switch")?;
            let at = |quarters: f32| {
                Point::new(b.center_x() + side * quarters * b.width / 4.0, b.center_y())
            };
            let start = at(*from);
            let pressed = window.event(press(LEFT), mouse::Cursor::Available(start));
            assert_eq!(pressed.published, 0, "{what}: at the press");
            assert!(!window.holds_focus(), "{what}: no focus");
            let end = match way {
                Way::Stays => start,
                Way::To(to) => at(*to),
                Way::ThereAndBack => {
                    move_to(&mut window, at(in_right));
                    start
                }
                Way::Past(by) => Point::new(start.x + side * by, start.y),
                Way::Below => Point::new(start.x, start.y + 60.0),
            };
            move_to(&mut window, end);
            let released = window.event(release(LEFT), mouse::Cursor::Available(end));
            assert_eq!(released.published, usize::from(*changes), "{what}");
            assert!(released.captured, "{what}: the release is the switch's");
        }
    }
    let mut window = Window::new(switch(&kde(), false)?, SIZE)?;
    let on = mouse::Cursor::Available(bounds(&window).ok_or("no switch")?.center());
    assert_eq!(window.event(press(LEFT), on).published, 1, "Qt's press");
    assert!(window.holds_focus(), "Qt's press gives the focus");
    Ok(())
}

/// A press on the switch whose release never came to it, as an overlay had
/// it, is over at the next press elsewhere and as the window loses the focus:
/// let go past the switch's right edge, that later press changes nothing.
/// Did it live on, it would be a drag to the on half.
#[test]
fn a_switch_forgets_a_press_whose_release_went_elsewhere() -> TestResult {
    use iced_core::window;
    for window_left in [false, true] {
        let mut window = Window::new(switch(&gtk(), false)?, SIZE)?;
        let b = bounds(&window).ok_or("no switch")?;
        let on = Point::new(b.x + b.width / 4.0, b.center_y());
        let past = Point::new(b.x + b.width + 10.0, b.center_y());
        let _ = window.event(press(LEFT), mouse::Cursor::Available(on));
        let ends = if window_left {
            Event::Window(window::Event::Unfocused)
        } else {
            press(LEFT)
        };
        move_to(&mut window, past);
        let _ = window.event(ends, mouse::Cursor::Available(past));
        let released = window.event(release(LEFT), mouse::Cursor::Available(past));
        assert_eq!(released.published, 0, "the window left: {window_left}");
        assert!(!released.captured, "the window left: {window_left}");
    }
    Ok(())
}

/// A switch of GTK's held by the pointer is drawn as `switch.track(PRESSED)`
/// states it. Without the press kept it would be drawn hovered.
#[test]
fn a_switch_held_is_drawn_pressed() -> TestResult {
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    let pressed = native_theme::PartPatch::new().fill(Paint::Solid(red));
    let patch = native_theme::ThemePatch::new().switch(
        native_theme::SwitchRule::new()
            .states(WidgetState::PRESSED)
            .track(pressed),
    );
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    r.button.interaction = Some(ButtonInteraction::GtkButton);
    let mut window = Window::new(switch(&r, false)?, SIZE)?;
    let b = bounds(&window).ok_or("no switch")?;
    let at = mouse::Cursor::Available(b.center());
    let reds = |window: &mut Window<'_>| {
        let shot = window.shot_under(1.0, at);
        count_in(window, &shot, 0..SIZE.width as u32, to_color(red))
    };
    assert_eq!(reds(&mut window), 0, "hovered");
    let _ = window.event(press(LEFT), at);
    assert!(reds(&mut window) > 0, "held");
    Ok(())
}

/// Three radio buttons of a [`radio_group`], the second disabled where
/// `gap`, and the focus on the one at `focused`.
fn group(
    r: &ResolvedTheme,
    chosen: usize,
    gap: bool,
    focused: &'static str,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let mut column = iced_widget::Column::new();
    for (i, id) in ["first", "second", "third"].into_iter().enumerate() {
        let message = (!gap || i != 1).then_some(());
        let radio = Radio::new(r, iced_widget::text(id).size(14.0), i == chosen)?
            .on_press_maybe(message)
            .id(id);
        column = column.push(Element::from(radio));
    }
    let mut window = Window::new(radio_group(r, column), Size::new(240.0, 160.0))?;
    window.focus(focused);
    Ok(window)
}

/// In a [`radio_group`] the arrows move the focus and choose (GN-89.26): Down
/// and Right to the next button, Up and Left to the one before, Right and
/// Left the other way round from right to left; a disabled button is passed
/// over, the chosen one takes the focus and says nothing, and at an end, with
/// a modifier held or under `QAbstractButton` the key goes on. Without the
/// group every arrow would go on.
#[test]
fn the_arrows_go_through_a_radio_group() -> TestResult {
    use key::Named::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
    let rtl = || {
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
        r.button.interaction = Some(ButtonInteraction::GtkButton);
        r
    };
    let none = keyboard::Modifiers::empty();
    let shift = keyboard::Modifiers::SHIFT;
    let cases = [
        (gtk(), 0, false, "first", ArrowDown, none, "second", 1),
        (gtk(), 0, false, "first", ArrowRight, none, "second", 1),
        (gtk(), 2, false, "third", ArrowUp, none, "second", 1),
        (gtk(), 2, false, "third", ArrowLeft, none, "second", 1),
        (gtk(), 0, true, "first", ArrowDown, none, "third", 1),
        (gtk(), 1, false, "first", ArrowDown, none, "second", 0),
        (gtk(), 2, false, "third", ArrowDown, none, "third", 0),
        (gtk(), 0, false, "first", ArrowUp, none, "first", 0),
        (gtk(), 0, false, "first", ArrowDown, shift, "first", 0),
        (rtl(), 0, false, "first", ArrowLeft, none, "second", 1),
        (rtl(), 2, false, "third", ArrowRight, none, "second", 1),
        (kde(), 0, false, "first", ArrowDown, none, "first", 0),
    ];
    for (r, chosen, gap, from, key, modifiers, to, sent) in cases {
        let what = format!(
            "{:?}, {:?}, {chosen} chosen, gap {gap}, {key:?} {modifiers:?} on {from}",
            r.button.interaction, r.context.direction
        );
        let mut window = group(&r, chosen, gap, from)?;
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key),
            modified_key: keyboard::Key::Named(key),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        });
        let pressed = window.event(event, mouse::Cursor::Unavailable);
        assert_eq!(window.focused(), Some(widget::Id::new(to)), "{what}");
        assert_eq!(pressed.published, sent, "{what}");
        assert_eq!(pressed.captured, from != to, "{what}: whose the key is");
    }
    Ok(())
}
