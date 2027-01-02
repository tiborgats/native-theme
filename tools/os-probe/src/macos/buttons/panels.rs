//! The last cases that are panels and windows (`--button-pass --remaining
//! last-…`): an alert's body of 2, 3, 5 and 8 lines and its distances to its
//! buttons and edges (`last-alerts`), the calendar a date picker presents
//! (`last-calendar`), and a zoomed window's title bar (`last-zoomed`).

use objc2::rc::Retained;
use objc2::{MainThreadMarker, Message};
use objc2_app_kit::{
    NSAlert, NSDatePicker, NSDatePickerElementFlags, NSDatePickerStyle, NSTextField, NSView,
    NSWindow,
};
use objc2_core_graphics::{CGEventFlags, CGEventType, CGMouseButton};
use objc2_foundation::{NSCalendar, NSCalendarUnit, NSDate, NSPoint, NSRect, NSSize};
use toml::Table;

use super::last::{Folder, Parts, grab, looks, picture};
use super::{ESCAPE_KEY_CODE, Pass, controls, sheet_window, timeline};
use crate::macos::shots::{Backdrop, PairAt};
use crate::macos::{SETTLE_STEPS, dialogs, ns, point_text, reads, rect, shots, window};
use crate::out;

// ── Alerts ──────────────────────────────────────────────────────────────────

/// How many lines the bodies have.
const BODY_LINES: [usize; 4] = [2, 3, 5, 8];

/// The words a body is made of, and how many are tried for the longest.
const WORDS: [&str; 9] = [
    "The", "quick", "brown", "fox", "jumps", "over", "the", "lazy", "dog.",
];
const WORDS_MOST: usize = 200;

/// The alerts that differ in their buttons, each with a body of one line.
const BUTTON_ROWS: [(&str, &[&str]); 3] = [
    ("buttons_1", &["OK"]),
    ("buttons_2", &["OK", "Cancel"]),
    ("buttons_3", &["Save", "Cancel", "Don't Save"]),
];
const ONE_LINE: &str = "Informative text.";

/// How deep an alert's views are looked through for its body.
const BODY_DEPTH: u32 = 12;

fn alert(mtm: MainThreadMarker, body: &str, buttons: &[&str]) -> Retained<NSAlert> {
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&ns("Message"));
    alert.setInformativeText(&ns(body));
    for title in buttons {
        let _ = alert.addButtonWithTitle(&ns(title));
    }
    alert.layout();
    alert
}

/// The text field below `view` that holds `text`.
fn field_of(view: &NSView, text: &str, depth: u32) -> Option<Retained<NSTextField>> {
    if depth > BODY_DEPTH {
        return None;
    }
    view.subviews().iter().find_map(|sub| {
        sub.downcast_ref::<NSTextField>()
            .filter(|field| field.stringValue().to_string() == text)
            .map(|field| field.retain())
            .or_else(|| field_of(&sub, text, depth.saturating_add(1)))
    })
}

/// The height of the body of an alert that says `text`.
fn body_height(mtm: MainThreadMarker, text: &str) -> Result<f64, String> {
    let window = alert(mtm, text, &["OK"]).window();
    window
        .contentView()
        .and_then(|content| field_of(&content, text, 0))
        .map(|field| field.frame().size.height)
        .ok_or_else(|| "no text field of the alert holds its body".to_owned())
}

/// Bodies that wrap onto each of `BODY_LINES` lines: a word is added at a
/// time, and a body that makes its field higher has one line more.
fn wrapped_bodies(mtm: MainThreadMarker) -> Result<Vec<(usize, String)>, String> {
    let mut bodies = Vec::new();
    let mut text = String::new();
    let mut lines = 0_usize;
    let mut height = 0.0;
    for word in WORDS.iter().cycle().take(WORDS_MOST) {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(word);
        let now = body_height(mtm, &text)?;
        if now <= height {
            continue;
        }
        height = now;
        lines = lines.saturating_add(1);
        if BODY_LINES.contains(&lines) {
            bodies.push((lines, text.clone()));
        }
        if bodies.len() == BODY_LINES.len() {
            return Ok(bodies);
        }
    }
    Err(format!(
        "a body of {WORDS_MOST} words has {lines} heights, not {BODY_LINES:?} lines"
    ))
}

/// The bottom of the lowest text below `view`, from the window's top.
fn lowest_text(view: &NSView, window: &NSWindow, depth: u32) -> Option<f64> {
    if depth > BODY_DEPTH {
        return None;
    }
    view.subviews()
        .iter()
        .filter(|sub| !sub.isHidden())
        .filter_map(|sub| {
            let own = sub
                .downcast_ref::<NSTextField>()
                .filter(|field| field.stringValue().length() > 0)
                .map(|field| {
                    let r = dialogs::from_top_left(field, window);
                    r.origin.y + r.size.height
                });
            own.or_else(|| lowest_text(&sub, window, depth.saturating_add(1)))
        })
        .max_by(f64::total_cmp)
}

/// The distances round the alert's buttons, by their frames and by their
/// alignment rects.
fn distances(alert: &NSAlert, window: &NSWindow) -> Result<Table, String> {
    let text = window
        .contentView()
        .and_then(|content| lowest_text(&content, window, 0))
        .ok_or_else(|| "the alert shows no text".to_owned())?;
    let size = window.frame().size;
    let mut t = Table::new();
    out::put(&mut t, "text_bottom_from_top", out::float(text));
    for (key, aligned) in [("frames", false), ("alignment_rects", true)] {
        let rects: Vec<NSRect> = alert
            .buttons()
            .iter()
            .map(|button| {
                let r = dialogs::from_top_left(&button, window);
                if !aligned {
                    return r;
                }
                let i = button.alignmentRectInsets();
                NSRect::new(
                    NSPoint::new(r.origin.x + i.left, r.origin.y + i.top),
                    NSSize::new(
                        r.size.width - i.left - i.right,
                        r.size.height - i.top - i.bottom,
                    ),
                )
            })
            .collect();
        let least = |of: fn(&NSRect) -> f64| {
            rects
                .iter()
                .map(of)
                .min_by(f64::total_cmp)
                .ok_or_else(|| "the alert has no button".to_owned())
        };
        let most = |of: fn(&NSRect) -> f64| {
            rects
                .iter()
                .map(of)
                .max_by(f64::total_cmp)
                .ok_or_else(|| "the alert has no button".to_owned())
        };
        let mut d = Table::new();
        out::put(
            &mut d,
            "last_text_to_buttons",
            out::float(least(|r| r.origin.y)? - text),
        );
        out::put(
            &mut d,
            "buttons_to_bottom",
            out::float(size.height - most(|r| r.origin.y + r.size.height)?),
        );
        out::put(
            &mut d,
            "buttons_to_left",
            out::float(least(|r| r.origin.x)?),
        );
        out::put(
            &mut d,
            "buttons_to_right",
            out::float(size.width - most(|r| r.origin.x + r.size.width)?),
        );
        out::put_table(&mut t, key, d);
    }
    Ok(t)
}

/// An alert shown, read and captured in each appearance.
fn alert_part(pass: &Pass<'_>, parts: &mut Parts, name: &str, body: &str, buttons: &[&str]) {
    let alert = alert(pass.mtm, body, buttons);
    let window = alert.window();
    window.center();
    let other = pass.present(&window, &mut Table::new());
    pass.settle(&window, SETTLE_STEPS);
    looks(pass, &window, parts, name, |_, folder| {
        let mut t = Table::new();
        out::put(&mut t, "informativeText", out::text(body));
        if let Some(field) = window
            .contentView()
            .and_then(|content| field_of(&content, body, 0))
        {
            out::put(
                &mut t,
                "body_alignment_raw",
                out::int_isize(field.alignment().0),
            );
            out::put(
                &mut t,
                "body_from_top_left_xywh",
                rect(dialogs::from_top_left(&field, &window)),
            );
        } else {
            out::put(
                &mut t,
                "body_alignment_raw",
                out::unavailable("no text field of the alert holds its body"),
            );
        }
        out::put_table(&mut t, "distances", distances(&alert, &window)?);
        out::put_table(&mut t, "reads", dialogs::alert_reads(&alert, &window));
        picture(pass, &window, &mut t, folder, &format!("alert-{name}"))?;
        Ok(t)
    });
    window.orderOut(None);
    if let Some(other) = other {
        other.close();
    }
}

/// `[macos.button_pass.remaining]`, case `last-alerts`.
pub(super) fn alerts_table(pass: &Pass<'_>) -> Table {
    let mut parts = Parts::new();
    for (name, buttons) in BUTTON_ROWS {
        alert_part(pass, &mut parts, name, ONE_LINE, buttons);
    }
    for lines in BODY_LINES {
        let body = (1..=lines)
            .map(|n| format!("Line {n} of the body."))
            .collect::<Vec<_>>()
            .join("\n");
        let name = format!("broken_{lines}_lines");
        alert_part(pass, &mut parts, &name, &body, &["OK"]);
    }
    match wrapped_bodies(pass.mtm) {
        Ok(bodies) => {
            for (lines, body) in bodies {
                let name = format!("wrapped_{lines}_lines");
                alert_part(pass, &mut parts, &name, &body, &["OK"]);
            }
        }
        Err(reason) => parts.add("wrapped", Err(reason)),
    }
    parts.into_table(format!(
        "per alert an NSAlert (messageText \"Message\") laid out, its window centred and made key without a modal run, as the dialogs pass shows its alerts: buttons_1, _2 and _3 the informative text \"{ONE_LINE}\" and the buttons {:?}; broken_<n>_lines a body of n short lines parted by line breaks, wrapped_<n>_lines words of one sentence repeated up to the first that makes the body's field the n-th time higher, so that it wraps onto n lines, each with the one button OK; per appearance body_alignment_raw (the body's text field's NSTextAlignment: 0 left, 1 centre, 2 right, 4 natural) and its frame, reads (the dialogs pass's: every view's frame from the window's top left), distances (from the lowest visible text field's bottom to the highest button, and from the buttons to the window frame's bottom, left and right edge, by the buttons' frames and by their alignment rects) and a capture of the window, which shows where the text stands",
        BUTTON_ROWS.map(|(_, buttons)| buttons),
    ))
}

// ── A date picker's calendar ────────────────────────────────────────────────

const CALENDAR_CONTENT: NSSize = NSSize::new(400.0, 320.0);
const PICKER_ORIGIN: NSPoint = NSPoint::new(30.0, 270.0);

/// Where in the picker it is pressed, from its left edge, how often, and how
/// far round the calendar the screen is captured.
const PICKER_PRESS_X: f64 = 12.0;
const PICKER_PRESSES: u32 = 3;
const CALENDAR_MARGIN: f64 = 20.0;

/// How many days the chosen date is from today, on the side that lies in the
/// same month.
const DAYS_AWAY: f64 = 3.0;
const MIDDLE_DAY: isize = 15;
const DAY_SECONDS: f64 = 86_400.0;

/// A date a few days from today in today's month.
fn near_date() -> Retained<NSDate> {
    let day =
        NSCalendar::currentCalendar().component_fromDate(NSCalendarUnit::Day, &NSDate::date());
    let days = if day > MIDDLE_DAY {
        -DAYS_AWAY
    } else {
        DAYS_AWAY
    };
    NSDate::dateWithTimeIntervalSinceNow(days * DAY_SECONDS)
}

/// The application's visible windows but `window`.
fn others(pass: &Pass<'_>, window: &NSWindow) -> Vec<Retained<NSWindow>> {
    pass.app
        .windows()
        .iter()
        .filter(|w| w.isVisible() && w.windowNumber() != window.windowNumber())
        .collect()
}

/// Press the picker until its calendar shows, then read and capture it.
fn calendar_look(
    pass: &Pass<'_>,
    window: &NSWindow,
    picker: &NSDatePicker,
    folder: &Folder,
) -> Result<Table, String> {
    let mut t = Table::new();
    let frame = picker.frame().size;
    out::put(
        &mut t,
        "picker_screen_xywh",
        rect(timeline::screen_frame(picker)),
    );
    let at = timeline::quartz_at(pass, picker, PICKER_PRESS_X, frame.height / 2.0);
    let mut shown = Vec::new();
    for press in 1..=PICKER_PRESSES {
        if let Some(reason) = pass.posts_error(window, &[at], false) {
            return Err(reason);
        }
        for kind in [CGEventType::LeftMouseDown, CGEventType::LeftMouseUp] {
            if !shots::post_mouse(kind, at, CGMouseButton::Left, 1) {
                return Err("a mouse CGEvent is NULL: not posted".to_owned());
            }
        }
        pass.settle(window, SETTLE_STEPS.saturating_mul(3));
        shown = others(pass, window);
        out::put(&mut t, "presses", out::int(i64::from(press)));
        if !shown.is_empty() {
            break;
        }
    }
    let [calendar] = shown.as_slice() else {
        return Err(format!(
            "{} windows of the application show beside the picker's after {PICKER_PRESSES} presses, not one",
            shown.len()
        ));
    };
    out::put(
        &mut t,
        "class",
        out::text(calendar.class().name().to_string_lossy()),
    );
    out::put(&mut t, "screen_xywh", rect(calendar.frame()));
    out::put(&mut t, "level", out::int_isize(calendar.level()));
    out::put(&mut t, "hasShadow", out::boolean(calendar.hasShadow()));
    out::put(&mut t, "subviews", dialogs::subviews_value(calendar));
    let region = timeline::grown(calendar.frame(), CALENDAR_MARGIN);
    grab(pass, region, &mut t, folder, "calendar-screen")?;
    if let Some(content) = calendar.contentView() {
        let file = "calendar-2x.png";
        out::put(
            &mut t,
            "content_2x",
            reads::render_value(
                &content,
                2.0,
                &folder.dir.join(file),
                &format!("{}/{file}", folder.rel),
            ),
        );
    }
    let backdrop = Backdrop::new(pass.mtm)?;
    out::put_table(
        &mut t,
        "pair",
        shots::pair(
            pass.primary_height,
            &backdrop,
            &PairAt {
                frame: calendar.frame(),
                below: Some(calendar.windowNumber()),
                level: calendar.level(),
                dir: &folder.dir,
                rel: &folder.rel,
                stem: "calendar",
            },
        ),
    );
    out::put(
        &mut t,
        "visible_after_the_captures",
        out::boolean(calendar.isVisible()),
    );
    if pass.posts_error(window, &[], true).is_none() {
        let _ = shots::post_key(ESCAPE_KEY_CODE, CGEventFlags(0));
    }
    pass.settle(window, SETTLE_STEPS.saturating_mul(3));
    for left in others(pass, window) {
        left.orderOut(None);
    }
    window.makeKeyAndOrderFront(None);
    pass.settle(window, SETTLE_STEPS);
    Ok(t)
}

/// `[macos.button_pass.remaining]`, case `last-calendar`.
pub(super) fn calendar_table(pass: &Pass<'_>) -> Table {
    let mut parts = Parts::new();
    match sheet_window(pass.mtm, controls::CONTROLS_ORIGIN, CALENDAR_CONTENT, false) {
        Ok((window, content, _)) => {
            let picker = NSDatePicker::new(pass.mtm);
            picker.setDatePickerStyle(NSDatePickerStyle::TextFieldAndStepper);
            picker.setDatePickerElements(NSDatePickerElementFlags::YearMonthDay);
            picker.setDateValue(&near_date());
            picker.setPresentsCalendarOverlay(true);
            picker.sizeToFit();
            picker.setFrameOrigin(PICKER_ORIGIN);
            content.addSubview(&picker);
            let other = pass.present(&window, &mut Table::new());
            pass.settle(&window, SETTLE_STEPS);
            looks(pass, &window, &mut parts, "calendar", |_, folder| {
                calendar_look(pass, &window, &picker, folder)
            });
            controls::close(&window, other);
        }
        Err(reason) => parts.add("calendar", Err(reason)),
    }
    parts.into_table(format!(
        "a titled window ({} x {} pt content from {}) with an NSDatePicker (textFieldAndStepper, year, month and day, presentsCalendarOverlay YES) whose date is {DAYS_AWAY} days from today in today's month; per appearance the picker pressed {PICKER_PRESS_X} pt from its left edge by a posted click, up to {PICKER_PRESSES} times, until one more window of the application shows: that window's class, frame (AppKit's screen points, as the picker's), level and views, the screen round it grown by {CALENDAR_MARGIN} pt at one pixel a point (calendar-screen.png), its content view drawn into a bitmap of 2 pixels a point (calendar-2x.png, offscreen) and pair: {}; then Escape",
        CALENDAR_CONTENT.width,
        CALENDAR_CONTENT.height,
        point_text(controls::CONTROLS_ORIGIN),
        shots::pair_text(),
    ))
}

// ── A zoomed window ─────────────────────────────────────────────────────────

const ZOOM_CONTENT: NSSize = NSSize::new(420.0, 200.0);

/// The crops' sizes at the window's top left and at its other corners, and
/// how far outside the window each begins.
const ZOOM_TOP: NSSize = NSSize::new(240.0, 90.0);
const ZOOM_CORNER: NSSize = NSSize::new(40.0, 40.0);
const ZOOM_OUTSIDE: f64 = 6.0;

/// The pump steps in which a zoom's animation ends.
const ZOOM_STEPS: u32 = 120;

/// The window read, and its corners as the screen shows them.
fn corners(
    pass: &Pass<'_>,
    window: &NSWindow,
    folder: &Folder,
    stem: &str,
) -> Result<Table, String> {
    if !window.isKeyWindow() {
        return Err(format!("{stem}: the window is not key"));
    }
    let mut t = window::reads(window);
    out::put(&mut t, "isZoomed", out::boolean(window.isZoomed()));
    let f = window.frame();
    let (left, right) = (f.origin.x, f.origin.x + f.size.width);
    let (bottom, top) = (f.origin.y, f.origin.y + f.size.height);
    let o = ZOOM_OUTSIDE;
    for (name, origin, size) in [
        (
            "top-left",
            NSPoint::new(left - o, top + o - ZOOM_TOP.height),
            ZOOM_TOP,
        ),
        (
            "top-right",
            NSPoint::new(right + o - ZOOM_CORNER.width, top + o - ZOOM_CORNER.height),
            ZOOM_CORNER,
        ),
        (
            "bottom-left",
            NSPoint::new(left - o, bottom - o),
            ZOOM_CORNER,
        ),
        (
            "bottom-right",
            NSPoint::new(right + o - ZOOM_CORNER.width, bottom - o),
            ZOOM_CORNER,
        ),
    ] {
        let file = format!("{stem}-{name}");
        grab(pass, NSRect::new(origin, size), &mut t, folder, &file)?;
    }
    Ok(t)
}

/// `[macos.button_pass.remaining]`, case `last-zoomed`.
pub(super) fn zoomed_table(pass: &Pass<'_>) -> Table {
    let mut parts = Parts::new();
    for (name, with_toolbar) in [("plain", false), ("toolbar", true)] {
        let (window, _, _) =
            match sheet_window(pass.mtm, controls::CONTROLS_ORIGIN, ZOOM_CONTENT, false) {
                Ok(made) => made,
                Err(reason) => {
                    parts.add(name, Err(reason));
                    continue;
                }
            };
        window.setTitle(&ns("Title"));
        let kept = with_toolbar.then(|| {
            controls::toolbar_with_button(pass.mtm, &window, "NativeThemeOsProbeLastZoomed")
        });
        let other = pass.present(&window, &mut Table::new());
        pass.settle(&window, SETTLE_STEPS);
        looks(pass, &window, &mut parts, name, |_, folder| {
            let mut t = Table::new();
            for zoomed in [false, true] {
                let stem = if zoomed { "zoomed" } else { "normal" };
                if window.isZoomed() != zoomed {
                    window.zoom(None);
                    pass.settle(&window, ZOOM_STEPS);
                }
                if window.isZoomed() != zoomed {
                    return Err(format!("zoom: left isZoomed {}", window.isZoomed()));
                }
                let read = corners(pass, &window, folder, &format!("{name}-{stem}"))?;
                out::put_table(&mut t, stem, read);
            }
            if let Some(screen) = window.screen() {
                out::put(&mut t, "screen_frame_xywh", rect(screen.frame()));
                out::put(
                    &mut t,
                    "screen_visibleFrame_xywh",
                    rect(screen.visibleFrame()),
                );
            }
            window.zoom(None);
            pass.settle(&window, ZOOM_STEPS);
            Ok(t)
        });
        window.setToolbar(None);
        controls::close(&window, other);
        drop(kept);
    }
    parts.into_table(format!(
        "a titled, resizable window ({} x {} pt content from {}) titled \"Title\", without a toolbar (plain) and with one button in a toolbar (toolbar), key; per appearance, as made (normal) and after zoom: (zoomed: isZoomed read back, the animation given {ZOOM_STEPS} steps): the window pass's reads (the title bar's height among them: the frame's height less the contentLayoutRect's top) and the screen at the window's corners at one pixel a point, each crop beginning {ZOOM_OUTSIDE} pt outside the window, which show the title bar's lower line and the frame's line; a crop over the screen's edge holds what the screen has",
        ZOOM_CONTENT.width,
        ZOOM_CONTENT.height,
        point_text(controls::CONTROLS_ORIGIN),
    ))
}
