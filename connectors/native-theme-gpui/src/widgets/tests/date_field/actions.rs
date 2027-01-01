//! The rows of dates under the calendar (`calendar.popup_date_actions`,
//! kde-more.md K859, K978).

use super::*;

const ROWS: [&str; 9] = [
    "native-laid-row-0",
    "native-laid-row-1",
    "native-laid-row-2",
    "native-laid-row-3",
    "native-laid-row-4",
    "native-laid-row-5",
    "native-laid-row-6",
    "native-laid-row-7",
    "native-laid-row-8",
];

/// A calendar open at [`CHOSEN`] under `r`, the day it is K978's 25
/// December 2026.
fn open_on<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
) -> (&'a mut VisualTestContext, Field) {
    let (cx, field) = closed(cx, Some(r), DateLocale::default());
    cx.update(|_, cx| {
        field
            .state
            .update(cx, |s, _| s.set_today(|| date(2026, 12, 25)));
    });
    click(cx, "date");
    assert!(field.is_open(cx), "a press opens it");
    (cx, field)
}

/// Whether the row at `row` is filled as `r`'s highlighted menu row.
fn highlighted(cx: &mut VisualTestContext, r: &ResolvedTheme, row: Bounds<Pixels>) -> bool {
    let want = crate::fill_color(&r.menu.item(WidgetState::HOVER)).map(rgba8);
    assert!(want.is_some(), "precondition");
    fills(cx).iter().any(|(b, c)| {
        row.contains(&b.center()) && b.size.width > row.size.width / 2.0 && Some(rgba8(*c)) == want
    })
}

/// K978: each row's date counts from today, not from the date shown; a
/// click sets it, reports it and closes the popup with the focus back on the
/// field. Without the reader there is no row to click.
#[gpui::test]
fn a_row_sets_its_date_from_today(base: &mut TestAppContext) {
    let r = kde();
    assert_eq!(r.calendar.popup_date_actions, Some(true), "precondition");
    for (row, want) in ROWS.into_iter().zip([
        date(2027, 12, 25),
        date(2027, 1, 25),
        date(2027, 1, 1),
        date(2026, 12, 26),
        date(2026, 12, 25),
        date(2026, 12, 24),
        date(2026, 12, 18),
        date(2026, 11, 25),
        date(2025, 12, 25),
    ]) {
        let mut app = base.clone();
        let (cx, field) = open_on(&mut app, &r);
        click(cx, row);
        assert_eq!(field.date(cx), Some(want), "{row}");
        assert_eq!(*field.told.borrow(), [want], "{row}: reported");
        assert!(!field.is_open(cx), "{row}: closed");
        let focused = cx.update(|window, cx| {
            let focus = gpui::Focusable::focus_handle(field.state.read(cx), cx);
            focus.is_focused(window)
        });
        assert!(focused, "{row}: the field has the focus");
    }
}

/// The rows are the menu's: as wide as the calendar, each lower than the one
/// before, and the one under the pointer alone in the highlight of a menu's
/// row. Drawn without the pointer's state none would have it.
#[gpui::test]
fn the_rows_are_a_menus(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, _) = open_on(cx, &r);
    let grid = bounds(cx, "native-date-line");
    let rows = ROWS.map(|row| bounds(cx, row));
    assert!(rows[0].top() > grid.bottom(), "under the calendar");
    for pair in rows.windows(2) {
        assert!(pair[1].top() >= pair[0].bottom(), "{pair:?}");
        assert_eq!(pair[1].size, pair[0].size);
        assert_eq!(pair[1].left(), pair[0].left());
    }
    let lit = |cx: &mut VisualTestContext| rows.map(|row| highlighted(cx, &r, row));
    pointer_away(cx);
    assert_eq!(lit(cx), [false; 9], "the pointer elsewhere");
    for ix in [3, 7] {
        cx.simulate_mouse_move(rows[ix].center(), None, Modifiers::default());
        settle(cx);
        assert_eq!(lit(cx), std::array::from_fn(|at| at == ix), "on row {ix}");
    }
}

/// The Tab order goes on from the calendar's controls to the rows, the one
/// with the focus is highlighted, and Enter chooses it, as a click does.
#[gpui::test]
fn enter_chooses_the_row_with_the_focus(cx: &mut TestAppContext) {
    let r = kde();
    let (cx, field) = open_on(cx, &r);
    pointer_away(cx);
    let second = bounds(cx, ROWS[1]);
    let mut lit = false;
    for _ in 0..12 {
        focus_next(cx);
        settle(cx);
        if highlighted(cx, &r, second) {
            lit = true;
            break;
        }
    }
    assert!(lit, "the focus reaches the second row");
    press(cx, "enter");
    assert_eq!(field.date(cx), Some(date(2027, 1, 25)), "next month's day");
    assert!(!field.is_open(cx), "closed");
}

/// Of the pointer and the focus the last to come to a row highlights it, and
/// Enter chooses the highlighted one. With the pointer's row always first,
/// Enter chose another than the one shown.
#[gpui::test]
fn enter_chooses_the_highlighted_row(base: &mut TestAppContext) {
    let r = kde();
    for (pointer_last, want) in [(false, date(2027, 1, 25)), (true, date(2026, 12, 26))] {
        let mut app = base.clone();
        let (cx, field) = open_on(&mut app, &r);
        let (second, fourth) = (bounds(cx, ROWS[1]), bounds(cx, ROWS[3]));
        let on_fourth = |cx: &mut VisualTestContext, by: f32| {
            let at = fourth.center() + point(px(by), px(0.));
            cx.simulate_mouse_move(at, None, Modifiers::default());
            settle(cx);
        };
        on_fourth(cx, 0.);
        let mut steps = 0;
        while !highlighted(cx, &r, second) {
            steps += 1;
            assert!(steps < 13, "the focus reaches the second row");
            focus_next(cx);
            settle(cx);
        }
        assert!(!highlighted(cx, &r, fourth), "one row alone");
        if pointer_last {
            on_fourth(cx, 1.);
            assert!(highlighted(cx, &r, fourth) && !highlighted(cx, &r, second));
        }
        press(cx, "enter");
        assert_eq!(field.date(cx), Some(want), "{pointer_last}");
    }
}

/// K978: a range leaves out the rows of the dates it excludes, and the
/// others keep their dates.
#[gpui::test]
fn a_refused_date_has_no_row(cx: &mut TestAppContext) {
    let (cx, field) = closed(cx, Some(&kde()), DateLocale::default());
    cx.update(|_, cx| {
        field
            .state
            .update(cx, |s, _| s.set_today(|| date(2026, 12, 25)));
    });
    refuse(cx, &field, |day: &Date| *day > date(2027, 6, 25));
    click(cx, "date");
    assert!(!shown(cx, ROWS[0]), "next year's day");
    for row in &ROWS[1..] {
        assert!(shown(cx, row), "{row}");
    }
    click(cx, ROWS[1]);
    assert_eq!(field.date(cx), Some(date(2027, 1, 25)));
}

/// A theme that states no rows, or that there are none, has the calendar
/// alone, as before.
#[gpui::test]
fn no_rows_where_the_theme_states_none(base: &mut TestAppContext) {
    for actions in [None, Some(false)] {
        let mut r = kde();
        r.calendar.popup_date_actions = actions;
        let mut app = base.clone();
        let (cx, _) = open_on(&mut app, &r);
        for row in ROWS {
            assert!(!shown(cx, row), "{actions:?}: {row}");
        }
        assert!(!shown(cx, "native-menu-separator"), "{actions:?}");
    }
}
