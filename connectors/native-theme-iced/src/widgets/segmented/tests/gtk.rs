//! GTK's group of toggles, `button.interaction` `GtkButton` (gnome-rows.md
//! GN-89.25, GN-89.26).

use native_theme::ButtonInteraction;

use super::*;
use crate::widgets::drop_down::tests::held_key;

/// kde-breeze in `direction` with GTK's buttons.
fn gtk(direction: Direction) -> ResolvedTheme {
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(direction));
    r.button.interaction = Some(ButtonInteraction::GtkButton);
    r
}

/// Which segment holds the focus.
fn focused(window: &Window<'_>) -> Option<usize> {
    // A container has its content's tree.
    state_of::<State>(&window.tree)?
        .focus
        .iter()
        .position(|focus| focus.field)
}

/// A press of `named` with `modifiers`: whether it is captured.
fn pressed(
    window: &mut Window<'_>,
    named: key::Named,
    modifiers: keyboard::Modifiers,
    repeat: bool,
) -> bool {
    let event = held_key(keyboard::Key::Named(named), None, repeat, modifiers);
    send(window, event, mouse::Cursor::Unavailable)
}

/// Right and Left move the focus alone, to the segment beside it on the
/// screen, and at an end or with a modifier go on; Space and Return then
/// choose at the key's press, the release doing nothing, and on the chosen
/// segment they are taken and choose nothing (GN-89.26). As Qt's the arrows
/// would go on and Space would choose at its release.
#[test]
fn the_arrows_move_and_space_chooses_at_its_press() -> TestResult {
    let none = keyboard::Modifiers::empty();
    for (direction, on, back) in [
        (
            Direction::Ltr,
            key::Named::ArrowRight,
            key::Named::ArrowLeft,
        ),
        (
            Direction::Rtl,
            key::Named::ArrowLeft,
            key::Named::ArrowRight,
        ),
    ] {
        let (mut window, chosen) = window_of(&gtk(direction), 0, true)?;
        window.focus(ID);
        assert_eq!(focused(&window), Some(0), "{direction:?}: precondition");
        assert!(
            !pressed(&mut window, back, none, false),
            "{direction:?}: the end"
        );
        let shift = keyboard::Modifiers::SHIFT;
        assert!(
            !pressed(&mut window, on, shift, false),
            "{direction:?}: Shift"
        );
        assert_eq!(focused(&window), Some(0), "{direction:?}");
        assert!(pressed(&mut window, key::Named::Space, none, false));
        assert!(chosen.borrow().is_empty(), "{direction:?}: the chosen one");
        assert!(pressed(&mut window, on, none, false));
        assert_eq!(focused(&window), Some(1), "{direction:?}");
        assert!(chosen.borrow().is_empty(), "{direction:?}: the focus alone");
        assert!(pressed(&mut window, key::Named::Space, none, false));
        assert_eq!(*chosen.borrow(), vec![1], "{direction:?}: Space");
        assert!(pressed(&mut window, key::Named::Space, none, true));
        let _ = send(&mut window, space_released(), mouse::Cursor::Unavailable);
        assert_eq!(*chosen.borrow(), vec![1], "{direction:?}: once");
        assert!(pressed(&mut window, on, none, false));
        assert!(pressed(&mut window, key::Named::Enter, none, false));
        assert_eq!(*chosen.borrow(), vec![1, 2], "{direction:?}: Return");
        assert!(
            !pressed(&mut window, on, none, false),
            "{direction:?}: the end"
        );
        assert!(pressed(&mut window, back, none, false));
        assert_eq!(focused(&window), Some(1), "{direction:?}: back");
    }
    Ok(())
}

/// A press gives the focus and the release over the same segment chooses
/// it, over another one nothing (GN-89.25). Under no interaction the press
/// would choose, with no focus.
#[test]
fn a_segment_is_chosen_at_the_release_over_it() -> TestResult {
    let (mut window, chosen) = window_of(&gtk(Direction::Ltr), 0, true)?;
    let boxes = segments(&window);
    let at = |i: usize| -> Result<mouse::Cursor, &'static str> {
        let segment = boxes.get(i).ok_or("no segment")?;
        Ok(mouse::Cursor::Available(segment.center()))
    };
    let press = || Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = || Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = send(&mut window, press(), at(1)?);
    assert_eq!(focused(&window), Some(1), "the press gives the focus");
    assert!(chosen.borrow().is_empty(), "at the press");
    let _ = send(&mut window, release(), at(2)?);
    assert!(chosen.borrow().is_empty(), "let go on another");
    let _ = send(&mut window, press(), at(1)?);
    let _ = send(&mut window, release(), at(1)?);
    assert_eq!(*chosen.borrow(), vec![1]);
    Ok(())
}
