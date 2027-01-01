//! How a day that may not be chosen is drawn (`calendar.refused_day_fill`,
//! kde-more.md K236).

use super::*;

/// Friday the 18th, in the chosen day's week.
const DAY: &str = "native-day-2020-12-18";

/// A calendar open at [`CHOSEN`], the one day that may be chosen.
fn refusing<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
) -> (&'a mut VisualTestContext, Field) {
    let (cx, field) = closed(cx, Some(r), DateLocale::default());
    refuse(cx, &field, |day: &Date| *day != CHOSEN);
    click(cx, "date");
    assert!(field.is_open(cx), "a press opens it");
    (cx, field)
}

/// A day that may not be chosen has the stated fill in the chosen day's
/// place, the hovered one with the pointer in its cell, and a press on it
/// chooses nothing; the chosen day keeps its highlight. Without the reader
/// it has no fill. Where the theme states no fill under the pointer, it
/// keeps the one at rest; where it states none at all, there is none.
#[gpui::test]
fn a_refused_day_has_its_own_fill(base: &mut TestAppContext) {
    let mut r = kde();
    let rest = native_theme::Color::rgb(0.9, 0.2, 0.1);
    let over = native_theme::Color::rgb(0.1, 0.7, 0.3);
    let margin = r.calendar.highlight_margin.expect("stated");
    for (rest, over, lit) in [
        (Some(rest), Some(over), Some(over)),
        (Some(rest), None, Some(rest)),
        (None, None, None),
    ] {
        r.calendar.refused_day_fill = rest;
        r.calendar.refused_day_hover_fill = over;
        let mut app = base.clone();
        let (cx, field) = refusing(&mut app, &r);
        let cell = bounds(cx, DAY);
        let day = within(cell, margin);
        let visible = |c: Option<gpui::Hsla>| c.filter(|c| c.a > 0.0).map(rgba8);
        let want = |c: Option<native_theme::Color>| c.map(|c| rgba8(crate::hsla(c)));
        pointer_away(cx);
        assert_eq!(visible(fill_on(cx, day)), want(rest), "at rest");
        let chosen = within(bounds(cx, "native-day-2020-12-16"), margin);
        assert_eq!(
            fill_on(cx, chosen),
            highlight(&r, WidgetState::SELECTED),
            "the chosen day"
        );
        // In the cell and outside the highlight.
        let corner = cell.origin + gpui::point(px(0.5), px(0.5));
        cx.simulate_mouse_move(corner, None, Modifiers::default());
        settle(cx);
        assert_eq!(visible(fill_on(cx, day)), want(lit), "under the pointer");
        click(cx, DAY);
        assert!(field.is_open(cx), "a press leaves the calendar open");
        assert_eq!(field.date(cx), Some(CHOSEN), "and the date as it was");
    }
}

/// The day keeps the text of a day that may be chosen where the theme states
/// its fill, and has the other months' where it states none, as before.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_refused_days_text_stays_where_its_fill_is_stated(base: &mut TestAppContext) {
    use super::scene_read::{PaintedGlyphs, scene_glyphs};

    for stated in [true, false] {
        let mut r = kde();
        if !stated {
            r.calendar.refused_day_fill = None;
            r.calendar.refused_day_hover_fill = None;
        }
        let state = if stated {
            WidgetState::NONE
        } else {
            WidgetState::DISABLED
        };
        let want = crate::text_color_of(&r.list.item_label(ListQuery::new(state)));
        let want = want.expect("kde-breeze states a row's text");
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(PaintedGlyphs),
        );
        let (cx, _) = refusing(&mut app, &r);
        pointer_away(cx);
        let cell = bounds(cx, DAY);
        let colours: Vec<gpui::Hsla> = cx.update(|window, _| {
            let area = cell.scale(window.scale_factor());
            scene_glyphs(window)
                .into_iter()
                .filter(|(glyph, _)| area.contains(&glyph.center()))
                .map(|(_, colour)| colour)
                .collect()
        });
        assert!(!colours.is_empty(), "the day's number is painted");
        for colour in colours {
            assert_eq!(rgba8(colour), rgba8(want), "stated {stated}");
        }
    }
}
