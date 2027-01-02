//! The date field (0.8.3 spec, the gpui part, G12, 2990): the calendar's
//! cells and colours, its ways to another date, and its keys.

use std::cell::RefCell;
use std::rc::Rc;

use jiff::civil::{Date, Weekday, date};
use native_theme::{Edges, ListQuery, ResolvedTheme};

use super::overlay::{fill_on, fills, later, press, settle, shown};
use super::*;
use crate::widgets::{DateField, DateFieldEvent, DateFieldState, DateLocale};

mod actions;
mod days;
mod low;
mod refused;

/// A Wednesday long past, so no day near it is ever today. 1 December 2020 is a Tuesday, so the grid goes from 30
/// November to 10 January; 13 and 20 December are Sundays.
const CHOSEN: Date = date(2020, 12, 16);

/// The days of the chosen day's week, 14 to 20 December 2020, by the
/// names the calendar's cells are tagged with.
const WEEK: [&str; 7] = [
    "native-day-2020-12-14",
    "native-day-2020-12-15",
    "native-day-2020-12-16",
    "native-day-2020-12-17",
    "native-day-2020-12-18",
    "native-day-2020-12-19",
    "native-day-2020-12-20",
];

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
        cx.update(|_, cx| Some(self.state.read(cx).shown()))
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
                    if let DateFieldEvent::Change(date) = event {
                        tell.borrow_mut().push(*date);
                    }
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
    assert!(shown(cx, "date-calendar"));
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

/// Where the theme states no room for a toolbar's button, the calendar's
/// arrows are gpui-component's, 2 rem square, in every preset.
#[gpui::test]
fn arrows_of_no_stated_room_are_gpui_components(base: &mut TestAppContext) {
    for (preset, r) in super::second_homes::roomless() {
        let mut app = base.clone();
        let (cx, _) = opened(&mut app, Some(&r), DateLocale::default());
        let side = cx.update(|window, _| window.rem_size()) * 2.;
        for name in ["native-month-back", "native-month-on"] {
            let arrow = bounds(cx, name).size;
            assert_eq!(arrow, gpui::size(side, side), "{preset:?}, {name}");
        }
    }
}

/// macOS' width of a toolbar's button of an image alone (MAC-60.59) is not
/// the calendar's arrows': they are as wide as where the theme states none.
#[gpui::test]
fn the_arrows_are_not_as_wide_as_macos_tool_button(base: &mut TestAppContext) {
    for preset in [Preset::MacosGoldenGate, Preset::MacosMonterey] {
        let stated = preset_resolved(preset, &ThemeContext::light());
        assert!(stated.toolbar.image_button_width.is_some(), "{preset:?}");
        let mut unstated = stated.clone();
        unstated.toolbar.image_button_width = None;
        let [with, without] = [&stated, &unstated].map(|r| {
            let mut app = base.clone();
            let (cx, _) = opened(&mut app, Some(r), DateLocale::default());
            ["native-month-back", "native-month-on"].map(|name| bounds(cx, name).size)
        });
        assert_eq!(with, without, "{preset:?}");
    }
}

/// The highlight `list.highlight` states at `state`.
fn highlight(r: &ResolvedTheme, state: WidgetState) -> Option<gpui::Hsla> {
    crate::fill_color(&r.list.highlight(ListQuery::new(state)))
}

/// The calendar is in `menu.panel`'s frame, its fill and its line; it leaves
/// over `menu.exit_transition`, 600 ms ease-out quart (K59): half way its
/// opacity is 1 - (1 - 0.5^4) = 0.0625. With a curve nothing can draw it
/// keeps the frame and is gone at once, and the theme's transition is named.
#[gpui::test]
fn the_calendar_is_in_the_menus_panel_and_fades_out(cx: &mut TestAppContext) {
    let r = kde();
    let want = crate::fill_color(&r.menu.panel(WidgetState::NONE));
    assert!(want.is_some_and(|c| c.a == 1.0), "an opaque fill: {want:?}");
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    let panel = bounds(cx, "date-calendar");
    assert_eq!(fill_on(cx, panel), want, "the panel's fill");
    let line = crate::stroke_color_of(&r.menu.panel(WidgetState::NONE));
    assert!(line.is_some(), "kde-breeze states a line");
    assert!(
        quads_round(cx, panel, 0.)
            .iter()
            .any(|q| q.border_widths.top.0 > 0. && Some(q.border_color) == line),
        "the panel's line"
    );

    activate_key(cx, "escape");
    redraw(cx);
    later(cx, 300);
    let half = fill_on(cx, panel);
    assert!(
        half.is_some_and(|c| (c.a - 0.0625).abs() < 0.002),
        "half way out: {half:?}"
    );
    later(cx, 300);
    later(cx, 1);
    assert!(!shown(cx, "date-calendar"), "gone after 600 ms");
    assert!(crate::widgets::transitions_unmapped(&r).is_empty());
}

/// The calendar opens in `calendar.popup`'s panel, not `menu.panel`'s:
/// with `calendar.popup` filled in the selection's colour, the panel takes
/// it. Where `calendar.popup` states nothing, as macos-tahoe's, the panel is
/// the menu's, not gpui-component's popover, padded 0.75 rem inside its line
/// as gpui-component pads its own, and `DateField::unmapped` names neither.
#[gpui::test]
fn the_calendar_opens_in_calendar_popups_panel(cx: &mut TestAppContext) {
    use native_theme::Paint;
    let menu = crate::fill_color(&kde().menu.panel(WidgetState::NONE));
    let mut r = kde();
    assert!(
        crate::widgets::DateField::unmapped(&r).is_empty(),
        "kde-breeze states the popup and the year's width"
    );
    let selection = crate::fill_color(&r.list.highlight(ListQuery::new(WidgetState::SELECTED)));
    assert!(
        selection.is_some() && selection != menu,
        "precondition: {selection:?}, {menu:?}"
    );
    if let Paint::Solid(colour) = r.list.highlight(ListQuery::new(WidgetState::SELECTED)).fill {
        r.calendar.popup.fill = Paint::Solid(colour);
    }
    let mut first = cx.clone();
    let (open, _) = opened(&mut first, Some(&r), DateLocale::default());
    let panel = bounds(open, "date-calendar");
    assert_eq!(fill_on(open, panel), selection, "calendar.popup's fill");

    let mut r = preset_resolved(Preset::MacosTahoe, &ThemeContext::light());
    assert!(r.calendar.popup.stated.is_empty(), "precondition");
    // macOS 26 fills a menu and a popover alike.
    r.popover.panel.fill = Paint::Solid(r.colors.accent.fill);
    let homes: Vec<_> = crate::widgets::DateField::unmapped(&r)
        .iter()
        .map(crate::Unmapped::home)
        .collect();
    assert!(!homes.contains(&"calendar.popup") && !homes.contains(&"menu.panel"));
    let own = r.menu.panel(WidgetState::NONE);
    let menu = crate::fill_color(&own);
    let (open, _) = opened(cx, Some(&r), DateLocale::default());
    let popover = open.update(|_, cx| gpui_component::ActiveTheme::theme(cx).popover);
    assert!(
        menu.is_some() && menu != Some(popover),
        "precondition: {menu:?}"
    );
    let panel = bounds(open, "date-calendar");
    assert_eq!(fill_on(open, panel), menu, "menu.panel's fill");
    let line = crate::stroke_width_of(&own)
        .or_else(|| crate::stroke_width_of(&r.popover.panel))
        .unwrap_or_default();
    let room = open.update(|window, _| f32::from(window.rem_size()) * 0.75) + line;
    let grid = bounds(open, "native-calendar-grid");
    let got = f32::from(grid.left() - panel.left());
    assert!((got - room).abs() <= 0.51, "{got} beside the days");
}

/// The review of gpui round 37j: a `calendar.popup` whose frame gpui cannot
/// draw (infinite corners) is named by `DateField::unmapped`, as
/// `MenuLook::of` names such a `menu.panel`.
#[test]
fn an_undrawable_calendar_popup_is_named() {
    let mut r = kde();
    r.calendar.popup.corners.radius = native_theme::CornerRadius::Uniform(f32::INFINITY);
    r.calendar.popup.stated |= native_theme::PartStated::CORNERS;
    let homes: Vec<_> = crate::widgets::DateField::unmapped(&r)
        .iter()
        .map(crate::Unmapped::home)
        .collect();
    assert_eq!(homes, ["calendar.popup"]);
}

/// The review of gpui round 24, S1 (K558): on X11, under kde-breeze's
/// `layout.popup_placement`, the open calendar is placed by the connector's
/// `QtPlaced`, so it moves by `global_rounded_shift` of its place in the
/// window; at some scale of 0.75, 1.25, 1.5 and 1.75 that shift is not 0.
/// Elsewhere it stays.
#[gpui::test]
fn the_calendar_lies_where_kdes_qt_puts_it_on_x11(cx: &mut TestAppContext) {
    use crate::widgets::popup::{global_rounded_shift, take_x11_in_test};
    let r = kde();
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    let mut moved = false;
    for scale in [0.75_f32, 1.25, 1.5, 1.75] {
        take_x11_in_test(false);
        cx.simulate_scale_factor_change(scale);
        settle(cx);
        let laid = bounds(cx, "date-calendar").origin;
        take_x11_in_test(true);
        redraw(cx);
        let placed = bounds(cx, "date-calendar").origin;
        take_x11_in_test(false);
        let window = cx.update(|window, _| window.bounds().origin);
        let shift = global_rounded_shift(laid, window, scale).expect("a shift");
        let near = |a: Pixels, b: Pixels| (f32::from(a) - f32::from(b)).abs() < 1e-3;
        assert!(
            near(placed.x - laid.x, shift.x) && near(placed.y - laid.y, shift.y),
            "{scale}: moved by {:?}, Qt's {shift:?}",
            placed - laid
        );
        moved |= shift != gpui::point(px(0.0), px(0.0));
    }
    assert!(moved, "a scale where Qt's place differs");
}

/// A leaving transition whose curve nothing can draw takes no look with it.
#[gpui::test]
fn an_undrawable_transition_keeps_the_panel(cx: &mut TestAppContext) {
    let mut r = kde();
    if let Some(t) = &mut r.menu.exit_transition {
        t.timing = native_theme::Timing::Steps(0);
    }
    let homes: Vec<_> = crate::widgets::transitions_unmapped(&r)
        .iter()
        .map(crate::Unmapped::home)
        .collect();
    assert_eq!(homes, ["menu.exit_transition"]);
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    let panel = bounds(cx, "date-calendar");
    assert_eq!(
        fill_on(cx, panel),
        crate::fill_color(&r.menu.panel(WidgetState::NONE))
    );
    activate_key(cx, "escape");
    redraw(cx);
    assert!(!shown(cx, "date-calendar"), "gone at once");
}

/// Every way in and out a panel of ours plays is named by its home where
/// nothing can draw its curve.
#[gpui::test]
fn every_undrawable_way_in_and_out_is_named(_: &mut TestAppContext) {
    use native_theme::{ComboBoxRule, MenuRule, PartPatch, ResolvedTheme, ThemePatch, Transition};
    type Spoil = fn(&mut ResolvedTheme, Transition);
    fn fades(t: Transition) -> PartPatch {
        PartPatch::new().transition(Some(t))
    }
    let cases: [(&str, Spoil); 15] = [
        ("menu.panel.transition", |r, t| {
            r.apply_patch(&ThemePatch::new().menu(MenuRule::new().panel(fades(t))));
        }),
        ("menu.exit_transition", |r, t| {
            r.menu.exit_transition = Some(t)
        }),
        ("combo_box.list.transition", |r, t| {
            r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().list(fades(t))));
        }),
        ("combo_box.list_exit_transition", |r, t| {
            r.combo_box.list_exit_transition = Some(t);
        }),
        ("popover.panel.transition", |r, t| {
            r.popover.panel.transition = Some(t);
        }),
        ("popover.exit_transition", |r, t| {
            r.popover.exit_transition = Some(t);
        }),
        ("tooltip.panel.transition", |r, t| {
            r.tooltip.panel.transition = Some(t);
        }),
        ("tooltip.exit_transition", |r, t| {
            r.tooltip.exit_transition = Some(t);
        }),
        ("dialog.entrance_fade_transition", |r, t| {
            r.dialog.entrance_fade_transition = Some(t);
        }),
        ("scrollbar.reveal_transition", |r, t| {
            r.scrollbar.reveal_transition = Some(t);
        }),
        ("scrollbar.hide_transition", |r, t| {
            r.scrollbar.hide_transition = Some(t);
        }),
        ("dialog.scrim_transition", |r, t| {
            r.dialog.scrim_transition = Some(t);
        }),
        ("dialog.exit_transition", |r, t| {
            r.dialog.exit_transition = Some(t);
        }),
        ("focus_ring.transition", |r, t| {
            r.focus_ring.transition = Some(t);
        }),
        ("focus_ring.exit_transition", |r, t| {
            r.focus_ring.exit_transition = Some(t);
        }),
    ];
    let undrawable = Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: native_theme::Timing::Steps(0),
    };
    for (home, spoil) in cases {
        let mut r = kde();
        spoil(&mut r, undrawable);
        let named: Vec<_> = crate::widgets::transitions_unmapped(&r)
            .iter()
            .map(crate::Unmapped::home)
            .collect();
        assert_eq!(named, [home]);
    }
}

/// Nor does the panel's own: the calendar, a menu and a list's rows keep
/// what the theme states of them, and the transitions are named.
#[gpui::test]
fn an_undrawable_fade_of_a_part_keeps_its_look(cx: &mut TestAppContext) {
    use native_theme::{ListRule, MenuRule, PartPatch, ThemePatch, Timing, Transition};
    let slack = PartPatch::new().transition(Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Spring {
            mass: 1.0,
            stiffness: 0.0,
            damping: 1.0,
        },
    }));
    let patch = ThemePatch::new()
        .menu(MenuRule::new().panel(slack.clone()))
        .list(ListRule::new().highlight(slack));
    let mut r = kde();
    r.apply_patch(&patch);
    let homes: Vec<_> = crate::widgets::transitions_unmapped(&r)
        .iter()
        .map(crate::Unmapped::home)
        .collect();
    assert_eq!(
        homes,
        ["menu.panel.transition", "list.highlight.transition"]
    );
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    let panel = bounds(cx, "date-calendar");
    assert_eq!(
        fill_on(cx, panel),
        crate::fill_color(&r.menu.panel(WidgetState::NONE))
    );
    let chosen = bounds(cx, "native-day-2020-12-16");
    let want = highlight(&r, WidgetState::SELECTED);
    assert!(want.is_some(), "kde-breeze states it");
    assert!(
        fills(cx)
            .iter()
            .any(|(b, fill)| chosen.contains(&b.center()) && Some(*fill) == want),
        "the chosen day's highlight"
    );
}

/// Each of two fields in one parent has a fade of its own: the second opens
/// visibly while the first leaves.
#[gpui::test]
fn two_fields_in_one_parent_open_on_their_own(cx: &mut TestAppContext) {
    let r = kde();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|window, cx| {
            let field = |name: &'static str, window: &mut Window, cx: &mut App| {
                let state = window.use_keyed_state(name, cx, |window, cx| {
                    DateFieldState::new(window, cx).with_date(CHOSEN)
                });
                DateField::new(&state).id(name)
            };
            div()
                .size_full()
                .pt(px(330.))
                .flex()
                .gap(px(400.))
                .child(field("one", window, cx))
                .child(field("two", window, cx))
                .into_any_element()
        }),
    );
    click(cx, "one");
    assert!(shown(cx, "one-calendar"));
    click(cx, "one");
    assert!(!shown(cx, "one-calendar"));
    click(cx, "two");
    assert!(!shown(cx, "one-calendar"), "the other stays closed");
    let panel = bounds(cx, "two-calendar");
    assert_eq!(
        fill_on(cx, panel),
        crate::fill_color(&r.menu.panel(WidgetState::NONE)),
        "opaque"
    );
    click(cx, "native-month");
    assert!(shown(cx, "native-menu-panel-0"));
}

/// The right end of the names' row KDE's date table gives its ground and
/// line at `scale`, in device pixels of the window: `names_end_column` of
/// the row's width and its left edge from the panel's outer left (K334).
fn names_end_at(cx: &mut VisualTestContext, scale: f32) -> f32 {
    let names = bounds(cx, "native-calendar-names");
    let panel = bounds(cx, "date-calendar");
    let rtl = cx.update(|_, cx| gpui_base::LayoutDirection::global(cx).is_rtl());
    let width = f64::from(f32::from(names.size.width));
    let x0 = f64::from(f32::from(names.left() - panel.left()));
    let end = crate::widgets::date_field::names_end_column(width, x0, rtl, f64::from(scale));
    f32::from(panel.left()) * scale + end as f32
}

/// The same at scale 1, in logical pixels: the row's right end, or a pixel
/// before it (K265, K269).
fn names_end_at_one(cx: &mut VisualTestContext) -> Pixels {
    px(names_end_at(cx, 1.0))
}

/// K334 (1): the last device column KDE's date table paints the names'
/// ground and line in, against `names_end_column`, at every reading of
/// scales 1 (dark), 1.25, 1.5 and 2 (light), both ways.
#[test]
fn the_names_end_follows_k334_at_every_scale() {
    use crate::widgets::date_field::names_end_column;
    // (scale, right to left, width, x0, the last device column)
    let ltr = |scale: f64, lasts: [f64; 13]| {
        let cases = [
            (285.0, 0.0),
            (286.0, 0.0),
            (291.0, 0.0),
            (298.0, 0.0),
            (300.0, 0.0),
            (284.0, 240.0),
            (286.0, 10.0),
            (286.0, 11.0),
            (289.0, 8.0),
            (289.0, 9.0),
            (284.0, 0.0),
            (287.0, 0.0),
            (290.0, 0.0),
        ];
        cases
            .into_iter()
            .zip(lasts)
            .map(move |((w, x0), last)| (scale, false, w, x0, last))
    };
    let rtl = |scale: f64, lasts: [f64; 6]| {
        let widths = [286.0, 293.0, 285.0, 284.0, 287.0, 290.0];
        widths
            .into_iter()
            .zip(lasts)
            .map(move |(w, last)| (scale, true, w, 0.0, last))
    };
    let rows = ltr(
        1.0,
        [
            284.0, 285.0, 289.0, 296.0, 298.0, 523.0, 295.0, 295.0, 296.0, 296.0, 282.0, 286.0,
            289.0,
        ],
    )
    .chain(rtl(1.0, [284.0, 291.0, 284.0, 283.0, 286.0, 289.0]))
    .chain(ltr(
        1.25,
        [
            355.0, 356.0, 362.0, 371.0, 373.0, 653.0, 368.0, 370.0, 370.0, 371.0, 353.0, 357.0,
            361.0,
        ],
    ))
    .chain(rtl(1.25, [356.0, 365.0, 355.0, 353.0, 357.0, 361.0]))
    .chain(ltr(
        1.5,
        [
            426.0, 427.0, 435.0, 445.0, 448.0, 784.0, 442.0, 444.0, 444.0, 445.0, 424.0, 429.0,
            433.0,
        ],
    ))
    .chain(rtl(1.5, [427.0, 438.0, 426.0, 424.0, 429.0, 433.0]))
    .chain(ltr(
        2.0,
        [
            568.0, 570.0, 580.0, 594.0, 598.0, 1046.0, 590.0, 592.0, 592.0, 594.0, 566.0, 572.0,
            578.0,
        ],
    ))
    .chain(rtl(2.0, [570.0, 584.0, 568.0, 566.0, 572.0, 578.0]));
    let mut count = 0;
    for (scale, rtl, width, x0, last) in rows {
        count += 1;
        assert_eq!(
            names_end_column(width, x0, rtl, scale),
            last + 1.0,
            "{width} wide at {x0}, scale {scale}, right to left {rtl}"
        );
    }
    assert_eq!(count, 76, "every reading");
}

/// K265 (1) and K269 (1): at scale 1 KDE's date table ends the names'
/// ground and line a pixel before its right end at these widths and left
/// edges, and at the others runs them to it; every scale-1 row measured.
#[test]
fn the_names_end_at_scale_one_follows_k265_and_k269() {
    use crate::widgets::date_field::names_end_column;
    let names_short_at_scale_one =
        |width: f64, x0: f64, rtl: bool| names_end_column(width, x0, rtl, 1.0) < x0 + width;
    // (width, x0, right to left, short)
    let rows = [
        // K265
        (283.0, 0.0, false, false),
        (284.0, 0.0, false, true),
        (287.0, 0.0, false, false),
        (290.0, 0.0, false, false),
        (283.0, 1.0, true, false),
        (284.0, 0.0, true, false),
        (287.0, 0.0, true, false),
        (290.0, 0.0, true, false),
        // K269
        (285.0, 0.0, false, false),
        (286.0, 0.0, false, false),
        (291.0, 0.0, false, true),
        (298.0, 0.0, false, true),
        (300.0, 0.0, false, true),
        (286.0, 0.0, true, true),
        (293.0, 0.0, true, true),
        (285.0, 0.0, true, false),
        (284.0, 240.0, false, false),
        (286.0, 10.0, false, false),
        (286.0, 11.0, false, true),
        (289.0, 8.0, false, false),
        (289.0, 9.0, false, true),
    ];
    for (width, x0, rtl, short) in rows {
        assert_eq!(
            names_short_at_scale_one(width, x0, rtl),
            short,
            "{width} wide at {x0}, right to left {rtl}"
        );
    }
}

/// Below scale 1, every reading of KDE's date table that could be set (kde-more.md
/// K356; probes P18, P21a and P21d, K365, K367, K382, K383 and K400;
/// `names_row_below_one.txt`): 832 cases at 0.9, 0.8, 0.75, 0.7, 0.6 and 0.5, among
/// them tops at a fraction of a device pixel and P21a's, chosen where two orders of
/// the end's sum part, and 156 at 0.4, 0.3 and 0.2, light and dark, both ways. The last
/// device column of the names' ground on its last whole row and of the line, which
/// ends with it, in 35 cases below 0.5 the table's own last column (the ruling's
/// part 2, CHILD), where the cells' end lies one past; at the first cell's second
/// column the ground's first and last rows without the line, the line's row and the
/// ground's share under it, to 0.03: all as the cells lay them (`names_below_one`),
/// the table's top counted from its window's. The rows are as high as the probes'
/// window made KDE's table at the scale ([`probe_row`]: 167 / 7 at 0.4 to 0.2,
/// 169 / 7 at 0.5 and 0.6); with rows of 24, as gpui lays the calendar's, the 156
/// readings at 0.4, 0.3 and 0.2 put the line a row lower. One case at 0.2 is not
/// taken: its reading is not of one line (`UNREAD`).
#[test]
fn below_scale_one_the_names_row_ends_and_lies_where_kdes_does() {
    let number = |text: &str| text.parse::<f64>().expect("a number");
    // Its line read on three rows, ending on 56, 56 and 58, its ground to 8
    // and its line on 9, where its dark twin reads one row, 7 to 10 and 11.
    const UNREAD: &str = "light 0.2 rtl 289 8 ";
    let (mut cases, mut readings, mut unread) = (0, 0, 0);
    let fixture = include_str!("names_row_below_one.txt");
    for case in fixture.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = case.split(' ').collect();
        let [
            _,
            scale,
            direction,
            width,
            x0,
            top,
            ground,
            lines,
            first,
            last,
            row,
            under,
        ] = fields.as_slice()
        else {
            panic!("a case of twelve fields: {case}");
        };
        let scale = number(scale);
        let rtl = *direction == "rtl";
        if case.starts_with(UNREAD) {
            unread += 1;
            continue;
        }
        let read = names_cells_read(
            scale,
            number(width),
            number(x0),
            number(top),
            probe_row(scale),
            rtl,
        );
        for last in std::iter::once(*ground).chain(lines.split(',')) {
            readings += 1;
            assert_eq!(
                (number(last), read.0, read.1),
                (number(ground), number(ground), number(ground)),
                "{case}: the ground's and the line's ends"
            );
        }
        assert_eq!(
            (read.2, read.3, read.4),
            (number(first), number(last), number(row)),
            "{case}: the rows"
        );
        assert!(
            (read.5 - number(under)).abs() <= 0.03,
            "{case}: the ground under the line {}",
            read.5
        );
        cases += 1;
    }
    assert_eq!(
        (cases, readings, unread),
        (987, 1974, 1),
        "every reading but one"
    );
}

/// K730: in KDE's popup the date table keeps its hint at every scale,
/// seven rows of 24 (168 high) at 0.2 to 1, where the picker as a window
/// follows its window's rounding (K488). gpui's calendar lays its rows of
/// the stated 24, the names' row and each week's, on whole device pixels
/// (limits, 'gpui lays each length on a device pixel'): KDE's popup rows
/// where 24 s is whole (0.25, 0.5, 0.75, 1), 25 at 0.2 and 0.4,
/// 23⅓ at 0.3 and 0.6, 24 2/7 at 0.7, 23.75 at 0.8, 24 4/9 at 0.9.
#[gpui::test]
fn in_the_popup_the_calendars_rows_are_24_on_whole_device_pixels(cx: &mut TestAppContext) {
    let r = kde();
    let row = r
        .calendar
        .cell_min_height
        .expect("kde-breeze states the row");
    assert_eq!(row, 24.0, "K730's rows");
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    for scale in [0.2_f32, 0.25, 0.3, 0.4, 0.5, 0.6, 0.7, 0.75, 0.8, 0.9, 1.0] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let names = bounds(cx, "native-calendar-names");
        let days = bounds(cx, "native-calendar-days");
        let monday = bounds(cx, "native-day-2020-12-14");
        let device = row * scale;
        let laid = (device.abs() - 0.5).ceil().copysign(device) / scale;
        let whole = (device - device.round()).abs() < 1e-4;
        assert_eq!(
            whole,
            laid == row,
            "{scale}: KDE's rows where 24 s is whole"
        );
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        let got = [
            f32::from(names.size.height),
            f32::from(monday.size.height),
            f32::from(days.bottom() - names.top()),
        ];
        assert!(
            got.iter()
                .zip([laid, laid, 7.0 * laid])
                .all(|(g, w)| near(*g, w)),
            "{scale}: the names' row, a week's and the table {got:?}, not rows of {laid}"
        );
    }
}

/// A row of KDE's date table as the probes' window made it at the scale
/// `scale`: a seventh of the table, 7 (h + 6) + r(r(s × Wh) / s) − Wh high,
/// r(v) = floor(v + 0.5), the probes' 10 pt rows h + 6 = 24 high in their
/// host window of Wh 291 (kde-more.md K488, which gives every known reading:
/// 167 at 0.2 to 0.4, 169 at 0.5 and 0.6, 168 at 0.7 to 0.9). The same
/// picker in another window is another height, and in KDE's popup rows of
/// 24 at every scale (K730); gpui's calendar keeps its own rows.
fn probe_row(scale: f64) -> f64 {
    const ROWS: f64 = 7.0 * 24.0;
    const WINDOW: f64 = 291.0;
    let r = |v: f64| (v + 0.5).floor();
    (ROWS + r(r(scale * WINDOW) / scale) - WINDOW) / 7.0
}

#[test]
fn the_probe_rows_are_k488s() {
    for (scale, table) in [
        (0.2, 167.0),
        (0.3, 167.0),
        (0.4, 167.0),
        (0.5, 169.0),
        (0.6, 169.0),
        (0.7, 168.0),
        (0.75, 168.0),
        (0.8, 168.0),
        (0.9, 168.0),
    ] {
        assert_eq!(probe_row(scale), table / 7.0, "{scale}");
    }
}

/// The shares of the view's ground, the names' ground and the line at
/// device pixel `x`, `y` after `layers`, each laid over what is under it.
fn laid(layers: &[crate::widgets::date_field::Layer], x: f64, y: f64) -> [f64; 3] {
    use crate::widgets::date_field::Ink;
    let mut shares = [1.0, 0.0, 0.0];
    for layer in layers {
        if layer.left <= x && x <= layer.right && layer.top <= y && y <= layer.bottom {
            for share in &mut shares {
                *share *= 1.0 - layer.alpha;
            }
            let ink = match layer.ink {
                Ink::Ground => 1,
                Ink::Line => 2,
            };
            shares[ink] += layer.alpha;
        }
    }
    shares
}

/// What the names' cells give for a case of `names_row_below_one.txt`, the
/// rows `height` high: the last column holding the ground on the last whole
/// ground row, the last holding the line, and at the first cell's second
/// column the first and last rows wholly ground, the line's row and the
/// ground's share under the line.
fn names_cells_read(
    scale: f64,
    width: f64,
    x0: f64,
    top: f64,
    height: f64,
    rtl: bool,
) -> (f64, f64, f64, f64, f64, f64) {
    let layers = crate::widgets::date_field::names_below_one(scale, width, x0, top, height, rtl);
    let column = (scale * x0 + 0.5).floor() + 1.0;
    let rows =
        ((scale * top).floor() - 2.0) as i64..=((scale * (top + height)).ceil() + 2.0) as i64;
    let whole: Vec<f64> = rows
        .clone()
        .map(|y| y as f64)
        .filter(|&y| {
            let [_, ground, ink] = laid(&layers, column, y);
            ground > 0.98 && ink == 0.0
        })
        .collect();
    let line = rows
        .map(|y| y as f64)
        .find(|&y| laid(&layers, column, y)[2] > 0.0)
        .unwrap_or(f64::NAN);
    let [view, ground, _] = laid(&layers, column, line);
    let under = ground / (view + ground).max(f64::EPSILON);
    let first = whole.first().copied().unwrap_or(f64::NAN);
    let last = whole.last().copied().unwrap_or(f64::NAN);
    let right = (0..=(scale * (x0 + width)).ceil() as i64 + 2)
        .map(|x| x as f64)
        .filter(|&x| laid(&layers, x, last)[1] > 0.0)
        .fold(f64::NAN, f64::max);
    let line_end = (0..=(scale * (x0 + width)).ceil() as i64 + 2)
        .map(|x| x as f64)
        .filter(|&x| laid(&layers, x, line)[2] > 0.0)
        .fold(f64::NAN, f64::max);
    (right, line_end, first, last, line, under)
}

/// Below 0.5 the line under the names lies on ceil(s × c) − 1, c = the table's
/// top + 23 (probe F2, K424 and K425: the table at 37 + dy, dy 0 to 3; the
/// recorded line's device y 23.94, 24.34, 25.14 at 0.4, 17.96, 18.26, 18.86 at
/// 0.3 and 11.97, 12.17, 12.57 at 0.2 for dy 0, 1 and 3, its row the floor; dy 2
/// by the form, which fits all 72 readings on the line's own row): the cells
/// laid in rows as high as the probes' window made KDE's table there
/// (`names_below_one`, [`probe_row`]) put it there, both ways.
#[test]
fn below_half_scale_the_names_line_lies_where_kdes_does() {
    for (scale, rows) in [
        (0.4, [23., 24., 24., 25.]),
        (0.3, [17., 18., 18., 18.]),
        (0.2, [11., 12., 12., 12.]),
    ] {
        for (dy, row) in rows.into_iter().enumerate() {
            for rtl in [false, true] {
                let top = 37. + dy as f64;
                let read = names_cells_read(scale, 300.0, 0.0, top, probe_row(scale), rtl);
                assert_eq!(read.4, row, "dy {dy} at {scale}, right to left {rtl}");
            }
        }
    }
}

/// Below 1 the names' row is painted as its cells lay it (`names_below_one`),
/// in rows as high as gpui lays the names' row, counted from the panel's
/// corner: at 0.75, 0.5 and 0.3, in rows of four heights, every device
/// column of the names' area in the line's row and the two above it shows the
/// view's ground, the names' ground and the line at the cells' shares, to 1.5
/// in 255 a channel; at 0.75 in rows 24 high the line's row a quarter in from
/// the first cell's left is #57595c in light, as KDE draws it (K187).
#[gpui::test]
fn below_scale_one_the_names_row_is_painted_as_its_cells(base: &mut TestAppContext) {
    use crate::widgets::date_field::names_below_one;
    let r = kde();
    let colour = |c: Option<native_theme::Color>| {
        c.map(crate::hsla)
            .map(gpui::Hsla::to_rgb)
            .expect("kde-breeze's")
    };
    let inks = [
        colour(r.colors.view.background),
        colour(r.colors.window.background),
        colour(r.colors.view.foreground),
    ];
    for scale in [0.75_f32, 0.5, 0.3] {
        let device = crate::widgets::frame::device_scale(scale);
        for height in [24.0_f32, 25.0, 26.0, 27.0] {
            let mut r = r.clone();
            r.calendar.cell_min_height = Some(height);
            let mut app = base.clone();
            let (cx, _) = opened(&mut app, Some(&r), DateLocale::default());
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let names = bounds(cx, "native-calendar-names");
            let panel = bounds(cx, "date-calendar").origin;
            let rtl = cx.update(|_, cx| gpui_base::LayoutDirection::global(cx).is_rtl());
            let at = |v: Pixels| f64::from(f32::from(v));
            let layers = names_below_one(
                device,
                at(names.size.width),
                at(names.left() - panel.x),
                at(names.top() - panel.y),
                at(names.size.height),
                rtl,
            );
            let quads = cx.update(|window, _| scene_read::scene_quads(window));
            let (left, top) = (at(panel.x) * device, at(panel.y) * device);
            let line = layers
                .iter()
                .find(|l| l.ink == crate::widgets::date_field::Ink::Line)
                .map(|l| l.top)
                .expect("a line");
            let columns = (at(names.left()) * device).round() as i64
                ..(at(names.right()) * device).round() as i64;
            let mut wrong = Vec::new();
            for y in [line - 2.0, line - 1.0, line] {
                for x in columns.clone() {
                    let x = (x as f64 - left).round();
                    let shares = laid(&layers, x, y);
                    let want = [
                        |c: gpui::Rgba| c.r,
                        |c: gpui::Rgba| c.g,
                        |c: gpui::Rgba| c.b,
                    ]
                    .map(|channel| {
                        (0..3)
                            .map(|ink| shares[ink] * f64::from(channel(inks[ink])))
                            .sum::<f64>()
                    });
                    let centre = gpui::point(
                        gpui::ScaledPixels((x + left) as f32 + 0.5),
                        gpui::ScaledPixels((y + top) as f32 + 0.5),
                    );
                    let shown = [
                        |c: gpui::Rgba| c.r,
                        |c: gpui::Rgba| c.g,
                        |c: gpui::Rgba| c.b,
                    ]
                    .map(|channel| {
                        quads
                            .iter()
                            .filter(|q| q.bounds.contains(&centre))
                            .filter_map(|q| q.background.as_solid())
                            .fold(0.0_f64, |under, c| {
                                let a = f64::from(c.a);
                                under * (1.0 - a) + f64::from(channel(c.to_rgb())) * a
                            })
                    });
                    if want
                        .iter()
                        .zip(shown)
                        .any(|(w, s)| (w - s).abs() > 1.5 / 255.0)
                    {
                        wrong.push((x, y, want, shown));
                    }
                }
            }
            assert!(
                wrong.is_empty(),
                "{scale}, rows {height} high: {} pixels off, the first {:?}",
                wrong.len(),
                wrong.first()
            );
            if scale == 0.75 && height == 24.0 {
                let x = (at(names.left() - panel.x) + at(names.size.width) / 28.0) * device;
                let shares = laid(&layers, x.floor(), line);
                let shown = [
                    |c: gpui::Rgba| c.r,
                    |c: gpui::Rgba| c.g,
                    |c: gpui::Rgba| c.b,
                ]
                .map(|channel| {
                    255.0
                        * (0..3)
                            .map(|ink| shares[ink] * f64::from(channel(inks[ink])))
                            .sum::<f64>()
                });
                let kde = [0x57_u8, 0x59, 0x5c].map(f64::from);
                assert!(
                    shown.iter().zip(kde).all(|(s, k)| (s - k).abs() <= 1.0),
                    "the line's row {shown:?}, KDE #57595c"
                );
            }
        }
    }
}

/// At 2.5 the line under the names, a pen 1 logical pixel wide centred 1
/// above the row's bottom, covers the device rows whose centres it covers
/// (kde-more.md K242): from 3.75 to 1.25 device rows above the row's
/// bottom, k, the three rows k − 4 to k − 2, where the line's box laid by
/// gpui gave two before review 15's M2 (review 16, minor 2).
#[gpui::test]
fn at_two_and_a_half_the_names_line_covers_three_device_rows(cx: &mut TestAppContext) {
    let scale = 2.5_f32;
    let r = kde();
    let line = r
        .colors
        .view
        .foreground
        .map(crate::hsla)
        .expect("kde-breeze's");
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    cx.simulate_scale_factor_change(scale);
    redraw(cx);
    let names = bounds(cx, "native-calendar-names");
    let bottom = (f32::from(names.bottom()) * scale).round();
    let area = names.scale(scale);
    let drawn: Vec<_> = cx.update(|window, _| {
        scene_read::scene_quads(window)
            .into_iter()
            .filter(|q| area.contains(&q.bounds.center()))
            .filter(|q| {
                q.background
                    .as_solid()
                    .is_some_and(|c| c.h == line.h && c.s == line.s && c.l == line.l)
            })
            .map(|q| (q.bounds.top().0, q.bounds.bottom().0))
            .collect()
    });
    assert_eq!(drawn, [(bottom - 4.0, bottom - 1.0)], "the line's rows");
}

/// At scale 1, in both directions and calendars of several widths, the
/// names' ground and line end where KDE's do ([`names_end_at_one`]), among
/// them one that ends short and one that does not; that both are among them
/// is checked only where the system's body face is static Noto Sans
/// Regular, else its reason is printed after "Noto Sans figures skipped:".
#[gpui::test]
fn at_scale_one_the_names_end_where_kdes_do(base: &mut TestAppContext) {
    let mut seen = [false; 2];
    for extra in [2.0_f32, 2.4, 3.1, 3.6, 4.3, 5.0, 14.3, 15.1, 16.7, 18.2] {
        for rtl in [false, true] {
            let mut r = kde();
            r.calendar.cell_extra_width = Some(extra);
            let mut app = base.clone();
            let (cx, _) = opened(&mut app, Some(&r), DateLocale::default());
            if rtl {
                cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
            }
            cx.simulate_scale_factor_change(1.0);
            redraw(cx);
            let names = bounds(cx, "native-calendar-names");
            let want = names_end_at_one(cx);
            if let Some(seen) = seen.get_mut(usize::from(want < names.right())) {
                *seen = true;
            }
            let colour = |c: Option<native_theme::Color>| c.map(crate::hsla);
            for (what, fill) in [
                ("ground", colour(r.colors.window.background)),
                ("line", colour(r.colors.view.foreground)),
            ] {
                let drawn = fills(cx)
                    .into_iter()
                    .filter(|(q, c)| Some(*c) == fill && names.contains(&q.center()))
                    .map(|(q, _)| q)
                    .next_back();
                assert_eq!(
                    drawn.map(|q| (q.left(), q.right())),
                    Some((names.left(), want)),
                    "extra {extra}, right to left {rtl}: the {what} in {names:?}"
                );
            }
        }
    }
    // The extras make both kinds of row out of Noto Sans's day names: in
    // another face the rows may all end alike.
    #[cfg(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    ))]
    if let Err(reason) = crate::widgets::bounding::tests::noto_sans() {
        println!("Noto Sans figures skipped: {reason}");
        return;
    }
    assert_eq!(seen, [true; 2], "a row that ends at its end and one short");
}

/// The names' row is filled as the window, the days as a view, and a line of
/// the view's text colour lies, at scale 1, in the row's last pixel row,
/// both ending where KDE's do (K242, K265, K269).
#[gpui::test]
fn the_names_row_is_the_windows_over_a_line(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let (cx, _) = opened(cx, Some(&r), DateLocale::default());
        cx.simulate_scale_factor_change(1.0);
        redraw(cx);
        let names = bounds(cx, "native-calendar-names");
        let line = Bounds::new(
            gpui::point(names.left(), names.bottom() - px(1.)),
            gpui::size(names.size.width, px(1.)),
        );
        let days = bounds(cx, "native-calendar-days");
        let colour = |c: Option<native_theme::Color>| c.map(crate::hsla);
        let end = names_end_at_one(cx);
        let short =
            |b: Bounds<Pixels>| Bounds::new(b.origin, gpui::size(end - b.left(), b.size.height));
        assert_eq!(
            fill_on(cx, short(names)),
            colour(r.colors.window.background)
        );
        assert_eq!(fill_on(cx, short(line)), colour(r.colors.view.foreground));
        assert_eq!(fill_on(cx, days), colour(r.colors.view.background));
        assert_eq!(days.top(), names.bottom());
    }
}

/// What KDE's date picker alone states is kde-breeze's alone
/// (`calendar.table_placement`, kde-more.md K133, K187, K242, K334): with
/// it unstated the weekdays' names are gpui-component's, at K334's scales
/// above and below 1, no ground and no line under them, so no end of them
/// is laid as Qt lays it; the rest stays the theme's, the chosen day on
/// `list.highlight` inside `calendar.highlight_margin` (the review of round
/// 27, M1).
#[gpui::test]
fn without_the_stated_placement_the_names_are_gpui_components(cx: &mut TestAppContext) {
    let mut r = kde();
    assert!(r.calendar.table_placement.is_some(), "precondition");
    r.calendar.table_placement = None;
    let colour = |c: Option<native_theme::Color>| c.map(crate::hsla);
    let (line, ground) = (
        colour(r.colors.view.foreground),
        colour(r.colors.window.background),
    );
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    for scale in [1.0_f32, 1.25, 1.5, 2.0, 0.75, 0.5] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let area = bounds(cx, "native-calendar-names").scale(scale);
        let quads = cx.update(|window, _| scene_read::scene_quads(window));
        let drawn = |colour: Option<gpui::Hsla>| {
            quads
                .iter()
                .any(|q| q.background.as_solid() == colour && area.contains(&q.bounds.center()))
        };
        assert!(
            !drawn(line) && !drawn(ground),
            "at {scale}: neither KDE's line nor its ground under the names"
        );
    }
    cx.simulate_scale_factor_change(1.0);
    redraw(cx);
    let primary = cx.update(|_, cx| gpui_component::ActiveTheme::theme(cx).primary);
    let margin = r
        .calendar
        .highlight_margin
        .expect("kde-breeze states the margin");
    let highlight = highlight(&r, WidgetState::SELECTED);
    assert!(highlight.is_some(), "kde-breeze fills the chosen day");
    let chosen = bounds(cx, "native-day-2020-12-16");
    assert_eq!(
        fill_on(cx, within(chosen, margin)),
        highlight,
        "the theme's box"
    );
    assert_ne!(fill_on(cx, chosen), Some(primary), "not gpui-component's");
}

/// K242: the line under the names is a pen of 1 centred one above the
/// names' row's bottom, on the device rows whose centre lies within it (one
/// or two above scale 1, by where the row lies); it and the names' ground
/// end where KDE's do at every scale ([`names_end_at`], K334), the ground at
/// the line's lower
/// edge, the rows below it the view's ground (K265, K269); the names
/// and the numbers are centred in their cell less one at the right and the
/// bottom, across to half a device pixel and down to one.
#[gpui::test]
fn the_names_line_and_the_text_follow_kdes_cell_less_one(cx: &mut TestAppContext) {
    let r = kde();
    let colour = |c: Option<native_theme::Color>| c.map(crate::hsla);
    let (line, ground) = (
        colour(r.colors.view.foreground),
        colour(r.colors.window.background),
    );
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    for scale in [1.0_f32, 1.25, 1.5, 2.0] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let names = bounds(cx, "native-calendar-names");
        let quads = cx.update(|window, _| scene_read::scene_quads(window));
        let on = |colour: Option<gpui::Hsla>| {
            let area = names.scale(scale);
            quads
                .iter()
                .filter(|q| q.background.as_solid() == colour && area.contains(&q.bounds.center()))
                .map(|q| q.bounds)
                .next_back()
        };
        let top = f32::from(names.top());
        let first = (scale * (top + 22.5) - 0.5).floor() + 1.0;
        let last = (scale * (top + 23.5) - 0.5).floor();
        let right = names_end_at(cx, scale).round();
        let drawn = on(line);
        assert!(drawn.is_some(), "at {scale}: no line");
        let Some(drawn) = drawn else { return };
        assert_eq!(
            (drawn.top().0, drawn.bottom().0, drawn.right().0.round()),
            (first, last + 1.0, right),
            "at {scale}: the line's device rows and its right end"
        );
        let filled = on(ground);
        assert!(
            filled.is_some_and(|b| b.right().0.round() == right && b.bottom().0 == last + 1.0),
            "at {scale}: the names' ground ends at {filled:?}, not at {right} and the line's \
             lower edge, {}",
            last + 1.0
        );
        // K265: the device rows below the line are the view's.
        let view = colour(r.colors.view.background);
        let under = on(view);
        assert!(
            under.is_some_and(|b| b.bottom().0 >= f32::from(names.bottom()) * scale),
            "at {scale}: the view's ground under the names' row {under:?}"
        );
        for name in ["native-day-2020-12-16", "native-calendar-name-0"] {
            let cell = bounds(cx, name);
            let text = bounds(
                cx,
                if name.starts_with("native-day") {
                    "native-day-text-2020-12-16"
                } else {
                    "native-calendar-name-text-0"
                },
            );
            // half a device pixel, and the rounding of f32 logical pixels;
            // down a device pixel, half by which the baseline's row lies from
            // the middle and half by which the line's box lies on a whole row
            // above it (the_calendars_texts_stand_on_kdes_baseline_rows)
            let half = 0.5 / scale + 1e-3;
            let one = 1.0 / scale + 1e-3;
            let less = 1.0;
            let (want_x, want_y) = (
                f32::from(cell.left()) + (f32::from(cell.size.width) - less) / 2.0,
                f32::from(cell.top()) + (f32::from(cell.size.height) - less) / 2.0,
            );
            assert!(
                (f32::from(text.center().x) - want_x).abs() <= half
                    && (f32::from(text.center().y) - want_y).abs() <= one,
                "at {scale}, {name}: the text's middle {:?}, not ({want_x}, {want_y})",
                text.center()
            );
        }
    }
}

/// K242 (3), K188 with the cell less one, 23 high: a name and a day stand
/// on the device row KDE's date table puts their baseline on,
/// floor(s × (top + (h − 1) / 2 + b) + 0.5), `b` the face's baseline below
/// the line's middle (`TextStyle::centre_baseline`), at 9, 10 and 13.5 pt
/// and at scales 1, 1.25, 1.5 and 2: the row gpui puts it on, its line
/// box's middle and `b` below, an origin's row rounded a half toward zero
/// (gpui 0.3.0 `window.rs`, `Window::paint_glyph`, one vertical variant),
/// and on GPUI Fast every glyph's own row.
#[gpui::test]
fn the_calendars_texts_stand_on_kdes_baseline_rows(base: &mut TestAppContext) {
    for points in [9.0_f32, 10.0, 13.5] {
        let r = super::rounding::baselines::breeze_spaced(points, 0);
        let text = r.list.item_label(ListQuery::new(WidgetState::NONE));
        let below = text.centre_baseline.expect("the theme states the baseline");
        #[cfg(feature = "gpui-fast")]
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(super::rounding::baselines::NotoSansLines),
        );
        #[cfg(not(feature = "gpui-fast"))]
        let mut app = base.clone();
        let (cx, _) = opened(&mut app, Some(&r), DateLocale::default());
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            for (cell, words) in [
                ("native-day-2020-12-16", "native-day-text-2020-12-16"),
                ("native-calendar-name-0", "native-calendar-name-text-0"),
            ] {
                let what = format!("{points} pt at {scale}, {words}");
                let cell = bounds(cx, cell);
                let laid = bounds(cx, words);
                let middle = f32::from(cell.top()) + (f32::from(cell.size.height) - 1.0) / 2.0;
                let kde = (scale * (middle + below) + 0.5).floor();
                let baseline =
                    scale * (f32::from(laid.top()) + f32::from(laid.size.height) / 2.0 + below);
                assert_eq!((baseline - 0.5).ceil(), kde, "{what}: gpui's row");
                #[cfg(feature = "gpui-fast")]
                {
                    let (left, right) = (
                        f32::from(laid.left()) * scale,
                        f32::from(laid.right()) * scale,
                    );
                    let rows: Vec<f32> = cx
                        .update(|window, _| scene_read::scene_glyphs(window))
                        .into_iter()
                        .filter(|(glyph, _)| left <= glyph.origin.x.0 && glyph.origin.x.0 < right)
                        .filter(|(glyph, _)| {
                            let y = glyph.origin.y.0 / scale;
                            f32::from(cell.top()) <= y && y < f32::from(cell.bottom())
                        })
                        .map(|(glyph, _)| glyph.origin.y.0)
                        .collect();
                    assert!(!rows.is_empty(), "{what}: no glyph");
                    assert!(
                        rows.iter().all(|&row| row == kde),
                        "{what}: the glyphs' rows {rows:?}, not {kde}"
                    );
                }
            }
        }
    }
}

/// K265, `calendar.highlight_margin`'s contract: a day's highlight, chosen
/// or under the pointer, lies the margin's left and top from the cell's left
/// and top edges, its width the column's (the days' width over seven, KDE's
/// table's width over seven, not gpui's laid cell) less the left and right
/// margins and its height the row's less the top and bottom ones, each
/// rounded to whole logical pixels, a half up; its fill is that box on
/// gpui's device pixels, each edge rounded a half toward zero (gpui
/// `Window::snap_bounds`). At scales 1, 1.25, 1.5 and 2, every day of a
/// week, in calendars of five widths, among them columns whose width less
/// the margins ends below a half, at or above one, and whole, and at scale 1
/// weeks whose laid cells differ in width, where KDE draws one size in all
/// seven columns.
#[gpui::test]
fn the_highlight_is_the_column_less_its_margin_made_whole(base: &mut TestAppContext) {
    // Below a half, at or above one, whole.
    let mut seen = [false; 3];
    let mut uneven = false;
    for extra in [2.0_f32, 14.3, 15.1, 16.7, 18.2] {
        let mut r = kde();
        r.calendar.cell_extra_width = Some(extra);
        let margin = r
            .calendar
            .highlight_margin
            .expect("kde-breeze states the margin");
        let height = r
            .calendar
            .cell_min_height
            .expect("kde-breeze states the row");
        let colours = [
            highlight(&r, WidgetState::SELECTED),
            highlight(&r, WidgetState::SELECTED | WidgetState::HOVER),
            highlight(&r, WidgetState::HOVER),
        ];
        assert!(
            colours.iter().all(Option::is_some),
            "kde-breeze fills the chosen and the hovered day"
        );
        let mut app = base.clone();
        let (cx, _) = opened(&mut app, Some(&r), DateLocale::default());
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let column = f32::from(bounds(cx, "native-calendar-days").size.width) / 7.0;
            let across = column - margin.left - margin.right;
            let down = height - margin.top - margin.bottom;
            let part = across - across.floor();
            let at = if part.abs() < 1e-3 || part > 1.0 - 1e-3 {
                2
            } else if part < 0.5 - 1e-3 {
                0
            } else {
                1
            };
            if let Some(seen) = seen.get_mut(at) {
                *seen = true;
            }
            let whole = |length: f32| (length + 0.5).floor();
            let device = |logical: f32| {
                let d = logical * scale;
                (d.abs() - 0.5).ceil().copysign(d) / scale
            };
            let mut widths = Vec::new();
            let mut laid = Vec::new();
            for name in WEEK {
                let cell = bounds(cx, name);
                laid.push(cell.size.width);
                cx.simulate_mouse_move(cell.center(), None, Modifiers::default());
                settle(cx);
                let left = f32::from(cell.left()) + margin.left;
                let top = f32::from(cell.top()) + margin.top;
                let want = [
                    device(left),
                    device(top),
                    device(left + whole(across)),
                    device(top + whole(down)),
                ];
                let drawn = fills(cx)
                    .into_iter()
                    .filter(|(q, colour)| {
                        colours.contains(&Some(*colour)) && cell.contains(&q.center())
                    })
                    .map(|(q, _)| q)
                    .next_back();
                let drawn =
                    drawn.map(|q| [q.left(), q.top(), q.right(), q.bottom()].map(f32::from));
                assert!(
                    drawn
                        .is_some_and(|got| got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-3)),
                    "extra {extra}, at {scale}, {name}: the highlight {drawn:?} in the cell {cell:?}, not {want:?}"
                );
                if let Some([left, _, right, _]) = drawn {
                    widths.push(right - left);
                }
            }
            if scale == 1.0 {
                uneven |= laid.iter().any(|w| *w != laid[0]);
                assert!(
                    widths.iter().all(|w| (w - whole(across)).abs() < 1e-3),
                    "extra {extra}: the highlights {widths:?} in cells {laid:?}, not all {}",
                    whole(across)
                );
            }
        }
    }
    assert_eq!(
        seen, [true; 3],
        "columns below a half, at or above one, and whole"
    );
    assert!(uneven, "a week whose laid cells differ in width");
}

/// The chosen day has the focused highlight whether the grid has the focus
/// or not, the day under the pointer the hovered one, and both lie 1 inside
/// their cells' top, 2 inside the left and the bottom and 3 inside the
/// right, in a cell of a whole width at scale 1 (K265).
#[gpui::test]
fn chosen_and_hovered_are_the_focused_looks_without_focus(cx: &mut TestAppContext) {
    let r = kde();
    let margin = r
        .calendar
        .highlight_margin
        .expect("kde-breeze states the margin");
    assert_eq!(margin, Edges::new(1., 3., 2., 2.));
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

/// A patch that changes the theme's face takes away the row height the
/// preset derived from it (`calendar.cell_min_height`, K187; core
/// `ResolvedTheme::apply_patch`): the row is then a list's, its text's line
/// and the room round it.
#[gpui::test]
fn a_face_patch_leaves_the_row_a_lists(cx: &mut TestAppContext) {
    let mut r = kde();
    r.apply_patch(&native_theme::ThemePatch::new().font_family("Some Other Sans"));
    assert_eq!(r.calendar.cell_min_height, None, "precondition");
    let row = r.list.row(ListQuery::new(WidgetState::NONE));
    assert_eq!(row.min_size[1], None, "precondition");
    let [top, _, bottom, _] = crate::padding_of(&row).map(Option::unwrap_or_default);
    let text = r.list.item_label(ListQuery::new(WidgetState::NONE));
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    let first = bounds(cx, "native-day-2020-11-30");
    assert_eq!(first.size.height, px(text.line_height + top + bottom));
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
    assert!(shown(cx, "native-menu-panel-0"), "the menu opens");
    let button = bounds(cx, "native-month");
    let row = bounds(cx, "native-menu-row-0-11");
    assert_eq!(row.top(), button.top(), "December lies over the button");
    click(cx, "native-menu-row-0-1");
    assert!(!shown(cx, "native-menu-panel-0"));
    assert!(field.is_open(cx), "the calendar stays");
    assert_eq!(field.at(cx), Some(date(2020, 2, 29)));

    click(cx, "native-year");
    assert!(shown(cx, "date-year-field"), "the field opens");
    press(cx, "backspace");
    press(cx, "enter");
    assert!(shown(cx, "date-year-field"), "no year keeps it open");
    press(cx, "escape");
    assert!(!shown(cx, "date-year-field"), "Escape leaves it");
    assert!(field.is_open(cx), "and not the calendar");
    click(cx, "native-year");
    cx.simulate_input("2031");
    press(cx, "enter");
    assert!(!shown(cx, "date-year-field"));
    assert_eq!(field.at(cx), Some(date(2031, 2, 28)));
    assert!(field.told.borrow().is_empty(), "no date was chosen");

    press(cx, "escape");
    assert!(!field.is_open(cx), "Escape closes the calendar");
    assert_eq!(field.date(cx), Some(date(2020, 12, 31)), "as it was");
}

/// Q7, K241: where the theme states the year's raised frame (kde-breeze),
/// the year's field is Breeze's box, not a menu's panel round a framed
/// field: square, filled `calendar.year_popup`, its padding from the box's
/// edge to the text, `year_field_chars` advances of the body font's "x"
/// wide and one line of that font high; the raised frame in its outermost
/// pixels, light at the top and left, dark at the right and bottom; no line
/// of a field inside it. Its left edge on the year button's, its top as far
/// below the year button's top as the month's button is high.
#[gpui::test]
fn the_year_field_is_breezes_raised_box(cx: &mut TestAppContext) {
    use super::super::LabelFont;
    let r = kde();
    let part = r.calendar.year_popup.clone();
    let (bevel, chars) = (r.calendar.year_bevel, r.calendar.year_field_chars);
    let fill = crate::fill_of(&part, "calendar.year_popup").ok().flatten();
    assert!(
        bevel.is_some() && chars.is_some() && fill.is_some(),
        "kde-breeze states the year's box (K241)"
    );
    let (Some(bevel), Some(chars), Some(fill)) = (bevel, chars, fill) else {
        return;
    };
    let font = LabelFont::of(
        &r.typography.body,
        r.typography.line_height_multiplier,
        "typography.body",
    );
    assert!(font.is_ok(), "kde-breeze states its body font");
    let Ok(font) = font else { return };
    // An x of the body font, laid out while a frame is.
    let measured: Rc<std::cell::Cell<Option<(f32, f32)>>> = Rc::default();
    let (keep, probe) = (measured.clone(), font.clone());
    window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let line = probe
                .line_height
                .to_pixels(probe.size.into(), window.rem_size());
            keep.set(probe.width("x", window, cx).map(|x| (x, f32::from(line))));
            div().into_any_element()
        }),
    );
    let Some((x, line)) = measured.get() else {
        panic!("the body font's x is laid out");
    };
    let (cx, _field) = opened(cx, Some(&r), DateLocale::default());
    click(cx, "native-year");
    let popup = bounds(cx, "date-year-field");
    let (year, month) = (bounds(cx, "native-year"), bounds(cx, "native-month"));
    assert_eq!(popup.left(), year.left(), "its left edge on the button's");
    assert_eq!(
        popup.top(),
        year.top() + month.size.height,
        "below the button's top by the month's height"
    );
    let pad = part.padding;
    let wide = pad.left + chars * x + pad.right;
    let high = pad.top + line + pad.bottom;
    assert!(
        (f32::from(popup.size.width) - wide).abs() <= 0.5
            && (f32::from(popup.size.height) - high).abs() <= 0.5,
        "{:?}, not {wide} x {high}",
        popup.size
    );
    assert_eq!(fill_on(cx, popup), Some(fill), "its fill");
    let w = px(bevel.line_width);
    let row = |y: Pixels, h: Pixels| {
        Bounds::new(
            gpui::point(popup.left(), y),
            gpui::size(popup.size.width, h),
        )
    };
    assert_eq!(
        fill_on(cx, row(popup.top(), w)),
        Some(crate::hsla(bevel.light)),
        "the top row light"
    );
    let column = Bounds::new(
        gpui::point(popup.left(), popup.top()),
        gpui::size(w, popup.size.height),
    );
    assert_eq!(
        fill_on(cx, column),
        Some(crate::hsla(bevel.light)),
        "the left column light"
    );
    let right = Bounds::new(
        gpui::point(popup.right() - w, popup.top() + w),
        gpui::size(w, popup.size.height - w),
    );
    assert_eq!(
        fill_on(cx, right),
        Some(crate::hsla(bevel.dark)),
        "the right column dark"
    );
    let quads = cx.update(|window, _| scene_read::scene_quads(window));
    let scale = cx.update(|window, _| window.scale_factor());
    let inside = popup.scale(scale);
    assert!(
        quads
            .iter()
            .filter(|q| inside.contains(&q.bounds.center()))
            .all(|q| q.corner_radii.top_left.0 == 0.0 && q.border_widths.top.0 == 0.0),
        "a rounded quad or a line inside the box"
    );
}

/// The review's sweep F3: where a theme states the year's raised frame but
/// not `calendar.year_field_chars`, the entry is as wide as the year it
/// shows, not the month's button's width, which no source gives it, and
/// not the none gpui-component's input takes in a box as wide as its
/// content (the review of round 37j, S3); `DateField::unmapped` names the
/// count.
#[gpui::test]
fn an_unstated_year_width_is_its_texts(cx: &mut TestAppContext) {
    let mut r = kde();
    assert!(r.calendar.year_bevel.is_some(), "precondition");
    r.calendar.year_field_chars = None;
    let homes: Vec<_> = crate::widgets::DateField::unmapped(&r)
        .iter()
        .map(crate::Unmapped::home)
        .collect();
    assert_eq!(homes, ["calendar.year_field_chars"]);
    let (cx, _field) = opened(cx, Some(&r), DateLocale::default());
    click(cx, "native-year");
    let (popup, month) = (bounds(cx, "date-year-field"), bounds(cx, "native-month"));
    assert_ne!(
        popup.size.width, month.size.width,
        "the box as wide as the month's button"
    );
    let year = shaped_year(cx, &r.typography.body);
    assert!(
        popup.size.width.as_f32() >= year,
        "the box {popup:?} is narrower than the year, {year} wide"
    );
}

/// How wide [`CHOSEN`]'s year, four digits, is shaped in `text`'s family,
/// weight and size, in logical pixels.
fn shaped_year(cx: &mut VisualTestContext, text: &native_theme::TextStyle) -> f32 {
    let year: gpui::SharedString = format!("{:04}", CHOSEN.year()).into();
    cx.update(|window, _| {
        let mut style = window.text_style();
        style.font_family = text.family.to_string().into();
        style.font_weight = gpui::FontWeight(f32::from(text.weight));
        let runs = [style.to_run(year.len())];
        #[allow(
            clippy::disallowed_methods,
            reason = "the text holds no newline and its one run is the whole text, so it \
                      neither splits a character nor runs past the text, the cases the ban \
                      names"
        )]
        let line = window
            .text_system()
            .shape_line(year, px(text.size_px), &runs, None);
        f32::from(line.width())
    })
}

/// Where a theme states no year's raised frame (adwaita), the year's entry
/// in the menu's panel keeps the width gpui-component lays its input at,
/// not the month's button's, which no source gives it; `DateField::unmapped`
/// names the count.
#[gpui::test]
fn an_unbevelled_year_entry_is_the_inputs_own_width(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert!(r.calendar.year_bevel.is_none(), "precondition");
    let homes: Vec<_> = crate::widgets::DateField::unmapped(&r)
        .iter()
        .map(crate::Unmapped::home)
        .collect();
    assert!(
        homes.contains(&"calendar.year_field_chars"),
        "the count is named: {homes:?}"
    );
    let (cx, _field) = opened(cx, Some(&r), DateLocale::default());
    click(cx, "native-year");
    let (entry, month) = (bounds(cx, "date-year-entry"), bounds(cx, "native-month"));
    let year = shaped_year(cx, &r.input.text(WidgetState::NONE));
    assert!(
        year > 0.0 && entry.size.width.as_f32() >= year,
        "the entry {entry:?} is narrower than the year, {year} wide"
    );
    assert_ne!(
        entry.size.width, month.size.width,
        "the entry as wide as the month's button"
    );
}

/// Below scale 1 the year's raised box draws its light, middle and dark lines
/// whole device pixels wide from its top down, max(1, r(s × w)) each within
/// r(s × 4) (the ruling on scales below 1, section 4.4; K241 and probe P18):
/// 1, 2 and none at 0.75, 1, 1 and none at 0.5, where gpui's snapping of
/// the logical lines drew 1, 1, 1 at 0.75.
#[gpui::test]
fn below_scale_one_the_year_boxs_lines_are_whole_device_pixels(base: &mut TestAppContext) {
    let r = kde();
    let Some(bevel) = r.calendar.year_bevel else {
        panic!("kde-breeze states the year's box (K241)");
    };
    let (light, mid, dark) = (
        crate::hsla(bevel.light),
        crate::hsla(bevel.mid),
        crate::hsla(bevel.dark),
    );
    for (scale, want) in [(0.75_f32, [1.0, 2.0, 0.0]), (0.5, [1.0, 1.0, 0.0])] {
        let mut app = base.clone();
        let (cx, _) = opened(&mut app, Some(&r), DateLocale::default());
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        click(cx, "native-year");
        redraw(cx);
        let popup = bounds(cx, "date-year-field").scale(scale);
        let quads = cx.update(|window, _| scene_read::scene_quads(window));
        let middle = popup.center().x;
        // The rows each colour holds down the box's middle column, from its
        // top to its middle.
        let rows = |colour: gpui::Hsla| -> f32 {
            quads
                .iter()
                .filter(|q| q.background.as_solid() == Some(colour))
                .filter(|q| q.bounds.left() <= middle && q.bounds.right() > middle)
                .filter(|q| q.bounds.top() >= popup.top() && q.bounds.bottom() < popup.center().y)
                .map(|q| q.bounds.size.height.0.round())
                .fold(0.0, |a, b| a + b)
        };
        let top = quads
            .iter()
            .filter(|q| q.background.as_solid() == Some(light))
            .map(|q| q.bounds.top())
            .fold(popup.center().y, |a, b| if b < a { b } else { a });
        assert_eq!(
            top,
            popup.top(),
            "the light line on the box's top at {scale}"
        );
        assert_eq!(
            [rows(light), rows(mid), rows(dark)],
            want,
            "the device rows of the top's lines at {scale}"
        );
    }
}

/// The gate of K241's device pixels (the gpui audit's minor 3): where the
/// theme states no `layout.raster_rule` `QtRaster`, the year's box keeps its
/// stated widths below scale 1, its inner dark line too, as gpui lays any
/// width.
#[gpui::test]
fn without_qts_raster_the_year_box_keeps_its_widths_below_scale_one(cx: &mut TestAppContext) {
    let mut r = kde();
    r.layout.raster_rule = None;
    let Some(bevel) = r.calendar.year_bevel else {
        panic!("kde-breeze states the year's box (K241)");
    };
    let dark = crate::hsla(bevel.dark);
    let scale = 0.75_f32;
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    cx.simulate_scale_factor_change(scale);
    redraw(cx);
    click(cx, "native-year");
    redraw(cx);
    let popup = bounds(cx, "date-year-field").scale(scale);
    let quads = cx.update(|window, _| scene_read::scene_quads(window));
    let middle = popup.center().x;
    let inner = quads
        .iter()
        .filter(|q| q.background.as_solid() == Some(dark))
        .filter(|q| q.bounds.left() <= middle && q.bounds.right() > middle)
        .filter(|q| q.bounds.top() >= popup.top() && q.bounds.bottom() < popup.center().y)
        .count();
    assert!(inner > 0, "the inner dark line at the top at {scale}");
}

/// A press beside the open month's menu or year's field, and one on the
/// year's own button, close those alone; the next press on the button opens
/// them again.
#[gpui::test]
fn a_press_beside_an_inner_popup_closes_it_alone(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, field) = opened(cx, Some(&r), DateLocale::default());
    for (button, popup) in [
        ("native-month", "native-menu-panel-0"),
        ("native-year", "date-year-field"),
    ] {
        click(cx, button);
        assert!(shown(cx, popup));
        cx.simulate_click(gpui::point(px(900.), px(700.)), Modifiers::default());
        settle(cx);
        assert!(!shown(cx, popup), "{popup} is closed");
        assert!(field.is_open(cx), "{popup}: the calendar stays");
    }
    // The month's menu lies over its button.
    for open in [true, false, true, false] {
        click(cx, "native-year");
        assert_eq!(shown(cx, "date-year-field"), open, "the year's button");
        assert!(field.is_open(cx));
    }
    cx.simulate_click(gpui::point(px(900.), px(700.)), Modifiers::default());
    settle(cx);
    assert!(!field.is_open(cx), "then the calendar");
}

/// The pointer moved where nothing of the field lies, and the frame drawn.
fn pointer_away(cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(gpui::point(px(900.), px(700.)), None, Modifiers::default());
    redraw(cx);
}

/// K328: a month's arrow, an auto-raised tool button, takes its hover line
/// in the first frame under the pointer and leaves it over 100 ms,
/// `toolbar.button`'s HOVER line half way to its resting one at 50 ms
/// (K328: #3daee9 at once, out in about 100 to 110 ms); the year's button
/// is drawn checked, in `toolbar.button(CHECKED)`'s line (K328: the frame
/// 1 logical inside, #d1d1d2), while its field is open, and not once
/// Escape has left the field.
#[gpui::test]
fn the_arrows_hover_line_and_the_checked_year_button_are_k328s(cx: &mut TestAppContext) {
    use super::button::quads_within;
    use super::fades::{lined, mixed, pass};
    let r = kde();
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    let line = |state| {
        crate::line_of(&r.toolbar.button(state), "line")
            .expect("a line")
            .1
    };
    let (rest, hovered) = (line(WidgetState::NONE), line(WidgetState::HOVER));
    pointer_away(cx);
    pass(cx, 200);
    let arrow = bounds(cx, "native-month-back");
    cx.simulate_mouse_move(arrow.center(), None, Modifiers::default());
    redraw(cx);
    assert!(
        lined(cx, arrow, hovered),
        "the first frame under the pointer"
    );
    pass(cx, 200);
    pointer_away(cx);
    assert!(
        lined(cx, arrow, hovered),
        "the first frame after it has left"
    );
    pass(cx, 50);
    let half = mixed(rest, hovered, 0.5);
    assert!(
        lined(cx, arrow, half),
        "50 ms after: {:?}",
        quads_within(cx, arrow)
    );
    pass(cx, 50);
    assert!(
        !lined(cx, arrow, half) && !lined(cx, arrow, hovered),
        "100 ms after"
    );

    let checked = line(WidgetState::CHECKED);
    click(cx, "native-year");
    assert!(shown(cx, "date-year-field"), "the field opens");
    pointer_away(cx);
    pass(cx, 200);
    let year = bounds(cx, "native-year");
    assert!(
        lined(cx, year, checked),
        "checked while its field is open: {:?}",
        quads_within(cx, year)
    );
    press(cx, "escape");
    assert!(!shown(cx, "date-year-field"), "Escape leaves it");
    pass(cx, 200);
    assert!(
        !lined(cx, year, checked),
        "unchecked once it is left: {:?}",
        quads_within(cx, year)
    );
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

/// K330: a press on an arrow gives no control the focus, and its release
/// gives it to the grid, from the date line as from the grid.
#[gpui::test]
fn an_arrows_press_keeps_the_focus_and_its_release_gives_it_to_the_grid(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, field) = opened(cx, Some(&r), DateLocale::default());
    let grid = cx.update(|_, cx| field.state.read(cx).grid_focus().clone());
    // From the date line, then from the grid, which the first release
    // focused.
    for (from, arrow) in [
        (Some("native-date-line"), "native-month-on"),
        (None, "native-month-back"),
    ] {
        if let Some(from) = from {
            click(cx, from);
        }
        let from = from.unwrap_or("the grid");
        let before = cx.update(|window, cx| window.focused(cx));
        assert!(before.is_some(), "{from} took no focus");
        let at = bounds(cx, arrow).center();
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
        let pressed = cx.update(|window, cx| window.focused(cx));
        assert_eq!(pressed, before, "{arrow} pressed from {from}");
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
        assert!(
            cx.update(|window, _| grid.is_focused(window)),
            "{arrow} released from {from}: the grid has no focus"
        );
    }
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

    refuse(cx, &field, |day: &Date| *day == date(2020, 12, 17));
    press(cx, "space");
    assert!(field.is_open(cx), "Space opens it");
    press(cx, "right");
    assert_eq!(field.at(cx), Some(date(2020, 12, 17)), "gone to");
    press(cx, "enter");
    assert!(field.is_open(cx), "and not taken");
    press(cx, "right");
    assert_eq!(field.at(cx), Some(date(2020, 12, 18)), "past it");
    click(cx, "native-day-2020-12-17");
    assert!(field.is_open(cx), "nor taken by a press");
    assert_eq!(field.date(cx), Some(CHOSEN));
    click(cx, "native-day-2021-01-02");
    assert!(!field.is_open(cx));
    assert_eq!(field.date(cx), Some(date(2021, 1, 2)));
}

/// Under `calendar.interaction` `KDatePicker` (kde-breeze, K925) Page Up,
/// Page Down, Home and End do nothing and N with Ctrl is today. Under none
/// (adwaita) the keys are gpui-base's calendar's: Home and End the week's
/// first and last day, Page Up and Page Down a month, with Shift a year,
/// Plus and N nothing, Space takes the date; on the closed field Space and
/// Up do nothing, Enter opens it, Escape closes it and Delete and Backspace
/// take the date away, as gpui-component's `DatePicker`; kde-breeze's Delete
/// does not.
#[gpui::test]
fn the_grids_keys_are_the_kits_without_kdatepicker(cx: &mut TestAppContext) {
    let r = kde();
    let mut app = cx.clone();
    let (kcx, field) = opened(&mut app, Some(&r), DateLocale::default());
    for key in ["pageup", "pagedown", "home", "end"] {
        press(kcx, key);
        assert_eq!(field.at(kcx), Some(CHOSEN), "kde-breeze {key}");
    }
    press(kcx, "ctrl-n");
    let today = kcx.update(|_, cx| field.state.read(cx).calendar().read(cx).today());
    assert_eq!(field.at(kcx), Some(today), "Ctrl+N");

    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert!(r.calendar.interaction.is_none(), "precondition");
    let (cx, field) = opened(cx, Some(&r), DateLocale::default());
    for (key, want) in [
        ("home", date(2020, 12, 14)),
        ("end", date(2020, 12, 20)),
        ("pageup", date(2020, 11, 20)),
        ("shift-pageup", date(2019, 11, 20)),
        ("pagedown", date(2019, 12, 20)),
        ("+", date(2019, 12, 20)),
        ("n", date(2019, 12, 20)),
        ("right", date(2019, 12, 21)),
    ] {
        press(cx, key);
        assert_eq!(field.at(cx), Some(want), "adwaita {key}");
    }
    press(cx, "space");
    assert!(!field.is_open(cx), "Space takes the date");
    assert_eq!(field.date(cx), Some(date(2019, 12, 21)));
    for key in ["space", "up"] {
        press(cx, key);
        assert!(!field.is_open(cx), "the closed field's {key}");
        assert_eq!(field.date(cx), Some(date(2019, 12, 21)), "{key}");
    }
    press(cx, "enter");
    assert!(field.is_open(cx), "Enter opens it");
    press(cx, "escape");
    assert!(!field.is_open(cx), "Escape closes it");
    for key in ["delete", "backspace"] {
        cx.update(|window, cx| {
            field
                .state
                .update(cx, |s, cx| s.set_date(Some(CHOSEN), window, cx))
        });
        press(cx, key);
        assert_eq!(field.date(cx), None, "{key} takes the date away");
    }

    let r = kde();
    let mut app = cx.clone();
    let (kcx, field) = closed(&mut app, Some(&r), DateLocale::default());
    focus_next(kcx);
    press(kcx, "delete");
    assert_eq!(field.date(kcx), Some(CHOSEN), "kde-breeze's Delete");
}

/// Under GNOME's buttons the Enter that opened the calendar, still held,
/// takes no date and leaves it open, and the Enter or Space that took one
/// does not open it again; a theme that states no buttons keeps
/// gpui-component's, whose repeats act.
#[gpui::test]
fn gnomes_held_key_opens_the_calendar_once(base: &mut TestAppContext) {
    use super::button::{key_down, key_up};
    for gnome in [true, false] {
        for takes in ["enter", "space"] {
            let mut base = base.clone();
            let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
            r.button.interaction = gnome.then_some(native_theme::ButtonInteraction::GtkButton);
            assert!(r.calendar.interaction.is_none(), "precondition");
            let (cx, field) = closed(&mut base, Some(&r), DateLocale::default());
            focus_next(cx);
            settle(cx);
            let down = |cx: &mut VisualTestContext, key: &'static str, is_held: bool| {
                key_down(cx, key, is_held);
                settle(cx);
                field.is_open(cx)
            };
            assert!(down(cx, "enter", false), "{gnome}: the press");
            assert_eq!(down(cx, "enter", true), gnome, "{gnome}: a repeat");
            if !gnome {
                continue;
            }
            assert!(down(cx, "enter", true), "the next");
            key_up(cx, "enter");
            settle(cx);
            assert!(field.is_open(cx), "its release");
            assert!(field.told.borrow().is_empty(), "no date taken");
            press(cx, "right");
            for is_held in [false, true, true] {
                let open = down(cx, takes, is_held);
                assert!(!open, "{takes}, a repeat: {is_held}");
            }
            key_up(cx, takes);
            settle(cx);
            assert!(!field.is_open(cx), "{takes}: its release");
            assert_eq!(field.told.borrow().len(), 1, "{takes}: taken once");
        }
    }
}

/// Puts `field` at [`CHOSEN`], the dates `refused` says not to be chosen.
fn refuse(cx: &mut VisualTestContext, field: &Field, refused: impl Into<gpui_base::Matcher>) {
    cx.update(|window, cx| {
        field.state.update(cx, |s, cx| {
            s.set_date(Some(CHOSEN), window, cx);
            s.calendar().clone().update(cx, |calendar, cx| {
                calendar.set_disabled_matcher(refused, window, cx);
            });
        });
    });
    redraw(cx);
}

/// windows.md E147: Windows' line over a day that may not be chosen, 1 wide,
/// runs over a square of 1.25 font sizes in the day's box of 40 by 40, from
/// its upper left at (11, 11) to (29, 29), right to left too; no other day
/// has one. Without it the day is told by its colour alone.
#[gpui::test]
fn a_refused_day_is_struck_through(base: &mut TestAppContext) {
    let r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let strike = r.calendar.refused_day_strike.expect("windows-11 states it");
    let refused = date(2020, 12, 23);
    for rtl in [false, true] {
        let mut app = base.clone();
        let (cx, field) = closed(&mut app, Some(&r), DateLocale::default());
        refuse(cx, &field, move |day: &Date| *day == refused);
        if rtl {
            cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
        }
        click(cx, "date");
        crate::widgets::frame::take_paths();
        repaint(cx);
        let day = bounds(cx, "native-day-2020-12-23").center();
        let scale = cx.update(|window, _| window.scale_factor());
        let lines: Vec<_> = crate::widgets::frame::take_paths()
            .into_iter()
            .filter(|(_, width, colour)| {
                *width == Some(strike.width * scale) && *colour == crate::hsla(strike.color)
            })
            .map(|(line, _, _)| line)
            .collect();
        assert_eq!(lines.len(), 1, "right to left {rtl}: one day");
        for line in lines {
            let [x, y] = [day.x, day.y].map(f32::from);
            let ends = [
                line.left().0 / scale - x,
                line.top().0 / scale - y,
                line.right().0 / scale - x,
                line.bottom().0 / scale - y,
            ];
            for (end, want) in ends.into_iter().zip([-9.0_f32, -9.0, 9.0, 9.0]) {
                assert!((end - want).abs() < 0.01, "right to left {rtl}: {ends:?}");
            }
        }
    }
}

/// windows.md E147: over today the line takes the colour of today's number.
/// In the line's own it was the strong stroke on the accent's ground.
#[gpui::test]
fn a_refused_today_is_struck_in_its_numbers_colour(cx: &mut TestAppContext) {
    use native_theme::{CalendarDay, CalendarQuery};
    let r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let strike = r.calendar.refused_day_strike.expect("windows-11 states it");
    let today = CalendarQuery::new(WidgetState::DISABLED).variant(CalendarDay::Today);
    let number = crate::text_color_of(&r.calendar.day_label(today)).expect("stated");
    assert_ne!(number, crate::hsla(strike.color), "precondition");
    let (cx, field) = closed(cx, Some(&r), DateLocale::default());
    cx.update(|_, cx| {
        field
            .state
            .update(cx, |s, _| s.set_today(|| date(2020, 12, 23)));
    });
    let refused = [date(2020, 12, 22), date(2020, 12, 23)];
    refuse(cx, &field, move |day: &Date| refused.contains(day));
    click(cx, "date");
    crate::widgets::frame::take_paths();
    repaint(cx);
    let paths = crate::widgets::frame::take_paths();
    let wide = strike.width * cx.update(|window, _| window.scale_factor());
    for colour in [number, crate::hsla(strike.color)] {
        let lines = paths
            .iter()
            .filter(|(_, width, drawn)| *width == Some(wide) && *drawn == colour)
            .count();
        assert_eq!(lines, 1, "{colour:?}");
    }
}

/// With every date but a few refused, the calendar's arrows, its keys, the
/// month's menu and the weeks still go anywhere; the closed field's keys go
/// to the next date that way that may be chosen, and stay where there is
/// none. A refused date typed is not taken.
#[gpui::test]
fn refused_dates_are_gone_past_and_never_taken(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, field) = closed(cx, Some(&r), DateLocale::default());
    let taken = [date(2020, 11, 10), CHOSEN, date(2021, 3, 1)];
    refuse(cx, &field, move |day: &Date| !taken.contains(day));
    focus_next(cx);
    for (key, want) in [
        ("up", date(2021, 3, 1)),
        ("up", date(2021, 3, 1)),
        ("down", CHOSEN),
        ("pagedown", date(2020, 11, 10)),
        ("down", date(2020, 11, 10)),
        ("pageup", CHOSEN),
        ("pageup", date(2021, 3, 1)),
        ("down", CHOSEN),
    ] {
        press(cx, key);
        assert_eq!(field.date(cx), Some(want), "{key}");
    }
    press(cx, "space");
    press(cx, "down");
    assert_eq!(field.at(cx), Some(date(2020, 12, 23)));
    click(cx, "native-month-on");
    assert_eq!(field.at(cx), Some(date(2021, 1, 23)));
    click(cx, "native-month");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(field.at(cx), Some(date(2021, 2, 23)));
    press(cx, "enter");
    assert!(field.is_open(cx), "a refused day is not taken");
    assert_eq!(field.date(cx), Some(CHOSEN));
    // To the Tuesday of the week after, refused as well.
    click(cx, "native-weeks");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(field.at(cx), Some(date(2021, 3, 2)));
    click(cx, "native-date-line");
    press(cx, "ctrl-a");
    cx.simulate_input("2021-02-10");
    press(cx, "enter");
    assert!(field.is_open(cx), "a refused date typed is not taken");
    assert_eq!(field.date(cx), Some(CHOSEN));
    press(cx, "ctrl-a");
    cx.simulate_input("2021-03-01");
    press(cx, "enter");
    assert_eq!(field.date(cx), Some(date(2021, 3, 1)), "one that may be");
}

/// A key on the closed field asks the matcher for a few dates, not for every
/// day to the calendar's end: past an interval and a range to their ends,
/// and over a year of what only the application knows.
#[gpui::test]
fn a_key_asks_for_few_dates(cx: &mut TestAppContext) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use gpui_base::Matcher;

    let r = kde();
    let (cx, field) = closed(cx, Some(&r), DateLocale::default());
    focus_next(cx);
    const FROM: Date = date(2020, 12, 10);
    const TO: Date = date(9000, 1, 1);
    const NEXT_YEAR: Date = date(2021, 6, 1);
    // What is refused, and where Up and Down then go from a Wednesday.
    type Case = (&'static str, fn() -> Matcher, Date, Date);
    let cases: [Case; 8] = [
        (
            "in a range",
            || Matcher::range(Some(FROM), Some(TO)),
            date(9000, 1, 2),
            date(2020, 12, 9),
        ),
        (
            "from a date on",
            || Matcher::range(Some(FROM), None),
            CHOSEN,
            date(2020, 12, 9),
        ),
        (
            "up to a date",
            || Matcher::range(None, Some(TO)),
            date(9000, 1, 2),
            CHOSEN,
        ),
        (
            "before a date",
            || Matcher::interval(Some(TO), None),
            TO,
            CHOSEN,
        ),
        (
            "after a date",
            || Matcher::interval(None, Some(FROM)),
            CHOSEN,
            FROM,
        ),
        (
            "outside two dates",
            || Matcher::interval(Some(NEXT_YEAR), Some(TO)),
            NEXT_YEAR,
            CHOSEN,
        ),
        (
            "Tuesdays and Thursdays",
            || Matcher::from(vec![2, 4]),
            date(2020, 12, 18),
            date(2020, 12, 14),
        ),
        ("all", || Matcher::range(None, None), CHOSEN, CHOSEN),
    ];
    for (what, matcher, up, down) in cases {
        for (key, want) in [("up", up), ("down", down)] {
            refuse(cx, &field, matcher());
            press(cx, key);
            assert_eq!(field.date(cx), Some(want), "{what}: {key}");
        }
    }

    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    refuse(cx, &field, move |_: &Date| {
        count.fetch_add(1, Ordering::Relaxed);
        true
    });
    for key in ["up", "down", "pageup", "pagedown"] {
        asked.store(0, Ordering::Relaxed);
        press(cx, key);
        assert_eq!(field.date(cx), Some(CHOSEN), "{key}");
        let asked = asked.load(Ordering::Relaxed);
        assert!((300..400).contains(&asked), "{key}: {asked}");
    }
}

/// Space is typed in the field of the bottom row.
#[gpui::test]
fn space_is_typed_in_the_date_line(cx: &mut TestAppContext) {
    let locale = DateLocale::default().dates(
        |date| date.strftime("%d %m %Y").to_string().into(),
        |text| Date::strptime("%d %m %Y", text.trim()).ok(),
    );
    let (cx, field) = opened(cx, Some(&kde()), locale);
    let line = bounds(cx, "native-date-line").center();
    cx.simulate_click(line, Modifiers::default());
    settle(cx);
    press(cx, "ctrl-a");
    cx.simulate_keystrokes("4 space 3 space 2 0 2 1");
    press(cx, "enter");
    assert_eq!(field.date(cx), Some(date(2021, 3, 4)));
}

/// The application's words name the controls, and its way to write a date
/// the days.
#[gpui::test]
fn the_locale_names_every_control(cx: &mut TestAppContext) {
    let words = crate::widgets::DateWords {
        previous_month: "Vorheriger Monat".into(),
        next_month: "Nächster Monat".into(),
        week: "Woche".into(),
        year: "Jahr".into(),
        ..Default::default()
    };
    let locale = DateLocale::default().words(words).dates(
        |date| date.strftime("%d.%m.%Y").to_string().into(),
        |text| Date::strptime("%d.%m.%Y", text.trim()).ok(),
    );
    let (cx, _) = opened(cx, Some(&kde()), locale);
    click(cx, "native-year");
    let tree = a11y_tree(cx);
    let named = |name: &str| {
        tree.iter()
            .any(|aria| aria.get("label").and_then(|l| l.as_str()) == Some(name))
    };
    for name in [
        "Vorheriger Monat",
        "Nächster Monat",
        "Woche",
        "Jahr",
        "17.12.2020",
    ] {
        assert!(named(name), "{name}: {tree:?}");
    }
    for name in ["Previous month", "Next month", "Week", "Year", "2020-12-17"] {
        assert!(!named(name), "{name}: {tree:?}");
    }
}

/// Right to left the week runs from the right, and the arrow at the right
/// edge goes a month back; Left still goes a day back.
#[gpui::test]
fn right_to_left_the_calendar_is_mirrored(cx: &mut TestAppContext) {
    let mut r = kde();
    r.icons.set = native_theme::icons::IconSet::Material;
    let (cx, field) = opened(cx, Some(&r), DateLocale::default());
    cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    redraw(cx);
    let monday = bounds(cx, "native-day-2020-12-14");
    let sunday = bounds(cx, "native-day-2020-12-20");
    let days = bounds(cx, "native-calendar-days");
    assert_eq!(monday.right(), days.right());
    assert_eq!(sunday.left(), days.left());
    let back = bounds(cx, "native-month-back");
    let on = bounds(cx, "native-month-on");
    assert!(back.left() > on.right());
    click(cx, "native-month-back");
    assert_eq!(field.at(cx), Some(date(2020, 11, 16)));
    press(cx, "left");
    assert_eq!(field.at(cx), Some(date(2020, 11, 15)));
    press(cx, "right");
    assert_eq!(field.at(cx), Some(date(2020, 11, 16)));
}

/// K357, K477: right to left at 1, 1.25, 1.5 and 2 every part of the
/// calendar mirrors, at x' = W − x − w in the calendar W wide (logical),
/// the arrows and the days among them; and the highlight of a day lies on
/// the same device columns and rows in each physical cell both ways.
#[gpui::test]
fn right_to_left_every_calendar_part_mirrors_at_every_scale(cx: &mut TestAppContext) {
    let r = kde();
    let colours = [
        highlight(&r, WidgetState::HOVER),
        highlight(&r, WidgetState::SELECTED | WidgetState::HOVER),
        highlight(&r, WidgetState::SELECTED),
    ];
    assert!(colours[0].is_some(), "kde-breeze fills the hovered day");
    let (cx, _) = opened(cx, Some(&r), DateLocale::default());
    let parts: Vec<&'static str> = [
        "native-month-back",
        "native-month-on",
        "native-calendar-days",
    ]
    .into_iter()
    .chain(WEEK)
    .collect();
    let read = |cx: &mut VisualTestContext, scale: f32| {
        let panel = bounds(cx, "date-calendar");
        let laid: Vec<[f32; 2]> = parts
            .iter()
            .map(|part| {
                let b = bounds(cx, part);
                [f32::from(b.left() - panel.left()), f32::from(b.size.width)]
            })
            .collect();
        let mut cells: Vec<(f32, [f32; 4])> = Vec::new();
        for name in WEEK {
            let cell = bounds(cx, name);
            cx.simulate_mouse_move(cell.center(), None, Modifiers::default());
            settle(cx);
            let drawn = fills(cx)
                .into_iter()
                .filter(|(q, colour)| {
                    colours.contains(&Some(*colour)) && cell.contains(&q.center())
                })
                .map(|(q, _)| q)
                .next_back();
            let Some(q) = drawn else {
                panic!("{scale}: {name}: no highlight in {cell:?}");
            };
            let device =
                [q.left(), q.top(), q.right(), q.bottom()].map(|v| (f32::from(v) * scale).round());
            cells.push((f32::from(cell.left()), device));
        }
        cells.sort_by(|a, b| a.0.total_cmp(&b.0));
        (
            f32::from(panel.size.width),
            laid,
            cells.into_iter().map(|(_, d)| d).collect::<Vec<_>>(),
        )
    };
    for scale in [1.0_f32, 1.25, 1.5, 2.0] {
        cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let (width, ltr, ltr_cells) = read(cx, scale);
        cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
        redraw(cx);
        let (rtl_width, rtl, rtl_cells) = read(cx, scale);
        assert_eq!(rtl_width, width, "{scale}: the calendar's width");
        for ((part, [x, w]), [x_rtl, w_rtl]) in parts.iter().zip(&ltr).zip(&rtl) {
            assert!(
                (w_rtl - w).abs() < 1e-3 && (x_rtl - (width - x - w)).abs() < 1e-3,
                "{scale}: K357: {part} at {x_rtl} ({w_rtl} wide) right to left, {x} ({w}) left to right in {width}"
            );
        }
        assert_eq!(
            rtl_cells, ltr_cells,
            "{scale}: K357: the highlight per physical cell"
        );
    }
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

/// The controls of the calendar's two rows stand `layout.widget_gap` apart,
/// the bottom row as far under the days, and the date to type is as high as
/// the theme's field, in every preset and in both directions; under KDE's
/// date table the bottom row's adjoin (kde-more.md K187). Without a theme
/// they stand gpui-component's 0.75 rem apart.
#[gpui::test]
fn the_calendars_controls_stand_a_gap_apart(base: &mut TestAppContext) {
    let near = |a: Pixels, b: f32| (f32::from(a) - b).abs() <= 1.0;
    let mut presets: Vec<Option<Preset>> = Preset::ALL.iter().copied().map(Some).collect();
    presets.push(None);
    for preset in presets {
        for rtl in [false, true] {
            let r = preset.map(|preset| preset_resolved(preset, &ThemeContext::light()));
            let what = format!("{preset:?}, right to left {rtl}");
            let mut app = TestAppContext::build(base.dispatcher.clone(), None);
            app.update(|cx| {
                if rtl {
                    gpui_base::LayoutDirection::Rtl.set_global(cx);
                }
            });
            let (cx, _) = opened(&mut app, r.as_ref(), DateLocale::default());
            let kdate = r
                .as_ref()
                .is_some_and(|r| r.calendar.table_placement.is_some());
            let gap = match &r {
                _ if kdate => Some(0.0),
                Some(r) => r.layout.widget_gap,
                None => Some(12.0),
            };
            let gap = gap.expect("every preset states layout.widget_gap");
            let apart = |cx: &mut VisualTestContext, first, second| {
                let (a, b) = (bounds(cx, first), bounds(cx, second));
                if rtl {
                    a.left() - b.right()
                } else {
                    b.left() - a.right()
                }
            };
            let line = apart(cx, "native-date-line", "native-weeks");
            assert!(near(line, gap), "{what}: the date and the week {line}");
            let under = bounds(cx, "native-date-line").top();
            let days = bounds(cx, "native-calendar-days").bottom();
            assert!(under - days >= px(gap - 1.0), "{what}: {under} {days}");
            if !kdate {
                let row = [
                    ("native-month-back", "native-month"),
                    ("native-month", "native-year"),
                    ("native-year", "native-month-on"),
                ];
                for (first, second) in row {
                    let room = apart(cx, first, second);
                    let ends = first == "native-month";
                    assert!(
                        room >= px(gap - 1.0) && (!ends || near(room, gap)),
                        "{what}: {first} to {second} {room}"
                    );
                }
            }
            if let Some(r) = &r {
                let least = r.input.field(WidgetState::NONE).min_size[1].unwrap_or_default();
                let high = bounds(cx, "native-date-line").size.height;
                assert!(high >= px(least - 1.0), "{what}: {high} for {least}");
            }
        }
    }
}

/// The names and the days have a ground of their own, another than the
/// panel's, only in KDE's date table: in every preset, light and dark.
#[gpui::test]
fn only_kdes_date_table_has_grounds(base: &mut TestAppContext) {
    let mut told = [false; 2];
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            let kdate =
                r.calendar.table_placement == Some(native_theme::DateTablePlacement::KDateTable);
            told[usize::from(kdate)] = true;
            let mut app = TestAppContext::build(base.dispatcher.clone(), None);
            let (cx, _) = opened(&mut app, Some(&r), DateLocale::default());
            let days = bounds(cx, "native-calendar-days");
            assert_eq!(
                fill_on(cx, days).is_some(),
                kdate,
                "{preset:?} {:?}",
                ctx.scheme
            );
        }
    }
    assert_eq!(told, [true; 2], "precondition: presets of both kinds");
}

/// The bottom row's date is whole, every day of its year, also with the
/// caret behind it: in every preset, light and dark, in both directions, as
/// ISO 8601 writes it and in words, whose longest is in another month than
/// the shown one; and the row ends inside the calendar. Without a theme too.
#[gpui::test]
fn the_calendars_date_is_whole(base: &mut TestAppContext) {
    let words = DateLocale::default().dates(
        |day| day.strftime("%A, %d %B %Y").to_string().into(),
        |_| None,
    );
    let longest = "Wednesday, 30 September 2020";
    let schemes = [ThemeContext::light(), ThemeContext::dark()];
    let mut themes: Vec<(String, Option<ResolvedTheme>)> = Preset::ALL
        .iter()
        .flat_map(|&preset| schemes.iter().map(move |ctx| (preset, ctx)))
        .map(|(preset, ctx)| {
            let r = preset_resolved(preset, ctx);
            (format!("{preset:?} {:?}", ctx.scheme), Some(r))
        })
        .collect();
    themes.push(("no theme".into(), None));
    let mut faults = Vec::new();
    for (name, r) in &themes {
        for rtl in [false, true] {
            for (locale, text) in [
                (DateLocale::default(), "2020-12-16"),
                (words.clone(), longest),
            ] {
                let mut app = TestAppContext::build(base.dispatcher.clone(), None);
                app.update(|cx| {
                    if rtl {
                        gpui_base::LayoutDirection::Rtl.set_global(cx);
                    }
                });
                let (cx, field) = opened(&mut app, r.as_ref(), locale);
                let size = match r {
                    Some(r) => r.input.text(WidgetState::NONE).size_px,
                    // gpui-component's `text_sm` in its `Input`.
                    None => 14.0,
                };
                let (room, wide) = cx.update(|window, cx| {
                    let run = window.text_style().to_run(text.len());
                    #[allow(
                        clippy::disallowed_methods,
                        reason = "the text holds no newline and its one run is the whole text, so \
                                  it neither splits a character nor runs past the text, the cases \
                                  the ban names"
                    )]
                    let line = window
                        .text_system()
                        .shape_line(text.into(), px(size), &[run], None);
                    let line_box = field.state.read(cx).line().read(cx).text_bounds();
                    (line_box.expect("a laid date").size.width, line.width())
                });
                // gpui-base's room behind the caret.
                let want = wide + px(10.0);
                if room < want - px(0.5) {
                    faults.push(format!("{name}, right to left {rtl}: {room} for {want}"));
                }
                let row = bounds(cx, "native-date-line").union(&bounds(cx, "native-weeks"));
                let grid = bounds(cx, "native-calendar-days");
                if row.left() < grid.left() - px(1.0) || row.right() > grid.right() + px(1.0) {
                    faults.push(format!("{name}, right to left {rtl}: {row:?} in {grid:?}"));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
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

    /// The weekdays' names in `calendar.weekday_label`'s colour and weight,
    /// where no table's placement holds; stating nothing they are
    /// gpui-component's, in its muted colour.
    #[gpui::test]
    fn the_names_are_lettered_as_the_theme_states(base: &mut TestAppContext) {
        let windows = preset_resolved(Preset::Windows11, &ThemeContext::light());
        let mut heavy = windows.clone();
        let accent = windows.colors.text_selection.background;
        heavy.calendar.weekday_label.weight = 700;
        heavy.calendar.weekday_label.color = accent;
        heavy.calendar.weekday_label.stated |= native_theme::TextStated::COLOR;
        let want = crate::hsla(accent);
        let mut app = painted(base);
        let (cx, _) = opened(&mut app, Some(&heavy), DateLocale::default());
        all(cx, "native-calendar-name-0", want, true);

        let mut bare = windows;
        bare.calendar.weekday_label = native_theme::TextStyle::default();
        let mut app = painted(base);
        let (cx, _) = opened(&mut app, Some(&bare), DateLocale::default());
        let muted = cx.update(|_, cx| gpui_component::ActiveTheme::theme(cx).muted_foreground);
        all(cx, "native-calendar-name-0", muted, false);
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

    /// The day after midnight is today at the next frame, and the key N
    /// goes to it.
    #[gpui::test]
    fn today_is_asked_anew_for_every_frame(base: &mut TestAppContext) {
        let r = kde();
        let link = crate::text_color_of(&r.link.label(WidgetState::VISITED))
            .expect("kde-breeze states a visited link's colour");
        let plain = label(&r, WidgetState::NONE);
        let mut app = painted(base);
        let (cx, field) = opened(&mut app, Some(&r), DateLocale::default());
        for (today, on, off) in [
            (
                (|| date(2020, 12, 10)) as fn() -> Date,
                "native-day-2020-12-10",
                "native-day-2020-12-11",
            ),
            (
                || date(2020, 12, 11),
                "native-day-2020-12-11",
                "native-day-2020-12-10",
            ),
        ] {
            cx.update(|_, cx| {
                field.state.update(cx, |s, cx| {
                    s.set_today(today);
                    cx.notify();
                });
            });
            redraw(cx);
            all(cx, on, link, true);
            all(cx, off, plain, false);
        }
        press(cx, "n");
        assert_eq!(field.at(cx), Some(date(2020, 12, 11)));
    }

    /// The day under the pointer keeps its text's colour on the highlight.
    #[gpui::test]
    fn a_hovered_day_keeps_its_text_colour(base: &mut TestAppContext) {
        let r = kde();
        let mut app = painted(base);
        let (cx, _) = opened(&mut app, Some(&r), DateLocale::default());
        let day = bounds(cx, "native-day-2020-12-15").center();
        cx.simulate_mouse_move(day, None, Modifiers::default());
        settle(cx);
        let plain = label(&r, WidgetState::NONE);
        all(cx, "native-day-2020-12-15", plain, false);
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

    /// A Sunday that is today keeps the holiday colour and is bold, chosen
    /// or not, as KDE's (kde-more.md K326: #800000, bold, on the chosen
    /// fill too).
    #[gpui::test]
    fn a_sunday_that_is_today_is_bold_in_the_holiday_colour(base: &mut TestAppContext) {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(Preset::KdeBreeze, &ctx);
            let holiday = crate::hsla(r.calendar.holiday.expect("kde-breeze states it"));
            let mut app = painted(base);
            let (cx, field) = opened(&mut app, Some(&r), DateLocale::default());
            cx.update(|_, cx| {
                field.state.update(cx, |s, cx| {
                    s.set_today(|| date(2020, 12, 13));
                    cx.notify();
                });
            });
            redraw(cx);
            all(cx, "native-day-2020-12-13", holiday, true);
            for _ in 0..3 {
                press(cx, "left");
            }
            assert_eq!(field.at(cx), Some(date(2020, 12, 13)));
            all(cx, "native-day-2020-12-13", holiday, true);
        }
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
            // Right to left the buttons are mirrored: the outer left one
            // goes to the next year.
            cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
            redraw(cx);
            let lefts = [
                "native-year-on",
                "native-month-on",
                "native-month-back",
                "native-year-back",
            ]
            .map(|button| bounds(cx, button).left());
            assert!(lefts.is_sorted(), "{lefts:?}");
            // K327: and their icons swapped, each pointing the way it goes.
            for (button, icon) in [
                ("native-year-back", "native-icon-arrow-right-double"),
                ("native-month-back", "native-icon-arrow-right"),
                ("native-month-on", "native-icon-arrow-left"),
                ("native-year-on", "native-icon-arrow-left-double"),
            ] {
                let (b, i) = (bounds(cx, button), bounds(cx, icon));
                assert!(
                    b.contains(&i.center()),
                    "right to left {icon} is in {button}"
                );
            }
            cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
        }
        {
            // The arrows are stand-alone tool buttons, whose icon is
            // `icons.sizes.small` (K272, K812); the today button a push
            // button's.
            let mut r = naming("named");
            r.icons.sizes.small = Some(20.0);
            let (cx, _) = opened(cx, Some(&r), DateLocale::default());
            let arrow = bounds(cx, "native-icon-arrow-left");
            assert_eq!(arrow.size, gpui::size(px(20.), px(20.)), "an arrow");
            let today = bounds(cx, "native-icon-go-jump-today");
            assert_eq!(today.size, gpui::size(px(16.), px(16.)), "today");
        }
        {
            // The review of round 28, M2: K272's size is KDatePicker's, so
            // with `calendar.table_placement` unstated an arrow is a
            // button's icon, as the today button's, whatever `small` says.
            let mut r = naming("named");
            r.icons.sizes.small = Some(20.0);
            r.calendar.table_placement = None;
            let (cx, _) = opened(cx, Some(&r), DateLocale::default());
            let arrow = bounds(cx, "native-icon-arrow-left");
            let today = bounds(cx, "native-icon-go-jump-today");
            assert_eq!(arrow.size, today.size, "an arrow without KDateTable");
            assert_ne!(arrow.size, gpui::size(px(20.), px(20.)));
        }
        let (cx, _) = opened(cx, Some(&naming("bare")), DateLocale::default());
        for gone in ["native-year-back", "native-year-on", "native-today"] {
            assert!(!shown(cx, gone), "{gone}");
        }
        for there in ["native-month-back", "native-month-on"] {
            assert!(shown(cx, there), "{there}");
        }
    }

    /// K328: the today button is a push button, not auto-raised as the
    /// arrows: at rest in `button.body`'s line (K328: #d1d1d2 1 logical
    /// inside), under the pointer in its hovered line (#3daee9), pressed in
    /// its pressed fill (#c3e5f6).
    #[gpui::test]
    fn the_today_button_has_a_push_buttons_three_looks(cx: &mut TestAppContext) {
        use super::super::button::quads_within;
        use super::super::fades::{filled, lined, pass};
        const NAME: &str =
            "widgets::tests::date_field::by_name::the_today_button_has_a_push_buttons_three_looks";
        if !in_child() {
            let ran = run(NAME, Child::kde("today"), |icons| {
                write_scalable_theme(icons, "today", &[("go-jump-today", BOX)])
            });
            assert!(ran.is_ok(), "{ran:?}");
            return;
        }
        let mut r = kde();
        r.icons.theme = Some("today".to_owned().into());
        let (cx, _) = opened(cx, Some(&r), DateLocale::default());
        let body = |state| {
            r.button
                .body(native_theme::ButtonQuery::default().state(state))
        };
        let line = |state| crate::line_of(&body(state), "line").expect("a line").1;
        let today = bounds(cx, "native-today");
        pointer_away(cx);
        pass(cx, 200);
        assert!(
            lined(cx, today, line(WidgetState::NONE)),
            "at rest: {:?}",
            quads_within(cx, today)
        );
        cx.simulate_mouse_move(today.center(), None, Modifiers::default());
        pass(cx, 200);
        assert!(
            lined(cx, today, line(WidgetState::HOVER)),
            "under the pointer: {:?}",
            quads_within(cx, today)
        );
        cx.simulate_mouse_down(
            today.center(),
            gpui::MouseButton::Left,
            Modifiers::default(),
        );
        pass(cx, 200);
        let pressed = crate::fill_of(&body(WidgetState::HOVER | WidgetState::PRESSED), "fill")
            .expect("a fill")
            .expect("a fill");
        assert!(
            filled(cx, today, pressed),
            "pressed: {:?}",
            quads_within(cx, today)
        );
        cx.simulate_mouse_up(
            today.center(),
            gpui::MouseButton::Left,
            Modifiers::default(),
        );
    }

    const DARK_BOX: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#232629" d="M0 0h16v16H0z"/></svg>"##;

    /// K272: KDatePicker's arrows are auto-raised tool buttons, whose icon
    /// KDE lightens under the pointer and pressed (K268): the month's back
    /// arrow, a #232629 picture, is #232629 at rest and #595d61 under the
    /// pointer and pressed, under kde-breeze light.
    #[test]
    fn the_month_arrow_is_lightened_under_the_pointer_and_pressed() {
        use super::super::disabled::{assert_close, no_gpu, pixels_held};
        use crate::widgets::date_field::{Turn, turn};
        const NAME: &str = "widgets::tests::date_field::by_name::the_month_arrow_is_lightened_under_the_pointer_and_pressed";
        if no_gpu() {
            return;
        }
        if !in_child() {
            let ran = run(NAME, Child::kde("dark"), |icons| {
                write_scalable_theme(icons, "dark", &[("arrow-left", DARK_BOX)])
            });
            assert!(ran.is_ok(), "{ran:?}");
            return;
        }
        let mut r = kde();
        r.icons.theme = Some("dark".to_owned().into());
        let on = Some([14.0, 16.0]);
        for (pointer, held, want) in [
            (None, false, 0x232629),
            (on, false, 0x595d61),
            (on, true, 0x595d61),
        ] {
            let build: Build = Box::new(|window, cx| {
                let state = window.use_keyed_state("df", cx, DateFieldState::new);
                let back = Turn {
                    back: true,
                    years: false,
                    kdate: true,
                };
                let button = turn(back, &state, window, cx);
                div()
                    .w(px(40.))
                    .h(px(40.))
                    .children(button)
                    .into_any_element()
            });
            let at = pixels_held(&r, false, pointer, held, build);
            assert_close(at(14, 16), want, &format!("{pointer:?}, held {held}"));
        }
    }
}

/// K272: the month's and the year's names are KDatePicker's auto-raised
/// tool buttons, not push buttons: with short names neither takes the
/// least width kde-breeze gives a push button with text (`button.body`'s,
/// Breeze's 80 and its frame).
#[gpui::test]
fn the_month_and_the_year_are_tool_buttons(cx: &mut TestAppContext) {
    let r = kde();
    let least = r.button.body(WidgetState::NONE).min_size[0];
    assert!(
        least.is_some(),
        "kde-breeze states a push button's least width"
    );
    let least = least.unwrap_or_default();
    let short = std::array::from_fn(|ix| gpui::SharedString::from(format!("M{}", ix + 1)));
    let (cx, _) = opened(cx, Some(&r), DateLocale::default().month_names(short));
    for name in ["native-month", "native-year"] {
        let width = f32::from(bounds(cx, name).size.width);
        assert!(
            width < least,
            "{name} is {width} wide, a push button {least}"
        );
    }
}
