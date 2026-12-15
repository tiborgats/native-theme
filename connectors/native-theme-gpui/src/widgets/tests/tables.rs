//! G7's tests (0.8.3 spec, the gpui part, G7, Tests): list rows and tables,
//! read from the painted scene on both engines.

use gpui::Window;
use gpui_component::ActiveTheme as _;
use gpui_component::table::{Column, DataTable, TableDelegate, TableState};

use super::*;

/// The table's wrapper's debug selector.
const TABLE: &str = "table";

/// A table of three rows of two columns, each cell's text underlined, so a
/// test reads where the text is drawn from its underline on either engine:
/// a line of text and its underline are one layer (gpui
/// `text_system/line.rs`, `paint_line`), and official GPUI's test scene
/// gives a glyph no pixels.
/// `rows` by `columns` cells 120 wide, the first column fixed at the leading
/// side where `fixed`.
struct Cells {
    rows: usize,
    columns: usize,
    fixed: bool,
}

/// The table [`table_window`] draws.
const SMALL: Cells = Cells {
    rows: 3,
    columns: 2,
    fixed: false,
};

impl TableDelegate for Cells {
    fn columns_count(&self, _: &App) -> usize {
        self.columns
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        let column = Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(120.));
        if self.fixed && col_ix == 0 {
            column.fixed_left()
        } else {
            column
        }
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        div().underline().child(format!("Cell {row_ix} {col_ix}"))
    }
}

/// A window under kde-breeze light drawing a `DataTable` of [`Cells`] with
/// cell selection on and cell (1, 0) selected, in a [`TableLayer`] where
/// `layered`.
fn table_window(cx: &mut TestAppContext, layered: bool) -> &mut VisualTestContext {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("table-state", cx, |window, cx| {
                let mut state = TableState::new(SMALL, window, cx).cell_selectable(true);
                state.set_selected_cell(1, 0, cx);
                state
            });
            let table = DataTable::new(&state);
            let table = if layered {
                TableLayer::new(table).into_any_element()
            } else {
                table.into_any_element()
            };
            div()
                .debug_selector(|| TABLE.into())
                .w(px(300.))
                .h(px(200.))
                .child(table)
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    cx
}

/// The draw order of the fill component lays over the selected cell
/// (`table_active`), and of the underlines of the text drawn over that
/// fill's box: the selected cell's text.
fn active_and_text(cx: &mut VisualTestContext) -> (Option<u32>, Vec<u32>) {
    cx.update(|window, cx| {
        let active = cx.theme().tokens.table_active.color;
        let fill = scene_quads(window)
            .into_iter()
            .find(|q| q.background.as_solid() == Some(active));
        let text = fill
            .as_ref()
            .map(|fill| {
                scene_read::scene_underlines(window)
                    .into_iter()
                    .filter(|u| fill.bounds.contains(&u.bounds.center()))
                    .map(|u| u.order)
                    .collect()
            })
            .unwrap_or_default();
        (fill.map(|q| q.order), text)
    })
}

/// *Open* 13's trial: in a [`TableLayer`] the selected cell's text is drawn
/// after the `table_active` fill over it; without it, before, under the
/// fill, as component paints the fill after the cell's content. gpui draws
/// by order and, within one order, by kind, a quad before an underline and
/// a glyph (`scene.rs`, `PrimitiveKind`, `Scene::batches`): text at the
/// fill's order is drawn above it.
#[gpui::test]
fn a_selected_cells_text_lies_above_its_fill_in_one_layer(cx: &mut TestAppContext) {
    let bare = table_window(cx, false);
    let (fill, text) = active_and_text(bare);
    assert!(
        fill.is_some() && !text.is_empty(),
        "no selected cell's fill and text drawn: {fill:?} {text:?}"
    );
    assert!(
        text.iter().all(|&t| Some(t) < fill),
        "without the layer the text {text:?} is not under the fill {fill:?}, so the trial proves nothing"
    );
    let layered = table_window(cx, true);
    let (fill, text) = active_and_text(layered);
    assert!(
        fill.is_some() && !text.is_empty(),
        "no selected cell's fill and text drawn in the layer: {fill:?} {text:?}"
    );
    assert!(
        text.iter().all(|&t| Some(t) >= fill),
        "in the layer the text {text:?} is not drawn after the fill {fill:?}"
    );
}

/// *Open* 13's trial, the table's own order: in a [`TableLayer`] scrolled
/// down and across, under kde-breeze light, every cell's text that shows
/// lies inside the rows' viewport, below the header, and inside the
/// scrolled columns' one, clear of the fixed column; and a box painted
/// after the table over it, as a bar floating over a table or a sheet over
/// it is, is drawn after every text of it.
#[gpui::test]
fn a_layered_tables_text_ends_at_its_header_and_fixed_column(cx: &mut TestAppContext) {
    use gpui_base::ScrollbarHandle as _;
    const OVER: &str = "over";
    let held: Rc<RefCell<Option<Entity<TableState<Cells>>>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("table-state", cx, |window, cx| {
                let cells = Cells {
                    rows: 20,
                    columns: 4,
                    fixed: true,
                };
                let mut state = TableState::new(cells, window, cx).cell_selectable(true);
                state.set_selected_cell(2, 1, cx);
                state
            });
            *kept.borrow_mut() = Some(state.clone());
            div()
                .debug_selector(|| TABLE.into())
                .relative()
                .w(px(300.))
                .h(px(160.))
                .child(TableLayer::new(
                    DataTable::new(&state).scrollbar_visible(false, false),
                ))
                .child(
                    div()
                        .debug_selector(|| OVER.into())
                        .absolute()
                        .top(px(60.))
                        .left_0()
                        .w(px(300.))
                        .h(px(40.))
                        .bg(gpui::red()),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let state = held.borrow().clone();
    let Some(state) = state else {
        panic!("the table was not built");
    };
    cx.update(|_, cx| {
        let table = state.read(cx);
        table
            .vertical_scroll_handle
            .set_offset(gpui::point(px(0.), px(-50.)));
        table
            .horizontal_scroll_handle
            .set_offset(gpui::point(px(-60.), px(0.)));
    });
    redraw(cx);
    redraw(cx);
    let (rows, columns) = cx.update(|_, cx| {
        let table = state.read(cx);
        (
            table.vertical_scroll_handle.viewport_bounds(),
            table.horizontal_scroll_handle.viewport_bounds(),
        )
    });
    let over = bounds(cx, OVER);
    let (shown, fill) = cx.update(|window, _| {
        let scale = window.scale_factor();
        let shown: Vec<_> = scene_read::scene_underlines(window)
            .into_iter()
            .filter_map(|u| {
                let seen = u.bounds.intersect(&u.content_mask.bounds);
                (!seen.is_empty()).then_some((seen, u.order))
            })
            .collect();
        let fill = scene_quads(window)
            .into_iter()
            .find(|q| q.bounds == over.scale(scale))
            .map(|q| q.order);
        (shown, fill)
    });
    assert!(!shown.is_empty(), "no cell's text shows");
    let scale = cx.update(|window, _| window.scale_factor());
    let (rows, columns) = (rows.scale(scale), columns.scale(scale));
    let fixed_cells = shown
        .iter()
        .filter(|(seen, _)| seen.right() <= columns.left())
        .count();
    assert!(
        fixed_cells > 0,
        "no text shows in the fixed column, so the test proves nothing: {columns:?} {shown:?}"
    );
    for (seen, _) in &shown {
        assert!(
            seen.top() >= rows.top(),
            "a cell's text {seen:?} shows above the rows' viewport {rows:?}, over the header"
        );
        assert!(
            seen.right() <= columns.left() || seen.left() >= columns.left(),
            "a cell's text {seen:?} crosses into the fixed column, left of {columns:?}"
        );
    }
    assert!(fill.is_some(), "the box over the table was not painted");
    let under = shown
        .iter()
        .filter(|(seen, _)| seen.intersects(&over.scale(scale)))
        .map(|&(_, order)| order)
        .collect::<Vec<_>>();
    assert!(
        !under.is_empty() && under.iter().all(|&order| Some(order) < fill),
        "the text {under:?} under the box is not drawn before it, at {fill:?}"
    );
}
