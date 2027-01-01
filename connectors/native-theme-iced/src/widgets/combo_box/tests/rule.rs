//! The keys of an editable combo box by the platform
//! `combo_box.interaction` names.

use iced_core::keyboard::key::Named;
use native_theme::ComboBoxInteraction;

use super::*;

/// Focused, its text Charlie, AppKit's box stays closed until Down opens
/// it; Alt+Down, F4 and typing do not (F2I-5.2), and no key chooses while
/// it is closed; GTK's no key opens (not measured). Where no interaction is
/// stated the list shows with the focus, as iced's own; without the rules
/// these two would too.
#[test]
fn closed_keys_open_or_type_by_platform() -> TestResult {
    let all: Vec<String> = ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        .map(str::to_owned)
        .to_vec();
    for (interaction, follows) in [
        (Some(ComboBoxInteraction::NsPopUpButton), false),
        (Some(ComboBoxInteraction::GtkDropDown), false),
        (None, true),
    ] {
        let appkit = interaction == Some(ComboBoxInteraction::NsPopUpButton);
        let mut r = kde();
        r.combo_box.interaction = interaction;
        for (name, event) in k185_keys() {
            let (typed, picked) = (Picked::default(), Picked::default());
            let ours = combo_box(&r, &all, "Charlie", &typed, &picked)?;
            let mut window = Window::new(framed(ours, None), SIZE)?;
            window.focus(ID);
            let _ = window.redraw_at(Instant::now());
            let what = format!("{interaction:?}, {name}");
            assert_eq!(is_open(&window), follows, "{what}: at the focus");
            if follows {
                continue;
            }
            let captured = send(&mut window, event, mouse::Cursor::Unavailable);
            let opens = appkit && name == "Down";
            assert_eq!(is_open(&window), opens, "{what}: open");
            assert!(captured || !opens, "{what}: passed on");
            let types = matches!(name, "Space" | "D");
            assert_eq!(!typed.borrow().is_empty(), types, "{what}: typed");
            assert!(picked.borrow().is_empty(), "{what}: chose");
        }
    }
    Ok(())
}

/// What is selected of `text`, the field's, or the caret's place twice.
fn selection(window: &Window<'_>, text: &str) -> Option<(usize, usize)> {
    let combo = window.tree.children.first()?;
    let (_, caret) =
        input_of::<<iced::Renderer as text::Renderer>::Paragraph>(combo.children.first()?)?;
    Some(match caret.state(&Value::new(text)) {
        cursor::State::Index(at) => (at, at),
        cursor::State::Selection { start, end } => (start, end),
    })
}

/// The middle of the arrow's column.
fn arrow(window: &Window<'_>, r: &ResolvedTheme) -> Result<Point, Box<dyn std::error::Error>> {
    let at = field(window).ok_or("no field")?;
    let look = drop_down_look(r)?;
    let size = look.text_size.ok_or("no text size")?;
    Ok(look.edit_column_in(at, size).center())
}

/// The press on the arrow of GTK's box takes the focus from the field, whose
/// caret stays, and opens nothing; the release opens the list on its first
/// row, not on the text's, the field without the focus, so that a letter
/// types nothing. As it closes, by Escape, a second press, a row clicked or
/// one taken by the keys, the field has the focus, all of its text selected
/// (GN-92.22).
#[test]
fn gtks_arrow_takes_the_focus_and_gives_it_to_the_field() -> TestResult {
    let all: Vec<String> = ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        .map(str::to_owned)
        .to_vec();
    let mut r = kde();
    r.combo_box.interaction = Some(ComboBoxInteraction::GtkDropDown);
    let cases: [(&str, &[Named], &[&str]); 6] = [
        ("Escape", &[Named::Escape], &[]),
        ("a second press", &[], &[]),
        ("a click on a row", &[], &["Delta"]),
        ("Enter", &[Named::Enter], &["Alpha"]),
        ("Down, Enter", &[Named::ArrowDown, Named::Enter], &["Bravo"]),
        (
            "End, Up, Enter",
            &[Named::End, Named::ArrowUp, Named::Enter],
            &["Delta"],
        ),
    ];
    for focused in [false, true] {
        for (how, keys, want) in cases {
            let what = format!("{how}, the field focused {focused}");
            let (typed, picked) = (Picked::default(), Picked::default());
            let ours = combo_box(&r, &all, "Charlie", &typed, &picked)?;
            let mut window = Window::new(framed(ours, None), SIZE)?;
            if focused {
                window.focus(ID);
            }
            window.operate(&mut widget::operation::text_input::move_cursor_to::<()>(
                widget::Id::new(ID),
                2,
            ));
            let position = arrow(&window, &r)?;
            let to = mouse::Cursor::Available(position);
            let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
            let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
            assert!(send(&mut window, down, to), "{what}: the press");
            assert!(!is_open(&window), "{what}: the press opens nothing");
            assert_eq!(window.focused(), None, "{what}: the field's focus");
            assert!(window.holds_focus(), "{what}: the arrow's focus");
            assert!(send(&mut window, up, to), "{what}: the release");
            let _ = window.redraw_at(Instant::now());
            assert!(is_open(&window), "{what}: the release opens");
            let current = state(&window).and_then(|s| s.list.current.get());
            assert_eq!(current, Some(0), "{what}: the first row");
            assert!(letter(&mut window, "x"), "{what}: a letter is the list's");
            assert!(typed.borrow().is_empty(), "{what}: a letter types");
            assert_eq!(selection(&window, "Charlie"), Some((2, 2)), "{what}");

            match how {
                "a second press" => {
                    let _ = press(&mut window, position);
                }
                "a click on a row" => {
                    let (_, rows) = list(&mut window).ok_or("no list")?;
                    let row = rows.height / 5.0;
                    let delta = Point::new(rows.center_x(), rows.y + 3.5 * row);
                    let _ = press(&mut window, delta);
                }
                _ => {
                    for key in keys {
                        assert!(named(&mut window, *key), "{what}: {key:?}");
                    }
                }
            }
            assert!(!is_open(&window), "{what}: closed");
            assert_eq!(*picked.borrow(), want, "{what}: taken");
            let text = want.first().copied().unwrap_or("Charlie");
            let ours = combo_box(&r, &all, text, &typed, &picked)?;
            window.rebuild(framed(ours, None));
            let _ = window.redraw_at(Instant::now());
            assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{what}");
            let whole = Some((0, text.len()));
            assert_eq!(selection(&window, text), whole, "{what}: selected");
        }
    }
    Ok(())
}

/// A press let go beside GTK's arrow opens nothing and leaves the focus on
/// the arrow, from which Shift+Tab goes back to the field; a press on the text
/// gives it the focus.
#[test]
fn gtks_arrow_let_go_beside_it_keeps_the_focus() -> TestResult {
    let all = fruit();
    let mut r = kde();
    r.combo_box.interaction = Some(ComboBoxInteraction::GtkDropDown);
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "Banana", &typed, &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let position = arrow(&window, &r)?;
    let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let beside = mouse::Cursor::Available(Point::new(390.0, 5.0));
    for by_tab in [true, false] {
        let _ = send(
            &mut window,
            down.clone(),
            mouse::Cursor::Available(position),
        );
        let _ = send(&mut window, up.clone(), beside);
        assert!(!is_open(&window), "{by_tab}");
        assert_eq!(window.focused(), None, "{by_tab}");
        assert!(window.holds_focus(), "{by_tab}");
        if by_tab {
            window.operate_chained(widget::operation::focusable::focus_previous::<()>());
        } else {
            let at = field(&window).ok_or("no field")?;
            let _ = press(&mut window, Point::new(at.x + 20.0, at.center_y()));
        }
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{by_tab}");
        let beside = state(&window).map(|s| s.beside);
        assert_eq!(beside, Some(Beside::Nowhere), "{by_tab}");
    }
    Ok(())
}

/// AppKit's list open on the text's row: Down moves and stops at the last,
/// a letter is typed and leaves it open, Escape closes it, Enter takes the
/// row once, and the field keeps the focus through all.
#[test]
fn appkits_open_list_moves_and_takes() -> TestResult {
    let all = fruit();
    let mut r = kde();
    r.combo_box.interaction = Some(ComboBoxInteraction::NsPopUpButton);
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "Banana", &typed, &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    let current = |window: &Window<'_>| state(window).and_then(|s| s.list.current.get());
    assert!(named(&mut window, Named::ArrowDown));
    assert_eq!(current(&window), Some(1), "opened on Banana");
    assert!(letter(&mut window, "x"));
    assert_eq!(typed.borrow().len(), 1);
    assert!(is_open(&window), "a letter closes nothing");
    for _ in 0..2 {
        assert!(named(&mut window, Named::ArrowDown));
        assert_eq!(current(&window), Some(2));
    }
    assert!(named(&mut window, Named::Escape));
    assert!(!is_open(&window), "Escape");
    assert!(picked.borrow().is_empty());
    assert!(named(&mut window, Named::ArrowDown));
    assert!(named(&mut window, Named::ArrowUp));
    assert!(named(&mut window, Named::Enter));
    assert!(!is_open(&window), "Enter");
    assert_eq!(*picked.borrow(), ["Apple"]);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    Ok(())
}
