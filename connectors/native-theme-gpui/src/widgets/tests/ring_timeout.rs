//! A focus ring that goes a stated time after the last key press and comes
//! back with the next (0.8.4 spec, "Rings and lines", K3;
//! `FocusIndicator::timeout_ms`), on the test clock moved by hand. No preset
//! states the time: a theme patch does.

use std::sync::Arc;
use std::time::Duration;

use gpui_component::input::{Input, InputState};
use native_theme::{
    CheckboxRule, FocusIndicator, FocusKind, InputRule, PartPatch, ResolvedTheme, Stroke, TabRule,
    ThemePatch,
};

use super::*;

/// The time the tests' ring stays, in milliseconds.
const STAYS: u32 = 3000;

/// [`STAYS`] as the clock counts it.
const STAYS_MS: u64 = STAYS as u64;

/// adwaita with one ring for a check box's container, a tab and a text
/// field, which goes `timeout_ms` after the last key press.
fn timed(timeout_ms: Option<u32>) -> ResolvedTheme {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, OUTER),
        Stroke::uniform(1.0, INNER),
        0.0,
        None,
        None,
    );
    ring.timeout_ms = timeout_ms;
    let ring = PartPatch::new().focus(Some(Arc::new(ring)));
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new()
            .checkbox(CheckboxRule::new().container(ring.clone()))
            .tab(TabRule::new().tab(ring.clone()))
            .input(InputRule::new().field(ring)),
    );
    r
}

/// Lets `ms` pass and draws the frame then.
fn pass(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
    redraw(cx);
}

/// Whether both bands of the ring are drawn; they come and go together.
fn rung(cx: &mut VisualTestContext) -> bool {
    let outer = cx.debug_bounds(FOCUS_RING_SELECTOR).is_some();
    let inner = cx.debug_bounds(FOCUS_RING_INNER_SELECTOR).is_some();
    assert_eq!(outer, inner, "the two bands of one ring");
    outer
}

fn checkbox() -> Build {
    Box::new(|_, _| Checkbox::new("c").label("Label").into_any_element())
}

fn tabs() -> Build {
    Box::new(|_, _| {
        TabBar::new("t")
            .child(Tab::new("One"))
            .child(Tab::new("Two"))
            .selected_index(0)
            .into_any_element()
    })
}

fn field() -> Build {
    Box::new(|window, cx| {
        let state = window.use_keyed_state("field-state", cx, |window, cx| {
            InputState::new(window, cx).default_value("Text")
        });
        div()
            .debug_selector(|| "field".into())
            .child(TextField::input(&state, Input::new(&state)))
            .into_any_element()
    })
}

/// A ring a key showed stays until its time has passed, is then gone, comes
/// back with the next key, whichever it is, and goes again; a key pressed
/// meanwhile begins the time anew. Without the time read the ring never
/// goes.
#[gpui::test]
fn a_ring_goes_after_its_time_and_comes_back_with_a_key(cx: &mut TestAppContext) {
    let r = timed(Some(STAYS));
    for (what, build) in [
        ("a check box", checkbox as fn() -> Build),
        ("a tab", tabs),
        ("a text field", field),
    ] {
        let cx = window_with_preset_resolved(cx, &r, build());
        a_key_that_moves_no_focus(cx);
        focus_next(cx);
        redraw(cx);
        assert!(rung(cx), "{what}: shown by a key");
        let at = cx.debug_bounds(FOCUS_RING_SELECTOR);
        pass(cx, STAYS_MS - 1);
        assert!(rung(cx), "{what}: 1 ms before its time");
        pass(cx, 1);
        assert!(!rung(cx), "{what}: after its time");
        pass(cx, STAYS_MS);
        assert!(!rung(cx), "{what}: gone until a key");
        a_key_that_moves_no_focus(cx);
        redraw(cx);
        assert!(rung(cx), "{what}: back with the next key");
        assert_eq!(
            cx.debug_bounds(FOCUS_RING_SELECTOR),
            at,
            "{what}: where it was"
        );
        pass(cx, STAYS_MS - 1);
        a_key_that_moves_no_focus(cx);
        pass(cx, STAYS_MS - 1);
        assert!(rung(cx), "{what}: a key begins the time anew");
        pass(cx, 1);
        assert!(!rung(cx), "{what}: gone again");
    }
}

/// A modifier pressed and let go alone is no key: it neither brings a ring
/// back nor begins its time anew. Counted as one, the ring is back at
/// Shift's release, for which gpui sends a keystroke.
#[gpui::test]
fn a_modifier_alone_brings_no_ring_back(cx: &mut TestAppContext) {
    let r = timed(Some(STAYS));
    let cx = window_with_preset_resolved(cx, &r, checkbox());
    let shift = |cx: &mut VisualTestContext| {
        cx.simulate_modifiers_change(Modifiers::shift());
        cx.simulate_modifiers_change(Modifiers::default());
        redraw(cx);
    };
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
    pass(cx, STAYS_MS - 1);
    shift(cx);
    pass(cx, 1);
    assert!(!rung(cx), "Shift began the time anew");
    shift(cx);
    assert!(!rung(cx), "Shift brought the ring back");
}

/// The ring of a focus a click gave has had no key, so it stays; a key
/// pressed after it begins its time.
#[gpui::test]
fn a_ring_a_click_shows_stays(cx: &mut TestAppContext) {
    let r = timed(Some(STAYS));
    let cx = window_with_preset_resolved(cx, &r, field());
    redraw(cx);
    let at = centre(bounds(cx, "field"));
    cx.simulate_click(at, Modifiers::default());
    redraw(cx);
    assert!(rung(cx), "a field rings at a click");
    pass(cx, 10 * STAYS_MS);
    assert!(rung(cx), "no key was pressed");
    a_key_that_moves_no_focus(cx);
    redraw(cx);
    pass(cx, STAYS_MS);
    assert!(!rung(cx), "its time after the key");
}

/// A theme that states no time keeps its ring, and the bands are the
/// control's own children, where they were before.
#[gpui::test]
fn a_ring_without_a_time_stays(cx: &mut TestAppContext) {
    let (timed, untimed) = (timed(Some(STAYS)), timed(None));
    for build in [checkbox as fn() -> Build, tabs, field] {
        let mut drawn = Vec::new();
        for r in [&untimed, &timed] {
            let cx = window_with_preset_resolved(cx, r, build());
            a_key_that_moves_no_focus(cx);
            focus_next(cx);
            redraw(cx);
            drawn.push((
                cx.debug_bounds(FOCUS_RING_SELECTOR),
                cx.debug_bounds(FOCUS_RING_INNER_SELECTOR),
            ));
            if std::ptr::eq(r, &untimed) {
                pass(cx, 10 * STAYS_MS);
                assert!(rung(cx));
            }
        }
        assert!(drawn[0].0.is_some());
        assert_eq!(drawn[0], drawn[1], "a ring with a time lies where it lay");
    }
}
