//! A table's keys and presses under the models of GTK, AppKit and WinUI ([`Walk`]), and the focus
//! a press on a row takes or leaves (`list.takes_focus_at_press`). Qt's model is the table's own.

use native_theme_egui::egui::{self, Event, Id, PointerButton};
use native_theme_egui::focus_item_moved;

use crate::row_walk::{self, Did, Typed, Walk};
use crate::{keys, views};

use super::{Cursor, Rows, Selection, select};

/// A row's text, which typed letters are looked up in ([`super::Table::row_text`]).
pub(super) type Words<'a> = &'a dyn Fn(usize) -> String;

/// What the keys of a pass did.
#[derive(Clone, Debug, Default)]
pub(super) struct Keys {
    /// One went to a row or selected it.
    pub(super) stepped: bool,
    /// The row the last one selected, and whether it turned the row's selection over.
    pub(super) chosen: Option<(usize, bool)>,
    /// What each does to a selection the table keeps, in their order.
    pub(super) acts: Vec<select::Act>,
    /// The row the last one activated, under GTK's models.
    pub(super) activated: Option<usize>,
    /// The row the body is to show, the current one as it was: its last, or its first.
    pub(super) shown: Option<usize>,
    /// A Tab leaves the view, a Shift+Tab where `true`.
    pub(super) left: Option<bool>,
}

impl Keys {
    /// The key that did `act` went to the `row`.
    fn to(&mut self, cursor: &mut Cursor, row: usize, act: Option<select::Act>) {
        cursor.current = Some((row, 0));
        self.stepped = true;
        self.shown = None;
        self.acts.extend(act);
    }

    /// The `row` alone is selected, by a key or as a Tab went to it.
    pub(super) fn chose(&mut self, cursor: &mut Cursor, row: usize) {
        let act = select::Act::Chose {
            at: (row, 0),
            ctrl: false,
            shift: false,
            from: None,
        };
        self.to(cursor, row, Some(act));
        self.chosen = Some((row, false));
    }
}

/// The keys of this pass on a view whose current item `cursor` holds, in their order, `rows` of
/// them, the `disabled` ones passed over, `several` selected at once or one: each one the model
/// `walk` answers is taken from egui's input, so no widget of the table acts on it too, and
/// egui's move of its focus by an arrow is called off; a Tab that leaves the view is left in the
/// input with the keys after it. Typed letters select the first row whose `words` begin with them
/// where the model has that, what was typed kept under `typed`.
pub(super) fn take(
    ui: &egui::Ui,
    cursor: &mut Cursor,
    walk: Walk,
    (rows, disabled, several): (usize, &[usize], bool),
    (typed, words): (Id, Option<Words<'_>>),
) -> Keys {
    let ctx = ui.ctx();
    let dead = |row: usize| disabled.contains(&row);
    let view = row_walk::Rows {
        count: rows,
        whole: cursor.page,
        shown: cursor.whole,
        several,
        dead: &dead,
    };
    let mut typing = ctx.data(|d| d.get_temp::<Typed>(typed)).unwrap_or_default();
    let (mut keys, mut moving) = (Keys::default(), false);
    // out of egui's input meanwhile: the application's `words` may ask its context
    let mut events = ui.input_mut(|i| std::mem::take(&mut i.events));
    events.retain(|event| {
        typing.hear(event);
        if keys.left.is_some() {
            return true;
        }
        let did = match event {
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => walk.key(*key, *modifiers, cursor.current.map(|(row, _)| row), view),
            Event::Text(text) if walk.finds() => words
                .and_then(|words| typing.find(text, view, |row| Some(words(row))))
                .map_or(Did::Passes, Did::Select),
            _ => Did::Passes,
        };
        let from = cursor.current.map(|(row, _)| row);
        let mut goes_on = false;
        match did {
            Did::Select(row) => keys.chose(cursor, row),
            Did::Activate { row, select } => {
                if select {
                    keys.chose(cursor, row);
                }
                // as a turn, once however long the key is held (not measured)
                if matches!(event, Event::Key { repeat: false, .. }) {
                    keys.activated = Some(row);
                }
            }
            Did::Add(row) => {
                let at = (row, 0);
                keys.to(cursor, row, Some(select::Act::Space { at, ctrl: false }));
            }
            // a key held down turns the row over once
            Did::Turn(_) if matches!(event, Event::Key { repeat: true, .. }) => {}
            Did::Turn(row) => {
                let at = (row, 0);
                keys.to(cursor, row, Some(select::Act::Space { at, ctrl: true }));
                keys.chosen = Some((row, true));
            }
            Did::Range { to, keep } => {
                let at = (to, 0);
                keys.to(cursor, to, Some(select::Act::Range { at, from, keep }));
                keys.chosen = Some((to, false));
            }
            Did::All => keys.acts.push(select::Act::AllOrNone),
            Did::Whole(true) => keys.acts.push(select::Act::All),
            Did::Whole(false) => keys.acts.push(select::Act::Clear),
            Did::Focus(row) => keys.to(cursor, row, None),
            Did::ShowEnd => keys.shown = rows.checked_sub(1),
            Did::AtEnd(last) => {
                keys.shown = rows.checked_sub(1).map(|end| if last { end } else { 0 });
                goes_on = true;
            }
            Did::Nothing => {}
            Did::GoesOn => goes_on = true,
            // no list's nor table's model answers the last (`Walk::GtkPane`)
            Did::Passes | Did::Beyond(_) => return true,
            Did::Leaves(back) => {
                keys.left = Some(back);
                return true;
            }
        }
        moving |= matches!(event, Event::Key { key, .. } if row_walk::moves_focus(*key));
        goes_on
    });
    ui.input_mut(|i| i.events = events);
    if moving && keys.left.is_none() {
        ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }
    typing.heard();
    ctx.data_mut(|d| d.insert_temp(typed, typing));
    keys
}

/// Ends the word kept under `typed` ([`take`]): the view has the keys no more.
pub(super) fn end_word(ctx: &egui::Context, typed: Id) {
    ctx.data_mut(|d| d.remove::<Typed>(typed));
}

impl Rows<'_> {
    /// What a press and a click on the enabled row `index` of `response` do where the theme runs
    /// no Qt model, `pressed` the button that went down on it in this pass. Where the theme
    /// states `list.takes_focus_at_press` true, the press gives the view the focus, and its
    /// click, at which egui takes it from another cell of the row. Under [`Walk`]'s models the
    /// left button makes the row current and chooses it, at the release but under AppKit's, or as
    /// the theme states it ([`row_walk::at_release`]), and gives the view the focus there where
    /// the theme states nothing of it; a row shown in part is then shown whole, at once under
    /// GTK's (GN-83.22) and WinUI's (E42), after the theme's wait under AppKit's (MAC-48.1).
    /// In a `GtkListView` the release is that row's wherever it comes (GN-89.9), egui's own click
    /// elsewhere.
    /// Under WinUI's the right button's release makes the row current and gives it the focus too,
    /// and chooses nothing (E40). Under GTK's the left button alone gives the focus, in a `GtkListView` at its press, which makes
    /// the row current, in a `GtkListBox` at its release, which activates the row too (GN-89.8,
    /// GN-89.9). The focus follows that press from then on, no key, on the row that had it before
    /// too: the ring a key brought there goes.
    pub(super) fn walked_press(
        &self,
        index: usize,
        response: &mut egui::Response,
        pressed: Option<PointerButton>,
    ) {
        let look = self.look;
        let ctx = self.painter.ctx();
        let let_go = look.walk == Some(Walk::GtkView)
            && keys::let_go(response, keys::Buttons::Primary).is_some();
        let clicked = let_go || response.clicked_by(PointerButton::Primary);
        if let_go && !response.clicked() {
            response
                .flags
                .set(egui::response::Flags::FAKE_PRIMARY_CLICKED, true);
        }
        let chose = if look.at_release {
            clicked
        } else {
            look.walk.is_some() && pressed == Some(PointerButton::Primary)
        };
        let right = look.walk == Some(Walk::WinUi) && response.secondary_clicked();
        let view = look.walk == Some(Walk::GtkView) && pressed == Some(PointerButton::Primary);
        let takes = match look.takes_focus {
            Some(takes) if look.walk.is_some_and(Walk::gtk) => {
                takes && (pressed == Some(PointerButton::Primary) || clicked)
            }
            Some(takes) => {
                let other = response.secondary_clicked() || response.middle_clicked();
                takes && (pressed.is_some() || clicked || other)
            }
            None => look.walk.is_some() && (chose || clicked || right || view),
        };
        if takes {
            if !response.has_focus() {
                response.request_focus();
            }
            // on the row that had the focus already, a key brought it: it follows the press now
            focus_item_moved(ctx, response.id, false);
        }
        if takes && view {
            let mut cursor = look.cursor.get();
            cursor.current = Some((index, 0));
            cursor.chosen = None;
            cursor.follow = false;
            look.cursor.set(cursor);
        }
        if chose && look.at_release {
            look.by_release.set(Some(index));
        }
        let Some(walk) = look.walk.filter(|_| chose || right) else {
            return;
        };
        if chose && walk == Walk::Gtk {
            look.activated.set(Some(index));
        }
        let (now, held) = ctx.input(|i| (i.time, i.modifiers));
        let mut cursor = look.cursor.get();
        let before = cursor.current;
        cursor.current = Some((index, 0));
        cursor.chosen = None;
        cursor.follow = false;
        cursor.wait = if walk == Walk::AppKit {
            look.reveal_wait.map(|wait| views::reveal_at(now, wait))
        } else {
            Some(now)
        };
        look.cursor.set(cursor);
        if let Some(mode) = look.mode.filter(|_| chose) {
            // one row at a time a click selects its row whatever is held, but under WinUI's model
            // with Ctrl, which turns the row over (E40); of several rows, the range from the row
            // clicked before and the row added (F2I-3.4), or WinUI's (E43) and GTK's (GN-89.8)
            let several = mode == Selection::Rows;
            let at = (index, 0);
            let from = before.map(|cell| mode.line(cell));
            let ranges = matches!(walk, Walk::WinUi | Walk::GtkView);
            let act = if ranges && several && held.shift {
                let keep = look.adds(held);
                select::Act::Range { at, from, keep }
            } else {
                select::Act::Chose {
                    at,
                    ctrl: (several || walk == Walk::WinUi) && look.adds(held),
                    shift: several && held.shift,
                    from,
                }
            };
            look.act(mode, 0, act, look.rows_held.1);
        }
    }
}

/// The focus a press on a row leaves where it was (`list.takes_focus_at_press` false), which
/// egui takes from a widget at a click elsewhere, as that widget is laid: before the table or
/// after it.
#[derive(Clone, Copy, Debug, Default)]
struct Spared {
    /// The widget with the focus as the pass before ended the table.
    last: Option<Id>,
    /// The one that had it before the press, and the last pass a button was down in.
    kept: Option<(Id, u64)>,
}

/// Gives the focus back to the widget that had it before a press on a row (`pressed`) until the
/// pass after the button's release, where nothing else took it; kept under `key`. Asked each
/// pass, after the table's rows.
pub(super) fn spare_focus(ctx: &egui::Context, key: Id, pressed: bool) {
    let now = ctx.cumulative_pass_nr();
    let mut spared = ctx.data(|d| d.get_temp::<Spared>(key)).unwrap_or_default();
    if pressed {
        spared.kept = spared.last.map(|id| (id, now));
    }
    if let Some((id, down)) = spared.kept {
        let held = ctx.input(|i| i.pointer.any_down());
        let down = if held { now } else { down };
        let focused = ctx.memory(egui::Memory::focused);
        if focused.is_none() {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
        let over = now > down.saturating_add(1) || focused.is_some_and(|other| other != id);
        spared.kept = (!over).then_some((id, down));
        if !over && !held {
            ctx.request_repaint();
        }
    }
    spared.last = ctx.memory(egui::Memory::focused);
    ctx.data_mut(|d| d.insert_temp(key, spared));
}
