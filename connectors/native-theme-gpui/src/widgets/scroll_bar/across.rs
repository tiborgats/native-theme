//! How wide a bar and its handle are for what the pointer does, how far the
//! handle is from the view's edge, and their way from one to the next.

use std::time::Instant;

use gpui::{Axis, Pixels, px};
use native_theme::{PartStated, PartStyle, ResolvedTheme, WidgetState};

use super::super::frame::Motion;
use super::super::{finite, length};
use super::query;
use crate::Mapped;
use crate::toolkit::base_layer::{UPSTREAM_THUMB_WIDTH, UPSTREAM_TRACK_WIDTH};

/// The width a part is stated across its bar, or its distance there from the
/// view's edge, and the motion it goes there by; at once where that is
/// `None`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Width {
    to: Pixels,
    motion: Option<Motion>,
}

impl Width {
    /// The track's and the handle's widths `r` states for a bar along
    /// `axis`, the track's in the state `track` and the handle's in
    /// `thumb`: their least sizes across it, gpui-base's own where
    /// unstated, each by its part's `transition`, at once where the part
    /// states fades ([`Motion::of_part`]).
    pub(super) fn of(
        r: &ResolvedTheme,
        axis: Axis,
        track: WidgetState,
        thumb: WidgetState,
    ) -> Mapped<[Self; 2]> {
        let s = &r.scrollbar;
        let width = |part: PartStyle, upstream: f32, home: &'static str| -> Mapped<Self> {
            let [width, height] = part.min_size;
            let across = match axis {
                Axis::Vertical => width,
                Axis::Horizontal => height,
            };
            Ok(Self {
                to: finite(length(across.unwrap_or(upstream)), home)?,
                motion: Motion::of_part(&part).flatten(),
            })
        };
        Ok([
            width(
                s.track(query(track, axis)),
                UPSTREAM_TRACK_WIDTH,
                "scrollbar.track.min_size",
            )?,
            width(
                s.thumb(query(thumb, axis)),
                UPSTREAM_THUMB_WIDTH,
                "scrollbar.thumb.min_size",
            )?,
        ])
    }

    /// The widest `r` states the track of a bar along `axis` for what the
    /// pointer does, `view` the state of the view it scrolls.
    pub(super) fn widest(r: &ResolvedTheme, axis: Axis, view: WidgetState) -> Mapped<Pixels> {
        let on_bar = WidgetState::HOVER_WITHIN | WidgetState::HOVER;
        let held = WidgetState::HOVER_WITHIN | WidgetState::PRESSED;
        let mut widest = Pixels::ZERO;
        for pointer in [WidgetState::NONE, on_bar, held, on_bar | held] {
            let [track, _] = Self::of(r, axis, view | pointer, view | pointer)?;
            widest = widest.max(track.to);
        }
        Ok(widest)
    }

    /// How far from its track's side at the view's edge `r` states the handle
    /// of a bar along `axis` in the state `thumb`, its `margin` on that side
    /// (`ScrollbarWidget`): the bottom one of a horizontal bar, of a vertical
    /// one the right one, the left one right to left (`rtl`). It goes there as
    /// the handle goes to its width. `None` where that side is unstated: the
    /// handle is in the middle of the track.
    pub(super) fn from_edge(
        r: &ResolvedTheme,
        axis: Axis,
        thumb: WidgetState,
        rtl: bool,
    ) -> Mapped<Option<Self>> {
        let part = r.scrollbar.thumb(query(thumb, axis));
        let (side, margin) = match axis {
            Axis::Horizontal => (PartStated::MARGIN_BOTTOM, part.margin.bottom),
            Axis::Vertical if rtl => (PartStated::MARGIN_LEFT, part.margin.left),
            Axis::Vertical => (PartStated::MARGIN_RIGHT, part.margin.right),
        };
        if !part.stated.contains(side) {
            return Ok(None);
        }
        Ok(Some(Self {
            to: finite(length(margin), "scrollbar.thumb.margin")?,
            motion: Motion::of_part(&part).flatten(),
        }))
    }

    /// This width, reached at once.
    pub(super) fn at_once(self) -> Self {
        Self {
            motion: None,
            ..self
        }
    }
}

/// A width as it was last asked for; none before the first frame.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Glide(Option<Way>);

/// The way from one width to another, begun at a time over a motion, or
/// already there.
#[derive(Clone, Copy, Debug)]
struct Way {
    from: Pixels,
    to: Pixels,
    begun: Option<(Instant, Motion)>,
}

impl Way {
    /// The width at `now`, and whether it is still on its way.
    fn at(self, now: Instant) -> (Pixels, bool) {
        let Some((since, motion)) = self.begun else {
            return (self.to, false);
        };
        let passed = motion.passed(now.saturating_duration_since(since));
        if passed >= 1. {
            return (self.to, false);
        }
        let (from, to) = (f32::from(self.from), f32::from(self.to));
        let width = from + (to - from) * motion.curve(passed);
        (px(width.max(0.)), true)
    }
}

impl Glide {
    /// The width at `now` on the way to `asked`, from where it stands, and
    /// whether it is still on its way; the first one asked for stands at
    /// once, and so does one asked for without a motion while it is on its
    /// way there ([`Width::at_once`]).
    pub(super) fn sample(&mut self, asked: Width, now: Instant) -> (Pixels, bool) {
        let way = match self.0 {
            Some(way) if way.to == asked.to && asked.motion.is_some() => way,
            Some(way) => Way {
                from: way.at(now).0,
                to: asked.to,
                begun: asked.motion.map(|motion| (now, motion)),
            },
            None => Way {
                from: asked.to,
                to: asked.to,
                begun: None,
            },
        };
        self.0 = Some(way);
        way.at(now)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use native_theme::{
        PartPatch, Preset, ScrollbarRule, Theme, ThemeContext, ThemePatch, Timing, Transition,
    };

    use super::*;

    fn width(to: f32, ms: u32) -> Width {
        Width {
            to: px(to),
            motion: Motion::drawn(Some(Transition {
                duration_ms: ms,
                delay_ms: 0,
                timing: Timing::Linear,
            })),
        }
    }

    /// The first width stands at once; a new one is half way at half its
    /// time and there at its end, and one turned round goes back from where
    /// it stands. Without the way the bar would jump under a theme that
    /// states a motion.
    #[test]
    fn a_width_goes_to_the_next_over_its_motion() {
        let start = Instant::now();
        let after = |ms| start + Duration::from_millis(ms);
        let mut glide = Glide::default();
        assert_eq!(glide.sample(width(11., 200), start), (px(11.), false));
        assert_eq!(glide.sample(width(23., 200), start), (px(11.), true));
        assert_eq!(glide.sample(width(23., 200), after(100)), (px(17.), true));
        assert_eq!(glide.sample(width(11., 200), after(100)), (px(17.), true));
        assert_eq!(glide.sample(width(11., 200), after(200)), (px(14.), true));
        assert_eq!(glide.sample(width(11., 200), after(300)), (px(11.), false));
    }

    /// A groove whose part states fades is at its width at once: where a
    /// theme states them, `transition` is not read. It glided by it.
    #[test]
    fn a_part_that_states_fades_does_not_glide() {
        let glides = |track: PartPatch| {
            let track = track.transition(Some(Transition {
                duration_ms: 200,
                delay_ms: 0,
                timing: Timing::Linear,
            }));
            let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
            r.apply_patch(&ThemePatch::new().scrollbar(ScrollbarRule::new().track(track)));
            let none = WidgetState::NONE;
            Width::of(&r, Axis::Vertical, none, none).map(|[track, _]| track.motion.is_some())
        };
        assert_eq!(glides(PartPatch::new()).ok(), Some(true));
        assert_eq!(glides(PartPatch::new().fades(None)).ok(), Some(false));
    }

    /// Without a stated motion, and with one taken off for less motion, the
    /// new width stands in the next frame.
    #[test]
    fn a_width_without_a_motion_is_there_at_once() {
        let now = Instant::now();
        for asked in [width(24., 0), width(24., 200).at_once()] {
            let mut glide = Glide::default();
            glide.sample(width(11., 0), now);
            assert_eq!(glide.sample(asked, now), (px(24.), false));
        }
    }

    /// A bar that hides on its way to its width at rest stands there at once:
    /// with the way kept a hidden bar would ask for frames to its end.
    #[test]
    fn a_way_ends_where_its_motion_is_taken_off() {
        let now = Instant::now();
        let mut glide = Glide::default();
        glide.sample(width(24., 200), now);
        assert_eq!(glide.sample(width(11., 200), now), (px(24.), true));
        let hidden = width(11., 200).at_once();
        assert_eq!(glide.sample(hidden, now), (px(11.), false));
        assert_eq!(glide.sample(width(11., 200), now), (px(11.), false));
    }
}
