//! The presses of GTK's list box, side bar and list view, the rows they and
//! the keys select of several, Tab into them and the focus at an end
//! (gnome-rows.md GN-89.2 to GN-89.14).

use super::*;

fn plain(named: Named) -> Event {
    key(named, Modifiers::empty())
}

/// A repeat of the key `named`, held with `modifiers`.
fn repeated(named: Named, modifiers: Modifiers) -> Event {
    held_key(keyboard::Key::Named(named), None, true, modifiers)
}

fn moved(window: &mut Window<'_>, position: Point) {
    let moved = Event::Mouse(mouse::Event::CursorMoved { position });
    let _ = send_told(window, moved, mouse::Cursor::Available(position));
}

/// The list of `r` showing [`NAMES`], several of which can be selected,
/// those in `held` selected, which takes each change.
fn several(
    r: &ResolvedTheme,
    held: &Rc<RefCell<Vec<usize>>>,
) -> Result<El<'static>, crate::Unmapped> {
    let push = Rc::clone(held);
    let names = NAMES.map(|name| ListRow::new(iced_widget::text(name)));
    let now = held.borrow().clone();
    Ok(List::new(r, names, None, |_| ())?
        .height(Length::Fill)
        .id(widget::Id::new(ID))
        .selection(now, move |rows| *push.borrow_mut() = rows)
        .into())
}

/// GN-89.9, GN-89.14: a press dragged to another row and back chooses
/// nothing in GTK's list box and side bar, one whose pointer moves on its
/// row does. Without the rule the release back on the row would choose it,
/// as WinUI's does.
#[test]
fn a_press_dragged_off_its_row_and_back_chooses_nothing() -> TestResult {
    for (view, back) in [(GTK_LIST, vec![]), (GTK_BAR, vec![]), (WIN_LIST, vec![2])] {
        for (off, want) in [(false, vec![2]), (true, back)] {
            let what = format!("{view:?}, dragged off: {off}");
            let (mut window, log) = view.window(&view.theme(), SIZE)?;
            let (_, rows) = boxes(&window).ok_or("no rows")?;
            let two = rows[2].center();
            let beside = Point::new(two.x + 4.0, two.y);
            let _ = press_at(&mut window, two, LEFT);
            moved(&mut window, if off { rows[0].center() } else { beside });
            moved(&mut window, two);
            let _ = release_at(&mut window, two, LEFT);
            assert_eq!(*log.borrow(), want, "{what}");
            assert_eq!(window.holds_focus(), !want.is_empty(), "{what}: the focus");
        }
    }
    Ok(())
}

/// GN-89.9: GTK's list box and side bar let the middle and the right button
/// choose nothing and move no focus; with them as the left one row 2 would
/// be chosen.
#[test]
fn the_other_buttons_do_nothing() -> TestResult {
    for view in [GTK_LIST, GTK_BAR] {
        for button in [mouse::Button::Middle, mouse::Button::Right] {
            let (mut window, log) = view.window(&view.theme(), SIZE)?;
            let (_, rows) = boxes(&window).ok_or("no rows")?;
            let _ = press_at(&mut window, rows[2].center(), button);
            let _ = release_at(&mut window, rows[2].center(), button);
            assert!(log.borrow().is_empty(), "{view:?}, {button:?}");
            assert!(!window.holds_focus(), "{view:?}, {button:?}: the focus");
        }
    }
    Ok(())
}

/// GN-89.8, GN-89.9: in a list of several rows GTK's press gives its row the
/// focus and selects nothing, and its release selects it, on another row
/// too. Under the list box's rule the press would give no focus, and a
/// release on another row select nothing.
#[test]
fn a_list_view_selects_the_row_pressed_wherever_it_is_let_go() -> TestResult {
    let r = GTK_LIST.theme();
    for release in [2, 0] {
        let held: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(vec![1]));
        let mut window = Window::new(several(&r, &held)?, SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        let _ = press_at(&mut window, rows[2].center(), LEFT);
        assert!(window.holds_focus(), "the press gives the focus");
        assert_eq!(current(&window), Some(2), "the press");
        assert_eq!(*held.borrow(), [1], "the press");
        moved(&mut window, rows[release].center());
        let _ = release_at(&mut window, rows[release].center(), LEFT);
        assert_eq!(*held.borrow(), [2], "let go on row {release}");
    }
    Ok(())
}

/// GN-89.2 to GN-89.8: what each click and key selects of several rows, one
/// after another, the application taking every change, and the row current
/// after it. Qt's Shift would leave row 1 beside the range from row 3, and
/// WinUI's Space would select its row alone, its second Ctrl+A none and its
/// Tab go on.
#[test]
fn several_rows_are_selected_as_in_a_list_view() -> TestResult {
    enum Step {
        Click(usize, Modifiers),
        Key(Event),
    }
    use Step::{Click, Key};
    let r = GTK_LIST.theme();
    let held: Rc<RefCell<Vec<usize>>> = Rc::default();
    let (none, control, shift) = (Modifiers::empty(), Modifiers::CTRL, Modifiers::SHIFT);
    let a = |modifiers| {
        let a = keyboard::Key::Character("a".into());
        Key(held_key(a, None, false, modifiers))
    };
    let all: Vec<usize> = (0..NAMES.len()).collect();
    let mut window = Window::new(several(&r, &held)?, Size::new(300.0, 500.0))?;
    let (view, rows) = boxes(&window).ok_or("no rows")?;
    let last = rows.last().ok_or("no row")?;
    assert!(last.y + last.height <= view.y + view.height, "all shown");
    for (i, (step, want, row)) in [
        (Click(1, none), vec![1], 1),
        (Click(3, control), vec![1, 3], 3),
        (Click(5, shift), vec![3, 4, 5], 5),
        (Click(9, control), vec![3, 4, 5, 9], 9),
        (Click(9, control), vec![3, 4, 5], 9),
        (Click(9, control), vec![3, 4, 5, 9], 9),
        (Click(10, control | shift), vec![3, 4, 5, 9, 10], 10),
        (Key(key(Named::ArrowUp, none)), vec![9], 9),
        (Key(key(Named::ArrowDown, shift)), vec![9, 10], 10),
        (
            Key(key(Named::ArrowDown, control | shift)),
            vec![9, 10, 11],
            11,
        ),
        (Key(key(Named::ArrowUp, control)), vec![9, 10, 11], 10),
        (Key(key(Named::Space, none)), vec![9, 11], 10),
        (Key(repeated(Named::Space, none)), vec![9, 11], 10),
        (Key(key(Named::Space, control)), vec![9, 10, 11], 10),
        (Key(repeated(Named::Space, control)), vec![9, 10, 11], 10),
        (Key(key(Named::Space, shift)), vec![9, 10, 11], 10),
        (Key(key(Named::Space, none)), vec![9, 11], 10),
        (Key(key(Named::Space, shift)), vec![9, 10, 11], 10),
        (Key(key(Named::Space, control)), vec![9, 11], 10),
        (Key(key(Named::Space, control | shift)), vec![9, 10, 11], 10),
        (Key(key(Named::Tab, none)), vec![9, 10, 11], 11),
        (Key(key(Named::Tab, shift)), vec![9, 10, 11], 10),
        (Key(key(Named::Enter, none)), vec![9, 10, 11], 10),
        (a(control), all.clone(), 10),
        (a(control), all, 10),
        (a(control | shift), vec![], 10),
        (Key(key(Named::Home, shift)), (0..=10).collect(), 0),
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
        assert_eq!(current(&window), Some(row), "step {i}: current");
        window.rebuild(several(&r, &held)?);
    }
    Ok(())
}

/// The repeat of a held Ctrl+Space turns the row of GTK's list box over no
/// second time and is used up. Was it a press, the choice would flicker while
/// the key is down.
#[test]
fn a_held_key_turns_a_row_over_once() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let (mut window, log) = GTK_LIST.window(&GTK_LIST.theme(), SIZE)?;
    window.focus(ID);
    let _ = send_told(&mut window, key(Named::ArrowDown, Modifiers::CTRL), none);
    let _ = send_told(&mut window, key(Named::Space, Modifiers::CTRL), none);
    assert_eq!(*log.borrow(), [2], "pressed");
    let held = repeated(Named::Space, Modifiers::CTRL);
    assert!(send_told(&mut window, held, none).0, "held: used up");
    assert_eq!(*log.borrow(), [2], "held");
    Ok(())
}

/// Ctrl+A is no key of GTK's list box of one row, and Tab from its last row,
/// like Enter in a list view, goes on, so that the application has them.
#[test]
fn a_key_a_list_does_not_have_goes_on() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let a = || {
        held_key(
            keyboard::Key::Character("a".into()),
            None,
            false,
            Modifiers::CTRL,
        )
    };
    let (mut window, log) = GTK_LIST.window(&GTK_LIST.theme(), SIZE)?;
    window.focus(ID);
    assert!(!send_told(&mut window, a(), none).0, "Ctrl+A, one row");
    assert!(log.borrow().is_empty());

    let held = Rc::default();
    let mut window = Window::new(several(&GTK_LIST.theme(), &held)?, SIZE)?;
    window.focus(ID);
    for (event, taken) in [
        (plain(Named::Enter), false),
        (plain(Named::End), true),
        (plain(Named::Tab), false),
        (key(Named::Tab, Modifiers::CTRL), false),
        (a(), true),
        (plain(Named::ArrowDown), true),
    ] {
        let what = format!("{event:?}");
        assert_eq!(send_told(&mut window, event, none).0, taken, "{what}");
    }
    Ok(())
}

/// GN-89.7: with no row chosen Tab enters GTK's list box at its first row
/// that is not disabled and Shift+Tab at its last, which is then chosen,
/// once; the focus given by code chooses nothing. WinUI's list, the same way,
/// chooses none.
#[test]
fn tab_chooses_the_row_it_enters_at() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    for (view, held, row, sent) in [
        (GTK_LIST, Some(Modifiers::empty()), 1, vec![1]),
        (GTK_LIST, Some(Modifiers::SHIFT), 10, vec![10]),
        (GTK_LIST, None, 1, vec![]),
        (WIN_LIST, Some(Modifiers::empty()), 1, vec![]),
    ] {
        let what = format!("{view:?}, {held:?}");
        let log = Log::default();
        let push = Rc::clone(&log);
        let last = NAMES.len() - 1;
        let rows: Vec<ListRow<'static, (), _>> = (NAMES.iter().enumerate())
            .map(|(i, name)| ListRow::new(iced_widget::text(*name)).enabled(i != 0 && i != last))
            .collect();
        let select = move |row| push.borrow_mut().push(row);
        let list = List::new(&view.theme(), rows, None, select)?
            .height(Length::Fill)
            .id(widget::Id::new(ID));
        let mut window = Window::new(list.into(), SIZE)?;
        if let Some(held) = held {
            let _ = send_told(&mut window, key(Named::Tab, held), none);
        }
        window.focus(ID);
        let _ = window.redraw_at(Instant::now());
        let _ = window.redraw_at(Instant::now());
        assert_eq!(current(&window), Some(row), "{what}");
        assert_eq!(*log.borrow(), sent, "{what}");
    }
    Ok(())
}

/// GN-89.13: Down on the last row of GTK's side bar gives the focus to the
/// control after it and Up on the first to the one before, the page
/// staying, in a window [`crate::window_scale`] goes round; on a row between
/// the key chooses the next. AppKit's keep the focus at the end.
#[test]
fn a_side_bars_end_gives_the_focus_on() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let field = |id: &'static str| iced_widget::text_input("", "").id(widget::Id::new(id));
    for (view, chosen, named, reached, sent) in [
        (GTK_BAR, 11, Named::ArrowDown, "after", vec![]),
        (GTK_BAR, 11, Named::PageDown, "after", vec![]),
        (GTK_BAR, 0, Named::ArrowUp, "before", vec![]),
        (GTK_BAR, 0, Named::PageUp, "before", vec![]),
        (GTK_BAR, 11, Named::End, ID, vec![]),
        (GTK_BAR, 10, Named::ArrowDown, ID, vec![11]),
        (NS_BAR, 11, Named::ArrowDown, ID, vec![]),
    ] {
        let what = format!("{view:?}, row {chosen}, {named:?}");
        let log = Log::default();
        let push = Rc::clone(&log);
        let rows = NAMES.map(|name| ListRow::new(iced_widget::text(name)));
        let select = move |row| push.borrow_mut().push(row);
        let bar = SideBar::new(&view.theme(), rows, chosen, select)?
            .width(Length::Fill)
            .id(widget::Id::new(ID));
        let content: El<'static> =
            iced_widget::column![field("before"), El::from(bar), field("after")].into();
        let element = crate::window_scale(Some(1.0), content);
        let mut window = Window::new(element, Size::new(300.0, 500.0))?;
        window.focus(ID);
        let (taken, _) = send_told(&mut window, plain(named), none);
        assert!(taken, "{what}: taken");
        assert_eq!(window.focused(), Some(widget::Id::new(reached)), "{what}");
        assert_eq!(*log.borrow(), sent, "{what}");
    }
    Ok(())
}

/// The same in an overlay, as a dialog or a popover is one: the focus goes
/// to the overlay's own next control. Did [`crate::window_scale`] tell the
/// window's widgets alone who holds it, the key would go on.
#[cfg(feature = "iced_aw")]
#[test]
fn a_side_bars_end_gives_the_focus_on_in_an_overlay() -> TestResult {
    use crate::widgets::mnemonic::tests::Expanded;
    use iced_core::Vector;
    use iced_core::widget::Operation;
    use iced_core::widget::operation::{Outcome, black_box, focusable};

    fn operate(window: &mut Window<'_>, operation: &mut dyn Operation) -> TestResult {
        let view = iced_core::Rectangle::with_size(window.size);
        let mut overlay = (window.element.as_widget_mut())
            .overlay(
                &mut window.tree,
                Layout::new(&window.node),
                &window.renderer,
                &view,
                Vector::ZERO,
            )
            .ok_or("no overlay")?;
        let overlay = overlay.as_overlay_mut();
        let node = overlay.layout(&window.renderer, window.size);
        overlay.operate(Layout::new(&node), &window.renderer, operation);
        Ok(())
    }

    let rows = NAMES.map(|name| ListRow::new(iced_widget::text(name)));
    let bar = SideBar::new(&GTK_BAR.theme(), rows, NAMES.len() - 1, |_| ())?
        .width(Length::Fill)
        .id(widget::Id::new(ID));
    let after = iced_widget::text_input("", "").id(widget::Id::new("after"));
    let expanded = Expanded {
        under: iced_widget::text("under").into(),
        below: iced_widget::column![El::from(bar), after].into(),
    };
    let element = crate::window_scale(Some(1.0), El::new(expanded));
    let mut window = Window::new(element, Size::new(300.0, 500.0))?;
    operate(
        &mut window,
        &mut focusable::focus::<()>(widget::Id::new(ID)),
    )?;
    let none = mouse::Cursor::Unavailable;
    let (taken, _) = send_told(&mut window, plain(Named::ArrowDown), none);
    assert!(taken, "the key is used up");
    let mut find = focusable::find_focused();
    operate(&mut window, &mut black_box(&mut find))?;
    let Outcome::Some(reached) = find.finish() else {
        return Err("no focus".into());
    };
    assert_eq!(reached, widget::Id::new("after"));
    Ok(())
}

/// GN-89.14: the Menu key and Shift+F10 ask for the menu of the side bar's
/// chosen row, 1, after Ctrl and Down took the focus to row 2. At the
/// focused row it would open at row 2.
#[test]
fn the_side_bars_menu_is_the_chosen_rows() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    for event in [plain(Named::ContextMenu), key(Named::F10, Modifiers::SHIFT)] {
        let what = format!("{event:?}");
        let (mut window, _) = GTK_BAR.window(&GTK_BAR.theme(), SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        window.focus(ID);
        let down = key(Named::ArrowDown, Modifiers::CTRL);
        let _ = send_told(&mut window, down, none);
        assert_eq!(current(&window), Some(2), "{what}: precondition");
        let _ = send_told(&mut window, event, none);
        let at = crate::scale::take_menu_key_at().ok_or("no menu asked for")?;
        assert!(rows[1].contains(at), "{what}: at {at:?}");
    }
    Ok(())
}
