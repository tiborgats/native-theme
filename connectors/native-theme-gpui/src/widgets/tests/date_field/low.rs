//! The popup in a window lower than it is: its content scrolls.

use super::*;

/// The popup.
const PANEL: &str = "date-calendar";
/// The rows of dates: the first, a middle one and the last.
const ROWS: [&str; 3] = [
    "native-laid-row-0",
    "native-laid-row-4",
    "native-laid-row-8",
];
const LAST: &str = "native-laid-row-8";

/// A calendar of kde-breeze open at [`CHOSEN`] in a window 600 wide and
/// `height` high, the day it is 25 December 2026.
fn open_in(cx: &mut TestAppContext, height: f32) -> (&mut VisualTestContext, Field) {
    let r = kde();
    let (cx, field) = closed(cx, Some(&r), DateLocale::default());
    cx.update(|_, cx| {
        field
            .state
            .update(cx, |s, _| s.set_today(|| date(2026, 12, 25)));
    });
    cx.simulate_resize(gpui::size(px(600.), px(height)));
    settle(cx);
    click(cx, "date");
    assert!(field.is_open(cx), "a press opens it");
    (cx, field)
}

/// Whether `name` lies in the popup, top to bottom, to half a pixel.
fn in_panel(cx: &mut VisualTestContext, name: &'static str) -> bool {
    let (panel, part) = (bounds(cx, PANEL), bounds(cx, name));
    part.top() >= panel.top() - px(0.5) && part.bottom() <= panel.bottom() + px(0.5)
}

/// In a window 400 high the popup, some 511 high with its rows of dates,
/// stays inside it, its month in view and its last row reached by the wheel,
/// where a click takes that row's date. Without the scrolling it is cut at
/// the window's edge and the row cannot be reached. In a high window it is
/// laid as high as it is.
#[gpui::test]
fn in_a_low_window_the_popup_scrolls(base: &mut TestAppContext) {
    let whole = {
        let mut app = base.clone();
        let (cx, _) = open_in(&mut app, 1000.);
        for row in ROWS {
            assert!(in_panel(cx, row), "{row}: a high window shows all");
        }
        bounds(cx, PANEL).size
    };
    assert!(whole.height > px(400.), "precondition: {whole:?}");
    let (cx, field) = open_in(base, 400.);
    let panel = bounds(cx, PANEL);
    assert!(
        panel.top() >= px(0.) && panel.bottom() <= px(400.),
        "{panel:?}"
    );
    assert!(panel.size.width >= whole.width, "{panel:?}, {whole:?}");
    assert!(in_panel(cx, "native-month"), "from its top");
    assert!(!in_panel(cx, LAST), "precondition");
    cx.simulate_event(gpui::ScrollEvent {
        position: panel.center(),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-2000.))),
        modifiers: Modifiers::default(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    settle(cx);
    assert!(in_panel(cx, LAST), "the wheel");
    click(cx, LAST);
    assert_eq!(field.date(cx), Some(date(2025, 12, 25)));
    click(cx, "date");
    assert!(in_panel(cx, "native-month"), "opened again from its top");
}

/// The focus that a key brings to a row of dates brings the row into view,
/// and so the grid as it comes back to it. Without it the highlight moves on
/// where nothing shows it.
#[gpui::test]
fn the_focus_scrolls_a_low_popup(cx: &mut TestAppContext) {
    let (cx, _) = open_in(cx, 400.);
    let menu = crate::fill_color(&kde().menu.item(WidgetState::HOVER)).map(rgba8);
    let lit = |cx: &mut VisualTestContext, row: Bounds<Pixels>| {
        fills(cx).iter().any(|(b, c)| {
            row.contains(&b.center())
                && b.size.width > row.size.width / 2.0
                && Some(rgba8(*c)) == menu
        })
    };
    pointer_away(cx);
    // The input is the keyboard's from here on.
    press(cx, "f9");
    let step = |cx: &mut VisualTestContext| {
        focus_next(cx);
        settle(cx);
    };
    let reach = |cx: &mut VisualTestContext, done: &dyn Fn(&mut VisualTestContext) -> bool| {
        for _ in 0..40 {
            if done(cx) {
                return true;
            }
            step(cx);
        }
        false
    };
    let last = |cx: &mut VisualTestContext| {
        let row = bounds(cx, LAST);
        lit(cx, row)
    };
    assert!(reach(cx, &last), "the focus reaches the last row");
    assert!(in_panel(cx, LAST), "in view");
    assert!(!in_panel(cx, "native-month"), "precondition");
    let day = |cx: &mut VisualTestContext| in_panel(cx, "native-day-2020-12-16");
    assert!(reach(cx, &day), "and the grid again");
}
