//! What shows a bar laid over the content, and when it hides again: `scrollbar.reveal` with
//! `timings.scrollbar_auto_hide_ms`. egui shows such a bar while the pointer is over its view or
//! the wheel turns there, and has no wait of its own.

use egui::{Pos2, Rect, Ui};
use native_theme::{ResolvedTheme, ScrollbarReveal, WidgetState};

use super::Bar;
use super::along::PLACE;
use crate::fades::{Motion, fade};
use crate::style::push_note;
use crate::{Mapped, Note};

/// What a bar's last pass left.
#[derive(Clone, Copy, Debug)]
struct Seen {
    /// How far along what it runs in the handle was when it last moved: the view has scrolled where
    /// it is another.
    place: f32,
    /// The pointer's place in the window.
    pointer: Option<Pos2>,
    /// When the bar was last shown by an event, in egui's seconds; `None`, never yet.
    since: Option<f64>,
    shown: bool,
}

/// How much of itself `bar` shows in this pass, 0 hidden and 1 whole, `view` the rectangle of the
/// view it scrolls, `whole` the bar's own, `place` how far along what it runs in its handle is and
/// `state` its state; `None` where the theme does not state both what shows it and the time after
/// which it hides, where egui's own opacity stands.
///
/// It comes at a scroll of the view or a press on the bar and, under
/// [`ScrollbarReveal::ScrollOrPointer`], at a move of the pointer in the view, under
/// [`ScrollbarReveal::ScrollOrBar`] at one on the bar itself, each of which starts the wait
/// again; under every one a bar that is shown stays while the pointer is on it (gnome-rows.md
/// GN-84.19) or holds it. It comes by `scrollbar.reveal_transition` and goes by `hide_transition`,
/// back from where it stands at an event while it goes; at once where the theme states none
/// ([`ways`]).
pub(super) fn share(
    ui: &Ui,
    r: &ResolvedTheme,
    bar: &Bar,
    (view, whole, place): (Rect, Rect, f32),
    state: WidgetState,
) -> Option<f32> {
    let reveal = r.scrollbar.reveal?;
    let wait = f64::from(r.timings.scrollbar_auto_hide_ms?) / 1000.0;
    let ctx = ui.ctx();
    let (now, pointer) = ui.input(|i| (i.time, i.pointer.latest_pos()));
    let key = bar.id.with("native_theme_reveal");
    let last = ctx.data(|data| data.get_temp::<Seen>(key)).unwrap_or(Seen {
        place,
        pointer,
        since: None,
        shown: false,
    });
    // egui's range and the one it is drawn in give one place, but for the reckoning
    let place = if (place - last.place).abs() < PLACE {
        last.place
    } else {
        place
    };
    // where a move of the pointer shows the bar
    let reach = match reveal {
        ScrollbarReveal::ScrollOrPointer => Some(view.union(whole)),
        ScrollbarReveal::ScrollOrBar => Some(whole),
        _ => None,
    };
    let within = reach.is_some_and(|reach| ui.rect_contains_pointer(reach));
    let moved = within && last.pointer != pointer;
    let came = last.place != place || moved || state.contains(WidgetState::PRESSED);
    let since = if came { Some(now) } else { last.since };
    let left = since
        .map(|since| since + wait - now)
        .filter(|left| *left > 0.0);
    let held = last.shown && state.contains(WidgetState::HOVER_WITHIN);
    let shown = left.is_some() || held;
    ctx.data_mut(|data| {
        let seen = Seen {
            place,
            pointer,
            since,
            shown,
        };
        data.insert_temp(key, seen);
    });
    if let Some(left) = left {
        ctx.request_repaint_after_secs(left as f32);
    }
    let [comes, goes] = ways(r);
    let (whole, way) = if shown { (1.0, comes) } else { (0.0, goes) };
    let motion = way.ok().flatten();
    Some(fade(ctx, key.with("share"), whole, motion).clamp(0.0, 1.0))
}

/// How the theme has a bar that hides come, and go.
fn ways(r: &ResolvedTheme) -> [Mapped<Option<Motion>>; 2] {
    let transition = r.scrollbar.reveal_transition;
    let comes = Motion::of(r, transition, "scrollbar.reveal_transition");
    [comes, goes(r)]
}

/// How it goes: for a user who asked for less motion too, where the theme still states it then
/// (windows-rows.md W-99).
pub(super) fn goes(r: &ResolvedTheme) -> Mapped<Option<Motion>> {
    let transition = r.scrollbar.hide_transition;
    Motion::but_under_none(r, transition, "scrollbar.hide_transition")
}

/// A [`Note::Unmapped`] in `notes` at each of [`ways`] whose timing draws no curve.
pub(crate) fn note_transitions(r: &ResolvedTheme, notes: &mut Vec<Note>) {
    for way in ways(r) {
        if let Err(unmapped) = way {
            push_note(notes, Note::unmapped(unmapped.home()));
        }
    }
}
