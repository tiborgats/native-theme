//! The fade at a scrolled area's edges (`layout.scroll_edge_fade`).

use gpui::{
    AnyElement, Axis, Bounds, Hsla, IntoElement, ParentElement as _, Pixels, ScrollHandle,
    Styled as _, Window, canvas, div, linear_color_stop, linear_gradient, point, px, rems, size,
};

use crate::widgets::lengths::{minus, plus};

/// How far the fade reaches into the area and how much hidden content shows
/// it: gpui-component's own at the edges of its `AttachmentGroup`
/// (`attachment.rs`, `with_edge_fade`), as no theme states them.
const REACH: gpui::Rems = rems(1.5);
const LEAST: Pixels = px(1.);

/// `content`, the view `handle` scrolls, its content fading into `ground` at
/// each edge it can be scrolled past. It is painted over the content, the
/// offset read as it is painted, and takes no pointer.
pub(super) fn faded(content: AnyElement, handle: ScrollHandle, ground: Hsla) -> AnyElement {
    let fade = canvas(
        |_, _, _| (),
        move |_, (), window, _| paint(&handle, ground, window),
    );
    div()
        .relative()
        .size_full()
        .child(content)
        .child(fade.absolute().top_0().left_0().size_0())
        .into_any_element()
}

fn paint(handle: &ScrollHandle, ground: Hsla, window: &mut Window) {
    let (view, offset, most) = (handle.bounds(), handle.offset(), handle.max_offset());
    let reach = REACH.to_pixels(window.rem_size());
    for (axis, offset, most) in [
        (Axis::Vertical, offset.y, most.y),
        (Axis::Horizontal, offset.x, most.x),
    ] {
        // The offset is negative by what is hidden before the view.
        let hidden = [minus(px(0.), offset), plus(most, offset)];
        for (hidden, last) in hidden.into_iter().zip([false, true]) {
            if most <= LEAST || hidden <= LEAST {
                continue;
            }
            let clear = ground.opacity(0.);
            let (from, to) = if last {
                (clear, ground)
            } else {
                (ground, clear)
            };
            // 0 points up, clockwise.
            let angle = match axis {
                Axis::Vertical => 180.,
                Axis::Horizontal => 90.,
            };
            let gradient = linear_gradient(
                angle,
                linear_color_stop(from, 0.),
                linear_color_stop(to, 1.),
            );
            window.paint_quad(gpui::fill(edge(view, axis, last, reach), gradient));
        }
    }
}

/// The strip `reach` wide at the first or the last edge of `view` along
/// `axis`, at most the whole of it.
fn edge(view: Bounds<Pixels>, axis: Axis, last: bool, reach: Pixels) -> Bounds<Pixels> {
    match axis {
        Axis::Vertical => {
            let high = reach.min(view.size.height);
            let top = if last {
                minus(view.bottom(), high)
            } else {
                view.top()
            };
            Bounds::new(point(view.left(), top), size(view.size.width, high))
        }
        Axis::Horizontal => {
            let wide = reach.min(view.size.width);
            let left = if last {
                minus(view.right(), wide)
            } else {
                view.left()
            };
            Bounds::new(point(left, view.top()), size(wide, view.size.height))
        }
    }
}
