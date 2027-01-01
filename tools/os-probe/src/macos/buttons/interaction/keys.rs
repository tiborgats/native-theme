//! The keys cases (`--button-pass --remaining keys-…`): what AppKit's own
//! list, tree, source list, menu and pop-up button do with each key and press
//! of a table of trials. One driver runs them all: a timer in the run loop's
//! common modes (it fires while a table, a menu or a button tracks the mouse
//! too) posts a trial's events one after the other and reads the control's
//! state every `TICK`, so each step has the state before it, the changes with
//! the time since its event, and the state it ended in.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, Message};
use objc2_app_kit::{
    NSApplication, NSControlSize, NSEvent, NSMenu, NSMenuItem, NSOutlineView, NSPopUpButton,
    NSResponder, NSScrollView, NSTableCellView, NSTableColumn, NSTableView, NSTableViewStyle,
    NSTextField, NSView, NSWindow,
};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventFlags, CGEventTapLocation, CGEventType, CGMouseButton,
    CGWarpMouseCursorPosition,
};
use objc2_foundation::{NSIndexSet, NSPoint, NSRect, NSSize};
use toml::{Table, Value};

use super::trials::{TYPE_REST, close, titled};
use super::{
    KEY_A, KEY_B, KEY_DOWN, KEY_E, KEY_END, KEY_ESCAPE, KEY_HOME, KEY_LEFT, KEY_PAGE_DOWN,
    KEY_PAGE_UP, KEY_RIGHT, KEY_SPACE, KEY_UP, ROWS, click_rest, clip_y, first_responder, list_in,
    pump_for, quartz_in, row_point, watchdog,
};
use crate::macos::buttons::{Parking, Pass, park_text};
use crate::macos::layer::hex;
use crate::macos::shots;
use crate::macos::{SETTLE_STEPS, control_common, ffi, ns, rect_text};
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
/// frame, and the empty point beside each.
const CONTENT: NSSize = NSSize::new(400.0, 320.0);
const LIST_FRAME: NSRect = NSRect::new(NSPoint::new(40.0, 60.0), NSSize::new(320.0, 220.0));
const LIST_BESIDE: NSPoint = NSPoint::new(20.0, 200.0);
const VIEW_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 180.0), NSSize::new(100.0, 100.0));
const BUTTON_FRAME: NSRect = NSRect::new(NSPoint::new(20.0, 200.0), NSSize::new(140.0, 24.0));
const MENU_BESIDE: NSPoint = NSPoint::new(360.0, 280.0);

/// How far in from its right edge a pressed row's pixel is read, clear of
/// its text.
const ROW_PIXEL_INSET: f64 = 40.0;

/// The menus' items: "b" begins bravo and beta, "be" beta, "e" echo.
const MENU_ITEMS: [&str; 6] = ["alpha", "bravo", "beta", "charlie", "delta", "echo"];
const WITH_SUBMENU: &str = "charlie";
const DISABLED: &str = "delta";
const SUBMENU_ITEMS: [&str; 2] = ["kilo", "lima"];

/// The pop-up button's chosen item before each trial.
const CHOSEN: &str = "beta";

/// The timer's interval in seconds, how long a key's effect is watched
/// where the trial names no other time, and how often a trial is tried.
const TICK: f64 = 0.005;
const KEY_WAIT: Duration = Duration::from_millis(400);
const TRIES: u32 = 3;

/// The settling time after a trial's start state is set, the longest a whole
/// trial takes and the longest its menu takes to leave the screen.
const START_WAIT: Duration = Duration::from_millis(150);
const TRIAL_LIMIT: Duration = Duration::from_secs(15);
const GONE_LIMIT: Duration = Duration::from_millis(1500);

/// The pauses between "b" and "e", in milliseconds (the plain list's exact
/// one is the `type-select` case's).
const PAUSES_MS: [u64; 7] = [200, 500, 1000, 1500, 2000, 3000, 4000];

// ── The table of trials ─────────────────────────────────────────────────────

/// Where a mouse event goes: a row's or a menu item's middle, the control's
/// own, or the empty point beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Row(usize),
    Item(&'static str),
    Control,
    Beside,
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

#[derive(Clone, Copy, Debug)]
enum Act {
    Key(&'static str, u16, CGEventFlags),
    Mouse(Mouse, Place, CGEventFlags),
}

impl Act {
    fn text(self) -> String {
        match self {
            Act::Key(name, _, _) => name.to_owned(),
            Act::Mouse(mouse, place, NO) => format!("{mouse:?} {place:?}"),
            Act::Mouse(mouse, place, flags) => format!("{mouse:?} {place:?} flags {}", flags.0),
        }
    }
}

/// What a step must have reached at its end for the ones after it to say
/// anything; where it has not, the try fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Want {
    Any,
    /// The one selected row, or the highlighted item.
    On(&'static str),
    Menu,
    Submenu,
}

/// One event, how long what it does is watched, and what it must reach.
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
/// them, and the letters, which do not depend on that, only where it does
/// not.
fn list_trials(several: bool) -> Vec<Trial> {
    use Mouse::{Down, Drag, MiddleDown, MiddleUp, RightDown, RightUp, Up};
    use Place::{Beside, Row};
    let shift_down = key_with("shift_down", KEY_DOWN, SHIFT);
    let shift_up = key_with("shift_up", KEY_UP, SHIFT);
    let mut all: Vec<Trial> = LIST_KEYS
        .iter()
        .map(|(name, start, code, flags)| trial(name, start, vec![key_with(*name, *code, *flags)]))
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
            vec![shift_down, shift_down, shift_up, shift_up, shift_up],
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
    if !several {
        all.extend(letter_trials(&[0], &[]));
    }
    all.retain(|t| several || t.start.len() <= 1);
    all
}

/// A right press on a row of a list that has a context menu.
fn right_with_menu() -> Trial {
    trial(
        "right_press_with_a_menu",
        &[0],
        vec![
            mouse(Mouse::RightDown, Place::Row(4), 400),
            mouse(Mouse::RightUp, Place::Row(4), 500).want(Want::Menu),
            key("escape", KEY_ESCAPE).wait(600),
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

/// "b" then "e" after each pause, and "b" twice, after `open`.
fn letter_trials(start: &[usize], open: &[Step]) -> Vec<Trial> {
    let b = key("b", KEY_B).want(Want::On("bravo"));
    let mut all: Vec<Trial> = PAUSES_MS
        .iter()
        .map(|ms| {
            let steps = after(open, &[b.wait(*ms), key("e", KEY_E)]);
            trial(&format!("b_then_e_after_{ms}_ms"), start, steps)
        })
        .collect();
    all.push(trial(
        "b_twice",
        start,
        after(open, &[b.wait(200), key("b", KEY_B)]),
    ));
    for t in &mut all {
        t.letters = true;
    }
    all
}

/// An open menu's keys, after `open`. The letters "a" and "c" bring the
/// highlight to the first item and to the one with the submenu.
fn menu_key_trials(open: &[Step]) -> Vec<Trial> {
    let first = key("a", KEY_A).want(Want::On("alpha"));
    let parent = key("c", KEY_C).want(Want::On(WITH_SUBMENU));
    let (up, left, right) = (
        key("up", KEY_UP),
        key("left", KEY_LEFT),
        key("right", KEY_RIGHT),
    );
    let escape = key("escape", KEY_ESCAPE).wait(600);
    let (space, enter) = (
        key("space", KEY_SPACE).wait(600),
        key("return", KEY_RETURN).wait(600),
    );
    let rows: [(&str, &[Step]); 19] = [
        ("up_twice", &[up, up]),
        ("up_at_first", &[first, up, up]),
        (
            "down_at_last",
            &[
                key("e", KEY_E).want(Want::On("echo")),
                key("down", KEY_DOWN),
            ],
        ),
        ("home", &[parent, key("home", KEY_HOME)]),
        ("end", &[first, key("end", KEY_END)]),
        ("page_up", &[parent, key("page_up", KEY_PAGE_UP)]),
        ("page_down", &[first, key("page_down", KEY_PAGE_DOWN)]),
        ("left_and_right_on_an_item", &[first, left, right]),
        (
            "right_on_a_submenus_item",
            &[parent, right.wait(600), key("down", KEY_DOWN), left, left],
        ),
        (
            "left_on_a_submenus_item",
            &[parent, left.wait(600), key("down", KEY_DOWN), right, right],
        ),
        (
            "escape_in_a_submenu",
            &[parent, right.wait(600).want(Want::Submenu), escape],
        ),
        ("return_on_a_submenus_item", &[parent, enter]),
        ("space_on_a_submenus_item", &[parent, space]),
        ("return_on_an_item", &[first, enter]),
        (
            "keypad_enter_on_an_item",
            &[first, key("keypad_enter", KEY_KEYPAD_ENTER).wait(600)],
        ),
        ("space_on_an_item", &[first, space]),
        ("tab_on_an_item", &[first, key("tab", KEY_TAB).wait(600)]),
        ("f4", &[first, key("f4", KEY_F4).wait(600)]),
        (
            "option_down",
            &[first, key_with("option_down", KEY_DOWN, OPT).wait(600)],
        ),
    ];
    let mut all: Vec<Trial> = rows
        .into_iter()
        .map(|(name, steps)| trial(name, &[], after(open, steps)))
        .collect();
    all.extend(letter_trials(&[], open));
    all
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
                mouse(Up, Item("alpha"), 700),
            ],
        ),
        (
            "press_on_an_item_let_go_beside",
            &[
                onto,
                mouse(Down, Item("alpha"), 300),
                mouse(Drag, Beside, 300),
                mouse(Up, Beside, 700),
            ],
        ),
        (
            "press_beside",
            &[mouse(Down, Beside, 400), mouse(Up, Beside, 700)],
        ),
        ("pointer_leaves", &[onto, mouse(Move, Beside, 600)]),
        (
            "pointer_from_a_submenus_item_to_another",
            &[
                mouse(Move, Item(WITH_SUBMENU), 900).want(Want::Submenu),
                mouse(Move, Item("alpha"), 1500),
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
    let open = mouse(down, Control, 500).want(Want::Menu);
    let onto = mouse(drag, Item("alpha"), 300).want(Want::On("alpha"));
    vec![
        trial(
            "held_and_let_go_on_an_item",
            &[],
            vec![open, onto, mouse(up, Item("alpha"), 700)],
        ),
        trial(
            "held_and_let_go_beside",
            &[],
            vec![open, onto, mouse(drag, Beside, 300), mouse(up, Beside, 700)],
        ),
        trial(
            "held_and_let_go_where_pressed",
            &[],
            vec![open.wait(1200), mouse(up, Control, 900)],
        ),
        trial(
            "short_click",
            &[],
            vec![mouse(down, Control, 40), mouse(up, Control, 1200)],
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

/// The control of a part of a case.
#[derive(Clone, Copy, Debug)]
enum Build {
    Table { several: bool },
    Tree { several: bool, source_list: bool },
    Context,
    PullDown,
    PopUp,
}

/// A part of a case: a window of its own with one control, and its trials.
struct Part {
    name: &'static str,
    build: Build,
    trials: Vec<Trial>,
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
    let modes = [("single", false), ("several", true)];
    match case {
        "keys-list" => modes
            .map(|(name, several)| Part {
                name,
                build: Build::Table { several },
                trials: list_trials(several),
            })
            .into(),
        "keys-tree" | "keys-source-list" => modes
            .map(|(name, several)| Part {
                name,
                build: Build::Tree {
                    several,
                    source_list: case == "keys-source-list",
                },
                trials: tree_trials(several),
            })
            .into(),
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
                },
                Part {
                    name: "by_key",
                    build: Build::PullDown,
                    trials: menu_key_trials(&by_key),
                },
            ]
        }
        "keys-popup" => {
            let mut trials: Vec<Trial> = CLOSED_KEYS
                .iter()
                .map(|(name, code, flags)| {
                    trial(name, &[], vec![key_with(*name, *code, *flags).wait(600)])
                })
                .collect();
            trials.extend(menu_key_trials(&by_key));
            trials.extend(menu_press_trials(&by_click));
            trials.extend(held_trials(Mouse::Down, Mouse::Drag, Mouse::Up));
            vec![Part {
                name: "popup",
                build: Build::PopUp,
                trials,
            }]
        }
        _ => Vec::new(),
    }
}

// ── The controls and their state ────────────────────────────────────────────

/// A window with the control of a part, and what its state is read from.
#[derive(Clone)]
struct Subject {
    window: Retained<NSWindow>,
    content: Retained<NSView>,
    control: Retained<NSView>,
    list: Option<Retained<NSTableView>>,
    menu: Option<Retained<NSMenu>>,
    submenu: Option<Retained<NSMenu>>,
    popup: Option<Retained<NSPopUpButton>>,
    beside: NSPoint,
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

/// An outline view of `ROWS` in a scroll view at `LIST_FRAME`, the first
/// with two children, closed. Its source is kept for the rest of the
/// process, which ends after its one case.
fn tree_in(pass: &Pass<'_>, content: &NSView, source_list: bool) -> Retained<NSTableView> {
    let mtm = pass.mtm;
    let width = LIST_FRAME.size.width - 20.0;
    let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), LIST_FRAME);
    scroll.setHasVerticalScroller(true);
    let outline = NSOutlineView::new(mtm);
    if source_list {
        outline.setStyle(NSTableViewStyle::SourceList);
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
    nodes.extend([node("yankee", Vec::new()), node("zulu", Vec::new())]);
    let source = ffi::OutlineSource::new(mtm, nodes, (0..ROWS.len()).collect());
    ffi::set_outline_source(&outline, Some(&source));
    let _ = Retained::into_raw(source);
    scroll.setDocumentView(Some(&outline));
    content.addSubview(&scroll);
    outline.reloadData();
    scroll.tile();
    let table: &NSTableView = &outline;
    table.retain()
}

impl Subject {
    fn build(pass: &Pass<'_>, build: Build) -> Result<Self, String> {
        let mtm = pass.mtm;
        let (window, content) = titled(pass, CONTENT)?;
        match build {
            Build::Table { several } | Build::Tree { several, .. } => {
                let list = if let Build::Tree { source_list, .. } = build {
                    tree_in(pass, &content, source_list)
                } else {
                    let (list, source) = list_in(pass, &content, LIST_FRAME, None);
                    let _ = Retained::into_raw(source);
                    list
                };
                list.setAllowsMultipleSelection(several);
                Ok(Subject {
                    window,
                    content,
                    control: view(&list),
                    list: Some(list),
                    menu: None,
                    submenu: None,
                    popup: None,
                    beside: LIST_BESIDE,
                })
            }
            Build::Context => {
                let control = ffi::FocusView::new(mtm, VIEW_FRAME);
                content.addSubview(&control);
                let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(""));
                let submenu = fill(mtm, &menu);
                ffi::set_context_menu(&control, &menu);
                Ok(Subject {
                    window,
                    content,
                    control: view(&control),
                    list: None,
                    menu: Some(menu),
                    submenu: Some(submenu),
                    popup: None,
                    beside: MENU_BESIDE,
                })
            }
            Build::PullDown | Build::PopUp => {
                let pulls_down = matches!(build, Build::PullDown);
                let button = NSPopUpButton::initWithFrame_pullsDown(
                    NSPopUpButton::alloc(mtm),
                    BUTTON_FRAME,
                    pulls_down,
                );
                button.setAutoenablesItems(false);
                control_common(&button, NSControlSize::Regular);
                if pulls_down {
                    // A pull-down button's first item is its title.
                    button.addItemWithTitle(&ns("Pull down"));
                }
                let menu = button
                    .menu()
                    .ok_or_else(|| "the button has no menu".to_owned())?;
                let submenu = fill(mtm, &menu);
                content.addSubview(&button);
                Ok(Subject {
                    window,
                    content,
                    control: view(&button),
                    list: None,
                    menu: Some(menu),
                    submenu: Some(submenu),
                    popup: Some(button),
                    beside: MENU_BESIDE,
                })
            }
        }
    }

    /// The state a trial starts from: `start` selected and in view, or the
    /// pop-up button's `CHOSEN`.
    fn reset(&self, start: &[usize]) -> Result<(), String> {
        if let Some(list) = &self.list {
            let rows = list.numberOfRows();
            if usize::try_from(rows).ok() != Some(ROWS.len()) {
                return Err(format!("the list has {rows} rows: a parent is left open"));
            }
            list.scrollRowToVisible(0);
            list.selectRowIndexes_byExtendingSelection(&NSIndexSet::new(), false);
            for row in start {
                list.selectRowIndexes_byExtendingSelection(
                    &NSIndexSet::indexSetWithIndex(*row),
                    true,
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
        Ok(())
    }

    /// The control's state while `menus` menu windows are on the screen, and
    /// the screen's pixel at `pixel_at`; an error where a part of it cannot
    /// be read.
    fn state(&self, menus: usize, pixel_at: Option<NSPoint>) -> Result<Table, String> {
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
        out::put(
            &mut t,
            "menu_windows",
            out::int(i64::try_from(menus).unwrap_or(i64::MAX)),
        );
        out::put(&mut t, "first_responder", first_responder(&self.window));
        if let Some(at) = pixel_at {
            let pixel = shots::screen_pixel(at)?;
            out::put(&mut t, "pressed_row_pixel", out::text(hex(pixel)));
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

/// Why `state` is not what `want` asks for, where it is not.
fn unmet(want: Want, state: &Table) -> Option<String> {
    let menus = state.get("menu_windows").and_then(Value::as_integer);
    let met = match want {
        Want::Any => true,
        Want::On(name) => ["row", "item"]
            .iter()
            .any(|key| state.get(*key).and_then(Value::as_str) == Some(name)),
        Want::Menu => menus.is_some_and(|n| n >= 1),
        Want::Submenu => menus.is_some_and(|n| n >= 2),
    };
    (!met).then(|| format!("{want:?} is not reached: {}", Value::Table(state.clone())))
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
    Ok(ffi::on_screen_windows()?
        .into_iter()
        .filter(|row| row.owner_pid == Some(pid))
        .filter(|row| row.number.is_none_or(|n| !base.contains(&n)))
        .collect())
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

/// One try of a trial, which the timer's ticks carry on.
struct Script {
    mtm: MainThreadMarker,
    app: Retained<NSApplication>,
    subject: Subject,
    primary_height: f64,
    /// The process's windows before the first event; the others are menus.
    base: Vec<i64>,
    /// Quartz points: the control, the empty point beside it, each row (none
    /// for one not wholly in view) and the pressed row's pixel.
    control: NSPoint,
    beside: NSPoint,
    rows: Vec<Option<NSPoint>>,
    pixel_at: Option<NSPoint>,
    /// The menu's window while it was the only one.
    menu_at: Option<[f64; 4]>,
    menus: usize,
    steps: Vec<Step>,
    at: usize,
    /// When the running step's event was posted; `None` before the first.
    since: Option<Instant>,
    ticked: Instant,
    longest_gap: Duration,
    before: Table,
    last: Table,
    changes: Vec<Value>,
    held: Option<(Mouse, NSPoint)>,
    log: Vec<Value>,
    error: Option<String>,
    done: bool,
}

impl Script {
    fn new(pass: &Pass<'_>, subject: &Subject, steps: &[Step]) -> Result<Self, String> {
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
        Ok(Script {
            mtm: pass.mtm,
            app: pass.app.retain(),
            subject: subject.clone(),
            primary_height: pass.primary_height,
            base,
            control: middle(&subject.control),
            beside: quartz_in(pass, &subject.content, subject.beside),
            rows,
            pixel_at,
            menu_at: None,
            menus: 0,
            steps: steps.to_vec(),
            at: 0,
            since: None,
            ticked: Instant::now(),
            longest_gap: Duration::ZERO,
            before: Table::new(),
            last: Table::new(),
            changes: Vec::new(),
            held: None,
            log: Vec::new(),
            error: None,
            done: false,
        })
    }

    /// Read the state; where the running step's time is over, end it and
    /// post the next one's event.
    fn tick(&mut self) {
        if self.done {
            return;
        }
        self.longest_gap = self.longest_gap.max(self.ticked.elapsed());
        self.ticked = Instant::now();
        let read = windows_but(&self.base).and_then(|menus| {
            if let [only] = menus.as_slice() {
                self.menu_at = only.bounds;
            }
            self.menus = menus.len();
            self.subject.state(self.menus, self.pixel_at)
        });
        let now = match read {
            Ok(now) => now,
            Err(reason) => return self.stop(Some(reason)),
        };
        let step = self.steps.get(self.at).copied();
        if let (Some(since), Some(step)) = (self.since, step) {
            if now != self.last {
                let mut change = Table::new();
                let ms = since.elapsed().as_secs_f64() * 1000.0;
                out::put(&mut change, "ms", out::float(ms));
                change.extend(changed(&self.last, &now));
                self.changes.push(Value::Table(change));
                self.last = now;
            }
            if since.elapsed() < step.wait {
                return;
            }
            self.end_step(step);
            if let Some(reason) = unmet(step.want, &self.last) {
                return self.stop(Some(format!("{}: {reason}", step.act.text())));
            }
            self.at = self.at.saturating_add(1);
        } else {
            self.last = now;
        }
        let Some(next) = self.steps.get(self.at).copied() else {
            return self.stop(None);
        };
        self.before = self.last.clone();
        if let Err(reason) = self.post_step(next.act) {
            return self.stop(Some(format!("{}: {reason}", next.act.text())));
        }
        self.since = Some(Instant::now());
        self.ticked = Instant::now();
        self.longest_gap = Duration::ZERO;
    }

    fn end_step(&mut self, step: Step) {
        let mut t = Table::new();
        out::put(&mut t, "event", out::text(step.act.text()));
        out::put_table(&mut t, "before", std::mem::take(&mut self.before));
        out::put(
            &mut t,
            "changes",
            out::array(std::mem::take(&mut self.changes)),
        );
        out::put_table(&mut t, "after", self.last.clone());
        out::put(
            &mut t,
            "watched_ms",
            out::int(i64::try_from(step.wait.as_millis()).unwrap_or(i64::MAX)),
        );
        out::put(
            &mut t,
            "longest_gap_between_reads_ms",
            out::float(self.longest_gap.as_secs_f64() * 1000.0),
        );
        self.log.push(Value::Table(t));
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
                let menu = self.subject.menu.as_ref().ok_or("there is no menu")?;
                let bounds = self.menu_at.ok_or("no menu window was listed alone")?;
                usize::try_from(menu.indexOfItemWithTitle(&ns(title)))
                    .ok()
                    .zip(usize::try_from(menu.numberOfItems()).ok())
                    .and_then(|(index, count)| item_middle(bounds, index, count))
                    .ok_or_else(|| format!("the menu has no item {title}"))
            }
            Place::Control => Ok(self.control),
            Place::Beside => Ok(self.beside),
        }
    }

    /// Why an event may not be posted: the application is not active, the
    /// window not key with no menu open, or the window under a mouse event's
    /// point (Quartz points) not the probe's own, a menu item's not a menu's.
    fn refused(&self, mouse_at: Option<(Place, NSPoint)>) -> Result<(), String> {
        let window = &self.subject.window;
        if !self.app.isActive() {
            return Err("the probe's application is not active".to_owned());
        }
        if self.menus == 0 && !window.isKeyWindow() {
            return Err("the window is not key".to_owned());
        }
        let Some((place, at)) = mouse_at else {
            return Ok(());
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

    /// Post `act`'s event. One that lets go of a button is posted whatever
    /// lies under it.
    fn post_step(&mut self, act: Act) -> Result<(), String> {
        let made = match act {
            Act::Key(_, code, flags) => {
                self.refused(None)?;
                shots::post_key(code, flags)
            }
            Act::Mouse(mouse, place, flags) => {
                let at = self.point(place)?;
                if !mouse.lets_go() {
                    self.refused(Some((place, at)))?;
                }
                if mouse == Mouse::Move {
                    let _ = CGWarpMouseCursorPosition(at);
                }
                let made = post(mouse, at, flags);
                if made {
                    self.held = mouse.release().map(|up| (up, at));
                }
                made
            }
        };
        if made {
            Ok(())
        } else {
            Err("the CGEvent is NULL: not posted".to_owned())
        }
    }

    /// End the try: a button still held is let go, an open menu cancelled.
    fn stop(&mut self, error: Option<String>) {
        if let Some((up, at)) = self.held.take() {
            let _ = post(up, at, NO);
        }
        if self.menus > 0
            && let Some(menu) = &self.subject.menu
        {
            menu.cancelTracking();
        }
        self.error = error;
        self.done = true;
    }
}

/// One try of `trial`: its steps as far as they went, and why it failed,
/// where it did.
fn attempt(pass: &Pass<'_>, subject: &Subject, trial: &Trial) -> (Vec<Value>, Result<(), String>) {
    let script = match start(pass, subject, trial) {
        Ok(script) => script,
        Err(reason) => return (Vec::new(), Err(reason)),
    };
    let base = script.base.clone();
    let script = Rc::new(RefCell::new(script));
    let timer = {
        let script = Rc::clone(&script);
        ffi::common_modes_timer(pass.mtm, TICK, move || {
            if let Ok(mut script) = script.try_borrow_mut() {
                script.tick();
            }
        })
    };
    let ended = Arc::new(AtomicBool::new(false));
    let dog = watchdog(&ended);
    let started = Instant::now();
    while started.elapsed() < TRIAL_LIMIT && !script.try_borrow().is_ok_and(|s| s.done) {
        pump_for(pass.app, Duration::from_millis(5));
    }
    timer.invalidate();
    ended.store(true, Ordering::Release);
    let escaped = dog.join().unwrap_or(true);
    let (log, mut result) = match script.try_borrow_mut() {
        Ok(mut s) => {
            if !s.done {
                s.stop(Some("the trial did not end in its time".to_owned()));
            }
            let log = std::mem::take(&mut s.log);
            (log, s.error.take().map_or(Ok(()), Err))
        }
        Err(_) => (Vec::new(), Err("the trial's script is in use".to_owned())),
    };
    let closing = Instant::now();
    loop {
        match windows_but(&base) {
            Ok(menus) if menus.is_empty() => break,
            Ok(_) if closing.elapsed() < GONE_LIMIT => {
                pump_for(pass.app, Duration::from_millis(20));
            }
            Ok(_) => {
                result = result.and(Err("a menu is still on the screen after it".to_owned()));
                break;
            }
            Err(reason) => {
                result = result.and(Err(reason));
                break;
            }
        }
    }
    if escaped {
        result = result.and(Err("the watchdog posted Escape".to_owned()));
    }
    (log, result)
}

/// The start state of a try: the window key, the pause since the last
/// trial's events, the cursor clear of a menu, the selection set, and the
/// control the first responder where the first event is a key, else none.
fn start(pass: &Pass<'_>, subject: &Subject, trial: &Trial) -> Result<Script, String> {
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
    let by_key = matches!(trial.steps.first().map(|s| s.act), Some(Act::Key(..)));
    let responder: Option<&NSResponder> = if by_key { Some(&subject.control) } else { None };
    if !window.makeFirstResponder(responder) {
        return Err("makeFirstResponder returned NO".to_owned());
    }
    pump_for(pass.app, START_WAIT);
    Script::new(pass, subject, &trial.steps)
}

/// `trial` tried until it ends as it should, at most `TRIES` times.
fn run(pass: &Pass<'_>, subject: &Subject, trial: &Trial) -> Table {
    let mut t = Table::new();
    let mut failed = Vec::new();
    for _ in 0..TRIES {
        let (steps, result) = attempt(pass, subject, trial);
        out::put(&mut t, "steps", out::array(steps));
        out::put(&mut t, "events_made", out::boolean(result.is_ok()));
        match result {
            Ok(()) => break,
            Err(reason) => failed.push(reason),
        }
    }
    if t.get("events_made").and_then(Value::as_bool) != Some(true) {
        out::put(&mut t, "error", out::unavailable(failed.join("; ")));
    }
    out::put(
        &mut t,
        "failed_tries",
        out::array(failed.into_iter().map(out::text).collect()),
    );
    t
}

/// `[macos.button_pass.remaining]`, the keys case `case`.
pub(in crate::macos::buttons) fn keys_table(pass: &Pass<'_>, case: &str) -> Table {
    let mut t = Table::new();
    out::put(&mut t, "method", out::text(method_text()));
    out::put(
        &mut t,
        "NSEvent_doubleClickInterval_s",
        out::float(NSEvent::doubleClickInterval()),
    );
    let mut planned: usize = 0;
    let mut reads = Table::new();
    let mut trials = Table::new();
    for part in parts(case) {
        let subject = match Subject::build(pass, part.build) {
            Ok(subject) => subject,
            Err(reason) => {
                out::put(
                    &mut t,
                    "error",
                    out::unavailable(format!("{}: {reason}", part.name)),
                );
                continue;
            }
        };
        let mut read = Table::new();
        let _ = pass.present(&subject.window, &mut read);
        pass.settle(&subject.window, SETTLE_STEPS);
        out::put_table(
            &mut read,
            "cursor_parked",
            pass.park(&subject.window, Parking::Events),
        );
        let _ = pass.shot(
            &subject.window,
            &mut read,
            pass.out_dir,
            ".",
            &format!("{}.png", part.name),
        );
        out::put_table(&mut reads, part.name, read);
        let mut add = |subject: &Subject, trial: &Trial| {
            planned = planned.saturating_add(1);
            out::put_table(
                &mut trials,
                &format!("{}_{}", part.name, trial.name),
                run(pass, subject, trial),
            );
        };
        for trial in &part.trials {
            add(&subject, trial);
        }
        if let Some(list) = &subject.list {
            let menu = NSMenu::initWithTitle(NSMenu::alloc(pass.mtm), &ns(""));
            let submenu = fill(pass.mtm, &menu);
            ffi::set_context_menu(list, &menu);
            let with_menu = Subject {
                menu: Some(menu),
                submenu: Some(submenu),
                ..subject.clone()
            };
            add(&with_menu, &right_with_menu());
        }
        close(&subject.window);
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

fn method_text() -> String {
    format!(
        "per part (parts: its window presented, a picture <part>.png) a titled window (content {} x {} pt) with one control: keys-list an NSTableView of {} rows at {}, keys-tree an NSOutlineView of the same rows there, the first with two children and closed, keys-source-list the same in NSTableViewStyleSourceList, each once with allowsMultipleSelection NO (single) and once YES (several); keys-menu a view at {} whose context menu a right press opens (by_pointer) and a pull-down button at {} whose menu Space opens (by_key); keys-popup an NSPopUpButton there, {CHOSEN:?} chosen. The menus' items are {MENU_ITEMS:?}, {DISABLED:?} disabled, {WITH_SUBMENU:?} with the submenu {SUBMENU_ITEMS:?}; no item has an action. Per trial (trials.<part>_<name>): the rows named selected through the API and scrolled to, the control made first responder where the first event is a key and no view where it is a press, {} ms (6 s before typed letters) since the last trial, the cursor parked {} before a menu's; then its steps, each one event posted at the HID event tap by a timer in the run loop's common modes, which reads the state every {} ms. A step holds the event, the state before it, changes (ms since the event was posted, and the entries that changed), the state at its end after watched_ms, and the longest time between two reads (a change is later than it happened by at most that). The state: row (the one selected row's name; \"not one\" for none or several, and a tree's names hold only while it is closed), selected_rows, rows (numberOfRows), clip_y (the clip view's origin), item and submenu_item (highlightedItem), chosen (the button's selectedItem), menu_windows (the process's windows but those before the trial), first_responder, and, where a row is pressed, pressed_row_pixel: the screen's pixel {ROW_PIXEL_INSET} pt in from that row's right end, which shows when it is drawn selected. An item's point is the middle of its share of the menu window's height. No event is posted where the application is not active, the window not key with no menu open, or another window lies at the point; a step whose needed state is not reached ends the try. A failed try is repeated, at most {TRIES} in all (failed_tries)",
        CONTENT.width,
        CONTENT.height,
        ROWS.len(),
        rect_text(LIST_FRAME),
        rect_text(VIEW_FRAME),
        rect_text(BUTTON_FRAME),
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
        assert_eq!(cases().len(), 5);
        for case in cases() {
            assert!(!parts(case).is_empty(), "{case}");
            assert!(parts(case).iter().all(|p| !p.trials.is_empty()), "{case}");
        }
        assert!(parts("tooltip").is_empty());
    }

    /// Two trials of one name would leave one result in the output; a trial
    /// as long as the watchdog's time would get its Escape; a button left
    /// held would reach the next trial.
    #[test]
    fn each_trial_has_its_own_name_ends_in_time_and_holds_no_button() {
        for case in cases() {
            for part in parts(case) {
                let mut names: Vec<&str> = part.trials.iter().map(|t| t.name.as_str()).collect();
                names.push("right_press_with_a_menu");
                let all = names.len();
                names.sort_unstable();
                names.dedup();
                assert_eq!(names.len(), all, "{case} {}", part.name);
                for trial in &part.trials {
                    let at = format!("{case} {} {}", part.name, trial.name);
                    let time: Duration = trial.steps.iter().map(|s| s.wait).sum();
                    assert!(time < WATCHDOG, "{at}");
                    assert!(trial.start.iter().all(|row| *row < ROWS.len()), "{at}");
                    let held = trial
                        .steps
                        .iter()
                        .filter_map(|s| match s.act {
                            Act::Mouse(mouse, _, _) => Some(mouse),
                            Act::Key(..) => None,
                        })
                        .next_back()
                        .and_then(Mouse::release);
                    assert_eq!(held, None, "{at}");
                }
            }
        }
    }

    /// A list of one selected row cannot start with three.
    #[test]
    fn a_list_of_one_row_starts_with_at_most_one() {
        assert!(list_trials(false).iter().all(|t| t.start.len() <= 1));
        assert!(list_trials(true).iter().any(|t| t.start.len() == 3));
    }

    fn state(row: &str, item: &str, menus: i64) -> Table {
        let mut t = Table::new();
        out::put(&mut t, "row", out::text(row));
        out::put(&mut t, "item", out::text(item));
        out::put(&mut t, "menu_windows", out::int(menus));
        t
    }

    /// A lost key must fail its try, not stand as a measurement.
    #[test]
    fn a_state_not_reached_is_told() {
        let on = Want::On("bravo");
        assert_eq!(unmet(on, &state("bravo", "none", 0)), None);
        assert_eq!(unmet(on, &state("not one", "bravo", 1)), None);
        assert!(unmet(on, &state("alpha", "none", 0)).is_some());
        assert_eq!(unmet(Want::Any, &Table::new()), None);
        assert!(unmet(Want::Menu, &Table::new()).is_some());
        assert!(unmet(Want::Menu, &state("", "", 0)).is_some());
        assert_eq!(unmet(Want::Menu, &state("", "", 1)), None);
        assert!(unmet(Want::Submenu, &state("", "", 1)).is_some());
        assert_eq!(unmet(Want::Submenu, &state("", "", 2)), None);
    }

    #[test]
    fn a_change_holds_what_changed_alone() {
        let (old, new) = (state("alpha", "none", 0), state("bravo", "none", 0));
        assert!(changed(&old, &old).is_empty());
        let change = changed(&old, &new);
        assert_eq!(change.len(), 1);
        assert_eq!(change.get("row"), new.get("row"));
        assert_eq!(changed(&Table::new(), &new), new);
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
