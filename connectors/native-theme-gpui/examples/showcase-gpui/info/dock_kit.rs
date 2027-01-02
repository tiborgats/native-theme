//! What the Layout page's `DockArea` (`demo::dock_kit`) reports about itself.

use gpui_component::{tab::TabVariant, theme::Theme};

use super::{WidgetInfo, claim, layout::upstream_tab_row};
use crate::demo::dock_kit::{BOTTOM_PANELS, CENTRE_PANELS, LEFT_PANEL, RIGHT_PANEL};

/// The Layout page's `DockArea`, gpui-component's `DockSkin` drawing its tab
/// bars in `variant`, named `label`, its bottom dock beneath the side docks
/// where `spans_sides`, its closable tabs with a close button where
/// `close_buttons` (`demo::dock_kit::dock_area`).
pub fn dock_area(
    t: &Theme,
    (label, variant): (&str, TabVariant),
    spans_sides: bool,
    close_buttons: bool,
) -> WidgetInfo {
    let info = WidgetInfo::new("DockArea")
        .variant(format!("{label} tabs"))
        .color(claim(
            "panel ground",
            "background",
            t.background,
            "gpui-component/dock/tab_panel.rs:951",
        ))
        .color(claim(
            "panel text",
            "muted_foreground",
            t.muted_foreground,
            "showcase",
        ))
        .color(claim(
            "line where a dragged tab drops, 2px",
            "drag_border",
            t.drag_border,
            "gpui-component/dock/tab_panel.rs:839",
        ))
        .color(claim(
            "ground where a dragged tab drops",
            "drop_target",
            t.drop_target,
            "gpui-component/dock/tab_panel.rs:882",
        ))
        .color(claim(
            "dragged tab's ghost",
            "tab_active",
            t.tab_active,
            "gpui-component/dock/tab_panel.rs:103",
        ));
    // Only the Tab variant joins the bar's button areas to the tabs, in the
    // bar's fill with its rule under them (dock/tab_panel.rs, `joined`); the
    // others are drawn as their TabBar draws them.
    let joined = variant == TabVariant::Tab;
    let info = if joined {
        upstream_tab_row(t, info)
            .color(claim(
                "button areas",
                "tab_bar",
                t.tab_bar,
                "gpui-component/dock/tab_panel.rs:927",
            ))
            .color(claim(
                "button areas' rule and start line",
                "border",
                t.border,
                "gpui-component/dock/tab_panel.rs:926",
            ))
    } else {
        info.not_themeable("tabs", format!("drawn as gpui-component's TabBar of the {label} variant draws them, in that variant's tokens, and the bar's buttons stand on the bar's own ground with no rule of their own (gpui-component/tab/tab.rs, TabVariant; gpui-component/dock/tab_panel.rs, joined)"))
    };
    let info = match (close_buttons, joined) {
        (true, true) => info.color(claim(
            "close button's icon",
            "secondary_foreground",
            t.secondary_foreground,
            "gpui-component/dock/tab_panel.rs:743",
        )),
        (true, false) => info.config("close button's icon", "the colour of its tab's own text in this variant (gpui-component/dock/tab_panel.rs, close_foreground)"),
        (false, _) => info,
    };
    let info = if close_buttons {
        info.color(claim(
            "close button hovered",
            "secondary_hover",
            t.secondary_hover,
            "gpui-component/dock/tab_panel.rs:764",
        ))
        .color(claim(
            "close button pressed",
            "secondary_active",
            t.secondary_active,
            "gpui-component/dock/tab_panel.rs:765",
        ))
    } else {
        info
    };
    let bottom = if spans_sides {
        "beneath the left and right docks, the area's whole width: DockArea::set_bottom_dock_spans_sides(true) (gpui-base/dock/dock_area.rs, set_bottom_dock_spans_sides)"
    } else {
        "in the centre's column, between the left and right docks: upstream's default (gpui-base/dock/dock_area.rs, bottom_dock_spans_sides)"
    };
    let close = if close_buttons {
        "a tab that can be closed shows a close button, which a screen reader reads as Close: DockSkin::set_close_button_visible(true)"
    } else {
        "no tab shows a close button, upstream's default"
    };
    info.instance("panels", format!("a centre of one tab group, {}; a left dock, {LEFT_PANEL}; a right dock, {RIGHT_PANEL}; a bottom dock of one tab group, {}. Each is a panel of the showcase's own", CENTRE_PANELS.join(", "), BOTTOM_PANELS.join(", ")))
        .instance("tab variant", format!("{label}: the radio buttons above choose it, and DockSkin::set_tab_variant hands it to every tab bar of the area (gpui-component/dock/mod.rs, set_tab_variant)"))
        .instance("close", format!("{close}; a middle click on the tab closes it either way. The centre's first panel, and the docks' panels, cannot be closed (gpui-component/dock/tab_panel.rs, can_close)"))
        .instance("controls after the tabs", "the area after a bar's tabs takes room, and in the Tab variant draws its start line, only while it holds a control: the panel's menu, or the button that folds a dock. The bottom dock's panels have no menu (gpui-component/dock/tab_panel.rs, has_controls)")
        .instance("overflow button", "while a tab group's tabs are wider than its bar (the centre holds nine for that), an extra-small ghost Button with a caret stands at the bar's end, and its menu lists the group's tabs, the shown one checked; a group whose tabs fit shows none (gpui-component/tab/tab_bar.rs, menu_when_overflowing). Its colours are a ghost Button's and the menu's, which the Buttons page and the menus state")
        .instance("bottom dock", bottom)
        .instance("drag", "a tab dragged to another group joins it, and dragged to a group's side splits it (gpui-base/dock/tab_group.rs, TabGroup)")
        .not_themeable("dock sizes", "each dock at the size a new dock takes, gpui-base's PANEL_MIN_SIZE twice, until a drag of its edge (gpui-base/dock/dock_area.rs, set_dock), and a centre of at least PANEL_MIN_SIZE (gpui-base/dock/dock_area.rs, center_min_size): px literals, and native-theme states no dock")
        .not_themeable("dock edges", "a dock's outer edge is gpui-component's own resize handle, a 1px line in border and a pill in muted_foreground under the pointer, built inside the skin's render_dock where no hook reaches it (gpui-component/resizable.rs, render_resize_handle_with). The README's Limits say so")
}
