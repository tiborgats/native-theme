//! The rows of dates under the calendar of a date field's popup
//! (`calendar.popup_date_actions`, kde-more.md K859, K978).

use std::rc::Rc;

use gpui::{App, Div, ElementId, Entity, ScrollHandle, Window};
use jiff::Span;
use jiff::civil::Date;

use super::DateFieldState;
use crate::widgets::ThemeSource;
use crate::widgets::menu::{LaidRow, laid_rows};

/// The rows: a year, a month, a week and a day on, today, and as far back.
pub(super) const ROWS: usize = 9;

/// The date of each row, top to bottom, counted from `today`; `None` where
/// the calendar has no such day.
pub(super) fn dates(today: Date) -> [Option<Date>; ROWS] {
    let by = |span: Span| today.checked_add(span).ok();
    [
        by(Span::new().years(1)),
        by(Span::new().months(1)),
        by(Span::new().days(7)),
        by(Span::new().days(1)),
        Some(today),
        by(Span::new().days(-1)),
        by(Span::new().days(-7)),
        by(Span::new().months(-1)),
        by(Span::new().years(-1)),
    ]
}

/// A menu's separator and a menu's rows of the dates of `state`'s field, of
/// the id `field`, without those the user may not choose: a choice takes the
/// date and closes the popup. `None` where the theme states no such rows.
/// `reveal` is [`laid_rows`]'s.
pub(super) fn rows(
    state: &Entity<DateFieldState>,
    field: &ElementId,
    reveal: Option<&ScrollHandle>,
    window: &mut Window,
    cx: &mut App,
) -> Option<Div> {
    let ThemeSource::Next(r) = ThemeSource::of(cx)?;
    if r.calendar.popup_date_actions != Some(true) {
        return None;
    }
    let s = state.read(cx);
    let labels = s.locale.words.date_actions.clone();
    let dates = dates((s.today)()).map(|date| date.filter(|date| s.takes(*date, cx)));
    let mut labels = labels.into_iter();
    let rows = dates.map(|date| {
        let label = labels.next()?;
        let (date, state) = (date?, state.clone());
        Some(LaidRow {
            label,
            choose: Rc::new(move |window, cx| {
                state.update(cx, |s, cx| s.accept(date, window, cx));
            }),
        })
    });
    Some(laid_rows(
        &(field.clone(), "dates").into(),
        rows,
        reveal,
        window,
        cx,
    ))
}
