//! How a focus's indicator comes (`FocusIndicator::transition`) and goes
//! (`FocusIndicator::exit_transition`): its colours' alphas along the stated
//! curve, turned round from where they stand, and by the same share a ring's
//! edges from outside their places (`FocusIndicator::travel`). One that states no way in is
//! there at once, one that states no way out gone at once; under a theme that
//! states neither nothing is kept and no frame asked for.

use iced_core::time::Instant;
use iced_core::{Event, Shell, window};

use super::timeout::{Stay, Stays};
use super::{Focus, RingLook, UnderlineLook};
use crate::fade::{Fade, Motion};

/// An indicator's way in or out, as of the last frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Turn {
    /// How whole it is: 1 in, 0 gone.
    weight: Fade<f32>,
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
    /// How it comes; `None` at once.
    fn motion(&self) -> Option<Motion>;
    /// How it goes; `None` at once.
    fn exit(&self) -> Option<Motion>;
    /// It with each colour's alpha times `weight`, and, a ring that travels
    /// (`FocusIndicator::travel`), as far in as `weight` of its way.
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

    fn exit(&self) -> Option<Motion> {
        self.exit
    }

    fn at(self, weight: f32) -> Self {
        let ring = self.travelled(weight);
        Self {
            color: ring.color.scale_alpha(weight),
            inner: (ring.inner).map(|(color, width)| (color.scale_alpha(weight), width)),
            ..ring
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

    fn exit(&self) -> Option<Motion> {
        self.exit
    }

    fn at(self, weight: f32) -> Self {
        Self {
            color: self.color.scale_alpha(weight),
            ..self
        }
    }
}

/// The one of two indicators a focus shows that followed a key where
/// `by_key`: `key`; else `pointer`, none where it shows for keyboard focus
/// only.
fn for_focus<I: Indicator>(by_key: bool, pointer: Option<I>, key: Option<I>) -> Option<I> {
    if by_key {
        key
    } else {
        pointer.filter(|own| !own.keyboard_only())
    }
}

impl Focus {
    /// Takes in `event`, which a widget that shows the focus by the
    /// indicators of `stays` hands on once the event has changed the focus:
    /// at a frame they set off in where one is newly shown, by the first
    /// transition among them, and out where they are gone, by the first exit
    /// transition among them, and the next frame is asked for while they are
    /// on their way.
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
        if of(false)
            .chain(of(true))
            .all(|stay| stay.motion.is_none() && stay.exit.is_none())
        {
            self.turn = None;
            return;
        }
        let shown = self.field
            && self.window
            && of(self.by_key).any(|stay| !self.quiet.gone(stay.timeout_ms));
        let end = if shown { 1.0 } else { 0.0 };
        let turn = self.turn.get_or_insert(Turn {
            weight: Fade::new(end, now),
            by_key: self.by_key,
            now,
        });
        if shown {
            turn.by_key = self.by_key;
        }
        let way = |stay: Stay| if shown { stay.motion } else { stay.exit };
        let motion = of(turn.by_key).find_map(way);
        turn.weight.go(end, motion, now);
        turn.now = now;
        turn.weight.request_frames(now, shell);
    }

    /// The indicator of the focus as it stands, not one on its way out: none
    /// where the field lacks the focus or the window the OS's; `key` for a
    /// focus that followed a key; else `pointer`, none where it shows for
    /// keyboard focus only; and none once its time without a key has passed
    /// ([`super::timeout`]).
    pub(crate) fn held<I: Indicator>(self, pointer: Option<I>, key: Option<I>) -> Option<I> {
        for_focus(self.by_key, pointer, key)
            .filter(|own| self.field && self.window && !self.quiet.gone(own.timeout_ms()))
    }

    /// The indicator drawn: the one [`Self::held`], as far in as the last
    /// frame had it where it states how it comes; and one that leaves, as far
    /// as the last frame had it where it states how it goes.
    pub(super) fn indicated<I: Indicator>(self, pointer: Option<I>, key: Option<I>) -> Option<I> {
        let shown = self.held(pointer, key);
        let Some(turn) = self.turn.filter(|turn| turn.weight.is_running(turn.now)) else {
            return shown;
        };
        let own = match shown {
            Some(own) if own.motion().is_none() => return Some(own),
            Some(own) => own,
            None => for_focus(turn.by_key, pointer, key).filter(|own| own.exit().is_some())?,
        };
        let weight = turn.weight.look(turn.now).clamp(0.0, 1.0);
        (weight > 0.0).then(|| own.at(weight))
    }
}

#[cfg(test)]
mod tests;
