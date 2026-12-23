//! A splitter's line as the theme states it (0.8.3 spec, the gpui part, G5):
//! [`splitter_handle`] paints `splitter.handle` at its state,
//! `splitter.divider_width` wide, inside the band gpui-base lays out for a
//! resize handle, which keeps the hit area, the cursor and the drag.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Styled as _, div, px,
};
use gpui_base::{
    HandleEdge, ResizablePanelGroup, ResizeHandleContext, ResizeHandleRenderer, ResizeHandleState,
};
use native_theme::{PartStated, ResolvedTheme, WidgetState};

use super::{FrameLook, FrameParts, PartFrame, ThemeSource, finite, length};
use crate::Mapped;

/// The extent of the box a resize handle gives its renderer's element
/// across the boundary: gpui-base's `HANDLE_SIZE`, `pub(crate)` upstream
/// (`resizable/resize_handle.rs`). gpui-base lays the band out absolutely,
/// so this box takes no room of either panel; a line wider than it reaches
/// over the panel before the boundary ([`splitter_reserve`]).
pub const HANDLE_SIZE: Pixels = px(1.);

/// The renderer that draws a splitter's line as the installed theme states
/// it, for `ResizablePanelGroup::with_handle_appearance` and
/// `ResizeHandle::with_appearance`: `splitter.handle` at rest, under the
/// pointer (`HOVER`) and from a press until the drag ends (`PRESSED`), as
/// gpui-base tells the handle's state, its colours mixed over the look's
/// `transition`; `splitter.divider_width` thick. A fill the theme leaves
/// unstated is gpui-base's own colour for the handle (`handle_color`:
/// `resizable.handle`, or `active_handle` while held).
///
/// The line lies in the handle's box ([`HANDLE_SIZE`]) and grows past it,
/// for a handle across a boundary back over the panel before it, for a
/// handle inside its container's edge ([`HandleEdge`]) inward.
///
/// Without an installed theme, or where the theme states the handle in a
/// form gpui cannot draw or a width that is not finite, it draws
/// gpui-component's handle (`resize_handle_appearance`).
pub fn splitter_handle() -> ResizeHandleRenderer {
    Rc::new(|handle, window, cx| {
        let line = ThemeSource::of(cx).and_then(|t| t.look(|r| Line::of(r, handle.state())));
        match line {
            Some(line) => Some(line.element(handle, cx)),
            None => (gpui_component::resizable::resize_handle_appearance())(handle, window, cx),
        }
    })
}

/// The room the panel before a splitter keeps clear for its line, where the
/// theme `r` states it wider than the handle's own box: `splitter
/// .divider_width` less [`HANDLE_SIZE`]; `None` where it is no wider, or
/// not finite.
pub fn splitter_reserve(r: &ResolvedTheme) -> Option<Pixels> {
    let width = r.splitter.divider_width;
    let beyond = width - f32::from(HANDLE_SIZE);
    (width.is_finite() && beyond > 0.0).then(|| px(beyond))
}

/// gpui-base's horizontal group of resizable panels, its handles drawn by
/// [`splitter_handle`].
pub fn h_resizable(id: impl Into<ElementId>) -> ResizablePanelGroup {
    gpui_base::h_resizable(id).with_handle_appearance(splitter_handle())
}

/// gpui-base's vertical group of resizable panels, its handles drawn by
/// [`splitter_handle`].
pub fn v_resizable(id: impl Into<ElementId>) -> ResizablePanelGroup {
    gpui_base::v_resizable(id).with_handle_appearance(splitter_handle())
}

/// The line of a handle in one state: its frame, its width, and whether
/// the theme states its fill.
struct Line {
    frame: PartFrame,
    width: Pixels,
    filled: bool,
}

impl Line {
    /// The line `r` states for a handle in `state`.
    fn of(r: &ResolvedTheme, state: ResizeHandleState) -> Mapped<Self> {
        let s = &r.splitter;
        let width = finite(length(s.divider_width), "splitter.divider_width")?;
        let parts = FrameParts::of(WidgetState::NONE, |at| s.handle(at));
        let look = look_of(state);
        let told = match look {
            FrameLook::Rest => &parts.rest,
            FrameLook::Hovered => &parts.hovered,
            FrameLook::Pressed => &parts.pressed,
        };
        let filled = told.stated.contains(PartStated::FILL);
        Ok(Self {
            frame: PartFrame::told("splitter-line", &parts, look, "splitter.handle")?,
            width,
            filled,
        })
    }

    /// The handle's element: its box, with the line in it.
    fn element(self, handle: &ResizeHandleContext, cx: &App) -> AnyElement {
        let fallback = (!self.filled).then(|| base_colour(cx, handle.is_active()));
        let horizontal = handle.axis() == Axis::Horizontal;
        let leading = handle.edge() == Some(HandleEdge::Leading);
        let tag = div()
            .size_full()
            .debug_selector(|| "native-splitter-line".into());
        let tag = match fallback {
            Some(colour) => tag.bg(colour),
            None => tag,
        };
        let line = self.frame.absolute().child(tag);
        let line = if horizontal {
            let line = line.top_0().bottom_0().w(self.width);
            if leading {
                line.left_0()
            } else {
                line.right_0()
            }
        } else {
            let line = line.left_0().right_0().h(self.width);
            if leading {
                line.top_0()
            } else {
                line.bottom_0()
            }
        };
        let boxed = div().flex_none().relative();
        let boxed = if horizontal {
            boxed.h_full().w(HANDLE_SIZE)
        } else {
            boxed.w_full().h(HANDLE_SIZE)
        };
        boxed.child(line).into_any_element()
    }
}

/// The look a frame shows for a handle in `state`: pressed from the press
/// through the drag.
fn look_of(state: ResizeHandleState) -> FrameLook {
    match state {
        ResizeHandleState::Idle => FrameLook::Rest,
        ResizeHandleState::Hovered => FrameLook::Hovered,
        ResizeHandleState::Pressed | ResizeHandleState::Dragging => FrameLook::Pressed,
    }
}

/// gpui-base's colour for a handle, `active` while it is held: its
/// `resizable` fields, the theme's border and ring tokens where unset
/// (`resizable/resize_handle.rs`, `handle_color`, `pub(crate)` upstream).
fn base_colour(cx: &App, active: bool) -> Hsla {
    let base = gpui_base::Theme::global(cx);
    if active {
        base.resizable
            .active_handle
            .unwrap_or(base.tokens.colors.ring)
    } else {
        base.resizable.handle.unwrap_or(base.tokens.colors.border)
    }
}
