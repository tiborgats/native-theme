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

/// An on/off switch: its track, its thumb and its label, the box round them
/// and the marks that tell on and off without colour. The on switch is the
/// one queried with `CHECKED`.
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
    /// Whether the track shows on and off glyphs,
    /// [`on_mark`](Self::on_mark) and [`off_mark`](Self::off_mark); `None`
    /// where no source states it.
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
    pub(crate) container: PartRules,
    pub(crate) on_mark: PartRules,
    pub(crate) off_mark: PartRules,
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
    /// The box of the track, the gap and the label together.
    pub container: PartStyle,
    /// The mark that tells on.
    pub on_mark: PartStyle,
    /// The mark that tells off.
    pub off_mark: PartStyle,
}

impl SwitchWidget {
    /// A switch of these rule sets and metrics, its
    /// [`container`](Self::container), [`on_mark`](Self::on_mark),
    /// [`off_mark`](Self::off_mark), [`thumb_inset`](Self::thumb_inset) and
    /// [`slide_fill`](Self::slide_fill) unstated.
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
            container: unstated_part(),
            on_mark: unstated_part(),
            off_mark: unstated_part(),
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

    /// The style for `query` of the box of the whole control: the track, the
    /// gap and the label together. Only its `focus` and its `corners` are
    /// read: where it states a focus, a [`Ring`](crate::FocusKind::Ring) lies
    /// round this box and none round the [`track`](Self::track); where it
    /// states none, the ring is the track's.
    #[must_use]
    pub fn container(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.container.eval(&query.into())
    }

    /// The style for `query` of the mark that tells an on switch without
    /// colour, read only where
    /// [`show_state_glyphs`](Self::show_state_glyphs) is `true`.
    ///
    /// Its `min_size` is the mark's size, its `fill` or its `stroke` its
    /// paint, its `corners` its shape. The side of its `margin` along the
    /// track that is above zero is its distance from that end of the track,
    /// `left` from the track's leading end and `right` from its trailing one,
    /// mirrored with the track from right to left; across the track it is
    /// centred. It is drawn over the track and under the thumb and stays at
    /// its place while the thumb slides. Where the style for a state has
    /// neither a fill nor a stroke the state shows no such mark.
    /// [`disabled_opacity`](Self::disabled_opacity) fades it with the track.
    ///
    /// No source shows the marks of a switch laid out from right to left.
    #[must_use]
    pub fn on_mark(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.on_mark.eval(&query.into())
    }

    /// The style for `query` of the mark that tells an off switch without
    /// colour, placed, drawn and read as [`on_mark`](Self::on_mark) is.
    #[must_use]
    pub fn off_mark(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.off_mark.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> SwitchParts {
        let query = query.into();
        SwitchParts {
            track: self.track.eval(&query),
            thumb: self.thumb.eval(&query),
            label: self.label.eval(&query),
            container: self.container.eval(&query),
            on_mark: self.on_mark.eval(&query),
            off_mark: self.off_mark.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `switch.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("switch.track", self.track.dead_rules()),
            ("switch.thumb", self.thumb.dead_rules()),
            ("switch.label", self.label.dead_rules()),
            ("switch.container", self.container.dead_rules()),
            ("switch.on_mark", self.on_mark.dead_rules()),
            ("switch.off_mark", self.off_mark.dead_rules()),
        ]
    }
}
