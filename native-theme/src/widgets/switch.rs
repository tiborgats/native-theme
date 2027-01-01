//! The switch (spec §5).

use super::{PartRules, TextRules, WidgetOrigin, unstated_part, unstated_text};
use crate::layout::LabelSide;
use crate::query::StyleQuery;
use crate::style::{PartStyle, TextStyle};

/// How a switch's track is filled while its thumb slides
/// ([`SwitchWidget::slide_fill`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum SlideFill {
    /// KDE's `SwitchIndicator` (qqc2-desktop-style 6.33.0; kde-more.md K190):
    /// the thumb's transition moves the thumb and nothing else; while it
    /// slides the track is filled as the unchecked track, with the checked
    /// track's fill from the track's leading end to the thumb's far edge, so
    /// the checked fill neither fades nor jumps; the track's and the thumb's
    /// lines change at once. Right to left mirrored, the leading end at the
    /// right (K337).
    BreezeTrack,
}

/// An on/off switch: its track, its thumb and its label. The on switch is
/// the one queried with `CHECKED`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SwitchWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// Which side of the track the label sits at; `None` where no source
    /// states it.
    pub label_side: Option<LabelSide>,
    /// The space between the switch and its label, in logical pixels, of a
    /// switch no wider than its content; `None` where no source states it.
    pub label_gap: Option<f32>,
    /// Whether a switch laid out wider than its content puts the width left
    /// over between its label and its track (`true`: the two at the ends of
    /// the width, `label_gap` the least space between them) or keeps them
    /// together at `label_gap` (`false`); `None` where no source states it.
    pub label_gap_stretches: Option<bool>,
    /// Whether the track shows on and off glyphs; `None` where no source
    /// states it.
    pub show_state_glyphs: Option<bool>,
    /// The opacity of the disabled switch; `None` where no source states it.
    /// A part for which the theme states a disabled colour of its own, other
    /// than the enabled one, is drawn in that colour as stated and not faded
    /// again; the opacity fades every other part, those drawn as one group.
    pub disabled_opacity: Option<f32>,
    /// The thumb's distance from the track's end it stands at, off at the
    /// leading end and on at the trailing one, in logical pixels, along the
    /// track: 0 where the thumb is flush with the ends; `None` where no
    /// source states it (the toolkit's own place).
    pub thumb_inset: Option<f32>,
    /// How the track is filled while the thumb slides; `None` where no
    /// source states it (the toolkit's own). A connector fills the track by
    /// the stated rule whatever the track's look and the thumb's transition,
    /// and not where it is `None`.
    pub slide_fill: Option<SlideFill>,
    pub(crate) track: PartRules,
    pub(crate) thumb: PartRules,
    pub(crate) label: TextRules,
}

/// The parts of a switch for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SwitchParts {
    /// The track.
    pub track: PartStyle,
    /// The thumb.
    pub thumb: PartStyle,
    /// The label.
    pub label: TextStyle,
}

impl SwitchWidget {
    /// A switch of these rule sets and metrics.
    #[allow(
        clippy::too_many_arguments,
        reason = "one rule set per part of spec §5's table, and its metrics"
    )]
    pub(crate) fn new(
        origin: WidgetOrigin,
        track: PartRules,
        thumb: PartRules,
        label: TextRules,
        label_side: Option<LabelSide>,
        label_gap: Option<f32>,
        label_gap_stretches: Option<bool>,
        show_state_glyphs: Option<bool>,
        disabled_opacity: Option<f32>,
    ) -> Self {
        Self {
            origin,
            label_side,
            label_gap,
            label_gap_stretches,
            show_state_glyphs,
            disabled_opacity,
            thumb_inset: None,
            slide_fill: None,
            track,
            thumb,
            label,
        }
    }

    /// A switch that states nothing: every part's base style empty, no rule,
    /// no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_text(),
            None,
            None,
            None,
            None,
            None,
        )
    }

    /// Whether the switch is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The track's style for `query`.
    #[must_use]
    pub fn track(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.track.eval(&query.into())
    }

    /// The thumb's style for `query`.
    #[must_use]
    pub fn thumb(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.thumb.eval(&query.into())
    }

    /// The label's style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> SwitchParts {
        let query = query.into();
        SwitchParts {
            track: self.track.eval(&query),
            thumb: self.thumb.eval(&query),
            label: self.label.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `switch.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("switch.track", self.track.dead_rules()),
            ("switch.thumb", self.thumb.dead_rules()),
            ("switch.label", self.label.dead_rules()),
        ]
    }
}
