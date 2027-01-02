//! The keys cases (`--button-pass --remaining keys-…`): what AppKit's own
//! list, tree, source list, menu, pop-up button, combo box and text field do
//! with each key and press of a table of trials. One driver runs them all: a
//! timer in the run loop's common modes (it fires while a table, a menu or a
//! button tracks the mouse too) posts a trial's events one after the other
//! and reads the control's state every `TICK`. A press, from its mouse-down
//! to its mouse-up, is posted from a second thread: AppKit's tracking of a
//! press on a menu's item holds the timer (MENUS-6.3). A third lists the
//! menus' windows, which the timer misses while a closing menu holds the
//! main thread (MAC-23.3).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use objc2::rc::{Retained, autoreleasepool};
use objc2::{MainThreadMarker, MainThreadOnly, Message};
use objc2_app_kit::{
    NSApplication, NSBezelStyle, NSButton, NSButtonType, NSComboBox, NSControl, NSControlSize,
    NSEvent, NSEventType, NSMenu, NSMenuItem, NSOutlineView, NSPopUpButton, NSResponder,
    NSScrollView, NSSegmentedControl, NSSlider, NSSwitch, NSTableCellView, NSTableColumn,
    NSTableView, NSTableViewStyle, NSTextField, NSUserInterfaceLayoutDirection, NSView, NSWindow,
};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventFlags, CGEventTapLocation, CGEventType, CGMouseButton,
    CGScrollEventUnit, CGWarpMouseCursorPosition,
};
use objc2_foundation::{NSIndexSet, NSPoint, NSRange, NSRect, NSSize};
use toml::{Table, Value};

use super::trials::{Bounds, TYPE_BISECTIONS, TYPE_REST, Typed, close, titled};
use super::{
    CARET_AT, FIELD_TEXT, KEY_A, KEY_B, KEY_DOWN, KEY_E, KEY_END, KEY_ESCAPE, KEY_HOME, KEY_LEFT,
    KEY_PAGE_DOWN, KEY_PAGE_UP, KEY_RIGHT, KEY_SPACE, KEY_UP, KEY_X, ROWS, click_rest, clip_y,
    first_responder, list_in, pump_for, pump_with, quartz_in, range_value, row_point, watchdog,
};
use crate::macos::buttons::controls::remaining::segmented;
use crate::macos::buttons::tree::holds;
use crate::macos::buttons::{Parking, Pass, park_text};
use crate::macos::layer::hex;
use crate::macos::shots;
use crate::macos::{SETTLE_STEPS, control_common, ffi, ns, rect, rect_text};
use crate::out;

/// More virtual key codes (HIToolbox's Events.h).
const KEY_C: u16 = 0x08;
const KEY_RETURN: u16 = 0x24;
const KEY_TAB: u16 = 0x30;
const KEY_KEYPAD_ENTER: u16 = 0x4C;
const KEY_F4: u16 = 0x76;

const NO: CGEventFlags = CGEventFlags(0);
const SHIFT: CGEventFlags = CGEventFlags::MaskShift;
const CMD: CGEventFlags = CGEventFlags::MaskCommand;
const OPT: CGEventFlags = CGEventFlags::MaskAlternate;
const SHIFT_CMD: CGEventFlags =
    CGEventFlags(CGEventFlags::MaskShift.0 | CGEventFlags::MaskCommand.0);

/// Every window's content, and in it: the list's frame, the view whose
/// context menu a right press opens, the pop-up and the pull-down button's
/// frame, the combo box's or the text field's, that of a second text field,
/// and the empty point beside each. In a right-to-left process the menus'
/// controls and point are mirrored, so that a submenu has room on the left.
const CONTENT: NSSize = NSSize::new(400.0, 320.0);
const LIST_FRAME: NSRect = NSRect::new(NSPoint::new(40.0, 60.0), NSSize::new(320.0, 220.0));
const LIST_BESIDE: NSPoint = NSPoint::new(20.0, 200.0);
const VIEW_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 180.0), NSSize::new(100.0, 100.0));
const BUTTON_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 200.0), NSSize::new(140.0, 24.0));
const TEXT_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 200.0), NSSize::new(160.0, 26.0));
const OTHER_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 260.0), NSSize::new(160.0, 22.0));
const MENU_BESIDE: NSPoint = NSPoint::new(360.0, 280.0);

/// How far in from its right edge a pressed row's pixel is read, clear of
/// its text.
const ROW_PIXEL_INSET: f64 = 40.0;

/// The menus' items: "b" begins bravo and beta, "be" beta, "e" echo.
const MENU_ITEMS: [&str; 6] = ["alpha", "bravo", "beta", "charlie", "delta", "echo"];
const WITH_SUBMENU: &str = "charlie";
const DISABLED: &str = "delta";
const SUBMENU_ITEMS: [&str; 2] = ["kilo", "lima"];

/// The pop-up button's chosen item before each trial; the combo box's items,
/// Item 1 to Item 8, and the index of the chosen one.
const CHOSEN: &str = "beta";
const COMBO_ITEMS: u32 = 8;
const COMBO_CHOSEN: isize = 2;

/// The slider's range, from 0, half of it its value before each trial, and
/// how far along it its groove is pressed; the two-column table's headers.
const SLIDER_MAX: f64 = 100.0;
const GROOVE_AT: f64 = 0.8;
const COLUMNS: [&str; 2] = ["Name", "Kind"];

/// The timer's interval in seconds, the pause between two listings of the
/// windows, how long a key's effect is watched where the trial names no
/// other time, and how long what may close a menu is: single closes took up
/// to 763 ms (MAC-23.3).
const TICK: f64 = 0.005;
const LIST_STEP: Duration = Duration::from_millis(5);
const KEY_WAIT: Duration = Duration::from_millis(400);
const CLOSE_MS: u64 = 1200;

/// How often a trial is run at most: one that shows no change is run twice
/// even where nothing fails.
const TRIES: u32 = 4;

/// The settling time after a trial's start state is set, the longest a whole
/// trial takes, the longest its menu takes to leave the screen, and the time
/// after which a case begins no new trial, inside the 1800 s the workflow
/// gives it.
const START_WAIT: Duration = Duration::from_millis(150);
const TRIAL_LIMIT: Duration = Duration::from_secs(15);
const GONE_LIMIT: Duration = Duration::from_millis(1500);
const CASE_LIMIT: Duration = Duration::from_secs(1620);

/// The pauses between "b" and "e", in milliseconds, before the halving.
const PAUSES_MS: [u64; 7] = [200, 500, 1000, 1500, 2000, 3000, 4000];

/// The state's entries that no event is judged by: both can change late, by
/// what an earlier event began.
const PIXEL: &str = "pressed_row_pixel";
const FULL: &str = "menu_windows_at_full_alpha";

// ── The table of trials ─────────────────────────────────────────────────────

/// Where a mouse event goes: a row's or a menu item's middle, the control's
/// own, the empty point beside it, or a part of the control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Row(usize),
    Item(&'static str),
    Control,
    Beside,
    /// A column's header.
    Header(usize),
    /// The slider's groove, `GROOVE_AT` of its width along.
    Groove,
    /// A tree's first row: its arrow's middle, the pixel so many from the
    /// row's leading end half-way down it, and the pixel so many below its
    /// top at the arrow's middle.
    Arrow,
    Along(u16),
    Below(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mouse {
    Move,
    Down,
    Drag,
    Up,
    RightDown,
    RightDrag,
    RightUp,
    MiddleDown,
    MiddleUp,
}

impl Mouse {
    fn event(self) -> (CGEventType, CGMouseButton) {
        match self {
            Mouse::Move => (CGEventType::MouseMoved, CGMouseButton::Left),
            Mouse::Down => (CGEventType::LeftMouseDown, CGMouseButton::Left),
            Mouse::Drag => (CGEventType::LeftMouseDragged, CGMouseButton::Left),
            Mouse::Up => (CGEventType::LeftMouseUp, CGMouseButton::Left),
            Mouse::RightDown => (CGEventType::RightMouseDown, CGMouseButton::Right),
            Mouse::RightDrag => (CGEventType::RightMouseDragged, CGMouseButton::Right),
            Mouse::RightUp => (CGEventType::RightMouseUp, CGMouseButton::Right),
            Mouse::MiddleDown => (CGEventType::OtherMouseDown, CGMouseButton::Center),
            Mouse::MiddleUp => (CGEventType::OtherMouseUp, CGMouseButton::Center),
        }
    }

    /// What lets go of the button this event leaves held, `None` where it
    /// leaves none.
    fn release(self) -> Option<Mouse> {
        match self {
            Mouse::Down | Mouse::Drag => Some(Mouse::Up),
            Mouse::RightDown | Mouse::RightDrag => Some(Mouse::RightUp),
            Mouse::MiddleDown => Some(Mouse::MiddleUp),
            Mouse::Move | Mouse::Up | Mouse::RightUp | Mouse::MiddleUp => None,
        }
    }

    fn lets_go(self) -> bool {
        matches!(self, Mouse::Up | Mouse::RightUp | Mouse::MiddleUp)
    }
}

/// An event as the application takes it out of its queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arrival {
    Key(u16),
    KeyUp(u16),
    Press(Mouse),
    Wheel,
}

impl Arrival {
    fn of(event: &NSEvent) -> Option<Self> {
        match event.r#type() {
            NSEventType::KeyDown => Some(Arrival::Key(event.keyCode())),
            NSEventType::KeyUp => Some(Arrival::KeyUp(event.keyCode())),
            NSEventType::LeftMouseDown => Some(Arrival::Press(Mouse::Down)),
            NSEventType::RightMouseDown => Some(Arrival::Press(Mouse::RightDown)),
            NSEventType::OtherMouseDown => Some(Arrival::Press(Mouse::MiddleDown)),
            NSEventType::ScrollWheel => Some(Arrival::Wheel),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Act {
    Key(&'static str, u16, CGEventFlags),
    /// A key pressed (true) or let go alone.
    Half(&'static str, u16, bool),
    Mouse(Mouse, Place, CGEventFlags),
    /// Lines of the wheel, over the control.
    Wheel(i32),
}

impl Act {
    fn text(self) -> String {
        match self {
            Act::Key(name, _, _) => name.to_owned(),
            Act::Half(name, _, true) => format!("{name} down"),
            Act::Half(name, _, false) => format!("{name} up"),
            Act::Mouse(mouse, place, NO) => format!("{mouse:?} {place:?}"),
            Act::Mouse(mouse, place, flags) => format!("{mouse:?} {place:?} flags {}", flags.0),
            Act::Wheel(lines) => format!("wheel {lines}"),
        }
    }

    /// What the application takes out of its queue for it, `None` where that
    /// is not looked for.
    fn arrival(self) -> Option<Arrival> {
        match self {
            Act::Key(_, code, _) | Act::Half(_, code, true) => Some(Arrival::Key(code)),
            // A control that tracks a key may take its key-up itself.
            Act::Half(_, _, false) => None,
            Act::Mouse(mouse @ (Mouse::Down | Mouse::RightDown | Mouse::MiddleDown), _, _) => {
                Some(Arrival::Press(mouse))
            }
            Act::Mouse(..) => None,
            Act::Wheel(_) => Some(Arrival::Wheel),
        }
    }
}

/// What a step must have reached at its end for the ones after it to say
/// anything; where it has not, the run fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Want {
    Any,
    /// The one selected row, or the highlighted item.
    On(&'static str),
    Menu,
    Submenu,
}

/// One event, how long what it does is watched, and what it must reach.
/// Inside a press only its last step's `want` is asked.
#[derive(Clone, Copy, Debug)]
struct Step {
    act: Act,
    wait: Duration,
    want: Want,
}

impl Step {
    fn wait(self, ms: u64) -> Self {
        Step {
            wait: Duration::from_millis(ms),
            ..self
        }
    }

    fn want(self, want: Want) -> Self {
        Step { want, ..self }
    }
}

fn key_with(name: &'static str, code: u16, flags: CGEventFlags) -> Step {
    Step {
        act: Act::Key(name, code, flags),
        wait: KEY_WAIT,
        want: Want::Any,
    }
}

fn key(name: &'static str, code: u16) -> Step {
    key_with(name, code, NO)
}

fn mouse_with(mouse: Mouse, place: Place, flags: CGEventFlags, wait_ms: u64) -> Step {
    Step {
        act: Act::Mouse(mouse, place, flags),
        wait: Duration::from_millis(wait_ms),
        want: Want::Any,
    }
}

fn mouse(mouse: Mouse, place: Place, wait_ms: u64) -> Step {
    mouse_with(mouse, place, NO, wait_ms)
}

/// One trial: the rows selected before (a list's), whether it types letters
/// (the pause before it is then longer than any AppKit may keep a word for),
/// and its steps.
#[derive(Clone, Debug)]
struct Trial {
    name: String,
    start: Vec<usize>,
    letters: bool,
    steps: Vec<Step>,
}

fn trial(name: &str, start: &[usize], steps: Vec<Step>) -> Trial {
    Trial {
        name: name.to_owned(),
        start: start.to_vec(),
        letters: false,
        steps,
    }
}

/// `open`, then `steps`.
fn after(open: &[Step], steps: &[Step]) -> Vec<Step> {
    open.iter().chain(steps).copied().collect()
}

/// A trial of one key for each row: name, key, flags.
fn one_key_trials(open: &[Step], keys: &[(&'static str, u16, CGEventFlags)]) -> Vec<Trial> {
    keys.iter()
        .map(|(name, code, flags)| {
            let step = key_with(name, *code, *flags).wait(CLOSE_MS);
            trial(name, &[], after(open, &[step]))
        })
        .collect()
}

/// A click on row 12, which fixes the end a Shift range keeps.
fn click_on_12() -> [Step; 2] {
    [
        mouse(Mouse::Down, Place::Row(12), 60),
        mouse(Mouse::Up, Place::Row(12), 700).want(Want::On("lima")),
    ]
}

/// A list's one-key trials: name, the rows selected before, key and flags.
/// Command and Control with Space are the system's own shortcuts.
const LIST_KEYS: [(&str, &[usize], u16, CGEventFlags); 35] = [
    ("up_at_first", &[0], KEY_UP, NO),
    ("down_at_last", &[23], KEY_DOWN, NO),
    ("up_none_selected", &[], KEY_UP, NO),
    ("down_none_selected", &[], KEY_DOWN, NO),
    ("home", &[12], KEY_HOME, NO),
    ("end", &[12], KEY_END, NO),
    ("page_up", &[12], KEY_PAGE_UP, NO),
    ("page_down", &[12], KEY_PAGE_DOWN, NO),
    ("command_up", &[12], KEY_UP, CMD),
    ("command_down", &[12], KEY_DOWN, CMD),
    ("command_home", &[12], KEY_HOME, CMD),
    ("command_end", &[12], KEY_END, CMD),
    ("command_page_up", &[12], KEY_PAGE_UP, CMD),
    ("command_page_down", &[12], KEY_PAGE_DOWN, CMD),
    ("option_up", &[12], KEY_UP, OPT),
    ("option_down", &[12], KEY_DOWN, OPT),
    ("shift_home", &[12], KEY_HOME, SHIFT),
    ("shift_end", &[12], KEY_END, SHIFT),
    ("shift_page_up", &[12], KEY_PAGE_UP, SHIFT),
    ("shift_page_down", &[12], KEY_PAGE_DOWN, SHIFT),
    ("shift_command_up", &[12], KEY_UP, SHIFT_CMD),
    ("shift_command_down", &[12], KEY_DOWN, SHIFT_CMD),
    ("space", &[12], KEY_SPACE, NO),
    ("space_none_selected", &[], KEY_SPACE, NO),
    ("shift_space", &[12], KEY_SPACE, SHIFT),
    ("return", &[12], KEY_RETURN, NO),
    ("return_none_selected", &[], KEY_RETURN, NO),
    ("shift_return", &[12], KEY_RETURN, SHIFT),
    ("keypad_enter", &[12], KEY_KEYPAD_ENTER, NO),
    ("left", &[12], KEY_LEFT, NO),
    ("right", &[12], KEY_RIGHT, NO),
    ("space_three_selected", &[2, 3, 4], KEY_SPACE, NO),
    ("down_three_selected", &[2, 3, 4], KEY_DOWN, NO),
    ("up_three_selected", &[2, 3, 4], KEY_UP, NO),
    ("escape", &[12], KEY_ESCAPE, NO),
];

/// A list's trials; those of several selected rows only where it allows
/// them.
fn list_trials(several: bool) -> Vec<Trial> {
    use Mouse::{Down, Drag, MiddleDown, MiddleUp, RightDown, RightUp, Up};
    use Place::{Beside, Row};
    let shift_down = key_with("shift_down", KEY_DOWN, SHIFT);
    let shift_up = key_with("shift_up", KEY_UP, SHIFT);
    let mut all: Vec<Trial> = LIST_KEYS
        .iter()
        .map(|(name, start, code, flags)| {
            let step = key_with(name, *code, *flags);
            let steps = if *flags == SHIFT || *flags == SHIFT_CMD {
                after(&click_on_12(), &[step])
            } else {
                vec![step]
            };
            trial(name, start, steps)
        })
        .collect();
    all.extend([
        trial(
            "pages_from_first",
            &[0],
            vec![
                key("page_down", KEY_PAGE_DOWN),
                key("page_down", KEY_PAGE_DOWN),
                key("page_up", KEY_PAGE_UP),
            ],
        ),
        trial(
            "shift_past_the_anchor",
            &[12],
            after(
                &click_on_12(),
                &[shift_down, shift_down, shift_up, shift_up, shift_up],
            ),
        ),
        trial(
            "press_held",
            &[0],
            vec![mouse(Down, Row(4), 600), mouse(Up, Row(4), 900)],
        ),
        trial(
            "press_short",
            &[0],
            vec![mouse(Down, Row(4), 30), mouse(Up, Row(4), 900)],
        ),
        trial(
            "press_on_one_of_three",
            &[2, 3, 4],
            vec![mouse(Down, Row(3), 600), mouse(Up, Row(3), 900)],
        ),
        trial(
            "press_dragged_over_rows",
            &[0],
            vec![
                mouse(Down, Row(4), 300),
                mouse(Drag, Row(5), 300),
                mouse(Drag, Row(6), 300),
                mouse(Up, Row(6), 600),
            ],
        ),
        trial(
            "press_dragged_off_the_list",
            &[0],
            vec![
                mouse(Down, Row(4), 300),
                mouse(Drag, Beside, 300),
                mouse(Up, Beside, 600),
            ],
        ),
        trial(
            "shift_clicks",
            &[0],
            vec![
                mouse(Down, Row(2), 30),
                mouse(Up, Row(2), 900),
                mouse_with(Down, Row(5), SHIFT, 30),
                mouse_with(Up, Row(5), SHIFT, 900),
                mouse_with(Down, Row(1), SHIFT, 30),
                mouse_with(Up, Row(1), SHIFT, 900),
            ],
        ),
        trial(
            "command_clicks",
            &[0],
            vec![
                mouse_with(Down, Row(4), CMD, 300),
                mouse_with(Up, Row(4), CMD, 900),
                mouse_with(Down, Row(4), CMD, 300),
                mouse_with(Up, Row(4), CMD, 900),
            ],
        ),
        trial(
            "right_press",
            &[0],
            vec![mouse(RightDown, Row(4), 400), mouse(RightUp, Row(4), 600)],
        ),
        trial(
            "middle_press",
            &[0],
            vec![mouse(MiddleDown, Row(4), 400), mouse(MiddleUp, Row(4), 600)],
        ),
    ]);
    all.retain(|t| several || t.start.len() <= 1);
    all
}

/// A right press on a row of a list that has a context menu.
fn right_with_menu() -> Trial {
    trial(
        "right_press",
        &[0],
        vec![
            mouse(Mouse::RightDown, Place::Row(4), 60),
            mouse(Mouse::RightUp, Place::Row(4), 600).want(Want::Menu),
            key("escape", KEY_ESCAPE).wait(CLOSE_MS),
        ],
    )
}

/// A tree's own keys, its first row the one with children, closed; each
/// trial leaves it closed.
fn tree_trials(several: bool) -> Vec<Trial> {
    let (left, right) = (key("left", KEY_LEFT), key("right", KEY_RIGHT));
    let mut all = list_trials(several);
    all.extend([
        trial(
            "left_and_right",
            &[0],
            vec![
                left,
                right,
                right,
                key("down", KEY_DOWN),
                right,
                left,
                left,
                left,
            ],
        ),
        trial(
            "option_right",
            &[0],
            vec![
                key_with("option_right", KEY_RIGHT, OPT),
                key_with("option_left", KEY_LEFT, OPT),
                left,
            ],
        ),
        trial(
            "space_on_a_parent",
            &[0],
            vec![key("space", KEY_SPACE), left],
        ),
        trial(
            "return_on_a_parent",
            &[0],
            vec![key("return", KEY_RETURN), left],
        ),
    ]);
    all
}

/// The trial `n` of the letters: "b", `pause_ms`, then "e", after `letters`'
/// steps. In a menu, whose keys the application does not see, "b" must
/// choose bravo, as it does there (F2I-11.2); in a list choosing nothing is
/// an answer.
fn letter_trial(letters: &Letters, n: usize, pause_ms: u64) -> Trial {
    let b = key("b", KEY_B).wait(pause_ms);
    let (start, b): (&[usize], Step) = if letters.in_menu {
        (&[], b.want(Want::On("bravo")))
    } else {
        (&[0], b)
    };
    let mut t = trial(
        &format!("b_then_e_{n}_after_{pause_ms}_ms"),
        start,
        after(&letters.open, &[b, key("e", KEY_E)]),
    );
    t.letters = true;
    t
}

/// An open menu's keys, after `open`. The letters "a" and "c" bring the
/// highlight to the first item and to the one with the submenu.
fn menu_key_trials(open: &[Step]) -> Vec<Trial> {
    let first = key("a", KEY_A).want(Want::On("alpha"));
    let parent = key("c", KEY_C).want(Want::On(WITH_SUBMENU));
    let (up, down) = (key("up", KEY_UP), key("down", KEY_DOWN));
    let left = key("left", KEY_LEFT).wait(CLOSE_MS);
    let right = key("right", KEY_RIGHT).wait(CLOSE_MS);
    let escape = key("escape", KEY_ESCAPE).wait(CLOSE_MS);
    let space = key("space", KEY_SPACE).wait(CLOSE_MS);
    let enter = key("return", KEY_RETURN).wait(CLOSE_MS);
    let rows: [(&str, &[Step]); 20] = [
        ("up_twice", &[up, up]),
        ("up_at_first", &[first, up, up]),
        (
            "down_at_last",
            &[key("e", KEY_E).want(Want::On("echo")), down],
        ),
        ("home", &[parent, key("home", KEY_HOME)]),
        ("end", &[first, key("end", KEY_END)]),
        ("page_up", &[parent, key("page_up", KEY_PAGE_UP)]),
        ("page_down", &[first, key("page_down", KEY_PAGE_DOWN)]),
        ("left_and_right_on_an_item", &[first, left, right]),
        (
            "right_on_a_submenus_item",
            &[parent, right, down, left, left],
        ),
        (
            "left_on_a_submenus_item",
            &[parent, left, down, right, right],
        ),
        (
            "escape_in_a_submenu",
            &[parent, right.want(Want::Submenu), escape],
        ),
        ("return_on_a_submenus_item", &[parent, enter]),
        ("space_on_a_submenus_item", &[parent, space]),
        ("return_on_an_item", &[first, enter]),
        (
            "command_return_on_an_item",
            &[
                first,
                key_with("command_return", KEY_RETURN, CMD).wait(CLOSE_MS),
            ],
        ),
        (
            "keypad_enter_on_an_item",
            &[first, key("keypad_enter", KEY_KEYPAD_ENTER).wait(CLOSE_MS)],
        ),
        ("space_on_an_item", &[first, space]),
        (
            "tab_on_an_item",
            &[first, key("tab", KEY_TAB).wait(CLOSE_MS)],
        ),
        ("f4", &[first, key("f4", KEY_F4).wait(CLOSE_MS)]),
        (
            "option_down",
            &[first, key_with("option_down", KEY_DOWN, OPT).wait(CLOSE_MS)],
        ),
    ];
    rows.into_iter()
        .map(|(name, steps)| trial(name, &[], after(open, steps)))
        .collect()
}

/// An open menu's presses, after `open`, which leaves it open with no button
/// held.
fn menu_press_trials(open: &[Step]) -> Vec<Trial> {
    use Mouse::{Down, Drag, Move, Up};
    use Place::{Beside, Item};
    let onto = mouse(Move, Item("alpha"), 300).want(Want::On("alpha"));
    let rows: [(&str, &[Step]); 5] = [
        (
            "click_on_an_item",
            &[
                onto,
                mouse(Down, Item("alpha"), 400),
                mouse(Up, Item("alpha"), CLOSE_MS),
            ],
        ),
        (
            "press_on_an_item_let_go_beside",
            &[
                onto,
                mouse(Down, Item("alpha"), 300),
                mouse(Drag, Beside, 300),
                mouse(Up, Beside, CLOSE_MS),
            ],
        ),
        (
            "press_beside",
            &[mouse(Down, Beside, CLOSE_MS), mouse(Up, Beside, CLOSE_MS)],
        ),
        ("pointer_leaves", &[onto, mouse(Move, Beside, 600)]),
        (
            "pointer_from_a_submenus_item_to_another",
            &[
                mouse(Move, Item(WITH_SUBMENU), 900).want(Want::Submenu),
                mouse(Move, Item("alpha"), 2000),
            ],
        ),
    ];
    rows.into_iter()
        .map(|(name, steps)| trial(name, &[], after(open, steps)))
        .collect()
}

/// A menu opened by a button held down, dragged along and let go: `down`,
/// `drag` and `up` of the button that opens it.
fn held_trials(down: Mouse, drag: Mouse, up: Mouse) -> Vec<Trial> {
    use Place::{Beside, Control, Item};
    let open = mouse(down, Control, 500);
    let onto = mouse(drag, Item("alpha"), 300);
    vec![
        trial(
            "held_and_let_go_on_an_item",
            &[],
            vec![open, onto, mouse(up, Item("alpha"), CLOSE_MS)],
        ),
        trial(
            "held_and_let_go_beside",
            &[],
            vec![
                open,
                onto,
                mouse(drag, Beside, 300),
                mouse(up, Beside, CLOSE_MS),
            ],
        ),
        trial(
            "held_and_let_go_where_pressed",
            &[],
            vec![open.wait(1200), mouse(up, Control, CLOSE_MS)],
        ),
        trial(
            "short_click",
            &[],
            vec![mouse(down, Control, 40), mouse(up, Control, CLOSE_MS)],
        ),
    ]
}

/// The closed pop-up button's keys.
const CLOSED_KEYS: [(&str, u16, CGEventFlags); 12] = [
    ("closed_return", KEY_RETURN, NO),
    ("closed_keypad_enter", KEY_KEYPAD_ENTER, NO),
    ("closed_up", KEY_UP, NO),
    ("closed_option_up", KEY_UP, OPT),
    ("closed_home", KEY_HOME, NO),
    ("closed_end", KEY_END, NO),
    ("closed_page_up", KEY_PAGE_UP, NO),
    ("closed_page_down", KEY_PAGE_DOWN, NO),
    ("closed_left", KEY_LEFT, NO),
    ("closed_right", KEY_RIGHT, NO),
    ("closed_escape", KEY_ESCAPE, NO),
    ("closed_f4", KEY_F4, NO),
];

/// The combo box's keys with its list closed, and with it open.
const COMBO_CLOSED_KEYS: [(&str, u16, CGEventFlags); 13] = [
    ("closed_up", KEY_UP, NO),
    ("closed_option_up", KEY_UP, OPT),
    ("closed_f4", KEY_F4, NO),
    ("closed_page_up", KEY_PAGE_UP, NO),
    ("closed_page_down", KEY_PAGE_DOWN, NO),
    ("closed_return", KEY_RETURN, NO),
    ("closed_keypad_enter", KEY_KEYPAD_ENTER, NO),
    ("closed_escape", KEY_ESCAPE, NO),
    ("closed_tab", KEY_TAB, NO),
    ("closed_left", KEY_LEFT, NO),
    ("closed_right", KEY_RIGHT, NO),
    ("closed_home", KEY_HOME, NO),
    ("closed_end", KEY_END, NO),
];
const COMBO_OPEN_KEYS: [(&str, u16, CGEventFlags); 14] = [
    ("open_up", KEY_UP, NO),
    ("open_down", KEY_DOWN, NO),
    ("open_option_down", KEY_DOWN, OPT),
    ("open_f4", KEY_F4, NO),
    ("open_page_up", KEY_PAGE_UP, NO),
    ("open_page_down", KEY_PAGE_DOWN, NO),
    ("open_return", KEY_RETURN, NO),
    ("open_command_return", KEY_RETURN, CMD),
    ("open_escape", KEY_ESCAPE, NO),
    ("open_tab", KEY_TAB, NO),
    ("open_left", KEY_LEFT, NO),
    ("open_right", KEY_RIGHT, NO),
    ("open_home", KEY_HOME, NO),
    ("open_end", KEY_END, NO),
];

/// The text field's keys, its caret at `CARET_AT` before each.
const FIELD_KEYS: [(&str, u16, CGEventFlags); 13] = [
    ("page_up", KEY_PAGE_UP, NO),
    ("page_down", KEY_PAGE_DOWN, NO),
    ("command_up", KEY_UP, CMD),
    ("command_down", KEY_DOWN, CMD),
    ("command_page_up", KEY_PAGE_UP, CMD),
    ("command_page_down", KEY_PAGE_DOWN, CMD),
    ("shift_up", KEY_UP, SHIFT),
    ("shift_down", KEY_DOWN, SHIFT),
    ("shift_page_up", KEY_PAGE_UP, SHIFT),
    ("shift_page_down", KEY_PAGE_DOWN, SHIFT),
    ("return", KEY_RETURN, NO),
    ("keypad_enter", KEY_KEYPAD_ENTER, NO),
    ("tab", KEY_TAB, NO),
];

/// The controls that Space and Return are pressed on, and the slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Push,
    Check,
    Radio,
    Switch,
    Segments,
    Slider,
}

/// How long a key of a control is held, and watched once it is let go.
const HALF_MS: u64 = 600;

/// A control's trials: from each of its states Space and Return, pressed and
/// let go apart; the segments' also after the focus has moved, and the
/// slider its own.
fn control_trials(kind: Kind) -> Vec<Trial> {
    use Place::Groove;
    let halves = |name, code| {
        [true, false].map(|down| Step {
            act: Act::Half(name, code, down),
            wait: Duration::from_millis(HALF_MS),
            want: Want::Any,
        })
    };
    if kind == Kind::Slider {
        let keys = [
            ("up", KEY_UP),
            ("down", KEY_DOWN),
            ("home", KEY_HOME),
            ("end", KEY_END),
        ];
        let mut all: Vec<Trial> = keys
            .into_iter()
            .map(|(name, code)| trial(name, &[], vec![key(name, code)]))
            .collect();
        all.push(trial(
            "press_on_the_groove",
            &[],
            vec![
                mouse(Mouse::Down, Groove, HALF_MS),
                mouse(Mouse::Up, Groove, HALF_MS),
            ],
        ));
        return all;
    }
    let states: &[(&str, usize)] = match kind {
        Kind::Push => &[("", 0)],
        Kind::Segments => &[("_first_chosen", 0), ("_second_chosen", 1)],
        _ => &[("_off", 0), ("_on", 1)],
    };
    let mut all: Vec<Trial> = states
        .iter()
        .flat_map(|(state, start)| {
            [("space", KEY_SPACE), ("return", KEY_RETURN)].map(|(name, code)| {
                trial(
                    &format!("{name}{state}"),
                    &[*start],
                    halves(name, code).to_vec(),
                )
            })
        })
        .collect();
    if kind == Kind::Segments {
        for (name, step) in [
            ("right_then_space", key("right", KEY_RIGHT)),
            ("left_then_space", key("left", KEY_LEFT)),
        ] {
            let start = usize::from(name.starts_with("left"));
            let steps = after(&[step], &halves("space", KEY_SPACE));
            all.push(trial(name, &[start], steps));
        }
    }
    all
}

/// The keys case of the two-column table.
fn column_trials() -> Vec<Trial> {
    let press = |name, column| {
        let at = Place::Header(column);
        let steps = vec![mouse(Mouse::Down, at, 400), mouse(Mouse::Up, at, 600)];
        trial(name, &[4], steps)
    };
    let mut all = vec![press("first_header", 0), press("second_header", 1)];
    for (name, code) in [
        ("page_up", KEY_PAGE_UP),
        ("page_down", KEY_PAGE_DOWN),
        ("left", KEY_LEFT),
        ("right", KEY_RIGHT),
    ] {
        all.push(trial(name, &[4], vec![key(name, code)]));
    }
    all
}

/// The pixels pressed along a tree's first row: each of the first ones, and
/// some of the rest; and how many down it.
const ALONG: u16 = 36;
const ALONG_MORE: [u16; 4] = [48, 64, 96, 160];
const BELOW: u16 = 28;

/// Where a press on a tree's first row, a closed folder, counts, and when:
/// another row is selected before, so that a moved selection shows.
fn arrow_trials() -> Vec<Trial> {
    use Place::{Along, Arrow, Below, Beside};
    let press = |at, flags| {
        [
            mouse_with(Mouse::Down, at, flags, 300),
            mouse_with(Mouse::Up, at, flags, 700),
        ]
    };
    let mut all: Vec<Trial> = (0..ALONG)
        .chain(ALONG_MORE)
        .map(|n| trial(&format!("along_{n}"), &[2], press(Along(n), NO).to_vec()))
        .collect();
    all.extend(
        (0..BELOW).map(|n| trial(&format!("below_{n}"), &[2], press(Below(n), NO).to_vec())),
    );
    let (plain, option) = (press(Arrow, NO), press(Arrow, OPT));
    all.extend([
        trial("arrow_twice", &[2], after(&plain, &plain)),
        trial("arrow_of_the_selected_row", &[0], plain.to_vec()),
        trial("arrow_option", &[2], after(&option, &option)),
        trial(
            "arrow_option_then_twice",
            &[2],
            after(&option, &after(&plain, &plain)),
        ),
        trial(
            "arrow_twice_then_option",
            &[2],
            after(&after(&plain, &plain), &option),
        ),
        trial(
            "arrow_let_go_beside",
            &[2],
            vec![
                mouse(Mouse::Down, Arrow, 300),
                mouse(Mouse::Drag, Beside, 300),
                mouse(Mouse::Up, Beside, 700),
            ],
        ),
        trial(
            "arrow_left_and_reached_again",
            &[2],
            vec![
                mouse(Mouse::Down, Arrow, 300),
                mouse(Mouse::Drag, Beside, 300),
                mouse(Mouse::Drag, Arrow, 300),
                mouse(Mouse::Up, Arrow, 700),
            ],
        ),
    ]);
    all
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rows {
    Table,
    Tree,
    SourceList,
}

/// The control of a part of a case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Build {
    /// A list, with a context menu or none.
    List {
        rows: Rows,
        several: bool,
        menu: bool,
    },
    Context,
    PullDown,
    PopUp,
    Combo,
    Field,
    /// The text field, a second one holding the focus.
    FieldBeside,
    Control(Kind),
    /// A table of two columns with headers, whether a column can be selected.
    Columns {
        selectable: bool,
    },
    /// A tree whose first folder holds another.
    Arrow {
        source_list: bool,
    },
}

/// Letters to type: the steps that open the menu, and whether there is one.
struct Letters {
    open: Vec<Step>,
    in_menu: bool,
}

/// A part of a case: windows of its own with one control, its trials, and
/// its letters, where they are typed.
struct Part {
    name: &'static str,
    build: Build,
    trials: Vec<Trial>,
    letters: Option<Letters>,
}

/// The parts of the case `case`, none for a name that is no keys case.
fn parts(case: &str) -> Vec<Part> {
    use Place::Control;
    let by_key = [key("space", KEY_SPACE).wait(500).want(Want::Menu)];
    let by_right_click = [
        mouse(Mouse::RightDown, Control, 60),
        mouse(Mouse::RightUp, Control, 500).want(Want::Menu),
    ];
    let by_click = [
        mouse(Mouse::Down, Control, 40),
        mouse(Mouse::Up, Control, 500).want(Want::Menu),
    ];
    let menu_letters = |open: &[Step]| {
        Some(Letters {
            open: open.to_vec(),
            in_menu: true,
        })
    };
    match case {
        "keys-list" => list_parts(Rows::Table),
        "keys-tree" => list_parts(Rows::Tree),
        "keys-source-list" => list_parts(Rows::SourceList),
        "keys-menu" => {
            let mut trials = menu_key_trials(&by_right_click);
            trials.extend(menu_press_trials(&by_right_click));
            trials.extend(held_trials(
                Mouse::RightDown,
                Mouse::RightDrag,
                Mouse::RightUp,
            ));
            vec![
                Part {
                    name: "by_pointer",
                    build: Build::Context,
                    trials,
                    letters: menu_letters(&by_right_click),
                },
                Part {
                    name: "by_key",
                    build: Build::PullDown,
                    trials: menu_key_trials(&by_key),
                    letters: None,
                },
            ]
        }
        "keys-popup" => {
            let mut trials = one_key_trials(&[], &CLOSED_KEYS);
            for (name, lines) in [("closed_wheel_down", -1), ("closed_wheel_up", 1)] {
                let wheel = Step {
                    act: Act::Wheel(lines),
                    wait: KEY_WAIT,
                    want: Want::Any,
                };
                let steps = vec![mouse(Mouse::Move, Control, 200), wheel];
                trials.push(trial(name, &[], steps));
            }
            trials.extend(menu_key_trials(&by_key));
            trials.extend(menu_press_trials(&by_click));
            trials.extend(held_trials(Mouse::Down, Mouse::Drag, Mouse::Up));
            vec![Part {
                name: "popup",
                build: Build::PopUp,
                trials,
                letters: menu_letters(&by_key),
            }]
        }
        "keys-fields" => text_parts(),
        "keys-controls" => [
            ("push", Kind::Push),
            ("check", Kind::Check),
            ("radio", Kind::Radio),
            ("switch", Kind::Switch),
            ("segments", Kind::Segments),
            ("slider", Kind::Slider),
        ]
        .map(|(name, kind)| plain_part(name, Build::Control(kind), control_trials(kind)))
        .into(),
        "keys-columns" => [("columns", true), ("rows_only", false)]
            .map(|(name, selectable)| {
                plain_part(name, Build::Columns { selectable }, column_trials())
            })
            .into(),
        "keys-arrow" => [("plain", false), ("source_list", true)]
            .map(|(name, source_list)| {
                plain_part(name, Build::Arrow { source_list }, arrow_trials())
            })
            .into(),
        _ => Vec::new(),
    }
}

/// A part in which no letters are typed.
fn plain_part(name: &'static str, build: Build, trials: Vec<Trial>) -> Part {
    Part {
        name,
        build,
        trials,
        letters: None,
    }
}

/// A list's parts: one row at a time, several, and with a context menu.
fn list_parts(rows: Rows) -> Vec<Part> {
    let build = |several, menu| Build::List {
        rows,
        several,
        menu,
    };
    let trials = |several| {
        if rows == Rows::Table {
            list_trials(several)
        } else {
            tree_trials(several)
        }
    };
    vec![
        Part {
            name: "single",
            build: build(false, false),
            trials: trials(false),
            letters: Some(Letters {
                open: Vec::new(),
                in_menu: false,
            }),
        },
        Part {
            name: "several",
            build: build(true, false),
            trials: trials(true),
            letters: None,
        },
        Part {
            name: "with_menu",
            build: build(false, true),
            trials: vec![right_with_menu()],
            letters: None,
        },
    ]
}

/// The combo box's part and the text field's.
fn text_parts() -> Vec<Part> {
    use Place::Control;
    let open = [key("down", KEY_DOWN).wait(500).want(Want::Menu)];
    let mut combo = one_key_trials(&[], &COMBO_CLOSED_KEYS);
    combo.extend(one_key_trials(&open, &COMBO_OPEN_KEYS));
    combo.push(trial(
        "open_down_then_return",
        &[],
        after(
            &open,
            &[
                key("down", KEY_DOWN),
                key("return", KEY_RETURN).wait(CLOSE_MS),
            ],
        ),
    ));
    let mut field = one_key_trials(&[], &FIELD_KEYS);
    field.push(trial(
        "typed_then_return",
        &[],
        vec![key("x", KEY_X), key("return", KEY_RETURN)],
    ));
    field.push(trial(
        "click",
        &[],
        vec![
            mouse(Mouse::Down, Control, 60),
            mouse(Mouse::Up, Control, 600),
        ],
    ));
    vec![
        plain_part("combo", Build::Combo, combo),
        plain_part("field", Build::Field, field),
        plain_part(
            "field_beside",
            Build::FieldBeside,
            one_key_trials(&[], &[("tab_into_it", KEY_TAB, NO)]),
        ),
    ]
}

// ── The controls and their state ────────────────────────────────────────────

/// A window with the control of a part, and what its state is read from.
#[derive(Clone)]
struct Subject {
    window: Retained<NSWindow>,
    content: Retained<NSView>,
    control: Retained<NSView>,
    beside: NSPoint,
    list: Option<Retained<NSTableView>>,
    menu: Option<Retained<NSMenu>>,
    submenu: Option<Retained<NSMenu>>,
    popup: Option<Retained<NSPopUpButton>>,
    combo: Option<Retained<NSComboBox>>,
    /// The combo box or the text field, whose text and selection are read.
    text: Option<Retained<NSTextField>>,
    /// The text field that holds the focus where it is not the control.
    other: Option<Retained<NSTextField>>,
    live: Option<Live>,
    /// The tree whose arrow is pressed.
    outline: Option<Retained<NSOutlineView>>,
}

/// A control whose own value is read.
#[derive(Clone)]
enum Live {
    Button(Retained<NSButton>),
    Switch(Retained<NSSwitch>),
    Segments(Retained<NSSegmentedControl>),
    Slider(Retained<NSSlider>),
}

impl Live {
    fn of(pass: &Pass<'_>, kind: Kind) -> Result<Self, String> {
        let mtm = pass.mtm;
        let button = |kind, title| {
            let b = NSButton::new(mtm);
            b.setButtonType(kind);
            b.setTitle(&ns(title));
            b
        };
        Ok(match kind {
            Kind::Push => {
                let b = button(NSButtonType::MomentaryPushIn, "Button");
                b.setBezelStyle(NSBezelStyle::Push);
                Live::Button(b)
            }
            Kind::Check => Live::Button(button(NSButtonType::Switch, "Check")),
            Kind::Radio => Live::Button(button(NSButtonType::Radio, "Radio")),
            Kind::Switch => Live::Switch(NSSwitch::new(mtm)),
            Kind::Segments => Live::Segments(segmented(pass)?),
            Kind::Slider => {
                let s = NSSlider::new(mtm);
                s.setMinValue(0.0);
                s.setMaxValue(SLIDER_MAX);
                Live::Slider(s)
            }
        })
    }

    fn control(&self) -> &NSControl {
        match self {
            Live::Button(c) => c,
            Live::Switch(c) => c,
            Live::Segments(c) => c,
            Live::Slider(c) => c,
        }
    }

    /// Set the value a trial starts from: on or off, or the chosen segment,
    /// by `start`'s one number; the slider's is its middle.
    fn reset(&self, start: &[usize]) -> Result<(), String> {
        if let Live::Slider(s) = self {
            s.setDoubleValue(SLIDER_MAX / 2.0);
            return Ok(());
        }
        let [value] = start else {
            return Err("the trial names no one value to start from".to_owned());
        };
        let value = isize::try_from(*value).map_err(|e| e.to_string())?;
        match self {
            Live::Button(b) => b.setState(value),
            Live::Switch(s) => s.setState(value),
            Live::Segments(s) => s.setSelectedSegment(value),
            Live::Slider(_) => {}
        }
        Ok(())
    }

    fn reads(&self, t: &mut Table) {
        match self {
            Live::Button(b) => {
                out::put(t, "state", out::int_isize(b.state()));
                out::put(t, "highlighted", out::boolean(b.isHighlighted()));
            }
            Live::Switch(s) => {
                out::put(t, "state", out::int_isize(s.state()));
                out::put(t, "highlighted", out::boolean(s.isHighlighted()));
            }
            Live::Segments(s) => {
                out::put(t, "selected_segment", out::int_isize(s.selectedSegment()));
                out::put(t, "highlighted", out::boolean(s.isHighlighted()));
            }
            Live::Slider(s) => out::put(t, "doubleValue", out::float(s.doubleValue())),
        }
    }
}

/// Where the first row of `outline` is pressed for `place` (the view's own
/// coordinates), `None` for another place.
fn arrow_point(outline: &NSOutlineView, place: Place) -> Option<NSPoint> {
    let row = outline.rectOfRow(0);
    let arrow = outline.frameOfOutlineCellAtRow(0);
    let middle = NSPoint::new(
        (arrow.origin.x + arrow.size.width / 2.0).floor(),
        (row.origin.y + row.size.height / 2.0).floor(),
    );
    match place {
        Place::Arrow => Some(middle),
        Place::Along(n) => {
            let n = f64::from(n);
            let mirrored = outline.userInterfaceLayoutDirection()
                == NSUserInterfaceLayoutDirection::RightToLeft;
            let x = if mirrored {
                row.origin.x + row.size.width - 1.0 - n
            } else {
                row.origin.x + n
            };
            Some(NSPoint::new(x, middle.y))
        }
        Place::Below(n) => Some(NSPoint::new(middle.x, row.origin.y + f64::from(n))),
        _ => None,
    }
}

fn view(of: &NSView) -> Retained<NSView> {
    of.retain()
}

/// The name of row `row` of a list, or of a tree that is closed.
fn row_name(row: isize) -> Option<&'static str> {
    usize::try_from(row).ok().and_then(|r| ROWS.get(r)).copied()
}

/// The title of `menu`'s highlighted item, "none" where it has none.
fn highlighted(menu: &NSMenu) -> Value {
    menu.highlightedItem().map_or_else(
        || out::text("none"),
        |item| out::text(item.title().to_string()),
    )
}

pub(in crate::macos::buttons) fn direction_text(
    direction: NSUserInterfaceLayoutDirection,
) -> Value {
    out::text(
        if direction == NSUserInterfaceLayoutDirection::RightToLeft {
            "right to left"
        } else {
            "left to right"
        },
    )
}

/// The menus' items into `menu`: the submenu of the one that has one.
fn fill(mtm: MainThreadMarker, menu: &NSMenu) -> Retained<NSMenu> {
    let submenu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(""));
    for (menu, titles) in [
        (menu, MENU_ITEMS.as_slice()),
        (&*submenu, SUBMENU_ITEMS.as_slice()),
    ] {
        menu.setAutoenablesItems(false);
        for title in titles {
            let item = NSMenuItem::new(mtm);
            item.setTitle(&ns(title));
            item.setEnabled(*title != DISABLED);
            if *title == WITH_SUBMENU {
                item.setSubmenu(Some(&submenu));
            }
            menu.addItem(&item);
        }
    }
    submenu
}

/// A table of `ROWS` in two columns with headers in a scroll view at
/// `LIST_FRAME`. Its source is kept for the rest of the process.
fn columns_in(pass: &Pass<'_>, content: &NSView) -> Retained<NSTableView> {
    let mtm = pass.mtm;
    let width = (LIST_FRAME.size.width - 20.0) / 2.0;
    let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), LIST_FRAME);
    scroll.setHasVerticalScroller(true);
    let table = NSTableView::new(mtm);
    let ids = COLUMNS.map(ns);
    for (id, title) in ids.iter().zip(COLUMNS) {
        let column = NSTableColumn::initWithIdentifier(NSTableColumn::alloc(mtm), id);
        column.setTitle(&ns(title));
        column.setWidth(width);
        table.addTableColumn(&column);
    }
    let cell = |text: &str| {
        let label = NSTextField::labelWithString(&ns(text), mtm);
        label.sizeToFit();
        Retained::into_super(Retained::into_super(label))
    };
    let rows = ROWS
        .iter()
        .map(|name| vec![cell(name), cell("Second")])
        .collect();
    let source = ffi::TableSource::new(mtm, ids.into(), rows);
    ffi::set_table_source(&table, Some(&source));
    let _ = Retained::into_raw(source);
    scroll.setDocumentView(Some(&table));
    content.addSubview(&scroll);
    table.reloadData();
    scroll.tile();
    table
}

/// An outline view of `ROWS` in a scroll view at `LIST_FRAME`, the first
/// with two children, closed; the first child of a `deep` one holds another.
/// Its source is kept for the rest of the process, which ends after its one
/// case.
fn tree_in(
    pass: &Pass<'_>,
    content: &NSView,
    style: Option<NSTableViewStyle>,
    deep: bool,
) -> Retained<NSOutlineView> {
    let mtm = pass.mtm;
    let width = LIST_FRAME.size.width - 20.0;
    let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), LIST_FRAME);
    scroll.setHasVerticalScroller(true);
    let outline = NSOutlineView::new(mtm);
    if let Some(style) = style {
        outline.setStyle(style);
    }
    let column = NSTableColumn::initWithIdentifier(NSTableColumn::alloc(mtm), &ns("outline"));
    column.setWidth(width);
    outline.addTableColumn(&column);
    ffi::set_outline_column(&outline, &column);
    outline.setHeaderView(None);
    let node = |title: &str, children: Vec<usize>| {
        let cell = NSTableCellView::initWithFrame(
            NSTableCellView::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, 17.0)),
        );
        let label = NSTextField::labelWithString(&ns(title), mtm);
        label.sizeToFit();
        cell.addSubview(&label);
        ffi::set_text_field(&cell, &label);
        ffi::OutlineNode {
            item: ns(title),
            view: Retained::into_super(cell),
            group: false,
            children,
        }
    };
    let children = vec![ROWS.len(), ROWS.len().saturating_add(1)];
    let mut nodes: Vec<ffi::OutlineNode> = ROWS
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let children = if i == 0 { children.clone() } else { Vec::new() };
            node(title, children)
        })
        .collect();
    let nested = if deep {
        vec![ROWS.len().saturating_add(2)]
    } else {
        Vec::new()
    };
    nodes.extend([node("yankee", nested), node("zulu", Vec::new())]);
    if deep {
        nodes.push(node("nested", Vec::new()));
    }
    let source = ffi::OutlineSource::new(mtm, nodes, (0..ROWS.len()).collect());
    ffi::set_outline_source(&outline, Some(&source));
    let _ = Retained::into_raw(source);
    scroll.setDocumentView(Some(&outline));
    content.addSubview(&scroll);
    outline.reloadData();
    scroll.tile();
    outline
}

fn text_field(pass: &Pass<'_>, content: &NSView, frame: NSRect) -> Retained<NSTextField> {
    let field = NSTextField::initWithFrame(NSTextField::alloc(pass.mtm), frame);
    field.setBezeled(true);
    field.setEditable(true);
    field.setStringValue(&ns(FIELD_TEXT));
    control_common(&field, NSControlSize::Regular);
    content.addSubview(&field);
    field
}

impl Subject {
    /// The window of `build`, presented.
    fn open(pass: &Pass<'_>, build: Build) -> Result<Self, String> {
        let subject = Self::build(pass, build)?;
        let _ = pass.present(&subject.window, &mut Table::new());
        pass.settle(&subject.window, SETTLE_STEPS);
        Ok(subject)
    }

    fn build(pass: &Pass<'_>, build: Build) -> Result<Self, String> {
        let mtm = pass.mtm;
        let (window, content) = titled(pass, CONTENT)?;
        let mirrored =
            pass.app.userInterfaceLayoutDirection() == NSUserInterfaceLayoutDirection::RightToLeft;
        let placed = |x: f64, width: f64| {
            if mirrored {
                CONTENT.width - x - width
            } else {
                x
            }
        };
        let framed = |r: NSRect| {
            let origin = NSPoint::new(placed(r.origin.x, r.size.width), r.origin.y);
            NSRect::new(origin, r.size)
        };
        let mut subject = Subject {
            window,
            control: view(&content),
            content,
            beside: NSPoint::new(placed(MENU_BESIDE.x, 0.0), MENU_BESIDE.y),
            list: None,
            menu: None,
            submenu: None,
            popup: None,
            combo: None,
            text: None,
            other: None,
            live: None,
            outline: None,
        };
        let content = &subject.content;
        match build {
            Build::List {
                rows,
                several,
                menu,
            } => {
                let list = if rows == Rows::Table {
                    let (list, source) = list_in(pass, content, LIST_FRAME, None);
                    let _ = Retained::into_raw(source);
                    list
                } else {
                    let style = (rows == Rows::SourceList).then_some(NSTableViewStyle::SourceList);
                    Retained::into_super(tree_in(pass, content, style, false))
                };
                list.setAllowsMultipleSelection(several);
                if menu {
                    let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(""));
                    subject.submenu = Some(fill(mtm, &menu));
                    ffi::set_context_menu(&list, &menu);
                    subject.menu = Some(menu);
                }
                subject.control = view(&list);
                subject.list = Some(list);
                subject.beside = LIST_BESIDE;
            }
            Build::Context => {
                let control = ffi::FocusView::new(mtm, framed(VIEW_FRAME));
                content.addSubview(&control);
                let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(""));
                subject.submenu = Some(fill(mtm, &menu));
                ffi::set_context_menu(&control, &menu);
                subject.control = view(&control);
                subject.menu = Some(menu);
            }
            Build::PullDown | Build::PopUp => {
                let button = NSPopUpButton::initWithFrame_pullsDown(
                    NSPopUpButton::alloc(mtm),
                    framed(BUTTON_FRAME),
                    build == Build::PullDown,
                );
                button.setAutoenablesItems(false);
                control_common(&button, NSControlSize::Regular);
                if build == Build::PullDown {
                    // A pull-down button's first item is its title.
                    button.addItemWithTitle(&ns("Pull down"));
                }
                let menu = button
                    .menu()
                    .ok_or_else(|| "the button has no menu".to_owned())?;
                subject.submenu = Some(fill(mtm, &menu));
                content.addSubview(&button);
                subject.control = view(&button);
                subject.menu = Some(menu);
                subject.popup = Some(button);
            }
            Build::Combo => {
                let combo = NSComboBox::initWithFrame(NSComboBox::alloc(mtm), TEXT_FRAME);
                for i in 1..=COMBO_ITEMS {
                    ffi::combo_add_item(&combo, &ns(&format!("Item {i}")));
                }
                control_common(&combo, NSControlSize::Regular);
                content.addSubview(&combo);
                let _ = text_field(pass, content, OTHER_FRAME);
                subject.control = view(&combo);
                let text: &NSTextField = &combo;
                subject.text = Some(text.retain());
                subject.combo = Some(combo);
            }
            Build::Field | Build::FieldBeside => {
                let field = text_field(pass, content, TEXT_FRAME);
                let other = text_field(pass, content, OTHER_FRAME);
                subject.control = view(&field);
                subject.text = Some(field);
                subject.other = (build == Build::FieldBeside).then_some(other);
            }
            Build::Control(kind) => {
                let live = Live::of(pass, kind)?;
                let control = live.control();
                control_common(control, NSControlSize::Regular);
                control.sizeToFit();
                let mut frame = control.frame();
                frame.origin = BUTTON_FRAME.origin;
                if kind == Kind::Slider {
                    frame.size.width = BUTTON_FRAME.size.width;
                }
                control.setFrame(frame);
                content.addSubview(control);
                subject.control = view(control);
                subject.live = Some(live);
            }
            Build::Columns { selectable } => {
                let list = columns_in(pass, content);
                list.setAllowsColumnSelection(selectable);
                subject.control = view(&list);
                subject.list = Some(list);
                subject.beside = LIST_BESIDE;
            }
            Build::Arrow { source_list } => {
                let style = if source_list {
                    NSTableViewStyle::SourceList
                } else {
                    NSTableViewStyle::Plain
                };
                let outline = tree_in(pass, content, Some(style), true);
                outline.sizeLastColumnToFit();
                let list: &NSTableView = &outline;
                subject.control = view(list);
                subject.list = Some(list.retain());
                subject.outline = Some(outline);
                subject.beside = LIST_BESIDE;
            }
        }
        Ok(subject)
    }

    /// Whether `trial` needs a window no other trial has touched: a list
    /// with nothing selected may keep a row of its past, a tree pressed on its
    /// arrow an opened folder, and a combo box's list closes with its window.
    fn spent_for(&self, trial: &Trial) -> bool {
        self.combo.is_some()
            || self.outline.is_some()
            || (self.list.is_some() && trial.start.is_empty())
    }

    /// The state a trial starts from: `start` selected and in view, the
    /// pop-up button's or the combo box's chosen item, the field's text.
    fn reset(&self, start: &[usize]) -> Result<(), String> {
        if let Some(list) = &self.list {
            let rows = list.numberOfRows();
            if usize::try_from(rows).ok() != Some(ROWS.len()) {
                return Err(format!("the list has {rows} rows: a parent is left open"));
            }
            list.scrollRowToVisible(0);
            for (n, row) in start.iter().enumerate() {
                list.selectRowIndexes_byExtendingSelection(
                    &NSIndexSet::indexSetWithIndex(*row),
                    n > 0,
                );
                if let Ok(row) = isize::try_from(*row) {
                    list.scrollRowToVisible(row);
                }
            }
            let selected = list.numberOfSelectedRows();
            if usize::try_from(selected).ok() != Some(start.len()) {
                return Err(format!(
                    "{selected} rows are selected at the start, not {}",
                    start.len()
                ));
            }
        }
        if let Some(popup) = &self.popup
            && !popup.pullsDown()
        {
            popup.selectItemWithTitle(&ns(CHOSEN));
            let chosen = popup.selectedItem().map(|item| item.title().to_string());
            if chosen.as_deref() != Some(CHOSEN) {
                return Err(format!("the pop-up button's item is {chosen:?}"));
            }
        }
        if let Some(live) = &self.live {
            live.reset(start)?;
        }
        if let Some(combo) = &self.combo {
            combo.selectItemAtIndex(COMBO_CHOSEN);
        } else if let Some(field) = &self.text {
            let _ = self.window.makeFirstResponder(None);
            field.setStringValue(&ns(FIELD_TEXT));
        }
        Ok(())
    }

    /// Give the control the focus, or the field beside it; a text field's
    /// caret is then put at `CARET_AT`, a combo box's text stays selected.
    fn focus(&self) -> Result<(), String> {
        let to: &NSView = match &self.other {
            Some(other) => other,
            None => &self.control,
        };
        if !self.window.makeFirstResponder(Some(to)) || !self.focused() {
            return Err("the control does not take the focus".to_owned());
        }
        if self.combo.is_none()
            && let Some(editor) = self.text.as_ref().and_then(|field| field.currentEditor())
        {
            editor.setSelectedRange(NSRange::new(CARET_AT, 0));
        }
        Ok(())
    }

    /// The Quartz point of the part `place` of the control, `None` where the
    /// control has no such part, a tree does not show it or `place` is none.
    fn part(&self, pass: &Pass<'_>, place: Place) -> Option<NSPoint> {
        match place {
            Place::Header(column) => {
                let header = self.list.as_ref()?.headerView()?;
                let r = header.headerRectOfColumn(isize::try_from(column).ok()?);
                let middle = NSPoint::new(
                    r.origin.x + r.size.width / 2.0,
                    r.origin.y + r.size.height / 2.0,
                );
                Some(quartz_in(pass, &header, middle))
            }
            Place::Groove => {
                let b = self.control.bounds();
                let at = NSPoint::new(
                    b.origin.x + b.size.width * GROOVE_AT,
                    b.origin.y + b.size.height / 2.0,
                );
                Some(quartz_in(pass, &self.control, at))
            }
            Place::Arrow | Place::Along(_) | Place::Below(_) => {
                let outline = self.outline.as_ref()?;
                let at = arrow_point(outline, place)?;
                holds(outline.visibleRect(), at).then(|| quartz_in(pass, outline, at))
            }
            Place::Row(_) | Place::Item(_) | Place::Control | Place::Beside => None,
        }
    }

    /// What the first row's pressed pixels are counted in, for a tree whose
    /// arrow is pressed.
    fn arrow_reads(&self, read: &mut Table) {
        let Some(outline) = &self.outline else {
            return;
        };
        for (key, value) in [
            ("indentationPerLevel", outline.indentationPerLevel()),
            ("rowHeight", outline.rowHeight()),
        ] {
            out::put(read, key, out::float(value));
        }
        for (key, value) in [
            ("row_0_xywh", outline.rectOfRow(0)),
            ("outline_cell_0_xywh", outline.frameOfOutlineCellAtRow(0)),
            ("cell_0_xywh", outline.frameOfCellAtColumn_row(0, 0)),
        ] {
            out::put(read, key, rect(value));
        }
        out::put(
            read,
            "layout_direction",
            direction_text(outline.userInterfaceLayoutDirection()),
        );
    }

    /// Whether what `focus` gave the focus still has it.
    fn focused(&self) -> bool {
        if let Some(field) = self.other.as_ref().or(self.text.as_ref()) {
            return field.currentEditor().is_some();
        }
        let control: &NSResponder = &self.control;
        self.window
            .firstResponder()
            .is_some_and(|r| std::ptr::eq(&*r, control))
    }

    /// The control's state while `menus` are the menus' windows on the
    /// screen, and the screen's pixel at `pixel_at`; an error where a part
    /// of it but the pixel cannot be read.
    fn state(&self, menus: &[ffi::WindowRow], pixel_at: Option<NSPoint>) -> Result<Table, String> {
        let mut t = Table::new();
        if let Some(list) = &self.list {
            let selected: Vec<isize> = (0..list.numberOfRows())
                .filter(|r| list.isRowSelected(*r))
                .collect();
            let only = match selected.as_slice() {
                [row] => row_name(*row),
                _ => None,
            };
            let scroll = list
                .enclosingScrollView()
                .ok_or_else(|| "the list is in no scroll view".to_owned())?;
            out::put(&mut t, "row", out::text(only.unwrap_or("not one")));
            out::put(
                &mut t,
                "selected_rows",
                out::array(selected.into_iter().map(out::int_isize).collect()),
            );
            out::put(&mut t, "rows", out::int_isize(list.numberOfRows()));
            out::put(&mut t, "clip_y", out::float(clip_y(&scroll)));
            if list.numberOfColumns() > 1 {
                let columns = list.numberOfSelectedColumns();
                out::put(&mut t, "selected_columns", out::int_isize(columns));
            }
        }
        if let Some(live) = &self.live {
            live.reads(&mut t);
        }
        if let Some(menu) = &self.menu {
            out::put(&mut t, "item", highlighted(menu));
        }
        if let Some(submenu) = &self.submenu {
            out::put(&mut t, "submenu_item", highlighted(submenu));
        }
        if let Some(popup) = &self.popup {
            let chosen = popup.selectedItem().map(|item| item.title().to_string());
            out::put(
                &mut t,
                "chosen",
                out::text(chosen.as_deref().unwrap_or("none")),
            );
        }
        if let Some(combo) = &self.combo {
            out::put(
                &mut t,
                "chosen_index",
                out::int_isize(combo.indexOfSelectedItem()),
            );
        }
        if let Some(field) = &self.text {
            let (text, selection) = match field.currentEditor() {
                Some(editor) => (
                    editor.string().to_string(),
                    range_value(editor.selectedRange()),
                ),
                None => (
                    field.stringValue().to_string(),
                    out::text("no field editor"),
                ),
            };
            out::put(&mut t, "text", out::text(text));
            out::put(&mut t, "selection", selection);
        }
        for (key, least) in [("menu_windows", 0.0), (FULL, 0.999)] {
            let count = menus
                .iter()
                .filter(|row| row.alpha.is_none_or(|a| a > least))
                .count();
            out::put(
                &mut t,
                key,
                out::int(i64::try_from(count).unwrap_or(i64::MAX)),
            );
        }
        out::put(&mut t, "first_responder", first_responder(&self.window));
        if let Some(at) = pixel_at {
            out::put(&mut t, PIXEL, out::text(pixel(at)));
        }
        Ok(t)
    }
}

// ── The driver ──────────────────────────────────────────────────────────────

/// The entries of `new` that `old` lacks or holds another value of.
fn changed(old: &Table, new: &Table) -> Table {
    let mut t = Table::new();
    for (key, value) in new {
        if old.get(key) != Some(value) {
            out::put(&mut t, key, value.clone());
        }
    }
    t
}

/// `state` without the entries no event is judged by.
fn judged(state: &Table) -> Table {
    let mut t = state.clone();
    for key in [PIXEL, FULL] {
        let _ = t.remove(key);
    }
    t
}

/// Whether `state` has at least `count` menus on the screen.
fn has_menus(state: &Table, count: i64) -> bool {
    state
        .get("menu_windows")
        .and_then(Value::as_integer)
        .is_some_and(|menus| menus >= count)
}

/// The name of the selected row or the highlighted item in `state`.
fn current(state: &Table) -> Option<&str> {
    ["item", "row"]
        .iter()
        .find_map(|key| state.get(*key))
        .and_then(Value::as_str)
}

/// Why `state` is not what `want` asks for, where it is not.
fn unmet(want: Want, state: &Table) -> Option<String> {
    let met = match want {
        Want::Any => true,
        Want::On(name) => current(state) == Some(name),
        Want::Menu => has_menus(state, 1),
        Want::Submenu => has_menus(state, 2),
    };
    (!met).then(|| format!("{want:?} is not reached: {}", Value::Table(state.clone())))
}

/// What "b" and the "e" after it did in a list or a menu whose current row
/// was `before`, by the row after each: `None` where neither moved it, so
/// that letters select nothing there.
fn typed(before: &str, b: &str, e: &str) -> Result<Option<Typed>, String> {
    match (b, e) {
        ("bravo", "beta") => Ok(Some(Typed::Held)),
        ("bravo", "echo") => Ok(Some(Typed::NewWord)),
        _ if b == before && e == before => Ok(None),
        _ => Err(format!("\"b\" chose {b} and \"e\" {e}, from {before}")),
    }
}

/// The middle of item `index` of a menu of `count` items of one height whose
/// window is `bounds` (x, y, width, height). The items are taken to share the
/// whole height; the few points above the first and below the last move the
/// result by less than half an item.
fn item_middle(bounds: [f64; 4], index: usize, count: usize) -> Option<NSPoint> {
    let [x, y, w, h] = bounds;
    if index >= count {
        return None;
    }
    let (index, count) = (u32::try_from(index).ok()?, u32::try_from(count).ok()?);
    Some(NSPoint::new(
        x + w / 2.0,
        y + h * (f64::from(index) + 0.5) / f64::from(count),
    ))
}

/// The process's windows on the screen whose numbers are not in `base`.
fn windows_but(base: &[i64]) -> Result<Vec<ffi::WindowRow>, String> {
    let pid = i64::from(std::process::id());
    autoreleasepool(|_| ffi::on_screen_windows()).map(|rows| {
        rows.into_iter()
            .filter(|row| row.owner_pid == Some(pid))
            .filter(|row| row.number.is_none_or(|n| !base.contains(&n)))
            .collect()
    })
}

/// The screen's pixel at `at` (Quartz points), or why it cannot be read.
fn pixel(at: NSPoint) -> String {
    autoreleasepool(|_| shots::screen_pixel(at))
        .map_or_else(|reason| format!("unavailable: {reason}"), hex)
}

fn ms_since(began: Instant) -> f64 {
    began.elapsed().as_secs_f64() * 1000.0
}

/// Post a mouse event, its click state 1 as a single press's: whether it was
/// made.
fn post(mouse: Mouse, at: NSPoint, flags: CGEventFlags) -> bool {
    let (kind, button) = mouse.event();
    let Some(event) = CGEvent::new_mouse_event(None, kind, at, button) else {
        return false;
    };
    CGEvent::set_flags(Some(&event), flags);
    if mouse != Mouse::Move {
        CGEvent::set_integer_value_field(Some(&event), CGEventField::MouseEventClickState, 1);
    }
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
    true
}

fn post_wheel(lines: i32) -> bool {
    let event = CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Line, 1, lines, 0, 0);
    let Some(event) = event else {
        return false;
    };
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
    true
}

/// Post a key's press or its release alone: whether it was made.
fn post_half(code: u16, down: bool) -> bool {
    let Some(event) = CGEvent::new_keyboard_event(None, code, down) else {
        return false;
    };
    CGEvent::set_flags(Some(&event), NO);
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
    true
}

/// Where the second thread posts an event: a point, or item `index` of
/// `count` of a menu, whose window it looks up where `bounds` is not known.
#[derive(Clone, Copy)]
enum Target {
    Point(NSPoint),
    Item {
        bounds: Option<[f64; 4]>,
        index: usize,
        count: usize,
    },
}

/// An event of a press for the second thread.
struct Posting {
    text: String,
    mouse: Mouse,
    target: Target,
    flags: CGEventFlags,
    wait: Duration,
}

/// An event as it was posted: when, and the pixel under the pointer before
/// it and after its wait, where it holds the button on a menu's item (they
/// differ where the item is lit by it).
struct Posted {
    text: String,
    ms: f64,
    pixels: Option<[String; 2]>,
}

/// Post the press `press` from a thread of its own, each event its wait
/// after the one before; where one cannot be posted, the button is let go.
/// `base` are the process's windows that are no menus.
fn hand(
    base: Vec<i64>,
    press: Vec<Posting>,
    began: Instant,
) -> JoinHandle<Result<Vec<Posted>, String>> {
    std::thread::spawn(move || {
        let mut posted = Vec::new();
        let mut held = None;
        for event in press {
            let at = match event.target {
                Target::Point(at) => Ok(at),
                Target::Item {
                    bounds,
                    index,
                    count,
                } => bounds
                    .map_or_else(|| menu_bounds(&base), Ok)
                    .and_then(|bounds| {
                        item_middle(bounds, index, count)
                            .ok_or_else(|| "the menu has no such item".to_owned())
                    }),
            };
            let on_item = matches!(event.target, Target::Item { .. }) && !event.mouse.lets_go();
            let before = match (&at, on_item) {
                (Ok(at), true) => Some(pixel(*at)),
                _ => None,
            };
            let result = at.and_then(|at| {
                if post(event.mouse, at, event.flags) {
                    Ok(at)
                } else {
                    Err("the CGEvent is NULL: not posted".to_owned())
                }
            });
            let ms = ms_since(began);
            let at = match result {
                Ok(at) => at,
                Err(reason) => {
                    if let Some((up, at)) = held {
                        let _ = post(up, at, NO);
                    }
                    return Err(format!("{}: {reason}", event.text));
                }
            };
            held = event.mouse.release().map(|up| (up, at));
            std::thread::sleep(event.wait);
            posted.push(Posted {
                text: event.text,
                ms,
                pixels: before.map(|before| [before, pixel(at)]),
            });
        }
        Ok(posted)
    })
}

/// The bounds of the one menu on the screen.
fn menu_bounds(base: &[i64]) -> Result<[f64; 4], String> {
    match windows_but(base)?.as_slice() {
        [only] => only
            .bounds
            .ok_or_else(|| "the menu's window has no bounds".to_owned()),
        menus => Err(format!("{} menus are on the screen, not one", menus.len())),
    }
}

/// A thread that lists the menus' windows, each as number@alpha, until
/// `ended`: every listing that differs from the one before, with the ms
/// since `began`.
fn list_menus(base: Vec<i64>, began: Instant, ended: &Arc<AtomicBool>) -> JoinHandle<Vec<Value>> {
    let ended = Arc::clone(ended);
    std::thread::spawn(move || {
        let mut listings = Vec::new();
        let mut last = None;
        while !ended.load(Ordering::Acquire) {
            let now = match windows_but(&base) {
                Ok(menus) => menus
                    .iter()
                    .map(|row| {
                        let number = row.number.map_or_else(|| "?".to_owned(), |n| n.to_string());
                        let alpha = row
                            .alpha
                            .map_or_else(|| "?".to_owned(), |a| format!("{a:.3}"));
                        format!("{number}@{alpha}")
                    })
                    .collect::<Vec<_>>()
                    .join(" "),
                Err(reason) => format!("unavailable: {reason}"),
            };
            if last.as_ref() != Some(&now) {
                listings.push(out::array(vec![
                    out::float(ms_since(began)),
                    out::text(now.clone()),
                ]));
                last = Some(now);
            }
            std::thread::sleep(LIST_STEP);
        }
        listings
    })
}

/// The step or the press that runs: how many steps it is, when it began,
/// whether a menu was open then, how often its event had arrived before,
/// whether the state has changed since, and a press's thread.
struct Running {
    count: usize,
    since: Instant,
    ms: f64,
    open: bool,
    arrived: usize,
    moved: bool,
    hand: Option<JoinHandle<Result<Vec<Posted>, String>>>,
}

/// What a trial's run ended in: the state at its start and after each step
/// or press (what is judged of it), when each event was posted, and whether
/// one of them showed no change.
#[derive(Clone, Debug, Default)]
struct Done {
    start: Table,
    ends: Vec<Table>,
    sent_ms: Vec<f64>,
    quiet: bool,
}

/// One run of a trial, which the timer's ticks carry on.
struct Script {
    mtm: MainThreadMarker,
    app: Retained<NSApplication>,
    subject: Subject,
    primary_height: f64,
    /// The process's windows before the first event; the others are menus.
    base: Vec<i64>,
    /// What the application took out of its queue.
    seen: Rc<RefCell<Vec<Arrival>>>,
    /// Quartz points: the control, the empty point beside it, each row (none
    /// for one not wholly in view) and the pressed row's pixel.
    control: NSPoint,
    beside: NSPoint,
    rows: Vec<Option<NSPoint>>,
    /// The points of a control's parts that the steps press.
    places: Vec<(Place, NSPoint)>,
    /// A key that is held down.
    held: Option<u16>,
    pixel_at: Option<NSPoint>,
    /// The menu's window while it was the only one.
    menu_at: Option<[f64; 4]>,
    steps: Vec<Step>,
    at: usize,
    running: Option<Running>,
    began: Instant,
    ticked: Instant,
    last: Table,
    events: Vec<Value>,
    changes: Vec<Value>,
    /// The last event to an open menu that neither arrived visibly nor
    /// changed anything, and whether Escape was posted after it.
    unproved: Option<String>,
    proving: bool,
    done: Done,
    error: Option<String>,
    ended: bool,
}

impl Script {
    fn new(
        pass: &Pass<'_>,
        subject: &Subject,
        steps: &[Step],
        seen: &Rc<RefCell<Vec<Arrival>>>,
    ) -> Result<Self, String> {
        let base: Vec<i64> = windows_but(&[])?
            .iter()
            .filter_map(|row| row.number)
            .collect();
        let middle = |v: &NSView| {
            let b = v.bounds();
            let p = NSPoint::new(
                b.origin.x + b.size.width / 2.0,
                b.origin.y + b.size.height / 2.0,
            );
            quartz_in(pass, v, p)
        };
        let mut rows = Vec::new();
        let mut pixel_at = None;
        if let Some(list) = &subject.list {
            let seen = list.visibleRect();
            let bottom = seen.origin.y + seen.size.height;
            rows.extend((0..list.numberOfRows()).map(|row| {
                let r = list.rectOfRow(row);
                let whole = r.origin.y >= seen.origin.y && r.origin.y + r.size.height <= bottom;
                whole.then(|| row_point(pass, list, row))
            }));
            let pressed = steps.iter().find_map(|step| match step.act {
                Act::Mouse(_, Place::Row(row), _) => isize::try_from(row).ok(),
                _ => None,
            });
            pixel_at = pressed.map(|row| {
                let r = list.rectOfRow(row);
                let p = NSPoint::new(
                    r.origin.x + r.size.width - ROW_PIXEL_INSET,
                    r.origin.y + r.size.height / 2.0,
                );
                quartz_in(pass, list, p)
            });
        }
        let places = steps
            .iter()
            .filter_map(|step| match step.act {
                Act::Mouse(_, place, _) => subject.part(pass, place).map(|at| (place, at)),
                _ => None,
            })
            .collect();
        Ok(Script {
            mtm: pass.mtm,
            app: pass.app.retain(),
            subject: subject.clone(),
            primary_height: pass.primary_height,
            base,
            seen: Rc::clone(seen),
            control: middle(&subject.control),
            beside: quartz_in(pass, &subject.content, subject.beside),
            rows,
            places,
            held: None,
            pixel_at,
            menu_at: None,
            steps: steps.to_vec(),
            at: 0,
            running: None,
            began: Instant::now(),
            ticked: Instant::now(),
            last: Table::new(),
            events: Vec::new(),
            changes: Vec::new(),
            unproved: None,
            proving: false,
            done: Done::default(),
            error: None,
            ended: false,
        })
    }

    /// Read the state; where the running step's time is over, end it and
    /// begin the next.
    fn tick(&mut self) {
        if self.ended {
            return;
        }
        let gap = self.ticked.elapsed();
        self.ticked = Instant::now();
        let read = windows_but(&self.base).and_then(|menus| {
            if let [only] = menus.as_slice() {
                self.menu_at = only.bounds;
            }
            self.subject.state(&menus, self.pixel_at)
        });
        let now = match read {
            Ok(now) => now,
            Err(reason) => return self.stop(Some(reason)),
        };
        if self.running.is_none() {
            self.done.start = now.clone();
        } else if now != self.last {
            let mut change = Table::new();
            out::put(&mut change, "ms", out::float(ms_since(self.began)));
            out::put(
                &mut change,
                "ms_since_the_read_before",
                out::float(gap.as_secs_f64() * 1000.0),
            );
            change.extend(changed(&self.last, &now));
            self.changes.push(Value::Table(change));
        }
        let moved = judged(&now) != judged(&self.last);
        self.last = now;
        if let Some(mut running) = self.running.take() {
            running.moved |= moved;
            let over = match (&running.hand, self.steps.get(self.at)) {
                (Some(hand), _) => hand.is_finished(),
                (None, Some(step)) => running.since.elapsed() >= step.wait,
                (None, None) => true,
            };
            if !over {
                self.running = Some(running);
                return;
            }
            if let Err(reason) = self.end_step(running) {
                return self.stop(Some(reason));
            }
        }
        let next = match (self.steps.get(self.at).copied(), &self.unproved) {
            (Some(next), _) => next,
            (None, Some(_)) if !self.proving => {
                self.proving = true;
                let escape = key("escape as the proof", KEY_ESCAPE).wait(CLOSE_MS);
                self.steps.push(escape);
                escape
            }
            (None, Some(event)) => {
                let reason = format!("{event}: nothing shows that it arrived");
                return self.stop(Some(reason));
            }
            (None, None) => return self.stop(None),
        };
        match self.begin_step(next) {
            Ok(running) => self.running = Some(running),
            Err(reason) => self.stop(Some(format!("{}: {reason}", next.act.text()))),
        }
    }

    /// How often what the application takes out of its queue for `act` came.
    fn arrivals(&self, act: Act) -> Result<usize, String> {
        let looked_for = act.arrival();
        self.seen
            .try_borrow()
            .map(|seen| seen.iter().filter(|a| Some(**a) == looked_for).count())
            .map_err(|_| "the list of the events seen is in use".to_owned())
    }

    /// Post `step`'s event, or hand the press that begins with it, up to
    /// where the button is let go, to its thread.
    fn begin_step(&mut self, step: Step) -> Result<Running, String> {
        let open = has_menus(&self.last, 1);
        let mut running = Running {
            count: 1,
            since: Instant::now(),
            ms: 0.0,
            open,
            arrived: self.arrivals(step.act)?,
            moved: false,
            hand: None,
        };
        let made = match step.act {
            Act::Mouse(mouse, _, _) if mouse.release().is_some() => {
                let rest = self.steps.get(self.at..).unwrap_or_default();
                let last = rest
                    .iter()
                    .position(|s| matches!(s.act, Act::Mouse(mouse, _, _) if mouse.lets_go()))
                    .ok_or("the button is not let go")?;
                running.count = last.saturating_add(1);
                let press = rest
                    .iter()
                    .take(running.count)
                    .map(|s| self.posting(*s, open))
                    .collect::<Result<Vec<_>, _>>()?;
                running.hand = Some(hand(self.base.clone(), press, self.began));
                true
            }
            Act::Mouse(mouse, place, flags) => {
                let at = self.point(place)?;
                self.refused(open, Some((place, at)))?;
                if mouse == Mouse::Move {
                    let _ = CGWarpMouseCursorPosition(at);
                }
                post(mouse, at, flags)
            }
            Act::Key(_, code, flags) => {
                self.refused(open, None)?;
                shots::post_key(code, flags)
            }
            Act::Half(_, code, down) => {
                if down {
                    self.refused(open, None)?;
                }
                self.held = down.then_some(code);
                post_half(code, down)
            }
            Act::Wheel(lines) => {
                self.refused(open, Some((Place::Control, self.control)))?;
                post_wheel(lines)
            }
        };
        if !made {
            return Err("the CGEvent is NULL: not posted".to_owned());
        }
        running.ms = ms_since(self.began);
        running.since = Instant::now();
        Ok(running)
    }

    /// The step or press `running` is over: its events into the log, and
    /// whether it arrived and reached what it must.
    fn end_step(&mut self, running: Running) -> Result<(), String> {
        let first = self.steps.get(self.at).copied();
        self.at = self.at.saturating_add(running.count);
        let last = self.steps.get(self.at.saturating_sub(1)).copied();
        let (Some(first), Some(last)) = (first, last) else {
            return Err("the trial has no such step".to_owned());
        };
        let posted = match running.hand {
            Some(hand) => hand
                .join()
                .map_err(|_| "the press's thread panicked".to_owned())??,
            None => vec![Posted {
                text: first.act.text(),
                ms: running.ms,
                pixels: None,
            }],
        };
        let arrived = self.arrivals(first.act)? > running.arrived;
        let count = posted.len();
        for (n, event) in posted.into_iter().enumerate() {
            let mut t = Table::new();
            out::put(&mut t, "event", out::text(event.text));
            out::put(&mut t, "ms", out::float(event.ms));
            if let Some(pixels) = event.pixels {
                out::put(
                    &mut t,
                    "pixel_before_and_after",
                    out::array(pixels.into_iter().map(out::text).collect()),
                );
            }
            if n == 0 && first.act.arrival().is_some() {
                out::put(&mut t, "seen_by_the_application", out::boolean(arrived));
            }
            if n.saturating_add(1) == count {
                out::put_table(&mut t, "after", self.last.clone());
            }
            self.events.push(Value::Table(t));
            if !self.proving {
                self.done.sent_ms.push(event.ms);
            }
        }
        if running.moved {
            self.unproved = None;
        } else if running.open && !arrived {
            self.unproved = Some(first.act.text());
        } else if !arrived && first.act.arrival().is_some() {
            return Err(format!(
                "{}: the application did not see it",
                first.act.text()
            ));
        }
        if !self.proving {
            self.done.quiet |= !running.moved && (running.open || first.act.arrival().is_some());
            self.done.ends.push(judged(&self.last));
        }
        match unmet(last.want, &self.last) {
            Some(reason) => Err(format!("{}: {reason}", last.act.text())),
            None => Ok(()),
        }
    }

    /// `step` of a press for its thread, its point checked as far as it is
    /// known: an item's only where its menu is `open` already.
    fn posting(&self, step: Step, open: bool) -> Result<Posting, String> {
        let Act::Mouse(mouse, place, flags) = step.act else {
            return Err(format!("{} inside a press", step.act.text()));
        };
        let target = match place {
            Place::Item(title) => {
                let (index, count) = self.item(title)?;
                Target::Item {
                    bounds: if open { self.menu_at } else { None },
                    index,
                    count,
                }
            }
            _ => Target::Point(self.point(place)?),
        };
        if !mouse.lets_go() && (open || !matches!(place, Place::Item(_))) {
            self.refused(open, Some((place, self.point(place)?)))?;
        }
        Ok(Posting {
            text: step.act.text(),
            mouse,
            target,
            flags,
            wait: step.wait,
        })
    }

    /// The index of the menu's item `title`, and how many items it has.
    fn item(&self, title: &str) -> Result<(usize, usize), String> {
        let menu = self.subject.menu.as_ref().ok_or("there is no menu")?;
        usize::try_from(menu.indexOfItemWithTitle(&ns(title)))
            .ok()
            .zip(usize::try_from(menu.numberOfItems()).ok())
            .ok_or_else(|| format!("the menu has no item {title}"))
    }

    fn point(&self, place: Place) -> Result<NSPoint, String> {
        match place {
            Place::Row(row) => self
                .rows
                .get(row)
                .copied()
                .flatten()
                .ok_or_else(|| format!("row {row} is not wholly in view")),
            Place::Item(title) => {
                let (index, count) = self.item(title)?;
                let bounds = self.menu_at.ok_or("no menu window was listed alone")?;
                item_middle(bounds, index, count)
                    .ok_or_else(|| format!("the menu has no item {title}"))
            }
            Place::Control => Ok(self.control),
            Place::Beside => Ok(self.beside),
            part => self
                .places
                .iter()
                .find_map(|(place, at)| (*place == part).then_some(*at))
                .ok_or_else(|| format!("the control shows no {part:?}")),
        }
    }

    /// Why an event may not be posted: the application is not active; with no
    /// menu `open` the window is not key, or a key would not reach the
    /// control; or the window under a mouse event's point (Quartz points) is
    /// not the probe's own, a menu item's not a menu's.
    fn refused(&self, open: bool, mouse_at: Option<(Place, NSPoint)>) -> Result<(), String> {
        let window = &self.subject.window;
        if !self.app.isActive() {
            return Err("the probe's application is not active".to_owned());
        }
        if !open && !window.isKeyWindow() {
            return Err("the window is not key".to_owned());
        }
        let Some((place, at)) = mouse_at else {
            return if open || self.subject.focused() {
                Ok(())
            } else {
                Err("the control does not have the focus".to_owned())
            };
        };
        let under = NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(
            NSPoint::new(at.x, self.primary_height - at.y),
            0,
            self.mtm,
        );
        let ours = if matches!(place, Place::Item(_)) {
            under != window.windowNumber()
                && ffi::window_owner_pid(under)? == i64::from(std::process::id())
        } else {
            under == window.windowNumber()
        };
        if ours {
            Ok(())
        } else {
            Err(format!("window {under} lies at ({:.1}, {:.1})", at.x, at.y))
        }
    }

    /// End the run: a press still running is waited for, which lets go of
    /// its button, a key held is let go, and an open menu cancelled.
    fn stop(&mut self, error: Option<String>) {
        if let Some(code) = self.held.take() {
            let _ = post_half(code, false);
        }
        if let Some(hand) = self.running.take().and_then(|running| running.hand) {
            let _ = hand.join();
        }
        if has_menus(&self.last, 1)
            && let Some(menu) = &self.subject.menu
        {
            menu.cancelTracking();
        }
        self.error = error;
        self.ended = true;
    }
}

/// One run of `trial`: its log, and what it ended in or why it failed.
fn attempt(pass: &Pass<'_>, subject: &Subject, trial: &Trial) -> (Table, Result<Done, String>) {
    let mut log = Table::new();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let script = match start(pass, subject, trial, &seen) {
        Ok(script) => script,
        Err(reason) => return (log, Err(reason)),
    };
    let base = script.base.clone();
    let ended = Arc::new(AtomicBool::new(false));
    let gone = Arc::new(AtomicBool::new(false));
    let lister = (subject.menu.is_some() || subject.combo.is_some())
        .then(|| list_menus(base.clone(), script.began, &gone));
    let script = Rc::new(RefCell::new(script));
    let timer = {
        let script = Rc::clone(&script);
        ffi::common_modes_timer(pass.mtm, TICK, move || {
            if let Ok(mut script) = script.try_borrow_mut() {
                script.tick();
            }
        })
    };
    let dog = watchdog(&ended);
    let pump = |span: Duration| {
        pump_with(pass.app, span, |event| {
            if let Some(arrival) = Arrival::of(event)
                && let Ok(mut seen) = seen.try_borrow_mut()
            {
                seen.push(arrival);
            }
        });
    };
    let started = Instant::now();
    while started.elapsed() < TRIAL_LIMIT && !script.try_borrow().is_ok_and(|s| s.ended) {
        pump(Duration::from_millis(5));
    }
    timer.invalidate();
    ended.store(true, Ordering::Release);
    let escaped = dog.join().unwrap_or(true);
    let mut result = match script.try_borrow_mut() {
        Ok(mut s) => {
            if !s.ended {
                s.stop(Some("the trial did not end in its time".to_owned()));
            }
            out::put_table(&mut log, "start", s.done.start.clone());
            out::put(
                &mut log,
                "events",
                out::array(std::mem::take(&mut s.events)),
            );
            out::put(
                &mut log,
                "changes",
                out::array(std::mem::take(&mut s.changes)),
            );
            match s.error.take() {
                Some(reason) => Err(reason),
                None => Ok(s.done.clone()),
            }
        }
        Err(_) => Err("the trial's script is in use".to_owned()),
    };
    if subject.combo.is_some() {
        close(&subject.window);
    }
    let closing = Instant::now();
    loop {
        match windows_but(&base) {
            Ok(menus) if menus.is_empty() => break,
            Ok(_) if closing.elapsed() < GONE_LIMIT => pump(Duration::from_millis(20)),
            Ok(_) => {
                result =
                    result.and_then(|_| Err("a menu is still on the screen after it".to_owned()));
                break;
            }
            Err(reason) => {
                result = result.and_then(|_| Err(reason));
                break;
            }
        }
    }
    gone.store(true, Ordering::Release);
    if let Some(listings) = lister.and_then(|lister| lister.join().ok()) {
        out::put(&mut log, "menu_windows_listed", out::array(listings));
    }
    if let Ok(seen) = seen.try_borrow() {
        let seen = seen.iter().map(|a| out::text(format!("{a:?}"))).collect();
        out::put(&mut log, "seen_by_the_application", out::array(seen));
    }
    if escaped {
        result = result.and_then(|_| Err("the watchdog posted Escape".to_owned()));
    }
    (log, result)
}

/// The start state of a run: the window key, the pause since the last
/// trial's events, the cursor clear of a menu, the selection set, and the
/// control the first responder where the trial types a key, else none.
fn start(
    pass: &Pass<'_>,
    subject: &Subject,
    trial: &Trial,
    seen: &Rc<RefCell<Vec<Arrival>>>,
) -> Result<Script, String> {
    let window = &subject.window;
    if !window.isKeyWindow() || !pass.app.isActive() {
        let _ = pass.present(window, &mut Table::new());
    }
    pump_for(
        pass.app,
        if trial.letters {
            TYPE_REST
        } else {
            click_rest()
        },
    );
    if subject.menu.is_some()
        && let Some(reason) = pass.park(window, Parking::Events).get("error")
    {
        return Err(format!("the cursor is not parked: {reason}"));
    }
    subject.reset(&trial.start)?;
    if trial
        .steps
        .iter()
        .any(|step| matches!(step.act, Act::Key(..) | Act::Half(..)))
    {
        subject.focus()?;
    } else if !window.makeFirstResponder(None) {
        return Err("makeFirstResponder returned NO".to_owned());
    }
    pump_for(pass.app, START_WAIT);
    Script::new(pass, subject, &trial.steps, seen)
}

/// `trial` run until it ends as it should and `judge` takes what it ended
/// in, twice to the same end where a step showed no change, at most `TRIES`
/// times. The window in `slot` is replaced where it is not there, not fit
/// for the trial or left by a failed run.
fn run(
    pass: &Pass<'_>,
    build: Build,
    slot: &mut Option<Subject>,
    trial: &Trial,
    judge: impl Fn(&Done) -> Result<(), String>,
) -> (Table, Option<Done>) {
    let mut t = Table::new();
    let mut failed = Vec::new();
    let mut runs = Vec::new();
    let mut answer: Option<Done> = None;
    let mut taken = false;
    for _ in 0..TRIES {
        if let Some(subject) = slot.take_if(|subject| subject.spent_for(trial)) {
            close(&subject.window);
        }
        let subject = match slot.take().map_or_else(|| Subject::open(pass, build), Ok) {
            Ok(subject) => slot.insert(subject),
            Err(reason) => {
                failed.push(reason);
                continue;
            }
        };
        let (log, result) = attempt(pass, subject, trial);
        runs.push(Value::Table(log));
        match result.and_then(|done| judge(&done).map(|()| done)) {
            Ok(done) => {
                taken = match &answer {
                    Some(answer) => answer.ends == done.ends,
                    None => !done.quiet,
                };
                if !taken && answer.is_some() {
                    failed.push("two runs ended in different states".to_owned());
                }
                answer = Some(done);
                if taken {
                    break;
                }
            }
            Err(reason) => {
                failed.push(reason);
                if let Some(subject) = slot.take() {
                    close(&subject.window);
                }
            }
        }
    }
    out::put(&mut t, "events_made", out::boolean(taken));
    if !taken {
        out::put(&mut t, "error", out::unavailable(failed.join("; ")));
    }
    out::put(
        &mut t,
        "failed_runs",
        out::array(failed.into_iter().map(out::text).collect()),
    );
    out::put(&mut t, "runs", out::array(runs));
    (t, answer.filter(|_| taken))
}

/// The letters' outcome in `done`, and the time between the two posts in
/// milliseconds.
fn letters_in(done: &Done) -> Result<(Option<Typed>, f64), String> {
    let [.., b, e] = done.ends.as_slice() else {
        return Err("there are no two letters".to_owned());
    };
    let [.., sent_b, sent_e] = done.sent_ms.as_slice() else {
        return Err("there are no two letters".to_owned());
    };
    let [Some(before), Some(b), Some(e)] = [&done.start, b, e].map(current) else {
        return Err("there is no current row".to_owned());
    };
    Ok((typed(before, b, e)?, sent_e - sent_b))
}

/// `[macos.button_pass.remaining]`, the keys case `case`.
pub(in crate::macos::buttons) fn keys_table(pass: &Pass<'_>, case: &str) -> Table {
    let began = Instant::now();
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(method_text()));
    out::put(
        &mut t,
        "application_layout_direction",
        direction_text(pass.app.userInterfaceLayoutDirection()),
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
    let mut planned: usize = 0;
    let mut reads = Table::new();
    let mut trials = Table::new();
    let mut add = |part: &Part,
                   slot: &mut Option<Subject>,
                   trial: &Trial,
                   judge: &dyn Fn(&Done) -> Result<(), String>| {
        planned = planned.saturating_add(1);
        let (table, done) = if began.elapsed() < CASE_LIMIT {
            run(pass, part.build, slot, trial, judge)
        } else {
            let mut t = Table::new();
            let reason = "left out: the case's time is used";
            out::put(&mut t, "error", out::unavailable(reason));
            (t, None)
        };
        let name = format!("{}_{}", part.name, trial.name);
        out::put_table(&mut trials, &name, table);
        done
    };
    for part in parts(case) {
        let mut slot = match Subject::open(pass, part.build) {
            Ok(subject) => Some(subject),
            Err(reason) => {
                let reason = format!("{}: {reason}", part.name);
                out::put(&mut t, "error", out::unavailable(reason));
                continue;
            }
        };
        let mut read = Table::new();
        if let Some(subject) = &slot {
            if let Some(menu) = &subject.menu {
                let direction = direction_text(menu.userInterfaceLayoutDirection());
                out::put(&mut read, "menu_layout_direction", direction);
            }
            subject.arrow_reads(&mut read);
            let parked = pass.park(&subject.window, Parking::Events);
            out::put_table(&mut read, "cursor_parked", parked);
            let file = format!("{}.png", part.name);
            let _ = pass.shot(&subject.window, &mut read, pass.out_dir, ".", &file);
        }
        for trial in &part.trials {
            let _ = add(&part, &mut slot, trial, &|_| Ok(()));
        }
        if let Some(letters) = &part.letters {
            let table = letters_table(|n, pause_ms| {
                let trial = letter_trial(letters, n, pause_ms);
                add(&part, &mut slot, &trial, &|done| {
                    letters_in(done).map(|_| ())
                })
            });
            out::put_table(&mut read, "letters", table);
        }
        out::put_table(&mut reads, part.name, read);
        if let Some(subject) = slot {
            close(&subject.window);
        }
    }
    out::put(
        &mut t,
        "planned",
        out::int(i64::try_from(planned).unwrap_or(i64::MAX)),
    );
    out::put_table(&mut t, "parts", reads);
    out::put_table(&mut t, "trials", trials);
    t
}

/// The time after which a typed letter begins a new word, by `type_after`,
/// which runs the letters' trial of a number and a pause in milliseconds:
/// every pause of `PAUSES_MS`, then `TYPE_BISECTIONS` halfway between the
/// two bounds. Where letters select nothing, that is the answer, and no more
/// are typed.
fn letters_table(mut type_after: impl FnMut(usize, u64) -> Option<Done>) -> Table {
    let mut t = Table::new();
    let mut bounds = Bounds::default();
    let halves = (0..TYPE_BISECTIONS).map(|_| None);
    let pauses = PAUSES_MS.into_iter().map(Some).chain(halves);
    for (n, pause) in pauses.enumerate() {
        let Some(pause_ms) = pause.or_else(|| bounds.middle_ms().map(u64::from)) else {
            break;
        };
        let done = type_after(n, pause_ms);
        match done.as_ref().and_then(|done| letters_in(done).ok()) {
            Some((Some(typed), ms)) => bounds.note(Some((typed, ms))),
            Some((None, _)) => {
                out::put(&mut t, "answer", out::text("no selection by letters"));
                return t;
            }
            None => {}
        }
    }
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
    t
}

fn method_text() -> String {
    format!(
        "per part (parts: a picture <part>.png of its window) a titled window (content {} x {} pt) with one control: keys-list an NSTableView of {} rows at {}, keys-tree an NSOutlineView of the same rows there, the first with two children and closed, keys-source-list the same in NSTableViewStyleSourceList, each with allowsMultipleSelection NO (single), YES (several) and NO with a context menu (with_menu); keys-menu a view at {} whose context menu a right press opens (by_pointer) and a pull-down button at {} whose menu Space opens (by_key); keys-popup an NSPopUpButton there, {CHOSEN:?} chosen; keys-fields an NSComboBox (Item 1 to Item {COMBO_ITEMS}, index {COMBO_CHOSEN} chosen, its text selected) and a text field (caret at {CARET_AT}) at {}, a second text field at {}, which has the focus in field_beside; keys-controls, at the pull-down button's origin and sized to fit, a push button, a check box, a radio button (with no action, so in no group), a switch, a segmented control (_off and _on, _first_chosen and _second_chosen: its value before the trial) and a slider (as wide as that button, 0 to {SLIDER_MAX}, set to its middle), Space and Return pressed (\"space down\") and let go ({HALF_MS} ms later, \"space up\") as two events, and the slider's groove pressed {GROOVE_AT} of its width along; keys-columns an NSTableView of the rows in two columns with the headers {COLUMNS:?} there, allowsColumnSelection YES (columns) and NO (rows_only), Header(n) the middle of a column's header; keys-arrow an NSOutlineView of the rows in NSTableViewStylePlain (plain) and SourceList (source_list), the first a closed folder holding a folder of one row and a row (rows: 24 closed, 26 open, 27 with the inner one open too), a new window for each trial: pressed at the pixel n points from the first row's leading end half-way down it (Along(n)), n points below its top at the arrow's middle (Below(n)) and at the middle of frameOfOutlineCellAtRow: (Arrow); parts.<part> has the row's, the arrow's and the cell's rects in the view's coordinates. In a right-to-left process (application_layout_direction) the menus' controls are mirrored in the window. The menus' items are {MENU_ITEMS:?}, {DISABLED:?} disabled, {WITH_SUBMENU:?} with the submenu {SUBMENU_ITEMS:?}; no item has an action. Per trial (trials.<part>_<name>): the rows named selected through the API and scrolled to (a trial with none selected, a combo box's and one after a failed run has a new window), the control made first responder where the trial types a key and no view where it does not, {} ms (6 s before typed letters) since the last trial, the cursor parked {} before a menu's; then its events, posted at the HID event tap by a timer in the run loop's common modes, a press from its mouse-down to its mouse-up by a second thread. Every ms counts from one moment just before the first event. events: each event, when it was posted, whether the application took it out of its queue by the end of its time (seen_by_the_application; a list of all it took by the trial's end stands beside events), the pixel under a pointer pressed or dragged onto an item before the event and after its time, and after: the state at the step's or the press's end. changes: each read, every {} ms where AppKit lets the timer run, that differs from the one before, with the entries that changed and the time since the read before, by which it can be late. menu_windows_listed: the process's windows but those before the trial, as number@alpha, listed by a third thread until they are gone. The state: row (the one selected row's name; \"not one\" for none or several, and a tree's names hold only while it is closed), selected_rows, rows (numberOfRows), clip_y (the clip view's origin), item and submenu_item (highlightedItem), chosen (the pop-up button's selectedItem), chosen_index, text and selection (the combo box's or the field's, its editor's where it has one), selected_columns (numberOfSelectedColumns of a table of two), state, highlighted, selected_segment and doubleValue (the controls' own), menu_windows (those at an alpha above 0), {FULL}, first_responder, and, where a row is pressed, {PIXEL}: the screen's pixel {ROW_PIXEL_INSET} pt in from that row's right end, which shows when it is drawn selected. An item's point is the middle of its share of the menu window's height. No event is posted where the application is not active, the window not key or (for a key) the control not focused with no menu open, or another window lies at the point; the points of a menu not open yet are not checked. A run fails where an event with no menu open is not seen by the application, and where the last events to an open menu changed nothing and Escape after them (\"escape as the proof\") changes nothing either; a needed state not reached fails it too. A trial with a step that changed nothing is run until two runs end every step in the same state; at most {TRIES} runs in all (failed_runs). parts.<part>.letters: \"b\" then \"e\", the pauses {PAUSES_MS:?} ms, then up to {TYPE_BISECTIONS} halfway between the longest that held the word (\"be\" chose beta) and the shortest that began a new one (echo), by the measured time between the two posts; \"no selection by letters\" where both arrived and moved nothing",
        CONTENT.width,
        CONTENT.height,
        ROWS.len(),
        rect_text(LIST_FRAME),
        rect_text(VIEW_FRAME),
        rect_text(BUTTON_FRAME),
        rect_text(TEXT_FRAME),
        rect_text(OTHER_FRAME),
        click_rest().as_millis(),
        park_text(Parking::Events),
        TICK * 1000.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macos::buttons::interaction::WATCHDOG;

    fn cases() -> Vec<&'static str> {
        crate::REMAINING
            .into_iter()
            .filter(|case| case.starts_with("keys-"))
            .collect()
    }

    /// Without it a case of the command line could run no trial at all.
    #[test]
    fn every_keys_case_has_trials() {
        assert_eq!(cases().len(), 9);
        for case in cases() {
            assert!(!parts(case).is_empty(), "{case}");
            assert!(parts(case).iter().all(|p| !p.trials.is_empty()), "{case}");
        }
        assert!(parts("tooltip").is_empty());
    }

    /// Two trials of one name would leave one result in the output; a trial
    /// as long as the watchdog's time, its proof included, would get its
    /// Escape; a button left held would reach the next trial.
    #[test]
    fn each_trial_has_its_own_name_ends_in_time_and_holds_no_button() {
        for case in cases() {
            for part in parts(case) {
                let mut trials = part.trials.clone();
                if let Some(letters) = &part.letters {
                    trials.extend(
                        PAUSES_MS
                            .iter()
                            .enumerate()
                            .map(|(n, ms)| letter_trial(letters, n, *ms)),
                    );
                }
                let mut names: Vec<&str> = trials.iter().map(|t| t.name.as_str()).collect();
                let all = names.len();
                names.sort_unstable();
                names.dedup();
                assert_eq!(names.len(), all, "{case} {}", part.name);
                for trial in &trials {
                    let at = format!("{case} {} {}", part.name, trial.name);
                    let time: Duration = trial.steps.iter().map(|s| s.wait).sum();
                    let proof = Duration::from_millis(CLOSE_MS);
                    assert!(time.saturating_add(proof) < WATCHDOG, "{at}");
                    assert!(trial.start.iter().all(|row| *row < ROWS.len()), "{at}");
                    let held = trial
                        .steps
                        .iter()
                        .filter_map(|s| match s.act {
                            Act::Mouse(mouse, _, _) => Some(mouse),
                            Act::Key(..) | Act::Half(..) | Act::Wheel(_) => None,
                        })
                        .next_back()
                        .and_then(Mouse::release);
                    assert_eq!(held, None, "{at}");
                }
            }
        }
    }

    /// A key left down would repeat into the next trial.
    #[test]
    fn a_key_pressed_alone_is_let_go_by_the_next_step() {
        for part in parts("keys-controls") {
            for trial in &part.trials {
                let mut down = None;
                for step in &trial.steps {
                    if let Act::Half(_, code, pressed) = step.act {
                        assert_eq!(down, (!pressed).then_some(code), "{}", trial.name);
                        down = pressed.then_some(code);
                    } else {
                        assert_eq!(down, None, "{}", trial.name);
                    }
                }
                assert_eq!(down, None, "{}", trial.name);
            }
        }
    }

    /// A list of one selected row cannot start with three.
    #[test]
    fn a_list_of_one_row_starts_with_at_most_one() {
        assert!(list_trials(false).iter().all(|t| t.start.len() <= 1));
        assert!(list_trials(true).iter().any(|t| t.start.len() == 3));
    }

    /// The row the Shift trials click is the one their click must select.
    #[test]
    fn the_clicked_row_is_the_one_asked_for() {
        let wanted = row_name(12).map(Want::On);
        assert!(click_on_12().iter().any(|step| Some(step.want) == wanted));
    }

    fn state(key: &str, name: &str, menus: i64) -> Table {
        let mut t = Table::new();
        out::put(&mut t, key, out::text(name));
        out::put(&mut t, "menu_windows", out::int(menus));
        t
    }

    /// A state not reached must fail its run, not stand as a measurement.
    #[test]
    fn a_state_not_reached_is_told() {
        let on = Want::On("bravo");
        assert_eq!(unmet(on, &state("row", "bravo", 0)), None);
        assert_eq!(unmet(on, &state("item", "bravo", 1)), None);
        assert!(unmet(on, &state("row", "alpha", 0)).is_some());
        assert_eq!(unmet(Want::Any, &Table::new()), None);
        assert!(unmet(Want::Menu, &Table::new()).is_some());
        assert!(unmet(Want::Menu, &state("item", "", 0)).is_some());
        assert_eq!(unmet(Want::Menu, &state("item", "", 1)), None);
        assert!(unmet(Want::Submenu, &state("item", "", 1)).is_some());
        assert_eq!(unmet(Want::Submenu, &state("item", "", 2)), None);
    }

    #[test]
    fn a_change_holds_what_changed_alone() {
        let (old, new) = (state("row", "alpha", 0), state("row", "bravo", 0));
        assert!(changed(&old, &old).is_empty());
        let change = changed(&old, &new);
        assert_eq!(change.len(), 1);
        assert_eq!(change.get("row"), new.get("row"));
        assert_eq!(changed(&Table::new(), &new), new);
    }

    /// A row redrawn or a menu fading by an earlier event is no sign that a
    /// later one arrived.
    #[test]
    fn a_late_pixel_or_fade_is_not_judged() {
        let plain = state("row", "alpha", 1);
        let mut faded = plain.clone();
        out::put(&mut faded, PIXEL, out::text("#000000ff"));
        out::put(&mut faded, FULL, out::int(0));
        assert_eq!(judged(&faded), plain);
    }

    fn run_of(before: &str, b: &str, e: &str, apart_ms: f64) -> Done {
        Done {
            start: state("row", before, 0),
            ends: vec![state("row", b, 0), state("row", e, 0)],
            sent_ms: vec![10.0, 10.0 + apart_ms],
            quiet: false,
        }
    }

    /// A lost "b" or "e" must not count as a new word or a held one; letters
    /// that move nothing are an answer.
    #[test]
    fn letters_are_told_by_both_rows() {
        let outcome = |b, e| letters_in(&run_of("alpha", b, e, 300.0)).map(|(typed, _)| typed);
        assert!(matches!(outcome("bravo", "beta"), Ok(Some(Typed::Held))));
        assert!(matches!(outcome("bravo", "echo"), Ok(Some(Typed::NewWord))));
        assert!(matches!(outcome("alpha", "alpha"), Ok(None)));
        assert!(outcome("bravo", "bravo").is_err());
        assert!(outcome("alpha", "echo").is_err());
        assert!(letters_in(&Done::default()).is_err());
    }

    /// The pause is halved between the two bounds, by the measured times,
    /// and letters that select nothing are typed once.
    #[test]
    fn the_letters_pause_is_halved() {
        let mut asked = Vec::new();
        let t = letters_table(|_, ms| {
            asked.push(ms);
            let e = if ms < 1200 { "beta" } else { "echo" };
            let apart = f64::from(u32::try_from(ms).ok()?);
            Some(run_of("alpha", "bravo", e, apart))
        });
        assert_eq!(asked.get(7..9), Some([1250, 1125].as_slice()));
        let bound = |key: &str| t.get(key).and_then(Value::as_float);
        assert!(bound("longest_held_ms").is_some_and(|ms| ms > 1180.0 && ms < 1200.0));
        assert!(bound("shortest_new_word_ms").is_some_and(|ms| (1200.0..1220.0).contains(&ms)));

        let mut asked = Vec::new();
        let t = letters_table(|_, ms| {
            asked.push(ms);
            Some(run_of("alpha", "alpha", "alpha", 200.0))
        });
        assert_eq!(asked.len(), 1);
        assert!(t.contains_key("answer"));
    }

    /// The menus read on macOS 15 and 26 (MENUS-5.1): rows of 22 and 24 pt,
    /// 5 pt above the first and below the last. Each middle lies well inside
    /// its row.
    #[test]
    fn an_items_middle_lies_in_its_row() {
        for height in [22.0, 24.0] {
            let bounds = [10.0, 100.0, 80.0, height * 6.0 + 10.0];
            let mut top = 105.0;
            for index in 0..6 {
                let middle = item_middle(bounds, index, 6);
                assert!(
                    middle.is_some_and(|p| p.x == 50.0
                        && p.y > top + 5.0
                        && p.y < top + height - 5.0),
                    "{height} {index} {middle:?}"
                );
                top += height;
            }
        }
        assert_eq!(item_middle([0.0; 4], 6, 6), None);
    }
}
