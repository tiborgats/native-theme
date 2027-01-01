//! What the Layout page's samples of `demo::layout_kit` report about
//! themselves.

use gpui_component::theme::Theme;

use super::{WidgetInfo, claim, layout::upstream_tab_row};

/// gpui-component's own `TabBar` whose `tabs` the user drags into another
/// order, `shown` the selected one (`demo::layout_kit::reorder_tab_row`);
/// `styled` where a native theme is installed.
pub fn reorder_tab_row(t: &Theme, tabs: &[&'static str], shown: &str, styled: bool) -> WidgetInfo {
    let info = upstream_tab_row(t, WidgetInfo::new("TabBar").variant("Tab, reorderable"))
        .color(claim(
            "drop line, 2px",
            "drag_border",
            t.drag_border,
            "gpui-component/tab/tab_bar.rs:390",
        ))
        .color(claim(
            "dragged tab's ghost",
            "tab_active",
            t.tab_active,
            "gpui-component/tab/tab_bar.rs:1241",
        ))
        .color(claim(
            "dragged tab's ghost, text",
            "tab_foreground",
            t.tab_foreground,
            "gpui-component/tab/tab_bar.rs:1242",
        ))
        .color(claim(
            "dragged tab's ghost, border",
            "border",
            t.border,
            "gpui-component/tab/tab_bar.rs:1239",
        ))
        .config(
            "dragged tab's ghost, border-radius",
            format!("radius: {}px", t.radius.as_f32()),
        )
        .not_themeable("dragged tab's ghost, opacity", "0.75, a literal, with its padding in rems (gpui-component/tab/tab_bar.rs, TabBarDragPreview)")
        .not_themeable("label font", "text_sm, the Tab's own: the ghost reads the Tab's label and nothing else, and a label lettered in the theme's tab.label(NONE) would be the Tab's child, which leaves the ghost empty (gpui-component/tab/tab_bar.rs, attach_drag_reorder)");
    let info = if styled {
        info.config(
            "tab size",
            "at least tab.tab(NONE).min_size, where the theme states it",
        )
    } else {
        info
    };
    info.instance("tabs", format!("{}, and one disabled, which starts no drag and takes no drop", tabs.join(", ")))
        .instance("selected", shown.to_string())
        .instance("drag", "drag a tab onto another: the line stands on the side of the tab the pointer is on, and the drop puts the dragged tab there. The bar only calls back with the two places; the showcase keeps the order, and the selected tab by its label (gpui-component/tab/tab_bar.rs, TabBar::on_reorder)")
}
