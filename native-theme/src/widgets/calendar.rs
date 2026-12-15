//! The calendar, a date picker's month view (KDE spec §2.7).

use super::WidgetOrigin;
use crate::color::Color;
use crate::geometry::Edges;
use crate::style::TextStyle;

/// A date picker's month view: the month and the year above a grid of the
/// weekdays' names and the days. A day is drawn as a list row's label, its
/// highlight as `list.highlight`; this widget holds what differs from them.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CalendarWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The colour of a day of rest: the Sundays of the shown month and the
    /// names of the free weekdays; `None` where the platform draws them as
    /// other days.
    pub holiday: Option<Color>,
    /// The month's and the year's text above the days.
    pub title: TextStyle,
    /// A row's least height, the weekday names' row too, in logical pixels;
    /// `None` where no source states it.
    pub cell_min_height: Option<f32>,
    /// What a cell is wider than the widest weekday name, in logical pixels;
    /// `None` where no source states it.
    pub cell_extra_width: Option<f32>,
    /// The highlight's distance from the cell's edges, in place of
    /// `list.highlight`'s margin; `None` where no source states it.
    pub highlight_margin: Option<Edges>,
}

impl CalendarWidget {
    /// A calendar of this title and these metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        holiday: Option<Color>,
        title: TextStyle,
        cell_min_height: Option<f32>,
        cell_extra_width: Option<f32>,
        highlight_margin: Option<Edges>,
    ) -> Self {
        Self {
            origin,
            holiday,
            title,
            cell_min_height,
            cell_extra_width,
            highlight_margin,
        }
    }

    /// A calendar that states nothing: no holiday colour, the title empty,
    /// no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(origin, None, TextStyle::default(), None, None, None)
    }

    /// Whether the calendar is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }
}
