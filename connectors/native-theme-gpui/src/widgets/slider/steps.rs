//! A slider's steps from a key and from an assistive technology, as
//! gpui-base's slider takes them (gpui-base 1.0.0 `src/slider.rs`:
//! `PAGE_STEPS`, `key_delta`, `is_step`, `snap_to_step`, `steppable`,
//! `step_thumb`, `thumb_value_at`, `SliderState::handle_accessibility_set_value`
//! and `SliderState::commit_thumb_value`). [`Slider`](super::Slider) draws
//! its own root, so it answers the keys itself; these rules are base's,
//! written over `SliderState`'s public reads.
//!
//! Ported from gpui-base 1.0.0, Copyright 2024 - 2026 Longbridge
//! <https://longbridge.com>, licensed under the Apache License, Version 2.0
//! (<http://www.apache.org/licenses/LICENSE-2.0>). Changed: the end thumb
//! alone, as the connector's keys move it; the value set and the events
//! emitted on an `Entity<SliderState>` from outside it.

use gpui::{App, Entity, Keystroke, Modifiers, Window};
use gpui_base::slider::{SliderEvent, SliderState, SliderValue};

use crate::widgets::interaction::Toolkit;

/// Steps Page Up and Page Down move the thumb.
pub(super) const PAGE_STEPS: f32 = 10.;

/// How far a key moves the thumb: an arrow `step`, Page Up and Page Down ten
/// of them, Home and End the whole `range`. `None` for any other key and for
/// a key held with a modifier. A horizontal slider grows to the left where
/// `rtl`.
pub(super) fn key_delta(
    keystroke: &Keystroke,
    vertical: bool,
    rtl: bool,
    step: f32,
    range: f32,
) -> Option<f32> {
    if keystroke.modifiers.modified() {
        return None;
    }
    let toward_end = if !vertical && rtl { -step } else { step };
    match keystroke.key.as_str() {
        "right" => Some(toward_end),
        "left" => Some(-toward_end),
        "up" => Some(step),
        "down" => Some(-step),
        "pageup" => Some(step * PAGE_STEPS),
        "pagedown" => Some(-step * PAGE_STEPS),
        "home" => Some(-range),
        "end" => Some(range),
        _ => None,
    }
}

/// The part of its range Right moves AppKit's slider by (native-theme
/// `SliderInteraction::NsSlider`).
const APPKIT_ARROW: f32 = 0.05;

/// [`key_delta`] under the slider rules of `of` (`slider.interaction`):
/// WinUI 3's slider takes no Page Up and no Page Down; AppKit's moves by a
/// twentieth of the range with Right, with Option as without it, and
/// by no less than one step, as the value stands on the steps, and goes to
/// its ends with Page Up and Page Down; GTK's keys are [`gtk_delta`]'s. Every
/// other toolkit's keys, and those of WinUI's and AppKit's no row reads, Left
/// under AppKit's among them, are gpui-base's.
pub(super) fn key_delta_of(
    of: Option<Toolkit>,
    keystroke: &Keystroke,
    vertical: bool,
    rtl: bool,
    step: f32,
    range: f32,
) -> Option<f32> {
    let own = || key_delta(keystroke, vertical, rtl, step, range);
    let key = keystroke.key.as_str();
    match of {
        Some(Toolkit::WinUi) if matches!(key, "pageup" | "pagedown") => None,
        Some(Toolkit::AppKit) => match key {
            "right" => {
                let plain = Keystroke {
                    modifiers: Modifiers {
                        alt: false,
                        ..keystroke.modifiers
                    },
                    ..keystroke.clone()
                };
                key_delta(
                    &plain,
                    vertical,
                    rtl,
                    (range * APPKIT_ARROW).max(step),
                    range,
                )
            }
            "pageup" if !keystroke.modifiers.modified() => Some(range),
            "pagedown" if !keystroke.modifiers.modified() => Some(-range),
            _ => own(),
        },
        Some(Toolkit::Gtk) => gtk_delta(keystroke, vertical, rtl, step, range),
        _ => own(),
    }
}

/// How far a key moves GTK's slider (native-theme
/// `SliderInteraction::GtkScale`, gnome-rows.md GN-93.1): the arrows, `+` and
/// `-`, the keypad's too, by the step, with Control by the page
/// ([`PAGE_STEPS`] steps, GTK's own of a step); Page Up and Page Down by the
/// page; Home and End, without Control, to the ends. Control with Page Up
/// goes a page towards the left, or the top of a `vertical` slider, whose
/// greatest value is there, and with Page Down the other way. `None` for
/// every key held with Shift but the `+` typed with it, and with Alt, which
/// no row reads.
fn gtk_delta(
    keystroke: &Keystroke,
    vertical: bool,
    rtl: bool,
    step: f32,
    range: f32,
) -> Option<f32> {
    let held = keystroke.modifiers;
    let key = keystroke.key.as_str();
    let other = Modifiers {
        control: false,
        shift: held.shift && key != "+",
        ..held
    };
    if other.modified() {
        return None;
    }
    let page = step * PAGE_STEPS;
    let by = if held.control { page } else { step };
    let mirrored = rtl && !vertical;
    match key {
        "right" if mirrored => Some(-by),
        "left" if mirrored => Some(by),
        "right" | "up" | "+" | "add" => Some(by),
        "left" | "down" | "-" | "subtract" => Some(-by),
        "pageup" if held.control && !mirrored && !vertical => Some(-page),
        "pagedown" if held.control && !mirrored && !vertical => Some(page),
        "pageup" => Some(page),
        "pagedown" => Some(-page),
        "home" if !held.control => Some(-range),
        "end" if !held.control => Some(range),
        _ => None,
    }
}

/// Whether `step` divides the range into steps: a positive finite number.
fn is_step(step: f32) -> bool {
    step > 0. && step.is_finite()
}

/// `value` on the nearest step counted from `min`, kept inside the range; an
/// end stays an end. A step that is not a positive finite number leaves the
/// value continuous.
fn snap_to_step(value: f32, min: f32, max: f32, step: f32) -> f32 {
    if !is_step(step) {
        return value;
    }
    if value <= min || value >= max {
        return value.min(max).max(min);
    }
    (min + ((value - min) / step).round() * step)
        .min(max)
        .max(min)
}

/// Whether `value` can be stepped inside `min..=max`: not for a NaN value or
/// bound, a `min` above `max`, or a range whose start is past its end.
fn steppable(value: SliderValue, min: f32, max: f32) -> bool {
    let (start, end) = (value.start(), value.end());
    min <= max && !start.is_nan() && !end.is_nan() && (!value.is_range() || start <= end)
}

/// `value` with its end at `target`, snapped to `step` counted from `min`,
/// inside `min..=max`, a range's end not before its start.
fn end_at(value: SliderValue, target: f32, min: f32, max: f32, step: f32) -> SliderValue {
    let next = snap_to_step(target, min, max, step).min(max).max(min);
    if value.is_range() {
        let start = value.start();
        SliderValue::from((start, next.max(start)))
    } else {
        SliderValue::from(next)
    }
}

/// The value `state`'s end thumb moves to by `delta`, as a key and
/// Increment and Decrement move it; `None` where the value is not
/// [`steppable`].
pub(super) fn stepped(state: &SliderState, delta: f32) -> Option<SliderValue> {
    let (value, min, max) = (state.value(), state.min_value(), state.max_value());
    steppable(value, min, max)
        .then(|| end_at(value, value.end() + delta, min, max, state.step_value()))
}

/// The value `state`'s thumb moves to by `delta`, off the step grid and
/// inside the range; `None` where the value is not [`steppable`].
pub(super) fn crept(state: &SliderState, delta: f32) -> Option<SliderValue> {
    let (value, min, max) = (state.value(), state.min_value(), state.max_value());
    steppable(value, min, max).then(|| end_at(value, value.end() + delta, min, max, 0.))
}

/// The value an assistive technology's SetValue of `target` gives `state`;
/// `None` for a target that is not finite or a value not [`steppable`].
pub(in crate::widgets) fn set_to(state: &SliderState, target: f64) -> Option<SliderValue> {
    let (value, min, max) = (state.value(), state.min_value(), state.max_value());
    (target.is_finite() && steppable(value, min, max))
        .then(|| end_at(value, target as f32, min, max, state.step_value()))
}

/// Sets `state` to the value `next` gives it and, where it changed, emits
/// [`SliderEvent::Change`] then [`SliderEvent::Release`]: a key's or an
/// assistive technology's step is a whole gesture.
pub(in crate::widgets) fn commit(
    state: &Entity<SliderState>,
    next: impl FnOnce(&SliderState) -> Option<SliderValue>,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |state, cx| {
        let Some(value) = next(state) else {
            return;
        };
        if value != state.value() {
            state.set_value(value, window, cx);
            cx.emit(SliderEvent::Change(value));
            cx.emit(SliderEvent::Release(value));
        }
    });
}
