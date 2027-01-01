//! What the keys, the wheel and the pointer make of a slider's value where the theme runs it as
//! GTK's `GtkScale` (gnome-rows.md GN-93.1 to GN-93.3). GTK lays an upright scale with its least
//! value at the top, this crate at the bottom ([`Axis`]): the keys and the wheel move the knob the
//! way they move GTK's.

use native_theme_egui::egui::{self, accesskit};

use super::{Axis, Grip, Track, clamp_to, rtl, sorted};

/// The seconds from a press with Shift on the groove to its second page (GN-93.3).
const PAGE_DELAY: f64 = 0.75;

/// The seconds from one page of a press held with Shift to the next (GN-93.3).
const PAGE_INTERVAL: f64 = 0.25;

/// How many steps a second the value creeps towards a held secondary button: 6 in the 2 s
/// measured, a twentieth of a step in each of GTK's frames (GN-93.3).
const CREEP: f64 = 3.0;

/// What a press held on the scale does until its release.
#[derive(Clone, Copy, Debug)]
enum Held {
    /// The knob goes with the pointer, this far along the rail from its centre.
    Knob(f32),
    /// The value goes up (`up`) or down page by page, the next at this time.
    Pages { up: bool, next: f64 },
    /// The value creeps towards the pointer.
    Creeps,
}

/// Where a scale's [`Held`] is kept.
fn held_id(id: egui::Id) -> egui::Id {
    id.with("gtk-held")
}

/// Whether a press holds the knob of the scale `id`.
pub(super) fn holds_knob(ui: &egui::Ui, id: egui::Id) -> bool {
    matches!(
        ui.data(|d| d.get_temp::<Held>(held_id(id))),
        Some(Held::Knob(_))
    )
}

/// `value` after this pass's pointer (GN-93.3). A press of any button gives the focus, its ring
/// shown where a key was pressed last before it. The primary button on the knob holds it where it
/// was taken, beside it puts it under the pointer and holds it there; with Shift, and the middle
/// button, one page towards the pointer, with Shift held the next [`PAGE_DELAY`] later and then one
/// every [`PAGE_INTERVAL`] up to the end; the secondary button lets the value creep towards the
/// pointer while it is held ([`CREEP`]). The release does nothing; a scale disabled meanwhile lets
/// the press go.
///
/// A knob held still for over a second and then dragged goes slower than the pointer in GTK; from
/// when and how is not measured, and it goes with the pointer here.
pub(super) fn pointer(
    ui: &egui::Ui,
    response: &egui::Response,
    (track, knob): (&Track, Grip),
    value: f64,
    (step, page): (f64, f64),
) -> f64 {
    use egui::PointerButton as B;
    let id = held_id(response.id);
    let (pressed, at, none_down, shift, now) = ui.input(|i| {
        let pressed = [B::Primary, B::Middle, B::Secondary]
            .into_iter()
            .find(|b| i.pointer.button_pressed(*b));
        let none_down = !i.pointer.any_down();
        let at = i.pointer.interact_pos();
        (pressed, at, none_down, i.modifiers.shift, i.time)
    });
    let along = at
        .map(|at| (at, track.axis.along_of(at)))
        .filter(|(_, x)| x.is_finite());
    if let (Some(button), Some((at, x)), true) = (pressed, along, response.hovered()) {
        native_theme_egui::focus_as_before_press(ui.ctx(), response.id);
        response.request_focus();
        let towards = track.value_of(x);
        let up = (towards != value).then_some(towards > value);
        let paged = up.map_or(value, |up| by_page(value, up, page, track));
        let (held, moved) = match button {
            B::Primary if knob.holds(at) => {
                let centre = track.axis.along_of(knob.centre);
                (Some(Held::Knob(x - centre)), value)
            }
            _ if knob.holds(at) => (None, value),
            B::Primary if shift => {
                let next = now + PAGE_DELAY;
                (up.map(|up| Held::Pages { up, next }), paged)
            }
            B::Primary => (Some(Held::Knob(0.0)), towards),
            B::Middle => (None, paged),
            _ => (Some(Held::Creeps), value),
        };
        match held {
            Some(Held::Pages { .. }) => {
                ui.ctx().request_repaint_after_secs(PAGE_DELAY as f32);
            }
            Some(Held::Creeps) => ui.ctx().request_repaint(),
            _ => {}
        }
        ui.data_mut(|d| match held {
            Some(held) => {
                d.insert_temp(id, held);
            }
            None => d.remove::<Held>(id),
        });
        return moved;
    }
    if none_down || !ui.is_enabled() {
        ui.data_mut(|d| d.remove::<Held>(id));
        return value;
    }
    match (ui.data(|d| d.get_temp::<Held>(id)), along) {
        (Some(Held::Knob(offset)), Some((_, x))) => track.value_of(x - offset),
        (Some(Held::Pages { up, next }), _) => {
            let (value, next) = if now < next {
                (value, next)
            } else {
                // one a pass, however late it comes
                let on_time = next + PAGE_INTERVAL;
                let next = if on_time > now {
                    on_time
                } else {
                    now + PAGE_INTERVAL
                };
                ui.data_mut(|d| d.insert_temp(id, Held::Pages { up, next }));
                (by_page(value, up, page, track), next)
            };
            if by_page(value, up, page, track) != value {
                ui.ctx().request_repaint_after_secs((next - now) as f32);
            }
            value
        }
        (Some(Held::Creeps), Some((_, x))) => {
            let way = track.value_of(x) - value;
            let by = CREEP * step * f64::from(ui.input(|i| i.stable_dt));
            if way.abs() <= by {
                return clamp_to(value + way, &track.range);
            }
            ui.ctx().request_repaint();
            clamp_to(value + by.copysign(way), &track.range)
        }
        _ => value,
    }
}

/// `value` one `page` up (`up`) or down, kept inside the range.
fn by_page(value: f64, up: bool, page: f64, track: &Track) -> f64 {
    clamp_to(if up { value + page } else { value - page }, &track.range)
}

/// `value` after this pass's keys while it has the focus (GN-93.1), in the order pressed, each at
/// its press, and its AccessKit increments and decrements, one `step` each. The arrows, `+` and `-`
/// go by the `step`, with Ctrl by the `page`, Up and Right raising the value, from right to left
/// Left and not Right; Page Up and Page Down go by the page, with Ctrl to the left and to the right;
/// Home goes to the least value and End to the greatest, with Ctrl neither, which the window then
/// has. With Shift none but `+`, which is typed with it, does anything. Each that acts is used, at
/// the range's end too; the arrows move no focus. Alt is not measured, and does not matter here.
pub(super) fn keys(
    ui: &egui::Ui,
    response: &egui::Response,
    track: &Track,
    value: f64,
    (step, page): (f64, f64),
) -> f64 {
    use egui::Key;
    let (lo, hi) = sorted(&track.range);
    let mut value = value;
    if response.has_focus() {
        let filter = egui::EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
        let right = if rtl(ui) { -1.0 } else { 1.0 };
        // Ctrl with Page Up goes by the side: to the left, on an upright scale to the top
        let up_by_side = match track.axis {
            Axis::Horizontal => -right,
            Axis::Vertical => 1.0,
        };
        ui.ctx().input_mut(|i| {
            i.events.retain(|event| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                else {
                    return true;
                };
                let (ctrl, shift) = (modifiers.ctrl, modifiers.shift);
                let by = if ctrl { page } else { step };
                let to = match key {
                    Key::Plus => value + by,
                    _ if shift => return true,
                    Key::Minus | Key::ArrowDown => value - by,
                    Key::ArrowUp => value + by,
                    Key::ArrowRight => value + right * by,
                    Key::ArrowLeft => value - right * by,
                    Key::PageUp if ctrl => value + up_by_side * page,
                    Key::PageDown if ctrl => value - up_by_side * page,
                    Key::PageUp => value + page,
                    Key::PageDown => value - page,
                    Key::Home if !ctrl => lo,
                    Key::End if !ctrl => hi,
                    _ => return true,
                };
                value = clamp_to(to, &track.range);
                false
            });
        });
    }
    let (increment, decrement) = ui.input(|i| {
        (
            i.num_accesskit_action_requests(response.id, accesskit::Action::Increment),
            i.num_accesskit_action_requests(response.id, accesskit::Action::Decrement),
        )
    });
    for _ in 0..increment {
        value = clamp_to(value + step, &track.range);
    }
    for _ in 0..decrement {
        value = clamp_to(value - step, &track.range);
    }
    value
}

/// `value` after this pass's wheel over the scale, which need not have the focus and gets none
/// (GN-93.2): one `page` a notch, up raising it, whatever modifier is held, a part of a notch its
/// part; the sideways wheel moves nothing. The view round it scrolls by none of it, at the range's
/// end either. A touchpad's points, which were not measured, are left to the view.
pub(super) fn wheel(
    ui: &egui::Ui,
    response: &egui::Response,
    track: &Track,
    value: f64,
    page: f64,
) -> f64 {
    super::keep_wheel(ui, response);
    if !response.hovered() {
        return value;
    }
    let notches: Vec<egui::Vec2> = ui.input(|i| {
        i.events
            .iter()
            .filter_map(|event| match event {
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta,
                    ..
                } if delta.is_finite() => Some(*delta),
                _ => None,
            })
            .collect()
    });
    if notches.is_empty() {
        return value;
    }
    super::take_wheel(ui, response);
    notches.iter().fold(value, |value, notch| {
        clamp_to(value + f64::from(notch.y) * page, &track.range)
    })
}
