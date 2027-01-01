//! A focus ring that comes and goes over the transitions its theme states
//! (native-theme `FocusIndicator::transition` and `exit_transition`).

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{App, ElementId, Window};

use super::FocusRing;

/// The ring of one control from frame to frame, kept by the window under the
/// control's id.
#[derive(Clone, Default)]
pub(super) struct RingFade(Rc<Cell<Going>>);

/// Where a ring is on its way.
#[derive(Clone, Copy, Default)]
struct Going {
    /// The ring as it was drawn last; `None` once it is gone.
    ring: Option<FocusRing>,
    /// Whether the control shows it.
    shown: bool,
    /// The share of it that was drawn as this way began.
    from: f32,
    /// When that was; `None` where it has arrived.
    since: Option<Instant>,
    /// The share of it drawn last.
    share: f32,
}

impl RingFade {
    /// The one kept under `id`.
    pub(super) fn of(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        window
            .use_keyed_state(id, cx, |_, _| Self::default())
            .read(cx)
            .clone()
    }

    /// [`RingFade::of`], where none is kept yet one that shows its ring and
    /// is on its way since `came`, where given: the control was not drawn
    /// while it was out of its view, and its ring came then.
    pub(super) fn of_since(
        id: impl Into<ElementId>,
        came: Option<Instant>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        window
            .use_keyed_state(id, cx, |_, _| {
                let going = came.map(|came| Going {
                    shown: true,
                    since: Some(came),
                    ..Going::default()
                });
                Self(Rc::new(Cell::new(going.unwrap_or_default())))
            })
            .read(cx)
            .clone()
    }

    /// Ends its way, whole where the control now under its id is `shown` with
    /// a ring, else gone: that control is another than the one it was kept
    /// for.
    pub(super) fn settle(&self, shown: bool) {
        let end = if shown { 1.0 } else { 0.0 };
        self.0.set(Going {
            ring: None,
            shown,
            from: end,
            since: None,
            share: end,
        });
    }

    /// What its control draws in this frame, where it shows `ring`: that one,
    /// its colours and its edges as far as it has come, or, with none to show, the last one
    /// until it has gone. It comes by one motion and goes by another, from
    /// the share of it drawn last where the two meet; where the theme states
    /// none for the one or the other, and both ways under reduced motion, it
    /// is there or gone at once. The next frame is asked for while it is on
    /// its way.
    pub(super) fn drawn(
        &self,
        ring: Option<FocusRing>,
        window: &Window,
        cx: &App,
    ) -> Option<FocusRing> {
        let last = self.0.get();
        let shown = ring.is_some();
        let leaving = || last.ring.map(FocusRing::left);
        let drawn = ring.or_else(leaving)?;
        let [comes, goes] = drawn.motion;
        let (end, motion) = if shown { (1.0, comes) } else { (0.0, goes) };
        let Some(motion) = motion.filter(|_| !cx.reduce_motion()) else {
            self.0.set(Going {
                ring,
                shown,
                from: end,
                since: None,
                share: end,
            });
            return ring;
        };
        let now = cx.background_executor().now();
        let (from, since) = if shown == last.shown {
            (last.from, last.since)
        } else {
            (last.share, Some(now))
        };
        let passed = since.map(|since| motion.passed(now.saturating_duration_since(since)));
        let (since, share) = match passed {
            Some(t) if t < 1.0 => {
                window.request_animation_frame();
                (since, from + (end - from) * motion.curve(t))
            }
            _ => (None, end),
        };
        let drawn = Some(drawn).filter(|_| shown || since.is_some());
        self.0.set(Going {
            ring: drawn,
            shown,
            from,
            since,
            share,
        });
        drawn.map(|ring| ring.at(share))
    }
}

impl FocusRing {
    /// The ring of a control that no longer shows it: a time it stays after
    /// the last key press ends nothing any more.
    fn left(self) -> Self {
        Self {
            stay: self.stay.map(super::ring_stay::Stay::left),
            ..self
        }
    }

    /// `share` of the ring, by its colours and its edges' way in.
    pub(super) fn at(self, share: f32) -> Self {
        let share = share.clamp(0.0, 1.0);
        Self {
            color: self.color.opacity(share),
            inner: self
                .inner
                .map(|(color, width)| (color.opacity(share), width)),
            ..self.moved(share)
        }
    }

    /// The ring with its edges as far outside its place as `share` of their
    /// way in leaves them (native-theme `FocusIndicator::travel`), in its own
    /// colours.
    pub(super) fn moved(self, share: f32) -> Self {
        let left = 1.0 - share.clamp(0.0, 1.0);
        let [outer, inner] = self.travel;
        let [outer_out, inner_out] = self.out;
        Self {
            out: [outer_out + outer * left, inner_out + inner * left],
            ..self
        }
    }
}
