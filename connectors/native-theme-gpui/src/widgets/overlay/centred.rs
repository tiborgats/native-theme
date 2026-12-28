//! [`Centred`]: a child centred in its room as Qt Quick centres a dialog's
//! panel in its window and a dialog's title beside its close button
//! (kde-more.md K269).

use gpui::{
    AnyElement, App, Bounds, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Style, Window, point, px,
};

use crate::widgets::frame::snapped_stroke;

/// `child` in a box of `style`, centred on the axes `across` (x) and
/// `down` (y) as its [`Centring`] says; by [`Centring::Device`] at
/// `floor((room − h) / 2 + 0.5)` from the box's start, `h` the child's own
/// height unrounded, the same as `ceil((room − ceil(h)) / 2)`: a whole
/// logical pixel, the half rounded up, so an odd spare pixel lies before
/// the child (left, above) at every scale (kde-more.md K269 (4), K334 (4):
/// the title in the close button's row, the odd pixel above it; K753 for
/// whole heights and K754 for fractional ones at 1, 1.25 and 1.5, where
/// `ceil((room − h) / 2)` lies a pixel low). gpui centres on the half and
/// lays that on a device pixel, halves toward zero (`taffy.rs`,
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
    way: Centring,
}

/// How [`Centred`] puts its child on whole pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Centring {
    /// The spare room halved, the half up, on whole logical pixels (a
    /// dialog's title beside its close button, K269 (4), K754): the room
    /// `room` where the theme states it, the logical height of the box
    /// beside the child as the sum of its stated parts, as Qt lays it at
    /// every scale (K753, K754 at 1, 1.25 and 1.5), not the fewer device
    /// pixels gpui lays those parts on above 1, and the child's own where
    /// that is more; else the room as gpui laid it; the child's height `own`
    /// where its style states it unrounded (a title of one line, its line
    /// height), else as gpui laid it, on its device pixels.
    Device { own: Option<f32>, room: Option<f32> },
    /// A dialog in its window's overlay, Kirigami's
    /// (`OverlayDialogPlacement::RoundedHalfUp`; [`overlay_start`]), its
    /// panel's line `line` wide on the start side across and down.
    Overlay { line: [f32; 2] },
    /// Half the spare room, which gpui lays on a device pixel: where the
    /// theme states no rule.
    Half,
}

impl Centred {
    pub(super) fn new(child: impl IntoElement, style: Style, across: bool, down: bool) -> Self {
        Self {
            child: child.into_any_element(),
            style,
            across,
            down,
            way: Centring::Device {
                own: None,
                room: None,
            },
        }
    }

    /// The same, put on whole pixels by `way`.
    pub(super) fn by(mut self, way: Centring) -> Self {
        self.way = way;
        self
    }
}

/// Where a dialog of size `own` stands in its window's overlay, from its
/// start, at `scale`, by `OverlayDialogPlacement::RoundedHalfUp`'s doc
/// (kde-more.md K412, K269 (3)): the overlay is the window's logical size as
/// the window holds it, `L' = r(r(s × room) / s)`, and the dialog stands at
/// `r((L' − own) / 2)`, `r(v) = floor(v + 0.5)`. `room` is the window's
/// logical size as gpui holds it, its device size over the scale.
pub(in crate::widgets) fn overlay_place(room: f32, own: f32, scale: f32) -> f32 {
    let r = |v: f32| (v + 0.5).floor();
    let held = r(r(scale * room) / scale);
    r((held - own) / 2.0)
}

/// The device pixel where gpui starts the box of a dialog placed by
/// [`overlay_place`] at `x`, whose line on that side is `line` logical
/// pixels wide: Kirigami's panel's fill begins at `ceil(s × (x + line))`
/// (K412, a line of 1), and gpui draws the line [`snapped_stroke`]'s whole
/// device pixels wide from the box's start, so the box starts that much
/// before the fill. gpui lays an element's start on a whole device pixel
/// (`Window::layout_bounds`, `pixel_snap_point`), where Kirigami's starts at
/// `s × x`, the line there a partly covered device pixel.
pub(in crate::widgets) fn overlay_start(x: f32, line: f32, scale: f32) -> f32 {
    let line = line.max(0.0);
    // `s × (x + line)` is a whole number at scales such as 0.9 where `f32`
    // lands just above it: a millionth of a pixel is no column.
    let fill = (f64::from(scale) * f64::from(x + line) - 1e-6).ceil();
    let stroke = f64::from(snapped_stroke(line, scale) * scale);
    (fill - stroke.round()) as f32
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
        let way = self.way;
        let place =
            |centred: bool, across: bool, start: Pixels, room: Pixels, at: Pixels, own: Pixels| {
                let (start, at) = (f32::from(start), f32::from(at));
                if !centred {
                    return 0.0;
                }
                let (room, own) = (f32::from(room), f32::from(own));
                let from_start = match way {
                    Centring::Device {
                        own: stated,
                        room: stated_room,
                    } => {
                        let own = stated.unwrap_or(own);
                        let room = stated_room.map_or(room, |stated| stated.max(own));
                        ((room - own) / 2.0 + 0.5).floor()
                    }
                    Centring::Overlay { line: [left, top] } => {
                        let line = if across { left } else { top };
                        overlay_start(overlay_place(room, own, scale), line, scale) / scale
                    }
                    Centring::Half => (room - own) / 2.0,
                };
                start + from_start - at
            };
        let x = place(
            self.across,
            true,
            bounds.left(),
            bounds.size.width,
            laid.left(),
            laid.size.width,
        );
        let y = place(
            self.down,
            false,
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
