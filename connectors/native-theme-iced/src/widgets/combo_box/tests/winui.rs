//! The keys, presses and wheel of an editable combo box under
//! `combo_box.interaction` `WinUiComboBox` (windows.md E58, E60, E61, E104,
//! E106).

use iced_core::keyboard::Modifiers;
use iced_core::keyboard::key::Named::{
    self, ArrowDown, ArrowUp, Backspace, End, Enter, Escape, F4, Home, Tab,
};
use native_theme::ComboBoxInteraction;

use super::*;
use crate::widgets::drop_down::tests::held_key;

/// An editable box in its window, whose application shows each text it is
/// told and each option taken.
struct App<'a> {
    r: &'a ResolvedTheme,
    options: &'a [String],
    value: String,
    typed: Picked,
    picked: Picked,
    window: Window<'a>,
}

impl<'a> App<'a> {
    fn new(
        r: &'a ResolvedTheme,
        options: &'a [String],
        value: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (typed, picked) = (Picked::default(), Picked::default());
        let ours = combo_box(r, options, value, &typed, &picked)?;
        let window = Window::new(framed(ours, None), SIZE)?;
        Ok(Self {
            r,
            options,
            value: value.to_owned(),
            typed,
            picked,
            window,
        })
    }

    /// Sends `event` and shows what the box told: whether the event was the
    /// box's.
    fn send(
        &mut self,
        event: Event,
        cursor: mouse::Cursor,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let before = (self.typed.borrow().len(), self.picked.borrow().len());
        let captured = send(&mut self.window, event, cursor);
        if self.typed.borrow().len() > before.0 {
            self.value = self.typed.borrow().last().cloned().unwrap_or_default();
        }
        if self.picked.borrow().len() > before.1 {
            self.value = self.picked.borrow().last().cloned().unwrap_or_default();
        }
        let ours = combo_box(self.r, self.options, &self.value, &self.typed, &self.picked)?;
        self.window.rebuild(framed(ours, None));
        let _ = self.window.redraw_at(Instant::now());
        Ok(captured)
    }

    /// What is selected of the text, or the caret's place twice.
    fn selection(&self) -> Option<(usize, usize)> {
        let combo = self.window.tree.children.first()?;
        let (_, caret) =
            input_of::<<iced::Renderer as text::Renderer>::Paragraph>(combo.children.first()?)?;
        Some(match caret.state(&Value::new(&self.value)) {
            cursor::State::Index(at) => (at, at),
            cursor::State::Selection { start, end } => (start, end),
        })
    }
}

fn names() -> Vec<String> {
    ["Alpha", "Bravo", "Beta", "Charlie"]
        .map(str::to_owned)
        .to_vec()
}

fn theme() -> ResolvedTheme {
    let mut r = kde();
    r.combo_box.interaction = Some(ComboBoxInteraction::WinUiComboBox);
    r
}

fn key(named: Named, modifiers: Modifiers) -> Event {
    held_key(keyboard::Key::Named(named), None, false, modifiers)
}

fn plain(named: Named) -> Event {
    key(named, Modifiers::empty())
}

fn typed(letter: &str) -> Event {
    key_event(keyboard::Key::Character(letter.into()), Some(letter), false)
}

/// What a row of the tables below is: the text at the focus, the keys in
/// turn, the text they leave, what is selected of it, whether the list is
/// open, the options taken and whether the last key was the box's.
type Case = (
    &'static str,
    Vec<Event>,
    &'static str,
    (usize, usize),
    bool,
    &'static [&'static str],
    bool,
);

fn run(cases: Vec<Case>) -> TestResult {
    let (r, all) = (theme(), names());
    for (value, events, text, selection, open, picks, captures) in cases {
        let what = format!("{value:?}, {events:?}");
        let mut app = App::new(&r, &all, value)?;
        app.window.focus(ID);
        let mut captured = false;
        for event in events {
            captured = app.send(event, mouse::Cursor::Unavailable)?;
        }
        assert_eq!(app.value, text, "{what}: text");
        assert_eq!(app.selection(), Some(selection), "{what}: selection");
        assert_eq!(is_open(&app.window), open, "{what}: open");
        assert_eq!(*app.picked.borrow(), picks, "{what}: taken");
        assert_eq!(captured, captures, "{what}: captured");
        assert_eq!(
            app.window.focused(),
            Some(widget::Id::new(ID)),
            "{what}: focus"
        );
    }
    Ok(())
}

/// Closed (E58): Down, Up, with Alt or without, and F4 open the list,
/// typing completes the text and opens nothing, Enter and Tab take the
/// option the text is, Tab going on, and Escape brings back the text there
/// was. Without the rule no text would be completed and the list would show
/// with the focus. That Backspace completes nothing, and that Enter on a
/// text that is no option goes on, is the connector's choice.
#[test]
fn closed_keys_open_complete_take_and_bring_back() -> TestResult {
    run(vec![
        (
            "Charlie",
            vec![plain(ArrowDown)],
            "Charlie",
            (7, 7),
            true,
            &[],
            true,
        ),
        (
            "Charlie",
            vec![plain(ArrowUp)],
            "Charlie",
            (7, 7),
            true,
            &[],
            true,
        ),
        (
            "Charlie",
            vec![key(ArrowDown, Modifiers::ALT)],
            "Charlie",
            (7, 7),
            true,
            &[],
            true,
        ),
        (
            "Charlie",
            vec![key(ArrowUp, Modifiers::ALT)],
            "Charlie",
            (7, 7),
            true,
            &[],
            true,
        ),
        (
            "Charlie",
            vec![plain(F4)],
            "Charlie",
            (7, 7),
            true,
            &[],
            true,
        ),
        ("", vec![typed("b")], "Bravo", (1, 5), false, &[], true),
        (
            "",
            vec![typed("b"), typed("e")],
            "Beta",
            (2, 4),
            false,
            &[],
            true,
        ),
        ("", vec![typed("x")], "x", (1, 1), false, &[], true),
        (
            "",
            vec![typed("b"), plain(Backspace)],
            "B",
            (1, 1),
            false,
            &[],
            true,
        ),
        (
            "",
            vec![typed("b"), plain(Enter)],
            "Bravo",
            (1, 5),
            false,
            &["Bravo"],
            true,
        ),
        (
            "",
            vec![typed("b"), plain(Tab)],
            "Bravo",
            (1, 5),
            false,
            &["Bravo"],
            false,
        ),
        (
            "",
            vec![typed("x"), plain(Enter)],
            "x",
            (1, 1),
            false,
            &[],
            false,
        ),
        (
            "Charlie",
            vec![plain(Enter)],
            "Charlie",
            (7, 7),
            false,
            &[],
            false,
        ),
        (
            "Charlie",
            vec![typed("x"), plain(Escape)],
            "Charlie",
            (7, 7),
            false,
            &[],
            true,
        ),
        (
            "Charlie",
            vec![plain(Escape)],
            "Charlie",
            (7, 7),
            false,
            &[],
            false,
        ),
    ])
}

/// In the list F4 opened (E104, E106): Up and Down, with Alt or without,
/// write their row into the text, Enter, F4 and Tab take it, Escape brings
/// back the text of the opening, a typed letter is completed and marks its
/// row, and a text that is no option is the application's. As a plain box
/// F4, Alt+Up and Tab would take nothing. That the caret then stands at the
/// text's end is the connector's choice.
#[test]
fn open_keys_write_take_and_bring_back() -> TestResult {
    let open = |keys: Vec<Event>| [vec![plain(F4)], keys].concat();
    let up = || plain(ArrowUp);
    run(vec![
        ("Charlie", open(vec![up()]), "Beta", (4, 4), true, &[], true),
        (
            "Charlie",
            open(vec![key(ArrowUp, Modifiers::ALT)]),
            "Beta",
            (4, 4),
            true,
            &[],
            true,
        ),
        (
            "Charlie",
            open(vec![plain(ArrowDown)]),
            "Charlie",
            (7, 7),
            true,
            &[],
            true,
        ),
        (
            "Charlie",
            open(vec![up(), plain(Enter)]),
            "Beta",
            (4, 4),
            false,
            &["Beta"],
            true,
        ),
        (
            "Charlie",
            open(vec![up(), plain(F4)]),
            "Beta",
            (4, 4),
            false,
            &["Beta"],
            true,
        ),
        (
            "Charlie",
            open(vec![up(), plain(Tab)]),
            "Beta",
            (4, 4),
            false,
            &["Beta"],
            false,
        ),
        (
            "Charlie",
            open(vec![up(), up(), plain(Escape)]),
            "Charlie",
            (7, 7),
            false,
            &[],
            true,
        ),
        (
            "",
            open(vec![typed("b"), plain(Enter)]),
            "Bravo",
            (5, 5),
            false,
            &["Bravo"],
            true,
        ),
        (
            "Charlie",
            open(vec![typed("x"), plain(Enter)]),
            "Charliex",
            (8, 8),
            false,
            &[],
            true,
        ),
    ])
}

/// A letter typed while the list is open marks the row that completes it
/// (E106); Home and End are the text's. Without the rule the list would stay
/// on its first row, and Escape after a taken row would bring back the text
/// before it.
#[test]
fn a_letter_marks_its_row_and_a_taken_row_is_kept() -> TestResult {
    let (r, all) = (theme(), names());
    let mut app = App::new(&r, &all, "")?;
    app.window.focus(ID);
    let away = mouse::Cursor::Unavailable;
    let current = |app: &App<'_>| state(&app.window).and_then(|s| s.list.current.get());
    assert!(app.send(plain(F4), away)?);
    assert_eq!(current(&app), Some(0), "the first where none is chosen");
    let _ = app.send(typed("c"), away)?;
    assert_eq!(current(&app), Some(3));
    for named in [Home, End] {
        let _ = app.send(plain(named), away)?;
        assert_eq!(current(&app), Some(3), "{named:?}");
    }
    assert!(app.send(plain(Enter), away)?);
    assert_eq!(app.value, "Charlie");
    let _ = app.send(plain(Escape), away)?;
    assert_eq!(app.value, "Charlie", "Escape after a row taken");
    Ok(())
}

/// The list opens at the release over the arrow's column alone, not over the
/// text (E60), and the wheel over the focused box chooses the next row
/// (E61).
#[test]
fn the_arrow_opens_at_the_release() -> TestResult {
    let (r, all) = (theme(), names());
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    for on_arrow in [true, false] {
        let mut app = App::new(&r, &all, "Alpha")?;
        let at = field(&app.window).ok_or("no field")?;
        let look = drop_down_look(&r)?;
        let size = look.text_size.ok_or("no text size")?;
        let column = look.edit_column_in(at, size);
        let to = if on_arrow {
            column.center()
        } else {
            Point::new(at.x + 20.0, at.center_y())
        };
        let to = mouse::Cursor::Available(to);
        let _ = app.send(press.clone(), to)?;
        assert!(!is_open(&app.window), "{on_arrow}: at the press");
        let _ = app.send(release.clone(), to)?;
        assert_eq!(is_open(&app.window), on_arrow, "at the release");
        if on_arrow {
            continue;
        }
        let down = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
        });
        assert!(app.send(down, to)?, "the wheel");
        assert_eq!(*app.picked.borrow(), ["Bravo"]);
    }
    Ok(())
}
