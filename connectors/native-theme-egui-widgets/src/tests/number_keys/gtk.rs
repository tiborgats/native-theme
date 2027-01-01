//! What a `GtkSpinButton` does (GN-89.27 to GN-89.30), each beside KDE's field.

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
        crate::field::select_text(&self.ctx, self.id, &self.value.to_string());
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
/// focus, and as the focus leaves, not before (GN-89.29), the caret before the number after a
/// step, and at Enter where the field writes another text than the typed one. Under KDE's model
/// the number counts as it is typed.
#[test]
fn a_gtk_field_reads_typed_text_when_it_is_done() -> TestResult {
    use egui::PointerButton::Primary;
    let enter = Some(How::Key(Key::Enter, Modifiers::NONE));
    let up = Some(How::Key(Key::ArrowUp, Modifiers::NONE));
    let arrow = Some(How::Arrow(Primary, Modifiers::NONE));
    for (typed, by, value, caret) in [
        ("7", up, 8.0, Some(0)),
        ("7", arrow, 8.0, Some(0)),
        // the text stands as it is written (GN-93.7), and is written anew
        ("7", enter, 7.0, Some(1)),
        (" 7", enter, 7.0, Some(0)),
        // the focus leaves it
        ("7", None, 7.0, None),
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

/// The number the text begins with counts, blanks before it skipped, and 0 where it begins with
/// none, put into the range: at Enter, as the focus leaves and before a step, which steps from it
/// (GN-89.30). Were it the old value, 42 would stay; were it the range's smallest, an emptied
/// field of -50 to 50 would be -50. Under KDE's model an emptied field has its old value back.
#[test]
fn a_gtk_field_reads_the_number_its_text_begins_with() -> TestResult {
    let enter = Some(How::Key(Key::Enter, Modifiers::NONE));
    let up = Some(How::Key(Key::ArrowUp, Modifiers::NONE));
    let down = Some(How::Key(Key::ArrowDown, Modifiers::NONE));
    let gtk = patched_theme(Preset::Adwaita, GTK);
    let kde = NtTheme::preset(Preset::KdeBreeze);
    for (theme, typed, [low, top], value, read, [after_up, after_down]) in [
        (&gtk, "", [-50.0, 50.0], 42.0, 0.0, [1.0, -1.0]),
        (&gtk, "", [10.0, 50.0], 42.0, 10.0, [11.0, 10.0]),
        (&gtk, "", [-50.0, -10.0], -42.0, -10.0, [-10.0, -11.0]),
        (&gtk, "", [0.0, 100.0], 42.0, 0.0, [1.0, 0.0]),
        (&gtk, "x", [-50.0, 50.0], 42.0, 0.0, [1.0, -1.0]),
        (&gtk, "x", [10.0, 50.0], 42.0, 10.0, [11.0, 10.0]),
        (&gtk, "427x", [-50.0, 1000.0], 42.0, 427.0, [428.0, 426.0]),
        (&gtk, "427x9", [-50.0, 1000.0], 42.0, 427.0, [428.0, 426.0]),
        (&gtk, "x7", [-50.0, 1000.0], 42.0, 0.0, [1.0, -1.0]),
        (&gtk, "-", [-50.0, 1000.0], 42.0, 0.0, [1.0, -1.0]),
        (&gtk, " 7", [-50.0, 1000.0], 42.0, 7.0, [8.0, 6.0]),
        (&kde, "", [-50.0, 50.0], 42.0, 42.0, [42.0, 42.0]),
    ] {
        for (by, want) in [
            (enter, read),
            (None, read),
            (up, after_up),
            (down, after_down),
        ] {
            let case = format!("{typed:?} in {low} to {top}, {by:?}");
            let mut number = Number::of(theme);
            (number.low, number.top, number.value) = (low, top, value);
            number.pass(Vec::new());
            number.all();
            number.pass(vec![match typed {
                "" => key(Key::Backspace, Modifiers::NONE),
                typed => Event::Text(typed.to_owned()),
            }]);
            assert_eq!(number.value, value, "{case}: typed");
            match by {
                Some(how) => number.step(how)?,
                None => {
                    number.ctx.memory_mut(|m| m.surrender_focus(number.id));
                    number.pass(Vec::new());
                    number.pass(Vec::new());
                }
            }
            assert_eq!(number.value, want, "{case}");
        }
    }
    Ok(())
}

/// GN-93.7: the decimal separator is the application's or a point, an exponent counts, and a
/// group separator or a blank ends the number, in a range of 0 to 10000 with no decimals and with
/// two, which round the text alone. Were the value rounded too, "1.5" would be 2; were a point the
/// application's separator alone, "1.5" would be 1 beside a comma; and were the group separator
/// read over, "1,234" would be 1234. The text shown typed again counts as it stands: were it taken
/// for no edit, 1.5 would stay beside the typed "2".
#[test]
fn a_gtk_field_reads_separators_as_gtk() -> TestResult {
    let gtk = patched_theme(Preset::Adwaita, GTK);
    let (point, comma) = (('.', ','), (',', '.'));
    for (separators, typed, value, shown) in [
        (point, "1.5", 1.5, ["2", "1.50"]),
        (point, "1.234", 1.234, ["1", "1.23"]),
        (point, "1,234", 1.0, ["1", "1.00"]),
        (point, "1,23", 1.0, ["1", "1.00"]),
        (point, "1,5", 1.0, ["1", "1.00"]),
        (point, "1 234", 1.0, ["1", "1.00"]),
        (point, "1e2", 100.0, ["100", "100.00"]),
        (comma, "1,5", 1.5, ["2", "1,50"]),
        (comma, "1,23", 1.23, ["1", "1,23"]),
        (comma, "1,234", 1.234, ["1", "1,23"]),
        (comma, "1.5", 1.5, ["2", "1,50"]),
        (comma, "1.234", 1.234, ["1", "1,23"]),
        (comma, "1 234", 1.0, ["1", "1,00"]),
        (comma, "1e2", 100.0, ["100", "100,00"]),
    ] {
        for (decimals, shown) in [0, 2].into_iter().zip(shown) {
            let case = format!("{typed:?} with {separators:?} and {decimals} decimals");
            let mut number = Number::of(&gtk);
            (number.low, number.top, number.value) = (0.0, 10_000.0, 42.0);
            (number.decimals, number.separators) = (decimals, separators);
            number.pass(Vec::new());
            number.focus();
            crate::field::select_all(&number.ctx, number.id, "42.00");
            number.pass(vec![Event::Text(typed.to_owned())]);
            number.pass(vec![key(Key::Enter, Modifiers::NONE)]);
            number.pass(Vec::new());
            assert_eq!(number.value, value, "{case}");
            let shows = flat(&number.out.shapes).into_iter().any(
                |shape| matches!(shape, egui::Shape::Text(text) if text.galley.text() == shown),
            );
            assert!(shows, "{case}: the text");
            let end = Some(typed.chars().count()).filter(|_| typed == shown);
            assert_eq!(number.caret(), end.or(Some(0)), "{case}: the caret");
            // the rounded text shown typed again is a number of its own
            let typed = shown.replace(separators.0, ".").parse::<f64>()?;
            crate::field::select_all(&number.ctx, number.id, shown);
            number.pass(vec![Event::Text(shown.to_owned())]);
            number.pass(vec![key(Key::Enter, Modifiers::NONE)]);
            number.pass(Vec::new());
            assert_eq!(number.value, typed, "{case}: {shown:?} typed again");
        }
    }
    Ok(())
}
