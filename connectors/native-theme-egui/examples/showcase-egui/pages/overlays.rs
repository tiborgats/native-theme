//! Overlays (spec §10.4's palette table): `Window`, `Modal`, `Popup`, `Tooltip`, `Area` and a
//! page `MenuBar`, each container given its surface's frame and its role's modifier as values
//! (§1.5, §3.2), its body styled as the first statement inside.

use egui::Button;
use egui::containers::menu::SubMenuButton;
use native_theme::icons::IconRole;
use native_theme::icons::IconSet;
use native_theme::{DialogButtonOrder, DialogButtonRole, IconStated, ResolvedTheme, WidgetState};
use native_theme_egui::{NativeThemeResponseExt as _, NativeThemeUiExt as _};
use native_theme_egui::{Role, RoleVariant, Surface};
use native_theme_egui::{
    dialog_button_order, to_color32, window_title, window_title_bar_text_color,
};
use native_theme_egui_widgets::dialog::{self, Dialog};
use native_theme_egui_widgets::menu;
use native_theme_egui_widgets::popover;

use super::{DemoState, button_min_size, caption};
use crate::app::OldAtlas;
use crate::demo::{self, Registry};

/// The lines the window scrolls: a datum.
const WINDOW_LINES: usize = 30;

/// The items of the long menu, more than the 720 point high window holds: a datum.
const LONG_MENU_ROWS: usize = 40;

/// What the resizable window's Widget Info says of its edges under the pointer.
const WINDOW_EDGE_NOTES: [(&str, &str); 2] = [
    (
        "the edges' colours",
        "a hovered edge fades to widgets.hovered.fg_stroke, a dragged one is \
         widgets.active.fg_stroke (egui-0.38.0 src/ui.rs:1052-1062, Ui::resize_line_stroke); a \
         native window draws no such highlight",
    ),
    (
        "the edges' fade",
        "the highlight fades in over animation_time (egui-0.38.0 src/ui.rs:977, \
         Ui::delayed_highlight), and is immediate under reduced motion, where the connector sets \
         animation_time to 0",
    ),
];

/// The buttons of the Overlays page's dialog of roles, as the K66 entry names them, in the order
/// the application adds them.
pub(crate) const ROLE_DIALOG_BUTTONS: [(DialogButtonRole, &str); 4] = [
    (DialogButtonRole::Help, "Help"),
    (DialogButtonRole::Accept, "OK"),
    (DialogButtonRole::Apply, "Apply"),
    (DialogButtonRole::Reject, "Cancel"),
];

/// The modal's message: its two buttons stand in `order`, the platform's
/// (`dialog.button_order`); where the theme states no order, egui having none of its own, the
/// message says so.
pub(crate) fn modal_message(order: Option<DialogButtonOrder>) -> &'static str {
    match order {
        Some(_) => "A modal dialog, its two buttons in the platform's order.",
        None => {
            "A modal dialog; the theme states no dialog.button_order, so OK stands left of \
             Cancel."
        }
    }
}

/// The size of a menu's item icon, `menu.icon(NONE).size` of the installed 0.8.0 theme `r`;
/// `None` where it states none, and the menu's icons are then not drawn and their button says
/// so.
pub(crate) fn menu_icon_size(r: Option<&ResolvedTheme>) -> Option<f32> {
    let icon = r?.menu.icon(WidgetState::NONE);
    icon.stated.contains(IconStated::SIZE).then_some(icon.size)
}

/// A button that opens one of the page's overlays, at least `min` large, on a row of its own:
/// egui lays a label narrower than its button in the middle there, and at the left in a top-down
/// `Ui`.
fn trigger(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    kind: &'static str,
    text: &str,
    min: egui::Vec2,
) -> egui::Response {
    let button = |ui: &mut egui::Ui| ui.add(Button::new(text).min_size(min));
    ui.horizontal(|ui| demo::scoped(reg, ui, Role::Button, RoleVariant::Normal, kind, button))
        .inner
}

pub(crate) fn show(
    reg: &mut Registry,
    state: &mut DemoState,
    atlas: &OldAtlas,
    ui: &mut egui::Ui,
    chosen: &(IconSet, Option<String>),
) {
    let r = atlas.shown(ui.ctx());
    let normal = RoleVariant::Normal;
    let min = button_min_size(r);

    caption(
        reg,
        ui,
        "Window (Surface::Window, Surface::WindowTitleBar, body Role::Window), coming in by \
         Ui::native_entrance",
    );
    let open = trigger(reg, ui, "open window button", "Open window", min);
    if open.clicked() {
        state.window_open = true;
    }
    // `window.title(normal)`'s size and colour, each egui's own (`TextStyle::Heading`, the
    // window's text colour) where the theme states it not
    let mut title = egui::RichText::new("A window");
    if let Some(font) = r.and(atlas.window_title_bar_font(ui.ctx().theme()).ok()) {
        title = title.font(font);
    }
    if let Some(color) = r.and_then(|r| window_title_bar_text_color(r).ok()) {
        title = title.color(color);
    }
    let title = match r {
        Some(r) => window_title(r, title),
        None => egui::Atoms::new(title),
    };
    let window_open = &mut state.window_open;
    let window = demo::surfaced(
        reg,
        ui,
        Surface::Window,
        true,
        None,
        "window",
        |ui, chrome, reg| {
            let mut window = egui::Window::new(title)
                .id(egui::Id::unique("overlays/window"))
                .open(window_open)
                .frame(chrome.frame)
                // At the page's right edge, clear of the page's own controls, which sit at its left.
                .pivot(egui::Align2::RIGHT_TOP)
                .default_pos(ui.max_rect().right_top())
                .collapsible(true)
                .resizable(true)
                .vscroll(true);
            if let Some(title_frame) = chrome.title_frame {
                window = window.title_frame(title_frame);
            }
            window
                .show(ui.ctx(), |ui| {
                    ui.native_entrance();
                    let body = demo::styled(reg, ui, Role::Window, normal, "window body");
                    for line in 0..WINDOW_LINES {
                        body.add(reg, ui, "window line", |ui| {
                            ui.label(format!("A line of the window's body: {line}"))
                        });
                    }
                })
                .map(|out| out.response)
        },
    );
    // the window's record is the last one only while the window is shown
    if window.is_some() {
        for (what, note) in WINDOW_EDGE_NOTES {
            reg.note_last(what, note);
        }
    }

    caption(
        reg,
        ui,
        "Dialog of the widgets crate (Surface::Dialog, body Role::Dialog), its buttons by \
         dialog::buttons",
    );
    let open = trigger(reg, ui, "open modal button", "Open modal", min);
    if open.clicked() {
        state.modal_open = true;
    }
    let message = modal_message(r.and_then(|r| dialog_button_order(r).ok()));
    let modal_open = &mut state.modal_open;
    // called every pass, closed too, so that it leaves as the theme says
    demo::surfaced(
        reg,
        ui,
        Surface::Dialog,
        false,
        None,
        "modal",
        |ui, chrome, reg| {
            let closed = std::cell::Cell::new(false);
            // the body and the footer both record what they add
            let reg = std::cell::RefCell::new(reg);
            let out = Dialog::new(egui::Id::unique("overlays/modal"))
                .title("A dialog")
                .open(*modal_open)
                .on_close(|| closed.set(true))
                .default_button(dialog::Choice::Accept)
                .frame(chrome.frame)
                .show(
                    ui.ctx(),
                    |ui| {
                        let mut reg = reg.borrow_mut();
                        let body = demo::styled(*reg, ui, Role::Dialog, normal, "modal body");
                        body.add(*reg, ui, "modal message", |ui| ui.label(message));
                    },
                    |ui| {
                        let mut choice = None;
                        let mut reg = reg.borrow_mut();
                        demo::widget(*reg, ui, Role::Button, normal, "modal buttons", |ui| {
                            ui.scope(|ui| choice = dialog::buttons(ui, "OK", "Cancel"))
                                .response
                        });
                        choice
                    },
                )?;
            let (_, choice) = out.inner;
            if choice.is_some() || closed.get() {
                *modal_open = false;
            }
            Some(out.response)
        },
    );

    caption(
        reg,
        ui,
        "Popup from a toggle button (Surface::Popover, Role::Popover), growing out of its arrow's \
         tip by popover.entrance_scale, and a context menu (Role::Menu)",
    );
    ui.horizontal(|ui| {
        let toggle = demo::scoped(reg, ui, Role::Button, normal, "open popup button", |ui| {
            ui.add(Button::new("Open popup").min_size(min))
        });
        demo::surfaced(
            reg,
            ui,
            Surface::Popover,
            false,
            Some((Role::Popover, normal)),
            "popup",
            |_, chrome, reg| {
                let mut popup = egui::Popup::from_toggle_button_response(&toggle);
                if let Some(modifier) = chrome.modifier {
                    popup = popup.style(modifier);
                }
                popover::show(popup, chrome.frame, |ui| {
                    demo::scoped(reg, ui, Role::Button, normal, "popup item", |ui| {
                        ui.add(Button::new("A button in the popup").min_size(min))
                    });
                })
                .map(|out| out.response)
            },
        );
        // The target is a label on the page, in the base style; only the menu it opens takes the
        // menu role's modifier.
        let target = demo::base(reg, ui, "context menu target", |ui| {
            ui.label("Right-click here for a context menu")
                .interact(egui::Sense::click())
        });
        let menu = (Role::Menu, normal);
        demo::context_menu(reg, ui, &target, menu, "context menu (open)", |ui, reg| {
            demo::scoped(reg, ui, Role::Menu, normal, "context menu item", |ui| {
                ui.add(menu::Item::new("Copy"))
            });
            demo::scoped(
                reg,
                ui,
                Role::Menu,
                RoleVariant::Disabled,
                "context menu item (disabled)",
                |ui| ui.add(menu::Item::new("Paste").enabled(false)),
            );
        });
    });

    caption(
        reg,
        ui,
        "Tooltip::for_enabled (Surface::Tooltip, Role::Tooltip), beside Response::on_hover_text",
    );
    ui.horizontal(|ui| {
        let owner = demo::scoped(reg, ui, Role::Button, normal, "tooltip button", |ui| {
            ui.add(Button::new("Tooltip").min_size(min))
        });
        demo::surfaced(
            reg,
            ui,
            Surface::Tooltip,
            false,
            Some((Role::Tooltip, normal)),
            "tooltip",
            |_, chrome, reg| {
                let mut tip = egui::Tooltip::for_enabled(&owner);
                tip.popup = tip.popup.frame(chrome.frame);
                if let Some(modifier) = chrome.modifier {
                    tip.popup = tip.popup.style(modifier);
                }
                tip.show(|ui| {
                    demo::scoped(reg, ui, Role::Tooltip, normal, "tooltip text", |ui| {
                        ui.label("Tooltip::for_enabled, in the tooltip surface")
                    });
                })
                .map(|out| out.response)
            },
        );
        demo::base(reg, ui, "on_hover_text owner", |ui| {
            ui.button("on_hover_text")
                .on_hover_text("Response::on_hover_text: egui's own tooltip frame")
        });
        // The connector's tooltip: the same frame and style as the one beside it, at the
        // theme's times (`timings.tooltip_*`, which egui's own does not keep).
        demo::scoped(
            reg,
            ui,
            Role::Button,
            normal,
            "native tooltip owner",
            |ui| {
                ui.add(Button::new("on_native_hover_text").min_size(min))
                    .on_native_hover_text(
                        "on_native_hover_text: the tooltip surface, at the theme's times",
                    )
            },
        );
    });

    caption(reg, ui, "Area (the base style)");
    let anchor = demo::base(reg, ui, "area anchor", |ui| {
        ui.label("An Area floats beside this label:")
    });
    // An `Area` clips to its constrain rect, the whole window unless given one
    // (`egui/src/containers/area.rs:439`, `:630`): the page's visible part here, so as the page
    // scrolls the Area follows its anchor out of view instead of over the chrome; not
    // `constrain`ed, which would move it back into that rect, away from its anchor.
    let page = ui.clip_rect();
    demo::contained(reg, ui, "Area", |ui, reg| {
        egui::Area::new(egui::Id::unique("overlays/area"))
            .constrain_to(page)
            .constrain(false)
            .fixed_pos(anchor.rect.right_top())
            .show(ui.ctx(), |ui| {
                demo::base(reg, ui, "area label", |ui| ui.label("Area"));
            })
            .response
    });

    caption(reg, ui, "Menus in a page MenuBar (Role::Menu)");
    let icon_size = menu_icon_size(r);
    let over_highlight = r.map(|r| to_color32(r.colors.selection.foreground));
    let (set, icon_theme) = chosen;
    let (menu_checked, menu_choice) = (&mut state.menu_checked, &mut state.menu_choice);
    demo::menu_bar(
        reg,
        ui,
        Role::Menu,
        normal,
        "page menu bar",
        |ui, bar, menu, reg| {
            bar.ui(ui, |ui| {
                let r = ui.menu_button("Page menu", |ui| {
                    let open = demo::styled(reg, ui, Role::Menu, normal, "page menu (open)");
                    demo::menu_rows(ui);
                    demo::scoped(reg, ui, Role::Menu, normal, "menu item", |ui| {
                        ui.add(menu::Item::new("An item").shortcut("Ctrl+I"))
                    });
                    demo::scoped(
                        reg,
                        ui,
                        Role::Menu,
                        RoleVariant::Disabled,
                        "menu item (disabled)",
                        |ui| ui.add(menu::Item::new("A disabled item").enabled(false)),
                    );
                    demo::scoped(reg, ui, Role::Menu, normal, "menu section", |ui| {
                        menu::section(ui, "A section")
                    });
                    let on = *menu_checked;
                    let r =
                        demo::scoped(reg, ui, Role::Menu, normal, "menu item (checkable)", |ui| {
                            ui.add(menu::Item::new("A checkable item").checked(on))
                        });
                    if r.clicked() {
                        *menu_checked = !on;
                    }
                    for (index, label) in ["A chosen item", "Another choice"].iter().enumerate() {
                        let pick = *menu_choice == index;
                        let r =
                            demo::scoped(reg, ui, Role::Menu, normal, "menu item (choice)", |ui| {
                                ui.add(menu::Item::new(*label).chosen(pick))
                            });
                        if r.clicked() {
                            *menu_choice = index;
                        }
                    }
                    demo::scoped(
                        reg,
                        ui,
                        Role::Menu,
                        normal,
                        "menu separator",
                        menu::separator,
                    );
                    let (sub, _) = menu::SubMenu::new("A submenu").show(ui, |ui| {
                        demo::styled(reg, ui, Role::Menu, normal, "submenu (open)");
                        demo::menu_rows(ui);
                        demo::scoped(reg, ui, Role::Menu, normal, "submenu item", |ui| {
                            ui.add(menu::Item::new("A submenu item"))
                        });
                    });
                    open.record(reg, &sub, "SubMenu");
                    reg.note_last(
                        "the arrow",
                        "marks.arrow turned to the trailing side, in \
                         menu.submenu_arrow's size, pen and colour where the theme states the \
                         mark and the size (native_theme_egui_widgets::menu::SubMenu); egui's \
                         triangle in the text colour otherwise",
                    );
                    // egui's own, beside it
                    let (sub, _) = SubMenuButton::new("egui's SubMenuButton").ui(ui, |ui| {
                        demo::styled(reg, ui, Role::Menu, normal, "egui submenu (open)");
                        demo::scoped(reg, ui, Role::Menu, normal, "submenu item", |ui| {
                            ui.button("A submenu item")
                        });
                    });
                    open.record(reg, &sub, "SubMenuButton");
                    reg.note_last(
                        "the arrow",
                        "egui's triangle, in the button's text colour, in a square \
                         spacing.icon_width on a side, so checkbox.indicator(NONE).min_size[0] \
                         (egui-0.37.0 src/containers/menu.rs:492-505, \
                         SubMenuButton::arrow_atom); menu.icon(NONE).size does not size it; \
                         its row is egui's Button, opened as soon as the pointer is on it",
                    );
                });
                menu.record(reg, &r.response, "menu button");

                let image = icon_size.map(|size| {
                    demo::role_image(ui, IconRole::ActionEdit, *set, icon_theme.as_deref(), size)
                });
                let r = match image {
                    Some(Some(image)) => ui.menu_button((image.clone(), "With icon"), |ui| {
                        demo::styled(reg, ui, Role::Menu, normal, "icon menu (open)");
                        demo::menu_rows(ui);
                        demo::scoped(reg, ui, Role::Menu, normal, "menu item (icon)", |ui| {
                            let mut item = menu::Item::new("Edit").icon(image);
                            let selected = icon_size.zip(over_highlight);
                            if let Some(selected) = selected.and_then(|(size, colour)| {
                                let icon = (IconRole::ActionEdit, *set);
                                demo::selected_image(ui, icon, icon_theme.as_deref(), size, colour)
                            }) {
                                item = item.icon_selected(selected);
                            }
                            ui.add(item)
                        });
                        // Its greys where the theme draws a disabled item's icon so.
                        let save = icon_size.and_then(|size| {
                            let role = IconRole::ActionSave;
                            let icon_theme = icon_theme.as_deref();
                            let image = demo::role_image(ui, role, *set, icon_theme, size)?;
                            Some((image, demo::gray_image(ui, role, *set, icon_theme, size)))
                        });
                        demo::scoped(
                            reg,
                            ui,
                            Role::Menu,
                            RoleVariant::Disabled,
                            "menu item (icon, disabled)",
                            |ui| {
                                let mut item = menu::Item::new("Save").enabled(false);
                                if let Some((image, grey)) = save {
                                    item = item.icon(image);
                                    if let Some(grey) = grey {
                                        item = item.icon_disabled(grey);
                                    }
                                }
                                ui.add(item)
                            },
                        );
                        // where the set lacks its icon the item keeps the icon's room
                        let copy = icon_size.and_then(|size| {
                            let icon_theme = icon_theme.as_deref();
                            demo::role_image(ui, IconRole::ActionCopy, *set, icon_theme, size)
                        });
                        demo::scoped(reg, ui, Role::Menu, normal, "menu item (icon)", |ui| {
                            let mut item = menu::Item::new("Copy");
                            if let Some(copy) = copy {
                                item = item.icon(copy);
                            }
                            let selected = icon_size.zip(over_highlight);
                            if let Some(selected) = selected.and_then(|(size, colour)| {
                                let icon = (IconRole::ActionCopy, *set);
                                demo::selected_image(ui, icon, icon_theme.as_deref(), size, colour)
                            }) {
                                item = item.icon_selected(selected);
                            }
                            ui.add(item)
                        });
                    }),
                    Some(None) => ui.menu_button("With icon (not in this set)", |ui| {
                        demo::styled(reg, ui, Role::Menu, normal, "icon menu (open)");
                    }),
                    None => ui.menu_button("With icon (no menu.icon(NONE).size stated)", |ui| {
                        demo::styled(reg, ui, Role::Menu, normal, "icon menu (open)");
                    }),
                };
                menu.record(reg, &r.response, "menu button (image and text)");

                let image = icon_size.and_then(|size| {
                    demo::role_image(
                        ui,
                        IconRole::ActionSettings,
                        *set,
                        icon_theme.as_deref(),
                        size,
                    )
                });
                if let Some(image) = image {
                    let r = ui.menu_image_button(image, |ui| {
                        demo::styled(reg, ui, Role::Menu, normal, "image menu (open)");
                        demo::scoped(reg, ui, Role::Menu, normal, "menu item", |ui| {
                            ui.button("An item")
                        });
                    });
                    menu.record(reg, &r.response, "ui.menu_image_button");
                }
                let image = icon_size.and_then(|size| {
                    demo::role_image(
                        ui,
                        IconRole::ActionSearch,
                        *set,
                        icon_theme.as_deref(),
                        size,
                    )
                });
                if let Some(image) = image {
                    let r = ui.menu_image_text_button(image, "Image and text", |ui| {
                        demo::styled(reg, ui, Role::Menu, normal, "image text menu (open)");
                        demo::scoped(reg, ui, Role::Menu, normal, "menu item", |ui| {
                            ui.button("An item")
                        });
                    });
                    menu.record(reg, &r.response, "ui.menu_image_text_button");
                }
                // a menu taller than the window, scrolled by its scrollers where the theme says
                // so (menu::scrolled)
                let r = ui.menu_button("Long menu", |ui| {
                    demo::styled(reg, ui, Role::Menu, normal, "long menu (open)");
                    demo::menu_rows(ui);
                    menu::scrolled(ui, |ui| {
                        for row in 1..=LONG_MENU_ROWS {
                            demo::scoped(reg, ui, Role::Menu, normal, "long menu item", |ui| {
                                ui.add(menu::Item::new(format!("Item {row}")))
                            });
                        }
                    });
                });
                menu.record(reg, &r.response, "menu button (long menu)");
            })
            .response
        },
    );

    caption(
        reg,
        ui,
        "Dialog of four roles (K66): Help, OK, Apply and Cancel by dialog::role_buttons, in the \
         theme's order of roles, or as given where it states none",
    );
    let open = trigger(reg, ui, "open role dialog button", "Open", min);
    reg.place(ui, "overlays-role-dialog-trigger", open.rect);
    if open.clicked() {
        state.role_dialog_open = true;
    }
    let role_dialog_open = &mut state.role_dialog_open;
    demo::surfaced(
        reg,
        ui,
        Surface::Dialog,
        false,
        None,
        "role dialog",
        |ui, chrome, reg| {
            let closed = std::cell::Cell::new(false);
            let reg = std::cell::RefCell::new(reg);
            let buttons: Vec<dialog::DialogButton> = ROLE_DIALOG_BUTTONS
                .iter()
                .map(|&(role, text)| {
                    dialog::DialogButton::new(role, text)
                        .default_where_unstated(role == DialogButtonRole::Accept)
                })
                .collect();
            let out = Dialog::new(egui::Id::unique("overlays/role-dialog"))
                .title("Dialog")
                .open(*role_dialog_open)
                .on_close(|| closed.set(true))
                .frame(chrome.frame)
                .show(
                    ui.ctx(),
                    |ui| {
                        let mut reg = reg.borrow_mut();
                        let body = demo::styled(*reg, ui, Role::Dialog, normal, "role dialog body");
                        body.add(*reg, ui, "role dialog message", |ui| {
                            ui.label(
                                "A row of four roles, in the theme's order of roles, or as \
                                 given where it states none.",
                            )
                        });
                    },
                    |ui| {
                        let mut row = dialog::RoleRow::default();
                        let mut reg = reg.borrow_mut();
                        demo::widget(
                            *reg,
                            ui,
                            Role::Button,
                            normal,
                            "role dialog buttons",
                            |ui| {
                                ui.scope(|ui| row = dialog::role_buttons(ui, &buttons))
                                    .response
                            },
                        );
                        // gpui's element names, for the parity run
                        for (index, frame) in row.frames.iter().enumerate() {
                            if !frame.is_positive() {
                                continue;
                            }
                            let name = format!("native-dialog-button-{index}");
                            reg.place(ui, &name, *frame);
                        }
                        row.pressed
                    },
                )?;
            reg.borrow_mut().place_on(
                ui.ctx(),
                out.response.layer_id,
                "overlays-role-dialog-content",
                out.response.rect,
            );
            let (_, pressed) = out.inner;
            // the accepting and the rejecting button close it, Help and Apply leave it open
            let closes = pressed
                .and_then(|index| ROLE_DIALOG_BUTTONS.get(index))
                .is_some_and(|(role, _)| {
                    matches!(role, DialogButtonRole::Accept | DialogButtonRole::Reject)
                });
            if closes || closed.get() {
                *role_dialog_open = false;
            }
            Some(out.response)
        },
    );
}
