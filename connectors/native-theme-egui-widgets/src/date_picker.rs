//! [`DatePickerButton`]: a date on a button, which opens the theme's calendar (the 0.8.3 spec,
//! E19; `docs/todo_v0.8.3_correct-values-facts/kde-more.md` K133, K187, K241, K242; feature
//! `datepicker`).

use jiff::ZonedDateTime;
use jiff::civil::{Date, Weekday};

use native_theme_egui::egui;
use native_theme_egui::icons::IconKey;
use native_theme_egui::native_theme::{
    CalendarInteraction, ResolvedTheme, TextStated, TextStyle, WidgetState,
};
use native_theme_egui::{
    NativeThemeResponseExt as _, Note, Role, RoleVariant, ThemeAtlas, padding_of, register_popup,
    role_modifier,
};

use crate::button::{Button, ButtonKind, in_icon_square};
use crate::combo_box::ComboBox;
use crate::{dialog, field, keyboard, menu, popups, scope, text};

mod actions;
mod day;
mod grid;
mod panel;
mod year_box;

use grid::{Act, COLUMNS, Letters, Look, Month, WEEK, days_on, in_year, months_on};
#[cfg(test)]
pub(crate) use grid::{Ink, Layer, names_below_one, names_last_from_one, row_height};
use year_box::YearBox;

/// The months of a year.
const MONTHS: usize = 12;

/// The names a [`DatePickerButton`]'s calendar gives its controls, which a screen reader hears
/// and a tooltip shows; English by default. A later version may name more of them, so start from
/// the default and set what the application translates:
///
/// ```rust
/// use native_theme_egui_widgets::date_picker::Labels;
///
/// let mut labels = Labels::default();
/// labels.previous_month = "Előző hónap".to_owned();
/// labels.next_month = "Következő hónap".to_owned();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(missing_docs, reason = "each field is the control it names")]
#[non_exhaustive]
pub struct Labels {
    pub previous_year: String,
    pub previous_month: String,
    pub month: String,
    pub year: String,
    pub next_month: String,
    pub next_year: String,
    pub today: String,
    pub date: String,
    pub week: String,
    /// The rows of dates under the calendar (`calendar.popup_date_actions`), top to bottom: the
    /// next year, month and week, tomorrow, today, yesterday, the last week, month and year.
    pub date_actions: [String; actions::ROWS],
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            previous_year: "Previous year".into(),
            previous_month: "Previous month".into(),
            month: "Select a month".into(),
            year: "Select a year".into(),
            next_month: "Next month".into(),
            next_year: "Next year".into(),
            today: "Select the current day".into(),
            date: "Date".into(),
            week: "Select a week".into(),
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
            .map(String::from),
        }
    }
}

type Words<'a> = Box<dyn Fn(Date) -> String + 'a>;
type Parse<'a> = Box<dyn Fn(&str) -> Option<Date> + 'a>;

/// A button showing a date, which opens the theme's calendar under it.
///
/// **Tier P.** egui has no date picker, and egui_extras' keeps its popup private: the circle
/// round today, the selected day's text colour, the sizes and the days' names are written in it
/// (`egui_extras-0.38.0/src/datepicker/popup.rs`). Here the calendar is put together from
/// `calendar`, `list`, `link` and the widgets of this crate, as KDE's `KDatePicker` lays it:
///
/// - *The popup* is a menu's (`Role::Menu`): its panel, a side it leaves without a padding, as
///   its rows pad themselves, at egui's own menu margin, and its way in and out; where
///   `calendar.popup` states its fill, line, corners or padding otherwise, as it does.
///   Above the days stand the buttons a year and a month back, the month and the year in `calendar.title`, and
///   the buttons a month and a year on, their icons by name (`arrow-left` and the like, at
///   `icons.sizes.small`, a stand-alone tool button's); an icon set without those names leaves
///   egui_extras' own `<<<`, `<<`, `>>` and `>>>` on them. The month opens a menu of the
///   months, the year a field in a menu's panel, or, where the theme states
///   `calendar.year_bevel`, the bare text in a box of that bevel, `calendar.year_popup`'s fill, corners and padding, `calendar.year_field_chars` wide.
/// - *The days:* the weekdays' names in `calendar.weekday_label`, what it does not state the
///   day's own text's; the free days' names in `calendar.holiday`, as the Sundays of the month; the
///   chosen day and the one under the pointer on `list.highlight`,
///   `calendar.highlight_margin` inside its cell, its size the cell's less the margins made whole,
///   a half up; today in the visited link's colour; a
///   day of another month in `list.item_label(DISABLED)`'s colour, or where that is the resting
///   label's, dimmed by `colors.disabled_opacity`. Where the theme states
///   `calendar.table_placement`, its table: six week rows, a month whose first day is the
///   first column's starting in the second, the names and today at its weights, its line under
///   the names and its gap between the groups above; under none, egui_extras' picker's: the
///   weeks the month spans, the names and today at the label's weight and the line egui_extras
///   draws under a table's header. One that cannot be chosen
///   ([`Self::choosable`]) lies on `calendar.refused_day_fill`, under the pointer on
///   `calendar.refused_day_hover_fill`, its text as it would be; where the theme states no such
///   fill it has none, and the text of another month's day. Over its box and its number goes
///   `calendar.refused_day_strike`'s line, where the theme states one, on today and in a disabled
///   calendar in the colour `calendar.day_label` states for the day's state.
/// - *Under the days* a button to today (`go-jump-today`, where the icon set has it), a field
///   that takes a typed date, and the year's weeks. Where the theme states
///   `calendar.popup_date_actions` true, a menu's separator and rows of dates stand below
///   ([`Labels::date_actions`]), each counted from today, one that cannot be chosen left out
///   (kde-more.md K859, K978).
/// - *Between the controls*, and between them and the days, `layout.widget_gap`, egui's own item
///   spacing where the theme states none; under `calendar.table_placement` they adjoin.
/// - *Keys* with the focus in the days, where the theme states `calendar.interaction`
///   `KDatePicker` (kde-more.md K235, K925): Up, Down a week; Left, Right, Minus, Plus a day,
///   from right to left too; N today; Enter takes the day; each with any modifier. The days then
///   take the focus at the open and after a step (K330), and the month's menu opens over its
///   button with the current month focused (K927, K945). In the open menu Up, Down and Tab move
///   one month, going round, Home and Page Up to January, End and Page Down to December, Left,
///   Right, letters, digits and Space do nothing, Return chooses the month and Escape closes the
///   menu, either giving the days the focus (K947). Under no such rule no key moves the
///   day, no focus is moved and the menu opens at egui's place, as egui_extras' picker. Escape
///   closes the calendar.
///
/// The calendar moves about on a day of its own: the date changes at a click on a day, at Enter
/// in the days, at a row of dates or at Enter after a typed date that reads, and the calendar
/// closes; the response
/// is then `changed()`. A second press on a button that opened something closes it.
///
/// The locale is the application's: [`Self::first_weekday`], [`Self::free_days`], the names and
/// [`Self::format`]. The defaults are ISO 8601's week, Saturday and Sunday free, English names
/// and ISO 8601 dates.
///
/// What the theme leaves unstated is egui's own; without an atlas all of it is.
///
/// ```rust,no_run
/// use native_theme_egui_widgets::connector::egui;
/// use native_theme_egui_widgets::date_picker::DatePickerButton;
/// use native_theme_egui_widgets::jiff::civil::Date;
///
/// fn due(ui: &mut egui::Ui, date: &mut Date) {
///     if ui.add(DatePickerButton::new(date)).changed() {
///         // save it
///     }
/// }
/// ```
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct DatePickerButton<'a> {
    date: &'a mut Date,
    id_salt: Option<egui::IdSalt>,
    enabled: bool,
    first: Weekday,
    free: Vec<Weekday>,
    days: [String; COLUMNS],
    months: [String; MONTHS],
    labels: Labels,
    today: Option<Date>,
    format: Words<'a>,
    parse: Parse<'a>,
    week_label: Box<dyn Fn(i8) -> String + 'a>,
    choosable: Box<dyn Fn(Date) -> bool + 'a>,
}

impl<'a> DatePickerButton<'a> {
    /// A button for `date`.
    pub fn new(date: &'a mut Date) -> Self {
        Self {
            date,
            id_salt: None,
            enabled: true,
            first: Weekday::Monday,
            free: vec![Weekday::Saturday, Weekday::Sunday],
            days: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].map(String::from),
            months: [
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
            .map(String::from),
            labels: Labels::default(),
            today: None,
            format: Box::new(|date| date.to_string()),
            parse: Box::new(|text| text.trim().parse().ok()),
            week_label: Box::new(|week| format!("Week {week}")),
            choosable: Box::new(|_| true),
        }
    }

    /// What the open calendar is kept under, in place of the button's own id: for a button whose
    /// place in its `Ui` changes while its calendar is open.
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(id_salt));
        self
    }

    /// `false` shows the disabled button and opens no calendar.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The day a week starts with; Monday unless set.
    pub fn first_weekday(mut self, first: Weekday) -> Self {
        self.first = first;
        self
    }

    /// The days whose names take the holiday colour; Saturday and Sunday unless set.
    pub fn free_days(mut self, free: &[Weekday]) -> Self {
        self.free = free.to_vec();
        self
    }

    /// The short names of the seven days, Monday's first.
    pub fn day_names(mut self, names: [String; COLUMNS]) -> Self {
        self.days = names;
        self
    }

    /// The names of the twelve months, January's first.
    pub fn month_names(mut self, names: [String; MONTHS]) -> Self {
        self.months = names;
        self
    }

    /// The names of the calendar's controls.
    pub fn labels(mut self, labels: Labels) -> Self {
        self.labels = labels;
        self
    }

    /// The current day; the system's, in its time zone, unless set.
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// A date's text on the button, in the calendar's field and for a screen reader; ISO 8601's
    /// unless set.
    pub fn format(mut self, format: impl Fn(Date) -> String + 'a) -> Self {
        self.format = Box::new(format);
        self
    }

    /// The date a text typed in the calendar's field means, `None` for a text that does not
    /// read; ISO 8601's unless set.
    pub fn parse(mut self, parse: impl Fn(&str) -> Option<Date> + 'a) -> Self {
        self.parse = Box::new(parse);
        self
    }

    /// The name of the week of an ISO 8601 number; "Week 1" and so on unless set.
    pub fn week_label(mut self, label: impl Fn(i8) -> String + 'a) -> Self {
        self.week_label = Box::new(label);
        self
    }

    /// Which dates can be chosen; every one unless set. The calendar still moves over the others.
    pub fn choosable(mut self, choosable: impl Fn(Date) -> bool + 'a) -> Self {
        self.choosable = Box::new(choosable);
        self
    }
}

impl std::fmt::Debug for DatePickerButton<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DatePickerButton")
            .field("date", &self.date)
            .field("enabled", &self.enabled)
            .finish_non_exhaustive()
    }
}

/// What a picker keeps between passes.
#[derive(Clone, Debug, Default)]
struct State {
    /// The calendar's day; `None` while it is closed.
    shown: Option<Date>,
    month_open: bool,
    /// How far the month's row's centre lay below the top of its menu.
    month_drop: f32,
    /// The year field's text while it is open.
    year: Option<String>,
    /// The date field's text while it is edited.
    typed: Option<String>,
    /// The drop-down of the weeks.
    weeks: Option<egui::Id>,
    widths: Widths,
    /// The pass that last showed the button.
    pass: u64,
}

impl State {
    /// Whether the month's menu, the year's field or the weeks' list is open over the calendar.
    fn covered(&self, ctx: &egui::Context) -> bool {
        self.month_open
            || self.year.is_some()
            || self
                .weeks
                .is_some_and(|weeks| egui::ComboBox::is_open(ctx, weeks))
    }
}

/// The current day in the system's time zone.
pub(crate) fn today() -> Option<Date> {
    ZonedDateTime::try_from(std::time::SystemTime::now())
        .ok()
        .map(|now| now.date())
}

/// Enters the popup `id` of a calendar, `is_open` after this pass, among the crate's
/// ([`popups`]); the Escape that may have closed it is used.
fn keep(ctx: &egui::Context, id: egui::Id, is_open: bool) {
    popups::set(ctx, id, is_open);
    if !is_open {
        ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    }
}

/// What the calendar's rows above and under the days took.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Widths {
    /// The row above, the gaps between its controls included.
    navigation: f32,
    /// The button to today and the gap after it.
    jump: f32,
    /// What the date's field needs at least.
    field: f32,
    /// The weeks and the gap before them.
    weeks: f32,
}

impl egui::Widget for DatePickerButton<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let words = (self.format)(*self.date);
        let mut response = ui.add(Button::new(words).enabled(self.enabled));
        let id = match self.id_salt {
            Some(salt) => ui.make_persistent_id(salt),
            None => response.id,
        };
        let key = id.with("native_theme_egui_widgets::date_picker::State");
        let mut state: State = ui.ctx().data(|d| d.get_temp(key)).unwrap_or_default();
        let pass = ui.ctx().cumulative_pass_nr();
        if state.pass.saturating_add(1) < pass {
            // the page with the button was left: its calendar went with it
            state = State::default();
        }
        let fresh = response.clicked() && state.shown.is_none();
        if response.clicked() {
            state = State {
                shown: fresh.then_some(*self.date),
                ..State::default()
            };
        }
        if state.shown.is_some() && crate::dialog::leaves(ui) {
            state = State::default();
            popups::set(ui.ctx(), id.with("calendar"), false);
        }
        if !response.enabled() {
            state.shown = None;
        }
        if let Some(shown) = state.shown {
            let taken = self.popup(ui, &response, id, (shown, fresh), &mut state);
            if let Some(date) = taken
                && date != *self.date
            {
                *self.date = date;
                response.mark_changed();
                // the button was drawn with the date before
                ui.ctx().request_repaint();
            }
        }
        state.pass = pass;
        ui.ctx().data_mut(|d| d.insert_temp(key, state));
        response
    }
}

/// Where a step of the calendar goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    YearBack,
    MonthBack,
    MonthOn,
    YearOn,
}

impl Step {
    /// The step from `date`; `None` where jiff holds no such date.
    fn from(self, date: Date) -> Option<Date> {
        let year = i64::try_from(MONTHS).ok()?;
        match self {
            Self::YearBack => months_on(date, year.checked_neg()?),
            Self::MonthBack => months_on(date, -1),
            Self::MonthOn => months_on(date, 1),
            Self::YearOn => months_on(date, year),
        }
    }

    /// The freedesktop name of its icon, which points the way the calendar's columns run.
    fn icon(self, rtl: bool) -> &'static str {
        match (self, rtl) {
            (Self::YearBack, false) | (Self::YearOn, true) => "arrow-left-double",
            (Self::MonthBack, false) | (Self::MonthOn, true) => "arrow-left",
            (Self::MonthOn, false) | (Self::MonthBack, true) => "arrow-right",
            (Self::YearOn, false) | (Self::YearBack, true) => "arrow-right-double",
        }
    }
}

/// The picker as its popup draws it.
struct Parts<'a, 'b> {
    picker: &'a DatePickerButton<'b>,
    id: egui::Id,
    themed: Option<(&'a ThemeAtlas, &'a ResolvedTheme)>,
    look: Look,
    today: Option<Date>,
}

impl DatePickerButton<'_> {
    /// The open calendar under `opener`, showing `shown`: the date taken in this pass.
    /// `state.shown` is `None` after it where the calendar closed.
    fn popup(
        &self,
        ui: &egui::Ui,
        opener: &egui::Response,
        id: egui::Id,
        (shown, fresh): (Date, bool),
        state: &mut State,
    ) -> Option<Date> {
        let ctx = ui.ctx();
        // what stands on the calendar takes a press outside it and Escape alone
        let covered = state.covered(ctx);
        let atlas = ThemeAtlas::from_ctx(ctx);
        let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ctx));
        let today = self.today.or_else(today);
        let calendar = id.with("calendar");
        let frame = panel::of(menu_frame(ui, r), r);
        let edges = frame.total_margin().sum().y;
        let mut popup = menu_popup(ui, opener, calendar)
            .frame(frame)
            .kind(egui::PopupKind::Popup)
            .open(true)
            .close_behavior(egui::PopupCloseBehavior::IgnoreClicks);
        // below scale 1 the frame laid at Qt's size (K408, K410), egui's own emptied
        let sized = crate::combo_box::qt_popup_size(ctx, r, egui::Vec2::splat(1.0)).is_some();
        if sized {
            popup = popup.frame(egui::Frame::NONE);
        }
        let laid = popup.get_popup_rect();
        let inner = popup.show(|ui| {
            register_popup(ui, Role::Menu);
            popups::no_menu(ctx, calendar);
            let parts = Parts {
                picker: self,
                id,
                themed: atlas.as_ref().zip(r),
                look: Look::of(ui, atlas.as_ref(), r, &mut Vec::new()),
                today,
            };
            let mut show = |ui: &mut egui::Ui| {
                let gaps = ui.spacing().item_spacing;
                let taken = parts.show(ui, shown, fresh, state);
                taken.or(actions::show(ui, r, self, today, (gaps, edges)))
            };
            if sized {
                let frame = panel::of(panel_frame(ui.style(), r), r);
                crate::combo_box::qt_sized_frame(ui, r, frame, show)
            } else {
                show(ui)
            }
        });
        let inner = inner?;
        if let Some(laid) = laid {
            // on whole device pixels as KDE's Qt puts a popup on X11 (K558)
            let layer = inner.response.layer_id;
            native_theme_egui::place_popup(ctx, layer, opener.layer_id, laid.min);
        }
        let elsewhere = inner.response.clicked_elsewhere();
        let escaped = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let left = !fresh && !covered && (elsewhere || escaped);
        if inner.inner.is_some() || left {
            state.shown = None;
            // a press elsewhere takes the focus where it goes
            if !elsewhere {
                opener.request_focus();
            }
        }
        keep(ctx, calendar, state.shown.is_some());
        inner.inner
    }
}

/// The keys of the open month menu under `KDatePicker` that egui's menu takes otherwise (K947):
/// Tab moves one row down, as Down, going round, where egui's leaves the menu; Left and Right do
/// nothing, where egui's Left goes back to the menu's button. egui moves the focus by the last of
/// a pass's arrows and Tabs (`Focus::begin_pass`), and so is this.
fn month_menu_keys(ctx: &egui::Context) {
    use egui::Key as K;
    let last = ctx.input(|i| {
        i.events.iter().rev().find_map(|event| match event {
            egui::Event::Key {
                key: key @ (K::Tab | K::ArrowUp | K::ArrowDown | K::ArrowLeft | K::ArrowRight),
                pressed: true,
                modifiers,
                ..
            } if !modifiers.any() => Some(*key),
            _ => None,
        })
    });
    let to = match last {
        Some(K::Tab) => egui::FocusDirection::Down,
        Some(K::ArrowLeft | K::ArrowRight) => egui::FocusDirection::None,
        _ => return,
    };
    ctx.input_mut(|i| {
        for key in [K::Tab, K::ArrowLeft, K::ArrowRight] {
            i.consume_key(egui::Modifiers::NONE, key);
        }
    });
    ctx.memory_mut(|m| m.move_focus(to));
}

/// A popup in a menu's panel under `opener`.
fn menu_popup<'a>(ui: &egui::Ui, opener: &egui::Response, id: egui::Id) -> egui::Popup<'a> {
    let popup = egui::Popup::from_response(opener).id(id).gap(0.0);
    match role_modifier(ui, Role::Menu, RoleVariant::Normal) {
        Some(style) => popup.style(style),
        None => popup,
    }
}

/// The frame of a menu's panel in `style` for what is no menu, whose rows would pad themselves:
/// a side neither `menu.panel(NONE)` nor, with some room, `popover.panel` states is egui's own
/// menu margin.
fn panel_frame(style: &egui::Style, r: Option<&ResolvedTheme>) -> egui::Frame {
    let mut frame = egui::Frame::popup(style);
    let Some(r) = r else {
        return frame;
    };
    let stated = |part| {
        let [_, right, _, left] = padding_of(part);
        [left, right].map(|side| side.and_then(scope::length))
    };
    let menu = r.menu.panel(WidgetState::NONE);
    let [left, right] = stated(&menu);
    let popover = stated(&r.popover.panel).map(|side| side.filter(|room| *room > 0.0));
    let [popover_left, popover_right] = popover;
    let own = egui::Style::default().spacing.menu_margin;
    if left.or(popover_left).is_none() {
        frame.inner_margin.left = own.left;
    }
    if right.or(popover_right).is_none() {
        frame.inner_margin.right = own.right;
    }
    frame
}

/// The [`panel_frame`] of a [`menu_popup`] that is no menu, opened from `ui`.
fn menu_frame(ui: &egui::Ui, r: Option<&ResolvedTheme>) -> egui::Frame {
    let mut style = (**ui.style()).clone();
    if let Some(menu) = role_modifier(ui, Role::Menu, RoleVariant::Normal) {
        menu.apply(&mut style);
    }
    panel_frame(&style, r)
}

/// `response` named `name`, which a tooltip shows.
fn named(response: egui::Response, name: &str) -> egui::Response {
    response.accessible_name(name).on_native_hover_text(name)
}

impl Parts<'_, '_> {
    /// Whether the theme runs the picker as KDE's `KDatePicker` (`calendar.interaction`): the
    /// day table's keys and focus (K235, K925, K330) and the month menu's current month focused
    /// at its open; under no such rule none, as egui_extras' picker.
    fn kdate_picker(&self) -> bool {
        self.themed
            .is_some_and(|(_, r)| r.calendar.interaction == Some(CalendarInteraction::KDatePicker))
    }

    /// The calendar: the date taken.
    fn show(&self, ui: &mut egui::Ui, shown: Date, fresh: bool, state: &mut State) -> Option<Date> {
        // every gap is laid by hand, as the theme places the parts ([`Look::apart`])
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        let apart = self.look.apart().y;
        let picker = self.picker;
        let cell = self.look.cell(ui, &picker.days);
        let before = state.widths;
        let width = (COLUMNS as f32 * cell.x)
            .max(before.navigation)
            .max(before.jump + before.field + before.weeks);
        let grid = self.id.with("days");

        let mut date = self.navigation(ui, width, shown, state).unwrap_or(shown);
        let moved = date != shown;
        let month = Month {
            shown: date,
            today: self.today,
            first: picker.first,
            names: &picker.days,
            free: &picker.free,
            choosable: &*picker.choosable,
            words: &*picker.format,
            keys: self.kdate_picker(),
        };
        let mut taken = None;
        ui.add_space(apart);
        let act = grid::show(ui, grid, &self.look, &month, width);
        ui.add_space(apart);
        match act {
            Some(Act::Move(to)) => date = to,
            Some(Act::Accept(day)) => taken = Some(day),
            None => {}
        }
        let (to, entered) = self.bottom(ui, width, date, state);
        taken = taken.or(entered);
        let jumped = to.is_some();
        date = to.unwrap_or(date);
        if date != shown {
            state.typed = None;
        }
        state.shown = Some(date);

        // under `KDatePicker`, the days have the keyboard as long as nothing on the calendar has
        // taken it, and again after each step (kde-more.md K330: the release of an arrow or the
        // month button gives the day table the focus); under no such rule no focus moves, as in
        // egui_extras' picker
        let covered = state.covered(ui.ctx());
        let alone = ui.memory(|m| m.focused()).is_none();
        if self.kdate_picker() && (fresh || !covered && (moved || jumped || alone)) {
            ui.memory_mut(|m| m.request_focus(grid));
        }
        if state.widths != before {
            ui.ctx()
                .request_discard("the date picker's rows took another width");
        }
        taken
    }

    /// A row of the calendar `width` wide, its contents from the leading side.
    fn row<R>(&self, ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let layout = if self.look.rtl() {
            egui::Layout::right_to_left(egui::Align::Center)
        } else {
            egui::Layout::left_to_right(egui::Align::Center)
        };
        let height = ui.spacing().interact_size.y;
        ui.allocate_ui_with_layout(egui::vec2(width, height), layout, add)
            .inner
    }

    /// The icon `name` of the atlas's set, at the size of a stand-alone tool button's,
    /// `icons.sizes.small` (K272 and K812 read the steps' icons 16 square, tool buttons outside
    /// any tool bar; a tool bar's take `icons.sizes.toolbar`, 22), egui's `icon_width` where
    /// unstated, in its own shape in the middle of that size's square ([`in_icon_square`]), and
    /// whether its button
    /// tints it ([`Button::image_tint_follows_icon_color`]): an icon drawn in one colour loaded
    /// white for the tint, a freedesktop icon whose own stylesheet sets its colour (Breeze's
    /// `current-color-scheme`) too (`icons::custom_icon_to_image_in`); another in its own
    /// colours, untinted, as a dialog's button loads it.
    fn icon(&self, ui: &egui::Ui, name: &'static str) -> Option<(egui::Atom<'static>, bool)> {
        use native_theme_egui::icons::custom_icon_to_image_in;
        let (atlas, r) = self.themed?;
        let icon = r.button.icon(WidgetState::NONE);
        let small = native_theme_egui::icon_size(r, native_theme_egui::icons::IconContext::Small);
        let size = small
            .ok()
            .and_then(scope::length)
            .unwrap_or(ui.spacing().icon_width);
        let ctx = ui.ctx();
        let mut key = IconKey::name(name, atlas.icon_set()).size(size);
        if let Some(theme) = atlas.icon_theme(ctx.theme()) {
            key = key.icon_theme(theme);
        }
        let named = dialog::Named(name);
        if let Some(white) = custom_icon_to_image_in(ctx, &named, &key, egui::Color32::WHITE) {
            let image = white.fit_to_exact_size(egui::Vec2::splat(size));
            return Some((in_icon_square(image, size), true));
        }
        let ink = crate::reads::icon_ink_or(&icon, ui.visuals().text_color());
        let key = IconKey::name(name, atlas.icon_set());
        dialog::load(ui, atlas, &named, key, (size, ink))
            .map(|image| (in_icon_square(image, size), false))
    }

    /// The button that makes `step`, an auto-raised tool button as `KDatePicker`'s (kde-more.md
    /// K272): its icon in `toolbar.button_icon`'s colour of its state, else the colour it
    /// letters a label in, lightened under the pointer and pressed where the theme draws it so
    /// (`IconRenderingMode::Lightened`). Where the icon set has no icon for it, egui_extras' own
    /// text: `<<<` a year back, `<<` a month back, `>>` a month on, `>>>` a year on (mirrored from
    /// right to left), as no theme value states an arrow's size and pen for it, as large as the
    /// month's name where `calendar.title` states no size.
    fn step(&self, ui: &mut egui::Ui, step: Step, name: &str) -> egui::Response {
        let rtl = self.look.rtl();
        if let Some((icon, tinted)) = self.icon(ui, step.icon(rtl)) {
            let button = Button::new(icon)
                .kind(ButtonKind::Tool)
                .image_tint_follows_icon_color(tinted);
            return named(ui.add(button), name);
        }
        // egui_extras' own step (`datepicker/popup.rs`), pointing as the icon would
        let text = match step.icon(rtl) {
            "arrow-left-double" => "<<<",
            "arrow-left" => "<<",
            "arrow-right" => ">>",
            _ => ">>>",
        };
        // in the month's and the year's letters beside it where the theme states no size of their
        // own: a tool bar's label may be a title's, as material-3's
        let title = self.title(ui);
        let stated = |title: &TextStyle| title.stated.contains(TextStated::SIZE_PX);
        let text = if title.style.as_ref().is_some_and(stated) {
            egui::RichText::new(text)
        } else {
            title.plain(text)
        };
        let button = Button::new(text).kind(ButtonKind::Tool).unlined();
        named(ui.add(button), name)
    }

    /// The row above the days: the date a button of it, the month's menu or the year's field
    /// goes to from `date`.
    fn navigation(
        &self,
        ui: &mut egui::Ui,
        width: f32,
        date: Date,
        state: &mut State,
    ) -> Option<Date> {
        let labels = &self.picker.labels;
        let taken = state.widths.navigation;
        let mut to = None;
        // the room between the groups, the two steps back, the month and the year, the two steps
        // on, where the theme states the table's placement (`DateTablePlacement::group_gap`,
        // kde-more.md K187), and in a group none; else one gap between any two controls
        let gap = self.look.group_gap();
        let apart = self.look.apart().x;
        let mut sum = gap + gap + apart + apart + apart;
        self.row(ui, width, |ui| {
            ui.add_space((0.5 * (width - taken)).max(0.0));
            // each button measured by the box it takes, its margin round its frame
            let mut step = |ui: &mut egui::Ui, step: Step, name: &str| {
                let laid = ui.scope(|ui| self.step(ui, step, name));
                if laid.inner.clicked() {
                    to = step.from(date);
                }
                sum += laid.response.rect.width();
            };
            step(ui, Step::YearBack, &labels.previous_year);
            ui.add_space(apart);
            step(ui, Step::MonthBack, &labels.previous_month);
            ui.add_space(gap);
            let months = ui.scope(|ui| self.months(ui, date, state));
            let (chosen, drop) = months.inner;
            ui.add_space(apart);
            let years = ui.scope(|ui| self.years(ui, date, drop, state));
            ui.add_space(gap);
            step(ui, Step::MonthOn, &labels.next_month);
            ui.add_space(apart);
            step(ui, Step::YearOn, &labels.next_year);
            sum += months.response.rect.width() + years.response.rect.width();
            to = to.or(chosen).or(years.inner);
        });
        state.widths.navigation = sum;
        to
    }

    /// The month's or the year's button, `calendar.title` in its text.
    fn title(&self, ui: &egui::Ui) -> Letters {
        let title = self.themed.map(|(_, r)| r.calendar.title.clone());
        let own = ui.visuals().text_color();
        Letters::of(ui, self.themed.map(|(atlas, _)| atlas), title.as_ref(), own)
    }

    /// The month of `date` and, where it is open, the menu of the months over it: the date with
    /// the month chosen, and the height of the button's frame.
    fn months(&self, ui: &mut egui::Ui, date: Date, state: &mut State) -> (Option<Date>, f32) {
        let picker = self.picker;
        let title = self.title(ui);
        let current = usize::try_from(date.month().saturating_sub(1)).ok();
        let name = current.and_then(|at| picker.months.get(at));
        let name = name.map_or("", String::as_str);
        let widest = picker
            .months
            .iter()
            .map(|name| title.size(ui, name).x)
            .fold(0.0, f32::max);
        let padding = scope::open(ui, Role::Toolbar, true, |ui| ui.spacing().button_padding.x);
        let button = Button::new(title.rich(name))
            .kind(ButtonKind::Tool)
            .unlined()
            .min_size(egui::vec2(padding + widest + padding, 0.0));
        let button = text::settled(ui, title.style.as_ref(), |ui| ui.add(button));
        button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name));
        let button = button.on_native_hover_text(&picker.labels.month);
        let height = button.rect.height();
        let fresh = button.clicked() && !state.month_open;
        if button.clicked() {
            state.month_open = fresh;
        }
        if !state.month_open {
            return (None, height);
        }
        // KDE's month menu (K927, K945): its left edge at the button's, from right to left too,
        // the current month's row centred down the button (its top 4 below the button's top, a
        // row 29 high on a button 37 high)
        let at = egui::pos2(
            button.rect.left(),
            button.rect.center().y - state.month_drop,
        );
        // on the screen, as egui takes a position to lay a popup at: the calendar's layer may be
        // moved (K558)
        let at = ui
            .ctx()
            .layer_transform_to_global(ui.layer_id())
            .map_or(at, |moved| moved.mul_pos(at));
        let mut open = true;
        let mut chosen = None;
        let menu = self.id.with("months");
        let popup = menu_popup(ui, &button, menu)
            .kind(egui::PopupKind::Menu)
            .layout(egui::Layout::top_down_justified(egui::Align::Min));
        // over the button under `KDatePicker` (K927, K945); else egui's own place under it
        let popup = if self.kdate_picker() {
            popup.at_position(at).align(egui::RectAlign::BOTTOM_START)
        } else {
            popup
        };
        let popup = popup
            .open_bool(&mut open)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClick);
        if self.kdate_picker() && !fresh {
            keyboard::given(ui.ctx(), || month_menu_keys(ui.ctx()));
        }
        let laid = popup.get_popup_rect();
        let inner = popup.show(|ui| {
            register_popup(ui, Role::Menu);
            let mut drop = None;
            for (at, name) in picker.months.iter().enumerate() {
                let row = ui.add(menu::Item::new(name.as_str()));
                if Some(at) == current {
                    drop = Some(row.rect.center().y);
                    if fresh && self.kdate_picker() {
                        row.request_focus();
                    }
                }
                if row.clicked() {
                    chosen = Some(at);
                }
            }
            drop
        });
        if let Some((inner, laid)) = inner.as_ref().zip(laid) {
            // on whole device pixels as KDE's Qt puts a popup on X11 (K558)
            let layer = inner.response.layer_id;
            native_theme_egui::place_popup(ui.ctx(), layer, ui.layer_id(), laid.min);
        }
        if let Some(inner) = inner
            && let Some(top) = inner.inner
        {
            state.month_drop = top - inner.response.rect.top();
        }
        state.month_open = open && chosen.is_none();
        keep(ui.ctx(), menu, state.month_open);
        let to = chosen.zip(current).and_then(|(to, from)| {
            let months = i64::try_from(to)
                .ok()?
                .checked_sub(i64::try_from(from).ok()?)?;
            months_on(date, months)
        });
        (to, height)
    }

    /// The year of `date` and, where it is open, the field that takes another: the date in that
    /// year. The field stands under the button in a menu's panel, or in the theme's raised box as
    /// far under the button's top as the month's button, `drop`, is high (K241).
    fn years(&self, ui: &mut egui::Ui, date: Date, drop: f32, state: &mut State) -> Option<Date> {
        let title = self.title(ui);
        let year = date.year().to_string();
        let button = Button::new(title.rich(year.as_str()))
            .kind(ButtonKind::Tool)
            .unlined()
            .selected(state.year.is_some());
        let button = text::settled(ui, title.style.as_ref(), |ui| ui.add(button))
            .on_native_hover_text(&self.picker.labels.year);
        let width = button.rect.width();
        let fresh = button.clicked() && state.year.is_none();
        if button.clicked() {
            state.year = fresh.then(|| year.clone());
        }
        let mut text = state.year.take()?;
        let id = self.id.with("year");
        let mut open = true;
        let mut to = None;
        let popup = self.id.with("years");
        let raised = self.themed.and_then(|(_, r)| YearBox::of(r));
        let panel = if raised.is_some() {
            let (x, align) = if self.look.rtl() {
                (button.rect.right(), egui::RectAlign::BOTTOM_END)
            } else {
                (button.rect.left(), egui::RectAlign::BOTTOM_START)
            };
            egui::Popup::from_response(&button)
                .id(popup)
                .frame(egui::Frame::NONE)
                .at_position(egui::pos2(x, button.rect.top() + drop))
                .align(align)
                .gap(0.0)
        } else {
            let r = self.themed.map(|(_, r)| r);
            menu_popup(ui, &button, popup).frame(menu_frame(ui, r))
        };
        panel
            .kind(egui::PopupKind::Popup)
            .open_bool(&mut open)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                register_popup(ui, Role::Menu);
                popups::no_menu(ui.ctx(), popup);
                let response = match &raised {
                    Some(raised) => raised.show(ui, id, &mut text),
                    None => field::single_line(ui, id, &mut text, width).0,
                };
                let response = response.accessible_name(&self.picker.labels.year);
                if fresh {
                    field::select_all(ui.ctx(), id, &text);
                }
                if field::entered(ui, &response) {
                    let year = text.trim().parse().ok();
                    to = year.and_then(|year| in_year(date, year));
                    if to.is_none() {
                        field::select_all(ui.ctx(), id, &text);
                    }
                }
            });
        if open && to.is_none() {
            state.year = Some(text);
        }
        keep(ui.ctx(), popup, state.year.is_some());
        to
    }

    /// The row under the days: the date its button, its typed text or its weeks go to from
    /// `date`, and the date taken.
    fn bottom(
        &self,
        ui: &mut egui::Ui,
        width: f32,
        date: Date,
        state: &mut State,
    ) -> (Option<Date>, Option<Date>) {
        let picker = self.picker;
        let before = state.widths;
        let apart = self.look.apart().x;
        let (mut to, mut taken) = (None, None);
        state.widths.jump = 0.0;
        self.row(ui, width, |ui| {
            // the button and the drop-down measured by the boxes they take, each frame's margin
            // round it
            if let Some((icon, tinted)) = self.icon(ui, "go-jump-today") {
                let button = Button::new(icon).image_tint_follows_icon_color(tinted);
                let laid = ui.scope(|ui| named(ui.add(button), &picker.labels.today));
                ui.add_space(apart);
                state.widths.jump = laid.response.rect.width() + apart;
                if laid.inner.clicked() {
                    to = self.today;
                }
            }
            let mut text = match &state.typed {
                Some(typed) => typed.clone(),
                None => (picker.format)(date),
            };
            let id = self.id.with("date");
            let room = (width - state.widths.jump - before.weeks).max(0.0);
            let (response, fits) = field::single_line(ui, id, &mut text, room);
            let response = response.accessible_name(&picker.labels.date);
            // a text being typed makes the calendar no wider
            if state.typed.is_none() {
                state.widths.field = fits;
            }
            if response.changed() {
                state.typed = Some(text.clone());
            }
            if field::entered(ui, &response) {
                taken = (picker.parse)(&text).filter(|date| (picker.choosable)(*date));
                if taken.is_none() {
                    ui.memory_mut(|m| m.request_focus(id));
                }
            }
            if state.typed.is_some() && !ui.memory(|m| m.has_focus(id)) {
                // a text left half typed is dropped, the date shown again
                state.typed = None;
                ui.ctx().request_repaint();
            }
            ui.add_space(apart);
            let laid = ui.scope(|ui| self.weeks(ui, date));
            let (week, response) = laid.inner;
            to = to.or(week);
            state.widths.weeks = apart + laid.response.rect.width();
            state.weeks = Some(response.id);
        });
        (to, taken)
    }

    /// The drop-down of the weeks of `date`'s year: the day of the chosen week on `date`'s
    /// weekday.
    fn weeks(&self, ui: &mut egui::Ui, date: Date) -> (Option<Date>, egui::Response) {
        let picker = self.picker;
        let label = |day: Date| {
            let week = day.iso_week_date();
            let mut label = (picker.week_label)(week.week());
            if week.year() != date.year() {
                label.push('*');
            }
            label
        };
        let weeks = weeks_of(date);
        let shown = weeks.iter().position(|day| same_week(*day, date));
        let mut chosen = shown.unwrap_or(weeks.len());
        let response = ComboBox::from_id_salt(self.id.with("weeks")).show_index(
            ui,
            &mut chosen,
            weeks.len(),
            |row| weeks.get(row).map(|day| label(*day)).unwrap_or_default(),
        );
        let to = weeks.get(chosen).filter(|_| response.changed()).copied();
        let name = format!("{}: {}", picker.labels.week, label(date));
        (to, response.accessible_name(name))
    }
}

/// Whether `a` and `b` are in one ISO 8601 week.
fn same_week(a: Date, b: Date) -> bool {
    let (a, b) = (a.iso_week_date(), b.iso_week_date());
    a.year() == b.year() && a.week() == b.week()
}

/// The weeks of `date`'s year as KDE's week box lists them (kde-more.md K1055): one a week of
/// ISO 8601, from the week holding 1 January to the one holding 31 December, each the day of
/// that week on `date`'s weekday, so the first and the last may fall in a year next to it.
pub(crate) fn weeks_of(date: Date) -> Vec<Date> {
    let monday = |day: Date| {
        days_on(
            day,
            i64::from(day.weekday().to_monday_zero_offset()).saturating_neg(),
        )
    };
    let (Some(first), Some(last)) = (monday(date.first_of_year()), monday(date.last_of_year()))
    else {
        return Vec::new();
    };
    let weekday = i64::from(date.weekday().to_monday_zero_offset());
    std::iter::successors(Some(first), |day| {
        days_on(*day, WEEK).filter(|d| *d <= last)
    })
    .filter_map(|day| days_on(day, weekday))
    .collect()
}

/// The fills the calendar reads of the theme `r` that egui cannot paint, each a
/// [`Note::Unmapped`] at its home.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    grid::noted(r, unmapped);
    panel::noted(r, unmapped);
    day::noted(r, unmapped);
    year_box::noted(r, unmapped);
}
