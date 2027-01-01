//! What the Data page's widgets report about themselves (showcase-app spec §3.4).

use gpui_component::{Colorize as _, attachment::AttachmentStatus, theme::Theme};

use native_theme::{ResolvedTheme as NtTheme, WidgetState};
use native_theme_gpui::{fill_of, state_fill_of, state_text_color_of, text_color_of};

use super::{
    ColorClaim, LINE_AT_THE_MULTIPLIER, WidgetInfo,
    chrome::{GhostContent, ghost_colours, input_background},
    claim, drawn_font, edge_claim, px_text, radius_of, state_stroke_color_of, stated, stated_claim,
    stroke_color_of, stroke_width_of,
};
use crate::demo::{
    AvatarKind, BodyRow, BubbleKind, GRID_HIDDEN, HeadState, ListRowState, SEPARATOR_UNFILLED,
    TableLineWidths, inactive_selection_differs,
};
use crate::support::SampleIcon;

/// A `DescriptionList` of `items` items, `columns` wide, bordered as upstream
/// draws it by default.
pub fn description_list(t: &Theme, items: usize, columns: usize) -> WidgetInfo {
    WidgetInfo::new("DescriptionList")
        .color(claim(
            "label bg",
            "description_list_label",
            t.description_list_label,
            "gpui-component/description_list.rs:348",
        ))
        .color(claim(
            "label text",
            "description_list_label_foreground",
            t.description_list_label_foreground,
            "gpui-component/description_list.rs:332",
        ))
        // A value is a plain div of text (description_list.rs:359-364), so it
        // takes the colour the showcase sets on its window.
        .color(claim(
            "value text, inherited",
            "foreground",
            t.foreground,
            "showcase",
        ))
        .color(claim(
            "border",
            "border",
            t.border,
            "gpui-component/description_list.rs:302",
        ))
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("layout spacing", "per Size, in literal px (description_list.rs, DescriptionList), and the label column defaults to 120px -- a width DescriptionList::label_width does take")
        .not_themeable("label height", "since GPUI Kit 0.13.0 a label cell is as tall as its own text, so its fill and its divider end short of a row that a taller value makes: the label and its item are h_full in a centred row (gpui-component/description_list.rs, DescriptionList), and taffy 0.16.1 no longer resolves a percentage against a height that comes from the box's own content (taffy 0.16.1 src/compute/flexbox.rs: known_cross_size_is_definite)")
        .instance("items", format!("{items}, in {columns} columns"))
}

/// The Data page's `DataTable`: its frame and fill. Its rows report
/// themselves (`data_table_row`). `styled` where a native theme is installed,
/// so the table takes `native_theme_gpui::geometry::data_table_size` and its container
/// `native_theme_gpui::geometry::table`; `header` where the theme states
/// `list.header(NONE).min_size[1]`, which the header row takes through
/// `native_theme_gpui::geometry::list_header_height`. Their geometry lines are recorded
/// where `demo::data_table` applies them.
pub fn data_table(
    t: &Theme,
    rows: usize,
    columns: usize,
    styled: bool,
    header: bool,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let parted = table_parts_theme(native);
    let striped = parted.is_none_or(|r| r.list.alternate_rows == Some(true));
    let (info, framed) = table_frame(WidgetInfo::new("DataTable"), t, native);
    let info = match (striped, framed || kit_lined(native)) {
        (true, true) => info.variant("striped, bordered"),
        (true, false) => info.variant("striped"),
        (false, true) => info.variant("bordered"),
        (false, false) => info,
    };
    // Below the last row a striped table fills its height with a decoration
    // of its body, which takes no pointer and so reports nothing itself.
    let info = if striped {
        info.color(claim(
            "stripe below the rows",
            "table_even",
            t.table_even,
            "gpui-component/table/state.rs:4623",
        ))
        .color(claim(
            "line below the rows",
            "table_row_border",
            t.table_row_border,
            "gpui-component/table/state.rs:4624",
        ))
        .not_themeable("rows below the data", "a striped table fills the room below its last row a row's height at a time, the last cut off at the body's bottom: every other row in the stripe, each with the line along its lower edge, and the line along the last row's lower edge where that row draws none (table/stripe_fill.rs, StripeFill); no cells, no hover, no press")
    } else {
        info
    };
    if parted.is_some() {
        return data_table_rest(
            info.config("parts", "the header cells, rows and cells are native_theme_gpui::widgets::TableParts' (native-theme-gpui/widgets/table_parts.rs, TableParts), each reporting itself; striped where list.alternate_rows is true (TableParts::stripes)")
                .instance("sortable", "every column, by a click anywhere on its header cell: the first click sorts it ascending, each further one the other way, never back to unsorted, one column at a time, as a Qt header section steps its sort (not measured), and the showcase sorts its rows to match (SampleTableDelegate::step_sort); a sorting click selects no column, as a QTableView with sorting on does not (not measured);gpui-component's own sort buttons, and its sort by several keys, are left out, as no column is sortable for it"),
            [rows, columns],
            styled,
            header,
            framed,
        );
    }
    let info = info
        .color(claim(
            "sort button icon",
            "secondary_foreground",
            t.secondary_foreground,
            "gpui-component/table/state.rs:3498",
        ))
        .color(claim(
            "sort button hover",
            "secondary",
            t.secondary,
            "gpui-component/table/state.rs:3490",
        ))
        .color(claim(
            "sort button pressed",
            "secondary_active",
            t.secondary_active,
            "gpui-component/table/state.rs:3491",
        ))
        .color(claim(
            "sort button keyboard focus",
            "secondary_active",
            t.secondary_active,
            "gpui-component/table/state.rs:3470",
        ))
        .config(
            "sort button radius",
            format!("radius / 2: {}px", t.radius.as_f32() / 2.0),
        )
        .not_themeable("sort button", "dimmed to 50% opacity while its column is unsorted, and given opacity literals of 7 hovered, 1 pressed and 1 on keyboard focus (table/state.rs, render_sort_icon)")
        .not_themeable("sort priority", "the sort key's place, 1 for the first, beside the button's icon while its column is sorted: text_xs, a literal, in the header cell's own text colour (table/state.rs, render_sort_icon)")
        .not_themeable("own icons", super::own_icons("the sort button's ChevronsUpDown, SortAscending and SortDescending (table/state.rs, render_sort_icon)"))
        .instance("sortable", "the Role and Status columns, and the table sorts by several keys (table/state.rs, TableState::multi_sort): a click on a column's button sorts by that column alone, cycling descending, ascending and unsorted, a Shift+click adds the column as a further key or steps its own (table/state.rs, TableState::perform_sort), and the showcase sorts its rows to match; each button is a Tab stop (table/state.rs, render_sort_icon)");
    data_table_rest(info, [rows, columns], styled, header, framed)
}

/// Whether gpui-component draws its own line round a `DataTable` that no
/// `ViewFrame` holds, and rounds its corners: with no native theme, and
/// without the `widgets` feature where
/// `native_theme_gpui::geometry::data_table_bordered` says so.
fn kit_lined(native: Option<&NtTheme>) -> bool {
    #[cfg(feature = "widgets")]
    {
        framed_view(native).is_none()
    }
    #[cfg(not(feature = "widgets"))]
    {
        native.is_none_or(|r| native_theme_gpui::geometry::data_table_bordered(r).unwrap_or(true))
    }
}

/// `info` with the frame round a `DataTable` and the table's fill, and
/// whether the frame is `native_theme_gpui::widgets::ViewFrame`'s under
/// `native` (`demo::framed_table`) and not gpui-component's own line, if any
/// ([`kit_lined`]).
pub(super) fn table_frame(
    info: WidgetInfo,
    t: &Theme,
    native: Option<&NtTheme>,
) -> (WidgetInfo, bool) {
    #[cfg(feature = "widgets")]
    let framed = framed_view(native);
    #[cfg(not(feature = "widgets"))]
    let framed: Option<&NtTheme> = {
        let _ = native;
        None
    };
    let info = match framed {
        #[cfg(feature = "widgets")]
        Some(r) => view_frame(info, r, false),
        _ if kit_lined(native) => info
            .color(claim(
                "frame",
                "border",
                t.border,
                "gpui-component/table/data_table.rs:315",
            ))
            .config("border-radius", format!("radius: {}px", t.radius.as_f32())),
        _ => info,
    }
    .color(claim(
        "bg",
        "table",
        t.table,
        "gpui-component/table/data_table.rs:311",
    ));
    (info, framed.is_some())
}

/// What [`data_table`] says of every `DataTable`, its sort as it may be:
/// its geometry, its scroll bars, its focus, its rows and its columns.
fn data_table_rest(
    info: WidgetInfo,
    [rows, columns]: [usize; 2],
    styled: bool,
    header: bool,
    framed: bool,
) -> WidgetInfo {
    let info = info.not_themeable(
        "geometry",
        "DataTable is not Styled (table/data_table.rs: DataTable impls \
                         Sizable and RenderOnce, not Styled); \
                         a theme reaches it only through its Size, its header row \
                         height (table/data_table.rs, DataTable::header_row_height) \
                         and the text its container gives the cells",
    );
    let info = if styled && header {
        info
    } else if styled {
        info.not_themeable("header height", "the body rows' height: the theme states no list.header(NONE).min_size[1], and a header row height left unset matches the body rows (table/state.rs, header_row_height)")
    } else {
        info.not_themeable("row height", "upstream's Medium 32px: with no native theme installed nothing states list.row(NONE).min_size[1] (sizing.rs, table_row_height)")
            .not_themeable("text", "text_sm, which a Medium cell sets on itself (sizing.rs, table_cell_size)")
    };
    table_bars(info, styled, framed)
        .instance("rows", format!("{rows} rows of {columns} columns from the delegate, each reporting itself; a click selects a row"))
        .instance("columns", "a click on a header selects its column, whose cells then take table_active (table/state.rs, TableState::render_col_wrap)")
        .instance("right-clicked cell", "none: the outline, table_active_border at 50% (table/state.rs, render_scrollable_cell: line 4237), is drawn only round a right-clicked cell of a cell_selectable table, and this one keeps cell_selectable off (table/state.rs, TableState::new: line 620) because selecting cells instead of rows would change the row panels")
}

/// `info` with the scroll bars of a `DataTable` and what shows its keyboard
/// focus: `styled` where a native theme is installed, `framed` as
/// [`table_frame`] says.
pub(super) fn table_bars(info: WidgetInfo, styled: bool, framed: bool) -> WidgetInfo {
    #[cfg(not(feature = "widgets"))]
    let _ = styled;
    #[cfg(feature = "widgets")]
    let info = info.config("scroll bars", if styled {
        "native_theme_gpui::widgets::ScrollBars round the table, on TableState's vertical_scroll_handle and horizontal_scroll_handle, the table's own turned off (table/data_table.rs, DataTable::scrollbar_visible): the track scrollbar.track(NONE; orientation=…) and the handle scrollbar.thumb(NONE; orientation=…), with UNFOCUSED_VIEW while the table has not the focus, which a press on the bar gives it, HOVER_WITHIN with the pointer on the bar, HOVER on the handle and PRESSED while it is held, the track scrollbar.track(NONE; orientation=Vertical).min_size[0] wide. Where scrollbar.overlay_mode is false each bar stands in a strip beside the table while its handle has something to scroll, the vertical one from the table's top, beside the header (as Qt lays out a scroll area; not measured), the corner square scrollbar.track(NONE; orientation=Vertical).fill; where it is true each lies over its handle's viewport, the rows below the header (native-theme-gpui/widgets/scroll_bar.rs, ScrollBars)"
    } else {
        "native_theme_gpui::widgets::ScrollBars round the table, which with no native theme installed are gpui-base's own Scrollbar over the table (native-theme-gpui/widgets/scroll_bar.rs, ScrollBars)"
    });
    if framed {
        info.config("keyboard focus", "its frame's: list.container(FOCUSED)'s line where the theme states one for it, and its focus indicator; where it states neither, and no focus of list.row's own, which its current row then has, focus_ring round the frame while the focus followed a key (native-theme-gpui/widgets/view_frame.rs, ViewFrame); gpui-component's own, `ring` round the table, is turned off (table/data_table.rs, DataTable::focus_ring)")
    } else {
        info.config("keyboard focus", "a focused DataTable takes `ring` while the last input was a key press, so a click alone shows none of it, an arrow key after the click does, and a mouse move takes it away: its edge in `ring`, with the focus ring outside it where the theme's focus_ring is on (gpui-component/styled.rs:395-455, focus_style); DataTable::new turns it on (table/data_table.rs:138, 318-325)")
    }
}

/// The theme `native` where the Data page's `DataTable` draws its parts
/// through `native_theme_gpui::widgets::TableParts` under it: with the
/// `widgets` feature, where `TableParts::new` maps it.
fn table_parts_theme(native: Option<&NtTheme>) -> Option<&NtTheme> {
    #[cfg(feature = "widgets")]
    {
        native.filter(|r| {
            native_theme_gpui::widgets::TableParts::new(r, gpui_component::Size::default()).is_ok()
        })
    }
    #[cfg(not(feature = "widgets"))]
    {
        let _ = native;
        None
    }
}

/// `info` with what a row of `native_theme_gpui::widgets::TableParts::row`
/// paints under `r`: selected where `shown`, its fill, its cells' text and
/// its outline under the pointer, at `list.highlight` and
/// `list.item_label` with `SELECTED`; unselected, its outline under the
/// pointer; each with `UNFOCUSED_VIEW` where the table has not the focus
/// (`unfocused`). A stripe and component's row are claimed by the caller.
fn parted_row(info: WidgetInfo, r: &NtTheme, shown: bool, unfocused: bool) -> WidgetInfo {
    let width = |s: WidgetState| stroke_width_of(&r.list.highlight(s));
    match (shown, unfocused) {
        (true, false) => info
            .colors(stated_claim(
                "selected bg",
                "list.highlight(SELECTED).fill",
                fill_of(
                    &r.list.highlight(WidgetState::SELECTED),
                    "list.highlight(SELECTED).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.item_label(SELECTED).color",
                text_color_of(&r.list.item_label(WidgetState::SELECTED)),
                "showcase",
            ))
            .colors(edge_claim(
                "hovered edge",
                "list.highlight(SELECTED|HOVER).stroke.color",
                state_stroke_color_of(
                    &r.list.highlight(WidgetState::SELECTED | WidgetState::HOVER),
                ),
                width(WidgetState::SELECTED | WidgetState::HOVER),
                "showcase",
            )),
        (true, true) => info
            .colors(stated_claim(
                "selected bg",
                "list.highlight(SELECTED|UNFOCUSED_VIEW).fill",
                fill_of(
                    &r.list
                        .highlight(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                    "list.highlight(SELECTED|UNFOCUSED_VIEW).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.item_label(SELECTED|UNFOCUSED_VIEW).color",
                text_color_of(
                    &r.list
                        .item_label(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                ),
                "showcase",
            ))
            .colors(edge_claim(
                "hovered edge",
                "list.highlight(SELECTED|UNFOCUSED_VIEW|HOVER).stroke.color",
                state_stroke_color_of(&r.list.highlight(
                    WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER,
                )),
                width(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER),
                "showcase",
            )),
        (false, false) => info.colors(edge_claim(
            "hovered edge",
            "list.highlight(HOVER).stroke.color",
            state_stroke_color_of(&r.list.highlight(WidgetState::HOVER)),
            width(WidgetState::HOVER),
            "showcase",
        )),
        (false, true) => info.colors(edge_claim(
            "hovered edge",
            "list.highlight(UNFOCUSED_VIEW|HOVER).stroke.color",
            state_stroke_color_of(
                &r.list
                    .highlight(WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER),
            ),
            width(WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER),
            "showcase",
        )),
    }
}

/// The `DataTable`'s header row, its cells drawn by
/// `native_theme_gpui::widgets::TableParts::head_cell` under `native` where
/// it maps it ([`table_parts_theme`]).
pub fn data_table_header(t: &Theme, columns: &str, native: Option<&NtTheme>) -> WidgetInfo {
    if let Some(r) = table_parts_theme(native) {
        return WidgetInfo::new("DataTable row")
            .variant("header")
            .colors(stated_claim(
                "bg",
                "list.header(NONE).fill",
                fill_of(&r.list.header(WidgetState::NONE), "list.header(NONE).fill"),
                "showcase",
            ))
            .colors(stated_claim(
                "hovered bg",
                "list.header(HOVER).fill",
                state_fill_of(&r.list.header(WidgetState::HOVER), "list.header(HOVER).fill"),
                "showcase",
            ))
            .colors(stated_claim(
                "pressed bg",
                "list.header(PRESSED).fill",
                state_fill_of(
                    &r.list.header(WidgetState::PRESSED),
                    "list.header(PRESSED).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.header_label(NONE).color",
                text_color_of(&r.list.header_label(WidgetState::NONE)),
                "showcase",
            ))
            .colors(stated_claim(
                "separator",
                "list.header_separator(NONE).fill",
                fill_of(
                    &r.list.header_separator(WidgetState::NONE),
                    "list.header_separator(NONE).fill",
                ),
                "showcase",
            ))
            .config("cells", "each a native_theme_gpui::widgets::TableParts::head_cell over the whole of gpui-component's cell, its padding included, which a click anywhere on sorts: list.header, hovered and pressed as it sorts, at list.header(SELECTED) while a row is selected, as a QTableView highlights its sections; list.header_separator down its right edge, separator.thickness wide and at least one device pixel, after every section but the last, as Breeze draws it; the title in list.header_label, aligned by list.header_align; a sorted column's arrow marks.arrow at list.sort_arrow's size and stroke, else combo_box.chevron's, in list.sort_arrow's colour, else the title's, list.sort_arrow_gap after the title, pointing up for an ascending sort where list.ascending_arrow_up is true; where the theme states no arrow, gpui-component's own icon of the sort, ChevronsUpDown at half opacity in a column that sorts and is not sorted (native-theme-gpui/widgets/table_parts.rs, HeadCell)")
            .config("unstated lines", "where the theme states no list.header_separator and list.grid_shown is not false, gpui-component's: 1px of list.grid_color between the titles, and 1px of colors.window.border along the header's foot where list.header states no line either (native-theme-gpui/widgets/table_parts.rs, TableParts)")
            .not_themeable("separator at a resizable column's edge", "gpui-component paints its own 1px line in table_row_border, the grid's colour, border under the pointer, at a resizable column's right edge after the cell (table/state.rs, render_resize_handle); the table is in a widgets::TableLayer, and without gpui-component's border, so list.header_separator is drawn over that line")
            .not_themeable("bottom line", "gpui-component draws a 1px line in border along the header row's lower edge (table/state.rs, render_table_header, border_b_1), outside the cell, whose content gpui-component clips (render_cell, overflow_hidden), so a header cell cannot cover it, and list.header's own bottom line lies above it, two lines where Breeze draws one")
            .instance("columns", columns.to_string());
    }
    WidgetInfo::new("DataTable row")
        .variant("header")
        .color(claim(
            "bg",
            "table_head",
            t.table_head,
            "gpui-component/table/state.rs:3761",
        ))
        .color(claim(
            "text",
            "table_head_foreground",
            t.table_head_foreground,
            "gpui-component/table/state.rs:3762",
        ))
        .instance("columns", columns.to_string())
        .instance("corners", "a bordered DataTable rounds the header's parts at its top corners at the theme's radius less 1px, so the head's fill meets the inside of the border (gpui-component/table/state.rs:3383-3387, header_corner_radius); the Data page's table is bordered where no frame of the connector's holds it (native_theme_gpui::widgets::TablePlace::bordered), without the widgets feature where the theme states a line round a list (native_theme_gpui::geometry::data_table_bordered)")
}

/// Whether `r` states Qt's item views, whose cell alone the pointer lights
/// and whose disabled rows answer it.
fn qt_item_view(r: &NtTheme) -> bool {
    r.list.interaction == Some(native_theme::ListInteraction::QtItemView)
}

/// What the pointer lights in a table that selects rows, under `r`.
fn hover_reach(r: &NtTheme) -> &'static str {
    if qt_item_view(r) {
        "lights the cell under it alone, as the theme states list.interaction QtItemView (native-theme-gpui/widgets/table_parts.rs, TableParts::cell)"
    } else {
        "lights the row, which a click selects, as the theme states no list.interaction QtItemView (native-theme-gpui/widgets/table_parts.rs, TableParts::row)"
    }
}

/// One of the delegate's rows of the `DataTable` as the table paints it,
/// reading `cells`.
pub fn data_table_row(
    t: &Theme,
    body: BodyRow,
    cells: Option<String>,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let shown = body.selected && body.selection_shown;
    let mut states = Vec::new();
    if body.striped {
        states.push("striped");
    }
    if shown {
        states.push("selected");
    } else if body.selected {
        states.push("selected, not shown");
    }
    if body.right_clicked {
        states.push("right-clicked");
    }
    if body.disabled {
        states.push("disabled");
    }
    let info = WidgetInfo::new("DataTable row");
    let info = if states.is_empty() {
        info
    } else {
        info.variant(states.join(", "))
    };
    let parted = table_parts_theme(native);
    // The selected fill is painted after the stripe, so it covers it. It is
    // table_active because gpui-base's ListSettings::active_highlight defaults
    // to true (list_settings.rs:15) and the connector never sets it; a row of
    // `TableParts::row` lays `list.highlight` at its state over it, which
    // `parted_row` claims.
    let off = parted.filter(|_| body.disabled);
    let info = if off.is_some() || (parted.is_some() && shown) {
        info
    } else if shown {
        info.color(claim(
            "selected bg",
            "table_active",
            t.table_active,
            "gpui-component/table/state.rs:4365",
        ))
    } else if body.striped {
        info.color(claim(
            "stripe",
            "table_even",
            t.table_even,
            "gpui-component/table/state.rs:4317",
        ))
    } else {
        info.color(claim(
            "bg, the table's",
            "table",
            t.table,
            "gpui-component/table/data_table.rs:311",
        ))
    };
    let info = match (off, parted) {
        (Some(r), _) => disabled_table_row(info, r, body.striped, body.unfocused),
        (None, Some(r)) => parted_row(info, r, shown, body.unfocused),
        (None, None) => info,
    };
    // A cell is the delegate's plain text, and neither the table nor its
    // rows set a body text colour (table/state.rs, TableState::
    // render_table_row), so the text is the colour the showcase sets on its
    // window; a selected row's cells drawn by `TableParts::cell` letter it
    // `list.item_label(SELECTED)`, at its view's focus (`parted_row`).
    let lettered =
        off.is_some_and(|r| text_color_of(&r.list.item_label(WidgetState::DISABLED)).is_some());
    let info = if lettered || (parted.is_some() && shown) {
        info
    } else {
        info.color(claim(
            "text, inherited",
            "foreground",
            t.foreground,
            "showcase",
        ))
    };
    let info = match parted.filter(|_| off.is_none()) {
        Some(r) => info.config("pointer", hover_reach(r)),
        None => info,
    };
    let grid_off = parted.is_some_and(|r| r.list.grid_shown == Some(false));
    let info = match parted.map(|r| r.list.grid_shown) {
        Some(Some(true)) => info.config("grid", "each cell's right edge a line 1px wide in list.grid_color, the width of gpui-component's row line; the lower edge is the row's (native-theme-gpui/widgets/table_parts.rs, TableParts::cell)"),
        Some(Some(false)) => info.not_themeable("bottom border", "none: list.grid_shown is false (native-theme-gpui/widgets/table_parts.rs, TableParts::row)"),
        _ => info,
    };
    let info = if parted.is_some() {
        info.config("current cell", "the table's current cell, kept apart from its selection as a Qt table view that selects rows keeps its current index: (0, 0) when the table takes the focus with none, the clicked cell, its row selected; a press on a column's header, below the rows or on a scroll bar changes neither the current cell nor the selection; the arrow keys, Home, End, Page Up and Page Down (by the rows wholly in view), Tab and Shift+Tab move it and select its row; Control with a key or a press turns the row it reaches over, unselected where it was selected, else selected; while the table has the focus and its row is unselected, list.item_focus at FOCUSED frames it (kde-more.md K271, K274, K276, K277; native-theme-gpui/widgets/table.rs, TablePlace; native-theme-gpui/widgets/table_parts.rs, TableParts::cell)")
    } else {
        info
    };
    let info = if off.is_some() {
        info
    } else if body.selected || body.right_clicked {
        info.not_themeable("hover", "none: the table gives its selected row and its right-clicked row no hover (table/state.rs, TableState::render_table_row)")
    } else {
        info.color(claim(
            "hover",
            "table_hover",
            t.table_hover,
            "gpui-component/table/state.rs:4323",
        ))
    };
    let info = if body.right_clicked {
        info.color(claim(
            "right-click frame",
            "selection",
            t.selection,
            "gpui-component/table/state.rs:4403",
        ))
        .not_themeable("bottom border", "transparent while the row is right-clicked, under the frame drawn around it (table/state.rs, TableState::render_table_row)")
    } else if grid_off {
        info
    } else {
        let info = info.color(claim(
            "bottom border",
            "table_row_border",
            t.table_row_border,
            "gpui-component/table/state.rs:4315",
        ));
        if body.last && !body.selected {
            info.not_themeable("last border", "the last row's bottom border is drawn only while the rows leave room below them or the row is selected (table/state.rs, TableState::render_table_row)")
        } else {
            info
        }
    };
    let info = if body.selected && !body.selection_shown {
        info.instance("selection", "the table's selected row, painted as any other while a column is selected (table/state.rs, TableState::render_table_row)")
    } else {
        info
    };
    match cells {
        Some(cells) => info.instance("cells", cells),
        None => info,
    }
}

/// The declarative `Table`, refined by `geometry::table`, holding `rows` body
/// rows. Its geometry line is recorded where `demo::table` applies the
/// builder.
pub fn table(t: &Theme, rows: usize) -> WidgetInfo {
    WidgetInfo::new("Table")
        .color(claim(
            "bg",
            "table",
            t.table,
            "gpui-component/table/table.rs:135",
        ))
        .not_themeable("cell padding", "inner (Tier U)")
        .instance("rows", format!("a header and {rows} body rows, written out rather than driven by a delegate; each reports itself"))
}

/// The declarative `Table`'s `TableHeader`, reading `columns`.
pub fn table_header(t: &Theme, columns: &str) -> WidgetInfo {
    WidgetInfo::new("TableHeader")
        .color(claim(
            "header bg",
            "table_head",
            t.table_head,
            "gpui-component/table/table.rs:287",
        ))
        .color(claim(
            "header text",
            "table_head_foreground",
            t.table_head_foreground,
            "gpui-component/table/table.rs:288",
        ))
        .color(claim(
            "row border",
            "table_row_border",
            t.table_row_border,
            "gpui-component/table/table.rs:291",
        ))
        .instance("columns", columns.to_string())
}

/// A body `TableRow` of the declarative `Table`, reading `cells`; `first` is
/// whether it is the body's first row.
pub fn table_row(t: &Theme, first: bool, cells: &str) -> WidgetInfo {
    let info = WidgetInfo::new("TableRow")
        .color(claim(
            "bg, the table's",
            "table",
            t.table,
            "gpui-component/table/table.rs:135",
        ))
        // Neither the Table nor the row sets a text colour, and
        // geometry::table carries no colour (native-theme-gpui geometry.rs,
        // table), so the text is the colour the showcase sets on its window.
        .color(claim(
            "text, inherited",
            "foreground",
            t.foreground,
            "showcase",
        ));
    let info = if first {
        info.not_themeable("top border", "none: a TableRow draws a top border from its parent's second row on (table/table.rs, TableRow), and the header's bottom border is above this one")
    } else {
        info.color(claim(
            "top border",
            "table_row_border",
            t.table_row_border,
            "gpui-component/table/table.rs:522",
        ))
    };
    info.instance("cells", cells.to_string())
}

/// The declarative `Table`'s `TableFooter`, its one row reading `cells`.
pub fn table_footer(t: &Theme, cells: &str) -> WidgetInfo {
    WidgetInfo::new("TableFooter")
        .color(claim(
            "footer bg",
            "table_foot",
            t.table_foot,
            "gpui-component/table/table.rs:428",
        ))
        .color(claim(
            "footer text",
            "table_foot_foreground",
            t.table_foot_foreground,
            "gpui-component/table/table.rs:429",
        ))
        .color(claim(
            "top border",
            "table_row_border",
            t.table_row_border,
            "gpui-component/table/table.rs:431",
        ))
        .instance("cells", cells.to_string())
}

/// The declarative `Table`'s `TableCaption`, reading `caption`.
pub fn table_caption(t: &Theme, caption: &str) -> WidgetInfo {
    WidgetInfo::new("TableCaption")
        .color(claim(
            "bg, the table's",
            "table",
            t.table,
            "gpui-component/table/table.rs:135",
        ))
        .color(claim(
            "text",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/table/table.rs:775",
        ))
        .not_themeable("text", "text_sm, centred: rems, so the platform's font, and settable, a TableCaption applying the caller's refinement last; native-theme states no caption of a table (table/table.rs, RenderOnce for TableCaption)")
        .instance("text", caption.to_string())
}

/// The Basic page's table frame the showcase draws as the installed 0.8.0
/// theme `r` states a list (`demo::files_table`), holding a header and
/// `rows` body rows; `native_theme_gpui::geometry::list` frames and fills it, whose line
/// the caller records.
pub fn native_table_frame(r: &NtTheme, rows: usize) -> WidgetInfo {
    let width = stroke_width_of(&r.list.container(WidgetState::NONE));
    let info = WidgetInfo::new("Table")
        .variant("drawn by the showcase")
        .colors(stated_claim(
            "bg",
            "list.container(NONE).fill",
            fill_of(
                &r.list.container(WidgetState::NONE),
                "list.container(NONE).fill",
            ),
            "native-theme-gpui/mapping/builders.rs:175",
        ))
        .colors(edge_claim(
            "edge",
            "list.container(NONE).stroke.color",
            stroke_color_of(&r.list.container(WidgetState::NONE)),
            width,
            "native-theme-gpui/mapping/builders.rs:173",
        ));
    let info = match width.filter(|width| *width > 0.0) {
        Some(width) => info.config(
            "edge",
            format!(
                "list.container(NONE).stroke at {}px, round the header and the rows",
                px_text(width)
            ),
        ),
        None => info.config("edge", "none: list.container(NONE).stroke.width is 0"),
    };
    // The frame clips the rows to its corners whether or not it draws an
    // edge, at the radius native_theme_gpui::geometry::list rounds it with.
    let info = match radius_of(&r.list.container(WidgetState::NONE)) {
        Some(radius) => info.config(
            "corners",
            format!(
                "list.container(NONE).corners, {}px, which the header and the rows are clipped to",
                px_text(radius.max(0.0))
            ),
        ),
        None => info,
    };
    info.config("why drawn", "upstream's Table fills itself with the table token and rules every row after the first with table_row_border (table/table.rs, Table and TableRow), so list.highlight(SELECTED).fill, list.item_label(SELECTED).color, list.highlight(HOVER), list.item_label(HOVER) and list.grid_color would have no receiver there")
        .instance("rows", format!("a header and {rows} body rows, written out rather than driven by a delegate; each reports itself"))
}

/// The header row of the Basic page's table the showcase draws as the
/// installed 0.8.0 theme `r` states a list (`demo::files_table`), reading
/// `columns`, its sections at `head` (`demo::HeadState`). Its geometry
/// line is recorded where `demo::files_table` applies
/// `native_theme_gpui::geometry::list_header_height`.
pub fn native_table_header(r: &NtTheme, columns: &str, head: HeadState) -> WidgetInfo {
    let (homes, state) = (head.homes(), head.state());
    let info = WidgetInfo::new("Table header").variant("drawn by the showcase");
    let info = match head {
        HeadState::Rest => info
            .colors(stated_claim(
                "bg",
                "list.header(NONE).fill",
                fill_of(&r.list.header(WidgetState::NONE), "list.header(NONE).fill"),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.header_label(NONE).color",
                text_color_of(&r.list.header_label(WidgetState::NONE)),
                "showcase",
            ))
            .colors(stated_claim(
                "hovered section bg",
                "list.header(HOVER).fill",
                state_fill_of(
                    &r.list.header(WidgetState::HOVER),
                    "list.header(HOVER).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "pressed section bg",
                "list.header(PRESSED).fill",
                state_fill_of(
                    &r.list.header(WidgetState::PRESSED),
                    "list.header(PRESSED).fill",
                ),
                "showcase",
            )),
        HeadState::Selected => info
            .colors(stated_claim(
                "bg",
                "list.header(SELECTED).fill",
                fill_of(
                    &r.list.header(WidgetState::SELECTED),
                    "list.header(SELECTED).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.header_label(SELECTED).color",
                text_color_of(&r.list.header_label(WidgetState::SELECTED)),
                "showcase",
            ))
            .colors(stated_claim(
                "hovered section bg",
                "list.header(SELECTED|HOVER).fill",
                state_fill_of(
                    &r.list.header(WidgetState::SELECTED | WidgetState::HOVER),
                    "list.header(SELECTED|HOVER).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "pressed section bg",
                "list.header(SELECTED|PRESSED).fill",
                state_fill_of(
                    &r.list.header(WidgetState::SELECTED | WidgetState::PRESSED),
                    "list.header(SELECTED|PRESSED).fill",
                ),
                "showcase",
            )),
    };
    let stated = |s: WidgetState, home| {
        state_fill_of(&r.list.header(state | s), home).is_ok_and(|fill| fill.is_some())
    };
    let hovered = stated(WidgetState::HOVER, homes.hover);
    let pressed = stated(WidgetState::PRESSED, homes.pressed);
    let info = if !pressed && hovered {
        info.config(
            "pressed section bg",
            format!(
                "the hovered section's fill, {}: no rule states {}, and a pressed section is under the pointer",
                homes.hover, homes.pressed
            ),
        )
    } else {
        info
    };
    let sections = if hovered || pressed {
        format!(
            "each of the two is filled on its own while hovered ({}) and while pressed ({}, else the hovered fill), rounded by the frame's inner radius where it meets the frame; gpui-component's own table header has no hover or pressed state (gpui-component/table/state.rs, render_th), so the showcase draws it",
            homes.hover, homes.pressed
        )
    } else {
        format!(
            "none hovered or pressed: no rule states {} or {}, so a section keeps the header's fill, as gpui-component's own table header, which has no hover or pressed state, does (gpui-component/table/state.rs, render_th)",
            homes.hover, homes.pressed
        )
    };
    let selected = match head {
        HeadState::Selected => {
            "SELECTED: a row is selected, so each section holds a selected cell, which a QTableView draws at its selected look (kde-more.md K248)"
        }
        HeadState::Rest => "at rest: no row is selected",
    };
    let lines = "a line inside its bottom edge, under the header, and one down the first column's right edge, laid over the header's and a section's fill; the second section, the last, has none of its own (platform-facts §2.15)";
    let titles = match r.list.header_align {
        Some(native_theme::TitleAlign::Center) => {
            "in the middle of their sections, list.header_align"
        }
        Some(native_theme::TitleAlign::End) => "at the end of their sections, list.header_align",
        Some(_) => "at the start of their sections, list.header_align",
        None => {
            "at the start of their sections, as gpui-component's own: the theme states no list.header_align"
        }
    };
    let info = info
        .config("sections", sections)
        .config("titles", titles)
        .config("state", selected);
    let info = match fill_of(
        &r.list.header_separator(WidgetState::NONE),
        "list.header_separator(NONE).fill",
    ) {
        Ok(None) => header_grid_lines(info, r, lines, TableLineWidths::of(r, head)),
        Ok(Some(_)) | Err(_) => section_lines(info, r, lines, TableLineWidths::of(r, head)),
    };
    info.config(
        "font",
        format!(
            "{}: {}",
            homes.label,
            drawn_font(&r.list.header_label(state), LINE_AT_THE_MULTIPLIER)
        ),
    )
    .instance("columns", columns.to_string())
}

/// A body row of the Basic page's table the showcase draws as the installed
/// 0.8.0 theme `r` states a list (`demo::files_table`), reading `cells`;
/// `selected` is whether it is the selected row, and `t` the theme whose
/// `list_hover` a hovered row takes where `r` states no hover fill. The info
/// does not follow the pointer: a row that is not selected names the fill
/// and text it takes under the pointer beside the ones it rests in. Nor does
/// it follow the window's state: where the theme's unfocused selection has a
/// fill of its own, the selected row's names that pair beside the list's.
pub fn native_table_row(r: &NtTheme, t: &Theme, selected: bool, cells: &str) -> WidgetInfo {
    let info = WidgetInfo::new("Table row").variant(if selected {
        "drawn by the showcase, selected"
    } else {
        "drawn by the showcase"
    });
    // A selected row in a view without the focus, which the table never
    // takes (`demo::selection_pair`).
    let info = if selected {
        let info = info
            .colors(stated_claim(
                "bg",
                "list.highlight(SELECTED|UNFOCUSED_VIEW).fill",
                fill_of(
                    &r.list
                        .highlight(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                    "list.highlight(SELECTED|UNFOCUSED_VIEW).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.item_label(SELECTED|UNFOCUSED_VIEW).color",
                text_color_of(
                    &r.list
                        .item_label(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                ),
                "showcase",
            ))
            .config(
                "hover",
                "none: the selected row keeps its fill and text under the pointer",
            );
        if inactive_selection_differs(r).is_some() {
            let info = info
                .colors(stated_claim(
                    "bg, window not active",
                    "colors.selection.unfocused_background",
                    r.colors.selection.unfocused_background.map(stated),
                    "showcase",
                ))
                .colors(stated_claim(
                    "text, window not active",
                    "colors.selection.unfocused_foreground",
                    r.colors.selection.unfocused_foreground.map(stated),
                    "showcase",
                ));
            let text = if r.colors.selection.unfocused_foreground.is_some() {
                "lettered colors.selection.unfocused_foreground"
            } else {
                "lettered list.item_label(SELECTED|UNFOCUSED_VIEW).color, as the theme states no colors.selection.unfocused_foreground and gpui-component letters a selected row alike in either state (list/list_item.rs, ListItem::render)"
            };
            info.config(
                "window not active",
                format!("the row takes colors.selection.unfocused_background, {text}, while its window is not active, since the theme gives the unfocused selection a fill of its own (demo::selection_pair); this info names both pairs whatever the window's state"),
            )
        } else {
            info.config(
                "window not active",
                "the same pair: the theme states no colors.selection.unfocused_background other than colors.selection.background, and gpui-component paints a selected row alike in either state (list/list_item.rs, ListItem::render), so the row does not change with the window's state (demo::selection_pair)",
            )
        }
    } else {
        let info = info
            .colors(stated_claim(
                "bg, the frame's",
                "list.container(NONE).fill",
                fill_of(
                    &r.list.container(WidgetState::NONE),
                    "list.container(NONE).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.item_label(NONE).color",
                text_color_of(&r.list.item_label(WidgetState::NONE)),
                "showcase",
            ));
        let info = info.config(
            "pointer",
            if qt_item_view(r) {
                "lights the cell under it alone, as the theme states list.interaction QtItemView (demo::files_table, TableLook)"
            } else {
                "lights the row, as the theme states no list.interaction QtItemView (demo::files_table, TableLook)"
            },
        );
        let hovered = fill_of(
            &r.list.highlight(WidgetState::HOVER),
            "list.highlight(HOVER).fill",
        );
        let info = match hovered {
            Ok(Some(_)) | Err(_) => info.colors(stated_claim(
                "hovered bg",
                "list.highlight(HOVER).fill",
                fill_of(
                    &r.list.highlight(WidgetState::HOVER),
                    "list.highlight(HOVER).fill",
                ),
                "showcase",
            )),
            Ok(None) => info
                .color(claim(
                    "hovered bg",
                    "list_hover",
                    t.list_hover,
                    "gpui-component/list/list_item.rs:243",
                ))
                .config(
                    "hovered bg",
                    "list_hover, a hovered ListItem's own: the theme states no list.highlight(HOVER).fill (list/list_item.rs, ListItem::render)",
                ),
        };
        let info = match state_text_color_of(&r.list.item_label(WidgetState::HOVER)) {
            Some(_) => info.colors(stated_claim(
                "hovered text",
                "list.item_label(HOVER).color",
                state_text_color_of(&r.list.item_label(WidgetState::HOVER)),
                "showcase",
            )),
            None => info.config(
                "hovered text",
                "the row's own: no rule states list.item_label(HOVER).color, and a ListItem's hover sets its fill alone (list/list_item.rs, ListItem::render)",
            ),
        };
        let width = stroke_width_of(&r.list.highlight(WidgetState::HOVER));
        let info = info.colors(edge_claim(
            "hovered edge",
            "list.highlight(HOVER).stroke.color",
            state_stroke_color_of(&r.list.highlight(WidgetState::HOVER)),
            width,
            "showcase",
        ));
        match width.filter(|width| *width > 0.0) {
            Some(width)
                if state_stroke_color_of(&r.list.highlight(WidgetState::HOVER)).is_some() =>
            {
                info.config(
                    "hovered edge",
                    format!(
                        "list.highlight(HOVER).stroke, {}px, a box the showcase lays over what the pointer lights, on the shape of its hover fill",
                        px_text(width)
                    ),
                )
            }
            _ => match super::state_stroke_unmapped(
                &r.list.highlight(WidgetState::HOVER),
                "list.highlight(HOVER).stroke",
                "hover",
                "a hovered row has no outline (demo::TableLook, hover_edge)",
            ) {
                Some(text) => info.config("hovered edge", text),
                None => info,
            },
        }
    };
    let columns = if r.list.grid_line_after_last_column == Some(true) {
        "a line down each column's right edge, the last one's too (list.grid_line_after_last_column, kde-more.md K256)"
    } else {
        "a line down the first column's right edge"
    };
    grid_lines(info, r, columns)
        .config(
            "edges",
            match r.list.grid_shown {
                Some(true) => "a line inside each row's bottom edge, list.grid_shown, as wide and coloured as the grid's",
                _ => "none between rows: list.grid_shown is not true",
            },
        )
        .config(
            "font",
            format!(
                "list.item_label(NONE): {}",
                drawn_font(
                    &r.list.item_label(WidgetState::NONE),
                    LINE_AT_THE_MULTIPLIER
                )
            ),
        )
        .instance("cells", cells.to_string())
}

/// The config line of the header's two lines (`demo::files_table`) in the
/// colour `colour` names, `where_drawn` saying where, at `widths`' header
/// and section widths; `Err` with the line that says none is drawn where
/// both are 0.
fn header_lines_text(
    where_drawn: &str,
    colour: &str,
    widths: TableLineWidths,
) -> Result<String, String> {
    let (header, header_home) = widths.header;
    let (section, section_home) = widths.section;
    if header > 0.0 || section > 0.0 {
        let line = |width: f32, home: &str| {
            if width > 0.0 {
                format!("at {home}, {}px", px_text(width))
            } else {
                no_line(home)
            }
        };
        Ok(format!(
            "{where_drawn}, {colour}, the bottom one {}, the one down {}, each one device pixel at least",
            line(header, header_home),
            line(section, section_home)
        ))
    } else if header_home == section_home {
        Err(no_line(header_home))
    } else {
        Err(format!(
            "{}; {}",
            no_line(header_home),
            no_line(section_home)
        ))
    }
}

/// Why a line [`TableLineWidths`] gives a width of 0 at `home` is not drawn.
fn no_line(home: &str) -> String {
    match home {
        GRID_HIDDEN => format!("none: {home} is false"),
        SEPARATOR_UNFILLED => format!("none: {home} is none"),
        _ => format!("none: {home} is 0"),
    }
}

/// `info` given the claim and the config line of the header's lines in
/// `list.header_separator(NONE).fill` (`demo::files_table`), where the
/// theme states it, at `widths`, as [`grid_lines`] gives a body row's.
fn section_lines(
    info: WidgetInfo,
    r: &NtTheme,
    where_drawn: &str,
    widths: TableLineWidths,
) -> WidgetInfo {
    match header_lines_text(where_drawn, "list.header_separator(NONE).fill", widths) {
        Ok(text) => info
            .colors(stated_claim(
                "section line",
                "list.header_separator(NONE).fill",
                fill_of(
                    &r.list.header_separator(WidgetState::NONE),
                    "list.header_separator(NONE).fill",
                ),
                "showcase",
            ))
            .config("grid", text),
        Err(none) => info.config("grid", none),
    }
}

/// `info` given the claim and the config line of the header's lines in
/// `list.grid_color`, where the theme states no
/// `list.header_separator(NONE).fill`, at `widths`.
fn header_grid_lines(
    info: WidgetInfo,
    r: &NtTheme,
    where_drawn: &str,
    widths: TableLineWidths,
) -> WidgetInfo {
    match header_lines_text(where_drawn, "list.grid_color", widths) {
        Ok(text) => info
            .color(claim(
                "grid line",
                "list.grid_color",
                stated(r.list.grid_color),
                "showcase",
            ))
            .config("grid", text),
        Err(none) => info.config("grid", none),
    }
}

/// `info` given the claim and the config line of the grid lines a row of the
/// Basic page's table draws, `where_drawn` saying which: `list.grid_color`
/// at `list.grid_width`, else at `separator.thickness`
/// ([`TableLineWidths`]), or none at a 0 width.
fn grid_lines(info: WidgetInfo, r: &NtTheme, where_drawn: &str) -> WidgetInfo {
    let (width, home) = TableLineWidths::of(r, HeadState::Rest).grid;
    if width > 0.0 {
        info.color(claim(
            "grid line",
            "list.grid_color",
            stated(r.list.grid_color),
            "showcase",
        ))
        .config(
            "grid",
            format!(
                "{where_drawn}, list.grid_color at {home}, {}px, one device pixel at least",
                px_text(width)
            ),
        )
    } else {
        info.config("grid", no_line(home))
    }
}

/// The fill of the page Button showing the current page: an outlined
/// Default Button's `input_background()` (button/button.rs:1055), the shared
/// claim with a role that says whose fill it is.
fn current_page_fill(t: &Theme) -> ColorClaim {
    ColorClaim {
        role: if t.is_dark() {
            "current page bg, 30% input mixed with 70% transparent"
        } else {
            "current page bg"
        },
        ..input_background(t)
    }
}

/// The page buttons `widgets::Pagination` draws under `r`, on `page` of
/// `pages`, `compact` or not: the theme's flat buttons. Their colours are
/// lines, not claims: the claim gates read no query with axis values.
#[cfg(feature = "widgets")]
pub fn drawn_pagination(r: &NtTheme, compact: bool, page: usize, pages: usize) -> WidgetInfo {
    use native_theme::ButtonQuery;
    let look = |state: WidgetState, at: &str| {
        let query = ButtonQuery::flat().state(state);
        let stated = r.button.body(query);
        // What `widgets::Button` draws: under a theme that states no fill
        // for a checked button, gpui-component's.
        let body = native_theme_gpui::widgets::ButtonLook::of(r, query, false)
            .map_or_else(|_| stated.clone(), |look| look.body.rest);
        let colour = |c: Option<gpui::Hsla>| match c {
            Some(c) => super::as_rgba(c).to_string(),
            None => "none".to_owned(),
        };
        let fill = fill_of(&body, "button.body.fill").ok().flatten();
        let own = if body.fill == stated.fill {
            ""
        } else {
            "; the fill gpui-component's selected ghost button's, the theme stating none for CHECKED (native-theme-gpui/mapping.rs, selected_fill)"
        };
        format!(
            "button.body({at}; variant=Flat): fill {}, edge {}{own}",
            colour(fill),
            colour(stroke_color_of(&body))
        )
    };
    let info = WidgetInfo::new("Pagination");
    let info = if compact {
        info.variant("compact")
    } else {
        info.config("current page", look(WidgetState::CHECKED, "CHECKED"))
            .config("gap button", "lists the pages it stands for, at most 100 of them, in a menu of menu.panel and menu.item (native-theme-gpui/widgets/pagination.rs, Pagination; native-theme-gpui/widgets/menu.rs, Menu)")
    };
    info.config("drawn by", "native_theme_gpui::widgets::Pagination: native_theme_gpui::widgets::Button in the Flat variant for each page and arrow, the current page's checked, on gpui-base's PaginationState (native-theme-gpui/widgets/pagination.rs, Pagination)")
        .config("other pages", look(WidgetState::NONE, "NONE"))
        .config("hovered", look(WidgetState::HOVER, "HOVER"))
        .not_themeable("own icons", "gpui-component's chevrons and its ellipsis, in each button's text colour: the model states no arrow for page buttons (native-theme-gpui/widgets/pagination.rs, Pagination)")
        .instance("page", format!("{page} of {pages}"))
        .instance("click", "a page or an arrow moves to that page; the showcase keeps it, and both Paginations follow it")
}

/// A `Pagination` on `page` of `pages`, `compact` or not. `gap` is whether
/// the showcase refined its gap with `geometry::widget_gap`, whose line is
/// recorded where `demo::pagination` applies it.
pub fn pagination(t: &Theme, compact: bool, page: usize, pages: usize, gap: bool) -> WidgetInfo {
    let info = WidgetInfo::new("Pagination");
    let info = if compact {
        info.variant("compact")
    } else {
        info
    };
    let info = info.colors(ghost_colours(t, GhostContent::Text));
    let info = if compact {
        info.not_themeable("buttons", "only the previous and next buttons, as icons: a compact Pagination lists no pages (pagination.rs, Pagination::render_nav_button). Both are ghost Buttons the widget builds, and no refinement reaches them")
    } else {
        info.color(current_page_fill(t))
            .color(claim(
                "current page text",
                "button_foreground",
                t.button_foreground,
                "gpui-component/button/button.rs:1145",
            ))
            .color(claim(
                "current page edge",
                "input",
                t.input,
                "gpui-component/button/button.rs:1197",
            ))
            .color(claim(
                "current page hover, 50% input mixed with 50% transparent",
                "input",
                t.input.mix_oklab(t.transparent, 0.5),
                "gpui-component/button/button.rs:1056-1060",
            ))
            .color(claim(
                "current page pressed, 70% input mixed with 30% transparent",
                "input",
                t.input.mix_oklab(t.transparent, 0.7),
                "gpui-component/button/button.rs:1061-1065",
            ))
            .not_themeable("buttons", "built by the widget as ghost/outline Button (gpui-component/pagination.rs, Pagination::render page items); no refinement reaches them")
            .not_themeable("other pages", "no fill until hovered: a ghost Button is transparent, and it then hovers with accent -- the menu highlight, halved in dark mode (button/button.rs, ButtonVariant::hovered Ghost arm)")
            .not_themeable("current page", "an outlined Default Button, so it fills with input_background() and edges with input, not with the button family (button/button.rs, ButtonVariant::outline_background)")
            .not_themeable("ellipsis", "a ghost Button whose dropdown lists the hidden pages (gpui-component/pagination.rs, PageItem::Ellipsis)")
    };
    let edge = match (page <= 1, page >= pages) {
        (true, true) => Some("both the previous and the next button"),
        (true, false) => Some("the previous button"),
        (false, true) => Some("the next button"),
        (false, false) => None,
    };
    let info = match edge {
        Some(which) => info
            .color(claim(
                "disabled text, at 50%",
                "secondary_foreground",
                t.secondary_foreground.opacity(0.5),
                "gpui-component/button/button.rs:1160",
            ))
            .instance("disabled", format!("{which}: there is no page beyond it (pagination.rs, Pagination::render_nav_button)")),
        None => info,
    };
    let info = if gap {
        info.not_themeable("gap", "upstream's own is gap_1, which the refinement replaces (gpui-component/pagination.rs, Pagination::render)")
    } else {
        info.not_themeable("gap", "gap_1, upstream's own -- a rem, so the platform's font (gpui-component/pagination.rs, Pagination::render)")
    };
    info.not_themeable("own icons", super::own_icons("ChevronLeft and ChevronRight on its previous and next buttons (pagination.rs, render_nav_button), and Ellipsis where it leaves pages out (gpui-component/pagination.rs, Pagination::render)"))
        .instance("page", format!("{page} of {pages}"))
        .instance("click", "a page or an arrow moves to that page; the showcase keeps it, and both Paginations follow it")
}

/// The fill every List and Tree row lacks.
const NO_LIST_FILL: &str = "none: a ListItem paints no idle background (list/list_item.rs, ListItem::render), so the fill of the box around the rows shows through";

/// The fill of the box around a List's or a Tree's rows:
/// `list.container(NONE).fill`, which `native_theme_gpui::geometry::list` paints on it,
/// where the installed 0.8.0 theme `native` gives that builder all it reads.
pub(super) fn list_fill(info: WidgetInfo, native: Option<&NtTheme>, parts: bool) -> WidgetInfo {
    #[cfg(feature = "widgets")]
    if let Some(r) = framed_view(native) {
        return view_frame(info, r, parts);
    }
    #[cfg(not(feature = "widgets"))]
    let _ = parts;
    match native.filter(|r| native_theme_gpui::geometry::list(r).is_ok()) {
        Some(r) => info.colors(stated_claim(
            "fill",
            "list.container(NONE).fill",
            fill_of(&r.list.container(WidgetState::NONE), "list.container(NONE).fill"),
            "native-theme-gpui/mapping/builders.rs:175",
        )),
        None => info.not_themeable("fill", "none: no native theme is installed, or it states no value gpui can take at a home geometry::list reads, so geometry::list, which paints list.container(NONE).fill on the box around the rows, does not apply, and ThemeColor::list has no reader (list/list_item.rs, ListItem::render)"),
    }
}

/// One of the Data page's samples that select as a Qt item view under a
/// selection mode (`demo::selection_tables`): a `kind` in `mode`, drawn by
/// `drawn_by`, whose presses and keys do `behaves`.
#[cfg(feature = "widgets")]
pub fn selection_sample(
    kind: &'static str,
    mode: &'static str,
    drawn_by: &'static str,
    behaves: &'static str,
) -> WidgetInfo {
    WidgetInfo::new(kind)
        .variant(mode)
        .config("drawn by", drawn_by)
        .config(
            "state",
            "SELECTED on each selected row, cell or column, list.item_focus on the current one while unselected",
        )
        .instance("input", behaves)
}

/// The theme `native` where it frames a view by
/// `native_theme_gpui::widgets::ViewFrame`: where it is installed, as every
/// state's `list.container` is one `PartFrame` draws.
#[cfg(feature = "widgets")]
pub fn framed_view(native: Option<&NtTheme>) -> Option<&NtTheme> {
    use native_theme_gpui::widgets::PartFrame;
    native
        .filter(|r| PartFrame::new(&r.list.container(WidgetState::NONE), "list.container").is_ok())
}

/// `info` with what `native_theme_gpui::widgets::ViewFrame` draws round a
/// List, a Tree or a `DataTable` under `r`.
#[cfg(feature = "widgets")]
fn view_frame(info: WidgetInfo, r: &NtTheme, parts: bool) -> WidgetInfo {
    let width = stroke_width_of(&r.list.container(WidgetState::NONE));
    let changes = match r.list.container(WidgetState::NONE).stated_fades() {
        Some(fades) if !fades.is_empty() => "by the fades list.container(NONE).fades states",
        Some(_) => "at once, as list.container(NONE).fades states none",
        None => "over the transition the theme states for the state it goes to",
    };
    let cut = if parts {
        "the view, its rows at the frame's full inner width, is cut by the line's inner edge: by GPUI Fast's rounded clip, and on official GPUI, which clips to rectangles only, by its rows cutting their fills by that edge (ViewFrame::rows_cut) and the frame's corners drawn again over the page's colors.window.background (ViewFrame::ground)"
    } else {
        "the view, at the frame's full inner width, is cut by the line's inner edge: by GPUI Fast's rounded clip, and on official GPUI, which clips to rectangles only and cannot cut the view's own square fills, by the frame's round corners drawn again after the view, past the curve in the page's colors.window.background and the line over it (ViewFrame::ground)"
    };
    info.colors(stated_claim(
        "fill",
        "list.container(NONE).fill",
        fill_of(&r.list.container(WidgetState::NONE), "list.container(NONE).fill"),
        "showcase",
    ))
    .colors(edge_claim(
        "frame",
        "list.container(NONE).stroke.color",
        stroke_color_of(&r.list.container(WidgetState::NONE)),
        width,
        "showcase",
    ))
    .colors(edge_claim(
        "frame under the pointer",
        "list.container(HOVER).stroke.color",
        state_stroke_color_of(&r.list.container(WidgetState::HOVER)),
        width,
        "showcase",
    ))
    .colors(edge_claim(
        "frame with the focus",
        "list.container(FOCUSED).stroke.color",
        state_stroke_color_of(&r.list.container(WidgetState::FOCUSED)),
        width,
        "showcase",
    ))
    .config("frame", format!("native_theme_gpui::widgets::ViewFrame round the view and its scroll bars: list.container's fill and line, inside them its padding; hovered with the pointer on the view, focused while the view has the focus, the look changing {changes}; at the frame's round corners {cut} (native-theme-gpui/widgets/view_frame.rs, ViewFrame)"))
}

/// The List, with the box around it that is its frame and its fill. Its
/// geometry line is recorded where `demo::list` applies the builder; its
/// rows report themselves (`list_row`).
pub fn list(rows: usize, native: Option<&NtTheme>) -> WidgetInfo {
    let info = list_fill(WidgetInfo::new("List").variant("selectable"), native, true);
    let info = match native {
        // The view knows its current row, which the connector's rows ring.
        Some(r) if cfg!(feature = "widgets") && r.list.interaction.is_some() => {
            let row = r.list.row(native_theme::WidgetState::FOCUSED);
            if row.stated.contains(native_theme::PartStated::FOCUS) {
                info.config("focus ring", "list.row(FOCUSED).focus round the current row, none where the theme states none for it, in place of focus_ring round the frame (native-theme-gpui/widgets/list_row.rs, ListRow)")
            } else {
                info
            }
        }
        Some(r) => super::own_ring_not_drawn(
            info,
            &r.list.row(native_theme::WidgetState::FOCUSED),
            "list.row(FOCUSED).focus",
            false,
        ),
        None => info,
    };
    info
        .not_themeable("even rows", "the list_even token has no reader anywhere in gpui-component or gpui-base: a List paints every row the same, and the connector writes the slot for nothing (Tier U)")
        .instance("frame", "List paints no frame of its own (list/list.rs, RenderOnce for List): the box around it is its frame")
        .instance("rows", format!("{rows}; a click selects one, and each reports itself"))
}

/// The room a List's row keeps for the scrollbar where the List's bar is
/// the connector's (`demo::list_with_bars`).
#[cfg(feature = "widgets")]
pub const LIST_OWN_BAR_ROOM: &str = "none: the List's bar is native_theme_gpui::widgets::ScrollBars', which stands in a strip of its own beside the rows, the groove's width (scrollbar.track(NONE; orientation=Vertical).min_size[0]), while they are taller than the List and the theme's bar is no overlay (scrollbar.overlay_mode false), and lies over their right end where it is one (demo::list_with_bars)";

/// The room a List's or a Tree's row keeps at its right end for the
/// scrollbar its view lays over the rows: `gutter`, the groove's width
/// (`demo::list_gutter`), where a native theme's scrollbar is no overlay.
pub(super) fn scrollbar_room(styled: bool, gutter: Option<gpui::Pixels>) -> String {
    match (styled, gutter) {
        (_, Some(gutter)) => format!(
            "{}px, scrollbar.track(NONE; orientation=Vertical).min_size[0]: the List and the Tree lay their scrollbar over the rows' right end (gpui-component/list/list.rs, List::render; gpui-component/tree.rs, Tree), and the theme's is no overlay (scrollbar.overlay_mode false), so the row ends that groove short of it (demo::list_gutter)",
            px_text(gutter.as_f32())
        ),
        (true, None) => "none: the theme's scrollbar is an overlay (scrollbar.overlay_mode), or the theme states no groove width (scrollbar.track(NONE; orientation=Vertical).min_size[0]), and the List and the Tree lay their scrollbar over the rows' right end".to_string(),
        (false, None) => "none: no native theme is installed, or it states no value gpui can take at a home geometry::list_item reads, and the List and the Tree lay their scrollbar over the rows' right end".to_string(),
    }
}

/// What a `ListItem` row reading `label` paints in `state`, for the List and
/// the Tree, keeping `gutter` clear for the scrollbar where the theme's is
/// no overlay. `styled` is whether the row took `native_theme_gpui::geometry::list_item`,
/// a native theme being installed and stating what it reads, whose line is
/// recorded where the row applies it.
pub(super) fn list_item(
    t: &Theme,
    label: &str,
    state: ListRowState,
    styled: bool,
    room: String,
) -> WidgetInfo {
    let info = WidgetInfo::new("ListItem").variant(match state {
        ListRowState::Idle => label.to_string(),
        ListRowState::Selected => format!("{label}, selected"),
        ListRowState::RightClicked => format!("{label}, right-clicked"),
        ListRowState::SelectedRightClicked => format!("{label}, selected and right-clicked"),
    });
    // list_active because gpui-base's ListSettings::active_highlight
    // defaults to true (list_settings.rs:15) and the connector never sets it.
    let info = match state {
        ListRowState::Idle => info.color(claim(
            "hover",
            "list_hover",
            t.list_hover,
            "gpui-component/list/list_item.rs:243",
        )),
        ListRowState::Selected => info
            .color(claim(
                "selected bg",
                "list_active",
                t.list_active,
                "gpui-component/list/list_item.rs:272",
            ))
            .not_themeable(
                "hover",
                "none while selected (list/list_item.rs, ListItem::render)",
            ),
        ListRowState::RightClicked => info
            .color(claim(
                "outline, 1px",
                "selection",
                t.selection,
                "gpui-component/list/list_item.rs:294",
            ))
            .not_themeable(
                "fill",
                "none, and no hover while right-clicked (list/list_item.rs, ListItem::render)",
            ),
        ListRowState::SelectedRightClicked => info
            .color(claim(
                "selected bg",
                "list_active",
                t.list_active,
                "gpui-component/list/list_item.rs:272",
            ))
            .color(claim(
                "outline, 1px, over the fill",
                "selection",
                t.selection,
                "gpui-component/list/list_item.rs:294",
            ))
            .not_themeable(
                "hover",
                "none while selected (list/list_item.rs, ListItem::render)",
            ),
    };
    let info = info
        .not_themeable("fill at rest", NO_LIST_FILL)
        .instance("right margin", room);
    // The label is plain text, so it takes the row's own text style: the
    // foreground and text_base ListItem sets (list/list_item.rs:216-217),
    // which geometry::list_item then refines with list.item_label(NONE),
    // colour included -- a colour no ThemeColor field holds. A selected row
    // is refined by geometry::list_item_selected after it, over that colour.
    let selected = matches!(
        state,
        ListRowState::Selected | ListRowState::SelectedRightClicked
    );
    if styled && selected {
        info.instance("text", "list.item_label(SELECTED).color, which geometry::list_item_selected sets on the selected row where the theme states it (its geometry line says whether it did) over list.item_label(NONE)'s colour; the size is list.item_label(NONE)'s, from geometry::list_item, over the text_base and foreground ListItem sets first (list/list_item.rs, ListItem::render)")
    } else if styled {
        info.instance("text", "list.item_label(NONE)'s size and colour, which geometry::list_item refines the row with over the text_base and foreground ListItem sets first (list/list_item.rs, ListItem::render)")
    } else {
        info.color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/list/list_item.rs:217",
        ))
        .not_themeable("text size", "text_base, ListItem's own: no native theme is installed, or it states no value gpui can take at a home geometry::list_item reads, so geometry::list_item gives the row no font (list/list_item.rs, ListItem::render)")
    }
}

/// A row of the List reading `label`, in `state`, keeping `gutter` clear
/// for the scrollbar; with the `widgets` feature the List's bar is the
/// connector's, which takes its own room, so the row keeps none.
pub fn list_row(
    t: &Theme,
    label: &str,
    state: ListRowState,
    styled: bool,
    gutter: Option<gpui::Pixels>,
) -> WidgetInfo {
    #[cfg(feature = "widgets")]
    let room = {
        let _ = gutter;
        LIST_OWN_BAR_ROOM.to_string()
    };
    #[cfg(not(feature = "widgets"))]
    let room = scrollbar_room(styled, gutter);
    let info = list_item(t, label, state, styled, room).instance("click", "selects the row");
    if styled
        && matches!(
            state,
            ListRowState::Selected | ListRowState::SelectedRightClicked
        )
    {
        info.not_themeable("window not active", "the same list pair: a ListItem paints its selected fill, list_active, after the caller's style whatever the window's state (list/list_item.rs, ListItem::render), and a text colour without its fill is no pair, so colors.selection.unfocused_background and unfocused_foreground are not drawn here; the Basic table's selected row draws them where the theme gives that selection a fill of its own")
    } else {
        info
    }
}

#[cfg(feature = "widgets")]
/// The claims of a disabled row of an enabled `view`, drawn by `drawn_in`,
/// under `r`, in a view without the focus where `unfocused`: its label, and
/// under the pointer, where the theme states `list.interaction`
/// `QtItemView`, its highlight and label, asked with `DISABLED`, never `SELECTED`
/// (kde-more.md K275 (1)); its ground the view's; the keys and presses
/// pass it over.
fn disabled_row_claims(
    info: WidgetInfo,
    r: &NtTheme,
    unfocused: bool,
    view: &str,
    drawn_in: &str,
) -> WidgetInfo {
    let width = |s: WidgetState| stroke_width_of(&r.list.highlight(s));
    let info = if unfocused {
        info.colors(stated_claim(
            "text",
            "list.item_label(UNFOCUSED_VIEW|DISABLED).color",
            text_color_of(
                &r.list
                    .item_label(WidgetState::UNFOCUSED_VIEW | WidgetState::DISABLED),
            ),
            "showcase",
        ))
    } else {
        info.colors(stated_claim(
            "text",
            "list.item_label(DISABLED).color",
            text_color_of(&r.list.item_label(WidgetState::DISABLED)),
            "showcase",
        ))
    };
    let answers = qt_item_view(r);
    let info = if !answers {
        info
    } else if unfocused {
        info.colors(stated_claim(
            "hovered fill",
            "list.highlight(UNFOCUSED_VIEW|HOVER|DISABLED).fill",
            state_fill_of(
                &r.list.highlight(
                    WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER | WidgetState::DISABLED,
                ),
                "list.highlight(UNFOCUSED_VIEW|HOVER|DISABLED).fill",
            ),
            "showcase",
        ))
        .colors(edge_claim(
            "hovered edge",
            "list.highlight(UNFOCUSED_VIEW|HOVER|DISABLED).stroke.color",
            state_stroke_color_of(&r.list.highlight(
                WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER | WidgetState::DISABLED,
            )),
            width(WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER | WidgetState::DISABLED),
            "showcase",
        ))
        .colors(stated_claim(
            "hovered text",
            "list.item_label(UNFOCUSED_VIEW|HOVER|DISABLED).color",
            state_text_color_of(&r.list.item_label(
                WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER | WidgetState::DISABLED,
            )),
            "showcase",
        ))
    } else {
        info.colors(stated_claim(
            "hovered fill",
            "list.highlight(HOVER|DISABLED).fill",
            state_fill_of(
                &r.list.highlight(WidgetState::HOVER | WidgetState::DISABLED),
                "list.highlight(HOVER|DISABLED).fill",
            ),
            "showcase",
        ))
        .colors(edge_claim(
            "hovered edge",
            "list.highlight(HOVER|DISABLED).stroke.color",
            state_stroke_color_of(&r.list.highlight(WidgetState::HOVER | WidgetState::DISABLED)),
            width(WidgetState::HOVER | WidgetState::DISABLED),
            "showcase",
        ))
        .colors(stated_claim(
            "hovered text",
            "list.item_label(HOVER|DISABLED).color",
            state_text_color_of(
                &r.list
                    .item_label(WidgetState::HOVER | WidgetState::DISABLED),
            ),
            "showcase",
        ))
    };
    let label = |s: WidgetState| text_color_of(&r.list.item_label(s));
    let opacity = r.colors.disabled_opacity;
    let dimmed = if label(WidgetState::DISABLED) != label(WidgetState::NONE) {
        let picture = if opacity < 1.0 {
            format!(
                "; an icon in colours of its own by colors.disabled_opacity {} (item_picture_opacity)",
                super::percent_text(opacity)
            )
        } else {
            String::new()
        };
        format!(
            "by its own colour alone, which the theme states for DISABLED (native-theme-gpui/widgets/mod.rs, item_opacity){picture}"
        )
    } else if opacity < 1.0 {
        format!(
            "colors.disabled_opacity {}, over the label and the icon: the theme states the label's colour at DISABLED as at rest (native-theme-gpui/widgets/mod.rs, item_opacity)",
            super::percent_text(opacity)
        )
    } else {
        "colors.disabled_text, the label alone: the theme states its colour at DISABLED as at rest, and colors.disabled_opacity 100% (native-theme-gpui/widgets/dim.rs, Dim::label)".to_string()
    };
    let info = info.config("dimmed", dimmed);
    let pointer = if answers {
        "under the pointer with HOVER too"
    } else {
        "the same under the pointer, as the theme states no list.interaction QtItemView"
    };
    let input = format!(
        "a press on it gives the {view} the focus and changes neither its current row nor its selection, and the keys step over it or stop short of it (kde-more.md K274 (6), K275, K277)"
    );
    info.config("disabled", format!("a disabled row of an enabled {view}: drawn at DISABLED, never selected, {pointer}, over the view's ground; {input} ({drawn_in})"))
}

/// Where `disabled_row_claims`' List row is drawn and the keys pass it.
#[cfg(feature = "widgets")]
const DISABLED_LIST_ROW: &str = "native-theme-gpui/widgets/list_row.rs, ListRow::disabled; native-theme-gpui/widgets/current_item.rs, CurrentItem::key_skipping";

/// The claims of a disabled row of the `DataTable` drawn by
/// `native_theme_gpui::widgets::TableParts::row` under `r`: its ground, an
/// alternate row's where `striped`, over component's fills, and
/// `disabled_row_claims`'.
#[cfg(feature = "widgets")]
fn disabled_table_row(info: WidgetInfo, r: &NtTheme, striped: bool, unfocused: bool) -> WidgetInfo {
    let row = |alternate| {
        r.list
            .row(native_theme::ListQuery::new(WidgetState::DISABLED).alternate(alternate))
    };
    let states_fill =
        |part: &native_theme::PartStyle| part.stated.contains(native_theme::PartStated::FILL);
    let info = if striped && states_fill(&row(true)) {
        info.config("bg", "list.row's fill at DISABLED for an alternate row")
    } else if states_fill(&row(false)) {
        info.colors(stated_claim(
            "bg",
            "list.row(DISABLED).fill",
            fill_of(
                &r.list.row(WidgetState::DISABLED),
                "list.row(DISABLED).fill",
            ),
            "showcase",
        ))
    } else {
        info.colors(stated_claim(
            "bg",
            "list.container(NONE).fill",
            fill_of(
                &r.list.container(WidgetState::NONE),
                "list.container(NONE).fill",
            ),
            "showcase",
        ))
    };
    disabled_row_claims(
        info,
        r,
        unfocused,
        "DataTable",
        "native-theme-gpui/widgets/table_mirror.rs, TableSource::row_disabled; native-theme-gpui/widgets/table_parts.rs, TableParts::row",
    )
}

/// Without the theme-drawn widgets no table row is disabled.
#[cfg(not(feature = "widgets"))]
fn disabled_table_row(info: WidgetInfo, _: &NtTheme, _: bool, _: bool) -> WidgetInfo {
    info
}

/// `info` with the homes the crate's `ListRowLook::of` reads at a row's
/// state (native-theme-gpui/widgets/list_row.rs): `SELECTED` for a selected
/// row, else none, with `UNFOCUSED_VIEW` in a view without the focus
/// (`unfocused`), each claim held by its value check: `showcase`, as the
/// crate's lines are no citation the gate reads.
#[cfg(feature = "widgets")]
fn list_row_claims(info: WidgetInfo, r: &NtTheme, selected: bool, unfocused: bool) -> WidgetInfo {
    let width = |s: WidgetState| stroke_width_of(&r.list.highlight(s));
    match (selected, unfocused) {
        (true, false) => info
            .colors(stated_claim(
                "selected fill",
                "list.highlight(SELECTED).fill",
                fill_of(
                    &r.list.highlight(WidgetState::SELECTED),
                    "list.highlight(SELECTED).fill",
                ),
                "showcase",
            ))
            .colors(edge_claim(
                "selected edge",
                "list.highlight(SELECTED).stroke.color",
                state_stroke_color_of(&r.list.highlight(WidgetState::SELECTED)),
                width(WidgetState::SELECTED),
                "showcase",
            ))
            .colors(stated_claim(
                "hovered fill",
                "list.highlight(SELECTED|HOVER).fill",
                state_fill_of(
                    &r.list.highlight(WidgetState::SELECTED | WidgetState::HOVER),
                    "list.highlight(SELECTED|HOVER).fill",
                ),
                "showcase",
            ))
            .colors(edge_claim(
                "hovered edge",
                "list.highlight(SELECTED|HOVER).stroke.color",
                state_stroke_color_of(
                    &r.list.highlight(WidgetState::SELECTED | WidgetState::HOVER),
                ),
                width(WidgetState::SELECTED | WidgetState::HOVER),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.item_label(SELECTED).color",
                text_color_of(&r.list.item_label(WidgetState::SELECTED)),
                "showcase",
            )),
        (true, true) => info
            .colors(stated_claim(
                "selected fill",
                "list.highlight(SELECTED|UNFOCUSED_VIEW).fill",
                fill_of(
                    &r.list
                        .highlight(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                    "list.highlight(SELECTED|UNFOCUSED_VIEW).fill",
                ),
                "showcase",
            ))
            .colors(edge_claim(
                "selected edge",
                "list.highlight(SELECTED|UNFOCUSED_VIEW).stroke.color",
                state_stroke_color_of(
                    &r.list
                        .highlight(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                ),
                width(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                "showcase",
            ))
            .colors(stated_claim(
                "hovered fill",
                "list.highlight(SELECTED|UNFOCUSED_VIEW|HOVER).fill",
                state_fill_of(
                    &r.list.highlight(
                        WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER,
                    ),
                    "list.highlight(SELECTED|UNFOCUSED_VIEW|HOVER).fill",
                ),
                "showcase",
            ))
            .colors(edge_claim(
                "hovered edge",
                "list.highlight(SELECTED|UNFOCUSED_VIEW|HOVER).stroke.color",
                state_stroke_color_of(&r.list.highlight(
                    WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER,
                )),
                width(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.item_label(SELECTED|UNFOCUSED_VIEW).color",
                text_color_of(
                    &r.list
                        .item_label(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                ),
                "showcase",
            )),
        (false, false) => info
            .colors(stated_claim(
                "hovered fill",
                "list.highlight(HOVER).fill",
                state_fill_of(
                    &r.list.highlight(WidgetState::HOVER),
                    "list.highlight(HOVER).fill",
                ),
                "showcase",
            ))
            .colors(edge_claim(
                "hovered edge",
                "list.highlight(HOVER).stroke.color",
                state_stroke_color_of(&r.list.highlight(WidgetState::HOVER)),
                width(WidgetState::HOVER),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.item_label(NONE).color",
                text_color_of(&r.list.item_label(WidgetState::NONE)),
                "showcase",
            ))
            .colors(stated_claim(
                "hovered text",
                "list.item_label(HOVER).color",
                state_text_color_of(&r.list.item_label(WidgetState::HOVER)),
                "showcase",
            )),
        (false, true) => info
            .colors(stated_claim(
                "hovered fill",
                "list.highlight(UNFOCUSED_VIEW|HOVER).fill",
                state_fill_of(
                    &r.list
                        .highlight(WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER),
                    "list.highlight(UNFOCUSED_VIEW|HOVER).fill",
                ),
                "showcase",
            ))
            .colors(edge_claim(
                "hovered edge",
                "list.highlight(UNFOCUSED_VIEW|HOVER).stroke.color",
                state_stroke_color_of(
                    &r.list
                        .highlight(WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER),
                ),
                width(WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "list.item_label(UNFOCUSED_VIEW).color",
                text_color_of(&r.list.item_label(WidgetState::UNFOCUSED_VIEW)),
                "showcase",
            ))
            .colors(stated_claim(
                "hovered text",
                "list.item_label(UNFOCUSED_VIEW|HOVER).color",
                state_text_color_of(
                    &r.list
                        .item_label(WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER),
                ),
                "showcase",
            )),
    }
}

/// A row of the List drawn by `native_theme_gpui::widgets::ListRow` under the
/// installed 0.8.0 theme `r`, reading `label`, in `state`, an alternate row
/// where `alternate`, in a view without the focus where `unfocused`, the
/// List's current row where `current`, a disabled row, never selected,
/// where `disabled`: what the row paints at its state, from the homes
/// `ListRowLook::of` reads.
#[cfg(feature = "widgets")]
pub fn native_list_row(
    r: &NtTheme,
    label: &str,
    state: ListRowState,
    alternate: bool,
    unfocused: bool,
    current: bool,
    disabled: bool,
) -> WidgetInfo {
    let selected = !disabled
        && matches!(
            state,
            ListRowState::Selected | ListRowState::SelectedRightClicked
        );
    let info = WidgetInfo::new("ListRow").variant(match state {
        _ if disabled => format!("{label}, disabled"),
        ListRowState::Idle => label.to_string(),
        ListRowState::Selected => format!("{label}, selected"),
        ListRowState::RightClicked => format!("{label}, right-clicked"),
        ListRowState::SelectedRightClicked => format!("{label}, selected and right-clicked"),
    });
    let info = if disabled {
        disabled_row_claims(info, r, unfocused, "List", DISABLED_LIST_ROW)
    } else {
        list_row_claims(info, r, selected, unfocused)
    };
    let info = if alternate {
        info.config("alternate fill", "list.row's fill for an alternate row, over the whole of the row's rectangle: the theme alternates rows (list.alternate_rows true), and this is an odd one (native-theme-gpui/widgets/list_row.rs, ListRow::alternate)")
    } else {
        info
    };
    let info = if matches!(
        state,
        ListRowState::RightClicked | ListRowState::SelectedRightClicked
    ) {
        info.not_themeable("right-click", "nothing of its own: the model states no right-clicked state, and a Qt view's press selects the row (native-theme-gpui/widgets/list_row.rs, ListRow)")
    } else {
        info
    };
    let info = if current && !unfocused && !selected {
        let info = if disabled {
            info.colors(edge_claim(
                "current item's frame",
                "list.item_focus(FOCUSED|DISABLED).stroke.color",
                state_stroke_color_of(
                    &r.list
                        .item_focus(WidgetState::FOCUSED | WidgetState::DISABLED),
                ),
                stroke_width_of(
                    &r.list
                        .item_focus(WidgetState::FOCUSED | WidgetState::DISABLED),
                ),
                "showcase",
            ))
        } else {
            info.colors(edge_claim(
                "current item's frame",
                "list.item_focus(FOCUSED).stroke.color",
                state_stroke_color_of(&r.list.item_focus(WidgetState::FOCUSED)),
                stroke_width_of(&r.list.item_focus(WidgetState::FOCUSED)),
                "showcase",
            ))
        };
        info.config("current item", "the List's current row, kept apart from its selection as a Qt view keeps its current index: the first enabled row when the List takes the focus with none (not by a press below the rows or on a disabled row), the row chosen by a click or a key, kept when Control and Space or Control and a press unselect it; the keys move it, over the disabled row, and select the row they reach, Page Up and Page Down by the rows wholly in view less one (support.rs, list_key; native-theme-gpui/widgets/current_item.rs, CurrentItem); framed while the List has the focus: list.item_focus at the row's state with FOCUSED, its fill and line in the row's rectangle inset by its margin, with its corners, over the highlight (kde-more.md K267, K271, K275; native-theme-gpui/widgets/list_row.rs, ListRow::current)")
    } else {
        info
    };
    let click = if disabled {
        "gives the List the focus, nothing else"
    } else {
        "selects the row"
    };
    let info = if r.list.striped_highlight_fills_row == Some(true) {
        info.config("highlight among stripes", "the row's whole box with square corners, in a list that shows alternate rows or grid lines: list.striped_highlight_fills_row (native-theme-gpui/widgets/list_row.rs, ListRow::striped)")
    } else {
        info
    };
    info.config("highlight", "list.highlight at the row's state, inset in the row's rectangle by its margin, with its corners and its line, hovered and pressed while the pointer is on the row; the row's height, padding and font are list.row(NONE)'s and list.item_label(NONE)'s, so no state changes its size (native-theme-gpui/widgets/list_row.rs, ListRow)")
        .instance("right margin", LIST_OWN_BAR_ROOM)
        .instance("click", click)
}

/// The Data page's checkable list of `rows` rows (`demo::check_list`), in
/// the connector's `widgets::ViewFrame` under `native`; its rows report
/// themselves (`check_row`).
#[cfg(feature = "widgets")]
pub fn check_list(rows: usize, native: Option<&NtTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("Checkable list")
        .variant("native_theme_gpui::widgets::ViewFrame and ListRow::checked");
    let info = match framed_view(native) {
        Some(r) => view_frame(info, r, true),
        None => info.not_themeable(
            "frame",
            "none: no native theme is installed, or its list.container is no frame gpui can draw, so ViewFrame draws nothing round the rows (native-theme-gpui/widgets/view_frame.rs, ViewFrame)",
        ),
    };
    info.instance(
        "rows",
        format!("{rows}, as egui's showcase's checkable list: at start the first checked and the second selected; the third disabled; each reports itself"),
    )
    .instance(
        "focus",
        "none: the showcase's view takes no focus, so its rows are drawn at UNFOCUSED_VIEW, as a Qt view's without the focus, and none is framed as the current one (native-theme-gpui/widgets/list_row.rs, ListRow::view_focused)",
    )
}

/// Without `widgets` the checkable list is gpui-component's `ListItem`s
/// with their check icon, standing on the page.
#[cfg(not(feature = "widgets"))]
pub fn check_list(rows: usize, _: Option<&NtTheme>) -> WidgetInfo {
    WidgetInfo::new("Checkable list")
        .variant("ListItem::check_icon")
        .not_themeable(
            "frame",
            "none: a ListItem draws no view round it (list/list_item.rs, ListItem::render), and the showcase lays the rows on the page",
        )
        .instance(
            "rows",
            format!("{rows}, as egui's showcase's checkable list: at start the first checked and the second selected; the third disabled; each reports itself"),
        )
}

/// A row of the Data page's checkable list reading `label`, its box
/// `checked`, `selected` or not, `disabled` or not, under `native`: the
/// claims of a row in a view without the focus, as `native_list_row` makes
/// them, and where its box lies and how it is drawn.
#[cfg(feature = "widgets")]
pub fn check_row(
    native: Option<&NtTheme>,
    label: &str,
    checked: bool,
    selected: bool,
    disabled: bool,
) -> WidgetInfo {
    let check = if checked { "checked" } else { "unchecked" };
    let variant = if disabled {
        format!("{label}, {check}, disabled")
    } else if selected {
        format!("{label}, {check}, selected")
    } else {
        format!("{label}, {check}")
    };
    let info = WidgetInfo::new("ListRow").variant(variant);
    // Whether the theme places the box, the rows running from the left.
    let boxed = native.is_some_and(|r| {
        let part = r
            .list
            .item_check(native_theme::ListQuery::new(WidgetState::NONE));
        part.min_size.iter().all(Option::is_some)
            && part.stated.contains(
                native_theme::PartStated::MARGIN_LEFT | native_theme::PartStated::MARGIN_RIGHT,
            )
    });
    let info = match native {
        Some(r) if boxed && disabled => {
            disabled_row_claims(info, r, true, "List", DISABLED_LIST_ROW)
        }
        Some(_) if disabled => info.not_themeable(
            "text",
            "muted_foreground: a disabled ListItem mutes its text over its style (list/list_item.rs, ListItem::render)",
        ),
        // The ListItem paints and letters a row as in a view with the focus.
        Some(r) => list_row_claims(info, r, selected, boxed),
        None => info.not_themeable(
            "look",
            "gpui-component's ListItem with its check icon: no native theme is installed (native-theme-gpui/widgets/list_row.rs, ListRow)",
        ),
    };
    let click = if disabled {
        "nothing: a disabled row's box takes no press and the row is never selected (kde-more.md K1007)"
    } else if !boxed {
        "a press on the check's place after the text, empty while the row is unchecked, turns its check over and selects no row; a click elsewhere on the row selects it (native-theme-gpui/widgets/list_row.rs, ListRow::on_check)"
    } else {
        "a press on the box turns its check over and selects no row; a click elsewhere on the row selects it (kde-more.md K1007; native-theme-gpui/widgets/list_row.rs, ListRow::on_check)"
    };
    info.config("box", "before the text, list.item_check's size, its margin from the row's leading edge and its margin before the text, the row at least as high as the box and its margins above and below; drawn as the check box's indicator at the row's check state, hovered with the pointer on the row, disabled in a disabled row, and in a selected row as in an unselected one (kde-more.md K822, K1007; native-theme-gpui/widgets/list_row.rs, CheckPlace); where list.item_check states no size, or no margin on the row's leading side or before the text, gpui-component's ListItem with its check icon, an enabled one lettered in list.item_label at rest or SELECTED, as in a view with the focus, a disabled one and its check at DISABLED. Not drawn: a partly checked box")
        .config("highlight", "where the theme places the box, list.highlight at the row's state with UNFOCUSED_VIEW, inset in the row's rectangle by its margin, with its corners and its line, hovered while the pointer is on the row; the row's height, padding and font are list.row(NONE)'s and list.item_label(NONE)'s, so no state changes its size (native-theme-gpui/widgets/list_row.rs, ListRow)")
        .instance("click", click)
}

/// Without `widgets` a row of the checkable list is gpui-component's
/// `ListItem` with its check icon.
#[cfg(not(feature = "widgets"))]
pub fn check_row(
    _: Option<&NtTheme>,
    label: &str,
    checked: bool,
    selected: bool,
    disabled: bool,
) -> WidgetInfo {
    let check = if checked { "checked" } else { "unchecked" };
    let variant = if disabled {
        format!("{label}, {check}, disabled")
    } else if selected {
        format!("{label}, {check}, selected")
    } else {
        format!("{label}, {check}")
    };
    let click = if disabled {
        "nothing: a disabled ListItem takes no click (list/list_item.rs, ListItem::render)"
    } else {
        "selects the row and turns its check over: a ListItem has no box of its own to press (list/list_item.rs, ListItem::render)"
    };
    WidgetInfo::new("ListItem")
        .variant(variant)
        .not_themeable("box", "none: a checked ListItem shows its check icon, IconName::Check at the small size in muted_foreground, after its text, and an unchecked one nothing; a checked row is drawn as an active one, with no hover fill (list/list_item.rs, ListItem::confirmed)")
        .instance("click", click)
}

/// The Tree, with the box around it that is its frame. Its geometry line is
/// recorded where `demo::tree` applies the builder; its rows report
/// themselves (`tree_row`).
pub fn tree(native: Option<&NtTheme>) -> WidgetInfo {
    let info = list_fill(WidgetInfo::new("Tree"), native, false);
    let stated = native
        .filter(|_| cfg!(feature = "widgets"))
        .and_then(|r| r.tree.indent);
    let info = match stated {
        Some(indent) => info
            .config("indent", format!("{}px for each level, tree.indent, laid by each row, as Tree::new takes a render_item closure and draws no row content of its own (gpui-component/tree.rs, Tree; native-theme-gpui/widgets/list_row.rs, ListRow::tree)", px_text(indent)))
            .config("disclosure icon", "tree.arrow in the box tree.arrow_button states, drawn by each folder's row; a click anywhere on the row turns the folder here, the Tree's own, where a SelectingTree answers as tree.toggles_at_press says"),
        None => info
            .not_themeable("indent", "none here, and none upstream: Tree::new takes a render_item closure and tree.rs draws no row content of its own (gpui-component/tree.rs, Tree), so a row's indent is whatever the application's closure applies -- this demo's applies none, as the theme states no tree.indent or the connector's rows, which lay it, are left out")
            .not_themeable("disclosure icon", "the same: tree.rs contains no icon, so a chevron would be the closure's to draw; a folder's own icon, open or closed, says it here"),
    };
    info.instance("frame", "a tree is a list view and the model gives it no theme of its own, so its frame is the list's: the box around it")
        .instance("rows", "a file structure with src open; each row reports itself")
}

/// A row of the Tree reading `label`, `selected` or not, keeping `gutter`
/// clear for the scrollbar.
pub fn tree_row(
    t: &Theme,
    label: &str,
    selected: bool,
    styled: bool,
    gutter: Option<gpui::Pixels>,
) -> WidgetInfo {
    let state = if selected {
        ListRowState::Selected
    } else {
        ListRowState::Idle
    };
    list_item(t, label, state, styled, scrollbar_room(styled, gutter))
        .not_themeable("right-click", "not followed here: Tree tells the row's builder whether the row is selected and nothing else (gpui-component/tree.rs, Tree::new), and marks a right-clicked row after it is built (gpui-component/tree.rs, RenderOnce for Tree). A right-clicked row paints no hover fill and gains a 1px selection outline, over the selected fill when it is selected (list/list_item.rs, ListItem::render); the showcase's hover text and outline, built before the mark, still show under the pointer")
        .instance("click", "a full click, the press released on the row, selects it and opens or closes a folder; a press dragged off the row does neither (gpui-base/tree.rs, TreeState::on_entry_click)")
}

/// `info`, a [`tree_row`]'s, with the size of the icon it shows and the
/// space after it, as `demo::tree_row` takes them from the installed theme
/// `native`.
pub fn tree_row_icon(info: WidgetInfo, native: Option<&NtTheme>) -> WidgetInfo {
    let size = match native.and_then(|r| r.list.icon_size) {
        Some(size) => format!("{}px, list.icon_size", px_text(size)),
        None => "the row's text size, which an Icon given no size takes: nothing states list.icon_size (gpui-component/icon.rs, Icon::into_svg)".to_string(),
    };
    let gap = match native.and_then(|r| r.list.icon_text_gap) {
        Some(gap) => format!("{}px to the label, list.icon_text_gap", px_text(gap)),
        None => "0.25rem to the label, the gap_x_1 a ListItem lays between its own parts: nothing states list.icon_text_gap (gpui-component/list/list_item.rs, ListItem::render)".to_string(),
    };
    info.config("icon size", size).config("icon gap", gap)
}

/// A row of the Tree reading `label`, `selected` or not, as
/// `native_theme_gpui::widgets::ListRow` draws it under `r` in a Tree without
/// the focus where `unfocused`, keeping `gutter` clear for the scrollbar.
#[cfg(feature = "widgets")]
pub fn native_tree_row(
    r: &NtTheme,
    label: &str,
    selected: bool,
    unfocused: bool,
    gutter: Option<gpui::Pixels>,
) -> WidgetInfo {
    let info = WidgetInfo::new("ListRow").variant(if selected {
        format!("{label}, selected")
    } else {
        label.to_string()
    });
    list_row_claims(info, r, selected, unfocused)
        .config("highlight", "list.highlight at the row's state, inset in the row's rectangle by its margin, with its corners and its line, hovered and pressed while the pointer is on the row, and after the arrow's box alone where tree.highlight_after_arrow states it; the row's height, padding and font are list.row(NONE)'s and list.item_label(NONE)'s, tree.row(NONE)'s height and padding in their place where it states them, and its icon's size and gap list.icon_size and list.icon_text_gap, so no state changes its size (native-theme-gpui/widgets/list_row.rs, ListRow)")
        .config("lead", match r.tree.indent {
            Some(_) => "tree.indent for each level, then the arrow's box, empty for a row that is no folder, and tree.arrow_icon_gap or tree.arrow_gap; a folder's arrow in tree.arrow's colour at the row's state, and tree.branch_line's lines where the theme states them (native-theme-gpui/widgets/list_row.rs, ListRow::tree)",
            None => "none: the theme states no tree.indent",
        })
        .not_themeable("right-click", "a 1px outline in selection, the Tree's own: it marks the ListItem the row is given to it in, after the row is built (gpui-component/tree.rs, RenderOnce for Tree; list/list_item.rs, ListItem::render). The row's hovered fill and text still follow the pointer")
        .instance("right margin", scrollbar_room(true, gutter))
        .instance("click", "a full click, the press released on the row, selects it and opens or closes a folder; a press dragged off the row does neither (gpui-base/tree.rs, TreeState::on_entry_click)")
}

/// The colours of an Avatar with a name and no picture.
const INITIALS_COLOURS: &str = "none from the theme: a named Avatar with no picture takes its fill, initials and edge from three OKLCH literals picked by a hash of its initials -- twelve hues, a light and a dark set -- and only the mode is the theme's (avatar/avatar.rs, IdentityColor::from_hue)";

/// The notes every Avatar of the page shares, `colours` saying where its
/// colours come from.
fn avatar_notes(info: WidgetInfo, colours: &'static str) -> WidgetInfo {
    info.not_themeable("colours", colours)
        .not_themeable("corner radius", "a circle, through radius_full() -- and square where the theme's radius is 0, since radius_full() follows it (theme/mod.rs, Theme::radius_full)")
        .not_themeable("size", "configurable via Size enum")
}

/// An `Avatar` named `name`.
pub fn avatar(name: &str) -> WidgetInfo {
    avatar_notes(
        WidgetInfo::new("Avatar").variant(name.to_string()),
        INITIALS_COLOURS,
    )
    .instance("name", name.to_string())
}

/// The `Avatar` named `name` of a picture, of one that is not there, or of a
/// size of its own, as `kind` says.
pub fn avatar_of(t: &Theme, name: &str, kind: AvatarKind) -> WidgetInfo {
    let (variant, colours) = match kind {
        AvatarKind::Picture => (
            "picture",
            "the picture's own, over all of the circle but its edge, which is the theme's (avatar/avatar.rs, Avatar::render)",
        ),
        AvatarKind::FailedPicture => (
            "picture that is not there",
            "the fill and the initials are not the theme's but two OKLCH literals picked by a hash of the initials, as with no picture (avatar/avatar.rs, IdentityColor::from_hue); the edge is the theme's",
        ),
        AvatarKind::OwnSize => ("a size of its own", INITIALS_COLOURS),
    };
    let info = avatar_notes(WidgetInfo::new("Avatar").variant(variant), colours)
        .instance("name", name.to_string());
    let edge = claim(
        "border",
        "border",
        t.border,
        "gpui-component/avatar/avatar.rs:101",
    );
    match kind {
        AvatarKind::Picture => info.color(edge).instance(
            "picture",
            "half as high again as it is wide, drawn by the showcase in primary, primary_foreground and muted: it covers the circle and is cropped to its middle, the muted bands above and below left out (avatar/avatar.rs, Avatar::render, ObjectFit::Cover)",
        ),
        AvatarKind::FailedPicture => info.color(edge).instance(
            "picture",
            "an asset the showcase does not have: the initials show in its place, as with no picture, while the edge stays the theme's border, a picture's (avatar/avatar.rs, Avatar::render, with_fallback)",
        ),
        AvatarKind::OwnSize => info.instance(
            "size",
            format!(
                "{}px on a side, given as Size::Size, the showcase's own; the initials are 0.4 of it, a literal (avatar/mod.rs, avatar_text_size)",
                px_text(crate::demo::AVATAR_OWN_SIZE.as_f32())
            ),
        ),
    }
}

/// An `AvatarGroup` of Avatars named `names`, showing `limit` of them, which
/// report through the group.
pub fn avatar_group(names: &[&str], limit: usize) -> WidgetInfo {
    avatar_notes(WidgetInfo::new("AvatarGroup"), INITIALS_COLOURS)
        .not_themeable("limit", match names.len().checked_sub(limit) {
            Some(dropped) if dropped > 0 => format!("{limit} shown and {dropped} dropped with no marker: the overflow marker is an Avatar named ⋯, not a +N count, and only AvatarGroup::ellipsis adds it, which this demo does not call (avatar/avatar_group.rs, AvatarGroup::ellipsis)"),
            _ => format!("all {} shown: the limit, {limit}, drops none (avatar/avatar_group.rs, AvatarGroup::limit)", names.len()),
        })
        .instance("avatars", format!("{}, limited to {limit}. AvatarGroup::child takes an Avatar, not an element a target could wrap, so they report through the group (avatar/avatar_group.rs, AvatarGroup::child)", names.join(", ")))
}

/// The notes every Bubble but a Ghost one shares.
fn bubble_surface(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.config(
        "border-radius",
        format!("radius_2xl(): {}px", t.radius_2xl().as_f32()),
    )
    .not_themeable("surface padding", "px_3 / py_2 -- rems, so the platform's font -- and settable: Bubble::content takes a BubbleContent, which applies the caller's refinement last (bubble.rs, BubbleContent). native-theme states no bubble")
}

/// What a `Bubble` of `kind` paints: its arm of upstream's content surface
/// (bubble.rs, BubbleContent), the fill and the text, and an Outline's edge.
fn bubble_colours(t: &Theme, kind: BubbleKind) -> Vec<ColorClaim> {
    match kind {
        BubbleKind::Filled => vec![
            claim("bg", "primary", t.primary, "gpui-component/bubble.rs:221"),
            claim(
                "text",
                "primary_foreground",
                t.primary_foreground,
                "gpui-component/bubble.rs:222",
            ),
        ],
        BubbleKind::Secondary => vec![
            claim("bg", "muted", t.muted, "gpui-component/bubble.rs:228"),
            claim(
                "text",
                "secondary_foreground",
                t.secondary_foreground,
                "gpui-component/bubble.rs:229",
            ),
        ],
        BubbleKind::Muted => vec![
            claim("bg", "muted", t.muted, "gpui-component/bubble.rs:231"),
            claim(
                "text",
                "foreground",
                t.foreground,
                "gpui-component/bubble.rs:232",
            ),
        ],
        // `mix_oklab`'s factor is the first colour's share (theme/color.rs:
        // 44-49), and the arm picks it by the mode (bubble.rs:236).
        BubbleKind::Tinted => vec![
            if t.is_dark() {
                claim(
                    "bg, 24% primary mixed with 76% background",
                    "primary",
                    t.primary.mix_oklab(t.background, 0.24),
                    "gpui-component/bubble.rs:234-237",
                )
            } else {
                claim(
                    "bg, 12% primary mixed with 88% background",
                    "primary",
                    t.primary.mix_oklab(t.background, 0.12),
                    "gpui-component/bubble.rs:234-237",
                )
            },
            claim(
                "text",
                "foreground",
                t.foreground,
                "gpui-component/bubble.rs:232",
            ),
        ],
        BubbleKind::Outline => vec![
            claim("border", "border", t.border, "gpui-component/bubble.rs:240"),
            claim(
                "bg",
                "background",
                t.background,
                "gpui-component/bubble.rs:235",
            ),
            claim(
                "text",
                "foreground",
                t.foreground,
                "gpui-component/bubble.rs:232",
            ),
        ],
        BubbleKind::Ghost => vec![
            claim(
                "bg",
                "transparent",
                t.transparent,
                "gpui-component/bubble.rs:246",
            ),
            claim(
                "text",
                "foreground",
                t.foreground,
                "gpui-component/bubble.rs:247",
            ),
        ],
        // The semantic tokens name danger destructive (theme/mod.rs:596); the
        // Destructive arm reads it at a share picked by the mode
        // (bubble.rs:250-255).
        BubbleKind::Destructive => vec![
            if t.is_dark() {
                claim(
                    "bg, destructive at 20% (bubble.rs:250)",
                    "danger",
                    t.danger.opacity(0.2),
                    "gpui-component/theme/mod.rs:596",
                )
            } else {
                claim(
                    "bg, destructive at 10% (bubble.rs:250)",
                    "danger",
                    t.danger.opacity(0.1),
                    "gpui-component/theme/mod.rs:596",
                )
            },
            claim(
                "text, destructive (bubble.rs:255)",
                "danger",
                t.danger,
                "gpui-component/theme/mod.rs:596",
            ),
        ],
    }
}

/// A `Bubble` of `kind`, `outgoing` or incoming.
pub fn bubble(t: &Theme, kind: BubbleKind, outgoing: bool) -> WidgetInfo {
    let side = if outgoing { "outgoing" } else { "incoming" };
    let info = WidgetInfo::new("Bubble")
        .variant(format!("{}, {side}", kind.name()))
        .colors(bubble_colours(t, kind));
    let info = match kind {
        BubbleKind::Ghost => info.not_themeable("surface", "none: the Ghost arm drops the border, the corner radius and the padding -- border_0, the radius tokens' none, p_0 (bubble.rs, BubbleContent)"),
        BubbleKind::Tinted => bubble_surface(info, t).not_themeable("tint", "a mix of primary into background by a literal share, 12% in light mode and 24% in dark (bubble.rs, BubbleContent)"),
        _ => bubble_surface(info, t),
    };
    info.not_themeable("token path", "a Bubble reads cx.theme().semantic_tokens().colors, not the ThemeColor fields directly (bubble.rs, the content surface). The values are the same; the access path is a third one, beside cx.theme().field and the Theme impl's own self.tokens.field")
        .not_themeable("max width", "80% of the row unless the Bubble's own refinement, applied last, sets another (bubble.rs, Bubble::render)")
}

/// A `Message` row, `outgoing` or incoming, from `sender`, reading `text`.
/// Its Avatar reports itself; its Bubble -- Filled for an outgoing message,
/// Muted for an incoming one -- reports through it.
pub fn message(t: &Theme, outgoing: bool, sender: &str, text: &str) -> WidgetInfo {
    let (side, kind, place) = if outgoing {
        ("outgoing", BubbleKind::Filled, "end")
    } else {
        ("incoming", BubbleKind::Muted, "start")
    };
    WidgetInfo::new("Message")
        .variant(side)
        // The Message panel names its colours as the bubble's.
        .colors(bubble_colours(t, kind).into_iter().map(|c| ColorClaim {
            role: match c.role {
                "bg" => "bubble bg",
                "text" => "bubble text",
                role => role,
            },
            ..c
        }))
        .instance("bubble", format!("{}, at the {place} of the row. MessageContent::bubble takes the Bubble itself, so it reports through the Message (gpui-component/message.rs, MessageContent::bubble)", kind.name()))
        .not_themeable("bubbles", "a Message delegates its bubble to Bubble, so the fill is Bubble's and the citations point there")
        .not_themeable("slot gap", "rems(0.625) -- the platform's font, not a literal -- and settable: Message applies the caller's refinement last, and the stack takes Message::with_stack_style. Only the 0.5rem between avatar and content is out of reach (gpui-component/message.rs, Message::render)")
        .not_themeable("avatar", "a shared size-8 minimum, kept flush with the bubble's bottom edge (gpui-component/message.rs, the avatar slot's RenderOnce: min_w_8, self_end), coloured like the Avatar panel's: OKLCH literals hashed from the sender's initials, not theme colours. The Avatar reports itself")
        .instance("sender", sender.to_string())
        .instance("text", text.to_string())
}

/// The `MessageScroller` over a thread of `messages`, in the showcase's
/// frame.
pub fn message_scroller(t: &Theme, messages: usize) -> WidgetInfo {
    WidgetInfo::new("MessageScroller")
        .color(claim(
            "bottom fade",
            "background",
            t.background,
            "showcase",
        ))
        .color(claim(
            "scrollbar",
            "scrollbar_thumb",
            t.scrollbar_thumb,
            "gpui-component/theme/mod.rs:484",
        ))
        .color(claim(
            "jump button",
            "background",
            t.background,
            "gpui-component/message_scroller.rs:703",
        ))
        .color(claim(
            "jump button edge",
            "border",
            t.border,
            "gpui-component/message_scroller.rs:702",
        ))
        .color(claim(
            "jump button icon",
            "foreground",
            t.foreground,
            "gpui-component/message_scroller.rs:704",
        ))
        .color(claim("frame", "border", t.border, "showcase"))
        .not_themeable("jump button", "appears once the user scrolls away from the tail, fading over a 200ms module const rather than the theme's motion tokens (message_scroller.rs, JUMP_BUTTON_TRANSITION)")
        .not_themeable("own icons", super::own_icons("ArrowDown on the jump button it shows once the thread is scrolled away from its end (message_scroller.rs, MessageScroller)"))
        .instance("rows", format!("{messages} Message rows, rendered on demand; each reports itself"))
        .instance("follow", "FollowMode::Tail: Send scrolls the thread to the new row (message_scroller.rs, MessageScrollerState::new)")
        .instance("frame", "the showcase's own frame around the scroller, not the widget's")
}

/// An `Attachment` card for `file` in `status`, its media `icon` of the
/// chosen icon theme; `clickable` is whether a click steps it to the next
/// status.
pub fn attachment(
    t: &Theme,
    status: AttachmentStatus,
    file: &str,
    clickable: bool,
    icon: &SampleIcon,
) -> WidgetInfo {
    let info = WidgetInfo::new("Attachment")
        .variant(format!("{status:?}"))
        .color(claim(
            "bg",
            "background",
            t.background,
            "gpui-component/attachment.rs:451",
        ))
        .color(claim(
            "title",
            "foreground",
            t.foreground,
            "gpui-component/attachment.rs:452",
        ));
    // The semantic tokens name danger destructive (theme/mod.rs:596); a
    // failed card reads it at full strength and at 10%.
    let info = if status == AttachmentStatus::Failed {
        info.color(claim(
            "border, destructive (attachment.rs:445-446)",
            "danger",
            t.danger,
            "gpui-component/theme/mod.rs:596",
        ))
        .color(claim(
            "media bg, destructive at 10% (attachment.rs:867-868)",
            "danger",
            t.danger.opacity(0.1),
            "gpui-component/theme/mod.rs:596",
        ))
        .color(claim(
            "status glyph, upstream's Ban, destructive (attachment.rs:827, 872-873)",
            "danger",
            t.danger,
            "gpui-component/theme/mod.rs:596",
        ))
        .color(claim(
            "description, destructive (attachment.rs:1171-1172)",
            "danger",
            t.danger,
            "gpui-component/theme/mod.rs:596",
        ))
        .not_themeable("failed tint", "the semantic layer renames danger to destructive, and a failed card draws its border, status glyph and description in it (theme/mod.rs, color_tokens; attachment.rs, Attachment::render)")
    } else {
        info.color(claim(
            "border",
            "border",
            t.border,
            "gpui-component/attachment.rs:448",
        ))
        .color(claim(
            "media bg",
            "muted",
            t.muted,
            "gpui-component/attachment.rs:870",
        ))
        .colors(
            if matches!(
                status,
                AttachmentStatus::Uploading | AttachmentStatus::Processing
            ) {
                Some(claim(
                    "status spinner, in place of the media icon",
                    "primary",
                    t.primary,
                    "gpui-component/attachment.rs:823",
                ))
            } else {
                // A raster icon keeps its own colours (`icon.note`).
                (icon.shown() && !icon.is_raster()).then(|| {
                    claim(
                        "media icon",
                        "foreground",
                        t.foreground,
                        "gpui-component/attachment.rs:875",
                    )
                })
            },
        )
        .color(claim(
            "description",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/attachment.rs:1173",
        ))
    };
    let info = match status {
        AttachmentStatus::Pending => info.not_themeable("pending", "a dashed border (attachment.rs, Attachment::render: border_dashed)"),
        AttachmentStatus::Uploading | AttachmentStatus::Processing => info
            .not_themeable("in-progress title", "the ShimmerText highlight, driven by the status (attachment.rs, AttachmentTitle::render)")
            .not_themeable("own icons", super::own_icons("the status Spinner's Loader (attachment.rs, AttachmentMedia::render; gpui-component/spinner.rs, Spinner)")),
        AttachmentStatus::Failed => info.not_themeable("own icons", super::own_icons("the failed status glyph, Ban (attachment.rs, AttachmentMedia::render)")),
        AttachmentStatus::Complete => info,
    };
    let info = if clickable {
        info.color(claim(
            "hover bg, muted at 50%",
            "muted",
            t.muted.opacity(0.5),
            "gpui-component/attachment.rs:457",
        ))
        .instance("click", "steps it to the next status: Pending, Uploading, Processing, Complete, Failed, then Pending again")
    } else {
        info
    };
    let media = if matches!(
        status,
        AttachmentStatus::Pending | AttachmentStatus::Complete
    ) {
        icon.note("the media frame is empty")
    } else {
        "replaced by the status glyph while the card has no image (attachment.rs, AttachmentMedia::render)".to_string()
    };
    info.config(
        "border-radius",
        format!("radius_lg: {}px", t.radius_lg.as_f32()),
    )
    .not_themeable(
        "size",
        "a fixed chip: 3.5 rem tall and 14.5 rem wide at Medium (attachment.rs, CardMetrics)",
    )
    .instance("file", file.to_string())
    .instance("media icon", media)
}
