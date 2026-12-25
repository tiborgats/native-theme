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
    NSAlert, NSAlertStyle, NSAppearanceCustomization, NSButton, NSImageView, NSPopover,
    NSPopoverBehavior, NSTextField, NSView, NSViewController, NSWindow,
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
}

const CASES: [Case; 9] = [
    Case::Message,
    Case::Informative,
    Case::TwoButtons,
    Case::ThreeButtons,
    Case::Suppression,
    Case::Accessory,
    Case::Warning,
    Case::Informational,
    Case::Critical,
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

/// What a sheet's or a popover's pairs of captures are taken over: the
/// parent's content painted, and the backdrop made the parent's child
/// window.
struct Grounds<'a> {
    parent: &'a NSWindow,
    paint: &'a Paint,
    backdrop: &'a Backdrop,
}

impl Grounds<'_> {
    /// The window `number` at `frame`, one of `parent`'s group (a sheet, a
    /// popover), captured in pairs into `t`: `capture` over the parent's
    /// content painted black and white ([`Paint`]), with whether the region
    /// lies inside that content; then `capture_child` over the backdrop
    /// made a child window of the parent and ordered just below the
    /// window, with the parent's child windows and the probe's windows
    /// front to back once the backdrop is first shown.
    #[allow(clippy::too_many_arguments)]
    fn captures(
        &self,
        session: &Session<'_>,
        t: &mut Table,
        frame: NSRect,
        number: isize,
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

        let child_stem = format!("{stem}-child");
        let child_at = PairAt {
            frame,
            below: Some(number),
            level: self.parent.level(),
            dir,
            rel: key,
            stem: &child_stem,
        };
        let cover = shots::grown(shots::grown(frame, shots::SHADOW_MARGIN), 1.0);
        self.backdrop.attach(self.parent);
        let first = self
            .backdrop
            .show(0, cover, child_at.below, child_at.level, ph);
        let children: Vec<Value> = self
            .parent
            .childWindows()
            .map(|c| c.iter().map(|w| out::int_isize(w.windowNumber())).collect())
            .unwrap_or_default();
        let stack = session.own_windows_value();
        let mut child = shots::pair_over(
            ph,
            &child_at,
            |byte| {
                self.backdrop
                    .show(byte, cover, child_at.below, child_at.level, ph)
            },
            || self.backdrop.detach(self.parent),
        );
        out::put(
            &mut child,
            "first_show",
            match first {
                Ok(after) => out::float(after.as_secs_f64() * 1000.0),
                Err(reason) => out::unavailable(reason),
            },
        );
        out::put(
            &mut child,
            "backdrop_number",
            out::int_isize(self.backdrop.number()),
        );
        out::put(
            &mut child,
            "parent_childWindows_numbers",
            out::array(children),
        );
        out::put(&mut child, "windows_front_to_back", stack);
        out::put_table(t, "capture_child", child);
    }
}

/// The alert's windows, buttons and every subview in its window.
fn alert_reads(alert: &NSAlert, window: &NSWindow) -> Table {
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
    grounds.captures(
        session,
        &mut t,
        sheet.frame(),
        sheet.windowNumber(),
        dir,
        key,
        "sheet",
    );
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
            grounds.captures(session, &mut t, w.frame(), w.windowNumber(), dir, key, stem);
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
        "per appearance: each alert case an NSAlert (new, messageText, the case's setup), laid out (layout), its window given the appearance, centred (center), ordered front and made key (never run modally), the run loop pumped {SETTLE_STEPS} steps; reads: the window's frame, class and level, the content view's frame, each button's title, frame (from the window frame's top left) and keyEquivalent, the suppression button's frame, and every view under the window's frame view {WALK_DEPTH} deep (depth, class, frame from the top left, isHidden; a text field's first 48 characters, alignment and font, a button's title, an image view's image size); capture: {}; then a titled window (\"Parent\", content {} from {}) made key, and the two-button alert begun as a sheet on it (beginSheetModalForWindow:completionHandler: nil): its window's bounds and alpha in CGWindowListCopyWindowInfo polled every 5 ms for {} ms (entrance: [ms, number bounds alpha] at each change), read, then captured in two pairs (a backdrop window ordered just below a sheet or a popover is ordered below its parent too: run 51695951352's captures showed the parent over both backdrops): capture over the parent's content painted (an NSBox of the content view's bounds added last to it, fill colorWithSRGBRed:green:blue:alpha: of 0 and then 255 in each channel, shown, the window displayed, and the run loop run {} ms at a time in its default mode until the parent's own image (CGWindowListCreateImage of it alone) at the region's top-left pixel reads, at two steps in a row, a colour other in every channel than it read before the fill was set, at most {} ms; region_inside_parent_content says whether the region lies inside the content view), the same file names as an alert's; then capture_child over the backdrop window made a child window of the parent (addChildWindow:ordered: NSWindowAbove) and ordered just below the sheet's or popover's window (orderWindow:relativeTo:) as an alert's backdrop, then taken off the parent (removeChildWindow:) (<stem>-child-over-black.png, <stem>-child-over-white.png, <stem>-child-layer.png; first_show, the backdrop's first fill of 0 before the pair; parent_childWindows_numbers and windows_front_to_back, read after it); ended with endSheet: and polled again (exit); then an NSPopover (an NSViewController's view {} x {} pt, behaviour transient, animates as AppKit sets it) shown relativeToRect: the bounds of a push button \"Anchor\" at {} in the parent's content view, preferredEdge min Y and then max X, the probe's new windows polled as for the sheet (entrance), the popover's window read (frame, level, class, the content view's screen frame, subviews) and captured in the sheet's two pairs (isShown_after_captures read after them), closed (close) and polled (exit); the image's Reduce Motion as it is (the dialogs-reduce-motion-off variant turns it off)",
        shots::pair_text(),
        rect_text(NSRect::new(NSPoint::new(0.0, 0.0), PARENT_FRAME.size)),
        point_text(PARENT_FRAME.origin),
        MOTION_LIMIT.as_millis(),
        shots::FINE_STEP.as_millis(),
        shots::BACKDROP_LIMIT.as_millis(),
        POPOVER_SIZE.width,
        POPOVER_SIZE.height,
        point_text(ANCHOR_ORIGIN),
    )
}
