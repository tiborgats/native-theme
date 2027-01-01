//! The Data page.

use gpui::{Context, IntoElement, ParentElement, SharedString, Styled, Window, prelude::*, px};
use gpui_component::{IconName, attachment::AttachmentStatus, v_flex};

use crate::app::Showcase;
use crate::demo::{
    self, AvatarKind, BubbleKind, DemoAttachment, DemoPagination, chat_kit, data_kit, list_kit,
};
use crate::pages::page_root;
use crate::support::{
    ChatMessage, NativeStyled as _, PAGE_COUNT, h_row, metric, next_attachment_status, with_gap,
};
use crate::{
    DATA_PAGINATION, DATA_PAGINATION_COMPACT, PROBE_ATTACHMENT, PROBE_CHAT_SEND, PROBE_PAGINATION,
    probe,
};

impl Showcase {
    /// The views that select as a Qt item view under a selection mode
    /// (`demo::selection_tables`), under their heading, where a theme is
    /// installed.
    #[cfg(feature = "widgets")]
    fn selection_samples(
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
            "data-heading-selection-modes",
            "Selection modes (several rows, columns, none; a list and a tree of several rows)",
        );
        let samples = demo::selection_tables(&self.info_ui, window, cx);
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
    fn selection_samples(&self, _: &mut Window, _: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        Vec::new()
    }

    // -----------------------------------------------------------------------
    // Page: Data
    // -----------------------------------------------------------------------
    pub(crate) fn render_data_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + InteractiveElement {
        let modes = self.selection_samples(window, cx);
        let ui = &self.info_ui;
        let widget_gap = metric(cx, native_theme_gpui::geometry::widget_gap);
        let on_page = cx.listener(|this, page: &usize, _w, cx| {
            this.page = *page;
            cx.notify();
        });
        let on_page_compact = cx.listener(|this, page: &usize, _w, cx| {
            this.page = *page;
            cx.notify();
        });
        let on_send = cx.listener(|this, _ev, _w, cx| {
            this.chat_messages.push(ChatMessage {
                outgoing: true,
                sender: "You".into(),
                text: "Dark mode follows the desktop too.".into(),
            });
            this.chat_scroller.update(cx, |state, cx| {
                state.append(1, cx);
            });
            cx.notify();
        });
        let on_load = cx.listener(|this, _ev, _w, cx| {
            this.list_kit.load(cx);
            cx.notify();
        });
        let on_pin = cx.listener(|this, ix: &usize, _w, cx| {
            this.chat_kit.toggle_pin(*ix);
            cx.notify();
        });
        let on_attachment = cx.listener(|this, _ev, _w, cx| {
            this.attachment_status = next_attachment_status(this.attachment_status);
            cx.notify();
        });
        let on_check_row = cx.listener(|this, toggled: &(usize, bool), _w, cx| {
            let (row, checked) = *toggled;
            if let Some(check) = this.check_rows.0.get_mut(row) {
                *check = checked;
            }
            cx.notify();
        });
        let on_choose_check_row = cx.listener(|this, row: &usize, _w, cx| {
            this.check_rows.1 = Some(*row);
            cx.notify();
        });

        page_root(cx)
            .flex_1()
            .child(demo::heading(
                ui,
                cx,
                "data-heading-description-list",
                "DescriptionList",
            ))
            .child(demo::description_list(
                ui,
                cx,
                "data-description-list",
                2,
                &[
                    ("Name", "native-theme", 1),
                    ("Version", env!("CARGO_PKG_VERSION"), 1),
                    ("License", env!("CARGO_PKG_LICENSE"), 1),
                    ("Platforms", "Linux, macOS, Windows", 1),
                    ("Description", "Universal theme abstraction layer", 2),
                ],
            ))
            .child(demo::heading(
                ui,
                cx,
                "data-heading-table",
                if cfg!(feature = "widgets") {
                    "Table (3 cols × 5 rows, one disabled; striped where the theme's lists are)"
                } else {
                    "Table (striped, 3 cols × 5 rows)"
                },
            ))
            .child(demo::data_table(
                ui,
                cx,
                "data-table",
                &self.table_state,
                px(220.0),
            ))
            .children(modes)
            // The other table: rows written out instead of driven by a
            // delegate. This one is `Styled` (`table/table.rs:96`), so it is
            // the receiver `geometry::table` documents.
            .child(demo::heading(
                ui,
                cx,
                "data-heading-table-declarative",
                "Table (declarative, with a footer and a caption)",
            ))
            .child(demo::table(
                ui,
                cx,
                "data-table-declarative",
                "Theme sources",
                ["Field", "Source"],
                &[
                    ["radius", "layout.corner_radius"],
                    ["font", "typography.body.family"],
                    ["row text", "list.item_label(NONE)"],
                ],
                demo::TableMore::Ends {
                    foot: ["fields", "3"],
                    caption: "Where the theme states them",
                },
            ))
            .child(demo::heading(
                ui,
                cx,
                "data-heading-pagination",
                format!("Pagination (page {} of {})", self.page, PAGE_COUNT),
            ))
            .child(
                with_gap(v_flex(), widget_gap)
                    .child(
                        probe(
                            PROBE_PAGINATION,
                            demo::pagination(
                                ui,
                                cx,
                                DemoPagination {
                                    id: DATA_PAGINATION,
                                    page: self.page,
                                    pages: PAGE_COUNT,
                                    compact: false,
                                    gap: widget_gap,
                                },
                                on_page,
                            ),
                        )
                        .self_start_dir(cx),
                    )
                    .child(demo::caption(
                        ui,
                        cx,
                        "data-pagination-rows",
                        SharedString::from(format!(
                            "Rows {}–{} of {}",
                            self.page.saturating_sub(1).saturating_mul(10).saturating_add(1),
                            self.page.saturating_mul(10),
                            PAGE_COUNT * 10
                        )),
                    ))
                    .child(
                        demo::pagination(
                            ui,
                            cx,
                            DemoPagination {
                                id: DATA_PAGINATION_COMPACT,
                                page: self.page,
                                pages: PAGE_COUNT,
                                compact: true,
                                gap: None,
                            },
                            on_page_compact,
                        )
                        .self_start_dir(cx),
                    ),
            )
            .child(demo::heading(
                ui,
                cx,
                "data-heading-list",
                "List (selectable)",
            ))
            .child(demo::list(
                ui,
                cx,
                "data-list",
                crate::LIST_DEMO,
                &self.list_state,
                px(260.0),
                px(200.0),
            ))
            .child(demo::heading(
                ui,
                cx,
                "data-heading-tree",
                "Tree (file structure)",
            ))
            .child(demo::tree(
                ui,
                cx,
                "data-tree",
                &self.tree_state,
                [px(260.0), px(200.0)],
                demo::TreeIcons {
                    folder: self.sample_icon(IconName::Folder),
                    open: self.sample_icon(IconName::FolderOpen),
                    file: self.sample_icon(IconName::File),
                },
            ))
            .child(demo::heading(
                ui,
                cx,
                "data-heading-check-list",
                "Checkable list (its third row disabled)",
            ))
            .child(demo::check_list(
                ui,
                cx,
                "data-check-list",
                self.check_rows,
                on_check_row,
                on_choose_check_row,
            ))
            .child(demo::heading(
                ui,
                cx,
                "data-heading-cell-table",
                "DataTable, a range of cells (drag over them; Ctrl+C, Cmd+C on macOS, copies), the last column fills",
            ))
            .child(data_kit::cell_table(ui, cx, &self.data_kit))
            .child(demo::heading(
                ui,
                cx,
                "data-heading-rows-table",
                "DataTable, several rows (Ctrl+click, Cmd+click on macOS; Shift+click), the first one frozen",
            ))
            .child(data_kit::rows_table(ui, cx, &self.data_kit))
            .child(demo::heading(
                ui,
                cx,
                "data-heading-pick-list",
                "List, several rows, each as tall as its text",
            ))
            .child(data_kit::pick_list(ui, cx, &self.data_kit))
            .child(demo::heading(
                ui,
                cx,
                "data-heading-pick-tree",
                "Tree, several rows",
            ))
            .child(data_kit::pick_tree(ui, cx, &self.data_kit))
            .child(demo::heading(
                ui,
                cx,
                "data-heading-list-kit",
                "List with a separator item, and a DataTable; Load shows both as they load",
            ))
            .child(
                demo::action_button(
                    ui,
                    cx,
                    list_kit::LOAD,
                    "Load",
                    "shows the List and the DataTable under it as they load, for a time of the showcase's own, which their infos name",
                    on_load,
                )
                .self_start_dir(cx),
            )
            .child(
                with_gap(h_row(cx), widget_gap)
                    .items_start()
                    .child(list_kit::separated_list(ui, cx, &self.list_kit).flex_none())
                    .child(
                        list_kit::loading_table(ui, cx, &self.list_kit)
                            .flex_1()
                            .min_w_0(),
                    ),
            )
            .child(demo::heading(
                ui,
                cx,
                "data-heading-avatar",
                "Avatar & AvatarGroup",
            ))
            .child(
                with_gap(h_row(cx), widget_gap)
                    .items_center()
                    .child(
                        with_gap(h_row(cx), widget_gap)
                            .child(demo::avatar(ui, "data-avatar-alice", "Alice"))
                            .child(demo::avatar(ui, "data-avatar-bob", "Bob"))
                            .child(demo::avatar(ui, "data-avatar-carol", "Carol"))
                            .child(demo::avatar_of(
                                ui,
                                cx,
                                "data-avatar-picture",
                                "Dana",
                                AvatarKind::Picture,
                            ))
                            .child(demo::avatar_of(
                                ui,
                                cx,
                                "data-avatar-failed",
                                "Erik",
                                AvatarKind::FailedPicture,
                            ))
                            .child(demo::avatar_of(
                                ui,
                                cx,
                                "data-avatar-own-size",
                                "Fay",
                                AvatarKind::OwnSize,
                            )),
                    )
                    .child(demo::avatar_group(
                        ui,
                        "data-avatar-group",
                        &["D", "E", "F", "G"],
                        3,
                    )),
            )
            .child(demo::heading(
                ui,
                cx,
                "data-heading-bubble",
                "Bubble (all 7 variants, incoming and outgoing)",
            ))
            .child(
                with_gap(v_flex().w(px(420.0)).narrow_dir(cx), widget_gap)
                    .child(demo::bubble(
                        ui,
                        cx,
                        "data-bubble-muted",
                        BubbleKind::Muted,
                        false,
                        "Incoming, Muted",
                    ))
                    .child(demo::bubble(
                        ui,
                        cx,
                        "data-bubble-filled",
                        BubbleKind::Filled,
                        true,
                        "Outgoing, Filled",
                    ))
                    .child(demo::bubble(
                        ui,
                        cx,
                        "data-bubble-secondary",
                        BubbleKind::Secondary,
                        false,
                        "Secondary",
                    ))
                    .child(demo::bubble(
                        ui,
                        cx,
                        "data-bubble-tinted",
                        BubbleKind::Tinted,
                        true,
                        "Tinted",
                    ))
                    .child(demo::bubble(
                        ui,
                        cx,
                        "data-bubble-outline",
                        BubbleKind::Outline,
                        false,
                        "Outline",
                    ))
                    .child(demo::bubble(
                        ui,
                        cx,
                        "data-bubble-ghost",
                        BubbleKind::Ghost,
                        false,
                        "Ghost: no surface, no padding",
                    ))
                    .child(demo::bubble(
                        ui,
                        cx,
                        "data-bubble-destructive",
                        BubbleKind::Destructive,
                        true,
                        "Destructive: this one failed to send",
                    )),
            )
            .child(demo::heading(
                ui,
                cx,
                "data-heading-message",
                "Message (avatar, bubble, both alignments)",
            ))
            .child(
                with_gap(v_flex().w(px(420.0)).narrow_dir(cx), widget_gap).children(
                    self.chat_messages
                        .iter()
                        .take(2)
                        .enumerate()
                        .map(|(ix, msg)| demo::message(ui, cx, format!("data-message-row-{ix}"), msg)),
                ),
            )
            .child(demo::heading(
                ui,
                cx,
                "data-heading-groups",
                "MessageGroup (a header, a footer) and BubbleGroup (reactions)",
            ))
            .child(
                with_gap(v_flex().w(px(420.0)).narrow_dir(cx), widget_gap)
                    .child(chat_kit::message_group(ui, cx))
                    .child(chat_kit::bubble_group(ui, cx)),
            )
            .child(demo::heading(
                ui,
                cx,
                "data-heading-message-scroller",
                format!(
                    "MessageScroller (virtualised thread, {} messages)",
                    self.chat_messages.len()
                ),
            ))
            .child(
                with_gap(v_flex(), widget_gap)
                    .w(px(460.0))
                    .narrow_dir(cx)
                    .child(demo::message_scroller(
                        ui,
                        cx,
                        "data-message-scroller",
                        &self.chat_scroller,
                        &self.chat_messages,
                        px(240.0),
                    ))
                    .child(
                        probe(
                            PROBE_CHAT_SEND,
                            demo::action_button(
                                ui,
                                cx,
                                "data-chat-send",
                                "Send a reply",
                                "appends a reply to the thread, which the scroller follows to its end",
                                on_send,
                            ),
                        )
                        .self_start_dir(cx),
                    ),
            )
            .child(demo::heading(
                ui,
                cx,
                "data-heading-attachment",
                format!(
                    "Attachment (complete, failed, and one at {:?} — click it)",
                    self.attachment_status
                ),
            ))
            .child(
                with_gap(h_row(cx).flex_wrap(), widget_gap)
                    .child(demo::attachment(
                        ui,
                        cx,
                        DemoAttachment {
                            id: "data-attachment-complete",
                            status: AttachmentStatus::Complete,
                            icon: self.sample_icon(IconName::Inbox),
                            file: "platform-facts.md",
                            description: "48 KB".into(),
                        },
                        None::<fn(&gpui::ClickEvent, &mut Window, &mut gpui::App)>,
                    ))
                    .child(demo::attachment(
                        ui,
                        cx,
                        DemoAttachment {
                            id: "data-attachment-failed",
                            status: AttachmentStatus::Failed,
                            icon: self.sample_icon(IconName::Copy),
                            file: "breeze-palette.png",
                            description: "not uploaded".into(),
                        },
                        None::<fn(&gpui::ClickEvent, &mut Window, &mut gpui::App)>,
                    ))
                    .child(probe(
                        PROBE_ATTACHMENT,
                        demo::attachment(
                            ui,
                            cx,
                            DemoAttachment {
                                id: "data-attachment-cycle",
                                status: self.attachment_status,
                                icon: self.sample_icon(IconName::Settings),
                                file: "kdeglobals",
                                description: SharedString::from(format!("{:?}", self.attachment_status)),
                            },
                            Some(on_attachment),
                        ),
                    )),
            )
            .child(demo::heading(
                ui,
                cx,
                "data-heading-attachment-group",
                "AttachmentGroup (each card with an action; scrolls sideways)",
            ))
            .child(
                v_flex().w(px(420.0)).narrow_dir(cx).child(chat_kit::attachment_group(
                    ui,
                    cx,
                    &self.chat_kit,
                    chat_kit::FILES.map(|(.., icon)| self.sample_icon(icon)),
                    on_pin,
                )),
            )
    }
}
