//! The keys, presses and wheel of a drop-down under `combo_box.interaction`
//! `WinUiComboBox` (windows.md E56, E57, E59 to E61, E103, E105).

use iced_core::keyboard::Modifiers;
use iced_core::keyboard::key::Named;
use native_theme::ComboBoxInteraction;

use super::*;

/// kde-breeze with WinUI's interaction in place of its own.
fn theme() -> ResolvedTheme {
    let mut r = kde();
    r.combo_box.interaction = Some(ComboBoxInteraction::WinUiComboBox);
    r
}

fn names() -> Vec<String> {
    ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        .map(str::to_owned)
        .to_vec()
}

fn key(named: Named, modifiers: Modifiers) -> Event {
    let text = (named == Named::Space).then_some(" ");
    held_key(keyboard::Key::Named(named), text, false, modifiers)
}

fn plain(named: Named) -> Event {
    key(named, Modifiers::empty())
}

fn typed(letter: &str) -> Event {
    key_event(keyboard::Key::Character(letter.into()), Some(letter), false)
}

/// Ctrl and a letter, an application's shortcut.
fn shortcut() -> Event {
    let s = keyboard::Key::Character("s".into());
    held_key(s, None, false, Modifiers::CTRL)
}

fn is_open(window: &Window<'_>) -> bool {
    state(window).is_some_and(|s| s.list.open)
}

fn current(window: &Window<'_>) -> Option<usize> {
    state(window).and_then(|s| s.list.current.get())
}

/// Closed and focused (E56, E57): which keys open the list, which choose at
/// once and what, and which go on. With Qt's keys the page keys would choose
/// and Enter go on; with none, as where no interaction is stated, nothing
/// would be chosen. That Up with no row chosen changes nothing is the
/// connector's choice.
#[test]
fn closed_keys_open_choose_or_go_on() -> TestResult {
    use Named::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, End, Enter, Escape, F4, Home, PageDown, PageUp,
        Space,
    };
    type Case = (
        Vec<Event>,
        Option<usize>,
        bool,
        &'static [&'static str],
        bool,
    );
    let cases: Vec<Case> = vec![
        (vec![plain(Enter)], Some(2), true, &[], true),
        (vec![plain(Space)], Some(2), true, &[], true),
        (vec![plain(F4)], Some(2), true, &[], true),
        (
            vec![key(ArrowDown, Modifiers::ALT)],
            Some(2),
            true,
            &[],
            true,
        ),
        (vec![key(ArrowUp, Modifiers::ALT)], Some(2), true, &[], true),
        (vec![key(F4, Modifiers::CTRL)], Some(2), false, &[], false),
        (vec![plain(ArrowDown)], Some(2), false, &["Delta"], true),
        (vec![plain(ArrowUp)], Some(2), false, &["Bravo"], true),
        (vec![plain(Home)], Some(2), false, &["Alpha"], true),
        (vec![plain(End)], Some(2), false, &["Echo"], true),
        (vec![plain(ArrowDown)], Some(4), false, &[], true),
        (vec![plain(ArrowUp)], Some(0), false, &[], true),
        (vec![plain(ArrowDown)], None, false, &["Alpha"], true),
        (vec![plain(ArrowUp)], None, false, &[], true),
        (vec![plain(PageDown)], Some(2), false, &[], false),
        (vec![plain(PageUp)], Some(2), false, &[], false),
        (vec![plain(ArrowLeft)], Some(2), false, &[], false),
        (vec![plain(ArrowRight)], Some(2), false, &[], false),
        (vec![plain(Escape)], Some(2), false, &[], false),
        (vec![typed("b")], Some(2), false, &["Bravo"], true),
        (vec![typed("z")], Some(2), false, &[], true),
        (vec![shortcut()], Some(2), false, &[], false),
        // While a word is open Enter does nothing and Space is a letter.
        (vec![typed("z"), plain(Enter)], Some(2), false, &[], true),
        (vec![typed("z"), plain(Space)], Some(2), false, &[], true),
    ];
    let (r, all) = (theme(), names());
    for (events, chosen, open, picks, captures) in cases {
        let picked = Picked::default();
        let selected = chosen.and_then(|row| all.get(row));
        let ours = drop_down(&r, &all, selected, &picked)?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        window.focus(ID);
        let mut captured = false;
        for event in &events {
            captured = send(&mut window, event.clone(), mouse::Cursor::Unavailable);
        }
        let what = format!("{chosen:?}, {events:?}");
        assert_eq!(is_open(&window), open, "{what}: open");
        assert_eq!(captured, captures, "{what}: captured");
        assert_eq!(*picked.borrow(), picks, "{what}: chosen");
    }
    Ok(())
}

/// Keys in turn in the list F4 opened (E59, E103, E105), Charlie chosen
/// unless it says none is: what they leave current, whether the list is
/// open, what was chosen and whether the last key was the list's. Only Enter
/// and Space take the focused row; a letter chooses at once and the search
/// starts from the chosen row, which this window's application never
/// changes. Under AppKit's keys Home and F4 would do nothing and b would
/// choose nothing.
#[test]
fn open_keys_move_take_choose_and_close() -> TestResult {
    use Named::{
        ArrowDown, ArrowLeft, ArrowUp, End, Enter, Escape, F4, Home, PageDown, PageUp, Space, Tab,
    };
    type Case = (
        Vec<Event>,
        Option<usize>,
        bool,
        &'static [&'static str],
        bool,
    );
    let cases: Vec<Case> = vec![
        (vec![], Some(2), true, &[], true),
        (vec![plain(ArrowDown)], Some(3), true, &[], true),
        (vec![plain(ArrowDown); 4], Some(4), true, &[], true),
        (vec![plain(ArrowUp); 4], Some(0), true, &[], true),
        (vec![plain(Home)], Some(0), true, &[], true),
        (vec![plain(End)], Some(4), true, &[], true),
        (vec![plain(PageDown)], Some(4), true, &[], true),
        (vec![plain(PageUp)], Some(0), true, &[], true),
        (vec![plain(ArrowLeft)], Some(2), true, &[], true),
        (vec![key(F4, Modifiers::SHIFT)], Some(2), true, &[], true),
        (vec![shortcut()], Some(2), true, &[], false),
        (
            vec![plain(End), plain(Enter)],
            Some(4),
            false,
            &["Echo"],
            true,
        ),
        (
            vec![plain(Home), plain(Space)],
            Some(0),
            false,
            &["Alpha"],
            true,
        ),
        (vec![plain(End), plain(F4)], Some(4), false, &[], true),
        (
            vec![plain(End), key(ArrowUp, Modifiers::ALT)],
            Some(4),
            false,
            &[],
            true,
        ),
        (
            vec![plain(End), key(ArrowDown, Modifiers::ALT)],
            Some(4),
            false,
            &[],
            true,
        ),
        (vec![plain(End), plain(Tab)], Some(4), false, &[], false),
        (vec![plain(End), plain(Escape)], Some(4), false, &[], true),
        (vec![typed("b")], Some(1), true, &["Bravo"], true),
        (vec![typed("z")], Some(2), true, &[], true),
        (vec![typed("z"), plain(Space)], Some(2), true, &[], true),
        (
            vec![plain(ArrowDown), typed("z"), plain(Enter)],
            Some(3),
            false,
            &["Delta"],
            true,
        ),
    ];
    let (r, all) = (theme(), names());
    for (events, row, open, picks, captures) in cases {
        let picked = Picked::default();
        let ours = drop_down(&r, &all, all.get(2), &picked)?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        window.focus(ID);
        let mut captured = named(&mut window, F4);
        for event in &events {
            captured = send(&mut window, event.clone(), mouse::Cursor::Unavailable);
        }
        let what = format!("{events:?}");
        assert_eq!(current(&window), row, "{what}: current");
        assert_eq!(is_open(&window), open, "{what}: open");
        assert_eq!(captured, captures, "{what}: captured");
        assert_eq!(*picked.borrow(), picks, "{what}: chosen");
    }
    Ok(())
}

/// A letter's row is chosen while the list is open, and Escape brings back
/// the one chosen at the opening; where none was, the letter's stays and the
/// list opened on its first row (E60, E105). Without the opening's row kept
/// Escape would leave Bravo chosen in both.
#[test]
fn escape_brings_back_the_row_of_the_opening() -> TestResult {
    let (r, all) = (theme(), names());
    for (at_opening, back) in [(Some(2), Some("Charlie")), (None, None)] {
        let picked = Picked::default();
        let chosen = at_opening.and_then(|row| all.get(row));
        let ours = drop_down(&r, &all, chosen, &picked)?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        window.focus(ID);
        assert!(named(&mut window, Named::F4));
        assert_eq!(current(&window), at_opening.or(Some(0)), "{at_opening:?}");
        let _ = send(&mut window, typed("b"), mouse::Cursor::Unavailable);
        assert_eq!(*picked.borrow(), ["Bravo"], "{at_opening:?}");
        // The application shows what was chosen.
        window.rebuild(framed(drop_down(&r, &all, all.get(1), &picked)?, None));
        assert!(is_open(&window), "{at_opening:?}: a letter closed it");
        assert!(named(&mut window, Named::Escape));
        assert!(!is_open(&window), "{at_opening:?}");
        let want: Vec<&str> = ["Bravo"].into_iter().chain(back).collect();
        assert_eq!(*picked.borrow(), want, "{at_opening:?}");
    }
    Ok(())
}

/// Ctrl with Enter or Space on the chosen row clears the choice, on another
/// row takes it (E59); without a message of it nothing is told, and the list
/// closes all the same, the connector's choice.
#[test]
fn ctrl_with_enter_or_space_clears_the_chosen_row() -> TestResult {
    let (r, all) = (theme(), names());
    for named_key in [Named::Enter, Named::Space] {
        for (told, moves, messages, picks) in [
            (true, false, 1, vec![]),
            (false, false, 0, vec![]),
            (true, true, 1, vec!["Delta"]),
        ] {
            let picked = Picked::default();
            let mut ours = drop_down(&r, &all, all.get(2), &picked)?;
            if told {
                ours = ours.on_clear(());
            }
            let mut window = Window::new(framed(ours, None), SIZE)?;
            window.focus(ID);
            assert!(named(&mut window, Named::F4));
            if moves {
                assert!(named(&mut window, Named::ArrowDown));
            }
            let (_, sent) = send_told(
                &mut window,
                key(named_key, Modifiers::CTRL),
                mouse::Cursor::Unavailable,
            );
            let what = format!("{named_key:?}, told: {told}, moved: {moves}");
            assert_eq!(sent, messages, "{what}");
            assert!(!is_open(&window), "{what}: open");
            assert_eq!(*picked.borrow(), picks, "{what}");
        }
    }
    Ok(())
}

/// The list opens at the release over the box (E60). The pointer on a row
/// lights it beside the focused one, which keeps its mark and stays Enter's;
/// with the pointer gone both are still lit. With one current row, as Qt's,
/// Alpha alone would be lit and taken.
#[test]
fn the_pointer_lights_a_second_row() -> TestResult {
    let (r, all) = (theme(), names());
    let picked = Picked::default();
    let ours = drop_down(&r, &all, all.get(2), &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let at = mouse::Cursor::Available(field(&window).ok_or("no field")?.center());
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = send(&mut window, press, at);
    assert!(!is_open(&window), "opened at the press");
    let _ = send(&mut window, release, at);
    assert!(is_open(&window), "the release");
    let (_, area) = list(&mut window).ok_or("no list")?;
    let height = area.height / 5.0;
    let in_row = |row: f32| {
        Point::new(
            (area.x + area.width - 6.0).floor(),
            (area.y + (row + 0.5) * height).floor(),
        )
    };
    let fills = |window: &mut Window<'_>, cursor| {
        let pixels = shot_at(window, cursor);
        [0.0, 1.0, 2.0, 3.0, 4.0].map(|row| px(&pixels, in_row(row).x, in_row(row).y))
    };
    let opened = fills(&mut window, mouse::Cursor::Unavailable);
    let lit = |rows: &[Option<[u8; 3]>; 5]| [0, 1, 2, 3, 4].map(|row| rows[row] != opened[4]);
    assert_eq!(lit(&opened), [false, false, true, false, false]);
    for (to, cursor_there) in [(in_row(0.0), true), (Point::new(390.0, 5.0), false)] {
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: to });
        let _ = send(&mut window, moved, mouse::Cursor::Available(to));
        let now = fills(&mut window, mouse::Cursor::Available(to));
        assert_eq!(
            lit(&now),
            [true, false, true, false, false],
            "the pointer on a row: {cursor_there}"
        );
    }
    assert!(named(&mut window, Named::ArrowDown));
    assert!(named(&mut window, Named::Enter));
    assert_eq!(*picked.borrow(), ["Delta"]);
    Ok(())
}

/// Events that reach one view, before the application shows what it was
/// told, go on from the row the one before them chose, and the chosen row
/// taken again tells nothing (the connector's choice: the box tells a change
/// of its choice), but where it asks the application for something. From the
/// view's row two notches would choose Delta twice, and Enter after a letter
/// Bravo twice.
#[test]
fn events_of_one_view_go_on_from_the_row_chosen() -> TestResult {
    use Named::{ArrowDown, Enter, F4};
    let (r, all) = (theme(), names());
    let notch = || {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
        })
    };
    for (events, asks, want) in [
        (vec![notch(), notch()], false, vec!["Delta", "Echo"]),
        (
            vec![plain(ArrowDown), plain(ArrowDown)],
            false,
            vec!["Delta", "Echo"],
        ),
        (
            vec![plain(F4), typed("b"), plain(Enter)],
            false,
            vec!["Bravo"],
        ),
        (vec![plain(F4), plain(Enter)], false, vec![]),
        (vec![plain(F4), plain(Enter)], true, vec!["Charlie"]),
    ] {
        let what = format!("{events:?}, asks: {asks}");
        let picked = Picked::default();
        let ours = drop_down(&r, &all, all.get(2), &picked)?.asks(move |_| asks);
        let mut window = Window::new(framed(ours, None), SIZE)?;
        window.focus(ID);
        let over = mouse::Cursor::Available(field(&window).ok_or("no field")?.center());
        for event in events {
            assert!(send(&mut window, event, over), "{what}: captured");
        }
        assert!(!is_open(&window), "{what}: open");
        assert_eq!(*picked.borrow(), want, "{what}");
    }
    Ok(())
}

/// The wheel over the focused, closed box chooses the next or the previous
/// row, one an event whatever its size, and is used up at an end too; over
/// one without the focus it goes on (E61). Without it every wheel would.
#[test]
fn the_wheel_chooses_over_a_focused_box() -> TestResult {
    let (r, all) = (theme(), names());
    for (focused, chosen, y, pick, captures) in [
        (true, 2, -1.0, Some("Delta"), true),
        (true, 2, -5.0, Some("Delta"), true),
        (true, 2, 1.0, Some("Bravo"), true),
        (true, 4, -1.0, None, true),
        (false, 2, -1.0, None, false),
    ] {
        let picked = Picked::default();
        let ours = drop_down(&r, &all, all.get(chosen), &picked)?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        if focused {
            window.focus(ID);
        }
        let over = mouse::Cursor::Available(field(&window).ok_or("no field")?.center());
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y },
        });
        let captured = send(&mut window, wheel, over);
        let what = format!("focused: {focused}, row {chosen}, {y}");
        assert_eq!(captured, captures, "{what}");
        let want: Vec<&str> = pick.into_iter().collect();
        assert_eq!(*picked.borrow(), want, "{what}");
    }
    Ok(())
}
