//! The calendar, a date picker's month view (KDE spec §2.7).

use super::{PartRules, TextRules, WidgetOrigin, unstated_part, unstated_text};
use crate::color::Color;
use crate::geometry::Edges;
use crate::motion::{PanelSlide, Transition};
use crate::query::{CalendarDay, CalendarQuery};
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

/// A straight line over a day that cannot be chosen
/// ([`CalendarWidget::refused_day_strike`]), from the top left to the bottom
/// right corner of a square in the middle of the day's box
/// ([`line`](Self::line)): WinUI's (windows.md E147). It is a diagonal, which
/// no decoration of the number's text is, and is laid over the day, its
/// number too.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct DayStrike {
    /// The line's colour, but on today and in a disabled calendar
    /// ([`CalendarWidget::refused_day_strike`]).
    pub color: Color,
    /// The line's width, in logical pixels, above zero.
    pub width: f32,
    /// The square's side, in font sizes of the day's number, above zero.
    pub side_em: f32,
}

impl DayStrike {
    /// A line of this colour and width over a square `side_em` font sizes
    /// wide.
    #[must_use]
    pub const fn new(color: Color, width: f32, side_em: f32) -> Self {
        Self {
            color,
            width,
            side_em,
        }
    }

    /// The line's two ends, in logical pixels from the top left corner of
    /// the day's box of the size `cell`, its number `font_px` large: the near
    /// end on whole pixels, rounded down and never outside the box, the far
    /// one as far from the opposite corner. It is not mirrored from right to
    /// left: the source has no rule of its own there, and how WinUI draws it
    /// was not seen.
    #[must_use]
    pub fn line(&self, cell: [f32; 2], font_px: f32) -> [[f32; 2]; 2] {
        let near = cell.map(|side| {
            let room = (side - self.side_em * font_px) / 2.0;
            room.floor().max(0.0)
        });
        let [x, y] = near;
        let [width, height] = cell;
        [near, [width - x, height - y]]
    }
}

/// How a date table lays its weekday names' row and its rows on device
/// pixels ([`CalendarWidget::table_placement`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DateTablePlacement {
    /// `KDatePicker`'s `KDateTable` under Qt:
    ///
    /// **The rows.** Seven rows of `H / 7` logical pixels, row `r` (0 the
    /// names' row, 1 to 6 the weeks) at the table's `y + r × H / 7`,
    /// fractional where `H` is no multiple of 7, `s` times those on device
    /// pixels; `H` is the table's height hint plus what the window has over
    /// or under its own hint (kde-more.md K484, K485, K487: 264 of 264 runs;
    /// K486: the window's logical height after it is shown); a `KDatePicker`
    /// alone in its window so at sixteen scales from 0.2 to 1 and Noto Sans
    /// 8, 10, 14 and 20 pt, `H = 7 × (h + 6) + round(round(s × Wh) / s) −
    /// Wh`, `Wh` the window's hint, both roundings halves away from zero
    /// (K778: 48 of 48). In a
    /// `KDateComboBox`'s popup `H` is the hint alone, `7 × (h + 6)`, `h` the
    /// font's `QFontMetricsF::height` rounded, at every scale and font read
    /// (K778: 48 of 48).
    ///
    /// **The names' ground and line at scale 1 and above.** At scale `s`
    /// device column `j` is painted where `j + 0.5 <= s × E`, the columns
    /// whose centre lies at or before `s × E`, with `E = x0 + S + c − 0.5`,
    /// `x0` the table's logical left, `c = W / 7` a cell's width in a table
    /// `W` wide, and `S` the last cell's logical x, `c` added six times in
    /// double precision (`f64`, as Qt sums them, K365) from left
    /// to right and `6 × c` from right to left; so the ground and the line
    /// can end one device column short of the table's last. Both
    /// directions, the ground and the line alike
    /// (kde-more.md K269 (1): thirteen tables 284 to 300 wide at `x0` 0 to
    /// 240, at scale 1, light; K334 (1): 77 of 78 readings at scales 1 to
    /// 3, dark at 1 too, the miss K269 (2)'s at 3 left to right, W 284,
    /// where the sum lies a rounding below the tie and KDE paints column
    /// 850; K356: the rule again at 1, 1.25 and 1.5, light, both
    /// directions, and dark right to left at 1.25 and 1.5; K357: at 1.25
    /// and 1.5, light and dark, both directions, the ends on device columns
    /// 353 and 424).
    ///
    /// **The names' cells below scale 1.** The rule above does not give the
    /// end there (K356). Each names' cell is drawn as `drawRect(0, 0, c − 1,
    /// h − 1)` with a pen of 1 and the ground's brush, aliased, under the
    /// transform `(s, 0, 0, s, dx, dy)`, `dx = s × (x0 + X)`, `X` the cell's
    /// logical x (`c` added cell by cell from left to right; from right to
    /// left `6 × c` less `c` once per cell leftward) (K384: 4 060 of 4 060
    /// cells; K385: the commands replayed under their clips, every pixel of
    /// 580 cases), its device columns as
    /// [`RasterRule::QtRaster`](crate::RasterRule::QtRaster)'s aliased
    /// rectangle lays them, ties not exact (K386: 1 227 of 1 273 tie-decided
    /// columns of P18; K387); so the last column is `floor(fma(s, c − 1, s ×
    /// (x0 + S)))` (K383: 885 of 885 readings at 0.9, 0.8, 0.75, 0.7, 0.6
    /// and 0.5, both directions; not verified that every Qt build computes
    /// it with a fused multiply-add), and below 0.5 KDE ends one column
    /// short of that in some cases (K400).
    ///
    /// **The line under the names at 0.4, 0.3 and 0.2.** It lies at `y = H /
    /// 7 − 1` in the cell's frame, on the device row `floor(s × (top + H / 7
    /// − 1))`, an aliased pen of 1 on `floor(s × c)` (K389) with `c` the
    /// line's own place (K425: 9 of 9 recorded places; K424: the rule fits
    /// 68 of 72 readings, and 72 of 72 on the lowest row listed, the 4 others
    /// at 0.2 right to left where the reading column crosses a day name's
    /// glyph). K424 and K425 read the rule at those three scales alone.
    ///
    /// **The table's colours.** The weekday names' row is filled with
    /// `colors.window.background` and its names lettered bold in
    /// `colors.window.foreground`, over a line of 1 logical pixel in
    /// `colors.view.foreground` on the row's last logical row; the days stand
    /// on `colors.view.background`, today lettered bold in
    /// `link.label(VISITED)`'s colour, a day of another month in
    /// `list.item_label(DISABLED)`'s, and the free days' names and days in
    /// [`CalendarWidget::holiday`] (kde-more.md K133, K187: #eff0f1 /
    /// #202326 under bold #232629 / #fcfcfc, the line #232629 / #fcfcfc,
    /// days on #ffffff / #141618, today #9b59b6, other months #aaabac /
    /// #606263, Breeze's Window, View, LinkVisited and disabled text
    /// colours). The weekday names and today are bold, and the line under
    /// the names is a pen of 1 centred 1 above the names' row's foot, from
    /// 22.5 to 23.5 in a row 24 high, so two device pixels thick at 1.25,
    /// 1.5 and 2 (K187, K242 (2)).
    ///
    /// **The picker round the table** (K187, K242, K272, at Noto Sans 10
    /// pt, the same in logical pixels at 1, 1.25, 1.5 and 2): above the
    /// table a row 37 high of six auto-raised tool buttons that take no focus
    /// from a press, from the left the previous year's and the previous
    /// month's arrows (28 × 28, 16 px icons `arrow-left-double` and
    /// `arrow-left`), the month's name (105 × 37) and the year's (55 × 33,
    /// checkable, opening the year's field,
    /// [`CalendarWidget::year_popup`]), the next month's and the next year's
    /// arrows (`arrow-right`, `arrow-right-double`), the names at 1 pt
    /// above the body's size and no icon; 6 between the groups. Where the
    /// icon set holds none of an arrow's icons the button shows nothing, no
    /// picture and no text, and keeps its size, its place and its tool tip
    /// (K994); below the
    /// table a row 32 high, edge to edge: a framed tool button 32 × 32 with
    /// `go-jump-today`, a line field for the typed date and a week's combo
    /// box 91 wide. Right to left the whole picker is mirrored (K235).
    ///
    /// **The week rows** (K926, Monday and Sunday first): the table always
    /// shows six week rows; a month whose first day falls on the first
    /// column starts in the second row, the first holding the previous
    /// month's last week, so a February of 28 days from that column shows
    /// the week before it, its four weeks and the next month's first week.
    ///
    /// A connector draws a date table so only where this placement is
    /// stated. Its fixed numbers are this type's methods.
    KDateTable,
}

impl DateTablePlacement {
    /// The table's rows: the weekday names' row and the week rows
    /// (kde-more.md K133: a grid of 7 x 7 cells; K926: always six week
    /// rows).
    #[must_use]
    pub fn rows(self) -> u8 {
        match self {
            Self::KDateTable => 7,
        }
    }

    /// The space between the navigation row's groups, the arrows and the
    /// month's and the year's buttons, in logical pixels (kde-more.md K187:
    /// 6 between the groups; K242: the same at 1, 1.25, 1.5 and 2).
    #[must_use]
    pub fn group_gap(self) -> f32 {
        match self {
            Self::KDateTable => 6.0,
        }
    }

    /// The weekday names' weight, CSS 100 to 900: Noto Sans Bold
    /// (kde-more.md K995: "Tue", "Thu" and "Sat" match the 700 label by every
    /// measure, the middle rows' coverage 9.706, 11.652 and 7.473 against
    /// 700's 9.784, 11.667 and 7.452 and 600's 6.99, 8.201 and 5.523; K133,
    /// K187: the names bold).
    #[must_use]
    pub fn names_weight(self) -> u16 {
        match self {
            Self::KDateTable => 700,
        }
    }

    /// Today's weight, CSS 100 to 900: Noto Sans Bold (kde-more.md K995:
    /// today's "25" pixel-equal to the 700 label; K133, K187: today bold in
    /// LinkVisited; K326: a Sunday that is today keeps it). The chosen day,
    /// the plain days and another month's are 400 (K995).
    #[must_use]
    pub fn today_weight(self) -> u16 {
        match self {
            Self::KDateTable => 700,
        }
    }

    /// The width of the line under the weekday names, in logical pixels
    /// (kde-more.md K133: a 1 px line in the text colour; K187: a pen of 1).
    #[must_use]
    pub fn names_line_width(self) -> f32 {
        match self {
            Self::KDateTable => 1.0,
        }
    }

    /// How far above the names' row's foot the line's pen is centred, in
    /// logical pixels (kde-more.md K187, K242 (2): a pen of 1 centred on y 23
    /// of a row 24 high, so from 22.5 to 23.5, two device pixels thick at
    /// 1.25, 1.5 and 2).
    #[must_use]
    pub fn names_line_centre(self) -> f32 {
        match self {
            Self::KDateTable => 1.0,
        }
    }

    /// What a cell's text is centred in less the cell, at its right and at
    /// its bottom, in logical pixels: the day numbers and the weekday names
    /// are centred in the cell less this across and down (kde-more.md K187:
    /// centred in the cell less one, 23 high; K242 (3): baseline row
    /// `floor(s × (top + 23 / 2 + (a − d) / 2) + 0.5)`, across centred in
    /// 39.571 of 40.571).
    #[must_use]
    pub fn cell_text_less(self) -> f32 {
        match self {
            Self::KDateTable => 1.0,
        }
    }
}

/// How a date picker and the date field that opens it answer the keyboard
/// and the pointer ([`CalendarWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum CalendarInteraction {
    /// KDE's `KDatePicker` and `KDateComboBox` (kwidgetsaddons 6.33.0, Qt
    /// 6.12.1):
    ///
    /// * **The day table's arrows** (kde-more.md K235): Left is the day
    ///   before and Right the day after, Up and Down a week before and after,
    ///   the same from right to left, where the day after then lies at the
    ///   left; in a date field's popup Left and Right change nothing until
    ///   the table has the focus.
    /// * **The day table's other keys** (K925), with Shift, Ctrl or Alt or
    ///   without: Minus is the day before and Plus the day after, the
    ///   keypad's too, and N today; Return and the keypad's Enter keep the
    ///   date and report it chosen (a click's signals were not measured);
    ///   Page Up, Page Down, Home and End do nothing. The focus stays on the
    ///   table after every key, and no key opens a popup.
    /// * **The month's menu** (K927, K945): a press on the month's name, or
    ///   Space on it, opens a menu of the twelve months without check marks,
    ///   the current month its active item (K946), the menu's left edge at
    ///   the button's, from right to left too, the current month's row
    ///   centred down the button (its top 4 below the button's top, a row 29
    ///   high on a button 37 high), in logical pixels at 2 as at 1. Where
    ///   that would cross the screen's top the menu stands at the screen's
    ///   top, scrolled so that the current month's row keeps that place;
    ///   where it would cross the screen's bottom the menu is moved up to end
    ///   on the screen, and the current month's row is then not at the
    ///   button (K945).
    /// * **The open month's menu** (K947): Up and Down move the active row
    ///   one month, going round from December to January and back; Home and
    ///   Page Up go to January, End and Page Down to December, Tab one row
    ///   down; letters, digits, Left, Right and Space do nothing. Return and
    ///   the keypad's Enter choose the active month, the day of the month
    ///   kept, and close the menu, as a click on a row does; the pointer makes
    ///   the row under it active, none outside the menu. In a menu scrolled at
    ///   the screen's top the active row is scrolled into view. Escape closes
    ///   it, the date unchanged (K927, K947). After every close the focus is
    ///   on the day table.
    /// * **The navigation buttons** are tool buttons a press gives no focus
    ///   (K272, K330); from right to left they keep their pictures and change
    ///   places with their meaning, the left end's two going to the next year
    ///   and month (K235).
    /// * **The focus after a step** (K330): at the release of a press on one
    ///   of the four arrows or on the month's name the focus goes to the day
    ///   table, never to the button; the year's name puts it in the year's
    ///   field, and back where it was when that field closes.
    /// * **The closed date field** (KDE's `KDateComboBox`, K979): Up and Down
    ///   step its date one day on and back, Alt+Up and Alt+Down, Ctrl+Up and
    ///   Ctrl+Down the same, Alt opening no popup, and Shift+Up a day on;
    ///   Page Up and Page Down step a month, Ctrl+Page Up the same; each step
    ///   reports the date chosen. Shift+Down and Ctrl+Page Down were not read. F4 opens the popup. Home,
    ///   End, Left and Right move the text cursor; Return, Enter, Escape and
    ///   Delete at the text's end do nothing; Tab moves the focus out. Space,
    ///   Plus and Minus are typed into the text, Backspace deletes; a date
    ///   typed in the locale's short form is taken while it is typed, and
    ///   Return or Tab keep it. A mouse's notch steps a day, turned up on,
    ///   turned down back.
    KDatePicker,
}

/// A date picker's month view: the month and the year above a grid of the
/// weekdays' names and the days. A day is drawn as a list row's label, its
/// highlight as `list.highlight`; this widget holds what differs from them,
/// the day's own box and text in [`day`](Self::day) and
/// [`day_label`](Self::day_label), each asked with the day's state and its
/// [`CalendarDay`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CalendarWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The colour of a day of rest: the Sundays of the shown month and the
    /// names of the free weekdays; `None` where the platform draws them as
    /// other days.
    pub holiday: Option<Color>,
    /// The month's and the year's text above the days.
    pub title: TextStyle,
    /// The weekdays' names above the days. Each property it does not state is
    /// the day's own text's ([`day_label`](Self::day_label)). Where
    /// [`table_placement`](Self::table_placement) is stated, that placement's
    /// rules for the names hold.
    pub weekday_label: TextStyle,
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
    /// The line over a day that cannot be chosen, beside or in place of
    /// [`refused_day_fill`](Self::refused_day_fill); `None` where no source
    /// states it. On today, and on every such day of a disabled calendar, the
    /// line is not in its own colour but in that of the day's number there,
    /// [`day_label`](Self::day_label)'s in that state (windows.md E147).
    pub refused_day_strike: Option<DayStrike>,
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
    /// How the date table lays its rows, and its weekday names' ground and
    /// the line under it, on device pixels; `None` where no source states it
    /// (the toolkit's own). A connector lays them by its rule where it is
    /// stated, whatever the calendar's colours, and not where it is `None`.
    pub table_placement: Option<DateTablePlacement>,
    /// The panel a date field opens its calendar in: its fill, its line, its
    /// corners, its padding, its shadow and the fade it opens with; it states
    /// nothing where no source states it (the toolkit's own popup). Where it
    /// is stated the popup is a menu's, and it closes as
    /// [`popup_exit_transition`](Self::popup_exit_transition) says.
    pub popup: PartStyle,
    /// How [`popup`](Self::popup) slides to its place as it opens, beside
    /// the fade that part's own transition times; `None` where no source
    /// states it: it does not move.
    pub popup_entrance_slide: Option<PanelSlide>,
    /// How [`popup`](Self::popup) vanishes: its opacity from 1 to 0 over
    /// this transition, at once where that takes no time. `None` where no
    /// source states it: as a menu does, by
    /// [`MenuWidget::exit_transition`](crate::MenuWidget::exit_transition).
    pub popup_exit_transition: Option<Transition>,
    /// Whether the date field's popup holds, below the calendar, a menu's
    /// separator and a menu's rows of dates to choose at once, top to
    /// bottom Next Year, Next Month, Next Week, Tomorrow, Today, Yesterday,
    /// Last Week, Last Month and Last Year (as English names them; each the
    /// locale's own text), each as wide as the calendar where its text fits;
    /// a connector lays and draws them as the menu's rows
    /// ([`MenuWidget`](crate::MenuWidget)'s `item`, `item_label` and
    /// `separator`). Each row's date counts from today, not from the date
    /// shown (Next Month the same day a month from today, Next Week seven
    /// days on); a choice, by a key or a click, sets the field's date at
    /// once, reports it chosen and closes the popup, the focus back on the
    /// field; a date range leaves out the rows whose date falls outside it,
    /// not disabled but absent, the calendar and the separator staying
    /// (kde-more.md K978). `Some(false)`: the popup holds the calendar alone.
    /// `None` where no source states it (the toolkit's own date popup).
    pub popup_date_actions: Option<bool>,
    /// How the calendar and the date field that opens it answer the keyboard
    /// and the pointer: the day table's keys, the focus after each step, the
    /// navigation buttons' focus and the month's menu; `None` where no source
    /// states it (the
    /// toolkit's own). A connector runs the stated model whatever the
    /// calendar's look, and where it is `None` leaves the keys to its
    /// toolkit's own date picker (egui_extras' `DatePickerButton` binds no
    /// key and moves no focus, and closes on Escape or a click elsewhere;
    /// gpui-base's `Calendar` takes the arrows, Home and End to the week's
    /// ends and Page Up and Page Down a month, with Shift a year; iced_aw's
    /// `DatePicker` moves its focus by Tab between the month, the year and
    /// the days, Left and Right stepping each, Up and Down a week on the
    /// days).
    pub interaction: Option<CalendarInteraction>,
    /// The box of a calendar that stands on a page: its fill, its line and
    /// its corners; it states nothing where no source states it (the
    /// toolkit's own). In the panel a date field opens it is not drawn: that
    /// panel's look is [`popup`](Self::popup)'s alone.
    pub container: PartStyle,
    pub(crate) day: PartRules<Option<CalendarDay>>,
    pub(crate) day_label: TextRules<Option<CalendarDay>>,
    /// Whether the preset derived [`cell_min_height`](Self::cell_min_height)
    /// from the body's face, which a patch that changes the body's face
    /// takes away ([`ResolvedTheme::apply_patch`]).
    ///
    /// [`ResolvedTheme::apply_patch`]: crate::ResolvedTheme::apply_patch
    pub(crate) cell_height_from_font: bool,
}

/// The parts of a calendar's day for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CalendarParts {
    /// The day's box.
    pub day: PartStyle,
    /// The day's number.
    pub day_label: TextStyle,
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
            weekday_label: TextStyle::default(),
            cell_min_height,
            cell_extra_width,
            highlight_margin,
            refused_day_fill: None,
            refused_day_hover_fill: None,
            refused_day_strike: None,
            year_popup: PartStyle::default(),
            year_bevel: None,
            year_field_chars: None,
            table_placement: None,
            popup: PartStyle::default(),
            popup_entrance_slide: None,
            popup_exit_transition: None,
            popup_date_actions: None,
            interaction: None,
            container: PartStyle::default(),
            day: unstated_part(),
            day_label: unstated_text(),
            cell_height_from_font: false,
        }
    }

    /// The style for `query` of a day's box, centred in its cell: its size
    /// the `min_size`, its fill, line and corners; a [`Stroke::Complex`]
    /// with one side alone is a line along that edge of the box. Each
    /// property it does not state is `list.highlight`'s at the same state,
    /// its place [`highlight_margin`](Self::highlight_margin)'s; where it
    /// states a size, no margin places the box. That size is the least one:
    /// the box, and its cell with it, is as high and as wide as the day's
    /// number where a larger text needs more. A day that cannot be chosen is
    /// asked with `DISABLED`, and takes this look where
    /// [`refused_day_fill`](Self::refused_day_fill) states none.
    ///
    /// [`Stroke::Complex`]: crate::Stroke::Complex
    #[must_use]
    pub fn day(&self, query: impl Into<CalendarQuery>) -> PartStyle {
        self.day.eval(&query.into())
    }

    /// The style for `query` of a day's number, asked as
    /// [`day`](Self::day) is. Each property it does not state is
    /// `list.item_label`'s at the same state; where
    /// [`table_placement`](Self::table_placement) is stated, today's and
    /// another month's colours are that placement's.
    #[must_use]
    pub fn day_label(&self, query: impl Into<CalendarQuery>) -> TextStyle {
        self.day_label.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<CalendarQuery>) -> CalendarParts {
        let query = query.into();
        CalendarParts {
            day: self.day.eval(&query),
            day_label: self.day_label.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `calendar.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("calendar.day", self.day.dead_rules()),
            ("calendar.day_label", self.day_label.dead_rules()),
        ]
    }

    /// A calendar that states nothing: no holiday colour, the title, the
    /// weekdays' names and the year's box empty, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(origin, None, TextStyle::default(), None, None, None)
    }

    /// Whether the calendar is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }
}
