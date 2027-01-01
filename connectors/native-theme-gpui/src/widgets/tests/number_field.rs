//! A [`NumberFieldState`] drawn by [`TextField::number_field`] under
//! kde-breeze: typed text judged as KDE's spin boxes judge it, unfinished
//! text given way to the number, Escape handed on, and the wheel.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use gpui::{EntityInputHandler as _, Focusable as _};
use gpui_component::input::InputState;

use super::*;

mod gtk;

/// The field's wrapper's debug selector.
const FIELD: &str = "number-field";

type Make = fn(&mut Window, &mut Context<NumberFieldState>) -> NumberFieldState;

/// A field drawn by `make`, disabled where `disabled`; the numbers it told,
/// `None` where it told of none; the Escapes that reached the window.
struct Drawn {
    state: Entity<NumberFieldState>,
    told: Rc<RefCell<Vec<Option<f64>>>>,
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

    /// The number of a field that holds one.
    fn value(&self, cx: &mut VisualTestContext) -> f64 {
        self.held(cx).expect("the field holds a number")
    }

    fn held(&self, cx: &mut VisualTestContext) -> Option<f64> {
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
        self.wheel_with(cx, delta, Modifiers::default());
    }

    /// The wheel turned by `delta` over the field's centre, `modifiers`
    /// held.
    fn wheel_with(
        &self,
        cx: &mut VisualTestContext,
        delta: gpui::ScrollDelta,
        modifiers: Modifiers,
    ) {
        let at = centre(bounds(cx, FIELD));
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta,
            modifiers,
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        cx.run_until_parked();
        redraw(cx);
    }
}

fn draw(cx: &mut TestAppContext, make: Make, disabled: bool) -> (&mut VisualTestContext, Drawn) {
    draw_edited(cx, make, disabled, |_| {})
}

/// [`draw`] under kde-breeze light with `edit` applied to the theme.
fn draw_edited(
    cx: &mut TestAppContext,
    make: Make,
    disabled: bool,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> (&mut VisualTestContext, Drawn) {
    let slot: Rc<RefCell<Option<Entity<NumberFieldState>>>> = Rc::new(RefCell::new(None));
    let told = Rc::new(RefCell::new(Vec::new()));
    let escapes = Rc::new(Cell::new(0));
    let (put, heard, escaped) = (slot.clone(), told.clone(), escapes.clone());
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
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
    assert_eq!(*f.told.borrow(), vec![Some(95.0)]);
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
    assert!(f.told.borrow().contains(&Some(51.0)));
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

/// The range's reach is the larger of its ends' distances from zero
/// (kde-more.md K1082): -5000 to -10 reads the group separator.
#[gpui::test]
fn a_range_below_zero_reaches_1000_by_its_lower_end(cx: &mut TestAppContext) {
    fn below(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(-50.0, -5000.0..=-10.0, window, cx)
    }
    let (cx, f) = draw(cx, below, false);
    f.retyped(cx, "-1,000");
    assert_eq!((f.text(cx), f.value(cx)), ("-1,000".into(), -1000.0));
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

/// How a test changes a number field's value before Escape (K270).
#[derive(Clone, Copy, Debug)]
pub(super) enum Change {
    /// 42 typed over the whole text.
    Typed,
    /// One Up key press.
    Up,
    /// One notch of the wheel up.
    Wheel,
}

impl Change {
    pub(super) const ALL: [Self; 3] = [Self::Typed, Self::Up, Self::Wheel];

    /// The text, the number and the selection the change leaves in a field
    /// holding 5 of 0 to 100 at a step of 1: typed, "42" with the caret
    /// after it; stepped, "6", all of it selected.
    pub(super) fn left(self) -> (String, f64, Range<usize>) {
        match self {
            Self::Typed => ("42".into(), 42.0, 2..2),
            Self::Up | Self::Wheel => ("6".into(), 6.0, 0..1),
        }
    }
}

/// One notch of the wheel up, three lines (K243).
pub(super) const NOTCH: gpui::ScrollDelta = gpui::ScrollDelta::Lines(gpui::point(0., 3.));

/// K270: after a change by typing, by Up or by the wheel, Escape is the
/// window's, once and again: the field keeps its number, its text, its
/// selection or caret and the focus, and tells no change.
#[gpui::test]
fn escape_after_a_change_leaves_the_field_as_the_change_left_it(base: &mut TestAppContext) {
    for change in Change::ALL {
        let mut app = base.clone();
        let (cx, f) = draw(&mut app, five_of_hundred, false);
        match change {
            Change::Typed => f.retyped(cx, "42"),
            Change::Up => {
                f.caret(cx, 1);
                cx.simulate_keystrokes("up");
                redraw(cx);
            }
            Change::Wheel => f.wheel(cx, NOTCH),
        }
        let left = change.left();
        let state = |cx: &mut VisualTestContext| (f.text(cx), f.value(cx), f.selected(cx));
        assert_eq!(state(cx), left, "{change:?}: the change");
        let told = f.told.borrow().clone();
        assert_eq!(
            told.last(),
            Some(&Some(left.1)),
            "{change:?}: the change told"
        );
        for presses in 1..=2 {
            cx.simulate_keystrokes("escape");
            redraw(cx);
            let what = format!("{change:?}, after {presses} presses");
            assert_eq!(
                f.escapes.get(),
                presses,
                "{what}: the window has the Escape"
            );
            assert_eq!(state(cx), left, "{what}");
            assert!(f.focused(cx), "{what}: the field keeps the focus");
            assert_eq!(*f.told.borrow(), told, "{what}: Escape tells nothing");
        }
    }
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
    for _ in 0..30 {
        f.wheel(cx, gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(10.))));
    }
    assert_eq!(
        f.value(cx),
        49.0,
        "a touchpad's pixels never step (kde-more.md K1081)"
    );
    f.wheel(cx, gpui::ScrollDelta::Lines(gpui::point(0., 3.)));
    assert_eq!(f.value(cx), 50.0, "a notch after them");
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

/// K243: Page Up and Page Down are ten steps; with the step modifier
/// (Control, Command on macOS) Up and Down are ten, and so are a press on
/// an arrow and a notch of the wheel; each selects the number.
#[gpui::test]
fn the_page_keys_and_the_step_modifier_step_by_ten(cx: &mut TestAppContext) {
    let (cx, f) = draw(cx, fifty_from_ten, false);
    f.caret(cx, 0);
    let pressed = |cx: &mut VisualTestContext, key: &str| {
        activate_key(cx, key);
        cx.run_until_parked();
        redraw(cx);
    };
    pressed(cx, "pageup");
    assert_eq!((f.value(cx), f.selected(cx)), (60.0, 0..2), "Page Up");
    pressed(cx, "pagedown");
    pressed(cx, "pagedown");
    assert_eq!(f.value(cx), 40.0, "Page Down twice");
    pressed(cx, "secondary-up");
    assert_eq!(f.value(cx), 50.0, "Up with the step modifier");
    pressed(cx, "secondary-down");
    assert_eq!(f.value(cx), 40.0, "Down with the step modifier");
    pressed(cx, "up");
    assert_eq!(f.value(cx), 41.0, "Up alone is one step");
    let long = cx.update(|_, cx| Modifiers::secondary_key(cx));
    let up = centre(bounds(cx, "native-step-up"));
    cx.simulate_click(up, long);
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(
        (f.value(cx), f.selected(cx)),
        (51.0, 0..2),
        "the up arrow pressed with the step modifier"
    );
    f.wheel_with(cx, gpui::ScrollDelta::Lines(gpui::point(0., 3.)), long);
    assert_eq!(f.value(cx), 61.0, "a notch with the step modifier");
    for _ in 0..6 {
        pressed(cx, "pagedown");
    }
    assert_eq!(f.value(cx), 10.0, "no further than the range's end");
}

/// Each key, the wheel and an arrow's press by `input.interaction`, from 50,
/// as the numbers they give: GNOME's Page keys are ten steps and take no
/// modifier but Ctrl, which gives the range's end, and its notch is one step
/// with Ctrl or Shift held too
/// (gnome-rows.md GN-23, GN-83.21, GN-89.28), where Qt's with Ctrl are ten
/// (K243).
/// Windows' Page keys move by 10 and Ctrl changes nothing (windows.md E62);
/// its keys with Shift were not read. macOS's stepper was not measured, so
/// it is as where the theme states none, gpui-base's, whose keys give what
/// GNOME's do but for Ctrl with Page Up, which does nothing. Under Qt's rules GNOME's row would read 60 at the Ctrl keys.
#[gpui::test]
fn a_number_fields_keys_are_its_toolkits(base: &mut TestAppContext) {
    use native_theme::InputInteraction;
    let keys = [
        "up",
        "down",
        "pageup",
        "pagedown",
        "secondary-up",
        "secondary-down",
        "secondary-pageup",
        "shift-pageup",
        "shift-up",
    ];
    let gtk = [51.0, 49.0, 60.0, 40.0, 50.0, 50.0, 100.0, 50.0, 50.0];
    let silent = [51.0, 49.0, 60.0, 40.0, 50.0, 50.0, 50.0, 50.0, 50.0];
    let winui = [51.0, 49.0, 60.0, 40.0, 51.0, 49.0, 60.0, 50.0, 50.0];
    for (toolkit, want) in [
        (Some(InputInteraction::WinUiTextBox), winui),
        (Some(InputInteraction::GtkEntry), gtk),
        (Some(InputInteraction::NsTextField), silent),
        (None, silent),
    ] {
        for (key, want) in keys.into_iter().zip(want) {
            let mut base = base.clone();
            let (cx, f) = draw_edited(&mut base, fifty_from_ten, false, |r| {
                r.input.interaction = toolkit;
            });
            f.caret(cx, 0);
            activate_key(cx, key);
            cx.run_until_parked();
            redraw(cx);
            assert_eq!(f.value(cx), want, "{toolkit:?}: {key}");
            assert!(f.focused(cx), "{toolkit:?}: {key} keeps the focus");
        }
        let mut base = base.clone();
        let (cx, f) = draw_edited(&mut base, fifty_from_ten, false, |r| {
            r.input.interaction = toolkit;
        });
        let long = cx.update(|_, cx| Modifiers::secondary_key(cx));
        f.caret(cx, 0);
        f.wheel_with(cx, NOTCH, long);
        assert_eq!(f.value(cx), 51.0, "{toolkit:?}: Ctrl and a notch");
        f.wheel_with(cx, NOTCH, Modifiers::shift());
        let after = 52.0;
        assert_eq!(f.value(cx), after, "{toolkit:?}: Shift and a notch");
        let up = centre(bounds(cx, "native-step-up"));
        cx.simulate_mouse_down(up, gpui::MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        assert_eq!(
            (f.value(cx), f.focused(cx)),
            (after + 1.0, true),
            "{toolkit:?}: at the press, not the release (GN-23)"
        );
        cx.simulate_mouse_up(up, gpui::MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        assert_eq!(f.value(cx), after + 1.0, "{toolkit:?}: once");
    }
}

fn none_of_a_million(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
    NumberFieldState::new(0.0, 0.0..=1e6, window, cx)
}

fn windowss(r: &mut native_theme::ResolvedTheme) {
    r.input.interaction = Some(native_theme::InputInteraction::WinUiTextBox);
}

/// A key's press, held down already where `held`.
fn down(cx: &mut VisualTestContext, key: &'static str, held: bool) {
    let keystroke = gpui::Keystroke::parse(key).expect("a key");
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke,
        is_held: held,
        prefer_character_input: false,
    });
}

fn let_go(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = gpui::Keystroke::parse(key).expect("a key");
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    redraw(cx);
}

/// GNOME's arrow held gives 622 in 91 steps (gnome-rows.md GN-84.11), its
/// Up key held 580 in 85 (GN-84.12), and a key pressed anew one again. Did
/// they not grow, they would give 91 and 85.
#[gpui::test]
fn gnomes_held_steps_grow(base: &mut TestAppContext) {
    let gtk = |r: &mut native_theme::ResolvedTheme| {
        r.input.interaction = Some(native_theme::InputInteraction::GtkEntry);
    };
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (Some(delay), Some(interval)) = (
        r.timings.spin_repeat_delay_ms,
        r.timings.spin_repeat_interval_ms,
    ) else {
        panic!("kde-breeze states both (K243)");
    };
    {
        let mut base = base.clone();
        let (cx, f) = draw_edited(&mut base, none_of_a_million, false, gtk);
        let up = centre(bounds(cx, "native-step-up"));
        cx.simulate_mouse_move(up, None, Modifiers::default());
        cx.simulate_mouse_down(up, gpui::MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        for step in 0..90 {
            let wait = if step == 0 { delay } else { interval };
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(u64::from(wait)));
            cx.run_until_parked();
        }
        assert_eq!(f.value(cx), 622.0, "the arrow");
        cx.simulate_mouse_up(up, gpui::MouseButton::Left, Modifiers::default());
    }
    let mut base = base.clone();
    let (cx, f) = draw_edited(&mut base, none_of_a_million, false, gtk);
    f.caret(cx, 0);
    for step in 0..85 {
        down(cx, "up", step > 0);
    }
    assert_eq!(f.value(cx), 580.0, "the key");
    let_go(cx, "up");
    down(cx, "up", false);
    assert_eq!(f.value(cx), 581.0, "the key anew");
}

/// windows.md E62 to E64: what was typed is read first and a step leaves the
/// caret at the end, nothing selected; any text may be typed, which Enter
/// reads and Escape puts back at their release, neither reaching the window;
/// a number past the range's end is its end, no number gives way to the
/// value's text, and an empty text is no number, which is told.
#[gpui::test]
fn windowss_number_box_reads_its_text_when_it_is_taken(cx: &mut TestAppContext) {
    let (cx, f) = draw_edited(cx, fifty_from_ten, false, windowss);
    f.caret(cx, 0);
    down(cx, "up", false);
    assert_eq!((f.value(cx), f.selected(cx)), (51.0, 2..2), "a step");
    f.retyped(cx, "70");
    assert_eq!(f.value(cx), 51.0, "typed, not taken");
    down(cx, "up", false);
    assert_eq!(f.value(cx), 71.0, "read, then stepped");
    f.retyped(cx, "xy");
    assert_eq!(f.text(cx), "xy");
    down(cx, "enter", false);
    assert_eq!(f.text(cx), "xy", "Enter pressed");
    let_go(cx, "enter");
    assert_eq!((f.value(cx), f.text(cx)), (71.0, "71".into()), "no number");
    f.retyped(cx, "500");
    down(cx, "escape", false);
    assert_eq!(f.text(cx), "500", "Escape pressed");
    let_go(cx, "escape");
    assert_eq!((f.value(cx), f.text(cx)), (71.0, "71".into()), "Escape");
    assert!(f.focused(cx));
    assert_eq!(f.escapes.get(), 0, "Escape is the field's");
    f.retyped(cx, "500");
    down(cx, "enter", false);
    let_go(cx, "enter");
    assert_eq!((f.value(cx), f.text(cx)), (100.0, "100".into()), "the end");
    // An inactive window tells no focus that comes or goes.
    activate(cx);
    redraw(cx);
    let length = f.text(cx).len();
    let input = f.input(cx);
    cx.update(|_, cx| input.update(cx, |input, cx| input.set_selected_range(0..length, cx)));
    activate_key(cx, "backspace");
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(f.held(cx), None, "empty: no number");
    assert_eq!(f.text(cx), "");
    assert_eq!(f.told.borrow().last(), Some(&None), "and it is told");
    let told = f.told.borrow().len();
    cx.update(|window, cx| {
        f.state
            .update(cx, |s, cx| s.set_range(10.0..=90.0, window, cx));
    });
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(f.held(cx), None, "empty under another range too");
    assert_eq!(f.text(cx), "");
    assert_eq!(f.told.borrow().len(), told, "nothing told");
    // The focus comes before the typing: it selects the text.
    f.caret(cx, 0);
    redraw(cx);
    f.retyped(cx, "60");
    down(cx, "enter", false);
    let_go(cx, "enter");
    assert_eq!(f.held(cx), Some(60.0), "a number again");
    assert_eq!(f.told.borrow().last(), Some(&Some(60.0)));
}

/// windows.md E62: Page Up and Page Down move Windows' number by an amount of
/// its own, whatever the step is: 10 unless [`NumberFieldState::large_step`]
/// sets another, which one that is not finite leaves as it was. Without it
/// each row would read 60 and 50. Under Qt's rules they are ten steps with it
/// too.
#[gpui::test]
fn windowss_page_keys_move_by_the_large_step(base: &mut TestAppContext) {
    let unset: Make = |w, cx| NumberFieldState::new(50.0, 0.0..=100.0, w, cx).step(2.0);
    let set: Make = |w, cx| {
        NumberFieldState::new(50.0, 0.0..=100.0, w, cx)
            .step(2.0)
            .large_step(25.0)
    };
    let refused: Make = |w, cx| {
        NumberFieldState::new(50.0, 0.0..=100.0, w, cx)
            .large_step(25.0)
            .large_step(f64::INFINITY)
    };
    let none: Make = |w, cx| NumberFieldState::new(50.0, 0.0..=100.0, w, cx).large_step(0.0);
    for (what, make, [up, back]) in [
        ("unset", unset, [60.0, 50.0]),
        ("set", set, [75.0, 50.0]),
        ("refused", refused, [75.0, 50.0]),
        ("none", none, [50.0, 50.0]),
    ] {
        let mut base = base.clone();
        let (cx, f) = draw_edited(&mut base, make, false, windowss);
        f.caret(cx, 0);
        down(cx, "pageup", false);
        assert_eq!(f.value(cx), up, "{what}: Page Up");
        down(cx, "pagedown", false);
        assert_eq!(f.value(cx), back, "{what}: Page Down");
        let fault = cx.update(|_, cx| f.state.read(cx).fault());
        let want = (what == "refused").then_some(NumberFieldFault::Step(f64::INFINITY));
        assert_eq!(fault, want, "{what}");
    }
    let (cx, f) = draw(base, set, false);
    f.caret(cx, 0);
    activate_key(cx, "pageup");
    cx.run_until_parked();
    assert_eq!(f.value(cx), 70.0, "Qt's ten steps of 2");
}

/// windows.md E64: a press in the text, as a key's focus, selects it all.
#[gpui::test]
fn windowss_focus_selects_the_number(cx: &mut TestAppContext) {
    let (cx, f) = draw_edited(cx, fifty_from_ten, false, windowss);
    activate(cx);
    redraw(cx);
    let text = centre(bounds(cx, "native-number-value"));
    cx.simulate_click(text, Modifiers::default());
    redraw(cx);
    cx.run_until_parked();
    assert_eq!((f.focused(cx), f.selected(cx)), (true, 0..2));
}

/// windows.md E65: a held button rests while the pointer is off it, on the
/// other button too, and steps again once the pointer is back.
#[gpui::test]
fn windowss_held_button_rests_off_it(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(delay) = r.timings.spin_repeat_delay_ms else {
        panic!("kde-breeze states the delay (K243)");
    };
    let (cx, f) = draw_edited(cx, fifty_from_ten, false, windowss);
    let (up, other) = (
        centre(bounds(cx, "native-step-up")),
        centre(bounds(cx, "native-step-down")),
    );
    let left = Some(gpui::MouseButton::Left);
    let wait = |cx: &mut VisualTestContext, ms: u32| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(u64::from(ms)));
        cx.run_until_parked();
    };
    cx.simulate_mouse_move(up, None, Modifiers::default());
    cx.simulate_mouse_down(up, gpui::MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(f.value(cx), 51.0);
    cx.simulate_mouse_move(other, left, Modifiers::default());
    cx.run_until_parked();
    wait(cx, delay.saturating_mul(3));
    assert_eq!(f.value(cx), 51.0, "off it");
    cx.simulate_mouse_move(up, left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(f.value(cx), 51.0, "back on it");
    wait(cx, delay);
    assert_eq!(f.value(cx), 52.0, "it goes on");
    cx.simulate_mouse_up(up, gpui::MouseButton::Left, Modifiers::default());
}

/// windows.md E66: a turn of the wheel is one step, whatever its size, and
/// only with the focus.
#[gpui::test]
fn windowss_wheel_steps_once_with_the_focus(cx: &mut TestAppContext) {
    let (cx, f) = draw_edited(cx, fifty_from_ten, false, windowss);
    let three = gpui::ScrollDelta::Lines(gpui::point(0., 9.));
    f.wheel(cx, three);
    assert_eq!(f.value(cx), 50.0, "without the focus");
    f.caret(cx, 0);
    f.wheel(cx, three);
    assert_eq!(f.value(cx), 51.0, "three notches");
}

/// K264's gate: where the theme leaves `input.interaction` unstated, the
/// keys are gpui-base's: Up and Down a step, Page Up and Page Down ten, none
/// with the step modifier; a press on an arrow and a notch of the wheel with
/// it are one step (GN-83.21, the wheel). Without the gate each of those is
/// ten.
#[gpui::test]
fn without_qt_the_keys_are_gpui_bases_and_the_step_modifier_adds_none(cx: &mut TestAppContext) {
    let (cx, f) = draw_edited(cx, fifty_from_ten, false, |r| r.input.interaction = None);
    f.caret(cx, 0);
    for (key, want) in [
        ("secondary-up", 50.0),
        ("secondary-down", 50.0),
        ("up", 51.0),
        ("down", 50.0),
        ("pageup", 60.0),
        ("pagedown", 50.0),
    ] {
        activate_key(cx, key);
        cx.run_until_parked();
        redraw(cx);
        assert_eq!(f.value(cx), want, "{key}");
    }
    let long = cx.update(|_, cx| Modifiers::secondary_key(cx));
    let up = centre(bounds(cx, "native-step-up"));
    cx.simulate_click(up, long);
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(f.value(cx), 51.0, "the up arrow pressed with the modifier");
    f.wheel_with(cx, gpui::ScrollDelta::Lines(gpui::point(0., 3.)), long);
    assert_eq!(f.value(cx), 52.0, "a notch with the modifier");
}

/// A page key is one move, with and without `input.interaction`: one change
/// is told for its ten steps, and after unfinished text the number comes
/// back and nothing steps. Taken one by one, gpui-base's ten steps tell ten
/// changes and go nine on from the number that came back.
#[gpui::test]
fn a_page_key_is_one_move(cx: &mut TestAppContext) {
    for qt in [true, false] {
        let (cx, f) = draw_edited(cx, fifty_from_ten, false, move |r| {
            if !qt {
                r.input.interaction = None;
            }
        });
        let pressed = |cx: &mut VisualTestContext, key: &str| {
            activate_key(cx, key);
            cx.run_until_parked();
            redraw(cx);
        };
        f.retyped(cx, "5");
        pressed(cx, "pageup");
        assert_eq!(
            (f.text(cx), f.value(cx)),
            ("50".into(), 50.0),
            "unfinished text gives way, Qt's {qt}"
        );
        assert!(f.told.borrow().is_empty(), "no change, Qt's {qt}");
        pressed(cx, "pageup");
        pressed(cx, "pagedown");
        assert_eq!(*f.told.borrow(), [Some(60.0), Some(50.0)], "Qt's {qt}");
    }
}

/// The arrows are judged by the number the field holds, not by its text:
/// with `1,000` typed (a group separator) the down arrow steps to 999, and
/// after unfinished text a press on an arrow brings the number back and
/// selects it, as Up does.
#[gpui::test]
fn the_arrows_are_judged_by_the_number(cx: &mut TestAppContext) {
    fn wide(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(5.0, 0.0..=5000.0, window, cx)
    }
    let (cx, f) = draw(cx, wide, false);
    f.retyped(cx, "1,000");
    assert_eq!(f.value(cx), 1000.0);
    let down = centre(bounds(cx, "native-step-down"));
    cx.simulate_click(down, Modifiers::default());
    cx.run_until_parked();
    redraw(cx);
    assert_eq!((f.text(cx), f.value(cx)), ("999".into(), 999.0));

    let (cx, f) = draw(cx, fifty_from_ten, false);
    f.retyped(cx, "5");
    let down = centre(bounds(cx, "native-step-down"));
    cx.simulate_click(down, Modifiers::default());
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(
        (f.text(cx), f.value(cx), f.selected(cx)),
        ("50".into(), 50.0, 0..2),
        "unfinished text gives way to the number, which is selected"
    );
}

/// K243: a held arrow steps at the press, again after
/// `timings.spin_repeat_delay_ms` and then every
/// `timings.spin_repeat_interval_ms`; it stops where the button comes up.
#[gpui::test]
fn a_held_arrow_repeats_by_the_themes_timings(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (Some(delay), Some(interval)) = (
        r.timings.spin_repeat_delay_ms,
        r.timings.spin_repeat_interval_ms,
    ) else {
        panic!("kde-breeze states both (K243)");
    };
    let (delay, interval) = (u64::from(delay), u64::from(interval));
    let (cx, f) = draw(cx, fifty_from_ten, false);
    let up = centre(bounds(cx, "native-step-up"));
    cx.simulate_mouse_move(up, None, Modifiers::default());
    cx.simulate_mouse_down(up, gpui::MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(f.value(cx), 51.0, "a step at the press");
    let wait = |cx: &mut VisualTestContext, ms: u64| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
    };
    wait(cx, delay.saturating_sub(1));
    assert_eq!(f.value(cx), 51.0, "nothing before the delay");
    wait(cx, 1);
    assert_eq!(f.value(cx), 52.0, "a step after the delay");
    wait(cx, interval);
    assert_eq!(f.value(cx), 53.0, "and one each interval");
    cx.simulate_mouse_up(up, gpui::MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    wait(cx, interval.saturating_mul(3));
    assert_eq!(f.value(cx), 53.0, "nothing after the release");
    assert_eq!(f.text(cx), "53");
}

/// K243: the pointer moved from the held arrow onto the other steps that
/// way at once and repeats from there; moved off both, the repeat stops
/// and does not go on when it comes back.
#[gpui::test]
fn a_held_arrow_follows_the_pointer(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(delay) = r.timings.spin_repeat_delay_ms else {
        panic!("kde-breeze states the delay (K243)");
    };
    let (cx, f) = draw(cx, fifty_from_ten, false);
    let (up, down) = (
        centre(bounds(cx, "native-step-up")),
        centre(bounds(cx, "native-step-down")),
    );
    let left = Some(gpui::MouseButton::Left);
    let wait = |cx: &mut VisualTestContext, ms: u64| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
    };
    cx.simulate_mouse_move(up, None, Modifiers::default());
    cx.simulate_mouse_down(up, gpui::MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(f.value(cx), 51.0);
    cx.simulate_mouse_move(down, left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(f.value(cx), 50.0, "a step down at once");
    wait(cx, u64::from(delay));
    assert_eq!(f.value(cx), 49.0, "the repeat goes on down");
    let away = point(px(5.), px(150.));
    cx.simulate_mouse_move(away, left, Modifiers::default());
    cx.run_until_parked();
    wait(cx, u64::from(delay).saturating_mul(3));
    assert_eq!(f.value(cx), 49.0, "off the arrow the repeat stops");
    cx.simulate_mouse_move(down, left, Modifiers::default());
    cx.run_until_parked();
    wait(cx, u64::from(delay).saturating_mul(3));
    assert_eq!(f.value(cx), 49.0, "back on it, it does not go on");
    cx.simulate_mouse_up(down, gpui::MouseButton::Left, Modifiers::default());
}

/// K243: a held arrow that repeats, which the pointer left for the text,
/// ends the hold, as K243 reads a move off the box ending it (a move onto
/// the text, inside the box, too: K1076): coming onto the other arrow
/// then gives no step and no repeat.
#[gpui::test]
fn off_the_arrows_then_onto_the_other_gives_no_step(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(delay) = r.timings.spin_repeat_delay_ms else {
        panic!("kde-breeze states the delay (K243)");
    };
    let (cx, f) = draw(cx, fifty_from_ten, false);
    let (up, down, text) = (
        centre(bounds(cx, "native-step-up")),
        centre(bounds(cx, "native-step-down")),
        centre(bounds(cx, "native-number-value")),
    );
    let left = Some(gpui::MouseButton::Left);
    cx.simulate_mouse_move(up, None, Modifiers::default());
    cx.simulate_mouse_down(up, gpui::MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(f.value(cx), 51.0);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(u64::from(delay)));
    cx.run_until_parked();
    assert_eq!(f.value(cx), 52.0, "the first repeat");
    cx.simulate_mouse_move(text, left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(down, left, Modifiers::default());
    cx.run_until_parked();
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(u64::from(delay) * 3));
    cx.run_until_parked();
    assert_eq!(
        f.value(cx),
        52.0,
        "no step and no repeat on the other arrow"
    );
    cx.simulate_mouse_up(down, gpui::MouseButton::Left, Modifiers::default());
}

/// A held arrow's repeat that brings the number to the range's end ends the
/// hold, as Qt's repeat stops there (kde-more.md K243): the
/// pointer moved onto the other arrow, the button still down, steps
/// nothing.
#[gpui::test]
fn a_hold_that_reaches_the_end_ends(cx: &mut TestAppContext) {
    fn near_top(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(99.0, 10.0..=100.0, window, cx)
    }
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(delay) = r.timings.spin_repeat_delay_ms else {
        panic!("kde-breeze states the delay (K243)");
    };
    let (cx, f) = draw(cx, near_top, false);
    let (up, down) = (
        centre(bounds(cx, "native-step-up")),
        centre(bounds(cx, "native-step-down")),
    );
    let left = Some(gpui::MouseButton::Left);
    cx.simulate_mouse_move(up, None, Modifiers::default());
    cx.simulate_mouse_down(up, gpui::MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(f.value(cx), 100.0, "a step to the end at the press");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(u64::from(delay)));
    cx.run_until_parked();
    redraw(cx);
    cx.simulate_mouse_move(down, left, Modifiers::default());
    cx.run_until_parked();
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(u64::from(delay) * 3));
    cx.run_until_parked();
    assert_eq!(f.value(cx), 100.0, "the hold ended at the end");
    cx.simulate_mouse_up(down, gpui::MouseButton::Left, Modifiers::default());
}

gpui::actions!(native_number_field_test, [TextStart]);

/// The step modifier with Up and Down steps ten though the text field
/// binds the keys itself, as gpui-base binds Command with Up and Down in
/// `Input` on macOS to the text's start and end (`input/base/state.rs`):
/// here the same binding of the platform's step modifier, which a key
/// listener round the field would never hear.
#[gpui::test]
fn the_step_modifier_with_an_arrow_key_wins_over_the_text_fields(cx: &mut TestAppContext) {
    let moved = Rc::new(Cell::new(0_usize));
    let heard = moved.clone();
    // Bound before the field is drawn, as gpui-base's are at its start.
    let (up, down) = if cfg!(target_os = "macos") {
        ("cmd-up", "cmd-down")
    } else {
        ("ctrl-up", "ctrl-down")
    };
    cx.update(|cx| {
        let input = gpui::KeyBindingContextPredicate::parse("Input")
            .ok()
            .map(Rc::new);
        assert!(input.is_some(), "the context parses");
        let bindings: Vec<gpui::KeyBinding> = [up, down]
            .into_iter()
            .filter_map(|key| {
                gpui::KeyBinding::load(key, Box::new(TextStart), input.clone(), false, None, cx)
                    .ok()
            })
            .collect();
        assert_eq!(bindings.len(), 2, "both keys parse");
        cx.bind_keys(bindings);
        cx.on_action(move |_: &TextStart, _| heard.set(heard.get() + 1));
    });
    let (cx, f) = draw(cx, fifty_from_ten, false);
    f.caret(cx, 1);
    redraw(cx);
    cx.simulate_keystrokes(up);
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(f.value(cx), 60.0, "ten steps up");
    cx.simulate_keystrokes(&format!("{down} {down}"));
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(f.value(cx), 40.0, "ten steps down, twice");
    assert_eq!(moved.get(), 0, "the text field's binding did not run");
}

/// K243: a press on an arrow at its end of the range gives the field the
/// focus and steps nothing.
#[gpui::test]
fn a_press_on_an_arrow_at_its_end_gives_the_focus(cx: &mut TestAppContext) {
    fn at_top(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(100.0, 10.0..=100.0, window, cx)
    }
    let (cx, f) = draw(cx, at_top, false);
    assert!(!f.focused(cx));
    let up = centre(bounds(cx, "native-step-up"));
    cx.simulate_click(up, Modifiers::default());
    cx.run_until_parked();
    redraw(cx);
    assert!(f.focused(cx), "the press gives the focus");
    assert_eq!(f.value(cx), 100.0, "and steps nothing");
}

/// A hold ends where the field is disabled, and where it is no longer
/// drawn, though the button stays down.
#[gpui::test]
fn a_hold_ends_where_the_field_is_disabled_or_gone(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(delay) = r.timings.spin_repeat_delay_ms else {
        panic!("kde-breeze states the delay (K243)");
    };
    for gone in [false, true] {
        let shown = Rc::new(Cell::new(0_u8));
        let slot: Rc<RefCell<Option<Entity<NumberFieldState>>>> = Rc::new(RefCell::new(None));
        let (how, put) = (shown.clone(), slot.clone());
        let mut app = cx.clone();
        let cx = window_with(
            &mut app,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("number-field-state", cx, |window, cx| {
                    fifty_from_ten(window, cx)
                });
                *put.borrow_mut() = Some(state.clone());
                match how.get() {
                    0 => div()
                        .h(px(32.))
                        .child(TextField::number_field(&state))
                        .into_any_element(),
                    1 => div()
                        .h(px(32.))
                        .child(TextField::number_field(&state).disabled(true))
                        .into_any_element(),
                    _ => div().into_any_element(),
                }
            }),
        );
        redraw(cx);
        let state = slot.borrow().clone().expect("the field was drawn");
        let value = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).value());
        let up = centre(bounds(cx, "native-step-up"));
        cx.simulate_mouse_move(up, None, Modifiers::default());
        cx.simulate_mouse_down(up, gpui::MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        assert_eq!(value(cx), Some(51.0));
        shown.set(if gone { 2 } else { 1 });
        redraw(cx);
        redraw(cx);
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(u64::from(delay) * 3));
        cx.run_until_parked();
        assert_eq!(value(cx), Some(51.0), "gone: {gone}: the hold ended");
    }
}

/// A value, a range end or a step that is not finite and a separator that
/// is a digit, a sign or `e` are refused and reported; no "NaN" is shown.
#[gpui::test]
fn what_cannot_be_a_number_is_refused_and_reported(cx: &mut TestAppContext) {
    fn nan(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(f64::NAN, 0.0..=10.0, window, cx)
    }
    let (cx, f) = draw(cx, nan, false);
    assert_eq!((f.text(cx), f.held(cx)), (String::new(), None), "no NaN");
    let fault = cx.update(|_, cx| f.state.read(cx).fault());
    assert!(matches!(fault, Some(NumberFieldFault::Value(v)) if v.is_nan()));
    f.retyped(cx, "4");
    assert_eq!(f.value(cx), 4.0, "a typed number is taken");

    let (cx, f) = draw(cx, fifty_from_ten, false);
    cx.update(|window, cx| {
        f.state
            .update(cx, |s, cx| s.set_value(f64::INFINITY, window, cx));
    });
    redraw(cx);
    assert_eq!((f.text(cx), f.value(cx)), ("50".into(), 50.0));
    let fault = cx.update(|_, cx| f.state.read(cx).fault());
    assert_eq!(fault, Some(NumberFieldFault::Value(f64::INFINITY)));

    fn open_end(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(5.0, 0.0..=f64::NAN, window, cx)
    }
    let (cx, f) = draw(cx, open_end, false);
    assert_eq!(f.text(cx), "");
    let fault = cx.update(|_, cx| f.state.read(cx).fault());
    assert!(matches!(fault, Some(NumberFieldFault::Range(..))));

    for c in ['5', '-', 'e', 'E', '+'] {
        let fault = cx.update(|window, cx| {
            let state = cx
                .new(|cx| NumberFieldState::new(5.0, 0.0..=10.0, window, cx).decimal_separator(c));
            state.read(cx).fault()
        });
        assert_eq!(fault, Some(NumberFieldFault::Separator(c)));
    }
    let fault = cx.update(|window, cx| {
        let state = cx.new(|cx| {
            NumberFieldState::new(5.0, 0.0..=10.0, window, cx)
                .step(f64::NAN)
                .group_separator('1')
        });
        state.read(cx).fault()
    });
    assert_eq!(fault, Some(NumberFieldFault::Separator('1')));
    // White space is refused as the decimal separator alone; U+00A0
    // groups digits.
    for c in [' ', '\u{a0}'] {
        let fault = cx.update(|window, cx| {
            let state = cx
                .new(|cx| NumberFieldState::new(5.0, 0.0..=10.0, window, cx).decimal_separator(c));
            state.read(cx).fault()
        });
        assert_eq!(fault, Some(NumberFieldFault::Separator(c)));
    }

    fn hungarian(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(5.0, 0.0..=5000.0, window, cx)
            .decimals(1)
            .decimal_separator(',')
            .group_separator('\u{a0}')
    }
    let (cx, f) = draw(cx, hungarian, false);
    assert_eq!(cx.update(|_, cx| f.state.read(cx).fault()), None);
    f.retyped(cx, "1\u{a0}000,5");
    assert_eq!(
        f.value(cx),
        1000.5,
        "1 000,5 with U+00A0 between the groups"
    );
    let kept = cx.update(|window, cx| {
        let state = cx.new(|cx| hungarian(window, cx).decimal_separator(' '));
        state.read(cx).fault()
    });
    assert_eq!(kept, Some(NumberFieldFault::Separator(' ')));
}

/// A refused deletion puts the caret back where Backspace took it from:
/// in a range of one number, deleting the `5` leaves `5` with the caret
/// after it. A space typed at an end is refused before it is written, so
/// the input's history keeps the edits before it.
#[gpui::test]
fn a_refused_deletion_puts_the_caret_back(cx: &mut TestAppContext) {
    fn one(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(5.0, 5.0..=5.0, window, cx)
    }
    let (cx, f) = draw(cx, one, false);
    f.caret(cx, 1);
    cx.simulate_keystrokes("backspace");
    cx.run_until_parked();
    redraw(cx);
    assert_eq!((f.text(cx), f.selected(cx)), ("5".into(), 1..1));

    let (cx, f) = draw(cx, five_of_hundred, false);
    f.caret(cx, 1);
    f.typed(cx, "7");
    assert_eq!(f.text(cx), "57");
    f.typed(cx, " ");
    assert_eq!((f.text(cx), f.selected(cx)), ("57".into(), 2..2));
    let input = f.input(cx);
    cx.update(|window, cx| {
        input.update(cx, |input, cx| input.focus(window, cx));
    });
    cx.simulate_keystrokes("ctrl-z");
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(f.text(cx), "5", "the typed 7 is undone");
}

/// A refused Delete puts back the selection from before it: in -100 to
/// -10, Delete before the sign of `-50` would leave `50`, refused, and the
/// caret stays before the sign; a refused Delete of a selection puts the
/// selection back.
#[gpui::test]
fn a_refused_delete_puts_the_selection_back(cx: &mut TestAppContext) {
    fn negative(window: &mut Window, cx: &mut Context<NumberFieldState>) -> NumberFieldState {
        NumberFieldState::new(-50.0, -100.0..=-10.0, window, cx)
    }
    let (cx, f) = draw(cx, negative, false);
    assert_eq!(f.text(cx), "-50");
    f.caret(cx, 0);
    cx.simulate_keystrokes("delete");
    cx.run_until_parked();
    redraw(cx);
    assert_eq!((f.text(cx), f.selected(cx)), ("-50".into(), 0..0));
    let input = f.input(cx);
    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.set_selected_range(0..1, cx);
        });
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("delete");
    cx.run_until_parked();
    redraw(cx);
    assert_eq!((f.text(cx), f.selected(cx)), ("-50".into(), 0..1));
}

/// The range and the step are set after the field is made.
#[gpui::test]
fn the_range_and_the_step_are_set_later(cx: &mut TestAppContext) {
    let (cx, f) = draw(cx, fifty_from_ten, false);
    cx.update(|window, cx| {
        f.state.update(cx, |s, cx| {
            s.set_range(0.0..=20.0, window, cx);
            s.set_step(5.0, cx);
        });
    });
    redraw(cx);
    assert_eq!((f.text(cx), f.value(cx)), ("20".into(), 20.0));
    f.caret(cx, 0);
    cx.simulate_keystrokes("down");
    redraw(cx);
    assert_eq!(f.value(cx), 15.0);
}

/// K243: a focus that follows a key (Tab) selects the number; a press in
/// the text gives the focus and selects nothing.
#[gpui::test]
fn a_focus_by_tab_selects_the_number(cx: &mut TestAppContext) {
    let (cx, f) = draw(cx, fifty_from_ten, false);
    cx.update(|window, _| window.activate_window());
    // The harness binds no Tab: the key is pressed, and the focus moved as
    // the key would move it.
    cx.simulate_keystrokes("tab");
    focus_next(cx);
    cx.run_until_parked();
    redraw(cx);
    assert!(f.focused(cx));
    assert_eq!(f.selected(cx), 0..2, "the number selected by Tab");
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked();
    redraw(cx);
    assert!(!f.focused(cx));
    let text = centre(bounds(cx, "native-number-value"));
    cx.simulate_click(text, Modifiers::default());
    cx.run_until_parked();
    redraw(cx);
    assert!(f.focused(cx), "the press gives the focus");
    assert!(f.selected(cx).is_empty(), "nothing selected by the press");
}
