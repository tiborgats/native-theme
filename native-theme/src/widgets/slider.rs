//! The slider, `slider` (spec §5).

use super::{PartRules, WidgetOrigin, unstated_part};
use crate::query::StyleQuery;
use crate::style::PartStyle;

/// How a slider answers the keyboard and the pointer
/// ([`SliderWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum SliderInteraction {
    /// Qt's `QSlider`, as KDE runs it (Qt 6.12.1, Breeze 6.8.4):
    ///
    /// * **The keys from right to left** (kde-more.md K246): the Right key
    ///   lowers a horizontal slider's value and the Left key raises it; Up,
    ///   Down, Page Up, Page Down, Home and End keep their sense, and a press
    ///   on the groove towards the left end raises the value.
    /// * **A held thumb** keeps its hovered look until the release, wherever
    ///   the pointer is (K206).
    ///
    /// Not measured: the keys' steps from left to right, the wheel and
    /// Ctrl with it, whether a press gives the focus, and whether a press on
    /// the groove jumps to it or moves a page.
    QSlider,
}

/// A slider. The track's thickness is exact: `track.min_size` equals
/// `max_size` across the slider's axis; the thumb's size likewise on
/// `thumb`.
///
/// A horizontal slider follows
/// [`ThemeContext::direction`](crate::ThemeContext::direction): from right to
/// left its least value is at the right and the filled portion runs from the
/// right end to the thumb (measured on KDE, kde-more.md K246). Its keys
/// there are [`interaction`](Self::interaction)'s.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SliderWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// A tick mark's length, in logical pixels.
    pub tick_length: f32,
    /// The length of the tick marks above a horizontal track (left of a
    /// vertical one) where the slider has none on the other side, in
    /// logical pixels; the slider is as large as with the same marks below
    /// (right of) it. `None` where no source states it: `tick_length`.
    pub tick_length_above_only: Option<f32>,
    /// The opacity of the whole disabled slider drawn as one group; `None`
    /// where no source states it.
    pub disabled_opacity: Option<f32>,
    /// How the slider answers the keyboard and the pointer: its keys, its
    /// wheel, the focus a press gives and a held thumb's look; `None` where
    /// no source states it (the toolkit's own). A connector runs the stated
    /// model whatever the slider's look, and where it is `None` leaves them
    /// to its toolkit's own slider (iced's `slider` steps by Up and Down
    /// only while the pointer is over it, steps by Ctrl and the wheel and
    /// sets the default by Command and a press).
    pub interaction: Option<SliderInteraction>,
    pub(crate) track: PartRules,
    pub(crate) active_track: PartRules,
    pub(crate) thumb: PartRules,
    pub(crate) tick: PartRules,
}

/// The parts of a slider for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SliderParts {
    /// The whole track.
    pub track: PartStyle,
    /// The track's filled portion, up to the thumb.
    pub active_track: PartStyle,
    /// The handle.
    pub thumb: PartStyle,
    /// A tick mark.
    pub tick: PartStyle,
}

impl SliderWidget {
    /// A slider of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        track: PartRules,
        active_track: PartRules,
        thumb: PartRules,
        tick: PartRules,
        tick_length: f32,
        disabled_opacity: Option<f32>,
    ) -> Self {
        Self {
            origin,
            tick_length,
            tick_length_above_only: None,
            disabled_opacity,
            interaction: None,
            track,
            active_track,
            thumb,
            tick,
        }
    }

    /// A slider that states nothing: every part's base style empty, no rule,
    /// the tick length its type's default, no disabled opacity.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_part(),
            unstated_part(),
            f32::default(),
            None,
        )
    }

    /// Whether the slider is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The track's style for `query`.
    #[must_use]
    pub fn track(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.track.eval(&query.into())
    }

    /// The filled portion's style for `query`.
    #[must_use]
    pub fn active_track(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.active_track.eval(&query.into())
    }

    /// The handle's style for `query`.
    #[must_use]
    pub fn thumb(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.thumb.eval(&query.into())
    }

    /// A tick mark's style for `query`: its colour is the `fill`.
    #[must_use]
    pub fn tick(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.tick.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> SliderParts {
        let query = query.into();
        SliderParts {
            track: self.track.eval(&query),
            active_track: self.active_track.eval(&query),
            thumb: self.thumb.eval(&query),
            tick: self.tick.eval(&query),
        }
    }
}
