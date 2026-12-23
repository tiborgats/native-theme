//! The calendar, a date picker's month view (KDE spec §2.7).

use super::WidgetOrigin;
use crate::color::Color;
use crate::geometry::Edges;
use crate::style::{PartStyle, TextStyle};

/// The raised frame round a box: three lines, drawn inside its outermost
/// [`width`](Self::width) logical pixels, square at the corners.
///
/// From outside in they are `light`, `mid`, `dark` at the left and at the
/// top, and `dark`, `mid`, `light` at the right and at the bottom. Of the
/// outermost line the light part owns the top-right and the bottom-left
/// corner: the top row and the left column are light over their whole length.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct BevelFrame {
    /// The light line's colour.
    pub light: Color,
    /// The colour between the two lines.
    pub mid: Color,
    /// The dark line's colour.
    pub dark: Color,
    /// The width of the light and of the dark line, in logical pixels, above
    /// zero.
    pub line_width: f32,
    /// The width between the two lines, in logical pixels.
    pub mid_width: f32,
}

impl BevelFrame {
    /// A raised frame of these colours and widths.
    #[must_use]
    pub const fn new(
        light: Color,
        mid: Color,
        dark: Color,
        line_width: f32,
        mid_width: f32,
    ) -> Self {
        Self {
            light,
            mid,
            dark,
            line_width,
            mid_width,
        }
    }

    /// The whole frame's width on each side, in logical pixels: both lines
    /// and what lies between them.
    #[must_use]
    pub fn width(&self) -> f32 {
        self.line_width + self.mid_width + self.line_width
    }
}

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
    /// `None` where no source states it. Where the preset derives it from
    /// the body's face, a patch that changes that face takes it away
    /// ([`ResolvedTheme::apply_patch`](crate::ResolvedTheme::apply_patch)).
    pub cell_min_height: Option<f32>,
    /// What a cell is wider than the widest weekday name, in logical pixels;
    /// `None` where no source states it.
    pub cell_extra_width: Option<f32>,
    /// The highlight's place in its cell, in place of `list.highlight`'s
    /// margin: `left` and `top` are its distance from the cell's left and top
    /// edge; its width is the cell's less `left` and `right`, its height the
    /// cell's less `top` and `bottom`, each rounded to whole logical pixels, a
    /// half up. So `right` and `bottom` are its distance from those edges
    /// where the cell's size is whole, and up to half a pixel off elsewhere.
    /// `None` where no source states it: `list.highlight`'s margin from the
    /// cell's edges, nothing rounded.
    pub highlight_margin: Option<Edges>,
    /// The fill behind a day that cannot be chosen, one outside the range
    /// the application allows. The day keeps the text it would have, today's,
    /// a day of rest's and another month's colour included; the fill has the
    /// chosen day's shape, `list.highlight`'s corners at
    /// [`highlight_margin`](Self::highlight_margin), and no line. Neither a
    /// press nor a key chooses such a day. `None` where no source states it:
    /// the toolkit's own look of a day that cannot be chosen.
    pub refused_day_fill: Option<Color>,
    /// The same fill with the pointer on that day, in place of the hovered
    /// day's highlight; `None` where no source states it
    /// ([`refused_day_fill`](Self::refused_day_fill)). Read only where
    /// `refused_day_fill` is stated.
    pub refused_day_hover_fill: Option<Color>,
    /// The box that opens over the year to enter another one: its fill, its
    /// corners and its padding, which counts from the box's edge and so
    /// holds the [`year_bevel`](Self::year_bevel). Read only where
    /// `year_bevel` is stated; elsewhere the box is a menu's panel round the
    /// theme's text field.
    ///
    /// The entry is the text alone, without a frame of its own: the body's
    /// font in the view's text colour, the year selected on opening.
    pub year_popup: PartStyle,
    /// The raised frame in the outermost pixels of
    /// [`year_popup`](Self::year_popup); `None` where no source states it.
    pub year_bevel: Option<BevelFrame>,
    /// The width of the year entry's text, in advances of the body font's
    /// "x"; `None` where no source states it.
    pub year_field_chars: Option<f32>,
    /// Whether the preset derived [`cell_min_height`](Self::cell_min_height)
    /// from the body's face, which a patch that changes the body's face
    /// takes away ([`ResolvedTheme::apply_patch`]).
    ///
    /// [`ResolvedTheme::apply_patch`]: crate::ResolvedTheme::apply_patch
    #[cfg_attr(feature = "serde", serde(skip))]
    pub(crate) cell_height_from_font: bool,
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
            refused_day_fill: None,
            refused_day_hover_fill: None,
            year_popup: PartStyle::default(),
            year_bevel: None,
            year_field_chars: None,
            cell_height_from_font: false,
        }
    }

    /// A calendar that states nothing: no holiday colour, the title and the
    /// year's box empty, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(origin, None, TextStyle::default(), None, None, None)
    }

    /// Whether the calendar is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }
}
