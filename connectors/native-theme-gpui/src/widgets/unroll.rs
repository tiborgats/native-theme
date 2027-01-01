//! A menu's or a drop-down's panel that unrolls from its opener as it comes,
//! or rolls up as it goes (native-theme `PanelUnroll`): a part of its height
//! is cut off at the end away from what opened it, and its content stands
//! still or slides out from the opener's end.

use gpui::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, Window, point, px,
};
use gpui_base::{MotionStatus, TransitionState};
use native_theme::{PanelUnroll, Transition};

use super::frame::Motion;

/// How much of a panel's height is cut off now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Cut {
    /// The part of the height, 0 to 1.
    part: f32,
    /// Whether the panel stands out from its place by what is cut off,
    /// toward its opener, and is cut off there.
    moves: bool,
}

/// A stated `PanelUnroll`, and where it is on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Unroll {
    hidden: f32,
    moves: bool,
    transition: Transition,
}

impl Unroll {
    /// `stated`'s; `None` where the theme states none, or a part that is no
    /// number from 0 to 1.
    pub(super) fn of(stated: Option<&PanelUnroll>) -> Option<Self> {
        let stated = stated?;
        (0.0..=1.0).contains(&stated.hidden).then_some(Self {
            hidden: stated.hidden,
            moves: stated.content_moves,
            transition: stated.transition,
        })
    }
}

/// The unrolling of one panel, kept from frame to frame.
#[derive(Default)]
pub(super) struct Unrolling {
    cut: TransitionState<f32>,
    begun: bool,
    now: Cut,
}

impl Unrolling {
    /// What is cut off in this frame, on the panel's way in by `unroll`, or
    /// out where it `leaves`, and whether that way has ended: in, from what
    /// `unroll` hides to nothing; out, from where it stands to what `unroll`
    /// hides. Without one a panel that comes is whole and one that goes
    /// stays cut as it was.
    pub(super) fn sample(
        &mut self,
        leaves: bool,
        unroll: Option<Unroll>,
        window: &mut Window,
        cx: &mut App,
    ) -> (Cut, bool) {
        let Some(unroll) = unroll else {
            if !leaves {
                self.now = Cut::default();
            }
            return (self.now, true);
        };
        let policy = Motion::policy(Motion::drawn(Some(unroll.transition)));
        let (from, to) = if leaves {
            (self.now.part, unroll.hidden)
        } else {
            (unroll.hidden, 0.0)
        };
        if !std::mem::replace(&mut self.begun, true) {
            self.cut.sample(from, policy.clone(), window, cx);
        }
        let at = self.cut.sample(to, policy, window, cx);
        self.now = Cut {
            part: at.value.clamp(0.0, 1.0),
            moves: unroll.moves,
        };
        let ended = matches!(at.status, MotionStatus::Idle | MotionStatus::Finished);
        (self.now, ended)
    }

    /// What was cut off when it was sampled last.
    pub(super) fn now(&self) -> Cut {
        self.now
    }
}

impl Cut {
    /// `panel` cut off by it, `above` told, once the panel is placed, whether
    /// it stands above its opener, its lower end then the opener's; `panel`
    /// itself where nothing is cut off.
    pub(super) fn laid(self, panel: AnyElement, above: impl Fn() -> bool + 'static) -> AnyElement {
        if self.part <= 0.0 {
            return panel;
        }
        Cutting {
            panel,
            cut: self,
            above: Box::new(above),
            hidden: px(0.0),
        }
        .into_any_element()
    }
}

/// A panel laid out whole, so its place, its width and what it covers are the
/// whole panel's, and painted as far as it is unrolled. Content that slides
/// answers the pointer where it is drawn.
struct Cutting {
    panel: AnyElement,
    cut: Cut,
    above: Box<dyn Fn() -> bool>,
    /// The height cut off, in whole device pixels.
    hidden: Pixels,
}

impl IntoElement for Cutting {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Cutting {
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
        (self.panel.request_layout(window, cx), ())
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
        let scale = window.scale_factor();
        let hidden = (f32::from(bounds.size.height) * self.cut.part * scale).round() / scale;
        self.hidden = px(hidden);
        if !self.cut.moves {
            self.panel.prepaint(window, cx);
            return;
        }
        let out = if (self.above)() { hidden } else { -hidden };
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            window.with_element_offset(point(px(0.0), px(out)), |window| {
                self.panel.prepaint(window, cx);
            });
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // The panel's shadow is cut off with it at the one end alone.
        let around = window.content_mask().bounds;
        let (mut top, mut bottom) = (around.top(), around.bottom());
        match ((self.above)(), self.cut.moves) {
            (false, true) => top = bounds.top(),
            (true, true) => bottom = bounds.bottom(),
            (false, false) => bottom = bounds.bottom() - self.hidden,
            (true, false) => top = bounds.top() + self.hidden,
        }
        let shown = Bounds::from_corners(
            point(around.left(), top),
            point(around.right(), bottom.max(top)),
        );
        window.with_content_mask(Some(ContentMask { bounds: shown }), |window| {
            self.panel.paint(window, cx);
        });
    }
}
