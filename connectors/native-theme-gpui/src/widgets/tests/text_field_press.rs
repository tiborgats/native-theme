//! A press in the room round a text field's text, and a drag from there.

use std::time::Duration;

use gpui::MouseButton;
use gpui_component::StyledExt as _;
use gpui_component::input::{Input, InputState, Textarea, TextareaState};

use super::*;
use crate::widgets::TextField;

/// The field's wrapper's debug selector.
const FIELD: &str = "pressed-field";

/// A window under kde-breeze with a field 200 wide holding `text`, and its
/// state.
fn with_text<'a>(
    cx: &'a mut TestAppContext,
    text: &'static str,
) -> (&'a mut VisualTestContext, Entity<InputState>) {
    let held: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                InputState::new(window, cx).default_value(text)
            });
            *kept.borrow_mut() = Some(state.clone());
            div()
                .w(px(200.))
                .debug_selector(|| FIELD.into())
                .child(TextField::input(&state, Input::new(&state)))
                .into_any_element()
        }),
    );
    redraw(cx);
    let state = held.borrow().clone().expect("the field was built");
    (cx, state)
}

/// A drag begun in the padding selects from the place of the press to the
/// pointer, the caret at the pointer's end, until the button is let go; one
/// without the button selects nothing. Without the field's own drag the
/// selection stays empty: gpui-base's begins in the text alone.
#[gpui::test]
fn a_drag_from_beside_the_text_selects(cx: &mut TestAppContext) {
    let (cx, state) = with_text(cx, "ab");
    let field = bounds(cx, FIELD);
    let middle = centre(field).y;
    let left = point(field.left() + px(1.), middle);
    let right = point(field.right() - px(1.), middle);
    let read = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let s = state.read(cx);
            (s.selected_range(), s.is_selection_reversed())
        })
    };
    let (button, none) = (MouseButton::Left, Modifiers::default());
    for (from, to, reversed) in [(left, right, false), (right, left, true)] {
        cx.simulate_mouse_down(from, button, none);
        redraw(cx);
        assert!(read(cx).0.is_empty(), "the press alone: {from:?}");
        cx.simulate_mouse_move(to, button, none);
        redraw(cx);
        assert_eq!(read(cx), (0..2, reversed), "{from:?} to {to:?}");
        cx.simulate_mouse_up(to, button, none);
        cx.simulate_mouse_move(from, None, none);
        redraw(cx);
        assert_eq!(read(cx), (0..2, reversed), "after the release");
    }
}

/// A right click in the padding opens the field's menu at the press, as one
/// in the text does: the caret at the nearest place, a selection the place
/// lies in kept, for Copy. Without the field's own area gpui-component's
/// field takes the focus from the text and no menu opens.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[gpui::test]
fn a_right_click_beside_the_text_opens_the_fields_menu(base: &mut TestAppContext) {
    for (range, left) in [(0..2, 0..2), (2..2, 0..0)] {
        // gpui-base opens no menu in an application with one open.
        let mut app = base.new_app();
        let (cx, state) = with_text(&mut app, "ab");
        cx.update(|_, cx| state.update(cx, |s, cx| s.set_selected_range(range.clone(), cx)));
        redraw(cx);
        let field = bounds(cx, FIELD);
        let at = point(field.left() + px(2.), centre(field).y);
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        redraw(cx);
        let focused = cx.update(|window, cx| {
            gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window)
        });
        assert!(focused, "{range:?}: the press took the focus from the text");
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        super::overlay::settle(cx);
        let panel = bounds(cx, "native-menu-panel-0");
        assert!(
            f32::from((panel.left() - at.x).abs()) <= 0.5
                && f32::from((panel.top() - at.y).abs()) <= 0.5,
            "{range:?}: the menu at {:?}, the press at {at:?}",
            panel.origin
        );
        let selected = cx.update(|_, cx| state.read(cx).selected_range());
        assert_eq!(selected, left, "{range:?}");
    }
}

/// A middle press in the padding and on a prefix gives the text the focus and
/// leaves its selection, as one in the text does, and a right click on a
/// prefix or a suffix opens the field's menu at the press. Without the
/// field's own area gpui-component's frame takes the focus from the text, and
/// no menu opens.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[gpui::test]
fn the_other_buttons_reach_the_field_round_its_text(base: &mut TestAppContext) {
    use MouseButton::{Middle, Right};
    const ADDONS: [&str; 2] = ["pressed-prefix", "pressed-suffix"];
    let addon = |name: &'static str| {
        div()
            .w(px(20.))
            .h(px(10.))
            .debug_selector(move || name.into())
    };
    for (button, on) in [
        (Middle, None),
        (Middle, Some(ADDONS[0])),
        (Right, Some(ADDONS[0])),
        (Right, Some(ADDONS[1])),
    ] {
        // gpui-base opens no menu in an application with one open.
        let mut app = base.new_app();
        let held: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
        let kept = held.clone();
        let cx = window_with(
            &mut app,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    InputState::new(window, cx).default_value("ab")
                });
                *kept.borrow_mut() = Some(state.clone());
                let input = Input::new(&state)
                    .prefix(addon(ADDONS[0]))
                    .suffix(addon(ADDONS[1]));
                div()
                    .w(px(200.))
                    .debug_selector(|| FIELD.into())
                    .child(TextField::input(&state, input))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let state = held.borrow().clone().expect("the field was built");
        cx.update(|_, cx| state.update(cx, |s, cx| s.set_selected_range(0..2, cx)));
        redraw(cx);
        let field = bounds(cx, FIELD);
        let at = match on {
            Some(addon) => bounds(cx, addon).center(),
            None => point(field.left() + px(2.), centre(field).y),
        };
        cx.simulate_mouse_down(at, button, Modifiers::default());
        redraw(cx);
        let focused = cx.update(|window, cx| {
            gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window)
        });
        assert!(focused, "{button:?} on {on:?}: the text has the focus");
        cx.simulate_mouse_up(at, button, Modifiers::default());
        super::overlay::settle(cx);
        let menu = cx.debug_bounds("native-menu-panel-0").is_some();
        assert_eq!(menu, button == Right, "{button:?} on {on:?}: the menu");
        let selected = cx.update(|_, cx| state.read(cx).selected_range());
        let left = match (button, on) {
            // At the text's end, past the selection.
            (Right, Some("pressed-suffix")) => 2..2,
            _ => 0..2,
        };
        assert_eq!(selected, left, "{button:?} on {on:?}");
    }
}

/// A text longer than the field scrolls with a drag past its end, and back
/// with one past its start. Without the offset set after the selection the
/// field scrolls to where the drag began.
#[gpui::test]
fn a_drag_past_the_field_scrolls_a_long_text(cx: &mut TestAppContext) {
    let text = "abcdefghij abcdefghij abcdefghij abcdefghij abcdefghij abcdefghij";
    let (cx, state) = with_text(cx, text);
    let field = bounds(cx, FIELD);
    let middle = centre(field).y;
    let (button, none) = (MouseButton::Left, Modifiers::default());
    let scrolled = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).scroll_offset().x);
    cx.simulate_mouse_down(point(field.left() + px(1.), middle), button, none);
    redraw(cx);
    assert_eq!(scrolled(cx), px(0.), "precondition: seen from its start");
    for _ in 0..3 {
        cx.simulate_mouse_move(point(field.right() + px(40.), middle), button, none);
        redraw(cx);
    }
    let far = scrolled(cx);
    assert!(
        far <= px(-120.),
        "the pointer 40 past the end, thrice: {far:?}"
    );
    let range = cx.update(|_, cx| state.read(cx).selected_range());
    assert!(range.start == 0 && range.end < text.len(), "{range:?}");
    cx.simulate_mouse_move(point(field.left() - px(60.), middle), button, none);
    redraw(cx);
    assert!(scrolled(cx) >= far + px(60.), "back");
}

/// A drag begun in a text area's padding and resting past its foot goes on
/// scrolling and selecting, at gpui-base's own speed for one begun in the
/// text, until the button comes up; back past its top it goes on the other
/// way. Scrolled by the pointer's moves alone it would stand still here.
#[gpui::test]
fn a_drag_resting_past_an_area_goes_on_scrolling(cx: &mut TestAppContext) {
    let r = super::area_edge::padded(
        Preset::KdeBreeze,
        native_theme::Edges::new(0., 10., 0., 10.),
    );
    let refined = crate::geometry::text_area_xsmall(&r).expect("the theme maps");
    let held: Rc<RefCell<Option<Entity<TextareaState>>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("area-state", cx, |window, cx| {
                TextareaState::new(window, cx).default_value("line\n".repeat(200))
            });
            *kept.borrow_mut() = Some(state.clone());
            let area = Textarea::new(&state).refine_style(&refined).h(px(80.));
            div()
                .w(px(200.))
                .debug_selector(|| FIELD.into())
                .child(TextField::area(&state, area))
                .into_any_element()
        }),
    );
    redraw(cx);
    let state = held.borrow().clone().expect("the field was built");
    let field = bounds(cx, FIELD);
    let (button, none) = (MouseButton::Left, Modifiers::default());
    let read = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let s = state.read(cx);
            (f32::from(s.scroll_offset().y), s.selected_range())
        })
    };
    // Ten steps of gpui-base's 16 ms.
    let rest = |cx: &mut VisualTestContext| {
        for _ in 0..10 {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.run_until_parked();
            redraw(cx);
        }
    };
    cx.simulate_mouse_down(point(field.left() + px(3.), centre(field).y), button, none);
    redraw(cx);
    let from = read(cx).1.start;
    let past = point(centre(field).x, field.bottom() + px(20.));
    cx.simulate_mouse_move(past, button, none);
    cx.run_until_parked();
    redraw(cx);
    let (before, chosen) = read(cx);
    rest(cx);
    let (after, longer) = read(cx);
    let seen = cx.update(|_, cx| state.read(cx).input_bounds());
    let step = gpui_base::AutoScroll::compute_delta(past.y, seen).expect("past the foot");
    let gone = before - after;
    assert!(
        (gone - 10. * f32::from(step)).abs() < 0.5,
        "{gone} in ten steps of {step:?}"
    );
    assert_eq!(longer.start, from, "from the press on");
    assert!(longer.end > chosen.end, "{chosen:?}, {longer:?}");

    cx.simulate_mouse_move(point(centre(field).x, field.top() - px(20.)), button, none);
    redraw(cx);
    rest(cx);
    let back = read(cx).0;
    assert!(back > after, "back up: {after} to {back}");

    cx.simulate_mouse_up(past, button, none);
    redraw(cx);
    let let_go = read(cx);
    rest(cx);
    assert_eq!(read(cx), let_go, "after the release");
}

/// A press on the frame's edge gives the field the focus and puts the caret
/// at the end of the text nearest to it: at the left edge before the text,
/// at the right one behind it, on the top line over the room after the text
/// behind it. Without the field's own area the caret stays where it was, and
/// gpui-component's field gives the focus alone. A disabled field takes
/// neither.
#[gpui::test]
fn a_press_beside_the_text_places_the_caret(cx: &mut TestAppContext) {
    for (preset, ctx) in presets() {
        for off in [false, true] {
            let held: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
            let kept = held.clone();
            let cx = window_with(
                cx,
                Some((preset, ctx.clone())),
                Box::new(move |window, cx| {
                    let state = window.use_keyed_state("state", cx, |window, cx| {
                        InputState::new(window, cx).default_value("ab")
                    });
                    *kept.borrow_mut() = Some(state.clone());
                    div()
                        .w(px(200.))
                        .debug_selector(|| FIELD.into())
                        .child(TextField::input(&state, Input::new(&state)).disabled(off))
                        .into_any_element()
                }),
            );
            redraw(cx);
            let state = held.borrow().clone().expect("the field was built");
            let field = bounds(cx, FIELD);
            let middle = centre(field).y;
            let presses = [
                ("left", point(field.left() + px(1.), middle), 2, 0),
                ("right", point(field.right() - px(1.), middle), 0, 2),
                (
                    "top",
                    point(field.right() - px(40.), field.top() + px(1.)),
                    0,
                    2,
                ),
            ];
            for (edge, at, before, after) in presses {
                cx.update(|window, cx| {
                    window.blur(cx);
                    state.update(cx, |s, cx| s.set_selected_range(before..before, cx));
                });
                redraw(cx);
                cx.simulate_click(at, Modifiers::default());
                redraw(cx);
                let (caret, focused) = cx.update(|window, cx| {
                    let s = state.read(cx);
                    (s.cursor(), s.has_selection_focus(window, cx))
                });
                let want = if off { (before, false) } else { (after, true) };
                assert_eq!(
                    (caret, focused),
                    want,
                    "{preset:?}, {edge}, disabled: {off}"
                );
            }
        }
    }
}
