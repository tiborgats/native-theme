//! A press in the room round a text field's text.

use gpui_component::input::{Input, InputState};

use super::*;
use crate::widgets::TextField;

/// The field's wrapper's debug selector.
const FIELD: &str = "pressed-field";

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
