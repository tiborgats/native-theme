//! What shows a floating bar that hides while its view rests, and when it
//! hides again (`scrollbar.reveal`, `timings.scrollbar_auto_hide_ms`).

use std::time::Duration;

use iced_core::time::Instant;
use iced_core::{Event, Shell, Vector, mouse, window};
use native_theme::{ResolvedTheme, ScrollbarReveal};

use crate::{Mapped, Unmapped};

/// When the bars of a theme that hides them show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reveal {
    /// Whether the pointer moving in the view shows them too.
    pointer: bool,
    /// How long they stay after the last event that shows them.
    wait: Duration,
}

impl Reveal {
    /// `None` where the bars do not float, and where `r` states not both
    /// what shows them and how long: they then show while the pointer is
    /// over the area.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at an event this crate does not know.
    pub(super) fn of(r: &ResolvedTheme) -> Mapped<Option<Self>> {
        let s = &r.scrollbar;
        let (true, Some(reveal), Some(wait)) =
            (s.overlay_mode, s.reveal, r.timings.scrollbar_auto_hide_ms)
        else {
            return Ok(None);
        };
        let pointer = match reveal {
            ScrollbarReveal::Scroll => false,
            ScrollbarReveal::ScrollOrPointer => true,
            _ => return Err(Unmapped("scrollbar.reveal")),
        };
        Ok(Some(Self {
            pointer,
            wait: Duration::from_millis(u64::from(wait)),
        }))
    }
}

/// Whether an area's bars show by a [`Reveal`].
#[derive(Debug, Default)]
pub(super) struct Shown {
    /// An event showed them since the last frame, whose time starts the
    /// wait.
    asked: bool,
    /// The time of the frame the wait started at.
    since: Option<Instant>,
    /// Where the content stood at the last event; `None` before the first.
    offset: Option<Vector>,
}

impl Shown {
    pub(super) fn now(&self) -> bool {
        self.asked || self.since.is_some()
    }

    /// Takes `event`, after which the content stands at `offset`, the
    /// pointer over the area where `over` and a handle held where `held`:
    /// shows the bars, hides them at the end of the wait, and asks for the
    /// frames both need.
    pub(super) fn update<Message>(
        &mut self,
        look: Reveal,
        event: &Event,
        (offset, over, held): (Vector, bool, bool),
        shell: &mut Shell<'_, Message>,
    ) {
        let scrolled = self.offset.is_some_and(|last| last != offset);
        self.offset = Some(offset);
        let moved =
            look.pointer && over && matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. }));
        if scrolled || moved || held {
            self.asked = true;
        }
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            if self.asked {
                shell.request_redraw();
            }
            return;
        };
        if std::mem::take(&mut self.asked) {
            self.since = Some(*now);
        }
        let Some(hides) = self.since.and_then(|since| since.checked_add(look.wait)) else {
            return;
        };
        if *now >= hides {
            self.since = None;
        } else {
            shell.request_redraw_at(hides);
        }
    }
}
