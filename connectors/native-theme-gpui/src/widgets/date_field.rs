//! `DateField`: a date in a drop-down's trigger and, open, a calendar put
//! together from `calendar` and the parts the theme has for a list, a tool
//! button, a field and a menu (0.8.3 spec, the gpui part, G12, 2990;
//! kde-more.md K133, K187).

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, AppContext as _, Bounds, Context, ElementId, Entity, EventEmitter, FocusHandle, Focusable,
    FontWeight, Hsla, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::{
    CalendarState, DeferredPopover, FocusTrapElement as _, GlobalState, LayoutDirection,
    LogicalStyledExt as _, Matcher, Placement,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::searchable_list::{SearchableListItem, SearchableVec};
use gpui_component::{
    ActiveTheme as _, ElementExt as _, IconName, Size, StyleSized as _, StyledExt as _,
};
use jiff::civil::{Date, Weekday};
use jiff::{Span, ZonedDateTime};
use native_theme::{
    ButtonQuery, CalendarDay, DayStrike, ListQuery, Paint, PartStated, PartStyle, ResolvedTheme,
    WidgetState,
};

use super::button::{BUTTON_HEIGHT, roomless};
use super::drop_down::{Trigger, dressed};
use super::frame::{
    FramePointer, device_scale, or_rounded, pointer_area, round_half_toward_zero, snapped,
};
use super::list_row::margin_of;
use super::menu::{ButtonMenu, ButtonState, MenuItem};
use super::named_icon::{ByName, Named, icon_size, named_icon, on_a_button};
use super::popup::{CalendarPanel, Close, Panel, PanelOrigin, Popup};
use super::{
    Button, ButtonIcon, DropDown, DropDownLook, DropDownState, FrameParts, LabelFont, Mark,
    PartFrame, TextField, ThemeSource, focus_seen, laid_over,
};
use crate::{Mapped, Unmapped};

mod actions;
mod day_look;
mod low;
mod strike;
use day_look::{DayLook, DayLooks};

/// The group a day names itself by, whose pointer its number follows.
const DAY_GROUP: &str = "native-calendar-day";

/// gpui-component's `gap_3` between the parts of its date picker's popup
/// (`time/date_picker.rs`, `DatePicker`).
const KIT_GAP: gpui::Rems = gpui::rems(0.75);

/// The room gpui-base keeps behind a field's caret, scrolling the text off
/// where there is less (`input/base/element.rs`, `RIGHT_MARGIN`, which it
/// does not export).
const CARET_ROOM: Pixels = px(10.0);

/// KDE's date table, whose numbers core states by its methods: the
/// navigation row's group gap, the names' and today's weights, the line
/// under the names and the cell's text room (kde-more.md K133, K187, K242).
const KDATE: native_theme::DateTablePlacement = native_theme::DateTablePlacement::KDateTable;

/// The highlight's box in `cell` by `calendar.highlight_margin`'s contract,
/// `margin` top, right, bottom and left: `left` and `top` from the cell's
/// left and top edges, its width the column's less `left` and `right` and
/// its height the row's less `top` and `bottom`, each rounded to whole
/// logical pixels, a half up, and none below 0. KDE's date table draws it
/// so, at the same place in a cell right to left, `w` the table's width over
/// seven, so one size in every column (kde-more.md K242, K265: `x + 2` to
/// `x + 2 + round(w - 5)` across, 1 to 22 down); gpui lays the cells of a
/// width that is no whole number of device pixels a device pixel apart, so
/// `column` is the days' width over seven and the row's stated height, not
/// the laid cell's ([`Columns`]).
fn highlight_box(
    cell: Bounds<Pixels>,
    column: gpui::Size<f32>,
    [top, right, bottom, left]: [f32; 4],
) -> Bounds<Pixels> {
    let whole = |length: f32| (length + 0.5).floor().max(0.0);
    Bounds::new(
        gpui::point(
            px(f32::from(cell.left()) + left),
            px(f32::from(cell.top()) + top),
        ),
        gpui::size(
            px(whole(column.width - left - right)),
            px(whole(column.height - top - bottom)),
        ),
    )
}

/// A day's column and row, the days' laid width over seven and a row's
/// height, set as the days are prepainted, before their cells.
type Columns = Rc<Cell<Option<gpui::Size<f32>>>>;

/// `text`, one line, in its cell less `less` at the right and the bottom
/// (kde-more.md K242): centred across, and down with its baseline on the
/// device row KDE's date table puts it on where the theme states the line's
/// baseline, `baseline` below the line's middle (`TextStyle::centre_baseline`):
/// floor(s × (top + (h − less) / 2 + baseline) + 0.5), K188's rule in the cell
/// less one; else centred down too. gpui lays the line's box on a device row
/// and puts a glyph on the device row its baseline rounds to, a half toward
/// zero, the baseline `baseline` below the middle of the line's laid height
/// (gpui 0.3.0 `taffy.rs`, its post-layout edge snapping; `line.rs`, the
/// line's `baseline_offset`; `window.rs`, `Window::paint_glyph`), so the box
/// goes on the device row that many rows above the baseline's.
fn in_cell(text: gpui::AnyElement, less: f32, baseline: Option<f32>) -> impl IntoElement {
    gpui::canvas(
        move |cell, window, cx| {
            let mut text = text;
            let room = gpui::size(
                gpui::AvailableSpace::MaxContent,
                gpui::AvailableSpace::MaxContent,
            );
            let laid = text.layout_as_root(room, window, cx);
            let width = f32::from(cell.size.width) - less;
            let middle = f32::from(cell.top()) + (f32::from(cell.size.height) - less) / 2.0;
            let half_line = f32::from(laid.height) / 2.0;
            let top = match baseline {
                Some(baseline) => {
                    let scale = window.scale_factor();
                    let row = (scale * (middle + baseline) + 0.5).floor();
                    let down = scale * (half_line + baseline);
                    let down = round_half_toward_zero(down);
                    (row - down) / scale
                }
                None => middle - half_line,
            };
            let left = f32::from(cell.left()) + (width - f32::from(laid.width)) / 2.0;
            text.prepaint_at(gpui::point(px(left), px(top)), window, cx);
            text
        },
        |_, mut text, window, cx| text.paint(window, cx),
    )
    .absolute()
    .size_full()
}

/// `b` with its right end one device pixel before its own, as the ground
/// and the line of KDE's weekdays' names end (kde-more.md K242).
fn short_by_a_device_pixel(b: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let left = f32::from(b.left());
    let right = ((f32::from(b.right()) * scale).round() - 1.0) / scale;
    Bounds::from_corners(b.origin, gpui::point(px(right.max(left)), b.bottom()))
}

/// The device column after the last one KDE's date table paints the names'
/// ground and line in, counted from its window's left edge, at `scale`, in
/// a table `width` wide whose left edge is `x0` from its window's, the
/// right cell's x the table's left plus, left to right, the cell added six
/// times, right to left six times the cell, all in doubles. At 1 and above
/// column j is painted where j + 0.5 <= scale × E, E the right cell's x plus
/// the cell less half a pixel (kde-more.md K334 (1): 76 of 76 readings at 1,
/// 1.25, 1.5 and 2 both ways, and K265's and K269's at 1; the rule's one
/// miss is K269's at 3, a floating tie). Below 1 the cells end them
/// ([`names_below_one`]). The table's last column or one before it.
pub(super) fn names_end_column(width: f64, x0: f64, rtl: bool, scale: f64) -> f64 {
    let cell = width / 7.0;
    let at = if rtl {
        6.0 * cell
    } else {
        (0..6).fold(0.0, |at, _| at + cell)
    };
    (scale * (x0 + at + cell - 0.5) - 0.5).floor() + 1.0
}

/// `b`, the names' ground or their line as wide as the table, with its
/// right end where KDE's date table ends them ([`names_end_column`]), in a
/// panel whose outer left edge is `panel`'s, the table's left edge counted
/// from the panel's, as KDE's popup is a window of its own; where the
/// panel's edge is not known, a device pixel before its own.
fn names_end(
    b: Bounds<Pixels>,
    panel: Option<gpui::Point<Pixels>>,
    rtl: bool,
    scale: f32,
) -> Bounds<Pixels> {
    match panel.map(|panel| panel.x) {
        Some(panel) => {
            let width = f64::from(f32::from(b.size.width));
            let x0 = f64::from(f32::from(b.left()) - f32::from(panel));
            let scale = device_scale(scale);
            let end = names_end_column(width, x0, rtl, scale);
            let right = f32::from(panel) + (end / scale) as f32;
            let right = right.min(f32::from(b.right())).max(f32::from(b.left()));
            Bounds::from_corners(b.origin, gpui::point(px(right), b.bottom()))
        }
        None => short_by_a_device_pixel(b, scale),
    }
}

/// The line's box in the names' `row`, as the line's element lays it: a
/// pen of [`KDATE`]'s `names_line_width` centred its `names_line_centre`
/// above the row's bottom.
fn names_line(row: Bounds<Pixels>) -> Bounds<Pixels> {
    let centre = f32::from(row.bottom()) - KDATE.names_line_centre();
    let half = KDATE.names_line_width() / 2.0;
    Bounds::from_corners(
        gpui::point(row.left(), px(centre - half)),
        gpui::point(row.right(), px(centre + half)),
    )
}

/// `b`'s rows on the device's whole rows whose centres lie within it, as
/// Qt's raster draws a pen (kde-more.md K242).
fn on_device_rows(b: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let row = |y: Pixels| (f32::from(y) * scale - 0.5).floor() + 1.0;
    let top = row(b.top());
    let bottom = row(b.bottom()).max(top);
    Bounds::from_corners(
        gpui::point(b.left(), px(top / scale)),
        gpui::point(b.right(), px(bottom / scale)),
    )
}

/// What a layer of the names' row below scale 1 is laid in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ink {
    /// The names' ground, the window's.
    Ground,
    /// The line under the names.
    Line,
}

/// A box of whole device pixels of the names' row below scale 1, counted
/// from the popup panel's corner: the columns `left` to `right` and the rows
/// `top` to `bottom`, both ends included, laid in `ink` at `alpha` over what
/// is under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Layer {
    pub(super) left: f64,
    pub(super) right: f64,
    pub(super) top: f64,
    pub(super) bottom: f64,
    pub(super) ink: Ink,
    pub(super) alpha: f64,
}

/// The cells of a names' row `width` wide, each one's place from the
/// table's left edge, column by column from the leading side, the order KDE
/// paints them in, and the cell's width: from left to right the cell added
/// once more for each column, from right to left six cells in one product
/// for the right one, the cell taken off once for each column after it and
/// the left one at 0 (kde-more.md K384: Qt's own doubles, recorded).
fn names_cells(width: f64, rtl: bool) -> ([f64; 7], f64) {
    let cell = width / 7.0;
    let mut places = [0.0; 7];
    if rtl {
        let mut at = 6.0 * cell;
        for place in &mut places {
            *place = at;
            at -= cell;
        }
        if let Some(left) = places.last_mut() {
            *left = 0.0;
        }
    } else {
        let mut at = 0.0;
        for place in &mut places {
            *place = at;
            at += cell;
        }
    }
    (places, cell)
}

/// `floor(v + 0.5)`.
fn nearest(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// The names' row at a scale `scale` below 1 of a table `width` wide whose
/// corner stands `left` and `top` inside the popup's panel, its rows
/// `height` high, as Qt lays KDE's recorded paint commands there
/// (kde-more.md K383 to K387), in the order it lays them; the egui
/// calendar's rule (`names_below_one` of native-theme-egui-widgets). Each
/// cell is a rectangle c − 1 by h − 1 under a transform of scale s moved to
/// l = s × (x0 + X), t = s × top, so that its far edges are
/// r = fma(s, c − 1, l) and b = fma(s, h − 1, t), painted as Qt's raster
/// engine paints it ([`native_theme::qt_aliased_rect`]): a fill of the
/// ground, clipped to the table, about the columns from floor(l + 0.5) to
/// floor(r − 0.5) and the rows from floor(t + 0.5) to floor(b − 0.5), a
/// column on a tie of Qt's doubles taken as KDE's build of Qt takes it
/// (K386); a pen of one device pixel round it on floor(l), floor(r),
/// floor(t) and floor(b), at the pen's coverage c / 255,
/// c = trunc(255 × trunc(256 s) / 256); and the line under the names at
/// that coverage on the pen's lower row from floor(l) to floor(r).
/// Everything is cut to the table's device columns, from r(s × x0) to
/// r(fma(s, W, s × x0)) − 1 (a child widget's span, K409), and to its rows
/// from r(s × top) to r(fma(s, 7h, s × top)) − 1, r(v) being floor(v + 0.5).
/// At 0.7, where the far edge's product is a decimal half, the far edge is
/// not stated (`RasterRule::QtRaster`'s doc: the fused product fits K409's
/// six such readings and misses K718's), so there this one is not claimed.
/// Where Qt's description gives no fill or no pen, the fill's columns and
/// rows as above and the pen at alpha s on floor(l), floor(r), floor(t) and
/// floor(b), as measured (K389).
pub(super) fn names_below_one(
    scale: f64,
    width: f64,
    left: f64,
    top: f64,
    height: f64,
    rtl: bool,
) -> Vec<Layer> {
    let pen = f64::from(KDATE.names_line_width());
    let (places, cell) = names_cells(width, rtl);
    let (first, last) = (
        nearest(scale * left),
        nearest(scale.mul_add(width, scale * left)) - 1.0,
    );
    let upper = scale * top;
    let lower = scale.mul_add(height - pen, upper);
    let table = native_theme::DevicePixels::new(
        first as i64,
        nearest(upper) as i64,
        last as i64,
        (nearest(scale.mul_add(7.0 * height, upper)) - 1.0) as i64,
    );
    let mut layers = Vec::new();
    let mut lay = |left: f64, right: f64, top: f64, bottom: f64, ink: Ink, alpha: f64| {
        let (left, right, top) = (left.max(first), right.min(last), top.max(nearest(upper)));
        if left <= right && top <= bottom {
            layers.push(Layer {
                left,
                right,
                top,
                bottom,
                ink,
                alpha,
            });
        }
    };
    for place in places {
        let near = scale * (left + place);
        let far = scale.mul_add(cell - pen, near);
        let size = [cell - pen, height - pen];
        let painted =
            native_theme::qt_aliased_rect(scale, [near, upper], size, true, Some(table), None);
        match painted.and_then(|painted| painted.fill) {
            Some(fill) => lay(
                fill.left as f64,
                fill.right as f64,
                fill.top as f64,
                fill.bottom as f64,
                Ink::Ground,
                1.0,
            ),
            None if painted.is_some() => {}
            None => lay(
                nearest(near),
                (far - 0.5).floor(),
                nearest(upper),
                (lower - 0.5).floor(),
                Ink::Ground,
                1.0,
            ),
        }
        let (outline, alpha) = match painted.and_then(|painted| painted.pen) {
            Some(pen) => {
                let o = pen.outline;
                let outline = [o.left, o.right, o.top, o.bottom].map(|v| v as f64);
                (outline, f64::from(pen.coverage) / f64::from(u8::MAX))
            }
            None => ([near, far, upper, lower].map(f64::floor), scale),
        };
        let [pen_left, pen_right, pen_top, pen_bottom] = outline;
        lay(pen_left, pen_right, pen_top, pen_top, Ink::Ground, alpha);
        lay(
            pen_left,
            pen_right,
            pen_bottom,
            pen_bottom,
            Ink::Ground,
            alpha,
        );
        for side in [pen_left, pen_right] {
            lay(
                side,
                side,
                pen_top + 1.0,
                pen_bottom - 1.0,
                Ink::Ground,
                alpha,
            );
        }
        lay(
            pen_left,
            pen_right,
            pen_bottom,
            pen_bottom,
            Ink::Line,
            alpha,
        );
    }
    layers
}

/// What a [`DateField`] writes and reads a date by: the application's
/// language and customs, which a theme does not know.
///
/// By default the week begins on Monday, the names are English, Saturday
/// and Sunday are free, a date is written and read as ISO 8601 and a week is
/// named "Week 50".
#[derive(Clone)]
pub struct DateLocale {
    words: DateWords,
    first_weekday: Weekday,
    day_names: [SharedString; 7],
    month_names: [SharedString; 12],
    free_days: Vec<Weekday>,
    format: Rc<dyn Fn(Date) -> SharedString>,
    parse: Rc<Parse>,
    week_label: Rc<dyn Fn(i8) -> SharedString>,
}

/// How a date the user types is read.
type Parse = dyn Fn(&str) -> Option<Date>;

/// What a screen reader calls the controls of a [`DateField`]'s calendar
/// that show no text of their own, and the texts of the rows of dates below
/// it. English by default; an application gives its own language's:
///
/// ```
/// use native_theme_gpui::widgets::{DateLocale, DateWords};
///
/// let mut words = DateWords::default();
/// words.previous_month = "Vorheriger Monat".into();
/// words.next_month = "Nächster Monat".into();
/// let locale = DateLocale::default().words(words);
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct DateWords {
    /// The arrow a year back.
    pub previous_year: SharedString,
    /// The arrow a month back.
    pub previous_month: SharedString,
    /// The arrow a month forward.
    pub next_month: SharedString,
    /// The arrow a year forward.
    pub next_year: SharedString,
    /// The field to type a year in.
    pub year: SharedString,
    /// The button to today.
    pub today: SharedString,
    /// The list of the year's weeks.
    pub week: SharedString,
    /// The rows of dates, where the theme states them
    /// (`calendar.popup_date_actions`), top to bottom: next year, next month,
    /// next week, tomorrow, today, yesterday, last week, last month and last
    /// year.
    pub date_actions: [SharedString; 9],
}

impl Default for DateWords {
    fn default() -> Self {
        Self {
            previous_year: "Previous year".into(),
            previous_month: "Previous month".into(),
            next_month: "Next month".into(),
            next_year: "Next year".into(),
            year: "Year".into(),
            today: "Today".into(),
            week: "Week".into(),
            date_actions: [
                "Next Year",
                "Next Month",
                "Next Week",
                "Tomorrow",
                "Today",
                "Yesterday",
                "Last Week",
                "Last Month",
                "Last Year",
            ]
            .map(SharedString::new_static),
        }
    }
}

impl Default for DateLocale {
    fn default() -> Self {
        Self {
            words: DateWords::default(),
            first_weekday: Weekday::Monday,
            day_names: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
                .map(SharedString::new_static),
            month_names: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
            .map(SharedString::new_static),
            free_days: vec![Weekday::Saturday, Weekday::Sunday],
            format: Rc::new(|date| date.to_string().into()),
            parse: Rc::new(|text| text.trim().parse().ok()),
            week_label: Rc::new(|week| format!("Week {week}").into()),
        }
    }
}

impl DateLocale {
    /// The day the week begins on.
    #[must_use]
    pub fn first_weekday(mut self, day: Weekday) -> Self {
        self.first_weekday = day;
        self
    }

    /// The weekdays' short names, from Monday's to Sunday's.
    #[must_use]
    pub fn day_names(mut self, names: [SharedString; 7]) -> Self {
        self.day_names = names;
        self
    }

    /// The months' names, from January's to December's.
    #[must_use]
    pub fn month_names(mut self, names: [SharedString; 12]) -> Self {
        self.month_names = names;
        self
    }

    /// The days no one works, whose names take the theme's holiday colour.
    #[must_use]
    pub fn free_days(mut self, days: impl Into<Vec<Weekday>>) -> Self {
        self.free_days = days.into();
        self
    }

    /// How a date is written, and read when the user types one.
    #[must_use]
    pub fn dates(
        mut self,
        format: impl Fn(Date) -> SharedString + 'static,
        parse: impl Fn(&str) -> Option<Date> + 'static,
    ) -> Self {
        self.format = Rc::new(format);
        self.parse = Rc::new(parse);
        self
    }

    /// What a screen reader calls the calendar's controls; a day it calls
    /// by its date, written as [`dates`](Self::dates) says.
    #[must_use]
    pub fn words(mut self, words: DateWords) -> Self {
        self.words = words;
        self
    }

    /// How the ISO 8601 week of this number is named.
    #[must_use]
    pub fn week_label(mut self, label: impl Fn(i8) -> SharedString + 'static) -> Self {
        self.week_label = Rc::new(label);
        self
    }
}

/// What a [`DateField`] tells of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DateFieldEvent {
    /// The user chose this date.
    Change(Date),
    /// The user took the date away: Delete or Backspace on the closed field
    /// where the theme states no `calendar.interaction`, as gpui-component's
    /// `DatePicker`.
    Clear,
}

/// An entry of the weeks' list: the week that the day `start` lies in.
#[derive(Clone, Debug)]
struct Week {
    start: Date,
    label: SharedString,
}

impl SearchableListItem for Week {
    type Value = Date;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Date {
        &self.start
    }
}

/// The days of `year`; none where the calendar has no such year.
fn days_of(year: i16) -> impl Iterator<Item = Date> {
    Date::new(year, 1, 1)
        .into_iter()
        .flat_map(|first| first.series(Span::new().days(1)))
        .take_while(move |day| day.year() == year)
}

/// The days the weeks of `year` are listed by: every seventh from 1 January
/// on, and the last day of the year where its week is none of theirs
/// (K1055: KDE's lists each week from 1 January's to 31 December's).
pub(super) fn week_starts(year: i16) -> Vec<Date> {
    let Ok(first) = Date::new(year, 1, 1) else {
        return Vec::new();
    };
    let last = first.last_of_year();
    let mut starts: Vec<Date> = first
        .series(Span::new().days(7))
        .take_while(|day| *day <= last)
        .collect();
    let listed = starts
        .last()
        .is_some_and(|day| day.iso_week_date().week() == last.iso_week_date().week());
    if !listed {
        starts.push(last);
    }
    starts
}

/// The 42 days of the month of `date`: from the `first` weekday at or
/// before its first day, a week earlier where that is the first day itself,
/// so at least one day of the month before is there (K1056); `None`
/// where the calendar has no such day.
fn days_about(date: Date, first: Weekday) -> Vec<Option<Date>> {
    let start = date.first_of_month();
    let before = match start.weekday().since(first) {
        0 => 7,
        days => days,
    };
    (0..42i8)
        .map(|day| {
            let from = i64::from(day).saturating_sub(i64::from(before));
            start.checked_add(Span::new().days(from)).ok()
        })
        .collect()
}

/// The state of a [`DateField`]: its date, and while it is open the date
/// its calendar is at.
pub struct DateFieldState {
    value: Option<Date>,
    /// The date the open calendar is at, one the user may not choose too;
    /// `None` for today.
    at: Option<Date>,
    /// gpui-base's calendar, for the dates it refuses.
    calendar: Entity<CalendarState>,
    /// The day it is, asked anew for every frame, since a field may be
    /// shown past midnight.
    today: fn() -> Date,
    locale: DateLocale,
    open: bool,
    disabled: bool,
    /// The trigger's focus, the grid's and the popup's.
    focus: FocusHandle,
    grid: FocusHandle,
    inside: FocusHandle,
    low: low::Low,
    control: Rc<Cell<Bounds<Pixels>>>,
    months: Entity<ButtonState>,
    /// The month's button's size, as last laid out.
    month_size: Rc<Cell<gpui::Size<Pixels>>>,
    year: Entity<InputState>,
    year_open: bool,
    year_control: Rc<Cell<Bounds<Pixels>>>,
    line: Entity<InputState>,
    weeks: Entity<DropDownState<SearchableVec<Week>>>,
    /// The year whose weeks are listed.
    listed: Option<i16>,
    /// That year's days as the bottom row writes them, one a line: the
    /// widest is the least room of its date.
    dates: SharedString,
    popover: Option<DeferredPopover>,
    _subscriptions: [Subscription; 2],
}

impl EventEmitter<DateFieldEvent> for DateFieldState {}

impl Focusable for DateFieldState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl DateFieldState {
    /// A field without a date.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let line = cx.new(|cx| InputState::new(window, cx));
        let year = cx.new(|cx| InputState::new(window, cx));
        let typed = cx.subscribe_in(&line, window, |state, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                state.take_line(window, cx);
            }
        });
        let entered = cx.subscribe_in(&year, window, |state, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                state.take_year(window, cx);
            }
        });
        Self {
            value: None,
            at: None,
            calendar: cx.new(|cx| CalendarState::new(window, cx)),
            today: || ZonedDateTime::now().date(),
            locale: DateLocale::default(),
            open: false,
            disabled: false,
            focus: cx.focus_handle(),
            grid: cx.focus_handle(),
            inside: cx.focus_handle(),
            low: low::Low::new(cx),
            control: Rc::default(),
            months: cx.new(|_| ButtonState::default()),
            month_size: Rc::default(),
            year,
            year_open: false,
            year_control: Rc::default(),
            line,
            weeks: cx.new(|cx| {
                DropDownState::new(SearchableVec::new(Vec::new()), Vec::new(), window, cx)
            }),
            listed: None,
            dates: SharedString::default(),
            popover: None,
            _subscriptions: [typed, entered],
        }
    }

    /// The date it starts with.
    #[must_use]
    pub fn with_date(mut self, date: Date) -> Self {
        self.value = Some(date);
        self
    }

    /// The names and customs it writes dates by.
    #[must_use]
    pub fn with_locale(mut self, locale: DateLocale) -> Self {
        self.locale = locale;
        self
    }

    /// The chosen date.
    #[must_use]
    pub fn date(&self) -> Option<Date> {
        self.value
    }

    /// Sets the date, or none; it tells of no change.
    pub fn set_date(&mut self, date: Option<Date>, window: &mut Window, cx: &mut Context<Self>) {
        self.value = date;
        if self.open {
            self.enter(date, window, cx);
        }
        cx.notify();
    }

    /// The dates the user may not choose: gpui-base's calendar, given a
    /// `disabled_matcher` (`CalendarState::set_disabled_matcher`). Its own
    /// date is not read. The keys of the closed field pass refused dates over
    /// to the next one that way that may be chosen; where a
    /// `Matcher::custom`, or an interval free between two dates alone, has
    /// none within a year, they do nothing.
    #[must_use]
    pub fn calendar(&self) -> &Entity<CalendarState> {
        &self.calendar
    }

    /// Whether its calendar is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The field of the bottom row's date.
    #[cfg(test)]
    pub(super) fn line(&self) -> &Entity<InputState> {
        &self.line
    }

    /// The date the calendar is at: the one it was moved to, else today.
    pub(super) fn shown(&self) -> Date {
        self.at.unwrap_or_else(self.today)
    }

    /// The day it is by `today`, in a test.
    #[cfg(test)]
    pub(super) fn set_today(&mut self, today: fn() -> Date) {
        self.today = today;
    }

    /// The grid's focus, in a test.
    #[cfg(test)]
    pub(super) fn grid_focus(&self) -> &FocusHandle {
        &self.grid
    }

    /// The first date from `date` on, or back where not `forward`, that the
    /// user may choose. Where an interval or a range leaves the last date
    /// that way free, the refused ones before it are one stretch, whose end
    /// is found by halving: gpui-base shows no matcher's own bounds. Any
    /// other matcher is asked day by day over one year; `None` where nothing
    /// is free by then.
    fn allowed_from(&self, date: Date, forward: bool, cx: &App) -> Option<Date> {
        if self.takes(date, cx) {
            return Some(date);
        }
        let (end, year) = if forward {
            (Date::MAX, 1)
        } else {
            (Date::MIN, -1)
        };
        match self.calendar.read(cx).disabled_matcher_ref() {
            Some(Matcher::Interval(_) | Matcher::Range(_)) if self.takes(end, cx) => {
                let day = |by: i32| date.checked_add(Span::new().try_days(by).ok()?).ok();
                let (mut refused, mut free) = (0_i32, date.until(end).ok()?.get_days());
                while refused.abs_diff(free) > 1 {
                    let middle = refused.midpoint(free);
                    if day(middle).is_some_and(|day| self.takes(day, cx)) {
                        free = middle;
                    } else {
                        refused = middle;
                    }
                }
                day(free)
            }
            Some(Matcher::Range(_)) => None,
            _ => {
                let last = date.checked_add(Span::new().years(year)).unwrap_or(end);
                let next = |day: &Date| {
                    let next = if forward {
                        day.tomorrow()
                    } else {
                        day.yesterday()
                    };
                    next.ok().filter(|_| *day != last)
                };
                std::iter::successors(Some(date), next).find(|day| self.takes(*day, cx))
            }
        }
    }

    /// Whether the user may choose `date`.
    fn takes(&self, date: Date, cx: &App) -> bool {
        let calendar = self.calendar.read(cx);
        !calendar
            .disabled_matcher_ref()
            .is_some_and(|matcher| matcher.matched(&date))
    }

    /// Opens the calendar at the date, or at today where it has none.
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open || self.disabled {
            return;
        }
        self.open = true;
        self.low.show_from_top();
        self.popover = Some(GlobalState::register_deferred_popover(cx));
        self.enter(self.value, window, cx);
        self.grid.focus(window, cx);
        cx.notify();
    }

    /// Closes the calendar without a choice and gives the field the focus.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.shut(cx) {
            self.focus.focus(window, cx);
        }
    }

    /// Closes the calendar where it stands, with no focus moved; whether it
    /// was open.
    fn shut(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.open {
            return false;
        }
        self.open = false;
        self.year_open = false;
        self.popover = None;
        self.months.update(cx, |months, cx| months.let_go(cx));
        cx.notify();
        true
    }

    /// Puts the calendar at `date`, or at today.
    fn enter(&mut self, date: Option<Date>, window: &mut Window, cx: &mut Context<Self>) {
        self.at = Some(date.unwrap_or_else(self.today));
        self.follow(window, cx);
    }

    /// Moves the calendar to `date` where there is such a date, one the
    /// user may not choose too: [`Self::accept`] refuses it.
    fn go(&mut self, date: Option<Date>, window: &mut Window, cx: &mut Context<Self>) {
        if date.is_some() {
            self.enter(date, window, cx);
        }
        self.grid.focus(window, cx);
    }

    /// The bottom row's date and week after the calendar's.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let date = self.shown();
        let text = (self.locale.format)(date);
        self.line
            .update(cx, |line, cx| line.set_value(text, window, cx));
        let starts = week_starts(date.year());
        let week = date.iso_week_date();
        let at = starts.iter().copied().find(|day| {
            let of = day.iso_week_date();
            (of.year(), of.week()) == (week.year(), week.week())
        });
        let fresh = self.listed != Some(date.year());
        self.listed = Some(date.year());
        if fresh {
            let dates: Vec<SharedString> = days_of(date.year())
                .map(|day| (self.locale.format)(day))
                .collect();
            self.dates = dates.join("\n").into();
        }
        let label = self.locale.week_label.clone();
        self.weeks.update(cx, |weeks, cx| {
            if fresh {
                let entries: Vec<Week> = starts
                    .into_iter()
                    .map(|start| {
                        let of = start.iso_week_date();
                        let name = label(of.week());
                        // A week of another ISO year (fillWeeksCombo).
                        let label = if of.year() == start.year() {
                            name
                        } else {
                            format!("{name}*").into()
                        };
                        Week { start, label }
                    })
                    .collect();
                weeks.set_items(SearchableVec::new(entries), window, cx);
            }
            weeks.set_selected_values(at.as_slice(), window, cx);
        });
        cx.notify();
    }

    /// Takes the date `date`, tells of it and closes the calendar, where
    /// the user may choose it.
    fn accept(&mut self, date: Date, window: &mut Window, cx: &mut Context<Self>) {
        if self.choose(date, cx) {
            self.close(window, cx);
        }
    }

    /// Takes the date `date` and tells of it; `false` where the user may
    /// not choose it.
    fn choose(&mut self, date: Date, cx: &mut Context<Self>) -> bool {
        if !self.takes(date, cx) {
            return false;
        }
        if self.value != Some(date) {
            self.value = Some(date);
            cx.emit(DateFieldEvent::Change(date));
        }
        cx.notify();
        true
    }

    /// Takes the date typed in the bottom row, where it is one.
    fn take_line(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.line.read(cx).value();
        if self.open
            && let Some(date) = (self.locale.parse)(&text)
        {
            self.accept(date, window, cx);
        }
    }

    /// Goes to the year typed, the day held within its month.
    fn take_year(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.year.read(cx).value().trim().parse::<i16>().ok();
        let date = self.shown();
        let Some(first) = typed.and_then(|year| Date::new(year, date.month(), 1).ok()) else {
            return;
        };
        let day = date.day().min(first.days_in_month());
        self.year_open = false;
        self.go(Date::new(first.year(), first.month(), day).ok(), window, cx);
        cx.notify();
    }

    /// Opens the year's field.
    fn open_year(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.year_open = true;
        let text = format!("{:04}", self.shown().year());
        self.year.update(cx, |year, cx| {
            year.set_value(text, window, cx);
            year.select_all(window, cx);
            year.focus(window, cx);
        });
        cx.notify();
    }

    fn leave_year(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.year_open = false;
        self.grid.focus(window, cx);
        cx.notify();
    }

    /// Whether a list or a field opened from the calendar is open.
    fn busy(&self, cx: &App) -> bool {
        self.year_open || self.months.read(cx).is_open() || self.weeks.read(cx).is_open()
    }

    /// Goes to the month numbered `month` from 0, the day held within it.
    fn go_month(&mut self, month: usize, window: &mut Window, cx: &mut Context<Self>) {
        let date = self.shown();
        let first = i8::try_from(month.saturating_add(1))
            .ok()
            .and_then(|month| Date::new(date.year(), month, 1).ok());
        let target = first.and_then(|first| {
            let day = date.day().min(first.days_in_month());
            Date::new(first.year(), first.month(), day).ok()
        });
        self.go(target, window, cx);
    }

    /// Goes to the day of the week from `start` that the date's weekday is.
    fn go_week(&mut self, start: Date, window: &mut Window, cx: &mut Context<Self>) {
        let of = |date: Date| i64::from(date.weekday().to_monday_zero_offset());
        let days = of(self.shown()).saturating_sub(of(start));
        self.go(start.checked_add(Span::new().days(days)).ok(), window, cx);
    }

    /// A key on the grid. Where the theme states `calendar.interaction`
    /// `KDatePicker` (kde-more.md K235, K925): Up and Down a week, Left and
    /// Right a day, the same from right to left; with Shift, Ctrl or Alt or
    /// without, Minus and Plus a day, N today, Enter and Return take the
    /// date; Page Up, Page Down, Home and End do nothing. Elsewhere
    /// gpui-base's calendar's (`calendar.rs`, `CalendarState::handle_key`):
    /// the arrows a day and a week, Home and End the week's first and last
    /// day, Page Up and Page Down a month, with Shift a year, Enter and
    /// Space take the date. Whether it took the key.
    fn grid_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let stroke = &event.keystroke;
        let m = stroke.modifiers;
        if m.platform || m.function {
            return false;
        }
        let kde = kdate_keys(cx);
        let date = self.shown();
        let plus = |days: i64| date.checked_add(Span::new().days(days)).ok();
        let key = stroke.key.as_str();
        let arrow = match key {
            "up" => Some(-7),
            "down" => Some(7),
            "left" => Some(-1),
            "right" => Some(1),
            _ => None,
        };
        if let Some(days) = arrow {
            if m.control || m.alt || (kde && m.shift) {
                return false;
            }
            self.go(plus(days), window, cx);
            return true;
        }
        let target = if kde {
            match (key, stroke.key_char.as_deref()) {
                ("-", _) | (_, Some("-")) => plus(-1),
                ("+", _) | (_, Some("+")) => plus(1),
                ("n", _) => Some((self.today)()),
                ("enter", _) => {
                    self.accept(date, window, cx);
                    return true;
                }
                ("pageup" | "pagedown" | "home" | "end", _) => return true,
                _ => return false,
            }
        } else {
            if m.control || m.alt {
                return false;
            }
            let of = |day: Weekday| i64::from(day.to_sunday_zero_offset());
            let back = of(date.weekday())
                .saturating_sub(of(self.locale.first_weekday))
                .rem_euclid(7);
            let page = |by: i32| {
                let span = if m.shift {
                    Span::new().years(by)
                } else {
                    Span::new().months(by)
                };
                date.checked_add(span).ok()
            };
            match key {
                "home" => plus(0_i64.saturating_sub(back)),
                "end" => plus(6_i64.saturating_sub(back)),
                "pageup" => page(-1),
                "pagedown" => page(1),
                "enter" | "space" if repeats_act_not(event, cx) => return true,
                "enter" | "space" => {
                    self.accept(date, window, cx);
                    return true;
                }
                _ => return false,
            }
        };
        self.go(target, window, cx);
        true
    }

    /// A key on the closed field. Where the theme states
    /// `calendar.interaction` `KDatePicker`: Space, Alt+Down and F4 open the
    /// calendar as a combo box's list; Up and Down the day after and before,
    /// Page Up and Page Down the month (K187), each on to the first date
    /// that way the user may choose, where there is one. Elsewhere
    /// gpui-component's `DatePicker`'s (`date_picker.rs`, its `Confirm` and
    /// `Delete`): Enter opens the calendar, GNOME's once however long it is
    /// held ([`repeats_act_not`]), Delete and Backspace take the date away.
    fn field_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let stroke = &event.keystroke;
        let m = stroke.modifiers;
        let plain = !(m.control || m.alt || m.platform || m.function);
        let key = stroke.key.as_str();
        if !kdate_keys(cx) {
            match key {
                "enter" if plain && repeats_act_not(event, cx) => {}
                "enter" if plain => self.open(window, cx),
                "delete" | "backspace" if plain => {
                    if self.value.take().is_some() {
                        cx.emit(DateFieldEvent::Clear);
                        cx.notify();
                    }
                }
                _ => return false,
            }
            return true;
        }
        if (key == "space" && plain) || (key == "down" && m.alt) || (key == "f4" && plain) {
            self.open(window, cx);
            return true;
        }
        let (by, forward) = match key {
            "up" => (Span::new().days(1), true),
            "down" => (Span::new().days(-1), false),
            "pageup" => (Span::new().months(1), true),
            "pagedown" => (Span::new().months(-1), false),
            _ => return false,
        };
        if !plain {
            return false;
        }
        if let Some(date) = self
            .value
            .and_then(|date| date.checked_add(by).ok())
            .and_then(|date| self.allowed_from(date, forward, cx))
        {
            self.choose(date, cx);
        }
        true
    }
}

/// Whether the theme states KDE's date picker's keys (`calendar.interaction`
/// `KDatePicker`, kde-more.md K235, K925).
fn kdate_keys(cx: &App) -> bool {
    ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
        r.calendar.interaction == Some(native_theme::CalendarInteraction::KDatePicker)
    })
}

/// Whether `event` is a repeat of a held key that does nothing: under
/// GNOME's buttons (`button.interaction` `GtkButton`), which act at the
/// key's press (gnome-rows.md GN-89.26), so that the Enter that opened the
/// calendar takes no date and the key that took one does not open it again.
fn repeats_act_not(event: &KeyDownEvent, cx: &App) -> bool {
    event.is_held && super::button::gtk_button(cx)
}

/// A day's highlight.
enum Highlight {
    /// `list.highlight` of a day and of the chosen one, `margin` (top,
    /// right, bottom, left) inside the cell; where `whole`, at the margin's
    /// left and top, its size the column's less the margin made whole
    /// ([`highlight_box`]).
    Parts {
        day: Box<FrameParts>,
        chosen: Box<FrameParts>,
        /// Of a day the user may not choose, where the theme states its
        /// fill ([`refused_day`]).
        refused: Option<Box<FrameParts>>,
        margin: [f32; 4],
        whole: bool,
    },
    /// gpui-component's calendar's (`time/calendar.rs`).
    Kit,
}

impl Highlight {
    /// The highlight of a day that may not be chosen, where the theme states
    /// one.
    fn refused(&self) -> Option<&FrameParts> {
        match self {
            Self::Parts { refused, .. } => refused.as_deref(),
            Self::Kit => None,
        }
    }
}

/// The highlight of a day that may not be chosen: `calendar.refused_day_fill`
/// in the corners of `chosen`, the chosen day's highlight, with no line, and
/// under the pointer `calendar.refused_day_hover_fill` (kde-more.md K236);
/// `None` where the theme states no such fill.
fn refused_day(r: &ResolvedTheme, chosen: &PartStyle) -> Option<FrameParts> {
    let rest = r.calendar.refused_day_fill?;
    let over = r.calendar.refused_day_hover_fill.unwrap_or(rest);
    Some(FrameParts::of(WidgetState::NONE, |s| {
        let mut part = PartStyle::default();
        part.fill = Paint::solid(if s == WidgetState::NONE { rest } else { over });
        part.corners = chosen.corners;
        part.stated = PartStated::FILL | PartStated::CORNERS;
        part
    }))
}

/// What the calendar is drawn with.
struct CalendarLook {
    /// Whether the theme states KDE's date table
    /// (`calendar.table_placement` `KDateTable`, [`CalendarLook::of`]): the
    /// top row's groups [`KDATE`]'s `group_gap` apart, the names and today
    /// in its weights (kde-more.md K133), and the table laid on device pixels as
    /// `KDateTable` lays it, the names' ground and line ended on its last
    /// device column ([`names_end`]) and below 1 its cells as Qt lays them
    /// ([`names_below_one`]); else gpui-component's for these.
    kdate: bool,
    /// The space between two controls of a row and over the bottom row:
    /// none in KDE's date table, whose adjoin (kde-more.md K187), else
    /// `layout.widget_gap`, and gpui-component's between the parts of its
    /// date picker's popup where unstated ([`KIT_GAP`]).
    gap: Pixels,
    names_ground: Option<Hsla>,
    names: Hsla,
    /// The names' own font, where `calendar.weekday_label` states anything and
    /// no placement's rules hold; else the days' in the placement's weight or
    /// gpui-component's.
    names_font: Option<LabelFont>,
    line: Hsla,
    days_ground: Option<Hsla>,
    day: Hsla,
    other: Hsla,
    today: Hsla,
    /// Today's ground where it is not the chosen day: gpui-component's
    /// `accent` outside KDE's date picker, none in it.
    today_ground: Option<Hsla>,
    chosen: Hsla,
    holiday: Option<Hsla>,
    highlight: Highlight,
    /// The line over a day that may not be chosen
    /// (`calendar.refused_day_strike`).
    strike: Option<DayStrike>,
    /// What the theme states of the days themselves.
    days: DayLooks,
    font: LabelFont,
    title: LabelFont,
    /// `calendar.cell_min_height`, else the list row's stated height.
    row: Option<f32>,
    /// A list row's padding above and below its text, where no height is
    /// stated.
    room: f32,
    /// `calendar.cell_extra_width`.
    wider: f32,
    /// How much less than its cell, at the right and the bottom, a cell's
    /// text is centred in.
    less: f32,
    /// The year's field where the theme states its raised frame; else a
    /// menu's panel round the theme's own field.
    year: Option<YearBox>,
}

/// The raised frame round the year's field (`calendar.year_bevel`), in the
/// window's colours.
#[derive(Clone, Copy)]
struct Bevel {
    light: Hsla,
    mid: Hsla,
    dark: Hsla,
    line: f32,
    mid_width: f32,
    /// `layout.raster_rule` stated `QtRaster`: below scale 1 the lines are
    /// Qt's whole device pixels ([`Bevel::widths`]).
    qt: bool,
}

impl Bevel {
    /// The frame's lines as boxes in `b`, the box's bounds: from outside in,
    /// `line` light at the top and the left and dark at the right and the
    /// bottom, the dark ones from the light ones' ends on; `mid_width` in the
    /// middle colour all round; `line` dark at the top and the left and light
    /// at the right and the bottom (kde-more.md K241, a `QFrame` box raised).
    /// Below scale 1 the three are whole device pixels where the theme states
    /// Qt's raster rule ([`Bevel::widths`]).
    fn lines(&self, b: Bounds<Pixels>, scale: f32) -> Vec<(Bounds<Pixels>, Hsla)> {
        let (x, y) = (f32::from(b.left()), f32::from(b.top()));
        let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
        let at = |left: f32, top: f32, wide: f32, high: f32| {
            Bounds::new(
                gpui::point(px(x + left), px(y + top)),
                gpui::size(px(wide.max(0.0)), px(high.max(0.0))),
            )
        };
        let [o, m, i] = self.widths(scale);
        let k = o + m;
        let mut lines = vec![
            (at(0.0, 0.0, w, o), self.light),
            (at(0.0, 0.0, o, h), self.light),
            (at(w - o, o, o, h - o), self.dark),
            (at(o, h - o, w - o, o), self.dark),
            (at(o, o, w - 2.0 * o, m), self.mid),
            (at(o, h - o - m, w - 2.0 * o, m), self.mid),
            (at(o, o, m, h - 2.0 * o), self.mid),
            (at(w - o - m, o, m, h - 2.0 * o), self.mid),
        ];
        if i > 0.0 {
            lines.extend([
                (at(k, k, w - 2.0 * k, i), self.dark),
                (at(k, k, i, h - 2.0 * k), self.dark),
                (at(w - k - i, k + i, i, h - 2.0 * k - i), self.light),
                (at(k + i, h - k - i, w - 2.0 * k - i, i), self.light),
            ]);
        }
        lines
    }

    /// The outer, middle and inner lines' widths at `scale`, in logical
    /// pixels: the stated ones at 1 and above, and below 1 too where the
    /// theme states no `layout.raster_rule` `QtRaster` (gpui lays them as
    /// it lays any width); else below 1 each
    /// max(1, r(scale × its width)) device pixels, halves up, from the outside
    /// in, the three within r(scale × their sum), so the inner one is the
    /// first to go (the ruling on scales below 1, section 4.4: KDE's raised box
    /// 1, 1, 0 device pixels at 0.5 and 1, 2, 0 at 0.75, kde-more.md K241 and
    /// probe P18; at 1 and 2 the stated widths give its 1, 2, 1 and 2, 4, 2).
    fn widths(&self, scale: f32) -> [f32; 3] {
        let (l, m) = (self.line.max(0.0), self.mid_width.max(0.0));
        if scale >= 1.0 || !self.qt {
            return [l, m, l];
        }
        let device = device_scale(scale);
        let r = |logical: f32| (device * f64::from(logical) + 0.5).floor();
        let mut room = r(2.0 * l + m);
        let mut take = |logical: f32| {
            let lines = if logical > 0.0 {
                r(logical).max(1.0)
            } else {
                0.0
            };
            let lines = lines.min(room).max(0.0);
            room -= lines;
            (lines / device) as f32
        };
        let outer = take(l);
        let mid = take(m);
        [outer, mid, take(l)]
    }
}

/// The year's field where the theme states its raised frame (kde-more.md
/// K241): `calendar.year_popup`'s box, the frame in its outermost pixels,
/// and in it the entry alone, without a frame of its own, in the body's
/// font and the view's text colour, `calendar.year_field_chars` advances of
/// that font's "x" wide.
#[derive(Clone)]
struct YearBox {
    part: native_theme::PartStyle,
    bevel: Bevel,
    chars: Option<f32>,
    font: LabelFont,
    text: Hsla,
    /// `calendar.year_popup`'s padding, from the box's edge to the text.
    padding: [f32; 4],
}

impl YearBox {
    /// `None` where `r` states no raised frame.
    fn of(r: &ResolvedTheme, multiplier: f32) -> Mapped<Option<Self>> {
        let Some(bevel) = r.calendar.year_bevel else {
            return Ok(None);
        };
        let part = r.calendar.year_popup.clone();
        PartFrame::new(&part, "calendar.year_popup")?;
        Ok(Some(Self {
            padding: crate::padding_of(&part).map(Option::unwrap_or_default),
            part,
            bevel: Bevel {
                light: crate::hsla(bevel.light),
                mid: crate::hsla(bevel.mid),
                dark: crate::hsla(bevel.dark),
                line: bevel.line_width,
                mid_width: bevel.mid_width,
                qt: r.layout.raster_rule == Some(native_theme::RasterRule::QtRaster),
            },
            chars: r.calendar.year_field_chars,
            font: LabelFont::of(&r.typography.body, multiplier, "typography.body")?,
            text: r
                .colors
                .view
                .foreground
                .map(crate::hsla)
                .ok_or(Unmapped("colors.view.foreground"))?,
        }))
    }

    /// The entry over `year`, named `name`, and the frame round it, reaching
    /// out to the box's edge. Where the theme states no width the entry is
    /// as wide as the text it holds, laid in its font, as gpui lays a text
    /// of its own: gpui-component's input fills its box, which the popup
    /// lays as wide as its content, so it has no width of its own there
    /// ([`DateField::unmapped`]). Only while a frame is laid out
    /// ([`LabelFont::width`]).
    fn field(
        &self,
        year: &Entity<InputState>,
        name: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        let [top, right, bottom, left] = self.padding;
        let width = match self.chars {
            Some(chars) => self.font.width("x", window, cx).map(|x| chars * x),
            None => {
                let text = year.read(cx).value();
                self.font.width(&text, window, cx)
            }
        }
        .map(px);
        let line = self
            .font
            .line_height
            .to_pixels(self.font.size.into(), window.rem_size());
        let bevel = self.bevel;
        let frame = gpui::canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                for (line, colour) in bevel.lines(bounds, window.scale_factor()) {
                    window.paint_quad(gpui::fill(line, colour));
                }
            },
        )
        .absolute()
        .top(px(-top))
        .right(px(-right))
        .bottom(px(-bottom))
        .left(px(-left));
        // `Styled::h`: `Input::h` sets a multi-line input's height alone.
        let entry = Input::new(year).appearance(false).aria_label(name).p_0();
        let mut entry = Styled::h(entry, line)
            .when_some(width, |entry, width| entry.w(width))
            .font_family(self.font.family.clone())
            .text_size(self.font.size)
            .font_weight(self.font.weight)
            .line_height(self.font.line_height)
            .text_color(self.text);
        entry.text_style().font_style = Some(self.font.style);
        div()
            .relative()
            .child(entry)
            .child(frame)
            .into_any_element()
    }
}

impl CalendarLook {
    /// The look `r` gives the calendar: the days lettered `list.item_label`,
    /// their highlights `list.highlight`, and `calendar.*`, under every
    /// theme. What kde-more.md K133, K187 and K242 alone state, `KDatePicker`'s,
    /// only where the theme states its table (`calendar.table_placement`
    /// `DateTablePlacement::KDateTable`): the names' ground in the window's
    /// colours, the line under them in the view's text colour, the names
    /// and today in [`KDATE`]'s weights, today in a visited link's colour,
    /// the other months' days in the disabled one, its `group_gap` and its
    /// `cell_text_less`;
    /// elsewhere those are `kit`'s, gpui-component's
    /// ([`CalendarLook::upstream`]).
    fn of(r: &ResolvedTheme, kit: &Self) -> Mapped<Self> {
        let kdate =
            r.calendar.table_placement == Some(native_theme::DateTablePlacement::KDateTable);
        let query = |s: WidgetState| ListQuery::new(s);
        let home = "list.highlight";
        // Where the theme states no corners, gpui-component's day's
        // (`time/calendar.rs`, `rounded(cx.theme().radius)`).
        let radius = r.layout.corner_radius;
        let parts =
            |s: WidgetState| FrameParts::of(s, |s| or_rounded(r.list.highlight(query(s)), radius));
        let (day, chosen) = (parts(WidgetState::NONE), parts(WidgetState::SELECTED));
        PartFrame::answering("day", &day, home)?;
        PartFrame::answering("chosen", &chosen, home)?;
        let margin = match &r.calendar.highlight_margin {
            Some(m) => [m.top, m.right, m.bottom, m.left],
            None => margin_of(&chosen.rest),
        };
        let row = r.list.row(query(WidgetState::NONE));
        let [top, _, bottom, _] = crate::padding_of(&row).map(Option::unwrap_or_default);
        let label = |s: WidgetState| r.list.item_label(query(s));
        let text = label(WidgetState::NONE);
        let multiplier = r.typography.line_height_multiplier;
        let font = LabelFont::of(&text, multiplier, "list.item_label")?;
        let (window, view) = (&r.colors.window, &r.colors.view);
        let ground = |c: Option<native_theme::Color>| c.map(crate::hsla);
        let plain = crate::text_color_of(&text)
            .or(ground(view.foreground))
            .ok_or(Unmapped("list.item_label"))?;
        let colour = |text: &native_theme::TextStyle| crate::text_color_of(text).unwrap_or(plain);
        // A title the theme leaves unstated is lettered as body text.
        let title = LabelFont::of(&r.calendar.title, multiplier, "calendar.title")
            .or_else(|_| LabelFont::of(&r.typography.body, multiplier, "typography.body"))?;
        // What the names leave unstated is the day's own text's.
        let stated = &r.calendar.weekday_label;
        let named =
            (!stated.stated.is_empty() && r.calendar.table_placement.is_none()).then(|| {
                let day = r.calendar.day_label(WidgetState::NONE);
                laid_over::text(laid_over::text(text.clone(), &day), stated)
            });
        let names_font = named
            .as_ref()
            .map(|names| LabelFont::of(names, multiplier, "calendar.weekday_label"))
            .transpose()?;
        Ok(Self {
            kdate,
            gap: if kdate {
                px(0.)
            } else {
                r.layout
                    .widget_gap
                    .and_then(super::length)
                    .unwrap_or(kit.gap)
            },
            names_ground: if kdate {
                ground(window.background)
            } else {
                kit.names_ground
            },
            names: match &named {
                Some(names) => colour(names),
                None if kdate => ground(window.foreground).unwrap_or(plain),
                None => kit.names,
            },
            names_font,
            line: if kdate {
                ground(view.foreground).unwrap_or(plain)
            } else {
                kit.line
            },
            days_ground: if kdate {
                ground(view.background)
            } else {
                kit.days_ground
            },
            day: plain,
            other: if kdate {
                colour(&label(WidgetState::DISABLED))
            } else {
                kit.other
            },
            today: if kdate {
                colour(&r.link.label(WidgetState::VISITED))
            } else {
                kit.today
            },
            today_ground: if kdate { None } else { kit.today_ground },
            chosen: colour(&label(WidgetState::SELECTED)),
            holiday: r.calendar.holiday.map(crate::hsla),
            highlight: Highlight::Parts {
                refused: refused_day(r, &chosen.rest).map(Box::new),
                day: Box::new(day),
                chosen: Box::new(chosen),
                margin,
                whole: r.calendar.highlight_margin.is_some(),
            },
            strike: r.calendar.refused_day_strike,
            days: DayLooks::of(r, kdate)?,
            row: r.calendar.cell_min_height.or(row.min_size[1]),
            room: top + bottom,
            wider: r.calendar.cell_extra_width.unwrap_or_default(),
            less: if kdate {
                KDATE.cell_text_less()
            } else {
                kit.less
            },
            year: YearBox::of(r, multiplier)?,
            font,
            title,
        })
    }

    /// gpui-component's calendar's colours and sizes (`time/calendar.rs`).
    fn upstream(window: &Window, cx: &App) -> Self {
        let t = cx.theme();
        let style = window.text_style();
        let font = LabelFont {
            family: style.font_family,
            size: gpui::rems(0.875).to_pixels(window.rem_size()),
            weight: style.font_weight,
            style: style.font_style,
            line_height: style.line_height,
            line_gap: None,
            centred: None,
        };
        Self {
            kdate: false,
            gap: KIT_GAP.to_pixels(window.rem_size()),
            names_ground: None,
            names: t.muted_foreground,
            names_font: None,
            line: gpui::transparent_black(),
            days_ground: None,
            day: t.foreground,
            other: t.muted_foreground,
            today: t.accent_foreground,
            today_ground: Some(t.accent),
            chosen: t.primary_foreground,
            holiday: None,
            highlight: Highlight::Kit,
            strike: None,
            days: DayLooks::default(),
            row: Some(f32::from(gpui::rems(2.0).to_pixels(window.rem_size()))),
            room: 0.0,
            wider: 0.0,
            less: 0.0,
            year: None,
            title: font.clone(),
            font,
        }
    }
}

/// A date field, KDE's date combo box (`KDateComboBox`): a drop-down's
/// trigger with the date and, open, a calendar under it.
///
/// * **Trigger:** [`DropDown`]'s: `combo_box.field`, its label and arrow and
///   the theme's ring. Space, Alt+Down, F4 or a press opens the calendar; Up
///   and Down go a day on and back, Page Up and Page Down a month.
/// * **Popup:** in `calendar.popup`'s frame, appearing over its transition
///   and leaving over `menu.exit_transition`, `menu.panel`'s where
///   `calendar.popup` states nothing. A day pressed, Enter or Return on
///   the grid, or Enter after typing a date takes the date and closes it;
///   Escape or a press outside closes it and keeps the date there was.
///   Where the window leaves it less than its height its content scrolls.
/// * **Top row:** a year and a month back, the month, the year, a month and
///   a year forward. The arrows are the icon theme's `arrow-left-double`,
///   `arrow-left`, `arrow-right` and `arrow-right-double`; where it has none
///   `marks.arrow` (or gpui-component's chevron) for the months, and no
///   button for the years. All six are tool buttons, as KDatePicker's
///   auto-raised ones, an arrow's icon drawn as `toolbar.button_icon` says
///   at rest, under the pointer and pressed (kde-more.md K268, K272). The
///   month opens a menu of the twelve over it, the year a field to type one.
/// * **Grid:** the weekdays' names over 42 days, lettered
///   `list.item_label`, the chosen day's highlight and the one under the
///   pointer `list.highlight`'s, `calendar.highlight_margin` inside the
///   cell; Sundays and the free days' names in `calendar.holiday` where
///   stated. Rows are `calendar.cell_min_height` high, else a list row; the
///   columns share the calendar's width. Where the theme states KDE's date
///   table (`calendar.table_placement` `KDateTable`, kde-more.md K133,
///   K187, K242) the names are bold, in the window's colours and over a
///   line in the view's text colour, the other months' days in the label's
///   disabled colour and today in bold and in a visited link's; else these
///   are gpui-component's calendar's: the names in its muted colour on no
///   ground and no line, the other months' days muted, today on `accent`.
///   A day the application does not let choose keeps its text on
///   `calendar.refused_day_fill` where the theme states it (K236), else it is
///   lettered as another month's. What `calendar.day` and
///   `calendar.day_label` state of a day of the month, today or another
///   month's day, chosen, under the pointer, pressed or not to be chosen,
///   takes the place of each of these but a Sunday's colour and, in KDE's
///   table, today's and the other months'; a box whose least size they
///   state is centred in its cell, which is no smaller, and grows with its
///   number.
/// * **Bottom row:** today by the icon `go-jump-today` (no button where the
///   icon theme has none; the N key goes there too), the date to type, as
///   high as `geometry::input` makes a field, and the year's ISO weeks.
///
/// The controls of both rows, and the bottom row and the grid, stand
/// `layout.widget_gap` apart, gpui-component's date picker's `gap_3` where
/// unstated; in KDE's date table they adjoin but for the space between the
/// top row's groups (kde-more.md K187).
///
/// Without a theme, and where it states what gpui cannot draw, its parts
/// are gpui-component's.
#[derive(IntoElement)]
pub struct DateField {
    state: Entity<DateFieldState>,
    id: ElementId,
    placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    disabled: bool,
    style: StyleRefinement,
}

impl DateField {
    /// The field over `state`, as wide as its content unless styled.
    pub fn new(state: &Entity<DateFieldState>) -> Self {
        Self {
            id: ElementId::from(("native-date-field", state.entity_id().as_u64())),
            state: state.clone(),
            placeholder: None,
            accessibility_label: None,
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    /// What of `r` the field draws as gpui-component's own, by its homes:
    /// `calendar.popup`, or where it states nothing `menu.panel`, a frame
    /// gpui cannot draw (as [`MenuLook::of`](super::MenuLook::of) names it),
    /// the calendar then in gpui-component's popover; and `calendar.year_field_chars` where it or
    /// `calendar.year_bevel`, whose box the count sizes, is unstated, the
    /// year's entry then as wide as gpui-component lays its input. Empty
    /// where it draws both as stated.
    #[must_use]
    pub fn unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
        let popup = CalendarPanel::of(r).err();
        let year = (r.calendar.year_bevel.is_none() || r.calendar.year_field_chars.is_none())
            .then_some(Unmapped("calendar.year_field_chars"));
        popup.into_iter().chain(year).collect()
    }

    /// Its element's id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The text shown while it has no date.
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// The name a screen reader gives it, its date the value.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Whether it ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for DateField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DateField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            id,
            placeholder,
            accessibility_label,
            disabled,
            style,
        } = self;
        super::keys::claim(cx);
        state.update(cx, |s, cx| {
            s.disabled = disabled;
            if super::popup::leaving() {
                s.shut(cx);
            } else if disabled {
                s.close(window, cx);
            }
        });
        let s = state.read(cx);
        let (open, focus, control) = (s.open, s.focus.clone(), s.control.clone());
        let title = s.value.map(|date| (s.locale.format)(date));
        let titled = title.is_some();
        let focused = !disabled && focus.is_focused(window);
        let seen = focus_seen((id.clone(), "focus-visible"), focused, window, cx);
        let name = id.clone();
        let label = div()
            .id((id.clone(), "label"))
            .debug_selector(move || format!("{name}-label"))
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .truncate()
            .child(title.clone().or(placeholder).unwrap_or_default());
        let (name, keys, press, at) = (id.clone(), state.clone(), state.clone(), control.clone());
        let trigger = div()
            .id(id.clone())
            .debug_selector(move || format!("{name}"))
            .key_context(if kdate_keys(cx) {
                super::keys::DATE_FIELD
            } else {
                super::keys::LINK
            })
            .role(Role::ComboBox)
            .aria_expanded(open)
            .when_some(title, |t, title| t.aria_value(title))
            .when_some(accessibility_label, |t, label| t.aria_label(label))
            .on_prepaint(move |bounds, _, _| at.set(bounds))
            .when(!disabled, |t| {
                // A Tab stop whatever `button.takes_tab` says: the trigger is
                // a text field's part, not a button's.
                t.track_focus(&focus.clone().tab_stop(true))
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if keys.update(cx, |s, cx| s.field_key(event, window, cx)) {
                            cx.stop_propagation();
                        }
                    })
                    .when(!open, |t| {
                        t.on_click(move |event, window, cx| {
                            if !matches!(event, gpui::ClickEvent::Keyboard(_)) {
                                press.update(cx, |s, cx| s.open(window, cx));
                            }
                        })
                    })
            });
        let ring = super::ring_fade::RingFade::of((id.clone(), "focus-ring"), window, cx);
        let trigger = dressed(
            trigger,
            label,
            &Trigger {
                id: id.clone(),
                open,
                disabled,
                seen,
                ring,
                focused,
                titled,
                pictured: false,
                observer: None,
            },
            window,
            cx,
        );
        let close: Close = {
            let state = state.clone();
            Rc::new(move |window, cx| {
                state.update(cx, |s, cx| {
                    if !s.busy(cx) {
                        s.close(window, cx);
                    }
                });
            })
        };
        let left = PanelOrigin::default();
        let popup = Popup {
            id: (id.clone(), "calendar").into(),
            open,
            under: control.get(),
            close,
            panel: Panel::Calendar,
            left: Some(left.clone()),
        }
        .drawn(
            |window, cx| calendar(&state, &id, &left, window, cx).into_any_element(),
            window,
            cx,
        );
        div()
            .id((id, "field"))
            .relative()
            .refine_style(&style)
            .child(trigger)
            .children(popup)
    }
}

/// The calendar of `state`'s popup, the popups of its own named after
/// `field`, the id of the date field, in a panel whose outer top left corner
/// is set in `panel`.
fn calendar(
    state: &Entity<DateFieldState>,
    field: &ElementId,
    panel: &PanelOrigin,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let kit = CalendarLook::upstream(window, cx);
    let look = ThemeSource::of(cx)
        .and_then(|t| t.look(|r| CalendarLook::of(r, &kit)))
        .unwrap_or(kit);
    let navigation = navigation(state, field, &look, window, cx).into_any_element();
    let grid = grid(state, &look, panel, window, cx).into_any_element();
    let bottom = bottom(state, look.gap, window, cx).into_any_element();
    let s = state.read(cx);
    let inside = s.inside.clone();
    let low = s.low.now(window, cx);
    let dates = actions::rows(state, field, low.reveal.as_ref(), window, cx);
    let content = div()
        .flex()
        .flex_col()
        .children(low.parts([navigation, grid, bottom]))
        .children(dates);
    low.laid((field.clone(), "calendar-scroll"), content, cx)
        .focus_trap("calendar", &inside)
}

/// The way an arrow of the top row goes.
#[derive(Clone, Copy)]
pub(super) struct Turn {
    /// Back in time.
    pub(super) back: bool,
    /// By a year, not a month.
    pub(super) years: bool,
    /// The theme states `calendar.table_placement` `KDateTable`, whose
    /// arrows are KDatePicker's stand-alone tool buttons (K272).
    pub(super) kdate: bool,
}

/// The button of `turn`; `None` for a year's where the icon theme has no
/// double arrow. Where the theme states no room for a toolbar's button
/// ([`roomless`]) it is gpui-component's icon button, [`BUTTON_HEIGHT`]
/// square.
pub(super) fn turn(
    turn: Turn,
    state: &Entity<DateFieldState>,
    window: &mut Window,
    cx: &mut App,
) -> Option<Button> {
    // A stand-alone tool button's icon is `icons.sizes.small` (kde-more.md
    // K272, K812: 16, against a tool bar's 22), KDatePicker's; elsewhere a
    // button's.
    let size = ThemeSource::of(cx)
        .filter(|_| turn.kdate)
        .and_then(|t| t.look(|r| Ok(r.icons.sizes.small)))
        .flatten()
        .and_then(super::length)
        .unwrap_or_else(|| icon_size(false, window, cx));
    let left = turn.back != LayoutDirection::global(cx).is_rtl();
    let file = match (left, turn.years) {
        (true, true) => "arrow-left-double",
        (true, false) => "arrow-left",
        (false, true) => "arrow-right-double",
        (false, false) => "arrow-right",
    };
    // KDatePicker's arrows are auto-raised tool buttons, whose icon KDE
    // lightens under the pointer and pressed (kde-more.md K268, K272).
    let [rest, hovered, pressed] =
        super::button::POINTED.map(|state| on_a_button(ButtonQuery::new(state), true, cx));
    let mut drawn = |own| named_icon(Named::File(ByName(file)), size, own, window, cx);
    let at_rest = drawn(rest);
    let drawings = if hovered == rest && pressed == rest {
        at_rest
    } else {
        match (at_rest, drawn(hovered), drawn(pressed)) {
            (Some(rest), Some(hovered), Some(pressed)) => {
                Some(super::button::in_states(size, [rest, hovered, pressed]))
            }
            _ => None,
        }
    };
    let icon = match drawings {
        Some(icon) => ButtonIcon::from(icon),
        None if turn.years => return None,
        None => {
            let arrow = ThemeSource::of(cx)
                .and_then(|t| t.look(|r| DropDownLook::of(r, WidgetState::NONE)))
                .and_then(|look| look.arrow());
            match arrow {
                Some((shape, size, stroke)) => ButtonIcon::from(
                    Mark::in_text_colour(&shape, px(size), px(stroke))
                        .pointing(if turn.back {
                            Placement::Left
                        } else {
                            Placement::Right
                        })
                        .into_any_element(),
                ),
                None if left => ButtonIcon::from(IconName::ChevronLeft),
                None => ButtonIcon::from(IconName::ChevronRight),
            }
        }
    };
    let words = &state.read(cx).locale.words;
    let (id, name) = match (turn.back, turn.years) {
        (true, true) => ("native-year-back", &words.previous_year),
        (true, false) => ("native-month-back", &words.previous_month),
        (false, true) => ("native-year-on", &words.next_year),
        (false, false) => ("native-month-on", &words.next_month),
    };
    let name = name.clone();
    let by = match (turn.back, turn.years) {
        (true, true) => Span::new().years(-1),
        (true, false) => Span::new().months(-1),
        (false, true) => Span::new().years(1),
        (false, false) => Span::new().months(1),
    };
    let state = state.clone();
    let kit = ThemeSource::of(cx)
        .filter(|ThemeSource::Next(r)| roomless(r))
        .map(|_| BUTTON_HEIGHT.to_pixels(window.rem_size()));
    Some(
        Button::new(id)
            .toolbar()
            .off_bar()
            .when_some(kit, Button::square)
            .icon(icon)
            .icon_sized(size)
            .accessibility_label(name)
            .on_click(move |_, window, cx| {
                state.update(cx, |s, cx| {
                    let target = s.shown().checked_add(by).ok();
                    s.go(target, window, cx);
                });
            }),
    )
}

/// The top row.
fn navigation(
    state: &Entity<DateFieldState>,
    field: &ElementId,
    look: &CalendarLook,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let kdate = look.kdate;
    let mut arrow = |back, years| turn(Turn { back, years, kdate }, state, window, cx);
    let (year_back, month_back) = (arrow(true, true), arrow(true, false));
    let (month_on, year_on) = (arrow(false, false), arrow(false, true));

    let s = state.read(cx);
    let date = s.shown();
    let names = s.locale.month_names.to_vec();
    let at = usize::from(date.month().unsigned_abs()).saturating_sub(1);
    let (months, year, year_open) = (s.months.clone(), s.year.clone(), s.year_open);
    let year_word = s.locale.words.year.clone();
    let year_control = s.year_control.clone();
    let month_size = s.month_size.clone();
    let month_box = month_size.get();

    let name = names.get(at).cloned().unwrap_or_default();
    let button = Button::new("native-month")
        .toolbar()
        .label(name)
        // As wide as the widest month, so the arrows stay where they are
        // (not measured).
        .lettered(look.title.clone(), names.clone());
    // The shown month's row opens over the button (kde-more.md K187) where
    // `KDateTable` lays the calendar; elsewhere the menu opens under it.
    let goes = state.clone();
    let kdate = look.kdate;
    let menu = ButtonMenu::with(
        months,
        Rc::new(move |menu| {
            let rows = names.iter().cloned().enumerate();
            let menu = if kdate { menu.opened_at(at) } else { menu };
            rows.fold(menu, |menu, (month, name)| {
                let state = goes.clone();
                menu.item(MenuItem::new(name).on_click(move |window, cx| {
                    state.update(cx, |s, cx| s.go_month(month, window, cx));
                }))
            })
        }),
        cx,
    );
    let opens = menu.clone();
    // The press that closes the open menu is no press to open it.
    let button = button.when(!menu.is_open(), |button| {
        button.on_click(move |event, window, cx| {
            let by_key = matches!(event, gpui::ClickEvent::Keyboard(_));
            opens.toggle(None, by_key, window, cx);
        })
    });
    let month = div()
        .flex_none()
        .on_prepaint(move |bounds, _, _| month_size.set(bounds.size))
        .child(menu.under(button.into_any_element()));

    let leave = state.clone();
    let close: super::popup::Close =
        Rc::new(move |window, cx| leave.update(cx, |s, cx| s.leave_year(window, cx)));
    let id: ElementId = (field.clone(), "year-field").into();
    let field = match look.year.clone() {
        // KDE's raised box, the field itself (kde-more.md K241): its top as
        // far below the year's button's top as the month's button is high.
        Some(boxed) => {
            let mut under = year_control.get();
            under.size.height = month_box.height;
            Popup {
                id,
                open: year_open,
                under,
                close,
                panel: Panel::Own(Box::new(boxed.part.clone())),
                left: None,
            }
            .drawn(
                move |window, cx| boxed.field(&year, year_word, window, cx),
                window,
                cx,
            )
        }
        // A menu's panel round the theme's own field, as wide as
        // gpui-component lays its input ([`DateField::unmapped`]).
        None => Popup {
            id,
            open: year_open,
            under: year_control.get(),
            close,
            panel: Panel::Menu,
            left: None,
        }
        .drawn(
            |_, _| {
                div()
                    .debug_selector(|| "date-year-entry".into())
                    .child(TextField::number(&year).accessibility_label(year_word))
                    .into_any_element()
            },
            window,
            cx,
        ),
    };
    let opens = state.clone();
    let year = div()
        .flex_none()
        .on_prepaint(move |bounds, _, _| year_control.set(bounds))
        .child(
            Button::new("native-year")
                .toolbar()
                .label(format!("{:04}", date.year()))
                .lettered(look.title.clone(), Vec::new())
                .toggled(year_open)
                .when(!year_open, |button| {
                    button.on_click(move |_, window, cx| {
                        opens.update(cx, |s, cx| s.open_year(window, cx));
                    })
                }),
        )
        .children(field);

    let gap = look.gap;
    let group = || {
        let group = div().flex().flex_row_dir(cx).flex_none().items_center();
        group.gap(gap)
    };
    div()
        .flex()
        .flex_row_dir(cx)
        .items_center()
        // gpui-base's calendar spreads its header's items over the row
        // (`Calendar`'s `justify_between`).
        .when(look.kdate, |row| {
            row.justify_center().gap(px(KDATE.group_gap()))
        })
        .when(!look.kdate, |row| row.justify_between().gap(gap))
        // A press on an arrow, the month or the year gives no control the
        // focus, as KDatePicker's (kde-more.md K330); without this the
        // calendar's focus trap would take it, as the buttons refuse it. A
        // control in the row that takes the focus has taken it before.
        .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
            window.prevent_default();
        })
        .child(group().children(year_back).children(month_back))
        .child(group().child(month).child(year))
        .child(group().children(month_on).children(year_on))
}

/// The weekdays' names and the days.
fn grid(
    state: &Entity<DateFieldState>,
    look: &CalendarLook,
    panel: &PanelOrigin,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let rtl = LayoutDirection::global(cx).is_rtl();
    let s = state.read(cx);
    let shown = s.shown();
    let today = (s.today)();
    let locale = &s.locale;
    let focus = s.grid.clone();
    let days: Vec<(Option<Date>, bool)> = days_about(shown, locale.first_weekday)
        .into_iter()
        .map(|day| (day, day.is_some_and(|day| s.takes(day, cx))))
        .collect();

    let line = look
        .font
        .line_height
        .to_pixels(look.font.size.into(), window.rem_size());
    // No cell is smaller than a day's box whose size the theme states.
    let [widest, highest] = look.days.largest();
    let height = match look.row {
        Some(row) => px(row).max(line),
        None => px(f32::from(line) + look.room),
    }
    .max(px(highest));
    let names: Vec<(SharedString, bool)> = (0..7i64)
        .map(|column| {
            let day = locale.first_weekday.wrapping_add(column);
            let at = usize::from(day.to_monday_zero_offset().unsigned_abs());
            (
                locale.day_names.get(at).cloned().unwrap_or_default(),
                locale.free_days.contains(&day),
            )
        })
        .collect();
    // Where the theme states nothing of them gpui-component letters the
    // weekdays' names in the normal weight (`font_normal`).
    let (names_font, names_weight) = match &look.names_font {
        Some(font) => (font, font.weight),
        None if look.kdate => (&look.font, FontWeight(f32::from(KDATE.names_weight()))),
        None => (&look.font, FontWeight::NORMAL),
    };
    let height = height.max(
        names_font
            .line_height
            .to_pixels(names_font.size.into(), window.rem_size()),
    );
    let words: Vec<SharedString> = names.iter().map(|(name, _)| name.clone()).collect();
    // The least column (K187): every cell of the names' row holds it, and
    // the days' rows are as wide as that row.
    let least = || {
        let digits = [SharedString::new_static("88")];
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .pl(px(look.wider))
                    .child(names_font.room_for(names_weight, words.clone())),
            )
            .child(look.font.room_for(look.font.weight, digits))
            .when(widest > 0.0, |least| least.child(div().h_0().w(px(widest))))
    };
    let cell = move || {
        div()
            .relative()
            .flex()
            .flex_1()
            .h(height)
            .items_center()
            .justify_center()
    };
    // KDE fills the table with the view's ground and the names' row with the
    // window's over it down to the line's lower edge, ending where the line
    // does (kde-more.md K242, K265, K269: at scale 2 the device row under
    // the line and the last device column the view's).
    let (names_ground, days_ground) = (look.names_ground, look.days_ground);
    let line = look.line;
    let kdate = look.kdate;
    let ground_panel = panel.clone();
    let ground = gpui::canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let scale = window.scale_factor();
            if let Some(fill) = days_ground {
                window.paint_quad(gpui::fill(bounds, fill));
            }
            let panel = ground_panel.get();
            // Below 1 each cell as Qt lays KDE's, its line too, in the
            // order KDE paints them (K383 to K387).
            if let Some(panel) = panel.filter(|_| kdate && scale < 1.0) {
                let device = device_scale(scale);
                let at = |v: Pixels| f64::from(f32::from(v));
                let layers = names_below_one(
                    device,
                    at(bounds.size.width),
                    at(bounds.left()) - at(panel.x),
                    at(bounds.top()) - at(panel.y),
                    at(bounds.size.height),
                    rtl,
                );
                for layer in layers {
                    let colour = match layer.ink {
                        Ink::Ground => names_ground,
                        Ink::Line => Some(line),
                    };
                    let Some(colour) = colour else {
                        continue;
                    };
                    let place =
                        |v: f64, origin: Pixels| px(f32::from(origin) + (v / device) as f32);
                    let quad = Bounds::from_corners(
                        gpui::point(place(layer.left, panel.x), place(layer.top, panel.y)),
                        gpui::point(
                            place(layer.right + 1.0, panel.x),
                            place(layer.bottom + 1.0, panel.y),
                        ),
                    );
                    window.paint_quad(gpui::fill(quad, colour.opacity(layer.alpha as f32)));
                }
                return;
            }
            if let Some(fill) = names_ground {
                let below = on_device_rows(names_line(bounds), scale).bottom();
                let row = Bounds::from_corners(bounds.origin, gpui::point(bounds.right(), below));
                let row = if kdate {
                    names_end(row, panel, rtl, scale)
                } else {
                    row
                };
                window.paint_quad(gpui::fill(row, fill));
            }
        },
    )
    .absolute()
    .size_full();
    let panel = panel.clone();
    let head = div()
        .debug_selector(|| "native-calendar-names".into())
        .relative()
        .flex()
        .flex_row_dir(cx)
        .child(ground)
        .children(names.into_iter().enumerate().map(|(column, (name, free))| {
            let colour = look.holiday.filter(|_| free).unwrap_or(look.names);
            cell()
                .debug_selector(move || format!("native-calendar-name-{column}"))
                .child(least())
                .child(in_cell(
                    names_font
                        .text()
                        .debug_selector(move || format!("native-calendar-name-text-{column}"))
                        .font_weight(names_weight)
                        .whitespace_nowrap()
                        .text_color(colour)
                        .child(name)
                        .into_any_element(),
                    look.less,
                    names_font.centred.map(|(_, baseline)| baseline),
                ))
        }))
        .child(
            // Over the whole row, so the line is placed from the row as the
            // ground is: a box of its own, half a pixel above the row's
            // bottom, gpui lays at 0.5 and below with no height on the
            // bottom.
            div()
                .debug_selector(|| "native-calendar-line".into())
                .absolute()
                .inset_0()
                .child(
                    gpui::canvas(
                        |_, _, _| {},
                        move |row, (), window, _| {
                            let scale = window.scale_factor();
                            let origin = panel.get();
                            // Below 1 the ground's canvas lays it with the
                            // cells ([`names_below_one`]).
                            if kdate && scale < 1.0 && origin.is_some() {
                                return;
                            }
                            let at = on_device_rows(names_line(row), scale);
                            let at = if kdate {
                                names_end(at, origin, rtl, scale)
                            } else {
                                at
                            };
                            window.paint_quad(gpui::fill(at, line));
                        },
                    )
                    .size_full(),
                ),
        );
    let columns = Columns::default();
    let weeks: Vec<_> = days
        .chunks(7)
        .map(|week| {
            div()
                .flex()
                .flex_row_dir(cx)
                .children(week.iter().map(|(day, free)| {
                    let Some(day) = *day else {
                        return cell().into_any_element();
                    };
                    let this = Day {
                        date: day,
                        of_month: day.month() == shown.month(),
                        today: day == today,
                        chosen: day == shown,
                        live: *free,
                    };
                    this.drawn(cell().id(("day", this.number())), look, &columns, state, cx)
                        .into_any_element()
                }))
        })
        .collect();
    let measure = gpui::canvas(
        move |days, _, _| {
            columns.set(Some(gpui::size(
                f32::from(days.size.width) / 7.0,
                f32::from(height),
            )));
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_full();
    let keys = state.clone();
    div()
        .id("native-calendar-grid")
        .debug_selector(|| "native-calendar-grid".into())
        .role(Role::Grid)
        .track_focus(&focus.tab_stop(true))
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if keys.update(cx, |s, cx| s.grid_key(event, window, cx)) {
                cx.stop_propagation();
            }
        })
        .flex()
        .flex_col()
        .child(head)
        .child(
            div()
                .debug_selector(|| "native-calendar-days".into())
                .relative()
                .flex()
                .flex_col()
                .when_some(look.days_ground, |days, fill| days.bg(fill))
                .child(measure)
                .children(weeks),
        )
}

/// A day of the grid.
#[derive(Clone, Copy)]
struct Day {
    date: Date,
    of_month: bool,
    today: bool,
    chosen: bool,
    /// The user may choose it.
    live: bool,
}

impl Day {
    /// Its place among the days of all years.
    fn number(self) -> u64 {
        let d = self.date;
        u64::from(d.year().unsigned_abs())
            .saturating_mul(366)
            .saturating_add(u64::from(d.day_of_year().unsigned_abs()))
    }

    /// Its colour: today's, the chosen day's over it and a Sunday's over
    /// both, in the shown month alone (kde-more.md K187, K326; the chosen
    /// day under a Sunday's colour not measured). A day that may not be
    /// chosen keeps it where the theme states its highlight (K236), else it
    /// has the other months'. `stated`, the day's own colour where the theme
    /// states one (`calendar.day_label`, [`DayLook::text`]), takes the place
    /// of each but the Sunday's; on today's own box an unstated one is the
    /// day's.
    fn colour(self, look: &CalendarLook, own: Option<&DayLook>, stated: Option<Hsla>) -> Hsla {
        // gpui-component letters today on its ground in any month, chosen
        // days apart (`time/calendar.rs`, `is_today() && !is_active()`).
        let boxed = own.is_some_and(|own| own.parts.is_some());
        if self.today && !self.chosen && look.today_ground.is_some() && !boxed {
            return stated.unwrap_or(look.today);
        }
        let refused = !self.live && look.highlight.refused().is_none();
        if !self.of_month || refused {
            return stated.unwrap_or(look.other);
        }
        if let Some(holiday) = look.holiday.filter(|_| self.holiday()) {
            return holiday;
        }
        stated.unwrap_or(if self.chosen {
            look.chosen
        } else if self.today && !(boxed && look.today_ground.is_some()) {
            look.today
        } else {
            look.day
        })
    }

    fn holiday(self) -> bool {
        self.date.weekday() == Weekday::Sunday
    }

    /// What the theme states of this day itself. A day that may not be
    /// chosen is asked as such only where the theme states no highlight of
    /// its own for it (`calendar.refused_day_fill`).
    fn own(self, look: &CalendarLook) -> Option<&DayLook> {
        let day = match (self.today, self.of_month) {
            (true, _) => CalendarDay::Today,
            (false, true) => CalendarDay::InMonth,
            (false, false) => CalendarDay::OtherMonth,
        };
        let on = |set: bool, bit: WidgetState| if set { bit } else { WidgetState::NONE };
        let refused = !self.live && look.highlight.refused().is_none();
        let state = on(self.chosen, WidgetState::SELECTED) | on(refused, WidgetState::DISABLED);
        look.days.get(day, state)
    }

    fn drawn(
        self,
        cell: gpui::Stateful<gpui::Div>,
        look: &CalendarLook,
        columns: &Columns,
        state: &Entity<DateFieldState>,
        cx: &App,
    ) -> gpui::Stateful<gpui::Div> {
        let date = self.date;
        let pointer = FramePointer::default();
        let t = cx.theme();
        let refused = look
            .highlight
            .refused()
            .filter(|_| !self.live && !self.chosen);
        // Its highlight answers the pointer.
        let answers = self.live || refused.is_some();
        let own = self.own(look);
        let font = own.and_then(|own| own.font.as_ref()).unwrap_or(&look.font);
        let boxed = own
            .filter(|_| refused.is_none())
            .and_then(|own| Some((own.parts.as_ref()?, own.size)));
        let highlight = match &look.highlight {
            Highlight::Parts {
                day,
                chosen,
                refused: _,
                margin,
                whole,
            } => {
                let (parts, home) = match (refused, boxed) {
                    (Some(refused), _) => (refused, "list.highlight"),
                    (None, Some((own, _))) => (own, "calendar.day"),
                    (None, None) if self.chosen => (&**chosen, "list.highlight"),
                    (None, None) => (&**day, "list.highlight"),
                };
                let id = ElementId::from(("highlight", self.number()));
                let frame = if answers {
                    PartFrame::answering(id, parts, home)
                } else {
                    PartFrame::new(&parts.rest, home)
                };
                let size = boxed.and_then(|(_, size)| size);
                let margin = *margin;
                let [top, right, bottom, left] = margin.map(px);
                let whole = *whole;
                frame.ok().map(|frame| {
                    let frame = if answers {
                        frame.sharing(&pointer)
                    } else {
                        frame
                    };
                    if let Some([width, height]) = size {
                        let frame = match width {
                            Some(width) => frame.min_w(px(width)),
                            None => frame.w_full(),
                        };
                        let frame = match height {
                            Some(height) => frame.min_h(px(height)),
                            None => frame.h_full(),
                        };
                        // A least size: the box holds the number.
                        let number = font.text().invisible().whitespace_nowrap();
                        let frame = frame.child(number.child(format!("{}", date.day())));
                        return div()
                            .absolute()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(frame.flex_none())
                            .into_any_element();
                    }
                    if !whole {
                        return frame
                            .absolute()
                            .top(top)
                            .right(right)
                            .bottom(bottom)
                            .left(left)
                            .into_any_element();
                    }
                    // The size made whole needs the column's width; the
                    // box goes on the device pixels before gpui's layout,
                    // which would round its lengths apart from its place.
                    // Without the column's width, which the grid's
                    // measuring canvas sets before the cells are laid,
                    // the highlight is not drawn rather than drawn at the
                    // laid cell's.
                    let columns = columns.clone();
                    gpui::canvas(
                        move |cell, window, cx| {
                            let column = columns.get()?;
                            let at = highlight_box(cell, column, margin);
                            let at = snapped(at, window.scale_factor());
                            let mut frame = frame.size_full().into_any_element();
                            let room = at.size.map(gpui::AvailableSpace::Definite);
                            frame.layout_as_root(room, window, cx);
                            frame.prepaint_at(at.origin, window, cx);
                            Some(frame)
                        },
                        |_, frame, window, cx| {
                            if let Some(mut frame) = frame {
                                frame.paint(window, cx);
                            }
                        },
                    )
                    .absolute()
                    .size_full()
                    .into_any_element()
                })
            }
            Highlight::Kit => Some(
                div()
                    .id("highlight")
                    .absolute()
                    .size_full()
                    .rounded(t.radius)
                    .when(self.chosen, |d| d.bg(t.primary))
                    .when(!self.chosen && self.live, |d| {
                        d.hover(|s| s.bg(t.secondary_hover))
                    })
                    .into_any_element(),
            ),
        };
        let today_ground = look
            .today_ground
            .filter(|_| self.today && !self.chosen && boxed.is_none())
            .map(|ground| div().absolute().size_full().rounded(t.radius).bg(ground));
        let name = (state.read(cx).locale.format)(date);
        let state = state.clone();
        let weighed = own.is_some_and(|own| own.weighs);
        let [rest, over, pressed] = own.map_or([None; 3], |own| own.text);
        // A Sunday's colour stays under the pointer.
        let sunday = self.of_month && self.holiday() && look.holiday.is_some();
        let over = over.filter(|c| !sunday && Some(*c) != rest);
        // Pressed, the day is under the pointer too: its colour may be the
        // resting one again.
        let pressed = pressed.filter(|c| !sunday && Some(*c) != over.or(rest));
        cell.group(DAY_GROUP)
            .debug_selector(move || format!("native-day-{date}"))
            .role(Role::GridCell)
            .aria_label(name)
            .aria_selected(self.chosen)
            .when(answers, |cell| cell.child(pointer_area(&pointer)))
            .when(self.live, |cell| {
                cell.on_click(move |_, window, cx| {
                    state.update(cx, |s, cx| s.accept(date, window, cx));
                })
            })
            .children(today_ground)
            .children(highlight)
            .child(in_cell(
                font.text()
                    .id(("number", self.number()))
                    .debug_selector(move || format!("native-day-text-{date}"))
                    .when(
                        look.kdate && self.today && self.of_month && !weighed,
                        |text| text.font_weight(FontWeight(f32::from(KDATE.today_weight()))),
                    )
                    .text_color(self.colour(look, own, rest))
                    .when(answers, |text| {
                        text.when_some(over, |text, c| {
                            text.group_hover(DAY_GROUP, move |s| s.text_color(c))
                        })
                        .when_some(pressed, |text, c| {
                            text.group_active(DAY_GROUP, move |s| s.text_color(c))
                        })
                    })
                    .child(format!("{}", date.day()))
                    .into_any_element(),
                look.less,
                font.centred.map(|(_, baseline)| baseline),
            ))
            .children(look.strike.filter(|_| !self.live).map(|strike| {
                let number = rest.filter(|_| self.today);
                strike::struck(strike, own, font.size, number)
            }))
    }
}

/// The bottom row, `gap` between its controls and over it, the date's field
/// at least as wide as the widest of its year's dates: the calendar grows
/// where the row needs more.
fn bottom(
    state: &Entity<DateFieldState>,
    gap: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let size = icon_size(false, window, cx);
    let words = state.read(cx).locale.words.clone();
    let own = on_a_button(ButtonQuery::default(), false, cx);
    let today = named_icon(Named::File(ByName("go-jump-today")), size, own, window, cx);
    let today = today.map(|icon| {
        let state = state.clone();
        Button::new("native-today")
            .icon(icon)
            .accessibility_label(words.today)
            .on_click(move |_, window, cx| {
                state.update(cx, |s, cx| {
                    let today = (s.today)();
                    s.go(Some(today), window, cx);
                });
            })
    });
    let s = state.read(cx);
    let (line, weeks, dates) = (s.line.clone(), s.weeks.clone(), s.dates.clone());
    let state = state.clone();
    // As high as the theme's field, as the week's drop-down beside it is.
    let refinement =
        ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| crate::geometry::input(r).ok());
    let input = Input::new(&line).when_some(refinement.as_ref(), |mut input, style| {
        gpui::Refineable::refine(input.style(), style);
        input
    });
    // The dates in the field's font between its paddings and lines, as
    // gpui-component's `Input` lays its own and the theme's, with no height
    // and showing nothing.
    let least = div()
        .input_px(Size::Medium)
        .input_text_size(Size::Medium)
        .refine_style(&refinement.unwrap_or_default())
        .flex_none()
        .py_0()
        .border_t_0()
        .border_b_0()
        .min_h_0()
        .h(px(0.0))
        .invisible()
        .whitespace_nowrap()
        .child(div().h(px(0.0)).pr(CARET_ROOM).child(dates));
    div()
        .flex()
        .flex_row_dir(cx)
        .items_center()
        .gap(gap)
        .mt(gap)
        .children(today)
        .child(
            div()
                .debug_selector(|| "native-date-line".into())
                .flex()
                .flex_col()
                .flex_1()
                .child(least)
                .child(div().min_w_0().child(TextField::input(&line, input))),
        )
        .child(
            div().flex_none().child(
                DropDown::new(&weeks)
                    .id("native-weeks")
                    .accessibility_label(words.week)
                    .on_change(move |starts, window, cx| {
                        if let Some(start) = starts.first().copied() {
                            state.update(cx, |s, cx| s.go_week(start, window, cx));
                        }
                    }),
            ),
        )
}
