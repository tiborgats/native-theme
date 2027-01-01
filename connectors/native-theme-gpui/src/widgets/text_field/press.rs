//! A press in the room round a field's text, and the drag it begins: the
//! frame's line and its padding, which are the connector's and no part of
//! gpui-base's editor.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Entity, Focusable, HitboxBehavior, IntoElement as _, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Styled as _, WeakEntity, Window,
    canvas, px,
};
use gpui_base::GlobalState;
use gpui_base::input::{InputBaseState, InputModeKind};

use super::FieldState;

/// The place in the text a drag begun beside it selects from, while the
/// button is down.
pub(super) type Anchor = Rc<Cell<Option<usize>>>;

/// A press of the right button beside the text, which asks for the field's
/// menu.
#[derive(Clone, Default)]
pub(super) struct MenuPress {
    /// Where the button went down, while it is down.
    down: Rc<Cell<Option<Point<Pixels>>>>,
    /// Where the menu it asked gpui-base for opens.
    asked: Rc<Cell<Option<Point<Pixels>>>>,
}

impl MenuPress {
    /// The place of the press that asked for the menu now opened, and none
    /// where gpui-base's own press or a key did.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub(super) fn take(&self) -> Option<Point<Pixels>> {
        self.asked.take()
    }
}

/// A field whose caret a press places.
pub(super) trait Pressed: FieldState {
    /// The box the field's text is seen in, once it was laid.
    fn text_box(&self) -> Option<Bounds<Pixels>>;
    /// Gives the field the focus and, where `place`, puts the caret at the
    /// place in the text nearest to `at`, a point of the text's box; that
    /// place.
    fn press(
        &mut self,
        at: Point<Pixels>,
        place: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> Option<usize>;
    /// Selects from `anchor` to the place in the text nearest to `to`, where
    /// the caret goes, while the field has the focus; the text scrolls as
    /// far as `to` lies outside its box.
    fn drag(
        &mut self,
        anchor: usize,
        to: Point<Pixels>,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    );
    /// Gives the field the focus and puts the caret at the place in the text
    /// nearest to `at`, but one in the selection, which stays, as gpui-base's
    /// own press of the right button does in the text.
    fn press_for_menu(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    );
    /// Opens the field's context menu as a key does; whether one opens.
    fn open_menu(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> bool;
}

impl<M: InputModeKind> Pressed for InputBaseState<M>
where
    Self: FieldState,
{
    fn text_box(&self) -> Option<Bounds<Pixels>> {
        self.text_bounds().map(|_| self.input_bounds())
    }

    fn press(
        &mut self,
        at: Point<Pixels>,
        place: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> Option<usize> {
        if !self.focus_handle(cx).is_focused(window) {
            self.focus(window, cx);
        }
        place.then(|| {
            let (offset, _) = self.index_for_mouse_position(at);
            self.set_selected_range(offset..offset, cx);
            self.cursor()
        })
    }

    fn drag(
        &mut self,
        anchor: usize,
        to: Point<Pixels>,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if !self.focus_handle(cx).is_focused(window) {
            return;
        }
        let (head, _) = self.index_for_mouse_position(to);
        let (at, seen) = (self.scroll_offset(), self.input_bounds());
        self.set_selected_range_with_direction(
            anchor.min(head)..anchor.max(head),
            head < anchor,
            cx,
        );
        // Setting the range scrolls to its anchor.
        let past = gpui::point(
            outside(to.x, seen.left(), seen.right()),
            outside(to.y, seen.top(), seen.bottom()),
        );
        self.set_scroll_offset(at - past, cx);
    }

    fn press_for_menu(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if !self.focus_handle(cx).is_focused(window) {
            self.focus(window, cx);
        }
        let (offset, _) = self.index_for_mouse_position(at);
        if !self.selected_range().contains(&offset) {
            self.set_selected_range(offset..offset, cx);
        }
    }

    fn open_menu(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> bool {
        self.show_context_menu(window, cx)
    }
}

/// How far `at` lies outside `low` to `high`, negative below `low`.
fn outside(at: Pixels, low: Pixels, high: Pixels) -> Pixels {
    at - at.min(high).max(low)
}

/// Where in the room round `text` inside `frame` the point `at` lies, as the
/// nearest point of `text`: above or below the text, or at a side no farther
/// from the frame's edge than that of `room`, the room at the left and the
/// right side; `None` for a point in the text, and for one farther in, where
/// a prefix or a suffix may lie.
fn beside(
    at: Point<Pixels>,
    frame: Bounds<Pixels>,
    text: Bounds<Pixels>,
    [left, right]: [f32; 2],
) -> Option<Point<Pixels>> {
    if text.contains(&at) || !frame.contains(&at) {
        return None;
    }
    let along = at.x >= text.left() && at.x <= text.right();
    let at_left = at.x < text.left() && f32::from(at.x - frame.left()) < left;
    let at_right = at.x > text.right() && f32::from(frame.right() - at.x) < right;
    (along || at_left || at_right).then(|| {
        // The last row of pixels is the box's own, its bottom the next one's.
        let foot = (text.bottom() - px(1.0)).max(text.top());
        gpui::point(
            at.x.max(text.left()).min(text.right()),
            at.y.max(text.top()).min(foot),
        )
    })
}

/// Lies behind the field over the whole frame: a press of the left button
/// in the room round the text ([`beside`]) gives the field the focus and
/// puts the caret at the place in the text nearest to the pointer, as
/// `QLineEdit` and the platforms' own fields do, where gpui-component's
/// field gives the focus alone and the frame's line nothing. A drag from
/// there selects from that place, kept in `anchor`, as gpui-base's own does
/// from a press in the text; the page's text selection begins none. With
/// Shift, and from the second click of a row, the caret stays where it is. A
/// press of the right button there opens the field's menu as one in the text
/// does, at its release: gpui-component's field would take the focus from
/// the text and open none. The menu stands at the press, which `menu` holds,
/// where the connector draws it, and under the caret where it is the
/// system's (macOS, Windows). A control that takes its press stops it before
/// it comes here; `room` is 0 at a side where one that does not lies in the
/// padding.
pub(super) fn area<S: Pressed>(
    state: &Entity<S>,
    room: [f32; 2],
    anchor: Anchor,
    menu: MenuPress,
) -> AnyElement {
    let state: WeakEntity<S> = state.downgrade();
    canvas(
        |bounds, window: &mut Window, _: &mut App| {
            window.insert_hitbox(bounds, HitboxBehavior::Normal)
        },
        move |_, hitbox, window, _| {
            window.on_mouse_event({
                let (state, anchor) = (state.clone(), anchor.clone());
                let (hitbox, menu) = (hitbox.clone(), menu.clone());
                move |event: &MouseDownEvent, phase, window, cx| {
                    let right = event.button == MouseButton::Right;
                    let taken = phase.bubble()
                        && (right || event.button == MouseButton::Left)
                        && hitbox.is_hovered(window);
                    let Some(state) = state.upgrade().filter(|_| taken) else {
                        return;
                    };
                    let Some(text) = state.read(cx).text_box() else {
                        return;
                    };
                    let Some(at) = beside(event.position, hitbox.bounds, text, room) else {
                        return;
                    };
                    if right {
                        state.update(cx, |s, cx| s.press_for_menu(at, window, cx));
                        menu.down.set(Some(event.position));
                    } else {
                        let place = event.click_count == 1 && !event.modifiers.shift;
                        anchor.set(state.update(cx, |s, cx| s.press(at, place, window, cx)));
                    }
                    GlobalState::suppress_text_selection(cx);
                    window.prevent_default();
                }
            });
            window.on_mouse_event({
                let (state, anchor) = (state.clone(), anchor.clone());
                move |event: &MouseMoveEvent, phase, window, cx| {
                    if !phase.capture() {
                        return;
                    }
                    if event.pressed_button != Some(MouseButton::Left) {
                        anchor.set(None);
                        return;
                    }
                    if let Some((from, state)) = anchor.get().zip(state.upgrade()) {
                        state.update(cx, |s, cx| s.drag(from, event.position, window, cx));
                    }
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if !phase.capture() {
                    return;
                }
                match event.button {
                    MouseButton::Left => anchor.set(None),
                    MouseButton::Right => {
                        let at = menu.down.take().filter(|_| hitbox.is_hovered(window));
                        let Some((at, state)) = at.zip(state.upgrade()) else {
                            return;
                        };
                        menu.asked.set(Some(at));
                        if !state.update(cx, |s, cx| s.open_menu(window, cx)) {
                            menu.asked.set(None);
                        }
                    }
                    _ => {}
                }
            });
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{bounds, point, size};

    use super::*;

    /// A point in the padding gives the nearest one of the text; one in the
    /// text, outside the frame or between the padding and the text, where a
    /// prefix lies, gives none.
    #[test]
    fn a_point_beside_the_text_is_the_nearest_in_it() {
        let frame = bounds(point(px(0.0), px(0.0)), size(px(100.0), px(30.0)));
        // A prefix of 20 between the padding of 6 and the text.
        let text = bounds(point(px(26.0), px(6.0)), size(px(68.0), px(18.0)));
        let near = |x: f32, y: f32| {
            beside(point(px(x), px(y)), frame, text, [6.0, 6.0])
                .map(|at| (f32::from(at.x), f32::from(at.y)))
        };
        assert_eq!(near(50.0, 2.0), Some((50.0, 6.0)), "above");
        assert_eq!(near(50.0, 28.0), Some((50.0, 23.0)), "below");
        assert_eq!(near(3.0, 15.0), Some((26.0, 15.0)), "left");
        assert_eq!(near(97.0, 15.0), Some((94.0, 15.0)), "right");
        assert_eq!(near(50.0, 15.0), None, "the text's own");
        assert_eq!(near(15.0, 15.0), None, "the prefix");
        assert_eq!(near(50.0, 31.0), None, "outside");
        let no_side = beside(point(px(97.0), px(15.0)), frame, text, [6.0, 0.0]);
        assert_eq!(no_side, None, "a control's side");
    }
}
