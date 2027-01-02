//! WinUI's and AppKit's push buttons, `button.interaction` `WinUiButton` and
//! `NsButton`, and `button.takes_tab`.

use native_theme::ButtonInteraction;

use super::*;

/// kde-breeze with the buttons of `interaction`.
fn with(interaction: ButtonInteraction) -> ResolvedTheme {
    let mut r = kde();
    r.button.interaction = Some(interaction);
    r
}

/// An enabled button of `r`, the focus brought by Tab.
fn tabbed_to(r: &ResolvedTheme) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let mut window = Window::new(framed(labelled(r, ButtonKind::Plain, true)?), SIZE)?;
    window.operate_chained(focusable::focus_next());
    Ok(window)
}

/// Under `WinUiButton` Space and Enter hold the focused button and click at
/// the key's release, a repeat doing nothing; another key pressed meanwhile
/// lets it go, so that the release clicks nothing, and goes on. As GTK's the
/// click would come at the press; as Qt's, Enter would click at its press
/// and the other key change nothing.
#[test]
fn winuis_keys_click_at_their_release() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let r = with(ButtonInteraction::WinUiButton);
    for key in [key::Named::Space, key::Named::Enter] {
        let mut window = tabbed_to(&r)?;
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{key:?}: Tab");
        for repeat in [false, true] {
            let pressed = window.event(key_press(key, repeat), none);
            assert_eq!(pressed.published, 0, "{key:?}, repeat {repeat}");
            assert!(pressed.captured, "{key:?}, repeat {repeat}");
        }
        let released = window.event(key_release(key), none);
        assert_eq!(released.published, 1, "{key:?} released");

        let _ = window.event(key_press(key, false), none);
        let other = window.event(key_press(key::Named::ArrowDown, false), none);
        assert!(!other.captured, "{key:?}: the other key goes on");
        let released = window.event(key_release(key), none);
        assert_eq!(released.published, 0, "{key:?}: let go by the other key");
    }
    Ok(())
}

/// A left press gives the focus under `WinUiButton` and none under
/// `NsButton`; either clicks at the release over it. Under `NsButton` Tab
/// still focuses it.
#[test]
fn the_press_focuses_winuis_and_never_appkits() -> TestResult {
    for (interaction, focuses) in [
        (ButtonInteraction::WinUiButton, true),
        (ButtonInteraction::NsButton, false),
    ] {
        let r = with(interaction);
        let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
        let over = mouse::Cursor::Available(bounds(&window).ok_or("no button")?.center());
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        let pressed = window.event(press, over).published;
        assert_eq!(pressed, 0, "{interaction:?}: pressed");
        let released = window.event(release, over).published;
        assert_eq!(released, 1, "{interaction:?}: released");
        assert_eq!(window.holds_focus(), focuses, "{interaction:?}: the focus");
        let mut tabbed = tabbed_to(&r)?;
        assert!(tabbed.holds_focus(), "{interaction:?}: Tab");
    }
    Ok(())
}

/// Where the theme states `button.takes_tab` `false` Tab passes the button
/// by under every interaction; a press still focuses it where the
/// interaction has it so, and Tab then leaves it. Unread, Tab would reach
/// it; unreported while it is focused, it would keep the focus.
#[test]
fn tab_passes_a_button_by_where_the_theme_says_so() -> TestResult {
    for (interaction, focuses) in [
        (ButtonInteraction::QAbstractButton, true),
        (ButtonInteraction::GtkButton, true),
        (ButtonInteraction::WinUiButton, true),
        (ButtonInteraction::NsButton, false),
    ] {
        let mut r = with(interaction);
        for (takes, reached) in [(None, true), (Some(true), true), (Some(false), false)] {
            r.button.takes_tab = takes;
            let mut window = tabbed_to(&r)?;
            assert_eq!(window.holds_focus(), reached, "{interaction:?}, {takes:?}");
        }
        let mut window = tabbed_to(&r)?;
        let over = mouse::Cursor::Available(bounds(&window).ok_or("no button")?.center());
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let _ = window.event(press, over);
        assert_eq!(window.holds_focus(), focuses, "{interaction:?}: pressed");
        window.operate_chained(focusable::focus_next());
        assert!(!window.holds_focus(), "{interaction:?}: Tab from it");
    }
    Ok(())
}
