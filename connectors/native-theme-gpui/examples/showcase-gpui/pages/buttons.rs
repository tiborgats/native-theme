//! The Buttons page.

use gpui::{Context, IntoElement, ParentElement, Styled, Window, prelude::*};
use gpui_component::{IconName, Size};

use crate::app::Showcase;
use crate::demo::{self, ButtonKind, ButtonState, DemoButton};
use crate::pages::page_root;
use crate::support::{h_row, metric, with_gap};
use crate::{
    BUTTONS_DANGER, BUTTONS_DISABLED_SECONDARY, BUTTONS_HEADING_VARIANTS, BUTTONS_LOADING_NO_ICON,
    BUTTONS_PRIMARY, BUTTONS_TEXT, BUTTONS_TOGGLE_STAR, PROBE_CLIPBOARD, probe,
};

/// The variant row: one Button per variant native-theme has that the
/// showcase builds, as `(id, label, variant)`; under a native theme each the
/// theme-drawn `widgets::Button`.
const VARIANTS: [(&str, &str, ButtonKind); 7] = [
    ("buttons-standard", "Standard", ButtonKind::Default),
    (BUTTONS_PRIMARY, "Primary", ButtonKind::Primary),
    ("buttons-secondary", "Secondary", ButtonKind::Secondary),
    (BUTTONS_DANGER, "Destructive", ButtonKind::Danger),
    ("buttons-outline", "Outlined", ButtonKind::DefaultOutline),
    ("buttons-flat", "Flat", ButtonKind::Ghost),
    ("buttons-link", "Link", ButtonKind::Link),
];

/// The component row: gpui-component's own Button under every theme,
/// refined by `geometry::button`, one per variant it has that native-theme
/// has not and one per connector variant (`variants::*`), as `(id, label,
/// variant)`.
const COMPONENT_VARIANTS: [(&str, &str, ButtonKind); 7] = [
    ("buttons-success", "Success", ButtonKind::Success),
    ("buttons-warning", "Warning", ButtonKind::Warning),
    ("buttons-info", "Info", ButtonKind::Info),
    (BUTTONS_TEXT, "Text", ButtonKind::Text),
    (
        "buttons-primary-outline",
        "Primary outline",
        ButtonKind::PrimaryOutline,
    ),
    ("buttons-ghost", "Ghost", ButtonKind::Ghost),
    ("buttons-bordered", "Bordered", ButtonKind::Bordered),
];

/// The size row, as `(id, label, size)`.
const SIZES: [(&str, &str, Size); 4] = [
    ("buttons-size-xsmall", "XSmall", Size::XSmall),
    ("buttons-size-small", "Small", Size::Small),
    ("buttons-size-medium", "Medium", Size::Medium),
    ("buttons-size-large", "Large", Size::Large),
];

/// The disabled row, as `(id, label, variant)`.
const DISABLED: [(&str, &str, ButtonKind); 3] = [
    (
        "buttons-disabled-primary",
        "Disabled Primary",
        ButtonKind::Primary,
    ),
    (
        BUTTONS_DISABLED_SECONDARY,
        "Disabled Secondary",
        ButtonKind::Secondary,
    ),
    (
        "buttons-disabled-danger",
        "Disabled Danger",
        ButtonKind::Danger,
    ),
];

/// The icon row, as `(id, label, variant, icon)`: each icon is the chosen
/// icon theme's.
const WITH_ICONS: [(&str, &str, ButtonKind, IconName); 3] = [
    (
        "buttons-icon-save",
        "Save",
        ButtonKind::Primary,
        IconName::Check,
    ),
    (
        "buttons-icon-search",
        "Search",
        ButtonKind::Default,
        IconName::Search,
    ),
    (
        "buttons-icon-delete",
        "Delete",
        ButtonKind::Danger,
        IconName::Delete,
    ),
];

impl Showcase {
    // -----------------------------------------------------------------------
    // Page: Buttons
    // -----------------------------------------------------------------------
    pub(crate) fn render_buttons_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + InteractiveElement {
        let ui = &self.info_ui;
        let spinner_icons = self.spinner_icons();
        // Controls side by side, `layout.widget_gap` apart.
        let widget_gap = metric(cx, native_theme_gpui::geometry::widget_gap);
        let row = || with_gap(h_row(cx), widget_gap);
        let on_bold = cx.listener(|this, checked: &bool, _w, cx| {
            this.toggle_bold = *checked;
            cx.notify();
        });
        let on_italic = cx.listener(|this, checked: &bool, _w, cx| {
            this.toggle_italic = *checked;
            cx.notify();
        });
        let on_period = cx.listener(|this, checks: &Vec<bool>, _w, cx| {
            this.toggle_period = checks.iter().position(|checked| *checked);
            cx.notify();
        });
        page_root(cx)
            .flex_1()
            .child(demo::heading(ui, cx, BUTTONS_HEADING_VARIANTS, "Button Variants: native-theme's, drawn by the theme"))
            .child(
                row()
                    .flex_wrap()
                    .children(VARIANTS.map(|(id, label, kind)| {
                        demo::button(
                            ui,
                            cx,
                            DemoButton {
                                id,
                                label,
                                kind,
                                state: ButtonState::Idle,
                                icon: None,
                            },
                        )
                    })),
            )
            .child(demo::heading(ui, cx, "buttons-heading-component", "gpui-component's Button: its own variants and the connector's ghost_button and bordered_button"))
            .child(
                row()
                    .flex_wrap()
                    .children(COMPONENT_VARIANTS.map(|(id, label, kind)| {
                        demo::component_button(
                            ui,
                            cx,
                            DemoButton {
                                id,
                                label,
                                kind,
                                state: ButtonState::Idle,
                                icon: None,
                            },
                        )
                    })),
            )
            .child(demo::heading(ui, cx, "buttons-heading-sizes", "Button Sizes"))
            .child(row().items_end().children(
                SIZES.map(|(id, label, size)| demo::sized_button(ui, cx, id, label, size)),
            ))
            .child(demo::heading(ui, cx, "buttons-heading-group", "ButtonGroup"))
            .child(h_row(cx).child(demo::button_group(
                ui,
                cx,
                "buttons-group",
                &["Left", "Center", "Right"],
            )))
            .child(demo::heading(ui, cx, "buttons-heading-disabled", "Disabled State"))
            .child(row().children(DISABLED.map(|(id, label, kind)| {
                demo::button(
                    ui,
                    cx,
                    DemoButton {
                        id,
                        label,
                        kind,
                        state: ButtonState::Disabled,
                        icon: None,
                    },
                )
            })))
            .child(demo::heading(ui, cx, "buttons-heading-loading", "Loading State"))
            .child(
                row()
                    .child(demo::loading_button(
                        ui,
                        cx,
                        DemoButton {
                            id: "buttons-loading",
                            label: "Loading...",
                            kind: ButtonKind::Primary,
                            state: ButtonState::Loading,
                            // gpui-component's `Button` draws its spinner in
                            // place of its icon (`button/button_icon.rs`):
                            // the chosen icon theme's loading icon, which the
                            // spinner turns. Where the widget icons serve the
                            // chosen set's Loader, the Spinner's own default
                            // is already that set's, and neither loading
                            // Button is given a loading icon
                            // (`demo::button_turning`). The theme-drawn one
                            // draws the theme's spinner in its icon's place.
                            icon: Some(self.sample_icon(IconName::Loader)),
                        },
                        None,
                        &spinner_icons,
                    ))
                    // Without an icon, where one would sit
                    // (`button/button.rs`, `RenderOnce for Button`), turning
                    // the same loading icon.
                    .child(demo::loading_button(
                        ui,
                        cx,
                        DemoButton {
                            id: BUTTONS_LOADING_NO_ICON,
                            label: "Loading, no icon...",
                            kind: ButtonKind::Primary,
                            state: ButtonState::Loading,
                            icon: None,
                        },
                        Some(self.sample_icon(IconName::Loader)),
                        &spinner_icons,
                    )),
            )
            .child(demo::heading(ui, cx, "buttons-heading-icons", "Buttons with Icons"))
            .child(
                row()
                    .children(WITH_ICONS.map(|(id, label, kind, icon)| {
                        demo::button(
                            ui,
                            cx,
                            DemoButton {
                                id,
                                label,
                                kind,
                                state: ButtonState::Idle,
                                icon: Some(self.sample_icon(icon)),
                            },
                        )
                    })),
            )
            .child(demo::heading(ui, cx, "buttons-heading-dropdown", "DropdownButton"))
            .child(
                row()
                    .child(demo::dropdown_button(
                        ui,
                        cx,
                        "buttons-dropdown-save",
                        "Save",
                        ButtonKind::Primary,
                        |menu, _w, _cx| {
                            menu.menu("Save as Draft", Box::new(gpui::NoAction))
                                .separator()
                                .menu("Export as PDF", Box::new(gpui::NoAction))
                        },
                    ))
                    .child(demo::dropdown_button(
                        ui,
                        cx,
                        "buttons-dropdown-actions",
                        "Actions",
                        ButtonKind::Default,
                        |menu, _w, _cx| {
                            menu.menu("Cut", Box::new(gpui::NoAction))
                                .menu("Copy", Box::new(gpui::NoAction))
                                .menu("Paste", Box::new(gpui::NoAction))
                        },
                    )),
            )
            .child(demo::heading(ui, cx, "buttons-heading-toggle", "Toggle & ToggleGroup"))
            .child(
                row()
                    .items_center()
                    .child(demo::toggle(
                        ui,
                        cx,
                        BUTTONS_TOGGLE_STAR,
                        &self.sample_icon(IconName::Star),
                        "Star",
                        self.toggle_bold,
                        on_bold,
                    ))
                    .child(demo::toggle(
                        ui,
                        cx,
                        "buttons-toggle-heart",
                        &self.sample_icon(IconName::Heart),
                        "Heart",
                        self.toggle_italic,
                        on_italic,
                    ))
                    .child(demo::toggle_group(
                        ui,
                        cx,
                        "buttons-toggle-group",
                        &["Left", "Center", "Right"],
                    ))
                    .child(demo::segmented_toggle_group(
                        ui,
                        cx,
                        "buttons-toggle-segmented",
                        &["Day", "Week", "Month", "Year"],
                        self.toggle_period,
                        on_period,
                    )),
            )
            .child(demo::heading(ui, cx, "buttons-heading-clipboard", "Clipboard"))
            .child(
                row()
                    .child(probe(
                        PROBE_CLIPBOARD,
                        demo::clipboard(
                            ui,
                            cx,
                            "buttons-clipboard-cargo",
                            "cargo add native-theme",
                            None,
                        ),
                    ))
                    .child(demo::clipboard(
                        ui,
                        cx,
                        "buttons-clipboard-npm",
                        "npm install native-theme",
                        None,
                    ))
                    .child(demo::clipboard(
                        ui,
                        cx,
                        "buttons-clipboard-labelled",
                        "native-theme",
                        Some("Copy the name"),
                    )),
            )
            .child(demo::heading(ui, cx, "buttons-heading-toolbar", "Toolbar & ToolbarGroup"))
            .child(h_row(cx).child(demo::component_toolbar(
                ui,
                cx,
                window.is_window_active(),
                &self.icon_set_label(),
                self.tool_items(&[
                    ("buttons-toolbar-undo", IconName::Undo2, "Undo"),
                    ("buttons-toolbar-redo", IconName::Redo2, "Redo"),
                    ("buttons-toolbar-copy", IconName::Copy, "Copy"),
                ]),
                self.tool_items(&[
                    ("buttons-toolbar-search", IconName::Search, "Search"),
                    ("buttons-toolbar-maximize", IconName::Maximize, "Maximize"),
                    ("buttons-toolbar-settings", IconName::Settings, "Settings"),
                ]),
            )))
    }

    /// The component Toolbar's Buttons, as `(id, icon, name)`, each icon as
    /// the chosen icon theme gives it.
    fn tool_items(&self, items: &[(&'static str, IconName, &'static str)]) -> Vec<demo::ToolItem> {
        items
            .iter()
            .map(|(id, icon, label)| demo::ToolItem {
                id,
                icon: icon.clone(),
                drawn: self.chrome_icon(icon),
                label,
            })
            .collect()
    }
}
