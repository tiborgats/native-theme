//! Containers (spec §10.4's palette table): the card surface beside `ui.group`, the expander
//! role, scroll areas, a nested right panel, and the containers and layout methods
//! native-theme models no counterpart for, in the base style. A container that would take
//! the whole of the page's height — a scroll area, a panel, a `Scene`, a strip — sits in a
//! `Resize` at egui's own default size.

use egui::emath::TSTransform;
use native_theme::icons::{IconRole, IconSet};
use native_theme::{IconStated, WidgetState};
use native_theme_egui::expander_icon;
use native_theme_egui::{
    NativeThemeUiExt as _, PanelSide, Role, RoleVariant, ScrollBars, Surface, ThemeAtlas,
};
use native_theme_egui_widgets::group_box::group_box;
use native_theme_egui_widgets::sidebar::{Sidebar, SidebarItem};

use super::{DemoState, caption};
use crate::app::OldAtlas;
use crate::demo::{self, Registry};

/// The rows the scroll areas scroll: a datum.
const SCROLL_ROWS: usize = 100;

/// What the group box's Widget Info says of its title.
const GROUP_BOX_NOTE: (&str, &str) = (
    "the title",
    "drawn by native_theme_egui_widgets::group_box in group_box.title, where \
     group_box.title_align, group_box.title_padding and group_box.title_placement put it; a theme that states nothing of a \
     group box shows Ui::group with the title as a label of its own",
);

/// What an egui `CollapsingHeader`'s Widget Info says of its layout.
const EXPANDER_NOTE: (&str, &str) = (
    "the header's layout",
    "egui 0.38 lays the header out from atoms, its frame, its icon and its title where they were \
     (egui-0.38.0 src/containers/collapsing_header.rs:560-603); a title too long for its header \
     is cut with an ellipsis where the caller asks for CollapsingHeader::wrap_mode(Truncate)",
);

/// What the `CollapsingHeader` drawn with `expander_icon` says of its arrow: egui's own, not the
/// theme's `marks.arrow` (the 0.8.3 spec's E12).
const EXPANDER_ICON_NOTE: (&str, &str) = (
    "the arrow",
    "egui's own filled triangle (egui-0.38.0 src/containers/collapsing_header.rs, \
     paint_default_icon) in expander.arrow's colour at the header's state and in its size \
     (native_theme_egui::expander_icon), not the theme's marks.arrow: \
     native-theme-egui-widgets' Expander draws that, and a stock CollapsingHeader takes it \
     through CollapsingHeader::icon and marks::shape",
);

/// What the scroll areas' Widget Info says of their bars.
const SCROLL_BAR_NOTES: [(&str, &str); 2] = [
    (
        "the bars",
        "native_scroll draws them, or ScrollBars round an area shown by show_rows: the groove and \
         its line from scrollbar.track, its margin at the bar's ends its distance from the view's \
         and its padding there how far inside it the handle's way ends, \
         the handle from scrollbar.thumb at its state, its margin its distance from the view's \
         edge and, at the bar's ends, the part of its length it is not drawn in, its shadows round \
         it, fading as the theme states, at once under reduced motion; the handle of a view without the focus \
         (UNFOCUSED_VIEW), as no widget in this one takes it; a bar laid over the content takes a \
         press on all of its width, its groove in scrollbar.track's fill at its state",
    ),
    (
        "from right to left",
        "a vertical bar stays at the right: egui's ScrollArea has no option for the side",
    ),
];

/// What the embedded view's Widget Info says egui and the theme draw of it.
const EMBEDDED_VIEW_NOTES: [(&str, &str); 3] = [
    (
        "the contents",
        "the application's or the platform's: egui reports where the view goes and draws nothing \
         in it (egui-0.38.0 src/embedded_view.rs, EmbeddedView); the showcase makes no platform \
         view, so its room stays empty",
    ),
    (
        "the focus ring",
        "the view takes the keyboard focus, and the ring round it is the theme's, button.body's \
         as for any widget in no scope; its corners are the ring's own where the theme states \
         them, else the base style's widgets.active.corner_radius grown by the ring's offset \
         (native-theme-egui src/plugin.rs, paint_focus_ring)",
    ),
    (
        "what egui draws over it",
        "a view placed above cannot show a popup's shadow, backdrop and rounded corners over it \
         (egui-0.38.0 src/embedded_view.rs:7-9)",
    ),
];

pub(crate) fn show(
    reg: &mut Registry,
    state: &mut DemoState,
    atlas: &OldAtlas,
    ui: &mut egui::Ui,
    chosen: &(IconSet, Option<String>),
) {
    let r = atlas.shown(ui.ctx());
    let normal = RoleVariant::Normal;

    nested_panels(reg, state, chosen, ui);

    caption(
        reg,
        ui,
        "Frame in the card surface (Surface::Card, body Role::Card) beside ui.group, and the \
         group box (Surface::GroupBox) below",
    );
    ui.horizontal_top(|ui| {
        demo::framed(
            reg,
            ui,
            Surface::Card,
            Some((Role::Card, normal)),
            "card",
            |ui, reg| {
                demo::scoped(reg, ui, Role::Card, normal, "card label", |ui| {
                    ui.label("A card")
                });
                let variant = if state.checked {
                    RoleVariant::Selected
                } else {
                    normal
                };
                demo::scoped(reg, ui, Role::Checkbox, variant, "card checkbox", |ui| {
                    ui.checkbox(&mut state.checked, "A check box in the card")
                });
            },
        );
        demo::contained(reg, ui, "ui.group", |ui, reg| {
            ui.group(|ui| {
                demo::base(reg, ui, "group label", |ui| {
                    ui.label("ui.group keeps egui's own Frame::group")
                });
            })
            .response
        });
    });
    // On a line of its own: beside the two it runs out of the window under a wide face
    // (Adwaita's), and egui wraps no frame in a row.
    let shown = group_box(ui, Some("Group box"), |ui| {
        demo::base(reg, ui, "group box label", |ui| {
            ui.label("native-theme-egui-widgets' group_box with its title")
        });
    });
    let seams = vec![demo::Seam::Surface(Surface::GroupBox)];
    // not a container alone: it answers for the title it draws
    reg.record(&shown.response, demo::info("group_box", seams), false);
    reg.note_last(GROUP_BOX_NOTE.0, GROUP_BOX_NOTE.1);

    caption(reg, ui, "Expanders (Role::Expander)");
    demo::scoped(
        reg,
        ui,
        Role::Expander,
        normal,
        "CollapsingHeader (expander_icon)",
        |ui| {
            // `native_theme_egui::expander_icon` of the installed 0.8.0 theme; without one, egui's own icon
            let header = egui::CollapsingHeader::new("CollapsingHeader with expander_icon");
            let header = match r {
                Some(r) => header.icon(expander_icon(r)),
                None => header,
            };
            header.show(ui, |ui| ui.label("The body")).header_response
        },
    );
    reg.note_last(EXPANDER_NOTE.0, EXPANDER_NOTE.1);
    if r.is_some_and(|r| r.marks.arrow.is_some()) {
        reg.note_last(EXPANDER_ICON_NOTE.0, EXPANDER_ICON_NOTE.1);
    }
    demo::scoped(reg, ui, Role::Expander, normal, "ui.collapsing", |ui| {
        ui.collapsing("ui.collapsing, egui's own icon", |ui| ui.label("The body"))
            .header_response
    });
    reg.note_last(EXPANDER_NOTE.0, EXPANDER_NOTE.1);
    demo::scoped(reg, ui, Role::Expander, normal, "CollapsingState", |ui| {
        let id = ui.make_persistent_id("containers/collapsing-state");
        let state =
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
        let header = state.show_header(ui, |ui| ui.label("CollapsingState with a custom header"));
        let (toggle, header, _) = header.body(|ui| ui.label("The HeaderResponse's body"));
        // The toggle and the custom header together: the one instance the helper records.
        toggle.union(header.response)
    });

    caption(
        reg,
        ui,
        "ScrollArea: native_scroll; show_rows in Role::Scrollbar",
    );
    // One below the other: three `Resize`s side by side are wider than the page, whose
    // vertical `ScrollArea` would then clip its right edge.
    ui.vertical(|ui| {
        demo::contained(reg, ui, "ScrollArea (vertical)", |ui, reg| {
            egui::Resize::default()
                .id_salt("containers/scroll-vertical")
                .show(ui, |ui| {
                    demo::nested_scroll(ui, |ui| {
                        let area = egui::ScrollArea::vertical().id_salt("containers/vertical");
                        ui.native_scroll(area, false, |ui| {
                            for row in 0..SCROLL_ROWS {
                                demo::base(reg, ui, "scrolled label", |ui| {
                                    ui.label(format!("Vertical row {row}"))
                                });
                            }
                        })
                    });
                    ui.response()
                })
        });
        for (part, note) in SCROLL_BAR_NOTES {
            reg.note_last(part, note);
        }
        demo::contained(reg, ui, "ScrollArea (both)", |ui, reg| {
            egui::Resize::default()
                .id_salt("containers/scroll-both")
                .show(ui, |ui| {
                    demo::nested_scroll(ui, |ui| {
                        let area = egui::ScrollArea::both().id_salt("containers/both");
                        ui.native_scroll(area, false, |ui| {
                            for row in 0..SCROLL_ROWS {
                                demo::base(reg, ui, "scrolled label", |ui| {
                                    ui.add(
                                        egui::Label::new(format!(
                                            "Row {row}, a line wider than the area it scrolls in, \
                                             so the area scrolls sideways as well as up and down"
                                        ))
                                        .extend(),
                                    )
                                });
                            }
                        })
                    });
                    ui.response()
                })
        });
        for (part, note) in SCROLL_BAR_NOTES {
            reg.note_last(part, note);
        }
        demo::scoped_container(
            reg,
            ui,
            Role::Scrollbar,
            normal,
            "ScrollArea (show_rows)",
            |ui, scrollbar, reg| {
                egui::Resize::default()
                    .id_salt("containers/scroll-rows")
                    .show(ui, |ui| {
                        let row_height = ui.text_style_height(&egui::TextStyle::Body);
                        demo::nested_scroll(ui, |ui| {
                            let bars = ScrollBars::begin(ui);
                            let out = egui::ScrollArea::vertical()
                                .id_salt("containers/rows")
                                .show_rows(ui, row_height, SCROLL_ROWS, |ui, rows| {
                                    for row in rows {
                                        scrollbar.add(reg, ui, "show_rows label", |ui| {
                                            ui.label(format!("show_rows row {row}"))
                                        });
                                    }
                                });
                            let _pressed = bars.paint(ui, out.inner_rect, false);
                            out
                        });
                        ui.response()
                    })
            },
        );
        for (part, note) in SCROLL_BAR_NOTES {
            reg.note_last(part, note);
        }
    });

    caption(reg, ui, "Containers with no counterpart (the base style)");
    // `Sides::show` takes both sides' closures at once, so one helper records the pair: the
    // union of the two labels, a non-container instance whose rect holds both.
    demo::base(reg, ui, "Sides", |ui| {
        let (left, right) =
            egui::Sides::new().show(ui, |ui| ui.label("Sides: left"), |ui| ui.label("right"));
        left.union(right)
    });
    demo::contained(reg, ui, "Resize", |ui, reg| {
        egui::Resize::default()
            .id_salt("containers/resize")
            .show(ui, |ui| {
                demo::base(reg, ui, "Resize label", |ui| {
                    ui.label("Resize: drag the corner")
                });
                ui.response()
            })
    });
    demo::base(reg, ui, "EmbeddedView label", |ui| {
        ui.label("EmbeddedView, placed above: egui keeps its room and draws nothing in it")
    });
    demo::contained(reg, ui, "EmbeddedView area", |ui, reg| {
        egui::Resize::default()
            .id_salt("containers/embedded-view-area")
            .show(ui, |ui| {
                demo::base(reg, ui, "EmbeddedView", |ui| {
                    let id = egui::Id::unique("containers/embedded-view");
                    ui.add(egui::EmbeddedView::new(id).above())
                });
                for (what, note) in EMBEDDED_VIEW_NOTES {
                    reg.note_last(what, note);
                }
                ui.response()
            })
    });
    demo::contained(reg, ui, "Scene", |ui, reg| {
        egui::Resize::default()
            .id_salt("containers/scene-area")
            .show(ui, |ui| {
                egui::Scene::new()
                    .show(ui, &mut state.scene_rect, |ui| {
                        demo::scoped(reg, ui, Role::Button, normal, "scene button", |ui| {
                            ui.button("A button in the Scene")
                        });
                    })
                    .response
            })
    });
    ui.columns(2, |columns| {
        for (i, column) in columns.iter_mut().enumerate() {
            demo::base(reg, column, "ui.columns", |ui| {
                ui.label(format!("ui.columns: column {i}"))
            });
        }
    });
    ui.columns_const(|[left, right]| {
        demo::base(reg, left, "ui.columns_const", |ui| {
            ui.label("ui.columns_const: left")
        });
        demo::base(reg, right, "ui.columns_const", |ui| ui.label("right"));
    });
    drag_and_drop(reg, state, ui);
    ui.with_visual_transform(
        TSTransform::from_translation(ui.spacing().item_spacing),
        |ui| {
            demo::base(reg, ui, "ui.with_visual_transform", |ui| {
                ui.label("ui.with_visual_transform, moved by the item spacing")
            });
        },
    );

    caption(
        reg,
        ui,
        "The layout methods: each places other widgets and paints nothing of its own",
    );
    layouts(reg, ui);
}

/// `Panel::right` beside a `CentralPanel`, nested in the page and scrolled with it: a panel
/// narrows its `Ui`'s clip rect to its own rect (`Ui::shrink_clip_rect`, egui 0.38.1
/// `src/containers/panel.rs`), so what the page scrolls out of view paints nothing over the
/// chrome. Beside them a side bar in a `Panel::left` of its own ([`side_bar`]), which would leave
/// the two little room in theirs. Each `Resize` grows no wider than the room left.
fn nested_panels(
    reg: &mut Registry,
    state: &mut DemoState,
    chosen: &(IconSet, Option<String>),
    ui: &mut egui::Ui,
) {
    caption(
        reg,
        ui,
        "Panel::left with a Sidebar, Panel::right with a CentralPanel (Surface::Panel)",
    );
    let room = ui.available_size();
    ui.horizontal_top(|ui| {
        demo::contained(reg, ui, "Resize (side bar)", |ui, reg| {
            egui::Resize::default()
                .id_salt("containers/side-bar")
                .max_size(room)
                .show(ui, |ui| {
                    side_bar(reg, state, chosen, ui);
                    ui.response()
                })
        });
        panels(reg, room, ui);
    });
}

/// `Panel::right` beside a `CentralPanel` in a `Resize` at most `room` large.
fn panels(reg: &mut Registry, room: egui::Vec2, ui: &mut egui::Ui) {
    demo::contained(reg, ui, "Resize (panels)", |ui, reg| {
        egui::Resize::default()
            .id_salt("containers/panels")
            .max_size(room)
            .show(ui, |ui| {
                demo::surfaced(
                    reg,
                    ui,
                    Surface::Panel(PanelSide::Right),
                    false,
                    None,
                    "right panel",
                    |ui, chrome, reg| {
                        Some(
                            egui::Panel::right("containers/right-panel")
                                .frame(chrome.frame)
                                .show(ui, |ui| {
                                    demo::base(reg, ui, "right panel label", |ui| {
                                        ui.label("Panel::right")
                                    });
                                })
                                .response,
                        )
                    },
                );
                // a tool bar at the window's foot, in the window's colour where the bar states
                // its fill as none (kde-more.md K971)
                demo::surfaced(
                    reg,
                    ui,
                    Surface::ToolbarAtFoot,
                    false,
                    None,
                    "tool bar at the foot",
                    |ui, chrome, reg| {
                        Some(
                            egui::Panel::bottom("containers/foot-tool-bar")
                                .frame(chrome.frame)
                                .show_separator_line(
                                    ui.native_separator_line(Surface::ToolbarAtFoot),
                                )
                                .show(ui, |ui| {
                                    demo::base(reg, ui, "foot tool bar label", |ui| {
                                        ui.label("Panel::bottom (tool bar)")
                                    });
                                })
                                .response,
                        )
                    },
                );
                demo::contained(reg, ui, "CentralPanel (nested)", |ui, reg| {
                    egui::CentralPanel::default()
                        .show(ui, |ui| {
                            demo::base(reg, ui, "central panel label", |ui| {
                                ui.label("CentralPanel")
                            });
                        })
                        .response
                });
                ui.response()
            })
    });
}

/// The side bar's pages, each with its icon, under one section's heading.
const SIDE_BAR_PAGES: [(IconRole, &str); 4] = [
    (IconRole::NavHome, "Home"),
    (IconRole::FolderOpen, "Documents"),
    (IconRole::ActionSearch, "Search"),
    (IconRole::ActionSettings, "Settings"),
];

/// What the side bar's Widget Info says of its rows.
const SIDE_BAR_NOTE: (&str, &str) = (
    "the rows",
    "drawn by native_theme_egui_widgets::sidebar::Sidebar: sidebar.item's fill, line and corners \
     in each state (selected, hovered, pressed, a key's focus, without the focus), its margin, \
     padding and least height at rest, sidebar.item_label, sidebar.item_icon's size and colour \
     (an icon of one colour in the row's text colour where the theme states none), \
     sidebar.icon_inset, icon_text_gap, icon_room and item_gap, sidebar.section_header else the \
     item's text; sidebar.item_focus of the item's state with FOCUSED (FOCUS_VISIBLE too where a \
     key gave the focus), its line, fill, corners and margin, round the current item left \
     unselected by Ctrl+Space or a Ctrl+click while the side bar holds the focus (kde-breeze \
     dark: a 1 px #23262a line, K278); where the theme states sidebar.interaction the side bar is \
     one Tab stop walked by Up, Down, Home and End, which under GNOME's (GtkListBox) Down and Up at \
     an end leave (GN-89.13); after a key the focus ring of sidebar.item goes round the current \
     item and sidebar.container's round the side bar, none where the part states none. The panel \
     draws the side bar's fill and line; it is not resizable, so the line keeps its colour under the pointer",
);

/// The side bar's width where the theme states no `sidebar.width`: egui's own of a new side panel
/// (egui 0.38.1 `src/containers/panel.rs`, `Panel::new`).
const SIDE_BAR_WIDTH: f32 = 200.0;

/// A side bar of [`SIDE_BAR_PAGES`] in a `Panel::left` that is not resizable, `sidebar.width`
/// wide where the theme states it, else [`SIDE_BAR_WIDTH`], in every pass: a panel keeps the
/// width of its last pass, which `egui::Resize` lays at its least as a drag of its corner starts.
/// Its line is `Role::Sidebar`'s, set on the `Ui` it is shown in
/// and taken off after.
fn side_bar(
    reg: &mut Registry,
    state: &mut DemoState,
    (set, icon_theme): &(IconSet, Option<String>),
    ui: &mut egui::Ui,
) {
    let width = demo::value(ui, |r| r.sidebar.width)
        .flatten()
        .map(|width| width.in_window(ui.ctx().content_rect().width()));
    let size = demo::value(ui, |r| {
        let icon = r.sidebar.item_icon(WidgetState::NONE);
        icon.stated.contains(IconStated::SIZE).then_some(icon.size)
    })
    .flatten()
    .unwrap_or(ui.spacing().icon_width);
    let style = ui.style().clone();
    let sidebar = Some((Role::Sidebar, RoleVariant::Normal));
    let seams = demo::PanelSeams::apply(ui, Surface::Panel(PanelSide::Left), sidebar, sidebar);
    let panel = egui::Panel::left("containers/side-bar")
        .resizable(false)
        .frame(seams.frame);
    let panel = panel.exact_size(width.unwrap_or(SIDE_BAR_WIDTH));
    let shown = panel.show(ui, |ui| {
        let body = seams.enter(ui);
        let mut bar = Sidebar::new("containers/side-bar/rows").section("Places");
        for (i, (role, name)) in SIDE_BAR_PAGES.into_iter().enumerate() {
            let mut item = SidebarItem::new(name).selected(i == state.sidebar_page);
            let theme = icon_theme.as_deref();
            if let Some(white) = demo::white_image(ui, role, *set, theme, size) {
                item = item.icon(white).image_tint_follows_icon_color(true);
            } else if let Some(image) = demo::role_image(ui, role, *set, theme, size) {
                item = item.icon(image);
            }
            bar = bar.item(item);
        }
        // scrolled in its own view where the panel is shorter than its rows, which would grow
        // the `Resize`; the side bar draws the view's bar focused while it has the focus, as of
        // the last pass, and a press on the bar gives it the focus, as the Basic list's does
        let rows = bar.view(egui::ScrollArea::vertical());
        // that view nested in the page's (`demo::nested_scroll_in`)
        let shown = demo::nested_scroll_in(ui, |ui| rows.show(ui), |shown| shown.response.rect);
        if let Some(chosen) = shown.chosen {
            state.sidebar_page = chosen;
        }
        let focused = shown.response.has_focus();
        if std::mem::replace(&mut state.sidebar_focused, focused) != focused {
            ui.ctx().request_repaint();
        }
        if let Some(body) = body {
            body.record(reg, &shown.response, "Sidebar");
            reg.note_last(SIDE_BAR_NOTE.0, SIDE_BAR_NOTE.1);
        }
    });
    seams.record(reg, &shown.response, "side bar panel");
    ui.set_style(style);
}

/// `ui.dnd_drag_source` and `ui.dnd_drop_zone`: two columns whose items move between them.
fn drag_and_drop(reg: &mut Registry, state: &mut DemoState, ui: &mut egui::Ui) {
    let mut dropped: Option<(usize, &'static str)> = None;
    ui.horizontal_top(|ui| {
        for (column, items) in state.dnd_columns.iter().enumerate() {
            demo::contained(reg, ui, "ui.dnd_drop_zone", |ui, reg| {
                let around = ui.style().clone();
                let (zone, payload) = ui
                    .scope(|ui| {
                        if let Some(r) = ThemeAtlas::from_ctx(ui.ctx())
                            .and_then(|a| a.resolved(ui.ctx()).cloned())
                        {
                            let scheme = ui.ctx().theme();
                            let _ = native_theme_egui::drop_zone(&r, scheme, ui.visuals_mut());
                        }
                        ui.dnd_drop_zone::<&'static str, ()>(egui::Frame::default(), |ui| {
                            ui.set_style(around);
                            ui.set_min_size(ui.spacing().interact_size);
                            for item in items {
                                let id = egui::Id::unique(("containers/dnd", *item));
                                demo::base(reg, ui, "ui.dnd_drag_source", |ui| {
                                    ui.dnd_drag_source(id, *item, |ui| ui.label(*item)).response
                                });
                            }
                        })
                    })
                    .inner;
                if let Some(item) = payload {
                    dropped = Some((column, *item));
                }
                zone.response
            });
        }
    });
    if let Some((column, item)) = dropped {
        drop_item(&mut state.dnd_columns, column, item);
    }
}

/// Moves `item` to the end of `column`; dropped on the column it is in, as a click on it is, it
/// stays where it is.
pub(crate) fn drop_item(columns: &mut [Vec<&'static str>; 2], column: usize, item: &'static str) {
    if columns
        .get(column)
        .is_none_or(|items| items.contains(&item))
    {
        return;
    }
    for items in columns.iter_mut() {
        items.retain(|i| *i != item);
    }
    if let Some(items) = columns.get_mut(column) {
        items.push(item);
    }
}

/// Every layout method §10.4's Containers row lists, each around a base-style label.
fn layouts(reg: &mut Registry, ui: &mut egui::Ui) {
    demo::base(reg, ui, "ui.add", |ui| ui.add(egui::Label::new("ui.add")));
    let size = ui.spacing().interact_size;
    // As wide as the label, at least the interact size: in a narrower room the label breaks
    // inside its words and its second line runs into the next.
    let wide = |ui: &egui::Ui, text: &str| {
        let galley = egui::WidgetText::from(text).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Body,
        );
        egui::vec2(size.x.max(galley.size().x.ceil()), size.y)
    };
    let room = |ui: &mut egui::Ui, text: &str| {
        let wide = wide(ui, text);
        ui.allocate_exact_size(wide, egui::Sense::hover()).0
    };
    demo::base(reg, ui, "ui.add_sized", |ui| {
        ui.add_sized(wide(ui, "ui.add_sized"), egui::Label::new("ui.add_sized"))
    });
    let rect = room(ui, "ui.place");
    demo::base(reg, ui, "ui.place", |ui| {
        ui.place(rect, egui::Label::new("ui.place"))
    });
    let rect = room(ui, "ui.put");
    demo::base(reg, ui, "ui.put", |ui| {
        ui.put(rect, egui::Label::new("ui.put"))
    });
    demo::base(reg, ui, "ui.add_enabled", |ui| {
        ui.add_enabled(true, egui::Label::new("ui.add_enabled"))
    });
    demo::base(reg, ui, "ui.add_enabled_ui", |ui| {
        ui.add_enabled_ui(true, |ui| ui.label("ui.add_enabled_ui"))
            .inner
    });
    demo::base(reg, ui, "ui.add_visible", |ui| {
        ui.add_visible(true, egui::Label::new("ui.add_visible"))
    });
    ui.add_space(ui.spacing().item_spacing.y);
    demo::base(reg, ui, "ui.push_id", |ui| {
        ui.push_id("containers/push-id", |ui| ui.label("ui.push_id"))
            .inner
    });
    demo::base(reg, ui, "ui.scope", |ui| {
        ui.scope(|ui| ui.label("ui.scope")).inner
    });
    demo::base(reg, ui, "ui.scope_builder", |ui| {
        ui.scope_builder(egui::UiBuilder::new(), |ui| ui.label("ui.scope_builder"))
            .inner
    });
    demo::base(reg, ui, "ui.scope_dyn", |ui| {
        ui.scope_dyn(
            egui::UiBuilder::new(),
            Box::new(|ui: &mut egui::Ui| ui.label("ui.scope_dyn")),
        )
        .inner
    });
    demo::base(reg, ui, "ui.indent", |ui| {
        ui.indent("containers/indent", |ui| ui.label("ui.indent"))
            .inner
    });
    demo::base(reg, ui, "ui.horizontal", |ui| {
        ui.horizontal(|ui| ui.label("ui.horizontal")).inner
    });
    demo::base(reg, ui, "ui.horizontal_centered", |ui| {
        ui.horizontal_centered(|ui| ui.label("ui.horizontal_centered"))
            .inner
    });
    demo::base(reg, ui, "ui.horizontal_top", |ui| {
        ui.horizontal_top(|ui| ui.label("ui.horizontal_top")).inner
    });
    demo::base(reg, ui, "ui.horizontal_wrapped", |ui| {
        ui.horizontal_wrapped(|ui| ui.label("ui.horizontal_wrapped"))
            .inner
    });
    demo::base(reg, ui, "ui.vertical", |ui| {
        ui.vertical(|ui| ui.label("ui.vertical")).inner
    });
    demo::base(reg, ui, "ui.vertical_centered", |ui| {
        ui.vertical_centered(|ui| ui.label("ui.vertical_centered"))
            .inner
    });
    demo::base(reg, ui, "ui.vertical_centered_justified", |ui| {
        ui.vertical_centered_justified(|ui| ui.label("ui.vertical_centered_justified"))
            .inner
    });
    demo::base(reg, ui, "ui.with_layout", |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label("ui.with_layout")
        })
        .inner
    });
    ui.horizontal(|ui| {
        ui.set_row_height(ui.spacing().interact_size.y);
        demo::base(reg, ui, "ui.set_row_height", |ui| {
            ui.label("ui.set_row_height")
        });
    });
    egui::Grid::new("containers/end-row").show(ui, |ui| {
        demo::base(reg, ui, "ui.end_row", |ui| ui.label("ui.end_row"));
        ui.end_row();
        demo::base(reg, ui, "ui.end_row", |ui| ui.label("the next row"));
        ui.end_row();
    });
    demo::contained(reg, ui, "Resize (centered_and_justified)", |ui, reg| {
        egui::Resize::default()
            .id_salt("containers/centered")
            .show(ui, |ui| {
                demo::base(reg, ui, "ui.centered_and_justified", |ui| {
                    ui.centered_and_justified(|ui| ui.label("ui.centered_and_justified"))
                        .inner
                });
                ui.response()
            })
    });
}
