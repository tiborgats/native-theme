//! What shows a bar that hides while its view rests (`scrollbar.reveal`).

use std::time::{Duration, Instant};

use gpui::{Hitbox, Window};
use gpui_base::ScrollbarMode;
use native_theme::{ResolvedTheme, ScrollbarReveal};

use super::Memory;

/// Where a move of the pointer shows the bar, as a scroll always does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// Nowhere.
    None,
    /// On the bar's own strip.
    Bar,
    /// Anywhere in the view.
    View,
}

/// What the theme states of a bar that hides: where the pointer shows it
/// and how long after the last of what shows it it hides
/// (`timings.scrollbar_auto_hide_ms`), gpui-base's own wait where unstated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Reveal {
    pub(super) place: Place,
    pub(super) wait: Option<Duration>,
    /// gpui-base's mode the connector installs for it; another one is the
    /// application's, which then holds.
    pub(super) mode: ScrollbarMode,
}

impl Reveal {
    /// What `r` states, `None` where it states none, one this crate does not
    /// know, or a bar that does not hide.
    pub(super) fn of(r: &ResolvedTheme) -> Option<Self> {
        let reveal = r.scrollbar.reveal.filter(|_| r.scrollbar.overlay_mode)?;
        let place = match reveal {
            ScrollbarReveal::Scroll => Place::None,
            ScrollbarReveal::ScrollOrBar => Place::Bar,
            ScrollbarReveal::ScrollOrPointer => Place::View,
            _ => return None,
        };
        let wait = r.timings.scrollbar_auto_hide_ms;
        Some(Self {
            place,
            wait: wait.map(|ms| Duration::from_millis(u64::from(ms))),
            mode: crate::mapping::scrollbar_mode(r),
        })
    }
}

/// The place whose pointer shows a laid out bar, and its wait.
#[derive(Clone)]
pub(super) struct Watched {
    pub(super) place: Hitbox,
    pub(super) idle: Duration,
}

impl Watched {
    /// The pointer moved, on the bar now where `on_bar`: in the place, or
    /// off the bar, which it held until now, it starts the wait again.
    /// Whether the bar, its wait over, is to be drawn again.
    pub(super) fn moved(&self, memory: &mut Memory, on_bar: bool, window: &Window) -> bool {
        let left = memory.on_bar && !on_bar;
        if !left && !self.place.is_hovered(window) {
            return false;
        }
        let now = Instant::now();
        let waiting = memory.waits(now, self.idle);
        memory.revealed_at = Some(now);
        !waiting
    }
}
