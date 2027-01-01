//! What a `GtkSpinButton` does (GN-89.27 to GN-89.29), each beside KDE's field.

use super::*;

/// How a test steps the field.
#[derive(Clone, Copy, Debug)]
enum How {
    Key(Key, Modifiers),
    /// A press and its release on the arrow up, with the button and the modifiers held.
    Arrow(egui::PointerButton, Modifiers),
    Wheel,
}

/// A press or a release of `button` at `pos`.
fn with(pos: egui::Pos2, button: egui::PointerButton, pressed: bool, held: Modifiers) -> Event {
    Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: held,
    }
}

fn gnome() -> Number {
    Number::of(&patched_theme(Preset::Adwaita, GTK))
}

impl Number {
    /// Where the field's caret is, in characters.
    fn caret(&self) -> Option<usize> {
        egui::text_edit::TextEditState::load(&self.ctx, self.id)
            .and_then(|state| state.cursor.char_range())
            .map(|range| range.primary.index.0)
    }

    /// The field focused with all of its text selected.
    fn all(&mut self) {
        self.focus();
        crate::field::select_text(&self.ctx, self.id, "50");
    }

    fn step(&mut self, how: How) -> TestResult {
        match how {
            How::Key(pressed, modifiers) => self.pass(vec![key(pressed, modifiers)]),
            How::Arrow(button, held) => {
                let up = self.up()?;
                self.pass(vec![Event::PointerMoved(up)]);
                self.pass(vec![with(up, button, true, held)]);
                self.pass_after(0.05, vec![with(up, button, false, held)]);
            }
            How::Wheel => {
                let over = self.field.left_center() + egui::vec2(20.0, 0.0);
                self.pass(vec![Event::PointerMoved(over)]);
                self.pass(vec![wheel(1.0, Modifiers::NONE)]);
            }
        }
        self.pass(Vec::new());
        Ok(())
    }
}

/// After every step nothing is selected and the caret stands before the number, a selection made
/// before gone (GN-89.27). Were the selection left, it would stay.
#[test]
fn a_step_leaves_the_caret_before_the_number() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    for (how, value) in [
        (How::Key(Key::ArrowUp, Modifiers::NONE), 51.0),
        (How::Key(Key::PageDown, Modifiers::NONE), 40.0),
        (How::Key(Key::PageUp, Modifiers::CTRL), 100.0),
        (How::Arrow(Primary, Modifiers::NONE), 51.0),
        (How::Arrow(Middle, Modifiers::NONE), 60.0),
        (How::Arrow(Secondary, Modifiers::NONE), 100.0),
        (How::Wheel, 51.0),
    ] {
        let mut number = gnome();
        number.all();
        assert_eq!(number.selected(), 2, "{how:?}: the case");
        number.step(how)?;
        assert_eq!(number.value, value, "{how:?}");
        let left = (number.selected(), number.caret());
        assert_eq!(left, (0, Some(0)), "{how:?}: selected, the caret");
    }
    Ok(())
}

/// The middle button steps a page at its press, the secondary goes to the range's end at its
/// release, and Ctrl changes nothing (GN-89.28); under KDE's model the two do nothing and Ctrl
/// steps ten.
#[test]
fn the_other_buttons_of_an_arrow() -> TestResult {
    use egui::PointerButton::{Middle, Primary, Secondary};
    let kde = NtTheme::preset(Preset::KdeBreeze);
    let gtk = patched_theme(Preset::Adwaita, GTK);
    for (name, theme, cases) in [
        (
            "GNOME",
            gtk,
            [
                ("up", Middle, [60.0, 60.0]),
                ("down", Middle, [40.0, 40.0]),
                ("up", Secondary, [50.0, 100.0]),
                ("down", Secondary, [50.0, 0.0]),
                ("up", Primary, [51.0, 51.0]),
            ],
        ),
        (
            "KDE",
            kde,
            [
                ("up", Middle, [50.0, 50.0]),
                ("down", Middle, [50.0, 50.0]),
                ("up", Secondary, [50.0, 50.0]),
                ("down", Secondary, [50.0, 50.0]),
                ("up", Primary, [60.0, 60.0]),
            ],
        ),
    ] {
        for (arrow, button, [at_press, at_release]) in cases {
            let case = format!("{name}: {button:?} on {arrow}");
            let mut number = Number::of(&theme);
            let arrow = number.ctx.read_response(number.id.with(arrow));
            let at = arrow.ok_or("no arrow")?.rect.center();
            let held = if button == Primary {
                Modifiers::CTRL
            } else {
                Modifiers::NONE
            };
            number.pass(vec![Event::PointerMoved(at), Event::ModifiersChanged(held)]);
            number.pass(vec![with(at, button, true, held)]);
            assert_eq!(number.value, at_press, "{case}, the press");
            number.pass_after(0.05, vec![with(at, button, false, held)]);
            number.pass(Vec::new());
            assert_eq!(number.value, at_release, "{case}, the release");
        }
    }
    Ok(())
}

/// With the Windows key held Up steps nothing under GTK's model (GN-89.28), and by one under
/// KDE's.
#[test]
fn the_windows_key_holds_gtks_steps_back() {
    for ((name, theme, _), value) in themes().into_iter().zip([51.0, 50.0]) {
        let mut number = Number::of(&theme);
        number.focus();
        number.pass(vec![key(Key::SuperLeft, Modifiers::NONE)]);
        number.pass(vec![key(Key::ArrowUp, Modifiers::NONE)]);
        assert_eq!(number.value, value, "{name}");
    }
}

/// What was typed is read by a step, which steps from it, by Enter at its press, which leaves the
/// focus, and as the focus leaves, not before; a text that is no number gives way to the old
/// value, the caret before it (GN-89.29). Under KDE's model the number counts as it is typed.
#[test]
fn a_gtk_field_reads_typed_text_when_it_is_done() -> TestResult {
    use egui::PointerButton::Primary;
    let enter = Some(How::Key(Key::Enter, Modifiers::NONE));
    let up = Some(How::Key(Key::ArrowUp, Modifiers::NONE));
    let arrow = Some(How::Arrow(Primary, Modifiers::NONE));
    for (typed, by, value, caret) in [
        ("7", up, 8.0, Some(0)),
        ("x", up, 51.0, Some(0)),
        ("7", arrow, 8.0, Some(0)),
        ("7", enter, 7.0, Some(1)),
        ("x", enter, 50.0, Some(0)),
        // the focus leaves it
        ("7", None, 7.0, None),
        ("x", None, 50.0, None),
    ] {
        let case = format!("{typed:?}, {by:?}");
        let mut number = gnome();
        number.all();
        number.pass(vec![Event::Text(typed.to_owned())]);
        assert_eq!(number.value, 50.0, "{case}: typed");
        match by {
            Some(how) => number.step(how)?,
            None => {
                number.ctx.memory_mut(|m| m.surrender_focus(number.id));
                number.pass(Vec::new());
                number.pass(Vec::new());
            }
        }
        assert_eq!(number.value, value, "{case}");
        if caret.is_some() {
            assert!(number.focused(), "{case}: the focus");
            assert_eq!(number.caret(), caret, "{case}: the caret");
        }
    }
    let mut kde = Number::of(&NtTheme::preset(Preset::KdeBreeze));
    kde.all();
    kde.pass(vec![Event::Text("7".to_owned())]);
    assert_eq!(kde.value, 7.0, "KDE: typed");
    Ok(())
}
