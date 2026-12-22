//! [`Centred`]: a child centred in its room as Qt Quick centres a dialog's
//! panel in its window and a dialog's title beside its close button
//! (kde-more.md K269).

use gpui::{
    AnyElement, App, Bounds, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Style, Window, point, px,
};

/// `child` in a box of `style`, centred on the axes `across` (x) and
/// `down` (y) at `Math.round((room − size) / 2)` from the box's start: a
/// whole logical pixel, the half rounded up, so an odd spare pixel lies
/// before the child (left, above) at every scale (kde-more.md K269 (3):
/// the panel of a Kirigami `Dialog` in its window; (4): the title in the
/// close button's row, the odd pixel above it). gpui centres on the half
/// and lays that on a device pixel, halves toward zero (`taffy.rs`,
/// `TaffyLayoutEngine::layout_bounds`), which at scale 2 is half a logical
/// pixel off KDE's and at scale 1 a whole one, either way.
///
/// The child stands at the box's start on an axis it is centred on; on
/// another, where `style` lays it.
pub(super) struct Centred {
    child: AnyElement,
    style: Style,
    across: bool,
    down: bool,
}

impl Centred {
    pub(super) fn new(child: impl IntoElement, style: Style, across: bool, down: bool) -> Self {
        Self {
            child: child.into_any_element(),
            style,
            across,
            down,
        }
    }
}

impl gpui::Element for Centred {
    type RequestLayoutState = LayoutId;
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
        let child = self.child.request_layout(window, cx);
        (
            window.request_layout(self.style.clone(), [child], cx),
            child,
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let scale = window.scale_factor();
        let laid = window.layout_bounds(*child);
        // The room and the child are laid on device pixels; the spare room
        // between them is read back on them.
        let place = |centred: bool, start: Pixels, room: Pixels, at: Pixels, own: Pixels| {
            let (start, at) = (f32::from(start), f32::from(at));
            if !centred {
                return 0.0;
            }
            let spare = ((f32::from(room) - f32::from(own)) * scale).round() / scale;
            start + (spare / 2.0 + 0.5).floor() - at
        };
        let x = place(
            self.across,
            bounds.left(),
            bounds.size.width,
            laid.left(),
            laid.size.width,
        );
        let y = place(
            self.down,
            bounds.top(),
            bounds.size.height,
            laid.top(),
            laid.size.height,
        );
        window.with_element_offset(point(px(x), px(y)), |window| {
            self.child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
