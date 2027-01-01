//! A table whose [`TableMirror`] keeps the selection itself
//! ([`TableSource::selection_mode`]), under kde-breeze light: several rows,
//! columns, or none, by presses, the headers' sections and the keys, as a
//! Qt item view under its selection mode (kde-more.md K1172, K1173, K1182
//! to K1184, K1258 to K1279); and the Menu key and Shift+F10 (K1185, K1218
//! to K1223).

use gpui::{Entity, Modifiers, MouseButton, prelude::FluentBuilder as _};
use gpui_component::menu::{PopupMenu, PopupMenuItem};
use gpui_component::table::{Column, TableSelection, TableState};

use super::*;

mod appkit;
mod gtk;
mod row_ring;

/// The columns' widths, by the application's index.
const WIDTHS: [f32; 3] = [120., 90., 60.];

/// How many rows a [`Picks`] starts with.
const ROWS: usize = 12;

/// The debug selectors of the columns' header contents.
const HEADS: [&str; 3] = ["pick-head-0", "pick-head-1", "pick-head-2"];

/// The debug selectors of the rows.
const ROW_NAMES: [&str; ROWS] = [
    "pick-row-0",
    "pick-row-1",
    "pick-row-2",
    "pick-row-3",
    "pick-row-4",
    "pick-row-5",
    "pick-row-6",
    "pick-row-7",
    "pick-row-8",
    "pick-row-9",
    "pick-row-10",
    "pick-row-11",
];

/// The texts of the first column's cells, by which the letters typed find a
/// row.
const WORDS: [&str; ROWS] = [
    "alpha", "bravo", "beta", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india",
    "juliett", "kilo",
];

/// The debug selectors of the cells' contents, by row and the application's
/// column.
const CELL_NAMES: [[&str; 3]; ROWS] = [
    ["pick-0-0", "pick-0-1", "pick-0-2"],
    ["pick-1-0", "pick-1-1", "pick-1-2"],
    ["pick-2-0", "pick-2-1", "pick-2-2"],
    ["pick-3-0", "pick-3-1", "pick-3-2"],
    ["pick-4-0", "pick-4-1", "pick-4-2"],
    ["pick-5-0", "pick-5-1", "pick-5-2"],
    ["pick-6-0", "pick-6-1", "pick-6-2"],
    ["pick-7-0", "pick-7-1", "pick-7-2"],
    ["pick-8-0", "pick-8-1", "pick-8-2"],
    ["pick-9-0", "pick-9-1", "pick-9-2"],
    ["pick-10-0", "pick-10-1", "pick-10-2"],
    ["pick-11-0", "pick-11-1", "pick-11-2"],
];

/// The selections a mirror told, each its cells.
type ToldCells = Rc<RefCell<Vec<Vec<(usize, usize)>>>>;

/// A table of [`ROWS`] rows of three columns drawn through [`TableParts`],
/// in the selection mode `mode`, telling each change of the mirror's
/// selection in `told` and each Menu key in `menus`.
struct Picks {
    parts: TableParts,
    mode: Option<(SelectionMode, SelectionUnit)>,
    rows: usize,
    /// The disabled rows.
    off: Vec<usize>,
    told: ToldCells,
    menus: Rc<RefCell<Vec<KeyMenuPlace>>>,
    /// Whether each column's header cell was last drawn selected.
    heads: Rc<RefCell<[bool; 3]>>,
    /// Where the Menu key opens a context menu round the place, if any.
    slot: Option<KeyMenuSlot>,
    /// Whether each row has a context menu of its own.
    row_menus: bool,
}

impl TableSource for Picks {
    fn columns_count(&self, _: &App) -> usize {
        WIDTHS.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        let width = WIDTHS.get(col_ix).copied().unwrap_or_default();
        Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(width))
    }

    fn row_disabled(&self, row_ix: usize, _: &App) -> bool {
        self.off.contains(&row_ix)
    }

    fn selection_mode(&self, _: &App) -> Option<(SelectionMode, SelectionUnit)> {
        self.mode
    }

    fn cell_text(&self, row_ix: usize, col_ix: usize, _: &App) -> String {
        let word = WORDS.get(row_ix).filter(|_| col_ix == 0);
        word.map(|word| (*word).to_owned()).unwrap_or_default()
    }

    fn selection_changed(&mut self, selection: &ItemSelection, _: &mut TableCx<'_, Self>) {
        self.told.borrow_mut().push(selection.units().collect());
    }

    fn menu_key(
        &mut self,
        menu: KeyMenuPlace,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) -> bool {
        self.menus.borrow_mut().push(menu);
        self.slot
            .as_ref()
            .is_some_and(|slot| slot.open(menu, window, cx))
    }

    fn context_menu(
        &mut self,
        _: usize,
        menu: PopupMenu,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> PopupMenu {
        if self.row_menus {
            menu.item(PopupMenuItem::new("Own"))
        } else {
            menu
        }
    }

    fn render_header(
        &mut self,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> gpui::Stateful<gpui::Div> {
        self.parts.header(div().id("header"))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        let title = div()
            .when_some(HEADS.get(col_ix).copied(), |title, name| {
                title.debug_selector(move || name.into())
            })
            .child(format!("Column {col_ix}"));
        let head = self
            .parts
            .head_cell(col_ix, title)
            .last(col_ix + 1 == WIDTHS.len());
        if let Some(told) = self.heads.borrow_mut().get_mut(col_ix) {
            *told = head.is_selected();
        }
        head
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let row = div()
            .id(("row", row_ix))
            .when_some(ROW_NAMES.get(row_ix).copied(), |row, name| {
                row.debug_selector(move || name.into())
            });
        self.parts.row(row_ix, row, false)
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        let name = CELL_NAMES
            .get(row_ix)
            .and_then(|row| row.get(col_ix))
            .copied();
        self.parts.cell(
            div()
                .when_some(name, |cell, name| cell.debug_selector(move || name.into()))
                .size_full()
                .child(format!("Cell {row_ix} {col_ix}")),
            false,
        )
    }
}

/// The table of a [`picks_window`].
type PicksState = Entity<TableState<TableMirror<Picks>>>;

/// What a [`picks_window`]'s table told: the mirror's selections, the
/// Menu key's menus, the header cells drawn selected, and the Menu and F10
/// keys that reached what holds the place.
#[derive(Default)]
struct Seen {
    told: ToldCells,
    menus: Rc<RefCell<Vec<KeyMenuPlace>>>,
    heads: Rc<RefCell<[bool; 3]>>,
    passed: Rc<RefCell<Vec<String>>>,
}

/// A window under kde-breeze light, right to left where `rtl`, drawing
/// [`Picks`] in `mode` in a [`TablePlace`] 400 wide and 380 high, inside
/// an element noting the Menu and F10 keys that reach it, after its first
/// frames, its window active and the table focused.
fn picks_window(
    cx: &mut TestAppContext,
    mode: Option<(SelectionMode, SelectionUnit)>,
    rtl: bool,
) -> (&mut VisualTestContext, PicksState, Seen) {
    picks_window_with(cx, mode, rtl, None)
}

/// [`picks_window`], the place inside a [`NativeContextMenu`] of two rows
/// whose menu the Menu key opens through `slot` where it is given.
fn picks_window_with(
    cx: &mut TestAppContext,
    mode: Option<(SelectionMode, SelectionUnit)>,
    rtl: bool,
    slot: Option<KeyMenuSlot>,
) -> (&mut VisualTestContext, PicksState, Seen) {
    let direction = if rtl {
        gpui_base::LayoutDirection::Rtl
    } else {
        gpui_base::LayoutDirection::Ltr
    };
    cx.update(|cx| direction.set_global(cx));
    let held: Rc<RefCell<Option<PicksState>>> = Rc::default();
    let seen = Seen::default();
    let kept = held.clone();
    let (told, menus, passed) = (seen.told.clone(), seen.menus.clone(), seen.passed.clone());
    let heads = seen.heads.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let parts = TableParts::of(cx, gpui_component::Size::default());
            let source_parts = parts.clone();
            let (told, menus, source_slot) = (told.clone(), menus.clone(), slot.clone());
            let heads = heads.clone();
            let state = window.use_keyed_state("picks", cx, |window, cx| {
                let source = Picks {
                    parts: source_parts,
                    mode,
                    rows: ROWS,
                    off: Vec::new(),
                    told,
                    menus,
                    heads,
                    slot: source_slot,
                    row_menus: false,
                };
                TableMirror::state(source, window, cx)
            });
            *kept.borrow_mut() = Some(state.clone());
            let table = TableMirror::data_table(&state, cx);
            let passed = passed.clone();
            let place = div()
                .w(px(400.))
                .h(px(380.))
                .child(TablePlace::new(&state, &parts, table, cx));
            let place = match &slot {
                Some(slot) => place
                    .native_context_menu(|b| {
                        b.item(MenuItem::new("Cut")).item(MenuItem::new("Copy"))
                    })
                    .key_menu(slot)
                    .into_any_element(),
                None => place.into_any_element(),
            };
            div()
                .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                    if matches!(event.keystroke.key.as_str(), "menu" | "f10") {
                        passed.borrow_mut().push(event.keystroke.key.clone());
                    }
                })
                .child(place)
                .into_any_element()
        }),
    );
    let state = held.borrow().clone().expect("the table was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    redraw(cx);
    (cx, state, seen)
}

/// The mirror's selected units: `(row, 0)` for rows, `(0, col)` for
/// columns, `(row, col)` for cells.
fn picked(cx: &mut VisualTestContext, state: &PicksState) -> Vec<(usize, usize)> {
    redraw(cx);
    cx.update(|_, cx| state.read(cx).delegate().selection().units().collect())
}

/// The mirror's selected rows.
fn picked_rows(cx: &mut VisualTestContext, state: &PicksState) -> Vec<usize> {
    picked(cx, state).into_iter().map(|(row, _)| row).collect()
}

/// The mirror's selected columns.
fn picked_columns(cx: &mut VisualTestContext, state: &PicksState) -> Vec<usize> {
    picked(cx, state).into_iter().map(|(_, col)| col).collect()
}

/// The mirror's current cell.
fn current_of(cx: &mut VisualTestContext, state: &PicksState) -> Option<(usize, usize)> {
    cx.update(|_, cx| state.read(cx).delegate().current().get())
}

/// Component's own selection, which a mirror keeping the selection leaves
/// empty.
fn own_selection(cx: &mut VisualTestContext, state: &PicksState) -> TableSelection {
    cx.update(|_, cx| state.read(cx).selection())
}

/// A press and a release of `button` with `modifiers` on the cell at
/// `row` and `col` (the application's).
fn press_cell(
    cx: &mut VisualTestContext,
    (row, col): (usize, usize),
    button: MouseButton,
    modifiers: Modifiers,
) {
    let name = CELL_NAMES[row][col];
    let at = centre(bounds(cx, name));
    cx.simulate_mouse_down(at, button, modifiers);
    cx.simulate_mouse_up(at, button, modifiers);
    redraw(cx);
}

/// A left click with `modifiers` on the cell at `row` and `col`.
fn click(cx: &mut VisualTestContext, at: (usize, usize), modifiers: Modifiers) {
    press_cell(cx, at, MouseButton::Left, modifiers);
}

/// A left click with `modifiers` on column `col`'s header section.
fn click_head(cx: &mut VisualTestContext, col: usize, modifiers: Modifiers) {
    let at = centre(bounds(cx, HEADS[col]));
    cx.simulate_mouse_down(at, MouseButton::Left, modifiers);
    cx.simulate_mouse_up(at, MouseButton::Left, modifiers);
    redraw(cx);
}

/// `key` pressed, the table drawn again.
fn key(cx: &mut VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    redraw(cx);
}

/// KQ-63.3 (K1173), `ExtendedSelection` by rows: from a click on row 5,
/// Shift+Down and Shift+Up extend and shrink the range from it; a
/// Ctrl+click on row 8 adds it and anchors there, the rows before kept
/// beside a Shift range; Ctrl+A selects every row; a plain Down then
/// selects the next row alone. Component's own selection stays empty and
/// the source hears each change.
#[gpui::test]
fn extended_rows_follow_shift_control_and_control_a(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, seen) = picks_window(base, mode, false);
    click(cx, (5, 0), Modifiers::none());
    assert_eq!(picked_rows(cx, &state), [5]);
    for (stroke, want) in [
        ("shift-down", vec![5, 6]),
        ("shift-down", vec![5, 6, 7]),
        ("shift-up", vec![5, 6]),
    ] {
        key(cx, stroke);
        assert_eq!(picked_rows(cx, &state), want, "{stroke}");
    }
    click(cx, (8, 0), Modifiers::control());
    assert_eq!(picked_rows(cx, &state), [5, 6, 8], "Ctrl+click 8");
    key(cx, "shift-down");
    assert_eq!(picked_rows(cx, &state), [5, 6, 8, 9], "Shift+Down from 8");
    key(cx, "ctrl-a");
    assert_eq!(
        picked_rows(cx, &state),
        (0..ROWS).collect::<Vec<_>>(),
        "Ctrl+A"
    );
    assert_eq!(current_of(cx, &state), Some((9, 0)), "Ctrl+A moves nothing");
    key(cx, "down");
    assert_eq!(picked_rows(cx, &state), [10], "Down");
    assert_eq!(own_selection(cx, &state), TableSelection::None);
    assert_eq!(
        seen.told.borrow().last().cloned(),
        Some(vec![(10, 0)]),
        "the source told"
    );
}

/// KQ-63.3 (K1173) and KQ-77.3 (K1260): Control with the arrows moves the
/// current row and keeps the selection; Space adds the current row;
/// Control with Space turns it over and anchors there, a Shift range then
/// keeping the rows selected before.
#[gpui::test]
fn extended_control_keys_keep_and_space_adds(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, _) = picks_window(base, mode, false);
    click(cx, (3, 0), Modifiers::none());
    key(cx, "ctrl-down");
    key(cx, "ctrl-down");
    assert_eq!(current_of(cx, &state), Some((5, 0)));
    assert_eq!(picked_rows(cx, &state), [3], "Control moves keep it");
    for (stroke, want) in [
        ("space", vec![3, 5]),
        ("space", vec![3, 5]),
        ("ctrl-space", vec![3]),
        ("ctrl-space", vec![3, 5]),
        ("shift-down", vec![3, 5, 6]),
    ] {
        key(cx, stroke);
        assert_eq!(picked_rows(cx, &state), want, "{stroke}");
    }
}

/// KQ-77.6, KQ-77.10 (K1263, K1270), KQ-72.7 (K1224): with rows 3 and 5
/// selected, a right press on selected row 3 makes it current and keeps
/// both, one on unselected row 8 selects it alone, and one with Control on
/// row 2 makes it current and changes nothing.
#[gpui::test]
fn a_right_press_keeps_a_selection_it_lands_in(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, _) = picks_window(base, mode, false);
    click(cx, (3, 0), Modifiers::none());
    click(cx, (5, 0), Modifiers::control());
    assert_eq!(picked_rows(cx, &state), [3, 5]);
    press_cell(cx, (3, 1), MouseButton::Right, Modifiers::none());
    assert_eq!(current_of(cx, &state), Some((3, 1)));
    assert_eq!(picked_rows(cx, &state), [3, 5], "on a selected row");
    press_cell(cx, (8, 1), MouseButton::Right, Modifiers::none());
    assert_eq!(picked_rows(cx, &state), [8], "on an unselected row");
    press_cell(cx, (2, 1), MouseButton::Right, Modifiers::control());
    assert_eq!(current_of(cx, &state), Some((2, 1)));
    assert_eq!(picked_rows(cx, &state), [8], "with Control");
}

/// KQ-77.4 (K1261): with rows 3 and 5 selected, a middle press on row 3
/// keeps both, and its release over it drops row 5.
#[gpui::test]
fn a_press_inside_the_selection_drops_the_rest_at_its_release(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, _) = picks_window(base, mode, false);
    click(cx, (3, 0), Modifiers::none());
    click(cx, (5, 0), Modifiers::control());
    let at = centre(bounds(cx, CELL_NAMES[3][1]));
    cx.simulate_mouse_down(at, MouseButton::Middle, Modifiers::none());
    assert_eq!(picked_rows(cx, &state), [3, 5], "at the press");
    cx.simulate_mouse_up(at, MouseButton::Middle, Modifiers::none());
    assert_eq!(picked_rows(cx, &state), [3], "at the release");
}

/// A press on a selected row whose release lay outside the table is over at
/// the next press, here on a disabled row, which changes nothing: that
/// press's release over the selected row drops nothing. Without the code the
/// first press, still waiting for its release, would drop row 5.
#[gpui::test]
fn a_release_outside_ends_the_press_before_it(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, _) = picks_window(base, mode, false);
    disable(cx, &state, &[7]);
    click(cx, (3, 0), Modifiers::none());
    click(cx, (5, 0), Modifiers::control());
    let [inside, off] = [(3, 1), (7, 1)].map(|(row, col)| centre(bounds(cx, CELL_NAMES[row][col])));
    let left = MouseButton::Left;
    cx.simulate_mouse_down(inside, left, Modifiers::none());
    cx.simulate_mouse_up(gpui::point(px(900.), px(700.)), left, Modifiers::none());
    redraw(cx);
    assert_eq!(picked_rows(cx, &state), [3, 5], "released outside");
    cx.simulate_mouse_down(off, left, Modifiers::none());
    cx.simulate_mouse_up(inside, left, Modifiers::none());
    assert_eq!(picked_rows(cx, &state), [3, 5], "released over row 3");
}

/// KQ-78.1 (K1273), `MultiSelection`: each click turns its row over, the
/// keys move the current row alone, Shift with them too, and Space and
/// Ctrl+Space turn the current row over.
#[gpui::test]
fn multi_rows_turn_over_by_click_and_space(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Multi, SelectionUnit::Rows));
    let (cx, state, _) = picks_window(base, mode, false);
    click(cx, (2, 0), Modifiers::none());
    click(cx, (4, 0), Modifiers::none());
    assert_eq!(picked_rows(cx, &state), [2, 4]);
    click(cx, (2, 1), Modifiers::none());
    assert_eq!(picked_rows(cx, &state), [4], "a second click on row 2");
    key(cx, "down");
    assert_eq!(current_of(cx, &state), Some((3, 1)));
    assert_eq!(picked_rows(cx, &state), [4], "Down");
    for (stroke, want) in [("space", vec![3, 4]), ("ctrl-space", vec![4])] {
        key(cx, stroke);
        assert_eq!(picked_rows(cx, &state), want, "{stroke}");
    }
    key(cx, "shift-down");
    assert_eq!(current_of(cx, &state), Some((4, 1)));
    assert_eq!(picked_rows(cx, &state), [4], "Shift+Down");
}

/// KQ-78.6 (K1278), `ContiguousSelection`: rows 3 to 6 selected by a click
/// on 6 and a Shift+click on 3; row 3, current, removed: row 2 becomes
/// current, unselected, rows 3 to 5 (the old 4 to 6) stay selected, and
/// Shift+Down then selects 2 to 5.
#[gpui::test]
fn removing_the_current_row_makes_the_row_above_current(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Contiguous, SelectionUnit::Rows));
    let (cx, state, _) = picks_window(base, mode, false);
    click(cx, (6, 0), Modifiers::none());
    click(cx, (3, 0), Modifiers::shift());
    assert_eq!(picked_rows(cx, &state), [3, 4, 5, 6]);
    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            table.delegate_mut().source_mut().rows = ROWS - 1;
            TableMirror::rows_removed(table, 3, 1, cx);
        });
    });
    redraw(cx);
    assert_eq!(current_of(cx, &state), Some((2, 0)));
    assert_eq!(picked_rows(cx, &state), [3, 4, 5]);
    key(cx, "shift-down");
    assert_eq!(picked_rows(cx, &state), [2, 3, 4, 5]);
}

/// KQ-77.1 (K1258) and KQ-77.7 (K1264), `ExtendedSelection` by columns: the
/// focus makes (0, 0) current with nothing selected; Shift+Right selects
/// columns 0 and 1; a click on column 2's section selects it alone and
/// makes (0, 2) current; Shift and a click on column 0's selects 0 to 2;
/// Control and a click on column 1's drops it; Down selects the current
/// column alone.
#[gpui::test]
fn a_column_table_selects_columns(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Columns));
    let (cx, state, _) = picks_window(base, mode, false);
    assert_eq!(current_of(cx, &state), Some((0, 0)));
    assert!(picked(cx, &state).is_empty(), "the focus selects nothing");
    key(cx, "shift-right");
    assert_eq!(picked_columns(cx, &state), [0, 1], "Shift+Right");
    click_head(cx, 2, Modifiers::none());
    assert_eq!(picked_columns(cx, &state), [2], "column 2's section");
    assert_eq!(current_of(cx, &state), Some((0, 2)));
    click_head(cx, 0, Modifiers::shift());
    assert_eq!(picked_columns(cx, &state), [0, 1, 2], "Shift, column 0");
    click_head(cx, 1, Modifiers::control());
    assert_eq!(picked_columns(cx, &state), [0, 2], "Control, column 1");
    key(cx, "down");
    assert_eq!(current_of(cx, &state), Some((1, 1)));
    assert_eq!(picked_columns(cx, &state), [1], "Down");
    assert_eq!(own_selection(cx, &state), TableSelection::None);
}

/// `rows` disabled in the table from now on.
fn disable(cx: &mut VisualTestContext, state: &PicksState, rows: &[usize]) {
    let rows = rows.to_vec();
    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            table.delegate_mut().source_mut().off = rows;
            cx.notify();
        });
    });
    redraw(cx);
}

/// A left click on a row's vertical header, by its debug selector.
fn click_row_head(cx: &mut VisualTestContext, name: &'static str) {
    let at = centre(bounds(cx, name));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    redraw(cx);
}

/// KQ-77.8 (K1265) in a table selecting cells: a press on a row's vertical
/// header makes its first cell current and selects its cells; one on a
/// disabled row's makes its first cell current and leaves nothing
/// selected, and Down goes to the next row. Without the disabled row's
/// press let through to its header, (5, 1) would stay current and
/// selected.
#[gpui::test]
fn a_vertical_header_press_makes_its_first_cell_current(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Items));
    let (cx, state, _) = picks_window(base, mode, false);
    disable(cx, &state, &[0]);
    click_row_head(cx, "native-row-header-3");
    assert_eq!(current_of(cx, &state), Some((3, 0)));
    assert_eq!(picked(cx, &state), [(3, 0), (3, 1), (3, 2)], "row 3's");
    click(cx, (5, 1), Modifiers::none());
    assert_eq!(picked(cx, &state), [(5, 1)]);
    click_row_head(cx, "native-row-header-0");
    assert_eq!(current_of(cx, &state), Some((0, 0)), "the disabled row");
    assert!(picked(cx, &state).is_empty(), "nothing selected");
    key(cx, "down");
    assert_eq!(current_of(cx, &state), Some((1, 0)), "Down");
    assert_eq!(picked(cx, &state), [(1, 0)], "Down");
}

/// K1173, K1258 and K1266 in a table selecting cells, `ExtendedSelection`:
/// Shift+click and Shift with the arrows select the rectangle from the
/// anchor, Control+click adds a cell and anchors there, a plain Down selects
/// the cell reached alone. By rows the rectangle would be whole rows.
#[gpui::test]
fn a_table_of_cells_selects_rectangles(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Items));
    let (cx, state, _) = picks_window(base, mode, false);
    click(cx, (2, 0), Modifiers::none());
    assert_eq!(picked(cx, &state), [(2, 0)]);
    click(cx, (3, 1), Modifiers::shift());
    assert_eq!(
        picked(cx, &state),
        [(2, 0), (2, 1), (3, 0), (3, 1)],
        "Shift+click"
    );
    key(cx, "shift-up");
    assert_eq!(picked(cx, &state), [(2, 0), (2, 1)], "Shift+Up");
    key(cx, "shift-right");
    assert_eq!(picked(cx, &state), [(2, 0), (2, 1), (2, 2)], "Shift+Right");
    click(cx, (6, 1), Modifiers::control());
    assert_eq!(
        picked(cx, &state),
        [(2, 0), (2, 1), (2, 2), (6, 1)],
        "Ctrl+click"
    );
    key(cx, "down");
    assert_eq!(picked(cx, &state), [(7, 1)], "Down");
    assert_eq!(own_selection(cx, &state), TableSelection::None);
}

/// K281 and K1265 in a table of several selected rows with row 4 disabled:
/// a press on it changes nothing, Shift+Down steps over it and the range
/// leaves it out, and so do Ctrl+A and a Shift+click past it. Without the
/// source's word row 4 would be selected with them.
#[gpui::test]
fn several_selected_rows_leave_a_disabled_one_out(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, _) = picks_window(base, mode, false);
    disable(cx, &state, &[4]);
    click(cx, (3, 0), Modifiers::none());
    click(cx, (4, 1), Modifiers::none());
    assert_eq!(current_of(cx, &state), Some((3, 0)), "a press on row 4");
    assert_eq!(picked_rows(cx, &state), [3], "a press on row 4");
    key(cx, "shift-down");
    assert_eq!(current_of(cx, &state), Some((5, 0)), "Shift+Down");
    assert_eq!(picked_rows(cx, &state), [3, 5], "Shift+Down");
    key(cx, "ctrl-a");
    let enabled: Vec<usize> = (0..ROWS).filter(|&row| row != 4).collect();
    assert_eq!(picked_rows(cx, &state), enabled, "Ctrl+A");
    click(cx, (2, 0), Modifiers::none());
    click(cx, (6, 0), Modifiers::shift());
    assert_eq!(picked_rows(cx, &state), [2, 3, 5, 6], "Shift+click");
}

/// KQ-77.2 (K1259) and KQ-78.2 (K1274), `ExtendedSelection` by rows: Tab
/// and Shift+Tab move through the cells, past a row's end to the next row,
/// selecting the row reached; with Control they move the current cell alone,
/// round from the table's last cell to its first. Without the place's keys
/// Tab would take the focus out.
#[gpui::test]
fn tab_selects_the_row_reached_and_control_tab_none(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, _) = picks_window(base, mode, false);
    click(cx, (5, 1), Modifiers::none());
    for (stroke, at, rows) in [
        ("tab", (5, 2), [5]),
        ("tab", (6, 0), [6]),
        ("ctrl-tab", (6, 1), [6]),
        ("ctrl-shift-tab", (6, 0), [6]),
        ("ctrl-shift-tab", (5, 2), [6]),
        ("shift-tab", (5, 1), [5]),
        ("ctrl-end", (11, 2), [5]),
        ("ctrl-tab", (0, 0), [5]),
        ("ctrl-shift-tab", (11, 2), [5]),
    ] {
        key(cx, stroke);
        assert_eq!(current_of(cx, &state), Some(at), "{stroke}");
        assert_eq!(picked_rows(cx, &state), rows, "{stroke}");
        assert!(table_focused(cx, &state), "{stroke}: the focus");
    }
}

/// K256, K1258 right to left in a table selecting cells: the screen's left
/// is the next column, for Shift with Left and Right too, which extend, and
/// for Control, which moves the current cell alone. Left to right the
/// columns reached would be the other ones.
#[gpui::test]
fn right_to_left_shift_and_control_arrows_are_swapped(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Items));
    let (cx, state, _) = picks_window(base, mode, true);
    click(cx, (2, 1), Modifiers::none());
    key(cx, "shift-left");
    assert_eq!(current_of(cx, &state), Some((2, 2)), "Shift+Left");
    assert_eq!(picked(cx, &state), [(2, 1), (2, 2)], "Shift+Left");
    key(cx, "shift-right");
    key(cx, "shift-right");
    assert_eq!(current_of(cx, &state), Some((2, 0)), "Shift+Right");
    assert_eq!(picked(cx, &state), [(2, 0), (2, 1)], "Shift+Right");
    key(cx, "ctrl-left");
    assert_eq!(current_of(cx, &state), Some((2, 1)), "Ctrl+Left");
    assert_eq!(picked(cx, &state), [(2, 0), (2, 1)], "Ctrl+Left");
    key(cx, "ctrl-right");
    assert_eq!(current_of(cx, &state), Some((2, 0)), "Ctrl+Right");
    assert_eq!(picked(cx, &state), [(2, 0), (2, 1)], "Ctrl+Right");
}

/// The cells of the first 8 rows with the theme's fill of a selected one in
/// a focused table over their content's centre.
fn filled_cells(cx: &mut VisualTestContext) -> Vec<(usize, usize)> {
    use native_theme::{ListKind, ListQuery, ListVariant, WidgetState};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let query = ListQuery::new(WidgetState::SELECTED).variant(ListKind {
        variant: ListVariant::Table,
        alternate: false,
    });
    let fill = crate::fill_of(&r.list.highlight(query), "list.highlight")
        .ok()
        .flatten()
        .expect("kde-breeze states a selected row's fill");
    // The pointer away from the table, whose cell under it is lit.
    cx.simulate_mouse_move(gpui::point(px(900.), px(700.)), None, Modifiers::none());
    redraw(cx);
    repaint(cx);
    let mut filled = Vec::new();
    for (row, names) in CELL_NAMES.iter().enumerate().take(8) {
        for (col, name) in names.iter().enumerate() {
            let middle = centre(bounds(cx, name));
            let over = cx.update(|window, _| {
                let middle = middle.scale(window.scale_factor());
                scene_quads(window).iter().any(|q| {
                    q.bounds.contains(&middle)
                        && q.background
                            .as_solid()
                            .is_some_and(|c| super::button::same(c, fill))
                })
            });
            if over {
                filled.push((row, col));
            }
        }
    }
    filled
}

/// K1172 and K1182: every cell of each selected row, of each selected
/// column, and each selected cell holds the selected fill, and no other
/// cell; the header cells of the columns that hold a selected item are drawn
/// selected. Without the mirror's word to the rows, the cells and the header
/// cells, which the source here tells nothing selected, none would be.
#[gpui::test]
fn what_is_selected_is_drawn_selected(base: &mut TestAppContext) {
    for unit in [
        SelectionUnit::Rows,
        SelectionUnit::Items,
        SelectionUnit::Columns,
    ] {
        let mut app = base.clone();
        let mode = Some((SelectionMode::Extended, unit));
        let (cx, _, seen) = picks_window(&mut app, mode, false);
        assert!(filled_cells(cx).is_empty(), "{unit:?}: nothing selected");
        assert_eq!(*seen.heads.borrow(), [false; 3], "{unit:?}: no section");
        click(cx, (2, 0), Modifiers::none());
        click(cx, (3, 2), Modifiers::control());
        click(cx, (5, 2), Modifiers::control());
        let all = (0..8).flat_map(|row| (0..3).map(move |col| (row, col)));
        let (want, heads): (Vec<(usize, usize)>, _) = match unit {
            SelectionUnit::Rows => (
                all.filter(|(row, _)| [2, 3, 5].contains(row)).collect(),
                [true; 3],
            ),
            SelectionUnit::Items => (vec![(2, 0), (3, 2), (5, 2)], [true, false, true]),
            // The second Control press on column 2 turns it off again.
            SelectionUnit::Columns => (
                all.filter(|&(_, col)| col == 0).collect(),
                [true, false, false],
            ),
        };
        assert_eq!(filled_cells(cx), want, "{unit:?}");
        assert_eq!(*seen.heads.borrow(), heads, "{unit:?}: the sections");
    }
}

/// KQ-65.3 (K1184), `NoSelection`: the keys, a click, Space, Ctrl+A and a
/// header's section move the current cell alone, which stays ringed, and
/// select nothing.
#[gpui::test]
fn a_table_selecting_nothing_moves_its_current_cell_alone(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::NoSelection, SelectionUnit::Rows));
    let (cx, state, _) = picks_window(base, mode, false);
    assert_eq!(current_of(cx, &state), Some((0, 0)));
    key(cx, "down");
    assert_eq!(current_of(cx, &state), Some((1, 0)), "Down");
    click(cx, (4, 1), Modifiers::none());
    assert_eq!(current_of(cx, &state), Some((4, 1)), "a click");
    for stroke in ["space", "ctrl-space", "ctrl-a", "shift-down"] {
        key(cx, stroke);
        assert!(picked(cx, &state).is_empty(), "{stroke}");
    }
    click_head(cx, 2, Modifiers::none());
    assert_eq!(current_of(cx, &state), Some((0, 2)), "column 2's section");
    assert!(picked(cx, &state).is_empty(), "the section");
    assert!(
        cx.debug_bounds("native-table-current").is_some(),
        "the current cell ringed"
    );
    assert_eq!(own_selection(cx, &state), TableSelection::None);
}

/// K1184 in a table whose source names no selection mode and whose flags
/// select nothing: a press on a column's header makes the column's first
/// cell current and selects nothing, where component's table does nothing
/// with it; one that selects rows keeps its current cell (K274 (3)).
#[gpui::test]
fn a_header_press_moves_the_current_cell_of_a_table_naming_no_mode(base: &mut TestAppContext) {
    let (cx, state, _) = picks_window(base, None, false);
    click(cx, (4, 1), Modifiers::none());
    click_head(cx, 2, Modifiers::none());
    assert_eq!(current_of(cx, &state), Some((4, 1)), "selecting rows");
    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            table.row_selectable = false;
            table.col_selectable = false;
            table.cell_selectable = false;
            table.clear_selection(cx);
            cx.notify();
        });
    });
    redraw(cx);
    assert_eq!(current_of(cx, &state), Some((4, 1)), "kept");
    click_head(cx, 2, Modifiers::none());
    assert_eq!(
        current_of(cx, &state),
        Some((0, 2)),
        "column 2's first cell"
    );
    assert_eq!(own_selection(cx, &state), TableSelection::None);
    key(cx, "down");
    assert_eq!(current_of(cx, &state), Some((1, 2)), "Down from there");
}

/// Once the theme states no Qt item view the table has the flags its
/// application set again: without the mirror keeping them the table would
/// select nothing under every theme after kde-breeze.
#[gpui::test]
fn another_theme_gives_the_table_its_own_flags_back(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Items));
    let (cx, state, _) = picks_window(base, mode, false);
    let flags = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let table = state.read(cx);
            (
                table.row_selectable,
                table.col_selectable,
                table.cell_selectable,
            )
        })
    };
    assert_eq!(flags(cx), (false, false, true), "the mirror selects cells");
    let adwaita = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let applied = cx.update(|_, cx| crate::apply(&adwaita, cx));
    assert_eq!(applied, Ok(()), "the theme maps");
    redraw(cx);
    redraw(cx);
    assert_eq!(flags(cx), (true, true, false), "component's defaults");
}

/// A `(key, current cell, selected column)` of
/// [`control_home_and_end_reach_the_corners`].
type Corner = (&'static str, (usize, usize), Option<usize>);

/// K256, K1182 and K1184 in a table whose source names no selection mode:
/// Control with End makes the last row's last cell current and Control
/// with Home (0, 0), left to right and right to left. In a table that
/// selects columns the column reached is selected alone, or unselected
/// where it was selected; in one that selects nothing the current cell
/// moves alone. Without the place's keys in such a table neither key
/// changed anything.
#[gpui::test]
fn control_home_and_end_reach_the_corners(base: &mut TestAppContext) {
    // From a click on the cell, the column it selects, the key's outcome.
    let cases: [((usize, usize), Corner); 4] = [
        ((5, 1), ("ctrl-end", (11, 2), Some(2))),
        ((5, 1), ("ctrl-home", (0, 0), Some(0))),
        ((5, 2), ("ctrl-end", (11, 2), None)),
        ((5, 0), ("ctrl-home", (0, 0), None)),
    ];
    for columns in [true, false] {
        for rtl in [false, true] {
            for (from, (stroke, at, column)) in cases {
                let what = format!("columns {columns}, rtl {rtl}, {from:?}, {stroke}");
                let mut app = base.clone();
                let (cx, state, _) = picks_window(&mut app, None, rtl);
                cx.update(|_, cx| {
                    state.update(cx, |table, cx| {
                        table.row_selectable = false;
                        table.col_selectable = columns;
                        cx.notify();
                    });
                });
                redraw(cx);
                click(cx, from, Modifiers::none());
                assert_eq!(current_of(cx, &state), Some(from), "{what}: the click");
                let clicked = columns.then_some(from.1);
                assert_eq!(own_column(cx, &state), clicked, "{what}: the click");
                key(cx, stroke);
                assert_eq!(current_of(cx, &state), Some(at), "{what}: the cell");
                let reached = column.filter(|_| columns);
                assert_eq!(own_column(cx, &state), reached, "{what}: the column");
            }
        }
    }
}

/// The application's column component's own selection holds in `state`;
/// none where it selects nothing.
fn own_column(cx: &mut VisualTestContext, state: &PicksState) -> Option<usize> {
    cx.update(|_, cx| {
        let table = state.read(cx);
        match table.selection() {
            TableSelection::Column(laid) => Some(table.delegate().column_at(laid, cx)),
            TableSelection::None => None,
            other => panic!("neither a column nor nothing: {other:?}"),
        }
    })
}

/// KQ-65.4 and KQ-72.1 (K1185, K1218): the Menu key tells the source the
/// current cell and the centre of its box, which holds no grid line (K1185:
/// 99 x 29 for a cell of 100 x 30), `QRect::center` in the body's viewport
/// (x + (w − 1) / 2 truncated), the selection and the current cell kept;
/// Shift+F10 opens no menu and goes on to what holds the place (K1221).
/// Scrolled out above, the cell's centre is still the point (K1185).
#[gpui::test]
fn the_menu_key_opens_at_the_current_cells_centre(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, seen) = picks_window(base, mode, false);
    click(cx, (2, 1), Modifiers::none());
    key(cx, "menu");
    let menus = seen.menus.borrow().clone();
    assert_eq!(menus.len(), 1, "one menu");
    let menu = menus[0];
    assert_eq!(menu.item, Some((2, 1)));
    assert!(!menu.ends_at, "left to right");
    // The body's top left corner is row 0's, nothing scrolled; column 1
    // starts 120 in, 90 wide, its line 1 wide at its right and below.
    let first = bounds(cx, ROW_NAMES[0]);
    let high = f32::from(first.size.height);
    let x = qt_centre(f32::from(first.left()), f32::from(first.left()) + 120., 89.);
    let y = qt_centre(
        f32::from(first.top()),
        f32::from(first.top()) + 2. * high,
        high - 1.,
    );
    assert_eq!(menu.at, gpui::point(px(x), px(y)));
    assert_eq!(current_of(cx, &state), Some((2, 1)), "kept current");
    assert_eq!(picked_rows(cx, &state), [2], "kept selected");
    assert_eq!(
        *seen.passed.borrow(),
        ["menu"],
        "no menu opened: it goes on"
    );
    key(cx, "shift-f10");
    assert_eq!(seen.menus.borrow().len(), 1, "Shift+F10 tells no menu");
    assert_eq!(*seen.passed.borrow(), ["menu", "f10"]);

    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            table.delegate_mut().source_mut().rows = 4 * ROWS;
            cx.notify();
        });
    });
    redraw(cx);
    cx.update(|_, cx| state.update(cx, |table, cx| table.scroll_to_row(2 * ROWS, cx)));
    redraw(cx);
    redraw(cx);
    let scrolled = cx.update(|_, cx| {
        let scroll = state.read(cx).vertical_scroll_handle.0.borrow();
        scroll.base_handle.offset().y
    });
    assert!(scrolled < px(-3. * high), "row 2 above the view");
    key(cx, "menu");
    let above = seen.menus.borrow().last().copied().expect("a menu");
    assert_eq!(above.item, Some((2, 1)));
    assert_eq!(above.at.x, px(x));
    let off = f32::from(above.at.y - scrolled) - y;
    assert!(off.abs() <= 1., "{above:?} not at row 2, out of view");
}

/// KQ-72.3 (K1220): with no current cell the Menu key opens at the middle
/// of the table's box, (w / 2, (h − 1) / 2) rounded down.
#[gpui::test]
fn the_menu_key_with_no_current_cell_opens_at_the_middle(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, seen) = picks_window(base, mode, false);
    cx.update(|_, cx| state.update(cx, TableMirror::rows_replaced));
    redraw(cx);
    assert_eq!(current_of(cx, &state), None);
    key(cx, "menu");
    let menus = seen.menus.borrow().clone();
    assert_eq!(menus.len(), 1, "one menu");
    let view = bounds(cx, "native-table-place-box");
    let w = f32::from(view.size.width).trunc();
    let h = f32::from(view.size.height).trunc();
    let at = gpui::point(
        px(f32::from(view.left()) + (w / 2.).floor()),
        px(f32::from(view.top()) + ((h - 1.) / 2.).floor()),
    );
    assert_eq!(menus[0].item, None);
    assert_eq!(menus[0].at, at);
}

/// KQ-65.5 and KQ-72.6 (K1186, K1223): right to left the menu ends at the
/// Menu key's point where the pointer was last seen from 3 px before it to
/// 2 px after it on each axis, and starts there elsewhere.
#[gpui::test]
fn right_to_left_the_menu_ends_at_the_point_near_the_pointer(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, _, seen) = picks_window(base, mode, true);
    click(cx, (2, 1), Modifiers::none());
    let far = gpui::point(px(1.), px(1.));
    cx.simulate_mouse_move(far, None, Modifiers::none());
    key(cx, "menu");
    let first = seen.menus.borrow().last().copied().expect("a menu");
    assert!(!first.ends_at, "the pointer far");
    let at = first.at;
    for (dx, dy, near) in [
        (0., 0., true),
        (-3., 0., true),
        (2., 2., true),
        (3., 0., false),
        (0., -4., false),
    ] {
        let to = gpui::point(at.x + px(dx), at.y + px(dy));
        cx.simulate_mouse_move(to, None, Modifiers::none());
        key(cx, "menu");
        let menu = seen.menus.borrow().last().copied().expect("a menu");
        assert_eq!(menu.at, at, "({dx}, {dy}): the same point");
        assert_eq!(menu.ends_at, near, "({dx}, {dy})");
    }
}

/// K248, K1172, K1182: where the mirror keeps the selection itself, it
/// tells each header cell whether its column holds a selected item, which
/// stands over what the source tells the cell; elsewhere the source's
/// word stands.
#[gpui::test]
fn the_mirror_tells_a_head_cell_its_column_is_selected(base: &mut TestAppContext) {
    let cx = window_with(
        base,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| div().into_any_element()),
    );
    cx.update(|_, cx| {
        let parts = TableParts::of(cx, gpui_component::Size::default());
        let head = |owned: Option<bool>, told: bool| {
            crate::widgets::table_parts::with_head(owned, || {
                parts.head_cell(1, div()).selected(told)
            })
        };
        assert!(head(Some(true), false).is_selected(), "a selected column");
        assert!(head(Some(true), true).is_selected());
        assert!(!head(Some(false), true).is_selected(), "another column");
        assert!(head(None, true).is_selected(), "the source's word");
        assert!(!head(None, false).is_selected());
        assert!(
            !parts.head_cell(0, div()).is_selected(),
            "nothing told, unselected"
        );
    });
}

/// K1182: clicking a column's cell in a table selecting columns selects
/// that column alone, the one the mirror's head cells are told of.
#[gpui::test]
fn a_column_click_selects_the_column_its_head_cell_shows(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Columns));
    let (cx, state, _) = picks_window(base, mode, false);
    click(cx, (3, 1), Modifiers::none());
    let touched: Vec<bool> = cx.update(|_, cx| {
        let selection = state.read(cx).delegate().selection();
        (0..WIDTHS.len())
            .map(|col| selection.touches_column(col))
            .collect()
    });
    assert_eq!(touched, [false, true, false]);
}

/// The context menu's panel, where one is drawn.
fn menu_panel(cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    cx.debug_bounds("native-menu-panel-0")
}

/// Whether `a` lies within a pixel of `b`.
fn within_a_pixel(a: Pixels, b: Pixels) -> bool {
    (f32::from(a) - f32::from(b)).abs() <= 1.
}

/// Whether the table holds the focus.
fn table_focused(cx: &mut VisualTestContext, state: &PicksState) -> bool {
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window))
}

/// KQ-65.4, KQ-65.5 and KQ-72.6 (K1185, K1186, K1223): the Menu key opens
/// the context menu round the place through its [`KeyMenuSlot`], its top
/// left corner at the current cell's centre, the menu taking the focus;
/// Escape closes it and hands the focus back, the current cell and the
/// selection kept; Shift+F10 opens none there and goes on (K1185, K1221).
#[gpui::test]
fn the_menu_key_opens_the_places_context_menu(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, seen) = picks_window_with(base, mode, false, Some(KeyMenuSlot::new()));
    click(cx, (2, 1), Modifiers::none());
    key(cx, "menu");
    super::menu::faded_in(cx);
    let at = seen.menus.borrow().last().copied().expect("a menu").at;
    let Some(drawn) = menu_panel(cx) else {
        panic!("the Menu key opened no menu");
    };
    assert!(
        within_a_pixel(drawn.left(), at.x) && within_a_pixel(drawn.top(), at.y),
        "the menu {drawn:?} not at {at:?}"
    );
    assert!(!table_focused(cx, &state), "the menu took the focus");
    activate_key(cx, "escape");
    redraw(cx);
    redraw(cx);
    assert!(menu_panel(cx).is_none(), "Escape left the menu open");
    assert!(table_focused(cx, &state), "the focus came back");
    assert_eq!(current_of(cx, &state), Some((2, 1)), "kept current");
    assert_eq!(picked_rows(cx, &state), [2], "kept selected");
    key(cx, "shift-f10");
    super::menu::faded_in(cx);
    assert!(menu_panel(cx).is_none(), "Shift+F10 opened a menu");
    assert_eq!(
        *seen.passed.borrow(),
        ["f10"],
        "the Menu key is the table's, Shift+F10 goes on"
    );
}

/// kde-more.md K1300: while the context menu a right press opened is open
/// Ctrl+A is the menu's, which does nothing with it, the rows selected as
/// before and the menu open; after Escape, with no click between, it selects
/// every row.
#[gpui::test]
fn control_a_is_an_open_menu_s_and_the_table_s_once_it_closed(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, _) = picks_window_with(base, mode, false, Some(KeyMenuSlot::new()));
    press_cell(cx, (2, 1), MouseButton::Right, Modifiers::none());
    super::menu::faded_in(cx);
    assert!(menu_panel(cx).is_some(), "the right press opened no menu");
    let before = picked_rows(cx, &state);
    assert!(before.len() < ROWS, "precondition: {before:?}");
    key(cx, "ctrl-a");
    assert!(menu_panel(cx).is_some(), "Ctrl+A closed the menu");
    assert_eq!(picked_rows(cx, &state), before, "behind the menu");
    activate_key(cx, "escape");
    redraw(cx);
    redraw(cx);
    assert!(menu_panel(cx).is_none(), "Escape left the menu open");
    assert_eq!(picked_rows(cx, &state), before, "not kept for later");
    key(cx, "ctrl-a");
    assert_eq!(
        picked_rows(cx, &state),
        (0..ROWS).collect::<Vec<_>>(),
        "the menu closed"
    );
}

/// A right press on a cell of a table that selects cells, which component's
/// table stops before its own menu hears it, opens the menu round the table
/// at the pointer. Without the table handing the press on none opens.
#[gpui::test]
fn a_right_press_on_a_cell_opens_the_menu_round_the_table(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Items));
    let (cx, _, _) = picks_window_with(base, mode, false, Some(KeyMenuSlot::new()));
    let at = centre(bounds(cx, CELL_NAMES[2][1]));
    press_cell(cx, (2, 1), MouseButton::Right, Modifiers::none());
    super::menu::faded_in(cx);
    let panel = menu_panel(cx).expect("the right press opened no menu");
    assert!(within_a_pixel(panel.left(), at.x), "{panel:?} at {at:?}");
}

/// A right press on a row with a context menu of its own opens that one
/// alone, which takes the focus. Were the row's not asked about, the menu
/// round the table would open over it.
#[gpui::test]
fn a_rows_own_menu_keeps_the_one_round_the_table_closed(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, _) = picks_window_with(base, mode, false, Some(KeyMenuSlot::new()));
    cx.update(|_, cx| {
        state.update(cx, |table, _| {
            table.delegate_mut().source_mut().row_menus = true;
        });
    });
    press_cell(cx, (2, 1), MouseButton::Right, Modifiers::none());
    super::menu::faded_in(cx);
    assert!(menu_panel(cx).is_none(), "the menu round the table opened");
    assert!(!table_focused(cx, &state), "the row's own menu opened");
}

/// A [`KeyMenuSlot`] whose element is no longer drawn opens nothing and
/// leaves the focus. Held strongly, the menu would be built and take the
/// focus, with no element to draw it.
#[gpui::test]
fn a_slot_whose_element_is_gone_opens_no_menu(base: &mut TestAppContext) {
    let slot = KeyMenuSlot::new();
    let shown = Rc::new(Cell::new(true));
    let (filled, drawn) = (slot.clone(), shown.clone());
    let cx = window_with(
        base,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            if drawn.get() {
                div()
                    .size(px(50.))
                    .native_context_menu(|b| b.item(MenuItem::new("Cut")))
                    .key_menu(&filled)
                    .into_any_element()
            } else {
                div().into_any_element()
            }
        }),
    );
    let menu = KeyMenuPlace {
        at: gpui::point(px(10.), px(10.)),
        item: None,
        ends_at: false,
    };
    shown.set(false);
    repaint(cx);
    repaint(cx);
    cx.run_until_parked();
    let (opened, focused) =
        cx.update(|window, cx| (slot.open(menu, window, cx), window.focused(cx).is_some()));
    assert!(!opened, "the menu of an element gone");
    assert!(!focused, "the focus went to it");
}

/// KQ-72.3 (K1220): with no current cell the Menu key opens the menu at
/// the table's middle; while it is open nothing is current, and after it
/// closes the first row is current with nothing selected.
#[gpui::test]
fn after_a_menu_with_nothing_current_the_first_row_is_current(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, state, seen) = picks_window_with(base, mode, false, Some(KeyMenuSlot::new()));
    cx.update(|_, cx| state.update(cx, TableMirror::rows_replaced));
    redraw(cx);
    assert_eq!(current_of(cx, &state), None);
    key(cx, "menu");
    super::menu::faded_in(cx);
    let at = seen.menus.borrow().last().copied().expect("a menu").at;
    let Some(drawn) = menu_panel(cx) else {
        panic!("the Menu key opened no menu");
    };
    assert!(
        within_a_pixel(drawn.left(), at.x) && within_a_pixel(drawn.top(), at.y),
        "the menu {drawn:?} not at the middle {at:?}"
    );
    assert_eq!(current_of(cx, &state), None, "none current while open");
    activate_key(cx, "escape");
    redraw(cx);
    redraw(cx);
    assert!(menu_panel(cx).is_none(), "Escape left the menu open");
    assert_eq!(current_of(cx, &state), Some((0, 0)), "row 0 current");
    assert!(picked_rows(cx, &state).is_empty(), "nothing selected");
}

/// KQ-72.6 (K1223) right to left: with the pointer last seen away from the
/// current cell's centre the menu still opens to its right, its left edge
/// there.
#[gpui::test]
fn right_to_left_the_menu_key_opens_to_the_right(base: &mut TestAppContext) {
    let mode = Some((SelectionMode::Extended, SelectionUnit::Rows));
    let (cx, _, seen) = picks_window_with(base, mode, true, Some(KeyMenuSlot::new()));
    click(cx, (2, 1), Modifiers::none());
    cx.simulate_mouse_move(gpui::point(px(5.), px(5.)), None, Modifiers::none());
    redraw(cx);
    key(cx, "menu");
    super::menu::faded_in(cx);
    let menu = seen.menus.borrow().last().copied().expect("a menu");
    assert!(!menu.ends_at, "the pointer is away");
    let Some(drawn) = menu_panel(cx) else {
        panic!("the Menu key opened no menu");
    };
    assert!(
        within_a_pixel(drawn.left(), menu.at.x) && within_a_pixel(drawn.top(), menu.at.y),
        "the menu {drawn:?} not right of {:?}",
        menu.at
    );
}
