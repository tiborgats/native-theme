//! The Data page's samples of what gpui-component's own table, list and tree
//! select: a range of cells, several rows; and of a column that fills the
//! table and of rows each as tall as their text.

use gpui::{
    App, Context, Div, Entity, Focusable as _, IntoElement, Pixels, RenderOnce, SharedString,
    Stateful, Window, div, prelude::*, px,
};
use gpui_component::{
    ActiveTheme, IndexPath, Selectable,
    list::{List, ListDelegate, ListItem, ListState},
    table::{Column, TableDelegate, TableState},
    tree::{Tree, TreeItem, TreeState},
    v_flex,
};

#[cfg(feature = "widgets")]
use super::framed_table;
#[cfg(not(feature = "widgets"))]
use super::table_bordered;
use super::{
    DataTableLook, ListRowState, applies, framed_rows, kit_row, list_gutter, selected_row_shaped,
    tree_places, tree_row,
};
use crate::app::Showcase;
use crate::info::{self, InfoExt, InfoRegistry, WidgetInfo};
use crate::support::{NativeStyled as _, cell_middle, data_table_stripes, refined, resolved};

/// The ids and debug selectors of the samples, and the prefixes of their
/// cells' (`{prefix}-{row}-{column}`) and rows' (`{prefix}-{row}`), which the
/// self-tests press.
pub(crate) const CELL_TABLE: &str = "data-cell-table";
pub(crate) const ROWS_TABLE: &str = "data-rows-table";
pub(crate) const PICK_LIST: &str = "data-pick-list";
pub(crate) const PICK_TREE: &str = "data-pick-tree";
const CELL_TABLE_CELL: &str = "data-cell-table-cell";
const ROWS_TABLE_CELL: &str = "data-rows-table-cell";
const PICK_LIST_ROW: &str = "data-pick-list-row";
const PICK_TREE_ROW: &str = "data-pick-tree-row";

/// The columns of the two tables, as `(key, name, width)`; the one without a
/// width fills what the others leave (`TableDelegate::fill_column`). The
/// widths are the showcase's own, room for the longest text of each.
const PART_COLUMNS: [(&str, &str, Option<Pixels>); 4] = [
    ("widget", "Widget", Some(px(120.))),
    ("part", "Part", Some(px(120.))),
    ("state", "State", Some(px(120.))),
    ("what", "What it is", None),
];

/// The least width of the column that fills: the showcase's own.
pub(crate) const FILL_MIN_WIDTH: Pixels = px(160.);

/// The rows of the two tables: parts of the theme model, a widget, its part
/// and the state each is read in. [`rows_table`] shows them all, more than
/// it is tall, under its first row, which stays in place
/// (`TableState::frozen_rows`); [`cell_table`] the first [`CELL_ROWS`].
const PART_ROWS: [[&str; PART_COLUMNS.len()]; 10] = [
    [
        "combo_box",
        "field",
        "HOVER",
        "a drop-down's box under the pointer",
    ],
    [
        "list",
        "container",
        "FOCUSED",
        "a view's frame, holding the focus",
    ],
    [
        "list",
        "highlight",
        "SELECTED",
        "a selected row's fill and edge",
    ],
    ["list", "item_label", "NONE", "a row's text at rest"],
    [
        "scrollbar",
        "thumb",
        "PRESSED",
        "a scroll bar's handle, held",
    ],
    ["slider", "thumb", "HOVER", "a slider's handle"],
    ["switch", "track", "CHECKED", "a switch's groove, on"],
    ["tab", "label", "SELECTED", "the chosen tab's text"],
    ["progress_bar", "fill", "NONE", "the part done"],
    ["menu", "item", "HOVER", "a menu's highlighted row"],
];

/// The rows of [`cell_table`].
const CELL_ROWS: usize = 5;

/// The height of each table: the showcase's own, room for its rows.
const TABLE_HEIGHT: Pixels = px(220.);

/// The size of the List and of the Tree: the showcase's own, as the page's
/// other lists' (`pages/data.rs`).
const VIEW_SIZE: [Pixels; 2] = [px(260.), px(220.)];

/// The rows of [`pick_list`], as `(title, detail)`.
const PICK_ROWS: [(&str, Option<&str>); 4] = [
    ("Documents", None),
    ("Pictures", Some("Shared with the family")),
    (
        "Projects",
        Some("Synchronised with the other computers whenever this one is connected to them"),
    ),
    ("Videos", None),
];

/// The delegate of the two tables, and of `demo::list_kit`'s:
/// [`PART_ROWS`] in [`PART_COLUMNS`].
pub(crate) struct PartTable {
    /// The prefix of the cells' debug selectors.
    cells: &'static str,
    /// How many of the rows the table has.
    rows: usize,
    /// Whether the table shows placeholders in their place.
    loading: bool,
}

impl PartTable {
    fn text(row: usize, column: usize) -> &'static str {
        PART_ROWS
            .get(row)
            .and_then(|row| row.get(column))
            .copied()
            .unwrap_or_default()
    }

    /// The first `rows` of the parts, each cell tagged from `cells`.
    pub(super) fn new(cells: &'static str, rows: usize) -> Self {
        Self {
            cells,
            rows,
            loading: false,
        }
    }

    /// How many columns and rows the table has.
    pub(super) fn size(&self) -> [usize; 2] {
        [PART_COLUMNS.len(), self.rows]
    }

    pub(super) fn set_loading(&mut self, loading: bool) {
        self.loading = loading;
    }
}

impl TableDelegate for PartTable {
    fn columns_count(&self, _: &App) -> usize {
        PART_COLUMNS.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        match PART_COLUMNS.get(col_ix).copied() {
            Some((key, name, Some(width))) => Column::new(key, name).width(width),
            Some((key, name, None)) => Column::new(key, name).min_width(FILL_MIN_WIDTH),
            None => Column::new("", ""),
        }
    }

    fn fill_column(&self, col_ix: usize, _: &App) -> bool {
        PART_COLUMNS
            .get(col_ix)
            .is_some_and(|(_, _, width)| width.is_none())
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        cell_middle(
            format!("{}-{row_ix}-{col_ix}", self.cells),
            Self::text(row_ix, col_ix),
        )
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, _: &App) -> Option<SharedString> {
        Some(Self::text(row_ix, col_ix).into())
    }

    fn cell_text(&self, row_ix: usize, col_ix: usize, _: &App) -> String {
        Self::text(row_ix, col_ix).into()
    }

    fn loading(&self, _: &App) -> bool {
        self.loading
    }
}

/// The delegate of [`pick_list`]: [`PICK_ROWS`], each as tall as its text.
pub(crate) struct PickRows {
    ui: Entity<InfoRegistry>,
}

impl ListDelegate for PickRows {
    type Item = PickRow;

    fn items_count(&self, _: usize, _: &App) -> usize {
        PICK_ROWS.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let &(title, detail) = PICK_ROWS.get(ix.row)?;
        Some(PickRow {
            ui: self.ui.clone(),
            ix: ix.row,
            title,
            detail,
            selected: false,
            right_clicked: false,
            neighbours: [false; 2],
        })
    }

    fn variable_item_height(&self, _: &App) -> bool {
        true
    }

    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        PICK_ROWS.get(ix.row).map(|&(title, _)| title.into())
    }

    // The List keeps its own selection, and marks the rows by it after they
    // are built (list/list.rs, `ListState::render_list_item`).
    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}

/// A row of [`pick_list`]: its title and, under it, its detail. It builds
/// its `ListItem` and its info only as it renders, from what the List marked
/// it.
#[derive(IntoElement)]
pub(crate) struct PickRow {
    ui: Entity<InfoRegistry>,
    ix: usize,
    title: &'static str,
    detail: Option<&'static str>,
    selected: bool,
    right_clicked: bool,
    /// Whether the row before this one, and the one after it, are selected.
    neighbours: [bool; 2],
}

impl Selectable for PickRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }

    fn secondary_selected(mut self, selected: bool) -> Self {
        self.right_clicked = selected;
        self
    }

    fn selected_neighbors(mut self, previous: bool, next: bool) -> Self {
        self.neighbours = [previous, next];
        self
    }
}

impl RenderOnce for PickRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = ListRowState::of(self.selected, self.right_clicked);
        let shaped = resolved(cx).is_some_and(selected_row_shaped);
        let row_info = info::data_kit::pick_row(
            cx.theme(),
            self.title,
            state,
            applies(cx, native_theme_gpui::geometry::list_item),
            shaped,
            list_gutter(cx),
        );
        let text = v_flex()
            .w_full()
            .child(self.title)
            .children(self.detail.map(|detail| div().text_xs().child(detail)));
        let id = format!("{PICK_LIST_ROW}-{}", self.ix);
        let [previous, next] = self.neighbours;
        own_height(kit_row(&self.ui, cx, id, row_info, text, state))
            .secondary_selected(self.right_clicked)
            .when(!shaped, |row| row.selected_neighbors(previous, next))
    }
}

/// `item`, at least as tall as the height its style states and as tall as
/// its content where that is taller: `geometry::list_item` states one height
/// for every row, and a List of rows of their own heights
/// (`ListDelegate::variable_item_height`) would cut a taller row's text to it.
fn own_height(mut item: ListItem) -> ListItem {
    let style = item.style();
    if let Some(height) = style.size.height.take() {
        style.min_size.height = Some(height);
    }
    item
}

/// The states of the samples of this module.
pub(crate) struct DataKit {
    cell_table: Entity<TableState<PartTable>>,
    rows_table: Entity<TableState<PartTable>>,
    pick_list: Entity<ListState<PickRows>>,
    pick_tree: Entity<TreeState>,
}

impl DataKit {
    pub(crate) fn new(
        ui: &Entity<InfoRegistry>,
        window: &mut Window,
        cx: &mut Context<Showcase>,
    ) -> Self {
        let cell_table = cx.new(|cx| {
            let cells = PartTable::new(CELL_TABLE_CELL, CELL_ROWS);
            let mut table = TableState::new(cells, window, cx)
                .multiple(true)
                .cell_selectable(true);
            table.set_selected_cell(1, 1, cx);
            table
        });
        let rows_table = cx.new(|cx| {
            let cells = PartTable::new(ROWS_TABLE_CELL, PART_ROWS.len());
            let mut table = TableState::new(cells, window, cx)
                .multiple(true)
                .frozen_rows(1);
            table.set_selected_rows([1, 3], cx);
            table
        });
        let rows = PickRows { ui: ui.clone() };
        let pick_list = cx.new(|cx| {
            let mut list = ListState::new(rows, window, cx).multiple(true);
            let picked = [1, 2].map(|row| IndexPath::default().row(row));
            list.set_selected_indices(picked, window, cx);
            list
        });
        let pick_tree = cx.new(|cx| {
            let mut tree = TreeState::new(cx).multiple(true).items(vec![
                TreeItem::new("pick-src", "src")
                    .expanded(true)
                    .child(TreeItem::new("pick-lib", "lib.rs"))
                    .child(TreeItem::new("pick-main", "main.rs")),
                TreeItem::new("pick-cargo", "Cargo.toml"),
                TreeItem::new("pick-readme", "README.md"),
            ]);
            tree.set_selected_indices([1, 3], cx);
            tree
        });
        Self {
            cell_table,
            rows_table,
            pick_list,
            pick_tree,
        }
    }

    /// The table of [`cell_table`], for a self-test.
    #[cfg(test)]
    pub(crate) fn cells(&self) -> &Entity<TableState<PartTable>> {
        &self.cell_table
    }

    /// The table of [`rows_table`], for a self-test.
    #[cfg(test)]
    pub(crate) fn rows(&self) -> &Entity<TableState<PartTable>> {
        &self.rows_table
    }

    /// The List of [`pick_list`], for a self-test.
    #[cfg(test)]
    pub(crate) fn list(&self) -> &Entity<ListState<PickRows>> {
        &self.pick_list
    }

    /// The Tree of [`pick_tree`], for a self-test.
    #[cfg(test)]
    pub(crate) fn tree(&self) -> &Entity<TreeState> {
        &self.pick_tree
    }
}

/// gpui-component's own `DataTable` over `state`, reporting `table_info`, in
/// the theme's Size, text and header height (`DataTableLook`), with the
/// connector's frame and scroll bars round it (`framed_table`); without the
/// `widgets` feature, gpui-component's.
pub(super) fn kit_table<D: TableDelegate>(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    (id, label): (&'static str, &'static str),
    state: &Entity<TableState<D>>,
    mut table_info: WidgetInfo,
) -> Stateful<Div> {
    let look = DataTableLook::of(cx, &mut table_info);
    let table = look.table(cx, state).accessibility_label(label);
    #[cfg(feature = "widgets")]
    {
        use gpui_component::FocusableExt as _;
        let framed = info::data::framed_view(resolved(cx)).is_some();
        let table = table
            .bordered(!framed)
            .focus_ring(!framed)
            .scrollbar_visible(false, false);
        let table = refined(table.info(ui, id, table_info), look.style.as_ref())
            .size_full()
            .debug_selector(move || id.into());
        // In one layer a selected cell's text lies above its fill, which a
        // theme states opaque.
        let table = native_theme_gpui::widgets::TableLayer::new(table);
        framed_table(cx, id, state, TABLE_HEIGHT, table)
    }
    #[cfg(not(feature = "widgets"))]
    {
        let bordered = table_bordered(cx, &mut table_info);
        refined(
            table.bordered(bordered).info(ui, id, table_info),
            look.style.as_ref(),
        )
        .h(TABLE_HEIGHT)
        .debug_selector(move || id.into())
    }
}

/// A table whose cells are selected, a range of them at a time
/// (`TableState::cell_selectable` with `TableState::multiple`), its last
/// column as wide as the others leave (`TableDelegate::fill_column`).
pub(crate) fn cell_table(ui: &Entity<InfoRegistry>, cx: &App, kit: &DataKit) -> Stateful<Div> {
    let table_info = info::data_kit::cell_table(
        cx.theme(),
        [PART_COLUMNS.len(), CELL_ROWS],
        data_table_stripes(cx),
        resolved(cx),
    );
    let label = "Parts of the theme, by cell";
    kit_table(ui, cx, (CELL_TABLE, label), &kit.cell_table, table_info)
}

/// The same table of more rows, several of them selected
/// (`TableState::multiple`), the first staying in place as the others scroll
/// (`TableState::frozen_rows`).
pub(crate) fn rows_table(ui: &Entity<InfoRegistry>, cx: &App, kit: &DataKit) -> Stateful<Div> {
    let table_info = info::data_kit::rows_table(
        cx.theme(),
        [PART_COLUMNS.len(), PART_ROWS.len()],
        data_table_stripes(cx),
        resolved(cx),
    );
    let label = "Parts of the theme, by row";
    kit_table(ui, cx, (ROWS_TABLE, label), &kit.rows_table, table_info)
}

/// gpui-component's own `List` of several selected rows
/// (`ListState::multiple`), each row as tall as its text.
pub(crate) fn pick_list(ui: &Entity<InfoRegistry>, cx: &App, kit: &DataKit) -> Stateful<Div> {
    let mut list_info = info::data_kit::pick_list(resolved(cx), PICK_ROWS.len());
    let focus = kit.pick_list.focus_handle(cx);
    let rows = List::new(&kit.pick_list).size_full();
    framed_rows(
        cx,
        PICK_LIST,
        &focus,
        VIEW_SIZE,
        (rows, false),
        &mut list_info,
    )
    .info(ui, PICK_LIST, list_info)
    .self_start_dir(cx)
    .debug_selector(|| PICK_LIST.into())
}

/// gpui-component's own `Tree` of several selected rows
/// (`TreeState::multiple`).
pub(crate) fn pick_tree(ui: &Entity<InfoRegistry>, cx: &App, kit: &DataKit) -> Stateful<Div> {
    let mut tree_info = info::data_kit::pick_tree(resolved(cx));
    let focus = kit.pick_tree.focus_handle(cx);
    let rows = ui.clone();
    let view = focus.clone();
    let places = tree_places(&kit.pick_tree, cx);
    let tree = Tree::new(&kit.pick_tree, move |ix, entry, selected, window, cx| {
        let id = format!("{PICK_TREE_ROW}-{ix}");
        let focused = window.is_window_active() && view.contains_focused(window, cx);
        let label = entry.item().label.clone();
        let place = places.get(ix).copied();
        tree_row(&rows, cx, id, label, (selected, focused, place), None)
    });
    framed_rows(
        cx,
        PICK_TREE,
        &focus,
        VIEW_SIZE,
        (tree, false),
        &mut tree_info,
    )
    .info(ui, PICK_TREE, tree_info)
    .self_start_dir(cx)
    .debug_selector(|| PICK_TREE.into())
}
