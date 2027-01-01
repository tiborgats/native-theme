//! How a focus's indicator comes and goes (`FocusIndicator::transition`):
//! its colours' alphas along the stated curve, turned round from where they
//! stand. Under a theme that states none nothing is kept, no frame asked for
//! and the indicator there and gone at once.

use iced_core::time::Instant;
use iced_core::{Event, Shell, window};

use super::timeout::Stays;
use super::{Focus, RingLook, UnderlineLook};
use crate::fade::{Crossing, Motion};

/// An indicator's way in or out, as of the last frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Turn {
    crossing: Crossing,
    /// Whether the focus it last showed followed a key, which says which of
    /// two indicators leaves.
    by_key: bool,
    /// The last frame's time.
    now: Instant,
}

/// A focus's indicator: a ring or a line.
pub(crate) trait Indicator: Copy {
    /// Whether it shows for a focus that followed a key alone.
    fn keyboard_only(&self) -> bool;
    /// How long it stays without a key, in ms.
    fn timeout_ms(&self) -> Option<u32>;
    /// How it comes and goes; `None` at once.
    fn motion(&self) -> Option<Motion>;
    /// It with each colour's alpha times `weight`.
    fn at(self, weight: f32) -> Self;
}

impl Indicator for RingLook {
    fn keyboard_only(&self) -> bool {
        self.keyboard_only
    }

    fn timeout_ms(&self) -> Option<u32> {
        self.timeout_ms
    }

    fn motion(&self) -> Option<Motion> {
        self.motion
    }

    fn at(self, weight: f32) -> Self {
        Self {
            color: self.color.scale_alpha(weight),
            inner: (self.inner).map(|(color, width)| (color.scale_alpha(weight), width)),
            ..self
        }
    }
}

impl Indicator for UnderlineLook {
    fn keyboard_only(&self) -> bool {
        self.keyboard_only
    }

    fn timeout_ms(&self) -> Option<u32> {
        self.timeout_ms
    }

    fn motion(&self) -> Option<Motion> {
        self.motion
    }

    fn at(self, weight: f32) -> Self {
        Self {
            color: self.color.scale_alpha(weight),
            ..self
        }
    }
}

impl Focus {
    /// Takes in `event`, which a widget that shows the focus by the
    /// indicators of `stays` hands on once the event has changed the focus:
    /// at a frame they set off in or out where one is newly shown or gone, by
    /// the first transition among them, and the next frame is asked for while
    /// they are on their way.
    pub(crate) fn come_and_go<Message>(
        &mut self,
        event: &Event,
        stays: &[Stays],
        shell: &mut Shell<'_, Message>,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let now = *now;
        let of = |by_key: bool| {
            (stays.iter()).filter_map(move |[pointer, key]| if by_key { *key } else { *pointer })
        };
        if of(false).chain(of(true)).all(|stay| stay.motion.is_none()) {
            self.turn = None;
            return;
        }
        let shown = self.field
            && self.window
            && of(self.by_key).any(|stay| !self.quiet.gone(stay.timeout_ms));
        let turn = self.turn.get_or_insert(Turn {
            crossing: Crossing::settled(shown, now),
            by_key: self.by_key,
            now,
        });
        if shown {
            turn.by_key = self.by_key;
        }
        let motion = of(turn.by_key).find_map(|stay| stay.motion);
        turn.crossing.go(shown, motion, now);
        turn.now = now;
        if turn.crossing.running(now).is_some() {
            shell.request_redraw();
        }
    }

    /// The indicator drawn: none where the field lacks the focus or the
    /// window the OS's; `key` for a focus that followed a key; else
    /// `pointer`, none where it shows for keyboard focus only; and none once
    /// its time without a key has passed ([`super::timeout`]). One that
    /// states how it comes and goes is as far in as the last frame had it,
    /// and there while it leaves.
    pub(super) fn indicated<I: Indicator>(self, pointer: Option<I>, key: Option<I>) -> Option<I> {
        let of = |by_key: bool| {
            if by_key {
                key
            } else {
                pointer.filter(|own| !own.keyboard_only())
            }
        };
        let shown = of(self.by_key)
            .filter(|own| self.field && self.window && !self.quiet.gone(own.timeout_ms()));
        let running = self
            .turn
            .and_then(|turn| turn.crossing.running(turn.now).map(|at| (turn, at)));
        let Some((turn, at)) = running else {
            return shown;
        };
        let own = shown.or_else(|| of(turn.by_key).filter(|own| own.motion().is_some()))?;
        if own.motion().is_none() {
            return Some(own);
        }
        let weight = at.clamp(0.0, 1.0);
        (weight > 0.0).then(|| own.at(weight))
    }
}

#[cfg(test)]
mod tests;
