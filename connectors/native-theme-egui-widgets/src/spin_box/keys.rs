//! The keys a focused number field takes out of a pass's input.

use native_theme_egui::egui::{self, Event, Key};

use super::steps::{Amount, Steps};

/// How far the keys of this pass ask the focused field `id` to go, which are used; `None` where
/// none of them was pressed ([`Steps::of_key`]).
pub(super) fn steps_asked(ctx: &egui::Context, id: egui::Id, rule: Steps) -> Option<Amount> {
    if !ctx.memory(|m| m.has_focus(id)) {
        return None;
    }
    // the key last taken, and how often it has repeated since its press
    let held_key = id.with("native_theme_egui_widgets::spin_box::held_key");
    let before: Option<(Key, u32)> = ctx.data(|d| d.get_temp(held_key));
    let mut held = before;
    let mut asked: Option<Amount> = None;
    ctx.input_mut(|i| {
        // egui tells a held Windows key as a key, no modifier
        let logo = i.key_down(Key::SuperLeft) || i.key_down(Key::SuperRight);
        i.events.retain(|event| {
            let Event::Key {
                key,
                pressed: true,
                repeat,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            let repeats = match held {
                Some((last, repeats)) if *repeat && last == *key => repeats.saturating_add(1),
                _ => 0,
            };
            let Some(amount) = rule.of_key(*key, *modifiers, logo, repeats) else {
                return true;
            };
            held = Some((*key, repeats));
            asked = Some(asked.map_or(amount, |sum| sum.then(amount)));
            false
        });
    });
    if let Some(held) = held.filter(|_| held != before) {
        ctx.data_mut(|d| d.insert_temp(held_key, held));
    }
    asked
}

/// What Enter and Escape ask of WinUI's number box at their release (windows.md E64).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ended {
    /// The typed text is read.
    Read,
    /// The value's text comes back.
    Reverted,
}

/// What a release of Enter or Escape in this pass asks of the focused number box `id`. Both keys
/// are taken, at the press too, where egui's field would let go of the focus.
pub(super) fn ended(ctx: &egui::Context, id: egui::Id) -> Option<Ended> {
    if !ctx.memory(|m| m.has_focus(id)) {
        return None;
    }
    let mut ended = None;
    ctx.input_mut(|i| {
        i.events.retain(|event| {
            let Event::Key {
                key: key @ (Key::Enter | Key::Escape),
                pressed,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            if modifiers.any() {
                return true;
            }
            if !pressed {
                ended = Some(if *key == Key::Enter {
                    Ended::Read
                } else {
                    Ended::Reverted
                });
            }
            false
        });
    });
    ended
}
