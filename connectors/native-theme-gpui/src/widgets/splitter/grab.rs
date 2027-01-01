//! The strip where the pointer takes hold of a handle, where the theme
//! states it wider than gpui-base's band (`splitter.grab_width`): what of it
//! lies outside the band shows the handle under the pointer and hands a
//! press on to the band, whose drag it then is.

use gpui::{
    AnyElement, App, Axis, Bounds, CursorStyle, Entity, Hitbox, HitboxBehavior, IntoElement as _,
    MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, PlatformInput, Point, Styled as _, Window,
    canvas, point, px,
};
use gpui_base::{HandleEdge, ResizeHandleContext};
use native_theme::ResolvedTheme;

use super::{GRAB_BAND, HANDLE_SIZE};
use crate::widgets::lengths::{minus, plus};

/// How far inside the band's edge a press handed on to it lands: more than
/// gpui rounds a strip's edge by.
const INSIDE: Pixels = px(1.0);

/// The strip's width the theme `r` states, at least the line's;
/// `None` where it states none.
pub(super) fn stated(r: &ResolvedTheme) -> Option<f32> {
    let grab = r.splitter.grab_width?;
    Some(grab.max(r.splitter.divider_width))
}

/// [`stated`], where it is wider than gpui-base's band.
pub(super) fn wider(r: &ResolvedTheme) -> Option<f32> {
    stated(r).filter(|width| width.is_finite() && *width > GRAB_BAND)
}

/// The strip of one handle.
pub(super) struct Grab {
    /// Its width across the boundary, wider than gpui-base's band.
    width: f32,
    /// Whether the pointer is on it beside the band.
    hovered: Entity<bool>,
}

impl Grab {
    /// The strip `width` wide, [`wider`]'s, of the handle that is being laid
    /// out.
    pub(super) fn of(width: f32, window: &mut Window, cx: &mut App) -> Self {
        let hovered = window.use_keyed_state("native-splitter-grab", cx, |_, _| false);
        Self { width, hovered }
    }

    pub(super) fn is_hovered(&self, cx: &App) -> bool {
        *self.hovered.read(cx)
    }

    /// The strip's element, a child of the handle's box ([`HANDLE_SIZE`]):
    /// centred on the box, or inward from it for a handle inside its
    /// container's edge, as far as its half.
    pub(super) fn element(self, handle: &ResizeHandleContext) -> AnyElement {
        let horizontal = handle.axis() == Axis::Horizontal;
        let half = |width: f32| (width - f32::from(HANDLE_SIZE)) / 2.0;
        let (reach, beside) = (half(self.width), px(half(self.width) - half(GRAB_BAND)));
        let (before, after) = match handle.edge() {
            None => (true, true),
            Some(HandleEdge::Leading) => (false, true),
            Some(HandleEdge::Trailing) => (true, false),
        };
        let out = |there: bool| px(if there { -reach } else { 0.0 });
        let hovered = self.hovered;
        let strip = canvas(
            move |bounds, window, _| Laid::of(bounds, horizontal, [before, after], beside, window),
            move |_, laid, window, _| laid.listen(horizontal, hovered, window),
        )
        .absolute();
        let strip = if horizontal {
            strip.top_0().bottom_0().left(out(before)).right(out(after))
        } else {
            strip.left_0().right_0().top(out(before)).bottom(out(after))
        };
        strip.into_any_element()
    }
}

/// A strip as laid out: its parts beside the band, and the band.
struct Laid {
    beside: Vec<Hitbox>,
    band: Bounds<Pixels>,
}

impl Laid {
    /// The strip at `bounds`, its part before and its part after the band,
    /// each `beside` wide, where there is one.
    fn of(
        bounds: Bounds<Pixels>,
        horizontal: bool,
        [before, after]: [bool; 2],
        beside: Pixels,
        window: &mut Window,
    ) -> Self {
        let corner = |x: Pixels, y: Pixels| if horizontal { point(x, y) } else { point(y, x) };
        let (start, end, top, foot) = if horizontal {
            (bounds.left(), bounds.right(), bounds.top(), bounds.bottom())
        } else {
            (bounds.top(), bounds.bottom(), bounds.left(), bounds.right())
        };
        let cut =
            |from: Pixels, to: Pixels| Bounds::from_corners(corner(from, top), corner(to, foot));
        let from = if before { plus(start, beside) } else { start };
        let to = if after { minus(end, beside) } else { end };
        let parts = [
            before.then(|| cut(start, from)),
            after.then(|| cut(to, end)),
        ];
        Self {
            // As gpui-base's band, it takes the pointer from what lies under.
            beside: parts
                .into_iter()
                .flatten()
                .map(|part| window.insert_hitbox(part, HitboxBehavior::BlockMouse))
                .collect(),
            band: cut(from, to),
        }
    }

    fn listen(self, horizontal: bool, hovered: Entity<bool>, window: &mut Window) {
        let Self { beside, band } = self;
        let cursor = if horizontal {
            CursorStyle::ResizeColumn
        } else {
            CursorStyle::ResizeRow
        };
        for part in &beside {
            window.set_cursor_style(cursor, part);
        }
        window.on_mouse_event({
            let beside = beside.clone();
            move |_: &MouseMoveEvent, phase, window, cx| {
                let on = beside.iter().any(|part| part.is_hovered(window));
                if phase.bubble() && on != *hovered.read(cx) {
                    hovered.update(cx, |hovered, cx| {
                        *hovered = on;
                        cx.notify();
                    });
                }
            }
        });
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            let on = event.button == MouseButton::Left
                && beside.iter().any(|part| part.is_hovered(window));
            if !phase.bubble() || !on {
                return;
            }
            window.prevent_default();
            cx.stop_propagation();
            let mut press = event.clone();
            press.position = nearest(event.position, band);
            // The band hears a press that the window finds on it, and the
            // window finds none for this one's listeners.
            window.defer(cx, move |window, cx| {
                window.dispatch_event(PlatformInput::MouseDown(press), cx);
            });
        });
    }
}

/// The point of `band` nearest to `at`, [`INSIDE`] its edges.
fn nearest(at: Point<Pixels>, band: Bounds<Pixels>) -> Point<Pixels> {
    let within =
        |at: Pixels, from: Pixels, to: Pixels| at.min(minus(to, INSIDE)).max(plus(from, INSIDE));
    point(
        within(at.x, band.left(), band.right()),
        within(at.y, band.top(), band.bottom()),
    )
}
