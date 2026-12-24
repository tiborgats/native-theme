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

/// Where a date table's weekday names' ground and the line under it end on
/// device pixels at the table's right
/// ([`CalendarWidget::names_end`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum CalendarNamesEnd {
    /// `KDatePicker`'s `KDateTable` under Qt: at scale `s` of 1 and above,
    /// device column `j` is painted where `j + 0.5 <= s × E`, the columns
    /// whose centre lies at or before `s × E`, with `E = x0 + S + c − 0.5`,
    /// `x0` the table's logical left, `c = W / 7` a cell's width in a table
    /// `W` wide, and `S` the last cell's logical x, `c` added six times in
    /// floating point from left to right and `6 × c` from right to left; so
    /// the ground and the line can end one device column short of the
    /// table's last. Both directions, the ground and the line alike
    /// (kde-more.md K269 (1): thirteen tables 284 to 300 wide at `x0` 0 to
    /// 240, at scale 1, light; K334 (1): 77 of 78 readings at scales 1 to
    /// 3, dark at 1 too, the miss K269 (2)'s at 3 left to right, W 284,
    /// where the sum lies a rounding below the tie and KDE paints column
    /// 850; K356: the rule again at 1, 1.25 and 1.5, light, both
    /// directions, and dark right to left at 1.25 and 1.5; K357: at 1.25
    /// and 1.5, light and dark, both directions, the ends on device columns
    /// 353 and 424).
    ///
    /// Below scale 1 the rule does not give the end (K356): there the last
    /// column is `floor(fma(s, c − 1, s × (x0 + S)))` (K383: 885 of 885
    /// readings at 0.9, 0.8, 0.75, 0.7, 0.6 and 0.5, both directions; not
    /// verified that every Qt build computes it with a fused multiply-add),
    /// and below 0.5 KDE ends one column short of that in some cases
    /// (K400).
    CentreInside,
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
    /// Where the weekday names' ground and the line under it end on device
    /// pixels at the table's right; `None` where no source states it (the
    /// toolkit's own end). A connector ends them by its rule where it is
    /// stated, whatever the calendar's colours, and not where it is `None`.
    pub names_end: Option<CalendarNamesEnd>,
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
            names_end: None,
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
