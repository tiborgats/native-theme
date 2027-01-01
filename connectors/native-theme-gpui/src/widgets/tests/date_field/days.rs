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
    let (cx, field) = closed(cx, Some(r), DateLocale::default());
    cx.update(|_, cx| {
        field
            .state
            .update(cx, |s, _| s.set_today(|| date(2020, 12, 22)));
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

/// A day's number has the colour stated for its kind and state, and another
/// one under the pointer; in KDE's date table (`calendar.table_placement`)
/// today and another month's day keep the table's own. Without the reader
/// each has the list's text's or gpui-component's.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn every_number_has_the_colour_stated_for_it(base: &mut TestAppContext) {
    use super::scene_read::{PaintedGlyphs, scene_glyphs};
    use native_theme::TextPatch;

    fn inks(cx: &mut VisualTestContext, day: &'static str) -> Vec<[u8; 4]> {
        let cell = bounds(cx, day);
        cx.update(|window, _| {
            let area = cell.scale(window.scale_factor());
            scene_glyphs(window)
                .into_iter()
                .filter(|(glyph, _)| area.contains(&glyph.center()))
                .map(|(_, colour)| rgba8(colour))
                .collect()
        })
    }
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
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(PaintedGlyphs),
        );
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
