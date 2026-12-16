//! The date field (0.8.3 spec, the gpui part, G12, 2990): the calendar's
//! cells and colours, its ways to another date, and its keys.

use std::cell::RefCell;
use std::rc::Rc;

use jiff::civil::{Date, Weekday, date};
use native_theme::{Edges, ListQuery, ResolvedTheme};

use super::overlay::{fill_on, fills, press, settle, shown};
use super::*;
use crate::widgets::{DateField, DateFieldEvent, DateFieldState, DateLocale};

/// A Wednesday long past, so no day near it is ever today. 1 December 2020 is a Tuesday, so the grid goes from 30
/// November to 10 January; 13 and 20 December are Sundays.
const CHOSEN: Date = date(2020, 12, 16);

/// The field's state and the dates it told of.
struct Field {
    state: Entity<DateFieldState>,
    told: Rc<RefCell<Vec<Date>>>,
}

impl Field {
    fn date(&self, cx: &mut VisualTestContext) -> Option<Date> {
        cx.update(|_, cx| self.state.read(cx).date())
    }

    fn is_open(&self, cx: &mut VisualTestContext) -> bool {
        cx.update(|_, cx| self.state.read(cx).is_open())
    }

    /// The date its calendar is at.
    fn at(&self, cx: &mut VisualTestContext) -> Option<Date> {
        cx.update(|_, cx| self.state.read(cx).calendar().read(cx).date().start())
    }
}

/// A window with a closed field at [`CHOSEN`] under `r`.
fn closed<'a>(
    cx: &'a mut TestAppContext,
    r: Option<&ResolvedTheme>,
    locale: DateLocale,
) -> (&'a mut VisualTestContext, Field) {
    let kept: Rc<RefCell<Option<Entity<DateFieldState>>>> = Rc::default();
    let told = Rc::new(RefCell::new(Vec::new()));
    let (keep, tell) = (kept.clone(), told.clone());
    let build: Build = Box::new(move |window, cx| {
        let state = keep
            .borrow_mut()
            .get_or_insert_with(|| {
                let locale = locale.clone();
                let state = cx.new(|cx| {
                    DateFieldState::new(window, cx)
                        .with_date(CHOSEN)
                        .with_locale(locale)
                });
                let tell = tell.clone();
                cx.subscribe(&state, move |_, _, event, _| {
                    let DateFieldEvent::Change(date) = event;
                    tell.borrow_mut().push(*date);
                })
                .detach();
                state
            })
            .clone();
        div()
            .size_full()
            // Room over the month's button for the year's eleven others.
            .pt(px(330.))
            .child(
                div()
                    .w(px(200.))
                    .child(DateField::new(&state).id("date").w_full()),
            )
            .into_any_element()
    });
    let cx = match r {
        Some(r) => window_with_preset_resolved(cx, r, build),
        None => window_with(cx, None, build),
    };
    let state = kept.borrow().clone().expect("the window was drawn");
    (cx, Field { state, told })
}

/// [`closed`], opened by a press.
fn opened<'a>(
    cx: &'a mut TestAppContext,
    r: Option<&ResolvedTheme>,
    locale: DateLocale,
) -> (&'a mut VisualTestContext, Field) {
    let (cx, field) = closed(cx, r, locale);
    click(cx, "date");
    assert!(field.is_open(cx), "a press opens it");
    assert!(shown(cx, "native-calendar"));
    (cx, field)
}

fn kde() -> ResolvedTheme {
    preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
}

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
}

/// `b` less `[top, right, bottom, left]`.
fn within(b: Bounds<Pixels>, by: Edges) -> Bounds<Pixels> {
    Bounds {
        origin: gpui::point(b.origin.x + px(by.left), b.origin.y + px(by.top)),
        size: gpui::size(
            b.size.width - px(by.left + by.right),
            b.size.height - px(by.top + by.bottom),
        ),
    }
}

/// The highlight `list.highlight` states at `state`.
fn highlight(r: &ResolvedTheme, state: WidgetState) -> Option<gpui::Hsla> {
    crate::fill_color(&r.list.highlight(ListQuery::new(state)))
}

/// The names' row is filled as the window, the days as a view, and a line of
/// the view's text colour lies in the row's last pixel row.
#[gpui::test]
fn the_names_row_is_the_windows_over_a_line(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let (cx, _) = opened(cx, Some(&r), DateLocale::default());
        let names = bounds(cx, "native-calendar-names");
        let line = bounds(cx, "native-calendar-line");
        let days = bounds(cx, "native-calendar-days");
        let colour = |c: Option<native_theme::Color>| c.map(crate::hsla);
        assert_eq!(fill_on(cx, names), colour(r.colors.window.background));
        assert_eq!(fill_on(cx, line), colour(r.colors.view.foreground));
        assert_eq!(fill_on(cx, days), colour(r.colors.view.background));
        assert_eq!(line.size.height, px(1.));
        assert_eq!(line.bottom(), names.bottom());
        assert_eq!(line.size.width, names.size.width);
        assert_eq!(days.top(), names.bottom());
    }
}

/// The chosen day has the focused highlight whether the grid has the focus
/// or not, the day under the pointer the hovered one, and both lie 2 and 1
/// inside their cells.
#[gpui::test]
fn chosen_and_hovered_are_the_focused_looks_without_focus(cx: &mut TestAppContext) {
    let r = kde();
    let margin = r
        .calendar
        .highlight_margin
        .expect("kde-breeze states the margin");
    assert_eq!(margin, Edges::new(1., 2., 1., 2.));
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    let chosen = within(bounds(cx, "native-day-2020-12-16"), margin);
    let want = highlight(&r, WidgetState::SELECTED);
    assert!(want.is_some());
    assert_eq!(fill_on(cx, chosen), want, "the grid focused");
    focus_next(cx);
    redraw(cx);
    assert_eq!(fill_on(cx, chosen), want, "the focus elsewhere");

    let cell = bounds(cx, "native-day-2020-12-18");
    let day = within(cell, margin);
    let visible = |c: Option<gpui::Hsla>| c.filter(|c| c.a > 0.0);
    assert_eq!(visible(fill_on(cx, day)), None, "another day has none");
    // In the cell and outside the highlight.
    let corner = cell.origin + gpui::point(px(0.5), px(0.5));
    cx.simulate_mouse_move(corner, None, Modifiers::default());
    settle(cx);
    let want = highlight(&r, WidgetState::HOVER);
    assert!(want.is_some());
    assert_eq!(fill_on(cx, day), want, "under the pointer");
}

/// A row is `calendar.cell_min_height` high, the seven columns are equal and
/// share the calendar's width, and where the fields are unstated the row is
/// a list's and the highlight's distance `list.highlight`'s margin.
#[gpui::test]
fn the_cell_follows_the_calendars_fields(cx: &mut TestAppContext) {
    let stated = kde();
    let mut taller = kde();
    taller.calendar.cell_min_height = Some(31.);
    taller.calendar.highlight_margin = Some(Edges::new(3., 5., 4., 6.));
    let mut bare = kde();
    bare.calendar.cell_min_height = None;
    bare.calendar.highlight_margin = None;
    // Its row states no height: the text's line and the room round it.
    let row = bare.list.row(ListQuery::new(WidgetState::NONE));
    assert_eq!(row.min_size[1], None);
    let [top, _, bottom, _] = crate::padding_of(&row).map(Option::unwrap_or_default);
    let text = bare.list.item_label(ListQuery::new(WidgetState::NONE));
    let height = text.line_height + top + bottom;
    let own = bare.list.highlight(ListQuery::new(WidgetState::SELECTED));
    let own = own.margin;
    for (r, height, margin) in [
        (
            &stated,
            stated.calendar.cell_min_height,
            stated.calendar.highlight_margin,
        ),
        (&taller, Some(31.), taller.calendar.highlight_margin),
        (&bare, Some(height), None),
    ] {
        let (cx, _) = opened(cx, Some(r), DateLocale::default());
        let days = bounds(cx, "native-calendar-days");
        let first = bounds(cx, "native-day-2020-11-30");
        let last = bounds(cx, "native-day-2021-01-10");
        assert_eq!(Some(first.size.height), height.map(px));
        assert_eq!(first.origin, days.origin, "Monday comes first");
        assert_eq!(last.bottom_right(), days.bottom_right());
        let seventh = days.size.width / 7.;
        assert!((first.size.width - seventh).abs() <= px(0.5));
        assert!((last.size.width - seventh).abs() <= px(0.5));
        let names = bounds(cx, "native-calendar-names");
        assert_eq!(names.size.height, first.size.height);

        let margin = margin.unwrap_or(own);
        let chosen = within(bounds(cx, "native-day-2020-12-16"), margin);
        assert_eq!(fill_on(cx, chosen), highlight(r, WidgetState::SELECTED));
    }
}

/// `calendar.cell_extra_width` widens the column its names need.
#[gpui::test]
fn a_column_is_wider_than_its_name_by_the_stated_width(cx: &mut TestAppContext) {
    let long = || {
        DateLocale::default().day_names(
            [
                "Wednesday",
                "Wednesday",
                "Wednesday",
                "Wednesday",
                "Wednesday",
                "Wednesday",
                "Wednesday",
            ]
            .map(SharedString::new_static),
        )
    };
    let mut none = kde();
    none.calendar.cell_extra_width = Some(0.);
    let mut more = kde();
    more.calendar.cell_extra_width = Some(10.);
    let mut widths = Vec::new();
    for r in [&none, &more] {
        let (cx, _) = opened(cx, Some(r), long());
        widths.push(bounds(cx, "native-day-2020-11-30").size.width);
    }
    let [narrow, wide] = widths[..] else {
        panic!("two widths");
    };
    assert_eq!(wide - narrow, px(10.));
}

/// The week begins on the application's day, and a month beginning on it
/// has a week of the month before over it.
#[gpui::test]
fn the_week_begins_on_the_locales_day(cx: &mut TestAppContext) {
    let r = kde();
    let locale = DateLocale::default().first_weekday(Weekday::Tuesday);
    let (cx, _) = opened(cx, Some(&r), locale);
    let days = bounds(cx, "native-calendar-days");
    let first = bounds(cx, "native-day-2020-11-24");
    assert_eq!(first.origin, days.origin);
}

/// The month's menu opens with the current month's row over the button and
/// goes to the chosen one, the day held within it; the year's field goes to
/// the year typed, and stays for what is no year. Neither closes the
/// calendar or chooses a date.
#[gpui::test]
fn the_month_menu_and_the_year_field_set_the_date(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, field) = opened(cx, Some(&r), DateLocale::default());
    cx.update(|window, cx| {
        field.state.update(cx, |s, cx| {
            s.set_date(Some(date(2020, 12, 31)), window, cx);
        });
    });
    redraw(cx);
    click(cx, "native-month");
    assert!(shown(cx, "native-months"), "the menu opens");
    let button = bounds(cx, "native-month");
    let row = bounds(cx, "native-months-11");
    assert_eq!(row.top(), button.top(), "December lies over the button");
    click(cx, "native-months-1");
    assert!(!shown(cx, "native-months"));
    assert!(field.is_open(cx), "the calendar stays");
    assert_eq!(field.at(cx), Some(date(2020, 2, 29)));

    click(cx, "native-year");
    assert!(shown(cx, "native-year-field"), "the field opens");
    press(cx, "backspace");
    press(cx, "enter");
    assert!(shown(cx, "native-year-field"), "no year keeps it open");
    press(cx, "escape");
    assert!(!shown(cx, "native-year-field"), "Escape leaves it");
    assert!(field.is_open(cx), "and not the calendar");
    click(cx, "native-year");
    cx.simulate_input("2031");
    press(cx, "enter");
    assert!(!shown(cx, "native-year-field"));
    assert_eq!(field.at(cx), Some(date(2031, 2, 28)));
    assert!(field.told.borrow().is_empty(), "no date was chosen");

    press(cx, "escape");
    assert!(!field.is_open(cx), "Escape closes the calendar");
    assert_eq!(field.date(cx), Some(date(2020, 12, 31)), "as it was");
}

/// A press on the month's button while its menu is open, and one beside the
/// year's field, close those alone.
#[gpui::test]
fn a_press_beside_an_inner_popup_closes_it_alone(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, field) = opened(cx, Some(&r), DateLocale::default());
    for (button, popup) in [
        ("native-month", "native-months"),
        ("native-year", "native-year-field"),
    ] {
        click(cx, button);
        assert!(shown(cx, popup));
        cx.simulate_click(gpui::point(px(900.), px(700.)), Modifiers::default());
        settle(cx);
        assert!(!shown(cx, popup), "{popup} is closed");
        assert!(field.is_open(cx), "{popup}: the calendar stays");
    }
    cx.simulate_click(gpui::point(px(900.), px(700.)), Modifiers::default());
    settle(cx);
    assert!(!field.is_open(cx), "then the calendar");
}

/// The arrows go a month and back; without an icon theme's files the
/// months' have the theme's arrow and the years' are not there.
#[gpui::test]
fn the_arrows_go_a_month(cx: &mut TestAppContext) {
    let mut r = kde();
    r.icons.set = native_theme::icons::IconSet::Material;
    let (cx, field) = opened(cx, Some(&r), DateLocale::default());
    assert!(!shown(cx, "native-year-back"));
    assert!(!shown(cx, "native-year-on"));
    assert!(!shown(cx, "native-today"));
    click(cx, "native-month-back");
    assert_eq!(field.at(cx), Some(date(2020, 11, 16)));
    click(cx, "native-month-on");
    click(cx, "native-month-on");
    assert_eq!(field.at(cx), Some(date(2021, 1, 16)));
    assert!(field.is_open(cx));
}

/// The bottom row: a typed date is taken by Enter and closes the calendar,
/// what is none is left; a week goes to its day of the same name.
#[gpui::test]
fn the_bottom_row_sets_a_typed_date_and_a_week(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, field) = opened(cx, Some(&r), DateLocale::default());
    // The weeks of 2020: 1 January is a Wednesday of week 1, so the list has
    // weeks 1 to 53 in turn.
    click(cx, "native-weeks");
    press(cx, "up");
    press(cx, "enter");
    assert!(field.is_open(cx), "a week closes the list alone");
    assert_eq!(field.at(cx), Some(date(2020, 12, 9)));

    click(cx, "native-date-line");
    press(cx, "ctrl-a");
    cx.simulate_input("no date");
    press(cx, "enter");
    assert!(field.is_open(cx), "what is no date is left");
    press(cx, "ctrl-a");
    cx.simulate_input("2021-03-04");
    press(cx, "enter");
    assert!(!field.is_open(cx), "a date closes it");
    assert_eq!(field.date(cx), Some(date(2021, 3, 4)));
    assert_eq!(*field.told.borrow(), [date(2021, 3, 4)]);
}

/// The weeks are listed by every seventh day from 1 January, and by 31
/// December where it alone lies in its week.
#[test]
fn the_weeks_of_a_year_are_all_listed() {
    use crate::widgets::date_field::week_starts;
    for (year, count, last) in [
        (2020, 53, date(2020, 12, 30)),
        (2021, 53, date(2021, 12, 31)),
        // A leap year from a Sunday on: 30 December is the last seventh
        // day, 31 December a Monday.
        (2012, 54, date(2012, 12, 31)),
    ] {
        let starts = week_starts(year);
        assert_eq!(starts.len(), count, "{year}");
        assert_eq!(starts.first(), Some(&date(year, 1, 1)), "{year}");
        assert_eq!(starts.last(), Some(&last), "{year}");
    }
}

/// The grid's keys move the calendar's date, Enter takes it, and a press on
/// a day takes that one; a refused day is taken by neither.
#[gpui::test]
fn the_grids_keys_move_and_enter_takes(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, field) = opened(cx, Some(&r), DateLocale::default());
    for (key, want) in [
        ("up", date(2020, 12, 9)),
        ("left", date(2020, 12, 8)),
        ("down", date(2020, 12, 15)),
        ("right", date(2020, 12, 16)),
        ("+", date(2020, 12, 17)),
        ("-", date(2020, 12, 16)),
        ("right", date(2020, 12, 17)),
    ] {
        press(cx, key);
        assert_eq!(field.at(cx), Some(want), "{key}");
    }
    assert_eq!(field.date(cx), Some(CHOSEN), "nothing is taken yet");
    press(cx, "n");
    let today = cx.update(|_, cx| field.state.read(cx).calendar().read(cx).today());
    assert_eq!(field.at(cx), Some(today));
    press(cx, "enter");
    assert!(!field.is_open(cx));
    assert_eq!(field.date(cx), Some(today));

    cx.update(|window, cx| {
        field.state.update(cx, |s, cx| {
            s.set_date(Some(CHOSEN), window, cx);
            s.calendar().clone().update(cx, |calendar, cx| {
                let refused = date(2020, 12, 17);
                let matcher = gpui_base::Matcher::custom(move |day| *day == refused);
                calendar.set_disabled_matcher(matcher, window, cx);
            });
        });
    });
    redraw(cx);
    press(cx, "space");
    assert!(field.is_open(cx), "Space opens it");
    press(cx, "right");
    assert_eq!(field.at(cx), Some(CHOSEN), "a refused day is not gone to");
    click(cx, "native-day-2020-12-17");
    assert!(field.is_open(cx), "nor taken by a press");
    click(cx, "native-day-2021-01-02");
    assert!(!field.is_open(cx));
    assert_eq!(field.date(cx), Some(date(2021, 1, 2)));
}

/// The closed field's keys (kde-more.md K187, KDateComboBox).
#[gpui::test]
fn the_closed_fields_keys_step_the_date(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, field) = closed(cx, Some(&r), DateLocale::default());
    focus_next(cx);
    for (key, want) in [
        ("up", date(2020, 12, 17)),
        ("down", CHOSEN),
        ("pageup", date(2021, 1, 16)),
        ("pagedown", CHOSEN),
    ] {
        press(cx, key);
        assert_eq!(field.date(cx), Some(want), "{key}");
    }
    assert_eq!(field.told.borrow().len(), 4);
    for key in ["space", "alt-down", "f4"] {
        press(cx, key);
        assert!(field.is_open(cx), "{key} opens it");
        press(cx, "escape");
        assert!(!field.is_open(cx), "{key}");
        let handle = cx.update(|_, cx| gpui::Focusable::focus_handle(field.state.read(cx), cx));
        assert!(cx.update(|window, _| handle.is_focused(window)), "{key}");
    }
}

/// Without a theme the calendar is drawn in gpui-component's colours and
/// works the same.
#[gpui::test]
fn without_a_theme_the_calendar_is_components(cx: &mut TestAppContext) {
    let (cx, field) = opened(cx, None, DateLocale::default());
    let day = bounds(cx, "native-day-2020-12-16");
    let primary = cx.update(|_, cx| gpui_component::ActiveTheme::theme(cx).primary);
    assert_eq!(fill_on(cx, day), Some(primary));
    assert!(!fills(cx).is_empty());
    click(cx, "native-day-2020-12-20");
    assert_eq!(field.date(cx), Some(date(2020, 12, 20)));
}

/// The text of the calendar, on GPUI Fast alone: gpui's test API gives no
/// glyph.
#[cfg(feature = "gpui-fast")]
mod text {
    use super::*;

    /// The colours of the glyphs over `name` and whether each is bold.
    fn glyphs(cx: &mut VisualTestContext, name: &'static str) -> Vec<(gpui::Hsla, bool)> {
        let b = bounds(cx, name);
        cx.update(|window, _| {
            let scale = window.scale_factor();
            let area = b.scale(scale);
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(g, c)| area.contains(&g.center()) && c.a > 0.0)
                .map(|(g, c)| (c, g.size.height > g.size.width))
                .collect()
        })
    }

    fn painted(base: &TestAppContext) -> TestAppContext {
        TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        )
    }

    /// Every glyph of `name` is `want`, bold or not.
    fn all(cx: &mut VisualTestContext, name: &'static str, want: gpui::Hsla, bold: bool) {
        let found = glyphs(cx, name);
        assert!(!found.is_empty(), "{name} has text");
        assert!(
            found.iter().all(|found| *found == (want, bold)),
            "{name}: {found:?}, not {want:?} {bold}"
        );
    }

    fn label(r: &ResolvedTheme, state: WidgetState) -> gpui::Hsla {
        crate::text_color_of(&r.list.item_label(ListQuery::new(state)))
            .expect("kde-breeze states a row's text")
    }

    /// Sundays of the month, the chosen one too, take the holiday colour,
    /// other days their own.
    #[gpui::test]
    fn sundays_and_free_day_names_take_the_holiday_colour(base: &mut TestAppContext) {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(Preset::KdeBreeze, &ctx);
            let holiday = crate::hsla(r.calendar.holiday.expect("kde-breeze states it"));
            let window = crate::hsla(r.colors.window.foreground.expect("stated"));
            let mut app = painted(base);
            let (cx, field) = opened(&mut app, Some(&r), DateLocale::default());
            all(cx, "native-day-2020-12-13", holiday, false);
            all(
                cx,
                "native-day-2020-12-16",
                label(&r, WidgetState::SELECTED),
                false,
            );
            all(
                cx,
                "native-day-2020-12-15",
                label(&r, WidgetState::NONE),
                false,
            );
            let other = label(&r, WidgetState::DISABLED);
            all(cx, "native-day-2020-11-30", other, false);
            all(cx, "native-day-2021-01-03", other, false);
            let names = glyphs(cx, "native-calendar-names");
            assert!(names.iter().all(|(_, bold)| *bold), "the names are bold");
            let free = names.iter().filter(|(c, _)| *c == holiday).count();
            let plain = names.iter().filter(|(c, _)| *c == window).count();
            assert_eq!((plain, free), (15, 6), "Sat and Sun are free");
            for _ in 0..4 {
                press(cx, "right");
            }
            assert_eq!(field.at(cx), Some(date(2020, 12, 20)));
            all(cx, "native-day-2020-12-20", holiday, false);
        }
    }

    #[gpui::test]
    fn no_holiday_colour_where_unstated(base: &mut TestAppContext) {
        let mut r = kde();
        r.calendar.holiday = None;
        let window = crate::hsla(r.colors.window.foreground.expect("stated"));
        let mut app = painted(base);
        let (cx, _) = opened(&mut app, Some(&r), DateLocale::default());
        all(
            cx,
            "native-day-2020-12-13",
            label(&r, WidgetState::NONE),
            false,
        );
        all(cx, "native-calendar-names", window, true);
    }

    /// Today is bold in a visited link's colour; chosen, in the chosen
    /// day's.
    #[gpui::test]
    fn today_is_bold_in_a_visited_links_colour(base: &mut TestAppContext) {
        let mut r = kde();
        // A Sunday's colour would win over today's.
        r.calendar.holiday = None;
        let link = crate::text_color_of(&r.link.label(WidgetState::VISITED))
            .expect("kde-breeze states a visited link's colour");
        let mut app = painted(base);
        let (cx, field) = closed(&mut app, Some(&r), DateLocale::default());
        let today = cx.update(|_, cx| field.state.read(cx).calendar().read(cx).today());
        // Another day of today's month.
        let day = if today.day() == 1 { 2 } else { 1 };
        let other = Date::new(today.year(), today.month(), day).ok();
        cx.update(|window, cx| {
            field
                .state
                .update(cx, |s, cx| s.set_date(other, window, cx));
        });
        redraw(cx);
        click(cx, "date");
        let name: &'static str = Box::leak(format!("native-day-{today}").into_boxed_str());
        all(cx, name, link, true);
        press(cx, "n");
        all(cx, name, label(&r, WidgetState::SELECTED), true);
    }
}

#[cfg(all(target_os = "linux", feature = "system-icons"))]
mod by_name {
    use super::*;
    use crate::icon_fixture::{Child, in_child, run, write_scalable_theme};

    const BOX: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#da4453" d="M0 0h16v16H0z"/></svg>"##;

    /// The four arrows and today's button by name, the year's and today's
    /// gone where the icon theme has no such file.
    #[gpui::test]
    fn arrows_by_name_and_the_fallback_without_them(cx: &mut TestAppContext) {
        const NAME: &str =
            "widgets::tests::date_field::by_name::arrows_by_name_and_the_fallback_without_them";
        if !in_child() {
            let ran = run(NAME, Child::kde("named"), |icons| {
                let named = [
                    "arrow-left-double",
                    "arrow-left",
                    "arrow-right",
                    "arrow-right-double",
                    "go-jump-today",
                ]
                .map(|name| (name, BOX));
                write_scalable_theme(icons, "named", &named)?;
                write_scalable_theme(icons, "bare", &[])
            });
            assert!(ran.is_ok(), "{ran:?}");
            return;
        }
        let naming = |name: &str| {
            let mut r = kde();
            r.icons.theme = Some(name.to_owned().into());
            r
        };
        {
            let (cx, field) = opened(cx, Some(&naming("named")), DateLocale::default());
            for (button, icon, want) in [
                (
                    "native-year-back",
                    "native-icon-arrow-left-double",
                    date(2019, 12, 16),
                ),
                (
                    "native-month-back",
                    "native-icon-arrow-left",
                    date(2019, 11, 16),
                ),
                (
                    "native-month-on",
                    "native-icon-arrow-right",
                    date(2019, 12, 16),
                ),
                ("native-year-on", "native-icon-arrow-right-double", CHOSEN),
            ] {
                let (b, i) = (bounds(cx, button), bounds(cx, icon));
                assert!(b.contains(&i.center()), "{icon} is in {button}");
                assert_eq!(i.size, gpui::size(px(16.), px(16.)), "{icon}");
                click(cx, button);
                assert_eq!(field.at(cx), Some(want), "{button}");
            }
            click(cx, "native-today");
            let today = cx.update(|_, cx| field.state.read(cx).calendar().read(cx).today());
            assert_eq!(field.at(cx), Some(today));
            assert!(field.is_open(cx), "today is gone to, not taken");
        }
        let (cx, _) = opened(cx, Some(&naming("bare")), DateLocale::default());
        for gone in ["native-year-back", "native-year-on", "native-today"] {
            assert!(!shown(cx, gone), "{gone}");
        }
        for there in ["native-month-back", "native-month-on"] {
            assert!(shown(cx, there), "{there}");
        }
    }
}
