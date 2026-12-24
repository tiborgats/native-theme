//! What the date field opens: a popup in `menu.panel`'s frame, appearing and
//! leaving as a menu does; and what draws a panel on its way out.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, GlobalElementId, InspectorElementId,
    InteractiveElement as _, IntoElement as _, KeyDownEvent, LayoutId, ParentElement as _, Pixels,
    Point, Styled as _, Window, deferred, div, px,
};
use gpui_base::{Align, Placement, Positioner};
use gpui_component::ThemeStyled as _;
use native_theme::{PartStyle, PopupPlacement, ResolvedTheme, WidgetState};

use super::frame::{Fade, Motion, padding_inside};
use super::{PartFrame, ThemeSource};
use crate::Mapped;

/// What is on its way out, painted in full and heard by nobody: laid out
/// behind a mask that lets nothing through, so that no pointer is on any part
/// of it, and a move, a press or the wheel goes to what lies under it.
pub(super) struct Inert(pub(super) AnyElement);

impl Element for Inert {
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
        (self.0.request_layout(window, cx), ())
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
        window.with_content_mask(Some(ContentMask::default()), |window| {
            self.0.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.paint(window, cx);
    }
}

/// A popup the connector places, laid out as its child is and moved so that
/// its device origin is where KDE's Qt puts a popup on X11, where the theme
/// states that placement (`layout.popup_placement`
/// `PopupPlacement::GlobalRounded`, K558; [`global_rounded_shift`]); in
/// place elsewhere, and under Wayland, whose compositor tells the client
/// neither its window's logical place nor its device one (K559).
pub(super) struct QtPlaced(pub(super) AnyElement);

impl Element for QtPlaced {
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
        (self.0.request_layout(window, cx), ())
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
        let rounded = on_x11(cx)
            && ThemeSource::of(cx)
                .and_then(|t| t.look(|r| Ok(r.layout.popup_placement)))
                .flatten()
                == Some(PopupPlacement::GlobalRounded);
        let shift = rounded
            .then(|| {
                global_rounded_shift(bounds.origin, window.bounds().origin, window.scale_factor())
            })
            .flatten();
        match shift {
            Some(shift) => window.with_element_offset(shift, |window| {
                self.0.prepaint(window, cx);
            }),
            None => {
                self.0.prepaint(window, cx);
            }
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.paint(window, cx);
    }
}

#[cfg(test)]
thread_local! {
    /// Whether a test has [`QtPlaced`] take its window for X11's, which
    /// gpui's test platform does not name.
    static X11_IN_TEST: Cell<bool> = const { Cell::new(false) };
}

/// Has [`QtPlaced`] on this thread take its window for X11's, or not.
#[cfg(test)]
pub(super) fn take_x11_in_test(on: bool) {
    X11_IN_TEST.with(|x11| x11.set(on));
}

/// Whether gpui's compositor is X11 (`App::compositor_name`).
fn on_x11(cx: &App) -> bool {
    #[cfg(test)]
    if X11_IN_TEST.with(Cell::get) {
        return true;
    }
    cx.compositor_name() == "X11"
}

/// How far a popup laid at `place` in its window, whose logical origin on
/// the screen is `window`, moves at `scale` to stand where KDE's Qt puts it
/// on X11 (K558, `PopupPlacement::GlobalRounded`): Qt holds the window's
/// logical place as its device place `W` over the scale rounded, `w =
/// floor(W / s + 0.5)`, the popup's global place `g` as `w` plus its offset
/// `o` in the window, and lays it at `floor(s × g + 0.5)`, that is
/// `floor(s × g + 0.5) − W` in the window, on each axis; gpui lays it at
/// `W` plus `s × place` rounded half toward zero, a device pixel off where
/// the two differ (at 1.25 with `W` 127 and `o` 10: Qt's 140, gpui's 139).
/// `W` is `window` times the scale, a whole number as gpui got it from the
/// window's device place, rounded back to it. Qt's offsets are whole
/// pixels; a `place` that is not is taken as it is. `None` at a scale that
/// is not positive and finite.
pub(super) fn global_rounded_shift(
    place: Point<Pixels>,
    window: Point<Pixels>,
    scale: f32,
) -> Option<Point<Pixels>> {
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    let s = f64::from(scale);
    let axis = |place: Pixels, window: Pixels| {
        let device = (f64::from(f32::from(window)) * s).round();
        let w = (device / s + 0.5).floor();
        let o = f64::from(f32::from(place));
        let at = (s * (w + o) + 0.5).floor() - device;
        let shift = at / s - o;
        shift.is_finite().then_some(px(shift as f32))
    };
    Some(gpui::point(
        axis(place.x, window.x)?,
        axis(place.y, window.y)?,
    ))
}

/// What closing a popup does.
pub(super) type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// A popup in `menu.panel`'s frame, or in a box of its own, under a control,
/// at its leading edge, or over it where the window has no room below; in
/// gpui-component's popover's where the theme states no panel that can be
/// drawn.
pub(super) struct Popup {
    pub(super) id: ElementId,
    /// Open, or leaving (or gone).
    pub(super) open: bool,
    pub(super) under: Bounds<Pixels>,
    /// Run by a press outside it and by Escape.
    pub(super) close: Close,
    /// A box of its own in place of `menu.panel`, which appears and leaves
    /// at once: its fill, corners and padding, the padding counted from the
    /// box's edge.
    pub(super) own: Option<PartStyle>,
    /// Where the panel's outer top left corner is set as it is prepainted,
    /// before its content.
    pub(super) left: Option<PanelOrigin>,
}

/// A panel's outer top left corner, in the window ([`Popup::left`]).
pub(super) type PanelOrigin = Rc<Cell<Option<gpui::Point<Pixels>>>>;

/// `menu.panel`, or the popup's own box, and how it appears and leaves.
struct PanelLook {
    part: PartStyle,
    home: &'static str,
    enter: Option<Motion>,
    leave: Option<Motion>,
}

impl PanelLook {
    fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let part = r.menu.panel(WidgetState::NONE);
        PartFrame::new(&part, "menu.panel")?;
        Ok(Self {
            enter: Motion::drawn(part.transition),
            leave: Motion::drawn(r.menu.exit_transition),
            part,
            home: "menu.panel",
        })
    }
}

impl Popup {
    /// The popup over everything in the window with `content` in it; `None`
    /// once it is gone.
    pub(super) fn drawn(
        self,
        content: impl FnOnce(&mut Window, &mut App) -> AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let look = match self.own {
            Some(part) => Some(PanelLook {
                part,
                home: "calendar.year_popup",
                enter: None,
                leave: None,
            }),
            None => ThemeSource::of(cx).and_then(|t| t.look(PanelLook::of)),
        };
        let motion = look
            .as_ref()
            .and_then(|l| if self.open { l.enter } else { l.leave });
        let name = (self.id.clone(), "shown");
        let share = Fade::kept(name, !self.open, Motion::policy(motion), window, cx)?;
        let content = content(window, cx);
        let frame = look
            .as_ref()
            .and_then(|l| Some((PartFrame::new(&l.part, l.home).ok()?, l)));
        let panel = match frame {
            Some((frame, l)) => {
                let [top, right, bottom, left] = padding_inside(&l.part, [0.0; 4], l.home).map(px);
                frame
                    .shown_by(share)
                    .flex()
                    .flex_col()
                    .pt(top)
                    .pr(right)
                    .pb(bottom)
                    .pl(left)
                    .child(content)
                    .into_any_element()
            }
            None => div().popover_style(cx).child(content).into_any_element(),
        };
        let name = self.id.clone();
        let left = self.left.map(|left| {
            gpui::canvas(
                move |bounds, _, _| left.set(Some(bounds.origin)),
                |_, (), _, _| {},
            )
            .absolute()
            .size_full()
        });
        let surface = div()
            .id(self.id)
            .debug_selector(move || format!("{name}"))
            .children(left);
        let surface = if self.open {
            let (outside, escape) = (self.close.clone(), self.close);
            surface
                .occlude()
                .child(panel)
                .on_mouse_down_out(move |_, window, cx| outside(window, cx))
                .key_context(super::keys::POPUP)
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let name = event.keystroke.key.as_str();
                    if name == "escape" {
                        cx.stop_propagation();
                        escape(window, cx);
                    } else if super::keys::stays(name, window)
                        && !event.keystroke.modifiers.modified()
                    {
                        cx.stop_propagation();
                    }
                })
        } else {
            surface.child(Inert(panel))
        };
        let positioner = Positioner::side(self.under)
            .placement(Placement::Bottom)
            .align(Align::Start);
        let layer = deferred(positioner.child(QtPlaced(surface.into_any_element())))
            .with_priority(gpui_base::POPUP_PRIORITY);
        #[cfg(feature = "gpui-fast")]
        let layer = if gpui_base::popups_beyond_window(cx) {
            layer.beyond_window()
        } else {
            layer
        };
        Some(layer.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px};

    use super::global_rounded_shift;

    /// K558: a popup `o` px into a window at device `W` lands, in the
    /// window, at `floor(s × (floor(W / s + 0.5) + o) + 0.5) − W`: at 0.75,
    /// `W` 76, `o` 10, at 83 − 76 (the doc's example of
    /// `PopupPlacement::GlobalRounded`); at 1.25, `W` 127, `o` 10, at 140 −
    /// 127, where gpui's `W` plus 12.5 rounded half toward zero is 139; at a
    /// scale of 1 in place; at no scale, no answer.
    #[test]
    fn a_popup_moves_to_qts_rounded_global_place() {
        for (scale, device, place, at) in [
            (0.75_f32, 76.0_f32, 10.0_f32, 7.0_f32),
            (1.25, 127.0, 10.0, 13.0),
            (1.0, 40.0, 10.0, 10.0),
        ] {
            let window = px(device / scale);
            let Some(shift) =
                global_rounded_shift(point(px(place), px(place)), point(window, window), scale)
            else {
                panic!("{scale}: no shift");
            };
            for moved in [shift.x, shift.y] {
                let device_at = (place + f32::from(moved)) * scale;
                assert!(
                    (device_at - at).abs() < 1e-3,
                    "{scale}: at {device_at}, not {at}"
                );
            }
        }
        assert_eq!(
            global_rounded_shift(point(px(1.0), px(1.0)), point(px(0.0), px(0.0)), 0.0),
            None
        );
    }
}
