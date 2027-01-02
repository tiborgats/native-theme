//! The keys and presses of GNOME's push button, check box, radio, switch and
//! group of toggles (`button.interaction` `GtkButton`, gnome-rows.md GN-89.25
//! and GN-89.26), and what Qt's do in their place.

use std::time::Duration;

use gpui::MouseButton;
use native_theme::ButtonInteraction;

use super::button::{key_down, key_up};
use super::*;
use crate::widgets::Button;

const GTK: ButtonInteraction = ButtonInteraction::GtkButton;
const QT: ButtonInteraction = ButtonInteraction::QAbstractButton;

/// What a control asked for, in order: a click of the button as `true`, the
/// index of a segment as whether it is the second.
pub(super) type Asked = Rc<RefCell<Vec<bool>>>;

/// A control, chosen or not, that notes what it asks for.
pub(super) type Control = fn(bool, Asked) -> AnyElement;

fn button(_: bool, asked: Asked) -> AnyElement {
    Button::new("control")
        .label("B")
        .on_click(move |_, _, _| asked.borrow_mut().push(true))
        .into_any_element()
}

pub(super) fn check_box(on: bool, asked: Asked) -> AnyElement {
    Checkbox::new("c")
        .label("Label")
        .checked(on)
        .on_change(move |next, _, _| asked.borrow_mut().push(*next))
        .into_any_element()
}

fn radio(on: bool, asked: Asked) -> AnyElement {
    Radio::new("r")
        .label("Label")
        .checked(on)
        .on_change(move |next, _, _| asked.borrow_mut().push(*next))
        .into_any_element()
}

pub(super) fn switch(on: bool, asked: Asked) -> AnyElement {
    Switch::new("s")
        .label("Label")
        .checked(on)
        .on_change(move |next, _, _| asked.borrow_mut().push(*next))
        .into_any_element()
}

/// Two segments, the second chosen where `on`, else none.
pub(super) fn segments(on: bool, asked: Asked) -> AnyElement {
    SegmentedControl::new("seg")
        .segments([
            Segment::new("One").debug_selector(|| "first".into()),
            Segment::new("Two").debug_selector(|| "second".into()),
        ])
        .selected(if on { 1 } else { usize::MAX })
        .on_change(move |ix, _, _| asked.borrow_mut().push(*ix == 1))
        .into_any_element()
}

/// Every control with the selector of what a press lands on.
pub(super) const CONTROLS: [(Control, &str); 5] = [
    (button, "control"),
    (check_box, "native-checkbox-row"),
    (radio, "native-checkbox-row"),
    (switch, "native-switch-row"),
    (segments, "second"),
];

/// A window of `build`'s control, `on` or not, under `interaction`.
pub(super) fn control_window(
    cx: &mut TestAppContext,
    interaction: ButtonInteraction,
    build: Control,
    on: bool,
) -> (&mut VisualTestContext, Asked) {
    let asked = Asked::default();
    let noted = asked.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.button.interaction = Some(interaction),
        Box::new(move |_, _| {
            div()
                .p(px(20.))
                .child(build(on, noted.clone()))
                .into_any_element()
        }),
    );
    redraw(cx);
    (cx, asked)
}

const NOTHING: [bool; 0] = [];

/// What was asked since the last look.
pub(super) fn said(asked: &Asked) -> Vec<bool> {
    std::mem::take(&mut *asked.borrow_mut())
}

pub(super) fn has_focus(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| window.focused(cx).is_some())
}

/// GN-89.26: Space and Enter act as they go down, not at a repeat of the held
/// key nor at its release. By gpui's keyboard click, which the controls take
/// without these rules, the press would ask nothing and the release would.
#[gpui::test]
fn gnomes_controls_act_at_the_keys_press(base: &mut TestAppContext) {
    for (build, selector) in CONTROLS {
        for key in ["space", "enter"] {
            let mut base = base.clone();
            let (cx, asked) = control_window(&mut base, GTK, build, false);
            focus_next(cx);
            redraw(cx);
            key_down(cx, key, false);
            // Tab came to the first of the segments.
            let want = selector != "second";
            assert_eq!(said(&asked), [want], "{selector}, {key}: the press");
            redraw(cx);
            key_down(cx, key, true);
            redraw(cx);
            key_up(cx, key);
            redraw(cx);
            assert_eq!(said(&asked), NOTHING, "{selector}, {key}: held and let go");
        }
    }
}

/// GN-89.26: on the chosen radio and toggle the keys do nothing; a checked
/// check box and a switch that is on go off.
#[gpui::test]
fn gnomes_chosen_radio_and_toggle_keep_their_keys(base: &mut TestAppContext) {
    let cases: [(Control, &[bool]); 4] = [
        (check_box, &[false]),
        (switch, &[false]),
        (radio, &[]),
        (segments, &[]),
    ];
    for (ix, (build, want)) in cases.into_iter().enumerate() {
        for key in ["space", "enter"] {
            let mut base = base.clone();
            let (cx, asked) = control_window(&mut base, GTK, build, true);
            focus_next(cx);
            if ix == 3 {
                // On the chosen one, wherever Tab came in.
                let second = centre(bounds(cx, "second"));
                cx.simulate_click(second, Modifiers::none());
                said(&asked);
            }
            redraw(cx);
            activate_key(cx, key);
            assert_eq!(said(&asked), want, "case {ix}, {key}");
        }
    }
}

/// GN-89.26: in a group of toggles Right and Left move the focus alone, and
/// Space chooses where it is; in a group of radios an arrow moves and chooses.
#[gpui::test]
fn gnomes_arrows_move_in_a_group(base: &mut TestAppContext) {
    let mut apart = base.clone();
    let (cx, asked) = control_window(&mut apart, GTK, segments, false);
    focus_next(cx);
    for key in ["right", "left", "right"] {
        activate_key(cx, key);
        redraw(cx);
    }
    assert_eq!(said(&asked), NOTHING, "the arrows choose nothing");
    activate_key(cx, "space");
    assert_eq!(said(&asked), [true], "Space chooses the second");

    fn group(_: bool, asked: Asked) -> AnyElement {
        use crate::widgets::RadioGroup;
        RadioGroup::new("g")
            .children([false, true].map(|second| {
                let asked = asked.clone();
                Radio::new(if second { "two" } else { "one" })
                    .label("Label")
                    .on_change(move |_, _, _| asked.borrow_mut().push(second))
            }))
            .into_any_element()
    }
    let moves = [
        ("right", true),
        ("left", false),
        ("down", true),
        ("up", false),
    ];
    let (cx, asked) = control_window(base, GTK, group, false);
    // The group has its Tab stop from the frame after the first, which it
    // asks for (gpui-base's `radio_group.rs`, `RadioGroupScope`).
    cx.run_until_parked();
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    redraw(cx);
    focus_next(cx);
    for (key, second) in moves {
        activate_key(cx, key);
        redraw(cx);
        assert_eq!(said(&asked), [second], "{key}");
    }
}

/// GN-89.25: the pointer acts at the release over the control it was pressed
/// on, however long it was held, off it and back too, and not beside it; the
/// press gives the focus to every one but the switch. A check box and a radio
/// take none elsewhere, a switch takes it.
#[gpui::test]
fn gnomes_controls_act_at_the_pointers_release(base: &mut TestAppContext) {
    for (build, selector) in CONTROLS {
        let mut base = base.clone();
        let (cx, asked) = control_window(&mut base, GTK, build, false);
        let at = centre(bounds(cx, selector));
        let beside = point(px(390.), px(390.));
        let moved = |cx: &mut VisualTestContext, to| {
            cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
            redraw(cx);
        };
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        redraw(cx);
        assert_eq!(
            has_focus(cx),
            selector != "native-switch-row",
            "{selector}: the focus at the press"
        );
        cx.executor().advance_clock(Duration::from_secs(2));
        redraw(cx);
        assert_eq!(said(&asked), NOTHING, "{selector}: held");
        moved(cx, beside);
        cx.simulate_mouse_up(beside, MouseButton::Left, Modifiers::none());
        assert_eq!(said(&asked), NOTHING, "{selector}: let go beside it");
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        moved(cx, beside);
        moved(cx, at);
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        assert_eq!(said(&asked), [true], "{selector}: off it and back");
    }
}

/// GN-89.26 on a button with a menu: the key's press opens it, and its
/// release leaves it open.
#[gpui::test]
fn gnomes_menu_button_opens_at_the_keys_press(base: &mut TestAppContext) {
    fn with_menu(_: bool, _: Asked) -> AnyElement {
        Button::new("control")
            .label("B")
            .menu(|b| b.item(crate::widgets::MenuItem::new("Cut")))
            .into_any_element()
    }
    for key in ["space", "enter"] {
        let mut base = base.clone();
        let (cx, _) = control_window(&mut base, GTK, with_menu, false);
        focus_next(cx);
        redraw(cx);
        key_down(cx, key, false);
        redraw(cx);
        redraw(cx);
        assert!(cx.debug_bounds("native-menu-panel-0").is_some(), "{key}");
        key_up(cx, key);
        redraw(cx);
        redraw(cx);
        assert!(
            cx.debug_bounds("native-menu-panel-0").is_some(),
            "{key}: its release"
        );
    }
}

/// Under Qt's buttons each control keeps its own: Space acts at its release
/// (K177), and a press gives a check box and a radio no focus.
#[gpui::test]
fn qts_controls_act_at_the_release_of_space(base: &mut TestAppContext) {
    for (build, selector) in CONTROLS {
        let mut pressed = base.clone();
        let (cx, asked) = control_window(&mut pressed, QT, build, false);
        focus_next(cx);
        redraw(cx);
        key_down(cx, "space", false);
        redraw(cx);
        assert_eq!(said(&asked), NOTHING, "{selector}: the press");
        key_up(cx, "space");
        // Tab came to the first of the segments.
        let want = selector != "second";
        assert_eq!(said(&asked), [want], "{selector}: the release");

        if selector == "native-checkbox-row" {
            let mut base = base.clone();
            let (cx, _) = control_window(&mut base, QT, build, false);
            let at = centre(bounds(cx, selector));
            cx.simulate_mouse_move(at, None, Modifiers::none());
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            assert!(!has_focus(cx), "the pointer gives no focus");
        }
    }
}
