//! The drop-down under WinUI's model (`combo_box.interaction` `WinUiComboBox`, windows.md E56 to
//! E61 and E103 to E106): its keys, closed and open, plain and editable, and the wheel.

use native_theme_egui::egui::text::{CCursor, CCursorRange};
use native_theme_egui::egui::{self, Event, FocusDirection, Id, Key, Modifiers};
use native_theme_egui::native_theme::win_ui_search_key;

use super::items::{Done, Item, Move, place_of};
use super::pop_up::{bring, key_events, show_row, taken, whole_rows};
use crate::field::{cursor_at_end, select_text};
use crate::{keyboard, popups, spin_box};

/// How many milliseconds after a letter the next one still belongs to its word (E57): a second.
const WORD_MS: f64 = 1000.0;

/// The letters typed on a drop-down that are one word, and the time of the last.
#[derive(Clone, Debug, Default)]
struct Word {
    letters: String,
    last: f64,
}

impl Word {
    fn key(id: Id) -> Id {
        id.with("native_theme_egui_widgets::combo_box::win_ui::Word")
    }

    /// The word typed on the drop-down `id`.
    fn of(ctx: &egui::Context, id: Id) -> Self {
        ctx.data(|d| d.get_temp(Self::key(id))).unwrap_or_default()
    }

    fn keep(self, ctx: &egui::Context, id: Id) {
        ctx.data_mut(|d| d.insert_temp(Self::key(id), self));
    }

    /// Whether a letter typed at `now` belongs to it: a pass's time is given in seconds, the
    /// pause is in whole milliseconds.
    fn is_open(&self, now: f64) -> bool {
        // a second has as many milliseconds as the word's pause
        let pause = (WORD_MS * (now - self.last)).round();
        !self.letters.is_empty() && pause <= WORD_MS
    }

    /// Adds `text` typed at `now` and answers the enabled row of `items` that begins with the
    /// word, round the end, from the row `from`, with a new word from the one after it (E57,
    /// E105); `None` where none does, and for a space that is no letter of an open word or an
    /// accent typed before any letter, with which no word begins.
    fn find(
        &mut self,
        (text, now): (&str, f64),
        items: &[Item],
        from: Option<usize>,
    ) -> Option<usize> {
        let goes_on = self.is_open(now);
        if !goes_on {
            self.letters.clear();
        }
        self.letters.push_str(text);
        let Some(typed) = Typed::of(&self.letters) else {
            self.letters.clear();
            return None;
        };
        self.last = now;
        let after = |row: &usize| match from {
            Some(from) if goes_on => *row >= from,
            Some(from) => *row > from,
            None => true,
        };
        let begins: Vec<usize> = (items.iter().enumerate())
            .filter(|(_, item)| item.enabled && typed.begins(&item.text))
            .map(|(row, _)| row)
            .collect();
        let next = begins.iter().copied().find(after);
        next.or(begins.first().copied())
    }
}

/// Letters typed, as WinUI's search looks for a row that begins with them (windows.md E149).
struct Typed {
    key: String,
    length: usize,
}

impl Typed {
    /// `None` of a text no row begins with: one that begins with a space, the ideographic one
    /// too, which is cut off a row's start alone, and one the search compares nothing of, as an
    /// accent by itself.
    fn of(letters: &str) -> Option<Self> {
        let key = win_ui_search_key(letters);
        let searched = !key.is_empty() && !letters.starts_with([' ', '　']);
        searched.then(|| Self {
            key,
            length: letters.chars().count(),
        })
    }

    /// Whether the row of `text` begins with them; one shorter than they are does not.
    fn begins(&self, text: &str) -> bool {
        self.length <= text.chars().count() && win_ui_search_key(text).starts_with(&self.key)
    }
}

/// How many of the characters of a row's `text` stand for `typed`, which it begins with: the
/// accents written behind the last of them too.
fn typed_of(text: &str, typed: &str) -> Option<usize> {
    let typed = win_ui_search_key(typed);
    let starts: Vec<String> = text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .filter_map(|at| text.get(..at).map(win_ui_search_key))
        .collect();
    let same = starts.iter().rposition(|start| *start == typed);
    // the first `s` of an `ß` is no whole character of it
    same.or_else(|| starts.iter().position(|start| start.starts_with(&typed)))
}

/// Whether Alt alone is held.
fn only_alt(held: Modifiers) -> bool {
    held.alt && !(held.ctrl || held.shift || held.command || held.mac_cmd)
}

/// Whether Ctrl alone is held.
fn only_ctrl(held: Modifiers) -> bool {
    held.ctrl && !(held.alt || held.shift || held.mac_cmd)
}

/// Whether a key of this pass opens the focused, closed drop-down where egui's click does not:
/// F4, Alt+Down and Alt+Up (E56), and in an editable one (`field`) Down and Up too (E58). Those
/// keys are used, and egui's move of its focus by them is called off.
pub(super) fn opens(ctx: &egui::Context, field: bool) -> bool {
    let opens = taken(ctx, |key, held| match key {
        Key::F4 => held.is_none(),
        Key::ArrowDown | Key::ArrowUp => only_alt(held) || field && held.is_none(),
        _ => false,
    });
    if opens {
        ctx.memory_mut(|memory| memory.move_focus(FocusDirection::None));
    }
    opens
}

/// What the keys of this pass and the wheel choose on the closed drop-down `id` of `items`, whose
/// chosen row is `chosen`, where it has the focus: Down, Up, Home and End the next, the previous,
/// the first and the last enabled row, no wrap (E56), a letter the next row that begins with the
/// word (E57), a notch over it the next or the previous one (E61). While a word is open Space is
/// a letter of it and Enter does nothing. Those keys are used.
pub(super) fn closed(
    ui: &egui::Ui,
    id: Id,
    items: &[Item],
    chosen: Option<usize>,
) -> Option<usize> {
    let ctx = ui.ctx();
    if !ctx.memory(|m| m.has_focus(id)) || popups::open_over(ui) {
        return None;
    }
    let now = ctx.input(|i| i.time);
    let mut word = Word::of(ctx, id);
    let (mut row, mut moving) = (chosen, false);
    ctx.input_mut(|i| {
        i.events.retain(|event| {
            let to = match event {
                Event::Text(text) => word.find((text.as_str(), now), items, row),
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if modifiers.is_none() => {
                    let step = match key {
                        Key::Space | Key::Enter if word.is_open(now) => return false,
                        Key::ArrowDown => Move::Next,
                        Key::ArrowUp => Move::Previous,
                        Key::Home => Move::First,
                        Key::End => Move::Last,
                        _ => return true,
                    };
                    moving = true;
                    step.to(items, row)
                }
                _ => return true,
            };
            row = to.or(row);
            false
        });
    });
    word.keep(ctx, id);
    if moving {
        ctx.memory_mut(|memory| memory.move_focus(FocusDirection::None));
    }
    let row = turned(ui, id, items, row);
    row.filter(|_| row != chosen)
}

/// The row the wheel turned over the focused, closed drop-down `id` goes to from `row` in this
/// pass, `row` where it was not (E61).
pub(super) fn turned(
    ui: &egui::Ui,
    id: Id,
    items: &[Item],
    mut row: Option<usize>,
) -> Option<usize> {
    let Some(notches) = spin_box::notches(ui, id) else {
        return row;
    };
    let step = if notches > 0.0 {
        Move::Previous
    } else {
        Move::Next
    };
    let mut left = notches.abs();
    for _ in items {
        if left < 1.0 {
            break;
        }
        left -= 1.0;
        row = step.to(items, row).or(row);
    }
    row
}

/// An open list, as it was last laid.
#[derive(Clone, Debug)]
struct List {
    /// The row the focus is on; in an editable drop-down's the one of the text.
    at: Option<usize>,
    /// The one last scrolled into view.
    shown: Option<usize>,
    /// The chosen row, and the one chosen as the list opened.
    chosen: Option<usize>,
    before: Option<usize>,
    /// The rows, each by what makes it the same one ([`Item::id`]).
    items: Vec<Id>,
    /// How many rows are whole in view.
    whole: usize,
    pass: u64,
}

impl List {
    fn key(popup: Id) -> Id {
        popup.with("native_theme_egui_widgets::combo_box::win_ui::List")
    }

    /// The list `popup` of `items`, the focus on the chosen row as it opens, on the first enabled
    /// one where that is none (E60). Rows put in or taken out move its places with their rows,
    /// and a row the program chose takes the focus.
    fn of(ctx: &egui::Context, popup: Id, items: &[Item], chosen: Option<usize>) -> Self {
        let pass = ctx.cumulative_pass_nr();
        let chosen = chosen.filter(|row| *row < items.len());
        let keys: Vec<Id> = items.iter().map(Item::key).collect();
        let kept = ctx
            .data(|d| d.get_temp::<Self>(Self::key(popup)))
            .filter(|list| list.pass.saturating_add(1) >= pass);
        let mut list = kept.unwrap_or_else(|| Self {
            at: chosen,
            shown: None,
            chosen,
            before: chosen,
            items: keys.clone(),
            whole: 0,
            pass,
        });
        if list.items != keys {
            let place = |row: Option<usize>| place_of(&list.items, &keys, row?);
            let (at, shown) = (place(list.at), place(list.shown));
            let (was, before) = (place(list.chosen), place(list.before));
            (list.at, list.shown) = (at, shown);
            (list.chosen, list.before) = (was, before);
            list.items = keys;
        }
        if list.chosen != chosen {
            (list.at, list.chosen) = (chosen, chosen);
        }
        let enabled = |row: &usize| items.get(*row).is_some_and(|item| item.enabled);
        list.at = list
            .at
            .filter(enabled)
            .or_else(|| Move::First.to(items, None));
        list.pass = pass;
        list
    }

    /// The row a key that moves goes to from `at`; `None` at an end, and for another key. A page
    /// is as many rows as are whole in view.
    fn moved(&self, key: Key, items: &[Item], at: Option<usize>) -> Option<usize> {
        let paged = |step: Move| {
            let mut row = at;
            for _ in 0..self.whole.max(1) {
                row = step.to(items, row).or(row);
            }
            row
        };
        match key {
            Key::ArrowDown => Move::Next.to(items, at),
            Key::ArrowUp => Move::Previous.to(items, at),
            Key::Home => Move::First.to(items, at),
            Key::End => Move::Last.to(items, at),
            Key::PageDown => paged(Move::Next),
            Key::PageUp => paged(Move::Previous),
            _ => None,
        }
    }
}

/// Forgets the list `popup`, which is closed.
pub(super) fn forget(ctx: &egui::Context, popup: Id) {
    ctx.data_mut(|d| d.remove::<List>(List::key(popup)));
}

/// What the keys of this pass do to the open list `popup` of the plain drop-down `id` of `items`,
/// whose chosen row is `chosen`: Up, Down, Home, End and the page keys move the focus alone;
/// Enter and Space take its row and close, not one still held since it opened the list; F4,
/// Alt+Up, Alt+Down and Tab close and take nothing, and Tab goes on to the next control (E59,
/// E103). A letter chooses the next row that begins with the word at once, the focus going to it,
/// and Escape closes and brings back the row chosen as the list opened, where there was one and it
/// is still among the rows (E105); held on it does nothing more (E120). Ctrl with Enter or Space on
/// the chosen row takes the choice away and leaves the list open, and on another one takes it and
/// closes (E59), not one still held since it opened the list; where the drop-down has no number for
/// no row (`clears` false), it does nothing on the chosen one. Any other key does nothing.
pub(super) fn open(
    ctx: &egui::Context,
    (id, popup): (Id, Id),
    items: &[Item],
    (chosen, clears): (Option<usize>, bool),
) -> Done {
    let now = ctx.input(|i| i.time);
    let mut list = List::of(ctx, popup, items, chosen);
    let mut word = Word::of(ctx, id);
    let mut row = list.chosen;
    let mut done = Done::default();
    let mut leaves = None;
    for event in &key_events(ctx) {
        let (key, held, repeat) = match event {
            Event::Text(text) => {
                if let Some(to) = word.find((text.as_str(), now), items, row) {
                    row = Some(to);
                    list.at = row;
                }
                continue;
            }
            Event::Key {
                key,
                pressed: true,
                modifiers,
                repeat,
                ..
            } => (*key, *modifiers, *repeat),
            _ => continue,
        };
        match key {
            Key::Space if word.is_open(now) => {}
            Key::Enter | Key::Space if only_ctrl(held) && list.at == row => {
                if clears && !repeat {
                    row = None;
                }
            }
            Key::Enter | Key::Space => {
                if (held.is_none() || only_ctrl(held)) && !repeat {
                    row = list.at.or(row);
                    done.closed = true;
                }
            }
            Key::F4 if held.is_none() => done.closed = true,
            Key::ArrowDown | Key::ArrowUp if only_alt(held) => done.closed = true,
            Key::Escape if held.is_none() => {
                row = list.before.or(row);
                done.closed = true;
                keyboard::use_up(ctx, id, key);
            }
            Key::Tab if held.is_none() || held.shift_only() => {
                leaves = Some(held.shift);
                done.closed = true;
            }
            _ if held.is_none() => list.at = list.moved(key, items, list.at).or(list.at),
            _ => {}
        }
        if done.closed {
            break;
        }
    }
    done.chosen = row.filter(|_| row != list.chosen);
    done.cleared = row.is_none() && list.chosen.is_some();
    list.chosen = row;
    if done.closed {
        word = Word::default();
        forget(ctx, popup);
        leave(ctx, id, leaves);
    } else {
        ctx.data_mut(|d| d.insert_temp(List::key(popup), list));
    }
    word.keep(ctx, id);
    done
}

/// Gives the focus of a closed list to its drop-down `id`, which is laid later in the pass, and
/// at a Tab, backwards or not (`leaves`), on from it.
fn leave(ctx: &egui::Context, id: Id, leaves: Option<bool>) {
    ctx.memory_mut(|memory| {
        memory.request_focus(id);
        match leaves {
            Some(true) => memory.move_focus(FocusDirection::Previous),
            Some(false) => memory.move_focus(FocusDirection::Next),
            None => {}
        }
    });
}

/// Closes the open list of the drop-down `id`, whose rows are the application's, at F4, Alt+Up,
/// Alt+Down and Tab, as [`open`] does.
pub(super) fn closes(ctx: &egui::Context, id: Id) {
    let popup = super::popup_id(id);
    if !egui::Popup::is_id_open(ctx, popup) {
        return;
    }
    for event in keyboard::dropped(ctx) {
        let Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } = event
        else {
            continue;
        };
        let leaves = match key {
            Key::F4 if modifiers.is_none() => None,
            Key::ArrowDown | Key::ArrowUp if only_alt(modifiers) => None,
            Key::Tab if modifiers.is_none() || modifiers.shift_only() => Some(modifiers.shift),
            _ => continue,
        };
        egui::Popup::close_id(ctx, popup);
        leave(ctx, id, leaves);
        return;
    }
}

/// After the `rows` of an open list were laid: the focus goes to the row it is on, where the
/// drop-down is not editable (`focuses`), and a row the focus or the choice came to is scrolled
/// into view.
pub(super) fn laid(
    ui: &egui::Ui,
    items: &[Item],
    chosen: Option<usize>,
    (rows, focuses): (&[egui::Response], bool),
) {
    let (ctx, popup) = (ui.ctx(), ui.layer_id().id);
    let mut list = List::of(ctx, popup, items, chosen);
    let row = if focuses { list.at } else { list.chosen };
    if ui.is_sizing_pass() {
        bring(ui, rows, (row, list.shown));
        return;
    }
    list.whole = whole_rows(ui, rows);
    if focuses {
        show_row(ui, rows, (row, list.shown));
    } else {
        bring(ui, rows, (row, list.shown));
    }
    list.shown = row;
    ctx.data_mut(|d| d.insert_temp(List::key(popup), list));
}

/// What the keys of a pass do to an editable drop-down whose list is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Edit {
    /// The row whose text the field takes.
    pub(super) row: Option<usize>,
    pub(super) closed: bool,
    /// The field takes back its value ([`back`]).
    pub(super) back: bool,
    /// The focus goes on to the next control, by egui.
    pub(super) leaves: bool,
}

/// What the keys of this pass do to the open list `popup` of an editable drop-down of `items`
/// whose field holds `text`, its row `chosen`: Up and Down, with Alt too, and the page keys write
/// the row they go to into the text; F4, Tab and Enter close with it, and an Enter on a text that
/// is no row's goes on to the field; Escape closes and brings back the field's value ([`back`],
/// E121). The function keys do nothing, and every other key is the field's.
pub(super) fn field_open(
    ctx: &egui::Context,
    popup: Id,
    items: &[Item],
    (chosen, text): (Option<usize>, &str),
) -> Edit {
    let list = List::of(ctx, popup, items, chosen);
    let mut edit = Edit::default();
    let mut row = list.chosen;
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
            if edit.closed {
                return true;
            }
            let none = modifiers.is_none();
            match key {
                Key::ArrowDown | Key::ArrowUp if none || only_alt(*modifiers) => {
                    row = list.moved(*key, items, row).or(row);
                    edit.row = row;
                    false
                }
                Key::PageDown | Key::PageUp if none => {
                    row = list.moved(*key, items, row).or(row);
                    edit.row = row;
                    false
                }
                Key::F4 if none => {
                    edit.closed = true;
                    false
                }
                Key::Escape if none => {
                    (edit.row, edit.closed, edit.back) = (None, true, true);
                    false
                }
                Key::Enter if none => {
                    edit.closed = true;
                    edit.row.is_none() && !items.iter().any(|item| item.text == text)
                }
                Key::Tab if none || modifiers.shift_only() => {
                    (edit.closed, edit.leaves) = (true, true);
                    true
                }
                _ => !keyboard::is_function(*key),
            }
        });
    });
    edit
}

/// The arrow of the field `id` was let go, which opens its list or closes it: the focus is in the
/// field, all of its `text` selected, or the cursor at its end where a finger did it (W-127).
pub(super) fn arrow_clicked(ctx: &egui::Context, id: Id, text: &str) {
    let by_finger = ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Touch { .. })));
    if by_finger {
        cursor_at_end(ctx, id, text);
    } else {
        select_text(ctx, id, text);
    }
    ctx.memory_mut(|m| m.request_focus(id));
}

/// Where the value of a field is kept, the text Escape brings back, its list open or closed: the
/// one it had as it took the focus, or as Enter, a closing list, the wheel or the application
/// gave it one (E58, E121).
fn back_key(id: Id) -> Id {
    id.with("native_theme_egui_widgets::combo_box::win_ui::back")
}

/// The value kept for the field `id` ([`keep_back`]).
pub(super) fn back(ctx: &egui::Context, id: Id) -> Option<String> {
    ctx.data(|d| d.get_temp(back_key(id)))
}

/// Keeps `text` as the value of the field `id` ([`back`]).
fn keep_back(ctx: &egui::Context, id: Id, text: &str) {
    ctx.data_mut(|d| d.insert_temp(back_key(id), text.to_owned()));
}

/// Takes `text` as the value of the field `id`; one that is empty or of spaces is not taken, and
/// the value's comes back in its place (E121).
pub(super) fn take_text(ctx: &egui::Context, id: Id, text: &mut String) {
    let blank = text.trim().is_empty();
    match back(ctx, id).filter(|_| blank) {
        Some(value) => *text = value,
        None => keep_back(ctx, id, text),
    }
}

/// Puts `new` in place of the `text` of the field `id`, all of it selected where it is another
/// one than the one there, the case of the letters not counted; else the cursor stands behind it
/// (E121).
pub(super) fn write(ctx: &egui::Context, id: Id, text: &mut String, new: &str) {
    let another = text.to_lowercase() != new.to_lowercase();
    new.clone_into(text);
    if another {
        select_text(ctx, id, text);
    } else {
        cursor_at_end(ctx, id, text);
    }
}

fn left_key(id: Id) -> Id {
    id.with("native_theme_egui_widgets::combo_box::win_ui::left")
}

/// Keeps `text` as the one the field `id` left at the end of a pass.
pub(super) fn leave_text(ctx: &egui::Context, id: Id, text: &str) {
    ctx.data_mut(|d| d.insert_temp(left_key(id), text.to_owned()));
}

/// Keeps `text` as the one the field `id` takes back ([`keep_back`]) where the application set it
/// since the pass before ([`leave_text`]), and answers whether it did: it is the value then (E58).
pub(super) fn follow(ctx: &egui::Context, id: Id, text: &str) -> bool {
    let left: Option<String> = ctx.data(|d| d.get_temp(left_key(id)));
    let set = left.is_some_and(|left| left != text);
    if set {
        keep_back(ctx, id, text);
    }
    set
}

/// Whether the last of `events` that changes a field's text is a typed character, which alone
/// completes it (windows.md E58, E123): an undo, a redo, a paste and what takes text out do not.
pub(super) fn types(events: &[Event]) -> bool {
    let changes = |event: &&Event| match event {
        Event::Text(_) | Event::Paste(_) | Event::Cut => true,
        Event::Key {
            key: Key::Backspace | Key::Delete,
            pressed: true,
            ..
        } => true,
        Event::Key {
            key: Key::Z | Key::Y,
            pressed: true,
            modifiers,
            ..
        } => modifiers.command,
        _ => false,
    };
    let last = events.iter().rev().find(changes);
    matches!(last, Some(Event::Text(_)))
}

/// The text Escape brings back to the closed field `id`, which holds `text`; the key is used
/// where that is another one.
pub(super) fn reverted(ctx: &egui::Context, id: Id, text: &str) -> Option<String> {
    let back = back(ctx, id).filter(|back| back != text)?;
    taken(ctx, |key, held| key == Key::Escape && held.is_none()).then_some(back)
}

/// Completes `text`, in which a character was typed in this pass at any place of the field `id`,
/// with the first row of `items` that begins with all of it, a disabled one too: the row's own
/// letters stand there, selected from the one after the last typed before the cursor to the end
/// (E58, E123).
pub(super) fn complete(ctx: &egui::Context, id: Id, items: &[Item], text: &mut String) {
    let Some(mut state) = egui::text_edit::TextEditState::load(ctx, id) else {
        return;
    };
    let Some(cursor) = state.cursor.char_range().map(|range| range.primary) else {
        return;
    };
    let Some(typed) = Typed::of(text) else {
        return;
    };
    let Some(item) = items.iter().find(|item| typed.begins(&item.text)) else {
        return;
    };
    let before: String = text.chars().take(cursor.index.0).collect();
    let cursor = typed_of(&item.text, &before).map_or(cursor, CCursor::new);
    text.clone_from(&item.text);
    let added = CCursorRange::two(cursor, CCursor::end_of_str(text));
    state.cursor.set_char_range(Some(added));
    state.store(ctx, id);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E57: a letter goes round the rows that begin with it, letters within a second are one
    /// word, a space one of its letters, and neither case nor the letters' width counts; E105: a
    /// new word starts after the row, a longer one at it. Were a longer word started after the
    /// row, "bl" would go from "Blue" to "Black".
    #[test]
    fn letters_go_to_the_next_row_that_begins_with_their_word() {
        let items = ["Apple", "Blue", "Black", "Blue sky", "Cherry"]
            .map(|text| Item::from(text).enabled(text != "Cherry"));
        let mut word = Word::default();
        for (text, now, from, want) in [
            ("b", 10.0, Some(0), Some(1)),
            ("l", 10.5, Some(1), Some(1)),
            ("A", 11.5, Some(1), Some(2)),
            ("b", 13.0, Some(3), Some(1)),
            ("lue", 13.1, Some(1), Some(1)),
            (" ", 13.2, Some(1), Some(3)),
            (" ", 20.0, Some(3), None),
            ("\u{ff22}", 20.1, None, Some(1)),
            ("c", 30.0, Some(1), None),
        ] {
            let found = word.find((text, now), &items, from);
            assert_eq!(found, want, "{text:?} at {now} from {from:?}");
        }
    }

    /// E57: a letter finds the one with an accent, and the other way, where the accents counted
    /// only the same would be found; an accent alone finds nothing, where a word of no letters
    /// would begin every row.
    #[test]
    fn letters_find_those_with_an_accent() {
        let items = ["Zürich", "Évora", "Eger", "Ångström", "Ấn Độ", "ÍNDIA"].map(Item::from);
        for (text, from, want) in [
            ("e", None, Some(1)),
            ("e", Some(1), Some(2)),
            ("é", Some(1), Some(2)),
            ("a", None, Some(3)),
            ("ang", None, Some(3)),
            ("a", Some(3), Some(4)),
            ("i", None, Some(5)),
            ("zu", None, Some(0)),
            ("\u{301}", None, None),
        ] {
            let found = Word::default().find((text, 10.0), &items, from);
            assert_eq!(found, want, "{text:?} from {from:?}");
        }
    }

    /// E149: `ø` is `o` and `ß` is `ss`, a text longer than the row begins it not, and a space at a
    /// row's start counts for nothing while one typed first begins no row. Were the lengths not
    /// compared, "strasse" would begin "Straße"; were the letters' keys joined one by one, "blue s"
    /// would lose its space.
    #[test]
    fn a_row_begins_as_win_ui_compares_it() {
        for (typed, row, begins) in [
            ("o", "Øre", true),
            ("strass", "Straße", true),
            ("strasse", "Straße", false),
            ("blue s", "Blue sky", true),
            ("b", " Blue", true),
            (" b", "Blue", false),
            (" ", "Blue", false),
            ("\u{301}", "Blue", false),
        ] {
            let typed_letters = Typed::of(typed);
            let found = typed_letters.is_some_and(|letters| letters.begins(row));
            assert_eq!(found, begins, "{typed:?} on {row:?}");
        }
    }

    /// The characters of a row that stand for the typed ones: an accent of its own or typed by
    /// itself is none beside its letter, and half of an `ß` is all of it.
    #[test]
    fn typed_letters_stand_for_the_rows() {
        for (row, typed, want) in [
            ("Évora", "e", Some(1)),
            ("Évora", "e\u{301}", Some(1)),
            ("E\u{301}vora", "e", Some(2)),
            ("E\u{301}vora", "\u{e9}v", Some(3)),
            ("Blue sky", "blue ", Some(5)),
            ("Aß", "as", Some(2)),
            ("Blue", "x", None),
        ] {
            assert_eq!(typed_of(row, typed), want, "{typed:?} on {row:?}");
        }
    }
}
