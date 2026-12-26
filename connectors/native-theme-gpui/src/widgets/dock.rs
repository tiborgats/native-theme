//! A dock area's splits and its docks' outer edges drawn as the theme states
//! a splitter (0.8.3 spec, the gpui part, G5): [`DockSkin`] wraps
//! gpui-component's skin and answers the split handle and the dock's edge
//! with [`splitter_handle`](super::splitter_handle).

use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, AppContext as _, Axis, Context, Div, Entity, IntoElement, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Render, SharedString, Stateful,
    Styled as _, Window, canvas, div,
};
use gpui_base::dock::{
    DockArea, DockAreaRenderer, DockContext, DockPlacement, NodeId, PanelState, PanelView,
    TabGroupRenderer,
};
use gpui_base::{HandleEdge, LayoutDirection, ResizeHandleContext};
use gpui_component::dock::DockSkin as ComponentSkin;

use super::ThemeSource;

/// gpui-component's skin with its split handles and the handle at each
/// dock's outer edge drawn by [`splitter_handle`](super::splitter_handle):
/// every other hook of gpui-base's `DockAreaRenderer` is the inner skin's.
///
/// With an installed theme, a dock's edge is a gpui-base resize handle of
/// this skin's, laid where gpui-component lays its own (inside the dock, at
/// the side facing the centre), whose drag sizes, opens and closes the dock
/// through gpui-base (`DockContext::resize_to`, `end_resize`), which reports
/// the change as `DockEvent::LayoutChanged`. gpui-component's
/// `DockToggleEvent`, whose fields are private to it, is not emitted for a
/// dock this edge's drag opens or closes; its other controls still emit it.
/// With no theme installed the edge is gpui-component's own.
pub struct DockSkin {
    inner: Rc<ComponentSkin>,
    resizing: Rc<Cell<Option<DockPlacement>>>,
}

impl DockSkin {
    /// `inner` with its split handles drawn from the theme.
    pub fn new(inner: Rc<ComponentSkin>) -> Rc<Self> {
        Rc::new(Self {
            inner,
            resizing: Rc::default(),
        })
    }

    /// A [`DockArea`] wearing this skin, with gpui-component's skin inside
    /// it, whose settings are changed through the handle returned. The
    /// inner skin needs the area's own handle, so it is built while the
    /// area is (gpui-component `dock/mod.rs`, `DockSkin::dock_area`).
    pub fn dock_area(
        id: impl Into<SharedString>,
        version: Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> (Entity<DockArea>, Rc<ComponentSkin>) {
        let mut inner = None;
        let area = cx.new(|cx| {
            let skin = ComponentSkin::new(cx);
            inner = Some(skin.clone());
            DockArea::new(id, version, window, cx).with_renderer(Self::new(skin))
        });
        // `cx.new` runs the closure before it returns, so the skin is
        // there; the second arm, never taken, answers without a panic.
        let inner = match inner {
            Some(inner) => inner,
            None => area.update(cx, |_, cx| ComponentSkin::new(cx)),
        };
        (area, inner)
    }

    /// The handle at `dock`'s outer edge, drawn by
    /// [`splitter_handle`](super::splitter_handle): one id per placement
    /// and the edge facing the centre, as gpui-component's
    /// (`dock/dock.rs`, `render_resize_handle`).
    fn edge(&self, dock: &DockContext, cx: &App) -> impl IntoElement {
        let placement = dock.placement();
        let id = match placement {
            DockPlacement::Left => "native-dock-edge-left",
            DockPlacement::Right => "native-dock-edge-right",
            DockPlacement::Bottom => "native-dock-edge-bottom",
            DockPlacement::Center => "native-dock-edge-center",
        };
        let edge = match placement.physical(LayoutDirection::global(cx)) {
            DockPlacement::Left => HandleEdge::Trailing,
            _ => HandleEdge::Leading,
        };
        let resizing = self.resizing.clone();
        gpui_base::resize_handle::<EdgeDrag, EdgeDrag>(id, placement.axis())
            .with_appearance(super::splitter_handle())
            .inside(edge)
            .on_drag(EdgeDrag, move |drag, _, _, cx| {
                cx.stop_propagation();
                resizing.set(Some(placement));
                cx.new(|_| drag.clone())
            })
    }
}

impl DockAreaRenderer for DockSkin {
    fn frame(&self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.inner.frame(window, cx)
    }

    fn split_frame(
        &self,
        node: NodeId,
        axis: Axis,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        self.inner.split_frame(node, axis, window, cx)
    }

    fn center_frame(&self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.inner.center_frame(window, cx)
    }

    fn render_split_handle(
        &self,
        handle: &ResizeHandleContext,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        (super::splitter_handle())(handle, window, cx)
    }

    fn closed_dock_extent(&self, placement: DockPlacement) -> Pixels {
        self.inner.closed_dock_extent(placement)
    }

    fn render_dock(
        &self,
        dock: &DockContext,
        content: AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        if ThemeSource::of(cx).is_none() {
            return self.inner.render_dock(dock, content, window, cx);
        }
        div()
            .flex()
            .size_full()
            .relative()
            .child(content)
            .child(self.edge(dock, cx))
            .child(tracker(dock.clone(), self.resizing.clone()))
            .into_any_element()
    }

    fn build_placeholder(
        &self,
        state: &PanelState,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<dyn PanelView>> {
        self.inner.build_placeholder(state, window, cx)
    }

    fn tab_group_renderer(&self) -> Rc<dyn TabGroupRenderer> {
        self.inner.tab_group_renderer()
    }
}

/// What a dock's edge drags. It draws nothing: the edge is the affordance.
#[derive(Clone)]
struct EdgeDrag;

impl Render for EdgeDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

/// An element that paints nothing and, while `dock`'s edge is dragged,
/// turns the window's pointer moves into the dock's size and the release
/// into the end of the resize, as gpui-component's tracker does
/// (`dock/dock.rs`, `DockResizeTracker`): a move landing anywhere in the
/// window sizes it, so the listeners are the window's.
fn tracker(dock: DockContext, resizing: Rc<Cell<Option<DockPlacement>>>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let placement = dock.placement();
            if resizing.get() != Some(placement) {
                return;
            }
            window.on_mouse_event({
                let dock = dock.clone();
                let resizing = resizing.clone();
                move |event: &MouseMoveEvent, phase, window, cx| {
                    if !phase.bubble() || resizing.get() != Some(placement) {
                        return;
                    }
                    if event.pressed_button != Some(MouseButton::Left) {
                        resizing.set(None);
                        dock.end_resize(window, cx);
                        return;
                    }
                    dock.resize_to(event.position, window, cx);
                }
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                if !phase.bubble() || resizing.get() != Some(placement) {
                    return;
                }
                resizing.set(None);
                dock.end_resize(window, cx);
            });
        },
    )
}
