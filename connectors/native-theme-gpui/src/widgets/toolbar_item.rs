//! [`ToolbarItem`]: an item of a tool bar placed in its row as Qt places a
//! tool button in a `QToolBar` (kde-more.md K266).

use gpui::{
    AlignItems, AnyElement, App, Bounds, Display, Element, ElementId, FlexDirection,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Style, Window, point, px,
};
use native_theme::WholePixelCentring;

/// `child`, an item of gpui-component's `Toolbar`, given with
/// `Toolbar::content`: the item takes the row's height as its own, and its
/// child keeps its own height, centred in it. Where the theme states
/// `toolbar.item_centring` `OddPixelBelow` (kde-breeze), as Qt places a
/// tool button in a `QToolBar`: its top the row's top and half the spare
/// room made a whole logical pixel, rounded down, so an odd spare pixel
/// lies below at every scale (kde-more.md K266: a 29 high text button at
/// y 8 in a row of 34 from 6, a 33 high one at y 6). Where the theme leaves
/// it unstated, as gpui-component's `Toolbar` centres its items
/// (`items_center`), half the odd pixel above and half below, which at
/// scale 2 is a device pixel higher than KDE's.
///
/// In a `ToolbarGroup` the group itself needs the row's height too
/// (`.self_stretch()`), and so does each `ToolbarGroup` nested in it, or it
/// is centred in its row as an item would be. Wrap each tool button, not a
/// spacer or a field: the item does not grow along the row, so it would
/// take a spacer's or a field's growth away. The item takes no press of its
/// own: the room above and below its child is the bar's.
pub struct ToolbarItem {
    child: AnyElement,
}

impl ToolbarItem {
    /// `child`, placed in its tool bar's row.
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl Element for ToolbarItem {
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
        let style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            align_items: Some(AlignItems::FlexStart),
            align_self: Some(AlignItems::Stretch),
            flex_shrink: 0.0,
            ..Style::default()
        };
        (window.request_layout(style, [child], cx), child)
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
        let high = f32::from(window.layout_bounds(*child).size.height);
        let spare = ((f32::from(bounds.size.height) - high) * scale).round() / scale;
        let centring = super::ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Ok(r.toolbar.item_centring)))
            .flatten();
        let down = match centring {
            Some(WholePixelCentring::OddPixelBelow) => (spare / 2.0).floor().max(0.0),
            _ => (spare / 2.0).max(0.0),
        };
        window.with_element_offset(point(px(0.0), px(down)), |window| {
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
