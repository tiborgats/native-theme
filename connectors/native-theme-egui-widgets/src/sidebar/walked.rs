//! A side bar's keys and presses under the models of GTK and AppKit ([`Walk`]). Qt's model is the
//! side bar's own.

use native_theme_egui::egui::{self, Event, Id, Key};

use crate::row_walk::{self, Did, Rows, Typed, Walk};
use crate::views;

use super::{Laid, Wait};

/// What the keys of a pass did in a side bar.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Keys {
    /// The item the last one selected.
    pub(super) chosen: Option<usize>,
    /// The item the keys left the focus on, where one moved it or selected.
    pub(super) current: Option<usize>,
    /// The item to scroll into view: the one a key went to, or the last one at AppKit's End.
    pub(super) shown: Option<usize>,
}

/// The keys of this pass in the side bar `id` of the items `texts`, `current` the one the focus
/// is on and `page` how many a page moves over: each one the model `walk` answers is taken from
/// egui's input, and egui's move of its focus by an arrow called off; Tab is left to egui, which
/// leaves the side bar at it. In a side bar under GTK's model Enter and Ctrl+Space select the
/// item the focus is on and Space alone does nothing (GN-83.19), where a list's Space selects.
pub(super) fn take(
    ui: &egui::Ui,
    id: Id,
    walk: Walk,
    (current, page): (Option<usize>, usize),
    texts: &[String],
) -> Keys {
    let mut keys = Keys::default();
    if !ui.is_enabled() || !ui.memory(|m| m.has_focus(id)) {
        return keys;
    }
    let rows = Rows {
        count: texts.len(),
        whole: page.saturating_add(1),
        dead: &|_| false,
    };
    let word = |row: usize| texts.get(row).cloned();
    let typed = id.with("typed");
    let mut typing = ui.data(|d| d.get_temp::<Typed>(typed)).unwrap_or_default();
    let (mut at, mut moving, mut left) = (current, false, false);
    ui.input_mut(|i| {
        let now = i.time;
        i.events.retain(|event| {
            let did = match event {
                _ if left => Did::Passes,
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => match key {
                    Key::Enter if walk == Walk::Gtk && modifiers.is_none() => {
                        at.map_or(Did::Nothing, Did::Select)
                    }
                    Key::Space if walk == Walk::Gtk && modifiers.is_none() => Did::Nothing,
                    _ => walk.key(*key, *modifiers, at, rows),
                },
                Event::Text(text) if walk.finds() => typing
                    .find((text.as_str(), now), rows, word)
                    .map_or(Did::Passes, Did::Select),
                _ => Did::Passes,
            };
            match did {
                Did::Select(row) => {
                    at = Some(row);
                    keys = Keys {
                        chosen: at,
                        current: at,
                        shown: at,
                    };
                }
                Did::Focus(row) => {
                    at = Some(row);
                    keys.current = at;
                    keys.shown = at;
                }
                Did::ShowEnd => keys.shown = texts.len().checked_sub(1),
                Did::Nothing => {}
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
    if moving && !left {
        ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }
    ui.data_mut(|d| d.insert_temp(typed, typing));
    keys
}

/// The item the left button chose in this pass: under GTK's model at its release (GN-29), under
/// AppKit's at its press, where egui's own choice is (not measured).
pub(super) fn chosen(walk: Walk, laid: &Laid) -> Option<usize> {
    match walk {
        Walk::Gtk => laid.clicked,
        Walk::AppKit => laid.primary,
    }
}

/// Starts the wait `wait` where the pass chose an item ([`chosen`]), at whose end an item shown
/// in part is shown whole: at once under GTK's model (GN-83.22), `reveal` after the press under
/// AppKit's (MAC-48.1), where the theme states that time.
pub(super) fn start(
    ui: &egui::Ui,
    wait: &mut Wait,
    walk: Walk,
    (chosen, reveal): (Option<usize>, Option<f64>),
) {
    let now = ui.input(|i| i.time);
    if chosen.is_some() {
        wait.end = match walk {
            Walk::Gtk => Some(now),
            Walk::AppKit => reveal.map(|wait| views::reveal_at(now, wait)),
        };
        wait.offset = None;
    }
    if let Some(end) = wait.end {
        ui.ctx()
            .request_repaint_after_secs((end - now).max(0.0) as f32);
    }
}
