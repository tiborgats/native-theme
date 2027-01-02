//! A calendar's days as `calendar.day` and `calendar.day_label` state them:
//! their box and their number, each day of its kind and state.

use native_theme::{CalendarDay, CalendarRule, Color, Paint, PartPatch, ThemePatch};

use super::*;

const IN_MONTH: &str = "native-day-2020-12-18";
/// A day of the week after the chosen one, next to no other case.
const TODAY: &str = "native-day-2020-12-22";
const OTHER: &str = "native-day-2021-01-01";
const CHOSEN_DAY: &str = "native-day-2020-12-16";

const RED: Color = Color::rgb(1.0, 0.0, 0.0);
const GREEN: Color = Color::rgb(0.0, 1.0, 0.0);
const BLUE: Color = Color::rgb(0.0, 0.0, 1.0);
const YELLOW: Color = Color::rgb(1.0, 1.0, 0.0);
const MAGENTA: Color = Color::rgb(1.0, 0.0, 1.0);
const CYAN: Color = Color::rgb(0.0, 1.0, 1.0);

/// A calendar open at [`CHOSEN`] under `r`, today the 22nd; where `refuse`,
/// the chosen day alone may be chosen.
fn open<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    refused: bool,
) -> &'a mut VisualTestContext {
    open_on(cx, r, refused, || date(2020, 12, 22))
}

/// [`open`], on the day `today`.
fn open_on<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    refused: bool,
    today: fn() -> Date,
) -> &'a mut VisualTestContext {
    let (cx, field) = closed(cx, Some(r), DateLocale::default());
    cx.update(|_, cx| {
        field.state.update(cx, |s, _| s.set_today(today));
    });
    if refused {
        refuse(cx, &field, |day: &Date| *day != CHOSEN);
    }
    click(cx, "date");
    assert!(field.is_open(cx), "a press opens it");
    pointer_away(cx);
    cx
}

/// The boxes painted centred in the cell of `day`, to a pixel, by their
/// width, height and colour.
fn boxes(cx: &mut VisualTestContext, day: &'static str) -> Vec<([f32; 2], [u8; 4])> {
    let cell = bounds(cx, day);
    fills(cx)
        .into_iter()
        .filter(|(b, c)| {
            let off = b.center() - cell.center();
            c.a > 0.0 && off.x.abs() <= px(1.0) && off.y.abs() <= px(1.0)
        })
        .map(|(b, c)| ([b.size.width, b.size.height].map(f32::from), rgba8(c)))
        .collect()
}

fn fill(colour: Color) -> PartPatch {
    PartPatch::new().fill(Paint::Solid(colour))
}

/// Each day's box is 30 high and wide, centred in its cell, in the colour
/// stated for its kind and state: a day of the month red and green under
/// the pointer, today blue, another month's day yellow, the chosen one
/// magenta, one that may not be chosen cyan. Without the reader no day at
/// rest has a box, and today has the whole cell's ground.
#[gpui::test]
fn every_day_has_the_box_stated_for_it(base: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.calendar.refused_day_fill = None;
    let sized = fill(RED).min_size([Some(30.0), Some(30.0)]);
    let state = |state, colour| CalendarRule::new().states(state).day(fill(colour));
    let kind = |day, colour| CalendarRule::new().variant(day).day(fill(colour));
    r.apply_patch(
        &ThemePatch::new()
            .calendar(CalendarRule::new().day(sized))
            .calendar(kind(CalendarDay::Today, BLUE))
            .calendar(kind(CalendarDay::OtherMonth, YELLOW))
            .calendar(state(WidgetState::HOVER, GREEN))
            .calendar(state(WidgetState::SELECTED, MAGENTA))
            .calendar(state(WidgetState::DISABLED, CYAN)),
    );
    let want = |colour: Color| vec![([30.0, 30.0], rgba8(crate::hsla(colour)))];
    {
        let mut app = base.clone();
        let cx = open(&mut app, &r, false);
        for (day, colour) in [
            (IN_MONTH, RED),
            (TODAY, BLUE),
            (OTHER, YELLOW),
            (CHOSEN_DAY, MAGENTA),
        ] {
            assert_eq!(boxes(cx, day), want(colour), "{day}");
        }
        let over = bounds(cx, IN_MONTH).center();
        cx.simulate_mouse_move(over, None, Modifiers::default());
        settle(cx);
        assert_eq!(boxes(cx, IN_MONTH), want(GREEN), "under the pointer");
    }
    let mut app = base.clone();
    let cx = open(&mut app, &r, true);
    assert_eq!(boxes(cx, IN_MONTH), want(CYAN), "not to be chosen");
}

/// The stated size is a least one: a box 2 high and wide is as large as its
/// day's number. With the size taken as it stands the box is 2 by 2.
#[gpui::test]
fn a_days_box_grows_with_its_number(base: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let small = fill(RED).min_size([Some(2.0), Some(2.0)]);
    r.apply_patch(&ThemePatch::new().calendar(CalendarRule::new().day(small)));
    let cx = open(base, &r, false);
    let number = bounds(cx, "native-day-text-2020-12-18").size;
    let red = rgba8(crate::hsla(RED));
    let want = [number.width, number.height].map(f32::from);
    assert!(want[0] > 2.0, "{number:?}");
    let got = boxes(cx, IN_MONTH);
    let close = |got: [f32; 2]| (0..2).all(|i| (got[i] - want[i]).abs() <= 1.0);
    assert!(
        matches!(got[..], [(size, colour)] if colour == red && close(size)),
        "{got:?} round {want:?}"
    );
}

/// Where the theme states a fill for a day that may not be chosen, that
/// day has it, and not the box `calendar.day` states disabled.
#[gpui::test]
fn a_refused_days_fill_goes_before_its_box(base: &mut TestAppContext) {
    let mut r = kde();
    assert!(r.calendar.refused_day_fill.is_some(), "precondition");
    let small = fill(CYAN).min_size([Some(8.0), Some(8.0)]);
    r.apply_patch(
        &ThemePatch::new().calendar(CalendarRule::new().states(WidgetState::DISABLED).day(small)),
    );
    let cx = open(base, &r, true);
    let cyan = rgba8(crate::hsla(CYAN));
    assert!(boxes(cx, IN_MONTH).iter().all(|(_, c)| *c != cyan));
}

/// A cell is no smaller than the box stated for a day: 70 wide and 60 high.
/// Without the reader the cells of kde-breeze are 24 high (K187).
#[gpui::test]
fn a_cell_holds_the_stated_box(base: &mut TestAppContext) {
    let mut r = kde();
    let large = PartPatch::new().min_size([Some(70.0), Some(60.0)]);
    r.apply_patch(&ThemePatch::new().calendar(CalendarRule::new().day(large)));
    let cx = open(base, &r, false);
    let cell = bounds(cx, IN_MONTH).size;
    assert_eq!(f32::from(cell.height), 60.0);
    assert!(f32::from(cell.width) >= 69.5, "{cell:?}");
}

/// The line of a chosen today 2 wide with its centre line 5 inside its box of
/// 30 is a ring of 22, 4 inside the box on every side. With the inset unread
/// it is 30, at the box's edge.
#[gpui::test]
fn a_chosen_todays_line_lies_at_its_inset(base: &mut TestAppContext) {
    use super::button::same;
    use native_theme::{Corners, Stroke};

    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let sized = fill(RED)
        .min_size([Some(30.0), Some(30.0)])
        .corners(Corners::NONE)
        .stroke(Stroke::None);
    let lined = PartPatch::new()
        .stroke(Stroke::uniform(2.0, YELLOW))
        .stroke_inset(5.0);
    let today = CalendarRule::new()
        .variant(CalendarDay::Today)
        .states(WidgetState::SELECTED);
    r.apply_patch(
        &ThemePatch::new()
            .calendar(CalendarRule::new().day(sized))
            .calendar(today.day(lined)),
    );
    let cx = open_on(base, &r, false, || CHOSEN);
    let cell = bounds(cx, CHOSEN_DAY);
    let yellow = crate::hsla(YELLOW);
    // The line of a square box is painted in four strips, put back into
    // their quad here.
    let rings: Vec<[f32; 2]> = cx.update(|window, _| {
        let scale = window.scale_factor();
        let cell = cell.scale(scale);
        scene_quads(window)
            .iter()
            .filter(|q| cell.contains(&q.bounds.center()))
            .filter(|q| q.border_widths.top.0 > 0.0 && same(q.border_color, yellow))
            .map(|q| [q.bounds.size.width.0, q.bounds.size.height.0].map(|side| side / scale))
            .collect()
    });
    assert_eq!(rings, [[22.0, 22.0]]);
}

/// The colours of the glyphs painted in the cell of `day`.
#[cfg(feature = "gpui-fast")]
fn inks(cx: &mut VisualTestContext, day: &'static str) -> Vec<[u8; 4]> {
    let cell = bounds(cx, day);
    cx.update(|window, _| {
        let area = cell.scale(window.scale_factor());
        super::scene_read::scene_glyphs(window)
            .into_iter()
            .filter(|(glyph, _)| area.contains(&glyph.center()))
            .map(|(_, colour)| rgba8(colour))
            .collect()
    })
}

/// `base` with a text system whose glyphs are painted.
#[cfg(feature = "gpui-fast")]
fn lettered(base: &TestAppContext) -> TestAppContext {
    TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(super::scene_read::PaintedGlyphs),
    )
}

/// Where the theme states a colour for a day's number and none for one that
/// may not be chosen, that day's number is in gpui-component's muted colour,
/// and another month's in that month's own; where it states one, in that.
/// With the enabled day's colour taken for it the first is red, as a day
/// that may be chosen.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_refused_day_is_faded_unless_the_theme_states_its_colour(base: &mut TestAppContext) {
    use native_theme::TextPatch;

    let ink = |colour| TextPatch::new().color(colour);
    for stated in [None, Some(CYAN)] {
        let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
        (r.calendar.holiday, r.calendar.refused_day_fill) = (None, None);
        let other = CalendarRule::new().variant(CalendarDay::OtherMonth);
        r.apply_patch(
            &ThemePatch::new()
                .calendar(CalendarRule::new().day_label(ink(RED)))
                .calendar(other.day_label(ink(YELLOW))),
        );
        if let Some(colour) = stated {
            let refused = CalendarRule::new().states(WidgetState::DISABLED);
            r.apply_patch(&ThemePatch::new().calendar(refused.day_label(ink(colour))));
        }
        let mut app = lettered(base);
        let cx = open(&mut app, &r, true);
        let muted = cx.update(|_, cx| gpui_component::Theme::global(cx).muted_foreground);
        let want = rgba8(stated.map_or(muted, crate::hsla));
        assert_ne!(want, rgba8(crate::hsla(RED)), "told apart");
        let got = inks(cx, IN_MONTH);
        assert!(!got.is_empty(), "a number is painted");
        assert!(got.iter().all(|ink| *ink == want), "{stated:?}: {got:?}");
        if stated.is_none() {
            let yellow = rgba8(crate::hsla(YELLOW));
            let got = inks(cx, OTHER);
            assert!(got.iter().all(|ink| *ink == yellow), "{got:?}");
        }
    }
}

/// A day green under the pointer whose stated colour while it is pressed is
/// the resting red again is red then. With that taken for no change it stays
/// green.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_pressed_day_may_go_back_to_its_resting_colour(base: &mut TestAppContext) {
    use native_theme::TextPatch;

    let ink = |colour| TextPatch::new().color(colour);
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.calendar.holiday = None;
    let hover = CalendarRule::new().states(WidgetState::HOVER);
    r.apply_patch(
        &ThemePatch::new()
            .calendar(CalendarRule::new().day_label(ink(RED)))
            .calendar(hover.day_label(ink(GREEN))),
    );
    let mut app = lettered(base);
    let cx = open(&mut app, &r, false);
    let at = bounds(cx, IN_MONTH).center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    settle(cx);
    for (pressed, colour) in [(false, GREEN), (true, RED)] {
        if pressed {
            cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
            settle(cx);
        }
        let (got, want) = (inks(cx, IN_MONTH), rgba8(crate::hsla(colour)));
        assert!(!got.is_empty(), "a number is painted");
        assert!(got.iter().all(|ink| *ink == want), "{pressed}: {got:?}");
    }
}

/// A day's number has the colour stated for its kind and state, and another
/// one under the pointer; in KDE's date table (`calendar.table_placement`)
/// today and another month's day keep the table's own. Without the reader
/// each has the list's text's or gpui-component's.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn every_number_has_the_colour_stated_for_it(base: &mut TestAppContext) {
    use native_theme::TextPatch;

    for (preset, kdate) in [(Preset::Adwaita, false), (Preset::KdeBreeze, true)] {
        let mut r = preset_resolved(preset, &ThemeContext::light());
        r.calendar.holiday = None;
        let ink = |colour| TextPatch::new().color(colour);
        let kind = |day, colour| CalendarRule::new().variant(day).day_label(ink(colour));
        let hover = CalendarRule::new().states(WidgetState::HOVER);
        r.apply_patch(
            &ThemePatch::new()
                .calendar(CalendarRule::new().day_label(ink(RED)))
                .calendar(kind(CalendarDay::Today, BLUE))
                .calendar(kind(CalendarDay::OtherMonth, YELLOW))
                .calendar(hover.day_label(ink(GREEN))),
        );
        let mut app = lettered(base);
        let cx = open(&mut app, &r, false);
        for (day, colour, stays) in [
            (IN_MONTH, RED, false),
            (TODAY, BLUE, kdate),
            (OTHER, YELLOW, kdate),
        ] {
            let got = inks(cx, day);
            assert!(!got.is_empty(), "{preset:?}, {day}: a number is painted");
            let own = rgba8(crate::hsla(colour));
            assert!(
                got.iter().all(|ink| (*ink == own) != stays),
                "{preset:?}, {day}: {got:?}"
            );
        }
        let over = bounds(cx, IN_MONTH).center();
        cx.simulate_mouse_move(over, None, Modifiers::default());
        settle(cx);
        let got = inks(cx, IN_MONTH);
        let green = rgba8(crate::hsla(GREEN));
        assert!(got.iter().all(|ink| *ink == green), "{preset:?}: {got:?}");
    }
}
