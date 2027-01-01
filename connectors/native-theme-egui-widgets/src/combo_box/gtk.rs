//! The open list of a drop-down that knows its rows under GTK's model (`combo_box.interaction`
//! `GtkDropDown`, gnome-rows.md GN-28 and GN-86.2): the keys move a mark of the list's own, and
//! the drop-down takes the marked row at Return alone.

use native_theme_egui::egui::{self, Event, Id, Key};

use super::items::{Done, Item, Move, place_of};
use super::pop_up::{bring, key_events, show_row, whole_rows};

/// A drop-down's list, which keeps its mark while it is closed.
#[derive(Clone, Debug)]
struct List {
    /// The row the focus is on; `None` in a list that opens.
    at: Option<usize>,
    /// The one last scrolled into view.
    shown: Option<usize>,
    mark: Option<usize>,
    /// The row the pointer came to last and has not left, and where it stood in the last pass.
    under: Option<usize>,
    pointer: Option<egui::Pos2>,
    /// The drop-down's chosen row.
    chosen: Option<usize>,
    /// The rows, each by what makes it the same one ([`Item::id`]).
    items: Vec<Id>,
    /// How many rows are whole in view.
    whole: usize,
    pass: u64,
}

impl List {
    fn key(popup: Id) -> Id {
        popup.with("native_theme_egui_widgets::combo_box::gtk::List")
    }

    /// The list `popup` of `items`: as it opens the focus is on the first enabled row, whichever
    /// is chosen, and the mark where a key left it, also where Escape closed it; a row chosen
    /// since takes the mark. Rows put in or taken out move its places with their rows.
    fn of(ctx: &egui::Context, popup: Id, items: &[Item], chosen: Option<usize>) -> Self {
        let pass = ctx.cumulative_pass_nr();
        let chosen = chosen.filter(|row| *row < items.len());
        let keys: Vec<Id> = items.iter().map(Item::key).collect();
        let kept = ctx.data(|d| d.get_temp::<Self>(Self::key(popup)));
        let mut list = kept.unwrap_or_else(|| Self {
            at: None,
            shown: None,
            mark: chosen,
            under: None,
            pointer: None,
            chosen,
            items: keys.clone(),
            whole: 0,
            pass,
        });
        if list.items != keys {
            let place = |row: Option<usize>| place_of(&list.items, &keys, row?);
            let (at, shown, under) = (place(list.at), place(list.shown), place(list.under));
            let (mark, was) = (place(list.mark), place(list.chosen));
            (list.at, list.shown, list.under) = (at, shown, under);
            (list.mark, list.chosen) = (mark, was);
            list.items = keys;
        }
        if list.chosen != chosen {
            (list.mark, list.chosen) = (chosen, chosen);
        }
        if list.pass.saturating_add(1) < pass {
            list.end();
        }
        let enabled = |row: &usize| items.get(*row).is_some_and(|item| item.enabled);
        list.at = list
            .at
            .filter(enabled)
            .or_else(|| Move::First.to(items, None));
        list.pass = pass;
        list
    }

    /// Forgets all but the mark, as the list closes.
    fn end(&mut self) {
        (self.at, self.shown) = (None, None);
        (self.under, self.pointer) = (None, None);
    }

    fn keep(self, ctx: &egui::Context, popup: Id) {
        ctx.data_mut(|d| d.insert_temp(Self::key(popup), self));
    }

    /// What `key` does, pressed without a modifier, but for those that close the list.
    fn press(&mut self, key: Key, items: &[Item]) {
        let marked = self.at == self.mark;
        // a page is one row less than are whole in view: 9 in the list measured
        let page = |list: &Self, step: Move| {
            let mut row = list.at;
            for _ in 0..list.whole.saturating_sub(1).max(1) {
                row = step.to(items, row).or(row);
            }
            row
        };
        let to = match key {
            Key::Space => self.at,
            Key::Home => Move::First.to(items, self.at),
            Key::End => Move::Last.to(items, self.at),
            Key::PageUp if Move::Previous.to(items, self.at).is_none() => return,
            Key::ArrowUp
            | Key::ArrowDown
            | Key::ArrowLeft
            | Key::ArrowRight
            | Key::PageUp
            | Key::PageDown
                if !marked =>
            {
                self.at
            }
            Key::ArrowUp => Move::Previous.to(items, self.at),
            Key::ArrowDown => Move::Next.to(items, self.at),
            Key::PageUp => page(self, Move::Previous),
            Key::PageDown => page(self, Move::Next),
            _ => None,
        };
        if to.is_some() {
            (self.at, self.mark) = (to, to);
        }
    }
}

/// Ends the list `popup`, which is closed, but for its mark.
pub(super) fn forget(ctx: &egui::Context, popup: Id) {
    ctx.data_mut(|d| {
        if let Some(mut list) = d.get_temp::<List>(List::key(popup)) {
            list.end();
            d.insert_temp(List::key(popup), list);
        }
    });
}

/// What the keys of this pass do to the closed editable drop-down of `items`, whose chosen row is
/// `chosen`, where its text or its arrow (`on_arrow`) has the focus (GN-92.26, GN-92.31, GN-92.32,
/// GN-92.35): the enabled row whose word Down or Up takes, the next or the one before, none beyond
/// the last, and with none chosen the first or the last; Page Up and Page Down the first and the
/// last, on the arrow Home and End too; and whether Alt+Down opens the list. Those keys are used,
/// and egui's move of its focus by them is called off; Space and Enter on the arrow are egui's
/// click.
pub(super) fn closed(
    ctx: &egui::Context,
    items: &[Item],
    chosen: Option<usize>,
    on_arrow: bool,
) -> (Option<usize>, bool) {
    let (mut row, mut opens, mut used) = (chosen, false, false);
    ctx.input_mut(|i| {
        i.events.retain(|event| {
            let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            let step = match key {
                Key::ArrowDown if modifiers.alt && !(modifiers.shift || modifiers.ctrl) => {
                    (opens, used) = (true, true);
                    return false;
                }
                _ if !modifiers.is_none() => return true,
                Key::ArrowDown => Move::Next,
                Key::ArrowUp if row.is_none() => Move::Last,
                Key::ArrowUp => Move::Previous,
                Key::PageUp => Move::First,
                Key::PageDown => Move::Last,
                Key::Home if on_arrow => Move::First,
                Key::End if on_arrow => Move::Last,
                _ => return true,
            };
            row = step.to(items, row).or(row);
            used = true;
            false
        });
    });
    if used {
        ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }
    (row.filter(|_| row != chosen), opens)
}

/// Where the editable drop-down of the list `popup` keeps the last pass its list was open in.
fn shown(popup: Id) -> Id {
    popup.with("native_theme_egui_widgets::combo_box::gtk::shown")
}

/// At the end of an editable drop-down's pass: its list `popup` is `open` or not.
pub(super) fn keep_shown(ctx: &egui::Context, popup: Id, open: bool) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        if open {
            d.insert_temp(shown(popup), pass);
        } else {
            d.remove::<u64>(shown(popup));
        }
    });
}

/// Whether the list `popup` of an editable drop-down, closed now, was open at the end of the last
/// pass: a press outside it has closed it between the two
/// ([`native_theme_egui::consume_outside_press`]).
pub(super) fn was_shut(ctx: &egui::Context, popup: Id) -> bool {
    let pass = ctx.cumulative_pass_nr();
    let last = ctx.data(|d| d.get_temp::<u64>(shown(popup)));
    !egui::Popup::is_id_open(ctx, popup) && last.is_some_and(|at| at.saturating_add(1) >= pass)
}

/// Where an editable drop-down keeps that a row of its list `popup` was taken at a press still held.
fn taken(popup: Id) -> Id {
    popup.with("native_theme_egui_widgets::combo_box::gtk::taken")
}

/// A row of the list `popup` of an editable drop-down was taken in this pass, at a press.
pub(super) fn taken_at_press(ctx: &egui::Context, popup: Id) {
    ctx.data_mut(|d| d.insert_temp(taken(popup), true));
}

/// Whether the press that took a row of the list `popup` is let go in this pass: egui then takes
/// the focus from a field the pointer is not on, which the choice gave it at the press
/// (GN-92.29).
pub(super) fn let_go(ctx: &egui::Context, popup: Id) -> bool {
    let down = ctx.input(|i| i.pointer.any_down());
    !down && ctx.data_mut(|d| d.remove_temp::<bool>(taken(popup))) == Some(true)
}

/// Where the open list `popup` of an editable drop-down keeps the last pass its rows were laid in.
fn lighting(popup: Id) -> Id {
    popup.with("native_theme_egui_widgets::combo_box::gtk::lighting")
}

/// The rows laid next in `ui`, the open list of an editable drop-down, are drawn as [`lit`] says.
pub(super) fn light(ui: &egui::Ui) {
    let pass = ui.ctx().cumulative_pass_nr();
    let key = lighting(ui.layer_id().id);
    ui.ctx().data_mut(|d| d.insert_temp(key, pass));
}

/// Whether the row `id` of the open list `ui` is in is the one drawn as the pointer's, the one
/// with the focus, in an editable drop-down's list (GN-92.27); `None` in another.
pub(super) fn lit(ui: &egui::Ui, id: Id) -> Option<bool> {
    let pass = ui.ctx().cumulative_pass_nr();
    let key = lighting(ui.layer_id().id);
    let last = ui.ctx().data(|d| d.get_temp::<u64>(key));
    (last == Some(pass)).then(|| ui.ctx().memory(|m| m.has_focus(id)))
}

/// Where the list `popup` of an editable drop-down keeps the row that gets the focus once its rows
/// are laid ([`entered`]).
fn asked(popup: Id) -> Id {
    popup.with("native_theme_egui_widgets::combo_box::gtk::asked")
}

/// Where the open list `popup` of an editable drop-down keeps the row that had the focus last.
fn focused(popup: Id) -> Id {
    popup.with("native_theme_egui_widgets::combo_box::gtk::focused")
}

/// The list `popup` of `items` of an editable drop-down opens in this pass, the focus on its first
/// enabled row, whichever is chosen (GN-92.22, GN-92.35).
pub(super) fn opens(ctx: &egui::Context, popup: Id, items: &[Item]) {
    let first = Move::First.to(items, None);
    ctx.data_mut(|d| {
        d.remove::<usize>(focused(popup));
        match first {
            Some(row) => {
                d.insert_temp(asked(popup), row);
            }
            None => d.remove::<usize>(asked(popup)),
        }
    });
}

/// What the keys of this pass do to the open list `popup` of an editable drop-down of `items`: Down
/// and Up move the focus to the next enabled row and the one before, and stop at the last and the
/// first (GN-92.35), where egui's own move of it would go on to a widget behind the list. They are
/// used, and so are a Space and an Enter still held since they opened the list, which egui would
/// click the row at; their first press is its click.
pub(super) fn field_open(ctx: &egui::Context, popup: Id, items: &[Item]) {
    let (next, last) = ctx.data(|d| (d.get_temp(asked(popup)), d.get_temp(focused(popup))));
    let at: Option<usize> = next.or(last);
    let (mut row, mut moves) = (at, false);
    ctx.input_mut(|i| {
        i.events.retain(|event| {
            let Event::Key {
                key,
                pressed: true,
                modifiers,
                repeat,
                ..
            } = event
            else {
                return true;
            };
            let step = match key {
                Key::Space | Key::Enter => return !repeat,
                _ if !modifiers.is_none() => return true,
                Key::ArrowDown => Move::Next,
                Key::ArrowUp => Move::Previous,
                _ => return true,
            };
            row = step.to(items, row).or(row);
            moves = true;
            false
        });
    });
    if moves {
        ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }
    if let Some(row) = row.filter(|_| row != at) {
        ctx.data_mut(|d| d.insert_temp(asked(popup), row));
    }
}

/// After the `rows` of an editable drop-down's open list were laid: the row a key or the opening
/// asked for has the focus, and a row the pointer moves on takes it.
pub(super) fn entered(ui: &egui::Ui, rows: &[egui::Response]) {
    let (ctx, popup) = (ui.ctx(), ui.layer_id().id);
    if ui.is_sizing_pass() {
        let row = ctx.data(|d| d.get_temp(asked(popup)));
        bring(ui, rows, (row, None));
        return;
    }
    let row: Option<usize> = ctx.data_mut(|d| d.remove_temp(asked(popup)));
    if row.is_some() {
        show_row(ui, rows, (row, None));
        ctx.request_repaint();
    } else if ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
        let under = rows.iter().position(egui::Response::hovered);
        show_row(ui, rows, (under, under));
    } else {
        let at = rows.iter().position(egui::Response::has_focus);
        bring(ui, rows, (at, at));
    }
    if let Some(at) = rows.iter().position(egui::Response::has_focus) {
        ctx.data_mut(|d| d.insert_temp(focused(popup), at));
    }
}

/// What the keys of this pass do to the open list `popup` of `items`, whose drop-down's chosen row
/// is `chosen` (GN-86.2): Up, Down, Left and Right mark the row the focus is on where it has not
/// the mark, and Up and Down else the previous and the next one, no wrap; Home and End the first
/// and the last, the page keys one a page on; Space the row with the focus. Tab and Shift+Tab walk
/// the focus alone, round both ends. Return takes the marked row and closes, not one still held
/// since it opened the list; Escape closes. Any other key does nothing.
pub(super) fn open(ctx: &egui::Context, popup: Id, items: &[Item], chosen: Option<usize>) -> Done {
    let mut list = List::of(ctx, popup, items, chosen);
    let mut done = Done::default();
    for event in key_events(ctx) {
        let Event::Key {
            key,
            pressed: true,
            modifiers,
            repeat,
            ..
        } = event
        else {
            continue;
        };
        match key {
            Key::Tab if modifiers.shift_only() => {
                let previous = Move::Previous.to(items, list.at);
                list.at = previous.or_else(|| Move::Last.to(items, None));
            }
            Key::Tab if modifiers.is_none() => {
                let next = Move::Next.to(items, list.at);
                list.at = next.or_else(|| Move::First.to(items, None));
            }
            _ if modifiers.any() => {}
            Key::Enter => {
                if !repeat {
                    (done.chosen, done.closed) = (list.mark, true);
                }
            }
            Key::Escape => done.closed = true,
            _ => list.press(key, items),
        }
        if done.closed {
            break;
        }
    }
    list.keep(ctx, popup);
    done
}

/// The row of the open list `popup` with the mark, which is drawn as the chosen one.
pub(super) fn mark(
    ctx: &egui::Context,
    popup: Id,
    items: &[Item],
    chosen: Option<usize>,
) -> Option<usize> {
    List::of(ctx, popup, items, chosen).mark
}

/// After the `rows` of an open list were laid: the focus goes to its row, which is scrolled into
/// view where it came there, and a row the pointer comes to takes the mark, which Return takes
/// though the pointer has left the list (GN-28).
pub(super) fn laid(ui: &egui::Ui, items: &[Item], chosen: Option<usize>, rows: &[egui::Response]) {
    let (ctx, popup) = (ui.ctx(), ui.layer_id().id);
    let mut list = List::of(ctx, popup, items, chosen);
    if ui.is_sizing_pass() {
        bring(ui, rows, (list.at, list.shown));
        return;
    }
    list.whole = whole_rows(ui, rows);
    let under = rows.iter().position(egui::Response::hovered);
    let pointer = ctx.input(|i| i.pointer.latest_pos());
    // a pointer that rests comes to no row: the list opened under it, or scrolled
    if under.is_none() || pointer != list.pointer {
        if under.is_some() && under != list.under && list.shown.is_some() {
            list.mark = under;
            ctx.request_repaint();
        }
        list.under = under;
    }
    list.pointer = pointer;
    show_row(ui, rows, (list.at, list.shown));
    list.shown = list.at;
    list.keep(ctx, popup);
}
