//! A check mark drawn by a time of its own
//! (`checkbox.check_reveal_transition`).

use native_theme::{MarkReveal, Timing, Transition};

use super::*;

/// kde-breeze, whose box changes over 100 ms, its check mark drawn along its
/// lines over 400, or `duration`.
fn drawn_over(duration_ms: u32) -> ResolvedTheme {
    let mut r = kde();
    r.checkbox.check_reveal = Some(MarkReveal::DrawnAlong);
    r.checkbox.check_reveal_transition = Some(Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    r
}

/// The pixels of a mark of `r` whose centres lie 2.1 and 10.6 along its 12.0
/// on the line (4, 8) to (7, 11) to (12.5, 5.5) of 16, in `window`.
fn arms(r: &ResolvedTheme, window: &Window<'_>) -> Result<[(u32, u32); 2], String> {
    let centre = indicator(window).ok_or("no indicator")?.center();
    let size = r.checkbox.checkmark(WidgetState::CHECKED).size.round();
    let x0 = (centre.x - size / 2.0).round() as u32;
    let y0 = (centre.y - size / 2.0).round() as u32;
    Ok([(x0 + 5, y0 + 9), (x0 + 11, y0 + 6)])
}

/// The mark is drawn by its own 400 ms, apart from the box's 100: a quarter
/// in, the box whole, its left arm has its whole colour and its right end
/// none, and frames still follow; it is whole at 400 ms. From partially
/// checked it is whole at once. Without the transition it is whole at 100
/// ms, and half faded in at 50.
#[test]
fn the_check_mark_is_drawn_by_its_own_time() -> TestResult {
    let r = drawn_over(400);
    let none = mouse::Cursor::Unavailable;
    let mark = to_color(r.checkbox.checkmark(WidgetState::CHECKED).color);
    let mut t = Timed::new(checked_box(&r, Checked::Off)?, SIZE)?;
    let [left, end] = arms(&r, &t.window)?;
    let _ = t.at(0, none);
    t.window.rebuild(checked_box(&r, Checked::On)?);
    let _ = t.at(100, none);
    let quarter = t.at(220, none);
    assert!(near(Some(quarter.px(left)), mark), "the left arm");
    assert!(!near(Some(quarter.px(end)), mark), "the right end");
    assert!(quarter.redraw, "it is still drawn");
    let whole = t.at(500, none);
    assert!(near(Some(whole.px(end)), mark), "the right end at 400 ms");
    assert!(!whole.redraw);

    let mut t = Timed::new(checked_box(&r, Checked::Mixed)?, SIZE)?;
    let _ = t.at(0, none);
    t.window.rebuild(checked_box(&r, Checked::On)?);
    let at_once = t.at(100, none);
    assert!(near(Some(at_once.px(end)), mark), "from mixed");
    Ok(())
}

/// The partial mark is there at once where the mark has a time of its own,
/// and a mark of 0 ms is whole in the first frame. By the box's fade both
/// come over its 100 ms.
#[test]
fn the_partial_mark_and_one_of_no_time_are_there_at_once() -> TestResult {
    let r = drawn_over(0);
    let none = mouse::Cursor::Unavailable;
    let mut t = Timed::new(checked_box(&r, Checked::Off)?, SIZE)?;
    let [left, end] = arms(&r, &t.window)?;
    let b = indicator(&t.window).ok_or("no indicator")?;
    let square = (b.x as u32 + 8, b.y as u32 + 8);
    let _ = t.at(0, none);
    t.window.rebuild(checked_box(&r, Checked::Mixed)?);
    let mark = to_color(r.checkbox.checkmark(WidgetState::INDETERMINATE).color);
    assert!(near(Some(t.at(100, none).px(square)), mark), "the squares");

    let mut t = Timed::new(checked_box(&r, Checked::Off)?, SIZE)?;
    let _ = t.at(0, none);
    t.window.rebuild(checked_box(&r, Checked::On)?);
    let mark = to_color(r.checkbox.checkmark(WidgetState::CHECKED).color);
    let first = t.at(100, none);
    for at in [left, end] {
        assert!(near(Some(first.px(at)), mark), "{at:?}");
    }
    Ok(())
}
