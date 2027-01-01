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
    let table = Table::new(&r, columns, rows, Some(1), move |i| {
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
/// the column kept (GN-29, F2I-3.1, F2I-3.3, windows.md E36, E38, E39).
/// Without the rules no key
/// would be taken, as where no interaction is stated.
#[test]
fn a_tables_keys_are_the_lists() -> TestResult {
    use Named::{ArrowDown, ArrowUp, End, Home, Space, Tab};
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
        (plain(Tab), None, 3, false),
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
