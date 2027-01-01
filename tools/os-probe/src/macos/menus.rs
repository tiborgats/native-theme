//! The menus pass (`--menus`): `NSMenu`s popped up over a window of the
//! probe with `popUpMenuPositioningItem:atLocation:inView:`, and a pop-up
//! button's and a combo box's lists opened by a posted click, each captured
//! while it tracks. A timer in the run loop's common modes (it fires in the
//! menu's event-tracking mode) runs each session's script: it waits for the
//! menu's window, scans the menu's rows with posted mouse-moved events
//! (which item each point highlights: the row heights and the separator's
//! room), moves onto a row or presses Down until a row is highlighted, times
//! a submenu's opening, captures the menu over a black and a white backdrop
//! ([`super::shots::pair`]) and on its own (`screencapture -l`, its shadow
//! kept), clicks an item and samples the highlight's flash, and cancels the
//! tracking; after the session the probe's windows are polled every 5 ms
//! until the menu's are gone (the exit fade).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, NSObjectProtocol};
use objc2::{AnyThread, ClassType, MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{
    NSAppearanceCustomization, NSComboBox, NSControlStateValueMixed, NSControlStateValueOff,
    NSControlStateValueOn, NSEventModifierFlags, NSImage, NSMenu, NSMenuItem, NSMenuItemBadge,
    NSPopUpButton, NSView, NSWindow, NSWorkspace,
};
use objc2_core_graphics::{CGEventFlags, CGEventType, CGMouseButton};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use toml::{Table, Value};

use super::shots::{self, Backdrop, Paint, PairAt, Session};
use super::{SETTLE_STEPS, ffi, ns, point_text, rect, rect_text};
use crate::out;

/// The probe's window: its content frame on the screen.
const WINDOW_FRAME: NSRect = NSRect::new(NSPoint::new(60.0, 300.0), NSSize::new(420.0, 380.0));

/// Where each menu's top left is put, in the content view (bottom-left
/// origin).
const POP_AT: NSPoint = NSPoint::new(20.0, 360.0);

/// Where the cursor waits while a menu is at rest, in the content view:
/// right of and below every menu.
const PARK_AT: NSPoint = NSPoint::new(400.0, 20.0);

/// The pop-up button's and the combo box's frames in the content view.
const POPUP_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 120.0), NSSize::new(160.0, 24.0));
/// Run D: the combo box 140 pt higher than run C's (y 60), so its list and
/// the region its pair is taken of (the list's frame grown by
/// `shots::SHADOW_MARGIN`) lie inside the window's content, which is painted
/// black and white under the list (a backdrop ordered below the list's
/// window went below the window too: run C read the window's own colour).
const COMBO_FRAME: NSRect = NSRect::new(NSPoint::new(220.0, 200.0), NSSize::new(160.0, 24.0));

/// The timer's step, and the longest a session's script may run.
const TICK: f64 = 0.005;
const SCRIPT_LIMIT: Duration = Duration::from_secs(60);

/// How long after `SCRIPT_LIMIT` the watchdog posts Escape.
const WATCHDOG_MARGIN: Duration = Duration::from_secs(10);

/// How long after a posted event the script waits before it reads what the
/// event did, and how long it waits on a hovered row before a capture.
const EVENT_WAIT: Duration = Duration::from_millis(40);
const HOVER_WAIT: Duration = Duration::from_millis(400);

/// The scan's step down a menu, in points.
const SCAN_STEP: f64 = 1.0;

/// How long the probe polls for a menu's window to show, a submenu to open
/// and the menus to be gone after the tracking ends.
const SHOW_LIMIT: Duration = Duration::from_secs(5);
const CLOSE_LIMIT: Duration = Duration::from_millis(1500);

/// How long the highlight is sampled after a click's mouse-up.
const FLASH_LIMIT: Duration = Duration::from_millis(1000);

/// Run C's watching thread: how long it reads and how long it sleeps
/// between two readings.
const WATCH_LIMIT: Duration = Duration::from_millis(1500);
const WATCH_STEP: Duration = Duration::from_millis(2);

/// The most Down presses `Step::KeyTo` posts.
const KEY_TRIES: u32 = 8;

/// The floating window level (`NSFloatingWindowLevel`, NSWindow.h's
/// kCGFloatingWindowLevel): the backdrop above the probe's own windows and
/// below a menu.
const FLOATING_LEVEL: isize = 3;

/// Virtual key codes (HIToolbox's Events.h).
const KEY_DOWN_ARROW: u16 = 0x7D;
const KEY_ESCAPE: u16 = 0x35;

/// The row the hover and key states highlight: item 2.
const ROW_2: usize = 1;

/// The pixels a point `Step::Render` draws at, with the files' suffixes.
const RENDER_SCALES: [(&str, f64); 2] = [("1x", 1.0), ("2x", 2.0)];

/// One step of a session's script.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// Wait until the probe lists at least this many menu windows.
    WaitMenus(usize),
    Pause(Duration),
    /// Capture every menu window: the window list, the menu's reads, a pair
    /// over the backdrops and a `screencapture -l` with the shadow.
    Capture(&'static str),
    /// Draw each in-process menu window's views at `RENDER_SCALES`
    /// (`renders`).
    Render,
    /// Scan the first menu window's rows.
    Scan,
    /// Move onto the scanned row of the item at this index.
    Move(usize),
    /// Move onto the item's row and time the submenu's window.
    TimeSubmenu(usize),
    /// Press Down until the item at this index is highlighted.
    KeyTo(usize),
    /// Post a key down and up.
    Key(u16),
    /// Post a key down and up, then read the highlighted item and the menu
    /// windows' count (`key_reads`).
    KeyRead(u16),
    /// Click the item's row and sample its flash.
    Click(usize),
    /// `cancelTracking` of the menu.
    Cancel,
}

/// A row the scan found: the item index highlighted (-1 for none) from
/// `y0` to `y1` points below the menu window's top.
#[derive(Clone, Copy, Debug)]
struct Row {
    index: isize,
    y0: f64,
    y1: f64,
}

/// What a session's script shares with its timer.
struct Script {
    ctx: Ctx,
    menu: Option<Retained<NSMenu>>,
    steps: Vec<Step>,
    at: usize,
    started: Instant,
    step_started: Instant,
    wait_until: Option<Instant>,
    log: Table,
    main_window: Option<[f64; 4]>,
    rows: Vec<Row>,
    scan_y: Option<f64>,
    key_tries: u32,
    keys: Vec<Value>,
    pending_up: Option<(NSPoint, Instant)>,
    pending_read: Option<(u16, Instant)>,
    key_reads: Vec<Value>,
    flash: Option<(Instant, NSPoint, Vec<Value>, String)>,
    ended_at: Option<Instant>,
    finished: bool,
    /// Run C's watching thread ([`watch`]), started where the tracking ends.
    watcher: Option<std::thread::JoinHandle<Value>>,
}

/// What a script needs that outlives the pass's borrows.
struct Ctx {
    primary_height: f64,
    dir: PathBuf,
    rel: String,
    stem: String,
    backdrop: Rc<Backdrop>,
    /// Run D: the window's content painted black and white, the ground the
    /// combo box's list is captured over.
    paint: Option<Rc<Paint>>,
    exclude: Vec<i64>,
}

/// `[macos.menus]`.
pub(super) fn menus_table(session: &Session<'_>) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(method_text()));
    let mtm = session.mtm;
    let window = match ffi::titled_window(mtm, WINDOW_FRAME) {
        Ok(window) => window,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    window.setTitle(&ns(""));
    let Some(content) = window.contentView() else {
        out::put(&mut t, "error", out::unavailable("no content view"));
        return t;
    };
    let backdrop = match Backdrop::new(mtm) {
        Ok(b) => Rc::new(b),
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    let popup =
        NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(mtm), POPUP_FRAME, false);
    for title in ["Item 1", "Item 2", "Item 3"] {
        popup.addItemWithTitle(&ns(title));
    }
    popup.selectItemAtIndex(1);
    content.addSubview(&popup);
    let combo = NSComboBox::initWithFrame(NSComboBox::alloc(mtm), COMBO_FRAME);
    for i in 1..=8 {
        ffi::combo_add_item(&combo, &ns(&format!("Item {i}")));
    }
    combo.setStringValue(&ns("Item 1"));
    content.addSubview(&combo);
    let paint = match Paint::new(mtm, &window) {
        Ok(p) => Rc::new(p),
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    session.present(&window, &mut t);
    session.settle(&window, SETTLE_STEPS);
    out::put(&mut t, "window_frame_xywh", rect(window.frame()));
    out::put(
        &mut t,
        "popup_screen_xywh",
        rect(shots::screen_frame(&popup)),
    );
    out::put(
        &mut t,
        "combo_screen_xywh",
        rect(shots::screen_frame(&combo)),
    );
    let mut combo_reads = Table::new();
    out::put(
        &mut combo_reads,
        "numberOfVisibleItems",
        out::int_isize(combo.numberOfVisibleItems()),
    );
    out::put(
        &mut combo_reads,
        "itemHeight",
        out::float(combo.itemHeight()),
    );
    out::put(
        &mut combo_reads,
        "intercellSpacing_wh",
        super::size(combo.intercellSpacing()),
    );
    out::put(
        &mut combo_reads,
        "hasVerticalScroller",
        out::boolean(combo.hasVerticalScroller()),
    );
    out::put_table(&mut t, "combo_box", combo_reads);

    for (key, name, appearance) in shots::appearances() {
        let Some(appearance) = appearance else {
            out::put(
                &mut t,
                key,
                out::unavailable(format!("appearanceNamed({name}) is nil")),
            );
            continue;
        };
        window.setAppearance(Some(&appearance));
        session.settle(&window, SETTLE_STEPS);
        let mut per = Table::new();
        let dir = session.out_dir.join(key);
        for case in CASES {
            let mut c = Table::new();
            let Some(menu) = build_menu(mtm, case) else {
                out::put(
                    &mut c,
                    "error",
                    out::unavailable(
                        "the case needs an API this macOS lacks (respondsToSelector: is NO)",
                    ),
                );
                if case == Case::SectionHeader {
                    section_header_checks(&mut c);
                }
                out::put_table(&mut per, case.name(), c);
                continue;
            };
            if case == Case::SectionHeader {
                section_header_checks(&mut c);
            }
            out::put(&mut c, "setup", out::text(case.setup()));
            out::put_table(&mut c, "menu", menu_reads(&menu));
            for state in case.states() {
                let ctx = Ctx {
                    primary_height: session.primary_height,
                    dir: dir.clone(),
                    rel: key.to_owned(),
                    stem: format!("{}-{}", case.name(), state.name()),
                    backdrop: Rc::clone(&backdrop),
                    paint: None,
                    exclude: numbers(&[window.windowNumber(), backdrop.number()]),
                };
                let mut s = Table::new();
                park(session, &window, &content, &mut s);
                session.header(&mut s, &window);
                let script = Script::new(ctx, Some(menu.clone()), state.steps(case));
                let run = pop_up(session, &menu, &content, script);
                for (k, v) in run {
                    s.insert(k, v);
                }
                out::put_table(&mut c, state.name(), s);
            }
            out::put_table(&mut per, case.name(), c);
        }
        for (name, press) in [("popup_button", true), ("combo_box", false)] {
            let mut s = Table::new();
            park(session, &window, &content, &mut s);
            session.header(&mut s, &window);
            let ctx = Ctx {
                primary_height: session.primary_height,
                dir: dir.clone(),
                rel: key.to_owned(),
                stem: format!("{name}-rest"),
                backdrop: Rc::clone(&backdrop),
                paint: (!press).then(|| Rc::clone(&paint)),
                exclude: numbers(&[window.windowNumber(), backdrop.number()]),
            };
            let run = if press {
                if let Some(menu) = popup.menu() {
                    out::put_table(&mut s, "menu", menu_reads(&menu));
                }
                let at = centre_quartz(session, &popup);
                let steps = vec![
                    Step::WaitMenus(1),
                    Step::Pause(HOVER_WAIT),
                    Step::Capture("open"),
                    Step::Cancel,
                ];
                press_open(
                    session,
                    &window,
                    at,
                    popup.menu(),
                    Script::new(ctx, popup.menu(), steps),
                )
            } else {
                let f = shots::screen_frame(&combo);
                let at = session.quartz(NSPoint::new(
                    f.origin.x + f.size.width - 8.0,
                    f.origin.y + f.size.height / 2.0,
                ));
                out::put(&mut s, "arrow_click_quartz_xy", out::floats(&[at.x, at.y]));
                let steps = vec![
                    Step::WaitMenus(1),
                    Step::Pause(HOVER_WAIT),
                    Step::Capture("open"),
                    Step::Key(KEY_ESCAPE),
                    Step::Pause(HOVER_WAIT),
                ];
                press_open(session, &window, at, None, Script::new(ctx, None, steps))
            };
            for (k, v) in run {
                s.insert(k, v);
            }
            out::put_table(&mut per, name, s);
        }
        out::put_table(&mut t, key, per);
    }
    drop(paint);
    window.setAppearance(None);
    window.orderOut(None);
    window.close();
    t
}

/// The cases: each a menu.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    Three,
    Four,
    Separator,
    Shortcuts,
    States,
    Icon,
    /// Run F: an image that is no symbol (macOS 27 drew no symbol image in
    /// the icon case of run 53051111562).
    FileIcon,
    Submenu,
    Disabled,
    SectionHeader,
    SubtitleBadge,
    Narrow,
}

const CASES: [Case; 12] = [
    Case::Three,
    Case::Four,
    Case::Separator,
    Case::Shortcuts,
    Case::States,
    Case::Icon,
    Case::FileIcon,
    Case::Submenu,
    Case::Disabled,
    Case::SectionHeader,
    Case::SubtitleBadge,
    Case::Narrow,
];

/// The cases whose menu windows' views are read at each capture.
const VIEW_CASES: [Case; 6] = [
    Case::Icon,
    Case::FileIcon,
    Case::Shortcuts,
    Case::Disabled,
    Case::SectionHeader,
    Case::SubtitleBadge,
];

impl Case {
    fn name(self) -> &'static str {
        match self {
            Case::Three => "plain_3",
            Case::Four => "plain_4",
            Case::Separator => "separator",
            Case::Shortcuts => "shortcuts",
            Case::States => "states",
            Case::Icon => "icon",
            Case::FileIcon => "file_icon",
            Case::Submenu => "submenu",
            Case::Disabled => "disabled",
            Case::SectionHeader => "section_header",
            Case::SubtitleBadge => "subtitle_badge",
            Case::Narrow => "narrow",
        }
    }

    fn setup(self) -> &'static str {
        match self {
            Case::Three => "items \"Item 1\" to \"Item 3\"",
            Case::Four => "items \"Item 1\" to \"Item 4\"",
            Case::Separator => {
                "items \"Item 1\", \"Item 2\", separatorItem, \"Item 3\", \"Item 4\""
            }
            Case::Shortcuts => {
                "\"New\" keyEquivalent \"n\" command, \"Save As\" keyEquivalent \"s\" shift and command, \"Info\" keyEquivalent \"i\" option and command"
            }
            Case::States => "\"On\" state on, \"Mixed\" state mixed, \"Off\" state off",
            Case::Icon => {
                "\"Item 1\", \"Star\" with imageWithSystemSymbolName:\"star\" sized 16 x 16 pt (setSize:), \"Item 3\""
            }
            Case::FileIcon => {
                "\"Item 1\", \"Folder\" with NSWorkspace's iconForFile: of /Applications sized 16 x 16 pt (setSize:), \"Item 3\" (run F)"
            }
            Case::Submenu => {
                "\"Item 1\", \"More\" with a submenu of \"Sub 1\" to \"Sub 3\", \"Item 3\""
            }
            Case::Disabled => "\"Item 1\", \"Item 2\" setEnabled: NO, \"Item 3\"",
            Case::SectionHeader => {
                "sectionHeaderWithTitle: \"Section\" (macOS 14), \"Item 1\", \"Item 2\""
            }
            Case::SubtitleBadge => {
                "\"Item 1\", \"Item 2\" with setSubtitle: \"Subtitle\", \"Item 3\" with setBadge: of initWithCount: 3 (macOS 14)"
            }
            Case::Narrow => "one item \"I\" (the menu's least width; run C)",
        }
    }

    fn states(self) -> &'static [State] {
        match self {
            Case::Four => &[State::Rest, State::Hover, State::Key, State::Click],
            Case::Submenu => &[State::Rest, State::Hover, State::Key, State::Submenu],
            Case::Narrow => &[State::Rest],
            _ => &[State::Rest, State::Hover, State::Key],
        }
    }
}

/// A session's state.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Rest,
    Hover,
    Key,
    Submenu,
    Click,
}

impl State {
    fn name(self) -> &'static str {
        match self {
            State::Rest => "rest",
            State::Hover => "hover",
            State::Key => "key",
            State::Submenu => "submenu_open",
            State::Click => "click",
        }
    }

    fn steps(self, case: Case) -> Vec<Step> {
        let mut steps = vec![Step::WaitMenus(1), Step::Pause(HOVER_WAIT)];
        match self {
            State::Rest => steps.push(Step::Capture("rest")),
            State::Hover => {
                steps.extend([
                    Step::Scan,
                    Step::Move(ROW_2),
                    Step::Pause(HOVER_WAIT),
                    Step::Capture("hover"),
                ]);
            }
            State::Key => {
                steps.extend([
                    Step::KeyTo(ROW_2),
                    Step::Pause(HOVER_WAIT),
                    Step::Capture("key"),
                ]);
            }
            State::Submenu => {
                let more = if case == Case::Submenu { 1 } else { ROW_2 };
                steps.extend([
                    Step::Scan,
                    Step::Move(0),
                    Step::Pause(HOVER_WAIT),
                    Step::TimeSubmenu(more),
                    Step::Pause(HOVER_WAIT),
                    Step::Capture("submenu"),
                ]);
            }
            State::Click => {
                steps.extend([
                    Step::Scan,
                    Step::Move(ROW_2),
                    Step::Pause(HOVER_WAIT),
                    Step::Click(ROW_2),
                ]);
                return steps;
            }
        }
        steps.push(Step::Cancel);
        steps
    }
}

/// A menu item titled `title`, enabled.
fn item(mtm: MainThreadMarker, title: &str) -> Retained<NSMenuItem> {
    let i = NSMenuItem::new(mtm);
    i.setTitle(&ns(title));
    i.setEnabled(true);
    i
}

/// `case`'s menu, its items enabled by hand (autoenablesItems NO: an item
/// with no action would be disabled otherwise); `None` where the case needs
/// an API this macOS lacks.
fn build_menu(mtm: MainThreadMarker, case: Case) -> Option<Retained<NSMenu>> {
    let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(""));
    menu.setAutoenablesItems(false);
    let add = |title: &str| {
        let i = item(mtm, title);
        menu.addItem(&i);
        i
    };
    match case {
        Case::Three => {
            for t in ["Item 1", "Item 2", "Item 3"] {
                add(t);
            }
        }
        Case::Four => {
            for t in ["Item 1", "Item 2", "Item 3", "Item 4"] {
                add(t);
            }
        }
        Case::Separator => {
            add("Item 1");
            add("Item 2");
            menu.addItem(&NSMenuItem::separatorItem(mtm));
            add("Item 3");
            add("Item 4");
        }
        Case::Shortcuts => {
            for (title, key, mask) in [
                ("New", "n", NSEventModifierFlags::Command),
                (
                    "Save As",
                    "s",
                    NSEventModifierFlags::Shift | NSEventModifierFlags::Command,
                ),
                (
                    "Info",
                    "i",
                    NSEventModifierFlags::Option | NSEventModifierFlags::Command,
                ),
            ] {
                let i = add(title);
                i.setKeyEquivalent(&ns(key));
                i.setKeyEquivalentModifierMask(mask);
            }
        }
        Case::States => {
            for (title, state) in [
                ("On", NSControlStateValueOn),
                ("Mixed", NSControlStateValueMixed),
                ("Off", NSControlStateValueOff),
            ] {
                add(title).setState(state);
            }
        }
        Case::Icon => {
            add("Item 1");
            let star = add("Star");
            if let Some(image) =
                NSImage::imageWithSystemSymbolName_accessibilityDescription(&ns("star"), None)
            {
                image.setSize(NSSize::new(16.0, 16.0));
                star.setImage(Some(&image));
            }
            add("Item 3");
        }
        Case::FileIcon => {
            add("Item 1");
            let folder = add("Folder");
            let image = NSWorkspace::sharedWorkspace().iconForFile(&ns("/Applications"));
            image.setSize(NSSize::new(16.0, 16.0));
            folder.setImage(Some(&image));
            add("Item 3");
        }
        Case::Submenu => {
            add("Item 1");
            let more = add("More");
            let sub = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(""));
            sub.setAutoenablesItems(false);
            for t in ["Sub 1", "Sub 2", "Sub 3"] {
                sub.addItem(&item(mtm, t));
            }
            more.setSubmenu(Some(&sub));
            add("Item 3");
        }
        Case::Disabled => {
            add("Item 1");
            add("Item 2").setEnabled(false);
            add("Item 3");
        }
        Case::SectionHeader => {
            // A class method: asked of the metaclass (an instance-method
            // check, `responds_to` on the class, answered NO on 15 and 26 in
            // run 51695951352).
            let class: &AnyClass = NSMenuItem::class();
            if !class.metaclass().responds_to(sel!(sectionHeaderWithTitle:)) {
                return None;
            }
            menu.addItem(&NSMenuItem::sectionHeaderWithTitle(&ns("Section"), mtm));
            add("Item 1");
            add("Item 2");
        }
        Case::SubtitleBadge => {
            add("Item 1");
            let subtitled = add("Item 2");
            if !subtitled.respondsToSelector(sel!(setSubtitle:))
                || AnyClass::get(c"NSMenuItemBadge").is_none()
            {
                return None;
            }
            subtitled.setSubtitle(Some(&ns("Subtitle")));
            let badged = add("Item 3");
            let badge = NSMenuItemBadge::initWithCount(NSMenuItemBadge::alloc(), 3);
            badged.setBadge(Some(&badge));
        }
        Case::Narrow => {
            add("I");
        }
    }
    Some(menu)
}

/// Run C: how `+[NSMenuItem sectionHeaderWithTitle:]` answers, asked of the
/// metaclass (a class method) and, as run 51695951352's probe asked it, of
/// the class (instances); and `class_getClassMethod`.
fn section_header_checks(c: &mut Table) {
    let class: &AnyClass = NSMenuItem::class();
    let selector = sel!(sectionHeaderWithTitle:);
    let mut t = Table::new();
    out::put(
        &mut t,
        "metaclass_respondsToSelector",
        out::boolean(class.metaclass().responds_to(selector)),
    );
    out::put(
        &mut t,
        "class_instancesRespondToSelector",
        out::boolean(class.responds_to(selector)),
    );
    out::put(
        &mut t,
        "class_getClassMethod_found",
        out::boolean(class.class_method(selector).is_some()),
    );
    out::put_table(c, "sectionHeaderWithTitle_checks", t);
}

/// The menu's reads: its size, minimumWidth, font and every item.
fn menu_reads(menu: &NSMenu) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "size_wh", super::size(menu.size()));
    out::put(&mut t, "minimumWidth", out::float(menu.minimumWidth()));
    match menu.font() {
        Some(font) => {
            out::put(&mut t, "font_name", out::text(font.fontName().to_string()));
            out::put(&mut t, "font_pointSize", out::float(font.pointSize()));
        }
        None => out::put(&mut t, "font_name", out::text("nil")),
    }
    out::put(
        &mut t,
        "numberOfItems",
        out::int_isize(menu.numberOfItems()),
    );
    let items: Vec<Value> = menu
        .itemArray()
        .iter()
        .map(|i| {
            let mut r = Table::new();
            out::put(&mut r, "title", out::text(i.title().to_string()));
            out::put(&mut r, "isSeparatorItem", out::boolean(i.isSeparatorItem()));
            out::put(
                &mut r,
                "keyEquivalent",
                out::text(i.keyEquivalent().to_string()),
            );
            out::put(
                &mut r,
                "keyEquivalentModifierMask_raw",
                out::int(i64::try_from(i.keyEquivalentModifierMask().0).unwrap_or(-1)),
            );
            out::put(&mut r, "state", out::int_isize(i.state()));
            out::put(&mut r, "isEnabled", out::boolean(i.isEnabled()));
            out::put(&mut r, "hasSubmenu", out::boolean(i.hasSubmenu()));
            out::put(
                &mut r,
                "indentationLevel",
                out::int_isize(i.indentationLevel()),
            );
            if i.respondsToSelector(sel!(isSectionHeader)) {
                out::put(&mut r, "isSectionHeader", out::boolean(i.isSectionHeader()));
            } else {
                out::put(&mut r, "isSectionHeader", out::text("absent"));
            }
            if i.respondsToSelector(sel!(subtitle)) {
                out::put(
                    &mut r,
                    "subtitle",
                    i.subtitle()
                        .map_or_else(|| out::text("nil"), |s| out::text(s.to_string())),
                );
            }
            if i.respondsToSelector(sel!(badge)) {
                out::put(
                    &mut r,
                    "badge_itemCount",
                    i.badge()
                        .map_or_else(|| out::text("nil"), |b| out::int_isize(b.itemCount())),
                );
            }
            if let Some(image) = i.image() {
                out::put(&mut r, "image_size_wh", super::size(image.size()));
            }
            Value::Table(r)
        })
        .collect();
    out::put(&mut t, "items", out::array(items));
    t
}

/// Park the cursor at `PARK_AT`, clear of every menu; into `t`.
fn park(session: &Session<'_>, window: &NSWindow, content: &NSView, t: &mut Table) {
    let in_window = content.convertPoint_toView(PARK_AT, None);
    let screen = window.convertPointToScreen(in_window);
    let at = session.quartz(screen);
    out::put(
        &mut *t,
        "cursor_parked_quartz_xy",
        out::floats(&[at.x, at.y]),
    );
    out::put(
        &mut *t,
        "cursor_parked_made",
        out::boolean(session.move_to(at)),
    );
    session.pump_for(Duration::from_millis(200));
}

/// The centre of `view` in Quartz's global points.
fn centre_quartz(session: &Session<'_>, view: &NSView) -> NSPoint {
    let f = shots::screen_frame(view);
    session.quartz(NSPoint::new(
        f.origin.x + f.size.width / 2.0,
        f.origin.y + f.size.height / 2.0,
    ))
}

impl Script {
    fn new(ctx: Ctx, menu: Option<Retained<NSMenu>>, steps: Vec<Step>) -> Self {
        let now = Instant::now();
        Self {
            ctx,
            menu,
            steps,
            at: 0,
            started: now,
            step_started: now,
            wait_until: None,
            log: Table::new(),
            main_window: None,
            rows: Vec::new(),
            scan_y: None,
            key_tries: 0,
            keys: Vec::new(),
            pending_up: None,
            pending_read: None,
            key_reads: Vec::new(),
            flash: None,
            ended_at: None,
            finished: false,
            watcher: None,
        }
    }

    /// The probe's menu windows on screen: its windows but the pass's own.
    fn menu_windows(&self) -> Result<Vec<ffi::WindowRow>, String> {
        let pid = i64::from(std::process::id());
        Ok(ffi::on_screen_windows()?
            .into_iter()
            .filter(|row| row.owner_pid == Some(pid))
            .filter(|row| row.number.is_none_or(|n| !self.ctx.exclude.contains(&n)))
            .collect())
    }

    fn move_to(&self, at: NSPoint) -> bool {
        let _ = objc2_core_graphics::CGWarpMouseCursorPosition(at);
        shots::post_mouse(CGEventType::MouseMoved, at, CGMouseButton::Left, 1)
    }

    /// The highlighted item's index, -1 for none.
    fn highlighted(&self) -> isize {
        self.menu
            .as_ref()
            .and_then(|m| m.highlightedItem().map(|i| m.indexOfItem(&i)))
            .unwrap_or(-1)
    }

    /// The middle of the scanned row of item `index`, in Quartz points.
    fn row_point(&self, index: usize) -> Option<NSPoint> {
        let [x, y, w, _] = self.main_window?;
        let index = isize::try_from(index).ok()?;
        let row = self.rows.iter().find(|r| r.index == index)?;
        Some(NSPoint::new(x + w / 2.0, y + (row.y0 + row.y1) / 2.0))
    }

    fn note(&mut self, key: &str, value: Value) {
        out::put(&mut self.log, key, value);
    }

    fn elapsed_ms(since: Instant) -> Value {
        out::float(since.elapsed().as_secs_f64() * 1000.0)
    }

    /// Advance the step to the next.
    fn next(&mut self) {
        self.at = self.at.saturating_add(1);
        self.step_started = Instant::now();
        self.wait_until = None;
    }

    /// One tick of the timer.
    fn tick(&mut self) {
        self.sample_flash();
        if self.finished {
            return;
        }
        if self.started.elapsed() >= SCRIPT_LIMIT {
            add_error(
                &mut self.log,
                &format!(
                    "the script did not end within {} s: the tracking is cancelled",
                    SCRIPT_LIMIT.as_secs()
                ),
            );
            self.end();
            return;
        }
        if let Some((at, when)) = self.pending_up
            && Instant::now() >= when
        {
            // Run C: the mouse-up is the watching thread's (`watch`), posted
            // `EVENT_WAIT` after the mouse-down as before; the main thread's
            // samples below go on as before.
            self.note("click_mouseUp_posted_by", out::text("the watching thread"));
            self.pending_up = None;
            self.flash = Some((Instant::now(), at, Vec::new(), String::new()));
            self.ended_at = Some(Instant::now());
            self.finished = true;
            return;
        }
        if let Some((code, when)) = self.pending_read {
            if Instant::now() < when {
                return;
            }
            let windows = self.menu_windows().map_or_else(out::unavailable, |rows| {
                out::int(i64::try_from(rows.len()).unwrap_or(i64::MAX))
            });
            let mut r = Table::new();
            out::put(&mut r, "key_code", out::int(i64::from(code)));
            out::put(
                &mut r,
                "highlighted_index",
                out::int_isize(self.highlighted()),
            );
            out::put(&mut r, "menu_windows", windows);
            self.key_reads.push(Value::Table(r));
            let reads = out::array(self.key_reads.clone());
            self.note("key_reads", reads);
            self.pending_read = None;
            self.next();
            return;
        }
        if self.wait_until.is_some_and(|w| Instant::now() < w) {
            return;
        }
        let Some(step) = self.steps.get(self.at).copied() else {
            self.finished = true;
            return;
        };
        match step {
            Step::WaitMenus(n) => match self.menu_windows() {
                Ok(rows) if rows.len() >= n => {
                    self.note("menus_shown_after_ms", Self::elapsed_ms(self.step_started));
                    if self.main_window.is_none() {
                        self.main_window = rows.first().and_then(|r| r.bounds);
                    }
                    self.next();
                }
                Ok(_) if self.step_started.elapsed() >= SHOW_LIMIT => {
                    add_error(
                        &mut self.log,
                        &format!("no menu window within {} ms", SHOW_LIMIT.as_millis()),
                    );
                    self.end();
                }
                Ok(_) => {}
                Err(reason) => {
                    add_error(&mut self.log, &reason);
                    self.end();
                }
            },
            Step::Pause(d) => {
                if self.step_started.elapsed() >= d {
                    self.next();
                }
            }
            Step::Capture(name) => {
                let t = self.capture(name);
                out::put_table(&mut self.log, name, t);
                self.next();
            }
            Step::Render => {
                match self.render() {
                    Ok(renders) => self.note("renders", renders),
                    Err(reason) => add_error(&mut self.log, &reason),
                }
                self.next();
            }
            Step::Scan => self.scan(),
            Step::Move(i) => {
                match self.row_point(i) {
                    Some(p) => {
                        let made = self.move_to(p);
                        self.note(&format!("move_row_{i}_quartz_xy"), out::floats(&[p.x, p.y]));
                        self.note(&format!("move_row_{i}_made"), out::boolean(made));
                    }
                    None => add_error(
                        &mut self.log,
                        &format!("the scan found no row of item {i}: the cursor is not moved"),
                    ),
                }
                self.next();
                self.wait_until = later(EVENT_WAIT);
            }
            Step::TimeSubmenu(i) => self.time_submenu(i),
            Step::KeyTo(i) => self.key_to(i),
            Step::Key(code) => {
                let made = shots::post_key(code, CGEventFlags(0));
                self.note(&format!("key_{code}_made"), out::boolean(made));
                self.next();
                self.wait_until = later(EVENT_WAIT);
            }
            Step::Click(i) => match self.row_point(i) {
                Some(p) => {
                    let made =
                        shots::post_mouse(CGEventType::LeftMouseDown, p, CGMouseButton::Left, 1);
                    self.note("click_quartz_xy", out::floats(&[p.x, p.y]));
                    self.note("click_mouseDown_made", out::boolean(made));
                    self.watcher = Some(watch(self.ctx.exclude.clone(), Some(p), Some(EVENT_WAIT)));
                    self.pending_up = later(EVENT_WAIT).map(|when| (p, when));
                    self.next();
                }
                None => {
                    add_error(
                        &mut self.log,
                        &format!("the scan found no row of item {i}: no click"),
                    );
                    self.end();
                }
            },
            Step::KeyRead(code) => {
                if !shots::post_key(code, CGEventFlags(0)) {
                    add_error(&mut self.log, &format!("the key {code} CGEvent is NULL"));
                }
                self.pending_read = later(EVENT_WAIT.saturating_mul(2)).map(|w| (code, w));
            }
            Step::Cancel => self.end(),
        }
    }

    /// Cancel the tracking and end the script.
    fn end(&mut self) {
        if let Some(menu) = &self.menu {
            menu.cancelTracking();
            if self.watcher.is_none() {
                self.watcher = Some(watch(self.ctx.exclude.clone(), None, None));
            }
        }
        self.note("cancelTracking_called", out::boolean(self.menu.is_some()));
        self.ended_at = Some(Instant::now());
        self.finished = true;
    }

    /// One step of the scan: move one `SCAN_STEP` down the first menu
    /// window, then (a tick later, `EVENT_WAIT` after the move) note the item
    /// highlighted; at the window's bottom the rows are kept and the step ends.
    fn scan(&mut self) {
        let Some([x, y, w, h]) = self.main_window else {
            add_error(&mut self.log, "no menu window to scan");
            self.next();
            return;
        };
        let pending = self.scan_y;
        if let Some(dy) = pending {
            let index = self.highlighted();
            match self.rows.last_mut() {
                Some(last) if last.index == index => last.y1 = dy,
                _ => self.rows.push(Row {
                    index,
                    y0: dy,
                    y1: dy,
                }),
            }
        }
        let dy = pending.map_or(SCAN_STEP / 2.0, |dy| dy + SCAN_STEP);
        if dy >= h {
            let rows: Vec<Value> = self
                .rows
                .iter()
                .map(|r| {
                    out::array(vec![
                        out::int_isize(r.index),
                        out::float(r.y0),
                        out::float(r.y1),
                    ])
                })
                .collect();
            self.note("scan_rows", out::array(rows));
            self.note("scan_x_quartz", out::float(x + w / 2.0));
            self.note("scan_menu_quartz_xywh", out::floats(&[x, y, w, h]));
            self.scan_y = None;
            self.next();
            return;
        }
        self.scan_y = Some(dy);
        let _ = self.move_to(NSPoint::new(x + w / 2.0, y + dy));
        self.wait_until = later(EVENT_WAIT);
    }

    /// Move onto item `i`'s row, then each tick until a second menu window
    /// is listed: `menu_hover_open_ms` from the move.
    fn time_submenu(&mut self, i: usize) {
        if !self.log.contains_key("submenu_move_made") {
            let Some(p) = self.row_point(i) else {
                add_error(&mut self.log, &format!("the scan found no row of item {i}"));
                self.next();
                return;
            };
            let made = self.move_to(p);
            self.note("submenu_move_made", out::boolean(made));
            self.note("submenu_move_quartz_xy", out::floats(&[p.x, p.y]));
            self.step_started = Instant::now();
            return;
        }
        match self.menu_windows() {
            Ok(rows) if rows.len() >= 2 => {
                self.note("menu_hover_open_ms", Self::elapsed_ms(self.step_started));
                self.note(
                    "windows_when_open",
                    out::array(rows.iter().map(shots::window_row_value).collect()),
                );
                self.next();
            }
            Ok(_) if self.step_started.elapsed() >= SHOW_LIMIT => {
                self.note(
                    "menu_hover_open_ms",
                    out::unavailable(format!(
                        "no second menu window within {} ms",
                        SHOW_LIMIT.as_millis()
                    )),
                );
                self.next();
            }
            Ok(_) => {}
            Err(reason) => {
                add_error(&mut self.log, &reason);
                self.next();
            }
        }
    }

    /// Press Down, `EVENT_WAIT` later read the highlight; until item `i` is
    /// highlighted or `KEY_TRIES` presses.
    fn key_to(&mut self, i: usize) {
        let target = isize::try_from(i).ok();
        if self.key_tries > 0 {
            let now = self.highlighted();
            self.keys.push(out::int_isize(now));
            if Some(now) == target || self.key_tries >= KEY_TRIES {
                self.note("down_presses", out::int(i64::from(self.key_tries)));
                let keys = std::mem::take(&mut self.keys);
                self.note("highlighted_after_each_down", out::array(keys));
                if Some(now) != target {
                    add_error(
                        &mut self.log,
                        &format!("item {i} is not highlighted after {KEY_TRIES} Down presses"),
                    );
                }
                self.key_tries = 0;
                self.next();
                return;
            }
        }
        let made = shots::post_key(KEY_DOWN_ARROW, CGEventFlags(0));
        if !made {
            add_error(&mut self.log, "a Down CGEvent is NULL: not posted");
        }
        self.key_tries = self.key_tries.saturating_add(1);
        self.wait_until = later(EVENT_WAIT.saturating_mul(2));
    }

    /// Sample the clicked row's pixel each tick for `FLASH_LIMIT` after the
    /// mouse-up, noting each change.
    fn sample_flash(&mut self) {
        let Some((since, at, samples, last)) = &mut self.flash else {
            return;
        };
        if since.elapsed() >= FLASH_LIMIT {
            let samples = std::mem::take(samples);
            self.flash = None;
            self.note("flash_after_mouseUp", out::array(samples));
            return;
        }
        let px = shots::screen_pixel(*at)
            .map_or_else(|e| format!("unavailable: {e}"), super::layer::hex);
        if px != *last {
            samples.push(out::array(vec![
                out::float(since.elapsed().as_secs_f64() * 1000.0),
                out::text(px.clone()),
            ]));
            *last = px;
        }
    }

    /// Capture every menu window: the windows, the highlighted item, and
    /// per window a pair over the backdrops and a capture of its own.
    fn capture(&self, name: &str) -> Table {
        let mut t = Table::new();
        out::put(
            &mut t,
            "highlighted_index",
            out::int_isize(self.highlighted()),
        );
        if let Some(menu) = &self.menu {
            out::put(&mut t, "menu_size_wh", super::size(menu.size()));
        }
        let rows = match self.menu_windows() {
            Ok(rows) => rows,
            Err(reason) => {
                out::put(&mut t, "error", out::unavailable(reason));
                return t;
            }
        };
        out::put(
            &mut t,
            "windows",
            out::array(rows.iter().map(shots::window_row_value).collect()),
        );
        let mut per = Table::new();
        for (k, row) in rows.iter().enumerate() {
            let (Some(number), Some(bounds)) = (row.number, row.bounds) else {
                continue;
            };
            let Ok(number) = isize::try_from(number) else {
                continue;
            };
            let stem = format!("{}-{name}-w{k}", self.ctx.stem);
            let at = PairAt {
                frame: shots::from_quartz(self.ctx.primary_height, bounds),
                below: None,
                level: FLOATING_LEVEL,
                dir: &self.ctx.dir,
                rel: &self.ctx.rel,
                stem: &stem,
            };
            // Run D: the combo box's list, a window at the window's own
            // layer that a backdrop ordered just below it does not reach (run
            // C read the window's own colour there), is captured over the
            // window's content painted black and white; a menu over the
            // backdrop in front at the floating level, as before.
            let mut w = match &self.ctx.paint {
                Some(paint) => {
                    let corner = shots::region_corner(self.ctx.primary_height, at.frame);
                    let mut w = shots::pair_over(
                        self.ctx.primary_height,
                        &at,
                        |byte| paint.show(byte, corner),
                        || paint.hide(),
                    );
                    out::put(
                        &mut w,
                        "region_inside_window_content",
                        out::boolean(paint.covers(at.frame)),
                    );
                    w
                }
                None => shots::pair(self.ctx.primary_height, &self.ctx.backdrop, &at),
            };
            let (own, _) = shots::capture_window(
                number,
                true,
                &self.ctx.dir,
                &self.ctx.rel,
                &format!("{stem}-window.png"),
            );
            out::put_table(&mut w, "window_capture", own);
            out::put_table(&mut per, &format!("w{k}"), w);
        }
        out::put_table(&mut t, "menu_windows", per);
        // Run D: the icon case's in-process menu windows and their views
        // (an image view's frame and image size among them), so the icon's
        // box is read, not only its ink. Run F: so for the cases whose text
        // is not the plain row's, with each text's own colour and font.
        if VIEW_CASES
            .iter()
            .any(|case| self.ctx.stem.starts_with(case.name()))
            && let Some(mtm) = MainThreadMarker::new()
        {
            let views: Vec<Value> = app_menu_windows(mtm)
                .iter()
                .map(|w| {
                    let mut v = Table::new();
                    out::put(
                        &mut v,
                        "class",
                        out::text(w.class().name().to_string_lossy()),
                    );
                    out::put(&mut v, "frame_xywh", rect(w.frame()));
                    out::put(&mut v, "subviews", super::dialogs::subviews_value(w));
                    if let Some(root) = w.contentView().map(|c| ffi::superview(&c).unwrap_or(c)) {
                        out::put(&mut v, "text", super::buttons::remaining::text_reads(&root));
                    }
                    Value::Table(v)
                })
                .collect();
            out::put(&mut t, "app_menu_windows", out::array(views));
        }
        t
    }

    /// Each in-process menu window's frame view drawn at every scale of
    /// `RENDER_SCALES`, with its views' frames, texts and fonts.
    fn render(&self) -> Result<Value, String> {
        let mtm = MainThreadMarker::new().ok_or_else(|| "not on the main thread".to_owned())?;
        std::fs::create_dir_all(&self.ctx.dir)
            .map_err(|e| format!("cannot create {}: {e}", self.ctx.dir.display()))?;
        let mut renders = Vec::new();
        for (k, w) in app_menu_windows(mtm).iter().enumerate() {
            let root = w
                .contentView()
                .map(|c| ffi::superview(&c).unwrap_or(c))
                .ok_or_else(|| "a menu window has no content view".to_owned())?;
            let mut r = Table::new();
            out::put(
                &mut r,
                "class",
                out::text(w.class().name().to_string_lossy()),
            );
            out::put(&mut r, "frame_xywh", rect(w.frame()));
            out::put(&mut r, "text", super::buttons::remaining::text_reads(&root));
            for (name, scale) in RENDER_SCALES {
                let file = format!("{}-views-w{k}-{name}.png", self.ctx.stem);
                let rel = format!("{}/{file}", self.ctx.rel);
                let value =
                    super::reads::render_value(&root, scale, &self.ctx.dir.join(&file), &rel);
                out::put(&mut r, &format!("at_{name}"), value);
            }
            renders.push(Value::Table(r));
        }
        if renders.is_empty() {
            return Err("no menu window is the process's own: nothing is drawn".to_owned());
        }
        Ok(out::array(renders))
    }
}

/// The application's visible windows that are menus, by their class's name.
fn app_menu_windows(mtm: MainThreadMarker) -> Vec<Retained<NSWindow>> {
    objc2_app_kit::NSApplication::sharedApplication(mtm)
        .windows()
        .iter()
        .filter(|w| w.isVisible() && w.class().name().to_string_lossy().contains("Menu"))
        .collect()
}

/// Run C: a thread started where the tracking ends (`cancelTracking`, or a
/// click's mouse-down), which posts the click's mouse-up itself `up` after
/// it starts (where `at` and `up` are given) and then, for `WATCH_LIMIT`
/// with `WATCH_STEP` sleeps between, lists the probe's on-screen windows
/// but `exclude` (number and alpha) and reads the screen's pixel at `at`
/// (where given), keeping each reading that differs from the one before
/// with the ms since the thread started: the menu's fade and the clicked
/// row's flash without the main thread's run loop, which AppKit holds while
/// the tracking ends (run 51695951352: the close polls began 238 to 315 ms
/// after `cancelTracking`).
fn watch(
    exclude: Vec<i64>,
    at: Option<NSPoint>,
    up: Option<Duration>,
) -> std::thread::JoinHandle<Value> {
    std::thread::spawn(move || {
        let start = Instant::now();
        let ms = |s: Instant| out::float(s.elapsed().as_secs_f64() * 1000.0);
        let mut t = Table::new();
        if let (Some(p), Some(wait)) = (at, up) {
            std::thread::sleep(wait);
            let made = shots::post_mouse(CGEventType::LeftMouseUp, p, CGMouseButton::Left, 1);
            out::put(&mut t, "mouseUp_made", out::boolean(made));
            out::put(&mut t, "mouseUp_ms", ms(start));
        }
        let pid = i64::from(std::process::id());
        let mut samples = Vec::new();
        let mut last = String::new();
        while start.elapsed() < WATCH_LIMIT {
            let now = objc2::rc::autoreleasepool(|_| {
                let windows = match ffi::on_screen_windows() {
                    Ok(rows) => rows
                        .iter()
                        .filter(|r| r.owner_pid == Some(pid))
                        .filter(|r| r.number.is_none_or(|n| !exclude.contains(&n)))
                        .map(|r| {
                            format!(
                                "{}@{}",
                                r.number.map_or_else(|| "?".to_owned(), |n| n.to_string()),
                                r.alpha
                                    .map_or_else(|| "?".to_owned(), |a| format!("{a:.3}"))
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(" "),
                    Err(reason) => format!("unavailable: {reason}"),
                };
                match at {
                    Some(p) => format!(
                        "windows [{windows}] pixel {}",
                        shots::screen_pixel(p)
                            .map_or_else(|e| format!("unavailable: {e}"), super::layer::hex)
                    ),
                    None => format!("windows [{windows}]"),
                }
            });
            if now != last {
                samples.push(out::array(vec![ms(start), out::text(now.clone())]));
                last = now;
            }
            std::thread::sleep(WATCH_STEP);
        }
        out::put(&mut t, "samples", out::array(samples));
        Value::Table(t)
    })
}

/// The window numbers as the window server's list gives them.
fn numbers(windows: &[isize]) -> Vec<i64> {
    windows
        .iter()
        .filter_map(|n| i64::try_from(*n).ok())
        .collect()
}

/// `d` from now, `None` where it overflows.
fn later(d: Duration) -> Option<Instant> {
    Instant::now().checked_add(d)
}

/// Into `t`, `reason` as the error, or after the one already there.
fn add_error(t: &mut Table, reason: &str) {
    let text = match t.get("error").and_then(Value::as_str) {
        Some(old) => format!("{old}; {reason}"),
        None => format!("unavailable: {reason}"),
    };
    out::put(t, "error", out::text(text));
}

/// The timer that runs `script` every `TICK` in the run loop's common
/// modes, and the script.
fn arm(
    mtm: MainThreadMarker,
    script: Script,
) -> (Retained<objc2_foundation::NSTimer>, Rc<RefCell<Script>>) {
    let script = Rc::new(RefCell::new(script));
    let timer = {
        let script = Rc::clone(&script);
        ffi::common_modes_timer(mtm, TICK, move || {
            if let Ok(mut s) = script.try_borrow_mut() {
                s.tick();
            }
        })
    };
    (timer, script)
}

/// A watchdog thread: where `done` is not set within `limit`, Escape down
/// and up posted to the probe's process three times, so a tracking the
/// script failed to end ends.
fn watchdog(done: &Arc<AtomicBool>, limit: Duration) -> std::thread::JoinHandle<bool> {
    let done = Arc::clone(done);
    std::thread::spawn(move || {
        let start = Instant::now();
        while start.elapsed() < limit {
            if done.load(Ordering::Acquire) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let Ok(pid) = i32::try_from(std::process::id()) else {
            return false;
        };
        for _ in 0..3 {
            for down in [true, false] {
                if let Some(e) =
                    objc2_core_graphics::CGEvent::new_keyboard_event(None, KEY_ESCAPE, down)
                {
                    objc2_core_graphics::CGEvent::post_to_pid(pid, Some(&e));
                }
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        true
    })
}

/// Pop `menu` up at `POP_AT` in `content` with its script armed; then the
/// menus' windows polled until gone.
fn pop_up(session: &Session<'_>, menu: &NSMenu, content: &NSView, script: Script) -> Table {
    let (timer, script) = arm(session.mtm, script);
    let done = Arc::new(AtomicBool::new(false));
    let dog = watchdog(&done, SCRIPT_LIMIT.saturating_add(WATCHDOG_MARGIN));
    let popped = menu.popUpMenuPositioningItem_atLocation_inView(None, POP_AT, Some(content));
    done.store(true, Ordering::Release);
    let mut t = Table::new();
    out::put(&mut t, "popUp_returned", out::boolean(popped));
    finish(session, &timer, &script, dog, &mut t);
    t
}

/// Press at `at` (Quartz points) with a mouse-down (and, without `menu`, its
/// mouse-up) and pump the run loop while the script runs; the mouse-up of a
/// menu's press after it; then the windows polled until gone.
fn press_open(
    session: &Session<'_>,
    window: &NSWindow,
    at: NSPoint,
    menu: Option<Retained<NSMenu>>,
    script: Script,
) -> Table {
    let mut t = Table::new();
    let under = NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(
        NSPoint::new(at.x, session.primary_height - at.y),
        0,
        session.mtm,
    );
    out::put(&mut t, "press_quartz_xy", out::floats(&[at.x, at.y]));
    out::put(
        &mut t,
        "window_at_press_is_ours",
        out::boolean(under == window.windowNumber()),
    );
    if under != window.windowNumber() {
        out::put(
            &mut t,
            "error",
            out::unavailable(format!(
                "the window at the press point is window {under}: nothing is posted"
            )),
        );
        return t;
    }
    let (timer, script) = arm(session.mtm, script);
    let done = Arc::new(AtomicBool::new(false));
    let dog = watchdog(&done, SCRIPT_LIMIT.saturating_add(WATCHDOG_MARGIN));
    let down = shots::post_mouse(CGEventType::LeftMouseDown, at, CGMouseButton::Left, 1);
    out::put(&mut t, "mouseDown_made", out::boolean(down));
    if menu.is_none() {
        std::thread::sleep(EVENT_WAIT);
        let up = shots::post_mouse(CGEventType::LeftMouseUp, at, CGMouseButton::Left, 1);
        out::put(&mut t, "mouseUp_made", out::boolean(up));
    }
    let ended = session.pump_until(SCRIPT_LIMIT, || {
        script.try_borrow().is_ok_and(|s| s.finished)
    });
    out::put(&mut t, "script_ended", out::boolean(ended.is_some()));
    if menu.is_some() {
        let up = shots::post_mouse(CGEventType::LeftMouseUp, at, CGMouseButton::Left, 1);
        out::put(&mut t, "mouseUp_made", out::boolean(up));
    }
    done.store(true, Ordering::Release);
    finish(session, &timer, &script, dog, &mut t);
    t
}

/// After a session: the menus' windows polled every 5 ms until none is
/// listed (`close_samples`: per change the ms since the script ended, the
/// count and each window's alpha), the timer invalidated, the script's log.
fn finish(
    session: &Session<'_>,
    timer: &objc2_foundation::NSTimer,
    script: &Rc<RefCell<Script>>,
    dog: std::thread::JoinHandle<bool>,
    t: &mut Table,
) {
    let mut samples = Vec::new();
    let mut last = String::new();
    let since = script
        .try_borrow()
        .ok()
        .and_then(|s| s.ended_at)
        .unwrap_or_else(Instant::now);
    let gone = session.pump_until(CLOSE_LIMIT, || {
        let Ok(s) = script.try_borrow() else {
            return false;
        };
        match s.menu_windows() {
            Ok(rows) => {
                let now = rows
                    .iter()
                    .map(|r| {
                        format!(
                            "{}@{}",
                            r.number.map_or_else(|| "?".to_owned(), |n| n.to_string()),
                            r.alpha
                                .map_or_else(|| "?".to_owned(), |a| format!("{a:.3}"))
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                if now != last {
                    samples.push(out::array(vec![
                        out::float(since.elapsed().as_secs_f64() * 1000.0),
                        out::int(i64::try_from(rows.len()).unwrap_or(i64::MAX)),
                        out::text(now.clone()),
                    ]));
                    last = now;
                }
                rows.is_empty() && s.flash.is_none()
            }
            Err(_) => false,
        }
    });
    out::put(t, "close_samples", out::array(samples));
    out::put(
        t,
        "closed_after_ms",
        gone.map_or_else(
            || {
                out::unavailable(format!(
                    "menu windows still listed after {} ms",
                    CLOSE_LIMIT.as_millis()
                ))
            },
            |_| out::float(since.elapsed().as_secs_f64() * 1000.0),
        ),
    );
    timer.invalidate();
    out::put(
        t,
        "watchdog_posted_escape",
        out::boolean(dog.join().unwrap_or(false)),
    );
    if let Ok(mut s) = script.try_borrow_mut() {
        if !s.finished {
            add_error(&mut s.log, "the script had not ended when the tracking did");
        }
        for (k, v) in std::mem::take(&mut s.log) {
            t.insert(k, v);
        }
        if let Some(watcher) = s.watcher.take() {
            let watched = watcher
                .join()
                .unwrap_or_else(|_| out::unavailable("the watching thread panicked"));
            out::put(t, "watch_thread", watched);
        }
    }
}

/// The key codes the menu keys script posts (HIToolbox's Events.h:
/// kVK_ANSI_I, kVK_RightArrow, kVK_LeftArrow).
const KEY_I: u16 = 0x22;
const KEY_RIGHT_ARROW: u16 = 0x7C;
const KEY_LEFT_ARROW: u16 = 0x7B;

/// The interaction pass's menu keys (K555): the submenu case's menu popped
/// up, then Down four times past its three items, the letter i, Down onto
/// More, Right, Left and Escape, each read `key_reads` after it (the
/// highlighted item's index and the menu windows' count).
pub(super) fn menu_keys_table(session: &Session<'_>) -> Table {
    let mut t = Table::new();
    let mtm = session.mtm;
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window as the menus pass's (content {} from {}) made key; the submenu case's menu ({}) popped up at {} in its content view as the menus pass pops it, its script: the menu windows waited for, {} ms, then Down posted four times (past the last of three items: wrap or stop), the letter i, Down until More (index 1) is highlighted, Right, {} ms, Left and Escape, each key read {} ms after it (key_reads: key code, highlightedItem's index or -1, the probe's menu windows listed)",
            rect_text(NSRect::new(NSPoint::new(0.0, 0.0), WINDOW_FRAME.size)),
            point_text(WINDOW_FRAME.origin),
            Case::Submenu.setup(),
            point_text(POP_AT),
            HOVER_WAIT.as_millis(),
            HOVER_WAIT.as_millis(),
            EVENT_WAIT.saturating_mul(2).as_millis(),
        )),
    );
    let window = match ffi::titled_window(mtm, WINDOW_FRAME) {
        Ok(window) => window,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    window.setTitle(&ns(""));
    let (Some(content), Ok(backdrop), Some(menu)) = (
        window.contentView(),
        Backdrop::new(mtm),
        build_menu(mtm, Case::Submenu),
    ) else {
        out::put(
            &mut t,
            "error",
            out::unavailable("no content view, backdrop or menu"),
        );
        return t;
    };
    let backdrop = Rc::new(backdrop);
    session.present(&window, &mut t);
    session.settle(&window, SETTLE_STEPS);
    park(session, &window, &content, &mut t);
    session.header(&mut t, &window);
    let ctx = Ctx {
        primary_height: session.primary_height,
        dir: session.out_dir.to_path_buf(),
        rel: String::new(),
        stem: "menu-keys".to_owned(),
        backdrop: Rc::clone(&backdrop),
        paint: None,
        exclude: numbers(&[window.windowNumber(), backdrop.number()]),
    };
    let mut steps = vec![Step::WaitMenus(1), Step::Pause(HOVER_WAIT)];
    steps.extend([Step::KeyRead(KEY_DOWN_ARROW); 4]);
    steps.extend([
        Step::KeyRead(KEY_I),
        Step::KeyTo(1),
        Step::KeyRead(KEY_RIGHT_ARROW),
        Step::Pause(HOVER_WAIT),
        Step::KeyRead(KEY_LEFT_ARROW),
        Step::KeyRead(KEY_ESCAPE),
        Step::Cancel,
    ]);
    let script = Script::new(ctx, Some(menu.clone()), steps);
    for (k, v) in pop_up(session, &menu, &content, script) {
        t.insert(k, v);
    }
    window.orderOut(None);
    window.close();
    t
}

/// The specimens pass's menu (run E): per appearance the menus pass's
/// plain_3 case in its key state alone, the second of three items
/// highlighted by the Down key and captured as there.
pub(super) fn highlighted_row_table(session: &Session<'_>) -> Table {
    one_menu_table(
        session,
        Case::Three,
        "menu",
        &State::Key.steps(Case::Three),
        &format!(
            "Down posted until item index {ROW_2} is highlighted, {} ms, then captured as there: {}",
            HOVER_WAIT.as_millis(),
            shots::pair_text(),
        ),
    )
}

/// The menus whose text and arrow are read larger than the runner's screen
/// shows them: the section header's and the submenu's, at rest, each
/// captured as the menus pass captures it and its windows' views drawn at
/// every scale of `RENDER_SCALES`.
pub(super) fn scales_table(session: &Session<'_>) -> Table {
    let steps = [
        Step::WaitMenus(1),
        Step::Pause(HOVER_WAIT),
        Step::Capture("rest"),
        Step::Render,
        Step::Cancel,
    ];
    let how = format!(
        "{} ms, then captured as there ({}) and, while it tracks, per visible window of NSApp whose class name holds Menu its frame view drawn with cacheDisplayInRect:toBitmapImageRep: into bitmaps of {RENDER_SCALES:?} pixels a point (renders: at_<scale>, <appearance>/<menu>-views-w<n>-<scale>.png; text: every view under it, a text's string, colour and font): what the views draw themselves, without the window's material",
        HOVER_WAIT.as_millis(),
        shots::pair_text(),
    );
    let mut t = Table::new();
    for case in [Case::SectionHeader, Case::Submenu] {
        out::put_table(
            &mut t,
            case.name(),
            one_menu_table(session, case, case.name(), &steps, &how),
        );
    }
    t
}

/// The menu of `case` popped up over a window of its own, per appearance,
/// its script `steps`, which `how` says; its files begin with `stem`.
fn one_menu_table(
    session: &Session<'_>,
    case: Case,
    stem: &str,
    steps: &[Step],
    how: &str,
) -> Table {
    let mut t = Table::new();
    let mtm = session.mtm;
    out::put(
        &mut t,
        "method",
        out::text(format!(
            "a titled window as the menus pass's (content {} from {}) made key; per appearance the menus pass's menu of {} popped up at {} in its content view as that pass pops it, {how}",
            rect_text(NSRect::new(NSPoint::new(0.0, 0.0), WINDOW_FRAME.size)),
            point_text(WINDOW_FRAME.origin),
            case.setup(),
            point_text(POP_AT),
        )),
    );
    let window = match ffi::titled_window(mtm, WINDOW_FRAME) {
        Ok(window) => window,
        Err(reason) => {
            out::put(&mut t, "error", out::unavailable(reason));
            return t;
        }
    };
    window.setTitle(&ns(""));
    let (Some(content), Ok(backdrop), Some(menu)) = (
        window.contentView(),
        Backdrop::new(mtm),
        build_menu(mtm, case),
    ) else {
        out::put(
            &mut t,
            "error",
            out::unavailable("no content view, backdrop or menu"),
        );
        return t;
    };
    let backdrop = Rc::new(backdrop);
    session.present(&window, &mut t);
    for (key, name, appearance) in shots::appearances() {
        let Some(appearance) = appearance else {
            out::put(
                &mut t,
                key,
                out::unavailable(format!("appearanceNamed({name}) is nil")),
            );
            continue;
        };
        window.setAppearance(Some(&appearance));
        session.settle(&window, SETTLE_STEPS);
        let mut per = Table::new();
        park(session, &window, &content, &mut per);
        session.header(&mut per, &window);
        let ctx = Ctx {
            primary_height: session.primary_height,
            dir: session.out_dir.join(key),
            rel: key.to_owned(),
            stem: stem.to_owned(),
            backdrop: Rc::clone(&backdrop),
            paint: None,
            exclude: numbers(&[window.windowNumber(), backdrop.number()]),
        };
        let script = Script::new(ctx, Some(menu.clone()), steps.to_vec());
        for (k, v) in pop_up(session, &menu, &content, script) {
            per.insert(k, v);
        }
        out::put_table(&mut t, key, per);
    }
    window.setAppearance(None);
    window.orderOut(None);
    window.close();
    t
}

fn method_text() -> String {
    format!(
        "a titled window (empty title, content {} from {}) made key, the application active; per appearance (the window's appearance set) and case an NSMenu (autoenablesItems NO, its items enabled, no action) popped up with popUpMenuPositioningItem:nil atLocation:{} inView: the content view, once per state; before each the cursor parked at {} in the content view (clear of every menu); a repeating NSTimer every {} ms in the run loop's common modes runs the state's script while the menu tracks: wait for the probe's menu windows (CGWindowListCopyWindowInfo, on screen, the probe's own but its window and the backdrop; menus_shown_after_ms), {} ms, then rest: capture; hover: scan (the cursor warped and a mouse-moved posted every {SCAN_STEP} pt down the first menu window's middle, highlightedItem read {} ms after each: scan_rows [item index or -1, from, to] in pt below the window's top), move onto item 2's row, {} ms, capture; key: Down posted until highlightedItem is item 2 (at most {KEY_TRIES}, highlighted_after_each_down), {} ms, capture; submenu_open (the submenu case): scan, move onto item 1, then onto the More row and the menu windows polled each tick until a second is listed (menu_hover_open_ms), capture; click (plain_4): scan, move onto item 2, a mouse-down and {} ms later a mouse-up there, then the pixel at the row's middle sampled every tick for {} ms with a one-point CGWindowListCreateImage (flash_after_mouseUp: [ms after the mouse-up, #rrggbbaa] at each change); every other state ends with cancelTracking; capture: highlightedItem, NSMenu size, the windows (number, layer, name, alpha, Quartz bounds) and per menu window a pair ({}) as <appearance>/<case>-<state>-<capture>-w<n>-over-black.png and -over-white.png and its own screencapture -l with its shadow (-window.png); after the tracking ends the menu windows polled every 5 ms for {} ms (close_samples: [ms after cancelTracking or the mouse-up, count, number@alpha]; closed_after_ms); the pop-up button ({} in the content view, items Item 1 to Item 3, Item 2 selected) pressed with a posted mouse-down at its centre, its menu captured while it tracks, cancelTracking, the mouse-up; the combo box ({}, items Item 1 to Item 8) clicked 8 pt in from its right edge, its list's window captured, Escape posted; a watchdog thread posts Escape to the probe's process where a session has not ended {} s after it began. Run C changes and adds: the case narrow (one item \"I\", rest only); section_header's API check asks the metaclass (respondsToSelector: of the class method sectionHeaderWithTitle:), and sectionHeaderWithTitle_checks records the metaclass's answer, the class's instance answer (the earlier check) and class_getClassMethod; a click's mouse-up is posted by a watching thread {} ms after the mouse-down (the main thread no longer posts it), and that thread, or one started right after cancelTracking, lists the probe's windows but the window and the backdrop (number@alpha) and, after a click, reads the screen's pixel at the click point, every {} ms (a sleep between readings) for {} ms, keeping each change with the ms since the thread started (watch_thread: mouseUp_made, mouseUp_ms, samples); the combo box's list is captured with the backdrop ordered just below the list's window at the layer the window server lists for it. Run D changes and adds: the combo box at {} (run C's y 60 put its list below the window), and its list captured over the window's content painted (an NSBox of the content view's bounds added last to it, filled with colorWithSRGBRed:green:blue:alpha: of 0 and then 255 in each channel, shown and drawn as the dialogs pass paints a sheet's parent; region_inside_window_content says whether the region lies inside the content view), not over a backdrop window; in the icon case each capture also lists NSApp's visible windows whose class name holds Menu (app_menu_windows: class, frame and every view under the frame view, an image view's image size among them). Run F adds the case file_icon, lists those windows for it and for the shortcuts, disabled, section_header and subtitle_badge cases too, and adds to each window text: every view under its frame view, and of a text field or view its string, its text colour resolved in sRGB under its own effective appearance, and its font (size and weight among its reads)",
        rect_text(NSRect::new(NSPoint::new(0.0, 0.0), WINDOW_FRAME.size)),
        point_text(WINDOW_FRAME.origin),
        point_text(POP_AT),
        point_text(PARK_AT),
        TICK * 1000.0,
        HOVER_WAIT.as_millis(),
        EVENT_WAIT.as_millis(),
        HOVER_WAIT.as_millis(),
        HOVER_WAIT.as_millis(),
        EVENT_WAIT.as_millis(),
        FLASH_LIMIT.as_millis(),
        shots::pair_text(),
        CLOSE_LIMIT.as_millis(),
        rect_text(POPUP_FRAME),
        rect_text(COMBO_FRAME),
        SCRIPT_LIMIT.saturating_add(WATCHDOG_MARGIN).as_secs(),
        EVENT_WAIT.as_millis(),
        WATCH_STEP.as_millis(),
        WATCH_LIMIT.as_millis(),
        rect_text(COMBO_FRAME),
    )
}
