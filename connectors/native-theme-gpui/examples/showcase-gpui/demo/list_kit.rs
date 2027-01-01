//! The Data page's samples of what gpui-component's own list and table show
//! beside their rows: a separator item, and placeholders while they load.

use gpui::{
    App, Context, Div, Entity, Focusable as _, IntoElement, Pixels, RenderOnce, SharedString,
    Stateful, Window, prelude::*, px,
};
use gpui_component::{
    ActiveTheme, IndexPath, Selectable,
    list::{List, ListDelegate, ListSeparatorItem, ListState},
    table::{Column, TableDelegate, TableState},
};

use super::{ListRowState, applies, data_kit::kit_table, framed_rows, kit_row, list_gutter};
use crate::app::Showcase;
use crate::info::{self, InfoExt, InfoRegistry};
use crate::support::resolved;

/// The ids and debug selectors of the samples.
pub(crate) const SEPARATED_LIST: &str = "data-separated-list";
pub(crate) const LOADING_LIST: &str = "data-loading-list";
pub(crate) const LOADING_TABLE: &str = "data-loading-table";

/// The prefix of the ids and debug selectors of [`separated_list`]'s rows
/// (`{prefix}-{row}`).
pub(crate) const SEPARATED_ROW: &str = "data-separated-list-row";

/// The size of the two Lists and the width of the Table: the showcase's own,
/// as the page's other lists' (`demo::data_kit`).
const VIEW_SIZE: [Pixels; 2] = [px(260.), px(220.)];

/// The rows of [`separated_list`].
const ROWS: [Row; 5] = [
    Row::Item("Drafts"),
    Row::Item("Sent"),
    Row::Separator("Older"),
    Row::Item("Archive"),
    Row::Item("Deleted"),
];

/// A row of [`separated_list`].
#[derive(Clone, Copy)]
enum Row {
    Item(&'static str),
    /// A `ListSeparatorItem` reading this.
    Separator(&'static str),
}

/// The delegate of the two Lists: [`ROWS`], or none yet.
pub(crate) struct Folders {
    ui: Entity<InfoRegistry>,
    loading: bool,
}

impl ListDelegate for Folders {
    type Item = FolderRow;

    fn items_count(&self, _: usize, _: &App) -> usize {
        if self.loading { 0 } else { ROWS.len() }
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let &row = ROWS.get(ix.row)?;
        Some(FolderRow {
            ui: self.ui.clone(),
            ix: ix.row,
            row,
            selected: false,
            right_clicked: false,
        })
    }

    // `geometry::list_item` states the height of an item; the separator
    // keeps its text's.
    fn variable_item_height(&self, _: &App) -> bool {
        true
    }

    fn is_item_disabled(&self, ix: IndexPath, _: &App) -> bool {
        matches!(ROWS.get(ix.row), Some(Row::Separator(_)))
    }

    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        ROWS.get(ix.row)
            .map(|&(Row::Item(label) | Row::Separator(label))| label.into())
    }

    fn loading(&self, _: &App) -> bool {
        self.loading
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

/// A row of [`separated_list`]. It builds its element and its info only as
/// it renders, from what the List marked it.
#[derive(IntoElement)]
pub(crate) struct FolderRow {
    ui: Entity<InfoRegistry>,
    ix: usize,
    row: Row,
    selected: bool,
    right_clicked: bool,
}

impl Selectable for FolderRow {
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
}

impl RenderOnce for FolderRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = format!("{SEPARATED_ROW}-{}", self.ix);
        match self.row {
            Row::Item(label) => {
                let state = ListRowState::of(self.selected, self.right_clicked);
                let row_info = info::list_kit::folder_row(
                    cx.theme(),
                    label,
                    state,
                    applies(cx, native_theme_gpui::geometry::list_item),
                    list_gutter(cx),
                );
                kit_row(&self.ui, cx, id, row_info, label, state)
                    .secondary_selected(self.right_clicked)
                    .into_any_element()
            }
            Row::Separator(label) => {
                let row_info = info::list_kit::separator_row(cx.theme(), label);
                // Rendered here: upstream's type is `RenderOnce` and not
                // `IntoElement` (list/separator_item.rs).
                let item = RenderOnce::render(ListSeparatorItem::new().child(label), window, cx)
                    .into_any_element();
                item.info(&self.ui, SharedString::from(id.clone()), row_info)
                    .w_full()
                    .debug_selector(move || id)
                    .into_any_element()
            }
        }
    }
}

/// The delegate of [`loading_table`]: a table that reports it still loads.
pub(crate) struct Unloaded;

impl TableDelegate for Unloaded {
    fn columns_count(&self, _: &App) -> usize {
        1
    }

    fn rows_count(&self, _: &App) -> usize {
        0
    }

    fn column(&self, _: usize, _: &App) -> Column {
        Column::new("name", "Name")
    }

    fn render_td(
        &mut self,
        _: usize,
        _: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        gpui::Empty
    }

    fn loading(&self, _: &App) -> bool {
        true
    }
}

/// The states of the samples of this module.
pub(crate) struct ListKit {
    separated: Entity<ListState<Folders>>,
    loading: Entity<ListState<Folders>>,
    loading_table: Entity<TableState<Unloaded>>,
}

impl ListKit {
    pub(crate) fn new(
        ui: &Entity<InfoRegistry>,
        window: &mut Window,
        cx: &mut Context<Showcase>,
    ) -> Self {
        let folders = |loading| Folders {
            ui: ui.clone(),
            loading,
        };
        let (rows, none) = (folders(false), folders(true));
        Self {
            separated: cx.new(|cx| ListState::new(rows, window, cx)),
            loading: cx.new(|cx| ListState::new(none, window, cx)),
            loading_table: cx.new(|cx| TableState::new(Unloaded, window, cx)),
        }
    }

    /// The List of [`separated_list`], for a self-test.
    #[cfg(test)]
    pub(crate) fn separated(&self) -> &Entity<ListState<Folders>> {
        &self.separated
    }
}

/// gpui-component's own `List` whose third row is a `ListSeparatorItem`,
/// which no click and no key selects.
pub(crate) fn separated_list(ui: &Entity<InfoRegistry>, cx: &App, kit: &ListKit) -> Stateful<Div> {
    let mut list_info = info::list_kit::separated_list(resolved(cx), ROWS.len());
    let focus = kit.separated.focus_handle(cx);
    let rows = List::new(&kit.separated).size_full();
    framed_rows(
        cx,
        SEPARATED_LIST,
        &focus,
        VIEW_SIZE,
        (rows, false),
        &mut list_info,
    )
    .info(ui, SEPARATED_LIST, list_info)
    .debug_selector(|| SEPARATED_LIST.into())
}

/// gpui-component's own `List` while its delegate reports it loads: three
/// placeholder rows in place of its items.
pub(crate) fn loading_list(ui: &Entity<InfoRegistry>, cx: &App, kit: &ListKit) -> Stateful<Div> {
    let mut list_info = info::list_kit::loading_list(cx.theme(), resolved(cx));
    let focus = kit.loading.focus_handle(cx);
    let rows = List::new(&kit.loading).size_full();
    framed_rows(
        cx,
        LOADING_LIST,
        &focus,
        VIEW_SIZE,
        (rows, false),
        &mut list_info,
    )
    .info(ui, LOADING_LIST, list_info)
    .debug_selector(|| LOADING_LIST.into())
}

/// gpui-component's own `DataTable` while its delegate reports it loads: a
/// placeholder header and placeholder rows in place of its own.
pub(crate) fn loading_table(ui: &Entity<InfoRegistry>, cx: &App, kit: &ListKit) -> Stateful<Div> {
    let table_info = info::list_kit::loading_table(cx.theme(), resolved(cx));
    let label = "A table that loads";
    kit_table(
        ui,
        cx,
        (LOADING_TABLE, label),
        &kit.loading_table,
        table_info,
    )
    .w(px(420.))
}
