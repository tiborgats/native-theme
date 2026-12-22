//! A table laid in the layout direction (kde-more.md K246, K248):
//! [`TableMirror`] over a [`TableSource`] of three columns of different
//! widths, under kde-breeze light, read from the laid boxes.

use gpui::{Entity, Modifiers, MouseButton, Point};
use gpui_component::table::{Column, TableEvent, TableState};

use super::*;

/// The columns' widths, by the application's index.
const WIDTHS: [f32; 3] = [120., 90., 60.];

/// The debug selectors of the columns' header contents.
const HEADS: [&str; 3] = ["mirror-head-0", "mirror-head-1", "mirror-head-2"];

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
        div().child(format!("Cell {row_ix} {col_ix}"))
    }
}

/// The table's state, held for the test.
type Held = Rc<RefCell<Option<Entity<TableState<TableMirror<Three>>>>>>;

/// A window under kde-breeze light, right to left, drawing [`Three`]
/// through a [`TableMirror`] without a border in a room `room` wide, after
/// its first frame.
fn mirror_window(cx: &mut TestAppContext, room: f32, held: Held) -> &mut VisualTestContext {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("mirror", cx, |window, cx| {
                TableMirror::state(Three, window, cx)
            });
            *held.borrow_mut() = Some(state.clone());
            div()
                .debug_selector(|| ROOM.into())
                .w(px(room))
                .h(px(200.))
                .child(TableMirror::data_table(&state, cx).bordered(false))
                .into_any_element()
        }),
    )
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
    let cx = mirror_window(cx, 250., held.clone());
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
    assert_eq!(
        head(cx, 0).size.width,
        least,
        "column 0 below its least width"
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
    let cx = mirror_window(cx, 250., held);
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
