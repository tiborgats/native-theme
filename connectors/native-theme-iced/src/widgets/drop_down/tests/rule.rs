//! The keys and presses of a drop-down by the platform
//! `combo_box.interaction` names.

use iced_core::keyboard::Modifiers;
use iced_core::keyboard::key::Named;
use native_theme::ComboBoxInteraction;

use super::*;

const GTK: Option<ComboBoxInteraction> = Some(ComboBoxInteraction::GtkDropDown);
const NS: Option<ComboBoxInteraction> = Some(ComboBoxInteraction::NsPopUpButton);

/// kde-breeze with `interaction` in place of its own.
fn theme(interaction: Option<ComboBoxInteraction>) -> ResolvedTheme {
    let mut r = kde();
    r.combo_box.interaction = interaction;
    r
}

fn names() -> Vec<String> {
    ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        .map(str::to_owned)
        .to_vec()
}

fn key(named: Named, modifiers: Modifiers) -> Event {
    held_key(keyboard::Key::Named(named), None, false, modifiers)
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

fn moved_to(window: &mut Window<'_>, at: Point) {
    let moved = Event::Mouse(mouse::Event::CursorMoved { position: at });
    let _ = send(window, moved, mouse::Cursor::Available(at));
}

/// Closed and focused, Charlie chosen: Space and Enter open GTK's list
/// (GN-83.6), Space, Down and Alt+Down AppKit's (F2I-5.1); every other key
/// goes on and no key chooses another row. Without the rules none would
/// open it, as where no interaction is stated.
#[test]
fn closed_keys_open_by_platform() -> TestResult {
    let all = names();
    let cases: [(_, &[&str]); 3] = [
        (GTK, &["Space", "Enter"]),
        (NS, &["Space", "Down", "Alt+Down"]),
        (None, &[]),
    ];
    for (interaction, opening) in cases {
        let r = theme(interaction);
        for (name, event) in k185_keys() {
            let picked = Picked::default();
            let ours = drop_down(&r, &all, all.get(2), &picked)?;
            let mut window = Window::new(framed(ours, None), SIZE)?;
            window.focus(ID);
            let captured = send(&mut window, event, mouse::Cursor::Unavailable);
            let opens = opening.contains(&name);
            let what = format!("{interaction:?}, {name}");
            assert_eq!(is_open(&window), opens, "{what}: open");
            assert_eq!(captured, opens, "{what}: captured");
            assert!(picked.borrow().is_empty(), "{what}: chose");
        }
    }
    Ok(())
}

/// Keys in turn in the list Space opened, Charlie chosen: what the last
/// leaves current, whether the list is still open, what was chosen and
/// whether the last key was the list's. AppKit's is a menu opened on the
/// chosen row (MENUS-5.1, F2I-11.1, F2I-11.2). GTK's (GN-86.2) opens with
/// the focus on its first row; an arrow marks the focused row before it
/// moves, Enter takes the marked one, the chosen one leaving the value as it
/// is, Tab moves the focus alone, and the mark stays over Escape; the
/// connector's choice there is Page Up below the first row. That a key no
/// row reads does nothing in an open list, Ctrl and a letter going on, is
/// the connector's choice too.
#[test]
fn open_keys_move_take_and_close_by_platform() -> TestResult {
    use Named::{
        ArrowDown, ArrowRight, ArrowUp, End, Enter, Escape, Home, PageDown, PageUp, Space, Tab,
    };
    type Case = (Vec<Event>, Option<usize>, bool, Option<&'static str>, bool);
    let plain = |named| key(named, Modifiers::empty());
    let ns: Vec<Case> = vec![
        (vec![], Some(2), true, None, true),
        (vec![plain(ArrowDown)], Some(3), true, None, true),
        (vec![plain(ArrowUp)], Some(1), true, None, true),
        (vec![plain(ArrowDown); 4], Some(4), true, None, true),
        (vec![plain(ArrowUp); 4], Some(0), true, None, true),
        (vec![typed("b")], Some(1), true, None, true),
        (vec![typed("z")], Some(2), true, None, true),
        (vec![plain(Home)], Some(2), true, None, true),
        (vec![plain(End)], Some(2), true, None, true),
        (vec![plain(Space)], Some(2), true, None, true),
        (vec![shortcut()], Some(2), true, None, false),
        (vec![plain(Escape)], Some(2), false, None, true),
        (
            vec![plain(ArrowDown), plain(Enter)],
            Some(3),
            false,
            Some("Delta"),
            true,
        ),
    ];
    let gtk: Vec<Case> = vec![
        (vec![], Some(0), true, None, true),
        (vec![plain(ArrowDown)], Some(0), true, None, true),
        (vec![plain(ArrowDown); 2], Some(1), true, None, true),
        (vec![plain(ArrowDown); 9], Some(4), true, None, true),
        (
            vec![plain(ArrowDown), plain(ArrowDown), plain(ArrowUp)],
            Some(0),
            true,
            None,
            true,
        ),
        (vec![plain(PageDown)], Some(4), true, None, true),
        (vec![plain(End), plain(PageUp)], Some(0), true, None, true),
        (vec![plain(Tab)], Some(1), true, None, true),
        (vec![plain(Tab); 5], Some(0), true, None, true),
        (vec![key(Tab, Modifiers::SHIFT)], Some(4), true, None, true),
        (vec![typed("b")], Some(0), true, None, true),
        (
            vec![key(ArrowDown, Modifiers::CTRL)],
            Some(0),
            true,
            None,
            true,
        ),
        (vec![shortcut()], Some(0), true, None, false),
        (vec![plain(Escape)], Some(0), false, None, true),
        (vec![plain(Enter)], Some(0), false, None, true),
        (vec![plain(Tab), plain(Enter)], Some(1), false, None, true),
        (
            vec![plain(ArrowRight), plain(Enter)],
            Some(0),
            false,
            Some("Alpha"),
            true,
        ),
        (
            vec![plain(Tab), plain(Space), plain(Enter)],
            Some(1),
            false,
            Some("Bravo"),
            true,
        ),
        (
            vec![plain(ArrowDown), plain(ArrowDown), plain(Tab), plain(Enter)],
            Some(2),
            false,
            Some("Bravo"),
            true,
        ),
        (
            vec![plain(End), plain(Home), plain(Enter)],
            Some(0),
            false,
            Some("Alpha"),
            true,
        ),
        // Opened again after Escape, the list still marks Echo.
        (
            vec![plain(End), plain(Escape), plain(Space), plain(Enter)],
            Some(0),
            false,
            Some("Echo"),
            true,
        ),
    ];
    let all = names();
    for (interaction, cases) in [(NS, ns), (GTK, gtk)] {
        let r = theme(interaction);
        for (events, row, open, chosen, captures) in cases {
            let picked = Picked::default();
            let ours = drop_down(&r, &all, all.get(2), &picked)?;
            let mut window = Window::new(framed(ours, None), SIZE)?;
            window.focus(ID);
            let mut captured = named(&mut window, Space);
            for event in &events {
                captured = send(&mut window, event.clone(), mouse::Cursor::Unavailable);
            }
            let what = format!("{interaction:?}, {events:?}");
            assert_eq!(current(&window), row, "{what}: current");
            assert_eq!(is_open(&window), open, "{what}: open");
            assert_eq!(captured, captures, "{what}: captured");
            let want: Vec<&str> = chosen.into_iter().collect();
            assert_eq!(*picked.borrow(), want, "{what}: chosen");
        }
    }
    Ok(())
}

/// The left button opens GTK's list at its release over the field (GN-83.6)
/// and not where it is let go beside it, AppKit's at the press (MENUS-5.1),
/// as with no interaction stated.
#[test]
fn the_button_opens_by_platform() -> TestResult {
    let all = names();
    for (interaction, at_press) in [(GTK, false), (NS, true), (None, true)] {
        let r = theme(interaction);
        let picked = Picked::default();
        let ours = drop_down(&r, &all, all.get(2), &picked)?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        let at = mouse::Cursor::Available(field(&window).ok_or("no field")?.center());
        let beside = mouse::Cursor::Available(Point::new(390.0, 5.0));
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        if !at_press {
            let _ = send(&mut window, press.clone(), at);
            let _ = send(&mut window, release.clone(), beside);
            assert!(!is_open(&window), "{interaction:?}: released beside it");
        }
        let _ = send(&mut window, press.clone(), at);
        assert_eq!(is_open(&window), at_press, "{interaction:?}: the press");
        let _ = send(&mut window, release.clone(), at);
        assert!(is_open(&window), "{interaction:?}: the release");
        let _ = send(&mut window, press, at);
        let _ = send(&mut window, release, at);
        assert!(!is_open(&window), "{interaction:?}: a second click");
    }
    Ok(())
}

/// The pointer over GTK's rows marks none: only keys move the list's own
/// mark (GN-86.2), and Enter takes the row last under the pointer (GN-28)
/// where no key and no opening came since. Were the pointer's row marked,
/// Enter in the list opened again would take Delta, and after Down Delta or
/// Echo.
#[test]
fn the_pointer_marks_no_row_of_gtks_list() -> TestResult {
    use Named::{ArrowDown, Enter, Escape, Space};
    let (r, all) = (theme(GTK), names());
    let cases: [(&[Named], &[&str]); 3] = [
        (&[Enter], &["Delta"]),
        (&[Escape, Space, Enter], &[]),
        (&[ArrowDown, Enter], &["Alpha"]),
    ];
    for (keys, want) in cases {
        let picked = Picked::default();
        let ours = drop_down(&r, &all, all.get(2), &picked)?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        window.focus(ID);
        assert!(named(&mut window, Space));
        let (_, area) = list(&mut window).ok_or("no list")?;
        let delta = Point::new(area.center_x(), area.y + area.height * 0.7);
        moved_to(&mut window, delta);
        for key in keys {
            assert!(named(&mut window, *key), "{keys:?}, {key:?}");
        }
        assert!(!is_open(&window), "{keys:?}: open");
        assert_eq!(*picked.borrow(), want, "{keys:?}");
    }
    Ok(())
}

/// A click on the chosen row of GTK's list marks it, where an arrow had
/// marked Bravo before: Enter in the list opened again leaves the value as
/// it is. Without the mark it would take Bravo.
#[test]
fn a_clicked_row_of_gtks_list_is_the_marked_one() -> TestResult {
    use Named::{ArrowDown, Enter, Escape, Space};
    let (r, all) = (theme(GTK), names());
    let picked = Picked::default();
    let ours = drop_down(&r, &all, all.first(), &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    for key in [Space, ArrowDown, Escape, Space] {
        assert!(named(&mut window, key), "{key:?}");
    }
    let (_, area) = list(&mut window).ok_or("no list")?;
    let alpha = Point::new(area.center_x(), area.y + area.height * 0.1);
    moved_to(&mut window, alpha);
    for event in [
        mouse::Event::ButtonPressed(mouse::Button::Left),
        mouse::Event::ButtonReleased(mouse::Button::Left),
    ] {
        let _ = send(
            &mut window,
            Event::Mouse(event),
            mouse::Cursor::Available(alpha),
        );
    }
    assert!(!is_open(&window), "the click took a row");
    picked.borrow_mut().clear();
    assert!(named(&mut window, Space));
    assert!(named(&mut window, Enter));
    assert!(picked.borrow().is_empty(), "{:?}", picked.borrow());
    Ok(())
}

/// Page Down in GTK's list goes on by the rows it shows whole less one: by 9
/// where 10 show (GN-86.2: Alpha, Juliett, Sierra), and by one at least. By
/// all of them it would be 10.
#[test]
fn a_page_of_gtks_list_is_its_rows_less_one() -> TestResult {
    let all: Vec<String> = (0..30).map(|row| format!("Row {row}")).collect();
    for (rows, to) in [(10, [9, 18]), (1, [1, 2])] {
        let mut r = theme(GTK);
        r.combo_box.max_rows = Some(rows);
        let picked = Picked::default();
        let ours = drop_down(&r, &all, None, &picked)?;
        let mut window = Window::new(framed(ours, None), Size::new(400.0, 800.0))?;
        window.focus(ID);
        assert!(named(&mut window, Named::Space));
        for to in to {
            assert!(named(&mut window, Named::PageDown));
            assert_eq!(current(&window), Some(to), "{rows} rows");
        }
    }
    Ok(())
}

/// GTK's list draws the row under the pointer lit and, the pointer gone,
/// none, as it did at its opening (GN-28, GN-83.6: the focused row draws
/// nothing); Enter takes the row last under the pointer all the same.
/// Without the rule the chosen row would be lit at once and the pointer's
/// stay so. The theme gives a chosen row away from the pointer no look of its
/// own, as GTK's has none.
#[test]
fn gtks_list_lights_the_pointers_row_alone() -> TestResult {
    let all = names();
    let chosen = ComboBoxRule::new()
        .states(WidgetState::SELECTED)
        .not_states(WidgetState::HOVER)
        .item(
            PartPatch::new()
                .fill(native_theme::Paint::None)
                .stroke(native_theme::Stroke::None),
        );
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().combo_box(chosen))
        .resolve(&ThemeContext::light());
    r.combo_box.interaction = GTK;
    let picked = Picked::default();
    let ours = drop_down(&r, &all, all.get(2), &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    assert!(named(&mut window, Named::Space));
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
    assert_eq!(opened, [opened[4]; 5], "a row is lit at the opening");
    moved_to(&mut window, in_row(1.0));
    let over = fills(&mut window, mouse::Cursor::Available(in_row(1.0)));
    let lit = [0, 1, 2, 3, 4].map(|row| over[row] != opened[row]);
    assert_eq!(lit, [false, true, false, false, false], "{over:?}");
    let off = Point::new(390.0, 5.0);
    moved_to(&mut window, off);
    let left = fills(&mut window, mouse::Cursor::Available(off));
    assert_eq!(left, opened, "the pointer gone");
    let _ = named(&mut window, Named::Enter);
    assert_eq!(*picked.borrow(), ["Bravo"]);
    Ok(())
}
