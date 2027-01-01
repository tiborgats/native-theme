//! Disabled rows, no rows, no current row and rows that change between two
//! views, in GTK's and AppKit's lists.

use super::*;

/// The list of `r` over `rows`, each a name, which keys it, and whether it
/// is enabled, `chosen` chosen, each message logged in `log`.
fn list_of(
    r: &ResolvedTheme,
    rows: &[(&'static str, bool)],
    chosen: Option<usize>,
    log: &Log,
) -> Result<El<'static>, crate::Unmapped> {
    let push = Rc::clone(log);
    let rows = rows.iter().map(|(name, enabled)| {
        ListRow::new(iced_widget::text(*name))
            .key(*name)
            .enabled(*enabled)
    });
    let list = List::new(r, rows, chosen, move |row| push.borrow_mut().push(row))?;
    Ok(list.height(Length::Fill).id(widget::Id::new(ID)).into())
}

/// The rows of every test here, all enabled but those at `disabled`.
fn named(disabled: &[usize]) -> Vec<(&'static str, bool)> {
    (NAMES.iter().enumerate())
        .map(|(row, name)| (*name, !disabled.contains(&row)))
        .collect()
}

fn plain(named: Named) -> Event {
    key(named, Modifiers::empty())
}

/// A disabled row is never current: a key goes past it to the next enabled
/// one, stays where there is none, and a letter passes it over. A move that
/// did not ask would stop at the disabled row.
#[test]
fn a_disabled_row_is_passed_over() -> TestResult {
    let cases: [(View, Event, &[usize], usize); 7] = [
        (GTK_LIST, plain(Named::ArrowDown), &[3], 3),
        (GTK_LIST, plain(Named::ArrowUp), &[], 1),
        (GTK_LIST, plain(Named::End), &[10], 10),
        (GTK_LIST, plain(Named::Home), &[], 1),
        (NS_LIST, plain(Named::ArrowDown), &[3], 3),
        (NS_LIST, plain(Named::ArrowUp), &[], 1),
        (NS_LIST, typed("a"), &[], 1),
    ];
    for (view, event, sent, row) in cases {
        let what = format!("{view:?}, {event:?}");
        let log = Log::default();
        let list = list_of(&view.theme(), &named(&[0, 2, 11]), Some(1), &log)?;
        let mut window = Window::new(list, SIZE)?;
        window.focus(ID);
        let _ = send_told(&mut window, event, mouse::Cursor::Unavailable);
        assert_eq!(*log.borrow(), sent, "{what}");
        assert_eq!(current(&window), Some(row), "{what}");
    }
    Ok(())
}

/// In a list of no rows every key goes on and no row becomes current.
#[test]
fn a_list_of_no_rows_takes_no_key() -> TestResult {
    for view in [GTK_LIST, NS_LIST] {
        let log = Log::default();
        let list = list_of(&view.theme(), &[], None, &log)?;
        let mut window = Window::new(list, SIZE)?;
        window.focus(ID);
        for event in [
            plain(Named::ArrowDown),
            plain(Named::ArrowUp),
            plain(Named::End),
            plain(Named::Space),
            typed("a"),
        ] {
            let what = format!("{view:?}, {event:?}");
            let (captured, told) = send_told(&mut window, event, mouse::Cursor::Unavailable);
            assert_eq!((captured, told), (false, 0), "{what}");
            assert_eq!(current(&window), None, "{what}");
        }
    }
    Ok(())
}

/// With none chosen GTK's focused list has its first row current, which
/// Space takes, and AppKit's has none, so that Down goes to the first: the
/// connector's choice, neither read.
#[test]
fn with_none_chosen_the_first_row_is_reached() -> TestResult {
    for (view, named_key) in [(GTK_LIST, Named::Space), (NS_LIST, Named::ArrowDown)] {
        let log = Log::default();
        let list = list_of(&view.theme(), &named(&[]), None, &log)?;
        let mut window = Window::new(list, SIZE)?;
        window.focus(ID);
        let _ = send_told(&mut window, plain(named_key), mouse::Cursor::Unavailable);
        assert_eq!(*log.borrow(), [0], "{view:?}");
    }
    Ok(())
}

/// Where the rows change between a click's press and its release, GTK's and
/// WinUI's list chooses at the release the row pressed, found by its key:
/// not the one come under the pointer, and none where the row pressed is
/// gone. By its number the row come first would be chosen.
#[test]
fn a_press_keeps_its_row_where_the_rows_change() -> TestResult {
    let names = named(&[]);
    let mut added = vec![("zulu", true)];
    added.extend(names.iter().copied());
    let fewer = names[1..].to_vec();
    for view in [GTK_LIST, WIN_LIST] {
        let r = view.theme();
        for (rows, chosen, release, sent) in [
            (&added, 6, 0, None),
            (&added, 6, 1, Some(1)),
            (&fewer, 4, 0, None),
        ] {
            let what = format!("{view:?}, {} rows, over {release}", rows.len());
            let log = Log::default();
            let mut window = Window::new(list_of(&r, &names, Some(5), &log)?, SIZE)?;
            let (_, boxes) = boxes(&window).ok_or("no rows")?;
            let _ = press_at(&mut window, boxes[0].center(), LEFT);
            window.rebuild(list_of(&r, rows, Some(chosen), &log)?);
            let _ = window.redraw_at(Instant::now());
            let _ = release_at(&mut window, boxes[release].center(), LEFT);
            let want: Vec<usize> = sent.into_iter().collect();
            assert_eq!(*log.borrow(), want, "{what}");
        }
    }
    Ok(())
}

/// A press whose release the view never heard, as where a menu opened
/// during it, is ended by the next press, one beside the view too: that
/// one's release over the row chooses nothing.
#[test]
fn another_press_ends_the_one_before() -> TestResult {
    for view in [GTK_LIST, WIN_LIST] {
        let (mut window, log) = view.window(&view.theme(), SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        let _ = press_at(&mut window, rows[2].center(), LEFT);
        let _ = press_at(&mut window, Point::new(-5.0, -5.0), LEFT);
        let _ = release_at(&mut window, rows[2].center(), LEFT);
        assert!(log.borrow().is_empty(), "{view:?}");
    }
    Ok(())
}

/// A shortcut that the list uses up itself, Ctrl+A over several rows, ends
/// the word typed in AppKit's list too: "b", it and "e" find echo, and
/// without it beta. Were the word ended only where the letters are read,
/// which a key used up before does not reach, both would find beta.
#[test]
fn a_shortcut_used_up_ends_the_word() -> TestResult {
    let r = NS_LIST.theme();
    for (shortcut, want) in [(false, 2), (true, 4)] {
        let names = NAMES.map(|name| ListRow::new(iced_widget::text(name)));
        let list: El<'static> = List::new(&r, names, None, |_| ())?
            .height(Length::Fill)
            .id(widget::Id::new(ID))
            .selection(Vec::new(), |_| ())
            .into();
        let mut window = Window::new(list, SIZE)?;
        window.focus(ID);
        let all = keyboard::Key::Character("a".into());
        let all = held_key(all, Some("a"), false, Modifiers::CTRL);
        let events = [Some(typed("b")), shortcut.then_some(all), Some(typed("e"))];
        for event in events.into_iter().flatten() {
            let _ = send_told(&mut window, event, mouse::Cursor::Unavailable);
        }
        assert_eq!(current(&window), Some(want), "Ctrl+A: {shortcut}");
    }
    Ok(())
}

/// The row Ctrl and Down made current without choosing it stays current
/// where the rows are turned round, found by its key, and where it is gone
/// with those after it the nearest row left takes its place, nothing chosen
/// by either; the next key moves from there. By its number alone it would
/// be another row, or none.
#[test]
fn the_current_row_follows_rows_that_change() -> TestResult {
    let r = GTK_LIST.theme();
    let none = mouse::Cursor::Unavailable;
    let down = || key(Named::ArrowDown, Modifiers::CTRL);

    let log = Log::default();
    let mut window = Window::new(list_of(&r, &named(&[]), Some(0), &log)?, SIZE)?;
    window.focus(ID);
    for _ in 0..3 {
        let _ = send_told(&mut window, down(), none);
    }
    assert_eq!(current(&window), Some(3), "precondition");
    let mut turned = named(&[]);
    turned.reverse();
    window.rebuild(list_of(&r, &turned, Some(11), &log)?);
    let _ = window.redraw_at(Instant::now());
    assert_eq!(current(&window), Some(8), "turned round");
    assert!(log.borrow().is_empty(), "turned round: chose");
    let _ = send_told(&mut window, plain(Named::Space), none);
    assert_eq!(*log.borrow(), [8], "turned round");

    let log = Log::default();
    let mut window = Window::new(list_of(&r, &named(&[]), Some(0), &log)?, SIZE)?;
    window.focus(ID);
    for _ in 0..3 {
        let _ = send_told(&mut window, down(), none);
    }
    window.rebuild(list_of(&r, &named(&[])[..3], Some(0), &log)?);
    let _ = window.redraw_at(Instant::now());
    assert!(log.borrow().is_empty(), "removed: chose");
    let _ = send_told(&mut window, plain(Named::ArrowUp), none);
    assert_eq!(*log.borrow(), [1], "removed");
    Ok(())
}
