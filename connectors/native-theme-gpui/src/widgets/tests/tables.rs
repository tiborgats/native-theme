//! G7's tests (0.8.3 spec, the gpui part, G7, Tests): list rows and tables,
//! read from the painted scene on both engines.

use gpui::{Hsla, Window, prelude::FluentBuilder as _};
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

/// How [`parted_window`] draws its table: the first column sorted by
/// `sorted`, every header cell sorting where `sorting`, each click on one
/// counted in `sorts`; the columns' own paddings `paddings`; every section a
/// selected column's where `selected_head`; the row `selected_row`
/// selected, in a view with the focus where `focused`; the header row
/// `header_row_height` tall where given; the table without component's
/// border where `borderless`; a filled box over each header's text where
/// `boxed_head`; a box painted after the table over its header where
/// `covered`. The table's state is kept in `held`.
#[derive(Clone, Default)]
struct PartedOptions {
    held: Rc<RefCell<Option<Entity<TableState<Parted>>>>>,
    sorted: Option<ColumnSort>,
    sorting: bool,
    sorts: Rc<std::cell::Cell<usize>>,
    paddings: Option<gpui::Edges<Pixels>>,
    selected_head: bool,
    selected_row: Option<usize>,
    focused: bool,
    header_row_height: Option<Pixels>,
    borderless: bool,
    boxed_head: bool,
    /// Whether the header row is [`TableParts::header`]'s.
    header_part: bool,
    covered: bool,
    /// Where given, the weight each header's text is laid in, as a probe in
    /// it reads it.
    head_weights: Option<Rc<RefCell<Vec<gpui::FontWeight>>>>,
}

/// A table of three rows of two columns 120 wide drawn through
/// [`TableParts`] as its [`PartedOptions`] say.
struct Parted {
    parts: TableParts,
    options: PartedOptions,
}

impl TableDelegate for Parted {
    fn columns_count(&self, _: &App) -> usize {
        2
    }

    fn rows_count(&self, _: &App) -> usize {
        3
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        let column = Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(120.));
        match self.options.paddings {
            Some(paddings) => column.paddings(paddings),
            None => column,
        }
    }

    fn render_header(
        &mut self,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> gpui::Stateful<gpui::Div> {
        let header = div().id("header");
        if self.options.header_part {
            self.parts.header(header)
        } else {
            header
        }
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        let o = &self.options;
        let cell = self
            .parts
            .head_cell(
                col_ix,
                div()
                    .children(o.boxed_head.then(|| div().size(px(6.)).bg(gpui::red())))
                    .children(o.head_weights.clone().map(|seen| {
                        gpui::canvas(
                            move |_, window, _| {
                                seen.borrow_mut().push(window.text_style().font_weight);
                            },
                            |_, _, _, _| {},
                        )
                        .size(px(1.))
                    }))
                    .child(format!("Column {col_ix}")),
            )
            .sorted(o.sorted.filter(|_| col_ix == 0))
            .last(col_ix == 1)
            .selected(o.selected_head);
        let cell = match o.paddings {
            Some(paddings) => cell.paddings(paddings),
            None => cell,
        };
        if o.sorting {
            let sorts = o.sorts.clone();
            cell.on_sort(move |_, _, _| sorts.set(sorts.get() + 1))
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
        self.parts.row(
            row_ix,
            div().id(("row", row_ix)),
            self.options.selected_row == Some(row_ix),
        )
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        let name = PARTED_CELLS[row_ix][col_ix];
        let cell = self.parts.cell(
            div()
                .debug_selector(move || name.into())
                .child(format!("Cell {row_ix} {col_ix}")),
            self.options.selected_row == Some(row_ix),
        );
        match self.options.paddings {
            Some(paddings) => cell.paddings(paddings),
            None => cell,
        }
    }
}

/// kde-breeze light with `edit` applied, and a window drawing a
/// `DataTable` of [`Parted`] under it in a [`TableLayer`], as `options`
/// say.
fn parted_window(
    cx: &mut TestAppContext,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
    options: PartedOptions,
) -> (native_theme::ResolvedTheme, &mut VisualTestContext) {
    parted_window_in(cx, edit, options, true)
}

/// [`parted_window`], the table in a [`TableLayer`] where `layered`.
fn parted_window_in(
    cx: &mut TestAppContext,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
    options: PartedOptions,
    layered: bool,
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
    let parts = parts
        .header_row_height(options.header_row_height)
        .view_focused(options.focused);
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let parts = parts.clone();
            let options = options.clone();
            let header = options.header_row_height;
            let held = options.held.clone();
            let bordered = !options.borderless;
            let covered = options.covered;
            let state = window.use_keyed_state("parted", cx, |window, cx| {
                TableState::new(Parted { parts, options }, window, cx)
            });
            *held.borrow_mut() = Some(state.clone());
            let table = DataTable::new(&state).bordered(bordered);
            let table = match header {
                Some(height) => table.header_row_height(height),
                None => table,
            };
            let table = if layered {
                TableLayer::new(table).into_any_element()
            } else {
                table.into_any_element()
            };
            div()
                .debug_selector(|| TABLE.into())
                .relative()
                .w(px(300.))
                .h(px(200.))
                .child(table)
                .when(covered, |room| {
                    room.child(
                        div()
                            .debug_selector(|| COVER.into())
                            .absolute()
                            .top_0()
                            .left_0()
                            .w(px(300.))
                            .h(px(60.))
                            .bg(gpui::red()),
                    )
                })
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    (r, cx)
}

/// The box [`PartedOptions::covered`] paints over the table's header.
const COVER: &str = "cover";

/// [`PartedOptions`] for a table whose first column is sorted by `sorted`,
/// every header cell sorting where `sorting`.
fn sorting(sorted: Option<ColumnSort>, sorting: bool) -> PartedOptions {
    PartedOptions {
        sorted,
        sorting,
        ..PartedOptions::default()
    }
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
        let (_, cx) = parted_window(cx, |r| r.list.grid_shown = shown, sorting(None, false));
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

/// K152 below scale 1: the grid's line on logical column X is one device
/// column on floor(s × (X + 0.5)) at the share s of its colour, in both
/// directions (the ruling on scales below 1, rule A; its second amendment,
/// items 1 and 2): X 101 gives 91, 76 and 50 at 0.9, 0.75 and 0.5, X 122
/// gives 110, 91 and 61, and 30 and 20 for X 101 at 0.3 and 0.2. At 1 the
/// line is the cell's last logical column, at the whole colour. Under a
/// theme that states no raster rule (`layout.raster_rule`, adwaita's) the
/// line keeps its whole colour below 1 too.
#[test]
fn below_scale_one_the_grids_line_is_one_device_column_at_the_scale() {
    use crate::widgets::table_parts::grid_line;
    let qt = Some(native_theme::RasterRule::QtRaster);
    let cell = |left: f32, right: f32| {
        Bounds::from_corners(point(px(left), px(30.)), point(px(right), px(60.)))
    };
    for (column, columns) in [
        (
            101.,
            [(0.9, 91.), (0.75, 76.), (0.5, 50.), (0.3, 30.), (0.2, 20.)],
        ),
        (
            122.,
            [(0.9, 110.), (0.75, 91.), (0.5, 61.), (0.3, 36.), (0.2, 24.)],
        ),
    ] {
        for (scale, at) in columns {
            for (rtl, whole) in [
                (false, cell(column - 40., column + 1.)),
                (true, cell(column, column + 41.)),
            ] {
                let (line, share) = grid_line(1.0, qt, whole, rtl, scale);
                assert_eq!(
                    grid_line(1.0, None, whole, rtl, scale).1,
                    1.0,
                    "no rule at {scale}"
                );
                let device = [line.left(), line.right()].map(|v| (f32::from(v) * scale).round());
                assert_eq!(device, [at, at + 1.], "X {column} at {scale}, rtl {rtl}");
                assert_eq!(share, scale, "X {column} at {scale}: the share");
                assert_eq!((line.top(), line.bottom()), (px(30.), px(60.)));
            }
        }
    }
    let (line, share) = grid_line(1.0, qt, cell(61., 102.), false, 1.0);
    assert_eq!(
        (line.left(), line.right(), share),
        (px(101.), px(102.), 1.0)
    );
}

/// Above scale 1 the grid's line down a cell is as wide as gpui lays a
/// length of 1: 1 device pixel at 1.5 and 2 at 2.5, ending at the cell's
/// right edge, where the quad's edges snapped each made it 2 and 3 (review
/// 15, M4; the ruling on scales below 1 leaves every site at w × s ≥ 1 as
/// it was).
#[gpui::test]
fn above_scale_one_the_grids_line_keeps_its_laid_width(cx: &mut TestAppContext) {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let grid = crate::hsla(kde.list.grid_color);
    let (_, cx) = parted_window(cx, |_| {}, sorting(None, false));
    for (scale, wide) in [(1.5_f32, 1.0_f32), (2.5, 2.0)] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let cell = whole_cell(bounds(cx, PARTED_CELLS[0][0]));
        let right = (f32::from(cell.right()) * scale).round();
        let middle = cell.center().y.scale(scale);
        let lines: Vec<_> = quads_within(cx, cell)
            .into_iter()
            .filter(|q| q.background.as_solid() == Some(grid))
            .filter(|q| q.bounds.top() <= middle && q.bounds.bottom() >= middle)
            .map(|q| [q.bounds.left().0, q.bounds.right().0].map(f32::round))
            .collect();
        assert_eq!(lines, [[right - wide, right]], "at {scale}");
    }
}

/// K818: the grid's lines are `list.grid_width` wide, kde-breeze's 1; with
/// it patched to 3 the line down a cell is 3 logical pixels at scale 1,
/// ending at the cell's right edge, and the row's line along its lower
/// edge 3 high. Without the field read both stay 1 under either.
#[gpui::test]
fn the_grids_lines_are_grid_width_wide(cx: &mut TestAppContext) {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(kde.list.grid_width, Some(1.0), "K818");
    let grid = crate::hsla(kde.list.grid_color);
    for width in [1.0_f32, 3.0] {
        let (_, cx) = parted_window(
            cx,
            |r| r.list.grid_width = Some(width),
            sorting(None, false),
        );
        cx.simulate_scale_factor_change(1.0);
        redraw(cx);
        let content = bounds(cx, PARTED_CELLS[0][0]);
        let cell = whole_cell(content);
        let middle = cell.center().y.scale(1.0);
        let down: Vec<_> = quads_within(cx, cell)
            .into_iter()
            .filter(|q| q.background.as_solid() == Some(grid))
            .filter(|q| q.bounds.top() <= middle && q.bounds.bottom() >= middle)
            .map(|q| [q.bounds.left().0, q.bounds.right().0])
            .collect();
        let right = f32::from(cell.right());
        assert_eq!(down, [[right - width, right]], "down the cell at {width}");
        let centre = content.center().scale(1.0);
        let along = cx.update(|window, _| {
            scene_quads(window)
                .iter()
                .filter(|q| q.border_color == grid && q.bounds.contains(&centre))
                .map(|q| q.border_widths.bottom.0)
                .find(|w| *w > 0.)
        });
        assert_eq!(along, Some(width), "along the row at {width}");
    }
}

/// A `list.grid_width` no line can be drawn at is refused, named, not drawn
/// at component's width.
#[test]
fn a_grid_width_that_is_none_is_unmapped() {
    for width in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        r.list.grid_width = Some(width);
        assert_eq!(
            TableParts::new(&r, gpui_component::Size::default()).err(),
            Some(crate::Unmapped("list.grid_width")),
            "{width}"
        );
    }
}

/// K818, K809: the line along the header's foot is `list.header`'s own
/// bottom line, kde-breeze's 1 px, over the line component draws there in
/// `theme.border`: in a [`TableLayer`] above it, outside one under it, as
/// the separators ([`in_a_table_layer_the_separator_lies_over_components_line`]),
/// and on GPUI Fast under it in both (the README's limit). Without
/// [`TableParts::header`]'s part there is no line in the theme's colour.
#[gpui::test]
fn in_a_table_layer_the_headers_foot_is_the_themes_line(cx: &mut TestAppContext) {
    for layered in [false, true] {
        let options = PartedOptions {
            borderless: true,
            header_part: true,
            ..PartedOptions::default()
        };
        let (r, cx) = parted_window_in(cx, |_| {}, options, layered);
        let part = r.list.header(table_query(native_theme::WidgetState::NONE));
        let line = match &part.stroke {
            native_theme::Stroke::Complex(sides) => match sides.bottom.paint {
                native_theme::Paint::Solid(colour) => crate::hsla(colour),
                _ => panic!("the header's bottom line is of one colour"),
            },
            _ => panic!("kde-breeze states the header's bottom line alone"),
        };
        let theirs = cx.update(|_, cx| cx.theme().border);
        assert_ne!(line, theirs, "precondition: the two lines differ");
        let head = whole_cell(bounds(cx, PARTED_HEADS[0]));
        // In the pixel under the cell, which the header row's border takes.
        let at = point(head.center().x, head.bottom() + px(0.5));
        let drawn = cx.update(|window, _| {
            let at = at.scale(window.scale_factor());
            let place = |colour: Hsla| {
                scene_read::scene_place(window, &|q: &gpui::Quad| {
                    let bordered = q.border_color == colour && q.border_widths.bottom.0 > 0.;
                    (bordered || q.background.as_solid() == Some(colour)) && q.bounds.contains(&at)
                })
            };
            (place(line), place(theirs))
        });
        let (Some((our_scene, our_order, our_place)), Some((their_scene, order, place))) =
            drawn.clone()
        else {
            panic!("layered {layered}: the theme's line and component's: {drawn:?}");
        };
        assert_eq!(our_scene, their_scene, "layered {layered}: in one scene");
        assert_eq!(
            (our_order, our_place) > (order, place),
            layered && cfg!(not(feature = "gpui-fast")),
            "layered {layered}: the theme's line over component's"
        );
    }
}

/// K308: a selected row leaves the grid as it is, focused and not: its cells
/// keep their lines in `list.grid_color` down their right edges and along
/// the row, and no border of another colour lies on them.
#[gpui::test]
fn a_selected_row_leaves_the_grid_line_as_it_is(cx: &mut TestAppContext) {
    for focused in [true, false] {
        let options = PartedOptions {
            selected_row: Some(1),
            focused,
            ..PartedOptions::default()
        };
        let (r, cx) = parted_window(cx, |_| {}, options);
        let grid = crate::hsla(r.list.grid_color);
        for name in PARTED_CELLS[1] {
            let cell = bounds(cx, name);
            assert!(right_line(cx, cell, grid), "focused {focused}: down {name}");
            assert!(
                lower_line(cx, cell, grid),
                "focused {focused}: along {name}"
            );
            let others: Vec<_> = quads_within(cx, whole_cell(cell))
                .into_iter()
                .filter(|q| q.border_color != grid)
                .filter(|q| {
                    let w = q.border_widths;
                    q.border_color.a > 0.0
                        && [w.top, w.right, w.bottom, w.left].iter().any(|w| w.0 > 0.0)
                })
                .map(|q| (q.bounds, q.border_color))
                .collect();
            assert!(
                others.is_empty(),
                "focused {focused}: {name} lined {others:?}"
            );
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
    let (_, cx) = parted_window(cx, |_| {}, sorting(Some(ColumnSort::Ascending), true));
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
    for sortable in [true, false] {
        let (_, cx) = parted_window(cx, |_| {}, sorting(None, sortable));
        let sorting = sortable;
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

/// The gate of K248's hover (the gpui audit's row 19): where the theme
/// states no Qt item view (`list.interaction` `None`), a sorting cell keeps
/// its resting fill under the pointer, as gpui-component's header cells.
#[gpui::test]
fn without_qt_views_a_sorting_header_answers_no_pointer(cx: &mut TestAppContext) {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let hovered = crate::fill_of(
        &kde.list.header(native_theme::WidgetState::HOVER),
        "list.header",
    )
    .ok()
    .flatten();
    let Some(hovered) = hovered else {
        panic!("kde-breeze states the hovered header");
    };
    let (_, cx) = parted_window(cx, |r| r.list.interaction = None, sorting(None, true));
    let scale = cx.update(|window, _| window.scale_factor());
    let head = whole_cell(bounds(cx, PARTED_HEADS[0]));
    cx.simulate_mouse_move(head.center(), None, Modifiers::default());
    redraw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(400));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    let whole = head.scale(scale);
    let filled = quads_within(cx, head).iter().any(|q| {
        q.background.as_solid() == Some(hovered)
            && q.bounds.origin == whole.origin
            && q.bounds.size.width == whole.size.width
    });
    assert!(!filled, "the hovered fill under the pointer");
}

/// Below scale 1 kde-breeze's header separator, 1 wide, is one device
/// column at the scale's share of its colour, the section's last device
/// column (`QHeaderView` draws an inner one on floor(s × x), x its logical
/// column: kde-more.md K163, on 74 and 49 for x 99 at 0.75 and 0.5; probe
/// F5, the ruling on scales below 1, its third amendment, item 5); gpui lays
/// the section's end where its layout rounds it.
#[gpui::test]
fn below_scale_one_the_header_separator_is_one_device_column_at_the_scale(cx: &mut TestAppContext) {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let separator = crate::fill_of(
        &kde.list.header_separator(native_theme::WidgetState::NONE),
        "list.header_separator",
    )
    .ok()
    .flatten();
    let Some(separator) = separator else {
        panic!("kde-breeze states the header's separator");
    };
    for scale in [0.75_f32, 0.5] {
        let (_, cx) = parted_window(cx, |_| {}, sorting(None, false));
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let head = whole_cell(bounds(cx, PARTED_HEADS[0]));
        let end = (f32::from(head.right()) * scale).round();
        let want = Hsla {
            a: separator.a * scale,
            ..separator
        };
        // Across the header, the header's lower line (its frame) in the
        // same colour.
        let lines: Vec<_> = quads_within(cx, head)
            .iter()
            .filter(|q| {
                q.bounds.size.height > q.bounds.size.width
                    && q.background
                        .as_solid()
                        .is_some_and(|c| (c.h, c.s, c.l) == (separator.h, separator.s, separator.l))
            })
            .map(|q| {
                (
                    [q.bounds.left().0, q.bounds.right().0].map(f32::round),
                    q.background.as_solid(),
                )
            })
            .collect();
        assert_eq!(lines, [([end - 1., end], Some(want))], "at {scale}");
    }
}

/// `list.*`'s query for a table at `state`, as [`TableParts`] asks it.
fn table_query(state: native_theme::WidgetState) -> native_theme::ListQuery {
    native_theme::ListQuery::new(state).variant(native_theme::ListKind {
        variant: native_theme::ListVariant::Table,
        alternate: false,
    })
}

/// `part`'s stated fill, which kde-breeze states for `what`.
fn stated_fill(part: &native_theme::PartStyle, what: &str) -> Hsla {
    let fill = crate::fill_of(part, "list").ok().flatten();
    let Some(fill) = fill else {
        panic!("kde-breeze states {what}'s fill");
    };
    fill
}

/// The quads filled `colour` whose box holds the centre of `b`.
fn filled_over(cx: &mut VisualTestContext, b: Bounds<Pixels>, colour: Hsla) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let at = b.center().scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid() == Some(colour) && q.bounds.contains(&at))
            .collect()
    })
}

/// The quads in device pixels filled `colour` that end at `right`, a
/// vertical line's, across the middle of `head`'s height.
fn lines_ending_at(
    cx: &mut VisualTestContext,
    head: Bounds<Pixels>,
    right: gpui::ScaledPixels,
    colour: Hsla,
) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let middle = head.center().y.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                q.background.as_solid() == Some(colour)
                    && q.bounds.right() == right
                    && q.bounds.top() <= middle
                    && q.bounds.bottom() >= middle
            })
            .collect()
    })
}

/// G7 review, must 1 and Qt's order: a click anywhere on a header cell
/// sorts, inside component's padding round its content too, and selects no
/// column, as a header click sorts again in KDE's row-selecting table with
/// sorting on (kde-more.md K300; a column-selecting table's not read).
#[gpui::test]
fn a_click_in_a_header_cells_padding_sorts_and_selects_no_column(cx: &mut TestAppContext) {
    let options = sorting(None, true);
    let (sorts, held) = (options.sorts.clone(), options.held.clone());
    let (_, cx) = parted_window(cx, |_| {}, options);
    let content = bounds(cx, PARTED_HEADS[0]);
    let pad = gpui_component::Size::default().table_cell_padding();
    assert!(
        pad.left > px(1.) && pad.top > px(1.),
        "precondition: component pads a header cell"
    );
    let in_padding = [
        point(content.left() - pad.left / 2., content.center().y),
        point(content.center().x, content.top() - pad.top / 2.),
    ];
    for at in in_padding {
        cx.simulate_click(at, Modifiers::default());
        redraw(cx);
    }
    assert_eq!(sorts.get(), 2, "a click in the cell's padding sorts");
    let state = held.borrow().clone();
    let Some(state) = state else {
        panic!("the table was not built");
    };
    assert_eq!(
        cx.update(|_, cx| state.read(cx).selected_col()),
        None,
        "a sorting click selected the column"
    );
}

/// K212: a press on a sorting header cell focuses the table. (The right
/// button's opens component's menu, which takes the focus.)
#[gpui::test]
fn a_press_on_the_header_focuses_the_table(cx: &mut TestAppContext) {
    use gpui::{Focusable as _, MouseButton};
    let options = sorting(None, true);
    let held = options.held.clone();
    let (_, cx) = parted_window(cx, |_| {}, options);
    let head = bounds(cx, PARTED_HEADS[0]).center();
    let state = held.borrow().clone().expect("the table was built");
    let focus = cx.update(|_, cx| state.focus_handle(cx));
    for button in [MouseButton::Left, MouseButton::Middle] {
        cx.update(|window, cx| window.blur(cx));
        cx.simulate_mouse_down(head, button, Modifiers::default());
        cx.simulate_mouse_up(head, button, Modifiers::default());
        redraw(cx);
        assert!(
            cx.update(|window, _| focus.is_focused(window)),
            "{button:?}: the table has not the focus"
        );
    }
}

/// G7 review, must 2: Breeze ends the last section with no separator
/// (`drawHeaderSectionControl`): the first cell's line at its right edge,
/// none at the last one's.
#[gpui::test]
fn the_last_section_has_no_separator(cx: &mut TestAppContext) {
    let (r, cx) = parted_window(cx, |_| {}, sorting(None, false));
    let separator = stated_fill(
        &r.list
            .header_separator(table_query(native_theme::WidgetState::NONE)),
        "list.header_separator",
    );
    let scale = cx.update(|window, _| window.scale_factor());
    let [first, last] = PARTED_HEADS.map(|head| whole_cell(bounds(cx, head)));
    assert!(
        !lines_ending_at(cx, first, first.right().scale(scale), separator).is_empty(),
        "no separator after the first section"
    );
    assert!(
        lines_ending_at(cx, last, last.right().scale(scale), separator).is_empty(),
        "a separator after the last section"
    );
}

/// G7 review, must 3: a sort arrow takes `list.sort_arrow`'s colour, else
/// the header's text colour, else component's own: under every preset that
/// maps, and at least one falls back to the header's text.
#[gpui::test]
fn the_sort_arrow_falls_back_to_the_headers_text(cx: &mut TestAppContext) {
    use native_theme::{IconStated, WidgetState};
    cx.update(gpui_component::init);
    let mut fell_back = false;
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            let parts = TableParts::new(&r, gpui_component::Size::default());
            let parts = parts.unwrap_or_else(|e| panic!("{preset:?}: {}", e.home()));
            let arrow = r.list.sort_arrow(table_query(WidgetState::NONE));
            let own = arrow
                .stated
                .contains(IconStated::COLOR)
                .then(|| crate::hsla(arrow.color));
            let text = crate::text_color_of(&r.list.header_label(table_query(WidgetState::NONE)));
            let component = cx.update(|cx| cx.theme().secondary_foreground);
            let want = own.or(text).unwrap_or(component);
            fell_back |= own.is_none() && text.is_some();
            let got = cx.update(|cx| parts.head_cell(0, "c").arrow_colour(cx));
            assert_eq!(got, want, "{preset:?}");
        }
    }
    assert!(
        fell_back,
        "no preset tests the fall back to the header's text"
    );
}

/// Review 35's MINOR 1 and 2: `list.header_min_section_size` not finite or
/// below 0 is refused where the header is laid as `QHeaderView`'s
/// (kde-breeze, `AliasedClipped`), and left unread, the table's look
/// kept, under a theme that lays no Qt header (adwaita).
#[test]
fn a_bad_least_section_is_refused_only_under_a_qt_header() {
    for (preset, refused) in [(Preset::KdeBreeze, true), (Preset::Adwaita, false)] {
        for least in [f32::NAN, f32::INFINITY, -1.0] {
            let mut r = preset_resolved(preset, &ThemeContext::light());
            r.list.header_min_section_size = Some(least);
            let parts = TableParts::new(&r, gpui_component::Size::default());
            let want = if refused {
                Some("list.header_min_section_size")
            } else {
                None
            };
            assert_eq!(
                parts.err().map(|e| e.home()),
                want,
                "{preset:?}, a least section of {least}"
            );
        }
    }
}

/// Every preset's tables map, in light and dark at every contrast, in an
/// active and an inactive window, enabled and disabled (`TableParts::new`
/// takes both looks).
#[gpui::test]
fn every_presets_table_parts_map(_: &mut TestAppContext) {
    use native_theme::Contrast;
    let mut failed = Vec::new();
    for &preset in Preset::ALL {
        for base in [ThemeContext::light(), ThemeContext::dark()] {
            for contrast in [Contrast::Normal, Contrast::Increased, Contrast::High] {
                for active in [true, false] {
                    let ctx = base
                        .clone()
                        .with_contrast(contrast)
                        .with_window_active(active);
                    let r = preset_resolved(preset, &ctx);
                    if let Err(e) = TableParts::new(&r, gpui_component::Size::default()) {
                        failed.push(format!("{preset:?} in {ctx:?}: {}", e.home()));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// A header, or its rest, with a line along its top, its left or its right
/// side cannot be drawn round inside a bordered table's corners
/// (`PartFrame::within`), and a table cannot know whether it will be
/// bordered: its parts are `Unmapped` at the part's home, every table's.
/// A line along the bottom alone maps.
#[gpui::test]
fn a_header_with_a_line_on_its_top_or_a_side_is_unmapped(_: &mut TestAppContext) {
    use native_theme::{
        Color, ListRule, Paint, PartPatch, Stroke, StrokeAlign, StrokeSide, ThemePatch,
    };
    // Test data: a line of a colour no preset states.
    let line = Color::rgb(0.2, 0.3, 0.9);
    // Sides in the model's order: top, right, bottom, left.
    let one_edge = |side: usize| {
        let at = |i: usize| StrokeSide {
            width: if i == side { 1.0 } else { 0.0 },
            paint: if i == side {
                Paint::Solid(line)
            } else {
                Paint::None
            },
        };
        Stroke::sides(at(0), at(1), at(2), at(3), StrokeAlign::Inside)
    };
    for (rest, home) in [(false, "list.header"), (true, "list.header_rest")] {
        for (side, name) in [(0, "top"), (1, "right"), (2, "bottom"), (3, "left")] {
            let part = PartPatch::new().stroke(one_edge(side));
            let rule = if rest {
                ListRule::new().header_rest(part)
            } else {
                ListRule::new().header(part)
            };
            let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
            r.apply_patch(&ThemePatch::new().list(rule));
            let got = TableParts::new(&r, gpui_component::Size::default()).map(|_| ());
            let got = got.map_err(|e| e.home());
            if side == 2 {
                assert_eq!(got, Ok(()), "{home}, a line along its {name}");
            } else {
                assert_eq!(got, Err(home), "{home}, a line along its {name}");
            }
        }
    }
}

/// G7 review, should 7: every section of a table whose row is selected is
/// drawn at `list.header(SELECTED)`, kde-breeze's pressed fill (measured
/// 2026-12-15), not at rest.
#[gpui::test]
fn a_selected_columns_section_takes_the_selected_fill(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    let options = PartedOptions {
        selected_head: true,
        ..PartedOptions::default()
    };
    let (r, cx) = parted_window(cx, |_| {}, options);
    let fill = |s: WidgetState| stated_fill(&r.list.header(table_query(s)), "list.header");
    let (rest, selected) = (fill(WidgetState::NONE), fill(WidgetState::SELECTED));
    assert_ne!(rest, selected, "precondition: a selected section differs");
    for head in PARTED_HEADS {
        let b = whole_cell(bounds(cx, head));
        assert!(
            !filled_over(cx, b, selected).is_empty(),
            "{head}: not at list.header(SELECTED)"
        );
        let ours = cx.update(|window, _| {
            let at = b.center().scale(window.scale_factor());
            scene_quads(window)
                .into_iter()
                .filter(|q| {
                    q.bounds.contains(&at)
                        && q.bounds.size.width <= b.size.width.scale(window.scale_factor())
                })
                .filter_map(|q| q.background.as_solid())
                .collect::<Vec<_>>()
        });
        assert!(!ours.contains(&rest), "{head}: still at rest");
    }
}

/// G7 review, should 10: a sorting header cell held down takes
/// `list.header(PRESSED)`'s fill.
#[gpui::test]
fn a_pressed_header_cell_takes_the_pressed_fill(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    let (r, cx) = parted_window(cx, |_| {}, sorting(None, true));
    let pressed = stated_fill(
        &r.list.header(table_query(WidgetState::PRESSED)),
        "list.header(PRESSED)",
    );
    let rest = stated_fill(
        &r.list.header(table_query(WidgetState::NONE)),
        "list.header",
    );
    assert_ne!(rest, pressed, "precondition: the pressed fill differs");
    let head = whole_cell(bounds(cx, PARTED_HEADS[0]));
    cx.simulate_mouse_move(head.center(), None, Modifiers::default());
    cx.simulate_mouse_down(head.center(), gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    // Past `list.header`'s transition.
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(400));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    assert!(
        !filled_over(cx, head, pressed).is_empty(),
        "the held cell is not at list.header(PRESSED)"
    );
}

/// Review 20 of the gpui lane, M3: a hovered section's line and a selected
/// column's show over the section's own fill as KDE draws them there, light
/// #b2c5ce (kde-more.md K152). A pin of K152's composite: kde-breeze's
/// `list.header_separator` is one see-through colour at every state but
/// DISABLED, which the section already laid after its fill before it took
/// its line by its state; that it takes it so is
/// `each_sections_line_takes_its_own_states_separator`'s. Official GPUI
/// alone: on GPUI Fast 0.1.25 component's line at a resizable column's edge
/// lies over the separator in every table (limits.md, gpui's table header
/// on GPUI Fast; the README's limit), which
/// `in_a_table_layer_the_separator_lies_over_components_line` pins.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_sections_line_lies_over_its_own_fill(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    let hovering = sorting(None, true);
    let selecting = PartedOptions {
        selected_head: true,
        ..PartedOptions::default()
    };
    for (what, options, state) in [
        ("hovered", hovering, WidgetState::HOVER),
        ("selected", selecting, WidgetState::SELECTED),
    ] {
        let hover = state == WidgetState::HOVER;
        let (r, cx) = parted_window(cx, |_| {}, options);
        let fill = stated_fill(&r.list.header(table_query(state)), "list.header");
        let head = whole_cell(bounds(cx, PARTED_HEADS[0]));
        if hover {
            cx.simulate_mouse_move(head.center(), None, Modifiers::default());
            redraw(cx);
            // Past `list.header`'s transition.
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(400));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            redraw(cx);
        }
        let drawn = cx.update(|window, _| {
            let scale = window.scale_factor();
            let quads = scene_quads(window);
            let (edge, middle) = (head.right().scale(scale), head.center().y.scale(scale));
            let (at, line) = quads.iter().enumerate().rev().find(|(_, q)| {
                q.bounds.right() == edge
                    && q.bounds.size.height > q.bounds.size.width
                    && q.bounds.top() <= middle
                    && q.bounds.bottom() >= middle
            })?;
            let centre = line.bounds.center();
            let under = quads[..at]
                .iter()
                .rev()
                .find(|q| q.bounds.contains(&centre) && q.background.as_solid().is_some())?;
            Some((line.background.as_solid()?, under.background.as_solid()?))
        });
        let Some((line, under)) = drawn else {
            panic!("{what}: no section line over a fill: {drawn:?}");
        };
        assert_eq!(under, fill, "{what}: the fill under the line");
        assert_eq!(
            format!("#{:06x}", super::laid_over(line, under)),
            "#b2c5ce",
            "{what}: the line over the fill"
        );
    }
}

/// Review 21 of the gpui lane, M1: a section's line is
/// `list.header_separator` at the look the section's frame shows, at rest,
/// hovered or pressed, and at `SELECTED` in a selected column's section.
/// kde-breeze states one colour at all four, so the theme is patched to
/// state an opaque red hovered, green pressed and blue selected. Official
/// GPUI alone, as [`a_sections_line_lies_over_its_own_fill`] is: the test
/// reads the last line drawn at the section's edge, on GPUI Fast 0.1.25
/// component's.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn each_sections_line_takes_its_own_states_separator(cx: &mut TestAppContext) {
    use native_theme::{Color, ListRule, Paint, PartPatch, ThemePatch, WidgetState};
    let (red, green, blue) = (
        Color::rgb(1.0, 0.0, 0.0),
        Color::rgb(0.0, 1.0, 0.0),
        Color::rgb(0.0, 0.0, 1.0),
    );
    let patch = |r: &mut native_theme::ResolvedTheme| {
        for (state, colour) in [
            (WidgetState::HOVER, red),
            (WidgetState::PRESSED, green),
            (WidgetState::SELECTED, blue),
        ] {
            r.apply_patch(
                &ThemePatch::new().list(
                    ListRule::new()
                        .states(state)
                        .header_separator(PartPatch::new().fill(Paint::Solid(colour))),
                ),
            );
        }
    };
    let selecting = PartedOptions {
        selected_head: true,
        ..PartedOptions::default()
    };
    for (what, options, pointer, want) in [
        ("at rest", sorting(None, true), None, None),
        ("hovered", sorting(None, true), Some(false), Some(red)),
        ("pressed", sorting(None, true), Some(true), Some(green)),
        ("selected", selecting, None, Some(blue)),
    ] {
        let (r, cx) = parted_window(cx, patch, options);
        let want = match want {
            Some(colour) => crate::hsla(colour),
            None => stated_fill(
                &r.list.header_separator(table_query(WidgetState::NONE)),
                "list.header_separator",
            ),
        };
        let head = whole_cell(bounds(cx, PARTED_HEADS[0]));
        if let Some(press) = pointer {
            cx.simulate_mouse_move(head.center(), None, Modifiers::default());
            if press {
                cx.simulate_mouse_down(
                    head.center(),
                    gpui::MouseButton::Left,
                    Modifiers::default(),
                );
            }
            redraw(cx);
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(400));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            redraw(cx);
        } else {
            // A test window holds its pointer at (0, 0) (gpui 0.3.0
            // src/platform/test/window.rs, `mouse_position`): the fades
            // settled.
            super::fades::off(cx);
        }
        let line = cx.update(|window, _| {
            let scale = window.scale_factor();
            let (edge, middle) = (head.right().scale(scale), head.center().y.scale(scale));
            scene_quads(window)
                .into_iter()
                .rev()
                .find(|q| {
                    q.bounds.right() == edge
                        && q.bounds.size.height > q.bounds.size.width
                        && q.bounds.top() <= middle
                        && q.bounds.bottom() >= middle
                })
                .and_then(|q| q.background.as_solid())
        });
        assert_eq!(line, Some(want), "{what}: the section's line");
    }
}

/// G7 review, should 5's trial: inside a [`TableLayer`] a header cell's
/// separator is drawn after component's 1 px line at a resizable column's
/// edge (`TableState::render_resize_handle`), which it then hides; outside
/// one, before it. gpui draws boxes by their order and, within one order,
/// as they stand in the scene (`Scene::finish`, a stable sort), which the
/// place `scene_read::scene_place` reads gives: a nested layer's boxes go
/// into the scene after its parent layer's (`Scene::pop_layer`). Two boxes'
/// orders and places are compared only within one scene, which the test
/// asserts: GPUI Fast draws a rounded clip's content, a bordered table's, in
/// a scene of its own (round 37f), where both lines lie (round 37g).
///
/// On GPUI Fast 0.1.25 in no table: component's line comes after the
/// separator, at a later order in a bordered table's clip scene and in a
/// borderless table outside a [`TableLayer`], and at one order and a later
/// place in a borderless one inside it (with gpui-component 1.0.0
/// and GPUI Fast 0.1.23 a table without component's border still held it).
/// Three ways round were tried and failed (limits.md, gpui's table header on
/// GPUI Fast): the separators painted after the table's child in a nested
/// layer, and in a sibling layer after the table's, each doubled every
/// separator and left it under the line; drawn deferred, clipped to the
/// header's content mask by hand, the separator lies over the line but also
/// over what the window paints after the table
/// ([`a_box_painted_after_the_table_lies_over_its_separators`]). The README's
/// limit says so, and this test turns red when that changes.
#[gpui::test]
fn in_a_table_layer_the_separator_lies_over_components_line(cx: &mut TestAppContext) {
    for (layered, borderless) in [(false, false), (false, true), (true, false), (true, true)] {
        let options = PartedOptions {
            borderless,
            ..PartedOptions::default()
        };
        let (r, cx) = parted_window_in(cx, |_| {}, options, layered);
        let separator = stated_fill(
            &r.list
                .header_separator(table_query(native_theme::WidgetState::NONE)),
            "list.header_separator",
        );
        let hairline = cx.update(|_, cx| cx.theme().table_row_border);
        assert_ne!(
            separator, hairline,
            "precondition: the separator and component's line differ"
        );
        let head = whole_cell(bounds(cx, PARTED_HEADS[0]));
        // Where each line is drawn: the scene that holds it, its order, then
        // its place in that scene.
        let drawn = cx.update(|window, _| {
            let scale = window.scale_factor();
            let (edge, middle) = (head.right().scale(scale), head.center().y.scale(scale));
            let at = |colour: Hsla| {
                scene_read::scene_place(window, &|q: &gpui::Quad| {
                    q.background.as_solid() == Some(colour)
                        && q.bounds.right() == edge
                        && q.bounds.top() <= middle
                        && q.bounds.bottom() >= middle
                })
            };
            (at(separator), at(hairline))
        });
        let (
            Some((our_scene, our_order, our_place)),
            Some((their_scene, their_order, their_place)),
        ) = drawn.clone()
        else {
            panic!(
                "layered {layered}, borderless {borderless}: the separator and component's line: {drawn:?}"
            );
        };
        let (ours, theirs) = ((our_order, our_place), (their_order, their_place));
        assert_eq!(
            our_scene, their_scene,
            "layered {layered}, borderless {borderless}: the separator and component's line in one scene, their orders and places comparable"
        );
        assert_eq!(
            ours > theirs,
            layered && cfg!(not(feature = "gpui-fast")),
            "layered {layered}, borderless {borderless}: the separator at {ours:?} and component's line at {theirs:?}"
        );
    }
}

/// A box painted after a table over its header, as a sheet or a bar
/// floating over the table is, lies above the header's separators, with and
/// without a [`TableLayer`] and component's border, on both engines: drawn
/// at a later place (`scene_read::painted_place`). On GPUI Fast a bordered
/// table's content is drawn in the scene of the rounded clip component's
/// border makes, so the separator's place there is the clip group's in the
/// window's scene; the separator's own order, 3, is the group's, not
/// comparable with the box's 2 in the window's scene (round 37f).
#[gpui::test]
fn a_box_painted_after_the_table_lies_over_its_separators(cx: &mut TestAppContext) {
    let mut under = Vec::new();
    for (layered, borderless) in [(false, false), (false, true), (true, false), (true, true)] {
        let options = PartedOptions {
            borderless,
            covered: true,
            ..PartedOptions::default()
        };
        let (r, cx) = parted_window_in(cx, |_| {}, options, layered);
        let separator = stated_fill(
            &r.list
                .header_separator(table_query(native_theme::WidgetState::NONE)),
            "list.header_separator",
        );
        let head = whole_cell(bounds(cx, PARTED_HEADS[0]));
        let cover = bounds(cx, COVER);
        let drawn = cx.update(|window, _| {
            let scale = window.scale_factor();
            let (edge, middle) = (head.right().scale(scale), head.center().y.scale(scale));
            let line = scene_read::painted_place(window, &|q: &gpui::Quad| {
                q.background.as_solid() == Some(separator)
                    && q.bounds.right() == edge
                    && q.bounds.top() <= middle
                    && q.bounds.bottom() >= middle
            });
            let box_bounds = cover.scale(scale);
            let over = scene_read::painted_place(window, &|q: &gpui::Quad| q.bounds == box_bounds);
            (line, over)
        });
        let (Some(line), Some(over)) = drawn else {
            panic!("borderless {borderless}: the separator and the box: {drawn:?}");
        };
        assert_eq!(
            line.1,
            u8::from(cfg!(feature = "gpui-fast") && !borderless),
            "layered {layered}, borderless {borderless}: the separator in a clip group"
        );
        if over < line {
            under.push((layered, borderless, over, line));
        }
    }
    assert!(
        under.is_empty(),
        "(layered, borderless, the box, the separator) with the box under: {under:?}"
    );
}

/// Inside a [`TableLayer`] what a header cell holds is drawn after the
/// cell's fill, which lies in a layer of its own. gpui draws a later
/// layer's shapes above an earlier one's, so a filled box (as a badge or an
/// icon's) painted in place would lie under the fill. A line of text is a
/// layer itself (gpui `text_system/line.rs`, `paint_line`) and cannot show
/// this, so the header holds a box.
#[gpui::test]
fn in_a_table_layer_a_box_in_the_header_lies_over_its_fill(cx: &mut TestAppContext) {
    let options = PartedOptions {
        boxed_head: true,
        ..sorting(None, false)
    };
    let (r, cx) = parted_window(cx, |_| {}, options);
    let rest = stated_fill(
        &r.list.header(table_query(native_theme::WidgetState::NONE)),
        "list.header",
    );
    let head = whole_cell(bounds(cx, PARTED_HEADS[0]));
    let quads = quads_within(cx, head);
    // Two layers of quads alone may share an order on official GPUI, where
    // the quads are then drawn as they are read (`scene_read::scene_quads`).
    let order = |fill: Hsla| {
        quads
            .iter()
            .enumerate()
            .find(|(_, q)| q.background.as_solid() == Some(fill))
            .map(|(at, q)| (q.order, if cfg!(feature = "gpui-fast") { 0 } else { at }))
    };
    let (fill, boxed) = (order(rest), order(gpui::red()));
    assert!(
        fill.is_some() && boxed.is_some(),
        "no header fill and box drawn: {fill:?} {boxed:?}"
    );
    assert!(
        boxed > fill,
        "the box {boxed:?} is drawn under the header's fill {fill:?}"
    );
}

/// G7 review, should 9: with the header row given a height and no column
/// paddings, component lays the header cell's content with no padding above
/// and below (`py_0`), and the header's fill fills the row's height and no
/// more; with a column's own paddings, the fill reaches the cell's edges, its
/// separator the next cell's left edge, past the room component leaves for
/// its sort icon (`offset_pr`).
#[gpui::test]
fn the_header_fills_its_cell_whatever_its_padding(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    let height = px(20.);
    let paddings = gpui::Edges {
        top: px(2.),
        right: px(3.),
        bottom: px(2.),
        left: px(5.),
    };
    let cases = [
        PartedOptions {
            header_row_height: Some(height),
            ..PartedOptions::default()
        },
        PartedOptions {
            paddings: Some(paddings),
            ..PartedOptions::default()
        },
    ];
    for options in cases {
        let row_height = options.header_row_height;
        let (r, cx) = parted_window(cx, |_| {}, options);
        let rest = stated_fill(
            &r.list.header(table_query(WidgetState::NONE)),
            "list.header",
        );
        let separator = stated_fill(
            &r.list.header_separator(table_query(WidgetState::NONE)),
            "list.header_separator",
        );
        let scale = cx.update(|window, _| window.scale_factor());
        let [first, second] = PARTED_HEADS.map(|head| bounds(cx, head));
        // The cell's own fill: the widest under its content narrower than two
        // columns, as component fills the whole header row too.
        let widest = |cx: &mut VisualTestContext, b: Bounds<Pixels>| {
            filled_over(cx, b, rest)
                .into_iter()
                .filter(|q| q.bounds.size.width < px(240.).scale(scale))
                .max_by(|a, b| a.bounds.size.width.0.total_cmp(&b.bounds.size.width.0))
        };
        let (Some(one), Some(two)) = (widest(cx, first), widest(cx, second)) else {
            panic!("{row_height:?}: no header fill");
        };
        assert_eq!(
            one.bounds.size.width,
            px(120.).scale(scale),
            "{row_height:?}: the fill spans the column"
        );
        assert_eq!(
            one.bounds.right(),
            two.bounds.left(),
            "{row_height:?}: the fill ends where the next cell begins"
        );
        let line = lines_ending_at(cx, first, one.bounds.right(), separator);
        let Some(line) = line.first() else {
            panic!("{row_height:?}: the separator does not reach the cell's edge");
        };
        if row_height.is_some() {
            // The separator runs the height of what the cell paints.
            assert_eq!(
                (line.bounds.top(), line.bounds.bottom()),
                (first.top().scale(scale), first.bottom().scale(scale)),
                "the header reaches out neither above nor below the cell's content"
            );
        }
    }
}

/// G7 review, should 10 and unfocused selection: a row of
/// [`TableParts::row`] under kde-breeze light. Unselected, the cell under
/// the pointer alone filled and outlined in `list.highlight(HOVER)`'s fill
/// and line (kde-more.md K217, K275 (1)); selected, filled
/// `list.highlight(SELECTED)`, the cell under the pointer filled and
/// outlined at `SELECTED|HOVER`; in a view without the focus, filled at
/// `SELECTED|UNFOCUSED_VIEW`.
#[gpui::test]
fn a_table_row_draws_each_state(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let fill = |s: WidgetState| stated_fill(&r.list.highlight(table_query(s)), "list.highlight");
    let edge = |s: WidgetState| {
        let edge = crate::state_stroke_color_of(&r.list.highlight(table_query(s)));
        let Some(edge) = edge else {
            panic!("kde-breeze states the highlight's line at {s:?}");
        };
        edge
    };
    let focused = fill(WidgetState::SELECTED);
    let unfocused = fill(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW);
    assert_ne!(
        focused, unfocused,
        "precondition: an unfocused selection differs"
    );
    let lit = fill(WidgetState::SELECTED | WidgetState::HOVER);
    assert_ne!(lit, focused, "precondition: a hovered selection differs");
    let outlined = |cx: &mut VisualTestContext, cell: Bounds<Pixels>, colour: Hsla| {
        cx.update(|window, _| {
            let middle = cell.center().scale(window.scale_factor());
            scene_quads(window).iter().any(|q| {
                q.border_color == colour && q.border_widths.top.0 > 0. && q.bounds.contains(&middle)
            })
        })
    };
    for view_focused in [true, false] {
        let options = PartedOptions {
            selected_row: Some(1),
            focused: view_focused,
            ..PartedOptions::default()
        };
        let (_, cx) = parted_window(cx, |_| {}, options);
        let [zero, one] = [PARTED_CELLS[0][0], PARTED_CELLS[1][0]].map(|c| bounds(cx, c));
        let want = if view_focused { focused } else { unfocused };
        assert!(
            !filled_over(cx, one, want).is_empty(),
            "focused {view_focused}: the selected row's fill"
        );
        if !view_focused {
            continue;
        }
        let rest_edge = edge(WidgetState::HOVER);
        assert!(!outlined(cx, zero, rest_edge), "a row at rest is outlined");
        cx.simulate_mouse_move(zero.center(), None, Modifiers::default());
        redraw(cx);
        assert!(
            outlined(cx, zero, rest_edge),
            "the hovered cell is not outlined in list.highlight(HOVER)'s line"
        );
        let beside = bounds(cx, PARTED_CELLS[0][1]);
        assert!(
            !outlined(cx, beside, rest_edge),
            "the cell beside the hovered one is outlined: the hover is the cell's (K217, K275)"
        );
        cx.simulate_mouse_move(one.center(), None, Modifiers::default());
        redraw(cx);
        assert!(
            !filled_over(cx, one, lit).is_empty(),
            "the hovered selected cell's fill"
        );
        assert!(
            outlined(cx, one, edge(WidgetState::SELECTED | WidgetState::HOVER)),
            "the hovered selected cell's line"
        );
        let beside = bounds(cx, PARTED_CELLS[1][1]);
        assert!(
            filled_over(cx, beside, lit).is_empty(),
            "the selected cell beside the hovered one is lit"
        );
    }
}

/// kde-more.md K217, K449 (measured): kde-breeze states the hovered cell's
/// line as Breeze's pen of 1 on the cell's edge (inset 0) cut by the
/// cell's device-pixel box (`PartStyle::clip`), which leaves its inner
/// half, over the fill: #8fd0f2 at scale 1, where half the line's alpha
/// falls on the whole pixel, #58b9ec at scale 2, its one device pixel, and
/// K217's scale row's #9bd5f3 at 0.75 and #a9dbf5 at 0.5 (light), the
/// pixels core's `a_table_cell_laid_under_its_clip_shows_the_measured_edge_pixels`
/// lays. The fill, #c4e6f8, covers the hovered cell alone; the cell beside
/// it keeps the view's white ground (K275 (1): the table's hover is the
/// cell's).
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_hovered_cells_line_is_half_the_pen(cx: &mut TestAppContext) {
    use super::scroll_bars::{composited, near};
    let options = PartedOptions {
        focused: true,
        borderless: true,
        ..PartedOptions::default()
    };
    let (r, cx) = parted_window(cx, |_| {}, options);
    let cell = r
        .list
        .highlight(table_query(native_theme::WidgetState::HOVER));
    assert_eq!(
        (crate::stroke_width_of(&cell), cell.stroke_inset, cell.clip),
        (
            Some(1.0),
            Some(0.0),
            Some(native_theme::PartClip::DevicePixelBox)
        ),
        "precondition: kde-breeze states the whole pen on the edge, cut by the cell's box"
    );
    for (scale, want) in [
        (1.0_f32, 0x8fd0f2),
        (2.0, 0x58b9ec),
        (0.75, 0x9bd5f3),
        (0.5, 0xa9dbf5),
    ] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let cell = bounds(cx, PARTED_CELLS[0][0]);
        cx.simulate_mouse_move(cell.center(), None, Modifiers::default());
        redraw(cx);
        let y = (f32::from(cell.center().y) * scale).floor() + 0.5;
        let x = (f32::from(bounds(cx, TABLE).left()) * scale).round() + 0.5;
        let got = composited(cx, x, y, gpui::white());
        assert!(near(got, want), "scale {scale}: {got:02x?}");
        // In each cell's padding, clear of its text and its lines.
        let inside = |cell: Bounds<Pixels>| {
            let x = (f32::from(whole_cell(cell).left()) + 3.0) * scale;
            x.floor() + 0.5
        };
        let hovered = composited(cx, inside(cell), y, gpui::white());
        assert!(near(hovered, 0xc4e6f8), "scale {scale}: {hovered:02x?}");
        let beside = bounds(cx, PARTED_CELLS[0][1]);
        let ground = composited(cx, inside(beside), y, gpui::white());
        assert!(
            near(ground, 0xffffff),
            "scale {scale}: the cell beside {ground:02x?}"
        );
    }
}

/// kde-more.md K310 (measured): at scale 2 in a table without the focus the
/// hovered cell alone is filled, #ecf5fb light and #16232b dark, its line
/// one device pixel on the cell's edge, #cae4f6 and #1a3b4d.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn an_unfocused_tables_hovered_cell_is_breezes_at_scale_two(base: &mut TestAppContext) {
    use super::scroll_bars::{composited, near};
    for (ctx, line, fill) in [
        (ThemeContext::light(), 0xcae4f6, 0xecf5fb),
        (ThemeContext::dark(), 0x1a3b4d, 0x16232b),
    ] {
        let what = format!("{:?}", ctx.scheme);
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let Ok(Some(ground)) = crate::fill_of(
            &r.list.container(native_theme::WidgetState::NONE),
            "list.container",
        ) else {
            panic!("kde-breeze states the view's fill");
        };
        let options = PartedOptions {
            focused: false,
            borderless: true,
            ..PartedOptions::default()
        };
        let mut app = base.clone();
        let (_, cx) = parted_window(&mut app, |theme| *theme = r, options);
        cx.simulate_scale_factor_change(2.0);
        redraw(cx);
        let cell = bounds(cx, PARTED_CELLS[0][0]);
        cx.simulate_mouse_move(cell.center(), None, Modifiers::default());
        redraw(cx);
        let y = (f32::from(cell.center().y) * 2.0).floor() + 0.5;
        let x = (f32::from(bounds(cx, TABLE).left()) * 2.0).round() + 0.5;
        let got = composited(cx, x, y, ground);
        assert!(near(got, line), "{what}: the line {got:02x?}");
        let inside = (f32::from(whole_cell(cell).left()) + 3.0) * 2.0;
        let hovered = composited(cx, inside.floor() + 0.5, y, ground);
        assert!(near(hovered, fill), "{what}: the fill {hovered:02x?}");
    }
}

/// Below scale 1 the hovered cell is KDE's one antialiased rectangle (probe
/// G8, K449; K217): Highlight #3daee9 filled at 0.3 and its pen at 0.8 by
/// model T, cut by the cell's device clip. gpui lays the cell's edge on a
/// device pixel, where the pixel inside the edge holds the whole fill and
/// half the pen's device-wide box, s / 2 × 0.8: 0.36, 0.32, 0.30, 0.28, 0.24
/// and 0.20 at 0.9, 0.8, 0.75, 0.7, 0.6 and 0.5, the pen's alpha KDE's pixels
/// give at a whole place. Over white, within two steps. Official GPUI only,
/// whose scene is in paint order.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn below_scale_one_a_hovered_cells_edge_is_kdes_half_pen(cx: &mut TestAppContext) {
    use super::scroll_bars::{composited, near};
    let options = PartedOptions {
        focused: true,
        borderless: true,
        ..PartedOptions::default()
    };
    let (_, cx) = parted_window(cx, |_| {}, options);
    let highlight = [0x3d_u8, 0xae, 0xe9].map(f32::from);
    for (scale, pen) in [
        (0.9_f32, 0.36_f32),
        (0.8, 0.32),
        (0.75, 0.30),
        (0.7, 0.28),
        (0.6, 0.24),
        (0.5, 0.20),
    ] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let cell = bounds(cx, PARTED_CELLS[0][0]);
        cx.simulate_mouse_move(cell.center(), None, Modifiers::default());
        redraw(cx);
        let left = (f32::from(bounds(cx, TABLE).left()) * scale).round();
        let y = (f32::from(cell.center().y) * scale).floor() + 0.5;
        let over = 1.0 - (1.0 - 0.3) * (1.0 - pen);
        let want = highlight
            .map(|h| (255.0 + (h - 255.0) * over).round() as u32)
            .into_iter()
            .fold(0, |rgb, c| rgb << 8 | c);
        let got = composited(cx, left + 0.5, y, gpui::white());
        assert!(near(got, want), "scale {scale}: {got:02x?}, not {want:06x}");
    }
}

/// K248: a section that holds a selected cell is titled in bold, as
/// kde-breeze states `list.header_label(SELECTED)`; one that holds none in
/// the weight at rest. GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_selected_columns_title_is_bold(base: &mut TestAppContext) {
    use native_theme::WidgetState;
    let bold = |r: &native_theme::ResolvedTheme, state: WidgetState| {
        r.list.header_label(table_query(state)).weight >= 700
    };
    for selected in [true, false] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        );
        let options = PartedOptions {
            selected_head: selected,
            ..PartedOptions::default()
        };
        let (r, cx) = parted_window(&mut app, |_| {}, options);
        assert!(
            bold(&r, WidgetState::SELECTED) && !bold(&r, WidgetState::NONE),
            "precondition: kde-breeze's selected title is bold, the title at rest not (K248)"
        );
        for head in PARTED_HEADS {
            let b = bounds(cx, head);
            let glyphs = cx.update(|window, _| {
                let area = b.scale(window.scale_factor());
                scene_read::scene_glyphs(window)
                    .into_iter()
                    .filter(|(g, c)| area.contains(&g.center()) && c.a > 0.0)
                    .map(|(g, _)| g.size.height > g.size.width)
                    .collect::<Vec<_>>()
            });
            assert!(!glyphs.is_empty(), "{head} has a title");
            assert!(
                glyphs.iter().all(|&b| b == selected),
                "{head}, selected {selected}: bold {glyphs:?}"
            );
        }
    }
}

/// K248 on either engine: a section that holds a selected cell lays its
/// title in `list.header_label(SELECTED)`'s weight, bold under kde-breeze;
/// one that holds none in the weight at rest.
#[gpui::test]
fn a_selected_columns_title_is_laid_bold(cx: &mut TestAppContext) {
    use native_theme::WidgetState;
    for selected in [true, false] {
        let seen: Rc<RefCell<Vec<gpui::FontWeight>>> = Rc::default();
        let options = PartedOptions {
            selected_head: selected,
            head_weights: Some(seen.clone()),
            ..PartedOptions::default()
        };
        let mut app = cx.clone();
        let (r, cx) = parted_window(&mut app, |_| {}, options);
        let weight = |state: WidgetState| {
            gpui::FontWeight(f32::from(r.list.header_label(table_query(state)).weight))
        };
        let (bold, rest) = (weight(WidgetState::SELECTED), weight(WidgetState::NONE));
        assert!(
            bold.0 >= 700.0 && rest.0 < 700.0,
            "precondition: kde-breeze's selected title is bold, the title at rest not (K248)"
        );
        seen.borrow_mut().clear();
        redraw(cx);
        let laid = seen.borrow().clone();
        let want = if selected { bold } else { rest };
        assert!(
            laid.len() >= PARTED_HEADS.len() && laid.iter().all(|w| *w == want),
            "selected {selected}: {laid:?}, not {want:?}"
        );
    }
}

/// `list.header_align` places a title whatever element it is given as, a
/// text, a box as wide as it or one as wide as the section: in the middle
/// under kde-breeze (kde-more.md K170), at either end where the theme says
/// so, and at the start under material-3, which states none, the right edge
/// right to left.
#[gpui::test]
fn a_title_given_as_any_element_follows_the_alignment(cx: &mut TestAppContext) {
    use gpui_base::LayoutDirection;
    use native_theme::TitleAlign;
    const WIDE: f32 = 200.;
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let material = preset_resolved(Preset::Material3, &ThemeContext::light());
    assert_eq!(kde.list.header_align, Some(TitleAlign::Center), "K170");
    assert_eq!(material.list.header_align, None, "precondition");
    let aligned = |align| {
        let mut r = kde.clone();
        r.list.header_align = Some(align);
        r
    };
    type Title = fn() -> AnyElement;
    let titles: [(&str, Title); 3] = [
        ("a text's box", || div().child("Name").into_any_element()),
        ("a full box", || {
            div().w_full().child("Name").into_any_element()
        }),
        ("a truncated full box", || {
            let title = div().w_full().min_w_0().truncate();
            title.child("Name").into_any_element()
        }),
    ];
    for (r, direction, share) in [
        (kde.clone(), LayoutDirection::Ltr, 0.5),
        (aligned(TitleAlign::Start), LayoutDirection::Ltr, 0.),
        (aligned(TitleAlign::End), LayoutDirection::Ltr, 1.),
        (material.clone(), LayoutDirection::Ltr, 0.),
        (material, LayoutDirection::Rtl, 1.),
    ] {
        cx.update(|cx| direction.set_global(cx));
        let parts = match TableParts::new(&r, gpui_component::Size::default()) {
            Ok(parts) => parts,
            Err(e) => panic!("the table maps: {e:?}"),
        };
        for (what, title) in titles {
            let parts = parts.clone();
            let mut app = cx.clone();
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(move |_, _| {
                    let head = parts.head_cell(0, title());
                    let cell = div().w(px(WIDE)).h(px(30.)).underline().child(head);
                    div().size_full().child(cell).into_any_element()
                }),
            );
            redraw(cx);
            let (left, width) = cx.update(|window, _| {
                let scale = window.scale_factor();
                let lines = scene_read::scene_underlines(window);
                let [line] = lines.as_slice() else {
                    panic!("{what}: one title, not {}", lines.len());
                };
                let logical = |v: gpui::ScaledPixels| v.0 / scale;
                (logical(line.bounds.left()), logical(line.bounds.size.width))
            });
            let want = (WIDE - width) * share;
            let align = r.list.header_align;
            assert!(
                width < WIDE && (left - want).abs() <= 1.,
                "{what} at {align:?}: the title from {left}, want {want}, {width} wide"
            );
        }
    }
}

/// G7 review, should 10: a selected row's cells are lettered
/// `list.item_label(SELECTED)`; the others keep the text colour the table
/// gives them. GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_selected_rows_cells_take_the_selected_text(base: &mut TestAppContext) {
    use native_theme::WidgetState;
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(scene_read::PaintedGlyphs),
    );
    let options = PartedOptions {
        selected_row: Some(1),
        focused: true,
        ..PartedOptions::default()
    };
    let (r, cx) = parted_window(&mut app, |_| {}, options);
    let chosen = crate::text_color_of(&r.list.item_label(table_query(WidgetState::SELECTED)));
    let Some(chosen) = chosen else {
        panic!("kde-breeze states the selected row's text colour");
    };
    let glyphs = |cx: &mut VisualTestContext, cell: Bounds<Pixels>| -> Vec<Hsla> {
        cx.update(|window, _| {
            let b = cell.scale(window.scale_factor());
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(g, _)| b.contains(&g.center()))
                .map(|(_, c)| c)
                .collect()
        })
    };
    let (one, zero) = (
        bounds(cx, PARTED_CELLS[1][0]),
        bounds(cx, PARTED_CELLS[0][0]),
    );
    let picked = glyphs(cx, one);
    assert!(
        !picked.is_empty() && picked.iter().all(|&c| c == chosen),
        "the selected row in {chosen:?}: {picked:?}"
    );
    let other = glyphs(cx, zero);
    assert!(
        !other.is_empty() && other.iter().all(|&c| c != chosen),
        "a row not selected in the selected text's colour: {other:?}"
    );
}

/// A striped table of one column and six rows, the row `selected` drawn
/// selected.
struct Striped {
    parts: TableParts,
    selected: Option<usize>,
}

impl TableDelegate for Striped {
    fn columns_count(&self, _: &App) -> usize {
        1
    }

    fn rows_count(&self, _: &App) -> usize {
        6
    }

    fn column(&self, _: usize, _: &App) -> Column {
        Column::new("c", "").width(px(120.))
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> gpui::Stateful<gpui::Div> {
        let selected = self.selected == Some(row_ix);
        self.parts.row(row_ix, div().id(("row", row_ix)), selected)
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        _: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        self.parts.cell("", self.selected == Some(row_ix))
    }
}

/// K508 (probe Q6), grid off: the device row that holds the edge between two
/// alternating rows is wholly one row's colour at 0.75 and 0.6, never a
/// blend. gpui lays each row's box on whole device pixels, its height too
/// (limits, 'gpui, every widget below scale 1'), also where the table is
/// scrolled by part of a pixel, so a stripe's edges lie between two device
/// rows and none holds two rows' colours: the stripe is drawn as a box of
/// whole device rows. At 0.6 a row 30 high is 18 device rows, and the
/// stripe lies on the rows Qt fills (`native_theme::qt_aliased_rect`); at
/// 0.75 gpui lays it 22 high where Qt's rows are 22.5 on average, so the
/// second row's stripe lies on 44 to 65 where Qt's lies on 45 to 67
/// (recorded here; that row's). The two differ by what gpui's rows and
/// header round away above that row, the header's own rounding with them,
/// not by one row's height.
#[gpui::test]
fn below_scale_one_each_device_row_is_one_rows_colour(base: &mut TestAppContext) {
    use gpui_component::Sizable as _;
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.list.grid_shown = Some(false);
    let query = native_theme::ListQuery::new(native_theme::WidgetState::NONE).alternate(true);
    let Ok(Some(stripe)) = crate::fill_of(&r.list.row(query), "list.row") else {
        panic!("kde-breeze states the alternate row's fill");
    };
    // (scale, the second row's device rows as gpui lays them).
    for (scale, laid) in [(0.75_f32, [44.0_f32, 66.0]), (0.6, [36.0, 54.0])] {
        let parts = TableParts::new(&r, gpui_component::Size::Small)
            .expect("the parts map")
            .striped(true);
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |window, cx| {
                let parts = parts.clone();
                let state = window.use_keyed_state("striped", cx, |window, cx| {
                    TableState::new(
                        Striped {
                            parts,
                            selected: None,
                        },
                        window,
                        cx,
                    )
                });
                div()
                    .w(px(150.))
                    .h(px(115.))
                    .flex()
                    .flex_col()
                    .child(
                        DataTable::new(&state)
                            .bordered(false)
                            .stripe(true)
                            .with_size(gpui_component::Size::Small)
                            .into_any_element(),
                    )
                    .into_any_element()
            }),
        );
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        // The device rows of each stripe drawn.
        let stripes = |cx: &mut VisualTestContext| -> Vec<[f32; 2]> {
            cx.update(|window, _| scene_read::scene_quads(window))
                .iter()
                .filter(|q| q.background.as_solid() == Some(stripe))
                .map(|q| [q.bounds.top().0, q.bounds.bottom().0])
                .collect()
        };
        assert_eq!(stripes(cx), [laid], "at {scale}");
        // Qt's rows of the second row, 60 to 90 below the table's top.
        let qt = native_theme::qt_aliased_rect(
            f64::from(scale),
            [0.0, f64::from(scale) * 60.0],
            [150.0, 30.0],
            false,
            None,
            Some([200, 200]),
        )
        .and_then(|painted| painted.fill)
        .map(|fill| [fill.top as f32, fill.bottom as f32 + 1.0]);
        let want = if scale == 0.75 { [45.0, 68.0] } else { laid };
        assert_eq!(qt, Some(want), "Qt's at {scale}");
        // Scrolled by part of a device pixel.
        let at = point(px(40.), px(60.));
        cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-1.))),
            ..Default::default()
        });
        redraw(cx);
        cx.simulate_mouse_move(point(px(140.), px(200.)), None, gpui::Modifiers::default());
        redraw(cx);
        let scrolled = stripes(cx);
        assert!(
            !scrolled.is_empty()
                && scrolled != [laid]
                && scrolled.iter().flatten().all(|edge| edge.fract() == 0.0),
            "scrolled at {scale}: {scrolled:?}"
        );
    }
}

/// K747 to K752 (probe Q32): KDE's device row that holds a selected
/// alternate row's edge takes kde-breeze's `list.selected_edge_fill` where
/// the selected row covers more than half of it. In gpui no device row holds
/// a row's edge: gpui lays a selected odd row's box, and its neighbours', on
/// whole device rows at every scale Q32 read, at rest and scrolled by part
/// of a device pixel (limits, 'gpui lays each length on a device pixel'),
/// so every edge's cover is 0 or 1, for which `selected_edge_fill` states
/// nothing, and the highlight's fill is the whole row's.
#[gpui::test]
fn no_device_row_holds_a_selected_rows_edge(base: &mut TestAppContext) {
    use gpui_component::Sizable as _;
    use native_theme::{ListKind, ListQuery, ListVariant, WidgetState};
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.list.grid_shown = Some(false);
    let tints: Vec<Hsla> = r
        .list
        .selected_edge_fills
        .iter()
        .flat_map(|fills| fills.iter())
        .flat_map(|fill| [crate::hsla(fill.focused), crate::hsla(fill.unfocused)])
        .collect();
    assert!(!tints.is_empty(), "kde-breeze states Q32's tints");
    let query = ListQuery::new(WidgetState::SELECTED).variant(ListKind {
        variant: ListVariant::Table,
        alternate: false,
    });
    let Ok(Some(fill)) = crate::fill_of(&r.list.highlight(query), "list.highlight") else {
        panic!("kde-breeze states the selection's fill");
    };
    // A tint that is the fill itself is no tint: kde-breeze's states the
    // fill as an edge's colour too (K998).
    let tints: Vec<Hsla> = tints.into_iter().filter(|tint| *tint != fill).collect();
    for scale in [0.9_f32, 0.8, 0.75, 0.7, 0.6, 1.25, 1.5] {
        for alternate in [false, true] {
            let row = ListQuery::new(WidgetState::SELECTED).variant(ListKind {
                variant: ListVariant::Table,
                alternate,
            });
            for edge in [native_theme::RowEdge::Top, native_theme::RowEdge::Bottom] {
                for cover in [0.0_f32, 1.0] {
                    assert_eq!(
                        r.list.selected_edge_fill(row, scale, edge, cover),
                        None,
                        "{scale}, {edge:?}, alternate {alternate}: cover {cover} states a tint"
                    );
                }
            }
        }
        let parts = TableParts::new(&r, gpui_component::Size::Small)
            .expect("the parts map")
            .striped(true);
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |window, cx| {
                let parts = parts.clone();
                let state = window.use_keyed_state("striped", cx, |window, cx| {
                    TableState::new(
                        Striped {
                            parts,
                            selected: Some(1),
                        },
                        window,
                        cx,
                    )
                });
                div()
                    .pt(px(1.))
                    .w(px(150.))
                    .h(px(115.))
                    .flex()
                    .flex_col()
                    .child(
                        DataTable::new(&state)
                            .bordered(false)
                            .stripe(true)
                            .with_size(gpui_component::Size::Small)
                            .into_any_element(),
                    )
                    .into_any_element()
            }),
        );
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let drawn = |cx: &mut VisualTestContext| -> (Vec<[f32; 2]>, usize) {
            let quads = cx.update(|window, _| scene_read::scene_quads(window));
            let fills = quads
                .iter()
                .filter(|q| q.background.as_solid() == Some(fill))
                .map(|q| [q.bounds.top().0, q.bounds.bottom().0])
                .collect();
            let tinted = quads
                .iter()
                .filter(|q| q.background.as_solid().is_some_and(|c| tints.contains(&c)))
                .count();
            (fills, tinted)
        };
        let whole = |rows: &[[f32; 2]]| {
            !rows.is_empty() && rows.iter().flatten().all(|edge| edge.fract() == 0.0)
        };
        let (rest, tinted) = drawn(cx);
        assert!(
            whole(&rest) && tinted == 0,
            "at {scale}: {rest:?}, {tinted} tinted"
        );
        let at = point(px(40.), px(60.));
        cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-1.))),
            ..Default::default()
        });
        redraw(cx);
        cx.simulate_mouse_move(point(px(140.), px(200.)), None, gpui::Modifiers::default());
        redraw(cx);
        let (scrolled, tinted) = drawn(cx);
        assert!(
            whole(&scrolled) && scrolled != rest && tinted == 0,
            "scrolled at {scale}: {scrolled:?} (at rest {rest:?}), {tinted} tinted"
        );
    }
}

/// A striped table of one column and twelve rows through a [`TableMirror`],
/// at [`gpui_component::Size::Small`], the row `selected` drawn selected.
struct MirroredStripes {
    parts: TableParts,
    selected: usize,
}

impl TableSource for MirroredStripes {
    fn columns_count(&self, _: &App) -> usize {
        1
    }

    fn rows_count(&self, _: &App) -> usize {
        12
    }

    fn column(&self, _: usize, _: &App) -> Column {
        Column::new("c", "").width(px(120.))
    }

    fn size(&self, _: &App) -> gpui_component::Size {
        gpui_component::Size::Small
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        window: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> gpui::Stateful<gpui::Div> {
        self.parts.row_in(
            row_ix,
            div().id(("row", row_ix)),
            row_ix == self.selected,
            window,
        )
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        _: usize,
        _: &mut Window,
        _: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        self.parts.cell("", row_ix == self.selected)
    }
}

/// The table state a [`mirrored_stripes`] window draws.
type MirroredState = Entity<TableState<TableMirror<MirroredStripes>>>;

/// A window of [`MirroredStripes`] under `r`, row `selected` selected, at
/// `scale`.
fn mirrored_stripes<'a>(
    app: &'a mut TestAppContext,
    r: &native_theme::ResolvedTheme,
    selected: usize,
    scale: f32,
) -> (&'a mut VisualTestContext, MirroredState) {
    let parts = TableParts::new(r, gpui_component::Size::Small)
        .expect("the parts map")
        .striped(true);
    let held: Rc<RefCell<Option<MirroredState>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with_preset_resolved(
        app,
        r,
        Box::new(move |window, cx| {
            let parts = parts.clone();
            let state = window.use_keyed_state("mirrored-stripes", cx, |window, cx| {
                TableMirror::state(MirroredStripes { parts, selected }, window, cx)
            });
            *kept.borrow_mut() = Some(state.clone());
            div()
                .w(px(150.))
                .h(px(160.))
                .flex()
                .flex_col()
                .child(
                    TableMirror::data_table(&state, cx)
                        .bordered(false)
                        .stripe(true)
                        .into_any_element(),
                )
                .into_any_element()
        }),
    );
    cx.simulate_scale_factor_change(scale);
    redraw(cx);
    let state = held.borrow().clone().expect("the table is drawn");
    (cx, state)
}

/// The selected row's edges' logical y in the window unrounded, its
/// body's top plus its index times the stated height less the scroll.
fn unrounded_edges(cx: &mut VisualTestContext, state: &MirroredState, ix: usize) -> [f32; 2] {
    cx.update(|_, cx| {
        let scroll = state.read(cx).vertical_scroll_handle.0.borrow();
        let body = f32::from(scroll.base_handle.bounds().top());
        let offset = f32::from(scroll.base_handle.offset().y);
        let height = f32::from(gpui_component::Size::Small.table_row_height());
        let top = body + ix as f32 * height + offset;
        [top, top + height]
    })
}

/// #267 way (a), K747 to K752 and K715: a selected alternate row of a
/// `TableMirror` tints the device row its edge cuts with kde-breeze's
/// `list.selected_edge_fill` where the row covers more than half of it,
/// the cover is no tie and gpui's first (at the top) or last (at the
/// bottom) device row of the row is that cut device row, as Qt gives it to
/// the row holding its centre; a tie is tinted at neither edge (limits,
/// gpui round 28). Scrolled by part of a device pixel at 0.75 and 1.25,
/// some edge tints at a cover that is no tie, some tie tints nothing, and
/// every tint lies on the cut device row the selected row's fill holds; at
/// 0.8, where the rows' 30 make whole device pixels and so drift not, a
/// bottom edge tints too (the review of round 28, minor 2). A tie is a
/// cover of a half within 1e-4.
#[gpui::test]
fn a_selected_rows_edge_device_row_is_tinted_where_gpui_and_qt_give_it_to_the_row(
    base: &mut TestAppContext,
) {
    use native_theme::{ListKind, ListQuery, ListVariant, RowEdge, WidgetState};
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.list.grid_shown = Some(false);
    let query = ListQuery::new(WidgetState::SELECTED).variant(ListKind {
        variant: ListVariant::Table,
        alternate: true,
    });
    let Ok(Some(fill)) = crate::fill_of(&r.list.highlight(query), "list.highlight") else {
        panic!("kde-breeze states the selection's fill");
    };
    let tints: Vec<Hsla> = r
        .list
        .selected_edge_fills
        .iter()
        .flat_map(|fills| fills.iter())
        .map(|fill| crate::hsla(fill.focused))
        .collect();
    assert!(!tints.is_empty(), "kde-breeze states Q32's tints");
    for scale in [0.75_f32, 1.25, 0.8] {
        let mut app = base.clone();
        let (cx, state) = mirrored_stripes(&mut app, &r, 1, scale);
        let (mut tinted, mut ties, mut bottoms) = (0, 0, 0);
        let mut off = Vec::new();
        for step in 0..8 {
            if step > 0 {
                let at = point(px(40.), px(60.));
                cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
                cx.simulate_event(gpui::ScrollEvent {
                    position: at,
                    delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-1.))),
                    ..Default::default()
                });
                redraw(cx);
                cx.simulate_mouse_move(point(px(140.), px(200.)), None, gpui::Modifiers::default());
                redraw(cx);
            }
            let [top, bottom] = unrounded_edges(cx, &state, 1);
            let quads = cx.update(|window, _| scene_read::scene_quads(window));
            let Some([first, end]) = quads
                .iter()
                .filter(|q| q.background.as_solid() == Some(fill))
                .map(|q| [q.bounds.top().0, q.bounds.bottom().0])
                .next()
            else {
                panic!("at {scale}, step {step}: no selected row drawn");
            };
            let tint_at = |row: f32| {
                quads
                    .iter()
                    .filter(|q| q.bounds.top().0 == row && q.bounds.size.height.0.round() == 1.0)
                    .find_map(|q| q.background.as_solid().filter(|c| tints.contains(c)))
            };
            let share = |y: f32| scale * y - (scale * y).floor();
            for (edge, y, cover, row) in [
                (RowEdge::Top, top, 1.0 - share(top), first),
                (RowEdge::Bottom, bottom, share(bottom), end - 1.0),
            ] {
                let tie = (cover - 0.5).abs() <= 1e-4;
                let cut = (scale * y).floor();
                let want = (share(y) > 0.0 && !tie && row == cut)
                    .then(|| r.list.selected_edge_fill(query, scale, edge, cover))
                    .flatten()
                    .map(crate::hsla);
                let drawn = tint_at(row);
                if drawn != want {
                    off.push(format!(
                        "{scale}, step {step}, {edge:?}: cover {cover}, cut {cut}, row {row}: \
                         drawn {drawn:?}, want {want:?}"
                    ));
                }
                if share(y) > 0.0 && tie {
                    ties += 1;
                }
                if drawn.is_some() {
                    tinted += 1;
                    if edge == RowEdge::Bottom {
                        bottoms += 1;
                    }
                }
            }
        }
        assert!(off.is_empty(), "{off:#?}");
        assert!(tinted > 0, "at {scale}: no edge tinted");
        let device_height = scale * 30.0;
        if (device_height - device_height.round()).abs() < 1e-3 {
            assert!(bottoms > 0, "at {scale}: no bottom edge tinted");
        } else {
            assert!(ties > 0, "at {scale}: no tie reached");
        }
    }
}

/// K1085, K1117: under kde-breeze, whose header is laid as `QHeaderView`'s
/// (`list.header_line_placement` `AliasedClipped`), a column sized to its
/// header label is Qt's `ResizeToContents` section: "Name" 51, "Size in
/// bytes" 92, "Modified date" 103, a short label 49, the least section
/// size; the sort indicator shown 14 more on every section, an icon 26
/// more, 40 with both; an empty label 49, with the indicator and an icon
/// 49 too (12 + 14 + 22). The label is measured in the bold Noto Sans, 13
/// px, the header's font as Q56 read it. Skipped where the system's Noto
/// Sans Regular or Bold is not the static face, its reason printed after
/// "K1117 gpui check skipped:".
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[test]
fn a_qt_header_sizes_a_section_to_its_label_in_bold() {
    use crate::widgets::bounding::tests::noto_sans;
    let family = match noto_sans() {
        Ok(family) => family,
        Err(reason) => {
            println!("K1117 gpui check skipped: {reason}");
            return;
        }
    };
    let bold = (&family, 700, native_theme::FontStyle::Normal);
    if crate::widgets::bounding::face_data(bold).is_none() {
        println!("K1117 gpui check skipped: the system has no Noto Sans Bold the core measures");
        return;
    }
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let label = r
        .list
        .header_label(table_query(native_theme::WidgetState::NONE));
    assert_eq!(
        (label.family.as_ref(), label.size_px),
        ("Noto Sans", 13.0),
        "precondition: Q56's header font"
    );
    let parts = TableParts::new(&r, gpui_component::Size::default()).expect("kde-breeze maps");
    let width = |text: &str, sort: bool, icon: bool| {
        parts
            .contents_width(text, sort, icon)
            .map(f32::from)
            .unwrap_or(f32::NAN)
    };
    let cases: [(&str, bool, bool, f32); 10] = [
        ("Name", false, false, 51.0),
        ("Size in bytes", false, false, 92.0),
        ("Modified date", false, false, 103.0),
        ("Kind", false, false, 49.0),
        ("Name", true, false, 65.0),
        ("Name", false, true, 77.0),
        ("Name", true, true, 91.0),
        ("", false, false, 49.0),
        ("", false, true, 49.0),
        ("", true, true, 49.0),
    ];
    let off: Vec<_> = cases
        .iter()
        .filter(|(text, sort, icon, want)| width(text, *sort, *icon) != *want)
        .map(|(text, sort, icon, want)| {
            format!(
                "{text:?}, sort {sort}, icon {icon}: {}, Qt {want}",
                width(text, *sort, *icon)
            )
        })
        .collect();
    assert!(off.is_empty(), "{off:#?}");
}

/// The sizing to a header label is `QHeaderView`'s alone: with
/// `list.header_line_placement` unstated a table states none, an empty
/// label included; with it, an empty label with the indicator and an icon
/// is the least section size, `list.header_min_section_size` 49 (K1117,
/// K1146), not 12 + 14 + 22; with no least size stated it is 48.
#[test]
fn without_a_qt_header_no_section_is_sized_to_its_label() {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.list.header_line_placement = None;
    let parts = TableParts::new(&r, gpui_component::Size::default()).expect("kde-breeze maps");
    assert_eq!(parts.contents_width("Name", false, false), None);
    assert_eq!(parts.contents_width("", true, true), None);
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.list.header_min_section_size, Some(49.), "K1117");
    let parts = TableParts::new(&r, gpui_component::Size::default()).expect("kde-breeze maps");
    assert_eq!(parts.contents_width("", true, true), Some(px(49.)));
    r.list.header_min_section_size = None;
    let parts = TableParts::new(&r, gpui_component::Size::default()).expect("kde-breeze maps");
    assert_eq!(parts.contents_width("", true, true), Some(px(48.)));
}

/// Three rows of two columns whose delegate gives each row a menu of one
/// label, writing down the row it was asked for.
struct RowMenus {
    asked: Rc<Cell<Option<usize>>>,
}

impl TableDelegate for RowMenus {
    fn columns_count(&self, _: &App) -> usize {
        2
    }

    fn rows_count(&self, _: &App) -> usize {
        3
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(120.))
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> impl IntoElement {
        div().child(format!("Cell {row_ix} {col_ix}"))
    }

    fn context_menu(
        &mut self,
        row_ix: usize,
        menu: gpui_component::menu::PopupMenu,
        _: &mut Window,
        _: &mut gpui::Context<TableState<Self>>,
    ) -> gpui_component::menu::PopupMenu {
        self.asked.set(Some(row_ix));
        menu.label(format!("Row {row_ix}"))
    }
}

/// GPUI Kit 1.1.0 binds Shift+F10 (`ShowContextMenu`) in every table: with
/// a row selected it opens that row's menu, the delegate's, and the key goes
/// no further; with none selected it goes on to what holds the table
/// (gpui-component `table/state.rs`, `TableState::action_show_context_menu`).
/// The bare table, of no `TablePlace`: in one, KDE's table opens none on
/// that key (kde-more.md K1185, K1221); the pointer's menu stays at the
/// pointer (K701 to K703).
#[gpui::test]
fn shift_f10_opens_the_selected_rows_menu_and_goes_on_without_one(cx: &mut TestAppContext) {
    use gpui::Focusable as _;
    let asked: Rc<Cell<Option<usize>>> = Rc::default();
    let reached = Rc::new(Cell::new(false));
    let held: Rc<RefCell<Option<Entity<TableState<RowMenus>>>>> = Rc::default();
    let (writes, hears, kept) = (asked.clone(), reached.clone(), held.clone());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let asked = writes.clone();
            let state = window.use_keyed_state("row-menus", cx, move |window, cx| {
                TableState::new(RowMenus { asked }, window, cx)
            });
            *kept.borrow_mut() = Some(state.clone());
            let hears = hears.clone();
            div()
                .w(px(300.))
                .h(px(200.))
                .on_action(move |_: &gpui_component::menu::ShowContextMenu, _, _| {
                    hears.set(true);
                })
                .child(DataTable::new(&state))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let state = held.borrow().clone();
    let Some(state) = state else {
        panic!("the table was not built");
    };
    cx.update(|window, cx| {
        let focus = state.read(cx).focus_handle(cx);
        focus.focus(window, cx);
    });
    redraw(cx);
    cx.dispatch_action(gpui_component::menu::ShowContextMenu);
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(
        asked.get(),
        None,
        "a row's menu was built with no row selected"
    );
    assert!(
        reached.get(),
        "with no row selected Shift+F10 did not go on"
    );

    reached.set(false);
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_selected_row(1, cx)));
    redraw(cx);
    redraw(cx);
    cx.dispatch_action(gpui_component::menu::ShowContextMenu);
    cx.run_until_parked();
    redraw(cx);
    redraw(cx);
    assert_eq!(
        asked.get(),
        Some(1),
        "Shift+F10 did not open the selected row's menu"
    );
    assert!(!reached.get(), "Shift+F10 went on past the table");
}

impl crate::widgets::TableSource for RowMenus {
    fn columns_count(&self, _: &App) -> usize {
        2
    }

    fn rows_count(&self, _: &App) -> usize {
        3
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        Column::new(format!("c{col_ix}"), format!("Column {col_ix}")).width(px(120.))
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut crate::widgets::TableCx<'_, Self>,
    ) -> impl IntoElement {
        div().child(format!("Cell {row_ix} {col_ix}"))
    }

    fn context_menu(
        &mut self,
        row_ix: usize,
        menu: gpui_component::menu::PopupMenu,
        _: &mut Window,
        _: &mut crate::widgets::TableCx<'_, Self>,
    ) -> gpui_component::menu::PopupMenu {
        self.asked.set(Some(row_ix));
        menu.label(format!("Row {row_ix}"))
    }
}

/// kde-more.md K1185, K1221: Shift+F10 pressed in a table in a
/// [`TablePlace`](crate::widgets::TablePlace), a table and a tree in a
/// [`ViewFrame`], a row selected in each, opens no menu where the theme
/// states `list.interaction` `QtItemView`, and the key goes on to the
/// window; elsewhere it opens the row's menu, as gpui-component's views do.
#[gpui::test]
fn shift_f10_in_a_qt_view_opens_no_menu(cx: &mut TestAppContext) {
    use crate::widgets::{TableMirror, TablePlace, ViewFrame};
    use gpui::Focusable as _;
    use gpui_component::tree::{TreeItem, TreeState, tree};
    #[derive(Clone, Copy, Debug)]
    enum View {
        Place,
        Table,
        Tree,
    }
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Windows11] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let qt = r.list.interaction == Some(native_theme::ListInteraction::QtItemView);
        assert_eq!(qt, preset == Preset::KdeBreeze, "precondition");
        for view in [View::Place, View::Table, View::Tree] {
            let asked: Rc<Cell<Option<usize>>> = Rc::default();
            let keys = Rc::new(Cell::new(0));
            let held: Rc<RefCell<Option<gpui::FocusHandle>>> = Rc::default();
            let (writes, hears, kept) = (asked.clone(), keys.clone(), held.clone());
            // An app of its own: initialized twice, gpui-component binds its
            // key again after the crate's.
            let mut app = TestAppContext::build(cx.dispatcher.clone(), None);
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(move |window, cx| {
                    let menus = RowMenus {
                        asked: writes.clone(),
                    };
                    let shown = match view {
                        View::Place => {
                            let state = window.use_keyed_state("place", cx, |window, cx| {
                                let mut state = TableMirror::state(menus, window, cx);
                                state.set_selected_row(1, cx);
                                state
                            });
                            *kept.borrow_mut() = Some(state.read(cx).focus_handle(cx));
                            let parts = TableParts::of(cx, gpui_component::Size::default());
                            let table = TableMirror::data_table(&state, cx);
                            TablePlace::new(&state, &parts, table, cx).into_any_element()
                        }
                        View::Table => {
                            let state = window.use_keyed_state("table", cx, |window, cx| {
                                let mut state = TableState::new(menus, window, cx);
                                state.set_selected_row(1, cx);
                                state
                            });
                            let focus = state.read(cx).focus_handle(cx);
                            *kept.borrow_mut() = Some(focus.clone());
                            ViewFrame::new("view")
                                .of_view(&focus)
                                .size_full()
                                .child(DataTable::new(&state).bordered(false))
                                .into_any_element()
                        }
                        View::Tree => {
                            let state = window.use_keyed_state("tree", cx, |_, cx| {
                                let items: Vec<TreeItem> = ["a", "b", "c"]
                                    .map(|name| TreeItem::new(name, name))
                                    .to_vec();
                                let mut state = TreeState::new(cx).items(items);
                                state.set_selected_index(Some(1), cx);
                                state
                            });
                            let focus = state.read(cx).focus_handle(cx);
                            *kept.borrow_mut() = Some(focus.clone());
                            let asked = menus.asked;
                            let rows = tree(&state, |ix, entry, _, _, _| {
                                gpui_component::list::ListItem::new(ix)
                                    .child(entry.item().label.clone())
                            })
                            .context_menu(move |ix, _, menu, _, _| {
                                asked.set(Some(ix));
                                menu.label("Menu")
                            });
                            ViewFrame::new("view")
                                .of_view(&focus)
                                .size_full()
                                .child(rows)
                                .into_any_element()
                        }
                    };
                    let hears = hears.clone();
                    div()
                        .w(px(300.))
                        .h(px(200.))
                        .on_key_down(move |event, _, _| {
                            if event.keystroke.key == "f10" {
                                hears.set(hears.get() + 1);
                            }
                        })
                        .child(shown)
                        .into_any_element()
                }),
            );
            redraw(cx);
            redraw(cx);
            let focus = held.borrow().clone();
            let Some(focus) = focus else {
                panic!("the view was not built");
            };
            cx.update(|window, cx| focus.focus(window, cx));
            redraw(cx);
            redraw(cx);
            asked.set(None);
            cx.simulate_keystrokes("shift-f10");
            redraw(cx);
            redraw(cx);
            let what = format!("{preset:?}, {view:?}");
            assert_eq!(asked.get(), (!qt).then_some(1), "{what}: the menu of a row");
            assert_eq!(keys.get(), usize::from(qt), "{what}: the key went on");
        }
    }
}
