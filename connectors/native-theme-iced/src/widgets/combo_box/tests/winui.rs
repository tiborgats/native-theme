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
/// told and each option taken, and where it `filters` offers the options
/// that hold the text it was last told, all of them once one is taken or
/// that text is the `chosen` one's.
struct App<'a> {
    r: &'a ResolvedTheme,
    options: &'a [String],
    filters: bool,
    shown: &'a [String],
    value: String,
    chosen: String,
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
            filters: false,
            shown: options,
            value: value.to_owned(),
            chosen: value.to_owned(),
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
            if self.filters {
                let typed = self.value.to_lowercase();
                let held = |option: &&String| option.to_lowercase().contains(&typed);
                let rows: Vec<String> = self.options.iter().filter(held).cloned().collect();
                self.shown = rows.leak();
            }
        }
        if self.picked.borrow().len() > before.1 {
            self.value = self.picked.borrow().last().cloned().unwrap_or_default();
            self.chosen.clone_from(&self.value);
        }
        if self.value == self.chosen {
            self.shown = self.options;
        }
        let ours = combo_box(self.r, self.shown, &self.value, &self.typed, &self.picked)?;
        self.window.rebuild(framed(ours, None));
        let _ = self.window.redraw_at(Instant::now());
        Ok(captured)
    }

    /// The text the field shows.
    fn text(&self) -> Option<&str> {
        state(&self.window).map(|state| state.draft.text())
    }

    /// What is selected of the text, or the caret's place twice.
    fn selection(&self) -> Option<(usize, usize)> {
        let combo = self.window.tree.children.first()?;
        let (_, caret) =
            input_of::<<iced::Renderer as text::Renderer>::Paragraph>(combo.children.first()?)?;
        Some(match caret.state(&Value::new(self.text()?)) {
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
        assert_eq!(app.text(), Some(text), "{what}: text");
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
/// was, all of it selected, as an emptied text does as it is taken (E121).
/// A letter typed inside the text completes it, and Backspace completes
/// nothing (E123). Without the rule no text would be completed and the list
/// would show with the focus. That Enter on a text that is no option goes
/// on is the connector's choice.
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
            (0, 7),
            false,
            &[],
            true,
        ),
        (
            "Charlie",
            [vec![plain(Backspace); 7], vec![plain(Enter)]].concat(),
            "Charlie",
            (0, 7),
            false,
            &[],
            false,
        ),
        (
            "",
            vec![typed("e"), plain(Home), typed("b")],
            "Beta",
            (1, 4),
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
/// back the text last taken, not one typed before the opening, a typed letter
/// is completed and marks its row, and a text that is no option is the
/// application's, Tab then going on too. Another text written in the place of
/// the one there is selected whole (E121). As a plain box F4, Alt+Up and Tab
/// would take nothing.
#[test]
fn open_keys_write_take_and_bring_back() -> TestResult {
    let open = |keys: Vec<Event>| [vec![plain(F4)], keys].concat();
    let up = || plain(ArrowUp);
    run(vec![
        ("Charlie", open(vec![up()]), "Beta", (0, 4), true, &[], true),
        (
            "Charlie",
            open(vec![key(ArrowUp, Modifiers::ALT)]),
            "Beta",
            (0, 4),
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
            (0, 4),
            false,
            &["Beta"],
            true,
        ),
        (
            "Charlie",
            open(vec![up(), plain(F4)]),
            "Beta",
            (0, 4),
            false,
            &["Beta"],
            true,
        ),
        (
            "Charlie",
            open(vec![up(), plain(Tab)]),
            "Beta",
            (0, 4),
            false,
            &["Beta"],
            false,
        ),
        (
            "Charlie",
            open(vec![up(), up(), plain(Escape)]),
            "Charlie",
            (0, 7),
            false,
            &[],
            true,
        ),
        (
            "Charlie",
            vec![typed("x"), plain(F4), plain(Escape)],
            "Charlie",
            (0, 7),
            false,
            &[],
            true,
        ),
        (
            "",
            open(vec![typed("b"), plain(Enter)]),
            "Bravo",
            (1, 5),
            false,
            &["Bravo"],
            true,
        ),
        (
            "",
            open(vec![typed("b"), plain(Tab)]),
            "Bravo",
            (1, 5),
            false,
            &["Bravo"],
            false,
        ),
        (
            "Charlie",
            open(vec![typed("x"), plain(Tab)]),
            "Charliex",
            (8, 8),
            false,
            &[],
            false,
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

/// What an application that filters its rows by what it is told hears: what
/// is typed, each time, and the option taken; of a text completed or moved
/// to, nothing (E104, E106). Were the whole row told as typed, "a" would
/// leave Alpha alone to move to, and a moving key the row it came to.
#[test]
fn an_application_that_filters_hears_what_is_typed() -> TestResult {
    let (r, all) = (theme(), names());
    let away = mouse::Cursor::Unavailable;
    let current = |app: &App<'_>| state(&app.window).and_then(|s| s.list.current.get());

    let mut app = App::new(&r, &all, "Charlie")?;
    app.filters = true;
    app.window.focus(ID);
    for (named, text, row) in [
        (F4, "Charlie", 3),
        (ArrowUp, "Beta", 2),
        (ArrowUp, "Bravo", 1),
    ] {
        let _ = app.send(plain(named), away)?;
        assert_eq!(app.text(), Some(text));
        assert_eq!(current(&app), Some(row), "{text}");
    }
    let _ = app.send(plain(Escape), away)?;
    assert_eq!(app.text(), Some("Charlie"), "Escape");
    assert!(app.typed.borrow().is_empty(), "a moving key's row told");

    // "b" leaves Bravo and Beta, "be" Beta, and Escape brings back Charlie.
    let _ = app.send(plain(F4), away)?;
    app.window.operate(&mut select_all());
    let _ = app.send(typed("b"), away)?;
    assert_eq!(app.shown.len(), 2, "the rows that hold b");
    assert_eq!(app.text(), Some("Bravo"));
    assert_eq!(current(&app), Some(0), "Bravo among the rows left");
    let _ = app.send(plain(ArrowDown), away)?;
    assert_eq!(app.text(), Some("Beta"));
    let _ = app.send(plain(Escape), away)?;
    assert_eq!(*app.typed.borrow(), ["b", "Charlie"]);
    assert!(app.picked.borrow().is_empty());

    app.window.operate(&mut select_all());
    for letter in ["b", "e"] {
        let _ = app.send(typed(letter), away)?;
    }
    // The "B" kept is the completed Bravo's.
    assert_eq!(app.text(), Some("Beta"));
    let _ = app.send(plain(Enter), away)?;
    assert_eq!(*app.typed.borrow(), ["b", "Charlie", "b", "Be"]);
    assert_eq!(*app.picked.borrow(), ["Beta"]);
    Ok(())
}

/// The Escape that closed the list is the box's until it is let go of
/// (E120), and the wheel over the box does nothing while the list is open
/// (E122). Without it a held Escape would close the dialog round the box
/// too, and the wheel choose behind the list.
#[test]
fn a_held_escape_and_the_wheel_stay_the_open_boxs() -> TestResult {
    let (r, all) = (theme(), names());
    let away = mouse::Cursor::Unavailable;
    let escape = || keyboard::Key::Named(Escape);
    let held = || held_key(escape(), None, true, Modifiers::empty());
    let let_go = Event::Keyboard(keyboard::Event::KeyReleased {
        key: escape(),
        modified_key: escape(),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: Modifiers::empty(),
    });
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    });
    let mut app = App::new(&r, &all, "Charlie")?;
    app.window.focus(ID);
    let _ = app.send(plain(F4), away)?;
    let over = mouse::Cursor::Available(Point::new(40.0, 30.0));
    assert!(app.send(wheel, over)?, "the wheel");
    assert!(is_open(&app.window), "precondition");
    assert!(app.picked.borrow().is_empty(), "the wheel");
    assert!(app.send(plain(Escape), away)?);
    assert!(!is_open(&app.window));
    for (event, kept) in [(held(), true), (let_go, true), (held(), false)] {
        let what = format!("{event:?}");
        assert_eq!(app.send(event, away)?, kept, "{what}");
    }
    Ok(())
}

/// The option a completed text is, is taken however the field loses the
/// focus, by a press elsewhere or by the application (E121), but not as the
/// window loses it, the connectors' choice, and a text that is no option
/// stays the application's. Without it the field would show Bravo and the
/// application never hear of it.
#[test]
fn leaving_the_field_takes_its_option() -> TestResult {
    let (r, all) = (theme(), names());
    let away = mouse::Cursor::Unavailable;
    for by_press in [true, false] {
        let mut app = App::new(&r, &all, "")?;
        app.window.focus(ID);
        let _ = app.send(typed("b"), away)?;
        let _ = app.send(Event::Window(window::Event::Unfocused), away)?;
        let _ = app.send(Event::Window(window::Event::Focused), away)?;
        assert!(app.picked.borrow().is_empty(), "the window's focus");
        if by_press {
            let beside = mouse::Cursor::Available(Point::new(1.0, SIZE.height - 1.0));
            let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
            let _ = app.send(press, beside)?;
        } else {
            app.window
                .operate(&mut widget::operation::focusable::unfocus::<()>());
            let _ = app.window.redraw_at(Instant::now());
        }
        assert_eq!(app.window.focused(), None, "precondition");
        assert_eq!(*app.picked.borrow(), ["Bravo"], "by a press: {by_press}");
    }

    let mut app = App::new(&r, &all, "")?;
    app.window.focus(ID);
    let _ = app.send(typed("x"), away)?;
    app.window
        .operate(&mut widget::operation::focusable::unfocus::<()>());
    let _ = app.window.redraw_at(Instant::now());
    assert!(app.picked.borrow().is_empty(), "no option");
    assert_eq!(*app.typed.borrow(), ["x"]);
    Ok(())
}

/// A pasted text is completed by no row: E58 reads that of what is typed.
/// And once a text that is no option is taken, the option chosen before is
/// told again when it is taken. Completed by its text alone "B" would become
/// Bravo; counted as chosen still, Charlie would be told only once, and the
/// application keep "x".
#[test]
fn a_paste_completes_nothing_and_an_old_option_is_told_again() -> TestResult {
    use crate::widgets::text_field::tests::Clip;
    let (r, all) = (theme(), names());
    let away = mouse::Cursor::Unavailable;

    let mut app = App::new(&r, &all, "")?;
    app.window.focus(ID);
    let mut clip = Clip(Some("B".to_owned()));
    let _ = app
        .window
        .event_with(key(Named::Insert, Modifiers::SHIFT), away, &mut clip);
    assert_eq!(*app.typed.borrow(), ["B"]);
    assert_eq!(app.text(), Some("B"));

    let mut app = App::new(&r, &all, "Charlie")?;
    app.window.focus(ID);
    app.window.operate(&mut select_all());
    for event in [typed("x"), plain(Enter)] {
        let _ = app.send(event, away)?;
    }
    assert_eq!(app.text(), Some("x"));
    assert!(app.picked.borrow().is_empty());
    for named in [F4, ArrowDown, ArrowDown, ArrowDown, ArrowDown, Enter] {
        let _ = app.send(plain(named), away)?;
    }
    assert_eq!(*app.picked.borrow(), ["Charlie"]);
    Ok(())
}

/// Closing the list takes the row moved to (E104) also where another has its
/// text and where the application has shown nothing since, and the row
/// taken is the one the list opens on next; taken again it tells nothing.
/// Found by its text the second Beta would be the first, and found in the
/// view before the keys the row taken would be Charlie.
#[test]
fn the_row_moved_to_is_taken() -> TestResult {
    let (r, away) = (theme(), mouse::Cursor::Unavailable);
    let all = ["Alpha", "Beta", "Beta", "Charlie"]
        .map(str::to_owned)
        .to_vec();
    let current = |app: &App<'_>| state(&app.window).and_then(|s| s.list.current.get());
    let mut app = App::new(&r, &all, "Beta")?;
    app.window.focus(ID);
    for (named, picks) in [
        (F4, 0),
        (ArrowDown, 0),
        (Enter, 1),
        (F4, 1),
        (Enter, 1),
        (F4, 1),
    ] {
        let _ = app.send(plain(named), away)?;
        assert_eq!(app.picked.borrow().len(), picks, "{named:?}");
    }
    assert_eq!(current(&app), Some(2), "the second Beta");

    let mut app = App::new(&r, &all, "Charlie")?;
    app.window.focus(ID);
    for named in [F4, ArrowUp, Enter] {
        let _ = send(&mut app.window, plain(named), away);
    }
    assert_eq!(*app.picked.borrow(), ["Beta"]);
    Ok(())
}

/// A text the application changed itself while the field holds the focus is
/// its own: neither Enter, Escape, Tab nor leaving the box brings another
/// back or takes an option. Without the box taking it as the text last taken
/// "Charlie" would come back in place of the emptied text, and Alpha, which
/// the application chose, be told to it again.
#[test]
fn the_applications_own_text_is_left_alone() -> TestResult {
    let (r, all) = (theme(), names());
    let away = mouse::Cursor::Unavailable;
    for value in ["", "Alpha"] {
        for key in [Some(Enter), Some(Escape), Some(Tab), None] {
            let what = format!("{value:?}, {key:?}");
            let mut app = App::new(&r, &all, "Bravo")?;
            app.window.focus(ID);
            for named in [F4, ArrowDown, ArrowDown, Enter] {
                let _ = app.send(plain(named), away)?;
            }
            assert_eq!(*app.picked.borrow(), ["Charlie"], "{what}: precondition");
            value.clone_into(&mut app.value);
            app.shown = app.options;
            let ours = combo_box(app.r, app.shown, &app.value, &app.typed, &app.picked)?;
            app.window.rebuild(framed(ours, None));
            let _ = app.window.redraw_at(Instant::now());
            if let Some(named) = key {
                let _ = app.send(plain(named), away)?;
            }
            app.window
                .operate(&mut widget::operation::focusable::unfocus::<()>());
            let _ = app.window.redraw_at(Instant::now());
            assert_eq!(app.text(), Some(value), "{what}");
            assert_eq!(*app.picked.borrow(), ["Charlie"], "{what}");
            assert!(app.typed.borrow().is_empty(), "{what}");
        }
    }
    Ok(())
}

/// The operation that selects the field's whole text.
fn select_all() -> impl Operation {
    widget::operation::text_input::select_all::<()>(widget::Id::new(ID))
}

/// The press on the arrow moves neither the focus nor the caret, the field
/// focused or not; the release opens the list with the focus in the field,
/// all of its text selected, a finger's with the caret at its end (W-127).
/// Were the press the field's, as Qt's is, its caret would go to the end.
/// The second press leaves the list open and its release closes it, all of
/// the text selected again; were it a press beside the list, it would close
/// it and its release open it anew.
#[test]
fn the_arrow_s_release_selects_the_text() -> TestResult {
    let (r, all) = (theme(), names());
    for (focused, by_finger, want) in [(false, false, 0), (true, false, 0), (false, true, 5)] {
        let what = format!("focused {focused}, a finger {by_finger}");
        let mut app = App::new(&r, &all, "Bravo")?;
        if focused {
            app.window.focus(ID);
        }
        let at = field(&app.window).ok_or("no field")?;
        let look = drop_down_look(&r)?;
        let size = look.text_size.ok_or("no text size")?;
        let position = look.edit_column_in(at, size).center();
        let to = mouse::Cursor::Available(position);
        app.window
            .operate(&mut widget::operation::text_input::move_cursor_to::<()>(
                widget::Id::new(ID),
                2,
            ));
        let id = touch::Finger(0);
        let [press, release] = if by_finger {
            [
                Event::Touch(touch::Event::FingerPressed { id, position }),
                Event::Touch(touch::Event::FingerLifted { id, position }),
            ]
        } else {
            [
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ]
        };
        assert!(app.send(press.clone(), to)?, "{what}: the press");
        assert_eq!(app.window.holds_focus(), focused, "{what}: the press");
        assert_eq!(app.selection(), Some((2, 2)), "{what}: the press");
        for open in [true, false] {
            if !open {
                assert!(app.send(press.clone(), to)?, "{what}: the second press");
                assert!(is_open(&app.window), "{what}: the second press");
            }
            assert!(app.send(release.clone(), to)?, "{what}: the release");
            assert_eq!(is_open(&app.window), open, "{what}");
            assert_eq!(app.window.focused(), Some(widget::Id::new(ID)), "{what}");
            assert_eq!(app.selection(), Some((want, 5)), "{what}");
        }
        assert!(app.picked.borrow().is_empty(), "{what}: chose");
    }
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
