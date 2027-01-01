//! What the Data page's samples of `demo::list_kit` report about
//! themselves.

use gpui_component::theme::Theme;
use native_theme::ResolvedTheme as NtTheme;

use super::{
    WidgetInfo, claim,
    data::{list_fill, list_item, scrollbar_room, table_bars, table_frame},
    data_kit::kit_table,
};
use crate::demo::{ListRowState, list_kit::LOADING_TIME};

/// `info`, of a view the Load button sets loading, with how long it loads.
fn loads(info: WidgetInfo) -> WidgetInfo {
    info.instance(
        "loading",
        format!(
            "for {} seconds from a press of Load, a time of the showcase's own: it has nothing to load",
            LOADING_TIME.as_secs()
        ),
    )
}

/// The List of `rows` rows, one of them a separator
/// (`demo::list_kit::separated_list`).
pub fn separated_list(native: Option<&NtTheme>, rows: usize) -> WidgetInfo {
    loads(list_fill(
        WidgetInfo::new("List").variant("with a separator item"),
        native,
        false,
    ))
    .instance(
        "rows",
        format!("{rows}, the third a ListSeparatorItem; each reports itself"),
    )
}

/// An item of [`separated_list`] reading `label`, marked `state`, keeping
/// `gutter` clear for the scrollbar; `styled` where it takes
/// `geometry::list_item`.
pub fn folder_row(
    t: &Theme,
    label: &str,
    state: ListRowState,
    styled: bool,
    gutter: Option<gpui::Pixels>,
) -> WidgetInfo {
    list_item(t, label, state, styled, scrollbar_room(styled, gutter))
}

/// The `ListSeparatorItem` of [`separated_list`], reading `label`.
pub fn separator_row(t: &Theme, label: &str) -> WidgetInfo {
    WidgetInfo::new("ListSeparatorItem")
        .color(claim(
            "text",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/list/list_item.rs:248",
        ))
        .not_themeable("padding", "py_1 and px_3, in rems, and the font text_base: a ListItem's own, which it is built on, disabled. It takes children alone, no style, though it holds one (gpui-component/list/separator_item.rs, ListSeparatorItem), so neither geometry::list_item nor a line of the theme's reaches it")
        .instance("text", label.to_string())
        .instance("selection", "none: a disabled ListItem takes no click, and the delegate says so to the keys (ListDelegate::is_item_disabled)")
}

/// The placeholder bars a loading List or DataTable draws, a full one and a
/// pale one.
fn bars(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.color(claim(
        "bars",
        "skeleton",
        t.skeleton,
        "gpui-component/skeleton.rs:46",
    ))
    .color(claim(
        "pale bars, skeleton at 50%",
        "skeleton",
        t.skeleton.opacity(0.5),
        "gpui-component/skeleton.rs:44",
    ))
    .not_themeable("bars' shape", "square, of fixed lengths in rems: the Skeletons are upstream's own, with no corner set, and the loading view takes no style (gpui-component/list/loading.rs and table/loading.rs); a delegate can draw its own view in its place (render_loading)")
    .not_themeable("bars' pulse", "a 2s literal, held still under reduced motion (gpui-component/skeleton.rs, RenderOnce for Skeleton)")
}

/// The List of [`separated_list`] while it loads.
pub fn loading_list(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    loads(bars(
        list_fill(WidgetInfo::new("List").variant("loading"), native, false),
        t,
    ))
    .instance("rows", "three placeholders of two bars, the lower pale, in place of its items, while ListDelegate::loading is true (gpui-component/list/loading.rs, Loading)")
}

/// The DataTable that the Load button sets loading, while it does not load
/// (`demo::list_kit::loading_table`).
pub fn loaded_table(
    t: &Theme,
    size: [usize; 2],
    striped: bool,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    loads(kit_table(t, size, striped, native, "loaded"))
        .color(claim(
            "right-clicked row's outline",
            "selection",
            t.selection,
            "gpui-component/table/state.rs:4403",
        ))
        .instance(
            "selection",
            "none: TableState::row_selectable and TableState::col_selectable are false",
        )
}

/// The DataTable of [`loaded_table`] while it loads, framed and barred by
/// the installed theme `native`.
pub fn loading_table(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let (info, framed) = table_frame(WidgetInfo::new("DataTable").variant("loading"), t, native);
    let info = if framed {
        info
    } else {
        info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
    };
    loads(bars(table_bars(info, native.is_some(), framed), t))
        .color(claim(
            "placeholder header's bg",
            "table_head",
            t.table_head,
            "gpui-component/table/loading.rs:63",
        ))
        .color(claim(
            "row line",
            "table_row_border",
            t.table_row_border,
            "gpui-component/table/loading.rs:65",
        ))
        .instance("rows", "placeholders in place of its header and its rows while TableDelegate::loading is true, the header's bars pale (gpui-component/table/loading.rs, Loading)")
}
