//! The busy indicator, `spinner` (spec §5).

use std::sync::Arc;
use std::time::Duration;

use super::WidgetOrigin;
use crate::color::Color;
use crate::motion::{Transition, within_cycle};
use crate::query::ControlSize;

/// What a spinner is drawn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum SpinnerKind {
    /// A turning arc; its length is [`SpinnerWidget::arc_motion`]'s.
    Arc,
    /// The icon theme's busy icon (`IconRole::StatusBusy`), turned.
    Icon,
    /// A turning wheel of spokes, [`SpinnerWidget::spokes`].
    Spokes,
}

/// The wheel of a [`SpinnerKind::Spokes`] spinner: straight spokes of one
/// size, evenly apart round its middle, each from the outer edge inward, both
/// its ends round (half a circle of its width, within its length; fits.md
/// M17).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct SpinnerSpokes {
    /// A spoke's length, as a part of the spinner's diameter: above zero, at
    /// most one half.
    pub length: f32,
    /// A spoke's width, as a part of the spinner's diameter: above zero, at
    /// most 1.
    pub width: f32,
    /// How many spokes there are, at least one, and the opacity each draws
    /// [`SpinnerWidget::color`] at: the first at the top as the spinner
    /// starts, each next one further against the turning direction
    /// (counter-clockwise).
    pub opacities: Arc<[f32]>,
}

impl SpinnerSpokes {
    /// A wheel of one spoke for each of `opacities`.
    #[must_use]
    pub fn new(length: f32, width: f32, opacities: impl Into<Arc<[f32]>>) -> Self {
        Self {
            length,
            width,
            opacities: opacities.into(),
        }
    }
}

/// The diameters of a spinner in the control sizes other than
/// [`ControlSize::Regular`], whose is [`SpinnerWidget::diameter`], in logical
/// pixels ([`SpinnerWidget::diameter_at`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct SpinnerDiameters {
    /// At [`ControlSize::Mini`].
    pub mini: f32,
    /// At [`ControlSize::Small`].
    pub small: f32,
    /// At [`ControlSize::Large`].
    pub large: f32,
    /// At [`ControlSize::ExtraLarge`]; `None` where no source states it: the
    /// regular one's.
    #[cfg_attr(feature = "serde", serde(default))]
    pub extra_large: Option<f32>,
}

impl SpinnerDiameters {
    /// These diameters, the extra large one unstated.
    #[must_use]
    pub fn new(mini: f32, small: f32, large: f32) -> Self {
        Self {
            mini,
            small,
            large,
            extra_large: None,
        }
    }
}

/// The point of a growing and shrinking arc that turns evenly
/// ([`ArcMotion::turns`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: a motion names its own, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ArcTurns {
    /// Its trailing end: libadwaita's `AdwSpinner` (gnome-black-box.md
    /// GN-84.15).
    TrailingEnd,
    /// Its middle: WinUI's `ProgressRing`, whose trailing end turns 450
    /// degrees while the arc grows by 180 and 630 while it shrinks by 180
    /// (windows.md E71).
    Middle,
}

/// How the arc of a [`SpinnerKind::Arc`] spinner grows and shrinks while it
/// turns ([`SpinnerWidget::arc_motion`]): from its least length to its
/// greatest in [`grow_ms`](Self::grow_ms), back in
/// [`shrink_ms`](Self::shrink_ms), then at its least length for
/// [`rest_ms`](Self::rest_ms), and again; evenly within each. The line's ends
/// are round: half a circle of its width beyond each of the two angles
/// (gnome-rows.md GN-84.15, windows.md E72).
/// [`SpinnerWidget::arc_ends`] gives the arc at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct ArcMotion {
    /// The arc's least length, in degrees, `0.0..=360.0`.
    pub min_degrees: f32,
    /// Its greatest length, in degrees, `0.0..=360.0`, not below the least.
    pub max_degrees: f32,
    /// How long it grows, in milliseconds.
    pub grow_ms: u32,
    /// How long it shrinks, in milliseconds.
    pub shrink_ms: u32,
    /// How long it stays at its least length, in milliseconds; the three
    /// together are above zero.
    pub rest_ms: u32,
    /// Which of its points turns evenly, once round in
    /// [`SpinnerWidget::period_ms`]; where the two ends stand follows from
    /// the length.
    pub turns: ArcTurns,
}

impl ArcMotion {
    /// An arc from `min_degrees` to `max_degrees` long that grows, shrinks and
    /// rests in these times, `turns` its point that turns evenly.
    #[must_use]
    pub fn new(
        min_degrees: f32,
        max_degrees: f32,
        grow_ms: u32,
        shrink_ms: u32,
        rest_ms: u32,
        turns: ArcTurns,
    ) -> Self {
        Self {
            min_degrees,
            max_degrees,
            grow_ms,
            shrink_ms,
            rest_ms,
            turns,
        }
    }

    /// The arc's length `elapsed` after the start, in degrees; `None` where
    /// its times are all zero.
    fn length(&self, elapsed: Duration) -> Option<f64> {
        let [grow, shrink] = [self.grow_ms, self.shrink_ms].map(f64::from);
        let cycle = self
            .grow_ms
            .saturating_add(self.shrink_ms)
            .saturating_add(self.rest_ms);
        let at = within_cycle(elapsed, f64::from(cycle))?;
        let [least, greatest] = [self.min_degrees, self.max_degrees].map(f64::from);
        let grown = if at < grow {
            at / grow
        } else if at < grow + shrink {
            1.0 - (at - grow) / shrink
        } else {
            0.0
        };
        Some(least + (greatest - least) * grown)
    }
}

/// A spinner, the indeterminate busy indicator.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SpinnerWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// What it is drawn as; `None` where no source states it.
    pub kind: Option<SpinnerKind>,
    /// The arc's colour.
    pub color: Color,
    /// The colour a disabled spinner is drawn in, its opacity in the alpha;
    /// `None` where no source states it.
    pub disabled_color: Option<Color>,
    /// The outer diameter, in logical pixels; where
    /// [`diameters`](Self::diameters) are stated, at [`ControlSize::Regular`].
    pub diameter: f32,
    /// The outer diameters in the other control sizes, AppKit's
    /// (macos-rows.md MAC-63.1); `None` where the platform's spinner has no
    /// control sizes or no source states them.
    pub diameters: Option<SpinnerDiameters>,
    /// The least diameter it is drawn at, in logical pixels.
    pub min_diameter: f32,
    /// The greatest diameter it is drawn at, in logical pixels: in a larger
    /// place it stands centred at this size. `None` where no source states
    /// it.
    pub max_diameter: Option<f32>,
    /// The arc's stroke width at [`diameter`](Self::diameter), in logical
    /// pixels; at another size [`stroke_at`](Self::stroke_at) gives it.
    pub stroke_width: f32,
    /// Whether the arc's stroke grows and shrinks with the diameter it is
    /// drawn at; `Some(false)`, and `None` where no source states it: it is
    /// [`stroke_width`](Self::stroke_width) at every size.
    pub stroke_scales: Option<bool>,
    /// The side of the square the spinner stands in, in logical pixels;
    /// `None` where no source states it.
    pub room: Option<f32>,
    /// The sizes an icon spinner's icon is drawn at, ascending, in logical
    /// pixels ([`SpinnerWidget::icon_size`]); `None` where no source states
    /// them.
    pub icon_sizes: Option<Arc<[f32]>>,
    /// The period of one turn, in milliseconds, above zero; not always a whole
    /// number (WinUI's ring turns in 2000 / 3 ms, windows.md E71). `None`
    /// where no source states it.
    pub period_ms: Option<f32>,
    /// How the spinner appears when it starts and vanishes when it stops:
    /// its opacity over this transition; `None` where no source states it.
    pub fade: Option<Transition>,
    /// The colour of the full ring under the arc, as wide as the arc
    /// ([`stroke_width`](Self::stroke_width)); `None` where no source states
    /// one: no ring.
    pub ring_color: Option<Color>,
    /// The wheel of a [`SpinnerKind::Spokes`] spinner; `None` where no source
    /// states it.
    pub spokes: Option<SpinnerSpokes>,
    /// How the arc grows and shrinks while it turns; `None` where no source
    /// states it: the arc's length is the toolkit's own.
    pub arc_motion: Option<ArcMotion>,
    /// Whether the spinner goes on turning whatever the context's motion
    /// preference is; `None` where no source states it: it stands still
    /// unless the motion is full.
    pub ignores_motion: Option<bool>,
}

impl SpinnerWidget {
    /// A spinner of these metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        color: Color,
        diameter: f32,
        min_diameter: f32,
        stroke_width: f32,
        period_ms: Option<f32>,
    ) -> Self {
        Self {
            origin,
            kind: None,
            color,
            disabled_color: None,
            diameter,
            diameters: None,
            min_diameter,
            max_diameter: None,
            stroke_width,
            stroke_scales: None,
            room: None,
            icon_sizes: None,
            period_ms,
            fade: None,
            ring_color: None,
            spokes: None,
            arc_motion: None,
            ignores_motion: None,
        }
    }

    /// The outer diameter in the control size `size`, in logical pixels:
    /// [`diameter`](Self::diameter) at [`ControlSize::Regular`], else that of
    /// [`diameters`](Self::diameters); `None` where the theme states none for
    /// another size: the toolkit's own ladder holds.
    #[must_use]
    pub fn diameter_at(&self, size: ControlSize) -> Option<f32> {
        match size {
            ControlSize::Regular => Some(self.diameter),
            ControlSize::Mini => self.diameters.map(|sizes| sizes.mini),
            ControlSize::Small => self.diameters.map(|sizes| sizes.small),
            ControlSize::Large => self.diameters.map(|sizes| sizes.large),
            ControlSize::ExtraLarge => self
                .diameters
                .map(|sizes| sizes.extra_large.unwrap_or(self.diameter)),
        }
    }

    /// The arc's stroke width, in logical pixels, for an arc drawn
    /// `diameter` across: [`stroke_width`](Self::stroke_width)'s part of
    /// [`Self::diameter`] where [`stroke_scales`](Self::stroke_scales) says
    /// so and that diameter is above zero, `stroke_width` itself elsewhere.
    #[must_use]
    pub fn stroke_at(&self, diameter: f32) -> f32 {
        if self.stroke_scales == Some(true) && self.diameter > 0.0 {
            self.stroke_width * diameter / self.diameter
        } else {
            self.stroke_width
        }
    }

    /// Where the turning arc's trailing and leading end stand `elapsed` after
    /// the spinner started, in degrees clockwise from the top: the trailing
    /// one from 0 to 360, the leading one the arc's length after it, so past
    /// 360 where the arc crosses the top. The line's round ends reach beyond
    /// both angles, which leave them out. It starts with the point
    /// [`ArcMotion::turns`] names at the top and the arc at its least length.
    /// `None` where the theme states no [`arc_motion`](Self::arc_motion) or
    /// no [`period_ms`](Self::period_ms), or one of no length.
    #[must_use]
    pub fn arc_ends(&self, elapsed: Duration) -> Option<[f32; 2]> {
        let motion = self.arc_motion?;
        let period = f64::from(self.period_ms?);
        let turned = within_cycle(elapsed, period)? / period * 360.0;
        let length = motion.length(elapsed)?;
        let trailing = match motion.turns {
            ArcTurns::TrailingEnd => turned,
            ArcTurns::Middle => (turned - length / 2.0).rem_euclid(360.0),
        };
        // Just under 360 may round to it.
        let trailing = (trailing as f32).rem_euclid(360.0);
        Some([trailing, trailing + length as f32])
    }

    /// A spinner that states nothing: the colour and sizes their types'
    /// defaults, no kind, no room, no period.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            Color::default(),
            f32::default(),
            f32::default(),
            f32::default(),
            None,
        )
    }

    /// Whether the spinner is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The size an icon spinner of the side `size` draws its icon at,
    /// centred: the largest of `icon_sizes` not above `size`, where `size`
    /// is at least the first of them and below the last; `size` itself
    /// otherwise, and where `icon_sizes` is `None` or empty.
    #[must_use]
    pub fn icon_size(&self, size: f32) -> f32 {
        let Some(sizes) = self.icon_sizes.as_deref() else {
            return size;
        };
        match (sizes.first(), sizes.last()) {
            (Some(&first), Some(&last)) if size >= first && size < last => sizes
                .iter()
                .copied()
                .filter(|&step| step <= size)
                .fold(first, f32::max),
            _ => size,
        }
    }
}
