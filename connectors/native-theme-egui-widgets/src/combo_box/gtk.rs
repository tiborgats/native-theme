//! The open list of a drop-down that knows its rows under GTK's model (`combo_box.interaction`
//! `GtkDropDown`, gnome-rows.md GN-28 and GN-86.2): the keys move a mark of the list's own, and
//! the drop-down takes the marked row at Return alone.

use native_theme_egui::egui::{self, Event, Id, Key};

use super::items::{Done, Item, Move, place_of};
use super::pop_up::{key_events, show_row, taken, whole_rows};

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

/// Where the open list `popup` of an editable drop-down keeps that Down leaves the field.
fn leaving(popup: Id) -> Id {
    popup.with("native_theme_egui_widgets::combo_box::gtk::leaving")
}

/// Down in the focused field of the open list `popup`, used, gives the focus to the first row
/// ([`entered`]), as it does in the search field of GTK's list (GN-86.3): the field would keep it.
pub(super) fn leave_field(ctx: &egui::Context, popup: Id) {
    if taken(ctx, |key, held| key == Key::ArrowDown && held.is_none()) {
        ctx.data_mut(|d| d.insert_temp(leaving(popup), true));
    }
}

/// After the `rows` of an editable drop-down's open list were laid: the first enabled one has the
/// focus where Down left the field for them.
pub(super) fn entered(ui: &egui::Ui, items: &[Item], rows: &[egui::Response]) {
    if ui.is_sizing_pass() {
        return;
    }
    let key = leaving(ui.layer_id().id);
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(key)).is_some() {
        show_row(rows, Move::First.to(items, None), None);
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
    if ui.is_sizing_pass() {
        return;
    }
    let (ctx, popup) = (ui.ctx(), ui.layer_id().id);
    let mut list = List::of(ctx, popup, items, chosen);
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
    show_row(rows, list.at, list.shown);
    list.shown = list.at;
    list.keep(ctx, popup);
}
