//! The side of its trigger a popover lies on: the one its anchor names, or
//! the other where it has room there alone. gpui-base's corner placement only
//! pushes a panel back into its window, over the trigger.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Axis, Bounds, Edges, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Size, Window, px,
};
use gpui_base::Placement;

use crate::widgets::lengths::{minus, plus};

/// Where an open popover was last laid.
#[derive(Default)]
pub(super) struct Place {
    /// Its panel, with the arrow's strip, and its trigger.
    pub(super) at: Cell<Option<(Bounds<Pixels>, Bounds<Pixels>)>>,
    /// Whether it lies on the other side of the trigger than its anchor
    /// names.
    pub(super) turned: Cell<bool>,
    /// Whether its panel has been seen since it was last gone.
    pub(super) painted: Cell<bool>,
}

/// The side of its trigger a panel anchored by `anchor` lies on.
pub(super) fn side_of(anchor: Anchor) -> Placement {
    match anchor {
        Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight => Placement::Bottom,
        Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => Placement::Top,
        Anchor::LeftCenter => Placement::Right,
        Anchor::RightCenter => Placement::Left,
    }
}

/// `anchor` for a panel on the other side of its trigger.
pub(super) fn turned(anchor: Anchor) -> Anchor {
    match side_of(anchor) {
        Placement::Top | Placement::Bottom => anchor.other_side_along(Axis::Vertical),
        Placement::Left | Placement::Right => anchor.other_side_along(Axis::Horizontal),
    }
}

/// The side across from `side`.
fn across(side: Placement) -> Placement {
    match side {
        Placement::Top => Placement::Bottom,
        Placement::Bottom => Placement::Top,
        Placement::Left => Placement::Right,
        Placement::Right => Placement::Left,
    }
}

/// Whether `trigger` lies beyond `side`'s edge of `panel`, the one towards
/// it, give or take the half pixel the two may be laid apart by.
pub(super) fn is_beyond(trigger: Bounds<Pixels>, panel: Bounds<Pixels>, side: Placement) -> bool {
    let over = match side {
        Placement::Bottom => minus(trigger.bottom(), panel.top()),
        Placement::Top => minus(panel.bottom(), trigger.top()),
        Placement::Right => minus(trigger.right(), panel.left()),
        Placement::Left => minus(panel.right(), trigger.left()),
    };
    over <= px(0.5)
}

/// Whether a panel of `size`, `gap` from `trigger`, has room on `side` of it
/// in `room` (gpui-base positioner.rs, `resolve_placement`).
fn fits(
    side: Placement,
    size: Size<Pixels>,
    gap: Pixels,
    trigger: Bounds<Pixels>,
    room: Bounds<Pixels>,
) -> bool {
    let (length, free) = match side {
        Placement::Top => (size.height, minus(trigger.top(), room.top())),
        Placement::Bottom => (size.height, minus(room.bottom(), trigger.bottom())),
        Placement::Left => (size.width, minus(trigger.left(), room.left())),
        Placement::Right => (size.width, minus(room.right(), trigger.right())),
    };
    plus(length, gap) <= free
}

/// Where a popup of this layer may be laid, as gpui-base's `Positioner` has
/// it: the area round the window where the layer lies past its edge, else
/// the window without the shadow it draws itself, each less `margin`.
fn room(margin: Pixels, window: &Window) -> Bounds<Pixels> {
    #[cfg(feature = "gpui-fast")]
    if let Some(area) = window.beyond_window_area() {
        return inside(area, Edges::all(margin));
    }
    let frame = window
        .client_inset()
        .map_or_else(Edges::default, |_| gpui_component::window_paddings(window));
    inside(
        Bounds::new(gpui::Point::default(), window.viewport_size()),
        frame.map(|side| plus(*side, margin)),
    )
}

fn inside(area: Bounds<Pixels>, less: Edges<Pixels>) -> Bounds<Pixels> {
    Bounds::from_corners(
        gpui::point(plus(area.left(), less.left), plus(area.top(), less.top)),
        gpui::point(
            minus(area.right(), less.right),
            minus(area.bottom(), less.bottom),
        ),
    )
}

/// An open popover's panel, which finds out as it is laid whether it lies on
/// the right side: where not, the next frame lays it on the other. One not
/// yet seen is left out of the frame that finds it out; one that is, whose
/// trigger moved, stays where it lies for that frame.
pub(super) struct Sided {
    pub(super) panel: AnyElement,
    pub(super) place: Rc<Place>,
    /// The side the popover's anchor names.
    pub(super) named: Placement,
    pub(super) gap: Pixels,
    pub(super) margin: Pixels,
}

impl Element for Sided {
    type RequestLayoutState = ();
    /// Whether it lies on the right side.
    type PrepaintState = bool;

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
        (self.panel.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let turned = self.place.at.get().is_some_and(|(panel, trigger)| {
            let room = room(self.margin, window);
            let has = |side| fits(side, panel.size, self.gap, trigger, room);
            !has(self.named) && has(across(self.named))
        });
        let right = self.place.turned.replace(turned) == turned;
        if !right {
            window.request_animation_frame();
        }
        self.panel.prepaint(window, cx);
        right
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        right: &mut bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        if *right || self.place.painted.get() {
            self.place.painted.set(true);
            self.panel.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: f32, top: f32, right: f32, bottom: f32) -> Bounds<Pixels> {
        Bounds::from_corners(
            gpui::point(px(left), px(top)),
            gpui::point(px(right), px(bottom)),
        )
    }

    /// A panel 100 by 60, 4 from a trigger of 20 by 20 in a room of 300 by
    /// 200, fits where the room beside the trigger is at least 64 high or 104
    /// wide.
    #[test]
    fn a_panel_fits_where_its_gap_does_too() {
        let size = gpui::size(px(100.), px(60.));
        let room = rect(0., 0., 300., 200.);
        for (side, just, short) in [
            (
                Placement::Top,
                rect(0., 64., 20., 84.),
                rect(0., 63., 20., 83.),
            ),
            (
                Placement::Bottom,
                rect(0., 116., 20., 136.),
                rect(0., 117., 20., 137.),
            ),
            (
                Placement::Left,
                rect(104., 0., 124., 20.),
                rect(103., 0., 123., 20.),
            ),
            (
                Placement::Right,
                rect(176., 0., 196., 20.),
                rect(177., 0., 197., 20.),
            ),
        ] {
            assert!(fits(side, size, px(4.), just, room), "{side:?}");
            assert!(!fits(side, size, px(4.), short, room), "{side:?}, 1 short");
        }
    }

    /// A trigger lies beyond the edge towards it where the two meet, and not
    /// where the panel covers it; on the other side it does for no panel.
    #[test]
    fn a_covered_trigger_is_beyond_no_edge() {
        let panel = rect(100., 100., 200., 160.);
        for (side, beside, under) in [
            (
                Placement::Bottom,
                rect(120., 80., 140., 100.),
                rect(120., 82., 140., 102.),
            ),
            (
                Placement::Top,
                rect(120., 160., 140., 180.),
                rect(120., 158., 140., 178.),
            ),
            (
                Placement::Right,
                rect(80., 120., 100., 140.),
                rect(82., 120., 102., 140.),
            ),
            (
                Placement::Left,
                rect(200., 120., 220., 140.),
                rect(198., 120., 218., 140.),
            ),
        ] {
            assert!(is_beyond(beside, panel, side), "{side:?}");
            assert!(!is_beyond(under, panel, side), "{side:?}, covered");
            assert!(!is_beyond(beside, panel, across(side)), "{side:?}, across");
        }
    }

    /// Turned, an anchor names the side across and keeps its place along it.
    #[test]
    fn a_turned_anchor_lies_across() {
        for (anchor, want) in [
            (Anchor::TopLeft, Anchor::BottomLeft),
            (Anchor::BottomCenter, Anchor::TopCenter),
            (Anchor::TopRight, Anchor::BottomRight),
            (Anchor::LeftCenter, Anchor::RightCenter),
            (Anchor::RightCenter, Anchor::LeftCenter),
        ] {
            assert_eq!(turned(anchor), want);
            assert_eq!(side_of(want), across(side_of(anchor)), "{anchor:?}");
        }
    }
}
