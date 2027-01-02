//! The Overlays page.

use gpui::{Context, IntoElement, ParentElement, Styled, Window, prelude::*};
use gpui_component::{IconName, Placement, WindowExt};
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets;

use crate::app::Showcase;
use crate::demo::{self, Overlay, SheetSide};
use crate::pages::page_root;
use crate::support::{NativeStyled as _, h_row, metric, with_gap};
use crate::{
    OVERLAYS_DIALOG_TRIGGER, OVERLAYS_SHEET_BOTTOM, OVERLAYS_SHEET_BOTTOM_TITLE,
    OVERLAYS_SHEET_RIGHT, OVERLAYS_SHEET_RIGHT_TITLE, PROBE_ALERT_DIALOG, probe,
};

/// The menu rows the application draws itself, as `(id, icon, label)`: each
/// label names what its icon shows, and each icon is the chosen icon
/// theme's.
const MENU_ROWS: [(&str, IconName, &str); 3] = [
    ("overlays-menu-row-undo", IconName::Undo, "Undo"),
    ("overlays-menu-row-copy", IconName::Copy, "Copy"),
    ("overlays-menu-row-delete", IconName::Delete, "Delete"),
];

/// Opens the page's Dialog, the connector's.
#[cfg(feature = "widgets")]
fn open_dialog_with(
    window: &mut Window,
    cx: &mut gpui::App,
    f: impl Fn(widgets::Dialog, &mut Window, &mut gpui::App) -> widgets::Dialog + 'static,
) {
    demo::tell_unshown(widgets::open_dialog(window, cx, f));
}

/// Opens one of the page's Sheets, the connector's.
#[cfg(feature = "widgets")]
fn open_sheet_with(
    placement: Placement,
    window: &mut Window,
    cx: &mut gpui::App,
    f: impl Fn(widgets::Sheet, &mut Window, &mut gpui::App) -> widgets::Sheet + 'static,
) {
    demo::tell_unshown(widgets::open_sheet(placement, window, cx, f));
}

/// Without `widgets` the page's Dialog is gpui-component's.
#[cfg(not(feature = "widgets"))]
fn open_dialog_with(
    window: &mut Window,
    cx: &mut gpui::App,
    f: impl Fn(
        gpui_component::dialog::Dialog,
        &mut Window,
        &mut gpui::App,
    ) -> gpui_component::dialog::Dialog
    + 'static,
) {
    window.open_dialog(cx, f);
}

/// Without `widgets` the page's Sheets are gpui-component's.
#[cfg(not(feature = "widgets"))]
fn open_sheet_with(
    placement: Placement,
    window: &mut Window,
    cx: &mut gpui::App,
    f: impl Fn(
        gpui_component::sheet::Sheet,
        &mut Window,
        &mut gpui::App,
    ) -> gpui_component::sheet::Sheet
    + 'static,
) {
    window.open_sheet_at(placement, cx, f);
}

impl Showcase {
    // -----------------------------------------------------------------------
    // Page: Overlays
    // -----------------------------------------------------------------------
    pub(crate) fn render_overlays_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + InteractiveElement {
        let ui = &self.info_ui;
        let menu_rows = demo::menu_rows(
            ui,
            window,
            cx,
            &MENU_ROWS.map(|(id, icon, label)| (id, self.sample_icon(icon), label)),
        );
        let widget_gap = metric(cx, native_theme_gpui::geometry::widget_gap);
        // A dialog's icon is read as each frame builds it
        // (`Showcase::dialog_icons`), and is the one it opened with only
        // until the view has set one.
        let open_dialog = cx.listener(|this, _ev, window, cx| {
            let ui = this.info_ui.clone();
            let (opened, icons) = (
                this.sample_icon(IconName::CircleX),
                this.dialog_icons.clone(),
            );
            open_dialog_with(window, cx, move |dialog, _window, cx| {
                let icon = icons
                    .get()
                    .map_or_else(|| opened.clone(), |icons| icons.dialog.clone());
                demo::confirm_dialog(&ui, cx, dialog, &icon)
            });
        });
        #[cfg(feature = "widgets")]
        let open_role_dialog = cx.listener(|this, _ev, window, cx| {
            let ui = this.info_ui.clone();
            open_dialog_with(window, cx, move |dialog, _window, cx| {
                demo::role_dialog(&ui, cx, dialog)
            });
        });
        let open_alert_dialog = cx.listener(|this, _ev, window, cx| {
            let opened = this.sample_icon(IconName::TriangleAlert);
            let icons = this.dialog_icons.clone();
            let (ui, this) = (this.info_ui.clone(), cx.weak_entity());
            window.open_alert_dialog(cx, move |alert, _window, cx| {
                let (ok, cancel) = (this.clone(), this.clone());
                let icon = icons
                    .get()
                    .map_or_else(|| opened.clone(), |icons| icons.alert.clone());
                demo::alert_dialog(&ui, cx, alert, &icon)
                    .on_ok(move |_ev, _window, cx| {
                        ok.update(cx, |this, cx| {
                            this.alert_choice = Some("Discard".into());
                            cx.notify();
                        })
                        .ok();
                        true
                    })
                    .on_cancel(move |_ev, _window, cx| {
                        cancel
                            .update(cx, |this, cx| {
                                this.alert_choice = Some("Keep".into());
                                cx.notify();
                            })
                            .ok();
                        true
                    })
            });
        });
        let open_sheet_right = cx.listener(|this, _ev, window, cx| {
            let ui = this.info_ui.clone();
            open_sheet_with(Placement::Right, window, cx, move |sheet, _window, cx| {
                demo::sheet(
                    &ui,
                    cx,
                    sheet,
                    SheetSide::Right,
                    OVERLAYS_SHEET_RIGHT_TITLE,
                    "Sheet Panel",
                )
            });
        });
        let open_sheet_bottom = cx.listener(|this, _ev, window, cx| {
            let ui = this.info_ui.clone();
            open_sheet_with(Placement::Bottom, window, cx, move |sheet, _window, cx| {
                demo::sheet(
                    &ui,
                    cx,
                    sheet,
                    SheetSide::Bottom,
                    OVERLAYS_SHEET_BOTTOM_TITLE,
                    "Bottom Sheet",
                )
            });
        });
        page_root(cx)
            .flex_1()
            // Dialog
            .child(demo::heading(ui, cx, "overlays-heading-dialog", "Dialog"))
            .child({
                let row = with_gap(h_row(cx), widget_gap).child(demo::overlay_button(
                    ui,
                    cx,
                    OVERLAYS_DIALOG_TRIGGER,
                    "Open Dialog",
                    Overlay::Dialog,
                    open_dialog,
                ));
                // A row by roles (kde-more.md K66): the connector's alone.
                #[cfg(feature = "widgets")]
                let row = row.child(demo::overlay_button(
                    ui,
                    cx,
                    crate::OVERLAYS_ROLE_DIALOG_TRIGGER,
                    "Open Dialog (Help, OK, Apply, Cancel)",
                    Overlay::Dialog,
                    open_role_dialog,
                ));
                row.self_start_dir(cx)
            })
            // AlertDialog
            .child(demo::heading(
                ui,
                cx,
                "overlays-heading-alert-dialog",
                match &self.alert_choice {
                    Some(choice) => format!("AlertDialog (last answered: {choice})"),
                    None => "AlertDialog (not answered yet)".to_string(),
                },
            ))
            .child(
                probe(
                    PROBE_ALERT_DIALOG,
                    demo::overlay_button(
                        ui,
                        cx,
                        "overlays-alert-dialog-trigger",
                        "Discard changes…",
                        Overlay::AlertDialog,
                        open_alert_dialog,
                    ),
                )
                .self_start_dir(cx),
            )
            // Sheet
            .child(demo::heading(
                ui,
                cx,
                "overlays-heading-sheet",
                "Sheet (slide-in panel)",
            ))
            .child(
                with_gap(h_row(cx), widget_gap)
                    .child(demo::overlay_button(
                        ui,
                        cx,
                        OVERLAYS_SHEET_RIGHT,
                        "Open Sheet (Right)",
                        Overlay::Sheet(SheetSide::Right),
                        open_sheet_right,
                    ))
                    .child(demo::overlay_button(
                        ui,
                        cx,
                        OVERLAYS_SHEET_BOTTOM,
                        "Open Sheet (Bottom)",
                        Overlay::Sheet(SheetSide::Bottom),
                        open_sheet_bottom,
                    )),
            )
            // Popover
            .child(demo::heading(ui, cx, "overlays-heading-popover", "Popover"))
            .child(demo::popover(ui, cx, "overlays-popover", widget_gap).self_start_dir(cx))
            // HoverCard
            .child(demo::heading(
                ui,
                cx,
                "overlays-heading-hover-card",
                "HoverCard (hover the trigger, no click)",
            ))
            .child(demo::hover_card(ui, cx, "overlays-hover-card", widget_gap).self_start_dir(cx))
            // ContextMenu
            .child(demo::heading(
                ui,
                cx,
                "overlays-heading-context-menu",
                "ContextMenu (right-click the area below)",
            ))
            .child(demo::context_menu_area(ui, cx, "overlays-context-menu"))
            // DropdownMenu
            .child(demo::heading(
                ui,
                cx,
                "overlays-heading-dropdown-menu",
                "DropdownMenu",
            ))
            .child(
                demo::dropdown_menu(ui, cx, "overlays-dropdown-menu", "Click for Menu")
                    .self_start_dir(cx),
            )
            // A menu of more rows than the window holds.
            .child(demo::heading(
                ui,
                cx,
                "overlays-heading-long-menu",
                format!(
                    "Long menu ({} rows, scrolled by its scrollers where the theme says so)",
                    demo::LONG_MENU_ROWS
                ),
            ))
            .child(demo::long_menu(ui, cx, "overlays-long-menu", "Long menu").self_start_dir(cx))
            // The menu rows an application draws itself.
            .child(demo::heading(
                ui,
                cx,
                "overlays-heading-menu-rows",
                "Menu rows (drawn by the application)",
            ))
            .child(menu_rows.narrow_dir(cx))
            .map(|page| self.part_frames_section(page, cx))
    }

    /// The part frames and marks `widgets` draws (G1), under their heading.
    #[cfg(feature = "widgets")]
    fn part_frames_section<E: ParentElement>(&self, page: E, cx: &mut Context<Self>) -> E {
        let ui = &self.info_ui;
        page.child(demo::heading(
            ui,
            cx,
            "overlays-heading-part-frames",
            "Part frames and marks (widgets::PartFrame, widgets::Mark)",
        ))
        .child(crate::frames::part_frames(ui, cx))
    }

    /// Without `widgets` there is no part frame to show.
    #[cfg(not(feature = "widgets"))]
    fn part_frames_section<E: ParentElement>(&self, page: E, _: &mut Context<Self>) -> E {
        page
    }
}
