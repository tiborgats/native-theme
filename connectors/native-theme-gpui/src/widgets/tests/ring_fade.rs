//! A focus ring that comes and goes over a stated transition
//! (`FocusIndicator::transition`), on the test clock moved by hand. No preset
//! states one: a theme patch does.

use std::sync::Arc;

use gpui_component::input::{Input, InputState};
use native_theme::{
    ButtonRule, CheckboxRule, ExpanderRule, FocusIndicator, FocusKind, InputRule, LinkRule,
    PartPatch, ResolvedTheme, SliderRule, Stroke, TabRule, ThemePatch, Timing, Transition,
};

use super::button::same;
use super::fades::pass;
use super::*;

/// How long the tests' ring is on its way, in milliseconds.
const LASTS: u64 = 200;

/// How long it stays after the last key press, where a time is stated.
const STAYS: u32 = 3000;

/// adwaita with one ring for the controls of [`controls`], which comes and
/// goes over `transition` and stays `timeout_ms`.
fn ringed(transition: Option<Transition>, timeout_ms: Option<u32>) -> ResolvedTheme {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, OUTER),
        Stroke::uniform(1.0, INNER),
        0.0,
        None,
        None,
    );
    ring.transition = transition;
    ring.timeout_ms = timeout_ms;
    let ring = PartPatch::new().focus(Some(Arc::new(ring)));
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new()
            .button(ButtonRule::new().body(ring.clone()))
            .checkbox(CheckboxRule::new().container(ring.clone()))
            .expander(ExpanderRule::new().header(ring.clone()))
            .input(InputRule::new().field(ring.clone()))
            .link(LinkRule::new().container(ring.clone()))
            .slider(SliderRule::new().thumb(ring.clone()))
            .tab(TabRule::new().tab(ring)),
    );
    r
}

/// Over [`LASTS`] at an even pace, so that half of the time is half of the
/// ring.
fn linear() -> Option<Transition> {
    Some(Transition {
        duration_ms: LASTS as u32,
        delay_ms: 0,
        timing: Timing::Linear,
    })
}

/// One control of each way a ring is held: one focus handle with one ring or
/// with two, the kit's own text field, and a row of parts of which one has
/// the focus.
fn controls() -> [(&'static str, Build); 7] {
    [
        (
            "a button",
            Box::new(|_, _| Button::new("b").label("B").into_any_element()),
        ),
        (
            "a check box",
            Box::new(|_, _| Checkbox::new("c").label("Label").into_any_element()),
        ),
        (
            "an expander",
            Box::new(|_, _| {
                Expander::new("e")
                    .item(ExpanderItem::new("Details").child("Content"))
                    .into_any_element()
            }),
        ),
        (
            "a text field",
            Box::new(|window, cx| {
                let state = window.use_keyed_state("field-state", cx, |window, cx| {
                    InputState::new(window, cx).default_value("Text")
                });
                TextField::input(&state, Input::new(&state)).into_any_element()
            }),
        ),
        (
            "a link",
            Box::new(|_, _| {
                Link::new("l")
                    .href("https://example.org")
                    .child("L")
                    .into_any_element()
            }),
        ),
        (
            "a slider",
            Box::new(|window, cx| {
                let state = window.use_keyed_state("slider-state", cx, |_, _| SliderState::new());
                Slider::new(&state).into_any_element()
            }),
        ),
        (
            "a tab",
            Box::new(|_, _| {
                TabBar::new("t")
                    .child(Tab::new("One"))
                    .child(Tab::new("Two"))
                    .selected_index(0)
                    .into_any_element()
            }),
        ),
    ]
}

/// How much of the outer and the inner band is painted, each by its colour;
/// 0 where none is.
fn shares(cx: &mut VisualTestContext) -> [f32; 2] {
    [OUTER, INNER].map(|colour| {
        let colour = crate::hsla(colour);
        cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter(|q| {
                    q.border_widths.top.0 > 0.0
                        && same(
                            Hsla {
                                a: 1.0,
                                ..q.border_color
                            },
                            colour,
                        )
                })
                .map(|q| q.border_color.a)
                .fold(0.0, f32::max)
        })
    })
}

/// Asserts that both bands are painted at `share`.
fn stands_at(cx: &mut VisualTestContext, share: f32, what: &str) {
    let now = shares(cx);
    assert!(
        now.iter().all(|band| (band - share).abs() < 0.02),
        "{what}: {now:?} drawn, {share} expected"
    );
}

/// The control takes the focus by a key.
fn enters(cx: &mut VisualTestContext) {
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
}

/// The focus leaves the window's controls.
fn leaves(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
}

/// A ring comes over its 200 ms, half drawn half way, goes the same way from
/// where the focus left it, and turns back from where it stands when the
/// focus comes back; arrived or gone it asks for no frame. Without the
/// transition read it is whole in the first frame and gone with the focus.
#[gpui::test]
fn a_ring_comes_and_goes_over_its_transition(cx: &mut TestAppContext) {
    let r = ringed(linear(), None);
    for (what, build) in controls() {
        let cx = window_with_preset_resolved(cx, &r, build);
        enters(cx);
        stands_at(cx, 0.0, &format!("{what}: as the focus comes"));
        pass(cx, LASTS / 2);
        stands_at(cx, 0.5, &format!("{what}: half way in"));
        pass(cx, LASTS / 2);
        stands_at(cx, 1.0, &format!("{what}: in"));

        leaves(cx);
        stands_at(cx, 1.0, &format!("{what}: as the focus leaves"));
        pass(cx, LASTS / 2);
        stands_at(cx, 0.5, &format!("{what}: half way out"));
        enters(cx);
        stands_at(cx, 0.5, &format!("{what}: as the focus comes back"));
        pass(cx, LASTS / 2);
        stands_at(cx, 0.75, &format!("{what}: half way back"));
        pass(cx, LASTS / 2);
        stands_at(cx, 1.0, &format!("{what}: back"));

        leaves(cx);
        pass(cx, LASTS);
        assert!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
            "{what}: gone"
        );
    }
}

/// A ring that has arrived, and one that has gone, ask for no frame; on its
/// way it asks for each. Without the end read the check box would be drawn
/// again for as long as it is shown.
#[gpui::test]
fn a_ring_asks_for_no_frame_after_its_end(cx: &mut TestAppContext) {
    let r = ringed(linear(), None);
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| Checkbox::new("c").label("Label").into_any_element()),
    );
    enters(cx);
    assert!(pass(cx, LASTS / 2) > 0, "on its way in");
    pass(cx, LASTS / 2);
    pass(cx, LASTS);
    assert_eq!(pass(cx, LASTS), 0, "in");
    leaves(cx);
    assert!(pass(cx, LASTS / 2) > 0, "on its way out");
    pass(cx, LASTS / 2);
    pass(cx, LASTS);
    assert_eq!(pass(cx, LASTS), 0, "gone");
}

/// Under reduced motion, and where the theme states no transition, a ring is
/// whole in the frame the focus comes in and gone in the one it leaves in.
/// Without the first read the ring would still come in 200 ms; the second is
/// every theme's ring until it states a transition.
#[gpui::test]
fn a_ring_without_a_motion_is_there_and_gone_at_once(cx: &mut TestAppContext) {
    for (why, transition, reduced) in [
        ("reduced motion", linear(), true),
        ("no transition", None, false),
    ] {
        let r = ringed(transition, None);
        for (what, build) in controls() {
            let mut app = cx.clone();
            app.update(|cx| cx.set_reduce_motion(reduced));
            let cx = window_with_preset_resolved(&mut app, &r, build);
            enters(cx);
            stands_at(cx, 1.0, &format!("{what}, {why}: in"));
            leaves(cx);
            assert!(
                cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
                "{what}, {why}: gone"
            );
        }
    }
    cx.update(|cx| cx.set_reduce_motion(false));
}

/// Of the controls that show no ring disabled (a button, a check box and a
/// segment keep theirs, dimmed), one disabled while it has the focus loses it
/// as where the focus leaves: no frame draws more of it than the one before.
/// Were it still counted as in focus the ring would stay whole.
#[gpui::test]
fn a_ring_of_a_control_disabled_in_focus_only_goes(cx: &mut TestAppContext) {
    let r = ringed(linear(), None);
    type Made = fn(bool) -> AnyElement;
    let made: [(&str, Made); 2] = [
        ("a link", |off| {
            Link::new("l")
                .href("https://example.org")
                .disabled(off)
                .child("L")
                .into_any_element()
        }),
        ("an expander", |off| {
            Expander::new("e")
                .disabled(off)
                .item(ExpanderItem::new("Details").child("Content"))
                .into_any_element()
        }),
    ];
    for (what, control) in made {
        let mut app = cx.clone();
        let off = Rc::new(Cell::new(false));
        let is_off = off.clone();
        let build: Build = Box::new(move |_, _| control(is_off.get()));
        let cx = window_with_preset_resolved(&mut app, &r, build);
        enters(cx);
        pass(cx, LASTS);
        stands_at(cx, 1.0, &format!("{what}: in"));

        off.set(true);
        repaint(cx);
        let mut before = 1.0;
        for step in 0..4 {
            let [outer, _] = shares(cx);
            assert!(
                outer <= before,
                "{what}, step {step}: {outer} drawn after {before}"
            );
            before = outer;
            pass(cx, LASTS / 4);
        }
        assert!(before < 0.3, "{what}: on its way, {before} drawn");
        stands_at(cx, 0.0, &format!("{what}: gone"));
    }
}

/// A ring whose time has passed since the last key press goes over the
/// transition too, and comes back over it with the next key. Without the
/// transition read there the ring is gone at the end of its time.
#[gpui::test]
fn a_ring_whose_time_has_passed_goes_over_its_transition(cx: &mut TestAppContext) {
    let r = ringed(linear(), Some(STAYS));
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| Checkbox::new("c").label("Label").into_any_element()),
    );
    enters(cx);
    pass(cx, LASTS);
    stands_at(cx, 1.0, "in");
    pass(cx, u64::from(STAYS) - LASTS);
    stands_at(cx, 1.0, "as its time ends");
    pass(cx, LASTS / 2);
    stands_at(cx, 0.5, "half way out");
    pass(cx, LASTS / 2);
    stands_at(cx, 0.0, "out");
    a_key_that_moves_no_focus(cx);
    redraw(cx);
    pass(cx, LASTS / 2);
    stands_at(cx, 0.5, "half way back with the next key");
    pass(cx, LASTS / 2);
    stands_at(cx, 1.0, "back");
}

/// The Tab that takes the focus from a control whose ring has gone draws no
/// ring on it again: one key press moves the focus on and is the last one
/// the ring's time counts from. Read as of that press, the ring the focus
/// left would be whole in the next frame and go over its 200 ms.
#[gpui::test]
fn a_ring_gone_by_its_time_stays_gone_as_tab_leaves(cx: &mut TestAppContext) {
    let r = ringed(linear(), Some(STAYS));
    let after = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let next = after.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            div()
                .on_key_down(|event, window, cx| {
                    if event.keystroke.key == "tab" {
                        window.focus_next(cx);
                    }
                })
                .child(Checkbox::new("c").label("Label"))
                .child(div().id("after").track_focus(&next).size(px(20.)))
                .into_any_element()
        }),
    );
    enters(cx);
    pass(cx, u64::from(STAYS));
    pass(cx, LASTS);
    stands_at(cx, 0.0, "precondition: gone by its time");

    activate_key(cx, "tab");
    redraw(cx);
    assert!(
        cx.update(|window, _| after.is_focused(window)),
        "precondition: the key moved the focus"
    );
    stands_at(cx, 0.0, "as the focus leaves");
    pass(cx, LASTS / 4);
    stands_at(cx, 0.0, "after it has left");
}
