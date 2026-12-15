//! Where the wheel goes at a scroll area's end (0.8.3 spec, the gpui part,
//! G6, 4741): [`WheelChain`] follows the installed theme's
//! `layout.scroll_chaining`.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, DispatchPhase, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Point, ScrollEvent, Window,
};
use gpui_base::ScrollbarHandle;

use super::ThemeSource;

/// A scroll area's content, `child`, whose wheel at the area's end follows
/// the installed theme's `layout.scroll_chaining`; `inner` is the handle of
/// the area `child` scrolls.
///
/// Where the theme states it `false`, a wheel turned where `inner` stands at
/// its end in the wheel's direction, or has nothing to scroll, stops there:
/// the area round it does not move. Where it is `true` or unstated,
/// gpui-base's chain holds: at an area's end the wheel goes on to the area
/// round it (gpui-base `scroll_bounce.rs`, `takes_wheel`), at once where the
/// area has nothing to scroll, as Qt Widgets' does.
///
/// It listens in the capture phase of the wheel's dispatch, where
/// gpui-base moves the area that takes the wheel (`scroll_bounce.rs`, the
/// listener laid "after the children, so that the areas inside act
/// first"), and as that one does, after its child's listeners: an area
/// nested inside the child that takes the wheel moves and stops it first,
/// and the area round it, whose listener comes after, never has it (the G5
/// G6 review's fixes, item 4; in the bubble phase it would come too late,
/// measured: `with_no_chaining_the_page_stays_at_an_inner_end`). The area
/// round it is moved by gpui-base's own chain, which passes the wheel on
/// at once where `inner` has nothing to scroll (measured:
/// `an_inner_area_with_nothing_to_scroll_passes_the_wheel_on`), so no area
/// round it is moved here.
pub struct WheelChain {
    inner: Rc<dyn ScrollbarHandle>,
    child: AnyElement,
}

impl WheelChain {
    /// `child`, scrolled by `inner`.
    pub fn new<I: ScrollbarHandle + Clone>(inner: &I, child: impl IntoElement) -> Self {
        Self {
            inner: Rc::new(inner.clone()),
            child: child.into_any_element(),
        }
    }
}

/// Whether an area scrolled by `handle` stands at its end in the direction
/// a wheel moving by `delta` scrolls it, the vertical first: a positive
/// delta scrolls towards the content's start.
pub(crate) fn at_its_end(handle: &dyn ScrollbarHandle, delta: Point<Pixels>) -> bool {
    let offset = handle.offset();
    let content = handle.content_size();
    let view = handle.viewport_bounds().size;
    let (moved, at, content, view) = if delta.y != Pixels::ZERO {
        (delta.y, offset.y, content.height, view.height)
    } else {
        (delta.x, offset.x, content.width, view.width)
    };
    let extent = (f32::from(content) - f32::from(view)).max(0.);
    if moved > Pixels::ZERO {
        at >= Pixels::ZERO
    } else if moved < Pixels::ZERO {
        -f32::from(at) >= extent
    } else {
        false
    }
}

impl Element for WheelChain {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let chaining = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Ok(r.layout.scroll_chaining)))
            .flatten();
        let mask = window.content_mask().bounds;
        self.child.paint(window, cx);
        if chaining == Some(false) {
            let inner = self.inner.clone();
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture
                    && bounds.contains(&event.position)
                    && mask.contains(&event.position)
                    && at_its_end(
                        inner.as_ref(),
                        event.delta.pixel_delta(window.line_height()),
                    )
                {
                    cx.stop_propagation();
                }
            });
        }
    }
}
