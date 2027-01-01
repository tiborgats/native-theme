//! A title bar's child drawn at an opacity
//! (`window.inactive_content_opacity`).

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement as _, Pixels, Point, Styled as _,
    Window, div,
};

/// `child` in its own place in the bar's layout, where it grows, shrinks and
/// fills as it does without the opacity, drawn in a box at `opacity`: only a
/// `Div` applies one to what it holds, and a box round the child in the
/// layout would take the child's place in the row.
pub(super) struct Faded {
    child: Option<AnyElement>,
    opacity: f32,
    /// The box at `opacity`, once the child is laid.
    drawn: Option<AnyElement>,
}

impl Faded {
    pub(super) fn new(child: AnyElement, opacity: f32) -> Self {
        Self {
            child: Some(child),
            opacity,
            drawn: None,
        }
    }
}

impl IntoElement for Faded {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Faded {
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
    ) -> (LayoutId, ()) {
        let laid = match self.child.as_mut() {
            Some(child) => child.request_layout(window, cx),
            None => window.request_layout(gpui::Style::default(), [], cx),
        };
        (laid, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(child) = self.child.take() else {
            return;
        };
        let laid = Laid {
            child,
            offset: window.element_offset(),
        };
        let mut drawn = div()
            .size_full()
            .opacity(self.opacity)
            .child(laid)
            .into_any_element();
        let space = bounds.size.map(AvailableSpace::Definite);
        drawn.prepaint_as_root(bounds.origin, space, window, cx);
        self.drawn = Some(drawn);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(drawn) = self.drawn.as_mut() {
            drawn.paint(window, cx);
        }
    }
}

/// An element laid already, by the layout [`Faded`] stands in, whose boxes
/// count from `offset`; it takes no room of its own.
struct Laid {
    child: AnyElement,
    offset: Point<Pixels>,
}

impl IntoElement for Laid {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Laid {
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
    ) -> (LayoutId, ()) {
        (window.request_layout(gpui::Style::default(), [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint_at(self.offset, window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
