//! A side bar's keys and presses under the models of GTK, AppKit and WinUI ([`Walk`]). Qt's model
//! is the side bar's own.

use native_theme_egui::egui::{self, Event, Id, Key};

use crate::row_walk::{self, Did, Rows, Typed, Walk};
use crate::views;

use super::{Laid, Wait};

/// What the keys of a pass did in a side bar.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Keys {
    /// The item the last one selected.
    pub(super) chosen: Option<usize>,
    /// That item where the key activates it too, as GTK's Space and Enter.
    pub(super) activated: Option<usize>,
    /// The item the keys left the focus on, where one moved it or selected.
    pub(super) current: Option<usize>,
    /// The item to scroll into view: the one a key went to, or the last one at AppKit's End.
    pub(super) shown: Option<usize>,
}

/// The keys of this pass in the side bar `id` of the items `texts`, `current` the one the focus
/// is on and `page` how many a page moves over: each one the model `walk` answers is taken from
/// egui's input, and egui's move of its focus by an arrow called off; Tab is left to egui, which
/// leaves the side bar at it, and every key to a popup open over the side bar, which is `behind`
/// it then ([`crate::popups::have_keys_of`]).
/// Under GTK's model a key that moves past an end gives the focus to the control after the side
/// bar or before it (GN-89.13); under WinUI's Enter and Space select the item the focus is on at
/// the press and not again while held (E46).
pub(super) fn take(
    ui: &egui::Ui,
    (id, behind): (Id, bool),
    walk: Walk,
    (current, page): (Option<usize>, usize),
    texts: &[String],
) -> Keys {
    let mut keys = Keys::default();
    let typed = id.with("typed");
    if !ui.is_enabled() || !ui.memory(|m| m.has_focus(id)) || behind {
        ui.data_mut(|d| d.remove::<Typed>(typed));
        return keys;
    }
    let rows = Rows {
        count: texts.len(),
        whole: page.saturating_add(1),
        shown: None,
        several: false,
        dead: &|_| false,
    };
    let word = |row: usize| texts.get(row).cloned();
    let mut typing = ui.data(|d| d.get_temp::<Typed>(typed)).unwrap_or_default();
    let (mut at, mut moving, mut left, mut beyond) = (current, false, false, None);
    ui.input_mut(|i| {
        i.events.retain(|event| {
            typing.hear(event);
            let did = match event {
                _ if left => Did::Passes,
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    repeat,
                    ..
                } => match key {
                    Key::Enter | Key::Space if walk == Walk::WinUiPane && *repeat => Did::Nothing,
                    _ => walk.key(*key, *modifiers, at, rows),
                },
                Event::Text(text) if walk.finds() => typing
                    .find(text, rows, word)
                    .map_or(Did::Passes, Did::Select),
                _ => Did::Passes,
            };
            match did {
                Did::Select(row) | Did::Activate { row, .. } => {
                    at = Some(row);
                    let activated = match (did, event) {
                        // as a list's, once however long the key is held (not measured)
                        (Did::Activate { .. }, Event::Key { repeat: true, .. }) => keys.activated,
                        (Did::Activate { .. }, _) => at,
                        _ => None,
                    };
                    keys = Keys {
                        chosen: at,
                        activated,
                        current: at,
                        shown: at,
                    };
                }
                Did::Beyond(back) => {
                    beyond = Some(back);
                    left = true;
                }
                Did::Focus(row) => {
                    at = Some(row);
                    keys.current = at;
                    keys.shown = at;
                }
                Did::ShowEnd => keys.shown = texts.len().checked_sub(1),
                Did::Nothing => {}
                // a side bar has one item selected: no model of one answers these but a list's
                Did::Turn(_)
                | Did::Add(_)
                | Did::Range { .. }
                | Did::All
                | Did::Whole(_)
                | Did::AtEnd(_)
                | Did::GoesOn => return true,
                Did::Passes => return true,
                Did::Leaves(_) => {
                    left = true;
                    return true;
                }
            }
            moving |= matches!(event, Event::Key { key, .. } if row_walk::moves_focus(*key));
            false
        });
    });
    // the side bar, asked for its focus after its keys, hands it on the way this says
    let way = match beyond {
        Some(true) => Some(egui::FocusDirection::Previous),
        Some(false) => Some(egui::FocusDirection::Next),
        None => (moving && !left).then_some(egui::FocusDirection::None),
    };
    if let Some(way) = way {
        ui.memory_mut(|memory| memory.move_focus(way));
    }
    typing.heard();
    ui.data_mut(|d| d.insert_temp(typed, typing));
    keys
}

/// The item the left button chose in this pass, at its release or at its press, as
/// `sidebar.selects_at_press` (`stated`) or the model `walk` has it ([`row_walk::at_release`]).
pub(super) fn chosen(stated: Option<bool>, walk: Option<Walk>, laid: &Laid) -> Option<usize> {
    if row_walk::at_release(stated, walk) {
        laid.clicked
    } else {
        laid.primary
    }
}

/// The item the focus is on in WinUI's side bar `id` of `count` items, none of them selected:
/// `kept` while it has the focus; as it takes it the first, at a Shift+Tab the last; none without
/// it, as the item that had it before is not remembered (E108).
pub(super) fn entered(ui: &egui::Ui, id: Id, kept: Option<usize>, count: usize) -> Option<usize> {
    let (focused, via) = ui.memory(|m| (m.has_focus(id), m.focused_via()));
    let last = count.checked_sub(1).filter(|_| focused)?;
    kept.or(if via == Some(egui::FocusDirection::Previous) {
        Some(last)
    } else {
        Some(0)
    })
}

/// Starts the wait `wait` where the pass chose an item ([`chosen`]), at whose end an item shown
/// in part is shown whole: at once under GTK's model (GN-83.22), `reveal` after the press under
/// AppKit's (MAC-48.1), where the theme states that time; none under WinUI's, no source being
/// read for it.
pub(super) fn start(
    ui: &egui::Ui,
    wait: &mut Wait,
    walk: Walk,
    (chosen, reveal): (Option<usize>, Option<f64>),
) {
    let now = ui.input(|i| i.time);
    if chosen.is_some() {
        wait.end = match walk {
            Walk::Gtk | Walk::GtkView | Walk::GtkPane => Some(now),
            Walk::AppKit => reveal.map(|wait| views::reveal_at(now, wait)),
            Walk::WinUi | Walk::WinUiPane => None,
        };
        wait.offset = None;
    }
    if let Some(end) = wait.end {
        ui.ctx()
            .request_repaint_after_secs((end - now).max(0.0) as f32);
    }
}
