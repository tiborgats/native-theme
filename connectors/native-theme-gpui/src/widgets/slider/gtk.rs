//! A slider's wheel and presses under `slider.interaction` `GtkScale`
//! (native-theme `SliderInteraction::GtkScale`, gnome-rows.md GN-93.2,
//! GN-93.3): [`pointer()`], a layer under the slider's thumb that takes them
//! before gpui-base's track and thumb do.

use std::time::Duration;

use gpui::{
    App, Axis, Canvas, DispatchPhase, Entity, FocusHandle, Hitbox, HitboxBehavior, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollDelta, ScrollEvent, Task,
    WeakEntity, Window, canvas, point, px,
};
use gpui_base::slider::{SliderEvent, SliderState};

use super::{qt, steps};
use crate::widgets::lengths::{minus, plus, times};
use crate::widgets::number_field::NOTCH_LINES;
use crate::widgets::ring_stay::{key_presses, key_since_turn, wheel_turned};

/// The waits of a press held with Shift on the groove, from it to its second
/// page and between those after it (GN-93.3).
const REPEATS: (Duration, Duration) = (Duration::from_millis(750), Duration::from_millis(250));

/// The steps the value creeps by in each frame under the secondary button,
/// a twentieth (GN-93.3).
const CREEP_STEPS: f32 = 0.05;

/// What a slider under `GtkScale` keeps from one frame to the next.
pub(super) struct Held {
    /// The part of a step the wheel turned since its last whole one.
    wheel: f32,
    /// The pages of a press held with Shift, dropped at the release.
    repeat: Option<Task<()>>,
    /// How far the pointer stands from the middle of the knob the primary
    /// button holds.
    drag: Option<Point<Pixels>>,
    /// The press of the secondary button the value creeps under, counted,
    /// and whether it is held.
    creep: (u64, bool),
    /// The key presses heard in the window as a button was pressed in it
    /// last ([`key_presses`]).
    keys_heard: Option<u64>,
    /// Whether the slider was pressed since it was drawn last with a key as
    /// the input before.
    after_key: bool,
}

impl Held {
    pub(super) fn new(window: &Window, cx: &App) -> Self {
        Self {
            wheel: 0.,
            repeat: None,
            drag: None,
            creep: (0, false),
            keys_heard: key_presses(window, cx),
            after_key: false,
        }
    }

    /// [`Self::after_key`], told once.
    pub(super) fn take_after_key(&mut self) -> bool {
        std::mem::take(&mut self.after_key)
    }
}

/// The steps a turn of the wheel by `delta` moves a `GtkScale` by, up
/// towards the greatest value: a page a notch (GN-93.2). `None` for a turn
/// sideways, which does nothing, and for one in pixels alone (a touchpad's),
/// which no row reads.
fn wheel_steps(delta: &ScrollDelta) -> Option<f32> {
    let lines = match delta {
        ScrollDelta::Lines(lines) => lines.y,
        // A notch of GPUI Fast's Windows wheel set to a screen at a time
        // (the number field's wheel).
        #[cfg(feature = "gpui-fast")]
        ScrollDelta::Pages(pages) => pages.y * NOTCH_LINES,
        ScrollDelta::Pixels(_) => return None,
    };
    (lines != 0.).then_some(lines / NOTCH_LINES * steps::PAGE_STEPS)
}

/// The middle of the knob of `state`, over the travel gpui-base records
/// (`SliderState::bounds`): a horizontal slider's least value at its start
/// edge, the right where `rtl`, a vertical one's at its bottom.
fn knob(state: &SliderState, axis: Axis, rtl: bool) -> Point<Pixels> {
    let (travel, share) = (state.bounds(), state.percentage().end);
    let middle = travel.center();
    let (high, wide) = (
        times(travel.size.height, share),
        times(travel.size.width, share),
    );
    match axis {
        Axis::Vertical => point(middle.x, minus(travel.bottom(), high)),
        Axis::Horizontal if rtl => point(minus(travel.right(), wide), middle.y),
        Axis::Horizontal => point(plus(travel.left(), wide), middle.y),
    }
}

/// `at` as seen from `from`.
fn seen_from(at: Point<Pixels>, from: Point<Pixels>) -> Point<Pixels> {
    point(minus(at.x, from.x), minus(at.y, from.y))
}

/// Puts the knob's middle at `at`, off the step grid, as gpui-base does on
/// it (`SliderState::update_value_by_position`).
fn place(
    state: &Entity<SliderState>,
    axis: Axis,
    at: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |s, cx| {
        let step = s.step_value();
        s.set_step(0., window, cx);
        s.update_value_by_position(axis, at, false, window, cx);
        s.set_step(step, window, cx);
    });
}

/// The pointer the value creeps towards, and the slider it stands over.
#[derive(Clone, Copy)]
struct Towards {
    at: Point<Pixels>,
    axis: Axis,
    rtl: bool,
}

impl Towards {
    /// Whether the pointer lies towards the greatest value from the knob's
    /// middle; `None` on it.
    fn up(&self, state: &SliderState) -> Option<bool> {
        let share = state.percentage().end;
        qt::towards(state.bounds(), share, self.axis, self.rtl, self.at)
    }
}

/// Moves `state` by [`CREEP_STEPS`] of a step in each frame from the next
/// one on, `up` or down, until the knob reaches the pointer, the range ends
/// or `press`, of the secondary button, is over.
fn creep(
    state: Entity<SliderState>,
    held: WeakEntity<Held>,
    press: u64,
    up: bool,
    towards: Towards,
    window: &Window,
) {
    window.on_next_frame(move |window, cx| {
        let held_still = held
            .upgrade()
            .is_some_and(|held| held.read(cx).creep == (press, true));
        if !held_still || towards.up(state.read(cx)) != Some(up) {
            return;
        }
        let moved = state.update(cx, |s, cx| {
            let by = s.accessibility_step() * CREEP_STEPS;
            let next = steps::crept(s, if up { by } else { -by });
            let Some(value) = next.filter(|value| *value != s.value()) else {
                return false;
            };
            s.set_value(value, window, cx);
            cx.emit(SliderEvent::Change(value));
            true
        });
        if moved {
            creep(state, held, press, up, towards, window);
        }
    });
}

/// A layer the size of the slider's track, laid under its thumb, that
/// answers the wheel and the presses as `GtkScale` does (native-theme
/// `SliderInteraction::GtkScale`):
///
/// * the wheel over the slider, with the focus or without it and giving
///   none, by a page a notch ([`wheel_steps`]), whatever key is held; taken
///   ahead of a scroll area round the slider, at the range's ends too;
/// * a press of any button anywhere on the slider gives it the focus, as by
///   a key where a key was the input before, no press and no turn of the
///   wheel since ([`Held::take_after_key`]);
/// * the primary button beside the knob puts the knob under the pointer, off
///   the step grid; on the knob it moves nothing; either way the knob goes
///   with the pointer from then on, keeping its place under it;
/// * the primary button with Shift, and the middle one, beside the knob move
///   the value one page towards the pointer; held with Shift, one page after
///   another by [`REPEATS`];
/// * the secondary button held beside the knob lets the value creep towards
///   the pointer ([`creep`]).
///
/// The presses are taken in the capture phase, as gpui-base's thumb keeps
/// one on it to itself, and the moves of a drag go no further, so that
/// gpui-base's own drag, by the steps, does not begin.
pub(super) fn pointer(
    state: Entity<SliderState>,
    held: Entity<Held>,
    focus: FocusHandle,
    axis: Axis,
    rtl: bool,
    knob_size: f32,
) -> Canvas<Hitbox> {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            {
                let (state, held, hitbox) = (state.clone(), held.clone(), hitbox.clone());
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    wheel_turned(window, cx);
                    if !hitbox.should_handle_scroll(window) {
                        return;
                    }
                    let Some(turned) = wheel_steps(&event.delta) else {
                        return;
                    };
                    cx.stop_propagation();
                    let whole = held.update(cx, |held, _| {
                        let (whole, rest) = qt::whole_steps(held.wheel, turned);
                        held.wheel = rest;
                        whole
                    });
                    let turn = |s: &SliderState| steps::stepped(s, whole * s.accessibility_step());
                    steps::commit(&state, turn, window, cx);
                });
            }
            {
                let (state, held, hitbox) = (state.clone(), held.clone(), hitbox.clone());
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    let heard = key_presses(window, cx);
                    let hovered = hitbox.is_hovered(window);
                    let since_turn = key_since_turn(window, cx);
                    held.update(cx, |held, cx| {
                        let before = std::mem::replace(&mut held.keys_heard, heard);
                        if hovered {
                            held.after_key = before != heard && since_turn;
                            cx.notify();
                        }
                    });
                    if !hovered {
                        return;
                    }
                    if !focus.is_focused(window) {
                        window.focus(&focus, cx);
                    }
                    let towards = Towards {
                        at: event.position,
                        axis,
                        rtl,
                    };
                    let (middle, up) = {
                        let s = state.read(cx);
                        (knob(s, axis, rtl), towards.up(s))
                    };
                    let from = seen_from(event.position, middle);
                    let half = px(knob_size / 2.);
                    let on_knob = from.x.abs() <= half && from.y.abs() <= half;
                    match event.button {
                        MouseButton::Left if event.modifiers.shift && !on_knob => {
                            let Some(up) = up else {
                                return;
                            };
                            let repeat = qt::paging(&state, up, REPEATS, window, cx);
                            held.update(cx, |held, _| held.repeat = repeat);
                        }
                        MouseButton::Left => {
                            if !on_knob {
                                place(&state, axis, event.position, window, cx);
                            }
                            let from = if on_knob { from } else { Point::default() };
                            held.update(cx, |held, _| held.drag = Some(from));
                        }
                        MouseButton::Middle if !on_knob => {
                            if let Some(up) = up {
                                qt::page_step(&state, up, window, cx);
                            }
                        }
                        MouseButton::Right if !on_knob => {
                            let Some(up) = up else {
                                return;
                            };
                            let press = held.update(cx, |held, _| {
                                let (presses, _) = held.creep;
                                let press = presses.wrapping_add(1);
                                held.creep = (press, true);
                                press
                            });
                            let held = held.downgrade();
                            creep(state.clone(), held, press, up, towards, window);
                        }
                        _ => {}
                    }
                });
            }
            {
                let hitbox = hitbox.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    let button = event.button;
                    let taken = [MouseButton::Left, MouseButton::Middle, MouseButton::Right];
                    if phase == DispatchPhase::Bubble
                        && taken.contains(&button)
                        && hitbox.is_hovered(window)
                    {
                        cx.stop_propagation();
                    }
                });
            }
            {
                let (state, held) = (state.clone(), held.clone());
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture
                        || event.pressed_button != Some(MouseButton::Left)
                    {
                        return;
                    }
                    let Some(from) = held.read(cx).drag else {
                        return;
                    };
                    cx.stop_propagation();
                    place(&state, axis, seen_from(event.position, from), window, cx);
                });
            }
            {
                let (state, held) = (state.clone(), held.clone());
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    match event.button {
                        MouseButton::Left => held.update(cx, |held, _| {
                            held.repeat = None;
                            held.drag = None;
                        }),
                        MouseButton::Right => {
                            let crept = held.update(cx, |held, _| {
                                let (press, crept) = held.creep;
                                held.creep = (press, false);
                                crept
                            });
                            if crept {
                                state.update(cx, |s, cx| cx.emit(SliderEvent::Release(s.value())));
                            }
                        }
                        _ => {}
                    }
                });
            }
        },
    )
}
