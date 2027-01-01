//! The progress bar, `progress_bar` (spec §5).

use std::sync::Arc;
use std::time::Duration;

use super::{PartRules, TextRules, WidgetOrigin, unstated_part, unstated_text};
use crate::color::Color;
use crate::motion::{Timing, within_cycle};
use crate::query::StyleQuery;
use crate::style::{PartStyle, TextStyle};

/// The stripes of an indeterminate progress bar's fill, drawn in the part
/// [`ProgressBarWidget::fill`] gives for a query with
/// [`WidgetState::INDETERMINATE`](crate::query::WidgetState::INDETERMINATE).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct ProgressStripes {
    /// The width of one stripe, in logical pixels, above zero.
    pub width: f32,
    /// The colour of every second stripe; the others are the fill's.
    pub color: Color,
    /// The colour of every second stripe of a disabled bar; the others are
    /// the disabled fill's. `None` where no source states it:
    /// [`color`](Self::color).
    pub disabled_color: Option<Color>,
}

impl ProgressStripes {
    /// Stripes of this width and second colour, the first ones the fill's;
    /// no colour of its own for a disabled bar.
    #[must_use]
    pub fn new(width: f32, color: Color) -> Self {
        Self {
            width,
            color,
            disabled_color: None,
        }
    }
}

/// How a progress bar lays the box of its value's text
/// ([`ProgressBarWidget::label_layout`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ProgressLabelLayout {
    /// Qt's `QProgressBar` under Breeze (kde-more.md K237): the value's text
    /// in the format `%p%` stands in a box beside the groove, as wide as the
    /// wider of the text and "100%", the text centred in it, the box
    /// [`label_gap`](ProgressBarWidget::label_gap) after the groove and
    /// [`label_end_inset`](ProgressBarWidget::label_end_inset) before the
    /// bar's edge (4 and 2: a bar 280 wide has a groove of 240 and the box
    /// at x 244); right to left mirrored, the groove at the end; a bar
    /// without a value keeps the box's room empty; a busy bar and a vertical
    /// one have no box, the groove the whole length.
    ///
    /// The percent is cut to a whole number, never rounded: 335 of 1000
    /// shows 33 %, 999 of 1000 99 %, 5 of 1000 0 % (K761: the text and the
    /// drawing alike, 192 of 192 bars pixel-equal to the floored text's,
    /// light and dark, scales 1 and 2). Not measured: a value below the
    /// minimum, other formats than the percent, and an inverted bar.
    QProgressBar,
    /// GTK 4's `GtkProgressBar` with `show-text`, as libadwaita 1.10 styles
    /// it (gnome-black-box.md GN-44): the value's text stands above the
    /// groove, [`label_gap`](ProgressBarWidget::label_gap) between the two,
    /// and the groove keeps the bar's whole length;
    /// [`label_end_inset`](ProgressBarWidget::label_end_inset) is not read.
    ///
    /// Not measured: where the text stands along the bar, how the percent is
    /// made whole, and a busy and a vertical bar's text.
    GtkProgressBar,
}

/// One segment of a busy bar's fill ([`IndeterminateMotion::Segments`]): it
/// moves one way, once in each cycle, and is out of sight before its start
/// and after its end.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct IndeterminateSegment {
    /// Its length, as a part of the bar's, above zero.
    pub length: f32,
    /// Where its edge nearer the bar's start stands at first, as a part of
    /// the bar's length from that start ([`IndeterminateMotion`]); below 0 or
    /// above 1, outside the bar.
    pub from: f32,
    /// Where that edge stands at last, as [`from`](Self::from).
    pub to: f32,
    /// When it starts, in milliseconds within the cycle,
    /// [`ProgressBarWidget::indeterminate_period_ms`].
    pub start_ms: u32,
    /// When it ends, in milliseconds within the cycle: after its start, not
    /// after the cycle.
    pub end_ms: u32,
    /// The curve of its way between the two.
    pub timing: Timing,
}

impl IndeterminateSegment {
    /// A segment `length` long that goes `from` one place `to` another
    /// between `start_ms` and `end_ms` along `timing`.
    #[must_use]
    pub fn new(
        length: f32,
        from: f32,
        to: f32,
        start_ms: u32,
        end_ms: u32,
        timing: Timing,
    ) -> Self {
        Self {
            length,
            from,
            to,
            start_ms,
            end_ms,
            timing,
        }
    }
}

/// How the fill of a busy bar moves
/// ([`ProgressBarWidget::indeterminate_motion`]), again and again in cycles of
/// [`ProgressBarWidget::indeterminate_period_ms`].
/// [`ProgressBarWidget::indeterminate_spans`] gives what is drawn at a moment.
///
/// Its places run along the bar from its start, the end the fill of a value
/// grows from: the leading edge in the reading direction, as
/// [`ProgressBarWidget::indeterminate_reversed`] speaks of it, so the motion
/// is mirrored from right to left; on a vertical bar the end its fill grows
/// from. Not measured: each was read on a horizontal bar from left to right
/// alone.
#[derive(Clone, Debug, PartialEq)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
pub enum IndeterminateMotion {
    /// One segment goes from the bar's start to its other end in the first
    /// half of the cycle and back in the second, at an even speed: GTK's
    /// pulsing block (gnome-black-box.md GN-84.17), and macOS 15's, which
    /// also shortens and waits at each end (MAC-49.1;
    /// [`ProgressBarWidget::indeterminate_rest_ms`]).
    Slide {
        /// The segment's length, as a part of the bar's, above 0 and at
        /// most 1.
        length: f32,
    },
    /// The fill grows from one end to the whole bar and shrinks into the
    /// other, then the same from that end back, each of the four a quarter of
    /// the cycle, at an even speed; the first growth is from the start. macOS
    /// 26's, which also rests at each end as a dot (MAC-49.1;
    /// [`ProgressBarWidget::indeterminate_rest_ms`]).
    GrowShrink,
    /// These segments, at least one, each in its own time: WinUI's two
    /// (windows.md E69). The groove is drawn only where
    /// [`ProgressBarWidget::track`] states a fill for a query with
    /// [`WidgetState::INDETERMINATE`](crate::query::WidgetState::INDETERMINATE).
    Segments(Arc<[IndeterminateSegment]>),
}

/// How a progress bar draws a fill no longer than its groove is thick
/// ([`ProgressBarWidget::short_fill`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ProgressShortFill {
    /// Breeze's, under Qt (kde-more.md K924: Breeze 6.8.4 on Qt 6.12.1, a
    /// groove 6 thick in bars 6 and 24 high, light and dark, scales 1 and
    /// 2, every pixel of 20 fills from 1 to 20 logical pixels long): a fill
    /// no longer than the groove is thick is the fill as long as the groove
    /// is thick, its corners [`ProgressBarWidget::fill`]'s, cut straight at
    /// its own length, so its start is rounded and its far end a straight
    /// edge, the corner rows filled up to the cut. A longer fill is the
    /// fill of its own length, both ends rounded. From right to left the
    /// same mirrored, the cut at the left.
    BreezeCut,
}

/// A progress bar. The track's height is exact: `track.min_size[1]` equals
/// `max_size[1]` on a horizontal bar.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProgressBarWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The period of the indeterminate animation, in milliseconds, 0 where
    /// the platform's stripes stand still; `None` where no source states it.
    pub indeterminate_period_ms: Option<u32>,
    /// The stripes of the indeterminate bar's fill, drawn in the part
    /// [`fill`](Self::fill) gives for a query with
    /// [`WidgetState::INDETERMINATE`](crate::query::WidgetState::INDETERMINATE),
    /// whose colour is the first stripes'; `None` where no source states
    /// them.
    pub indeterminate_stripes: Option<ProgressStripes>,
    /// Whether a busy bar's stripes move whatever the context's motion
    /// preference is; `None` where no source states it: they stand still
    /// unless the motion is full.
    pub indeterminate_ignores_motion: Option<bool>,
    /// Whether a busy bar's stripes are seen moving against the reading
    /// direction, one period of
    /// [`indeterminate_period_ms`](Self::indeterminate_period_ms) that way:
    /// where the platform moves them once a frame by more than half a
    /// stripe pair, so the eye follows the nearer pair backwards. `None`
    /// where no source states it: in the reading direction.
    pub indeterminate_reversed: Option<bool>,
    /// Between the groove and the box of the value's text
    /// ([`label`](Self::label)), in logical pixels; `None` where no source
    /// states it. Read only where the application shows the text.
    pub label_gap: Option<f32>,
    /// Between the box of the value's text ([`label`](Self::label)) and the
    /// bar's own edge at that end, in logical pixels; `None` where no source
    /// states it. Read only where the application shows the text.
    pub label_end_inset: Option<f32>,
    /// How the bar lays the box of its value's text; `None` where no source
    /// states it (the toolkit's own). A connector lays the box by the stated
    /// rule, with [`label_gap`](Self::label_gap) and
    /// [`label_end_inset`](Self::label_end_inset) its distances, and not
    /// where it is `None`. Read only where the application shows the text.
    pub label_layout: Option<ProgressLabelLayout>,
    /// How a fill no longer than the groove is thick is drawn; `None` where
    /// no source states it (the toolkit's own). A connector draws such a
    /// fill by the stated rule whatever the fill's corners, and not where
    /// it is `None`.
    pub short_fill: Option<ProgressShortFill>,
    /// How the fill of a busy bar moves, whose look is
    /// [`fill`](Self::fill)'s for a query with
    /// [`WidgetState::INDETERMINATE`](crate::query::WidgetState::INDETERMINATE);
    /// [`indeterminate_ignores_motion`](Self::indeterminate_ignores_motion)
    /// says whether it goes on under less motion. `None` where no source
    /// states it: the stripes' motion where
    /// [`indeterminate_stripes`](Self::indeterminate_stripes) are stated, the
    /// toolkit's own elsewhere.
    pub indeterminate_motion: Option<IndeterminateMotion>,
    /// How long the fill of a busy bar rests at each end of the bar, in
    /// milliseconds out of
    /// [`indeterminate_period_ms`](Self::indeterminate_period_ms), the way
    /// between taking the rest of it. Each half of the cycle begins with the
    /// rest, the first at the bar's start. A
    /// [`Slide`](IndeterminateMotion::Slide)'s segment then leaves the bar at
    /// each end until nothing of it is left, as
    /// [`GrowShrink`](IndeterminateMotion::GrowShrink)'s fill does, and what
    /// is seen in the rest is the fill's least length
    /// ([`fill`](Self::fill)). Not read for
    /// [`Segments`](IndeterminateMotion::Segments). `None` where no source
    /// states it: no rest, and a sliding segment stays whole.
    pub indeterminate_rest_ms: Option<u32>,
    pub(crate) track: PartRules,
    pub(crate) fill: PartRules,
    pub(crate) label: TextRules,
}

/// The parts of a progress bar for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProgressBarParts {
    /// The groove.
    pub track: PartStyle,
    /// The filled portion.
    pub fill: PartStyle,
    /// The value's text beside the groove.
    pub label: TextStyle,
}

impl ProgressBarWidget {
    /// A progress bar of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        track: PartRules,
        fill: PartRules,
        indeterminate_period_ms: Option<u32>,
    ) -> Self {
        Self {
            origin,
            indeterminate_period_ms,
            indeterminate_stripes: None,
            indeterminate_ignores_motion: None,
            indeterminate_reversed: None,
            label_gap: None,
            label_end_inset: None,
            label_layout: None,
            short_fill: None,
            indeterminate_motion: None,
            indeterminate_rest_ms: None,
            track,
            fill,
            label: unstated_text(),
        }
    }

    /// A progress bar that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(origin, unstated_part(), unstated_part(), None)
    }

    /// Whether the progress bar is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// What a busy bar draws of its fill `elapsed` after it started, by
    /// [`indeterminate_motion`](Self::indeterminate_motion): the near and the
    /// far edge of each piece, as parts of the bar's length from its start
    /// ([`IndeterminateMotion`]: from right to left the connector mirrors
    /// them), cut to the bar, `0.0..=1.0`, in the segments' order; a piece out
    /// of sight is left out, so the list may be empty. Where
    /// [`indeterminate_rest_ms`](Self::indeterminate_rest_ms) is stated, a
    /// `Slide` and a `GrowShrink` are never out of sight: in the rest the
    /// piece is one without length at that end, `[0.0, 0.0]` or `[1.0, 1.0]`,
    /// drawn at the fill's least length. `None` where the theme
    /// states no `indeterminate_motion` or no
    /// [`indeterminate_period_ms`](Self::indeterminate_period_ms), or one of
    /// no length, where the two rests of a `Slide` or a `GrowShrink` leave
    /// no time for the way, or where the curve of any segment draws none, at every
    /// moment of the cycle alike (a Bézier that is no function of time, a
    /// spring without mass, no steps).
    #[must_use]
    pub fn indeterminate_spans(&self, elapsed: Duration) -> Option<Vec<[f32; 2]>> {
        let motion = self.indeterminate_motion.as_ref()?;
        let period = f64::from(self.indeterminate_period_ms?);
        let at = within_cycle(elapsed, period)?;
        let half = period / 2.0;
        let back = at >= half;
        let in_half = if back { at - half } else { at };
        // How much of its way in this half of the cycle the fill has gone.
        let gone = match self.indeterminate_rest_ms.map(f64::from) {
            None => Some(in_half / half),
            Some(rest) => (rest < half).then(|| ((in_half - rest) / (half - rest)).max(0.0)),
        };
        let rests = self.indeterminate_rest_ms.is_some();
        let mut keeps_empty = false;
        let mut spans = Vec::new();
        match motion {
            IndeterminateMotion::Slide { length } => {
                let length = f64::from(*length);
                let gone = if back { 1.0 - gone? } else { gone? };
                let left = if rests {
                    gone * (1.0 + length) - length
                } else {
                    gone * (1.0 - length)
                };
                spans.push([left, left + length]);
                keeps_empty = rests;
            }
            IndeterminateMotion::GrowShrink => {
                let gone = gone?;
                let [near, far] = if gone < 0.5 {
                    [0.0, 2.0 * gone]
                } else {
                    [2.0 * gone - 1.0, 1.0]
                };
                spans.push(if back {
                    [1.0 - far, 1.0 - near]
                } else {
                    [near, far]
                });
                keeps_empty = rests;
            }
            IndeterminateMotion::Segments(segments) => {
                if segments
                    .iter()
                    .any(|segment| segment.timing.eased(0.0, 0.0).is_none())
                {
                    return None;
                }
                for segment in segments.iter() {
                    let [start, end] = [segment.start_ms, segment.end_ms].map(f64::from);
                    if at < start || at >= end {
                        continue;
                    }
                    let gone = segment
                        .timing
                        .eased((at - start) / (end - start), end - start)?;
                    let [from, to] = [segment.from, segment.to].map(f64::from);
                    let left = from + (to - from) * gone;
                    spans.push([left, left + f64::from(segment.length)]);
                }
            }
        }
        Some(
            spans
                .into_iter()
                .map(|span| span.map(|edge| edge.clamp(0.0, 1.0) as f32))
                .filter(|[left, right]| keeps_empty || left < right)
                .collect(),
        )
    }

    /// The groove's style for `query`.
    #[must_use]
    pub fn track(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.track.eval(&query.into())
    }

    /// The filled portion's style for `query`; the busy bar's, the whole
    /// bar's indeterminate fill, is queried with
    /// [`WidgetState::INDETERMINATE`](crate::query::WidgetState::INDETERMINATE).
    ///
    /// A fill is never drawn shorter than its `min_size[0]`, from the end it
    /// stands at: at the value 0 too, and for a piece of a busy bar's without
    /// length ([`indeterminate_spans`](Self::indeterminate_spans)).
    #[must_use]
    pub fn fill(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.fill.eval(&query.into())
    }

    /// The style for `query` of the text that says the value, "40%", where
    /// the application shows one; [`label_layout`](Self::label_layout) says
    /// where it stands.
    ///
    /// Beside the groove ([`ProgressLabelLayout::QProgressBar`]) the text
    /// stands at a horizontal bar's trailing end, mirrored from
    /// right to left, in a box as wide as the wider of itself and "100%",
    /// centred in it across and centred in the bar's height. The bar stays
    /// as large as without the text: the groove ends
    /// [`label_gap`](Self::label_gap) before the box and the box
    /// [`label_end_inset`](Self::label_end_inset) before the bar's edge. A
    /// busy bar has neither the text nor room for it, and a vertical one has
    /// none. Where no source states a font or a colour, the body text's.
    #[must_use]
    pub fn label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> ProgressBarParts {
        let query = query.into();
        ProgressBarParts {
            track: self.track.eval(&query),
            fill: self.fill.eval(&query),
            label: self.label.eval(&query),
        }
    }
}
