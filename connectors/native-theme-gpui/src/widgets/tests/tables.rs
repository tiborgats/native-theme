//! G7's tests (0.8.3 spec, the gpui part, G7, Tests): list rows and tables,
//! read from the painted scene on both engines.

use gpui::{Hsla, Window};
use gpui_component::ActiveTheme as _;
use gpui_component::table::{Column, ColumnSort, DataTable, TableDelegate, TableState};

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

/// The debug selectors of [`Parted`]'s cells' content, by row and column.
const PARTED_CELLS: [[&str; 2]; 3] = [
    ["cell-0-0", "cell-0-1"],
    ["cell-1-0", "cell-1-1"],
    ["cell-2-0", "cell-2-1"],
];

/// The debug selectors [`TableParts::head_cell`] gives its cells, by
/// column.
const PARTED_HEADS: [&str; 2] = ["native-head-cell-0", "native-head-cell-1"];

/// A table of three rows of two columns 120 wide drawn through
/// [`TableParts`]: the first column sorted by `sorted`, every header cell
/// sorting where `sorting`.
struct Parted {
    parts: TableParts,
    sorted: Option<ColumnSort>,
    sorting: bool,
}

impl TableDelegate for Parted {
    fn columns_count(&self, _: &App) -> usize {
        2
    }

    fn rows_count(&self, _: &App) -> usize {
        3
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(120.))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        let cell = self
            .parts
            .head_cell(col_ix, format!("Column {col_ix}"))
            .sorted(self.sorted.filter(|_| col_ix == 0));
        if self.sorting {
            cell.on_sort(|_, _, _| {})
        } else {
            cell
        }
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> gpui::Stateful<gpui::Div> {
        self.parts.row(div().id(("row", row_ix)), false)
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        let name = PARTED_CELLS[row_ix][col_ix];
        self.parts.cell(
            row_ix,
            col_ix,
            div()
                .debug_selector(move || name.into())
                .child(format!("Cell {row_ix} {col_ix}")),
            false,
        )
    }
}

/// kde-breeze light with `edit` applied, and a window drawing a
/// `DataTable` of [`Parted`] under it.
fn parted_window(
    cx: &mut TestAppContext,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
    sorted: Option<ColumnSort>,
    sorting: bool,
) -> (native_theme::ResolvedTheme, &mut VisualTestContext) {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    edit(&mut r);
    let parts = TableParts::new(&r, gpui_component::Size::default());
    assert!(
        parts.is_ok(),
        "the table's parts map: {:?}",
        parts.as_ref().err()
    );
    let Ok(parts) = parts else {
        panic!("the table's parts do not map");
    };
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let parts = parts.clone();
            let state = window.use_keyed_state("parted", cx, |window, cx| {
                TableState::new(
                    Parted {
                        parts,
                        sorted,
                        sorting,
                    },
                    window,
                    cx,
                )
            });
            div()
                .debug_selector(|| TABLE.into())
                .w(px(300.))
                .h(px(200.))
                .child(TableLayer::new(DataTable::new(&state)))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    (r, cx)
}

/// `b` grown by component's cell padding at the default size, the whole of
/// the cell whose content it is.
fn whole_cell(b: Bounds<Pixels>) -> Bounds<Pixels> {
    let pad = gpui_component::Size::default().table_cell_padding();
    Bounds::from_corners(
        point(b.left() - pad.left, b.top() - pad.top),
        point(b.right() + pad.right, b.bottom() + pad.bottom),
    )
}

/// The quads painted inside `b`, in device pixels.
fn quads_within(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let b = b.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| b.contains(&q.bounds.center()))
            .collect()
    })
}

/// A cell's grid line down its right edge: a box 1 px wide filled in
/// `colour` at the cell's right edge.
fn right_line(cx: &mut VisualTestContext, cell: Bounds<Pixels>, colour: Hsla) -> bool {
    let whole = whole_cell(cell);
    let scale = cx.update(|window, _| window.scale_factor());
    quads_within(cx, whole).iter().any(|q| {
        q.background.as_solid() == Some(colour)
            && q.bounds.right() == whole.right().scale(scale)
            && q.bounds.size.width == px(1.).scale(scale)
    })
}

/// A row's line along its lower edge: a border in `colour` under the
/// cell's middle.
fn lower_line(cx: &mut VisualTestContext, cell: Bounds<Pixels>, colour: Hsla) -> bool {
    let scale = cx.update(|window, _| window.scale_factor());
    let middle = cell.center().scale(scale);
    cx.update(|window, _| {
        scene_quads(window).iter().any(|q| {
            q.border_widths.bottom.0 > 0. && q.border_color == colour && q.bounds.contains(&middle)
        })
    })
}

/// kde-breeze light states the grid shown (K75): every body cell has a line
/// down its right edge in `list.grid_color` and its row one along its lower
/// edge, component's; with `list.grid_shown` patched to `false` neither,
/// and with it unstated the row's line alone, as component draws it.
#[gpui::test]
fn the_grid_follows_grid_shown(cx: &mut TestAppContext) {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(kde.list.grid_shown, Some(true), "K75");
    let grid = crate::hsla(kde.list.grid_color);
    for (shown, right, lower) in [
        (Some(true), true, true),
        (Some(false), false, false),
        (None, false, true),
    ] {
        let (_, cx) = parted_window(cx, |r| r.list.grid_shown = shown, None, false);
        for row in PARTED_CELLS {
            for name in row {
                let cell = bounds(cx, name);
                assert_eq!(
                    right_line(cx, cell, grid),
                    right,
                    "{shown:?}: the line down {name}'s right edge"
                );
                assert_eq!(
                    lower_line(cx, cell, grid),
                    lower,
                    "{shown:?}: the line along {name}'s row"
                );
            }
        }
    }
}

/// Stripes where `list.alternate_rows` is stated `true` alone: not under
/// kde-breeze (K76), nor where it is unstated.
#[test]
fn stripes_only_where_stated_true() {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(kde.list.alternate_rows, Some(false), "K76");
    for (alternate, striped) in [(Some(false), false), (None, false), (Some(true), true)] {
        let mut r = kde.clone();
        r.list.alternate_rows = alternate;
        let parts = TableParts::new(&r, gpui_component::Size::default());
        assert_eq!(
            parts.map(|p| p.stripes()).ok(),
            Some(striped),
            "{alternate:?}"
        );
    }
}

/// kde-breeze points the sort arrow up for an ascending sort and down for a
/// descending one (K47); patched to `list.ascending_arrow_up` false, the
/// other way. Only the sorted column has an arrow: one in
/// `list.sort_arrow`'s colour on GPUI Fast, read from its painted path.
#[gpui::test]
fn the_sort_arrow_points_up_for_ascending_under_kde(cx: &mut TestAppContext) {
    use gpui_base::Placement;
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(kde.list.ascending_arrow_up, Some(true), "K47");
    for (up, sort, want) in [
        (true, ColumnSort::Ascending, Some(Placement::Top)),
        (true, ColumnSort::Descending, Some(Placement::Bottom)),
        (false, ColumnSort::Ascending, Some(Placement::Bottom)),
        (false, ColumnSort::Descending, Some(Placement::Top)),
        (true, ColumnSort::Default, None),
    ] {
        let mut r = kde.clone();
        r.list.ascending_arrow_up = Some(up);
        let parts = TableParts::new(&r, gpui_component::Size::default());
        let way = parts
            .ok()
            .and_then(|p| p.head_cell(0, "c").sorted(Some(sort)).way());
        assert_eq!(way, want, "ascending up {up}, {sort:?}");
    }
    let (_, cx) = parted_window(cx, |_| {}, Some(ColumnSort::Ascending), true);
    let arrow = bounds(cx, "native-sort-arrow");
    let first = whole_cell(bounds(cx, PARTED_HEADS[0]));
    assert!(
        first.contains(&arrow.center()),
        "the arrow {arrow:?} is not in the sorted column's header {first:?}"
    );
    #[cfg(feature = "gpui-fast")]
    {
        let colour = crate::hsla(kde.list.sort_arrow(native_theme::WidgetState::NONE).color);
        let second = whole_cell(bounds(cx, PARTED_HEADS[1]));
        let paths = cx.update(|window, _| super::scene_read::scene_paths(window));
        let scale = cx.update(|window, _| window.scale_factor());
        let inside = |b: Bounds<Pixels>| {
            paths
                .iter()
                .filter(|(p, _)| b.scale(scale).contains(&p.center()))
                .map(|(_, c)| *c)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            inside(first),
            vec![Some(colour)],
            "the sorted column's arrow in list.sort_arrow's colour"
        );
        assert!(inside(second).is_empty(), "an arrow on the unsorted column");
    }
}

/// kde-breeze light's header: every cell filled `list.header(NONE)` over
/// its whole box and ended at its right edge by `list.header_separator`'s
/// fill; under the pointer a sorting cell takes `list.header(HOVER)`'s fill
/// and a cell that does not sort keeps its own, as Qt shows the states only
/// on a clickable section.
#[gpui::test]
fn the_header_answers_the_pointer_only_where_it_sorts(cx: &mut TestAppContext) {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let fill = |s: native_theme::WidgetState| {
        crate::fill_of(&kde.list.header(s), "list.header")
            .ok()
            .flatten()
    };
    let separator = crate::fill_of(
        &kde.list.header_separator(native_theme::WidgetState::NONE),
        "list.header_separator",
    )
    .ok()
    .flatten();
    let (Some(rest), Some(hovered), Some(separator)) = (
        fill(native_theme::WidgetState::NONE),
        fill(native_theme::WidgetState::HOVER),
        separator,
    ) else {
        panic!("kde-breeze states the header's fills and its separator");
    };
    assert_ne!(rest, hovered, "precondition: the hovered fill differs");
    for sorting in [true, false] {
        let (_, cx) = parted_window(cx, |_| {}, None, sorting);
        let scale = cx.update(|window, _| window.scale_factor());
        let head = whole_cell(bounds(cx, PARTED_HEADS[0]));
        // The fill over the cell's whole width from its top left corner, down
        // to the header's line along its lower edge.
        let filled = |cx: &mut VisualTestContext, colour: Hsla| {
            let whole = head.scale(scale);
            quads_within(cx, head).iter().any(|q| {
                q.background.as_solid() == Some(colour)
                    && q.bounds.origin == whole.origin
                    && q.bounds.size.width == whole.size.width
            })
        };
        assert!(filled(cx, rest), "sorting {sorting}: the header at rest");
        let line = quads_within(cx, head).iter().any(|q| {
            q.background.as_solid() == Some(separator)
                && q.bounds.right() == head.right().scale(scale)
        });
        assert!(line, "sorting {sorting}: the separator at the right edge");
        cx.simulate_mouse_move(head.center(), None, Modifiers::default());
        redraw(cx);
        // Past `list.header`'s transition.
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(400));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        redraw(cx);
        assert_eq!(
            filled(cx, hovered),
            sorting,
            "sorting {sorting}: the hovered fill"
        );
    }
}
