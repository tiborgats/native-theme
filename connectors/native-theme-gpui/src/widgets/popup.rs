//! What the date field opens: a popup in `menu.panel`'s frame, appearing and
//! leaving as a menu does; and what draws a panel on its way out.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, GlobalElementId, InspectorElementId,
    InteractiveElement as _, IntoElement as _, KeyDownEvent, LayoutId, ParentElement as _, Pixels,
    Styled as _, Window, deferred, div, px,
};
use gpui_base::{Align, Placement, Positioner};
use gpui_component::ThemeStyled as _;
use native_theme::{PartStyle, ResolvedTheme, WidgetState};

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
        let layer = deferred(positioner.child(surface)).with_priority(gpui_base::POPUP_PRIORITY);
        #[cfg(feature = "gpui-fast")]
        let layer = if gpui_base::popups_beyond_window(cx) {
            layer.beyond_window()
        } else {
            layer
        };
        Some(layer.into_any_element())
    }
}
