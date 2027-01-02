//! A scroll bar as the theme states it (0.8.3 spec, the gpui part, G6):
//! [`ScrollBar`] draws `scrollbar.track` and `scrollbar.thumb` over
//! gpui-base's public [`ScrollbarHandle`]; [`ScrollBars`] places one or two
//! round a content, beside it where the theme's bar does not float and over
//! it where it does; [`scroll_area`] is any area of an application, a `div`
//! that tracks a [`ScrollHandle`], in [`ScrollBars`] and in gpui-base's
//! [`ScrollBounce`].

use std::cell::Cell;
use std::panic::Location;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, AvailableSpace, Axis, Bounds, CursorStyle, DispatchPhase, Element, ElementId,
    Fill, FocusHandle, GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId,
    InteractiveElement as _, IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Point, Position, RenderOnce,
    ScrollEvent, ScrollHandle, Size, StatefulInteractiveElement as _, Style, StyleRefinement,
    Styled, Window, div, point, px, relative, size,
};
use gpui_base::{
    LayoutDirection, ScrollBounce, Scrollbar as BaseScrollbar, ScrollbarAxis, ScrollbarHandle,
    ScrollbarMode, ScrollbarPlacement, StyledExt as _,
};
use native_theme::{Edges, Orientation, PartStated, ResolvedTheme, StyleQuery, WidgetState};

use super::dim::Dim;
use super::frame::{Fading, Motion, or_filled, or_rounded, theme_shown};
use super::lengths::plus;
use super::{
    FrameLook, FrameParts, Part, PartBounds, PartFrame, ThemeSource, WheelChain, finite, length,
};
use crate::toolkit::base_layer::{UPSTREAM_THUMB_WIDTH, UPSTREAM_TRACK_WIDTH};
use crate::{Mapped, fill_of};

mod across;
mod reveal;
use reveal::{Place, Reveal, Watched};

mod edge_fade;
use across::{Glide, Width};

/// The debug selector of a vertical bar's track.
const VERTICAL_TRACK: &str = "native-scroll-bar-vertical-track";
/// The debug selector of a vertical bar's handle.
const VERTICAL_THUMB: &str = "native-scroll-bar-vertical-thumb";
/// The debug selector of a horizontal bar's track.
const HORIZONTAL_TRACK: &str = "native-scroll-bar-horizontal-track";
/// The debug selector of a horizontal bar's handle.
const HORIZONTAL_THUMB: &str = "native-scroll-bar-horizontal-thumb";
/// The debug selector of the square where two bars beside a content meet.
const CORNER: &str = "native-scroll-bar-corner";

/// A scroll bar drawn as the installed theme states it, over a handle the
/// caller keeps (base's [`ScrollbarHandle`]: gpui's `ScrollHandle`,
/// `UniformListScrollHandle`, `ListState`, base's
/// `VirtualListScrollHandle`).
///
/// The track is `scrollbar.track` with the bar's orientation in the query,
/// its line on the side the theme states (Breeze's on the inner edge, which
/// the theme resolved right to left puts on the track's right). The handle
/// is `scrollbar.thumb` at its full share of the track: the track's length
/// times the view over the content, at least `min_thumb_length`, with no
/// inset taken off its ends but where the theme states no corners of it:
/// it is then gpui-base's, `layout.corner_radius` round and as far from the
/// track's ends as from its side at the view's edge. It is asked `UNFOCUSED_VIEW` unless the view
/// has the focus ([`ScrollBar::focused`], [`ScrollBar::of_view`]),
/// `HOVER_WITHIN` while the pointer is on the bar, `HOVER` too while the
/// pointer is on it, and `PRESSED` from a press until the button is up,
/// wherever the pointer is, as gpui-base's dragged handle keeps its active
/// look; where the theme states `scrollbar.interaction` `QScrollBar`,
/// `HOVER` with it, as Breeze's held handle keeps its hover (K206, K922).
/// It goes from look to look by the fades the theme states for it
/// (`PartStyle::stated_fades`), else over the look's `transition`. Each is
/// as thick as its part's least size across the bar states, gpui-base's own
/// widths where it states none; the handle stands as far from the view's
/// edge as its `margin` on that side states, in the middle of the track where
/// it states none. Where a width or that distance differs by state (GNOME's
/// floating bar widens under the pointer), it goes from one to the other over
/// the part's `transition`, at once where the theme states none or the
/// application asks for less motion. A floating track goes from look to look
/// over its `transition` too. The track is asked
/// `HOVER` and `HOVER_WITHIN` while the pointer is on the bar, and
/// `HOVER_WITHIN` and `PRESSED` while the handle is held, wherever the
/// pointer is; one laid out by its parent keeps its box's width. Where the
/// theme states `scrollbar.track_painted_width` narrower than the track, the
/// track's fill and line are painted that wide in its middle; the handle and
/// the pointer keep the whole. Where it states the track's `margin` at the
/// ends of the bar (the top and the bottom one, a horizontal bar's left and
/// right one), the track is painted from that far inside one end to that far
/// inside the other, and the handle runs between them; the pointer keeps the
/// whole. The track's `padding` there is room inside the track the handle
/// does not enter, and the handle's own `margin` there is a part of its length,
/// its least one too, that is not drawn: a press in it is on the handle.
///
/// A press on the handle holds it, in a floating bar one beside it too, at
/// any place across the bar and, where the handle stands at an end of the
/// track, in the track's margin there, but for a track with a `padding` at
/// that end, whose room parts the two; a press on the track moves the handle's
/// middle to the press, as gpui-base's bar does, and then holds it, as Qt's
/// does (kde-more.md K345, K923: the handle jumps under the pointer), where
/// gpui-base's lets it stand; a handle as long as its track, which has
/// nowhere to go, scrolls nothing. Where the theme states
/// `scrollbar.interaction` `QScrollBar`, a press on the bar gives its view
/// the focus (K212), and a press of any button reaches nothing under the
/// bar; elsewhere, as gpui-base's, it focuses nothing and the bar takes the
/// left button alone. The wheel over the bar
/// scrolls its content. The bar shows as its [`ScrollbarMode`] says,
/// gpui-base's theme's where the caller gives none, and fades in and out
/// over gpui-base's scroll bar motion, or, where the theme states what shows
/// it or one of them, over `scrollbar.reveal_transition` and
/// `scrollbar.hide_transition`, one unstated at once; shown while it goes it
/// turns round from where it stands. Where the caller gives none and the
/// theme states `scrollbar.reveal`, a scroll shows a bar that hides, and so does
/// the pointer as it moves over the bar's own strip (`ScrollOrBar`) or
/// anywhere in the view (`ScrollOrPointer`); each starts the wait again after
/// which it hides, `timings.scrollbar_auto_hide_ms`, and a bar held or under
/// the pointer stays; once its wait is over, it hides as the pointer leaves it.
///
/// It lies over its handle's viewport, at its right edge (the left right
/// to left, unless [`ScrollBar::placement`] says) or its bottom, or fills the box its parent lays out for it
/// ([`ScrollBar::viewport_from_layout`]). It shows nothing while the
/// handle has nothing to scroll. Without an installed theme, or where the
/// theme states the bar in a form gpui cannot draw, it is gpui-base's own
/// [`gpui_base::Scrollbar`].
pub struct ScrollBar {
    id: ElementId,
    handle: Rc<dyn ScrollbarHandle>,
    base: BaseScrollbar,
    axis: Axis,
    focused: bool,
    disabled: bool,
    view: Option<FocusHandle>,
    mode: Option<ScrollbarMode>,
    from_layout: bool,
    placement: Option<ScrollbarPlacement>,
    end: Pixels,
    observer: Option<PartBounds>,
}

impl ScrollBar {
    /// A vertical bar over `handle`.
    #[track_caller]
    pub fn vertical<H: ScrollbarHandle + Clone>(handle: &H) -> Self {
        Self::new(handle, Axis::Vertical)
    }

    /// A horizontal bar over `handle`.
    #[track_caller]
    pub fn horizontal<H: ScrollbarHandle + Clone>(handle: &H) -> Self {
        Self::new(handle, Axis::Horizontal)
    }

    #[track_caller]
    fn new<H: ScrollbarHandle + Clone>(handle: &H, axis: Axis) -> Self {
        let id = ElementId::CodeLocation(*Location::caller());
        let base = match axis {
            Axis::Vertical => BaseScrollbar::vertical(handle),
            Axis::Horizontal => BaseScrollbar::horizontal(handle),
        };
        Self {
            base: base.id(id.clone()),
            id,
            handle: Rc::new(handle.clone()),
            axis,
            focused: false,
            disabled: false,
            view: None,
            mode: None,
            from_layout: false,
            placement: None,
            end: Pixels::ZERO,
            observer: None,
        }
    }

    /// The bar's element id, where the place it is built at does not tell
    /// two bars apart.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self.base = self.base.id(self.id.clone());
        self
    }

    /// Whether the view the bar scrolls has the keyboard focus: the handle
    /// is asked `UNFOCUSED_VIEW` where it has not. By default it has not.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Whether the view the bar scrolls is disabled: the track and the
    /// handle are asked `DISABLED`, each dimmed by `colors.disabled_opacity`
    /// where the theme states it no disabled look, the handle under the
    /// pointer lighter still as an enabled one is only where the theme
    /// states `scrollbar.interaction` (kde-breeze), and the bar takes no
    /// press and no wheel.
    /// gpui-base's own bar has no such state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The bar of the view that takes the keyboard focus by `handle` (a
    /// list's, a table's): the view has the focus where it or a part of it
    /// has, and a press on the bar gives it the focus, as Qt gives a
    /// pressed scroll bar's view (kde-more.md K212). An area
    /// that takes no focus has none to give.
    #[must_use]
    pub fn of_view(mut self, handle: &FocusHandle) -> Self {
        self.view = Some(handle.clone());
        self
    }

    /// When the bar shows; gpui-base's theme's mode where none is given.
    #[must_use]
    pub fn mode(mut self, mode: ScrollbarMode) -> Self {
        self.mode = Some(mode);
        self.base = self.base.mode(mode);
        self
    }

    /// The bar fills the box its parent lays out for it, its track,
    /// instead of lying over its handle's viewport (gpui-base's name).
    #[must_use]
    pub fn viewport_from_layout(mut self) -> Self {
        self.from_layout = true;
        self.base = self.base.viewport_from_layout();
        self
    }

    /// The side the vertical bar stands at, in either direction (gpui-base's
    /// name); by default the right, the left right to left. An editor's bar
    /// stands where the editor keeps its text clear of it: give it the
    /// context's own (`gpui_base::input::EditorScrollbarContext::placement`).
    /// The horizontal bar stays at the bottom.
    #[must_use]
    pub fn placement(mut self, placement: ScrollbarPlacement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Lying over the viewport, the bar ends `end` before the viewport's
    /// far edge, where the other bar stands.
    fn ending(mut self, end: Pixels) -> Self {
        self.end = end;
        self
    }

    /// Whether its handle has something to scroll, as the last frame laid
    /// it out.
    fn scrolls(&self) -> bool {
        extent(self.handle.as_ref(), self.axis) > Pixels::ZERO
    }
}

into_element!(ScrollBar);

impl RenderOnce for ScrollBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focused = match &self.view {
            Some(view) => self.focused || view.contains_focused(window, cx),
            None => self.focused,
        };
        let qt = ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
            r.scrollbar.interaction == Some(native_theme::ScrollbarInteraction::QScrollBar)
        });
        let floats =
            ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| r.scrollbar.overlay_mode);
        let reveal = ThemeSource::of(cx)
            .and_then(|ThemeSource::Next(r)| Reveal::of(r))
            .filter(|_| self.mode.is_none());
        let rtl = match self.placement {
            Some(placement) => placement.is_left(),
            None => LayoutDirection::global(cx).is_rtl(),
        };
        let bar = Bar {
            id: self.id,
            handle: self.handle,
            axis: self.axis,
            focused,
            disabled: self.disabled,
            view: self.view,
            mode: self.mode,
            from_layout: self.from_layout,
            end: self.end,
            observer: self.observer,
            qt,
            floats,
            rtl,
            reveal,
            ways: ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| reveal::comes_and_goes(r)),
        };
        let drawn = ThemeSource::of(cx).and_then(|t| t.look(|r| bar.drawn(r)));
        match drawn {
            Some(()) => bar.into_any_element(),
            None => {
                let placement = match rtl {
                    true => ScrollbarPlacement::BottomLeft,
                    false => ScrollbarPlacement::BottomRight,
                };
                self.base.placement(placement).into_any_element()
            }
        }
    }
}

/// The widths of a bar of one orientation and its handle's least length.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Metrics {
    groove: Pixels,
    thumb: Pixels,
    least: Pixels,
    /// The width the groove's fill and line are painted in, in the middle
    /// of its own, where the theme states one (`scrollbar.track_painted_width`).
    painted: Option<Pixels>,
    /// How far inside the bar's start and its end the groove begins and
    /// ends, its `margin` there, none where unstated.
    ends: [Pixels; 2],
    /// The room inside the groove's start and its end the handle does not
    /// enter, the groove's `padding` there, none where unstated.
    room: [Pixels; 2],
    /// The handle's own room at its start and its end, its `margin` there,
    /// which belongs to its length and is not drawn, none where unstated.
    undrawn: [Pixels; 2],
    /// Whether the handle keeps as far from the groove's ends as from its
    /// side at the view's edge, gpui-base's (`scrollbar.rs`,
    /// `ThumbGeometry`), where the theme states no corners of it and no
    /// margin at that end.
    inset: bool,
}

/// What is left of `region` along `axis` without `ends` at its start and its
/// end.
fn within(region: Bounds<Pixels>, axis: Axis, [start, end]: [Pixels; 2]) -> Bounds<Pixels> {
    let whole = along(region.size, axis);
    let start = start.min(whole);
    let long = px((less(whole, start) - f32::from(end)).max(0.));
    match axis {
        Axis::Vertical => Bounds::new(
            point(region.left(), plus(region.top(), start)),
            size(region.size.width, long),
        ),
        Axis::Horizontal => Bounds::new(
            point(plus(region.left(), start), region.top()),
            size(long, region.size.height),
        ),
    }
}

/// The lengths `edges` holds at the start and the end of a bar along `axis`,
/// none at one whose side, of `sides` (top, right, bottom, left), is not
/// `stated`.
fn at_ends(
    axis: Axis,
    stated: PartStated,
    sides: [PartStated; 4],
    edges: Edges,
    home: &'static str,
) -> Mapped<[Pixels; 2]> {
    let [top, right, bottom, left] = sides;
    let end = |side: PartStated, room: f32| {
        if stated.contains(side) {
            finite(length(room), home)
        } else {
            Ok(Pixels::ZERO)
        }
    };
    Ok(match axis {
        Axis::Vertical => [end(top, edges.top)?, end(bottom, edges.bottom)?],
        Axis::Horizontal => [end(left, edges.left)?, end(right, edges.right)?],
    })
}

impl Metrics {
    /// What `r` states for a bar along `axis`: the track's and the handle's
    /// least size across it, gpui-base's own where unstated.
    fn of(r: &ResolvedTheme, axis: Axis) -> Mapped<Self> {
        let s = &r.scrollbar;
        let across = |[width, height]: [Option<f32>; 2]| match axis {
            Axis::Vertical => width,
            Axis::Horizontal => height,
        };
        let track = s.track(query(WidgetState::NONE, axis));
        let groove = across(track.min_size);
        let handle = s.thumb(query(WidgetState::NONE, axis));
        let thumb = across(handle.min_size);
        let margins = [
            PartStated::MARGIN_TOP,
            PartStated::MARGIN_RIGHT,
            PartStated::MARGIN_BOTTOM,
            PartStated::MARGIN_LEFT,
        ];
        let paddings = [
            PartStated::PADDING_TOP,
            PartStated::PADDING_RIGHT,
            PartStated::PADDING_BOTTOM,
            PartStated::PADDING_LEFT,
        ];
        Ok(Self {
            ends: at_ends(
                axis,
                track.stated,
                margins,
                track.margin,
                "scrollbar.track.margin",
            )?,
            room: at_ends(
                axis,
                track.stated,
                paddings,
                track.padding,
                "scrollbar.track.padding",
            )?,
            undrawn: at_ends(
                axis,
                handle.stated,
                margins,
                handle.margin,
                "scrollbar.thumb.margin",
            )?,
            inset: !handle.stated.contains(PartStated::CORNERS),
            groove: finite(
                length(groove.unwrap_or(UPSTREAM_TRACK_WIDTH)),
                "scrollbar.track.min_size",
            )?,
            thumb: finite(
                length(thumb.unwrap_or(UPSTREAM_THUMB_WIDTH)),
                "scrollbar.thumb.min_size",
            )?,
            least: finite(length(s.min_thumb_length), "scrollbar.min_thumb_length")?,
            painted: s
                .track_painted_width
                .map(|width| finite(length(width), "scrollbar.track_painted_width"))
                .transpose()?,
        })
    }
}

/// The query of a bar's part along `axis` in `state`.
fn query(state: WidgetState, axis: Axis) -> StyleQuery {
    StyleQuery::new(state).orientation(match axis {
        Axis::Vertical => Orientation::Vertical,
        Axis::Horizontal => Orientation::Horizontal,
    })
}

/// The handle's start from the track's start and its length, on a track
/// `track` long, for a view `view` long of a content `content` long,
/// scrolled `scrolled` from its start: its full share of the track, at
/// least `least`, at most the track; it travels the rest of the track as
/// the content scrolls from its start to its end.
pub(crate) fn handle_span(
    track: Pixels,
    view: Pixels,
    content: Pixels,
    scrolled: Pixels,
    least: Pixels,
) -> (Pixels, Pixels) {
    let [track, view, content, scrolled, least] =
        [track, view, content, scrolled, least].map(f32::from);
    let share = if content > 0. {
        track * (view / content).min(1.)
    } else {
        track
    };
    let length = share.max(least).min(track).max(0.);
    let extent = content - view;
    let travel = track - length;
    let start = if extent > 0. && travel > 0. {
        travel * (scrolled / extent).clamp(0., 1.)
    } else {
        0.
    };
    (px(start), px(length))
}

/// How far a content scrolls whose handle starts `start` from its track's
/// start, on a track `track` long with a handle `length` long, the content
/// `extent` longer than its view; `None` where the handle fills its track and
/// its place tells nothing.
fn scrolled_at(start: Pixels, track: Pixels, length: Pixels, extent: Pixels) -> Option<Pixels> {
    let [start, track, length, extent] = [start, track, length, extent].map(f32::from);
    let travel = track - length;
    (travel > 0.).then(|| px(extent * (start / travel).clamp(0., 1.)))
}

/// How far from its track's end, in logical pixels, `f32`'s rounding may
/// leave a handle that stands there.
const ROUNDING: f32 = 1e-3;

/// How far `handle`'s content is longer than its view along `axis`.
fn extent(handle: &dyn ScrollbarHandle, axis: Axis) -> Pixels {
    px(less(
        along(handle.content_size(), axis),
        along(handle.viewport_bounds().size, axis),
    )
    .max(0.))
}

/// `a` less `b`, in pixels' numbers.
fn less(a: Pixels, b: Pixels) -> f32 {
    f32::from(a) - f32::from(b)
}

/// `size`'s extent along `axis`.
fn along(size: Size<Pixels>, axis: Axis) -> Pixels {
    match axis {
        Axis::Vertical => size.height,
        Axis::Horizontal => size.width,
    }
}

/// `point`'s coordinate along `axis`.
fn at(point: Point<Pixels>, axis: Axis) -> Pixels {
    match axis {
        Axis::Vertical => point.y,
        Axis::Horizontal => point.x,
    }
}

/// `offset` scrolled `scrolled` from its start along `axis`.
fn scrolled_to(mut offset: Point<Pixels>, axis: Axis, scrolled: Pixels) -> Point<Pixels> {
    let back = px(-f32::from(scrolled));
    match axis {
        Axis::Vertical => offset.y = back,
        Axis::Horizontal => offset.x = back,
    }
    offset
}

/// The bar a theme draws.
struct Bar {
    id: ElementId,
    handle: Rc<dyn ScrollbarHandle>,
    axis: Axis,
    focused: bool,
    disabled: bool,
    view: Option<FocusHandle>,
    mode: Option<ScrollbarMode>,
    from_layout: bool,
    end: Pixels,
    /// What the groove's and the handle's bounds are handed to.
    observer: Option<PartBounds>,
    /// Whether the theme states `scrollbar.interaction` `QScrollBar`.
    qt: bool,
    /// Whether the theme's bar floats over the content
    /// (`scrollbar.overlay_mode`).
    floats: bool,
    /// Whether the vertical bar stands at the left ([`ScrollBar::placement`]).
    rtl: bool,
    /// What shows it, where the theme states that and the caller no mode.
    reveal: Option<Reveal>,
    /// How it comes and goes, where the theme states that.
    ways: Option<[Option<Motion>; 2]>,
}

/// What a bar keeps from one frame to the next.
#[derive(Clone, Copy, Debug, Default)]
struct Memory {
    /// The pointer is on the bar.
    on_bar: bool,
    /// The pointer is on the handle.
    on_thumb: bool,
    /// Where the handle is held, from its start, from a press until the
    /// button is up.
    grab: Option<Pixels>,
    /// How far the content was scrolled when the bar was last drawn.
    last: Option<Pixels>,
    /// When the content last scrolled, or the pointer last moved where the
    /// theme says it shows the bar.
    revealed_at: Option<Instant>,
    /// Whether the bar shows, and its fade.
    shown: Shown,
    /// A redraw is asked for when the bar is to hide.
    timer: bool,
    /// The track's width, the handle's and its distance from the view's edge.
    across: [Glide; 3],
    /// The theme these were last drawn under ([`theme_shown`]).
    theme: Option<(u64, bool)>,
}

impl Memory {
    /// Whether the bar at `now` waits to hide, `idle` after what last showed
    /// it.
    fn waits(&self, now: Instant, idle: Duration) -> bool {
        self.revealed_at
            .is_some_and(|at| now.saturating_duration_since(at) < idle)
    }
}

/// Whether a bar shows, and its fade in or out from `from`, begun `at`.
#[derive(Clone, Copy, Debug, Default)]
struct Shown {
    visible: bool,
    from: f32,
    at: Option<Instant>,
}

impl Shown {
    /// The bar's opacity at `now`, fading in and out over `ways`, in and out,
    /// one that is `None` at once; whether it is still fading.
    fn opacity(self, now: Instant, ways: [Option<Motion>; 2]) -> (f32, bool) {
        let [enter, exit] = ways;
        let (target, way) = if self.visible {
            (1., enter)
        } else {
            (0., exit)
        };
        let Some((at, way)) = self.at.zip(way) else {
            return (target, false);
        };
        let passed = way.passed(now.saturating_duration_since(at));
        if passed >= 1. {
            return (target, false);
        }
        let opacity = self.from + (target - self.from) * way.curve(passed);
        (opacity.clamp(0., 1.), true)
    }

    /// `self` asked to show or hide at `now`, its fade starting from where
    /// it stands.
    fn set(self, visible: bool, now: Instant, ways: [Option<Motion>; 2]) -> Self {
        if visible == self.visible {
            return self;
        }
        let (from, _) = self.opacity(now, ways);
        Self {
            visible,
            from,
            at: Some(now),
        }
    }
}

/// A bar laid out for one frame.
pub struct Laid {
    hitbox: Hitbox,
    /// Where the pointer shows the bar, where the theme states it does.
    watched: Option<Watched>,
    memory: Rc<Cell<Memory>>,
    visible: bool,
    track: Option<AnyElement>,
    thumb: Option<AnyElement>,
    /// What the handle runs in, its start from there and its length.
    run: Bounds<Pixels>,
    start: Pixels,
    length: Pixels,
    /// Whether the handle reaches the track's start at its first place, and
    /// the track's end at its last.
    reaches: [bool; 2],
    /// Where the pointer is on the handle: as it is drawn, and in its own
    /// margin at its ends.
    thumb_bounds: Bounds<Pixels>,
}

impl Bar {
    /// Where the bar stands: its own bounds where its parent lays it out,
    /// else at the edge of its handle's viewport.
    fn region(&self, bounds: Bounds<Pixels>, groove: Pixels, rtl: bool) -> Bounds<Pixels> {
        if self.from_layout {
            return bounds;
        }
        let view = self.handle.viewport_bounds();
        match self.axis {
            Axis::Vertical => Bounds::new(
                point(
                    if rtl {
                        view.left()
                    } else {
                        px(less(view.right(), groove))
                    },
                    view.top(),
                ),
                size(groove, px(less(view.size.height, self.end).max(0.))),
            ),
            Axis::Horizontal => Bounds::new(
                point(
                    if rtl {
                        px(f32::from(view.left()) + f32::from(self.end))
                    } else {
                        view.left()
                    },
                    px(less(view.bottom(), groove)),
                ),
                size(px(less(view.size.width, self.end).max(0.)), groove),
            ),
        }
    }

    /// Whether `r` maps this bar in every state the pointer gives it: else
    /// gpui-base's bar is drawn, never one that takes presses and draws
    /// nothing.
    fn drawn(&self, r: &ResolvedTheme) -> Mapped<()> {
        Metrics::of(r, self.axis)?;
        let on_bar = Memory {
            on_bar: true,
            ..Memory::default()
        };
        let on_thumb = Memory {
            on_thumb: true,
            ..on_bar
        };
        let held = Memory {
            grab: Some(Pixels::ZERO),
            ..on_thumb
        };
        for memory in [Memory::default(), on_bar, on_thumb, held] {
            self.parts(r, memory)?;
            self.across(r, memory)?;
        }
        Ok(())
    }

    /// The states the track and the handle are asked in for a pointer
    /// `memory` tells of: the track's, the handle's without the pointer on
    /// it or a press, and which of these it is drawn in.
    fn asked(&self, memory: Memory) -> (WidgetState, WidgetState, FrameLook) {
        let mut view = if self.focused {
            WidgetState::NONE
        } else {
            WidgetState::UNFOCUSED_VIEW
        };
        if self.disabled {
            view |= WidgetState::DISABLED;
        }
        // A disabled bar answers the pointer only as `QScrollBar`'s does.
        let memory = if self.disabled && !self.qt {
            Memory {
                on_bar: false,
                on_thumb: false,
                ..memory
            }
        } else {
            memory
        };
        let rest = if memory.on_bar || memory.grab.is_some() {
            view | WidgetState::HOVER_WITHIN
        } else {
            view
        };
        let mut track = rest;
        if memory.on_bar {
            track |= WidgetState::HOVER;
        }
        if memory.grab.is_some() {
            track |= WidgetState::PRESSED;
        }
        let look = if memory.grab.is_some() {
            FrameLook::Pressed
        } else if memory.on_thumb {
            FrameLook::Hovered
        } else {
            FrameLook::Rest
        };
        (track, rest, look)
    }

    /// The widths `r` states for the track and the handle, and the handle's
    /// distance from the view's edge where it states one
    /// ([`Width::from_edge`]), for a pointer `memory` tells of.
    fn across(&self, r: &ResolvedTheme, memory: Memory) -> Mapped<([Width; 2], Option<Width>)> {
        let (track, rest, look) = self.asked(memory);
        let thumb = match look {
            FrameLook::Pressed if self.qt => rest | WidgetState::HOVER | WidgetState::PRESSED,
            FrameLook::Pressed => rest | WidgetState::PRESSED,
            FrameLook::Hovered => rest | WidgetState::HOVER,
            FrameLook::Rest => rest,
        };
        Ok((
            Width::of(r, self.axis, track, thumb)?,
            Width::from_edge(r, self.axis, thumb, self.rtl)?,
        ))
    }

    /// The track and the handle `r` states for this bar, for a pointer
    /// `memory` tells of.
    fn parts(&self, r: &ResolvedTheme, memory: Memory) -> Mapped<(PartFrame, PartFrame)> {
        let s = &r.scrollbar;
        let (on_track, rest, look) = self.asked(memory);
        let axis = self.axis;
        let dim = Dim::of(r);
        let track = dim.part(on_track, |state| s.track(query(state, axis)));
        let track = if self.floats {
            // One look, the one asked: the frame goes from the last frame's
            // to it over its `transition`.
            let looks = FrameParts {
                rest: track.clone(),
                hovered: track.clone(),
                pressed: track,
            };
            PartFrame::told(
                "native-scroll-bar-track",
                &looks,
                FrameLook::Rest,
                "scrollbar.track",
            )?
        } else {
            PartFrame::new(&track, "scrollbar.track")?
        };
        // Where the theme states neither, gpui-component's own colour and the
        // corners gpui-base's handle takes of the theme.
        let (fill, radius) = (crate::mapping::thumb_at_rest(r)?, r.layout.corner_radius);
        let or_own = move |part| or_rounded(or_filled(part, fill), radius);
        let part = |state| dim.part(state, |state| or_own(s.thumb(query(state, axis))));
        // Under `QScrollBar` a held handle keeps its hover wherever the
        // pointer is (K206, K922); gpui-base draws a dragged handle in its
        // active style alone, the pressed one.
        let thumbs = if self.disabled {
            FrameParts::inert(rest, self.qt, part)
        } else if self.qt {
            FrameParts::pointed(rest, part)
        } else {
            FrameParts::of(rest, part)
        };
        let thumb = PartFrame::told("native-scroll-bar-thumb", &thumbs, look, "scrollbar.thumb")?;
        let fading = Fading::of(r, rest, move |r, state| {
            dim.part(state, |state| or_own(r.scrollbar.thumb(query(state, axis))))
        })
        .map(|fading| fading.handle(s.idle_line_weight));
        Ok((track, thumb.fading(fading)))
    }
}

impl Element for Bar {
    type RequestLayoutState = ();
    type PrepaintState = Option<Laid>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        let mut style = Style::default();
        if !self.from_layout {
            style.position = Position::Absolute;
        }
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let id = id?;
        let source = ThemeSource::of(cx)?;
        let mut metrics = source.look(|r| Metrics::of(r, self.axis))?;
        let memory = window.with_element_state(id, |memory: Option<Rc<Cell<Memory>>>, _| {
            let memory = memory.unwrap_or_default();
            (memory.clone(), memory)
        });
        let axis = self.axis;
        let rtl = self.rtl;
        let handle = self.handle.as_ref();
        let extent = extent(handle, axis);
        let mut bar = memory.get();
        if extent <= Pixels::ZERO {
            if bar.grab.is_some() {
                handle.end_drag();
            }
            memory.set(Memory::default());
            return None;
        }
        // Disabled, or clipped away whole, as in a menu closed and on its way
        // out (`popup::Inert`), the bar is no longer held.
        if (self.disabled || window.content_mask().bounds.is_empty()) && bar.grab.take().is_some() {
            handle.end_drag();
        }
        let now = Instant::now();
        let scrolled = px(-f32::from(at(handle.offset(), axis)));
        if bar.last.is_some_and(|last| last != scrolled) {
            bar.revealed_at = Some(now);
        }
        bar.last = Some(scrolled);

        let base = gpui_base::Theme::global(cx);
        let mode = self.mode.unwrap_or(base.scrollbar.mode());
        let motion = base.scrollbar.motion();
        // The theme's own ways run as it was resolved (W-99: Windows' bar
        // fades with the system's animations off), gpui-base's as gpui says.
        let ways = match self.ways {
            _ if mode == ScrollbarMode::Always => [None; 2],
            Some(ways) if crate::stated_motion_runs(cx) => ways,
            None if !cx.reduce_motion() => [motion.enter(), motion.exit()].map(Motion::even),
            _ => [None; 2],
        };
        let reveal = self.reveal.filter(|reveal| reveal.mode == mode);
        let idle = reveal
            .and_then(|reveal| reveal.wait)
            .unwrap_or(motion.idle());
        let recent = bar.waits(now, idle);
        let held = bar.grab.is_some();
        let (showing, _) = bar.shown.opacity(now, ways);
        let hover = match reveal {
            Some(reveal) => reveal.place != Place::None,
            None => mode == ScrollbarMode::Hover,
        };
        let visible = mode == ScrollbarMode::Always
            || held
            || recent
            || (bar.on_bar && (hover || showing > 0.));
        bar.shown = bar.shown.set(visible, now, ways);
        let (opacity, fading) = bar.shown.opacity(now, ways);
        if fading {
            window.request_animation_frame();
        }
        // One that does not show keeps its width at rest, and the content
        // under its wide one the pointer.
        let hidden = !visible && opacity <= 0.;
        let pointer = if hidden {
            Memory {
                on_bar: false,
                on_thumb: false,
                ..bar
            }
        } else {
            bar
        };
        let (mut asked, mut edge) = source.look(|r| self.across(r, pointer))?;
        if hidden || cx.reduce_motion() {
            asked = asked.map(Width::at_once);
            edge = edge.map(Width::at_once);
        }
        // A new theme is drawn at once, its widths not gone to.
        let theme = theme_shown(cx);
        if bar.theme != theme {
            bar.across = [Glide::default(); 3];
            bar.theme = theme;
        }
        let ([groove, thumb], [grooves, thumbs, edges]) = (asked, &mut bar.across);
        let (groove, groove_moves) = grooves.sample(groove, now);
        let (thumb, thumb_moves) = thumbs.sample(thumb, now);
        let edge = edge.map(|edge| edges.sample(edge, now));
        if edge.is_none() {
            *edges = Glide::default();
        }
        (metrics.groove, metrics.thumb) = (groove, thumb);
        if groove_moves || thumb_moves || edge.is_some_and(|(_, moves)| moves) {
            window.request_animation_frame();
        }
        let region = self.region(bounds, metrics.groove, rtl);
        if recent
            && !held
            && !bar.timer
            && mode != ScrollbarMode::Always
            && let Some(at) = bar.revealed_at
        {
            bar.timer = true;
            let wait = idle.saturating_sub(now.saturating_duration_since(at));
            let view = window.current_view();
            let memory = memory.clone();
            window
                .spawn(cx, async move |cx| {
                    cx.background_executor().timer(wait).await;
                    let mut bar = memory.get();
                    bar.timer = false;
                    memory.set(bar);
                    cx.update(|_, cx| cx.notify(view)).ok();
                })
                .detach();
        }

        // The pointer keeps the whole region.
        let whole = region;
        let region = within(whole, axis, metrics.ends);
        let run = within(region, axis, metrics.room);
        let track_len = along(run.size, axis);
        let view_len = along(handle.viewport_bounds().size, axis);
        let content_len = along(handle.content_size(), axis);
        let (start, length) =
            handle_span(track_len, view_len, content_len, scrolled, metrics.least);
        let thickness = match axis {
            Axis::Vertical => region.size.width,
            Axis::Horizontal => region.size.height,
        };
        let thumb_across = metrics.thumb.min(thickness);
        // From the view's edge, and never past the track's other side.
        let spare = less(thickness, thumb_across);
        let inset = edge.map_or(spare / 2., |(edge, _)| f32::from(edge).min(spare));
        let beside = if axis == Axis::Vertical && rtl {
            inset
        } else {
            spare - inset
        };
        let (left, top) = (f32::from(run.left()), f32::from(run.top()));
        // The handle travels at its whole length and is drawn shorter.
        let half = f32::from(length) / 2.;
        let undrawn = metrics
            .undrawn
            .map(|margin| f32::from(margin).clamp(0., half));
        let own = if metrics.inset {
            inset.clamp(0., half)
        } else {
            0.
        };
        let placed_less = |[before, after]: [f32; 2]| {
            let start_at = f32::from(start) + before;
            let long = px(f32::from(length) - before - after);
            match axis {
                Axis::Vertical => Bounds::new(
                    point(px(left + beside), px(top + start_at)),
                    size(thumb_across, long),
                ),
                Axis::Horizontal => Bounds::new(
                    point(px(left + start_at), px(top + beside)),
                    size(long, thumb_across),
                ),
            }
        };
        let thumb_bounds =
            placed_less(undrawn.map(|margin| if margin > 0. { margin } else { own }));
        // Its margin is on it for the pointer, gpui-base's inset is not.
        let taken = placed_less(undrawn.map(|margin| if margin > 0. { 0. } else { own }));
        let painted = match metrics.painted.filter(|painted| *painted < thickness) {
            Some(painted) => {
                let beside = px(less(thickness, painted) / 2.);
                match axis {
                    Axis::Vertical => Bounds::new(
                        point(plus(region.left(), beside), region.top()),
                        size(painted, region.size.height),
                    ),
                    Axis::Horizontal => Bounds::new(
                        point(region.left(), plus(region.top(), beside)),
                        size(region.size.width, painted),
                    ),
                }
            }
            None => region,
        };
        memory.set(bar);

        let (track, thumb) = if opacity > 0. {
            match source.look(|r| self.parts(r, bar)) {
                Some((track, thumb)) => {
                    let (track_tag, thumb_tag) = match axis {
                        Axis::Vertical => (VERTICAL_TRACK, VERTICAL_THUMB),
                        Axis::Horizontal => (HORIZONTAL_TRACK, HORIZONTAL_THUMB),
                    };
                    (
                        Some(placed(track, painted, opacity, track_tag, window, cx)),
                        Some(placed(thumb, thumb_bounds, opacity, thumb_tag, window, cx)),
                    )
                }
                None => (None, None),
            }
        } else {
            (None, None)
        };
        if let Some(observer) = self.observer.as_ref().filter(|_| thumb.is_some()) {
            // gpui lays the handle's box on whole device pixels.
            let drawn = window.pixel_snap_bounds(thumb_bounds);
            observer(Part::Track, whole, window, cx);
            observer(Part::Thumb, drawn, window, cx);
        }
        let view = reveal
            .filter(|reveal| reveal.place == Place::View)
            .map(|_| window.insert_hitbox(handle.viewport_bounds(), HitboxBehavior::Normal));
        let hitbox = window.insert_hitbox(whole, HitboxBehavior::Normal);
        let watched = reveal
            .filter(|reveal| reveal.place != Place::None)
            .map(|_| Watched {
                place: view.unwrap_or_else(|| hitbox.clone()),
                idle,
            });
        Some(Laid {
            hitbox,
            watched,
            memory,
            visible: opacity > 0.,
            track,
            thumb,
            run,
            start,
            length,
            reaches: metrics.room.map(|room| room <= Pixels::ZERO),
            thumb_bounds: taken,
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        laid: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(laid) = laid else {
            return;
        };
        window.set_cursor_style(CursorStyle::default(), &laid.hitbox);
        if let Some(track) = laid.track.as_mut() {
            track.paint(window, cx);
        }
        if let Some(thumb) = laid.thumb.as_mut() {
            thumb.paint(window, cx);
        }
        listen(self, laid, window);
    }
}

/// `frame` laid out and prepainted in `bounds`, faded to `opacity`, its
/// content tagged `tag` for the tests.
fn placed(
    frame: PartFrame,
    bounds: Bounds<Pixels>,
    opacity: f32,
    tag: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut element = div()
        .w(bounds.size.width)
        .h(bounds.size.height)
        .opacity(opacity)
        .child(
            frame
                .size_full()
                .child(div().size_full().debug_selector(move || tag.into())),
        )
        .into_any_element();
    element.layout_as_root(bounds.size.map(AvailableSpace::Definite), window, cx);
    element.prepaint_at(bounds.origin, window, cx);
    element
}

/// The listeners of a bar laid out as `laid`: the pointer on the bar and
/// on its handle, a press of any button, which reaches nothing under the
/// bar, the left one holding the handle, a drag, the release, and the wheel
/// over the bar.
fn listen(bar: &Bar, laid: &Laid, window: &mut Window) {
    let view = window.current_view();
    let axis = bar.axis;
    let track_len = along(laid.run.size, axis);
    let origin = at(laid.run.origin, axis);
    let length = laid.length;
    let start = laid.start;
    let thumb_bounds = laid.thumb_bounds;
    let [to_start, to_end] = laid.reaches;
    {
        let hitbox = laid.hitbox.clone();
        let memory = laid.memory.clone();
        let handle = bar.handle.clone();
        let watched = laid.watched.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let mut m = memory.get();
            let on_bar = hitbox.is_hovered(window);
            let on_thumb = on_bar && thumb_bounds.contains(&event.position);
            let mut changed = on_bar != m.on_bar || on_thumb != m.on_thumb;
            if let Some(watched) = &watched {
                changed |= watched.moved(&mut m, window);
            }
            m.on_bar = on_bar;
            m.on_thumb = on_thumb;
            if let Some(grab) = m.grab.filter(|_| event.dragging()) {
                cx.stop_propagation();
                let extent = extent(handle.as_ref(), axis);
                let moved = px(less(at(event.position, axis), origin) - f32::from(grab));
                let offset = scrolled_at(moved, track_len, length, extent)
                    .map(|scrolled| scrolled_to(handle.offset(), axis, scrolled))
                    .filter(|offset| *offset != handle.offset());
                if let Some(offset) = offset {
                    handle.set_offset(offset);
                    changed = true;
                }
            }
            memory.set(m);
            if changed {
                cx.notify(view);
            }
        });
        // No move tells that the pointer went from the bar out of the
        // window. A held handle stays held.
        let memory = laid.memory.clone();
        window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
            let mut m = memory.get();
            if phase != DispatchPhase::Capture || !(m.on_bar || m.on_thumb) {
                return;
            }
            (m.on_bar, m.on_thumb) = (false, false);
            memory.set(m);
            cx.notify(view);
        });
    }
    if laid.visible && !bar.disabled {
        let hitbox = laid.hitbox.clone();
        let memory = laid.memory.clone();
        let handle = bar.handle.clone();
        let focus = bar.view.clone();
        let (qt, floats) = (bar.qt, bar.floats);
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !hitbox.is_hovered(window) {
                return;
            }
            // Under `QScrollBar` a press of another button is the bar's too:
            // it reaches nothing the bar floats over, as on a bar beside its
            // content. gpui-base's bar takes the left button's alone.
            if qt || event.button == MouseButton::Left {
                cx.stop_propagation();
            }
            if event.button != MouseButton::Left {
                return;
            }
            // `QScrollBar`'s press gives the view the focus (K212);
            // gpui-base's focuses nothing.
            if let Some(focus) = focus
                .as_ref()
                .filter(|f| qt && !f.contains_focused(window, cx))
            {
                window.focus(focus, cx);
            }
            let pressed = less(at(event.position, axis), origin);
            let from_start = pressed - f32::from(start);
            // A floating bar's handle, thinner than the bar, is taken across
            // all of it, and where it reaches an end of its track to the
            // bar's end.
            let first = to_start && f32::from(start) <= ROUNDING;
            let last = to_end && f32::from(start) + ROUNDING >= less(track_len, length);
            let on_thumb = thumb_bounds.contains(&event.position)
                || (floats
                    && (first || from_start >= 0.)
                    && (last || from_start < f32::from(length)));
            let grab = if on_thumb {
                px(from_start)
            } else {
                let grab = f32::from(length) / 2.;
                let extent = extent(handle.as_ref(), axis);
                if let Some(scrolled) = scrolled_at(px(pressed - grab), track_len, length, extent) {
                    handle.set_offset(scrolled_to(handle.offset(), axis, scrolled));
                }
                px(grab)
            };
            // A press on the track holds the handle that jumped under it, as
            // `QScrollBar`'s (K345, K923); gpui-base's own bar moves the
            // handle's middle there and holds nothing (`scrollbar.rs`).
            handle.start_drag();
            let mut m = memory.get();
            m.grab = Some(grab);
            memory.set(m);
            cx.notify(view);
        });
    }
    {
        let memory = laid.memory.clone();
        let handle = bar.handle.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            let mut m = memory.get();
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            if m.grab.take().is_some() {
                handle.end_drag();
                memory.set(m);
                cx.notify(view);
            }
        });
    }
    if !bar.disabled {
        let hitbox = laid.hitbox.clone();
        let handle = bar.handle.clone();
        // In the capture phase, where gpui-base moves the area that takes
        // the wheel (`scroll_bounce.rs`), before the area round the bar
        // does: its listener is laid after its children, the bar among them.
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture || !hitbox.should_handle_scroll(window) {
                return;
            }
            let delta = event.delta.pixel_delta(window.line_height());
            let (own, other) = match axis {
                Axis::Vertical => (delta.y, delta.x),
                Axis::Horizontal => (delta.x, delta.y),
            };
            let by = if own == Pixels::ZERO { other } else { own };
            let extent = extent(handle.as_ref(), axis);
            let scrolled = px((-f32::from(at(handle.offset(), axis)) - f32::from(by))
                .clamp(0., f32::from(extent)));
            let offset = scrolled_to(handle.offset(), axis, scrolled);
            // At its end the bar leaves the wheel to the page, as KDE's
            // leaves a wheel that moved nothing (K1073).
            if offset != handle.offset() {
                cx.stop_propagation();
                handle.set_offset(offset);
                cx.notify(view);
            }
        });
    }
}

/// A content with the installed theme's scroll bars round it; the content
/// scrolls by handles its owner keeps (a table's, a list's, an editor's),
/// one for each bar ([`ScrollBars::vertical`], [`ScrollBars::horizontal`]).
///
/// Where the theme's bar does not float (`scrollbar.overlay_mode` is
/// `false`), each bar has a strip beside the content, as Qt lays out a
/// scroll area (not measured): the
/// vertical one over the whole height, a table's header included, at the
/// right (the left right to left), the horizontal one below the content up
/// to it, each only while its handle has something to scroll, as the last
/// frame laid it out. The content is laid out smaller by the strips, which
/// are the bars' room; the square where both meet is the track's fill.
/// Where the bar floats, each lies over its handle's viewport, the
/// horizontal one up to where the vertical one reaches at its widest.
///
/// Its root is styled as a `div` is ([`Styled`]), the whole size of its
/// parent unless the caller says otherwise. Without an installed theme the
/// bars are gpui-base's own, over the content.
pub struct ScrollBars {
    id: ElementId,
    content: AnyElement,
    vertical: Option<ScrollBar>,
    horizontal: Option<ScrollBar>,
    focused: bool,
    disabled: bool,
    view: Option<FocusHandle>,
    mode: Option<ScrollbarMode>,
    observer: Option<PartBounds>,
    style: StyleRefinement,
}

impl ScrollBars {
    /// `content`, with no bar yet.
    pub fn new(id: impl Into<ElementId>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            content: content.into_any_element(),
            vertical: None,
            horizontal: None,
            focused: false,
            disabled: false,
            view: None,
            mode: None,
            observer: None,
            style: StyleRefinement::default(),
        }
    }

    /// A vertical bar over `handle`.
    #[must_use]
    pub fn vertical<H: ScrollbarHandle + Clone>(mut self, handle: &H) -> Self {
        let id = ElementId::from((self.id.clone(), "vertical"));
        self.vertical = Some(ScrollBar::vertical(handle).id(id));
        self
    }

    /// A horizontal bar over `handle`.
    #[must_use]
    pub fn horizontal<H: ScrollbarHandle + Clone>(mut self, handle: &H) -> Self {
        let id = ElementId::from((self.id.clone(), "horizontal"));
        self.horizontal = Some(ScrollBar::horizontal(handle).id(id));
        self
    }

    /// Whether the view the bars scroll has the keyboard focus
    /// ([`ScrollBar::focused`]).
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Whether the view the bars scroll is disabled
    /// ([`ScrollBar::disabled`]).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The bars of the view that takes the focus by `handle`
    /// ([`ScrollBar::of_view`]).
    #[must_use]
    pub fn of_view(mut self, handle: &FocusHandle) -> Self {
        self.view = Some(handle.clone());
        self
    }

    /// When the bars show ([`ScrollBar::mode`]).
    #[must_use]
    pub fn mode(mut self, mode: ScrollbarMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Hands `observer` the bounds of the vertical bar's groove, its whole
    /// width and length, [`Part::Track`], and of its handle as it is drawn,
    /// [`Part::Thumb`], in each frame a theme draws the bar and it shows
    /// ([`PartBounds`]).
    #[must_use]
    pub fn on_part_bounds(mut self, observer: PartBounds) -> Self {
        self.observer = Some(observer);
        self
    }

    /// `bar` with this frame's focus, view and mode.
    fn told(&self, bar: ScrollBar) -> ScrollBar {
        let mut bar = bar.focused(self.focused).disabled(self.disabled);
        bar.view.clone_from(&self.view);
        match self.mode {
            Some(mode) => bar.mode(mode),
            None => bar,
        }
    }
}

impl Styled for ScrollBars {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

into_element!(ScrollBars);

/// The strips a theme gives bars that do not float, `None` where they do.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Room {
    vertical: Pixels,
    horizontal: Pixels,
    corner: Option<Hsla>,
}

impl Room {
    fn of(r: &ResolvedTheme, disabled: bool) -> Mapped<Option<Self>> {
        if r.scrollbar.overlay_mode {
            return Ok(None);
        }
        let state = if disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let track = Dim::of(r).part(state, |state| {
            r.scrollbar.track(query(state, Axis::Vertical))
        });
        let corner = fill_of(&track, "scrollbar.track.fill")?;
        Ok(Some(Self {
            vertical: Metrics::of(r, Axis::Vertical)?.groove,
            horizontal: Metrics::of(r, Axis::Horizontal)?.groove,
            corner,
        }))
    }
}

impl RenderOnce for ScrollBars {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let vertical = self.vertical.take().map(|bar| ScrollBar {
            observer: self.observer.clone(),
            ..self.told(bar)
        });
        let horizontal = self.horizontal.take().map(|bar| self.told(bar));
        let room = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Room::of(r, self.disabled)))
            .flatten();
        let shows_vertical = vertical.as_ref().is_some_and(ScrollBar::scrolls);
        let shows_horizontal = horizontal.as_ref().is_some_and(ScrollBar::scrolls);
        let watch = Watch(
            [(&vertical, shows_vertical), (&horizontal, shows_horizontal)]
                .into_iter()
                .filter_map(|(bar, shown)| {
                    bar.as_ref()
                        .map(|bar| (bar.handle.clone(), bar.axis, shown))
                })
                .collect(),
        );
        let root = div().id(self.id).size_full().refine_style(&self.style);
        let Some(room) = room else {
            // The corner is the vertical bar's at its widest: each bar takes
            // the presses on its own track alone.
            let view = if self.disabled {
                WidgetState::DISABLED
            } else {
                WidgetState::NONE
            };
            let widest = ThemeSource::of(cx)
                .and_then(|t| t.look(|r| Width::widest(r, Axis::Vertical, view)));
            let end = match widest {
                Some(groove) if shows_vertical => groove,
                _ => Pixels::ZERO,
            };
            return root
                .relative()
                .flex()
                .flex_col()
                .child(self.content)
                .children(vertical)
                .children(horizontal.map(|bar| bar.ending(end)))
                .child(watch)
                .into_any_element();
        };
        let rtl = LayoutDirection::global(cx).is_rtl();
        let column = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.content),
            )
            .children(horizontal.filter(|_| shows_horizontal).map(|bar| {
                div()
                    .flex_none()
                    .w_full()
                    .h(room.horizontal)
                    .child(bar.viewport_from_layout())
            }));
        let side = vertical.filter(|_| shows_vertical).map(|bar| {
            let corner = shows_horizontal.then(|| {
                let corner = div()
                    .flex_none()
                    .w_full()
                    .h(room.horizontal)
                    .debug_selector(|| CORNER.into());
                match room.corner {
                    Some(fill) => corner.bg(fill),
                    None => corner,
                }
            });
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(room.vertical)
                .child(div().flex_1().min_h_0().child(bar.viewport_from_layout()))
                .children(corner)
        });
        let root = root.flex().flex_row();
        let root = if rtl {
            root.children(side).child(column)
        } else {
            root.child(column).children(side)
        };
        root.child(watch).into_any_element()
    }
}

/// What [`ScrollBars`] laid out from the last frame's handles: each
/// handle, its bar's axis, and whether the bar was shown. Prepainted after
/// the content, it asks for the view to be drawn
/// again where a handle has come to scroll or stopped, so the bars follow
/// the content where gpui keeps a view's last drawing.
struct Watch(Vec<(Rc<dyn ScrollbarHandle>, Axis, bool)>);

impl Element for Watch {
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
        let style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let changed = self
            .0
            .iter()
            .any(|(handle, axis, shown)| (extent(handle.as_ref(), *axis) > Pixels::ZERO) != *shown);
        if changed {
            again(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

/// Has the view that is being laid out drawn once more after this frame.
pub(super) fn again(window: &mut Window, cx: &mut App) {
    let view = window.current_view();
    window
        .spawn(cx, async move |cx| {
            cx.update(|_, cx| cx.notify(view)).ok();
        })
        .detach();
}

/// Scrolls `handle`'s area by as much as brings what was just laid out at
/// `bounds` into view, where `focus` is on it or in it.
pub(super) fn reveal_focused(
    handle: &ScrollHandle,
    focus: &FocusHandle,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    if !focus.contains_focused(window, cx) {
        return;
    }
    let was = handle.offset();
    super::sidebar::reveal(handle, bounds, [0.0; 2]);
    if handle.offset() != was {
        again(window, cx);
    }
}

/// Any area of an application with the installed theme's scroll bars: a
/// `div` that tracks `handle` and scrolls `content`, in [`ScrollBars`], in
/// gpui-base's [`ScrollBounce`]. By default it scrolls vertically
/// ([`ScrollArea::axis`]).
///
/// Where the theme states `layout.overscroll`, the area bounces as it says
/// (`ScrollBounce::enabled`); else as gpui-base does on the platform. Where
/// it states `layout.scroll_chaining` as `false`, the wheel stops at the
/// area's end instead of going on to an area round it ([`WheelChain`]).
/// Where it states `layout.scroll_edge_fade`, the content fades at each
/// edge it can be scrolled past, as far as gpui-component's own such fade
/// reaches (`AttachmentGroup::with_edge_fade`), into the area's fill, or
/// where it has none the window's.
/// The caller keeps the handle: it scrolls the content to a place, and
/// asks whether the content scrolls.
pub fn scroll_area(
    id: impl Into<ElementId>,
    handle: &ScrollHandle,
    content: impl IntoElement,
) -> ScrollArea {
    ScrollArea {
        id: id.into(),
        handle: handle.clone(),
        content: content.into_any_element(),
        axis: ScrollbarAxis::Vertical,
        focused: false,
        disabled: false,
        focus: None,
        mode: None,
        panel: None,
        style: StyleRefinement::default(),
    }
}

/// An area [`scroll_area`] builds.
pub struct ScrollArea {
    id: ElementId,
    handle: ScrollHandle,
    content: AnyElement,
    axis: ScrollbarAxis,
    focused: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
    mode: Option<ScrollbarMode>,
    panel: Option<Hsla>,
    style: StyleRefinement,
}

impl ScrollArea {
    /// The directions the area scrolls in, and has bars for.
    #[must_use]
    pub fn axis(mut self, axis: ScrollbarAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Whether the area has the keyboard focus ([`ScrollBar::focused`]).
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Whether the area is disabled, its bars with it
    /// ([`ScrollBar::disabled`]): it leaves the wheel to what lies round
    /// it, as Qt's disabled view does.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The area is, or lies in, the view that takes the focus by `handle`
    /// ([`ScrollBar::of_view`]).
    #[must_use]
    pub fn of_view(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// When the bars show ([`ScrollBar::mode`]).
    #[must_use]
    pub fn mode(mut self, mode: ScrollbarMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// The fill of the panel the area lies in, which its content fades into
    /// and which it does not paint; `None`: it lies on the window.
    pub(super) fn on_panel(mut self, fill: Option<Hsla>) -> Self {
        self.panel = fill;
        self
    }
}

impl Styled for ScrollArea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

into_element!(ScrollArea);

impl RenderOnce for ScrollArea {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let child = |name: &'static str| ElementId::from((id.clone(), name));
        let view = div()
            .id(child("view"))
            .size_full()
            .track_scroll(&self.handle);
        // A disabled one shows the content where its handle stands, and
        // has nothing that listens to the wheel.
        let view = match (self.axis, self.disabled) {
            (ScrollbarAxis::Vertical, false) => view.overflow_y_scroll(),
            (ScrollbarAxis::Vertical, true) => view.overflow_y_hidden(),
            (ScrollbarAxis::Horizontal, false) => view.overflow_x_scroll(),
            (ScrollbarAxis::Horizontal, true) => view.overflow_x_hidden(),
            (ScrollbarAxis::Both, false) => view.overflow_scroll(),
            (ScrollbarAxis::Both, true) => view.overflow_hidden(),
        }
        .child(self.content);
        let overscroll = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Ok(r.layout.overscroll)))
            .flatten();
        let content = if self.disabled {
            view.into_any_element()
        } else {
            let bounce = ScrollBounce::new(child("bounce"), &self.handle, view);
            let bounce = match overscroll {
                Some(on) => bounce.enabled(on),
                None => bounce,
            };
            WheelChain::new(&self.handle, bounce).into_any_element()
        };
        // Over the area's own fill where the caller gives one of one colour,
        // else over the panel's, each as it looks on the window.
        let own = self.style.background.as_ref().and_then(Fill::color);
        let own = own.and_then(|own| own.as_solid()).or(self.panel);
        let ground = ThemeSource::of(cx)
            .and_then(|t| {
                t.look(|r| {
                    let fades = r.layout.scroll_edge_fade == Some(true);
                    Ok(r.colors
                        .window
                        .background
                        .filter(|_| fades)
                        .map(crate::hsla))
                })
            })
            .flatten()
            .map(|window: Hsla| own.map_or(window, |own| window.blend(own)));
        let content = match ground {
            Some(ground) => edge_fade::faded(content, self.handle.clone(), ground),
            None => content,
        };
        let mut bars = ScrollBars::new(id.clone(), content)
            .focused(self.focused)
            .disabled(self.disabled);
        bars.view = self.focus;
        let bars = match self.mode {
            Some(mode) => bars.mode(mode),
            None => bars,
        };
        let bars = match self.axis {
            ScrollbarAxis::Vertical => bars.vertical(&self.handle),
            ScrollbarAxis::Horizontal => bars.horizontal(&self.handle),
            ScrollbarAxis::Both => bars.vertical(&self.handle).horizontal(&self.handle),
        };
        let mut bars = bars;
        bars.style = self.style;
        bars
    }
}
