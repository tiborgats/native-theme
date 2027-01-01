//! WinUI's and AppKit's sliders, `slider.interaction` `WinUiSlider` and
//! `NsSlider`, what GTK's ([`super::gtk`]) has in common with them, and
//! `button.takes_tab`.

use native_theme::SliderInteraction;

use super::*;

/// kde-breeze with the slider of `interaction`.
fn with(interaction: SliderInteraction) -> ResolvedTheme {
    let mut r = kde();
    r.slider.interaction = Some(interaction);
    r
}

/// The keys the focused slider of each takes, from 5 on a range of 0 to 10
/// with a step of 2: WinUI's the arrows and the two ends, AppKit's Right 5 %
/// of the range and the ends by the page keys. A key that is not
/// its own goes on and changes nothing. As Qt's, each step would be 1 and
/// every key of the list taken; as iced's own no key would be.
#[test]
fn each_rule_has_its_keys() -> TestResult {
    use key::Named::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, End, Home, PageDown, PageUp};
    let winui = [
        (ArrowRight, Some(7.0)),
        (ArrowUp, Some(7.0)),
        (ArrowLeft, Some(3.0)),
        (ArrowDown, Some(3.0)),
        (Home, Some(0.0)),
        (End, Some(10.0)),
        (PageUp, None),
        (PageDown, None),
    ];
    let appkit = [
        (ArrowRight, Some(5.5)),
        (ArrowUp, None),
        (ArrowLeft, None),
        (ArrowDown, None),
        (Home, None),
        (End, None),
        (PageUp, Some(10.0)),
        (PageDown, Some(0.0)),
    ];
    for (interaction, keys) in [
        (SliderInteraction::WinUiSlider, winui),
        (SliderInteraction::NsSlider, appkit),
    ] {
        let r = with(interaction);
        for (named, want) in keys {
            let seen = Rc::new(Cell::new(5.0));
            let ours = slider(&r, 5.0, &seen)?.step(2.0_f32);
            let mut window = Window::new(framed(ours), WIDE)?;
            let none = mouse::Cursor::Unavailable;
            let unfocused = window.event(key_event(named, false), none);
            assert!(!unfocused.captured, "{interaction:?}, {named:?}: unfocused");
            window.operate_chained(focusable::focus_next());
            assert_eq!(window.focused(), Some(widget::Id::new(ID)));
            let pressed = window.event(key_event(named, false), none);
            assert_eq!(pressed.captured, want.is_some(), "{interaction:?}");
            assert_eq!(
                seen.get(),
                want.unwrap_or(5.0),
                "{interaction:?}, {named:?}"
            );
        }
    }
    Ok(())
}

/// AppKit's Right raises the value alone and with Option; with another
/// modifier, and from right to left, where nothing was measured, no arrow
/// is the slider's.
#[test]
fn appkits_right_is_its_own_as_measured() -> TestResult {
    use keyboard::Modifiers;
    let right = key::Named::ArrowRight;
    for (direction, key, modifiers, want) in [
        (native_theme::Direction::Ltr, right, Modifiers::empty(), 5.5),
        (native_theme::Direction::Ltr, right, Modifiers::ALT, 5.5),
        (native_theme::Direction::Ltr, right, Modifiers::SHIFT, 5.0),
        (native_theme::Direction::Ltr, right, Modifiers::LOGO, 5.0),
        (native_theme::Direction::Rtl, right, Modifiers::empty(), 5.0),
        (
            native_theme::Direction::Rtl,
            key::Named::ArrowLeft,
            Modifiers::empty(),
            5.0,
        ),
    ] {
        let context = ThemeContext::light().with_direction(direction);
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        r.slider.interaction = Some(SliderInteraction::NsSlider);
        let seen = Rc::new(Cell::new(5.0));
        let mut window = Window::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
        window.operate_chained(focusable::focus_next());
        let event = crate::widgets::drop_down::tests::held_key(
            keyboard::Key::Named(key),
            None,
            false,
            modifiers,
        );
        let _ = window.event(event, mouse::Cursor::Unavailable);
        assert_eq!(seen.get(), want, "{direction:?}, {key:?}, {modifiers:?}");
    }
    Ok(())
}

/// From right to left Right lowers the value and Left raises it under
/// WinUI's and GTK's. Unmirrored it would be the other way round.
#[test]
fn from_right_to_left_left_raises() -> TestResult {
    for interaction in [SliderInteraction::WinUiSlider, SliderInteraction::GtkScale] {
        let context = ThemeContext::light().with_direction(native_theme::Direction::Rtl);
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        r.slider.interaction = Some(interaction);
        let seen = Rc::new(Cell::new(5.0));
        let mut window = Window::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
        window.operate_chained(focusable::focus_next());
        let left = key_event(key::Named::ArrowLeft, false);
        let _ = window.event(left, mouse::Cursor::Unavailable);
        assert!(seen.get() > 5.0, "{interaction:?}: {}", seen.get());
    }
    Ok(())
}

/// A left press puts the handle at the pointer and drags it on under each,
/// giving the focus under `WinUiSlider` alone, whose wheel does nothing with
/// Ctrl either. As Qt's the press would move one page step.
#[test]
fn a_press_moves_the_handle_to_the_pointer() -> TestResult {
    for (interaction, focuses) in [
        (SliderInteraction::WinUiSlider, true),
        (SliderInteraction::NsSlider, false),
    ] {
        let r = with(interaction);
        let seen = Rc::new(Cell::new(5.0));
        let mut window = Window::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
        let b = bounds(&window).ok_or("no slider")?;
        let at = |x: f32| mouse::Cursor::Available(Point::new(b.x + x, b.center_y()));
        let _ = window.event(button(mouse::Button::Left, true), at(50.0));
        assert_eq!(seen.get(), 2.0, "{interaction:?}: pressed");
        assert_eq!(window.holds_focus(), focuses, "{interaction:?}: the focus");
        let _ = window.event(moved(at(150.0)), at(150.0));
        assert_eq!(seen.get(), 7.0, "{interaction:?}: dragged");
        let _ = window.event(button(mouse::Button::Left, false), at(150.0));

        let ctrl = keyboard::Modifiers::CTRL;
        let held = Event::Keyboard(keyboard::Event::ModifiersChanged(ctrl));
        let _ = window.event(held, at(150.0));
        let delta = mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 };
        let wheel = Event::Mouse(mouse::Event::WheelScrolled { delta });
        let turned = window.event(wheel, at(150.0));
        assert_eq!(turned.captured, !focuses, "{interaction:?}: the wheel");
    }
    Ok(())
}

/// Where the theme states `button.takes_tab` `false` Tab passes the slider by
/// under every interaction. Unread it would reach it.
#[test]
fn tab_passes_a_slider_by_where_the_theme_says_so() -> TestResult {
    for interaction in [
        SliderInteraction::QSlider,
        SliderInteraction::WinUiSlider,
        SliderInteraction::NsSlider,
        SliderInteraction::GtkScale,
    ] {
        let mut r = with(interaction);
        for (takes, reached) in [(None, true), (Some(true), true), (Some(false), false)] {
            r.button.takes_tab = takes;
            let seen = Rc::new(Cell::new(5.0));
            let mut window = Window::new(framed(slider(&r, 5.0, &seen)?), WIDE)?;
            window.operate_chained(focusable::focus_next());
            assert_eq!(window.holds_focus(), reached, "{interaction:?}, {takes:?}");
        }
    }
    Ok(())
}
