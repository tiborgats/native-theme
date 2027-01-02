//! The dialogs pass (`--dialogs`): `NSAlert`s laid out and shown (ordered
//! front, never run modally) so every subview's class and frame is read in
//! the window's coordinates, and each alert's window captured over a black
//! and a white backdrop ([`super::shots::pair`]); one alert begun as a sheet
//! on a titled window and ended, and an `NSPopover` shown from a button at
//! two edges and closed, each window's frame and alpha polled every 5 ms
//! from the window server while it comes and goes.

use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAlert, NSAlertStyle, NSAppearanceCustomization, NSBox, NSBoxType, NSButton, NSColor,
    NSImageView, NSPopover, NSPopoverBehavior, NSScreen, NSTextField, NSTitlePosition, NSView,
    NSViewController, NSWindow,
};
use objc2_foundation::{NSPoint, NSRect, NSRectEdge, NSSize};
use toml::{Table, Value};

use super::shots::{self, Backdrop, Paint, PairAt, Session};
use super::{SETTLE_STEPS, ffi, ns, point_text, rect, rect_text};
use crate::out;

/// The sheet's and the popover's parent window: its content frame, wide
/// enough that the region a pair of captures of the popover at max X is
/// taken of lies inside it (run 51695951352: that region reached 17 pt past
/// a content 520 pt wide).
const PARENT_FRAME: NSRect = NSRect::new(NSPoint::new(120.0, 200.0), NSSize::new(600.0, 360.0));

/// The popover's anchor button in the parent's content view, and its
/// content size.
const ANCHOR_ORIGIN: NSPoint = NSPoint::new(200.0, 160.0);
const POPOVER_SIZE: NSSize = NSSize::new(200.0, 100.0);

/// How long a window's coming and going is polled, and how deep the
/// subview walk goes.
const MOTION_LIMIT: Duration = Duration::from_millis(1500);
const WALK_DEPTH: usize = 6;

/// The long informative text's length, in characters.
const LONG_TEXT_CHARS: usize = 400;

/// Run C: the stripes the sheet and the popovers are captured over once
/// more, their width in points.
const STRIPE_WIDTH: f64 = 4.0;

/// Run C's recording of the sheet: how long `screencapture -v` records, when
/// (from starting it) the sheet is begun and ended, how far round the
/// parent's frame the recording's crop reaches, and how long after the
/// planned end `screencapture` is waited for before it is killed.
const SHEET_RECORD_SECONDS: u32 = 6;
const SHEET_BEGIN_AT: Duration = Duration::from_millis(2000);
const SHEET_END_AT: Duration = Duration::from_millis(4000);
const SHEET_CROP_MARGIN: f64 = 20.0;
const SHEET_RECORD_MARGIN: Duration = Duration::from_secs(15);
/// How long screencapture is given to write its file after an interrupt.
const SHEET_INTERRUPT_WAIT: Duration = Duration::from_secs(10);

/// Run D: the sheet recording's ticker, an NSBox in the parent's content
/// view (bottom-left origin) whose fill a common-modes timer flips black and
/// white every `SHEET_TICK_SECONDS`, as the motion pass's recordings do, so
/// the screen never stands still while `screencapture -v` records.
const SHEET_TICKER_FRAME: NSRect = NSRect::new(NSPoint::new(4.0, 4.0), NSSize::new(8.0, 8.0));
const SHEET_TICK_SECONDS: f64 = 0.005;

/// Run D: the stripes captured again this long after the first striped
/// capture of a sheet or a popover, in milliseconds.
const LATE_STRIPES_MS: [u64; 2] = [1000, 3000];

/// The long informative text: a sentence repeated, cut to
/// `LONG_TEXT_CHARS` characters.
fn long_text() -> String {
    "The quick brown fox jumps over the lazy dog. "
        .chars()
        .cycle()
        .take(LONG_TEXT_CHARS)
        .collect()
}

/// One alert case.
#[derive(Clone, Copy)]
enum Case {
    Message,
    Informative,
    TwoButtons,
    ThreeButtons,
    Suppression,
    Accessory,
    Warning,
    Informational,
    Critical,
    Destructive,
}

const CASES: [Case; 10] = [
    Case::Message,
    Case::Informative,
    Case::TwoButtons,
    Case::ThreeButtons,
    Case::Suppression,
    Case::Accessory,
    Case::Warning,
    Case::Informational,
    Case::Critical,
    Case::Destructive,
];

impl Case {
    fn name(self) -> &'static str {
        match self {
            Case::Message => "message",
            Case::Informative => "informative_400",
            Case::TwoButtons => "buttons_2",
            Case::ThreeButtons => "buttons_3",
            Case::Suppression => "suppression",
            Case::Accessory => "accessory",
            Case::Warning => "style_warning",
            Case::Informational => "style_informational",
            Case::Critical => "style_critical",
            Case::Destructive => "destructive",
        }
    }

    fn setup(self) -> &'static str {
        match self {
            Case::Message => "messageText \"Message\" only (AppKit's one OK button)",
            Case::Informative => {
                "messageText \"Message\", informativeText of 400 characters (\"The quick brown fox jumps over the lazy dog. \" repeated)"
            }
            Case::TwoButtons => "messageText \"Message\", buttons \"OK\" and \"Cancel\"",
            Case::ThreeButtons => {
                "messageText \"Message\", buttons \"Save\", \"Cancel\" and \"Don't Save\""
            }
            Case::Suppression => "messageText \"Message\", showsSuppressionButton YES",
            Case::Accessory => {
                "messageText \"Message\", accessoryView an editable NSTextField 200 x 24 pt"
            }
            Case::Warning => {
                "messageText \"Message\", informativeText \"Informative text.\", alertStyle warning"
            }
            Case::Informational => {
                "messageText \"Message\", informativeText \"Informative text.\", alertStyle informational"
            }
            Case::Critical => {
                "messageText \"Message\", informativeText \"Informative text.\", alertStyle critical"
            }
            Case::Destructive => {
                "messageText \"Message\", buttons \"Delete\" (hasDestructiveAction YES) and \"Cancel\""
            }
        }
    }
}

/// `case`'s alert, laid out.
fn build(mtm: MainThreadMarker, case: Case) -> Retained<NSAlert> {
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&ns("Message"));
    match case {
        Case::Message => {}
        Case::Informative => alert.setInformativeText(&ns(&long_text())),
        Case::TwoButtons => {
            for title in ["OK", "Cancel"] {
                let _ = alert.addButtonWithTitle(&ns(title));
            }
        }
        Case::ThreeButtons => {
            for title in ["Save", "Cancel", "Don't Save"] {
                let _ = alert.addButtonWithTitle(&ns(title));
            }
        }
        Case::Destructive => {
            let delete = alert.addButtonWithTitle(&ns("Delete"));
            delete.setHasDestructiveAction(true);
            let _ = alert.addButtonWithTitle(&ns("Cancel"));
        }
        Case::Suppression => alert.setShowsSuppressionButton(true),
        Case::Accessory => {
            let field = NSTextField::initWithFrame(
                NSTextField::alloc(mtm),
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(200.0, 24.0)),
            );
            field.setEditable(true);
            alert.setAccessoryView(Some(&field));
        }
        Case::Warning | Case::Informational | Case::Critical => {
            alert.setInformativeText(&ns("Informative text."));
            alert.setAlertStyle(match case {
                Case::Warning => NSAlertStyle::Warning,
                Case::Informational => NSAlertStyle::Informational,
                _ => NSAlertStyle::Critical,
            });
        }
    }
    alert.layout();
    alert
}

/// `[macos.dialogs]`.
pub(super) fn dialogs_table(session: &Session<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(method_text()));
    let mtm = session.mtm;
    let backdrop = match Backdrop::new(mtm) {
        Ok(b) => b,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let parent = match ffi::titled_window(mtm, PARENT_FRAME) {
        Ok(w) => w,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    parent.setTitle(&ns("Parent"));
    let Some(content) = parent.contentView() else {
        out::put(&mut t, "error", out::unavailable("no content view"));
        return t;
    };
    let anchor = super::ffi::standard_button(mtm, &ns("Anchor"));
    anchor.sizeToFit();
    anchor.setFrameOrigin(ANCHOR_ORIGIN);
    content.addSubview(&anchor);
    let paint = match Paint::new(mtm, &parent) {
        Ok(p) => p,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let grounds = Grounds {
        parent: &parent,
        paint: &paint,
        backdrop: &backdrop,
    };

    for (key, name, appearance) in shots::appearances() {
        let Some(appearance) = appearance else {
            out::put(
                &mut t,
                key,
                out::unavailable(format!("appearanceNamed({name}) is nil")),
            );
            continue;
        };
        let dir = session.out_dir.join(key);
        let mut per = Table::new();
        let mut alerts = Table::new();
        for case in CASES {
            let alert = build(mtm, case);
            let window = alert.window();
            window.setAppearance(Some(&appearance));
            let mut c = Table::new();
            out::put(&mut c, "setup", out::text(case.setup()));
            window.center();
            session.present(&window, &mut c);
            session.settle(&window, SETTLE_STEPS);
            session.header(&mut c, &window);
            out::put_table(&mut c, "reads", alert_reads(&alert, &window));
            out::put_table(
                &mut c,
                "capture",
                shots::pair(
                    session.primary_height,
                    &backdrop,
                    &PairAt {
                        frame: window.frame(),
                        below: Some(window.windowNumber()),
                        level: window.level(),
                        dir: &dir,
                        rel: key,
                        stem: &format!("alert-{}", case.name()),
                    },
                ),
            );
            window.orderOut(None);
            out::put_table(&mut alerts, case.name(), c);
        }
        out::put_table(&mut per, "alerts", alerts);

        parent.setAppearance(Some(&appearance));
        let mut p = Table::new();
        session.present(&parent, &mut p);
        session.settle(&parent, SETTLE_STEPS);
        out::put_table(&mut per, "parent", p);
        out::put_table(
            &mut per,
            "sheet",
            sheet_table(session, &grounds, &appearance, &dir, key),
        );
        out::put_table(
            &mut per,
            "sheet_recording",
            sheet_recording(session, &parent, &appearance, &dir, key),
        );
        for (edge_name, edge) in [("min_y", NSRectEdge::MinY), ("max_x", NSRectEdge::MaxX)] {
            out::put_table(
                &mut per,
                &format!("popover_{edge_name}"),
                popover_table(
                    session,
                    &grounds,
                    &anchor,
                    edge,
                    &dir,
                    key,
                    &format!("popover-{edge_name}"),
                ),
            );
        }
        out::put_table(&mut t, key, per);
    }
    drop(paint);
    parent.setAppearance(None);
    parent.orderOut(None);
    parent.close();
    t
}

/// The sheet's and the popovers' parent, the fill their pairs of captures
/// are taken over, and the alerts' backdrop.
struct Grounds<'a> {
    parent: &'a NSWindow,
    paint: &'a Paint,
    backdrop: &'a Backdrop,
}

impl Grounds<'_> {
    /// The window at `frame`, which AppKit keeps in front of `parent` (a
    /// sheet, a popover), captured in a pair into `t` (`capture`) over the
    /// parent's content painted black and white ([`Paint`]), with whether
    /// the region lies inside that content. A backdrop window ordered just
    /// below such a window is ordered below its parent too (run
    /// 51695951352), and one made the parent's child window is dimmed with
    /// the parent under a sheet (run 51707658674).
    fn captures(
        &self,
        session: &Session<'_>,
        t: &mut Table,
        frame: NSRect,
        dir: &std::path::Path,
        key: &str,
        stem: &str,
    ) {
        let ph = session.primary_height;
        let painted_at = PairAt {
            frame,
            below: None,
            level: self.parent.level(),
            dir,
            rel: key,
            stem,
        };
        let corner = shots::region_corner(ph, frame);
        let mut painted = shots::pair_over(
            ph,
            &painted_at,
            |byte| self.paint.show(byte, corner),
            || self.paint.hide(),
        );
        out::put(
            &mut painted,
            "region_inside_parent_content",
            out::boolean(self.paint.covers(frame)),
        );
        out::put_table(t, "capture", painted);
        out::put_table(
            t,
            "capture_striped",
            self.striped(session, frame, dir, key, stem),
        );
    }

    /// Run C: the window at `frame` captured once (`screencapture -R` of the
    /// frame grown by `shots::SHADOW_MARGIN`, `<stem>-over-stripes.png`) over
    /// the parent's content covered by `STRIPES` vertical stripes
    /// `STRIPE_WIDTH` pt wide, black and white in turn (NSBoxes in one view
    /// added last to the content view), so the material's blur shows in
    /// what it does to the stripes; the stripes removed after.
    fn striped(
        &self,
        session: &Session<'_>,
        frame: NSRect,
        dir: &std::path::Path,
        key: &str,
        stem: &str,
    ) -> Table {
        let mut t = Table::new();
        let Some(content) = self.parent.contentView() else {
            out::put(
                &mut t,
                "error",
                out::unavailable("the parent has no content view"),
            );
            return t;
        };
        let mtm = session.mtm;
        let bounds = content.bounds();
        let stripes = NSView::initWithFrame(NSView::alloc(mtm), bounds);
        let mut x = 0.0;
        let mut black = true;
        while x < bounds.size.width {
            let stripe = NSBox::initWithFrame(
                NSBox::alloc(mtm),
                NSRect::new(
                    NSPoint::new(x, 0.0),
                    NSSize::new(STRIPE_WIDTH, bounds.size.height),
                ),
            );
            stripe.setBoxType(NSBoxType::Custom);
            stripe.setTitlePosition(NSTitlePosition::NoTitle);
            stripe.setBorderWidth(0.0);
            let fill = if black {
                NSColor::blackColor()
            } else {
                NSColor::whiteColor()
            };
            stripe.setFillColor(&fill);
            stripes.addSubview(&stripe);
            x += STRIPE_WIDTH;
            black = !black;
        }
        content.addSubview(&stripes);
        self.parent.display();
        session.settle(self.parent, SETTLE_STEPS);
        out::put(&mut t, "stripe_width_pt", out::float(STRIPE_WIDTH));
        out::put(
            &mut t,
            "stripes_screen_xywh",
            rect(shots::screen_frame(&stripes)),
        );
        let quartz = session.quartz_rect(shots::grown(frame, shots::SHADOW_MARGIN));
        let first = Instant::now();
        let (shot, _) =
            shots::capture_region(quartz, dir, key, &format!("{stem}-over-stripes.png"));
        out::put_table(&mut t, "capture", shot);
        // Run D: the same region captured again later, the stripes left in
        // place (run C's 26 popovers passed some stripes with Reduce Motion
        // off: whether the material was still changing).
        let mut late = Table::new();
        for ms in LATE_STRIPES_MS {
            let due = Duration::from_millis(ms);
            session.pump_for(due.saturating_sub(first.elapsed()));
            let mut l = Table::new();
            out::put(
                &mut l,
                "after_first_capture_ms",
                out::float(first.elapsed().as_secs_f64() * 1000.0),
            );
            let (shot, _) =
                shots::capture_region(quartz, dir, key, &format!("{stem}-over-stripes-{ms}ms.png"));
            out::put_table(&mut l, "capture", shot);
            out::put_table(&mut late, &format!("at_{ms}ms"), l);
        }
        out::put_table(&mut t, "late", late);
        stripes.removeFromSuperview();
        self.parent.display();
        session.settle(self.parent, SETTLE_STEPS);
        t
    }
}

/// The alert's windows, buttons and every subview in its window.
pub(super) fn alert_reads(alert: &NSAlert, window: &NSWindow) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "window_frame_xywh", rect(window.frame()));
    out::put(
        &mut t,
        "window_class",
        out::text(window.class().name().to_string_lossy()),
    );
    out::put(&mut t, "window_level", out::int_isize(window.level()));
    if let Some(content) = window.contentView() {
        out::put(&mut t, "contentView_frame_xywh", rect(content.frame()));
    }
    out::put(
        &mut t,
        "buttons",
        out::array(
            alert
                .buttons()
                .iter()
                .map(|b| {
                    let mut r = Table::new();
                    out::put(&mut r, "title", out::text(b.title().to_string()));
                    out::put(
                        &mut r,
                        "frame_in_window_from_top_left_xywh",
                        rect(from_top_left(&b, window)),
                    );
                    out::put(
                        &mut r,
                        "keyEquivalent",
                        out::text(b.keyEquivalent().to_string()),
                    );
                    out::put(
                        &mut r,
                        "hasDestructiveAction",
                        out::boolean(b.hasDestructiveAction()),
                    );
                    Value::Table(r)
                })
                .collect(),
        ),
    );
    if let Some(button) = alert.suppressionButton() {
        out::put(
            &mut t,
            "suppressionButton_frame_in_window_from_top_left_xywh",
            rect(from_top_left(&button, window)),
        );
    }
    out::put(&mut t, "subviews", subviews_value(window));
    t
}

/// `view`'s frame in its window's points from the window frame's top left.
pub(super) fn from_top_left(view: &NSView, window: &NSWindow) -> NSRect {
    let r = view.convertRect_toView(view.bounds(), None);
    let h = window.frame().size.height;
    NSRect::new(
        NSPoint::new(r.origin.x, h - r.origin.y - r.size.height),
        r.size,
    )
}

/// Every view under the window's frame view, `WALK_DEPTH` deep: depth,
/// class, frame from the window's top left, and a text field's string,
/// alignment and font size, a button's title, an image view's image size.
pub(super) fn subviews_value(window: &NSWindow) -> Value {
    let mut rows = Vec::new();
    if let Some(root) = window.contentView().and_then(|c| ffi::superview(&c)) {
        walk(&root, window, 0, &mut rows);
    }
    out::array(rows)
}

fn walk(view: &NSView, window: &NSWindow, depth: usize, rows: &mut Vec<Value>) {
    if depth > WALK_DEPTH {
        return;
    }
    for sub in view.subviews().iter() {
        let mut r = Table::new();
        out::put(
            &mut r,
            "depth",
            out::int(i64::try_from(depth).unwrap_or(i64::MAX)),
        );
        out::put(
            &mut r,
            "class",
            out::text(sub.class().name().to_string_lossy()),
        );
        out::put(
            &mut r,
            "frame_in_window_from_top_left_xywh",
            rect(from_top_left(&sub, window)),
        );
        out::put(&mut r, "isHidden", out::boolean(sub.isHidden()));
        if let Some(field) = sub.downcast_ref::<NSTextField>() {
            let text: String = field.stringValue().to_string().chars().take(48).collect();
            out::put(&mut r, "stringValue_start", out::text(text));
            out::put(&mut r, "alignment_raw", out::int_isize(field.alignment().0));
            if let Some(font) = field.font() {
                out::put(&mut r, "font_pointSize", out::float(font.pointSize()));
                out::put(&mut r, "font_name", out::text(font.fontName().to_string()));
            }
        } else if let Some(button) = sub.downcast_ref::<NSButton>() {
            out::put(&mut r, "title", out::text(button.title().to_string()));
        } else if let Some(image) = sub.downcast_ref::<NSImageView>()
            && let Some(i) = image.image()
        {
            out::put(&mut r, "image_size_wh", super::size(i.size()));
        }
        rows.push(Value::Table(r));
        walk(&sub, window, depth.saturating_add(1), rows);
    }
}

/// The window `number`'s bounds and alpha as the window server lists it,
/// polled every 5 ms for `MOTION_LIMIT`: each change with the ms since the
/// poll began (`gone` where it is no longer listed).
fn motion(session: &Session<'_>, number: Option<i64>, exclude: &[i64]) -> Value {
    let start = Instant::now();
    let mut samples = Vec::new();
    let mut last = String::new();
    let _ = session.pump_until(MOTION_LIMIT, || {
        let now = match session.own_windows() {
            Ok(rows) => rows
                .iter()
                .filter(|r| match number {
                    Some(n) => r.number == Some(n),
                    None => r.number.is_none_or(|n| !exclude.contains(&n)),
                })
                .map(|r| {
                    format!(
                        "{} {:?} alpha {}",
                        r.number.map_or_else(|| "?".to_owned(), |n| n.to_string()),
                        r.bounds,
                        r.alpha
                            .map_or_else(|| "?".to_owned(), |a| format!("{a:.3}"))
                    )
                })
                .collect::<Vec<_>>()
                .join("; "),
            Err(reason) => format!("unavailable: {reason}"),
        };
        let now = if now.is_empty() {
            "gone".to_owned()
        } else {
            now
        };
        if now != last {
            samples.push(out::array(vec![
                out::float(start.elapsed().as_secs_f64() * 1000.0),
                out::text(now.clone()),
            ]));
            last = now;
        }
        false
    });
    out::array(samples)
}

/// An alert begun as a sheet on `parent`, its entrance polled, captured,
/// ended with `endSheet:` and its exit polled.
fn sheet_table(
    session: &Session<'_>,
    grounds: &Grounds<'_>,
    appearance: &objc2_app_kit::NSAppearance,
    dir: &std::path::Path,
    key: &str,
) -> Table {
    let parent = grounds.parent;
    let mut t = Table::new();
    let alert = build(session.mtm, Case::TwoButtons);
    let sheet = alert.window();
    sheet.setAppearance(Some(appearance));
    out::put(&mut t, "setup", out::text(Case::TwoButtons.setup()));
    out::put(&mut t, "parent_frame_xywh", rect(parent.frame()));
    out::put(
        &mut t,
        "parent_contentLayoutRect_xywh",
        rect(parent.contentLayoutRect()),
    );
    let number = i64::try_from(sheet.windowNumber()).ok();
    alert.beginSheetModalForWindow_completionHandler(parent, None);
    let number = number.or_else(|| i64::try_from(sheet.windowNumber()).ok());
    out::put(&mut t, "entrance", motion(session, number, &[]));
    session.header(&mut t, parent);
    out::put(
        &mut t,
        "attachedSheet_is_alert_window",
        out::boolean(parent.attachedSheet().is_some_and(|s| *s == *sheet)),
    );
    out::put(&mut t, "sheet_frame_xywh", rect(sheet.frame()));
    out::put_table(&mut t, "reads", alert_reads(&alert, &sheet));
    grounds.captures(session, &mut t, sheet.frame(), dir, key, "sheet");
    out::put(
        &mut t,
        "attachedSheet_is_alert_window_after_captures",
        out::boolean(parent.attachedSheet().is_some_and(|s| *s == *sheet)),
    );
    parent.endSheet(&sheet);
    out::put(&mut t, "exit", motion(session, number, &[]));
    sheet.orderOut(None);
    t
}

/// Run C: the two-button alert begun as a sheet on `parent` at
/// `SHEET_BEGIN_AT` and ended at `SHEET_END_AT` while `screencapture -v`
/// records the main display (`<key>/sheet-motion.mov`), its crop (ffmpeg's
/// `crop=w:h:x:y` in pixels: the parent's frame grown by
/// `SHEET_CROP_MARGIN`) in `sheet-motion.crop`, for the workflow to cut
/// frame by frame; every time counted from starting `screencapture`.
fn sheet_recording(
    session: &Session<'_>,
    parent: &NSWindow,
    appearance: &objc2_app_kit::NSAppearance,
    dir: &std::path::Path,
    key: &str,
) -> Table {
    let mut t = Table::new();
    if let Err(reason) = shots::ensure_dir(dir) {
        out::put(&mut t, "error", out::unavailable(reason));
        return t;
    }
    let alert = build(session.mtm, Case::TwoButtons);
    let sheet = alert.window();
    sheet.setAppearance(Some(appearance));
    out::put(&mut t, "setup", out::text(Case::TwoButtons.setup()));
    let quartz =
        shots::whole_rect(session.quartz_rect(shots::grown(parent.frame(), SHEET_CROP_MARGIN)));
    out::put(&mut t, "crop_quartz_xywh", rect(quartz));
    match NSScreen::mainScreen(session.mtm).map(|s| s.backingScaleFactor()) {
        Some(scale) => {
            out::put(&mut t, "mainScreen_backingScaleFactor", out::float(scale));
            let px = |v: f64| (v * scale).round();
            let text = format!(
                "{:.0}:{:.0}:{:.0}:{:.0}",
                px(quartz.size.width),
                px(quartz.size.height),
                px(quartz.origin.x),
                px(quartz.origin.y)
            );
            match std::fs::write(dir.join("sheet-motion.crop"), &text) {
                Ok(()) => out::put(
                    &mut t,
                    "crop_file",
                    out::text(format!("{key}/sheet-motion.crop")),
                ),
                Err(e) => out::put(
                    &mut t,
                    "crop_file",
                    out::unavailable(format!("cannot write the crop: {e}")),
                ),
            }
            out::put(&mut t, "crop_px_whxy", out::text(text));
        }
        None => out::put(
            &mut t,
            "crop_px_whxy",
            out::unavailable("mainScreen is nil"),
        ),
    }
    // Run D: on macOS 26 a recording of a still screen did not end at its
    // -V limit (run C: 0.4 to over 21 s late, three killed), while every
    // motion and events recording, which flip a ticker, ended on time; the
    // ticker keeps the screen changing until screencapture exits.
    let ticker = NSBox::initWithFrame(NSBox::alloc(session.mtm), SHEET_TICKER_FRAME);
    ticker.setBoxType(NSBoxType::Custom);
    ticker.setTitlePosition(NSTitlePosition::NoTitle);
    ticker.setBorderWidth(0.0);
    ticker.setFillColor(&NSColor::blackColor());
    match parent.contentView() {
        Some(content) => {
            content.addSubview(&ticker);
            out::put(
                &mut t,
                "ticker_screen_xywh",
                rect(shots::screen_frame(&ticker)),
            );
        }
        None => out::put(
            &mut t,
            "ticker_screen_xywh",
            out::unavailable("the parent has no content view"),
        ),
    }
    let flips = std::rc::Rc::new(std::cell::Cell::new(0_u64));
    let timer = {
        let flips = std::rc::Rc::clone(&flips);
        let ticker = ticker.clone();
        ffi::common_modes_timer(session.mtm, SHEET_TICK_SECONDS, move || {
            let n = flips.get().saturating_add(1);
            flips.set(n);
            let fill = if n % 2 == 1 {
                NSColor::whiteColor()
            } else {
                NSColor::blackColor()
            };
            ticker.setFillColor(&fill);
        })
    };
    let path = dir.join("sheet-motion.mov");
    let start = Instant::now();
    let ms = |d: Duration| out::float(d.as_secs_f64() * 1000.0);
    let child = std::process::Command::new("screencapture")
        .arg("-x")
        .arg("-v")
        .arg(format!("-V{SHEET_RECORD_SECONDS}"))
        .arg(&path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(e) => {
            out::put(
                &mut t,
                "recording",
                out::unavailable(format!("cannot run screencapture: {e}")),
            );
            timer.invalidate();
            ticker.removeFromSuperview();
            return t;
        }
    };
    let _ = session.pump_until(SHEET_BEGIN_AT, || start.elapsed() >= SHEET_BEGIN_AT);
    out::put(&mut t, "begin_ms", ms(start.elapsed()));
    alert.beginSheetModalForWindow_completionHandler(parent, None);
    out::put(&mut t, "begun_ms", ms(start.elapsed()));
    let _ = session.pump_until(SHEET_END_AT, || start.elapsed() >= SHEET_END_AT);
    out::put(
        &mut t,
        "attachedSheet_is_alert_window",
        out::boolean(parent.attachedSheet().is_some_and(|s| *s == *sheet)),
    );
    out::put(&mut t, "sheet_frame_xywh", rect(sheet.frame()));
    out::put(&mut t, "end_ms", ms(start.elapsed()));
    parent.endSheet(&sheet);
    out::put(&mut t, "ended_ms", ms(start.elapsed()));
    let limit =
        Duration::from_secs(u64::from(SHEET_RECORD_SECONDS)).saturating_add(SHEET_RECORD_MARGIN);
    let mut status: Option<Result<std::process::ExitStatus, String>> = None;
    let _ = session.pump_until(limit, || match child.try_wait() {
        Ok(Some(s)) => {
            status = Some(Ok(s));
            true
        }
        Ok(None) => false,
        Err(e) => {
            status = Some(Err(format!("could not be waited for: {e}")));
            true
        }
    });
    let outcome = match status {
        Some(Ok(s)) if s.success() => out::text("exit 0"),
        Some(Ok(s)) => out::unavailable(format!("screencapture exited with {s}")),
        Some(Err(reason)) => out::unavailable(format!("screencapture {reason}")),
        None => {
            // Run 52053201519's macos-26 dialogs jobs: in 3 of 6 recordings
            // screencapture -v -V6 had not exited 21 s after the sheet's end
            // (run D's ticker is the fix tried), and a killed screencapture
            // writes no file. An interrupt (kill -INT, as a Control-C) ends
            // the recording and keeps what it has; only then is it killed.
            let interrupted = std::process::Command::new("kill")
                .arg("-INT")
                .arg(child.id().to_string())
                .status()
                .map_or_else(
                    |e| format!("kill -INT could not run: {e}"),
                    |s| format!("kill -INT: {s}"),
                );
            let mut after: Option<Result<std::process::ExitStatus, String>> = None;
            let _ = session.pump_until(SHEET_INTERRUPT_WAIT, || match child.try_wait() {
                Ok(Some(s)) => {
                    after = Some(Ok(s));
                    true
                }
                Ok(None) => false,
                Err(e) => {
                    after = Some(Err(format!("could not be waited for: {e}")));
                    true
                }
            });
            match after {
                Some(Ok(s)) => out::text(format!(
                    "not finished within {} s of the sheet's end; {interrupted}; then exited with {s}",
                    limit.as_secs()
                )),
                Some(Err(reason)) => out::unavailable(format!(
                    "not finished within {} s of the sheet's end; {interrupted}; then {reason}",
                    limit.as_secs()
                )),
                None => {
                    let killed = child.kill().map_or_else(
                        |e| format!(", and could not be killed: {e}"),
                        |()| String::new(),
                    );
                    // Reap it, so no zombie outlives the probe; its status says nothing more.
                    let _ = child.wait();
                    out::unavailable(format!(
                        "screencapture did not finish within {} s of the sheet's end, nor {} s after {interrupted}{killed}",
                        limit.as_secs(),
                        SHEET_INTERRUPT_WAIT.as_secs()
                    ))
                }
            }
        }
    };
    out::put(&mut t, "recording", outcome);
    out::put(&mut t, "finished_ms", ms(start.elapsed()));
    timer.invalidate();
    ticker.removeFromSuperview();
    out::put(
        &mut t,
        "ticker_flips",
        out::int(i64::try_from(flips.get()).unwrap_or(i64::MAX)),
    );
    sheet.orderOut(None);
    match std::fs::metadata(&path) {
        Ok(m) => {
            out::put(&mut t, "file", out::text(format!("{key}/sheet-motion.mov")));
            out::put(
                &mut t,
                "file_bytes",
                out::int(i64::try_from(m.len()).unwrap_or(i64::MAX)),
            );
        }
        Err(e) => out::put(
            &mut t,
            "file",
            out::unavailable(format!("cannot read {}: {e}", path.display())),
        ),
    }
    t
}

/// A popover of `POPOVER_SIZE` shown from `anchor` at `edge`, its window's
/// entrance polled, read and captured, closed and its exit polled.
#[allow(clippy::too_many_arguments)]
fn popover_table(
    session: &Session<'_>,
    grounds: &Grounds<'_>,
    anchor: &NSButton,
    edge: NSRectEdge,
    dir: &std::path::Path,
    key: &str,
    stem: &str,
) -> Table {
    let (parent, backdrop) = (grounds.parent, grounds.backdrop);
    let mut t = Table::new();
    let mtm = session.mtm;
    let controller = NSViewController::new(mtm);
    let view = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), POPOVER_SIZE),
    );
    controller.setView(&view);
    let popover = NSPopover::new(mtm);
    popover.setContentViewController(Some(&controller));
    popover.setContentSize(POPOVER_SIZE);
    popover.setBehavior(NSPopoverBehavior::Transient);
    out::put(&mut t, "animates", out::boolean(popover.animates()));
    let exclude: Vec<i64> = [parent.windowNumber(), backdrop.number()]
        .iter()
        .filter_map(|n| i64::try_from(*n).ok())
        .collect();
    out::put(
        &mut t,
        "anchor_screen_xywh",
        rect(shots::screen_frame(anchor)),
    );
    popover.showRelativeToRect_ofView_preferredEdge(anchor.bounds(), anchor, edge);
    out::put(&mut t, "entrance", motion(session, None, &exclude));
    out::put(&mut t, "isShown", out::boolean(popover.isShown()));
    let window = view.window();
    match &window {
        Some(w) => {
            session.header(&mut t, w);
            out::put(&mut t, "window_frame_xywh", rect(w.frame()));
            out::put(&mut t, "window_level", out::int_isize(w.level()));
            out::put(
                &mut t,
                "window_class",
                out::text(w.class().name().to_string_lossy()),
            );
            out::put(
                &mut t,
                "content_screen_xywh",
                rect(shots::screen_frame(&view)),
            );
            out::put(&mut t, "subviews", subviews_value(w));
            grounds.captures(session, &mut t, w.frame(), dir, key, stem);
            out::put(
                &mut t,
                "isShown_after_captures",
                out::boolean(popover.isShown()),
            );
        }
        None => out::put(
            &mut t,
            "error",
            out::unavailable("the popover's content view is in no window"),
        ),
    }
    popover.close();
    out::put(&mut t, "exit", motion(session, None, &exclude));
    t
}

fn method_text() -> String {
    format!(
        "per appearance: each alert case an NSAlert (new, messageText, the case's setup), laid out (layout), its window given the appearance, centred (center), ordered front and made key (never run modally), the run loop pumped {SETTLE_STEPS} steps; reads: the window's frame, class and level, the content view's frame, each button's title, frame (from the window frame's top left) and keyEquivalent, the suppression button's frame, and every view under the window's frame view {WALK_DEPTH} deep (depth, class, frame from the top left, isHidden; a text field's first 48 characters, alignment and font, a button's title, an image view's image size); capture: {}; then a titled window (\"Parent\", content {} from {}) made key, and the two-button alert begun as a sheet on it (beginSheetModalForWindow:completionHandler: nil): its window's bounds and alpha in CGWindowListCopyWindowInfo polled every 5 ms for {} ms (entrance: [ms, number bounds alpha] at each change), read, then captured in a pair (a backdrop window ordered just below a sheet or a popover is ordered below its parent too: run 51695951352's captures showed the parent over both backdrops; one made the parent's child window is dimmed with the parent under a sheet: run 51707658674) over the parent's content painted (an NSBox of the content view's bounds added last to it, fill colorWithSRGBRed:green:blue:alpha: of 0 and then 255 in each channel, shown, the window displayed, and the run loop run {} ms at a time in its default mode until the parent's own image (CGWindowListCreateImage of it alone) at the region's top-left pixel reads, at two steps in a row, a colour other in every channel than it read before the fill was set, at most {} ms; region_inside_parent_content says whether the region lies inside the content view), the same keys and file names as an alert's; ended with endSheet: and polled again (exit); then an NSPopover (an NSViewController's view {} x {} pt, behaviour transient, animates as AppKit sets it) shown relativeToRect: the bounds of a push button \"Anchor\" at {} in the parent's content view, preferredEdge min Y and then max X, the probe's new windows polled as for the sheet (entrance), the popover's window read (frame, level, class, the content view's screen frame, subviews) and captured in a pair as the sheet is (isShown_after_captures read after them), closed (close) and polled (exit); the image's Reduce Motion as it is (the dialogs-reduce-motion-off variant turns it off). Run C adds: the alert case destructive (its first button's hasDestructiveAction set YES; every button's hasDestructiveAction read); for the sheet and each popover, after its pair, capture_striped: the parent's content view covered by one view (added last) of NSBoxes (custom, no border, no title) {STRIPE_WIDTH} pt wide and as high as the content, black (blackColor) from x 0 and white (whiteColor) in turn, the parent displayed, the run loop pumped {SETTLE_STEPS} steps, and the window's frame grown by {} pt captured once (screencapture -R, <stem>-over-stripes.png), the stripes removed after; and per appearance after the sheet and before the popovers, sheet_recording: `screencapture -x -v -V{SHEET_RECORD_SECONDS} <appearance>/sheet-motion.mov` (the whole main display) started, the run loop pumped, the two-button alert begun as a sheet on the parent {} ms after starting it and ended (endSheet:) {} ms after starting it, the run loop pumped until screencapture exits (at most {} s more, else it is sent an interrupt, kill -INT, which ends a recording and keeps it, and given {} s more before it is killed); sheet-motion.crop holds ffmpeg's crop=w:h:x:y in pixels for the parent's frame grown by {SHEET_CROP_MARGIN} pt; every time counted from starting screencapture. Run D adds: before screencapture starts, a ticker (an NSBox, custom, no border) {} in the parent's content view whose fill a repeating NSTimer in the run loop's common modes flips black and white every {} ms until screencapture has exited (ticker_flips; the ticker removed after), so the screen never stands still while it records; and in capture_striped the same region captured again {LATE_STRIPES_MS:?} ms after the first striped capture, the stripes left in place (late.at_<ms>ms, <stem>-over-stripes-<ms>ms.png, after_first_capture_ms)",
        shots::pair_text(),
        rect_text(NSRect::new(NSPoint::new(0.0, 0.0), PARENT_FRAME.size)),
        point_text(PARENT_FRAME.origin),
        MOTION_LIMIT.as_millis(),
        shots::FINE_STEP.as_millis(),
        shots::BACKDROP_LIMIT.as_millis(),
        POPOVER_SIZE.width,
        POPOVER_SIZE.height,
        point_text(ANCHOR_ORIGIN),
        shots::SHADOW_MARGIN,
        SHEET_BEGIN_AT.as_millis(),
        SHEET_END_AT.as_millis(),
        SHEET_RECORD_MARGIN.as_secs(),
        SHEET_INTERRUPT_WAIT.as_secs(),
        rect_text(SHEET_TICKER_FRAME),
        SHEET_TICK_SECONDS * 1000.0,
    )
}
