//! The segmented control (spec §5).

use super::{PartRules, TextRules, WidgetOrigin, unstated_part, unstated_text};
use crate::query::StyleQuery;
use crate::style::{PartStyle, TextStyle};

/// A segmented control: its track, the box of its own, its segments, their
/// labels and the lines between them. The current segment is the one
/// queried with `SELECTED`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SegmentedControlWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The width of the line between adjacent segments, in logical pixels.
    pub separator_width: f32,
    /// The opacity of the disabled control; `None` where no source states it.
    /// A part for which the theme states a disabled colour of its own, other
    /// than the enabled one, is drawn in that colour as stated and not faded
    /// again; the opacity fades every other part, those drawn as one group.
    pub disabled_opacity: Option<f32>,
    /// The space between adjacent segments, in logical pixels; negative where
    /// neighbours overlap (-1: they share one line). `None` where no source
    /// states it.
    pub segment_gap: Option<f32>,
    /// Whether a segment is at least as wide as it is high: `Some(true)`, its
    /// width is the larger of its content's with the padding and its own
    /// height, which follows the font and the icon; `Some(false)` or `None`,
    /// the content's width with the padding. `None` where no source states it.
    pub segment_at_least_square: Option<bool>,
    /// Whether segments that do not fit the control's width go on in a
    /// further row (`true`), or stay in one row wider than the room
    /// (`false`); `None` where no source states it (the toolkit's own
    /// layout).
    pub wraps: Option<bool>,
    pub(crate) track: PartRules,
    pub(crate) segment: PartRules,
    pub(crate) label: TextRules,
    pub(crate) separator: PartRules,
    pub(crate) indicator: PartRules,
}

/// The parts of a segmented control for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SegmentedControlParts {
    /// The control's box.
    pub track: PartStyle,
    /// A segment.
    pub segment: PartStyle,
    /// A segment's text.
    pub label: TextStyle,
    /// The line between segments.
    pub separator: PartStyle,
    /// The line along the bottom of a segment.
    pub indicator: PartStyle,
}

impl SegmentedControlWidget {
    /// A segmented control of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        track: PartRules,
        segment: PartRules,
        label: TextRules,
        separator: PartRules,
        separator_width: f32,
        disabled_opacity: Option<f32>,
    ) -> Self {
        Self {
            origin,
            separator_width,
            disabled_opacity,
            segment_gap: None,
            segment_at_least_square: None,
            wraps: None,
            track,
            segment,
            label,
            separator,
            indicator: unstated_part(),
        }
    }

    /// A segmented control that states nothing: every part's base style
    /// empty, no rule, the separator width its type's default, no disabled
    /// opacity.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_text(),
            unstated_part(),
            f32::default(),
            None,
        )
    }

    /// Whether the segmented control is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The track's style for `query`.
    #[must_use]
    pub fn track(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.track.eval(&query.into())
    }

    /// A segment's style for `query`. Its margin is paint alone: the distance
    /// of its drawn box, fill, line and corners, from the sides of the place
    /// the segment takes, which it does not change; nor does it move the
    /// label.
    #[must_use]
    pub fn segment(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.segment.eval(&query.into())
    }

    /// A segment's text style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// The separator's style for `query`: its colour is the `fill`.
    #[must_use]
    pub fn separator(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.separator.eval(&query.into())
    }

    /// The style for `query` of the line along the bottom of a segment, over
    /// the [`segment`](Self::segment)'s fill and asked with its flags, as
    /// [`TabWidget::indicator`](crate::TabWidget::indicator): its colour is
    /// the `fill`, its size the `min_size`, centred across the segment, its
    /// `margin`'s lower side its distance from the segment's bottom edge.
    /// Where it states no width it runs the segment's whole width less the
    /// margin. A segment in a state whose indicator states no fill has none.
    #[must_use]
    pub fn indicator(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.indicator.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> SegmentedControlParts {
        let query = query.into();
        SegmentedControlParts {
            track: self.track.eval(&query),
            segment: self.segment.eval(&query),
            label: self.label.eval(&query),
            separator: self.separator.eval(&query),
            indicator: self.indicator.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `segmented_control.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("segmented_control.track", self.track.dead_rules()),
            ("segmented_control.segment", self.segment.dead_rules()),
            ("segmented_control.label", self.label.dead_rules()),
            ("segmented_control.separator", self.separator.dead_rules()),
            ("segmented_control.indicator", self.indicator.dead_rules()),
        ]
    }
}
