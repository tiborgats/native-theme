//! The keys and presses of WinUI's list view and navigation view
//! (windows.md E36 to E49).

use iced_core::keyboard::key;

use super::*;

/// What each key sends, the row current after it and whether the view took
/// it, in a focused view of twelve rows whose row 1 is chosen, the
/// application choosing none of those sent: the list's (E36, E38, E39), to
/// which Shift adds nothing (E109), and the navigation view's, whose moves
/// leave the page (E45 to E47). Without
/// the rules every key would go on; with GTK's the ends would be taken and
/// the navigation view's moves choose.
#[test]
fn each_key_does_what_winui_has() -> TestResult {
    use Named::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, End, Enter, Home, PageDown, Space, Tab,
    };
    type Case = (Vec<Event>, Vec<usize>, usize, bool);
    let plain = |named| key(named, Modifiers::empty());
    let shift = |named| key(named, Modifiers::SHIFT);
    let control = |named| key(named, Modifiers::CTRL);
    let both = |named| key(named, Modifiers::CTRL | Modifiers::SHIFT);
    let alt = |named| key(named, Modifiers::ALT);
    let held = held_key(keyboard::Key::Named(Enter), None, true, Modifiers::empty());
    let list: Vec<Case> = vec![
        (vec![plain(ArrowDown)], vec![2], 2, true),
        (vec![plain(ArrowUp)], vec![0], 0, true),
        (vec![plain(Home)], vec![0], 0, true),
        (vec![plain(End)], vec![11], 11, true),
        (vec![plain(Home), plain(ArrowUp)], vec![0], 0, false),
        (vec![plain(End), plain(ArrowDown)], vec![11], 11, false),
        (vec![control(ArrowDown)], vec![], 2, true),
        (vec![control(End)], vec![], 11, true),
        (vec![control(ArrowDown), plain(Space)], vec![2], 2, true),
        (vec![control(ArrowDown), plain(Enter)], vec![2], 2, true),
        (vec![control(ArrowDown), control(Space)], vec![2], 2, true),
        (vec![plain(Space)], vec![], 1, true),
        (vec![plain(Enter)], vec![], 1, true),
        (vec![alt(Space)], vec![], 1, false),
        (vec![shift(ArrowDown)], vec![2], 2, true),
        (vec![shift(End)], vec![11], 11, true),
        (vec![both(ArrowDown)], vec![], 2, true),
        (vec![control(ArrowDown), shift(Space)], vec![2], 2, true),
        (vec![control(ArrowDown), shift(Enter)], vec![2], 2, true),
        (vec![plain(ArrowLeft)], vec![], 1, false),
        (vec![plain(ArrowRight)], vec![], 1, false),
        (vec![typed("d")], vec![], 1, false),
        (vec![plain(Tab)], vec![], 1, false),
    ];
    let bar: Vec<Case> = vec![
        (vec![plain(ArrowDown)], vec![], 2, true),
        (vec![plain(ArrowUp)], vec![], 0, true),
        (vec![plain(Home)], vec![], 0, true),
        (vec![plain(End)], vec![], 11, true),
        (vec![plain(End), plain(ArrowDown)], vec![], 11, false),
        (vec![plain(ArrowDown), plain(Enter)], vec![2], 2, true),
        (vec![plain(ArrowDown), plain(Space)], vec![2], 2, true),
        (vec![plain(ArrowDown), held], vec![], 2, true),
        (vec![plain(PageDown)], vec![], 1, false),
        (vec![control(ArrowDown)], vec![], 1, false),
        (vec![alt(Space)], vec![], 1, false),
        (vec![plain(ArrowLeft)], vec![], 1, false),
        (vec![typed("d")], vec![], 1, false),
        (vec![plain(Tab)], vec![], 1, false),
    ];
    for (view, cases) in [(WIN_LIST, list), (WIN_BAR, bar)] {
        let r = view.theme();
        for (events, sent, row, taken) in cases {
            let (mut window, log) = view.window(&r, SIZE)?;
            window.focus(ID);
            let mut captured = false;
            for event in &events {
                let none = mouse::Cursor::Unavailable;
                (captured, _) = send_told(&mut window, event.clone(), none);
            }
            assert_eq!(*log.borrow(), sent, "{view:?}: {events:?}");
            assert_eq!(current(&window), Some(row), "{view:?}: {events:?}");
            assert_eq!(captured, taken, "{view:?}: {events:?} taken");
        }
    }
    Ok(())
}

/// E37: Page Down goes to the last row wholly shown, from there on one page
/// on, the view scrolled by its height as far as its foot lets it; Page Up
/// the same way back. The rows are counted here from their boxes. Qt's page
/// would go one row less far and scroll that row alone into view.
#[test]
fn the_page_keys_go_by_the_rows_shown() -> TestResult {
    let (mut window, log) = WIN_LIST.window(&WIN_LIST.theme(), Size::new(300.0, 100.0))?;
    let (view, rows) = boxes(&window).ok_or("no rows")?;
    let top = rows.first().ok_or("no row")?.y;
    let foot = rows.last().map(|row| row.y + row.height - top);
    let furthest = foot.ok_or("no row")? - view.height;
    let last =
        |on: f32| (rows.iter()).rposition(|row| row.y + row.height - top <= on + view.height + 0.1);
    let first = |on: f32| rows.iter().position(|row| row.y - top >= on - 0.1);
    let page = view.height;
    assert!(furthest > page, "one page reaches the foot");
    window.focus(ID);
    let mut want = Vec::new();
    for (named, row, on) in [
        (Named::PageDown, last(0.0), 0.0),
        (Named::PageDown, last(page), page),
        (Named::PageUp, first(page), page),
        (Named::PageUp, first(0.0), 0.0),
    ] {
        let paged = key(named, Modifiers::empty());
        let _ = send_told(&mut window, paged, mouse::Cursor::Unavailable);
        assert_eq!(current(&window), row, "{named:?}");
        let at = scrolled(&window)?;
        assert!((at - on).abs() < 0.1, "{named:?}: at {at}, not {on}");
        want.extend(row.filter(|row| *row != 1));
    }
    assert_eq!(*log.borrow(), want);
    Ok(())
}

/// E36: where the last rows are disabled Down from the last enabled one
/// chooses nothing, scrolls the rest into view and goes on. Without the
/// scroll the view would end at the row chosen.
#[test]
fn a_key_at_the_end_scrolls_the_rest() -> TestResult {
    let r = WIN_LIST.theme();
    let log = Log::default();
    let push = Rc::clone(&log);
    let rows: Vec<ListRow<'static, (), _>> = (NAMES.iter().enumerate())
        .map(|(i, name)| ListRow::new(iced_widget::text(*name)).enabled(i < 9))
        .collect();
    let list = List::new(&r, rows, Some(1), move |row| push.borrow_mut().push(row))?
        .height(Length::Fill)
        .id(widget::Id::new(ID));
    let mut window = Window::new(list.into(), SIZE)?;
    let (view, rows) = boxes(&window).ok_or("no rows")?;
    let last = rows.last().ok_or("no row")?;
    let hidden = |window: &Window<'_>| {
        scrolled(window).map(|by| last.y + last.height - by - (view.y + view.height))
    };
    window.focus(ID);
    let none = mouse::Cursor::Unavailable;
    let _ = send_told(&mut window, key(Named::End, Modifiers::empty()), none);
    assert!(hidden(&window)? > 1.0, "End shows the last enabled row");
    let down = key(Named::ArrowDown, Modifiers::empty());
    let (taken, _) = send_told(&mut window, down, none);
    assert!(!taken, "Down at the end goes on");
    assert!(hidden(&window)? < 0.5, "the rest is shown");
    assert_eq!(*log.borrow(), [8]);
    assert_eq!(current(&window), Some(8));
    Ok(())
}

/// E40, E48, and GTK's list box and side bar (gnome-rows.md GN-89.8,
/// GN-89.14): the release of a click gives the focus, the press not; a
/// release beside the row pressed neither chooses nor focuses. Qt's press
/// gives it.
#[test]
fn the_release_gives_the_focus() -> TestResult {
    for view in [WIN_LIST, WIN_BAR, GTK_LIST, GTK_BAR] {
        let (mut window, log) = view.window(&view.theme(), SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        let _ = press_at(&mut window, rows[2].center(), LEFT);
        assert!(!window.holds_focus(), "{view:?}: the press");
        let _ = release_at(&mut window, rows[0].center(), LEFT);
        assert!(!window.holds_focus(), "{view:?}: released beside it");
        assert!(log.borrow().is_empty(), "{view:?}: released beside it");
        let _ = press_at(&mut window, rows[2].center(), LEFT);
        let _ = release_at(&mut window, rows[2].center(), LEFT);
        assert!(window.holds_focus(), "{view:?}: the release");
        assert_eq!(*log.borrow(), [2], "{view:?}");
        assert_eq!(current(&window), Some(2), "{view:?}");
    }
    Ok(())
}

/// E40: the right button gives the row under it the focus and chooses
/// nothing; the navigation view's is not read and does nothing.
#[test]
fn the_right_button_focuses_a_lists_row() -> TestResult {
    for (view, focuses) in [(WIN_LIST, true), (WIN_BAR, false), (GTK_LIST, false)] {
        let (mut window, log) = view.window(&view.theme(), SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        let _ = press_at(&mut window, rows[2].center(), mouse::Button::Right);
        let _ = release_at(&mut window, rows[2].center(), mouse::Button::Right);
        assert!(log.borrow().is_empty(), "{view:?}");
        assert_eq!(window.holds_focus(), focuses, "{view:?}");
        if focuses {
            assert_eq!(current(&window), Some(2), "{view:?}");
        }
    }
    Ok(())
}

/// E40, E38: Control with a click, and with Space, clears the choice of the
/// one chosen row; a second click is one more click. GTK's list box leaves
/// the chosen row chosen at a click (gnome-rows.md GN-89.8) and turns it
/// over with Ctrl+Space (GN-89.4).
#[test]
fn control_clears_the_one_choice() -> TestResult {
    for (view, cleared, spaced) in [(WIN_LIST, 1, 1), (GTK_LIST, 0, 1)] {
        let r = view.theme();
        let mut sent = 0;
        let rows = NAMES.map(|name| ListRow::new(iced_widget::text(name)));
        let list: El<'static> = List::new(&r, rows, Some(1), |_| ())?
            .on_deselect(())
            .height(Length::Fill)
            .id(widget::Id::new(ID))
            .into();
        let mut window = Window::new(list, SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        let none = mouse::Cursor::Unavailable;
        let changed = Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::CTRL));
        let _ = send_told(&mut window, changed, none);
        for _ in 0..2 {
            let _ = press_at(&mut window, rows[1].center(), LEFT);
            sent += release_at(&mut window, rows[1].center(), LEFT);
        }
        assert_eq!(sent, 2 * cleared, "{view:?}: two clicks");
        let space = key(Named::Space, Modifiers::CTRL);
        let (_, told) = send_told(&mut window, space, none);
        assert_eq!(told, spaced, "{view:?}: Ctrl+Space");
    }
    Ok(())
}

/// E41, E49: after the focus moved away from the chosen row and left the
/// view, it comes back to the chosen row, in GTK's list box and side bar too
/// (gnome-rows.md GN-89.7, GN-89.13). Left where it was it would be on row 3.
#[test]
fn the_focus_comes_back_to_the_chosen_row() -> TestResult {
    for (view, held, back) in [
        (WIN_LIST, Modifiers::CTRL, 1),
        (WIN_BAR, Modifiers::empty(), 1),
        (GTK_LIST, Modifiers::CTRL, 1),
        (GTK_BAR, Modifiers::CTRL, 1),
    ] {
        let (mut window, _) = view.window(&view.theme(), SIZE)?;
        window.focus(ID);
        for _ in 0..2 {
            let down = key(Named::ArrowDown, held);
            let _ = send_told(&mut window, down, mouse::Cursor::Unavailable);
        }
        assert_eq!(current(&window), Some(3), "{view:?}");
        window.focus("elsewhere");
        window.focus(ID);
        assert_eq!(current(&window), Some(back), "{view:?}");
    }
    Ok(())
}

/// E41: of several rows selected, 1 and 3, the focus comes back to the
/// first, after Ctrl and Down moved it on and it left the view; with none
/// selected to the row it left (E107). Did the view follow its one chosen
/// row alone, it would come back to row 5 in both. GTK's stays where it was.
#[test]
fn the_focus_comes_back_to_the_first_selected_row() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    for (view, selected, back) in [
        (WIN_LIST, vec![1, 3], 1),
        (WIN_LIST, vec![], 5),
        (GTK_LIST, vec![1, 3], 5),
    ] {
        let what = format!("{view:?}, {selected:?}");
        let r = view.theme();
        let names = NAMES.map(|name| ListRow::new(iced_widget::text(name)));
        let list: El<'static> = List::new(&r, names, None, |_| ())?
            .height(Length::Fill)
            .id(widget::Id::new(ID))
            .selection(selected, |_| ())
            .into();
        let mut window = Window::new(list, SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        let _ = press_at(&mut window, rows[3].center(), LEFT);
        let _ = release_at(&mut window, rows[3].center(), LEFT);
        for _ in 0..2 {
            let _ = send_told(&mut window, key(Named::ArrowDown, Modifiers::CTRL), none);
        }
        assert_eq!(current(&window), Some(5), "{what}");
        window.focus("elsewhere");
        window.focus(ID);
        assert_eq!(current(&window), Some(back), "{what}");
    }
    Ok(())
}

/// E107, E108: with no row chosen and the first and the last disabled, Tab
/// enters a list and a navigation view at the first row that can have the
/// focus; Shift+Tab enters the list there too and the navigation view at the
/// last. Come back after Down the list is on the row it left, the navigation
/// view where it was entered. Nothing is chosen by it. Without the rule both
/// would enter at the first row and come back to the row they left.
#[test]
fn tab_enters_a_view_with_no_row_chosen() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let down = || key(Named::ArrowDown, Modifiers::CTRL);
    let lower = || key(Named::ArrowDown, Modifiers::empty());
    for (view, step, held, entered, back) in [
        (WIN_LIST, down(), Modifiers::empty(), 1, 2),
        (WIN_LIST, down(), Modifiers::SHIFT, 1, 2),
        (WIN_BAR, lower(), Modifiers::empty(), 1, 1),
        (WIN_BAR, lower(), Modifiers::SHIFT, 10, 10),
    ] {
        let what = format!("{view:?}, {held:?}");
        let r = view.theme();
        let log = Log::default();
        let push = Rc::clone(&log);
        let select = move |row| push.borrow_mut().push(row);
        let last = NAMES.len() - 1;
        let rows: Vec<ListRow<'static, (), _>> = (NAMES.iter().enumerate())
            .map(|(i, name)| ListRow::new(iced_widget::text(*name)).enabled(i != 0 && i != last))
            .collect();
        let id = widget::Id::new(ID);
        let element: El<'static> = match view {
            View::List(_) => (List::new(&r, rows, None, select)?.id(id))
                .height(Length::Fill)
                .into(),
            View::SideBar(_) => (SideBar::new(&r, rows, NAMES.len(), select)?.id(id))
                .width(Length::Fill)
                .into(),
        };
        let mut window = Window::new(element, SIZE)?;
        let tab = || key(Named::Tab, held);
        let _ = send_told(&mut window, tab(), none);
        window.focus(ID);
        let _ = window.redraw_at(Instant::now());
        assert_eq!(current(&window), Some(entered), "{what}: entered");
        let _ = send_told(&mut window, step, none);
        window.focus("elsewhere");
        let _ = send_told(&mut window, tab(), none);
        window.focus(ID);
        let _ = window.redraw_at(Instant::now());
        assert_eq!(current(&window), Some(back), "{what}: come back");
        assert!(log.borrow().is_empty(), "{what}: chosen");
    }
    Ok(())
}

/// E43, the mode Extended: what each click and key selects of several rows,
/// one after another, the application taking every change; Shift with Space
/// or Enter selects the range as with a click (E118). Qt's Shift
/// would leave row 1 beside the range from row 3, GTK's read no modifier.
#[test]
fn several_rows_are_selected_as_in_extended_mode() -> TestResult {
    enum Step {
        Click(usize, Modifiers),
        Key(Event),
    }
    use Step::{Click, Key};
    let r = WIN_LIST.theme();
    let held: Rc<RefCell<Vec<usize>>> = Rc::default();
    let list = || -> Result<El<'static>, crate::Unmapped> {
        let push = Rc::clone(&held);
        let names = NAMES.map(|name| ListRow::new(iced_widget::text(name)));
        let now = held.borrow().clone();
        Ok(List::new(&r, names, None, |_| ())?
            .height(Length::Fill)
            .id(widget::Id::new(ID))
            .selection(now, move |rows| *push.borrow_mut() = rows)
            .into())
    };
    let (none, control, shift) = (Modifiers::empty(), Modifiers::CTRL, Modifiers::SHIFT);
    let all = || {
        let a = keyboard::Key::Character("a".into());
        Key(held_key(a, None, false, control))
    };
    let mut window = Window::new(list()?, Size::new(300.0, 500.0))?;
    let (view, rows) = boxes(&window).ok_or("no rows")?;
    let last = rows.last().ok_or("no row")?;
    assert!(last.y + last.height <= view.y + view.height, "all shown");
    for (i, (step, want)) in [
        (Click(1, none), vec![1]),
        (Click(3, control), vec![1, 3]),
        (Click(5, shift), vec![3, 4, 5]),
        (Click(9, control), vec![3, 4, 5, 9]),
        (Click(9, control), vec![3, 4, 5]),
        (Click(9, control), vec![3, 4, 5, 9]),
        (Click(10, control | shift), vec![3, 4, 5, 9, 10]),
        (Key(key(Named::ArrowDown, none)), vec![11]),
        (Key(key(Named::ArrowUp, shift)), vec![10, 11]),
        (Key(key(Named::ArrowUp, control)), vec![10, 11]),
        (Key(key(Named::Space, control)), vec![9, 10, 11]),
        (Key(key(Named::Space, none)), vec![9]),
        (Key(key(Named::ArrowUp, control)), vec![9]),
        (Key(key(Named::ArrowUp, control)), vec![9]),
        (Key(key(Named::Space, shift)), vec![7, 8, 9]),
        (Click(1, control), vec![1, 7, 8, 9]),
        (Key(key(Named::ArrowDown, control)), vec![1, 7, 8, 9]),
        (Key(key(Named::ArrowDown, control)), vec![1, 7, 8, 9]),
        (
            Key(key(Named::Enter, control | shift)),
            vec![1, 2, 3, 7, 8, 9],
        ),
        (Key(key(Named::Enter, shift)), vec![1, 2, 3]),
        (all(), (0..NAMES.len()).collect()),
        (all(), vec![]),
    ]
    .into_iter()
    .enumerate()
    {
        let cursor = mouse::Cursor::Unavailable;
        match step {
            Click(row, modifiers) => {
                let changed = keyboard::Event::ModifiersChanged(modifiers);
                let _ = send_told(&mut window, Event::Keyboard(changed), cursor);
                let _ = press_at(&mut window, rows[row].center(), LEFT);
                let _ = release_at(&mut window, rows[row].center(), LEFT);
            }
            Key(event) => {
                let _ = send_told(&mut window, event, cursor);
            }
        }
        assert_eq!(*held.borrow(), want, "step {i}");
        window.rebuild(list()?);
    }
    Ok(())
}

/// E44: Shift+F10 asks for the focused row's context menu at its press and
/// the Menu key at its release, its press not. KDE's list asks at the Menu
/// key's press, GTK's list never (gnome-rows.md GN-89.6) and its side bar at
/// the press of either (GN-89.14).
#[test]
fn the_menu_keys_ask_at_winuis_moments() -> TestResult {
    let pressed = |named, modifiers| key(named, modifiers);
    let released = || {
        Event::Keyboard(keyboard::Event::KeyReleased {
            key: keyboard::Key::Named(Named::ContextMenu),
            modified_key: keyboard::Key::Named(Named::ContextMenu),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
        })
    };
    const QT_LIST: View = View::List(Some(ListInteraction::QtItemView));
    for (view, f10, press, release) in [
        (WIN_LIST, true, false, true),
        (QT_LIST, false, true, false),
        (GTK_LIST, false, false, false),
        (GTK_BAR, true, true, false),
        (WIN_BAR, false, false, false),
    ] {
        let (mut window, _) = view.window(&view.theme(), SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        window.focus(ID);
        for (event, asks) in [
            (pressed(Named::F10, Modifiers::SHIFT), f10),
            (pressed(Named::ContextMenu, Modifiers::empty()), press),
            (released(), release),
        ] {
            let what = format!("{view:?}: {event:?}");
            let _ = send_told(&mut window, event, mouse::Cursor::Unavailable);
            let at = crate::scale::take_menu_key_at();
            assert_eq!(at.is_some(), asks, "{what}");
            if let Some(at) = at {
                assert!(rows[1].contains(at), "{what}: at {at:?}");
            }
        }
    }
    Ok(())
}
