//! A splitter's line as the theme states it (0.8.3 spec, the gpui part, G5):
//! [`splitter_handle`] paints `splitter.handle` at its state,
//! `splitter.divider_width` wide, inside the band gpui-base lays out for a
//! resize handle, which keeps the hit area, the cursor and the drag, and is
//! widened to `splitter.grab_width` by a strip of its own.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Styled as _, div, px,
};
use gpui_base::{
    HandleEdge, ResizablePanelGroup, ResizeHandleContext, ResizeHandleRenderer, ResizeHandleState,
};
use native_theme::{PartStated, PartStyle, ResolvedTheme, WidgetState};

use super::{FrameLook, FrameParts, PartFrame, ThemeSource, finite, length};
use crate::{Mapped, Unmapped};

mod grab;
use grab::Grab;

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
/// `resizable.handle`, or `active_handle` while held). Over the line's middle
/// it draws `splitter.grip` at the same state, `min_size` across the split
/// and along it, in its own corners and possibly wider than the line; none
/// where the theme states no fill for it.
///
/// The line lies in the handle's box ([`HANDLE_SIZE`]) and grows past it,
/// for a handle across a boundary back over the panel before it, for a
/// handle inside its container's edge ([`HandleEdge`]) inward.
///
/// The pointer takes hold of the handle in gpui-base's band, and where the
/// theme states a wider `splitter.grab_width` in that strip, centred on the
/// box; inside a container's edge in the strip's inner half.
///
/// Without an installed theme, or where the theme states the handle in a
/// form gpui cannot draw or a width that is not finite, it draws
/// gpui-component's handle (`resize_handle_appearance`).
pub fn splitter_handle() -> ResizeHandleRenderer {
    Rc::new(|handle, window, cx| {
        let wider = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Ok(grab::wider(r))))
            .flatten();
        let grab = wider.map(|width| Grab::of(width, window, cx));
        // Beside gpui-base's band the strip alone knows of the pointer.
        let beside = grab.as_ref().is_some_and(|grab| grab.is_hovered(cx));
        let state = match handle.state() {
            ResizeHandleState::Idle if beside => ResizeHandleState::Hovered,
            state => state,
        };
        let line = ThemeSource::of(cx).and_then(|t| t.look(|r| Line::of(r, state)));
        match line {
            Some(line) => Some(line.element(handle, grab, cx)),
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

/// The width of the band gpui-base lets the pointer take a group's handle
/// in: its `HANDLE_SIZE` with its `HANDLE_PADDING` on each side, both
/// `pub(crate)` upstream (`resizable/resize_handle.rs`, `straddle_extent`).
const GRAB_BAND: f32 = 9.0;

/// What the theme `r` states of a splitter that is not drawn as stated:
/// `splitter.grab_width`, at least `splitter.divider_width` wide, where it is
/// less than gpui-base's own band of 9, which a handle keeps, as gpui-base
/// makes it and hands a renderer its drawing alone; else `splitter.grip`
/// where it states a fill in a form gpui cannot draw, or no size for it: the
/// handle then has none.
#[must_use]
pub fn splitter_unmapped(r: &ResolvedTheme) -> Option<Unmapped> {
    let grab = grab::stated(r)
        .filter(|width| *width != GRAB_BAND && grab::wider(r).is_none())
        .map(|_| Unmapped("splitter.grab_width"));
    grab.or_else(|| {
        [FrameLook::Rest, FrameLook::Hovered, FrameLook::Pressed]
            .into_iter()
            .find_map(|look| Grip::of(r, look).err())
    })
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
    grip: Option<Grip>,
}

/// The mark in the middle of a handle in one state, `splitter.grip`: its
/// frame and its size across the split and along it.
struct Grip {
    frame: PartFrame,
    size: [Pixels; 2],
}

impl Grip {
    /// The grip `r` states for a handle that shows `look`; `None` where it
    /// states no fill for it.
    fn of(r: &ResolvedTheme, look: FrameLook) -> Mapped<Option<Self>> {
        const HOME: &str = "splitter.grip";
        let parts = FrameParts::of(WidgetState::NONE, |at| r.splitter.grip(at));
        let told = shown(&parts, look);
        if !told.stated.contains(PartStated::FILL) {
            return Ok(None);
        }
        let [Some(across), Some(along)] = told.min_size.map(|side| side.and_then(length)) else {
            return Err(Unmapped(HOME));
        };
        Ok(Some(Self {
            frame: PartFrame::told("splitter-grip", &parts, look, HOME)?,
            size: [across, along],
        }))
    }

    /// The grip over the middle of its parent, the line of a handle that
    /// moves `horizontal`ly, past whose sides it may reach.
    fn element(self, horizontal: bool) -> AnyElement {
        let [across, along] = self.size;
        let (width, height) = if horizontal {
            (across, along)
        } else {
            (along, across)
        };
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .debug_selector(|| "native-splitter-grip".into())
                    .flex_none()
                    .w(width)
                    .h(height)
                    .child(self.frame.size_full()),
            )
            .into_any_element()
    }
}

/// The part of `parts` a frame showing `look` draws.
fn shown(parts: &FrameParts, look: FrameLook) -> &PartStyle {
    match look {
        FrameLook::Rest => &parts.rest,
        FrameLook::Hovered => &parts.hovered,
        FrameLook::Pressed => &parts.pressed,
    }
}

impl Line {
    /// The line `r` states for a handle in `state`.
    fn of(r: &ResolvedTheme, state: ResizeHandleState) -> Mapped<Self> {
        let s = &r.splitter;
        let width = finite(length(s.divider_width), "splitter.divider_width")?;
        let parts = FrameParts::of(WidgetState::NONE, |at| s.handle(at));
        let look = look_of(state);
        let filled = shown(&parts, look).stated.contains(PartStated::FILL);
        Ok(Self {
            frame: PartFrame::told("splitter-line", &parts, look, "splitter.handle")?,
            width,
            filled,
            // One that cannot be drawn is left out ([`splitter_unmapped`]).
            grip: Grip::of(r, look).ok().flatten(),
        })
    }

    /// The handle's element: its box, with the line in it and `grab` over it.
    fn element(self, handle: &ResizeHandleContext, grab: Option<Grab>, cx: &App) -> AnyElement {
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
        let grip = self.grip.map(|grip| grip.element(horizontal));
        let line = self.frame.absolute().child(tag).children(grip);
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
        boxed
            .child(line)
            .children(grab.map(|grab| grab.element(handle)))
            .into_any_element()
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
