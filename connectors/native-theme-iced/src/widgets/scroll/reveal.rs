//! What shows a floating bar that hides while its view rests, when it
//! hides again, and how it comes and goes (`scrollbar.reveal`,
//! `timings.scrollbar_auto_hide_ms`, `scrollbar.reveal_transition`,
//! `scrollbar.hide_transition`).

use std::time::Duration;

use iced_core::time::Instant;
use iced_core::{Event, Shell, Vector, mouse, window};
use native_theme::{ResolvedTheme, ScrollbarReveal};

use crate::fade::{Fade, Motion, transition_not_drawn};
use crate::{Mapped, Unmapped};

/// Where the pointer shows a hidden bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// Nowhere: a scroll alone does.
    Nowhere,
    /// On the bar's own strip.
    Bar,
    /// Moving anywhere in the view.
    View,
}

/// When the bars of a theme that hides them show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reveal {
    /// Where the pointer shows them too.
    pointer: By,
    /// How long they stay after the last event that shows them.
    wait: Duration,
    /// How their opacity comes as they are shown; `None`: at once.
    comes: Option<Motion>,
    /// How it goes after the wait.
    goes: Option<Motion>,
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
        if !s.overlay_mode {
            return Ok(None);
        }
        let ways = [
            (s.reveal_transition, "scrollbar.reveal_transition"),
            (s.hide_transition, "scrollbar.hide_transition"),
        ];
        let (Some(reveal), Some(wait)) = (s.reveal, r.timings.scrollbar_auto_hide_ms) else {
            for (transition, home) in ways {
                transition_not_drawn(r, transition, home);
            }
            return Ok(None);
        };
        let pointer = match reveal {
            ScrollbarReveal::Scroll => By::Nowhere,
            ScrollbarReveal::ScrollOrBar => By::Bar,
            ScrollbarReveal::ScrollOrPointer => By::View,
            _ => return Err(Unmapped("scrollbar.reveal")),
        };
        let [(comes, comes_home), (goes, goes_home)] = ways;
        let comes = Motion::of(r, comes, comes_home);
        let goes = Motion::as_stated(r, goes, goes_home);
        Ok(Some(Self {
            pointer,
            wait: Duration::from_millis(u64::from(wait)),
            comes,
            goes,
        }))
    }
}

/// Where the content and the pointer are after an event.
#[derive(Clone, Copy, Debug)]
pub(super) struct After {
    /// Where the content stands.
    pub(super) offset: Vector,
    /// Whether the pointer is over the area.
    pub(super) over: bool,
    /// Whether the pointer is on a bar's strip.
    pub(super) on_bar: bool,
    /// Whether a handle is held.
    pub(super) held: bool,
}

/// Whether an area's bars show by a [`Reveal`].
#[derive(Debug, Default)]
pub(super) struct Shown {
    /// An event showed them since the last frame, whose time starts the
    /// wait.
    asked: bool,
    /// The time of the frame the wait started at; while a held handle or
    /// the pointer on a bar keeps them, of one they were last shown at.
    since: Option<Instant>,
    /// Whether a held handle or the pointer on a bar kept them at the last
    /// event: the wait starts once neither does.
    kept: bool,
    /// Where the content stood at the last event; `None` before the first.
    offset: Option<Vector>,
    /// Their opacity, on its way to the whole or to nothing.
    fade: Option<Fade<f32>>,
    /// That opacity at the last frame.
    opacity: f32,
}

impl Shown {
    /// Whether the bars show, one that goes too.
    pub(super) fn now(&self) -> bool {
        self.stays() || self.opacity > 0.0
    }

    /// Whether the bars show and do not go yet.
    fn stays(&self) -> bool {
        self.asked || self.since.is_some()
    }

    /// The bars' opacity at the last frame.
    pub(super) fn opacity(&self) -> f32 {
        self.opacity
    }

    /// Takes `event`, which leaves the content and the pointer as `after`
    /// says: shows the bars, turning those that go round from where they
    /// stand, keeps them while a handle is held or the pointer is on one
    /// that shows, lets them go at the end of the wait, and asks for the
    /// frames these need.
    pub(super) fn update<Message>(
        &mut self,
        look: Reveal,
        event: &Event,
        after: After,
        shell: &mut Shell<'_, Message>,
    ) {
        let scrolled = self.offset.is_some_and(|last| last != after.offset);
        self.offset = Some(after.offset);
        let moved = look.pointer == By::View
            && after.over
            && matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. }));
        let keeps = after.held || (after.on_bar && (look.pointer == By::Bar || self.now()));
        let was_kept = std::mem::replace(&mut self.kept, keeps);
        // What only keeps them asks for no frame: a view at rest is not
        // drawn again while the pointer stays on the bar.
        if scrolled || moved || (keeps && !self.stays()) || (was_kept && !keeps) {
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
        if !keeps && let Some(hides) = self.since.and_then(|since| since.checked_add(look.wait)) {
            if *now >= hides {
                self.since = None;
            } else {
                shell.request_redraw_at(hides);
            }
        }
        let (to, motion) = if self.since.is_some() {
            (1.0, look.comes)
        } else {
            (0.0, look.goes)
        };
        let fade = self.fade.get_or_insert_with(|| Fade::new(0.0, *now));
        fade.go(to, motion, *now);
        fade.request_frames(*now, shell);
        self.opacity = fade.look(*now);
    }
}
