//! The keys, the wheel and the presses of a slider under
//! `slider.interaction` `GtkScale`, as `SliderInteraction::GtkScale` states
//! them (gnome-rows.md GN-93.1 to GN-93.3).

use super::*;

/// When a press beside the handle held with Shift moves the value again:
/// 750 ms after the press, then every 250 ms (GN-93.3).
const REPEAT: [Duration; 2] = [Duration::from_millis(750), Duration::from_millis(250)];

/// How long a handle is held still before it goes slower than the pointer
/// (GN-93.3: at 0.7 s it still goes with it, at 1.2 s no more; from when on
/// between them is not measured).
const STILL: Duration = Duration::from_millis(1200);

/// The part of the pointer's way a handle held still that long goes: 13 to
/// 14 px of 60 (GN-93.3), the same of every way, as no other was measured.
const SLOW: f32 = 13.5 / 60.0;

/// The part of the step the value creeps by in each frame (GN-93.3).
const CREEP: f64 = 1.0 / 20.0;

/// The steps of the page step where the application sets none: GTK's own
/// are 1 and 10 (GN-93.1).
const PAGE: f64 = 10.0;

/// A press that is held: its button, the left one's for a finger, and what
/// it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Press {
    button: mouse::Button,
    holds: Holds,
}

/// What a held press does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Holds {
    /// It took the handle and the pointer has not moved since, `along` the
    /// slider; from `due` on the handle goes slower.
    Still { along: f32, due: Option<Instant> },
    /// The handle goes with the pointer.
    Follows,
    /// The handle, its centre then at `handle`, goes slower than the pointer,
    /// which was at `along`.
    Slows { along: f32, handle: f32 },
    /// It moves the value by `toward`, the page step up or down, at `due`.
    Pages { toward: f64, due: Option<Instant> },
    /// The value, `at` so far, creeps towards the pointer.
    Creeps { at: f64 },
    /// It did all it does.
    Done,
}

impl Press {
    /// Whether `event` leaves the press held: no release of its button, and
    /// for one that moves the value by itself no loss of the window's focus.
    pub(super) fn lasts(self, event: &Event) -> bool {
        match event {
            Event::Mouse(mouse::Event::ButtonReleased(button)) => *button != self.button,
            Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                self.button != mouse::Button::Left
            }
            Event::Window(window::Event::Unfocused) => {
                !matches!(self.holds, Holds::Pages { .. } | Holds::Creeps { .. })
            }
            _ => true,
        }
    }
}

impl<T, Message> Slider<'_, T, Message>
where
    T: Copy + Into<f64> + FromPrimitive,
{
    /// The step and the page step: the application's, else
    /// [`Slider::step`]'s and ten of it.
    fn gtk_steps(&self) -> Option<(f64, f64)> {
        let [single, page] = self.qt_steps;
        let step = single.or(self.step)?;
        Some((step, page.unwrap_or(step * PAGE)))
    }

    /// The value of `T` nearest to `value`, held to the range: a whole
    /// number where `T` is one.
    fn nearest(&self, value: f64) -> f64 {
        let value = self.clamped(value);
        let off = |at: &f64| (at - value).abs();
        [value, value.round()]
            .into_iter()
            .filter_map(T::from_f64)
            .map(|at| -> f64 { at.into() })
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .unwrap_or(value)
    }

    /// Sends the value of `T` nearest to `value` where it is another than
    /// the slider's.
    fn gtk_change(&mut self, value: f64, shell: &mut Shell<'_, Message>) {
        if value.is_finite() {
            self.change(self.nearest(value), shell);
        }
    }

    /// The value the key press `event` gives on the focused slider, from
    /// `value`; `None` for one that is not its own and goes on: with Shift
    /// every key but the `+` it types, Home and End with Ctrl, and any with
    /// Alt or the logo key, which is not measured. Upright, its least value
    /// at the top, a key that goes down the slider raises the value; `+` and
    /// `-`, not measured there, raise and lower it as they do on a flat one.
    pub(super) fn gtk_keyed(&self, event: &Event, value: f64) -> Option<f64> {
        use keyboard::key::Named;
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            ..
        }) = event
        else {
            return None;
        };
        if modifiers.alt() || modifiers.logo() {
            return None;
        }
        let rtl = self.look()?.keys_rtl;
        let (step, page) = self.gtk_steps()?;
        let ctrl = modifiers.control();
        let by_step = if ctrl { page } else { step };
        let sign = match modified_key {
            keyboard::Key::Character(typed) if typed.as_str() == "+" => Some(true),
            keyboard::Key::Character(typed) if typed.as_str() == "-" && !modifiers.shift() => {
                Some(false)
            }
            _ => None,
        };
        let (raises, by) = if let Some(raises) = sign {
            (raises, by_step)
        } else {
            let keyboard::Key::Named(named) = key else {
                return None;
            };
            if modifiers.shift() {
                return None;
            }
            let (start, end) = self.ends();
            match named {
                Named::ArrowRight => (!rtl, by_step),
                Named::ArrowLeft => (rtl, by_step),
                Named::ArrowUp => (!self.vertical, by_step),
                Named::ArrowDown => (self.vertical, by_step),
                Named::PageUp if ctrl => (rtl, page),
                Named::PageDown if ctrl => (!rtl, page),
                Named::PageUp => (!self.vertical, page),
                Named::PageDown => (self.vertical, page),
                Named::Home if !ctrl => return Some(start),
                Named::End if !ctrl => return Some(end),
                _ => return None,
            }
        };
        Some(if raises { value + by } else { value - by })
    }

    /// The events under `GtkScale`. A finger's press is taken as the left
    /// button's, and a touchpad's smooth scrolling goes on to what is round
    /// the slider; neither is measured. `key_before`: when the last key was
    /// pressed, with no press of the pointer since.
    pub(super) fn gtk_update(
        &mut self,
        state: &mut State,
        geometry: &Geometry,
        (event, key_before): (&Event, Option<Instant>),
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) where
        Message: Clone,
    {
        let pointer = (cursor.land().position()).map(|point| geometry.along(point));
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                if let Some(point) = cursor.position_over(geometry.bounds) {
                    self.gtk_press(state, geometry, (*button, key_before), point, shell);
                }
            }
            Event::Touch(touch::Event::FingerPressed { .. }) => {
                if let Some(point) = cursor.position_over(geometry.bounds) {
                    let pressed = (mouse::Button::Left, key_before);
                    self.gtk_press(state, geometry, pressed, point, shell);
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                self.let_go(state, shell);
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. }) => {
                if let Some(Press {
                    holds: Holds::Creeps { .. },
                    ..
                }) = state.gtk
                {
                    shell.request_redraw();
                }
                if state.dragging {
                    if let Some(pointer) = pointer {
                        self.gtk_drag(state, geometry, pointer, shell);
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Lines { y, .. },
            }) if *y != 0.0 && cursor.is_over(geometry.bounds) => {
                if let Some((_, page)) = self.gtk_steps() {
                    let up = if self.vertical { -1.0 } else { 1.0 };
                    let value: f64 = self.value.into();
                    self.gtk_change(value + f64::from(*y) * up * page, shell);
                }
                shell.capture_event();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                self.gtk_frame(state, geometry, *now, pointer, shell);
            }
            Event::Keyboard(keyboard::Event::KeyPressed { .. }) if state.focus.field => {
                if let Some(value) = self.gtk_keyed(event, self.value.into()) {
                    self.gtk_change(value, shell);
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }

    /// The press of `button` at `point` on the slider, which gives it the
    /// focus, as a key does where a key was pressed last before it
    /// (`key_before`), so that its ring shows then alone. The left button on
    /// the handle holds it where it was taken, the one beside it puts it at
    /// the pointer and holds it, on no step; with Shift, or for the middle
    /// button, it moves the value one page step towards the pointer, with
    /// Shift again and again; the right button beside it creeps it.
    fn gtk_press(
        &mut self,
        state: &mut State,
        geometry: &Geometry,
        (button, key_before): (mouse::Button, Option<Instant>),
        point: Point,
        shell: &mut Shell<'_, Message>,
    ) where
        Message: Clone,
    {
        use mouse::Button::{Left, Middle, Right};
        if !matches!(button, Left | Middle | Right) {
            return;
        }
        shell.capture_event();
        self.let_go(state, shell);
        state.focus.pressed(key_before);
        let along = geometry.along(point);
        let Some(at) = self.position(geometry, self.value.into()) else {
            return;
        };
        let now = Instant::now();
        let on_handle = self.handle(geometry).is_some_and(|b| b.contains(point));
        let toward = self
            .gtk_steps()
            .map(|(_, page)| if along > at { page } else { -page });
        let holds = match (button, on_handle) {
            (Left, false) if state.modifiers.shift() => match toward {
                Some(toward) if self.page_moved(toward, shell) => Holds::Pages {
                    toward,
                    due: now.checked_add(REPEAT[0]),
                },
                _ => Holds::Done,
            },
            (Left, _) => {
                state.dragging = true;
                state.grab = on_handle.then_some(along - at);
                if !on_handle && let Some(value) = self.locate(geometry, along, None) {
                    self.gtk_change(value, shell);
                }
                Holds::Still {
                    along,
                    due: now.checked_add(STILL),
                }
            }
            (Middle, false) => {
                if let Some(toward) = toward {
                    self.page_moved(toward, shell);
                }
                Holds::Done
            }
            (Right, false) => Holds::Creeps {
                at: self.value.into(),
            },
            _ => Holds::Done,
        };
        match holds {
            Holds::Still { due: Some(due), .. } | Holds::Pages { due: Some(due), .. } => {
                shell.request_redraw_at(due);
            }
            Holds::Creeps { .. } => shell.request_redraw(),
            _ => {}
        }
        state.gtk = Some(Press { button, holds });
    }

    /// The held handle moved with the pointer, now at `pointer` along the
    /// slider.
    fn gtk_drag(
        &mut self,
        state: &mut State,
        geometry: &Geometry,
        pointer: f32,
        shell: &mut Shell<'_, Message>,
    ) {
        let centre = match &mut state.gtk {
            Some(Press {
                holds: Holds::Still { along, .. },
                ..
            }) if (*along - pointer).abs() <= f32::EPSILON => return,
            Some(Press {
                holds: Holds::Slows { along, handle },
                ..
            }) => *handle + (pointer - *along) * SLOW,
            press => {
                if let Some(press) = press {
                    press.holds = Holds::Follows;
                }
                pointer - state.grab.unwrap_or_default()
            }
        };
        if let Some(value) = self.locate(geometry, centre, None) {
            self.gtk_change(value, shell);
        }
    }

    /// What a held press does in the frame at `now`, the pointer at
    /// `pointer` along the slider.
    fn gtk_frame(
        &mut self,
        state: &mut State,
        geometry: &Geometry,
        now: Instant,
        pointer: Option<f32>,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(press) = &mut state.gtk else {
            return;
        };
        match press.holds {
            Holds::Still {
                along,
                due: Some(due),
            } => {
                if now < due {
                    shell.request_redraw_at(due);
                } else if let Some(handle) = self.position(geometry, self.value.into()) {
                    press.holds = Holds::Slows { along, handle };
                }
            }
            Holds::Pages {
                toward,
                due: Some(due),
            } => {
                let next = if now < due {
                    Some(due)
                } else if self.page_moved(toward, shell) {
                    due.checked_add(REPEAT[1])
                        .filter(|next| *next > now)
                        .or_else(|| now.checked_add(REPEAT[1]))
                } else {
                    None
                };
                press.holds = Holds::Pages { toward, due: next };
                if let Some(next) = next {
                    shell.request_redraw_at(next);
                }
            }
            Holds::Creeps { at } => {
                let goal = pointer.and_then(|along| self.locate(geometry, along, None));
                let (Some(goal), Some((step, _))) = (goal, self.gtk_steps()) else {
                    return;
                };
                let by = (step * CREEP).abs();
                let next = if (goal - at).abs() > by {
                    at + by.copysign(goal - at)
                } else {
                    goal
                };
                if next.is_finite() && (next - at).abs() > f64::EPSILON {
                    press.holds = Holds::Creeps { at: next };
                    self.gtk_change(next, shell);
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }
}
