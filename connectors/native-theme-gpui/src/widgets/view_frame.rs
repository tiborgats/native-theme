//! The frame of a view of rows (`list.container`), which gpui-component's
//! `List` and `Tree` draw none of and whose line its `DataTable` draws in a
//! colour of its own.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, FocusHandle, GlobalElementId, Hsla,
    InspectorElementId, InteractiveElement as _, IntoElement, LayoutId, MouseButton, ParentElement,
    Pixels, RenderOnce, StyleRefinement, Styled, Window, canvas, div, prelude::FluentBuilder as _,
    px,
};
use gpui_base::{ScrollbarAxis, ScrollbarHandle};
use gpui_component::StyledExt as _;
use native_theme::{PartStated, PartStyle, ResolvedTheme, WidgetState};

use super::button::bands_inside;
use super::dim::Dim;
use super::frame::{Fading, RoundClip, line_room, padding_inside, rounded};
use super::inert::keep_focus_out;
use super::interaction::Toolkit;
use super::part_rings::rows_show_focus;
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
/// theme; but where it states one for `list.row` and a `list.interaction`,
/// the view's current row shows the focus ([`ListRow`](super::ListRow),
/// [`TableMirror`](super::TableMirror)) and the frame has only a ring of its
/// own. Where the theme states `list.interaction` `QtItemView`,
/// Shift+F10 in the view opens no context menu, as gpui-component's `Tree`
/// and `DataTable` do, but goes on to the window (kde-more.md K1185, K1221).
///
/// Its children, the view and its scroll bars, lie inside the line and the
/// padding, below one another. gpui-component's `DataTable` draws a line and
/// a focus ring of its own, which `DataTable::bordered` and
/// `FocusableExt::focus_ring` take away.
///
/// Where the frame's corners are so round that the view's own would lie over
/// its line (Adwaita's), the children are cut by the line's inner edge, as
/// GTK's boxed list cuts its rows, which run the frame's full inner width:
/// GPUI Fast clips them to it. Official GPUI clips to rectangles alone, so
/// there a view of [`PartFrame`]s alone ([`ViewFrame::rows_cut`]) has each
/// of them whose fill reaches a round corner (a row's hover and selection)
/// paint that fill cut by the edge, a row scrolled half past the corner
/// too, the frame's curve and line staying as drawn. Any other view, whose
/// own square fills (a `DataTable`'s ground, a `Tree`'s rows) nothing can
/// cut there, runs the full inner width where the caller states what lies
/// round the frame ([`ViewFrame::ground`]): the frame draws its round
/// corners again after the view, past the curve in that ground and its line
/// over it. Without a ground it is moved in until its corners touch that
/// edge, the frame's fill round it.
///
/// Its `Styled` style refines the frame, after the widget's own. Without a
/// native theme, or where the theme states a frame gpui cannot draw
/// ([`PartFrame::new`]), it draws nothing round its children.
pub struct ViewFrame {
    id: ElementId,
    view: Option<FocusHandle>,
    focused: bool,
    disabled: bool,
    rows_cut: bool,
    ground: Option<Hsla>,
    around: Option<Around>,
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
            rows_cut: false,
            ground: None,
            around: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// The view's every fill that can reach a round corner of the frame is
    /// a fill alone the connector paints cut: a [`PartFrame`]'s with no line
    /// and no shadow, or a [`ListRow`](super::ListRow)'s stripe or ground
    /// (a list of `ListRow`s, its scroll bars
    /// [`ScrollBars`](super::ScrollBars)): on official GPUI the view then
    /// runs the frame's full inner width too, those fills cut by the line's
    /// inner edge, where it is otherwise moved in from round corners. A
    /// part's look with a line or a shadow is not cut. It is for a frame
    /// whose ground is not known: told its ground ([`ViewFrame::ground`]),
    /// the frame lays any view so. On GPUI Fast, which cuts any view so, it
    /// changes nothing.
    #[must_use]
    pub fn rows_cut(mut self) -> Self {
        self.rows_cut = true;
        self
    }

    /// What lies round the frame, `ground` (the window's background where
    /// the frame stands on it): on official GPUI any view, a `DataTable` or
    /// a `Tree` with square fills of its own too, then runs the frame's full
    /// inner width, and after the view, under the frame's focus ring, the
    /// frame's round corners are drawn again over it, past the curve in
    /// `ground` and the line over the frame's fill over `ground`, so nothing
    /// shows past the line's inner edge whoever painted it. That is done
    /// where every look of the frame is one look on quarter circles without
    /// a shadow, its line of one colour or none; a frame of another look,
    /// and one told no ground, moves such a view in from its round corners
    /// instead. The theme cannot know what stands behind a frame (a card, a
    /// sidebar), so an application passes its ground here to have its views
    /// at the full width. On GPUI Fast, which cuts any view to that edge, it
    /// changes nothing.
    #[must_use]
    pub fn ground(mut self, ground: impl Into<Hsla>) -> Self {
        self.ground = Some(ground.into());
        self
    }

    /// The scroll area round the view, by its handle `area`, the directions
    /// its overflow scrolls in `axis`, and whether it keeps the wheel to
    /// them (`restricted`: gpui's `restrict_scroll_to_axis`, which
    /// gpui-base's `lock_scroll_axis` sets): where the frame stops the wheel
    /// turned over a disabled view ([`ViewFrame::disabled`], under
    /// `list.interaction` `QtItemView`), the wheel scrolls `area` instead, as
    /// Qt's goes on to the scroll area round a disabled view (kde-more.md
    /// K776), as gpui's own scroll area takes the wheel: by
    /// `ScrollDelta::pixel_delta` at the window's line height, on an axis
    /// the area scrolls; where it scrolls on one axis alone and is not
    /// `restricted`, a wheel turned only along the other moves it along its
    /// own; a wheel turned along both moves it along the one turned farther
    /// (down the area on a tie); kept between the area's start and its end.
    /// A touchpad gesture's lock to the axis it started on, which a
    /// `restricted` area takes, is not followed: each event moves it by its
    /// own delta. An area round `area` is not reached. Without it the area
    /// round a disabled view keeps its place (limits L238).
    #[must_use]
    pub fn wheel_to<H: ScrollbarHandle + Clone>(
        mut self,
        area: &H,
        axis: ScrollbarAxis,
        restricted: bool,
    ) -> Self {
        self.around = Some(Around {
            area: Rc::new(area.clone()),
            axis,
            restricted,
        });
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

    /// Whether the view is disabled: its frame is then asked `DISABLED`,
    /// dimmed by `colors.disabled_opacity` where the theme states it no
    /// disabled look, and nothing in it takes a press. Where the theme states Qt's item view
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
fn wheel_stopped(content: Div, around: Option<Around>) -> Div {
    content.child(
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                window.on_mouse_event(move |event: &gpui::ScrollEvent, phase, window, cx| {
                    if phase == gpui::DispatchPhase::Capture && hitbox.should_handle_scroll(window)
                    {
                        cx.stop_propagation();
                        let delta = event.delta.pixel_delta(window.line_height());
                        if around.as_ref().is_some_and(|around| stepped(around, delta)) {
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

/// `child`, a frame's content laid at the line's inner edge, painted with
/// that edge, its box rounded by `radii` (top left, top right, bottom
/// right, bottom left), as the rounded box the parts inside cut their fills
/// by ([`RoundClip`]): official GPUI's content masks are rectangles, so a
/// row's square fill would show past the frame's curve. Laid out as the
/// child alone.
struct RoundClipped {
    child: AnyElement,
    radii: [f32; 4],
}

impl Element for RoundClipped {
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
    ) -> (LayoutId, Self::RequestLayoutState) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut Self::RequestLayoutState,
        (): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let clip = RoundClip {
            bounds,
            radii: self.radii,
        };
        RoundClip::within(clip, cx, |cx| self.child.paint(window, cx));
    }
}

/// The scroll area round a view ([`ViewFrame::wheel_to`]).
#[derive(Clone)]
struct Around {
    area: Rc<dyn ScrollbarHandle>,
    axis: ScrollbarAxis,
    restricted: bool,
}

/// The step a wheel's `delta` moves `around`'s area by, across and down, as
/// gpui's own scroll area takes it (gpui 0.3.0 `div.rs`, its `ScrollEvent`
/// listener, without `allow_concurrent_scroll`): on an axis the area
/// scrolls, the delta along it, or where that is 0 the other one's, if the
/// area scrolls on this axis alone and is not restricted; where both are
/// left, the larger alone, the vertical one on a tie.
fn wheel_step(around: &Around, delta: gpui::Point<Pixels>) -> gpui::Point<Pixels> {
    let across = matches!(around.axis, ScrollbarAxis::Horizontal | ScrollbarAxis::Both);
    let down = matches!(around.axis, ScrollbarAxis::Vertical | ScrollbarAxis::Both);
    let on = |scrolls: bool, own: Pixels, other: Pixels, other_scrolls: bool| {
        if !scrolls {
            Pixels::ZERO
        } else if own != Pixels::ZERO {
            own
        } else if !around.restricted && !other_scrolls {
            other
        } else {
            Pixels::ZERO
        }
    };
    let mut x = on(across, delta.x, delta.y, down);
    let mut y = on(down, delta.y, delta.x, across);
    if x != Pixels::ZERO && y != Pixels::ZERO {
        if x.abs() > y.abs() {
            y = Pixels::ZERO;
        } else {
            x = Pixels::ZERO;
        }
    }
    gpui::point(x, y)
}

/// Moves `around`'s area by a wheel's `delta` as gpui's own scroll area
/// does ([`wheel_step`]), a positive step towards the content's start, the
/// offset kept between the area's start and its end. Whether it moved.
fn stepped(around: &Around, delta: gpui::Point<Pixels>) -> bool {
    let area = around.area.as_ref();
    let offset = area.offset();
    let content = area.content_size();
    let view = area.viewport_bounds().size;
    let to = |at: Pixels, by: Pixels, content: Pixels, view: Pixels| {
        let end = (f32::from(content) - f32::from(view)).max(0.0);
        px((f32::from(at) + f32::from(by)).max(-end).min(0.0))
    };
    let step = wheel_step(around, delta);
    let moved = gpui::point(
        to(offset.x, step.x, content.width, view.width),
        to(offset.y, step.y, content.height, view.height),
    );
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
    /// In the frame `part` draws; `cuts` where the view is cut by round
    /// corners, else it is moved in from them.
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
                FrameParts::inert(state, Toolkit::list(r) == Some(Toolkit::Qt), |s| {
                    Dim::of(r).part(s, part)
                })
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
            let over = self
                .ground
                .filter(|_| !cfg!(feature = "gpui-fast") && frame.corners_drawable());
            let cuts = cfg!(feature = "gpui-fast") || self.rows_cut || over.is_some();
            let room = Room::of(&rest, cuts);
            let (frame, corners) = match over {
                Some(ground) if room.cut.is_some() => {
                    let (frame, corners) = frame.corners_over(ground);
                    (frame, Some(corners))
                }
                _ => (frame, None),
            };
            Some((frame, room, corners))
        });
        let ring = seen.and_then(|by_key| {
            let theme = ThemeSource::of(cx)?;
            let ThemeSource::Next(r) = theme;
            let shown = states_focused_line(r, by_key) || rows_show_focus(r, by_key);
            (states_own_focus(r, by_key, container) || !shown)
                .then(|| theme.ring(by_key, OwnTrigger::KeyboardOnly, container, RingHomes::VIEW))
                .flatten()
        });
        let ring = super::ring_fade::RingFade::of((self.id.clone(), "focus-ring"), window, cx)
            .drawn(ring, window, cx);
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
        if qt_view {
            super::keys::claim(cx);
        }
        let stopped = disabled && qt_view;
        let around = self.around;
        let view = self.view.filter(|_| !disabled && qt_view);
        let Some((frame, room, corners)) = framed else {
            return div()
                .flex()
                .flex_col()
                .when(qt_view, |content| {
                    content.key_context(super::keys::ITEM_VIEW)
                })
                .when(stopped, |content| wheel_stopped(content, around))
                .children(self.children)
                .when(disabled, unpressed)
                .refine_style(&self.style)
                .into_any_element();
        };
        let scale = window.scale_factor();
        let [line_top, line_right, line_bottom, line_left] =
            room.line.map(|width| px(line_room(width, scale)));
        let [top, right, bottom, left] = room.inside.map(px);
        let content = div()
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
            .when(qt_view, |content| {
                content.key_context(super::keys::ITEM_VIEW)
            })
            .when(stopped, |content| wheel_stopped(content, around))
            .children(self.children)
            .when(disabled, unpressed);
        // GPUI Fast clips the content to the line's inner edge; official
        // GPUI's content masks are rectangles, so there the parts inside a
        // view of parts alone cut their own fills by that edge
        // ([`RoundClipped`]), and with a ground stated the frame draws its
        // corners again over the view ([`PartFrame::corners_over`]).
        let content = match room.cut {
            Some(radii) if cfg!(feature = "gpui-fast") => {
                rounded(content.overflow_hidden(), radii).into_any_element()
            }
            Some(radii) if self.rows_cut => RoundClipped {
                child: content.into_any_element(),
                radii,
            }
            .into_any_element(),
            Some(_) | None => content.into_any_element(),
        };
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
            .child(content)
            .children(corners)
            .refine_style(&self.style);
        match ring {
            Some(ring) => ring.draw(frame, window).into_any_element(),
            None => frame.into_any_element(),
        }
    }
}
