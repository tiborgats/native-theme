//! The keys and presses of a table under GTK's list box, AppKit's table
//! view and WinUI's list view, the list's own ([`super::super::super::rows::rule`]) with the
//! current cell's column kept.

use iced_core::keyboard::Modifiers;
use iced_core::keyboard::key::Named;
use native_theme::ListInteraction;

use super::*;
use crate::widgets::drop_down::tests::held_key;

/// A table of five rows, `a1` to `e1` in its first column and `x` in its
/// second, row 1 chosen, under `interaction`.
fn five(
    interaction: Option<ListInteraction>,
) -> Result<(Window<'static>, Log), Box<dyn std::error::Error>> {
    let mut r = kde();
    r.list.interaction = interaction;
    five_of(&r)
}

/// [`five`]'s table under `r`.
fn five_of(r: &ResolvedTheme) -> Result<(Window<'static>, Log), Box<dyn std::error::Error>> {
    let log: Log = Rc::default();
    let push = Rc::clone(&log);
    let columns = ["Name", "Kind"]
        .map(|title| Column::new(label(title)).width(Length::Fixed(80.0)))
        .into_iter()
        .collect();
    let rows = ["a1", "b1", "c1", "d1", "e1"]
        .map(|name| vec![label(name), label("x")])
        .into_iter()
        .collect();
    let table = Table::new(r, columns, rows, Some(1), move |i| {
        push.borrow_mut().push(Sent::Row(i));
    })?
    .id(widget::Id::new(ID));
    Ok((Window::new(table.into(), SIZE)?, log))
}

/// The table's current row and its cell's column.
fn cell(window: &Window<'_>) -> Option<(Option<usize>, usize)> {
    let state = state_of::<State>(&window.tree)?;
    let rows = RowSet {
        count: 5,
        disabled: &[],
        keys: None,
        above: false,
    };
    let row = state.current.row(None, rows, &Focus::default());
    Some((row, state.column))
}

/// Keys in turn after a click on row 2's second cell, the application
/// keeping row 1 chosen: what each sends and the row it leaves current,
/// the column kept (GN-29, GN-89.2 to GN-89.7, F2I-3.1, F2I-3.3, windows.md
/// E36, E38, E39); GTK's are its column view's, whose Tab chooses nothing and
/// whose Enter goes on.
/// Without the rules no key
/// would be taken, as where no interaction is stated.
#[test]
fn a_tables_keys_are_the_lists() -> TestResult {
    use Named::{ArrowDown, ArrowUp, End, Enter, Home, Space, Tab};
    type Case = (Event, Option<usize>, usize, bool);
    let key = |named, modifiers| held_key(keyboard::Key::Named(named), None, false, modifiers);
    let plain = |named| key(named, Modifiers::empty());
    let typed = |letter: &str| {
        let key = keyboard::Key::Character(letter.into());
        held_key(key, Some(letter), false, Modifiers::empty())
    };
    let gtk: Vec<Case> = vec![
        (plain(ArrowDown), Some(3), 3, true),
        (key(ArrowDown, Modifiers::CTRL), None, 4, true),
        (plain(Space), Some(4), 4, true),
        (plain(Home), Some(0), 0, true),
        (plain(End), Some(4), 4, true),
        (plain(ArrowUp), Some(3), 3, true),
        (typed("a"), None, 3, false),
        (key(Tab, Modifiers::CTRL), None, 3, false),
        (plain(Enter), None, 3, false),
        (plain(Tab), None, 4, true),
        (plain(Tab), None, 4, false),
        (key(Tab, Modifiers::SHIFT), None, 3, true),
        (key(Space, Modifiers::CTRL), Some(3), 3, true),
        (key(Space, Modifiers::SHIFT), Some(3), 3, true),
        (
            key(ArrowUp, Modifiers::CTRL | Modifiers::SHIFT),
            Some(2),
            2,
            true,
        ),
    ];
    let ns: Vec<Case> = vec![
        (plain(ArrowDown), Some(3), 3, true),
        (typed("a"), Some(0), 0, true),
        (plain(End), None, 0, true),
        (plain(ArrowUp), None, 0, true),
        (typed("x"), None, 0, false),
        (plain(Space), None, 0, false),
        (plain(Tab), None, 0, false),
    ];
    let win: Vec<Case> = vec![
        (plain(ArrowDown), Some(3), 3, true),
        (key(ArrowDown, Modifiers::CTRL), None, 4, true),
        (plain(Space), Some(4), 4, true),
        (plain(ArrowDown), None, 4, false),
        (plain(Home), Some(0), 0, true),
        (typed("a"), None, 0, false),
        (plain(End), Some(4), 4, true),
        (plain(Tab), None, 4, false),
    ];
    let none: Vec<Case> = vec![
        (plain(ArrowDown), None, 2, false),
        (typed("a"), None, 2, false),
    ];
    for (interaction, cases) in [
        (Some(ListInteraction::GtkListBox), gtk),
        (Some(ListInteraction::NsTableView), ns),
        (Some(ListInteraction::WinUiListView), win),
        (None, none),
    ] {
        let (mut window, log) = five(interaction)?;
        let (_, _, rows) = nodes(&window);
        let point = (rows.get(2).and_then(|row| row.get(1)))
            .ok_or("no cell")?
            .center();
        let _ = send(&mut window, press(), at(point));
        let pressed = log.borrow().len();
        let _ = send(&mut window, release(), at(point));
        let at_release = matches!(
            interaction,
            Some(ListInteraction::GtkListBox | ListInteraction::WinUiListView)
        );
        assert_eq!(
            pressed,
            usize::from(!at_release),
            "{interaction:?}: pressed"
        );
        assert_eq!(*log.borrow(), [Sent::Row(2)], "{interaction:?}: clicked");
        for (event, sent, row, taken) in cases {
            log.borrow_mut().clear();
            let what = format!("{interaction:?}: {event:?}");
            assert_eq!(send(&mut window, event, at(point)), taken, "{what}: taken");
            let sent: Vec<Sent> = sent.into_iter().map(Sent::Row).collect();
            assert_eq!(*log.borrow(), sent, "{what}");
            if interaction.is_some() {
                assert_eq!(cell(&window), Some((Some(row), 1)), "{what}");
            }
        }
    }
    Ok(())
}

/// A table's presses and menu keys are the list's (windows.md E40, E44):
/// under WinUI's rule a click gives the focus at its release over the row
/// pressed alone, a right press gives it at once and chooses nothing,
/// Control with a click clears the one choice, and Shift+F10's press and the
/// Menu key's release ask for the menu in the current cell. GTK's gives the
/// focus at the press (gnome-rows.md GN-89.8) and does none of the others. Each is the table's own
/// code, which the list's tests do not reach.
#[test]
fn a_tables_presses_are_winuis_lists() -> TestResult {
    let right = || Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
    let named = |named, modifiers| held_key(keyboard::Key::Named(named), None, false, modifiers);
    let menu_up = || {
        Event::Keyboard(keyboard::Event::KeyReleased {
            key: keyboard::Key::Named(Named::ContextMenu),
            modified_key: keyboard::Key::Named(Named::ContextMenu),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
        })
    };
    for (interaction, winui) in [
        (ListInteraction::WinUiListView, true),
        (ListInteraction::GtkListBox, false),
    ] {
        let what = format!("{interaction:?}");
        let (mut window, log) = five(Some(interaction))?;
        let (_, _, rows) = nodes(&window);
        let [_, one, two, three, _] = &rows[..] else {
            return Err("not five rows".into());
        };
        let none = mouse::Cursor::Unavailable;

        let _ = send(&mut window, press(), at(two[1].center()));
        assert_eq!(window.holds_focus(), !winui, "{what}: the press");
        if winui {
            let _ = send(&mut window, release(), at(three[1].center()));
            assert!(!window.holds_focus(), "{what}: let go beside the row");
            assert!(log.borrow().is_empty(), "{what}: let go beside the row");
            let _ = send(&mut window, press(), at(two[1].center()));
        }
        let _ = send(&mut window, release(), at(two[1].center()));
        assert!(window.holds_focus(), "{what}: the release");
        assert_eq!(log.take(), [Sent::Row(2)], "{what}: the release");

        let (mut window, log) = five(Some(interaction))?;
        let _ = send(&mut window, right(), at(three[1].center()));
        assert_eq!(window.holds_focus(), winui, "{what}: the right button");
        assert!(log.borrow().is_empty(), "{what}: the right button");
        if winui {
            assert_eq!(cell(&window), Some((Some(3), 1)), "{what}");
        }

        let mut r = kde();
        r.list.interaction = Some(interaction);
        let columns = vec![Column::new(label("Name")).width(Length::Fixed(80.0))];
        let cells = (0..5).map(|_| vec![label("x")]).collect();
        let table = Table::new(&r, columns, cells, Some(1), |_| ())?
            .on_deselect(())
            .id(widget::Id::new(ID));
        let mut window = Window::new(table.into(), SIZE)?;
        let changed = keyboard::Event::ModifiersChanged(Modifiers::CTRL);
        let _ = send(&mut window, Event::Keyboard(changed), none);
        let _ = send(&mut window, press(), at(one[0].center()));
        let (_, told) = send_told(&mut window, release(), at(one[0].center()));
        assert_eq!(told, usize::from(winui), "{what}: Control and a click");

        window.focus(ID);
        for (event, asks) in [
            (named(Named::F10, Modifiers::SHIFT), winui),
            (named(Named::ContextMenu, Modifiers::empty()), false),
            (menu_up(), winui),
        ] {
            let what = format!("{what}: {event:?}");
            let _ = send(&mut window, event, none);
            let point = crate::scale::take_menu_key_at();
            assert_eq!(point.is_some(), asks, "{what}");
            if let Some(point) = point {
                assert!(one[0].contains(point), "{what}: at {point:?}");
            }
        }
    }
    Ok(())
}

/// A keyed table whose rows change between a click's press on row 0 and its
/// release chooses the row pressed, found by its key, and none where that
/// is gone; by its number the row come first would be chosen. Let go over
/// another row GTK's column view chooses the one pressed all the same
/// (GN-89.9), WinUI's none.
#[test]
fn a_press_keeps_its_row_where_the_rows_change() -> TestResult {
    let (start, added, gone) = ([0_u32, 1, 2], [9_u32, 0, 1, 2], [1_u32, 2, 3]);
    for interaction in [ListInteraction::GtkListBox, ListInteraction::WinUiListView] {
        let mut r = kde();
        r.list.interaction = Some(interaction);
        let log: Log = Rc::default();
        let table = |keys: &[u32]| -> Result<El<'static>, crate::Unmapped> {
            let push = Rc::clone(&log);
            let columns = vec![Column::new(label("Name")).width(Length::Fixed(80.0))];
            let rows = keys.iter().map(|_| vec![label("x")]).collect();
            let chosen = Some(keys.len() - 1);
            let table = Table::new(&r, columns, rows, chosen, move |i| {
                push.borrow_mut().push(Sent::Row(i));
            })?;
            Ok(table.row_keys(keys.to_vec()).into())
        };
        let beside = match interaction {
            ListInteraction::GtkListBox => vec![Sent::Row(1)],
            _ => vec![],
        };
        for (keys, row, sent) in [
            (added.as_slice(), 0, beside),
            (added.as_slice(), 1, vec![Sent::Row(1)]),
            (gone.as_slice(), 0, vec![]),
        ] {
            log.borrow_mut().clear();
            let mut window = Window::new(table(&start)?, SIZE)?;
            let center = |window: &Window<'_>, row: usize| {
                let (_, _, rows) = nodes(window);
                (rows.get(row).and_then(|row| row.first())).map(Rectangle::center)
            };
            let first = center(&window, 0).ok_or("no cell")?;
            let _ = send(&mut window, press(), at(first));
            window.rebuild(table(keys)?);
            let _ = window.redraw_at(iced_core::time::Instant::now());
            let over = center(&window, row).ok_or("no cell")?;
            let _ = send(&mut window, release(), at(over));
            assert_eq!(*log.borrow(), sent, "{interaction:?}: {keys:?}, over {row}");
        }
    }
    Ok(())
}

/// `list.selects_at_press` in a table, AppKit's and GTK's: `false` chooses
/// at the release on the row pressed, the press giving the focus, `true` at
/// the press; unstated each its own, GTK's column view choosing the row
/// pressed though let go beside it (gnome-rows.md GN-89.9). Without the
/// field the first two cases would choose at the press and the fourth at the
/// release.
#[test]
fn a_press_chooses_when_the_table_states() -> TestResult {
    let (ns, gtk) = (ListInteraction::NsTableView, ListInteraction::GtkListBox);
    for (interaction, stated, beside, pressed, released) in [
        (ns, Some(false), false, vec![], vec![Sent::Row(2)]),
        (ns, Some(false), true, vec![], vec![]),
        (ns, None, false, vec![Sent::Row(2)], vec![]),
        (gtk, Some(true), false, vec![Sent::Row(2)], vec![]),
        (gtk, None, false, vec![], vec![Sent::Row(2)]),
        (gtk, None, true, vec![], vec![Sent::Row(2)]),
    ] {
        let what = format!("{interaction:?}, {stated:?}, beside: {beside}");
        let mut r = kde();
        r.list.interaction = Some(interaction);
        r.list.selects_at_press = stated;
        let (mut window, log) = five_of(&r)?;
        let (_, _, rows) = nodes(&window);
        let two = rows.get(2).and_then(|row| row.first()).ok_or("no cell")?;
        let over = rows.get(if beside { 3 } else { 2 });
        let over = over.and_then(|row| row.first()).ok_or("no cell")?;
        let _ = send(&mut window, press(), at(two.center()));
        assert_eq!(log.take(), pressed, "{what}: the press");
        assert!(window.holds_focus(), "{what}: the press");
        let _ = send(&mut window, release(), at(over.center()));
        assert_eq!(log.take(), released, "{what}: the release");
    }
    Ok(())
}

/// `list.takes_focus_at_press` `false`: a press on a cell chooses its row
/// and leaves the table without the focus.
#[test]
fn a_press_gives_the_focus_as_the_table_states() -> TestResult {
    for (stated, focuses) in [(None, true), (Some(false), false)] {
        let mut r = kde();
        r.list.takes_focus_at_press = stated;
        let (mut window, log) = table_of(&r, Spec::default())?;
        let (_, _, rows) = nodes(&window);
        let point = (rows.get(1).and_then(|row| row.first()))
            .ok_or("no cell")?
            .center();
        let _ = send(&mut window, press(), at(point));
        assert_eq!(*log.borrow(), [Sent::Row(1)], "{stated:?}");
        assert_eq!(window.holds_focus(), focuses, "{stated:?}");
    }
    Ok(())
}
