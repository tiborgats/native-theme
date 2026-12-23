//! The busy indicator, `spinner` (spec §5).

use std::sync::Arc;

use super::WidgetOrigin;
use crate::color::Color;
use crate::motion::Transition;

/// What a spinner is drawn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum SpinnerKind {
    /// A turning arc.
    Arc,
    /// The icon theme's busy icon (`IconRole::StatusBusy`), turned.
    Icon,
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
    /// The outer diameter, in logical pixels.
    pub diameter: f32,
    /// The least diameter it is drawn at, in logical pixels.
    pub min_diameter: f32,
    /// The arc's stroke width, in logical pixels.
    pub stroke_width: f32,
    /// The side of the square the spinner stands in, in logical pixels;
    /// `None` where no source states it.
    pub room: Option<f32>,
    /// The sizes an icon spinner's icon is drawn at, ascending, in logical
    /// pixels ([`SpinnerWidget::icon_size`]); `None` where no source states
    /// them.
    pub icon_sizes: Option<Arc<[f32]>>,
    /// The period of one turn, in milliseconds; `None` where no source states
    /// it.
    pub period_ms: Option<u32>,
    /// How the spinner appears when it starts and vanishes when it stops:
    /// its opacity over this transition; `None` where no source states it.
    pub fade: Option<Transition>,
}

impl SpinnerWidget {
    /// A spinner of these metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        color: Color,
        diameter: f32,
        min_diameter: f32,
        stroke_width: f32,
        period_ms: Option<u32>,
    ) -> Self {
        Self {
            origin,
            kind: None,
            color,
            disabled_color: None,
            diameter,
            min_diameter,
            stroke_width,
            room: None,
            icon_sizes: None,
            period_ms,
            fade: None,
        }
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
