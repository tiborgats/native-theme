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
