//! The steps of a number field by the platform `input.interaction` names.

use native_theme::InputInteraction;

use super::*;

/// What the keys, an arrow and the wheel do to a field of 50, by platform.
struct Steps {
    interaction: Option<InputInteraction>,
    /// The number after Up, Down, Page Up and Page Down, and after Up and
    /// Page Up each with Shift and with Control.
    keys: [i32; 8],
    /// The number after a press on the up arrow with Control held, and
    /// whether the field then has the focus.
    arrow: (i32, bool),
    /// The number after a notch of the wheel with Control held.
    notch: i32,
    /// Whether a step selects the number.
    selects: bool,
}

/// Escape in a focused field leaves the number and the focus and goes
/// on, under GTK's model and AppKit's as under Qt's (GN-23, F2I-1.7);
/// iced's own field would give up the focus and keep the key.
#[test]
fn escape_keeps_the_focus_in_the_field() -> TestResult {
    for interaction in [
        InputInteraction::QLineEdit,
        InputInteraction::GtkEntry,
        InputInteraction::NsTextField,
    ] {
        let mut r = adwaita();
        r.input.interaction = Some(interaction);
        let mut app = App::new(&r, 50, 0..=100, |field| field.width(100.0))?;
        app.window.focus(ID);
        let escape = app.key(Named::Escape)?;
        assert!(!escape.captured, "{interaction:?}: the key goes on");
        assert_eq!(app.shown().0, "50", "{interaction:?}");
        assert!(app.focused(), "{interaction:?}: the focus");
    }
    Ok(())
}

/// GTK's spin button steps by Up, Down and the page keys without a
/// modifier alone (GN-23, GN-83.21), by one at a press on its button, which
/// gives the text the focus, and by one a notch whatever is held; Qt's as
/// K243 has it; AppKit's keys are not read, so none steps, as where no
/// interaction is stated.
#[test]
fn a_step_is_the_platforms() -> TestResult {
    let bare = Steps {
        interaction: None,
        keys: [50; 8],
        arrow: (51, false),
        notch: 51,
        selects: false,
    };
    let keys = [
        (Named::ArrowUp, Modifiers::empty()),
        (Named::ArrowDown, Modifiers::empty()),
        (Named::PageUp, Modifiers::empty()),
        (Named::PageDown, Modifiers::empty()),
        (Named::ArrowUp, Modifiers::SHIFT),
        (Named::ArrowUp, Modifiers::COMMAND),
        (Named::PageUp, Modifiers::SHIFT),
        (Named::PageUp, Modifiers::COMMAND),
    ];
    for steps in [
        Steps {
            interaction: Some(InputInteraction::QLineEdit),
            keys: [51, 49, 60, 40, 51, 60, 60, 60],
            arrow: (60, true),
            notch: 60,
            selects: true,
        },
        Steps {
            interaction: Some(InputInteraction::GtkEntry),
            keys: [51, 49, 60, 40, 50, 50, 50, 50],
            arrow: (51, true),
            ..bare
        },
        Steps {
            interaction: Some(InputInteraction::NsTextField),
            ..bare
        },
        bare,
    ] {
        let named = steps.interaction;
        let mut r = adwaita();
        r.input.interaction = named;
        r.input.wheel_steps = Some(true);
        let field = || App::new(&r, 50, 0..=100, |field| field.width(100.0));
        for ((key, modifiers), want) in keys.into_iter().zip(steps.keys) {
            let mut app = field()?;
            app.window.focus(ID);
            let pressed = held_key(Key::Named(key), None, false, modifiers);
            let _ = app.event(pressed, NONE)?;
            let what = format!("{named:?}: {key:?} with {modifiers:?}");
            assert_eq!(app.value, want, "{what}");
            if want != 50 {
                assert_eq!(app.shown(), (want.to_string(), steps.selects), "{what}");
            }
        }
        let mut app = field()?;
        app.ctrl(true)?;
        up_chevron(&mut app)?;
        assert_eq!((app.value, app.focused()), steps.arrow, "{named:?}: arrow");
        let mut app = field()?;
        app.ctrl(true)?;
        let _ = app.parts(120.0)?;
        assert_eq!(app.value, steps.notch, "{named:?}: a notch");
    }
    Ok(())
}
