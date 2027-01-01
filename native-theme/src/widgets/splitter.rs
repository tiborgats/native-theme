//! The splitter, `splitter` (spec §5).

use super::{PartRules, WidgetOrigin, unstated_part};
use crate::query::StyleQuery;
use crate::style::PartStyle;

/// A splitter between two panes.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SplitterWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The handle's width across the split, in logical pixels.
    pub divider_width: f32,
    /// The width across the split of the strip where the pointer takes hold
    /// of the handle, in logical pixels, centred on the handle and laid over
    /// the panes, which it takes no room from; at least
    /// [`divider_width`](Self::divider_width), which holds where this one is
    /// less. `None` where no source states it (the toolkit's own).
    pub grab_width: Option<f32>,
    pub(crate) handle: PartRules,
    pub(crate) grip: PartRules,
}

/// The parts of a splitter for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SplitterParts {
    /// The handle.
    pub handle: PartStyle,
    /// The mark in the middle of the handle.
    pub grip: PartStyle,
}

impl SplitterWidget {
    /// A splitter of this rule set and metric.
    pub(crate) fn new(origin: WidgetOrigin, handle: PartRules, divider_width: f32) -> Self {
        Self {
            origin,
            divider_width,
            grab_width: None,
            handle,
            grip: unstated_part(),
        }
    }

    /// A splitter that states nothing: the handle's base style empty, no
    /// rule, the width its type's default.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(origin, unstated_part(), f32::default())
    }

    /// Whether the splitter is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The handle's style for `query`: its colour is the `fill`.
    #[must_use]
    pub fn handle(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.handle.eval(&query.into())
    }

    /// The style for `query` of the mark in the middle of the handle that
    /// shows where to take hold, asked with the handle's flags and drawn over
    /// it: its colour is the `fill`, its size the `min_size`, the first
    /// across the split and the second along it, whatever the split's
    /// direction. It may be wider than the handle. Where it states no fill,
    /// the handle has none.
    #[must_use]
    pub fn grip(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.grip.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> SplitterParts {
        let query = query.into();
        SplitterParts {
            handle: self.handle.eval(&query),
            grip: self.grip.eval(&query),
        }
    }
}
