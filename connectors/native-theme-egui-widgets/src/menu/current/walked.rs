//! The keys of a menu under the models of GTK, AppKit and WinUI (`menu.interaction`
//! `GtkPopoverMenu`, GN-27, `NsMenu`, F2I-11 and MENUS-4.7, and `WinUiMenuFlyout`, windows.md E50
//! to E55) where they are not egui's own. An open menu has the keyboard alone
//! ([`crate::keyboard`]): a key none of these rows names does nothing.

use native_theme_egui::ThemeAtlas;
use native_theme_egui::egui::containers::menu::{MenuState, SubMenu as EguiSubMenu};
use native_theme_egui::egui::text_edit::TextEditState;
use native_theme_egui::egui::{self, Event, FocusDirection, Id, Key};
use native_theme_egui::native_theme::{MenuInteraction, ResolvedTheme, WidgetState};

use super::{Drawn, Row, behind, gtk, pressed};
use crate::keyboard;
use crate::keys::take_repeats;
use crate::menu::{mnemonic, scroll};

/// Whose menu it is, where it is not Qt's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::menu) enum Model {
    Gtk,
    AppKit,
    WinUi,
}

/// The keys a menu of these models reads: egui's own of a menu.
const KEYS: &[Key] = &[
    Key::ArrowDown,
    Key::ArrowUp,
    Key::ArrowLeft,
    Key::ArrowRight,
    Key::Enter,
    Key::Space,
    Key::Escape,
];

impl Model {
    /// The model `r` states; `None` under Qt's and where it states none.
    pub(in crate::menu) fn of(r: &ResolvedTheme) -> Option<Self> {
        match r.menu.interaction? {
            MenuInteraction::GtkPopoverMenu => Some(Self::Gtk),
            MenuInteraction::NsMenu => Some(Self::AppKit),
            MenuInteraction::WinUiMenuFlyout => Some(Self::WinUi),
            _ => None,
        }
    }

    /// [`Model::of`] the theme installed in `ctx`.
    pub(in crate::menu) fn in_ctx(ctx: &egui::Context) -> Option<Self> {
        ThemeAtlas::from_ctx(ctx).and_then(|atlas| Self::of(atlas.resolved(ctx)?))
    }
}

/// Gives the menu of `ui` the keyboard of the next pass.
pub(super) fn own_keyboard(ui: &egui::Ui) {
    keyboard::own(ui.ctx(), ui.layer_id(), None, KEYS);
}

/// Takes the keys a menu reads, which has been shown in this pass with its submenus, so that the
/// arrow that moved in it, the Enter that opened one and the Escape that closed it do nothing
/// more in the pass; where the theme installed in `ctx` states one of these models.
pub(in crate::menu) fn use_keys(ctx: &egui::Context) {
    if Model::in_ctx(ctx).is_some() {
        consume(ctx, KEYS);
    }
}

/// Takes the keys that act on the focused row out of the pass's input once that one is drawn: egui
/// has given it their click, and its submenu is open or not. The menu of an application's own
/// `egui::Popup::menu` has no end at which [`use_keys`] could take them.
pub(in crate::menu) fn use_rows_keys(ctx: &egui::Context) {
    if Model::in_ctx(ctx).is_some() {
        consume(ctx, &[Key::ArrowRight, Key::Enter, Key::Space]);
    }
}

/// Takes the presses of `keys` without a modifier out of this pass's input.
fn consume(ctx: &egui::Context, keys: &[Key]) {
    ctx.input_mut(|i| {
        for key in keys {
            i.consume_key(egui::Modifiers::NONE, *key);
        }
    });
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
/// first row that can be chosen; those it acts on are used. Escape closes the menus, as egui's
/// does; in WinUI's submenu it closes that one alone (E52). GTK's moves by more keys than the
/// arrows ([`gtk::step`]), and Home, End and the page keys scroll it ([`scroll::by_keys`]).
/// AppKit's Down stays on the last row (F2I-11.1, MENUS-4.7), and so does Up on the first; a
/// letter goes to the first row that begins with it (F2I-11.2), under the others to the row whose
/// mnemonic it is. GTK's Enter and Space act once however long they are held, and WinUI's run a
/// row at their release ([`run_at_release`]). Left on a row of a menu no row opened does nothing, where egui's gives
/// the focus to what opened it. While the focus is on none of the menus' rows Down goes to the
/// first row and Up to the last, as egui's do.
pub(super) fn keys(ui: &egui::Ui, menu: Id, model: Model, now: u64) {
    let ctx = ui.ctx();
    let drawn = Drawn::of(ctx);
    let deepest = MenuState::from_id(ctx, menu, |state| state.open_item).is_none();
    let submenu = is_submenu(ctx, menu);
    if model == Model::Gtk && free(ui) {
        // the key that opened the menu, or ran a row, and is still held
        let _ = take_repeats(ctx);
    }
    if model == Model::WinUi && submenu && deepest && pressed(ui, Key::Escape) {
        super::close_submenu(ui, &drawn, menu, now);
        return;
    }
    let rows: Vec<Row> = drawn
        .last_rows
        .iter()
        .filter(|row| row.menu == menu)
        .copied()
        .collect();
    let focused = ui.memory(|m| m.focused());
    let at = focused.and_then(|id| rows.iter().position(|row| row.row == id));
    let elsewhere = focused.is_some_and(|id| drawn.row(id).is_some());
    // a text field in the menu that takes the key keeps the focus at it
    if deepest && (focused.is_none() || at.is_some()) && pressed(ui, Key::Escape) {
        consume(ctx, &[Key::Escape]);
        ui.close();
        return;
    }
    if at.is_none() && (elsewhere || !deepest) {
        return;
    }
    let events = keyboard::events(ctx);
    let taken_out = events.iter().filter(|(_, left)| !left);
    let dropped: Vec<Event> = taken_out.map(|(event, _)| event.clone()).collect();
    let step = if model == Model::Gtk {
        scroll::by_keys(ui, &dropped);
        gtk::step(&dropped)
    } else {
        None
    };
    if let Some(at) = at {
        for (key, stays) in [
            (Key::ArrowUp, model == Model::AppKit && at == 0),
            (
                Key::ArrowDown,
                model == Model::AppKit && at + 1 == rows.len(),
            ),
            (Key::ArrowLeft, !submenu),
        ] {
            if stays && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
            }
        }
        if let Some(step) = step {
            // egui moves the focus by it at the menu's end, as by the arrow alone
            ctx.memory_mut(|m| m.move_focus(step));
        }
    } else {
        let asks = |key, way| keyboard::presses(&dropped, key) || step == Some(way);
        let to = if asks(Key::ArrowDown, FocusDirection::Down) {
            rows.first().map(|row| row.row)
        } else if asks(Key::ArrowUp, FocusDirection::Up) {
            rows.last().map(|row| row.row)
        } else {
            // a click on a title and a submenu that closed have left no row the focus: it stays
            // where the keys had it (GN-89.19, E54)
            ctx.data(|d| d.get_temp::<Id>(left_at_key(menu)))
                .filter(|id| focused.is_none() && rows.iter().any(|row| row.row == *id))
        };
        if let Some(row) = to {
            ctx.memory_mut(|m| m.request_focus(row));
            ctx.request_repaint();
        }
    }
    let row = at.and_then(|at| rows.get(at)).copied();
    if let Some(row) = row.filter(|_| model != Model::AppKit) {
        ctx.data_mut(|d| d.insert_temp(left_at_key(menu), row.row));
    }
    if model == Model::WinUi {
        run_at_release(ui, row, &events);
    }
    if model == Model::AppKit {
        letters(ctx, menu, &dropped);
    } else if deepest && !dropped.is_empty() {
        mnemonics(ui, menu, focused.filter(|_| at.is_some()), &dropped);
    }
    if at.is_some() {
        // egui moves the focus by the direction it has read of them
        consume(ctx, &[Key::ArrowDown, Key::ArrowUp, Key::ArrowLeft]);
    }
}

/// Where the row of GTK's or WinUI's `menu` the keys were on last is kept.
fn left_at_key(menu: Id) -> Id {
    menu.with("native_theme_egui_widgets::menu::left at")
}

/// The letters of `typed`: each gives the focus to the first row of `menu` that begins with it.
fn letters(ctx: &egui::Context, menu: Id, typed: &[Event]) {
    let said = ctx
        .data(|d| d.get_temp::<Words>(Words::key()))
        .unwrap_or_default();
    let row = typed.iter().rev().find_map(|event| {
        let Event::Text(text) = event else {
            return None;
        };
        let letter = text.to_lowercase();
        let begins = |words: &str| !letter.trim().is_empty() && words.starts_with(&letter);
        said.last
            .iter()
            .find(|(of, _, words)| *of == menu && begins(&words.to_lowercase()))
    });
    if let Some((_, row, _)) = row {
        ctx.memory_mut(|m| m.request_focus(*row));
        ctx.request_repaint();
    }
}

/// A mnemonic of `menu` among the keys `dropped` from this pass, its active row `active`: back in
/// the input for it alone ([`mnemonic::menu_key`]). Whether a key of the pass was the menu's so.
pub(super) fn mnemonics(ui: &egui::Ui, menu: Id, active: Option<Id>, dropped: &[Event]) -> bool {
    let ctx = ui.ctx();
    let atlas = ThemeAtlas::from_ctx(ctx);
    let Some(r) = atlas.as_ref().and_then(|a| a.resolved(ctx)) else {
        return false;
    };
    ui.input_mut(|i| i.events.extend(dropped.iter().cloned()));
    let moved = mnemonic::menu_key(ui, r, menu, active);
    ui.input_mut(|i| i.events.retain(|event| !dropped.contains(event)));
    if let Some(moved) = moved {
        super::mnemonic_moves(ui, moved, menu);
    }
    moved.is_some()
}

/// Where the row WinUI's Enter or Space holds down is kept, with the key.
fn held_key(ctx: &egui::Context) -> Id {
    Id::unique(("native_theme_egui_widgets::menu::held", ctx.viewport_id()))
}

/// The row WinUI's Enter or Space holds down.
fn held(ctx: &egui::Context) -> Option<(Id, Key)> {
    // asked before the closure: it holds the context's lock, which the key's viewport takes too
    let key = held_key(ctx);
    ctx.data(|d| d.get_temp::<(Id, Key)>(key))
}

/// WinUI's Enter and Space on the focused `row` of a menu: one that opens a submenu is opened at
/// the press, as egui opens it; any other is held down by it and runs at its release, a further
/// press of another key between the two calling it off (E51). `events` are the pass's in the order
/// they came ([`keyboard::events`]).
fn run_at_release(ui: &egui::Ui, row: Option<Row>, events: &[(Event, bool)]) {
    let ctx = ui.ctx();
    let on = row.filter(|row| !row.submenu).map(|row| row.row);
    let mut holds = held(ctx);
    let mut runs = false;
    for (event, _) in events {
        let Event::Key {
            key,
            pressed,
            repeat,
            ..
        } = event
        else {
            continue;
        };
        let runs_a_row = matches!(key, Key::Enter | Key::Space);
        match (*pressed, runs_a_row) {
            (true, true) if !*repeat => holds = on.map(|row| (row, *key)),
            // the key that opened the menu, still held, runs nothing
            (true, true) => {}
            (true, false) => holds = None,
            (false, _) => {
                if let Some((held, _)) = holds.filter(|(_, by)| by == key) {
                    runs = on == Some(held);
                    holds = None;
                }
            }
        }
    }
    if on.is_some() {
        for key in [Key::Enter, Key::Space] {
            ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
        }
    }
    let kept = held_key(ctx);
    ctx.data_mut(|d| match holds {
        Some(held) => {
            d.insert_temp(kept, held);
        }
        None => d.remove::<(Id, Key)>(kept),
    });
    if runs {
        // egui clicks the focused row at it
        ui.input_mut(|i| i.events.push(super::enter()));
    }
}

/// The state the row `id` of WinUI's menu is drawn in, its own `state`: lit under the pointer
/// alone, the focus shown by its ring where a key brought it (E53, E54), and pressed while a key
/// holds it (E51).
pub(super) fn look(ctx: &egui::Context, id: Id, state: WidgetState) -> WidgetState {
    let state = state.difference(WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE);
    if held(ctx).is_some_and(|(row, _)| row == id) {
        state.union(WidgetState::PRESSED)
    } else {
        state
    }
}

/// Whether the first row `id` of `menu` that can be chosen, asked for each in their order, is to
/// take the focus in this pass: the menu shows after a pass it did not show in, under GTK's model no
/// submenu of another (GN-27), under WinUI's any, by a key or the pointer (E53, E126), and no text
/// field has the focus ([`free`]). What had it is kept for the menu's end ([`behind`]).
pub(super) fn opened(ui: &egui::Ui, (menu, id): (Id, Id), model: Model, now: u64) -> bool {
    let ctx = ui.ctx();
    let key = menu.with("native_theme_egui_widgets::menu::shown in");
    let last = ctx.data_mut(|d| {
        let last = d.get_temp::<u64>(key);
        d.insert_temp(key, now);
        last
    });
    if last.is_some_and(|last| last.saturating_add(1) >= now) {
        return false;
    }
    let held = held_key(ctx);
    ctx.data_mut(|d| {
        d.remove::<(Id, Key)>(held);
        d.remove::<Id>(left_at_key(menu));
    });
    gtk::forget_left(ctx);
    let submenu = is_submenu(ctx, menu);
    if !submenu {
        behind::watch(ctx);
        // an AppKit menu takes no focus, and no button has it for having opened one
        behind::shows(ctx, menu, |ctx| {
            behind::opener(ctx, menu).filter(|_| model != Model::AppKit)
        });
    }
    let takes = match model {
        Model::Gtk => !submenu,
        Model::AppKit => false,
        Model::WinUi => true,
    };
    if takes {
        // the release of the press that opened it takes the focus from the row again, or from
        // the text field that has it
        ctx.data_mut(|d| d.insert_temp(left_at_key(menu), id));
    }
    if !takes || !free(ui) {
        return false;
    }
    ctx.request_repaint();
    true
}

/// Gives the focus back to the row `row` of the menu of `ui` where its submenu `sub`, open before
/// the row was added, is closed after it and the focus was in it or is on nothing: WinUI's, by the
/// pointer's delay as by a key (E126).
pub(in crate::menu) fn back_from(ui: &egui::Ui, row: Id, sub: Id) {
    let ctx = ui.ctx();
    let open = MenuState::from_ui(ui, |state, _| state.open_item);
    if open == Some(sub) || ui.will_parent_close() {
        return;
    }
    let (drawn, closed) = (Drawn::of(ctx), super::chain(ctx, sub));
    let inside = |id: Id| drawn.row(id).is_some_and(|row| closed.contains(&row.menu));
    if ui.memory(|m| m.focused()).is_none_or(inside) {
        ctx.memory_mut(|m| m.request_focus(row));
        ctx.request_repaint();
    }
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

/// Whether a menu may take the focus: no text field has it, which a row may act on. A list, a
/// side bar, a slider or a button gives it, and has it back at the menu's end ([`behind`]).
pub(super) fn free(ui: &egui::Ui) -> bool {
    let focused = ui.memory(|m| m.focused());
    !focused.is_some_and(|id| TextEditState::load(ui.ctx(), id).is_some())
}
