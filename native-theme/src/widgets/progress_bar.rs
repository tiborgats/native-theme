//! The progress bar, `progress_bar` (spec §5).

use super::{PartRules, WidgetOrigin, unstated_part};
use crate::color::Color;
use crate::query::StyleQuery;
use crate::style::PartStyle;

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
}

impl ProgressStripes {
    /// Stripes of this width and second colour, the first ones the fill's.
    #[must_use]
    pub fn new(width: f32, color: Color) -> Self {
        Self { width, color }
    }
}

/// A progress bar. The track's height is exact: `track.min_size[1]` equals
/// `max_size[1]` on a horizontal bar.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProgressBarWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The period of the indeterminate animation, in milliseconds; `None`
    /// where no source states it.
    pub indeterminate_period_ms: Option<u32>,
    /// The stripes of the indeterminate bar's fill, drawn in the part
    /// [`fill`](Self::fill) gives for a query with
    /// [`WidgetState::INDETERMINATE`](crate::query::WidgetState::INDETERMINATE),
    /// whose colour is the first stripes'; `None` where no source states
    /// them.
    pub indeterminate_stripes: Option<ProgressStripes>,
    pub(crate) track: PartRules,
    pub(crate) fill: PartRules,
}

/// The parts of a progress bar for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProgressBarParts {
    /// The groove.
    pub track: PartStyle,
    /// The filled portion.
    pub fill: PartStyle,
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
            track,
            fill,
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

    /// The groove's style for `query`.
    #[must_use]
    pub fn track(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.track.eval(&query.into())
    }

    /// The filled portion's style for `query`; the busy bar's, the whole
    /// bar's indeterminate fill, is queried with
    /// [`WidgetState::INDETERMINATE`](crate::query::WidgetState::INDETERMINATE).
    #[must_use]
    pub fn fill(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.fill.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> ProgressBarParts {
        let query = query.into();
        ProgressBarParts {
            track: self.track.eval(&query),
            fill: self.fill.eval(&query),
        }
    }
}
