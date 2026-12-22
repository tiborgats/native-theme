//! A [`NumberFieldState`] drawn by [`TextField::number_field`] under
//! kde-breeze: typed text judged as KDE's spin boxes judge it, unfinished
//! text given way to the number, Escape handed on, and the wheel.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use gpui::{EntityInputHandler as _, Focusable as _};
use gpui_component::input::InputState;

use super::*;

/// The field's wrapper's debug selector.
const FIELD: &str = "number-field";

type Make = fn(&mut Window, &mut Context<NumberFieldState>) -> NumberFieldState;

/// A field drawn by `make`, disabled where `disabled`; the numbers it told;
/// the Escapes that reached the window.
struct Drawn {
    state: Entity<NumberFieldState>,
    told: Rc<RefCell<Vec<f64>>>,
    escapes: Rc<Cell<usize>>,
}

impl Drawn {
    fn input(&self, cx: &mut VisualTestContext) -> Entity<InputState> {
        cx.update(|_, cx| self.state.read(cx).input().clone())
    }

    fn text(&self, cx: &mut VisualTestContext) -> String {
        let input = self.input(cx);
        cx.update(|_, cx| input.read(cx).value().to_string())
    }

    fn selected(&self, cx: &mut VisualTestContext) -> Range<usize> {
        let input = self.input(cx);
        cx.update(|_, cx| input.read(cx).selected_range())
    }

    fn value(&self, cx: &mut VisualTestContext) -> f64 {
        cx.update(|_, cx| self.state.read(cx).value())
    }

    fn focused(&self, cx: &mut VisualTestContext) -> bool {
        cx.update(|window, cx| self.state.read(cx).focus_handle(cx).is_focused(window))
    }

    /// The caret put at `at`, the field focused.
    fn caret(&self, cx: &mut VisualTestContext, at: usize) {
        let input = self.input(cx);
        cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.focus(window, cx);
                input.set_selected_range(at..at, cx);
            });
        });
        cx.run_until_parked();
    }

    /// `text` typed over the selection, one character at a time.
    fn typed(&self, cx: &mut VisualTestContext, text: &str) {
        let input = self.input(cx);
        for c in text.chars() {
            cx.update(|window, cx| {
                input.update(cx, |input, cx| {
                    input.replace_text_in_range(None, c.encode_utf8(&mut [0; 4]), window, cx);
                });
            });
            cx.run_until_parked();
        }
        redraw(cx);
    }

    /// The whole text selected and `text` typed over it.
    fn retyped(&self, cx: &mut VisualTestContext, text: &str) {
        let length = self.text(cx).len();
        let input = self.input(cx);
        cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.focus(window, cx);
                input.set_selected_range(0..length, cx);
            });
        });
        self.typed(cx, text);
    }

    /// The wheel turned by `delta` over the field's centre.
    fn wheel(&self, cx: &mut VisualTestContext, delta: gpui::ScrollDelta) {
        let at = centre(bounds(cx, FIELD));
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta,
            modifiers: Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        cx.run_until_parked();
        redraw(cx);
    }
}

fn draw(cx: &mut TestAppContext, make: Make, disabled: bool) -> (&mut VisualTestContext, Drawn) {
    let slot: Rc<RefCell<Option<Entity<NumberFieldState>>>> = Rc::new(RefCell::new(None));
    let told = Rc::new(RefCell::new(Vec::new()));
    let escapes = Rc::new(Cell::new(0));
    let (put, heard, escaped) = (slot.clone(), told.clone(), escapes.clone());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let heard = heard.clone();
            let state = window.use_keyed_state("number-field-state", cx, move |window, cx| {
                let state = make(window, cx);
                cx.subscribe_self(move |_, event: &NumberFieldEvent, _| {
                    let NumberFieldEvent::Change(value) = event;
                    heard.borrow_mut().push(*value);
                })
                .detach();
                state
            });
            *put.borrow_mut() = Some(state.clone());
            let escaped = escaped.clone();
            div()
                .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                    if event.keystroke.key == "escape" {
                        escaped.set(escaped.get() + 1);
                    }
                })
                .child(
                    div()
                        .debug_selector(|| FIELD.into())
                        .h(px(32.))
                        .child(TextField::number_field(&state).disabled(disabled)),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let state = slot.borrow().clone().expect("the field was drawn");
    (
        cx,
        Drawn {
            state,
            told,
            escapes,
        },
    )
}

fn five_of_hundred(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
    NumberFieldState::new(5.0, 0.0..=100.0, window, cx)
}

fn fifty_from_ten(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
    NumberFieldState::new(50.0, 10.0..=100.0, window, cx)
}

/// Refused text leaves the text and the caret as they were; a number of the
/// range is the number at once.
#[gpui::test]
fn refused_text_keeps_the_text_and_the_caret(cx: &mut TestAppContext) {
    let (cx, f) = draw(cx, five_of_hundred, false);
    assert_eq!(f.text(cx), "5");
    f.caret(cx, 1);
    f.typed(cx, "a");
    assert_eq!((f.text(cx), f.selected(cx)), ("5".into(), 1..1));
    f.caret(cx, 0);
    f.typed(cx, "-");
    assert_eq!((f.text(cx), f.selected(cx)), ("5".into(), 0..0));
    f.typed(cx, "9");
    assert_eq!((f.text(cx), f.value(cx)), ("95".into(), 95.0));
    assert_eq!(*f.told.borrow(), vec![95.0]);
    f.caret(cx, 2);
    f.typed(cx, "9");
    assert_eq!(
        (f.text(cx), f.selected(cx)),
        ("95".into(), 2..2),
        "959 is past 100"
    );
    assert_eq!(f.value(cx), 95.0);
}

/// Unfinished text stays and changes no number; Enter, the loss of the
/// focus and a step put the number's text back for it.
#[gpui::test]
fn unfinished_text_gives_way_to_the_number(cx: &mut TestAppContext) {
    let (cx, f) = draw(cx, fifty_from_ten, false);
    // An inactive window reports no focus to lose.
    cx.update(|window, _| window.activate_window());
    f.retyped(cx, "5");
    assert_eq!(
        (f.text(cx), f.value(cx)),
        ("5".into(), 50.0),
        "5 is short of 10"
    );
    cx.simulate_keystrokes("enter");
    redraw(cx);
    assert_eq!(f.text(cx), "50", "Enter");

    f.retyped(cx, "5");
    assert!(f.focused(cx));
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked();
    redraw(cx);
    assert!(!f.focused(cx));
    assert_eq!(f.text(cx), "50", "the loss of the focus");

    f.retyped(cx, "5");
    cx.simulate_keystrokes("up");
    redraw(cx);
    assert_eq!(
        (f.text(cx), f.value(cx), f.selected(cx)),
        ("50".into(), 50.0, 0..2),
        "a step after unfinished text steps by none and selects the number"
    );
    cx.simulate_keystrokes("up");
    redraw(cx);
    assert_eq!((f.text(cx), f.selected(cx)), ("51".into(), 0..2));
    assert!(f.told.borrow().contains(&51.0));
}

/// White space typed at either end is dropped, the caret moved back by
/// what was dropped before it.
#[gpui::test]
fn white_space_at_the_ends_is_dropped(cx: &mut TestAppContext) {
    let (cx, f) = draw(cx, five_of_hundred, false);
    f.caret(cx, 0);
    f.typed(cx, " ");
    assert_eq!((f.text(cx), f.selected(cx)), ("5".into(), 0..0));
    f.caret(cx, 1);
    f.typed(cx, " ");
    assert_eq!((f.text(cx), f.selected(cx)), ("5".into(), 1..1));
}

/// The decimal separator typed just before the separator steps over it;
/// typed after it, it is refused. A digit past the decimals is refused.
#[gpui::test]
fn the_separator_typed_on_the_separator_steps_over_it(cx: &mut TestAppContext) {
    fn decimal(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(1.5, 0.0..=10.0, window, cx).decimals(2)
    }
    let (cx, f) = draw(cx, decimal, false);
    redraw(cx);
    assert_eq!(f.text(cx), "1.50");
    f.caret(cx, 1);
    f.typed(cx, ".");
    assert_eq!((f.text(cx), f.selected(cx)), ("1.50".into(), 2..2));
    f.typed(cx, ".");
    assert_eq!(
        (f.text(cx), f.selected(cx)),
        ("1.50".into(), 2..2),
        "after it"
    );
    f.caret(cx, 4);
    f.typed(cx, "1");
    assert_eq!(
        (f.text(cx), f.selected(cx)),
        ("1.50".into(), 4..4),
        "a third digit"
    );
}

/// A decimal is read with an exponent: `1e2` pasted into 0 to 1000 is 100;
/// typed key by key it is refused at `1e`.
#[gpui::test]
fn a_pasted_exponent_is_read_and_a_typed_one_refused(cx: &mut TestAppContext) {
    fn decimal(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(5.0, 0.0..=1000.0, window, cx).decimals(2)
    }
    let (cx, f) = draw(cx, decimal, false);
    f.retyped(cx, "1e");
    assert_eq!((f.text(cx), f.value(cx)), ("1".into(), 1.0), "typed");
    let length = f.text(cx).len();
    let input = f.input(cx);
    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.set_selected_range(0..length, cx);
            input.replace_text_in_range(None, "1e2", window, cx);
        });
    });
    cx.run_until_parked();
    assert_eq!(f.value(cx), 100.0, "pasted");
}

/// The decimal and group separators are the application's: a number is
/// shown with its decimal separator, and typed text read with both.
#[gpui::test]
fn the_separators_are_the_applications(cx: &mut TestAppContext) {
    fn hungarian(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(0.3, 0.0..=5000.0, window, cx)
            .decimals(2)
            .decimal_separator(',')
            .group_separator('.')
    }
    let (cx, f) = draw(cx, hungarian, false);
    redraw(cx);
    assert_eq!(f.text(cx), "0,30");
    f.retyped(cx, "1.000,5");
    assert_eq!(f.value(cx), 1000.5);
    cx.simulate_keystrokes("enter");
    redraw(cx);
    assert_eq!(f.text(cx), "1000,50");
}

/// The group separator `,` is read where the range reaches 1000 from zero,
/// refused where it does not.
#[gpui::test]
fn group_separators_are_read_where_the_range_reaches_1000(cx: &mut TestAppContext) {
    fn wide(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(5.0, 0.0..=5000.0, window, cx)
    }
    let (cx, f) = draw(cx, wide, false);
    f.retyped(cx, "1,000");
    assert_eq!((f.text(cx), f.value(cx)), ("1,000".into(), 1000.0));
    f.retyped(cx, "1,,");
    assert_eq!(f.text(cx), "1,", "two in a row");
}

#[gpui::test]
fn a_range_within_1000_reads_no_group_separator(cx: &mut TestAppContext) {
    let (cx, f) = draw(cx, five_of_hundred, false);
    f.retyped(cx, "1,");
    assert_eq!(f.text(cx), "1");
}

/// Escape is the window's: the field keeps its text and the focus.
#[gpui::test]
fn escape_goes_on_and_the_field_keeps_its_text(cx: &mut TestAppContext) {
    let (cx, f) = draw(cx, fifty_from_ten, false);
    f.retyped(cx, "7");
    cx.simulate_keystrokes("escape");
    redraw(cx);
    assert_eq!(f.escapes.get(), 1, "the window has the Escape");
    assert_eq!(f.text(cx), "7");
    assert!(f.focused(cx), "the field keeps the focus");
}

/// kde-breeze states `input.wheel_steps` true: a notch steps, a part of
/// one steps by none, selecting the number and putting it back for
/// unfinished text, and the parts add up to a notch.
#[gpui::test]
fn a_part_of_a_notch_selects_the_number_and_steps_by_none(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.input.wheel_steps, Some(true));
    let (cx, f) = draw(cx, fifty_from_ten, false);
    let third = gpui::ScrollDelta::Lines(gpui::point(0., 1.));
    f.retyped(cx, "5");
    f.wheel(cx, third);
    assert_eq!(
        (f.text(cx), f.value(cx), f.selected(cx)),
        ("50".into(), 50.0, 0..2)
    );
    assert!(f.focused(cx), "the wheel gives the field the focus");
    f.wheel(cx, third);
    assert_eq!(f.value(cx), 50.0, "two thirds of a notch");
    f.wheel(cx, third);
    assert_eq!((f.text(cx), f.value(cx)), ("51".into(), 51.0), "a notch");
    f.wheel(cx, gpui::ScrollDelta::Lines(gpui::point(0., -6.)));
    assert_eq!(f.value(cx), 49.0, "two notches down");
    f.wheel(cx, gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(10.))));
    assert_eq!(f.value(cx), 50.0, "ten pixels of a touchpad");
    f.wheel(cx, gpui::ScrollDelta::Lines(gpui::point(3., 0.)));
    assert_eq!(f.value(cx), 50.0, "a notch sideways is none");
}

/// A disabled field takes no wheel.
#[gpui::test]
fn a_disabled_field_takes_no_wheel(cx: &mut TestAppContext) {
    let (cx, f) = draw(cx, fifty_from_ten, true);
    f.wheel(cx, gpui::ScrollDelta::Lines(gpui::point(0., 3.)));
    assert_eq!((f.text(cx), f.value(cx)), ("50".into(), 50.0));
    assert!(!f.focused(cx));
}
