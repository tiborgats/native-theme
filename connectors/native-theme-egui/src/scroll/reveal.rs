//! What shows a bar laid over the content, and when it hides again: `scrollbar.reveal` with
//! `timings.scrollbar_auto_hide_ms`. egui shows such a bar while the pointer is over its view or
//! the wheel turns there, and has no wait of its own.

use egui::{Pos2, Rect, Ui};
use native_theme::{ResolvedTheme, ScrollbarReveal, WidgetState};

use super::Bar;

/// What a bar's last pass left.
#[derive(Clone, Copy, Debug)]
struct Seen {
    /// The handle's place along the bar: the view has scrolled where it is another.
    place: f32,
    /// The pointer's place in the window.
    pointer: Option<Pos2>,
    /// When the bar was last shown by an event, in egui's seconds; `None`, never yet.
    since: Option<f64>,
    shown: bool,
}

/// How much of itself `bar` shows in this pass, 0 hidden and 1 whole, `handle` its rectangle and
/// `state` its state; `None` where the theme does not state both what shows it and the time after
/// which it hides, where egui's own opacity stands.
///
/// It comes at a scroll of the view or a press on the bar and, under
/// [`ScrollbarReveal::ScrollOrPointer`], at a move of the pointer in the view, under
/// [`ScrollbarReveal::ScrollOrBar`] at one on the bar's own strip, each of which starts the wait
/// again; under every one a bar that is shown stays while the pointer is on it (gnome-rows.md
/// GN-84.19) or holds it. It comes and goes over the style's `animation_time`.
pub(super) fn share(
    ui: &Ui,
    r: &ResolvedTheme,
    bar: &Bar,
    handle: Rect,
    state: WidgetState,
) -> Option<f32> {
    let reveal = r.scrollbar.reveal?;
    let wait = f64::from(r.timings.scrollbar_auto_hide_ms?) / 1000.0;
    let ctx = ui.ctx();
    let (now, pointer) = ui.input(|i| (i.time, i.pointer.latest_pos()));
    let place = if bar.is_vertical() {
        handle.top() - bar.strip.top()
    } else {
        handle.left() - bar.strip.left()
    };
    let key = bar.id.with("native_theme_reveal");
    let last = ctx.data(|data| data.get_temp::<Seen>(key)).unwrap_or(Seen {
        place,
        pointer,
        since: None,
        shown: false,
    });
    // where a move of the pointer shows the bar
    let reach = match reveal {
        ScrollbarReveal::ScrollOrPointer => {
            let whole = ui.min_rect();
            Some(if bar.is_vertical() {
                Rect::from_x_y_ranges(whole.x_range(), bar.strip.y_range())
            } else {
                Rect::from_x_y_ranges(bar.strip.x_range(), whole.y_range())
            })
        }
        ScrollbarReveal::ScrollOrBar => Some(bar.strip),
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
    Some(ctx.animate_bool_with_time(key.with("share"), shown, ui.style().animation_time))
}
