//! List rows and tables (0.8.3 spec, the gpui part, G7): [`TableLayer`]
//! paints a table in one layer, so a selected cell's text lies above the
//! fill component lays over the cell.

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, Window,
};

/// How many [`TableLayer`]s are painting round the element being painted:
/// a [`Layered`] part paints in a layer of its own only inside one.
#[derive(Default)]
struct TableLayerDepth(usize);

impl Global for TableLayerDepth {}

/// Paints `child` in a layer of its own (gpui `Window::paint_layer`).
fn paint_in_layer(
    bounds: Bounds<Pixels>,
    child: &mut AnyElement,
    window: &mut Window,
    cx: &mut App,
) {
    #[cfg(feature = "gpui-fast")]
    window.paint_layer(bounds, |window| child.paint(window, cx));
    #[cfg(not(feature = "gpui-fast"))]
    {
        let _ = bounds;
        window.paint_layer(|window| child.paint(window, cx));
    }
}

/// `child`, a table, painted in one of gpui's layers (*Open* 13).
///
/// gpui draws a layer's own shapes at one place in the drawing order, by
/// their kind, and every layer painted inside it above them (gpui
/// `scene.rs`, `Scene::push_layer` and `insert_layer`; the same in GPUI
/// Fast). A line of text is a layer of its own (`text_system/line.rs`,
/// `paint_line`), so inside this one every text of the table lies above
/// every fill of it: the text of a selected cell above `table_active`, which
/// component lays over the cell after its content (`table/state.rs`,
/// `TableState::render_cell`), while what is painted after the table, a bar
/// floating over it or a sheet, lies above the whole of it. Within the
/// table the fills and lines keep the order they are painted in, and every
/// path and icon of the table (a mark, a sort arrow, an SVG or a picture)
/// lies above every fill of it too, as each kind is drawn after the quads;
/// a text is clipped where its cell is, at the header and at a fixed
/// column. A [`super::HeadCell`]'s fill and separator are painted in a
/// layer of their own inside it, above component's 1 px line at a resizable
/// column's edge, and its title and sort arrow in layers after that, above
/// the fill.
///
/// GPUI Fast draws what a rounded clip holds in a scene of its own, outside
/// the layers open round the clip (gpui-fast `fast/rounded_clip_scene.rs`,
/// `compile`): the header of a table with component's border, whose top
/// corners it rounds (`TableState::header_corner_radius`), is then drawn
/// part by part, component's line at a column's edge above the separator.
pub struct TableLayer {
    child: AnyElement,
}

impl TableLayer {
    /// `child`, painted in one layer.
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl Element for TableLayer {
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
        let depth = cx.default_global::<TableLayerDepth>();
        depth.0 = depth.0.saturating_add(1);
        paint_in_layer(bounds, &mut self.child, window, cx);
        let depth = cx.default_global::<TableLayerDepth>();
        depth.0 = depth.0.saturating_sub(1);
    }
}

/// `child`, a part of a table drawn over component's own lines, painted in
/// a layer of its own inside a [`TableLayer`], so it lies above every shape
/// the table paints in that layer; outside one, painted in place, as a
/// layer there would lie above what the window paints after the table too.
pub(crate) struct Layered {
    child: AnyElement,
}

impl Layered {
    /// `child`, painted in a layer of its own inside a [`TableLayer`].
    pub(crate) fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl Element for Layered {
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
        if cx
            .try_global::<TableLayerDepth>()
            .is_some_and(|depth| depth.0 > 0)
        {
            paint_in_layer(bounds, &mut self.child, window, cx);
        } else {
            self.child.paint(window, cx);
        }
    }
}
