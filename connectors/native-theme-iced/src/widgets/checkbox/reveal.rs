//! How a check box's mark comes as the box is checked,
//! `checkbox.check_reveal` and `checkbox.check_reveal_transition`.

use iced_core::time::Instant;
use native_theme::{MarkReveal, ResolvedTheme, WidgetState};

use super::Control;
use crate::fade::{Fade, Motion};

/// How a mark comes from unchecked to checked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum MarkComes {
    /// Whole at once, as the theme states no reveal.
    AtOnce,
    /// Drawn along its lines at the progress of the indicator's fade and
    /// fading in with it, the partial mark at the end alone (K178).
    WithFade,
    /// Drawn along its lines by a motion of its own, at its whole opacity
    /// from the first frame, the partial mark at once; whole at once where
    /// the motion is none.
    Along(Option<Motion>),
}

impl MarkComes {
    pub(super) fn of(r: &ResolvedTheme, control: Control) -> Self {
        let c = &r.checkbox;
        match (control, c.check_reveal) {
            (Control::Checkbox, Some(MarkReveal::DrawnAlong)) => match c.check_reveal_transition {
                None => Self::WithFade,
                stated => Self::Along(Motion::of(r, stated, "checkbox.check_reveal_transition")),
            },
            _ => Self::AtOnce,
        }
    }
}

/// How far a mark is drawn that comes by a motion of its own
/// ([`MarkComes::Along`]), kept in its widget's tree.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Drawn(Option<Fade<f32>>);

impl Drawn {
    /// The frame at `now` of a check that goes from `from`, its flag at the
    /// frame before, to `to`: whether the mark is still being drawn after
    /// it. It is drawn from unchecked to checked alone.
    pub(super) fn frame(
        &mut self,
        comes: MarkComes,
        (from, to): (WidgetState, WidgetState),
        now: Instant,
    ) -> bool {
        let MarkComes::Along(motion) = comes else {
            self.0 = None;
            return false;
        };
        if to != WidgetState::CHECKED {
            self.0 = None;
        } else if from == WidgetState::NONE {
            let mut drawn = Fade::new(0.0, now);
            drawn.go(1.0, motion, now);
            self.0 = Some(drawn);
        }
        self.0.is_some_and(|drawn| drawn.is_running(now))
    }

    /// The share of its lines drawn at the last frame, `now`, held to 0 to
    /// 1; `None` whole.
    pub(super) fn share(&self, now: Instant) -> Option<f32> {
        (self.0)
            .filter(|drawn| drawn.is_running(now))
            .map(|drawn| drawn.look(now).clamp(0.0, 1.0))
    }
}
