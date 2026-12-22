//! A table laid in the layout direction (kde-more.md K246, K248):
//! [`TableMirror`] over a [`TableSource`] of three columns of different
//! widths, under kde-breeze light, read from the laid boxes.

use gpui::{Entity, Modifiers, MouseButton, Point, prelude::FluentBuilder as _};
use gpui_component::table::{Column, TableEvent, TableState};

use super::*;

/// The columns' widths, by the application's index.
const WIDTHS: [f32; 3] = [120., 90., 60.];

/// The debug selectors of the columns' header contents.
const HEADS: [&str; 3] = ["mirror-head-0", "mirror-head-1", "mirror-head-2"];

/// The debug selectors of the contents of the first row's cells.
const CELLS: [&str; 3] = ["mirror-cell-0", "mirror-cell-1", "mirror-cell-2"];

/// The debug selector of the room the table is laid in.
const ROOM: &str = "mirror-room";

/// The width of every column's content a fit asks: one that no whole
/// device pixel holds.
const FIT: f32 = 57.3;

/// The debug selector of the first row.
const ROW: &str = "mirror-row-0";

/// What a [`Three`] was asked, by the application's indices.
#[derive(Default)]
struct Asked {
    sorts: Vec<usize>,
    moves: Vec<(usize, usize)>,
}

/// A table of three rows of three columns, [`WIDTHS`] wide, sortable,
/// pinning the first at the start and grouping the columns as its
/// [`Room`] says, recording what it is asked.
struct Three {
    room: Room,
    asked: Rc<RefCell<Asked>>,
}

impl TableSource for Three {
    fn columns_count(&self, _: &App) -> usize {
        WIDTHS.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        3
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        let column =
            Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(WIDTHS[col_ix]));
        let column = if self.room.sortable {
            column.sortable()
        } else {
            column
        };
        if self.room.fixed && col_ix == 0 {
            column.fixed_left()
        } else {
            column
        }
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        _: gpui_component::table::ColumnSort,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) {
        self.asked.borrow_mut().sorts.push(col_ix);
    }

    fn fit_column(
        &mut self,
        _: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> Option<Pixels> {
        Some(px(FIT))
    }

    fn move_column(
        &mut self,
        col_ix: usize,
        to_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) {
        self.asked.borrow_mut().moves.push((col_ix, to_ix));
    }

    fn group_headers(&self, _: &App) -> Option<Vec<Vec<gpui_component::table::ColumnGroup>>> {
        use gpui_component::table::ColumnGroup;
        self.room
            .grouped
            .then(|| vec![vec![ColumnGroup::new("A", 2), ColumnGroup::new("B", 1)]])
    }

    fn render_group_th(
        &mut self,
        label: &gpui::SharedString,
        _: usize,
        width: Pixels,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        let selector = if label.as_ref() == "A" {
            "mirror-group-a"
        } else {
            "mirror-group-b"
        };
        div()
            .debug_selector(move || selector.into())
            .w(width)
            .h_full()
            .flex_shrink_0()
            .child(label.clone())
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(("row", row_ix))
            .when(row_ix == 0, |row| row.debug_selector(|| ROW.into()))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        div()
            .debug_selector(move || HEADS[col_ix].into())
            .size_full()
            .child(format!("Column {col_ix}"))
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        div()
            .when(row_ix == 0, |cell| {
                cell.debug_selector(move || CELLS[col_ix].into())
            })
            .size_full()
            .child(format!("Cell {row_ix} {col_ix}"))
    }
}

/// The table's state, held for the test.
type Held = Rc<RefCell<Option<Entity<TableState<TableMirror<Three>>>>>>;

/// The room a test lays the table in, and the table's options.
#[derive(Clone, Copy)]
struct Room {
    /// Its width.
    width: f32,
    /// Whether the table is in a [`TablePlace`]; else it fills the room
    /// without a border.
    placed: bool,
    /// [`TablePlace::bordered`], where given.
    bordered: Option<bool>,
    /// [`TableMirror::cell_selectable`].
    cells: bool,
    /// Whether the columns sort.
    sortable: bool,
    /// Whether the first column is pinned at the start.
    fixed: bool,
    /// Whether the columns are grouped, the first two under "A" and the
    /// third under "B".
    grouped: bool,
    /// Whether the window starts right to left.
    rtl: bool,
}

impl Room {
    /// A [`TablePlace`] `width` wide, right to left.
    fn placed(width: f32) -> Self {
        Self {
            width,
            placed: true,
            bordered: None,
            cells: false,
            sortable: false,
            fixed: false,
            grouped: false,
            rtl: true,
        }
    }
}

/// A window under kde-breeze light, right to left where `room` says,
/// drawing [`Three`] through a [`TableMirror`] in `room`, after its first
/// frame; what the table was asked is told in `asked`.
fn mirror_window_asked(
    cx: &mut TestAppContext,
    room: Room,
    held: Held,
    asked: Rc<RefCell<Asked>>,
) -> &mut VisualTestContext {
    let direction = if room.rtl {
        gpui_base::LayoutDirection::Rtl
    } else {
        gpui_base::LayoutDirection::Ltr
    };
    cx.update(|cx| direction.set_global(cx));
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let asked = asked.clone();
            let state = window.use_keyed_state("mirror", cx, |window, cx| {
                let state = TableMirror::state(Three { room, asked }, window, cx);
                TableMirror::cell_selectable(state, room.cells)
            });
            *held.borrow_mut() = Some(state.clone());
            let table = TableMirror::data_table(&state, cx);
            let table = if room.placed {
                let parts = TableParts::of(cx, gpui_component::Size::default());
                let place = TablePlace::new(&state, &parts, table, cx);
                match room.bordered {
                    Some(bordered) => place.bordered(bordered).into_any_element(),
                    None => place.into_any_element(),
                }
            } else {
                table.bordered(false).into_any_element()
            };
            div()
                .debug_selector(|| ROOM.into())
                .w(px(room.width))
                .h(px(200.))
                .child(table)
                .into_any_element()
        }),
    )
}

/// [`mirror_window_asked`], what the table is asked not told.
fn mirror_window(cx: &mut TestAppContext, room: Room, held: Held) -> &mut VisualTestContext {
    mirror_window_asked(cx, room, held, Rc::default())
}

/// The ruling's test 1 (K246): right to left in a room wider than the
/// columns the application's first column stands at the room's right
/// edge, the second at its left and the third left of that, header and
/// cells alike; the room before them is the header's empty area, drawn
/// with `list.header_rest`'s fill.
#[gpui::test]
fn right_to_left_the_first_column_stands_at_the_right(cx: &mut TestAppContext) {
    let cx = mirror_window(cx, Room::placed(400.), Held::default());
    redraw(cx);
    let room = bounds(cx, ROOM);
    let heads = [head(cx, 0), head(cx, 1), head(cx, 2)];
    assert_eq!(
        heads[0].right(),
        room.right(),
        "column 0 at the room's right"
    );
    assert_eq!(
        heads[1].right(),
        heads[0].left(),
        "column 1 left of column 0"
    );
    assert_eq!(
        heads[2].right(),
        heads[1].left(),
        "column 2 left of column 1"
    );
    for (col, cell) in CELLS.into_iter().enumerate() {
        let cell = bounds(cx, cell);
        assert_eq!(
            cell.right(),
            bounds(cx, HEADS[col]).right(),
            "column {col}'s cell under its header"
        );
    }
    // K256: a row ends at the columns.
    let row = bounds(cx, ROW);
    assert_eq!(
        (row.left(), row.right()),
        (heads[2].left(), room.right()),
        "the first row beyond the columns"
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let query = native_theme::ListQuery::new(native_theme::WidgetState::NONE).variant(
        native_theme::ListKind {
            variant: native_theme::ListVariant::Table,
            alternate: false,
        },
    );
    let rest = crate::fill_of(&r.list.header_rest(query.clone()), "list.header_rest")
        .ok()
        .flatten()
        .or_else(|| {
            crate::fill_of(&r.list.header(query), "list.header")
                .ok()
                .flatten()
        })
        .expect("kde-breeze fills the header");
    let area = bounds(cx, "native-table-place-rest");
    assert_eq!(
        (area.left(), area.right()),
        (room.left(), heads[2].left()),
        "the empty area from the room's left to column 2"
    );
    let filled = cx.update(|window, _| {
        let area = area.scale(window.scale_factor());
        scene_quads(window).into_iter().any(|q| {
            q.background.as_solid() == Some(rest)
                && q.bounds.left() == area.left()
                && q.bounds.right() == area.right()
        })
    });
    assert!(filled, "the empty area is not filled as list.header_rest");
}

/// The ruling's test 11: a placed table whose columns are narrower than
/// its room has nothing to scroll, and its first column ends at its box's
/// right edge, with no border, with the place's border and selecting
/// cells, whose strip of row headers the box makes room for.
#[gpui::test]
fn right_to_left_a_placed_table_has_nothing_to_scroll(base: &mut TestAppContext) {
    let rooms = [
        Room::placed(400.),
        Room {
            bordered: Some(true),
            ..Room::placed(400.)
        },
        Room {
            cells: true,
            ..Room::placed(400.)
        },
    ];
    for (ix, room) in rooms.into_iter().enumerate() {
        let held = Held::default();
        let mut app = base.clone();
        let cx = mirror_window(&mut app, room, held.clone());
        redraw(cx);
        let state = held.borrow().clone().expect("the table was drawn");
        let most = cx.update(|_, cx| state.read(cx).horizontal_scroll_handle.max_offset());
        assert_eq!(most.x, px(0.), "room {ix}: the columns scroll");
        let place = bounds(cx, "native-table-place-box");
        assert_eq!(
            head(cx, 0).right(),
            place.right(),
            "room {ix}: column 0 not at the box's right edge"
        );
    }
}

/// The whole header cell of the application's column `col`: grown by
/// component's cell padding at the default size, its content's height and
/// as wide as the column's first cell, whose content no sort icon shares.
fn head(cx: &mut VisualTestContext, col: usize) -> Bounds<Pixels> {
    let (title, cell) = (bounds(cx, HEADS[col]), bounds(cx, CELLS[col]));
    let pad = gpui_component::Size::default().table_cell_padding();
    Bounds::from_corners(
        point(cell.left() - pad.left, title.top() - pad.top),
        point(cell.right() + pad.right, title.bottom() + pad.bottom),
    )
}

/// A press at `from`, a drag to `to_x` and a release there.
fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to_x: Pixels) {
    let to = point(to_x, from.y);
    cx.simulate_mouse_move(from, None, Modifiers::default());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    let half = point((from.x + to_x) / 2., from.y);
    cx.simulate_mouse_move(half, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    redraw(cx);
    redraw(cx);
}

/// The widths of every `TableEvent::ColumnWidthsChanged` the table emits,
/// as [`TableMirror::follow`] gives them.
fn widths_changed(cx: &mut VisualTestContext, held: &Held) -> Rc<RefCell<Vec<Vec<Pixels>>>> {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let state = held.borrow().clone().expect("the table was drawn");
    let kept = seen.clone();
    cx.update(|_, cx| {
        cx.subscribe(&state, move |state, event: &TableEvent, cx| {
            if !matches!(event, TableEvent::ColumnWidthsChanged(_)) {
                return;
            }
            let followed = state.update(cx, |table, cx| table.delegate_mut().follow(event, cx));
            if let TableEvent::ColumnWidthsChanged(widths) = followed {
                kept.borrow_mut().push(widths);
            }
        })
        .detach();
    });
    seen
}

/// The ruling's test 3 (K246): right to left a column's own handle lies at
/// its left edge, and a drag of it to the left widens the column by as
/// much, its right edge kept (qtbase `QHeaderView::mouseMoveEvent`,
/// `firstPos - pos`); the column at its left keeps its width and moves
/// with the edge. Dragged right past its least width it stops there. The
/// table tells the new widths once, at the release, which
/// [`TableMirror::follow`] gives in the application's order. The first
/// column has no handle at its right edge; the last has one at its left.
#[gpui::test]
fn right_to_left_a_boundary_resizes_the_column_at_its_right(cx: &mut TestAppContext) {
    let held = Held::default();
    let cx = mirror_window(cx, Room::placed(400.), held.clone());
    redraw(cx);
    let seen = widths_changed(cx, &held);
    let [zero, one] = [head(cx, 0), head(cx, 1)];
    assert_eq!(zero.size.width, px(WIDTHS[0]), "column 0 as given");
    assert!(
        cx.debug_bounds("native-table-resize-next-0").is_none(),
        "a handle at the first column's right edge"
    );
    assert!(
        cx.debug_bounds("native-table-resize-2").is_some(),
        "no handle at the last column's left edge"
    );

    let grip = point(zero.left() + px(2.), zero.center().y);
    drag(cx, grip, grip.x - px(30.));
    let [zero_after, one_after] = [head(cx, 0), head(cx, 1)];
    assert_eq!(
        zero_after.size.width,
        px(WIDTHS[0] + 30.),
        "column 0 widened"
    );
    assert_eq!(
        zero_after.right(),
        zero.right(),
        "column 0's right edge moved"
    );
    assert_eq!(one_after.size.width, one.size.width, "column 1's width");
    assert_eq!(
        one_after.right(),
        zero_after.left(),
        "column 1 left of column 0"
    );
    assert_eq!(
        *seen.borrow(),
        vec![vec![px(WIDTHS[0] + 30.), px(WIDTHS[1]), px(WIDTHS[2])]],
        "the widths told once, in the application's order"
    );
    let grip = point(zero_after.left() + px(2.), zero_after.center().y);
    cx.simulate_click(grip, Modifiers::default());
    redraw(cx);
    let state = held.borrow().clone().expect("the table was drawn");
    let selected = cx.update(|_, cx| state.read(cx).selected_col());
    assert_eq!(selected, None, "a click on the handle selected a column");
    assert_eq!(seen.borrow().len(), 1, "a click told new widths");

    let grip = point(zero_after.left() + px(2.), zero_after.center().y);
    drag(cx, grip, grip.x + px(400.));
    let least = Column::default().min_width;
    let zero_least = head(cx, 0);
    assert_eq!(
        zero_least.size.width, least,
        "column 0 below its least width"
    );
    assert_eq!(
        zero_least.right(),
        zero.right(),
        "column 0's right edge moved"
    );
    assert_eq!(seen.borrow().len(), 2, "the second release told");
}

/// The ruling's test 4 (K246): right to left a table wider than its room
/// opens at the application's first column, which ends at the room's right
/// edge in the first frame; a resize of the column at its left keeps the
/// first column and the resized one's right edge where they were.
#[gpui::test]
fn right_to_left_a_wider_table_opens_at_its_first_column_and_resizes_in_place(
    cx: &mut TestAppContext,
) {
    let held = Held::default();
    let cx = mirror_window(cx, Room::placed(250.), held);
    let room = bounds(cx, ROOM);
    let zero = head(cx, 0);
    assert_eq!(
        zero.right(),
        room.right(),
        "column 0 at the room's right edge"
    );

    redraw(cx);
    let [zero, one] = [head(cx, 0), head(cx, 1)];
    let grip = point(one.left() + px(2.), one.center().y);
    drag(cx, grip, grip.x - px(30.));
    let [zero_after, one_after] = [head(cx, 0), head(cx, 1)];
    assert_eq!(
        one_after.size.width,
        px(WIDTHS[1] + 30.),
        "column 1 widened"
    );
    assert_eq!(zero_after, zero, "column 0 moved");
    assert_eq!(
        one_after.right(),
        one.right(),
        "column 1's right edge moved"
    );
}

/// The table's state.
fn state_of(held: &Held) -> Entity<TableState<TableMirror<Three>>> {
    held.borrow().clone().expect("the table was drawn")
}

/// The current cell, by the application's column.
fn current_cell(cx: &mut VisualTestContext, held: &Held) -> Option<(usize, usize)> {
    let state = state_of(held);
    cx.update(|_, cx| {
        let table = state.read(cx);
        let (row, laid) = table.selected_cell()?;
        Some((row, table.delegate().column_at(laid, cx)))
    })
}

/// The selected column, by the application's index.
fn current_column(cx: &mut VisualTestContext, held: &Held) -> Option<usize> {
    let state = state_of(held);
    cx.update(|_, cx| {
        let table = state.read(cx);
        let laid = table.selected_col()?;
        Some(table.delegate().column_at(laid, cx))
    })
}

/// Gives the table the keyboard focus.
fn focus_table(cx: &mut VisualTestContext, held: &Held) {
    let state = state_of(held);
    cx.update(|window, cx| gpui::Focusable::focus_handle(state.read(cx), cx).focus(window, cx));
    redraw(cx);
}

/// K256: right to left Left moves the current cell to the column at its
/// left on the screen, the application's next, and Right to its previous;
/// Home to the application's first column, at the right, and End to its
/// last, at the left; a selected column alike.
#[gpui::test]
fn right_to_left_the_keys_move_the_current_cell_as_qt_does(cx: &mut TestAppContext) {
    let held = Held::default();
    let room = Room {
        cells: true,
        ..Room::placed(400.)
    };
    let cx = mirror_window(cx, room, held.clone());
    let state = state_of(&held);
    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            let laid = table.delegate().column_at(1, cx);
            table.set_selected_cell(0, laid, cx);
        });
    });
    focus_table(cx, &held);
    for (key, col) in [
        ("left", 2),
        ("right", 1),
        ("right", 0),
        ("end", 2),
        ("home", 0),
    ] {
        cx.simulate_keystrokes(key);
        redraw(cx);
        assert_eq!(
            current_cell(cx, &held),
            Some((0, col)),
            "{key}: the current cell's column"
        );
    }

    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            let laid = table.delegate().column_at(1, cx);
            table.set_selected_col(laid, cx);
        });
    });
    redraw(cx);
    for (key, col) in [("home", 0), ("end", 2)] {
        cx.simulate_keystrokes(key);
        redraw(cx);
        assert_eq!(current_column(cx, &held), Some(col), "{key}: the column");
    }
}

/// The ruling's test 2 (K246): right to left the source is asked by its
/// own columns: a sorting click on the rightmost title sorts column 0, the
/// cell at the right of a row is column 0's, the rightmost title dragged
/// to the left end moves column 0 to 2, which [`TableMirror::follow`]
/// tells as `MoveColumn(0, 2)`, and a group's label stands over its own
/// columns.
#[gpui::test]
fn right_to_left_the_source_is_asked_by_its_own_columns(cx: &mut TestAppContext) {
    let held = Held::default();
    let asked: Rc<RefCell<Asked>> = Rc::default();
    let room = Room {
        sortable: true,
        grouped: true,
        ..Room::placed(400.)
    };
    let cx = mirror_window_asked(cx, room, held.clone(), asked.clone());
    redraw(cx);
    let state = state_of(&held);
    let moved = Rc::new(RefCell::new(Vec::new()));
    let kept = moved.clone();
    cx.update(|_, cx| {
        cx.subscribe(&state, move |state, event: &TableEvent, cx| {
            if !matches!(event, TableEvent::MoveColumn(..)) {
                return;
            }
            let followed = state.update(cx, |table, cx| table.delegate_mut().follow(event, cx));
            if let TableEvent::MoveColumn(from, to) = followed {
                kept.borrow_mut().push((from, to));
            }
        })
        .detach();
    });

    let room_bounds = bounds(cx, ROOM);
    let cell = bounds(cx, CELLS[0]);
    let pad = gpui_component::Size::default().table_cell_padding();
    assert_eq!(
        cell.right() + pad.right,
        room_bounds.right(),
        "column 0's cell at the right"
    );
    let [zero, one, two] = [head(cx, 0), head(cx, 1), head(cx, 2)];
    let [a, b] = [bounds(cx, "mirror-group-a"), bounds(cx, "mirror-group-b")];
    assert_eq!(
        (a.left(), a.right()),
        (one.left(), zero.right()),
        "group A over columns 0 and 1"
    );
    assert_eq!(
        (b.left(), b.right()),
        (two.left(), two.right()),
        "group B over column 2"
    );
    assert_eq!(zero.right(), room_bounds.right(), "column 0 at the right");

    // component's sort icon ends the header cell's content.
    let title = bounds(cx, HEADS[0]);
    cx.simulate_click(
        point(title.right() + px(8.), title.center().y),
        Modifiers::default(),
    );
    redraw(cx);
    assert_eq!(asked.borrow().sorts, vec![0], "the sort asked");

    let from = bounds(cx, HEADS[0]).center();
    drag(cx, from, two.left() + px(4.));
    assert_eq!(asked.borrow().moves, vec![(0, 2)], "the move asked");
    assert_eq!(*moved.borrow(), vec![(0, 2)], "the move told");
}

/// The ruling's test 5 (K246): right to left a double click on a column's
/// handle fits it as component fits a column left to right, its right edge
/// kept.
#[gpui::test]
fn right_to_left_a_double_click_fits_as_left_to_right(base: &mut TestAppContext) {
    let double = |cx: &mut VisualTestContext, at: Point<Pixels>| {
        cx.simulate_mouse_move(at, None, Modifiers::default());
        for click_count in [1, 2] {
            cx.simulate_event(gpui::MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count,
                first_mouse: false,
            });
            cx.simulate_event(gpui::MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count,
            });
        }
        redraw(cx);
        redraw(cx);
    };
    let mut app = base.clone();
    let left_to_right = Room {
        rtl: false,
        ..Room::placed(400.)
    };
    let cx = mirror_window(&mut app, left_to_right, Held::default());
    redraw(cx);
    let zero = head(cx, 0);
    double(cx, point(zero.right() - px(2.), zero.center().y));
    let fitted = head(cx, 0).size.width;
    assert_ne!(
        fitted,
        px(WIDTHS[0]),
        "left to right the column kept its width"
    );

    let mut app = base.clone();
    let cx = mirror_window(&mut app, Room::placed(400.), Held::default());
    redraw(cx);
    let zero = head(cx, 0);
    double(cx, point(zero.left() + px(2.), zero.center().y));
    let after = head(cx, 0);
    assert_eq!(after.size.width, fitted, "the fitted width");
    assert_eq!(after.right(), zero.right(), "the right edge moved");
}

/// The ruling's test 6 (K246): left to right column 0 resized by
/// component's handle, selected and sorted; after a change to right to
/// left it stands at the right with that width, still selected, its sort
/// kept.
#[gpui::test]
fn a_change_of_direction_keeps_widths_selection_and_sort(cx: &mut TestAppContext) {
    let held = Held::default();
    let room = Room {
        rtl: false,
        sortable: true,
        ..Room::placed(400.)
    };
    let cx = mirror_window(cx, room, held.clone());
    redraw(cx);
    let zero = head(cx, 0);
    let grip = point(zero.right() - px(2.), zero.center().y);
    drag(cx, grip, grip.x + px(30.));
    let width = head(cx, 0).size.width;
    assert_eq!(width, px(WIDTHS[0] + 30.), "left to right the resize");
    let title = bounds(cx, HEADS[0]);
    cx.simulate_click(
        point(title.right() + px(8.), title.center().y),
        Modifiers::default(),
    );
    let state = state_of(&held);
    cx.update(|_, cx| state.update(cx, |table, cx| table.set_selected_col(0, cx)));
    redraw(cx);
    let sort = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let table = state.read(cx);
            let laid = table.delegate().column_at(0, cx);
            gpui_component::table::TableDelegate::column(table.delegate(), laid, cx).sort
        })
    };
    let sorted = sort(cx);
    assert!(
        matches!(sorted, Some(s) if s != gpui_component::table::ColumnSort::Default),
        "left to right the sort: {sorted:?}"
    );

    cx.update(|window, cx| {
        gpui_base::LayoutDirection::Rtl.set_global(cx);
        window.refresh();
    });
    redraw(cx);
    redraw(cx);
    redraw(cx);
    let room_bounds = bounds(cx, ROOM);
    let zero = head(cx, 0);
    assert_eq!(zero.right(), room_bounds.right(), "column 0 at the right");
    assert_eq!(zero.size.width, width, "column 0's width");
    assert_eq!(current_column(cx, &held), Some(0), "the selected column");
    assert_eq!(sort(cx), sorted, "the sort");
    cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// The ruling's test 10 (K246): right to left a column the application
/// pins at the start stands at the right, before and after scrolling.
#[gpui::test]
fn right_to_left_a_column_pinned_at_the_start_stays_at_the_right(cx: &mut TestAppContext) {
    let held = Held::default();
    let room = Room {
        fixed: true,
        ..Room::placed(250.)
    };
    let cx = mirror_window(cx, room, held.clone());
    redraw(cx);
    let room_bounds = bounds(cx, ROOM);
    assert_eq!(head(cx, 0).right(), room_bounds.right(), "before scrolling");
    let state = state_of(&held);
    cx.update(|_, cx| {
        state
            .read(cx)
            .horizontal_scroll_handle
            .set_offset(point(px(0.), px(0.)))
    });
    redraw(cx);
    redraw(cx);
    assert_eq!(head(cx, 0).right(), room_bounds.right(), "after scrolling");
    assert_eq!(
        head(cx, 2).left(),
        room_bounds.left(),
        "scrolled to the last column"
    );
}

/// [`Three`] through a plain `TableDelegate`.
struct PlainThree;

impl gpui_component::table::TableDelegate for PlainThree {
    fn columns_count(&self, _: &App) -> usize {
        WIDTHS.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        3
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(WIDTHS[col_ix]))
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(("row", row_ix))
            .when(row_ix == 0, |row| row.debug_selector(|| ROW.into()))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        div()
            .debug_selector(move || HEADS[col_ix].into())
            .size_full()
            .child(format!("Column {col_ix}"))
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        div()
            .when(row_ix == 0, |cell| {
                cell.debug_selector(move || CELLS[col_ix].into())
            })
            .size_full()
            .child(format!("Cell {row_ix} {col_ix}"))
    }
}

/// What a quad shows: its box, fill, lines and corners.
fn quad_look(q: &gpui::Quad) -> String {
    format!(
        "{:?} {:?} {:?} {:?} {:?}",
        q.bounds,
        q.background.as_solid(),
        q.border_widths,
        q.border_color,
        q.corner_radii
    )
}

/// The ruling's test 9: left to right a table through a [`TableMirror`] in
/// a [`TablePlace`] draws what the same table through a plain
/// `TableDelegate` draws.
#[gpui::test]
fn left_to_right_a_mirrored_table_draws_as_a_plain_one(base: &mut TestAppContext) {
    let mut app = base.clone();
    let left_to_right = Room {
        rtl: false,
        ..Room::placed(250.)
    };
    let cx = mirror_window(&mut app, left_to_right, Held::default());
    redraw(cx);
    let mirrored: Vec<_> =
        cx.update(|window, _| scene_quads(window).iter().map(quad_look).collect());

    let mut app = base.clone();
    let cx = window_with(
        &mut app,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("plain", cx, |window, cx| {
                TableState::new(PlainThree, window, cx)
            });
            div()
                .debug_selector(|| ROOM.into())
                .w(px(250.))
                .h(px(200.))
                .child(gpui_component::table::DataTable::new(&state))
                .into_any_element()
        }),
    );
    redraw(cx);
    let plain: Vec<_> = cx.update(|window, _| scene_quads(window).iter().map(quad_look).collect());
    assert_eq!(mirrored, plain, "the scenes differ");
}
