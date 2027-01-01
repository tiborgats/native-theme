//! Two cases that read a time (`--button-pass --remaining times-…`): how
//! long a tool tip stays after the cursor has left its button, and after how
//! long away the next one comes without its delay (`times-tooltip`); how long
//! a list waits before it scrolls a half-hidden row that was pressed into
//! view (`times-reveal`). Every trial is made twice.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2_app_kit::{NSBezelStyle, NSButton, NSButtonType, NSControlSize, NSTableView, NSWindow};
use objc2_core_graphics::{CGEventFlags, CGEventType, CGMouseButton};
use objc2_foundation::{NSIndexSet, NSPoint, NSRect, NSSize};
use toml::{Table, Value};

use super::keys::{list_menus, window_numbers};
use super::trials::{close, move_to, tip_window, titled};
use super::{click_rest, clip_y, half_hidden_row, list_in, post_mouse, pump_for};
use crate::macos::buttons::{Parking, Pass, park_text, timeline};
use crate::macos::{SETTLE_STEPS, control_common, ffi, ns, rect_text};
use crate::out;

const CONTENT: NSSize = NSSize::new(400.0, 320.0);
const ROUNDS: u32 = 2;
const POLL: Duration = Duration::from_millis(5);

fn ms_since(began: Instant) -> Value {
    out::float(began.elapsed().as_secs_f64() * 1000.0)
}

/// The trials of `t` under `trials`, and how many there should be.
fn put_trials(t: &mut Table, trials: Table, planned: usize) {
    out::put(
        t,
        "planned",
        out::int(i64::try_from(planned).unwrap_or(i64::MAX)),
    );
    out::put_table(t, "trials", trials);
}

// ── The tool tip ────────────────────────────────────────────────────────────

const BUTTON_AT: NSPoint = NSPoint::new(150.0, 200.0);

/// The times away, in milliseconds.
const AWAY_MS: [u64; 13] = [
    300, 325, 350, 375, 400, 425, 450, 475, 500, 525, 550, 575, 600,
];

/// The cursor's rest off the button before a trial, how long a tip is waited
/// for, how long it is left shown, and how long the windows are listed once
/// the cursor is back.
const REST: Duration = Duration::from_secs(3);
const WAIT: Duration = Duration::from_secs(8);
const SHOWN: Duration = Duration::from_millis(500);
const BACK: Duration = Duration::from_secs(3);

/// `[macos.button_pass.remaining]`, case `times-tooltip`.
pub(in crate::macos::buttons) fn tooltip_times_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window ({} x {} pt) with one push button with the tool tip \"Tip\"; per time away of {AWAY_MS:?} ms and round (away_<ms>_<round>): the cursor left at the park point ({}) for {} ms, warped onto the button's centre with a mouse-moved (on_ms), NSApp's windows polled every {} ms until a visible one's class name holds ToolTip (shown_ms; at most {} ms), {} ms later moved off (off_ms), after the time away moved onto the button again (back_ms) and left there {} ms; windows: the process's windows that were not on the screen when the trial began, listed by a second thread every 5 ms, each listing that differs from the one before as [ms, number@alpha]. Every time is in ms since the listing began: the tip goes where its alpha falls after off_ms, and the next one comes without the delay where a listing shows it sooner after back_ms than shown_ms lies after on_ms",
            CONTENT.width,
            CONTENT.height,
            park_text(Parking::Events),
            REST.as_millis(),
            POLL.as_millis(),
            WAIT.as_millis(),
            SHOWN.as_millis(),
            BACK.as_millis(),
        )),
    );
    let (window, content) = match titled(pass, CONTENT) {
        Ok(made) => made,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let button = NSButton::new(pass.mtm);
    button.setButtonType(NSButtonType::MomentaryPushIn);
    button.setBezelStyle(NSBezelStyle::Push);
    button.setTitle(&ns("Button"));
    button.setToolTip(Some(&ns("Tip")));
    control_common(&button, NSControlSize::Regular);
    button.sizeToFit();
    button.setFrameOrigin(BUTTON_AT);
    content.addSubview(&button);
    let _ = pass.present(&window, &mut t);
    pass.settle(&window, SETTLE_STEPS);
    let mut trials = Table::new();
    for round in 1..=ROUNDS {
        for away in AWAY_MS {
            let trial = tip_trial(pass, &window, &button, Duration::from_millis(away));
            let row = trial.unwrap_or_else(|reason| {
                let mut row = Table::new();
                out::put(&mut row, "error", out::unavailable(reason));
                row
            });
            out::put_table(&mut trials, &format!("away_{away}_{round}"), row);
        }
    }
    put_trials(
        &mut t,
        trials,
        AWAY_MS.len().saturating_mul(ROUNDS as usize),
    );
    close(&window);
    t
}

/// One time away, as the case's method says.
fn tip_trial(
    pass: &Pass<'_>,
    window: &NSWindow,
    button: &NSButton,
    away: Duration,
) -> Result<Table, String> {
    let at = timeline::quartz_centre(pass, button);
    let park = pass.park_quartz(window, Parking::Events)?;
    let mut made = move_to(park);
    pump_for(pass.app, REST);
    if let Some(reason) = pass.posts_error(window, &[at, park], false) {
        return Err(reason);
    }
    let base = window_numbers()?;
    let ended = Arc::new(AtomicBool::new(false));
    let began = Instant::now();
    let thread = list_menus(base, began, &ended);
    let mut row = Table::new();
    out::put(&mut row, "on_ms", ms_since(began));
    made &= move_to(at);
    let mut shown = false;
    while !shown && began.elapsed() < WAIT {
        pump_for(pass.app, POLL);
        shown = tip_window(pass.app).is_some();
    }
    if shown {
        out::put(&mut row, "shown_ms", ms_since(began));
        pump_for(pass.app, SHOWN);
        out::put(&mut row, "off_ms", ms_since(began));
        made &= move_to(park);
        pump_for(pass.app, away);
        out::put(&mut row, "back_ms", ms_since(began));
        made &= move_to(at);
        pump_for(pass.app, BACK);
    } else {
        out::put(
            &mut row,
            "error",
            out::unavailable(format!("no tool tip within {} ms", WAIT.as_millis())),
        );
    }
    made &= move_to(park);
    ended.store(true, Ordering::Release);
    let windows = thread
        .join()
        .map_err(|_| "the listing thread panicked".to_owned())?;
    out::put(&mut row, "events_made", out::boolean(made));
    out::put(&mut row, "windows", out::array(windows));
    Ok(row)
}

// ── The half-hidden row ─────────────────────────────────────────────────────

const LIST_FRAME: NSRect = NSRect::new(NSPoint::new(40.0, 60.0), NSSize::new(320.0, 220.0));

/// How long the press on the row is held, how long the clip view is read
/// before it and after its release, and the timer's step, in seconds.
const HOLDS_MS: [u64; 2] = [30, 1000];
const BEFORE: Duration = Duration::from_millis(200);
const AFTER: Duration = Duration::from_millis(1500);
const TICK: f64 = 0.005;

/// `[macos.button_pass.remaining]`, case `times-reveal`.
pub(in crate::macos::buttons) fn reveal_times_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window ({} x {} pt) with a view-based NSTableView in a scroll view {}; per hold of {HOLDS_MS:?} ms and round (hold_<ms>_<round>): the first row scrolled to, no row selected, then the list scrolled down by half a row so that a row lies across the bottom edge; a timer in the run loop's common modes (it fires while the table tracks the press) reads the clip view's origin y and the table's selected row every {} ms, each reading that differs from the one before kept as [ms, y, row] (changes); a second thread posts a mouse-down on the row's visible part {} ms after the first reading (down_ms) and the mouse-up after the hold (up_ms), and the reading goes on {} ms after that. Every time is in ms since the reading began: the wait is from down_ms or up_ms to the first change of y, the scroll itself from that change to the last",
            CONTENT.width,
            CONTENT.height,
            rect_text(LIST_FRAME),
            TICK * 1000.0,
            BEFORE.as_millis(),
            AFTER.as_millis(),
        )),
    );
    let (window, content) = match titled(pass, CONTENT) {
        Ok(made) => made,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let (table, source) = list_in(pass, &content, LIST_FRAME, None);
    let _ = pass.present(&window, &mut t);
    pass.settle(&window, SETTLE_STEPS);
    let mut trials = Table::new();
    for round in 1..=ROUNDS {
        for hold in HOLDS_MS {
            let trial = reveal_trial(pass, &window, &table, Duration::from_millis(hold));
            let row = trial.unwrap_or_else(|reason| {
                let mut row = Table::new();
                out::put(&mut row, "error", out::unavailable(reason));
                row
            });
            out::put_table(&mut trials, &format!("hold_{hold}_{round}"), row);
            pump_for(pass.app, click_rest());
        }
    }
    put_trials(
        &mut t,
        trials,
        HOLDS_MS.len().saturating_mul(ROUNDS as usize),
    );
    ffi::set_table_source(&table, None);
    drop(source);
    close(&window);
    t
}

/// One press, as the case's method says.
fn reveal_trial(
    pass: &Pass<'_>,
    window: &NSWindow,
    table: &Retained<NSTableView>,
    hold: Duration,
) -> Result<Table, String> {
    let mut row = Table::new();
    table.selectRowIndexes_byExtendingSelection(&NSIndexSet::new(), false);
    table.scrollRowToVisible(0);
    let at = half_hidden_row(pass, window, table, &mut row)
        .ok_or("no row lies across the visible rectangle's bottom edge")?;
    if let Some(reason) = pass.posts_error(window, &[at], false) {
        return Err(reason);
    }
    let scroll = table
        .enclosingScrollView()
        .ok_or("the table has no scroll view")?;
    let began = Instant::now();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let timer = {
        let (changes, table) = (Rc::clone(&changes), table.clone());
        let last = RefCell::new(None);
        ffi::common_modes_timer(pass.mtm, TICK, move || {
            let now = (clip_y(&scroll), table.selectedRow());
            if last.replace(Some(now)) != Some(now) {
                changes.borrow_mut().push(out::array(vec![
                    ms_since(began),
                    out::float(now.0),
                    out::int_isize(now.1),
                ]));
            }
        })
    };
    let hand = std::thread::spawn(move || {
        let (left, none) = (CGMouseButton::Left, CGEventFlags(0));
        std::thread::sleep(BEFORE);
        let down_ms = ms_since(began);
        let down = post_mouse(CGEventType::LeftMouseDown, at, left, none);
        std::thread::sleep(hold);
        let up_ms = ms_since(began);
        let up = post_mouse(CGEventType::LeftMouseUp, at, left, none);
        (down_ms, up_ms, down && up)
    });
    pump_for(pass.app, BEFORE.saturating_add(hold).saturating_add(AFTER));
    timer.invalidate();
    let (down_ms, up_ms, made) = hand
        .join()
        .map_err(|_| "the posting thread panicked".to_owned())?;
    out::put(&mut row, "down_ms", down_ms);
    out::put(&mut row, "up_ms", up_ms);
    out::put(&mut row, "events_made", out::boolean(made));
    out::put(&mut row, "changes", out::array(changes.take()));
    Ok(row)
}
