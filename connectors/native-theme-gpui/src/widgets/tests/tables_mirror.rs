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

/// A table of three rows of three columns, [`WIDTHS`] wide.
struct Three;

impl TableSource for Three {
    fn columns_count(&self, _: &App) -> usize {
        WIDTHS.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        3
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(WIDTHS[col_ix]))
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

/// The room a test lays the table in.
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
}

impl Room {
    /// A [`TablePlace`] `width` wide.
    fn placed(width: f32) -> Self {
        Self {
            width,
            placed: true,
            bordered: None,
            cells: false,
        }
    }
}

/// A window under kde-breeze light, right to left, drawing [`Three`]
/// through a [`TableMirror`] in `room`, after its first frame.
fn mirror_window(cx: &mut TestAppContext, room: Room, held: Held) -> &mut VisualTestContext {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("mirror", cx, |window, cx| {
                let state = TableMirror::state(Three, window, cx);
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

/// The whole header cell of the application's column `col`: its content
/// grown by component's cell padding at the default size.
fn head(cx: &mut VisualTestContext, col: usize) -> Bounds<Pixels> {
    let b = bounds(cx, HEADS[col]);
    let pad = gpui_component::Size::default().table_cell_padding();
    Bounds::from_corners(
        point(b.left() - pad.left, b.top() - pad.top),
        point(b.right() + pad.right, b.bottom() + pad.bottom),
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
