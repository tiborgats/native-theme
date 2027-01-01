//! GTK's push button, `button.interaction` `GtkButton` (gnome-rows.md
//! GN-89.25, GN-89.26).

use native_theme::ButtonInteraction;

use super::*;

/// kde-breeze with GTK's buttons.
fn gtk() -> ResolvedTheme {
    let mut r = kde();
    r.button.interaction = Some(ButtonInteraction::GtkButton);
    r
}

/// Space and Return click the focused button at the key's press and do
/// nothing at its release (GN-89.26); a repeat is no further press. As iced's
/// own the button would take no focus and no key; as Qt's, Space would click
/// at its release. Under `QAbstractButton` Space still does.
#[test]
fn the_keys_click_at_their_press() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    for (r, key, at_press, at_release) in [
        (gtk(), key::Named::Space, 1, 0),
        (gtk(), key::Named::Enter, 1, 0),
        (kde(), key::Named::Space, 0, 1),
    ] {
        let what = format!("{:?}, {key:?}", r.button.interaction);
        let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
        window.operate_chained(focusable::focus_next());
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{what}: Tab");
        let pressed = window.event(key_press(key, false), none);
        assert_eq!(pressed.published, at_press, "{what}: pressed");
        assert!(pressed.captured, "{what}");
        let repeated = window.event(key_press(key, true), none);
        assert_eq!(repeated.published, 0, "{what}: repeated");
        assert!(repeated.captured, "{what}: the repeat is the button's");
        let released = window.event(key_release(key), none);
        assert_eq!(released.published, at_release, "{what}: released");
    }
    Ok(())
}

/// The pointer's press gives the focus and the release over the button
/// clicks it, dragged off and back too, not let go outside; the other
/// buttons do nothing (GN-89.25). As iced's own the press would give no
/// focus.
#[test]
fn a_click_gives_the_focus_and_acts_at_the_release() -> TestResult {
    let r = gtk();
    let out = mouse::Cursor::Available(Point::new(1.0, 1.0));
    for (button, back, clicks) in [
        (mouse::Button::Left, true, 1),
        (mouse::Button::Left, false, 0),
        (mouse::Button::Right, true, 0),
        (mouse::Button::Middle, true, 0),
    ] {
        let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
        let over = mouse::Cursor::Available(bounds(&window).ok_or("no button")?.center());
        let press = Event::Mouse(mouse::Event::ButtonPressed(button));
        let release = Event::Mouse(mouse::Event::ButtonReleased(button));
        assert_eq!(window.event(press, over).published, 0, "{button:?}");
        let left = button == mouse::Button::Left;
        assert_eq!(window.focused().is_some(), left, "{button:?}: the focus");
        let position = Point::new(1.0, 1.0);
        let moved = Event::Mouse(mouse::Event::CursorMoved { position });
        let _ = window.event(moved, out);
        let at = if back { over } else { out };
        let released = window.event(release, at).published;
        assert_eq!(released, clicks, "{button:?}, back: {back}");
    }
    Ok(())
}

/// An expander's header was not measured: under `GtkButton` it answers as
/// under no interaction, toggling at a left press with no focus and no key.
/// Given GTK's buttons' rule too it would take the focus at Tab.
#[test]
fn an_expanders_header_stays_as_under_no_interaction() -> TestResult {
    let mut window = header_window(expander(&gtk())?, 1.0)?;
    let at = mouse::Cursor::Available(title_bounds(&window).ok_or("no title")?.center());
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    assert_eq!(window.event(press, at).published, 1, "a left press");
    window.operate_chained(focusable::focus_next());
    assert!(!window.holds_focus(), "no Tab stop");
    let none = mouse::Cursor::Unavailable;
    for key in [key::Named::Space, key::Named::Enter] {
        let pressed = window.event(key_press(key, false), none);
        assert_eq!(pressed.published, 0, "{key:?}");
        assert!(!pressed.captured, "{key:?} goes on");
    }
    Ok(())
}
