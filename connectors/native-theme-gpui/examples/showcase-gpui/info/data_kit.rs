//! What the Data page's samples of `demo::data_kit` report about
//! themselves.

use gpui_component::theme::Theme;
use native_theme::ResolvedTheme as NtTheme;

use super::{
    WidgetInfo, claim,
    data::{list_fill, list_item, scrollbar_room, table_bars, table_frame, tree},
};
use crate::demo::{ListRowState, selected_row_shaped};

/// What a `DataTable` of `demo::data_kit` or `demo::list_kit` paints of
/// `columns` columns and `rows` rows, whatever is selected in it; `striped`
/// as `support::data_table_stripes` says, its Size, its text, its frame and
/// its scroll bars by the installed theme `native`. Its geometry lines are
/// recorded where the builders are applied.
pub(super) fn kit_table(
    t: &Theme,
    [columns, rows]: [usize; 2],
    striped: bool,
    native: Option<&NtTheme>,
    variant: &'static str,
) -> WidgetInfo {
    let styled = native.is_some();
    let (info, framed) = table_frame(WidgetInfo::new("DataTable").variant(variant), t, native);
    let info = table_bars(info, styled, framed)
        .color(claim(
            "header bg",
            "table_head",
            t.table_head,
            "gpui-component/table/state.rs:3761",
        ))
        .color(claim(
            "header text",
            "table_head_foreground",
            t.table_head_foreground,
            "gpui-component/table/state.rs:3762",
        ))
        .color(claim(
            "row line",
            "table_row_border",
            t.table_row_border,
            "gpui-component/table/state.rs:4315",
        ))
        .color(claim(
            "hovered row",
            "table_hover",
            t.table_hover,
            "gpui-component/table/state.rs:4323",
        ))
        .config("fill column", "the last one, by TableDelegate::fill_column: as wide as the others leave, never narrower than its min_width, until the user drags it to a width of its own; the table then draws no empty column after it (gpui-component/table/state.rs, apply_fill_columns)")
        .instance("rows", format!("{rows} rows of {columns} columns"));
    let info = if striped {
        info.color(claim(
            "stripe",
            "table_even",
            t.table_even,
            "gpui-component/table/state.rs:4317",
        ))
    } else {
        info
    };
    if styled {
        info
    } else {
        info.not_themeable("row height", "upstream's Medium 32px: with no native theme installed nothing states list.row(NONE).min_size[1] (sizing.rs, table_row_height)")
    }
}

/// gpui-component's own `DataTable` whose cells are selected, a range of
/// them at a time (`demo::data_kit::cell_table`).
pub fn cell_table(
    t: &Theme,
    size: [usize; 2],
    striped: bool,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    kit_table(t, size, striped, native, "cells selectable, a range at a time")
        .color(claim(
            "selected cells",
            "table_active",
            t.table_active,
            "gpui-component/table/state.rs:4152",
        ))
        .color(claim(
            "edge of the range and of its lead cell",
            "table_active_border",
            t.table_active_border,
            "gpui-component/table/state.rs:4153",
        ))
        .color(claim(
            "row header",
            "table_head",
            t.table_head,
            "gpui-component/table/state.rs:3402",
        ))
        .color(claim(
            "row header line",
            "table_row_border",
            t.table_row_border,
            "gpui-component/table/state.rs:3401",
        ))
        .config("selected cells' text", if cfg!(feature = "widgets") {
            "the rows' own, above the fill: the table is in a widgets::TableLayer; the fill itself letters nothing (gpui-component/table/state.rs, render_cell_selection)"
        } else {
            "the rows' own, under the fill, which lies over the cell and letters nothing: an opaque table_active hides it (gpui-component/table/state.rs, render_cell_selection)"
        })
        .not_themeable("row header width", "w_3, a literal (gpui-component/table/state.rs, render_row_header_cell); TableState::row_header(false) leaves the column out")
        .instance("selection", "a drag over cells, a Shift+click and Shift with the arrow keys select a range, Ctrl+A (Cmd+A on macOS) every cell, Escape none; a click on a row's header, the narrow column at its start, selects the row (gpui-component/table/state.rs, TableState::multiple)")
        .instance("copy", "Ctrl+C (Cmd+C on macOS) puts the selected cells' text on the clipboard, a tab between the cells and a line for each row, as TableDelegate::cell_text gives it (gpui-component/table/state.rs, action_copy)")
}

/// gpui-component's own `DataTable` with several rows selected
/// (`demo::data_kit::rows_table`).
pub fn rows_table(
    t: &Theme,
    size: [usize; 2],
    striped: bool,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    kit_table(t, size, striped, native, "several rows selectable")
        .color(claim(
            "selected rows",
            "table_active",
            t.table_active,
            "gpui-component/table/state.rs:4365",
        ))
        .color(claim(
            "outline of the last row chosen, while the table has the focus",
            "ring",
            t.ring,
            "gpui-component/table/state.rs:4389",
        ))
        .color(claim(
            "right-clicked row's outline",
            "selection",
            t.selection,
            "gpui-component/table/state.rs:4403",
        ))
        .not_themeable("frozen row", "drawn as any other row: the theme states no row that stays in place (gpui-component/table/state.rs, TableState::frozen_rows)")
        .not_themeable("a column's own header fill", "TableDelegate::th_bg gives one header cell a fill of the caller's, which no theme states, so this table gives none (gpui-component/table/delegate.rs, TableDelegate::th_bg)")
        .instance("frozen row", "the first, which stays under the header while the others scroll; where the table is not tall enough for it and another row, it scrolls too (gpui-component/table/state.rs, frozen_row_count_for)")
        .instance("selection", "a click selects one row, Ctrl+click (Cmd+click on macOS) adds or removes one, Shift+click and Shift with Up and Down select a range, Ctrl+A (Cmd+A on macOS) every row, Escape none (gpui-component/table/state.rs, TableState::multiple)")
}

/// The List of several selected rows, each as tall as its text, with the
/// box around it that is its frame (`demo::data_kit::pick_list`); its rows
/// report themselves ([`pick_row`]).
pub fn pick_list(native: Option<&NtTheme>, rows: usize) -> WidgetInfo {
    list_fill(WidgetInfo::new("List").variant("several rows selectable"), native, false)
        .config("row height", "each row's own: ListDelegate::variable_item_height is true, so the List measures every row (gpui-component/list/delegate.rs, ListDelegate)")
        .instance("selection", "a click selects one row, Ctrl+click (Cmd+click on macOS) adds or removes one, Shift+click and Shift with Up and Down select a range, Ctrl+A (Cmd+A on macOS) every row, Escape none (gpui-component/list/list.rs, ListState::multiple)")
        .instance("rows", format!("{rows}; each reports itself"))
}

/// A row of [`pick_list`] reading `label`, marked `state`, keeping `gutter`
/// clear for the scrollbar; `styled` where it takes `geometry::list_item`,
/// `shaped` where the theme shapes a selected row
/// (`demo::selected_row_shaped`).
pub fn pick_row(
    t: &Theme,
    label: &str,
    state: ListRowState,
    styled: bool,
    shaped: bool,
    gutter: Option<gpui::Pixels>,
) -> WidgetInfo {
    let info = list_item(t, label, state, styled, scrollbar_room(styled, gutter));
    let info = if styled {
        info.config("row height", "as tall as its text, at least the height geometry::list_item gives a row: the showcase takes it for the row's least height")
    } else {
        info
    };
    info.instance("second line", "where a row has one, text_xs, a literal the showcase sets, in the row's colour (demo::data_kit::PickRow)")
        .instance("selected neighbours", if shaped {
        "each selected row stands apart, with the corners and the margin of list.highlight(SELECTED) the theme states: the showcase leaves out ListItem::selected_neighbors, which would square the corners that face each other (gpui-component/list/list_item.rs, ListItem::render)"
    } else {
        "a run of selected rows is drawn as one block: a row squares its corners where the row before or after it is selected too (gpui-component/list/list_item.rs, ListItem::render)"
    })
}

/// The Tree of several selected rows (`demo::data_kit::pick_tree`); its rows
/// report themselves (`data::tree_row`).
pub fn pick_tree(native: Option<&NtTheme>) -> WidgetInfo {
    let info = tree(native);
    // With the `widgets` feature the rows are `widgets::ListRow`s under a
    // theme, which keep their corners.
    let info = if cfg!(not(feature = "widgets")) && native.is_some_and(selected_row_shaped) {
        info.not_themeable("selected neighbours", "the corners list.highlight(SELECTED) states are square where two selected rows meet: the Tree tells each row of its selected neighbours after its closure built the row, and the row squares the corners between them over the style it was given (gpui-component/tree.rs, RenderOnce for Tree; gpui-component/list/list_item.rs, ListItem::render)")
    } else {
        info
    };
    info
        .variant("several rows selectable")
        .instance("selection", "a click selects one row and opens or closes a folder, Ctrl+click (Cmd+click on macOS) adds or removes one and opens nothing, Shift+click and Shift with Up and Down select a range, Ctrl+A (Cmd+A on macOS) every row, those in closed folders too (gpui-base/tree.rs, TreeState::multiple)")
}
