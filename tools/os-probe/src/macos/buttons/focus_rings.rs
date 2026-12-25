//! The focus-rings pass (`--button-pass --focus-rings`): a window of ten
//! controls (push button, check box, radio, switch, slider, segmented
//! control, pop-up, text field, link, table), each reached by Tab from the
//! one before and then clicked, the window captured after each with the
//! first responder and every control's focus ring mask read; each capture
//! compared with the rest capture round each control, so the ring's box
//! against the control's frame follows. Keyboard navigation is as the
//! workflow sets `AppleKeyboardUIMode` for the run (2 and 0, one run each).

use objc2::Message;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAppearanceCustomization, NSButton, NSButtonType, NSControlSize, NSPopUpButton,
    NSSegmentedControl, NSSlider, NSSwitch, NSTableView, NSTextField, NSView, NSWindow,
};
use objc2_foundation::{NSIndexSet, NSPoint, NSRect, NSSize, NSURL, NSUserDefaults};
use toml::{Table, Value};

use super::controls::table_in;
use super::{Parking, Pass, from_top_left, px_ratio, sheet_window};
use crate::macos::layer::{PxRect, Rgba};
use crate::macos::shots::post_key;
use crate::macos::{
    APPEARANCES, SETTLE_STEPS, control_common, ns, point_text, rect, rect_text, state_value,
};
use crate::out;

/// The window's content frame on the screen.
const ORIGIN: NSPoint = NSPoint::new(60.0, 160.0);
const CONTENT: NSSize = NSSize::new(900.0, 300.0);

/// The columns' left edges, and the table's frame in the content view.
const COLUMN_X: [f64; 5] = [20.0, 180.0, 340.0, 520.0, 700.0];
const TABLE_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 20.0), NSSize::new(200.0, 120.0));

/// The link's text and address, the slider's width.
const LINK_TEXT: &str = "Link";
const LINK_URL: &str = "https://example.com";
const SLIDER_WIDTH: f64 = 140.0;

/// How many Tabs are posted (more than the controls, so the loop's wrap
/// shows), and how far round a control the ring is looked for, in points.
const TABS: u32 = 13;
const RING_MARGIN: f64 = 8.0;

/// The Tab key's virtual key code (HIToolbox's Events.h kVK_Tab).
const KEY_TAB: u16 = 0x30;

/// The pump steps after a posted key or click.
const EVENT_STEPS: u32 = 12;

/// `[macos.button_pass.focus_rings]`.
pub(super) fn focus_rings_table(pass: &Pass<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(method_text()));
    let defaults = NSUserDefaults::standardUserDefaults();
    out::put(
        &mut t,
        "AppleKeyboardUIMode",
        out::int_isize(defaults.integerForKey(&ns("AppleKeyboardUIMode"))),
    );
    out::put(
        &mut t,
        "isFullKeyboardAccessEnabled",
        out::boolean(pass.app.isFullKeyboardAccessEnabled()),
    );
    let sheet = match build(pass) {
        Ok(sheet) => sheet,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let window = &sheet.window;
    let other = pass.present(window, &mut t);
    pass.settle(window, SETTLE_STEPS);
    let frame = window.frame().size;
    let mut controls = Table::new();
    for (name, view) in &sheet.controls {
        let mut c = Table::new();
        out::put(
            &mut c,
            "frame_from_top_left_xywh",
            rect(from_top_left(view, frame)),
        );
        out::put(
            &mut c,
            "acceptsFirstResponder",
            out::boolean(view.acceptsFirstResponder()),
        );
        out::put(
            &mut c,
            "canBecomeKeyView",
            out::boolean(view.canBecomeKeyView()),
        );
        out::put(
            &mut c,
            "focusRingType_raw",
            out::int(i64::try_from(view.focusRingType().0).unwrap_or(i64::MAX)),
        );
        out::put_table(&mut controls, name, c);
    }
    out::put_table(&mut t, "controls", controls);
    for (key, name) in APPEARANCES {
        let Some(appearance) = objc2_app_kit::NSAppearance::appearanceNamed(&ns(name)) else {
            out::put(
                &mut t,
                key,
                out::unavailable(format!("appearanceNamed({name}) is nil")),
            );
            continue;
        };
        window.setAppearance(Some(&appearance));
        pass.settle(window, SETTLE_STEPS);
        out::put_table(&mut t, key, appearance_table(pass, &sheet, key));
    }
    window.setAppearance(None);
    sheet
        .table
        .selectRowIndexes_byExtendingSelection(&NSIndexSet::new(), false);
    window.orderOut(None);
    window.close();
    if let Some(other) = other {
        other.orderOut(None);
        other.close();
    }
    drop(sheet);
    t
}

/// The window, its controls in Tab order and what keeps the table filled.
struct Built {
    window: Retained<NSWindow>,
    controls: Vec<(&'static str, Retained<NSView>)>,
    table: Retained<NSTableView>,
    _source: Retained<crate::macos::ffi::TableSource>,
}

fn build(pass: &Pass<'_>) -> Result<Built, String> {
    let mtm = pass.mtm;
    let (window, content, _backdrop) = sheet_window(mtm, ORIGIN, CONTENT, false)?;
    let size = NSControlSize::Regular;
    let height = CONTENT.height;
    let place = |control: &objc2_app_kit::NSControl, x: f64, row: f64| {
        super::place(control, &content, x, row, height);
    };
    let [c0, c1, c2, c3, c4] = COLUMN_X;

    let push = NSButton::new(mtm);
    push.setButtonType(NSButtonType::MomentaryPushIn);
    push.setBezelStyle(objc2_app_kit::NSBezelStyle::Push);
    push.setTitle(&ns("Button"));
    control_common(&push, size);
    place(&push, c0, 0.0);
    let check = NSButton::new(mtm);
    check.setButtonType(NSButtonType::Switch);
    check.setTitle(&ns("Check"));
    check.setState(state_value(false));
    control_common(&check, size);
    place(&check, c1, 0.0);
    let radio = NSButton::new(mtm);
    radio.setButtonType(NSButtonType::Radio);
    radio.setTitle(&ns("Radio"));
    radio.setState(state_value(false));
    control_common(&radio, size);
    place(&radio, c2, 0.0);
    let switch = NSSwitch::new(mtm);
    control_common(&switch, size);
    place(&switch, c3, 0.0);
    let slider = NSSlider::new(mtm);
    slider.setMinValue(0.0);
    slider.setMaxValue(100.0);
    slider.setDoubleValue(50.0);
    control_common(&slider, size);
    place(&slider, c4, 0.0);
    slider.setFrameSize(NSSize::new(SLIDER_WIDTH, slider.frame().size.height));

    let segmented = NSSegmentedControl::new(mtm);
    segmented.setSegmentCount(3);
    for (i, label) in (0_isize..).zip(["One", "Two", "Six"]) {
        segmented.setLabel_forSegment(&ns(label), i);
    }
    segmented.setSelectedSegment(0);
    control_common(&segmented, size);
    place(&segmented, c0, 1.0);
    let popup = NSPopUpButton::new(mtm);
    for item in ["Item 1", "Item 2"] {
        popup.addItemWithTitle(&ns(item));
    }
    control_common(&popup, size);
    place(&popup, c1, 1.0);
    let field = NSTextField::new(mtm);
    field.setBezeled(true);
    field.setEditable(true);
    field.setStringValue(&ns("Text"));
    control_common(&field, size);
    place(&field, c2, 1.0);
    let link = crate::macos::ffi::link_label(&ns(LINK_TEXT), mtm);
    let url =
        NSURL::URLWithString(&ns(LINK_URL)).ok_or_else(|| "URLWithString is nil".to_owned())?;
    link.setAllowsEditingTextAttributes(true);
    link.setSelectable(true);
    link.setAttributedStringValue(&crate::macos::ffi::link_string(&ns(LINK_TEXT), &url));
    control_common(&link, size);
    place(&link, c3, 1.0);

    let (scroll, table, source) = table_in(mtm, TABLE_FRAME, None);
    content.addSubview(&scroll);
    table.reloadData();
    scroll.tile();
    table.tile();

    let view = |v: &NSView| -> Retained<NSView> { v.retain() };
    let controls = vec![
        ("push", view(&push)),
        ("checkbox", view(&check)),
        ("radio", view(&radio)),
        ("switch", view(&switch)),
        ("slider", view(&slider)),
        ("segmented", view(&segmented)),
        ("popup", view(&popup)),
        ("text_field", view(&field)),
        ("link", view(&link)),
        ("table", view(&table)),
    ];
    Ok(Built {
        window,
        controls,
        table,
        _source: source,
    })
}

/// Which control `window`'s first responder is (a text field being edited
/// answers through its field editor), and its class.
fn focused(built: &Built) -> (Value, Value) {
    let Some(responder) = built.window.firstResponder() else {
        return (out::text("none"), out::text("nil"));
    };
    let class = out::text(responder.class().name().to_string_lossy());
    for (name, view) in &built.controls {
        if let Some(field) = view.downcast_ref::<NSTextField>()
            && field.currentEditor().is_some()
        {
            return (out::text(*name), class);
        }
        if let Some(v) = responder.downcast_ref::<NSView>()
            && v.isDescendantOf(view)
        {
            return (out::text(*name), class);
        }
    }
    (out::text("none"), class)
}

/// One appearance: the rest capture, then `TABS` Tabs and a click on each
/// control, each captured and compared with the rest.
fn appearance_table(pass: &Pass<'_>, built: &Built, key: &str) -> Table {
    let mut t = Table::new();
    let window = &built.window;
    let dir = pass.out_dir.join(key).join("focus_rings");
    let rel = format!("{key}/focus_rings");
    if let Err(e) = std::fs::create_dir_all(&dir) {
        out::put(
            &mut t,
            "error",
            out::unavailable(format!("cannot create {}: {e}", dir.display())),
        );
        return t;
    }
    let _ = window.makeFirstResponder(None);
    out::put_table(&mut t, "park", pass.park(window, Parking::Controls));
    pass.settle(window, SETTLE_STEPS);
    let mut r = Table::new();
    let rest = pass.shot(window, &mut r, &dir, &rel, "rest.png");
    out::put_table(&mut t, "rest", r);
    if let Some(error) = pass.posts_error(window, &[], true) {
        out::put(&mut t, "error", out::unavailable(error));
        return t;
    }

    let mut tabs = Vec::new();
    for n in 1..=TABS {
        let mut s = Table::new();
        out::put(
            &mut s,
            "Tab_made",
            out::boolean(post_key(KEY_TAB, objc2_core_graphics::CGEventFlags(0))),
        );
        pass.settle(window, EVENT_STEPS);
        state_reads(
            pass,
            built,
            &mut s,
            rest.as_ref(),
            &dir,
            &rel,
            &format!("tab-{n:02}.png"),
        );
        tabs.push(Value::Table(s));
    }
    out::put(&mut t, "tabs", out::array(tabs));

    let mut clicks = Table::new();
    let link_last = built
        .controls
        .iter()
        .filter(|(name, _)| *name != "link")
        .chain(built.controls.iter().filter(|(name, _)| *name == "link"));
    for (name, view) in link_last {
        let mut s = Table::new();
        let link_clicks_before = crate::macos::ffi::link_clicks().len();
        let _ = window.makeFirstResponder(None);
        let _ = pass.park(window, Parking::Controls);
        pass.settle(window, SETTLE_STEPS);
        let at = click_point(window, view);
        let quartz = pass.quartz(at);
        if let Some(error) = pass.posts_error(window, &[quartz], false) {
            out::put(&mut s, "error", out::unavailable(error));
            out::put_table(&mut clicks, name, s);
            continue;
        }
        let popup = *name == "popup";
        let mut press = Table::new();
        let _ = pass.click_at(
            &mut press,
            window,
            &dir,
            &rel,
            &format!("pressed-{name}.png"),
            quartz,
            popup,
            false,
        );
        out::put_table(&mut s, "press", press);
        let _ = pass.park(window, Parking::Controls);
        pass.settle(window, EVENT_STEPS);
        if *name == "link" {
            let clicked: Vec<Value> = crate::macos::ffi::link_clicks()
                .into_iter()
                .skip(link_clicks_before)
                .map(|index| out::int(i64::try_from(index).unwrap_or(i64::MAX)))
                .collect();
            out::put(&mut s, "clickedOnLink_indexes", out::array(clicked));
            out::put(&mut s, "app_isActive", out::boolean(pass.app.isActive()));
        }
        state_reads(
            pass,
            built,
            &mut s,
            rest.as_ref(),
            &dir,
            &rel,
            &format!("clicked-{name}.png"),
        );
        reset(built);
        out::put_table(&mut clicks, name, s);
    }
    out::put_table(&mut t, "clicks", clicks);
    let _ = window.makeFirstResponder(None);
    t
}

/// Where a control is clicked, in AppKit's screen points: its centre; a
/// table's second row's.
fn click_point(window: &NSWindow, view: &NSView) -> NSPoint {
    let local = match view.downcast_ref::<NSTableView>() {
        Some(table) => table.rectOfRow(1),
        None => view.bounds(),
    };
    let r = window.convertRectToScreen(view.convertRect_toView(local, None));
    NSPoint::new(
        r.origin.x + r.size.width / 2.0,
        r.origin.y + r.size.height / 2.0,
    )
}

/// The controls set back after a click.
fn reset(built: &Built) {
    for (name, view) in &built.controls {
        match *name {
            "checkbox" | "radio" => {
                if let Some(b) = view.downcast_ref::<NSButton>() {
                    b.setState(state_value(false));
                }
            }
            "switch" => {
                if let Some(s) = view.downcast_ref::<NSSwitch>() {
                    s.setState(state_value(false));
                }
            }
            "slider" => {
                if let Some(s) = view.downcast_ref::<NSSlider>() {
                    s.setDoubleValue(50.0);
                }
            }
            "segmented" => {
                if let Some(s) = view.downcast_ref::<NSSegmentedControl>() {
                    s.setSelectedSegment(0);
                }
            }
            "popup" => {
                if let Some(p) = view.downcast_ref::<NSPopUpButton>() {
                    p.selectItemAtIndex(0);
                }
            }
            _ => {}
        }
    }
    built
        .table
        .selectRowIndexes_byExtendingSelection(&NSIndexSet::new(), false);
}

/// The state's reads into `s`: the first responder, the table's selected
/// row, the capture, and per control its focus ring mask and the box of the
/// pixels that differ from the rest capture round it.
fn state_reads(
    pass: &Pass<'_>,
    built: &Built,
    s: &mut Table,
    rest: Option<&Rgba>,
    dir: &std::path::Path,
    rel: &str,
    file: &str,
) {
    let window = &built.window;
    let (name, class) = focused(built);
    out::put(s, "focused", name);
    out::put(s, "firstResponder_class", class);
    out::put(
        s,
        "table_selectedRow",
        out::int_isize(built.table.selectedRow()),
    );
    let mut c = Table::new();
    let now = pass.shot(window, &mut c, dir, rel, file);
    out::put_table(s, "capture", c);
    let frame = window.frame().size;
    let mut rings = Table::new();
    for (control, view) in &built.controls {
        let mut r = Table::new();
        out::put(
            &mut r,
            "focusRingMaskBounds_xywh",
            rect(view.focusRingMaskBounds()),
        );
        let f = from_top_left(view, frame);
        match (rest, now.as_ref()) {
            (Some(a), Some(b)) => {
                out::put(&mut r, "changed_from_rest", changed_box(a, b, f, frame))
            }
            _ => out::put(
                &mut r,
                "changed_from_rest",
                out::unavailable("a capture is missing"),
            ),
        }
        out::put_table(&mut rings, control, r);
    }
    out::put_table(s, "controls", rings);
}

/// The box of the pixels of `b` that differ from `a` inside `frame` (points
/// from the window frame's top left) grown by `RING_MARGIN`: its count and
/// the box in points against the frame's top left.
fn changed_box(a: &Rgba, b: &Rgba, frame: NSRect, window: NSSize) -> Value {
    if (a.width, a.height) != (b.width, b.height) {
        return out::unavailable("the captures differ in size");
    }
    let Some(ratio) = px_ratio(b.width, window.width) else {
        return out::unavailable("no pixel ratio");
    };
    let Some(r) = PxRect::from_points(frame, RING_MARGIN, ratio, b.width, b.height) else {
        return out::unavailable("the frame lies outside the capture");
    };
    let mut count: i64 = 0;
    let mut bounds: Option<(usize, usize, usize, usize)> = None;
    for y in r.y0..r.y1 {
        for x in r.x0..r.x1 {
            let (Some(pa), Some(pb)) = (a.pixel(x, y), b.pixel(x, y)) else {
                return out::unavailable(format!("({x}, {y}) lies outside the capture"));
            };
            if pa != pb {
                count = count.saturating_add(1);
                bounds = Some(match bounds {
                    None => (x, y, x, y),
                    Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
                });
            }
        }
    }
    let mut t = Table::new();
    out::put(&mut t, "differing_pixels", out::int(count));
    if let Some((x0, y0, x1, y1)) = bounds {
        #[allow(clippy::cast_precision_loss)]
        let px = |v: usize| v as f64 / ratio;
        out::put(
            &mut t,
            "box_from_frame_top_left_xywh",
            out::floats(&[
                px(x0) - frame.origin.x,
                px(y0) - frame.origin.y,
                px(x1.saturating_add(1).saturating_sub(x0)),
                px(y1.saturating_add(1).saturating_sub(y0)),
            ]),
        );
    }
    Value::Table(t)
}

fn method_text() -> String {
    format!(
        "a titled window (content {} from {}) of ten controls at the regular size, each sized to fit: row 0 a push button \"Button\", a check box \"Check\" off, a radio \"Radio\" off, an NSSwitch off, an NSSlider 0 to 100 at 50 widened to {SLIDER_WIDTH} pt; row 1 an NSSegmentedControl of three segments (One, Two, Six; segment 0 selected), an NSPopUpButton (Item 1, Item 2), a bezeled editable NSTextField \"Text\", a selectable label \"{LINK_TEXT}\" with NSLinkAttributeName {LINK_URL} over it (allowsEditingTextAttributes; Apple's QA1487), made by labelWithString: of an NSTextField subclass whose textView:clickedOnLink:atIndex: (asked by the field editor, whose delegate the label is, before it follows a link) records the click and answers YES, so a click opens no application (the link's click reads clickedOnLink_indexes, the indexes recorded, and app_isActive), columns at x {COLUMN_X:?}; a view-based NSTableView of three rows without a header in a scroll view framed {}; the window made key and main, AppleKeyboardUIMode (NSUserDefaults) and isFullKeyboardAccessEnabled read; per appearance: makeFirstResponder: nil, the cursor parked, rest captured (screencapture -o -l, <appearance>/focus_rings/rest.png), then {TABS} Tab key downs and ups posted one at a time, each followed by {EVENT_STEPS} pump steps and the window captured (tab-NN.png); then per control, the link last, the first responder cleared, the cursor parked, a real press at its centre (the table's: its second row's) captured during the press (pressed-<control>.png; the pop-up's menu closed by Escape), the cursor parked again and the window captured (clicked-<control>.png), the control set back; each capture's reads: the control the first responder is (a text field answers while it has a field editor) and its class, the table's selectedRow, and per control focusRingMaskBounds and the box of the pixels that differ from rest inside its frame grown by {RING_MARGIN} pt (points from the frame's top left)",
        rect_text(NSRect::new(NSPoint::new(0.0, 0.0), CONTENT)),
        point_text(ORIGIN),
        rect_text(TABLE_FRAME),
    )
}
