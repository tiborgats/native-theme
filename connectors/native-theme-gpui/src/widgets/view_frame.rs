//! The frame of a view of rows (`list.container`), which gpui-component's
//! `List` and `Tree` draw none of and whose line its `DataTable` draws in a
//! colour of its own.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::ScrollbarHandle;
use gpui_component::StyledExt as _;
use native_theme::{PartStated, PartStyle, ResolvedTheme, WidgetState};

use super::button::bands_inside;
use super::frame::{Fading, padding_inside};
use super::inert::keep_focus_out;
use super::{
    FrameParts, OwnTrigger, PartFrame, RingHomes, ThemeSource, focus_seen, focus_state,
    ring_corners, states_own_focus,
};
use crate::PILL_RADIUS;

const HOME: &str = "list.container";

/// The frame round a list, a table or a tree: `list.container`'s fill, its
/// line and its padding, the line hovered while the pointer is over the view
/// and focused while the view has the focus ([`ViewFrame::of_view`]), each
/// by the fades or the transition the theme states (kde-breeze's: kde-more.md
/// K162, K194). Where the theme states neither a focused line nor a focus
/// indicator for it, its global one (`focus_ring`) is drawn round the frame
/// for a focus that followed a key, so a view shows its focus under every
/// theme.
///
/// Its children, the view and its scroll bars, lie inside the line and the
/// padding, below one another. gpui-component's `DataTable` draws a line and
/// a focus ring of its own, which `DataTable::bordered` and
/// `FocusableExt::focus_ring` take away.
///
/// Where the frame's corners are so round that the view's own would lie over
/// its line (Adwaita's), GPUI Fast cuts the children by the line's inner
/// edge. Official GPUI clips to a rectangle alone, so there the children are
/// moved in until their corners touch that edge, the frame's fill round
/// them: a list's rows there do not run the frame's full inner width as
/// GTK's boxed list lays them, as a row scrolled to the frame's corner would
/// show past its curve (an engine limit; GPUI Fast lays them so).
///
/// Its `Styled` style refines the frame, after the widget's own. Without a
/// native theme, or where the theme states a frame gpui cannot draw
/// ([`PartFrame::new`]), it draws nothing round its children.
pub struct ViewFrame {
    id: ElementId,
    view: Option<FocusHandle>,
    focused: bool,
    disabled: bool,
    around: Option<Rc<dyn ScrollbarHandle>>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ViewFrame {
    /// A frame round no view yet.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            view: None,
            focused: false,
            disabled: false,
            around: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// The scroll area round the view, by its handle `area`: where the frame
    /// stops the wheel turned over a disabled view ([`ViewFrame::disabled`],
    /// under `list.interaction` `QtItemView`), the wheel scrolls `area`
    /// instead, as Qt's goes on to the scroll area round a disabled view
    /// (kde-more.md K776), by the step gpui's own scroll area takes for it
    /// (`ScrollDelta::pixel_delta` at the window's line height), down the
    /// area for a vertical wheel and across it for a horizontal one, kept
    /// between the area's start and its end. An area round `area` is not
    /// reached. Without it the area round a disabled view keeps its place
    /// (limits L238).
    #[must_use]
    pub fn wheel_to<H: ScrollbarHandle + Clone>(mut self, area: &H) -> Self {
        self.around = Some(Rc::new(area.clone()));
        self
    }

    /// The view inside takes the keyboard focus by `handle`: the frame is
    /// drawn focused while it, or a part of it, has the focus, and, where the
    /// theme states Qt's item view (`list.interaction` `QtItemView`), a press
    /// on the frame that nothing inside it answers gives it the focus, as
    /// Qt's frame is part of its view.
    #[must_use]
    pub fn of_view(mut self, handle: &FocusHandle) -> Self {
        self.view = Some(handle.clone());
        self
    }

    /// Whether the view has the keyboard focus, for one whose focus lies
    /// outside the handle given to [`ViewFrame::of_view`]: a list searched
    /// from a field beside it. By default that handle alone tells.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Whether the view is disabled: its frame is then asked `DISABLED`, and
    /// nothing in it takes a press. Where the theme states Qt's item view
    /// (`list.interaction` `QtItemView`) nothing in it takes the focus
    /// either, which goes on to the next Tab stop where the view gets it
    /// ([`ViewFrame::of_view`]); elsewhere the kit's view keeps its Tab stop.
    ///
    /// gpui-component's `List`, `Tree` and `DataTable` have no disabled
    /// state: the caller gives their rows, headers and scroll bars theirs
    /// ([`ListRow::view_disabled`](super::ListRow::view_disabled),
    /// [`TableParts::disabled`](super::TableParts::disabled),
    /// [`ScrollBars::disabled`](super::ScrollBars::disabled)). Where the
    /// theme states Qt's item view (`list.interaction` `QtItemView`), the
    /// frame stops the wheel turned over them, so they keep their place as a
    /// disabled Qt view does (kde-more.md K470); the scroll area round the
    /// view then moves only where it is given ([`ViewFrame::wheel_to`]), as
    /// Qt's does (K776): their scrolling is the kit's, which the connector
    /// can only stop (limits L238). Elsewhere the kit's view scrolls by the
    /// wheel, as it does enabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for ViewFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ViewFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// `list.container` of a list, a table or a tree alike.
fn container(r: &ResolvedTheme, state: WidgetState) -> PartStyle {
    r.list.container(state)
}

/// `element` with the corner radii top left, top right, bottom right, bottom
/// left.
fn rounded<E: Styled>(element: E, radii: [f32; 4]) -> E {
    let [top_left, top_right, bottom_right, bottom_left] = radii.map(px);
    element
        .rounded_tl(top_left)
        .rounded_tr(top_right)
        .rounded_br(bottom_right)
        .rounded_bl(bottom_left)
}

/// `content`, its children given, whose children get no press of any button:
/// a box over them, painted last and hiding nothing from the pointer, takes
/// every press in the bubble phase before them. The capture phase runs on,
/// so a popup open elsewhere still sees the press outside it and closes.
fn unpressed(content: Div) -> Div {
    content.relative().child(
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .on_any_mouse_down(|_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            }),
    )
}

/// `content`, its children not given yet, with a box laid before the
/// children it is given after it, so beneath them in paint and hit order,
/// that stops the wheel turned over it in the capture phase
/// of the wheel's dispatch, before the view's own scrolling takes it
/// (gpui-base's `ScrollableMask`, which gpui-component's table lays over its
/// rows, moves in that phase after it), so a disabled view keeps its place
/// as a disabled Qt view does (kde-more.md K470). The area round the view,
/// whose step gpui-base takes in that phase too, after its children, is
/// stopped with it, so it moves by the wheel only where it is given as
/// `around` ([`ViewFrame::wheel_to`], [`stepped`]), as Qt's scrolls
/// (K776, limits L238). The children over the box leave it in the hit
/// test, as their hitboxes do not block (`HitboxBehavior::Normal`).
fn wheel_stopped(content: Div, around: Option<Rc<dyn ScrollbarHandle>>) -> Div {
    content.child(
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                window.on_mouse_event(move |event: &gpui::ScrollEvent, phase, window, cx| {
                    if phase == gpui::DispatchPhase::Capture && hitbox.should_handle_scroll(window)
                    {
                        cx.stop_propagation();
                        let delta = event.delta.pixel_delta(window.line_height());
                        if around
                            .as_ref()
                            .is_some_and(|area| stepped(area.as_ref(), delta))
                        {
                            window.refresh();
                        }
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// Moves `area` by a wheel's `delta` as gpui's own scroll area does (gpui
/// `div.rs`, its `ScrollEvent` listener): a vertical delta down the area, a
/// horizontal one across it, a positive one towards the content's start,
/// the offset kept between the area's start and its end. Whether it moved.
fn stepped(area: &dyn ScrollbarHandle, delta: gpui::Point<Pixels>) -> bool {
    let offset = area.offset();
    let content = area.content_size();
    let view = area.viewport_bounds().size;
    let to = |at: Pixels, by: Pixels, content: Pixels, view: Pixels| {
        let end = (f32::from(content) - f32::from(view)).max(0.0);
        px((f32::from(at) + f32::from(by)).max(-end).min(0.0))
    };
    let moved = if delta.y != Pixels::ZERO {
        gpui::point(offset.x, to(offset.y, delta.y, content.height, view.height))
    } else {
        gpui::point(to(offset.x, delta.x, content.width, view.width), offset.y)
    };
    if moved == offset {
        return false;
    }
    area.set_offset(moved);
    true
}

/// Whether the theme states a line of its own for the focused frame.
fn states_focused_line(r: &ResolvedTheme, by_key: bool) -> bool {
    container(r, focus_state(by_key))
        .from_state
        .contains(PartStated::STROKE)
}

/// How far the corner of a view may lie over the inner edge of its frame's
/// line, in logical pixels, before it is kept off it: less than half a
/// pixel shows on no whole one, and Breeze's own square viewport lies 0.24
/// over.
const OVER: f32 = 0.5;

/// Where a view lies in its frame, top, right, bottom and left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Room {
    /// The frame's own corner radii, which its focus indicator follows, in
    /// the order of `cut`.
    corners: [f32; 4],
    pub(super) line: [f32; 4],
    /// From the line's inner edge to the view.
    pub(super) inside: [f32; 4],
    /// The radii of the line's inner edge, top left, top right, bottom right
    /// and bottom left, which the view is cut by; `None` where its corners
    /// stay off the line.
    pub(super) cut: Option<[f32; 4]>,
}

impl Room {
    /// In the frame `part` draws; `cuts` where the engine clips to round
    /// corners, else the view is moved in from them.
    pub(super) fn of(part: &PartStyle, cuts: bool) -> Self {
        let line = bands_inside(part, HOME).map(Option::unwrap_or_default);
        let full = padding_inside(part, [0.0; 4], HOME);
        let mut inside = full;
        for (inside, line) in inside.iter_mut().zip(line) {
            *inside -= line;
        }
        let radii = if part.stated.contains(PartStated::CORNERS) {
            ring_corners(&part.corners, HOME).unwrap_or_default()
        } else {
            [0.0; 4]
        };
        // A pill's radius is its box's, which is not known here.
        let radii = radii.map(|radius| if radius < PILL_RADIUS { radius } else { 0.0 });
        let [top, right, bottom, left] = line;
        let [to_top, to_right, to_bottom, to_left] = full;
        let [top_left, top_right, bottom_right, bottom_left] = radii;
        // Each corner's radius, its two lines and how far the view lies from
        // the frame's two edges; and how far past the line's inner edge its
        // corner reaches, so how far in it has to move.
        let corner = |radius: f32, lines: [f32; 2], view: [f32; 2]| {
            let edge = (radius - lines[0].max(lines[1])).max(0.0);
            let [x, y] = view.map(|at| radius - at);
            let over = x > 0.0 && y > 0.0 && x.hypot(y) - edge >= OVER;
            let by = x.max(y) - edge * std::f32::consts::FRAC_1_SQRT_2;
            (edge, over.then_some(by))
        };
        let corners = [
            corner(top_left, [top, left], [to_top, to_left]),
            corner(top_right, [top, right], [to_top, to_right]),
            corner(bottom_right, [bottom, right], [to_bottom, to_right]),
            corner(bottom_left, [bottom, left], [to_bottom, to_left]),
        ];
        let over = corners.iter().any(|(_, by)| by.is_some());
        if over && !cuts {
            let [top_left, top_right, bottom_right, bottom_left] =
                corners.map(|(_, by)| by.unwrap_or_default());
            let moved = [
                top_left.max(top_right),
                top_right.max(bottom_right),
                bottom_right.max(bottom_left),
                bottom_left.max(top_left),
            ];
            for (inside, moved) in inside.iter_mut().zip(moved) {
                *inside += moved;
            }
        }
        Self {
            corners: radii,
            line,
            inside,
            cut: (over && cuts).then(|| corners.map(|(edge, _)| edge)),
        }
    }
}

impl RenderOnce for ViewFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let disabled = self.disabled;
        let focused = !disabled
            && (self.focused
                || self
                    .view
                    .as_ref()
                    .is_some_and(|view| view.contains_focused(window, cx)));
        let seen = focus_seen((self.id.clone(), "focus-visible"), focused, window, cx);
        let state = match seen {
            _ if disabled => WidgetState::DISABLED,
            Some(by_key) => focus_state(by_key),
            None => WidgetState::NONE,
        };
        let framed = ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| {
            let part = |state| container(r, state);
            let parts = if disabled {
                FrameParts::inert(state, part)
            } else {
                FrameParts::pointed(state, part)
            };
            // The id, and so what the view keeps in it, holds while the view
            // is disabled.
            let frame = PartFrame::answering((self.id.clone(), "frame"), &parts, HOME).ok()?;
            let frame = match Fading::of(r, state, container) {
                fading if !disabled => frame.fading(fading),
                _ => frame,
            };
            let rest = container(r, WidgetState::NONE);
            let cuts = cfg!(feature = "gpui-fast");
            Some((frame, Room::of(&rest, cuts)))
        });
        let ring = seen.and_then(|by_key| {
            let theme = ThemeSource::of(cx)?;
            let ThemeSource::Next(r) = theme;
            (states_own_focus(r, by_key, container) || !states_focused_line(r, by_key))
                .then(|| theme.ring(by_key, OwnTrigger::KeyboardOnly, container, RingHomes::VIEW))
                .flatten()
        });
        let name = self.id.clone();
        // Qt's item view (`list.interaction` `QtItemView`): a disabled view
        // keeps its place under the wheel (K470) and hands the focus on to
        // the next Tab stop (the datums decision §11), and a press on the
        // frame gives the view the focus; elsewhere the kit's view scrolls,
        // keeps its Tab stop, and the frame takes no press of its own.
        let qt_view = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Ok(r.list.interaction)))
            .flatten()
            == Some(native_theme::ListInteraction::QtItemView);
        if let Some(view) = &self.view {
            keep_focus_out(view, disabled && qt_view, window, cx);
        }
        let stopped = disabled && qt_view;
        let around = self.around;
        let view = self.view.filter(|_| !disabled && qt_view);
        let Some((frame, room)) = framed else {
            return div()
                .flex()
                .flex_col()
                .when(stopped, |content| wheel_stopped(content, around))
                .children(self.children)
                .when(disabled, unpressed)
                .refine_style(&self.style)
                .into_any_element();
        };
        let [line_top, line_right, line_bottom, line_left] = room.line.map(px);
        let [top, right, bottom, left] = room.inside.map(px);
        let frame = rounded(frame, room.corners)
            .flex()
            .flex_col()
            .pt(line_top)
            .pr(line_right)
            .pb(line_bottom)
            .pl(line_left)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .when_some(view, |whole, view| {
                        whole.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            if !window.default_prevented() && !view.contains_focused(window, cx) {
                                window.focus(&view, cx);
                                window.prevent_default();
                            }
                        })
                    })
                    .debug_selector(move || format!("{name}-frame")),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_auto()
                    .min_h_0()
                    .w_full()
                    .pt(top)
                    .pr(right)
                    .pb(bottom)
                    .pl(left)
                    .when_some(room.cut, |content, radii| {
                        rounded(content.overflow_hidden(), radii)
                    })
                    .when(stopped, |content| wheel_stopped(content, around))
                    .children(self.children)
                    .when(disabled, unpressed),
            )
            .refine_style(&self.style);
        match ring {
            Some(ring) => ring.draw(frame, window).into_any_element(),
            None => frame.into_any_element(),
        }
    }
}
