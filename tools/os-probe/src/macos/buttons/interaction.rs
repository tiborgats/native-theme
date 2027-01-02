//! The interaction pass (`--button-pass --interaction`): real key and
//! pointer events posted at the HID event tap over a window of the probe,
//! and what each did, read right after it: the keys of a one-line field and
//! of a text view, of a list, a sidebar and an outline view, type-select,
//! shift- and command-clicks and a click on a row half hidden at the
//! bottom; the keys that open a pop-up's and a combo box's lists; a menu's
//! keys (the menus pass's script); presses held on a push button and a check
//! box; a right-click's context menu and a press outside it; a line of the
//! wheel over a table and at the end of an inner scroll view; a slider's
//! keys; and two clicks 300 ms apart at stepped distances.

pub(super) mod keys;
pub(super) mod neighbour;
pub(super) mod trials;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadOnly, Message};
use objc2_app_kit::{
    NSApplication, NSBezelStyle, NSButton, NSButtonType, NSComboBox, NSControl, NSControlSize,
    NSEvent, NSEventMask, NSEventType, NSMenu, NSMenuItem, NSOutlineView, NSPopUpButton,
    NSScrollView, NSSlider, NSTableCellView, NSTableColumn, NSTableView, NSTableViewStyle,
    NSTextField, NSTextView, NSView, NSWindow,
};
use objc2_core_graphics::{
    CGEvent, CGEventFlags, CGEventTapLocation, CGEventType, CGMouseButton, CGScrollEventUnit,
};
use objc2_foundation::{
    NSDate, NSIndexSet, NSOperatingSystemVersion, NSPoint, NSRange, NSRect, NSSize,
};
use toml::{Table, Value};

use super::{Parking, Pass, SETTLE_STEPS};
use crate::macos::shots::{self, Session};
use crate::macos::{control_common, ffi, ns, point_text, rect, rect_text, state_value};
use crate::out;

/// The window's content frame on the screen.
const WINDOW_FRAME: NSRect = NSRect::new(NSPoint::new(40.0, 60.0), NSSize::new(900.0, 560.0));

/// The views' frames in the content view (bottom-left origin).
const FIELD_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 510.0), NSSize::new(240.0, 22.0));
const AREA_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 400.0), NSSize::new(240.0, 90.0));
const LIST_FRAME: NSRect = NSRect::new(NSPoint::new(300.0, 360.0), NSSize::new(180.0, 130.0));
const SIDEBAR_FRAME: NSRect = NSRect::new(NSPoint::new(500.0, 360.0), NSSize::new(180.0, 130.0));
const OUTLINE_FRAME: NSRect = NSRect::new(NSPoint::new(700.0, 360.0), NSSize::new(180.0, 130.0));
const POPUP_ORIGIN: NSPoint = NSPoint::new(20.0, 320.0);
const COMBO_FRAME: NSRect = NSRect::new(NSPoint::new(200.0, 320.0), NSSize::new(160.0, 26.0));
const PUSH_ORIGIN: NSPoint = NSPoint::new(20.0, 270.0);
const CHECK_ORIGIN: NSPoint = NSPoint::new(160.0, 270.0);
const SLIDER_FRAME: NSRect = NSRect::new(NSPoint::new(300.0, 270.0), NSSize::new(160.0, 24.0));
const OUTER_FRAME: NSRect = NSRect::new(NSPoint::new(500.0, 20.0), NSSize::new(200.0, 200.0));
const OUTER_DOCUMENT: NSSize = NSSize::new(200.0, 600.0);
const INNER_FRAME: NSRect = NSRect::new(NSPoint::new(10.0, 240.0), NSSize::new(160.0, 120.0));
const INNER_DOCUMENT: NSSize = NSSize::new(160.0, 400.0);

/// The empty point the double clicks land on, in the content view.
const EMPTY_POINT: NSPoint = NSPoint::new(300.0, 100.0);

/// The texts, and where the caret is put before each key (UTF-16 offset).
const FIELD_TEXT: &str = "The quick brown fox";
const AREA_TEXT: &str = "The quick brown fox\njumps over the lazy dog";
const CARET_AT: usize = 4;

/// The list's rows: "b" type-selects bravo, "be" beta.
const ROWS: [&str; 24] = [
    "alpha", "bravo", "beta", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india",
    "juliet", "kilo", "lima", "mike", "november", "oscar", "papa", "quebec", "romeo", "sierra",
    "tango", "uniform", "victor", "whiskey",
];

/// Virtual key codes (HIToolbox's Events.h).
const KEY_A: u16 = 0x00;
const KEY_B: u16 = 0x0B;
const KEY_E: u16 = 0x0E;
const KEY_I: u16 = 0x22;
const KEY_T: u16 = 0x11;
const KEY_X: u16 = 0x07;
const KEY_SPACE: u16 = 0x31;
const KEY_ESCAPE: u16 = 0x35;
const KEY_HOME: u16 = 0x73;
const KEY_END: u16 = 0x77;
const KEY_PAGE_UP: u16 = 0x74;
const KEY_PAGE_DOWN: u16 = 0x79;
const KEY_LEFT: u16 = 0x7B;
const KEY_RIGHT: u16 = 0x7C;
const KEY_DOWN: u16 = 0x7D;
const KEY_UP: u16 = 0x7E;

/// The pump steps after a posted key or click.
const EVENT_STEPS: u32 = 6;

/// The type-select gap, the press holds, the watched spans.
const TYPE_GAP: Duration = Duration::from_millis(200);
const HOLDS_MS: [u64; 4] = [100, 1000, 3000, 10_000];
const OPEN_WATCH: Duration = Duration::from_millis(1500);
const SCROLL_POLL: Duration = Duration::from_millis(10);
const SCROLL_WATCH: Duration = Duration::from_millis(1000);
const WATCHDOG: Duration = Duration::from_secs(10);

/// The double clicks: the distances along x, the gap between the two
/// mouse-downs and each press's hold.
const CLICK_DISTANCES: [f64; 5] = [0.0, 2.0, 4.0, 6.0, 8.0];
const CLICK_GAP_MS: u64 = 300;
const CLICK_HOLD_MS: u64 = 30;

/// The longest a rest between clicks waits, where the double-click
/// interval reads longer or not as a number of seconds.
const CLICK_REST_CAP: Duration = Duration::from_secs(5);

/// A rest after a click long enough that the next one starts no double
/// click: `doubleClickInterval` and 300 ms, at most `CLICK_REST_CAP`.
fn click_rest() -> Duration {
    Duration::try_from_secs_f64(NSEvent::doubleClickInterval()).map_or(CLICK_REST_CAP, |d| {
        d.saturating_add(Duration::from_millis(300))
            .min(CLICK_REST_CAP)
    })
}

fn flags(f: &[CGEventFlags]) -> CGEventFlags {
    CGEventFlags(f.iter().fold(0, |a, b| a | b.0))
}

/// The text keys: name, key code and modifier flags.
fn text_keys() -> Vec<(&'static str, u16, CGEventFlags)> {
    let cmd = CGEventFlags::MaskCommand;
    let opt = CGEventFlags::MaskAlternate;
    let shift = CGEventFlags::MaskShift;
    let none = CGEventFlags(0);
    vec![
        ("home", KEY_HOME, none),
        ("end", KEY_END, none),
        ("cmd_left", KEY_LEFT, cmd),
        ("cmd_right", KEY_RIGHT, cmd),
        ("opt_left", KEY_LEFT, opt),
        ("opt_right", KEY_RIGHT, opt),
        ("shift_home", KEY_HOME, shift),
        ("shift_end", KEY_END, shift),
        ("shift_cmd_left", KEY_LEFT, flags(&[shift, cmd])),
        ("shift_cmd_right", KEY_RIGHT, flags(&[shift, cmd])),
        ("shift_opt_left", KEY_LEFT, flags(&[shift, opt])),
        ("shift_opt_right", KEY_RIGHT, flags(&[shift, opt])),
        ("cmd_a", KEY_A, cmd),
        ("up", KEY_UP, none),
        ("down", KEY_DOWN, none),
    ]
}

/// The window's views and what keeps them filled and counted.
struct Ui {
    window: Retained<NSWindow>,
    content: Retained<NSView>,
    field: Retained<NSTextField>,
    area: Retained<NSTextView>,
    list: Retained<NSTableView>,
    sidebar: Retained<NSTableView>,
    outline: Retained<NSOutlineView>,
    popup: Retained<NSPopUpButton>,
    combo: Retained<NSComboBox>,
    push: Retained<NSButton>,
    check: Retained<NSButton>,
    slider: Retained<NSSlider>,
    outer: Retained<NSScrollView>,
    inner: Retained<NSScrollView>,
    push_count: Retained<ffi::ActionCounter>,
    check_count: Retained<ffi::ActionCounter>,
    _sources: Vec<Retained<ffi::TableSource>>,
    _outline_source: Retained<ffi::OutlineSource>,
    _context_menu: Retained<NSMenu>,
}

/// `[macos.button_pass.interaction]`.
pub(super) fn interaction_table(pass: &Pass<'_>, version: &NSOperatingSystemVersion) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(method_text()));
    let ui = match build(pass) {
        Ok(ui) => ui,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let _ = pass.present(&ui.window, &mut t);
    pass.settle(&ui.window, SETTLE_STEPS);
    out::put_table(&mut t, "cursor", pass.park(&ui.window, Parking::Events));
    if let Some(reason) = pass.posts_error(&ui.window, &[], true) {
        out::put(&mut t, "error", out::unavailable(reason));
        close(&ui);
        return t;
    }
    out::put(
        &mut t,
        "NSEvent_doubleClickInterval_s",
        out::float(NSEvent::doubleClickInterval()),
    );
    out::put_table(&mut t, "text_field", text_table(pass, &ui, true));
    out::put_table(&mut t, "text_area", text_table(pass, &ui, false));
    out::put_table(&mut t, "list", list_table(pass, &ui, &ui.list));
    out::put_table(&mut t, "sidebar", list_table(pass, &ui, &ui.sidebar));
    out::put_table(&mut t, "outline", outline_table(pass, &ui));
    out::put_table(&mut t, "popup_and_combo", opening_table(pass, &ui));
    out::put_table(&mut t, "long_press", long_press_table(pass, &ui));
    out::put_table(&mut t, "context_menu", context_menu_table(pass, &ui));
    out::put_table(&mut t, "wheel", wheel_table(pass, &ui));
    out::put_table(&mut t, "slider_keys", slider_table(pass, &ui));
    out::put_table(&mut t, "double_click", double_click_table(pass, &ui));
    close(&ui);
    let session = Session {
        mtm: pass.mtm,
        app: pass.app,
        out_dir: pass.out_dir,
        os_version: format!(
            "{}.{}.{}",
            version.majorVersion, version.minorVersion, version.patchVersion
        ),
        primary_height: pass.primary_height,
    };
    out::put_table(
        &mut t,
        "menu_keys",
        crate::macos::menus::menu_keys_table(&session),
    );
    t
}

fn close(ui: &Ui) {
    ffi::set_table_source(&ui.list, None);
    ffi::set_table_source(&ui.sidebar, None);
    ffi::set_outline_source(&ui.outline, None);
    ui.window.orderOut(None);
    ui.window.close();
}

/// A view-based table of `ROWS` in a scroll view at `frame`, its cells
/// labels set as their cell view's text field (type-select reads them).
fn list_in(
    pass: &Pass<'_>,
    content: &NSView,
    frame: NSRect,
    style: Option<NSTableViewStyle>,
) -> (Retained<NSTableView>, Retained<ffi::TableSource>) {
    let mtm = pass.mtm;
    let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), frame);
    scroll.setHasVerticalScroller(true);
    let table = NSTableView::new(mtm);
    if let Some(style) = style {
        table.setStyle(style);
    }
    table.setHeaderView(None);
    table.setAllowsMultipleSelection(true);
    let id = ns("name");
    let column = NSTableColumn::initWithIdentifier(NSTableColumn::alloc(mtm), &id);
    column.setWidth(frame.size.width - 20.0);
    table.addTableColumn(&column);
    let rows: Vec<Vec<Retained<NSView>>> = ROWS
        .iter()
        .map(|name| {
            let cell = NSTableCellView::initWithFrame(
                NSTableCellView::alloc(mtm),
                NSRect::new(
                    NSPoint::new(0.0, 0.0),
                    NSSize::new(frame.size.width - 20.0, 17.0),
                ),
            );
            let label = NSTextField::labelWithString(&ns(name), mtm);
            label.sizeToFit();
            cell.addSubview(&label);
            ffi::set_text_field(&cell, &label);
            vec![Retained::into_super(cell)]
        })
        .collect();
    let source = ffi::TableSource::new(mtm, vec![id], rows);
    ffi::set_table_source(&table, Some(&source));
    scroll.setDocumentView(Some(&table));
    content.addSubview(&scroll);
    table.reloadData();
    scroll.tile();
    (table, source)
}

fn build(pass: &Pass<'_>) -> Result<Ui, String> {
    let mtm = pass.mtm;
    let window = ffi::titled_window(mtm, WINDOW_FRAME)?;
    window.setTitle(&ns(""));
    let content = window
        .contentView()
        .ok_or_else(|| "the titled window has no content view".to_owned())?;
    let size = NSControlSize::Regular;

    let field = NSTextField::initWithFrame(NSTextField::alloc(mtm), FIELD_FRAME);
    field.setBezeled(true);
    field.setEditable(true);
    field.setStringValue(&ns(FIELD_TEXT));
    control_common(&field, size);
    content.addSubview(&field);
    let area_scroll = NSTextView::scrollableTextView(mtm);
    area_scroll.setFrame(AREA_FRAME);
    let area = area_scroll
        .documentView()
        .and_then(|v| v.downcast::<NSTextView>().ok())
        .ok_or_else(|| "the scrollable text view's document view is no NSTextView".to_owned())?;
    area.setString(&ns(AREA_TEXT));
    content.addSubview(&area_scroll);

    let (list, list_source) = list_in(pass, &content, LIST_FRAME, None);
    let (sidebar, sidebar_source) = list_in(
        pass,
        &content,
        SIDEBAR_FRAME,
        Some(NSTableViewStyle::SourceList),
    );

    let outline_scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), OUTLINE_FRAME);
    let outline = NSOutlineView::new(mtm);
    let column = NSTableColumn::initWithIdentifier(NSTableColumn::alloc(mtm), &ns("outline"));
    column.setWidth(OUTLINE_FRAME.size.width - 20.0);
    outline.addTableColumn(&column);
    ffi::set_outline_column(&outline, &column);
    outline.setHeaderView(None);
    let label = |text: &str| -> Retained<NSView> {
        let cell = NSTableCellView::initWithFrame(
            NSTableCellView::alloc(mtm),
            NSRect::new(
                NSPoint::new(0.0, 0.0),
                NSSize::new(OUTLINE_FRAME.size.width - 20.0, 17.0),
            ),
        );
        let l = NSTextField::labelWithString(&ns(text), mtm);
        l.sizeToFit();
        cell.addSubview(&l);
        ffi::set_text_field(&cell, &l);
        Retained::into_super(cell)
    };
    let node = |title: &str, children: Vec<usize>| ffi::OutlineNode {
        item: ns(title),
        view: label(title),
        group: false,
        children,
    };
    let nodes = vec![
        node("Parent", vec![2, 3]),
        node("Item", vec![]),
        node("Child 1", vec![]),
        node("Child 2", vec![]),
    ];
    let outline_source = ffi::OutlineSource::new(mtm, nodes, vec![0, 1]);
    ffi::set_outline_source(&outline, Some(&outline_source));
    outline_scroll.setDocumentView(Some(&outline));
    content.addSubview(&outline_scroll);
    outline.reloadData();

    let popup = NSPopUpButton::new(mtm);
    for item in ["Item 1", "Item 2", "Item 3"] {
        popup.addItemWithTitle(&ns(item));
    }
    popup.selectItemAtIndex(0);
    control_common(&popup, size);
    popup.sizeToFit();
    popup.setFrameOrigin(POPUP_ORIGIN);
    content.addSubview(&popup);
    let combo = NSComboBox::initWithFrame(NSComboBox::alloc(mtm), COMBO_FRAME);
    for i in 1..=8 {
        ffi::combo_add_item(&combo, &ns(&format!("Item {i}")));
    }
    combo.setStringValue(&ns("Item 1"));
    control_common(&combo, size);
    content.addSubview(&combo);

    let push = NSButton::new(mtm);
    push.setButtonType(NSButtonType::MomentaryPushIn);
    push.setBezelStyle(NSBezelStyle::Push);
    push.setTitle(&ns("Button"));
    control_common(&push, size);
    push.sizeToFit();
    push.setFrameOrigin(PUSH_ORIGIN);
    content.addSubview(&push);
    let check = NSButton::new(mtm);
    check.setButtonType(NSButtonType::Switch);
    check.setTitle(&ns("Check"));
    check.setState(state_value(false));
    control_common(&check, size);
    check.sizeToFit();
    check.setFrameOrigin(CHECK_ORIGIN);
    content.addSubview(&check);
    let push_count = ffi::ActionCounter::new(mtm);
    let check_count = ffi::ActionCounter::new(mtm);
    let as_control = |b: &NSButton| -> Retained<NSControl> { Retained::into_super(b.retain()) };
    ffi::set_counter(&as_control(&push), &push_count);
    ffi::set_counter(&as_control(&check), &check_count);

    let slider = NSSlider::initWithFrame(NSSlider::alloc(mtm), SLIDER_FRAME);
    slider.setMinValue(0.0);
    slider.setMaxValue(100.0);
    slider.setDoubleValue(50.0);
    control_common(&slider, size);
    content.addSubview(&slider);

    let outer = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), OUTER_FRAME);
    outer.setHasVerticalScroller(true);
    let outer_doc = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), OUTER_DOCUMENT),
    );
    let inner = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), INNER_FRAME);
    inner.setHasVerticalScroller(true);
    let inner_doc = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), INNER_DOCUMENT),
    );
    inner.setDocumentView(Some(&inner_doc));
    outer_doc.addSubview(&inner);
    outer.setDocumentView(Some(&outer_doc));
    content.addSubview(&outer);

    let context_menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(""));
    context_menu.setAutoenablesItems(false);
    for title in ["Item 1", "Item 2"] {
        let i = NSMenuItem::new(mtm);
        i.setTitle(&ns(title));
        i.setEnabled(true);
        context_menu.addItem(&i);
    }
    ffi::set_context_menu(&list, &context_menu);

    Ok(Ui {
        window,
        content,
        field,
        area,
        list,
        sidebar,
        outline,
        popup,
        combo,
        push,
        check,
        slider,
        outer,
        inner,
        push_count,
        check_count,
        _sources: vec![list_source, sidebar_source],
        _outline_source: outline_source,
        _context_menu: context_menu,
    })
}

/// `view`'s point `p` (its own coordinates) in Quartz's global points.
pub(super) fn quartz_in(pass: &Pass<'_>, view: &NSView, p: NSPoint) -> NSPoint {
    let r = view.convertRect_toView(NSRect::new(p, NSSize::new(0.0, 0.0)), None);
    match view.window() {
        Some(w) => pass.quartz(w.convertRectToScreen(r).origin),
        None => pass.quartz(r.origin),
    }
}

/// The centre of `view` in Quartz's global points.
fn centre(pass: &Pass<'_>, view: &NSView) -> NSPoint {
    let b = view.bounds();
    quartz_in(
        pass,
        view,
        NSPoint::new(
            b.origin.x + b.size.width / 2.0,
            b.origin.y + b.size.height / 2.0,
        ),
    )
}

/// Post a key and pump the run loop: whether its events were made.
fn key(pass: &Pass<'_>, ui: &Ui, code: u16, f: CGEventFlags) -> bool {
    let made = shots::post_key(code, f);
    pass.settle(&ui.window, EVENT_STEPS);
    made
}

/// Post a mouse event of `kind` with `button` and `f` held at `at`.
fn post_mouse(kind: CGEventType, at: NSPoint, button: CGMouseButton, f: CGEventFlags) -> bool {
    let Some(e) = CGEvent::new_mouse_event(None, kind, at, button) else {
        return false;
    };
    CGEvent::set_flags(Some(&e), f);
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&e));
    true
}

/// A left click at `at` with `f` held, then the run loop pumped.
fn click(pass: &Pass<'_>, ui: &Ui, at: NSPoint, f: CGEventFlags) -> bool {
    let mut made = post_mouse(CGEventType::LeftMouseDown, at, CGMouseButton::Left, f);
    made &= post_mouse(CGEventType::LeftMouseUp, at, CGMouseButton::Left, f);
    pass.settle(&ui.window, EVENT_STEPS);
    made
}

fn range_value(r: NSRange) -> Value {
    out::array(vec![
        out::int(i64::try_from(r.location).unwrap_or(i64::MAX)),
        out::int(i64::try_from(r.length).unwrap_or(i64::MAX)),
    ])
}

fn first_responder(window: &NSWindow) -> Value {
    window.firstResponder().map_or_else(
        || out::text("nil"),
        |r| out::text(r.class().name().to_string_lossy()),
    )
}

/// The field's or the text view's selection and text, and the first
/// responder.
fn text_state(ui: &Ui, field: bool, t: &mut Table) {
    if field {
        match ui.field.currentEditor() {
            Some(editor) => {
                out::put(t, "selectedRange", range_value(editor.selectedRange()));
                out::put(t, "editor_string", out::text(editor.string().to_string()));
            }
            None => out::put(t, "selectedRange", out::text("no field editor")),
        }
        out::put(
            t,
            "stringValue",
            out::text(ui.field.stringValue().to_string()),
        );
    } else {
        out::put(t, "selectedRange", range_value(ui.area.selectedRange()));
        out::put(t, "string", out::text(ui.area.string().to_string()));
    }
    out::put(t, "firstResponder_class", first_responder(&ui.window));
}

/// The text set back, made first responder and the caret put at
/// `CARET_AT`.
fn text_reset(pass: &Pass<'_>, ui: &Ui, field: bool) {
    if field {
        let _ = ui.window.makeFirstResponder(None);
        ui.field.setStringValue(&ns(FIELD_TEXT));
        let _ = ui.window.makeFirstResponder(Some(&ui.field));
        if let Some(editor) = ui.field.currentEditor() {
            editor.setSelectedRange(NSRange::new(CARET_AT, 0));
        }
    } else {
        ui.area.setString(&ns(AREA_TEXT));
        let _ = ui.window.makeFirstResponder(Some(&ui.area));
        ui.area.setSelectedRange(NSRange::new(CARET_AT, 0));
    }
    pass.settle(&ui.window, EVENT_STEPS);
}

/// The text keys on the field or the text view, then Escape after a typed
/// x.
fn text_table(pass: &Pass<'_>, ui: &Ui, field: bool) -> Table {
    let mut t = Table::new();
    for (name, code, f) in text_keys() {
        let mut row = Table::new();
        text_reset(pass, ui, field);
        let mut before = Table::new();
        text_state(ui, field, &mut before);
        out::put_table(&mut row, "before", before);
        out::put(&mut row, "made", out::boolean(key(pass, ui, code, f)));
        text_state(ui, field, &mut row);
        out::put_table(&mut t, name, row);
    }
    let mut row = Table::new();
    text_reset(pass, ui, field);
    out::put(
        &mut row,
        "x_made",
        out::boolean(key(pass, ui, KEY_X, CGEventFlags(0))),
    );
    let mut typed = Table::new();
    text_state(ui, field, &mut typed);
    out::put_table(&mut row, "after_x", typed);
    out::put(
        &mut row,
        "escape_made",
        out::boolean(key(pass, ui, KEY_ESCAPE, CGEventFlags(0))),
    );
    text_state(ui, field, &mut row);
    out::put_table(&mut t, "escape_after_typing", row);
    let _ = ui.window.makeFirstResponder(None);
    t
}

/// The table's selected rows, its clip view's origin and first responder.
fn list_state(ui: &Ui, table: &NSTableView, t: &mut Table) {
    let selected: Vec<Value> = (0..table.numberOfRows())
        .filter(|r| table.isRowSelected(*r))
        .map(out::int_isize)
        .collect();
    out::put(t, "selected_rows", out::array(selected));
    if let Some(scroll) = table.enclosingScrollView() {
        let o = scroll.contentView().bounds().origin;
        out::put(t, "clip_origin_xy", out::floats(&[o.x, o.y]));
    }
    out::put(t, "firstResponder_class", first_responder(&ui.window));
}

fn list_reset(pass: &Pass<'_>, ui: &Ui, table: &NSTableView) {
    table.scrollRowToVisible(0);
    table.selectRowIndexes_byExtendingSelection(&NSIndexSet::indexSetWithIndex(0), false);
    let _ = ui.window.makeFirstResponder(Some(table));
    pass.settle(&ui.window, EVENT_STEPS);
}

/// The centre of `row` of `table` in Quartz points.
fn row_point(pass: &Pass<'_>, table: &NSTableView, row: isize) -> NSPoint {
    let r = table.rectOfRow(row);
    quartz_in(
        pass,
        table,
        NSPoint::new(r.origin.x + 20.0, r.origin.y + r.size.height / 2.0),
    )
}

/// Arrows, ⌘A, type-select, a shift- and a ⌘-click, and a click on the
/// row half hidden at the bottom, the clip view polled after it.
fn list_table(pass: &Pass<'_>, ui: &Ui, table: &NSTableView) -> Table {
    let mut t = Table::new();
    let none = CGEventFlags(0);
    out::put(&mut t, "rowHeight", out::float(table.rowHeight()));
    for (name, code, f) in [
        ("down", KEY_DOWN, none),
        ("up_after_down", KEY_UP, none),
        ("cmd_a", KEY_A, CGEventFlags::MaskCommand),
        ("end", KEY_END, none),
    ] {
        let mut row = Table::new();
        list_reset(pass, ui, table);
        if name == "up_after_down" {
            let _ = key(pass, ui, KEY_DOWN, none);
            let _ = key(pass, ui, KEY_DOWN, none);
        }
        out::put(&mut row, "made", out::boolean(key(pass, ui, code, f)));
        list_state(ui, table, &mut row);
        out::put_table(&mut t, name, row);
    }
    let mut ts = Table::new();
    list_reset(pass, ui, table);
    out::put(&mut ts, "b_made", out::boolean(key(pass, ui, KEY_B, none)));
    let mut after_b = Table::new();
    list_state(ui, table, &mut after_b);
    out::put_table(&mut ts, "after_b", after_b);
    std::thread::sleep(TYPE_GAP);
    out::put(&mut ts, "e_made", out::boolean(key(pass, ui, KEY_E, none)));
    list_state(ui, table, &mut ts);
    out::put_table(&mut t, "type_select_b_then_e", ts);

    if let Some(reason) = pass.posts_error(&ui.window, &[row_point(pass, table, 1)], false) {
        out::put(&mut t, "clicks", out::unavailable(reason));
        return t;
    }
    for (name, target, f) in [
        ("shift_click_row_4", 4, CGEventFlags::MaskShift),
        ("cmd_click_row_3", 3, CGEventFlags::MaskCommand),
    ] {
        let mut row = Table::new();
        list_reset(pass, ui, table);
        let _ = click(pass, ui, row_point(pass, table, 1), none);
        std::thread::sleep(click_rest());
        out::put(
            &mut row,
            "made",
            out::boolean(click(pass, ui, row_point(pass, table, target), f)),
        );
        list_state(ui, table, &mut row);
        out::put_table(&mut t, name, row);
        std::thread::sleep(click_rest());
    }

    let mut half = Table::new();
    list_reset(pass, ui, table);
    // Run D: the list scrolled down by half a row first (run C: the rows
    // filled the visible rectangle exactly, so none lay across its bottom).
    if let Some(scroll) = table.enclosingScrollView() {
        let clip = scroll.contentView();
        let half_row = table.rectOfRow(0).size.height / 2.0;
        clip.scrollToPoint(NSPoint::new(clip.bounds().origin.x, half_row));
        scroll.reflectScrolledClipView(&clip);
        pass.settle(&ui.window, EVENT_STEPS);
        out::put(
            &mut half,
            "scrolled_clip_origin_y",
            out::float(clip.bounds().origin.y),
        );
    }
    let visible = table.visibleRect();
    out::put(&mut half, "visibleRect_xywh", rect(visible));
    let bottom = visible.origin.y + visible.size.height;
    let hidden = (0..table.numberOfRows()).find(|r| {
        let f = table.rectOfRow(*r);
        f.origin.y < bottom && f.origin.y + f.size.height > bottom
    });
    match hidden {
        Some(r) => {
            let f = table.rectOfRow(r);
            out::put(&mut half, "row", out::int_isize(r));
            out::put(&mut half, "row_rect_xywh", rect(f));
            let at = quartz_in(
                pass,
                table,
                NSPoint::new(f.origin.x + 20.0, (f.origin.y + bottom) / 2.0),
            );
            out::put(&mut half, "click_quartz_xy", out::floats(&[at.x, at.y]));
            let start = Instant::now();
            out::put(&mut half, "made", out::boolean(click(pass, ui, at, none)));
            let mut samples = Vec::new();
            let mut last = None;
            while start.elapsed() < SCROLL_WATCH {
                pump_for(pass.app, SCROLL_POLL);
                if let Some(scroll) = table.enclosingScrollView() {
                    let y = scroll.contentView().bounds().origin.y;
                    if last != Some(y) {
                        samples.push(out::array(vec![
                            out::float(start.elapsed().as_secs_f64() * 1000.0),
                            out::float(y),
                        ]));
                        last = Some(y);
                    }
                }
            }
            out::put(&mut half, "clip_origin_y_changes", out::array(samples));
            list_state(ui, table, &mut half);
        }
        None => out::put(
            &mut half,
            "row",
            out::unavailable("no row lies across the visible rectangle's bottom edge"),
        ),
    }
    out::put_table(&mut t, "click_half_hidden_row", half);
    let _ = ui.window.makeFirstResponder(None);
    table.selectRowIndexes_byExtendingSelection(&NSIndexSet::new(), false);
    t
}

/// Pump the run loop for `span` in 5 ms steps.
fn pump_for(app: &NSApplication, span: Duration) {
    pump_with(app, span, |_| {});
}

/// Pump the run loop for `span` in 5 ms steps, `note` given each event the
/// application takes out of its queue before it is sent.
fn pump_with(app: &NSApplication, span: Duration, mut note: impl FnMut(&NSEvent)) {
    let start = Instant::now();
    let mode = ffi::default_run_loop_mode();
    while start.elapsed() < span {
        let until = NSDate::dateWithTimeIntervalSinceNow(0.005);
        while let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
            NSEventMask::Any,
            Some(&until),
            mode,
            true,
        ) {
            note(&event);
            app.sendEvent(&event);
        }
        app.updateWindows();
    }
}

/// Down, Right (expand), Down, Left (to the parent), Left (collapse) on the
/// outline view, its selected row and row count after each.
fn outline_table(pass: &Pass<'_>, ui: &Ui) -> Table {
    let mut t = Table::new();
    let outline = &ui.outline;
    outline.selectRowIndexes_byExtendingSelection(&NSIndexSet::indexSetWithIndex(0), false);
    let _ = ui.window.makeFirstResponder(Some(outline));
    pass.settle(&ui.window, EVENT_STEPS);
    let mut steps = Vec::new();
    for (name, code) in [
        ("down", KEY_DOWN),
        ("up", KEY_UP),
        ("right", KEY_RIGHT),
        ("down_into_child", KEY_DOWN),
        ("left_to_parent", KEY_LEFT),
        ("left_collapse", KEY_LEFT),
    ] {
        let mut row = Table::new();
        out::put(&mut row, "key", out::text(name));
        out::put(
            &mut row,
            "made",
            out::boolean(key(pass, ui, code, CGEventFlags(0))),
        );
        out::put(
            &mut row,
            "selectedRow",
            out::int_isize(outline.selectedRow()),
        );
        out::put(
            &mut row,
            "numberOfRows",
            out::int_isize(outline.numberOfRows()),
        );
        steps.push(Value::Table(row));
    }
    out::put(&mut t, "steps", out::array(steps));
    let _ = ui.window.makeFirstResponder(None);
    t
}

/// The count of the probe's on-screen windows but the one numbered `own`,
/// or why the window list could not be read.
fn other_windows_of(own: Option<i64>) -> Result<usize, String> {
    let pid = i64::from(std::process::id());
    ffi::on_screen_windows().map(|rows| {
        rows.iter()
            .filter(|r| r.owner_pid == Some(pid) && r.number != own)
            .count()
    })
}

/// The probe's on-screen windows but the pass's own.
fn other_windows(ui: &Ui) -> Result<usize, String> {
    other_windows_of(i64::try_from(ui.window.windowNumber()).ok())
}

fn count_value(n: Result<usize, String>) -> Value {
    n.map_or_else(out::unavailable, |n| {
        out::int(i64::try_from(n).unwrap_or(i64::MAX))
    })
}

/// A watchdog thread: where `done` is not set within `WATCHDOG`, Escape
/// posted to the probe's process.
fn watchdog(done: &Arc<AtomicBool>) -> std::thread::JoinHandle<bool> {
    let done = Arc::clone(done);
    std::thread::spawn(move || {
        let start = Instant::now();
        while start.elapsed() < WATCHDOG {
            if done.load(Ordering::Acquire) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let Ok(pid) = i32::try_from(std::process::id()) else {
            return false;
        };
        for down in [true, false] {
            if let Some(e) = CGEvent::new_keyboard_event(None, KEY_ESCAPE, down) {
                CGEvent::post_to_pid(pid, Some(&e));
            }
        }
        true
    })
}

/// Post a key with `control` first responder, watch for a list or menu
/// window of the probe for `OPEN_WATCH` (a common-modes timer, which fires
/// in a menu's tracking too, posts Escape once one shows), then read.
fn open_key(
    pass: &Pass<'_>,
    ui: &Ui,
    control: &NSControl,
    code: u16,
    f: CGEventFlags,
    read: &dyn Fn(&mut Table),
) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "made_first_responder",
        out::boolean(ui.window.makeFirstResponder(Some(control))),
    );
    pass.settle(&ui.window, EVENT_STEPS);
    out::put(&mut t, "firstResponder_class", first_responder(&ui.window));
    let before = match other_windows(ui) {
        Ok(n) => n,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let opened: Rc<Cell<Option<Duration>>> = Rc::new(Cell::new(None));
    let list_error: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let start = Instant::now();
    let timer = {
        let opened = Rc::clone(&opened);
        let list_error = Rc::clone(&list_error);
        let own = i64::try_from(ui.window.windowNumber()).ok();
        ffi::common_modes_timer(pass.mtm, 0.005, move || {
            if opened.get().is_some() {
                return;
            }
            match other_windows_of(own) {
                Ok(now) if now > before => {
                    opened.set(Some(start.elapsed()));
                    let _ = shots::post_key(KEY_ESCAPE, CGEventFlags(0));
                }
                Ok(_) => {}
                Err(reason) => {
                    if let Ok(mut e) = list_error.try_borrow_mut() {
                        e.get_or_insert(reason);
                    }
                }
            }
        })
    };
    let done = Arc::new(AtomicBool::new(false));
    let dog = watchdog(&done);
    out::put(&mut t, "made", out::boolean(shots::post_key(code, f)));
    pump_for(pass.app, OPEN_WATCH);
    done.store(true, Ordering::Release);
    timer.invalidate();
    out::put(
        &mut t,
        "list_window_opened_after_ms",
        opened.get().map_or_else(
            || {
                out::text(format!(
                    "no new window within {} ms",
                    OPEN_WATCH.as_millis()
                ))
            },
            |d| out::float(d.as_secs_f64() * 1000.0),
        ),
    );
    if let Some(reason) = list_error.borrow().clone() {
        out::put(&mut t, "window_list_error", out::unavailable(reason));
    }
    out::put(
        &mut t,
        "watchdog_posted_escape",
        out::boolean(dog.join().unwrap_or(false)),
    );
    read(&mut t);
    let _ = ui.window.makeFirstResponder(None);
    pass.settle(&ui.window, EVENT_STEPS);
    t
}

/// Space, Down, ⌥Down and typing on the focused pop-up and combo box.
fn opening_table(pass: &Pass<'_>, ui: &Ui) -> Table {
    let mut t = Table::new();
    let none = CGEventFlags(0);
    let opt = CGEventFlags::MaskAlternate;
    let popup: &NSControl = &ui.popup;
    let combo: &NSControl = &ui.combo;
    let popup_read = |r: &mut Table| {
        out::put(
            r,
            "indexOfSelectedItem",
            out::int_isize(ui.popup.indexOfSelectedItem()),
        );
    };
    let combo_read = |r: &mut Table| {
        out::put(
            r,
            "stringValue",
            out::text(ui.combo.stringValue().to_string()),
        );
        out::put(
            r,
            "indexOfSelectedItem",
            out::int_isize(ui.combo.indexOfSelectedItem()),
        );
    };
    for (name, code, f) in [
        ("space", KEY_SPACE, none),
        ("down", KEY_DOWN, none),
        ("opt_down", KEY_DOWN, opt),
        ("type_i", KEY_I, none),
        ("type_t", KEY_T, none),
    ] {
        ui.popup.selectItemAtIndex(0);
        out::put_table(
            &mut t,
            &format!("popup_{name}"),
            open_key(pass, ui, popup, code, f, &popup_read),
        );
        ui.combo.setStringValue(&ns("Item 1"));
        out::put_table(
            &mut t,
            &format!("combo_{name}"),
            open_key(pass, ui, combo, code, f, &combo_read),
        );
    }
    t
}

/// Presses held 0.1, 1, 3 and 10 s on the push button and the check box,
/// released inside: the actions each sent.
fn long_press_table(pass: &Pass<'_>, ui: &Ui) -> Table {
    let mut t = Table::new();
    let cases: [(&str, &NSButton, &ffi::ActionCounter); 2] = [
        ("push", &ui.push, &ui.push_count),
        ("checkbox", &ui.check, &ui.check_count),
    ];
    for (name, button, counter) in cases {
        let at = centre(pass, button);
        if let Some(reason) = pass.posts_error(&ui.window, &[at], false) {
            out::put(&mut t, name, out::unavailable(reason));
            continue;
        }
        let mut per = Table::new();
        for hold in HOLDS_MS {
            let mut row = Table::new();
            counter.ivars().actions.set(0);
            button.setState(state_value(false));
            pass.settle(&ui.window, EVENT_STEPS);
            let down = post_mouse(
                CGEventType::LeftMouseDown,
                at,
                CGMouseButton::Left,
                CGEventFlags(0),
            );
            let release = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(hold));
                post_mouse(
                    CGEventType::LeftMouseUp,
                    at,
                    CGMouseButton::Left,
                    CGEventFlags(0),
                )
            });
            while !release.is_finished() {
                pump_for(pass.app, Duration::from_millis(5));
            }
            pump_for(pass.app, Duration::from_millis(200));
            let up = release.join().unwrap_or(false);
            out::put(&mut row, "made", out::boolean(down && up));
            out::put(
                &mut row,
                "actions",
                out::int(i64::from(counter.ivars().actions.get())),
            );
            out::put(&mut row, "state_after", out::int_isize(button.state()));
            out::put_table(&mut per, &format!("{hold}_ms"), row);
        }
        out::put_table(&mut t, name, per);
    }
    ui.check.setState(state_value(false));
    t
}

/// A right-click on the list's second row (its context menu), then, 600 ms
/// later from a second thread, a left press on the push button outside the
/// menu; Escape 1.5 s after that where a window is still open.
fn context_menu_table(pass: &Pass<'_>, ui: &Ui) -> Table {
    let mut t = Table::new();
    let on_row = row_point(pass, &ui.list, 1);
    let on_push = centre(pass, &ui.push);
    if let Some(reason) = pass.posts_error(&ui.window, &[on_row, on_push], false) {
        out::put(&mut t, "error", out::unavailable(reason));
        return t;
    }
    ui.push_count.ivars().actions.set(0);
    type Seen = (usize, Option<Duration>, Option<String>);
    let seen: Rc<RefCell<Seen>> = Rc::new(RefCell::new((0, None, None)));
    let start = Instant::now();
    let timer = {
        let seen = Rc::clone(&seen);
        let own = i64::try_from(ui.window.windowNumber()).ok();
        ffi::common_modes_timer(pass.mtm, 0.005, move || {
            let listed = other_windows_of(own);
            if let Ok(mut s) = seen.try_borrow_mut() {
                match listed {
                    Ok(n) => {
                        if n > s.0 {
                            s.0 = n;
                        }
                        if n > 0 && s.1.is_none() {
                            s.1 = Some(start.elapsed());
                        }
                    }
                    Err(reason) => {
                        s.2.get_or_insert(reason);
                    }
                }
            }
        })
    };
    let mut made = post_mouse(
        CGEventType::RightMouseDown,
        on_row,
        CGMouseButton::Right,
        CGEventFlags(0),
    );
    made &= post_mouse(
        CGEventType::RightMouseUp,
        on_row,
        CGMouseButton::Right,
        CGEventFlags(0),
    );
    let presses = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(600));
        let mut made = post_mouse(
            CGEventType::LeftMouseDown,
            on_push,
            CGMouseButton::Left,
            CGEventFlags(0),
        );
        std::thread::sleep(Duration::from_millis(60));
        made &= post_mouse(
            CGEventType::LeftMouseUp,
            on_push,
            CGMouseButton::Left,
            CGEventFlags(0),
        );
        std::thread::sleep(Duration::from_millis(1500));
        let _ = shots::post_key(KEY_ESCAPE, CGEventFlags(0));
        made
    });
    while !presses.is_finished() {
        pump_for(pass.app, Duration::from_millis(5));
    }
    pump_for(pass.app, Duration::from_millis(500));
    timer.invalidate();
    out::put(
        &mut t,
        "made",
        out::boolean(made && presses.join().unwrap_or(false)),
    );
    let (most, first, list_error) = seen.borrow().clone();
    if let Some(reason) = list_error {
        out::put(&mut t, "window_list_error", out::unavailable(reason));
    }
    out::put(&mut t, "most_other_windows", count_value(Ok(most)));
    out::put(
        &mut t,
        "menu_window_after_ms",
        first.map_or_else(
            || out::text("no other window of the probe was listed"),
            |d| out::float(d.as_secs_f64() * 1000.0),
        ),
    );
    out::put(
        &mut t,
        "push_actions",
        out::int(i64::from(ui.push_count.ivars().actions.get())),
    );
    out::put(
        &mut t,
        "other_windows_after",
        count_value(other_windows(ui)),
    );
    t
}

/// Pump the run loop for `span`, noting each scroll-wheel event's deltas.
fn pump_scrolls(app: &NSApplication, span: Duration) -> Vec<Value> {
    let start = Instant::now();
    let mode = ffi::default_run_loop_mode();
    let mut seen = Vec::new();
    while start.elapsed() < span {
        let until = NSDate::dateWithTimeIntervalSinceNow(0.005);
        while let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
            NSEventMask::Any,
            Some(&until),
            mode,
            true,
        ) {
            if event.r#type() == NSEventType::ScrollWheel {
                let mut e = Table::new();
                out::put(
                    &mut e,
                    "scrollingDeltaY",
                    out::float(event.scrollingDeltaY()),
                );
                out::put(&mut e, "deltaY", out::float(event.deltaY()));
                out::put(
                    &mut e,
                    "hasPreciseScrollingDeltas",
                    out::boolean(event.hasPreciseScrollingDeltas()),
                );
                seen.push(Value::Table(e));
            }
            app.sendEvent(&event);
        }
        app.updateWindows();
    }
    seen
}

fn clip_y(scroll: &NSScrollView) -> f64 {
    scroll.contentView().bounds().origin.y
}

/// One line of the wheel, `lines` of `wheel1`, posted at `at`; the events
/// AppKit dispatched and each scroll view's clip origin before and after.
fn wheel_at(pass: &Pass<'_>, at: NSPoint, lines: i32, views: &[(&str, &NSScrollView)]) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "wheel1", out::int(i64::from(lines)));
    out::put(&mut t, "at_quartz_xy", out::floats(&[at.x, at.y]));
    for (name, v) in views {
        out::put(
            &mut t,
            &format!("{name}_clip_y_before"),
            out::float(clip_y(v)),
        );
    }
    let _ = shots::post_mouse(CGEventType::MouseMoved, at, CGMouseButton::Left, 1);
    let _ = objc2_core_graphics::CGWarpMouseCursorPosition(at);
    pump_for(pass.app, Duration::from_millis(100));
    let event = CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Line, 1, lines, 0, 0);
    match event {
        Some(e) => {
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&e));
            out::put(
                &mut t,
                "events",
                out::array(pump_scrolls(pass.app, Duration::from_millis(500))),
            );
        }
        None => out::put(
            &mut t,
            "error",
            out::unavailable("the scroll-wheel CGEvent is NULL"),
        ),
    }
    for (name, v) in views {
        out::put(
            &mut t,
            &format!("{name}_clip_y_after"),
            out::float(clip_y(v)),
        );
    }
    t
}

/// A line of the wheel over the list, and at both ends of the inner scroll
/// view in each direction.
fn wheel_table(pass: &Pass<'_>, ui: &Ui) -> Table {
    let mut t = Table::new();
    let Some(list_scroll) = ui.list.enclosingScrollView() else {
        out::put(
            &mut t,
            "error",
            out::unavailable("the list is in no scroll view"),
        );
        return t;
    };
    let over_list = centre(pass, &list_scroll);
    let over_inner = centre(pass, &ui.inner);
    if let Some(reason) = pass.posts_error(&ui.window, &[over_list, over_inner], false) {
        out::put(&mut t, "error", out::unavailable(reason));
        return t;
    }
    for (name, lines) in [("list_down", -1), ("list_up", 1)] {
        ui.list.scrollRowToVisible(10);
        pass.settle(&ui.window, EVENT_STEPS);
        out::put_table(
            &mut t,
            name,
            wheel_at(pass, over_list, lines, &[("list", &list_scroll)]),
        );
    }
    let views: [(&str, &NSScrollView); 2] = [("inner", &ui.inner), ("outer", &ui.outer)];
    let inner_max = (INNER_DOCUMENT.height - INNER_FRAME.size.height).max(0.0);
    let outer_middle = ((OUTER_DOCUMENT.height - OUTER_FRAME.size.height) / 2.0).max(0.0);
    for (end, y) in [("inner_at_y_0", 0.0), ("inner_at_y_max", inner_max)] {
        for (dir, lines) in [("wheel_minus", -1), ("wheel_plus", 1)] {
            let clip = ui.outer.contentView();
            clip.scrollToPoint(NSPoint::new(0.0, outer_middle));
            ui.outer.reflectScrolledClipView(&clip);
            let inner_clip = ui.inner.contentView();
            inner_clip.scrollToPoint(NSPoint::new(0.0, y));
            ui.inner.reflectScrolledClipView(&inner_clip);
            pass.settle(&ui.window, EVENT_STEPS);
            let at = centre(pass, &ui.inner);
            out::put_table(
                &mut t,
                &format!("{end}_{dir}"),
                wheel_at(pass, at, lines, &views),
            );
        }
    }
    let _ = pass.park(&ui.window, Parking::Events);
    t
}

/// Right, ⌥Right and Page Up on the focused slider, from 50 each time.
fn slider_table(pass: &Pass<'_>, ui: &Ui) -> Table {
    let mut t = Table::new();
    out::put(
        &mut t,
        "altIncrementValue",
        out::float(ui.slider.altIncrementValue()),
    );
    out::put(
        &mut t,
        "acceptsFirstResponder",
        out::boolean(ui.slider.acceptsFirstResponder()),
    );
    for (name, code, f) in [
        ("right", KEY_RIGHT, CGEventFlags(0)),
        ("opt_right", KEY_RIGHT, CGEventFlags::MaskAlternate),
        ("page_up", KEY_PAGE_UP, CGEventFlags(0)),
    ] {
        let mut row = Table::new();
        ui.slider.setDoubleValue(50.0);
        out::put(
            &mut row,
            "made_first_responder",
            out::boolean(ui.window.makeFirstResponder(Some(&ui.slider))),
        );
        pass.settle(&ui.window, EVENT_STEPS);
        out::put(&mut row, "made", out::boolean(key(pass, ui, code, f)));
        out::put(&mut row, "doubleValue", out::float(ui.slider.doubleValue()));
        out::put(
            &mut row,
            "firstResponder_class",
            first_responder(&ui.window),
        );
        out::put_table(&mut t, name, row);
    }
    // Run D: the same keys on the slider set to 0 to 1000, from 10 (run C's
    // Page Up from 50 of 100 reached the maximum, so its step was not read),
    // and Page Down from 500.
    ui.slider.setMaxValue(1000.0);
    let mut wide = Table::new();
    for (name, code, f, from) in [
        ("right", KEY_RIGHT, CGEventFlags(0), 10.0),
        ("opt_right", KEY_RIGHT, CGEventFlags::MaskAlternate, 10.0),
        ("page_up", KEY_PAGE_UP, CGEventFlags(0), 10.0),
        ("page_down", KEY_PAGE_DOWN, CGEventFlags(0), 500.0),
    ] {
        let mut row = Table::new();
        ui.slider.setDoubleValue(from);
        out::put(&mut row, "from", out::float(from));
        out::put(
            &mut row,
            "made_first_responder",
            out::boolean(ui.window.makeFirstResponder(Some(&ui.slider))),
        );
        pass.settle(&ui.window, EVENT_STEPS);
        out::put(&mut row, "made", out::boolean(key(pass, ui, code, f)));
        out::put(&mut row, "doubleValue", out::float(ui.slider.doubleValue()));
        out::put_table(&mut wide, name, row);
    }
    out::put_table(&mut t, "range_0_to_1000", wide);
    ui.slider.setMaxValue(100.0);
    ui.slider.setDoubleValue(50.0);
    let _ = ui.window.makeFirstResponder(None);
    t
}

/// Pump the run loop for `span`, noting each left mouse-down's click count.
fn pump_clicks(app: &NSApplication, span: Duration) -> Vec<Value> {
    let start = Instant::now();
    let mode = ffi::default_run_loop_mode();
    let mut counts = Vec::new();
    while start.elapsed() < span {
        let until = NSDate::dateWithTimeIntervalSinceNow(0.005);
        while let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
            NSEventMask::Any,
            Some(&until),
            mode,
            true,
        ) {
            if event.r#type() == NSEventType::LeftMouseDown {
                counts.push(out::int_isize(event.clickCount()));
            }
            app.sendEvent(&event);
        }
        app.updateWindows();
    }
    counts
}

/// Two clicks `CLICK_GAP_MS` apart, the second `CLICK_DISTANCES` along x
/// from the first, at the empty point.
fn double_click_table(pass: &Pass<'_>, ui: &Ui) -> Table {
    let mut t = Table::new();
    let p0 = quartz_in(pass, &ui.content, EMPTY_POINT);
    out::put(&mut t, "first_click_quartz_xy", out::floats(&[p0.x, p0.y]));
    let rest = click_rest();
    for d in CLICK_DISTANCES {
        let mut row = Table::new();
        let p1 = NSPoint::new(p0.x + d, p0.y);
        if let Some(reason) = pass.posts_error(&ui.window, &[p0, p1], false) {
            out::put(&mut row, "error", out::unavailable(reason));
            out::put_table(&mut t, &format!("{d} pt"), row);
            continue;
        }
        let hold = Duration::from_millis(CLICK_HOLD_MS);
        let gap = Duration::from_millis(CLICK_GAP_MS.saturating_sub(CLICK_HOLD_MS));
        let none = CGEventFlags(0);
        let mut made = post_mouse(CGEventType::LeftMouseDown, p0, CGMouseButton::Left, none);
        std::thread::sleep(hold);
        made &= post_mouse(CGEventType::LeftMouseUp, p0, CGMouseButton::Left, none);
        std::thread::sleep(gap);
        made &= post_mouse(CGEventType::LeftMouseDown, p1, CGMouseButton::Left, none);
        std::thread::sleep(hold);
        made &= post_mouse(CGEventType::LeftMouseUp, p1, CGMouseButton::Left, none);
        out::put(&mut row, "made", out::boolean(made));
        out::put(
            &mut row,
            "mouseDown_clickCounts",
            out::array(pump_clicks(pass.app, rest)),
        );
        out::put_table(&mut t, &format!("{d} pt"), row);
    }
    t
}

fn method_text() -> String {
    format!(
        "a titled window (empty title, content {} from {}) made key, the application active, the cursor parked; every event a CGEvent posted at the HID event tap, each followed by {EVENT_STEPS} pump steps, and read right after; views (content view, bottom-left origin): a bezeled editable NSTextField {} \"{FIELD_TEXT}\"; +[NSTextView scrollableTextView] {} \"The quick brown fox\\njumps over the lazy dog\"; view-based tables of {} rows (labels, set as their cell view's text field; multiple selection) in scroll views {} (default style: list) and {} (source list: sidebar); an NSOutlineView {} (Parent holding Child 1 and Child 2, then Item; collapsed); an NSPopUpButton (Item 1 to Item 3) from {}; an NSComboBox {} (Item 1 to Item 8); a push button \"Button\" from {} and a check box \"Check\" from {}, each with an action that counts; an NSSlider {} 0 to 100 at 50; an NSScrollView {} over a {}-pt-high document holding an NSScrollView {} over a {}-pt-high document; the list's context menu (setMenu:) of two items. text_field and text_area: per key (home, end, ⌘ and ⌥ with the arrows, ⇧ with each, ⌘A, Up, Down) the text set back, made first responder, the caret at {CARET_AT}, the key posted, the selectedRange (the field editor's), the text and the first responder read; escape_after_typing: x typed then Escape. list and sidebar: Down, Up after two Downs, ⌘A and End from row 0 selected; b then e {} ms later (type-select); a click on row 1 then a shift-click on row 4 and a ⌘-click on row 3, each after a rest of doubleClickInterval and 300 ms (at most {} s); a click on the row lying across the visible rectangle's bottom, the clip view's origin polled every {} ms for {} ms. outline: Down, Up, Right, Down, Left, Left from row 0, selectedRow and numberOfRows after each. popup_and_combo: with each made first responder, Space, Down, ⌥Down, i and t posted, the probe's other windows polled every 5 ms by a common-modes timer for {} ms, Escape posted once a new one is listed (list_window_opened_after_ms), the selection read. long_press: per hold in {HOLDS_MS:?} ms a mouse-down at the control's centre, the mouse-up from a second thread after the hold, the actions counted. context_menu: a right-click on the list's row 1, 600 ms later a left press (60 ms) on the push button, 1.5 s later Escape; the most other windows listed, the push button's actions. wheel: one scroll-wheel event of one line (kCGScrollEventUnitLine, wheel1 -1 and 1) with the cursor over the list (row 10 scrolled to first), and over the inner scroll view at its clip's y 0 and its maximum, the outer's in the middle: each dispatched NSEvent's scrollingDeltaY, deltaY and hasPreciseScrollingDeltas, each clip's origin before and after. slider_keys: from 50, Right, ⌥Right and Page Up with the slider first responder; altIncrementValue. double_click: two clicks (held {CLICK_HOLD_MS} ms) {CLICK_GAP_MS} ms apart at {} in the content view and {CLICK_DISTANCES:?} pt to its right, the mouse-downs' clickCount. menu_keys: the menus pass's menu keys script (its own method). Run D: before the click on the row across the visible rectangle's bottom, the clip view scrolled (scrollToPoint:, reflectScrolledClipView:) down by half of row 0's height (scrolled_clip_origin_y); slider_keys.range_0_to_1000: the slider's maximum set to 1000, Right, ⌥Right and Page Up from 10 and Page Down (virtual key 0x79) from 500, the slider first responder, doubleValue after each; the maximum set back to 100",
        rect_text(NSRect::new(NSPoint::new(0.0, 0.0), WINDOW_FRAME.size)),
        point_text(WINDOW_FRAME.origin),
        rect_text(FIELD_FRAME),
        rect_text(AREA_FRAME),
        ROWS.len(),
        rect_text(LIST_FRAME),
        rect_text(SIDEBAR_FRAME),
        rect_text(OUTLINE_FRAME),
        point_text(POPUP_ORIGIN),
        rect_text(COMBO_FRAME),
        point_text(PUSH_ORIGIN),
        point_text(CHECK_ORIGIN),
        rect_text(SLIDER_FRAME),
        rect_text(OUTER_FRAME),
        OUTER_DOCUMENT.height,
        rect_text(INNER_FRAME),
        INNER_DOCUMENT.height,
        TYPE_GAP.as_millis(),
        CLICK_REST_CAP.as_secs(),
        SCROLL_POLL.as_millis(),
        SCROLL_WATCH.as_millis(),
        OPEN_WATCH.as_millis(),
        point_text(EMPTY_POINT),
    )
}
