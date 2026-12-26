//! A dock area's splits drawn as the theme states a splitter (0.8.3 spec,
//! the gpui part, G5): [`DockSkin`] wraps gpui-component's skin and answers
//! the split handle with [`splitter_handle`](super::splitter_handle).

use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, AppContext as _, Axis, Div, Entity, Pixels, SharedString, Stateful, Window,
};
use gpui_base::ResizeHandleContext;
use gpui_base::dock::{
    DockArea, DockAreaRenderer, DockContext, DockPlacement, NodeId, PanelState, PanelView,
    TabGroupRenderer,
};
use gpui_component::dock::DockSkin as ComponentSkin;

/// gpui-component's dock skin with its split handles drawn by
/// [`splitter_handle`](super::splitter_handle): every other hook of
/// gpui-base's `DockAreaRenderer` is the inner skin's. The handle at a
/// dock's outer edge is built inside the inner skin's `render_dock` with
/// gpui-component's own look, which no hook reaches; it is kept, as a drag
/// of it that opens or closes the dock is reported by gpui-component's
/// `DockToggleEvent` (gpui-component 1.1.0 `dock/dock.rs`,
/// `finish_dock_resize`), which only gpui-component can make.
pub struct DockSkin {
    inner: Rc<ComponentSkin>,
}

impl DockSkin {
    /// `inner` with its split handles drawn from the theme.
    pub fn new(inner: Rc<ComponentSkin>) -> Rc<Self> {
        Rc::new(Self { inner })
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
        self.inner.render_dock(dock, content, window, cx)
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
