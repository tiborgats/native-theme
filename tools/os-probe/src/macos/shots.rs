//! What the newer standalone passes share (`--menus`, `--dialogs`, `--text`,
//! `--window`): the application made regular and active, windows made key,
//! the run loop pumped coarsely and finely, posted mouse and key events, the
//! window server's list of the probe's on-screen windows, window and screen
//! region captures with `screencapture`, and the black and white backdrop
//! window that a window with a shadow or a material is captured over twice,
//! so its layer is solved ([`super::layer`]) and its corner fitted.
//!
//! Every case table these passes write records `isKeyWindow`, the
//! appearance in effect (`effectiveAppearance_name`) and the OS version
//! (`os_version`), so a case that did not reach its state says so.

use std::path::Path;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, Message};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSApplication, NSApplicationActivationPolicy,
    NSBitmapImageRep, NSBox, NSBoxType, NSColor, NSEventMask, NSScreen, NSTitlePosition, NSWindow,
    NSWindowOrderingMode,
};
use objc2_core_graphics::{
    CGEvent, CGEventFlags, CGEventTapLocation, CGEventType, CGMouseButton,
    CGPreflightPostEventAccess, CGWarpMouseCursorPosition,
};
use objc2_foundation::{NSData, NSDate, NSOperatingSystemVersion, NSPoint, NSRect, NSSize};
use toml::{Table, Value};

use super::layer::{Layer, PxRect, Rgba, hex};
use super::{
    ACTIVATE_WAIT_STEPS, APPEARANCES, KEY_WAIT_STEPS, activate_ignoring, activation_table, ffi, ns,
    pump, rect, wait_or_kill,
};
use crate::out;

/// How far round a window its backdrop reaches and its region captures
/// are taken, in points, so its shadow is inside them.
pub(super) const SHADOW_MARGIN: f64 = 40.0;

/// How long a backdrop's new fill may take to reach the window server
/// before the capture over it is given up.
pub(super) const BACKDROP_LIMIT: Duration = Duration::from_secs(2);

/// The step of the fine pump.
pub(super) const FINE_STEP: Duration = Duration::from_millis(5);

/// The backdrops of every pair of captures: the TOML key, the file suffix
/// and the sRGB byte in each channel.
pub(super) const PAIR: [(&str, &str, u8); 2] = [
    ("over_black", "-over-black", 0),
    ("over_white", "-over-white", 255),
];

/// A standalone pass's application, output directory and screen.
pub(super) struct Session<'a> {
    pub(super) mtm: MainThreadMarker,
    pub(super) app: &'a NSApplication,
    pub(super) out_dir: &'a Path,
    pub(super) os_version: String,
    /// The primary screen's height, which turns AppKit's screen points
    /// (bottom-left origin) into Quartz's global ones (top-left origin).
    pub(super) primary_height: f64,
}

/// Make the application regular and active (as the button pass does), then
/// run `pass` in it; its table with the activation's reads as `session`, or
/// the error where the screen list is empty.
pub(super) fn run(
    mtm: MainThreadMarker,
    app: &NSApplication,
    out_dir: &Path,
    version: &NSOperatingSystemVersion,
    pass: impl FnOnce(&Session<'_>) -> Table,
) -> Table {
    let mut start = Table::new();
    out::put(
        &mut start,
        "activationPolicy_regular_set",
        out::boolean(app.setActivationPolicy(NSApplicationActivationPolicy::Regular)),
    );
    app.finishLaunching();
    out::put_table(&mut start, "activation", activation_table(app));
    out::put(
        &mut start,
        "CGPreflightPostEventAccess",
        out::boolean(CGPreflightPostEventAccess()),
    );
    out::put(
        &mut start,
        "isFullKeyboardAccessEnabled",
        out::boolean(app.isFullKeyboardAccessEnabled()),
    );
    let primary_height = NSScreen::screens(mtm)
        .iter()
        .next()
        .map(|screen| screen.frame().size.height);
    let Some(primary_height) = primary_height else {
        out::put(
            &mut start,
            "error",
            out::unavailable("NSScreen screens is empty"),
        );
        let mut t = Table::new();
        out::put_table(&mut t, "session", start);
        return t;
    };
    let session = Session {
        mtm,
        app,
        out_dir,
        os_version: format!(
            "{}.{}.{}",
            version.majorVersion, version.minorVersion, version.patchVersion
        ),
        primary_height,
    };
    let mut t = pass(&session);
    out::put_table(&mut t, "session", start);
    t
}

impl Session<'_> {
    /// `p`, in AppKit's screen points, in Quartz's global display points.
    pub(super) fn quartz(&self, p: NSPoint) -> NSPoint {
        NSPoint::new(p.x, self.primary_height - p.y)
    }

    /// `r`, in AppKit's screen points, as a Quartz rectangle (its top-left
    /// origin).
    pub(super) fn quartz_rect(&self, r: NSRect) -> NSRect {
        quartz_rect(self.primary_height, r)
    }

    /// Order `window` front, make it key and pump the run loop until it is,
    /// activating the application where it is not active; into `t`.
    pub(super) fn present(&self, window: &NSWindow, t: &mut Table) {
        if !self.app.isActive() {
            activate_ignoring(self.app);
            pump(self.app, ACTIVATE_WAIT_STEPS, || self.app.isActive());
        }
        window.makeKeyAndOrderFront(None);
        let steps = pump(self.app, KEY_WAIT_STEPS, || {
            if !self.app.isActive() {
                activate_ignoring(self.app);
            }
            window.isKeyWindow()
        });
        out::put(t, "key_wait_steps", out::int(i64::from(steps)));
        out::put(
            t,
            "isKeyWindow_presented",
            out::boolean(window.isKeyWindow()),
        );
    }

    /// Display `window` and pump the run loop `steps` steps.
    pub(super) fn settle(&self, window: &NSWindow, steps: u32) {
        window.displayIfNeeded();
        pump(self.app, steps, || false);
    }

    /// Pump the run loop in `FINE_STEP` steps until `done` returns true or
    /// `span` has passed: the time `done` first held, `None` where it never
    /// did.
    pub(super) fn pump_until(
        &self,
        span: Duration,
        mut done: impl FnMut() -> bool,
    ) -> Option<Duration> {
        let start = Instant::now();
        let mode = ffi::default_run_loop_mode();
        loop {
            if done() {
                return Some(start.elapsed());
            }
            if start.elapsed() >= span {
                return None;
            }
            let until = NSDate::dateWithTimeIntervalSinceNow(FINE_STEP.as_secs_f64());
            while let Some(event) = self.app.nextEventMatchingMask_untilDate_inMode_dequeue(
                NSEventMask::Any,
                Some(&until),
                mode,
                true,
            ) {
                self.app.sendEvent(&event);
            }
            self.app.updateWindows();
        }
    }

    /// Pump the run loop for `span` in `FINE_STEP` steps.
    pub(super) fn pump_for(&self, span: Duration) {
        let _ = self.pump_until(span, || false);
    }

    /// The case header every case table holds: `isKeyWindow` of `window`,
    /// the name of its effective appearance and the OS version.
    pub(super) fn header(&self, t: &mut Table, window: &NSWindow) {
        out::put(t, "isKeyWindow", out::boolean(window.isKeyWindow()));
        out::put(
            t,
            "effectiveAppearance_name",
            out::text(window.effectiveAppearance().name().to_string()),
        );
        out::put(t, "os_version", out::text(self.os_version.clone()));
    }

    /// The probe's on-screen windows as the window server lists them, front
    /// to back, or why there is no list.
    pub(super) fn own_windows(&self) -> Result<Vec<ffi::WindowRow>, String> {
        let pid = i64::from(std::process::id());
        Ok(ffi::on_screen_windows()?
            .into_iter()
            .filter(|row| row.owner_pid == Some(pid))
            .collect())
    }

    /// The probe's on-screen windows as a value: per window its number,
    /// layer, name, alpha and Quartz bounds.
    pub(super) fn own_windows_value(&self) -> Value {
        match self.own_windows() {
            Ok(rows) => out::array(rows.iter().map(window_row_value).collect()),
            Err(reason) => out::unavailable(reason),
        }
    }

    /// Move the cursor to `at` (Quartz's global points): warp it there and
    /// post a mouse-moved event; whether the event was made.
    pub(super) fn move_to(&self, at: NSPoint) -> bool {
        let _ = CGWarpMouseCursorPosition(at);
        post_mouse(CGEventType::MouseMoved, at, CGMouseButton::Left, 1)
    }
}

/// `r`, in AppKit's screen points, as a Quartz rectangle (its top-left
/// origin), on a primary screen `primary_height` points high.
pub(super) fn quartz_rect(primary_height: f64, r: NSRect) -> NSRect {
    NSRect::new(
        NSPoint::new(r.origin.x, primary_height - r.origin.y - r.size.height),
        r.size,
    )
}

/// A Quartz rectangle (`[x, y, width, height]`, top-left origin) in
/// AppKit's screen points, on a primary screen `primary_height` points high.
pub(super) fn from_quartz(primary_height: f64, b: [f64; 4]) -> NSRect {
    let [x, y, w, h] = b;
    NSRect::new(NSPoint::new(x, primary_height - y - h), NSSize::new(w, h))
}

/// The on-screen pixel at `at` (Quartz's global points): a one-point
/// `CGWindowListCreateImage` of every on-screen window there, fast enough to
/// sample every few milliseconds where `screencapture` is not.
pub(super) fn screen_pixel(at: NSPoint) -> Result<[u8; 4], String> {
    let r = NSRect::new(
        NSPoint::new(at.x.floor(), at.y.floor()),
        NSSize::new(1.0, 1.0),
    );
    let rep = screen_rep(r)?;
    Rgba::from_rep(&rep)?
        .pixel(0, 0)
        .ok_or_else(|| "the one-point image has no pixel".to_owned())
}

/// Everything on screen in `quartz` (Quartz's global points) at nominal
/// resolution, from `CGWindowListCreateImage`: fast enough to take every
/// few tens of milliseconds where `screencapture` is not.
#[allow(deprecated)]
pub(super) fn screen_rep(quartz: NSRect) -> Result<Retained<NSBitmapImageRep>, String> {
    let image = objc2_core_graphics::CGWindowListCreateImage(
        whole_rect(quartz),
        objc2_core_graphics::CGWindowListOption::OptionOnScreenOnly,
        objc2_core_graphics::kCGNullWindowID,
        objc2_core_graphics::CGWindowImageOption::NominalResolution,
    )
    .ok_or_else(|| "CGWindowListCreateImage is NULL".to_owned())?;
    Ok(NSBitmapImageRep::initWithCGImage(
        NSBitmapImageRep::alloc(),
        &image,
    ))
}

/// `rep` written as a PNG to `<dir>/<file>`: the file's name relative to
/// the pass's folder, or why it is not written.
pub(super) fn write_rep(rep: &NSBitmapImageRep, dir: &Path, rel: &str, file: &str) -> Value {
    let path = dir.join(file);
    let written = ensure_dir(dir)
        .and_then(|()| ffi::png_data(rep))
        .and_then(|png| {
            std::fs::write(&path, png).map_err(|e| format!("cannot write {}: {e}", path.display()))
        });
    match written {
        Ok(()) => out::text(format!("{rel}/{file}")),
        Err(reason) => out::unavailable(reason),
    }
}

/// One `FINE_STEP` of the current run loop in its default mode
/// (`runMode:beforeDate:`): its observers run, so AppKit's drawing is
/// committed to the window server, but no event is taken off the queue, so
/// a menu's or a control's tracking loop that called in keeps its events.
fn run_step() {
    let until = NSDate::dateWithTimeIntervalSinceNow(FINE_STEP.as_secs_f64());
    let _ = objc2_foundation::NSRunLoop::currentRunLoop()
        .runMode_beforeDate(ffi::default_run_loop_mode(), &until);
}

/// The pixel at Quartz point `at` of window `number`'s own image
/// (`CGWindowListCreateImage` of that window alone, whatever lies over it).
fn window_pixel(number: u32, at: NSPoint) -> Result<[u8; 4], String> {
    #[allow(deprecated)]
    let image = objc2_core_graphics::CGWindowListCreateImage(
        NSRect::new(at, NSSize::new(1.0, 1.0)),
        objc2_core_graphics::CGWindowListOption::OptionIncludingWindow,
        number,
        objc2_core_graphics::CGWindowImageOption::BoundsIgnoreFraming
            | objc2_core_graphics::CGWindowImageOption::NominalResolution,
    )
    .ok_or_else(|| format!("CGWindowListCreateImage of window {number} is NULL"))?;
    let rep = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &image);
    Rgba::from_rep(&rep)?
        .pixel(0, 0)
        .ok_or_else(|| format!("window {number}'s one-point image has no pixel"))
}

/// One window row as a table.
pub(super) fn window_row_value(row: &ffi::WindowRow) -> Value {
    let mut t = Table::new();
    let int = |v: Option<i64>| v.map_or_else(|| out::unavailable("not listed"), out::int);
    out::put(&mut t, "number", int(row.number));
    out::put(&mut t, "layer", int(row.layer));
    out::put(
        &mut t,
        "name",
        row.name
            .as_ref()
            .map_or_else(|| out::unavailable("not listed"), |n| out::text(n.clone())),
    );
    out::put(
        &mut t,
        "alpha",
        row.alpha
            .map_or_else(|| out::unavailable("not listed"), out::float),
    );
    out::put(
        &mut t,
        "bounds_quartz_xywh",
        row.bounds
            .map_or_else(|| out::unavailable("not listed"), |b| out::floats(&b)),
    );
    Value::Table(t)
}

/// Each appearance's TOML key and the appearance, `None` where AppKit has
/// none of that name.
pub(super) fn appearances() -> Vec<(&'static str, &'static str, Option<Retained<NSAppearance>>)> {
    APPEARANCES
        .iter()
        .map(|(key, name)| (*key, *name, NSAppearance::appearanceNamed(&ns(name))))
        .collect()
}

/// Post a mouse event of `kind` with `button` at `at` (Quartz points), its
/// click state `clicks`, at the HID event tap: whether it was made.
pub(super) fn post_mouse(
    kind: CGEventType,
    at: NSPoint,
    button: CGMouseButton,
    clicks: i64,
) -> bool {
    let Some(e) = CGEvent::new_mouse_event(None, kind, at, button) else {
        return false;
    };
    CGEvent::set_integer_value_field(
        Some(&e),
        objc2_core_graphics::CGEventField::MouseEventClickState,
        clicks,
    );
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&e));
    true
}

/// Post a key down and up of the virtual key `code` with `flags` held, at
/// the HID event tap: whether both were made.
pub(super) fn post_key(code: u16, flags: CGEventFlags) -> bool {
    let mut made = true;
    for down in [true, false] {
        match CGEvent::new_keyboard_event(None, code, down) {
            Some(e) => {
                CGEvent::set_flags(Some(&e), flags);
                CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&e));
            }
            None => made = false,
        }
    }
    made
}

/// A capture's outcome into `t`: `file` and `pixels_wh` where it was taken
/// and decoded, else `capture` or `decode` with the reason; the pixels.
fn read_into(t: &mut Table, taken: Result<(), String>, path: &Path, rel: &str) -> Option<Rgba> {
    if let Err(reason) = taken {
        out::put(t, "capture", out::unavailable(reason));
        return None;
    }
    out::put(t, "file", out::text(rel));
    let decoded = std::fs::read(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))
        .and_then(|bytes| {
            NSBitmapImageRep::imageRepWithData(&NSData::with_bytes(&bytes))
                .ok_or_else(|| "the capture is not a bitmap image".to_owned())
        })
        .and_then(|rep| Rgba::from_rep(&rep));
    match decoded {
        Ok(rgba) => {
            out::put(
                t,
                "pixels_wh",
                out::array(vec![
                    out::int(i64::try_from(rgba.width).unwrap_or(i64::MAX)),
                    out::int(i64::try_from(rgba.height).unwrap_or(i64::MAX)),
                ]),
            );
            Some(rgba)
        }
        Err(reason) => {
            out::put(t, "decode", out::unavailable(reason));
            None
        }
    }
}

/// Run `screencapture -x` with `args` then `path`: `Err` says why it failed.
fn screencapture_with(args: &[String], path: &Path) -> Result<(), String> {
    let child = std::process::Command::new("screencapture")
        .arg("-x")
        .args(args)
        .arg(path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    match child {
        Ok(child) => wait_or_kill(child).map_err(|reason| format!("screencapture {reason}")),
        Err(e) => Err(format!("cannot run screencapture: {e}")),
    }
}

/// Capture window `number` with `screencapture -l` (with its shadow where
/// `shadow`, else `-o`) to `<dir>/<file>`; its reads into a table and the
/// pixels.
pub(super) fn capture_window(
    number: isize,
    shadow: bool,
    dir: &Path,
    rel: &str,
    file: &str,
) -> (Table, Option<Rgba>) {
    let mut t = Table::new();
    let mut args = Vec::new();
    if !shadow {
        args.push("-o".to_owned());
    }
    args.push("-l".to_owned());
    args.push(number.to_string());
    out::put(&mut t, "window_number", out::int_isize(number));
    out::put(&mut t, "with_shadow", out::boolean(shadow));
    let path = dir.join(file);
    let taken = ensure_dir(dir).and_then(|()| screencapture_with(&args, &path));
    let rgba = read_into(&mut t, taken, &path, &format!("{rel}/{file}"));
    (t, rgba)
}

/// The screen rectangle `quartz` (Quartz's global points, its origin
/// floored and its size rounded up to whole points) captured with
/// `screencapture -R` to `<dir>/<file>`: everything on screen there; its
/// reads and the pixels.
pub(super) fn capture_region(
    quartz: NSRect,
    dir: &Path,
    rel: &str,
    file: &str,
) -> (Table, Option<Rgba>) {
    let mut t = Table::new();
    let whole = whole_rect(quartz);
    out::put(&mut t, "region_quartz_xywh", rect(whole));
    let arg = format!(
        "-R{:.0},{:.0},{:.0},{:.0}",
        whole.origin.x, whole.origin.y, whole.size.width, whole.size.height
    );
    let path = dir.join(file);
    let taken = ensure_dir(dir).and_then(|()| screencapture_with(&[arg], &path));
    let rgba = read_into(&mut t, taken, &path, &format!("{rel}/{file}"));
    (t, rgba)
}

/// `r` with its origin floored and its far edges rounded up to whole points.
pub(super) fn whole_rect(r: NSRect) -> NSRect {
    let x = r.origin.x.floor();
    let y = r.origin.y.floor();
    let right = (r.origin.x + r.size.width).ceil();
    let bottom = (r.origin.y + r.size.height).ceil();
    NSRect::new(NSPoint::new(x, y), NSSize::new(right - x, bottom - y))
}

/// Create `dir` and its parents.
pub(super) fn ensure_dir(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))
}

/// `view`'s frame in AppKit's screen points; its frame where it is in no
/// window.
pub(super) fn screen_frame(view: &objc2_app_kit::NSView) -> NSRect {
    match view.window() {
        Some(window) => window.convertRectToScreen(view.convertRect_toView(view.bounds(), None)),
        None => view.frame(),
    }
}

/// `r` grown by `margin` points on every side.
pub(super) fn grown(r: NSRect, margin: f64) -> NSRect {
    NSRect::new(
        NSPoint::new(r.origin.x - margin, r.origin.y - margin),
        NSSize::new(r.size.width + 2.0 * margin, r.size.height + 2.0 * margin),
    )
}

/// A borderless window of one opaque colour, put behind what a pair of
/// captures is taken of.
pub(super) struct Backdrop {
    window: Retained<NSWindow>,
    fill: Retained<NSBox>,
}

impl Backdrop {
    /// The backdrop window, not yet shown.
    pub(super) fn new(mtm: MainThreadMarker) -> Result<Self, String> {
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(100.0, 100.0));
        let window = ffi::offscreen_window(mtm, frame)?;
        window.setOpaque(true);
        window.setHasShadow(false);
        window.setIgnoresMouseEvents(true);
        let fill = NSBox::initWithFrame(NSBox::alloc(mtm), frame);
        fill.setBoxType(NSBoxType::Custom);
        fill.setTitlePosition(NSTitlePosition::NoTitle);
        fill.setBorderWidth(0.0);
        window.setContentView(Some(&fill));
        Ok(Self { window, fill })
    }

    /// Show the backdrop filled with the sRGB byte `byte` over `frame`
    /// (AppKit's screen points, on a primary screen `primary_height` points
    /// high): ordered just below window `below` where it is given, else at
    /// `level` in front; then run the run loop a step at a time (`run_step`)
    /// until the backdrop window's own image (`CGWindowListCreateImage` of it alone)
    /// reads `byte` in every channel at its centre: how long that took, or,
    /// after `BACKDROP_LIMIT`, what it read instead.
    pub(super) fn show(
        &self,
        byte: u8,
        frame: NSRect,
        below: Option<isize>,
        level: isize,
        primary_height: f64,
    ) -> Result<Duration, String> {
        let c = f64::from(byte) / 255.0;
        self.fill
            .setFillColor(&NSColor::colorWithSRGBRed_green_blue_alpha(c, c, c, 1.0));
        self.window.setFrame_display(frame, true);
        self.fill
            .setFrame(NSRect::new(NSPoint::new(0.0, 0.0), frame.size));
        self.window.setLevel(level);
        match below {
            Some(number) => self
                .window
                .orderWindow_relativeTo(NSWindowOrderingMode::Below, number),
            None => self.window.orderFrontRegardless(),
        }
        self.window.display();
        let q = quartz_rect(primary_height, frame);
        let centre = NSPoint::new(
            (q.origin.x + q.size.width / 2.0).floor(),
            (q.origin.y + q.size.height / 2.0).floor(),
        );
        let number = u32::try_from(self.window.windowNumber()).map_err(|_| {
            format!(
                "the backdrop's window number {} is no CGWindowID",
                self.number()
            )
        })?;
        let want = [byte, byte, byte, 0xff];
        let start = Instant::now();
        loop {
            run_step();
            let read = window_pixel(number, centre);
            if read.as_ref().is_ok_and(|p| *p == want) {
                run_step();
                return Ok(start.elapsed());
            }
            if start.elapsed() >= BACKDROP_LIMIT {
                return Err(format!(
                    "the backdrop window {number} reads {} at its centre, not {}, after {} ms",
                    read.map_or_else(|e| e, hex),
                    hex(want),
                    start.elapsed().as_millis()
                ));
            }
        }
    }

    /// Take the backdrop off the screen.
    pub(super) fn hide(&self) {
        self.window.orderOut(None);
    }

    /// The backdrop's window number.
    pub(super) fn number(&self) -> isize {
        self.window.windowNumber()
    }
}

/// A fill over the whole of a window's content view, in front of its other
/// subviews: the ground a pair of captures is taken over for a window
/// AppKit keeps in front of that one (a sheet, a popover), where a backdrop
/// window ordered just below it would also be ordered below its parent.
pub(super) struct Paint {
    window: Retained<NSWindow>,
    fill: Retained<NSBox>,
}

impl Paint {
    /// The fill, hidden, added last to `window`'s content view.
    pub(super) fn new(mtm: MainThreadMarker, window: &NSWindow) -> Result<Self, String> {
        let content = window
            .contentView()
            .ok_or_else(|| "the window has no content view".to_owned())?;
        let fill = NSBox::initWithFrame(NSBox::alloc(mtm), content.bounds());
        fill.setBoxType(NSBoxType::Custom);
        fill.setTitlePosition(NSTitlePosition::NoTitle);
        fill.setBorderWidth(0.0);
        fill.setHidden(true);
        content.addSubview(&fill);
        Ok(Self {
            window: window.retain(),
            fill,
        })
    }

    /// Show the fill as the sRGB byte `byte` in each channel, then run the
    /// run loop a step at a time (`run_step`) until the window's own image
    /// (`CGWindowListCreateImage` of it alone) at Quartz point `at` reads,
    /// at two steps in a row, one colour that differs in every channel from
    /// what it read there before the fill was set (a dimming AppKit lays
    /// over the window under a sheet keeps it from reading `byte` itself):
    /// how long that took, or, after `BACKDROP_LIMIT`, what it read instead.
    pub(super) fn show(&self, byte: u8, at: NSPoint) -> Result<Duration, String> {
        let number = u32::try_from(self.window.windowNumber()).map_err(|_| {
            format!(
                "the window number {} is no CGWindowID",
                self.window.windowNumber()
            )
        })?;
        let before = window_pixel(number, at)?;
        let c = f64::from(byte) / 255.0;
        self.fill
            .setFillColor(&NSColor::colorWithSRGBRed_green_blue_alpha(c, c, c, 1.0));
        self.fill.setHidden(false);
        self.window.display();
        let start = Instant::now();
        let mut last: Option<[u8; 4]> = None;
        loop {
            run_step();
            let read = window_pixel(number, at);
            if let Ok(p) = read {
                let changed = p.iter().zip(before.iter()).take(3).all(|(a, b)| a != b);
                if changed && last == Some(p) {
                    run_step();
                    return Ok(start.elapsed());
                }
                last = changed.then_some(p);
            }
            if start.elapsed() >= BACKDROP_LIMIT {
                return Err(format!(
                    "window {number} reads {} at ({:.0}, {:.0}), not a colour other in every channel than {} at two steps in a row, after {} ms",
                    read.map_or_else(|e| e, hex),
                    at.x,
                    at.y,
                    hex(before),
                    start.elapsed().as_millis()
                ));
            }
        }
    }

    /// Hide the fill.
    pub(super) fn hide(&self) {
        self.fill.setHidden(true);
        self.window.display();
    }

    /// Whether the region a pair of captures of the window at `frame` (in
    /// AppKit's screen points) is taken of lies inside the content view.
    pub(super) fn covers(&self, frame: NSRect) -> bool {
        let Some(content) = self.window.contentView() else {
            return false;
        };
        let c = screen_frame(&content);
        let r = grown(frame, SHADOW_MARGIN);
        r.origin.x >= c.origin.x
            && r.origin.y >= c.origin.y
            && r.origin.x + r.size.width <= c.origin.x + c.size.width
            && r.origin.y + r.size.height <= c.origin.y + c.size.height
    }
}

impl Drop for Paint {
    fn drop(&mut self) {
        self.fill.removeFromSuperview();
    }
}

/// The Quartz point of the top-left corner of the region a pair of
/// captures of the window at `frame` (AppKit's screen points) is taken of:
/// the pixel each capture's `backdrop_raw` is read at.
pub(super) fn region_corner(primary_height: f64, frame: NSRect) -> NSPoint {
    whole_rect(quartz_rect(primary_height, grown(frame, SHADOW_MARGIN))).origin
}

impl Drop for Backdrop {
    fn drop(&mut self) {
        self.window.orderOut(None);
        self.window.close();
    }
}

/// Where a pair of captures is taken and of what.
pub(super) struct PairAt<'a> {
    /// The window the pair is of: its frame in AppKit's screen points.
    pub(super) frame: NSRect,
    /// The window the backdrop is put just below, or `None` to put it in
    /// front at `level` (a menu or a tool tip, which lie above it).
    pub(super) below: Option<isize>,
    pub(super) level: isize,
    pub(super) dir: &'a Path,
    pub(super) rel: &'a str,
    pub(super) stem: &'a str,
}

/// The window at `at.frame` captured twice, over the black and over the
/// white backdrop, as a screen region of its frame grown by
/// `SHADOW_MARGIN` (`<stem>-over-black.png`, `<stem>-over-white.png`);
/// each capture's `backdrop_raw` its top-left pixel (outside the shadow);
/// then the layer solved from the two, written as `<stem>-layer.png`, and
/// measured inside the window's frame and the region (`layer.measures`: the
/// fill, the corner radii, the edge's ink and the shadow outside the frame).
pub(super) fn pair(primary_height: f64, backdrop: &Backdrop, at: &PairAt<'_>) -> Table {
    pair_with_margin(primary_height, backdrop, at, SHADOW_MARGIN)
}

/// [`pair`] with the region grown by `margin` points instead of
/// `SHADOW_MARGIN` (run D's window pass: a shadow reaching past 40 pt).
pub(super) fn pair_with_margin(
    primary_height: f64,
    backdrop: &Backdrop,
    at: &PairAt<'_>,
    margin: f64,
) -> Table {
    let region = grown(at.frame, margin);
    pair_over_margin(
        primary_height,
        at,
        margin,
        |byte| backdrop.show(byte, grown(region, 1.0), at.below, at.level, primary_height),
        || backdrop.hide(),
    )
}

/// The pair of captures [`pair`] takes, over the ground `show` lays down
/// for each byte (how long its fill took to be drawn, or why it was not),
/// `hide` called after the second; `at.below` and `at.level` are for
/// `show` to use.
pub(super) fn pair_over(
    primary_height: f64,
    at: &PairAt<'_>,
    show: impl FnMut(u8) -> Result<Duration, String>,
    hide: impl FnOnce(),
) -> Table {
    pair_over_margin(primary_height, at, SHADOW_MARGIN, show, hide)
}

/// [`pair_over`] with the region grown by `margin` points.
fn pair_over_margin(
    primary_height: f64,
    at: &PairAt<'_>,
    margin: f64,
    mut show: impl FnMut(u8) -> Result<Duration, String>,
    hide: impl FnOnce(),
) -> Table {
    let mut t = Table::new();
    let region = grown(at.frame, margin);
    out::put(&mut t, "margin_pt", out::float(margin));
    let quartz = whole_rect(quartz_rect(primary_height, region));
    out::put(&mut t, "frame_screen_xywh", rect(at.frame));
    let frame_quartz = quartz_rect(primary_height, at.frame);
    let frame_in_region = NSRect::new(
        NSPoint::new(
            frame_quartz.origin.x - quartz.origin.x,
            frame_quartz.origin.y - quartz.origin.y,
        ),
        at.frame.size,
    );
    out::put(
        &mut t,
        "frame_in_region_from_top_left_xywh",
        rect(frame_in_region),
    );
    let mut shots: Vec<Option<(Rgba, [u8; 4])>> = Vec::new();
    for (key, suffix, byte) in PAIR {
        let (mut s, rgba) = match show(byte) {
            Ok(after) => {
                let (mut s, rgba) =
                    capture_region(quartz, at.dir, at.rel, &format!("{}{suffix}.png", at.stem));
                out::put(
                    &mut s,
                    "backdrop_drawn_after_ms",
                    out::float(after.as_secs_f64() * 1000.0),
                );
                (s, rgba)
            }
            Err(reason) => {
                let mut s = Table::new();
                out::put(&mut s, "backdrop", out::unavailable(reason));
                (s, None)
            }
        };
        out::put(
            &mut s,
            "requested",
            out::text(hex([byte, byte, byte, 0xff])),
        );
        let raw = rgba.as_ref().and_then(|r| r.pixel(0, 0));
        out::put(
            &mut s,
            "backdrop_raw",
            raw.map_or_else(|| out::unavailable("no capture"), |p| out::text(hex(p))),
        );
        out::put_table(&mut t, key, s);
        shots.push(rgba.zip(raw));
    }
    hide();
    let (Some(Some((black, black_bg))), Some(Some((white, white_bg)))) =
        (shots.first(), shots.get(1))
    else {
        out::put(
            &mut t,
            "layer",
            out::unavailable("the black or white capture is missing"),
        );
        return t;
    };
    out::put_table(
        &mut t,
        "layer",
        layer_table(
            black,
            white,
            *black_bg,
            *white_bg,
            frame_in_region,
            at,
            margin,
        ),
    );
    t
}

/// The layer of a pair: solved, written and measured.
fn layer_table(
    black: &Rgba,
    white: &Rgba,
    black_bg: [u8; 4],
    white_bg: [u8; 4],
    frame: NSRect,
    at: &PairAt<'_>,
    margin: f64,
) -> Table {
    let (layer, mut l) = match Layer::solve(black, white, black_bg, white_bg) {
        Ok(solved) => solved,
        Err(reason) => {
            let mut l = Table::new();
            out::put(&mut l, "error", out::unavailable(reason));
            return l;
        }
    };
    #[allow(clippy::cast_precision_loss)]
    let ratio = black.width as f64 / (frame.size.width + 2.0 * margin);
    if !(ratio.is_finite() && ratio > 0.0) {
        out::put(&mut l, "error", out::unavailable("no pixel ratio"));
        return l;
    }
    out::put(&mut l, "pixels_per_point", out::float(ratio));
    let file = format!("{}-layer.png", at.stem);
    let written = layer.png(layer.bounds()).and_then(|png| {
        let path = at.dir.join(&file);
        std::fs::write(&path, png).map_err(|e| format!("cannot write {}: {e}", path.display()))
    });
    match written {
        Ok(()) => out::put(&mut l, "file", out::text(format!("{}/{file}", at.rel))),
        Err(reason) => out::put(&mut l, "file", out::unavailable(reason)),
    }
    let frame_px = PxRect::from_points(frame, 0.0, ratio, black.width, black.height);
    let region_px = PxRect::from_points(frame, margin, ratio, black.width, black.height);
    match (frame_px, region_px) {
        (Some(f), Some(r)) => out::put_table(&mut l, "measures", layer.measures(f, r, ratio)),
        _ => out::put(
            &mut l,
            "measures",
            out::unavailable("the window lies outside the capture"),
        ),
    }
    l
}

/// The pass's text of how a pair of captures is taken, for the method
/// strings.
pub(super) fn pair_text() -> String {
    format!(
        "each window with a shadow or a material is captured twice as a screen region (screencapture -x -R, Quartz points, the window's frame grown by {SHADOW_MARGIN} pt, origin floored and size rounded up), once over a borderless opaque backdrop window filled with colorWithSRGBRed:green:blue:alpha: of 0 and once of 255 in each channel, the backdrop covering the region and ordered just below the window (orderWindow:relativeTo:) or, for a window the system puts above every normal one (a menu, a tool tip), at the floating level in front of the probe's other windows, each capture taken once the run loop, run {} ms at a time in its default mode (runMode:beforeDate:, no event taken), has drawn the fill: once the backdrop window's own image (CGWindowListCreateImage of it alone) reads the fill's byte in every channel at its centre, at most {} ms (backdrop_drawn_after_ms; past that the capture is not taken and backdrop says what the window read) (<stem>-over-black.png, <stem>-over-white.png; backdrop_raw, the capture's top-left pixel); the layer solved from the two as the button pass solves it (<stem>-layer.png) and measured inside the window's frame and the region (layer.measures: alpha, fill, corner radii fitted per corner row, ink, the pixels outside the frame: the shadow)",
        FINE_STEP.as_millis(),
        BACKDROP_LIMIT.as_millis()
    )
}
