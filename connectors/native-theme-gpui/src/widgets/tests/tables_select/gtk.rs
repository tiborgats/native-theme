//! A table of rows under GNOME's lists (`list.interaction` `GtkListBox`),
//! which answers as a `GtkColumnView` (gnome-rows.md GN-89.1 to GN-89.9).

use gpui::FocusHandle;
use gpui_component::table::TableEvent;
use native_theme::ListInteraction;

use super::*;

gpui::actions!(native_table_keys_test, [ToTable]);

/// The key context of what has the focus beside the table.
const OTHER: &str = "TableKeysOther";

/// A [`gnome_window`]'s table, what stands before it, and the rows it told
/// activated.
struct Drawn {
    state: PicksState,
    other: FocusHandle,
    opened: Rc<RefCell<Vec<usize>>>,
}

/// A window of [`Picks`] in `mode`, `off` disabled, its lists answering by
/// `interaction`, after something else that Tab gives the table the focus
/// from; the table has the focus, and no row was clicked.
fn rows_window(
    cx: &mut TestAppContext,
    mode: Option<(SelectionMode, SelectionUnit)>,
    off: &'static [usize],
    interaction: ListInteraction,
) -> (&mut VisualTestContext, Drawn) {
    rows_window_with(cx, mode, off, |r| r.list.interaction = Some(interaction))
}

/// [`rows_window`] under kde-breeze light with `edit` made to it.
pub(super) fn rows_window_with(
    cx: &mut TestAppContext,
    mode: Option<(SelectionMode, SelectionUnit)>,
    off: &'static [usize],
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> (&mut VisualTestContext, Drawn) {
    rows_window_high(cx, mode, off, 480., edit)
}

/// [`rows_window_with`], the table in a box `high`.
pub(super) fn rows_window_high(
    cx: &mut TestAppContext,
    mode: Option<(SelectionMode, SelectionUnit)>,
    off: &'static [usize],
    high: f32,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> (&mut VisualTestContext, Drawn) {
    cx.update(|cx| {
        cx.bind_keys([
            gpui::KeyBinding::new("tab", ToTable, Some(OTHER)),
            gpui::KeyBinding::new("shift-tab", ToTable, Some(OTHER)),
            gpui::KeyBinding::new("secondary-tab", ToTable, Some(OTHER)),
            gpui::KeyBinding::new("secondary-shift-tab", ToTable, Some(OTHER)),
        ]);
    });
    let held: Rc<RefCell<Option<(PicksState, FocusHandle)>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |window, cx| {
            let parts = TableParts::of(cx, gpui_component::Size::default());
            let source_parts = parts.clone();
            let state = window.use_keyed_state("rows", cx, |window, cx| {
                let source = Picks {
                    parts: source_parts,
                    mode,
                    rows: ROWS,
                    off: off.to_vec(),
                    told: Rc::default(),
                    menus: Rc::default(),
                    heads: Rc::default(),
                    slot: None,
                };
                TableMirror::state(source, window, cx)
            });
            let other = window
                .use_keyed_state("rows-other", cx, |_, cx| cx.focus_handle().tab_stop(true))
                .read(cx)
                .clone();
            *kept.borrow_mut() = Some((state.clone(), other.clone()));
            let table = TableMirror::data_table(&state, cx);
            div()
                .on_action(move |_: &ToTable, window, cx| {
                    gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx);
                })
                .child(
                    div()
                        .h(px(20.))
                        .key_context(OTHER)
                        .track_focus(&other)
                        .debug_selector(|| "rows-other".into()),
                )
                .child(
                    div()
                        .w(px(400.))
                        .h(px(high))
                        .child(TablePlace::new(&state, &parts, table, cx)),
                )
                .into_any_element()
        }),
    );
    let (state, other) = held.borrow().clone().expect("the table was drawn");
    let opened: Rc<RefCell<Vec<usize>>> = Rc::default();
    let told = opened.clone();
    cx.update(|window, cx| {
        window.activate_window();
        cx.subscribe(&state, move |_, event: &TableEvent, _| {
            if let TableEvent::DoubleClickedRow(row) = event {
                told.borrow_mut().push(*row);
            }
        })
        .detach();
    });
    cx.run_until_parked();
    redraw(cx);
    let drawn = Drawn {
        state,
        other,
        opened,
    };
    (cx, drawn)
}

/// [`rows_window`] under GNOME's rules.
fn gnome_window(
    cx: &mut TestAppContext,
    mode: Option<(SelectionMode, SelectionUnit)>,
    off: &'static [usize],
) -> (&mut VisualTestContext, Drawn) {
    rows_window(cx, mode, off, ListInteraction::GtkListBox)
}

const SEVERAL: Option<(SelectionMode, SelectionUnit)> =
    Some((SelectionMode::Extended, SelectionUnit::Rows));
const ONE: Option<(SelectionMode, SelectionUnit)> =
    Some((SelectionMode::Single, SelectionUnit::Rows));

/// The current row and the selected ones, the mirror's or, where its source
/// names no mode, component's.
fn rows_of(cx: &mut VisualTestContext, table: &Drawn) -> (Option<usize>, Vec<usize>) {
    redraw(cx);
    let current = current_of(cx, &table.state).map(|(row, _)| row);
    let own = match own_selection(cx, &table.state) {
        TableSelection::Row(row) => vec![row],
        _ => picked_rows(cx, &table.state),
    };
    (current, own)
}

fn other_focused(cx: &mut VisualTestContext, table: &Drawn) -> bool {
    cx.update(|window, _| table.other.is_focused(window))
}

fn focus_other(cx: &mut VisualTestContext, table: &Drawn) {
    cx.update(|window, cx| table.other.focus(window, cx));
    redraw(cx);
}

/// The keys after a click on row 2, the current row, the selected ones and
/// the fact row. Without GNOME's rules component's table answers, which
/// keeps one row, moves no focus alone and knows no Space.
type Case = (&'static str, usize, &'static [usize], &'static str);
const ALL: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

const SEVERAL_KEYS: &[Case] = &[
    ("down", 3, &[3], "GN-89.1"),
    ("up", 1, &[1], "GN-89.1"),
    ("end", 11, &[11], "GN-89.1"),
    ("home", 0, &[0], "GN-89.1"),
    ("end down", 11, &[11], "GN-89.1: no wrap"),
    ("shift-down shift-down", 4, &[2, 3, 4], "GN-89.3"),
    ("shift-down shift-down shift-up", 3, &[2, 3], "GN-89.3"),
    ("shift-home", 0, &[0, 1, 2], "GN-89.3"),
    ("secondary-shift-down", 3, &[2, 3], "GN-89.3"),
    ("secondary-shift-home", 0, &[0, 1, 2], "GN-89.3"),
    ("secondary-down", 3, &[2], "GN-89.2"),
    ("secondary-end", 11, &[2], "GN-89.2"),
    ("secondary-down space", 3, &[2, 3], "GN-89.4"),
    ("secondary-down secondary-space", 3, &[2, 3], "GN-89.4"),
    ("space", 2, &[], "GN-89.4"),
    ("secondary-down shift-space", 3, &[2, 3], "GN-89.4"),
    (
        "secondary-down secondary-shift-space",
        3,
        &[2, 3],
        "GN-89.4",
    ),
    ("shift-space shift-space", 2, &[2], "GN-89.4: never undone"),
    ("secondary-down enter", 3, &[2], "GN-89.5"),
    ("secondary-a", 2, ALL, "GN-89.6"),
    ("secondary-a secondary-a", 2, ALL, "GN-89.6"),
    ("secondary-a secondary-shift-a", 2, &[], "GN-89.6"),
    ("left", 2, &[2], "GN-89.6"),
    ("right", 2, &[2], "GN-89.6"),
    ("tab", 3, &[2], "GN-89.7"),
    ("shift-tab", 1, &[2], "GN-89.7"),
];

/// Those of a table of one selectable row, its mode named or component's
/// own.
const ONE_KEYS: &[Case] = &[
    ("down", 3, &[3], "GN-89.1"),
    ("shift-down", 3, &[3], "GN-89.3"),
    ("end", 11, &[11], "GN-89.1"),
    ("secondary-down", 3, &[2], "GN-89.2"),
    ("secondary-down space", 3, &[3], "GN-89.4"),
    ("space", 2, &[2], "GN-89.4: never undone"),
    ("secondary-space", 2, &[2], "GN-89.4"),
    ("secondary-down shift-space", 3, &[3], "GN-89.4"),
    ("secondary-down secondary-shift-space", 3, &[3], "GN-89.4"),
    ("shift-space", 2, &[2], "GN-89.4: never undone"),
    ("secondary-shift-a", 2, &[2], "GN-89.6: nothing changes"),
    ("tab", 3, &[2], "GN-89.7"),
];

#[gpui::test]
fn gnomes_keys_in_a_table(base: &mut TestAppContext) {
    for (mode, cases) in [(SEVERAL, SEVERAL_KEYS), (ONE, ONE_KEYS), (None, ONE_KEYS)] {
        for &(keys, current, selected, row) in cases {
            let mut base = base.clone();
            let (cx, table) = gnome_window(&mut base, mode, &[]);
            click(cx, (2, 1), Modifiers::none());
            key(cx, keys);
            assert_eq!(
                rows_of(cx, &table),
                (Some(current), selected.to_vec()),
                "{mode:?}: {keys} ({row})"
            );
        }
    }
}

/// GN-89.8, GN-89.9: a press gives the focus and makes its row current; the
/// selection changes at the release, wherever it is; Control turns the row
/// over, Shift selects the range in place of the rest, both add it. Under
/// component's rules a release elsewhere selects nothing and Control and
/// Shift change no table of one selection.
#[gpui::test]
fn gnomes_presses_in_a_table(base: &mut TestAppContext) {
    let (cx, table) = gnome_window(base, SEVERAL, &[]);
    click(cx, (1, 0), Modifiers::none());
    focus_other(cx, &table);
    let (on, elsewhere) = (
        centre(bounds(cx, CELL_NAMES[3][1])),
        centre(bounds(cx, CELL_NAMES[6][1])),
    );
    cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    assert!(!other_focused(cx, &table), "the focus at the press");
    assert_eq!(rows_of(cx, &table), (Some(3), vec![1]), "held");
    cx.simulate_mouse_up(elsewhere, MouseButton::Left, Modifiers::none());
    assert_eq!(rows_of(cx, &table), (Some(3), vec![3]), "let go elsewhere");
    let control = cx.update(|_, cx| Modifiers::secondary_key(cx));
    let both = Modifiers {
        shift: true,
        ..control
    };
    click(cx, (5, 0), control);
    assert_eq!(rows_of(cx, &table).1, [3, 5], "Control");
    click(cx, (7, 0), Modifiers::shift());
    assert_eq!(rows_of(cx, &table).1, [5, 6, 7], "Shift");
    click(cx, (9, 0), control);
    click(cx, (8, 0), both);
    assert_eq!(rows_of(cx, &table).1, [5, 6, 7, 8, 9], "both");
    click(cx, (6, 0), control);
    assert_eq!(rows_of(cx, &table).1, [5, 7, 8, 9], "taken out");
    click_head(cx, 1, Modifiers::none());
    assert_eq!(rows_of(cx, &table).1, [5, 7, 8, 9], "a column's title");
}

/// A press whose release never came is over at the next press in the window
/// and as the window is deactivated. Kept, the release of a press begun
/// beside the table would select its row.
#[gpui::test]
fn gnomes_lost_release_in_a_table(base: &mut TestAppContext) {
    let (cx, table) = gnome_window(base, SEVERAL, &[]);
    click(cx, (1, 0), Modifiers::none());
    let on = centre(bounds(cx, CELL_NAMES[3][1]));
    let beside = centre(bounds(cx, "rows-other"));
    for pressed in [true, false] {
        cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        if pressed {
            cx.simulate_mouse_down(beside, MouseButton::Left, Modifiers::none());
        } else {
            cx.deactivate_window();
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
        }
        cx.simulate_mouse_up(beside, MouseButton::Left, Modifiers::none());
        assert_eq!(rows_of(cx, &table).1, [1], "a press beside it: {pressed}");
    }
}

/// GN-89.9, GN-89.10: the other buttons and a press on a disabled row
/// select nothing and move no focus, the keys pass the disabled row over,
/// and neither a range nor Ctrl+A takes it. Component's table gives itself
/// the focus at each of these presses.
#[gpui::test]
fn gnomes_dead_presses_in_a_table(base: &mut TestAppContext) {
    for mode in [SEVERAL, None] {
        let mut base = base.clone();
        let (cx, table) = gnome_window(&mut base, mode, &[4]);
        click(cx, (3, 0), Modifiers::none());
        focus_other(cx, &table);
        for (at, button) in [
            ((1, 0), MouseButton::Right),
            ((1, 0), MouseButton::Middle),
            ((4, 0), MouseButton::Left),
        ] {
            press_cell(cx, at, button, Modifiers::none());
            let what = format!("{mode:?}: {button:?} on row {}", at.0);
            assert_eq!(rows_of(cx, &table), (Some(3), vec![3]), "{what}");
            assert!(other_focused(cx, &table), "{what}: the focus");
        }
        click(cx, (3, 0), Modifiers::none());
        key(cx, "down");
        assert_eq!(rows_of(cx, &table), (Some(5), vec![5]), "{mode:?}: Down");
        if mode.is_some() {
            key(cx, "shift-up");
            assert_eq!(rows_of(cx, &table).1, [3, 5], "the range");
            key(cx, "secondary-a");
            assert_eq!(rows_of(cx, &table).1.len(), ROWS - 1, "Ctrl+A");
        }
    }
}

/// GN-89.5: Enter and a double click tell the row activated; Control and
/// Shift with Enter do not.
#[gpui::test]
fn gnomes_enter_in_a_table(base: &mut TestAppContext) {
    let (cx, table) = gnome_window(base, SEVERAL, &[]);
    click(cx, (2, 0), Modifiers::none());
    key(cx, "secondary-down secondary-enter shift-enter");
    assert!(table.opened.borrow().is_empty());
    key(cx, "enter");
    assert_eq!(*table.opened.borrow(), [3]);
    click(cx, (6, 0), Modifiers::none());
    click(cx, (6, 0), Modifiers::none());
    assert_eq!(*table.opened.borrow(), [3, 6], "a double click");
}

/// GN-89.7: Tab leaves off the last row, Shift+Tab off the first, Control
/// with Tab from any; Tab into the table goes to its first row whatever is
/// selected, Shift+Tab to its last where the focus was in it before, with
/// Control too, which taken for no Tab would leave row 2 current.
#[gpui::test]
fn gnomes_tab_in_a_table(base: &mut TestAppContext) {
    let (cx, table) = gnome_window(base, SEVERAL, &[]);
    for (keys, leaves) in [
        ("end tab", true),
        ("home shift-tab", true),
        ("home tab", false),
        ("home secondary-tab", true),
    ] {
        click(cx, (2, 0), Modifiers::none());
        key(cx, keys);
        assert_eq!(other_focused(cx, &table), leaves, "{keys}");
    }
    for (stroke, current) in [
        ("tab", 0),
        ("shift-tab", 11),
        ("secondary-tab", 0),
        ("secondary-shift-tab", 11),
    ] {
        click(cx, (2, 0), Modifiers::none());
        focus_other(cx, &table);
        key(cx, stroke);
        redraw(cx);
        assert!(!other_focused(cx, &table), "precondition: the table's");
        assert_eq!(rows_of(cx, &table), (Some(current), vec![2]), "{stroke}");
    }
}

/// A table's row is chosen at its press or at its release over it as the
/// theme states it (`list.selects_at_press`), a table of one own selection
/// and component's alike; without the theme's word KDE's press would choose
/// it, GNOME's and component's release.
#[gpui::test]
fn a_table_chooses_when_the_theme_says(base: &mut TestAppContext) {
    for (interaction, mode) in [
        (ListInteraction::QtItemView, SEVERAL),
        (ListInteraction::QtItemView, None),
        (ListInteraction::GtkListBox, SEVERAL),
        (ListInteraction::GtkListBox, None),
        (ListInteraction::NsTableView, None),
    ] {
        for at_press in [true, false] {
            let what = format!("{interaction:?}, {mode:?}, {at_press}");
            let mut base = base.clone();
            let (cx, table) = rows_window_with(&mut base, mode, &[], |r| {
                r.list.interaction = Some(interaction);
                r.list.selects_at_press = Some(at_press);
            });
            let [on, off] = [3, 6].map(|row: usize| centre(bounds(cx, CELL_NAMES[row][1])));
            let left = MouseButton::Left;
            click(cx, (1, 1), Modifiers::none());
            assert_eq!(rows_of(cx, &table).1, [1], "precondition: {what}");
            cx.simulate_mouse_down(on, left, Modifiers::none());
            let held = if at_press { 3 } else { 1 };
            assert_eq!(rows_of(cx, &table).1, [held], "{what}: held");
            cx.simulate_mouse_up(on, left, Modifiers::none());
            assert_eq!(rows_of(cx, &table).1, [3], "{what}: released");
            // GNOME's rows take the release wherever it is (GN-89.9).
            if interaction != ListInteraction::GtkListBox {
                cx.simulate_mouse_down(off, left, Modifiers::none());
                cx.simulate_mouse_up(on, left, Modifiers::none());
                let want = if at_press { 6 } else { 3 };
                assert_eq!(rows_of(cx, &table).1, [want], "{what}: let go elsewhere");
            }
        }
    }
}

/// A table of cells under GNOME's rules, which has no such view, stays
/// component's, and KDE's of rows its own: the press selects, and Space
/// with Control alone turns the row over.
#[gpui::test]
fn other_tables_are_not_gnomes(base: &mut TestAppContext) {
    let mut app = base.clone();
    let cells = Some((SelectionMode::Extended, SelectionUnit::Items));
    let (cx, table) = gnome_window(&mut app, cells, &[]);
    click(cx, (2, 1), Modifiers::none());
    assert_eq!(own_selection(cx, &table.state), TableSelection::Row(2));
    assert_eq!(current_of(cx, &table.state), None, "no current cell");

    let (cx, table) = rows_window(base, SEVERAL, &[], ListInteraction::QtItemView);
    let at = centre(bounds(cx, CELL_NAMES[2][1]));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    assert_eq!(rows_of(cx, &table), (Some(2), vec![2]), "at the press");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    key(cx, "space");
    assert_eq!(rows_of(cx, &table).1, [2], "Space keeps it");
}
