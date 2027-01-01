//! A table's keys and presses under the models of GTK and AppKit ([`Walk`]), and the focus a
//! press on a row takes or leaves (`list.takes_focus_at_press`). Qt's model is the table's own.

use native_theme_egui::egui::{self, Event, Id, PointerButton};

use crate::row_walk::{self, Did, Typed, Walk};
use crate::views;

use super::{Cursor, Rows, Selection, select};

/// A row's text, which typed letters are looked up in ([`super::Table::row_text`]).
pub(super) type Words<'a> = &'a dyn Fn(usize) -> String;

/// What the keys of a pass did.
#[derive(Clone, Debug, Default)]
pub(super) struct Keys {
    /// One went to a row or selected it.
    pub(super) stepped: bool,
    /// The row the last one selected.
    pub(super) chosen: Option<usize>,
    /// Every row they selected, in their order.
    pub(super) selected: Vec<usize>,
    /// The body is to show its last row, the current one as it was.
    pub(super) show_end: bool,
    /// A Tab leaves the view, a Shift+Tab where `true`.
    pub(super) left: Option<bool>,
}

/// The keys of this pass on a view whose current item `cursor` holds, in their order, `rows` of
/// them, the `disabled` ones passed over: each one the model `walk` answers is taken from egui's
/// input, so no widget of the table acts on it too, and egui's move of its focus by an arrow is
/// called off; a Tab that leaves the view is left in the input with the keys after it. Typed
/// letters select the first row whose `words` begin with them where the model has that, what was
/// typed kept under `typed`.
pub(super) fn take(
    ui: &egui::Ui,
    cursor: &mut Cursor,
    walk: Walk,
    (rows, disabled): (usize, &[usize]),
    (typed, words): (Id, Option<Words<'_>>),
) -> Keys {
    let ctx = ui.ctx();
    let dead = |row: usize| disabled.contains(&row);
    let view = row_walk::Rows {
        count: rows,
        whole: cursor.page,
        dead: &dead,
    };
    let mut typing = ctx.data(|d| d.get_temp::<Typed>(typed)).unwrap_or_default();
    let (mut keys, mut moving) = (Keys::default(), false);
    // out of egui's input meanwhile: the application's `words` may ask its context
    let (mut events, now) = ui.input_mut(|i| (std::mem::take(&mut i.events), i.time));
    events.retain(|event| {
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
                .and_then(|words| typing.find((text.as_str(), now), view, |row| Some(words(row))))
                .map_or(Did::Passes, Did::Select),
            _ => Did::Passes,
        };
        match did {
            Did::Select(row) => {
                cursor.current = Some((row, 0));
                keys.stepped = true;
                keys.chosen = Some(row);
                keys.selected.push(row);
                keys.show_end = false;
            }
            Did::Focus(row) => {
                cursor.current = Some((row, 0));
                keys.stepped = true;
                keys.show_end = false;
            }
            Did::ShowEnd => keys.show_end = true,
            Did::Nothing => {}
            Did::Passes => return true,
            Did::Leaves(back) => {
                keys.left = Some(back);
                return true;
            }
        }
        moving |= matches!(event, Event::Key { key, .. } if row_walk::moves_focus(*key));
        false
    });
    ui.input_mut(|i| i.events = events);
    if moving && keys.left.is_none() {
        ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }
    ctx.data_mut(|d| d.insert_temp(typed, typing));
    keys
}

impl Rows<'_> {
    /// What a press and a click on the enabled row `index` of `response` do where the theme runs
    /// no Qt model, `pressed` the button that went down on it in this pass. Where the theme
    /// states `list.takes_focus_at_press` true, the press gives the view the focus, and its
    /// click, at which egui takes it from another cell of the row. Under [`Walk`]'s models the
    /// left button makes the row current and chooses it, under GTK's at the release (GN-29) and
    /// under AppKit's at the press, where egui's own choice is (not measured), and gives the
    /// view the focus there where the theme states nothing of it; a row shown in part is then
    /// shown whole, at once under GTK's (GN-83.22), after the theme's wait under AppKit's
    /// (MAC-48.1).
    pub(super) fn walked_press(
        &self,
        index: usize,
        response: &egui::Response,
        pressed: Option<PointerButton>,
    ) {
        let look = self.look;
        let ctx = self.painter.ctx();
        let clicked = response.clicked_by(PointerButton::Primary);
        let chose = match look.walk {
            Some(Walk::Gtk) => clicked,
            Some(Walk::AppKit) => pressed == Some(PointerButton::Primary),
            None => false,
        };
        let takes = match look.takes_focus {
            Some(takes) => {
                let other = response.secondary_clicked() || response.middle_clicked();
                takes && (pressed.is_some() || clicked || other)
            }
            None => look.walk.is_some() && (chose || clicked),
        };
        if takes && !response.has_focus() {
            response.request_focus();
        }
        let Some(walk) = look.walk.filter(|_| chose) else {
            return;
        };
        if walk == Walk::Gtk {
            look.by_release.set(Some(index));
        }
        let (now, held) = ctx.input(|i| (i.time, i.modifiers));
        let mut cursor = look.cursor.get();
        let before = cursor.current;
        cursor.current = Some((index, 0));
        cursor.chosen = None;
        cursor.follow = false;
        cursor.wait = match walk {
            Walk::Gtk => Some(now),
            Walk::AppKit => look.reveal_wait.map(|wait| views::reveal_at(now, wait)),
        };
        look.cursor.set(cursor);
        if let Some(mode) = look.mode {
            // one row at a time a click selects its row whatever is held; of several rows, the
            // range from the row clicked before and the row added (F2I-3.4; not measured on
            // GNOME, where the table's own rule stands)
            let several = mode == Selection::Rows;
            let act = select::Act::Chose {
                at: (index, 0),
                ctrl: several && held.command,
                shift: several && held.shift,
                from: before.map(|cell| mode.line(cell)),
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
