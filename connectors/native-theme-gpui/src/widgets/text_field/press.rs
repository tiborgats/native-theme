//! A press in the room round a field's text, and the drag it begins: the
//! frame's line and its padding, which are the connector's and no part of
//! gpui-base's editor.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Context, Entity, Focusable, HitboxBehavior, IntoElement as _,
    MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    Styled as _, WeakEntity, Window, canvas, px,
};
use gpui_base::input::{InputBaseState, InputModeKind};
use gpui_base::{AutoScroll, GlobalState};

use super::FieldState;
use crate::widgets::lengths::minus;

/// A drag begun beside a field's text.
pub(super) struct Drag<S> {
    /// The field and the place in its text the drag selects from, while the
    /// button is down.
    from: Option<(WeakEntity<S>, usize)>,
    /// Scrolls a text area while the pointer rests past its edge or near it,
    /// as gpui-base's own drag, begun in the text, does, and as fast. No
    /// platform's own speed is measured.
    scroll: AutoScroll,
}

impl<S> Default for Drag<S> {
    fn default() -> Self {
        Self {
            from: None,
            scroll: AutoScroll::default(),
        }
    }
}

impl<S: Pressed> Drag<S> {
    /// The button is up, or the field disabled.
    pub(super) fn end(&mut self) {
        self.from = None;
        self.scroll.stop();
    }

    fn held(&self) -> Option<(Entity<S>, usize)> {
        let (state, from) = self.from.as_ref()?;
        state.upgrade().map(|state| (state, *from))
    }

    /// The pointer is at `to`, the button down.
    fn reach(&mut self, to: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some((state, from)) = self.held() else {
            return;
        };
        let speed = state.update(cx, |s, cx| s.drag(from, to, window, cx));
        self.scroll.last_drag_position = Some(to);
        self.scroll.set(speed, cx, |down, drag: &mut Self, cx| {
            let held = drag.held().zip(drag.scroll.last_drag_position);
            if let Some(((state, from), to)) = held {
                state.update(cx, |s, cx| s.drag_on(from, to, down, cx));
            }
        });
    }
}

/// The padding at a field's left and its right side, `None` at the one where
/// a control of the field's lies that does not stop its press.
pub(super) type Room = [Option<f32>; 2];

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
    /// the caret goes, while the field has the focus; the text scrolls across
    /// as far as `to` lies outside its box. How far a text area is to scroll
    /// down at each step while the pointer rests there.
    fn drag(
        &mut self,
        anchor: usize,
        to: Point<Pixels>,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> Option<Pixels>;
    /// The text scrolled `down`, selects from `anchor` to the place in it
    /// nearest to `to`.
    fn drag_on(
        &mut self,
        anchor: usize,
        to: Point<Pixels>,
        down: Pixels,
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
    ) -> Option<Pixels> {
        if !self.focus_handle(cx).is_focused(window) {
            return None;
        }
        let (at, seen) = (self.scroll_offset(), self.input_bounds());
        let past = outside(to.x, seen.left(), seen.right());
        select(self, anchor, to, gpui::point(minus(at.x, past), at.y), cx);
        if self.is_single_line() {
            return None;
        }
        AutoScroll::compute_delta(to.y, seen)
    }

    fn drag_on(
        &mut self,
        anchor: usize,
        to: Point<Pixels>,
        down: Pixels,
        cx: &mut gpui::Context<Self>,
    ) {
        self.scroll_by_y_f64(-f64::from(f32::from(down)), cx);
        let at = self.scroll_offset();
        select(self, anchor, to, at, cx);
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

/// Selects in `field` from `anchor` to the place nearest to `to`, where the
/// caret goes, and leaves it scrolled to `at`: setting the range alone
/// scrolls to its anchor.
fn select<M: InputModeKind>(
    field: &mut InputBaseState<M>,
    anchor: usize,
    to: Point<Pixels>,
    at: Point<Pixels>,
    cx: &mut Context<InputBaseState<M>>,
) {
    let (head, _) = field.index_for_mouse_position(to);
    field.set_selected_range_with_direction(anchor.min(head)..anchor.max(head), head < anchor, cx);
    field.set_scroll_offset(at, cx);
}

/// How far `at` lies outside `low` to `high`, negative below `low`.
fn outside(at: Pixels, low: Pixels, high: Pixels) -> Pixels {
    minus(at, at.min(high).max(low))
}

/// Where in the room round `text` inside `frame` the point `at` lies, as the
/// nearest point of `text`: above or below the text, or at a side no farther
/// from the frame's edge than that of `room`, the room at the left and the
/// right side, `None` at the side of a control, or anywhere at the side where
/// `addons`; `None` for a point in the text, and for one farther in, where a
/// prefix or a suffix may lie.
fn beside(
    at: Point<Pixels>,
    frame: Bounds<Pixels>,
    text: Bounds<Pixels>,
    room: Room,
    addons: bool,
) -> Option<Point<Pixels>> {
    if text.contains(&at) || !frame.contains(&at) {
        return None;
    }
    let [left, right] = room.map(|room| room.map_or((false, 0.0), |room| (addons, room)));
    let within = |from_edge: Pixels, (all, room): (bool, f32)| all || f32::from(from_edge) < room;
    let along = at.x >= text.left() && at.x <= text.right();
    let at_left = at.x < text.left() && within(minus(at.x, frame.left()), left);
    let at_right = at.x > text.right() && within(minus(frame.right(), at.x), right);
    (along || at_left || at_right).then(|| {
        // The last row of pixels is the box's own, its bottom the next one's.
        let foot = minus(text.bottom(), px(1.0)).max(text.top());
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
/// there selects from that place, kept in `drag`, as gpui-base's own does
/// from a press in the text; the page's text selection begins none. With
/// Shift, and from the second click of a row, the caret stays where it is. A
/// press of the right button there, and on a prefix or a suffix too, opens
/// the field's menu as one in the text does, at its release, and one of the
/// middle button gives the field the focus and leaves the caret, as
/// gpui-base's does in the text: gpui-component's field would take the focus
/// from the text and open no menu. The menu stands at the press, which
/// `menu` holds, where the connector draws it, and under the caret where it
/// is the system's (macOS, Windows). A control that takes its press stops it
/// before it comes here.
pub(super) fn area<S: Pressed>(
    state: &Entity<S>,
    room: Room,
    drag: Entity<Drag<S>>,
    menu: MenuPress,
) -> AnyElement {
    let state: WeakEntity<S> = state.downgrade();
    canvas(
        |bounds, window: &mut Window, _: &mut App| {
            window.insert_hitbox(bounds, HitboxBehavior::Normal)
        },
        move |_, hitbox, window, _| {
            window.on_mouse_event({
                let (state, drag) = (state.clone(), drag.clone());
                let (hitbox, menu) = (hitbox.clone(), menu.clone());
                move |event: &MouseDownEvent, phase, window, cx| {
                    let left = event.button == MouseButton::Left;
                    let taken = phase.bubble()
                        && (left
                            || matches!(event.button, MouseButton::Right | MouseButton::Middle))
                        && hitbox.is_hovered(window);
                    let Some(state) = state.upgrade().filter(|_| taken) else {
                        return;
                    };
                    let Some(text) = state.read(cx).text_box() else {
                        return;
                    };
                    let Some(at) = beside(event.position, hitbox.bounds, text, room, !left) else {
                        return;
                    };
                    if event.button == MouseButton::Right {
                        state.update(cx, |s, cx| s.press_for_menu(at, window, cx));
                        menu.down.set(Some(event.position));
                    } else {
                        let place = left && event.click_count == 1 && !event.modifiers.shift;
                        let from = state.update(cx, |s, cx| s.press(at, place, window, cx));
                        drag.update(cx, |drag, _| {
                            drag.from = from.map(|from| (state.downgrade(), from));
                        });
                    }
                    GlobalState::suppress_text_selection(cx);
                    window.prevent_default();
                }
            });
            window.on_mouse_event({
                let drag = drag.clone();
                move |event: &MouseMoveEvent, phase, window, cx| {
                    if !phase.capture() {
                        return;
                    }
                    drag.update(cx, |drag, cx| {
                        if event.pressed_button == Some(MouseButton::Left) {
                            drag.reach(event.position, window, cx);
                        } else {
                            drag.end();
                        }
                    });
                }
            });
            // Where the pointer leaves the window its button may come up
            // unheard.
            window.on_mouse_event({
                let drag = drag.clone();
                move |_: &MouseExitEvent, phase, _, cx| {
                    if phase.capture() {
                        drag.update(cx, |drag, _| drag.scroll.stop());
                    }
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if !phase.capture() {
                    return;
                }
                match event.button {
                    MouseButton::Left => drag.update(cx, |drag, _| drag.end()),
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
    /// prefix lies, gives none, but for a button that answers there too; a
    /// control's side gives none to any.
    #[test]
    fn a_point_beside_the_text_is_the_nearest_in_it() {
        let frame = bounds(point(px(0.0), px(0.0)), size(px(100.0), px(30.0)));
        // A prefix of 20 between the padding of 6 and the text.
        let text = bounds(point(px(26.0), px(6.0)), size(px(68.0), px(18.0)));
        let near = |x: f32, y: f32| {
            beside(point(px(x), px(y)), frame, text, [Some(6.0); 2], false)
                .map(|at| (f32::from(at.x), f32::from(at.y)))
        };
        assert_eq!(near(50.0, 2.0), Some((50.0, 6.0)), "above");
        assert_eq!(near(50.0, 28.0), Some((50.0, 23.0)), "below");
        assert_eq!(near(3.0, 15.0), Some((26.0, 15.0)), "left");
        assert_eq!(near(97.0, 15.0), Some((94.0, 15.0)), "right");
        assert_eq!(near(50.0, 15.0), None, "the text's own");
        assert_eq!(near(15.0, 15.0), None, "the prefix");
        assert_eq!(near(50.0, 31.0), None, "outside");
        let on_addon = beside(point(px(15.0), px(15.0)), frame, text, [Some(6.0); 2], true);
        assert_eq!(
            on_addon,
            Some(point(px(26.0), px(15.0))),
            "the prefix, by a button that answers on it"
        );
        for addons in [false, true] {
            let at = point(px(97.0), px(15.0));
            let no_side = beside(at, frame, text, [Some(6.0), None], addons);
            assert_eq!(no_side, None, "a control's side");
        }
    }
}
