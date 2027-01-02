//! The Layout page.

use gpui::{
    Context, Decorations, IntoElement, ParentElement, Rems, SharedString, Styled, Window, div,
    prelude::*, px, rems,
};
use gpui_component::{IconName, v_flex, window_paddings};

use crate::app::Showcase;
use crate::demo::{
    self, ButtonKind, ButtonState, DemoButton, DemoCollapsible, GroupBoxKind, SeparatorKind,
    SidebarSample, SpacingBox, StepperKind, dock_kit, layout_kit,
};
use crate::pages::{CAROUSEL_SIDE_ROOM, page_root};
use crate::support::{
    NativeStyled as _, STEPPER_STEPS, SampleIcon, frame_drawer, h_row, layout_value, metric,
    with_gap,
};
use crate::{
    LAYOUT_BREADCRUMB, LAYOUT_COLLAPSIBLE, LAYOUT_COLLAPSIBLE_CONTENT, LAYOUT_COLLAPSIBLE_TOGGLE,
    LAYOUT_FOLDER_TAB_DISABLED, LAYOUT_FOLDER_TAB_LABELS, LAYOUT_FOLDER_TABS,
    LAYOUT_GROUP_BOX_NORMAL, LAYOUT_GROUP_BOX_OUTLINE, LAYOUT_SEPARATOR_DASHED,
    LAYOUT_SEPARATOR_SOLID, LAYOUT_SIDEBAR_COLLAPSED, LAYOUT_SIDEBAR_EXPANDED,
    LAYOUT_SIDEBAR_ITEMS, LAYOUT_SIDEBAR_TOGGLE, LAYOUT_TITLE_BAR, PROBE_STEPPER, Page,
    WINDOW_TITLE, probe,
};

/// The Separators, as `(id, kind)`.
const SEPARATORS: [(&str, SeparatorKind); 3] = [
    (LAYOUT_SEPARATOR_SOLID, SeparatorKind::Horizontal),
    (
        "layout-separator-labelled",
        SeparatorKind::Labelled("Section Break"),
    ),
    (LAYOUT_SEPARATOR_DASHED, SeparatorKind::Dashed),
];

/// The GroupBox gallery, as `(id, kind, title, content)`.
const GROUP_BOXES: [(&str, GroupBoxKind, &str, &str); 3] = [
    (
        LAYOUT_GROUP_BOX_NORMAL,
        GroupBoxKind::Normal,
        "Default",
        "Default style",
    ),
    (
        "layout-group-box-fill",
        GroupBoxKind::Fill,
        "Filled",
        "Filled background",
    ),
    (
        LAYOUT_GROUP_BOX_OUTLINE,
        GroupBoxKind::Outline,
        "Outline",
        "Outlined border",
    ),
];

/// The GroupBoxes by `geometry::group_box`, as `(id, title, content)`.
const THEMED_GROUP_BOXES: [(&str, Option<&str>, &str); 2] = [
    (
        "layout-group-box-themed",
        Some("Options"),
        "Under its title",
    ),
    ("layout-group-box-untitled", None, "Without a title"),
];

/// The Buttons in the spacing row, as `(id, label)`.
const SPACING_BUTTONS: [(&str, &str); 3] = [
    ("layout-spacing-one", "One"),
    ("layout-spacing-two", "Two"),
    ("layout-spacing-three", "Three"),
];

/// The Sidebar samples' header text.
const SIDEBAR_HEADER: &str = "Workspace";

/// The Sidebar samples' footer text, a user's name.
const SIDEBAR_FOOTER: &str = "Dana";

/// The height of gpui-component's Sidebar samples, `SIDEBAR_HEIGHT` with
/// room for a footer and for the padding a `SidebarHeader` and a
/// `SidebarFooter` take round their text (`p_2`, sidebar/header.rs and
/// sidebar/footer.rs), the showcase's own as well.
const SIDEBAR_FOOTED_HEIGHT: Rems = rems(16.);

/// The height of the connector's own Sidebar sample. A Sidebar lays its
/// items out as a list, which takes the height it is given (sidebar/mod.rs,
/// `RenderOnce for Sidebar`), so a sample needs one. The model states none,
/// so this is the showcase's own: room for the header and the three items,
/// in rems, so it grows with the text as the rows do (`h_7`,
/// sidebar/menu.rs:1001).
#[cfg(feature = "widgets")]
const SIDEBAR_HEIGHT: Rems = rems(12.);

/// How wide the connector's Sidebar sample is where the theme states no
/// `sidebar.width`: the showcase's own.
#[cfg(feature = "widgets")]
pub(crate) const NATIVE_SIDEBAR_WIDTH: gpui::Pixels = px(220.);

/// The toolkits native-theme has a connector for, as `(toolkit, crate)`:
/// the workspace's `connectors/` members less the widget crate beside one
/// (native-theme-egui-widgets, beside native-theme-egui), which a test holds
/// to the root Cargo.toml.
pub(crate) const CONNECTORS: [(&str, &str); 3] = [
    ("gpui", "native-theme-gpui"),
    ("iced", "native-theme-iced"),
    ("egui", "native-theme-egui"),
];

/// The Accordion's "Supported toolkits" answer, counted and named from
/// [`CONNECTORS`], so it cannot go stale as the presets' answer cannot.
pub(crate) fn supported_toolkits() -> String {
    let names: Vec<String> = CONNECTORS
        .iter()
        .map(|(toolkit, krate)| format!("{toolkit} ({krate})"))
        .collect();
    let named = match names.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    };
    format!(
        "{} toolkits, each through its own connector crate: {named}.",
        CONNECTORS.len()
    )
}

/// The heading of the `TitleBar` sample, on the platform `os` names
/// (`std::env::consts::OS`).
pub(crate) fn title_bar_heading(os: &str) -> String {
    format!(
        "TitleBar (a sample: {} draws this window's frame)",
        frame_drawer(os)
    )
}

/// The window's width, without the shadow it draws itself where the system
/// leaves its frame to it.
fn window_width(window: &Window) -> gpui::Pixels {
    let edge = window_paddings(window);
    let [all, left, right] = [window.viewport_size().width, edge.left, edge.right].map(f32::from);
    gpui::px(all - left - right)
}

/// The pages the Breadcrumb leads through to this one.
const BREADCRUMB_PAGES: [Page; 4] = [Page::Buttons, Page::Inputs, Page::Data, Page::Feedback];

impl Showcase {
    /// The connector's Sidebar, under its heading; nothing without the
    /// theme-drawn widgets.
    #[cfg(feature = "widgets")]
    fn native_sidebar_sample(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let ui = &self.info_ui;
        let showcase = cx.entity().downgrade();
        let on_choose = move |ix: usize, _: &mut Window, cx: &mut gpui::App| {
            showcase
                .update(cx, |this, cx| {
                    this.sidebar_choice = ix;
                    cx.notify();
                })
                .ok();
        };
        let in_window = f32::from(window_width(window));
        let width = match crate::support::resolved(cx).and_then(|r| r.sidebar.width) {
            Some(width) => px(width.in_window(in_window)),
            None => NATIVE_SIDEBAR_WIDTH,
        };
        vec![
            demo::heading(
                ui,
                cx,
                "layout-heading-native-sidebar",
                "Sidebar (widgets::Sidebar)",
            )
            .into_any_element(),
            demo::native_sidebar(
                ui,
                cx,
                crate::LAYOUT_NATIVE_SIDEBAR,
                LAYOUT_SIDEBAR_ITEMS.map(|(label, icon, ..)| {
                    let drawn = self.chrome_icon(&icon);
                    (label, icon, drawn)
                }),
                self.sidebar_choice,
                gpui::size(width.into(), SIDEBAR_HEIGHT.into()),
                std::rc::Rc::new(on_choose),
            )
            .into_any_element(),
        ]
    }

    /// Without the theme-drawn widgets there is none to show.
    #[cfg(not(feature = "widgets"))]
    fn native_sidebar_sample(&self, _: &Window, _: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        Vec::new()
    }

    /// The connector's disabled views and bars, under their heading; nothing
    /// without an installed theme.
    #[cfg(feature = "widgets")]
    fn disabled_samples(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        if crate::support::resolved(cx).is_none() {
            return Vec::new();
        }
        let widget_gap = metric(cx, native_theme_gpui::geometry::widget_gap);
        let heading = demo::heading(
            &self.info_ui,
            cx,
            "layout-heading-disabled",
            "Disabled (sidebar, list, table, scroll area, tabs, expander)",
        );
        let samples = demo::disabled_widgets(&self.info_ui, &self.content_scroll, window, cx);
        vec![
            heading.into_any_element(),
            with_gap(h_row(cx), widget_gap)
                .flex_wrap()
                .items_start()
                .children(samples)
                .into_any_element(),
        ]
    }

    /// Without the theme-drawn widgets there is none to show.
    #[cfg(not(feature = "widgets"))]
    fn disabled_samples(&self, _: &mut Window, _: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        Vec::new()
    }

    /// The TabBar whose tabs the user puts in another order, under its
    /// heading.
    fn reorder_sample(&self, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        let show = cx.listener(|this, ix: &usize, _w, cx| {
            this.layout_kit.show_tab(*ix);
            cx.notify();
        });
        let reorder = cx.listener(|this, places: &(usize, usize), _w, cx| {
            this.layout_kit.move_tab(*places);
            cx.notify();
        });
        vec![
            demo::heading(
                &self.info_ui,
                cx,
                "layout-heading-reorder-tabs",
                "TabBar, its tabs dragged into another order",
            )
            .into_any_element(),
            layout_kit::reorder_tab_row(&self.info_ui, cx, &self.layout_kit, show, reorder)
                .into_any_element(),
        ]
    }

    /// The DockArea, under its heading and the controls of its tab variant,
    /// its close buttons and its bottom dock.
    fn dock_sample(&self, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        let pick_variant = cx.listener(|this, ix: &usize, _w, cx| {
            this.dock_kit.set_variant(*ix, cx);
            cx.notify();
        });
        let toggle_spans = cx.listener(|this, spans: &bool, _w, cx| {
            this.dock_kit.set_spans_sides(*spans, cx);
            cx.notify();
        });
        let toggle_close = cx.listener(|this, visible: &bool, _w, cx| {
            this.dock_kit.set_close_buttons(*visible, cx);
            cx.notify();
        });
        let ui = &self.info_ui;
        let widget_gap = metric(cx, native_theme_gpui::geometry::widget_gap);
        let variants = dock_kit::VARIANTS.map(|(label, _)| label);
        vec![
            demo::heading(
                ui,
                cx,
                "layout-heading-dock",
                "DockArea (tab variant, close and overflow buttons, bottom dock beneath the sides)",
            )
            .into_any_element(),
            with_gap(h_row(cx), widget_gap)
                .flex_wrap()
                .items_center()
                .child(demo::radio_group(
                    ui,
                    cx,
                    "layout-dock-variant",
                    &variants,
                    Some(self.dock_kit.variant()),
                    pick_variant,
                ))
                .child(demo::switch(
                    ui,
                    cx,
                    "layout-dock-bottom-spans",
                    "Bottom dock beneath the sides",
                    self.dock_kit.spans_sides(),
                    Some(toggle_spans),
                    None,
                ))
                .child(demo::switch(
                    ui,
                    cx,
                    "layout-dock-close-buttons",
                    "Close buttons",
                    self.dock_kit.close_buttons(),
                    Some(toggle_close),
                    None,
                ))
                .child(dock_kit::restore_button(ui, cx, &self.dock_kit))
                .into_any_element(),
            dock_kit::dock_area(ui, cx, &self.dock_kit).into_any_element(),
        ]
    }

    // -----------------------------------------------------------------------
    // Page: Layout
    // -----------------------------------------------------------------------
    pub(crate) fn render_layout_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + InteractiveElement {
        let native_sidebar = self.native_sidebar_sample(window, cx);
        let disabled = self.disabled_samples(window, cx);
        let reorder = self.reorder_sample(cx);
        let dock = self.dock_sample(cx);
        let ui = &self.info_ui;
        let collapsible_open = self.collapsible_open;
        // The four layout metrics of the installed 0.8.0 theme. `None` where
        // the platform specifies nothing (platform-facts §2.20), and then no
        // space is drawn for it, here or round the page -- nothing is
        // invented to fill the gap; but between sections, where the three
        // showcases have one of their own.
        let widget_gap = metric(cx, native_theme_gpui::geometry::widget_gap);
        let container_margin = metric(cx, native_theme_gpui::geometry::container_margin);
        let window_margin = metric(cx, native_theme_gpui::geometry::window_margin);
        let section_gap = crate::support::section_gap(cx);
        let spacing_summary = format!(
            "widget_gap {} · container_margin {} · window_margin {} · section_gap {}",
            layout_value(widget_gap),
            layout_value(container_margin),
            layout_value(window_margin),
            crate::support::section_gap_text(cx),
        );
        let steps = STEPPER_STEPS.len();
        let step = self.step;
        let step_icons: Vec<SampleIcon> = STEPPER_STEPS
            .iter()
            .map(|(_, icon)| self.sample_icon(icon.clone()))
            .collect();
        let presets = native_theme::Preset::ALL.len();
        let toggle_sidebar = cx.listener(|this, _ev, _w, cx| {
            this.sidebar_collapsed = !this.sidebar_collapsed;
            cx.notify();
        });
        let toggle_collapsible = cx.listener(|this, _ev, _w, cx| {
            this.collapsible_open = !this.collapsible_open;
            cx.notify();
        });
        let toggle_accordion = cx.listener(|this, open: &[bool; 3], _w, cx| {
            this.accordion_open = *open;
            cx.notify();
        });
        let pick_step = cx.listener(|this, step: &usize, _w, cx| {
            this.step = *step;
            cx.notify();
        });
        let pick_step_vertical = cx.listener(|this, step: &usize, _w, cx| {
            this.step = *step;
            cx.notify();
        });
        let pick_folder_tab = cx.listener(|this, ix: &usize, _w, cx| {
            this.folder_tab = *ix;
            cx.notify();
        });
        let spacing_row = demo::spacing_box(
            ui,
            cx,
            "layout-spacing-container",
            SpacingBox::Container,
            container_margin,
            widget_gap,
            SPACING_BUTTONS.map(|(id, label)| {
                demo::button(
                    ui,
                    cx,
                    DemoButton {
                        id,
                        label,
                        kind: ButtonKind::Bordered,
                        state: ButtonState::Idle,
                        icon: None,
                    },
                )
                .into_any_element()
            }),
        );
        // The page is laid out by the window margin and the section gap it
        // prints.
        page_root(cx)
            .flex_1()
            // The four layout accessors, applied rather than printed: the outer
            // box takes the platform's window margin, the row inside it the
            // container margin and the widget gap, and the two rows are
            // separated by the section gap.
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-spacing",
                "Layout spacing (the four layout metrics)",
            ))
            .child(demo::spacing_box(
                ui,
                cx,
                "layout-spacing-window",
                SpacingBox::Window,
                window_margin,
                section_gap,
                [
                    spacing_row.into_any_element(),
                    demo::printed_label(ui, cx, "layout-spacing-summary", spacing_summary)
                        .into_any_element(),
                ],
            ))
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-separator",
                "Separator (solid / labelled / dashed)",
            ))
            .child(
                with_gap(v_flex(), widget_gap)
                    .children(SEPARATORS.map(|(id, kind)| demo::separator(ui, cx, id, kind))),
            )
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-sidebar",
                "Sidebar & SidebarToggleButton (expanded / collapsed to its icons)",
            ))
            .child(
                with_gap(h_row(cx), widget_gap)
                    .items_start()
                    .child(demo::sidebar_toggle(
                        ui,
                        cx,
                        LAYOUT_SIDEBAR_TOGGLE,
                        self.sidebar_collapsed,
                        toggle_sidebar,
                    ))
                    .children(
                        [
                            (LAYOUT_SIDEBAR_EXPANDED, self.sidebar_collapsed),
                            (LAYOUT_SIDEBAR_COLLAPSED, true),
                        ]
                        .map(|(id, collapsed)| {
                            demo::sidebar(
                                ui,
                                cx,
                                SidebarSample {
                                    id,
                                    collapsed,
                                    header: SIDEBAR_HEADER,
                                    footer: SIDEBAR_FOOTER,
                                    items: LAYOUT_SIDEBAR_ITEMS.map(
                                        |(label, icon, first, second)| {
                                            let item = if id == LAYOUT_SIDEBAR_EXPANDED {
                                                first
                                            } else {
                                                second
                                            };
                                            (item, label, icon.clone(), self.chrome_icon(&icon))
                                        },
                                    ),
                                    set: self.icon_set_label().into(),
                                    height: SIDEBAR_FOOTED_HEIGHT,
                                    window_width: window_width(window),
                                },
                            )
                        }),
                    ),
            )
            .children(native_sidebar)
            // Where the window manager draws the window's frame, the
            // window has no TitleBar of its own, so one is shown here
            // (showcase-layout S8).
            .when(matches!(self.frame(window), Decorations::Server), |page| {
                page.child(demo::heading(
                    ui,
                    cx,
                    "layout-heading-title-bar",
                    title_bar_heading(std::env::consts::OS),
                ))
                .child(
                    demo::title_bar_sample(
                        ui,
                        cx,
                        LAYOUT_TITLE_BAR,
                        WINDOW_TITLE,
                        self.window_icon.as_ref(),
                    )
                        .debug_selector(|| LAYOUT_TITLE_BAR.into()),
                )
            })
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-group-box-container",
                "GroupBox as Layout Container",
            ))
            .child(demo::group_box(
                ui,
                cx,
                "layout-group-box-container",
                GroupBoxKind::Fill,
                "Contained Content",
                with_gap(v_flex(), widget_gap)
                    .child(
                        div()
                            .text_sm()
                            .child("GroupBox can wrap any content as a visual container."),
                    )
                    .child(
                        with_gap(h_row(cx), widget_gap)
                            .child(demo::button(
                                ui,
                                cx,
                                DemoButton {
                                    id: "layout-group-box-action-a",
                                    label: "Action A",
                                    kind: ButtonKind::Bordered,
                                    state: ButtonState::Idle,
                                    icon: None,
                                },
                            ))
                            .child(demo::button(
                                ui,
                                cx,
                                DemoButton {
                                    id: "layout-group-box-action-b",
                                    label: "Action B",
                                    kind: ButtonKind::Primary,
                                    state: ButtonState::Idle,
                                    icon: None,
                                },
                            )),
                    ),
                "a line of plain text, which takes group_box_foreground from the content box, over two Buttons, which report themselves",
                container_margin,
            ))
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-scroll",
                "Scrollable Area (visible scrollbar)",
            ))
            .child(demo::scroll_area(
                ui,
                cx,
                "layout-scroll-area",
                px(150.0),
                20,
                &self.layout_scroll,
            ))
            .children(disabled)
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-accordion",
                "Accordion",
            ))
            .child(demo::accordion(
                ui,
                cx,
                "layout-accordion",
                [
                    (
                        "What is native-theme?",
                        "layout-accordion-answer-1",
                        "A cross-platform theme abstraction that reads OS settings and maps \
                         them to toolkit-specific themes."
                            .into(),
                    ),
                    (
                        "Supported toolkits",
                        "layout-accordion-answer-2",
                        supported_toolkits().into(),
                    ),
                    (
                        "How many presets?",
                        "layout-accordion-answer-3",
                        // Counted from the list itself, so the answer cannot
                        // go stale again.
                        SharedString::from(format!(
                            "{presets} built-in theme presets covering major OS styles."
                        )),
                    ),
                ],
                self.accordion_open,
                toggle_accordion,
            ))
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-collapsible",
                "Collapsible",
            ))
            .child(demo::collapsible(
                ui,
                cx,
                DemoCollapsible {
                    id: LAYOUT_COLLAPSIBLE,
                    toggle: LAYOUT_COLLAPSIBLE_TOGGLE,
                    content: LAYOUT_COLLAPSIBLE_CONTENT,
                    open: collapsible_open,
                    icon: self.sample_icon(if collapsible_open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    }),
                },
                toggle_collapsible,
            ))
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-carousel",
                "Carousel",
            ))
            .child(
                demo::carousel(
                    ui,
                    cx,
                    "layout-carousel",
                    &self.carousel_state,
                    px(360.0),
                    px(120.0),
                )
                // The slide controls are positioned outside the frame, so
                // the section leaves a button's width on either side.
                .px(CAROUSEL_SIDE_ROOM),
            )
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-group-box",
                "GroupBox (3 variants)",
            ))
            .child(with_gap(h_row(cx), widget_gap).children(GROUP_BOXES.map(
                |(id, kind, title, content)| {
                    demo::group_box(
                        ui,
                        cx,
                        id,
                        kind,
                        title,
                        div().text_sm().child(content),
                        "a line of plain text, which takes group_box_foreground from the content box",
                        container_margin,
                    )
                    .w(px(180.0))
                },
            )))
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-themed-group-box",
                "GroupBox by geometry::group_box (with a title, and without)",
            ))
            .child(with_gap(h_row(cx), widget_gap).items_start().children(
                THEMED_GROUP_BOXES.map(|(id, title, content)| {
                    demo::themed_group_box(ui, cx, id, title, content).w(px(180.0))
                }),
            ))
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-breadcrumb",
                "Breadcrumb (click to navigate pages)",
            ))
            .child(demo::breadcrumb(
                ui,
                cx,
                LAYOUT_BREADCRUMB,
                &BREADCRUMB_PAGES,
                Page::Layout,
            ))
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-stepper",
                format!(
                    "Stepper (step {} of {steps}: {step} completed, one current, {} pending)",
                    step.saturating_add(1),
                    steps.saturating_sub(step.saturating_add(1)),
                ),
            ))
            .child(
                with_gap(v_flex(), widget_gap)
                    .w(px(480.0))
                    .narrow_dir(cx)
                    .child(probe(
                        PROBE_STEPPER,
                        demo::stepper(
                            ui,
                            cx,
                            "layout-stepper-horizontal",
                            StepperKind::Icons,
                            step,
                            &step_icons,
                            pick_step,
                        ),
                    ))
                    .child(demo::stepper(
                        ui,
                        cx,
                        "layout-stepper-vertical",
                        StepperKind::Numbers,
                        step,
                        &[],
                        pick_step_vertical,
                    )),
            )
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-form",
                "Form / Field (horizontal layout)",
            ))
            .child(demo::form(
                ui,
                cx,
                "layout-form",
                ("layout-form-name", &self.form_name_state),
                ("layout-form-email", &self.form_email_state),
                (crate::LAYOUT_FORM_USERNAME, &self.form_username_state),
            ))
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-folder-tabs",
                "TabBar (Folder variant)",
            ))
            .child(demo::folder_tab_row(
                ui,
                cx,
                LAYOUT_FOLDER_TABS,
                &LAYOUT_FOLDER_TAB_LABELS,
                self.folder_tab,
                LAYOUT_FOLDER_TAB_DISABLED,
                pick_folder_tab,
            ))
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-settings",
                "Settings (page with field types)",
            ))
            .child(demo::reveal_word_wrap(ui, cx, &self.settings_state))
            .child(
                div()
                    .id("layout-settings-frame")
                    .debug_selector(|| "settings-frame".into())
                    .h(px(320.0))
                    .w_full()
                    .demo_frame(cx)
                    .child(demo::settings(
                        ui,
                        cx,
                        "layout-settings",
                        &self.settings_state,
                    )),
            )
            .child(demo::heading(
                ui,
                cx,
                "layout-heading-grid-layout",
                "GridLayout (drag a card, or resize it by its corner)",
            ))
            .child(demo::grid_layout_sample(
                ui,
                cx,
                "layout-grid-layout",
                &self.grid_layout_state,
                px(480.0),
            ))
            .children(reorder)
            .children(dock)
    }
}
