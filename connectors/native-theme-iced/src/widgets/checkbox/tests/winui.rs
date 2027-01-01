//! WinUI's and AppKit's check box, radio buttons and switch,
//! `button.interaction` `WinUiButton` and `NsButton`, and
//! `button.takes_tab`.

use native_theme::ButtonInteraction;

use super::*;
use crate::widgets::radio_group;

/// kde-breeze with the buttons of `interaction`.
fn with(interaction: ButtonInteraction) -> ResolvedTheme {
    let mut r = kde();
    r.button.interaction = Some(interaction);
    r
}

fn winui() -> ResolvedTheme {
    with(ButtonInteraction::WinUiButton)
}

fn left(pressed: bool) -> Event {
    Event::Mouse(if pressed {
        mouse::Event::ButtonPressed(mouse::Button::Left)
    } else {
        mouse::Event::ButtonReleased(mouse::Button::Left)
    })
}

/// A press of the keypad's key at `code`, which types `text`.
fn keypad(code: key::Code, text: &str) -> Event {
    let key = keyboard::Key::Character(text.into());
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: key::Physical::Code(code),
        location: keyboard::Location::Numpad,
        modifiers: keyboard::Modifiers::empty(),
        text: Some(text.into()),
        repeat: false,
    })
}

/// What builds a control of a theme.
type Make = fn(&ResolvedTheme) -> Mapped<El<'static>>;

const CONTROLS: [(&str, Make); 3] = [
    ("the check box", |r| {
        control(r, Control::Checkbox, false, 1.0)
    }),
    ("the radio button", |r| {
        control(r, Control::Radio, false, 1.0)
    }),
    ("the switch", |r| switch(r, false)),
];

/// Under `WinUiButton` Space toggles the focused check box, radio button and
/// switch at its release, but not where another key came between, which goes
/// on; Enter is not theirs. As GTK's, Space would toggle at its press and
/// Enter too; as Qt's, the other key would change nothing.
#[test]
fn winuis_space_toggles_at_its_release() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let space = key::Named::Space;
    for (what, make) in CONTROLS {
        let mut window = Window::new(make(&winui())?, SIZE)?;
        window.operate_chained(focusable::focus_next());
        assert!(window.holds_focus(), "{what}: Tab reaches it");
        let pressed = window.event(key_press(space, false), none);
        assert_eq!(pressed.published, 0, "{what}: pressed");
        assert!(pressed.captured, "{what}: Space is used up");
        let released = window.event(key_release(space), none).published;
        assert_eq!(released, 1, "{what}: released");

        let _ = window.event(key_press(space, false), none);
        let other = window.event(key_press(key::Named::Tab, false), none);
        assert!(!other.captured, "{what}: the other key goes on");
        let released = window.event(key_release(space), none).published;
        assert_eq!(released, 0, "{what}: let go by the other key");

        let enter = window.event(key_press(key::Named::Enter, false), none);
        assert_eq!(enter.published, 0, "{what}: Enter");
        assert!(!enter.captured, "{what}: Enter goes on");
    }
    Ok(())
}

/// Under `WinUiButton` a left press gives each the focus and the release over
/// it toggles it, one let go outside not; under `NsButton` the press toggles
/// it, as iced's own, and gives no focus, which Tab does. As GTK's, the
/// switch's press would give none under `WinUiButton` either.
#[test]
fn a_press_focuses_winuis_and_never_appkits() -> TestResult {
    let out = mouse::Cursor::Available(Point::new(1.0, 1.0));
    for (what, make) in CONTROLS {
        for back in [true, false] {
            let mut window = Window::new(make(&winui())?, SIZE)?;
            let b = bounds(&window).ok_or("no control")?;
            let on = mouse::Cursor::Available(Point::new(b.x + 6.0, b.center_y()));
            assert_eq!(window.event(left(true), on).published, 0, "{what}");
            assert!(window.holds_focus(), "{what}: the press focuses it");
            let released = window.event(left(false), if back { on } else { out });
            assert_eq!(released.published, usize::from(back), "{what}, {back}");
        }
        let r = with(ButtonInteraction::NsButton);
        let mut window = Window::new(make(&r)?, SIZE)?;
        let b = bounds(&window).ok_or("no control")?;
        let on = mouse::Cursor::Available(Point::new(b.x + 6.0, b.center_y()));
        let pressed = window.event(left(true), on).published;
        let released = window.event(left(false), on).published;
        assert_eq!((pressed, released), (1, 0), "{what}: AppKit's");
        assert!(!window.holds_focus(), "{what}: AppKit's focus");
        window.operate_chained(focusable::focus_next());
        assert!(window.holds_focus(), "{what}: AppKit's Tab");
    }
    Ok(())
}

/// Under `WinUiButton` the keypad's `+` checks the focused check box and `-`
/// unchecks it at the press, doing nothing to one that stands so already;
/// neither is a mixed one's, a radio button's, nor any other interaction's.
/// Unread they would all go on.
#[test]
fn the_keypads_plus_checks_and_minus_unchecks() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let plus = || keypad(key::Code::NumpadAdd, "+");
    let minus = || keypad(key::Code::NumpadSubtract, "-");
    for (r, checked, sent, taken) in [
        (winui(), Checked::Off, [1, 0], true),
        (winui(), Checked::On, [0, 1], true),
        (winui(), Checked::Mixed, [0, 0], false),
        (kde(), Checked::Off, [0, 0], false),
    ] {
        let what = format!("{:?}, {checked:?}", r.button.interaction);
        let mut window = Window::new(checkbox(&r, checked, true)?, SIZE)?;
        window.operate_chained(focusable::focus_next());
        for (event, sent) in [plus(), minus()].into_iter().zip(sent) {
            let pressed = window.event(event, none);
            assert_eq!(pressed.published, sent, "{what}");
            assert_eq!(pressed.captured, taken, "{what}: whose the key is");
        }
    }
    let mut window = Window::new(control(&winui(), Control::Radio, false, 1.0)?, SIZE)?;
    window.operate_chained(focusable::focus_next());
    assert!(!window.event(plus(), none).captured, "a radio button");
    Ok(())
}

/// Where the theme states `button.takes_tab` `false` Tab passes each by.
/// Unread it would reach them.
#[test]
fn tab_passes_the_toggles_by_where_the_theme_says_so() -> TestResult {
    for (what, make) in CONTROLS {
        let mut r = with(ButtonInteraction::NsButton);
        r.button.takes_tab = Some(false);
        let mut window = Window::new(make(&r)?, SIZE)?;
        window.operate_chained(focusable::focus_next());
        assert!(!window.holds_focus(), "{what}");
    }
    Ok(())
}

/// The radio button named `id` of `r`, chosen or not, disabled where not
/// `enabled`.
fn radio(r: &ResolvedTheme, id: &'static str, chosen: bool, enabled: bool) -> Mapped<El<'static>> {
    let radio = Radio::new(r, iced_widget::text(id).size(14.0), chosen)?
        .on_press_maybe(enabled.then_some(()))
        .id(id);
    Ok(Element::from(radio))
}

/// Three radio buttons of a [`radio_group`] of `r`, the one at `chosen`
/// chosen and the first disabled where `gap`.
fn group(
    r: &ResolvedTheme,
    chosen: Option<usize>,
    gap: bool,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let mut column = iced_widget::Column::new();
    for (i, id) in ["first", "second", "third"].into_iter().enumerate() {
        column = column.push(radio(r, id, Some(i) == chosen, !gap || i != 0)?);
    }
    Ok(Window::new(
        radio_group(r, column),
        Size::new(240.0, 160.0),
    )?)
}

/// The press of `key` with `modifiers`.
fn arrow(key: key::Named, modifiers: keyboard::Modifiers) -> Event {
    crate::widgets::drop_down::tests::held_key(keyboard::Key::Named(key), None, false, modifiers)
}

/// In a group of WinUI's Right and Left go to the button that lies beside
/// the focused one, from right to left too, and nowhere in one column; Down
/// and Up go by the order they stand in. As GTK's, Right would go to the
/// next one, "south" below "first", and the other way round from right to
/// left.
#[test]
fn winuis_right_and_left_go_to_the_button_that_lies_there() -> TestResult {
    use key::Named::{ArrowDown, ArrowLeft, ArrowRight};
    let none = keyboard::Modifiers::empty();
    for rtl in [false, true] {
        let mut r = winui();
        if rtl {
            r.context.direction = native_theme::Direction::Rtl;
        }
        for (key, to) in [
            (ArrowRight, "east"),
            (ArrowDown, "south"),
            (ArrowLeft, "first"),
        ] {
            let columns = [
                iced_widget::Column::new()
                    .push(radio(&r, "first", true, true)?)
                    .push(radio(&r, "south", false, true)?),
                iced_widget::Column::new().push(radio(&r, "east", false, true)?),
            ];
            let row = iced_widget::Row::new().extend(columns.map(Element::from));
            let mut window = Window::new(radio_group(&r, row), Size::new(240.0, 160.0))?;
            window.operate_chained(focusable::focus_next());
            let _ = window.event(arrow(key, none), mouse::Cursor::Unavailable);
            assert_eq!(
                window.focused(),
                Some(widget::Id::new(to)),
                "{key:?}, rtl {rtl}"
            );
        }
    }
    for key in [ArrowRight, ArrowLeft] {
        let mut window = group(&winui(), Some(1), false)?;
        window.operate_chained(focusable::focus_next());
        let pressed = window.event(arrow(key, none), mouse::Cursor::Unavailable);
        assert_eq!(pressed.published, 0, "{key:?} in a column");
        assert_eq!(window.focused(), Some(widget::Id::new("second")), "{key:?}");
    }
    Ok(())
}

/// A group of WinUI's is one Tab stop, at the chosen button, else at the
/// first enabled one; the next Tab leaves it. As GTK's each button would be
/// a stop.
#[test]
fn a_winui_group_is_one_tab_stop() -> TestResult {
    for (chosen, gap, stop) in [
        (Some(1), false, "second"),
        (Some(2), false, "third"),
        (None, false, "first"),
        (None, true, "second"),
    ] {
        let what = format!("{chosen:?} chosen, gap {gap}");
        let mut window = group(&winui(), chosen, gap)?;
        window.operate_chained(focusable::focus_next());
        assert_eq!(window.focused(), Some(widget::Id::new(stop)), "{what}");
        window.operate_chained(focusable::focus_next());
        assert_eq!(window.focused(), None, "{what}: the next Tab");
    }
    Ok(())
}

/// In a group of WinUI's Alt and a button's letter choose the button and
/// give it the focus, whichever the group's Tab stop is, before it or after
/// it, and take the focus from the button that had it; the chosen one's
/// letter gives it the focus alone. Without the focus of a button that is
/// not the Tab stop, it would stay where it was.
#[test]
fn a_letter_focuses_its_button_in_a_winui_group() -> TestResult {
    let ids = ["first", "second", "third"];
    for (chosen, entered, letter, to, sent) in [
        (0, true, "t", "third", 1),
        (2, true, "f", "first", 1),
        (1, false, "t", "third", 1),
        (1, true, "s", "second", 0),
    ] {
        let what = format!("Alt+{letter}, {chosen} chosen, focused {entered}");
        let r = winui();
        let mut column = iced_widget::Column::new();
        for (i, (id, label)) in ids
            .into_iter()
            .zip(["&First", "&Second", "&Third"])
            .enumerate()
        {
            let line = MnemonicLine::new(&r, &r.radio.label(WidgetState::NONE), label);
            let radio = Radio::mnemonic(&r, line, i == chosen)?
                .on_press_maybe(Some(()))
                .id(widget::Id::new(id));
            column = column.push(radio);
        }
        let group = crate::widgets::window_scale(Some(1.0), radio_group(&r, column));
        let mut window = Window::new(group, Size::new(240.0, 160.0))?;
        if entered {
            window.operate_chained(focusable::focus_next());
        }
        let pressed = window.event(
            crate::widgets::drop_down::tests::held_key(
                keyboard::Key::Character(letter.into()),
                Some(letter),
                false,
                keyboard::Modifiers::ALT,
            ),
            mouse::Cursor::Unavailable,
        );
        assert_eq!(pressed.published, sent, "{what}");
        assert_eq!(window.focused(), Some(widget::Id::new(to)), "{what}");
    }
    Ok(())
}

/// In a group of WinUI's an arrow moves the focus and chooses, with Ctrl it
/// moves the focus alone, and at the group's end it goes on, without going
/// round. Were Ctrl not read the key would go on, as GTK's.
#[test]
fn winuis_arrows_choose_and_with_ctrl_move_alone() -> TestResult {
    use key::Named::{ArrowDown, ArrowUp};
    let none = keyboard::Modifiers::empty();
    let ctrl = keyboard::Modifiers::CTRL;
    for (chosen, key, modifiers, to, sent) in [
        (0, ArrowDown, none, "second", 1),
        (0, ArrowDown, ctrl, "second", 0),
        (2, ArrowUp, ctrl, "second", 0),
        (2, ArrowDown, none, "third", 0),
        (0, ArrowUp, ctrl, "first", 0),
        (0, ArrowDown, keyboard::Modifiers::SHIFT, "first", 0),
    ] {
        let what = format!("{key:?} {modifiers:?}, {chosen} chosen");
        let mut window = group(&winui(), Some(chosen), false)?;
        window.operate_chained(focusable::focus_next());
        let pressed = window.event(arrow(key, modifiers), mouse::Cursor::Unavailable);
        assert_eq!(window.focused(), Some(widget::Id::new(to)), "{what}");
        assert_eq!(pressed.published, sent, "{what}");
    }
    Ok(())
}
