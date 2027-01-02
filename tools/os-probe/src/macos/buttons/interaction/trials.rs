//! The remaining cases that post events (`--button-pass --remaining`, run F),
//! each over a window of its own: a tool tip's text in the dark and the light
//! appearance (`tooltip`), two quick command-clicks on one row
//! (`cmd-click`), the pause after which a typed letter starts a new word in a
//! list (`type-select`), and the distance a drag starts at along each axis
//! and the diagonal (`drag-axes`). Every trial's numbers stand beside its
//! picture, and a trial that fails leaves its reason and the next one runs.

use std::time::{Duration, Instant};

use objc2::MainThreadOnly;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSAppearanceCustomization, NSApplication, NSBezelStyle, NSButton, NSButtonType, NSControlSize,
    NSEvent, NSTableView, NSTextView, NSView, NSWindow,
};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventFlags, CGEventTapLocation, CGEventType, CGMouseButton,
    CGWarpMouseCursorPosition,
};
use objc2_foundation::{NSIndexSet, NSPoint, NSRange, NSRect, NSSize};
use toml::{Table, Value};

use super::{
    KEY_B, KEY_E, ROWS, click_rest, list_in, post_mouse, pump_clicks, pump_for, range_value,
    row_point,
};
use crate::macos::buttons::remaining::{appearance, text_reads, top_colours};
use crate::macos::buttons::{Parking, Pass, park_text, timeline};
use crate::macos::shots::{self, Backdrop, PairAt};
use crate::macos::{
    APPEARANCES, SETTLE_STEPS, control_common, ffi, ns, point_text, pump, rect, rect_text,
};
use crate::out;

/// Every trial window's content origin on the screen.
const ORIGIN: NSPoint = NSPoint::new(80.0, 200.0);

const NO_FLAGS: CGEventFlags = CGEventFlags(0);

/// The run loop's pumping step between two reads.
const POLL: Duration = Duration::from_millis(5);

// ── The tool tip ────────────────────────────────────────────────────────────

const TIP_CONTENT: NSSize = NSSize::new(600.0, 200.0);

/// The buttons: name, title, tool tip and x in the content view. `blocks`'
/// tip is four U+2588 FULL BLOCK, whose inner pixels hold the text's colour
/// without antialiasing.
const TIPS: [(&str, &str, &str, f64); 3] = [
    ("words", "Words", "The quick brown fox", 20.0),
    (
        "blocks",
        "Blocks",
        "\u{2588}\u{2588}\u{2588}\u{2588}",
        220.0,
    ),
    (
        "lines",
        "Lines",
        "First line\n\u{2588}\u{2588}\u{2588}\u{2588}",
        420.0,
    ),
];
const TIP_BUTTON_Y: f64 = 100.0;

/// The trials in order: name, appearance key, and whether the application's
/// appearance is set rather than the window's. The dark one comes first: in
/// runs 53059862067 and 53068466399 no dark tip showed on macOS 27 after the
/// light ones.
const TIP_TRIALS: [(&str, &str, bool); 4] = [
    ("dark", "darkAqua", false),
    ("light", "aqua", false),
    ("dark_again", "darkAqua", false),
    ("dark_application", "darkAqua", true),
];

/// How often a tip is tried, the rest before each try, how long it is waited
/// for, when a second and third try move the cursor by 1 pt, and how long a
/// shown tip is left to fade in.
const TIP_TRIES: u32 = 3;
const TIP_REST: Duration = Duration::from_millis(1500);
const TIP_WAIT: Duration = Duration::from_secs(8);
const TIP_NUDGE: Duration = Duration::from_millis(1000);
const TIP_FADE: Duration = Duration::from_millis(500);

/// How many of a tip's commonest colours are kept.
const TIP_COLOURS: usize = 12;

/// A titled window whose content is `size` at `ORIGIN`, its content view
/// with it.
pub(super) fn titled(
    pass: &Pass<'_>,
    size: NSSize,
) -> Result<(Retained<NSWindow>, Retained<NSView>), String> {
    let window = ffi::titled_window(pass.mtm, NSRect::new(ORIGIN, size))?;
    window.setTitle(&ns(""));
    let content = window
        .contentView()
        .ok_or_else(|| "the titled window has no content view".to_owned())?;
    Ok((window, content))
}

pub(super) fn close(window: &NSWindow) {
    window.orderOut(None);
    window.close();
}

/// Keep a table's source for the rest of the process, which ends after its
/// one case: the table refers to it weakly and is not pointed away from it
/// (`list_in` in the parent module sets it).
fn keep(source: Retained<ffi::TableSource>) {
    let _ = Retained::into_raw(source);
}

/// Warp the cursor to `at` (Quartz points) and post a mouse-moved there:
/// whether the event was made.
pub(super) fn move_to(at: NSPoint) -> bool {
    let _ = CGWarpMouseCursorPosition(at);
    post_mouse(CGEventType::MouseMoved, at, CGMouseButton::Left, NO_FLAGS)
}

/// The class name of `window`.
fn window_class(window: &NSWindow) -> String {
    let any: &AnyObject = window;
    any.class().name().to_string_lossy().into_owned()
}

/// The first visible window of the application whose class name holds
/// "ToolTip".
pub(super) fn tip_window(app: &NSApplication) -> Option<Retained<NSWindow>> {
    app.windows()
        .iter()
        .find(|w| w.isVisible() && window_class(w).contains("ToolTip"))
}

/// `[macos.button_pass.remaining]`, case `tooltip`.
pub(in crate::macos::buttons) fn tooltip_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window (content {} x {} pt from {}) with three push buttons whose tool tips are {:?}; per trial (name, appearance, whether NSApp's appearance is set in place of the window's: {TIP_TRIALS:?}, in this order) and button: the cursor parked {}, the run loop pumped {} ms, the cursor warped onto the button's centre with a mouse-moved, NSApp's windows polled every {} ms for a visible one whose class name holds ToolTip for at most {} ms, up to {TIP_TRIES} tries, the second and third moving the cursor 1 pt to the right {} ms after the first move; a try without a tip lists NSApp's visible windows and the process's on-screen windows and captures the screen round the window (<trial>/<button>-none-<n>.png); a shown tip, {} ms later: frame, class, level, effective appearance, text (every view of the window: class, frame, and of a text field or view its string, its text colour resolved in sRGB under its own effective appearance, its font), pair ({}; <trial>/<button>-over-black.png, -over-white.png, -layer.png), and colours: the tip's frame alone captured over each backdrop (<trial>/<button>-frame-over-*.png) and its {TIP_COLOURS} commonest colours [#rrggbbaa, pixels]: the blocks' tip holds the text's colour in the blocks' inner pixels",
            TIP_CONTENT.width,
            TIP_CONTENT.height,
            point_text(ORIGIN),
            TIPS.map(|(name, _, tip, _)| (name, tip)),
            park_text(Parking::Events),
            TIP_REST.as_millis(),
            POLL.as_millis(),
            TIP_WAIT.as_millis(),
            TIP_NUDGE.as_millis(),
            TIP_FADE.as_millis(),
            shots::pair_text(),
        )),
    );
    let (window, content) = match titled(pass, TIP_CONTENT) {
        Ok(made) => made,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let backdrop = match Backdrop::new(pass.mtm) {
        Ok(made) => made,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let buttons = TIPS.map(|(name, title, tip, x)| {
        let b = NSButton::new(pass.mtm);
        b.setButtonType(NSButtonType::MomentaryPushIn);
        b.setBezelStyle(NSBezelStyle::Push);
        b.setTitle(&ns(title));
        control_common(&b, NSControlSize::Regular);
        b.sizeToFit();
        b.setFrameOrigin(NSPoint::new(x, TIP_BUTTON_Y));
        b.setToolTip(Some(&ns(tip)));
        content.addSubview(&b);
        (name, b)
    });
    let _ = pass.present(&window, &mut t);
    for (trial, key, through_application) in TIP_TRIALS {
        let mut per = Table::new();
        let look = match appearance(key) {
            Ok(look) => look,
            Err(reason) => {
                out::put(&mut t, trial, out::unavailable(reason));
                continue;
            }
        };
        if through_application {
            window.setAppearance(None);
            pass.app.setAppearance(Some(&look));
        } else {
            pass.app.setAppearance(None);
            window.setAppearance(Some(&look));
        }
        pass.settle(&window, SETTLE_STEPS);
        out::put(
            &mut per,
            "window_effectiveAppearance",
            out::text(window.effectiveAppearance().name().to_string()),
        );
        for (name, button) in &buttons {
            out::put_table(
                &mut per,
                name,
                tip_trial(pass, &window, &backdrop, button, trial, name),
            );
        }
        out::put_table(&mut t, trial, per);
    }
    pass.app.setAppearance(None);
    window.setAppearance(None);
    let _ = pass.park(&window, Parking::Events);
    close(&window);
    t
}

/// `button`'s tool tip tried up to `TIP_TRIES` times, and read where it
/// shows.
fn tip_trial(
    pass: &Pass<'_>,
    window: &NSWindow,
    backdrop: &Backdrop,
    button: &NSButton,
    trial: &str,
    name: &str,
) -> Table {
    let mut row = Table::new();
    let dir = pass.out_dir.join(trial);
    let at = timeline::quartz_centre(pass, button);
    out::put(&mut row, "cursor_quartz_xy", out::floats(&[at.x, at.y]));
    let mut tries = Vec::new();
    for n in 1..=TIP_TRIES {
        let mut one = Table::new();
        out::put_table(
            &mut one,
            "cursor_parked",
            pass.park(window, Parking::Events),
        );
        pump_for(pass.app, TIP_REST);
        if let Some(reason) = pass.posts_error(window, &[at], false) {
            out::put(&mut one, "error", out::unavailable(reason));
            tries.push(Value::Table(one));
            continue;
        }
        // A tip still there would be read as this button's.
        let stale = tip_window(pass.app).is_some();
        out::put(&mut one, "visible_before", out::boolean(stale));
        if stale {
            out::put(
                &mut one,
                "error",
                out::unavailable("a tool tip is visible before the move"),
            );
            tries.push(Value::Table(one));
            continue;
        }
        let start = Instant::now();
        out::put(&mut one, "moved", out::boolean(move_to(at)));
        let mut nudged = n == 1;
        let mut shown = None;
        let mut refused = None;
        while shown.is_none() && start.elapsed() < TIP_WAIT {
            pump_for(pass.app, POLL);
            shown = tip_window(pass.app);
            if shown.is_none() && !nudged && start.elapsed() >= TIP_NUDGE {
                nudged = true;
                let to = NSPoint::new(at.x + 1.0, at.y);
                refused = pass.posts_error(window, &[to], false);
                if refused.is_some() {
                    break;
                }
                let _ = move_to(to);
            }
        }
        if let Some(reason) = refused {
            out::put(
                &mut one,
                "error",
                out::unavailable(format!("before the 1 pt move: {reason}")),
            );
            tries.push(Value::Table(one));
            continue;
        }
        if let Some(tip) = shown {
            out::put(
                &mut one,
                "shown_after_ms",
                out::float(start.elapsed().as_secs_f64() * 1000.0),
            );
            tries.push(Value::Table(one));
            pump_for(pass.app, TIP_FADE);
            tip_reads(pass, &tip, backdrop, &mut row, trial, name);
            break;
        }
        out::put(
            &mut one,
            "shown_after_ms",
            out::unavailable(format!(
                "no tool tip window within {} ms",
                TIP_WAIT.as_millis()
            )),
        );
        let visible: Vec<Value> = pass
            .app
            .windows()
            .iter()
            .filter(|w| w.isVisible())
            .map(|w| out::text(format!("{} {}", window_class(&w), rect_text(w.frame()))))
            .collect();
        out::put(&mut one, "NSApp_visible_windows", out::array(visible));
        out::put(&mut one, "process_windows_on_screen", process_windows());
        let (around, _) = shots::capture_region(
            shots::quartz_rect(pass.primary_height, window.frame()),
            &dir,
            trial,
            &format!("{name}-none-{n}.png"),
        );
        out::put_table(&mut one, "screen", around);
        tries.push(Value::Table(one));
    }
    out::put(&mut row, "tries", out::array(tries));
    row
}

/// The process's windows the window server lists on the screen.
fn process_windows() -> Value {
    let pid = i64::from(std::process::id());
    match ffi::on_screen_windows() {
        Ok(rows) => out::array(
            rows.iter()
                .filter(|row| row.owner_pid == Some(pid))
                .map(shots::window_row_value)
                .collect(),
        ),
        Err(reason) => out::unavailable(reason),
    }
}

/// A shown tool tip's reads and captures, into `row`.
fn tip_reads(
    pass: &Pass<'_>,
    tip: &NSWindow,
    backdrop: &Backdrop,
    row: &mut Table,
    trial: &str,
    name: &str,
) {
    let dir = pass.out_dir.join(trial);
    let frame = tip.frame();
    out::put(row, "frame_xywh", rect(frame));
    out::put(row, "class", out::text(window_class(tip)));
    out::put(row, "level", out::int_isize(tip.level()));
    out::put(
        row,
        "effectiveAppearance",
        out::text(tip.effectiveAppearance().name().to_string()),
    );
    match tip.contentView().map(|c| ffi::superview(&c).unwrap_or(c)) {
        Some(root) => out::put(row, "text", text_reads(&root)),
        None => out::put(row, "text", out::unavailable("the tip has no content view")),
    }
    let number = tip.windowNumber();
    out::put_table(
        row,
        "pair",
        shots::pair(
            pass.primary_height,
            backdrop,
            &PairAt {
                frame,
                below: Some(number),
                level: tip.level(),
                dir: &dir,
                rel: trial,
                stem: name,
            },
        ),
    );
    let mut colours = Table::new();
    for (key, suffix, byte) in shots::PAIR {
        let mut c = Table::new();
        match backdrop.show(
            byte,
            shots::grown(frame, shots::SHADOW_MARGIN),
            Some(number),
            tip.level(),
            pass.primary_height,
        ) {
            Ok(_) => {
                let (mut taken, rgba) = shots::capture_region(
                    shots::quartz_rect(pass.primary_height, frame),
                    &dir,
                    trial,
                    &format!("{name}-frame{suffix}.png"),
                );
                if let Some(rgba) = rgba {
                    out::put(&mut taken, "commonest", top_colours(&rgba, TIP_COLOURS));
                }
                c = taken;
            }
            Err(reason) => out::put(&mut c, "error", out::unavailable(reason)),
        }
        out::put_table(&mut colours, key, c);
    }
    backdrop.hide();
    out::put_table(row, "colours", colours);
    out::put(
        row,
        "still_shown_after_captures",
        out::boolean(tip_window(pass.app).is_some()),
    );
}

// ── Command-clicks ──────────────────────────────────────────────────────────

const LIST_CONTENT: NSSize = NSSize::new(400.0, 320.0);
const LIST_FRAME: NSRect = NSRect::new(NSPoint::new(40.0, 60.0), NSSize::new(320.0, 220.0));

/// The row clicked (charlie), the hold of each press and the time between
/// the two mouse-downs of a quick pair.
const CLICK_ROW: usize = 3;
const CLICK_HOLD: Duration = Duration::from_millis(30);
const CLICK_GAP: Duration = Duration::from_millis(200);

/// Two clicks on one row.
struct ClickPair {
    name: &'static str,
    command: bool,
    /// The click state each press and its release carry (the system's own
    /// pointer events count up; a posted event keeps what it is given).
    clicks: [i64; 2],
    /// Whether the second follows `CLICK_GAP` after the first, or only after
    /// `click_rest`.
    quick: bool,
    /// The rows selected before.
    chosen: &'static [usize],
}

const CLICK_PAIRS: [ClickPair; 6] = [
    ClickPair {
        name: "command_quick_counted",
        command: true,
        clicks: [1, 2],
        quick: true,
        chosen: &[1],
    },
    ClickPair {
        name: "command_quick_uncounted",
        command: true,
        clicks: [1, 1],
        quick: true,
        chosen: &[1],
    },
    ClickPair {
        name: "command_slow",
        command: true,
        clicks: [1, 1],
        quick: false,
        chosen: &[1],
    },
    ClickPair {
        name: "command_quick_counted_row_chosen",
        command: true,
        clicks: [1, 2],
        quick: true,
        chosen: &[1, CLICK_ROW],
    },
    ClickPair {
        name: "command_slow_row_chosen",
        command: true,
        clicks: [1, 1],
        quick: false,
        chosen: &[1, CLICK_ROW],
    },
    ClickPair {
        name: "plain_quick_counted",
        command: false,
        clicks: [1, 2],
        quick: true,
        chosen: &[1],
    },
];

/// A left click at `at` with `flags` held and the click state `clicks`:
/// whether both its events were made.
fn post_click(at: NSPoint, flags: CGEventFlags, clicks: i64) -> bool {
    let mut made = true;
    for kind in [CGEventType::LeftMouseDown, CGEventType::LeftMouseUp] {
        match CGEvent::new_mouse_event(None, kind, at, CGMouseButton::Left) {
            Some(e) => {
                CGEvent::set_flags(Some(&e), flags);
                CGEvent::set_integer_value_field(
                    Some(&e),
                    CGEventField::MouseEventClickState,
                    clicks,
                );
                CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&e));
            }
            None => made = false,
        }
        if kind == CGEventType::LeftMouseDown {
            std::thread::sleep(CLICK_HOLD);
        }
    }
    made
}

/// The table's selected rows.
fn selected(table: &NSTableView) -> Value {
    out::array(
        (0..table.numberOfRows())
            .filter(|r| table.isRowSelected(*r))
            .map(out::int_isize)
            .collect(),
    )
}

/// `[macos.button_pass.remaining]`, case `cmd-click`.
pub(in crate::macos::buttons) fn cmd_click_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window holding a view-based NSTableView of {} rows in a scroll view at {} (allowsMultipleSelection YES, no action and no double action); per trial (trials) the rows `chosen` selected and the table made first responder, then two left clicks on row {CLICK_ROW} (0-based) posted at the HID event tap, Command held where `command` is true, each press held {} ms, each event's click state (kCGMouseEventClickState) as `click_states` says: a posted event keeps what it is given, so a pair counted as the system counts a second quick press (1, 2) and an uncounted one (1, 1) are both tried; the second press {} ms after the first (quick) or after doubleClickInterval and 300 ms; clickCounts: clickCount of each left mouse-down's NSEvent as AppKit delivered it; selected_rows after the first click, after the second, and once doubleClickInterval and 300 ms have passed (later); clickedRow; pictures <trial>/before.png, after-first.png (the slow pairs), after-second.png, later.png. A row whose selection the first click changed and the second changed back toggled again; the table's double action is not set and so not measured. disabled: after the trials, per appearance, row {CLICK_ROW} alone chosen, the table enabled and then not (setEnabled:), its views with their texts' colours and the window captured (disabled/<appearance>/enabled.png, disabled.png)",
            ROWS.len(),
            rect_text(LIST_FRAME),
            CLICK_HOLD.as_millis(),
            CLICK_GAP.as_millis(),
        )),
    );
    out::put(
        &mut t,
        "NSEvent_doubleClickInterval_s",
        out::float(NSEvent::doubleClickInterval()),
    );
    let (window, content) = match titled(pass, LIST_CONTENT) {
        Ok(made) => made,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let Ok(row) = isize::try_from(CLICK_ROW) else {
        out::put(
            &mut t,
            "error",
            out::unavailable("the clicked row is no NSInteger"),
        );
        return t;
    };
    let (table, source) = list_in(pass, &content, LIST_FRAME, None);
    let _ = pass.present(&window, &mut t);
    pass.settle(&window, SETTLE_STEPS);
    let mut trials = Table::new();
    for pair in &CLICK_PAIRS {
        let mut r = Table::new();
        out::put(&mut r, "command", out::boolean(pair.command));
        out::put(
            &mut r,
            "click_states",
            out::array(pair.clicks.map(out::int).to_vec()),
        );
        out::put(&mut r, "quick", out::boolean(pair.quick));
        table.scrollRowToVisible(0);
        for (n, chosen) in pair.chosen.iter().enumerate() {
            table.selectRowIndexes_byExtendingSelection(
                &NSIndexSet::indexSetWithIndex(*chosen),
                n > 0,
            );
        }
        out::put(
            &mut r,
            "makeFirstResponder",
            out::boolean(window.makeFirstResponder(Some(&table))),
        );
        out::put_table(&mut r, "cursor_parked", pass.park(&window, Parking::Events));
        pump_for(pass.app, click_rest());
        let dir = pass.out_dir.join(pair.name);
        let at = row_point(pass, &table, row);
        out::put(&mut r, "click_quartz_xy", out::floats(&[at.x, at.y]));
        if let Err(reason) = shots::ensure_dir(&dir) {
            out::put(&mut r, "pictures", out::unavailable(reason));
        }
        let state = |file: Option<&str>, counts: Vec<Value>| -> Table {
            let mut s = Table::new();
            out::put(&mut s, "clickCounts", out::array(counts));
            out::put(&mut s, "selected_rows", selected(&table));
            out::put(&mut s, "clickedRow", out::int_isize(table.clickedRow()));
            if let Some(file) = file {
                let _ = pass.shot(&window, &mut s, &dir, pair.name, file);
            }
            s
        };
        out::put_table(&mut r, "before", state(Some("before.png"), Vec::new()));
        if let Some(reason) = pass.posts_error(&window, &[at], false) {
            out::put(&mut r, "error", out::unavailable(reason));
            out::put_table(&mut trials, pair.name, r);
            continue;
        }
        let flags = if pair.command {
            CGEventFlags::MaskCommand
        } else {
            NO_FLAGS
        };
        let [first, second] = pair.clicks;
        // A picture takes longer than a quick pair's gap: between its two
        // clicks only the reads are taken.
        let (gap, between) = if pair.quick {
            (CLICK_GAP, None)
        } else {
            (click_rest(), Some("after-first.png"))
        };
        let start = Instant::now();
        let made_first = post_click(at, flags, first);
        let counts = pump_clicks(pass.app, gap.saturating_sub(start.elapsed()));
        out::put_table(&mut r, "after_first", state(between, counts));
        if let Some(reason) = pass.posts_error(&window, &[at], false) {
            out::put(
                &mut r,
                "error",
                out::unavailable(format!("before the second click: {reason}")),
            );
            out::put_table(&mut trials, pair.name, r);
            continue;
        }
        out::put(
            &mut r,
            "second_after_ms",
            out::float(start.elapsed().as_secs_f64() * 1000.0),
        );
        let made_second = post_click(at, flags, second);
        let counts = pump_clicks(pass.app, CLICK_GAP);
        out::put(
            &mut r,
            "events_made",
            out::boolean(made_first && made_second),
        );
        out::put_table(
            &mut r,
            "after_second",
            state(Some("after-second.png"), counts),
        );
        let counts = pump_clicks(pass.app, click_rest());
        out::put_table(&mut r, "later", state(Some("later.png"), counts));
        out::put_table(&mut trials, pair.name, r);
    }
    out::put_table(&mut t, "trials", trials);
    out::put_table(&mut t, "disabled", disabled_list(pass, &window, &table));
    close(&window);
    keep(source);
    t
}

/// `table` with one row chosen, enabled and disabled, captured in both
/// appearances.
fn disabled_list(pass: &Pass<'_>, window: &NSWindow, table: &NSTableView) -> Table {
    let mut t = Table::new();
    table.selectRowIndexes_byExtendingSelection(&NSIndexSet::indexSetWithIndex(CLICK_ROW), false);
    for (key, _) in APPEARANCES {
        let look = match appearance(key) {
            Ok(look) => look,
            Err(reason) => {
                out::put(&mut t, key, out::unavailable(reason));
                continue;
            }
        };
        window.setAppearance(Some(&look));
        let dir = pass.out_dir.join("disabled").join(key);
        let rel = format!("disabled/{key}");
        let mut per = Table::new();
        if let Err(reason) = shots::ensure_dir(&dir) {
            out::put(&mut per, "error", out::unavailable(reason));
        }
        for (name, enabled) in [("enabled", true), ("disabled", false)] {
            let mut s = Table::new();
            table.setEnabled(enabled);
            pass.settle(window, SETTLE_STEPS);
            out::put(&mut s, "isEnabled", out::boolean(table.isEnabled()));
            out::put(&mut s, "selected_rows", selected(table));
            out::put(&mut s, "views", text_reads(table));
            let _ = pass.shot(window, &mut s, &dir, &rel, &format!("{name}.png"));
            out::put_table(&mut per, name, s);
        }
        out::put_table(&mut t, key, per);
    }
    table.setEnabled(true);
    window.setAppearance(None);
    t
}

// ── Typed letters in a list ─────────────────────────────────────────────────

/// The stepped pauses between "b" and "e", in milliseconds, each tried
/// `TYPE_ROUNDS` times, then the bisection's steps between the longest pause
/// that held the word and the shortest that started a new one.
const TYPE_PAUSES_MS: [u32; 11] = [200, 400, 600, 800, 1000, 1250, 1500, 2000, 2500, 3000, 4000];
const TYPE_ROUNDS: u32 = 2;
pub(super) const TYPE_BISECTIONS: u32 = 6;

/// The rest before each trial, longer than every pause tried, and the time
/// a typed letter is given before the selection is read.
pub(super) const TYPE_REST: Duration = Duration::from_secs(6);
const TYPE_READ: Duration = Duration::from_millis(150);

/// What the "e" did, by the row it left selected.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Typed {
    /// beta: "e" joined "b".
    Held,
    /// echo: "e" started a new word.
    NewWord,
    /// Any other row.
    Other,
}

impl Typed {
    fn of(row: isize) -> Self {
        match usize::try_from(row).ok().and_then(|r| ROWS.get(r)) {
            Some(&"beta") => Typed::Held,
            Some(&"echo") => Typed::NewWord,
            _ => Typed::Other,
        }
    }

    fn text(self) -> &'static str {
        match self {
            Typed::Held => "held: \"be\" chose beta",
            Typed::NewWord => "new word: \"e\" chose echo",
            Typed::Other => "another row",
        }
    }
}

/// Whether `row`, selected after "b" alone, is bravo, the first row with it.
fn b_arrived(row: isize) -> bool {
    usize::try_from(row).ok().and_then(|r| ROWS.get(r)) == Some(&"bravo")
}

/// The longest measured pause that held the word and the shortest that
/// started a new one, in milliseconds, of the trials so far.
#[derive(Default)]
pub(super) struct Bounds {
    pub(super) held: Option<f64>,
    pub(super) new_word: Option<f64>,
}

impl Bounds {
    pub(super) fn note(&mut self, outcome: Option<(Typed, f64)>) {
        match outcome {
            Some((Typed::Held, ms)) => self.held = Some(self.held.map_or(ms, |h| h.max(ms))),
            Some((Typed::NewWord, ms)) => {
                self.new_word = Some(self.new_word.map_or(ms, |w| w.min(ms)));
            }
            Some((Typed::Other, _)) | None => {}
        }
    }

    /// The pause halfway between the two, where both are known and do not
    /// cross.
    pub(super) fn middle_ms(&self) -> Option<u32> {
        let (held, new_word) = (self.held?, self.new_word?);
        if held >= new_word {
            return None;
        }
        let middle = Duration::try_from_secs_f64((held + new_word) / 2000.0).ok()?;
        u32::try_from(middle.as_millis()).ok()
    }
}

/// `[macos.button_pass.remaining]`, case `type-select`.
pub(in crate::macos::buttons) fn type_select_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window holding the interaction pass's view-based NSTableView (rows {ROWS:?}) in a scroll view at {}; per trial row 0 selected, the table made first responder, the run loop pumped {} ms, \"b\" posted (a key down and up at the HID event tap), the run loop pumped until the pause has passed since, \"e\" posted, {} ms pumped; row_after_b and row_after_e are selectedRow then; a trial whose \"b\" did not choose bravo is an error and counts for no bound; sent_after_ms is the time between the two posts as measured; outcome: beta means \"e\" joined \"b\", echo that it started a new word. steps: every pause of {TYPE_PAUSES_MS:?} ms, {TYPE_ROUNDS} times; bisection: up to {TYPE_BISECTIONS} trials, each halfway between the longest pause that held the word and the shortest that started a new one, left out where the two cross (the pause is then not one fixed time); longest_held_ms and shortest_new_word_ms: the two bounds over all trials. Pictures <pause>ms-<n>.png after \"e\"",
            rect_text(LIST_FRAME),
            TYPE_REST.as_millis(),
            TYPE_READ.as_millis(),
        )),
    );
    for (key, value) in [
        ("NSEvent_keyRepeatDelay_s", NSEvent::keyRepeatDelay()),
        ("NSEvent_keyRepeatInterval_s", NSEvent::keyRepeatInterval()),
        (
            "NSEvent_doubleClickInterval_s",
            NSEvent::doubleClickInterval(),
        ),
    ] {
        out::put(&mut t, key, out::float(value));
    }
    let (window, content) = match titled(pass, LIST_CONTENT) {
        Ok(made) => made,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let (table, source) = list_in(pass, &content, LIST_FRAME, None);
    let _ = pass.present(&window, &mut t);
    pass.settle(&window, SETTLE_STEPS);
    out::put_table(&mut t, "cursor_parked", pass.park(&window, Parking::Events));

    let mut bounds = Bounds::default();
    let mut steps = Vec::new();
    for n in 1..=TYPE_ROUNDS {
        for pause in TYPE_PAUSES_MS {
            let (row, outcome) = type_trial(pass, &window, &table, pause, &n.to_string());
            bounds.note(outcome);
            steps.push(Value::Table(row));
        }
    }
    out::put(&mut t, "steps", out::array(steps));
    let mut halves = Vec::new();
    for n in 1..=TYPE_BISECTIONS {
        let Some(pause) = bounds.middle_ms() else {
            break;
        };
        let (row, outcome) = type_trial(pass, &window, &table, pause, &format!("half{n}"));
        bounds.note(outcome);
        halves.push(Value::Table(row));
    }
    out::put(&mut t, "bisection", out::array(halves));
    for (key, bound) in [
        ("longest_held_ms", bounds.held),
        ("shortest_new_word_ms", bounds.new_word),
    ] {
        out::put(
            &mut t,
            key,
            bound.map_or_else(|| out::unavailable("no trial ended so"), out::float),
        );
    }
    close(&window);
    keep(source);
    t
}

/// "b", a pause of `pause_ms`, "e": the trial's reads, and, where both keys
/// were posted, what the "e" did and the time between the two posts in
/// milliseconds.
fn type_trial(
    pass: &Pass<'_>,
    window: &NSWindow,
    table: &NSTableView,
    pause_ms: u32,
    n: &str,
) -> (Table, Option<(Typed, f64)>) {
    let mut row = Table::new();
    let pause = Duration::from_millis(u64::from(pause_ms));
    out::put(&mut row, "pause_ms", out::int(i64::from(pause_ms)));
    table.scrollRowToVisible(0);
    table.selectRowIndexes_byExtendingSelection(&NSIndexSet::indexSetWithIndex(0), false);
    out::put(
        &mut row,
        "makeFirstResponder",
        out::boolean(window.makeFirstResponder(Some(table))),
    );
    pump_for(pass.app, TYPE_REST);
    if let Some(reason) = pass.posts_error(window, &[], true) {
        out::put(&mut row, "error", out::unavailable(reason));
        return (row, None);
    }
    let start = Instant::now();
    let made_b = shots::post_key(KEY_B, NO_FLAGS);
    pump_for(pass.app, TYPE_READ.min(pause));
    let after_b = table.selectedRow();
    out::put(&mut row, "row_after_b", out::int_isize(after_b));
    // A "b" lost or handled late leaves "e" alone, which reads as a new word
    // at any pause.
    if !b_arrived(after_b) {
        out::put(
            &mut row,
            "error",
            out::unavailable("\"b\" did not choose bravo: the pause says nothing, no \"e\" posted"),
        );
        return (row, None);
    }
    while start.elapsed() < pause {
        pump_for(pass.app, POLL);
    }
    if let Some(reason) = pass.posts_error(window, &[], true) {
        out::put(
            &mut row,
            "error",
            out::unavailable(format!("before \"e\": {reason}")),
        );
        return (row, None);
    }
    let sent = start.elapsed().as_secs_f64() * 1000.0;
    let made_e = shots::post_key(KEY_E, NO_FLAGS);
    pump_for(pass.app, TYPE_READ);
    let after = table.selectedRow();
    out::put(&mut row, "sent_after_ms", out::float(sent));
    out::put(&mut row, "keys_made", out::boolean(made_b && made_e));
    out::put(&mut row, "row_after_e", out::int_isize(after));
    let outcome = Typed::of(after);
    out::put(&mut row, "outcome", out::text(outcome.text()));
    let _ = pass.shot(
        window,
        &mut row,
        pass.out_dir,
        ".",
        &format!("{pause_ms}ms-{n}.png"),
    );
    (row, (made_b && made_e).then_some((outcome, sent)))
}

// ── A drag's start along each axis ──────────────────────────────────────────

const DRAG_CONTENT: NSSize = NSSize::new(400.0, 240.0);
const DRAG_FRAME: NSRect = NSRect::new(NSPoint::new(40.0, 80.0), NSSize::new(320.0, 120.0));
const DRAG_TEXT: &str = "drag drag drag drag\ndrag drag drag drag\ndrag drag drag drag";

/// Where the press lands, from the text view's top left: on the first
/// line's letters.
const DRAG_PRESS: (f64, f64) = (20.0, 8.0);

/// The movements, in points to the right and downwards, one a trial: each
/// axis alone, the diagonal, and four uneven pairs, so that a limit on the
/// larger axis, on the sum and on the straight distance give different sets.
const DRAG_MOVES: [(f64, f64); 21] = [
    (1.0, 0.0),
    (2.0, 0.0),
    (3.0, 0.0),
    (4.0, 0.0),
    (5.0, 0.0),
    (6.0, 0.0),
    (0.0, 1.0),
    (0.0, 2.0),
    (0.0, 3.0),
    (0.0, 4.0),
    (0.0, 5.0),
    (0.0, 6.0),
    (1.0, 1.0),
    (2.0, 2.0),
    (3.0, 3.0),
    (4.0, 4.0),
    (5.0, 5.0),
    (3.0, 1.0),
    (3.0, 2.0),
    (1.0, 3.0),
    (2.0, 3.0),
];
const DRAG_HOLD: Duration = Duration::from_millis(800);
const DRAG_STEP: Duration = Duration::from_millis(50);
const DRAG_RELEASE: Duration = Duration::from_millis(300);

/// The rest after each trial: on macOS 27 the trials of run 53051111562 ran
/// into each other.
const DRAG_REST: Duration = Duration::from_secs(4);

/// The most pump steps a trial waits for its posting thread.
const DRAG_PUMP_STEPS: u32 = 400;

/// `[macos.button_pass.remaining]`, case `drag-axes`.
pub(in crate::macos::buttons) fn drag_axes_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window holding an editable NSTextView {} ({DRAG_TEXT:?}, all of it selected before each trial, the first responder); per trial, from a second thread while the main one pumps the run loop: a mouse-down at {DRAG_PRESS:?} pt from its top left, held {} ms, one mouse-dragged at the press point moved by the trial's [right, down] points, the same once more {} ms later, a mouse-up there {} ms after; the run loop pumped {} ms before the next; drag_pasteboard_changes: the change of NSPasteboardNameDrag's changeCount, which a drag session that starts writes (0: none started); text_after and selectedRange_after; the window captured after each (<right>-<down>.png). starts lists the movements that started a drag, failed those whose trial is in error or whose events were not all made, which say nothing",
            rect_text(DRAG_FRAME),
            DRAG_HOLD.as_millis(),
            DRAG_STEP.as_millis(),
            DRAG_RELEASE.as_millis(),
            DRAG_REST.as_millis(),
        )),
    );
    let (window, content) = match titled(pass, DRAG_CONTENT) {
        Ok(made) => made,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let text = NSTextView::initWithFrame(NSTextView::alloc(pass.mtm), DRAG_FRAME);
    text.setString(&ns(DRAG_TEXT));
    text.setEditable(true);
    text.setSelectable(true);
    content.addSubview(&text);
    let _ = pass.present(&window, &mut t);
    pass.settle(&window, SETTLE_STEPS);
    let (x, y) = DRAG_PRESS;
    let press = timeline::quartz_at(pass, &text, x, y);
    out::put(&mut t, "press_quartz_xy", out::floats(&[press.x, press.y]));
    let mut trials = Table::new();
    let mut starts = Vec::new();
    let mut failed = Vec::new();
    for (right, down) in DRAG_MOVES {
        let name = format!("{right}-{down}");
        let mut row = Table::new();
        text.setString(&ns(DRAG_TEXT));
        text.setSelectedRange(NSRange::new(0, DRAG_TEXT.encode_utf16().count()));
        out::put(
            &mut row,
            "makeFirstResponder",
            out::boolean(window.makeFirstResponder(Some(&text))),
        );
        out::put_table(
            &mut row,
            "cursor_parked",
            pass.park(&window, Parking::Events),
        );
        let end = NSPoint::new(press.x + right, press.y + down);
        if let Some(reason) = pass.posts_error(&window, &[press, end], false) {
            out::put(&mut row, "error", out::unavailable(reason));
            failed.push(out::text(name.clone()));
            out::put_table(&mut trials, &name, row);
            continue;
        }
        let before = ffi::drag_pasteboard_change_count();
        let worker = std::thread::spawn(move || {
            let left = CGMouseButton::Left;
            let mut made = post_mouse(CGEventType::LeftMouseDown, press, left, NO_FLAGS);
            std::thread::sleep(DRAG_HOLD);
            for _ in 0..2 {
                made &= post_mouse(CGEventType::LeftMouseDragged, end, left, NO_FLAGS);
                std::thread::sleep(DRAG_STEP);
            }
            std::thread::sleep(DRAG_RELEASE);
            made &= post_mouse(CGEventType::LeftMouseUp, end, left, NO_FLAGS);
            made
        });
        let steps = pump(pass.app, DRAG_PUMP_STEPS, || worker.is_finished());
        out::put(&mut row, "pump_steps", out::int(i64::from(steps)));
        let made = match worker.join() {
            Ok(made) => {
                out::put(&mut row, "events_made", out::boolean(made));
                made
            }
            Err(_) => {
                out::put(
                    &mut row,
                    "error",
                    out::unavailable("the posting thread panicked"),
                );
                false
            }
        };
        pump_for(pass.app, DRAG_REST);
        let changes = ffi::drag_pasteboard_change_count().saturating_sub(before);
        out::put(&mut row, "drag_pasteboard_changes", out::int_isize(changes));
        if !made {
            failed.push(out::text(name.clone()));
        } else if changes != 0 {
            starts.push(out::text(name.clone()));
        }
        out::put(&mut row, "text_after", out::text(text.string().to_string()));
        out::put(
            &mut row,
            "selectedRange_after",
            range_value(text.selectedRange()),
        );
        let _ = pass.shot(&window, &mut row, pass.out_dir, ".", &format!("{name}.png"));
        out::put_table(&mut trials, &name, row);
    }
    out::put(&mut t, "starts", out::array(starts));
    out::put(&mut t, "failed", out::array(failed));
    out::put_table(&mut t, "trials", trials);
    close(&window);
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tip_trials_and_buttons_are_those_the_check_asks_for() {
        assert_eq!(TIP_TRIALS.map(|(name, _, _)| name), crate::TIP_TRIALS);
        assert_eq!(TIPS.map(|(name, _, _, _)| name), crate::TIP_BUTTONS);
    }

    #[test]
    fn the_rows_that_tell_a_held_word_from_a_new_one() {
        let row = |name: &str| {
            ROWS.iter()
                .position(|r| *r == name)
                .and_then(|r| isize::try_from(r).ok())
        };
        assert!(row("beta").is_some_and(|r| Typed::of(r) == Typed::Held));
        assert!(row("echo").is_some_and(|r| Typed::of(r) == Typed::NewWord));
        assert!(row("bravo").is_some_and(|r| Typed::of(r) == Typed::Other));
        assert!(Typed::of(-1) == Typed::Other);
        assert!(row("bravo").is_some_and(b_arrived));
        assert!(!b_arrived(0) && !b_arrived(-1));
    }

    #[test]
    fn the_bisection_halves_between_the_bounds_and_stops_where_they_cross() {
        let mut bounds = Bounds::default();
        assert_eq!(bounds.middle_ms(), None);
        bounds.note(Some((Typed::Held, 800.0)));
        bounds.note(Some((Typed::Held, 600.0)));
        assert_eq!(bounds.middle_ms(), None);
        bounds.note(Some((Typed::NewWord, 1000.0)));
        bounds.note(Some((Typed::NewWord, 1250.0)));
        assert_eq!(bounds.middle_ms(), Some(900));
        bounds.note(Some((Typed::Held, 1100.0)));
        assert_eq!(bounds.middle_ms(), None);
    }
}
