//! The keys of a menu under the models of GTK and AppKit (`menu.interaction` `GtkPopoverMenu`,
//! GN-27, and `NsMenu`, F2I-11 and MENUS-4.7) where they are not egui's own.

use native_theme_egui::egui::containers::menu::{MenuState, SubMenu as EguiSubMenu};
use native_theme_egui::egui::{self, Id, Key};
use native_theme_egui::native_theme::{MenuInteraction, ResolvedTheme};

use super::{Drawn, keys_free, pressed};

/// Whose menu it is, where it is not Qt's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::menu) enum Model {
    Gtk,
    AppKit,
}

impl Model {
    /// The model `r` states; `None` under Qt's and where it states none.
    pub(in crate::menu) fn of(r: &ResolvedTheme) -> Option<Self> {
        match r.menu.interaction? {
            MenuInteraction::GtkPopoverMenu => Some(Self::Gtk),
            MenuInteraction::NsMenu => Some(Self::AppKit),
            _ => None,
        }
    }
}

/// The words of the rows of AppKit's menus that can be chosen, of a pass and of the one before,
/// each with its menu.
#[derive(Clone, Debug, Default)]
struct Words {
    pass: u64,
    this: Vec<(Id, Id, String)>,
    last: Vec<(Id, Id, String)>,
}

impl Words {
    fn key() -> Id {
        Id::unique("native_theme_egui_widgets::menu::words")
    }
}

/// Says that the row `row` of `menu`, drawn in this pass, shows `words`.
pub(in crate::menu) fn say(ctx: &egui::Context, menu: Id, row: Id, words: String) {
    let now = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let said = d.get_temp_mut_or_default::<Words>(Words::key());
        if said.pass != now {
            said.pass = now;
            said.last = std::mem::take(&mut said.this);
        }
        said.this.push((menu, row, words));
    });
}

/// The keys of this pass in `menu` under `model` that egui's menus lack, taken once a pass by its
/// first row that can be chosen. GTK's Escape closes the menus, as egui's does, and gives the
/// focus back to what had it as the menu opened ([`opened`], GN-27). AppKit's Down stays on the
/// last row (F2I-11.1, MENUS-4.7), and so does Up on the first; a letter goes to the first row
/// that begins with it (F2I-11.2).
pub(super) fn keys(ui: &egui::Ui, menu: Id, model: Model) {
    let ctx = ui.ctx();
    match model {
        Model::Gtk => {
            if pressed(ui, Key::Escape) && !is_submenu(ctx, menu) {
                let before = ctx.data_mut(|d| d.remove_temp::<Option<Id>>(before_key(menu)));
                if let Some(before) = before.flatten() {
                    ctx.memory_mut(|m| m.request_focus(before));
                    ctx.request_repaint();
                }
            }
        }
        Model::AppKit => {
            let drawn = Drawn::of(ctx);
            let rows: Vec<Id> = drawn
                .last_rows
                .iter()
                .filter(|row| row.menu == menu)
                .map(|row| row.row)
                .collect();
            let focused = ui.memory(|m| m.focused());
            let on_row = focused.is_some_and(|id| rows.contains(&id));
            let ends = [(Key::ArrowDown, rows.last()), (Key::ArrowUp, rows.first())];
            for (key, end) in ends {
                if on_row && focused.as_ref() == end && pressed(ui, key) {
                    ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
                    ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                }
            }
            let deepest = MenuState::from_id(ctx, menu, |state| state.open_item).is_none();
            let free = focused
                .is_none_or(|id| drawn.title(id) || (drawn.row(id).is_none() && is_button(ui, id)));
            if on_row || (deepest && free) {
                letters(ui, menu);
            }
        }
    }
}

/// Takes the letters typed in this pass: each gives the focus to the first row of `menu` that
/// begins with it.
fn letters(ui: &egui::Ui, menu: Id) {
    let ctx = ui.ctx();
    let mut typed = Vec::new();
    ui.input_mut(|i| {
        i.events.retain(|event| match event {
            egui::Event::Text(text) if !text.trim().is_empty() => {
                typed.push(text.to_lowercase());
                false
            }
            _ => true,
        });
    });
    if typed.is_empty() {
        return;
    }
    let said = ctx
        .data(|d| d.get_temp::<Words>(Words::key()))
        .unwrap_or_default();
    let row = typed.iter().rev().find_map(|letter| {
        said.last
            .iter()
            .find(|(of, _, words)| *of == menu && words.to_lowercase().starts_with(letter))
    });
    if let Some((_, row, _)) = row {
        ctx.memory_mut(|m| m.request_focus(*row));
        ctx.request_repaint();
    }
}

/// Whether the first row of `menu` that can be chosen, asked for each in their order, is to take
/// the focus in this pass, as GTK's menu opens with its first row current (GN-27): the menu, no
/// submenu of another, shows after a pass it did not show in, and the focus is on nothing, in a
/// menu, on a title of a bar or on a button. What had it, else the title the menu is of, is kept
/// for the Escape that closes the menu ([`keys`]).
pub(super) fn opened(ui: &egui::Ui, menu: Id, now: u64) -> bool {
    let ctx = ui.ctx();
    let key = menu.with("native_theme_egui_widgets::menu::shown in");
    let last = ctx.data_mut(|d| {
        let last = d.get_temp::<u64>(key);
        d.insert_temp(key, now);
        last
    });
    if last.is_some_and(|last| last.saturating_add(1) >= now) || is_submenu(ctx, menu) {
        return false;
    }
    let focused = ui.memory(|m| m.focused());
    if !keys_free(ui) && !focused.is_some_and(|id| is_button(ui, id)) {
        return false;
    }
    let drawn = Drawn::of(ctx);
    let title = || {
        let titles = drawn.titles.iter().chain(&drawn.last_titles);
        // the popup of a title, `egui::Popup::default_response_id` of its response
        titles.copied().find(|title| title.with("popup") == menu)
    };
    let before = focused
        .filter(|id| drawn.row(*id).is_none() && !drawn.title(*id))
        .or_else(title);
    ctx.data_mut(|d| d.insert_temp(before_key(menu), before));
    ctx.request_repaint();
    true
}

/// Where the widget that gets the focus back from `menu` is kept.
fn before_key(menu: Id) -> Id {
    menu.with("native_theme_egui_widgets::menu::focus before")
}

/// Whether a row of another menu opened `menu`.
fn is_submenu(ctx: &egui::Context, menu: Id) -> bool {
    let drawn = Drawn::of(ctx);
    drawn
        .rows
        .iter()
        .chain(&drawn.last_rows)
        .any(|row| row.submenu && EguiSubMenu::id_from_widget_id(row.row) == menu)
}

/// Whether the widget `id` is one that is clicked and not dragged, as no text field is.
fn is_button(ui: &egui::Ui, id: Id) -> bool {
    ui.ctx()
        .read_response(id)
        .is_some_and(|r| r.sense.senses_click() && !r.sense.senses_drag())
}
