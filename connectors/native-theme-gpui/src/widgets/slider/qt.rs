//! A slider's wheel and presses under `slider.interaction` `QSlider`
//! (native-theme `SliderInteraction::QSlider`, kde-more.md K919, K920,
//! K1013 to K1015, K1033): [`pointer()`], a layer under the slider's thumbs
//! that takes them before gpui-base's track does.

use std::cmp::Ordering;
use std::time::Duration;

use gpui::{
    App, Axis, Canvas, DispatchPhase, Entity, FocusHandle, Hitbox, HitboxBehavior, Modifiers,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollDelta,
    ScrollEvent, Task, Window, canvas,
};
use gpui_base::slider::SliderState;

use super::steps;
use crate::widgets::number_field::NOTCH_LINES;

/// The single steps one notch of the wheel moves a `QSlider` by: three, as
/// K919 read it where the system's wheel lines (`wheelScrollLines`) are 3,
/// the only setting measured.
const NOTCH_SINGLE_STEPS: f32 = 3.0;

/// The wait from a press on the groove to its first repeat: 500 ms, Qt's
/// documented `QAbstractSlider::setRepeatAction` threshold, which K1033
/// read on a coarse timer (476 to 531 ms over 100 trials).
const REPEAT_DELAY: Duration = Duration::from_millis(500);

/// The wait between the groove's repeats after the first: 50 ms, the
/// documented repeat time, K1033's median interval 50.6 ms.
const REPEAT_INTERVAL: Duration = Duration::from_millis(50);

/// What a slider under `QSlider` keeps from one frame to the next.
#[derive(Default)]
pub(super) struct Held {
    /// The part of a single step the wheel turned since its last whole one.
    wheel: f32,
    /// A held press on the groove: its repeat, dropped at the release.
    repeat: Option<Task<()>>,
    /// The handle held by a middle press, from the press to its release.
    middle: bool,
}

/// The single steps a turn of the wheel by `delta` moves a `QSlider` by,
/// up towards the greatest value (K919, K1013): a notch up or down, else
/// sideways where it turns neither up nor down, Qt's +120 sideways (gpui's
/// lines to the left) lowering the value; a notch is
/// [`NOTCH_SINGLE_STEPS`], with Control or Shift one page step
/// ([`steps::PAGE_STEPS`] single steps). `None` for a turn in pixels alone
/// (a touchpad's), which K1013 read moves nothing and is not taken.
pub(super) fn wheel_single_steps(delta: &ScrollDelta, modifiers: &Modifiers) -> Option<f32> {
    let lines = match delta {
        ScrollDelta::Lines(lines) if lines.y == 0.0 => -lines.x,
        ScrollDelta::Lines(lines) => lines.y,
        // A notch of GPUI Fast's Windows wheel set to a screen at a time
        // (the number field's wheel).
        #[cfg(feature = "gpui-fast")]
        ScrollDelta::Pages(pages) if pages.y == 0.0 => -pages.x * NOTCH_LINES,
        #[cfg(feature = "gpui-fast")]
        ScrollDelta::Pages(pages) => pages.y * NOTCH_LINES,
        ScrollDelta::Pixels(_) => return None,
    };
    let notches = lines / NOTCH_LINES;
    let per_notch = if modifiers.control || modifiers.shift {
        steps::PAGE_STEPS
    } else {
        NOTCH_SINGLE_STEPS
    };
    Some(notches * per_notch)
}

/// The whole single steps of `carried` and `turned` together, and the part
/// of one left over: Qt adds the parts of a notch up (K919). A sum that is
/// not finite moves nothing and starts again from none.
pub(super) fn whole_steps(carried: f32, turned: f32) -> (f32, f32) {
    let sum = carried + turned;
    if !sum.is_finite() {
        return (0.0, 0.0);
    }
    let whole = sum.trunc();
    (whole, sum - whole)
}

/// Whether a press at `at` lies towards the greatest value from the
/// handle's centre (`Some(true)`), towards the least (`Some(false)`), or on
/// it (`None`), over the travel gpui-base records (`SliderState::bounds`):
/// a horizontal slider's least value at its start edge, the right where
/// `rtl`, a vertical one's at its bottom.
pub(super) fn towards(
    travel: gpui::Bounds<Pixels>,
    share: f32,
    axis: Axis,
    rtl: bool,
    at: Point<Pixels>,
) -> Option<bool> {
    let f = f32::from;
    let (along, length) = match axis {
        Axis::Vertical => (f(travel.bottom()) - f(at.y), travel.size.height),
        Axis::Horizontal if rtl => (f(travel.right()) - f(at.x), travel.size.width),
        Axis::Horizontal => (f(at.x) - f(travel.left()), travel.size.width),
    };
    let handle = f32::from(length) * share;
    match along.partial_cmp(&handle) {
        Some(Ordering::Greater) => Some(true),
        Some(Ordering::Less) => Some(false),
        _ => None,
    }
}

/// One page step of `state`'s end, up where `up`, as a press on the groove
/// moves it; whether the value moved.
pub(super) fn page_step(
    state: &Entity<SliderState>,
    up: bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let before = state.read(cx).value();
    steps::commit(
        state,
        |s| {
            let page = s.accessibility_step() * steps::PAGE_STEPS;
            steps::stepped(s, if up { page } else { -page })
        },
        window,
        cx,
    );
    state.read(cx).value() != before
}

/// One [`page_step`] now, and then one after another the same way, the next
/// after the first of `waits` and each other after the second, to the
/// range's end: the repeat, which ends where it is dropped. `None` where the
/// first step moved nothing.
pub(super) fn paging(
    state: &Entity<SliderState>,
    up: bool,
    waits: (Duration, Duration),
    window: &mut Window,
    cx: &mut App,
) -> Option<Task<()>> {
    if !page_step(state, up, window, cx) {
        return None;
    }
    let state = state.clone();
    Some(window.spawn(cx, async move |cx| {
        let (mut wait, next) = waits;
        loop {
            cx.background_executor().timer(wait).await;
            wait = next;
            let moved = cx.update(|window, cx| page_step(&state, up, window, cx));
            if !matches!(moved, Ok(true)) {
                break;
            }
        }
    }))
}

/// A layer the size of the slider's track, laid under its thumbs, that
/// answers the wheel and the presses as `QSlider` does (native-theme
/// `SliderInteraction::QSlider`):
///
/// * the wheel over the slider, with the focus or without it and giving
///   none, by [`wheel_single_steps`], the parts of a step adding up
///   ([`whole_steps`]); taken ahead of a scroll area round the slider, in
///   the capture phase of its dispatch (`widgets::wheel`'s
///   `WheelChain` says why); a turn in pixels goes on to what is under it;
/// * a press of any button, on the handle or the groove, gives the slider
///   the focus (K920);
/// * a left press on the groove, anywhere on the slider off the handle's
///   square box (gpui's hitbox, which takes the corners outside the round
///   handle drawn, as K1015 read every point of the box doing), moves one
///   page step towards the pointer at the press, and then, while it is
///   held, one page step after another the same way, the first
///   [`REPEAT_DELAY`] after the press and the next every
///   [`REPEAT_INTERVAL`], up to the range's end, not stopping at the
///   pointer (K920, K1014, K1033); the pointer moved does not drag;
/// * a middle press puts the handle under the pointer and holds it, the
///   handle following the pointer until the middle button comes up (K920,
///   K1014);
/// * a right press changes nothing.
///
/// A left press on the handle is gpui-base's thumb's, which holds it.
pub(super) fn pointer(
    state: Entity<SliderState>,
    held: Entity<Held>,
    focus: FocusHandle,
    axis: Axis,
    rtl: bool,
) -> Canvas<Hitbox> {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            {
                let (state, held, hitbox) = (state.clone(), held.clone(), hitbox.clone());
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture || !hitbox.should_handle_scroll(window) {
                        return;
                    }
                    let Some(turned) = wheel_single_steps(&event.delta, &event.modifiers) else {
                        return;
                    };
                    cx.stop_propagation();
                    let whole = held.update(cx, |held, _| {
                        let (whole, rest) = whole_steps(held.wheel, turned);
                        held.wheel = rest;
                        whole
                    });
                    if whole != 0.0 {
                        steps::commit(
                            &state,
                            |s| steps::stepped(s, whole * s.accessibility_step()),
                            window,
                            cx,
                        );
                    }
                });
            }
            {
                let (focus, hitbox) = (focus.clone(), hitbox.clone());
                window.on_mouse_event(move |_: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture
                        && hitbox.is_hovered(window)
                        && !focus.is_focused(window)
                    {
                        window.focus(&focus, cx);
                    }
                });
            }
            {
                let (state, held, hitbox) = (state.clone(), held.clone(), hitbox.clone());
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble || !hitbox.is_hovered(window) {
                        return;
                    }
                    match event.button {
                        MouseButton::Left => {
                            cx.stop_propagation();
                            let (travel, share) = {
                                let s = state.read(cx);
                                (s.bounds(), s.percentage().end)
                            };
                            let Some(up) = towards(travel, share, axis, rtl, event.position) else {
                                return;
                            };
                            let waits = (REPEAT_DELAY, REPEAT_INTERVAL);
                            let repeat = paging(&state, up, waits, window, cx);
                            if repeat.is_some() {
                                held.update(cx, |held, _| held.repeat = repeat);
                            }
                        }
                        MouseButton::Middle => {
                            cx.stop_propagation();
                            state.update(cx, |s, cx| {
                                s.update_value_by_position(axis, event.position, false, window, cx);
                            });
                            held.update(cx, |held, _| held.middle = true);
                        }
                        _ => {}
                    }
                });
            }
            {
                let (state, held) = (state.clone(), held.clone());
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture
                        || event.pressed_button != Some(MouseButton::Middle)
                        || !held.read(cx).middle
                    {
                        return;
                    }
                    state.update(cx, |s, cx| {
                        s.update_value_by_position(axis, event.position, false, window, cx);
                    });
                });
            }
            {
                let (state, held) = (state.clone(), held.clone());
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    match event.button {
                        MouseButton::Left => held.update(cx, |held, _| held.repeat = None),
                        MouseButton::Middle if held.read(cx).middle => {
                            held.update(cx, |held, _| held.middle = false);
                            state.update(cx, |s, cx| s.handle_release(cx));
                        }
                        _ => {}
                    }
                });
            }
        },
    )
}
