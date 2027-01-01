//! The popover: a theme's `popover.panel` beside the control that opens it,
//! and the arrow it points at that control with, `popover.arrow`.

use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Bounds, Context, Element, ElementId, Focusable as _, GlobalElementId,
    Hsla, InspectorElementId, InteractiveElement as _, IntoElement, LayoutId, ParentElement as _,
    PathBuilder, Pixels, Point, RenderOnce, SharedString, Styled as _, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_base::{LayoutDirection, Placement, PopoverState, Positioner};
use gpui_component::{ActiveTheme as _, Selectable, ThemeStyled as _};
use native_theme::{PartStyle, ResolvedTheme, TextStyle};

use super::frame::{Motion, or_rounded, padding_inside};
use super::inert::keep_focus_out;
use super::lengths::{minus, plus, times};
use super::popup::{self, Inert};
use super::{LabelFont, PartFrame, ThemeSource, shadows};
use crate::Mapped;

mod side;

use side::{Place, Sided, is_beyond, side_of};

/// gpui-component's room round a popover's content, in rems (popover.rs,
/// `p_3`), where the theme states no padding.
const KIT_ROOM: f32 = 0.75;

/// gpui-component's gap between a popover and its control, in rems
/// (popover.rs, `Popover::offset`), where the theme states no arrow.
const KIT_GAP: f32 = 0.25;

/// gpui-base's least room between a popup and its window's edge (popup.rs,
/// `WINDOW_MARGIN`), kept by a popover on its way out as by an open one.
const WINDOW_MARGIN: Pixels = px(8.);

/// How far an arrow's foot lies over a panel without a line, so that no gap
/// shows between the two edges, each drawn soft.
const SEAM: Pixels = px(1.);

type Trigger = Box<dyn FnOnce(bool, &Window, &App) -> AnyElement>;
type Content =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;
type OpenChanged = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A panel opened by a press on its trigger, closed by a press outside it or
/// by Escape: `popover.panel` with `popover.text` in it, fading in over the
/// panel's `transition`, and `popover.arrow` between the two where the theme
/// states its size, its tip on the trigger's edge; gpui-component's look where
/// the theme's panel cannot be drawn.
///
/// The arrow is a triangle `popover.arrow`'s least width wide at the panel and
/// its least height high, in its fill, or in the panel's where it states
/// none, its two sides in its stroke where it states one. It aims at the
/// trigger's middle and keeps clear of the panel's round corners.
///
/// Where the window has no room for the panel on the side its
/// [`anchor`](Self::anchor) names and has it on the other, it opens there;
/// where it has room on neither, the panel is pushed back into the window
/// over the trigger, and has no arrow.
///
/// Closed, it fades out over `popover.exit_transition` where it last stood,
/// from as much of it as was drawn, and is gone at once where the theme
/// states none or under reduced motion. On its way out it takes no press and
/// no key, and the focus is back where it was; opened again, it fades in from
/// where it stands. Its content is built for those frames too; a popup of this
/// crate open in it closes with it, the same way, and no handler is told.
pub struct Popover {
    id: ElementId,
    anchor: Anchor,
    trigger: Option<Trigger>,
    content: Option<Content>,
    default_open: bool,
    open: Option<bool>,
    on_open_change: Option<OpenChanged>,
}

impl Popover {
    /// A closed popover; without a [`trigger`](Self::trigger) it draws
    /// nothing.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            anchor: Anchor::TopLeft,
            trigger: None,
            content: None,
            default_open: false,
            open: None,
            on_open_change: None,
        }
    }

    /// The popover's own corner or edge that lies at the trigger, as
    /// gpui-component's `Popover::anchor`: `TopLeft`, the default, opens
    /// under the trigger from its start, `BottomCenter` over its middle.
    /// Mirrored from right to left.
    #[must_use]
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// The control that opens it, drawn open while it is.
    #[must_use]
    pub fn trigger<T: Selectable + IntoElement + 'static>(mut self, trigger: T) -> Self {
        self.trigger = Some(Box::new(|is_open, _, _| {
            let open = trigger.is_open();
            trigger.open(open || is_open).into_any_element()
        }));
        self
    }

    /// The control that opens it, built by `trigger`, told whether it is
    /// open: for one that is no `Selectable`, as this crate's `Button`.
    #[must_use]
    pub fn trigger_with(
        mut self,
        trigger: impl FnOnce(bool, &Window, &App) -> AnyElement + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(trigger));
        self
    }

    /// What it shows, built anew for each frame it is drawn in.
    #[must_use]
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(|state, window, cx| {
            content(state, window, cx).into_any_element()
        }));
        self
    }

    /// Whether it is open when first drawn.
    #[must_use]
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Open or closed as the application says, which then follows
    /// [`on_open_change`](Self::on_open_change).
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Told of each change the user makes, with whether it is now open.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

/// What a theme states of a popover, as gpui draws it.
struct PopoverLook {
    panel: PartStyle,
    /// How round the panel's corners are.
    radius: f32,
    shadow: Vec<gpui::BoxShadow>,
    enter: Option<Motion>,
    leave: Option<Motion>,
    text: TextStyle,
    line_height: f32,
    arrow: Option<Arrow>,
}

/// The arrow: how wide it is at the panel, how far it stands out, its fill
/// and the line along its two sides.
#[derive(Clone, Copy)]
struct Arrow {
    base: f32,
    depth: f32,
    fill: Hsla,
    line: Option<(Hsla, f32)>,
}

impl PopoverLook {
    /// `popover` of `r`, its corners `radius` round where it states none.
    fn of(r: &ResolvedTheme, radius: f32) -> Mapped<Self> {
        let shadow = shadows::popover(r, &r.popover.panel);
        let panel = or_rounded(r.popover.panel.clone(), radius);
        PartFrame::new(&panel, "popover.panel")?;
        Ok(Self {
            radius: crate::radius_of(&panel).unwrap_or(radius),
            shadow,
            enter: Motion::drawn(panel.transition),
            leave: Motion::drawn(r.popover.exit_transition),
            text: r.popover.text.clone(),
            line_height: r.typography.line_height_multiplier,
            arrow: Arrow::of(r)?,
            panel,
        })
    }

    /// `share` of the panel round `content`, its arrow on the edge towards the
    /// trigger, whose place `stood` holds once the panel is laid out; none
    /// where the trigger does not lie beyond that edge. The
    /// strip the arrow stands in is the popover's own, so a press on the arrow
    /// does not reach what lies under it.
    fn drawn(
        self,
        share: f32,
        side: Placement,
        stood: Rc<Place>,
        content: Option<AnyElement>,
        window: &Window,
        cx: &App,
    ) -> Option<AnyElement> {
        let frame = PartFrame::new(&self.panel, "popover.panel").ok()?;
        let own = [f32::from(window.rem_size()) * KIT_ROOM; 4];
        let [top, right, bottom, left] = padding_inside(&self.panel, own, "popover.panel").map(px);
        let text = LabelFont::of(&self.text, self.line_height, "popover.text")
            .map_or_else(|_| div(), |font| font.text())
            .text_color(
                crate::text_color_of(&self.text).unwrap_or_else(|| cx.theme().popover_foreground),
            );
        let panel = div()
            .debug_selector(|| "native-popover-panel".into())
            .child(
                frame
                    .casting(&self.panel, self.shadow)
                    .shown_by(share)
                    .flex()
                    .flex_col()
                    .pt(top)
                    .pr(right)
                    .pb(bottom)
                    .pl(left)
                    .child(text.children(content)),
            );
        let Some(arrow) = self.arrow else {
            return Some(panel.into_any_element());
        };
        let depth = px(arrow.depth);
        let radius = self.radius;
        let [over, after, under, before] =
            super::button::bands_inside(&self.panel, "popover.panel")
                .map(Option::unwrap_or_default);
        let host = div().relative();
        let (host, band) = match side {
            Placement::Bottom => (host.pt(depth), over),
            Placement::Top => (host.pb(depth), under),
            Placement::Right => (host.pl(depth), before),
            Placement::Left => (host.pr(depth), after),
        };
        let pointing = canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                if let Some((_, trigger)) = stood.at.get()
                    && is_beyond(trigger, bounds, side)
                {
                    let panel = without_strip(bounds, side, depth);
                    let points = arrow.points(panel, trigger, side, radius);
                    arrow.paint(points, side, band, window);
                }
            },
        );
        Some(
            host.debug_selector(|| "native-popover-host".into())
                .child(panel)
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .opacity(share.clamp(0.0, 1.0))
                        .child(pointing.size_full()),
                )
                .into_any_element(),
        )
    }
}

impl Arrow {
    /// `popover.arrow`, `None` where it states no size or no colour is to be
    /// had for it.
    fn of(r: &ResolvedTheme) -> Mapped<Option<Self>> {
        let part = &r.popover.arrow;
        let length = |side: Option<f32>| side.filter(|v| v.is_finite() && *v > 0.0);
        let (Some(base), Some(depth)) = (length(part.min_size[0]), length(part.min_size[1])) else {
            return Ok(None);
        };
        let fill = match crate::fill_of(part, "popover.arrow.fill")? {
            None => crate::fill_of(&r.popover.panel, "popover.panel.fill")?,
            stated => stated,
        };
        let line = crate::stroke_color_of(part)
            .zip(crate::stroke_width_of(part))
            .filter(|(_, width)| width.is_finite() && *width > 0.0);
        Ok(fill.map(|fill| Self {
            base,
            depth,
            fill,
            line,
        }))
    }

    /// The arrow's foot, tip and foot on the panel `panel`, which lies on
    /// `side` of `trigger`, its corners `radius` round.
    fn points(
        &self,
        panel: Bounds<Pixels>,
        trigger: Bounds<Pixels>,
        side: Placement,
        radius: f32,
    ) -> [Point<Pixels>; 3] {
        let beside = side.is_horizontal();
        let (start, end, aim) = if beside {
            (panel.top(), panel.bottom(), trigger.center().y)
        } else {
            (panel.left(), panel.right(), trigger.center().x)
        };
        let middle = times(minus(end, start), 0.5);
        let half = px(self.base * 0.5).min(middle);
        let clear = plus(px(radius), half).min(middle);
        let at = aim.max(plus(start, clear)).min(minus(end, clear));
        let depth = px(self.depth);
        let (edge, tip) = match side {
            Placement::Bottom => (panel.top(), minus(panel.top(), depth)),
            Placement::Top => (panel.bottom(), plus(panel.bottom(), depth)),
            Placement::Right => (panel.left(), minus(panel.left(), depth)),
            Placement::Left => (panel.right(), plus(panel.right(), depth)),
        };
        let place = |along: Pixels, across: Pixels| {
            if beside {
                point(across, along)
            } else {
                point(along, across)
            }
        };
        [
            place(minus(at, half), edge),
            place(at, tip),
            place(plus(at, half), edge),
        ]
    }

    /// Paints the arrow, its foot over the panel's line, `band` thick, or,
    /// where the panel has none, over [`SEAM`] of its edge; its own line
    /// inside its two sides, the two ends on the panel's.
    fn paint(&self, points: [Point<Pixels>; 3], side: Placement, band: f32, window: &mut Window) {
        let [from, tip, to] = points;
        let line = self
            .line
            .map(|(colour, width)| (colour, inside_line(points, width)));
        let [foot_from, _, foot_to] = line.map_or(points, |(_, within)| within);
        let band = if band > 0.0 { px(band) } else { SEAM };
        let inside = |p: Point<Pixels>| match side {
            Placement::Bottom => point(p.x, plus(p.y, band)),
            Placement::Top => point(p.x, minus(p.y, band)),
            Placement::Right => point(plus(p.x, band), p.y),
            Placement::Left => point(minus(p.x, band), p.y),
        };
        let mut shape = PathBuilder::fill();
        shape.move_to(from);
        shape.line_to(tip);
        shape.line_to(to);
        shape.line_to(foot_to);
        shape.line_to(inside(foot_to));
        shape.line_to(inside(foot_from));
        shape.line_to(foot_from);
        shape.close();
        if let Ok(path) = shape.build() {
            window.paint_path(path, self.fill);
        }
        if let Some((colour, [within_from, within_tip, within_to])) = line {
            let mut sides = PathBuilder::fill();
            sides.move_to(from);
            sides.line_to(tip);
            sides.line_to(to);
            sides.line_to(within_to);
            sides.line_to(within_tip);
            sides.line_to(within_from);
            sides.close();
            if let Ok(path) = sides.build() {
                window.paint_path(path, colour);
            }
        }
    }
}

/// The inner edge of a line `width` thick inside the two sides of the arrow
/// `points`, foot, tip and foot: the same arrow, smaller about the middle of
/// its foot, which is all of it where the line is as thick.
fn inside_line(points: [Point<Pixels>; 3], width: f32) -> [Point<Pixels>; 3] {
    let [from, tip, to] = points;
    let [from, tip, to] = [from, tip, to].map(|p| [f32::from(p.x), f32::from(p.y)]);
    let middle = [(from[0] + to[0]) * 0.5, (from[1] + to[1]) * 0.5];
    let away = |[x, y]: [f32; 2]| (x - middle[0]).hypot(y - middle[1]);
    let (half, depth) = (away(from), away(tip));
    let less = (1.0 - width * half.hypot(depth) / (half * depth)).max(0.0);
    points.map(|p| {
        point(
            px(middle[0] + (f32::from(p.x) - middle[0]) * less),
            px(middle[1] + (f32::from(p.y) - middle[1]) * less),
        )
    })
}

/// `bounds` without the strip `depth` wide the arrow stands in, on the edge
/// towards the trigger.
fn without_strip(bounds: Bounds<Pixels>, side: Placement, depth: Pixels) -> Bounds<Pixels> {
    let (mut from, mut to) = (bounds.origin, bounds.bottom_right());
    match side {
        Placement::Bottom => from.y = plus(from.y, depth),
        Placement::Top => to.y = minus(to.y, depth),
        Placement::Right => from.x = plus(from.x, depth),
        Placement::Left => to.x = minus(to.x, depth),
    }
    Bounds::from_corners(from, to)
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let radius = f32::from(cx.theme().radius);
        let look = ThemeSource::of(cx).and_then(|t| t.look(|r| PopoverLook::of(r, radius)));
        let gap = match &look {
            Some(PopoverLook { arrow: Some(_), .. }) => px(0.),
            _ => times(window.rem_size(), KIT_GAP),
        };
        let Self {
            id,
            anchor,
            trigger,
            content,
            default_open,
            open,
            on_open_change,
        } = self;
        let stood = window
            .use_keyed_state((id.clone(), "stood"), cx, |_, _| Rc::<Place>::default())
            .read(cx)
            .clone();
        let side = |anchor| {
            side_of(gpui_base::logical_anchor(
                anchor,
                LayoutDirection::global(cx),
            ))
        };
        let named = side(anchor);
        let anchor = if stood.turned.get() {
            side::turned(anchor)
        } else {
            anchor
        };
        let side = side(anchor);
        // gpui-base's `PopoverState`, which a press and Escape close: the
        // popover keeps it by this name, under its own type's name, which
        // gpui gives a component while it is drawn.
        let state = window.with_id(base_name(), |window| {
            window.use_keyed_state(id.clone(), cx, |_, cx| PopoverState::new(default_open, cx))
        });
        // Closed before gpui-base reads what the application says, which
        // would move the focus.
        let within = popup::leaving();
        let open = open.map(|open| open && !within);
        if within {
            state.update(cx, |state, cx| state.set_open(false, cx));
        }
        if let Some(open) = open {
            state.update(cx, |state, cx| state.sync_open(open, window, cx));
        }
        let (is_open, focus) = {
            let state = state.read(cx);
            (state.is_open(), state.focus_handle(cx))
        };
        let motions = look.as_ref().map_or([None; 2], |l| [l.enter, l.leave]);
        let share = popup::share_shown(&id, is_open, motions, window, cx);
        let [_, leave] = motions;
        keep_focus_out(&focus, !is_open && leave.is_some(), window, cx);

        let place = stood.clone();
        let popover = gpui_base::Popover::new(id.clone())
            .anchor(anchor)
            .offset(gap)
            .on_position(move |position, trigger| {
                place.at.set(Some((position.bounds, trigger)));
            })
            .default_open(default_open)
            .when_some(trigger, |this, trigger| this.trigger_with(trigger))
            .when_some(open, |this, open| this.open(open))
            .when_some(on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            });
        let (popover, leaving) = match (share, stood.at.get()) {
            (Some(share), _) if is_open => {
                let popover = popover.content(move |state, window, cx| {
                    let content = content.map(|content| content(state, window, cx));
                    let place = stood.clone();
                    Sided {
                        panel: surface(look, share, side, stood, content, window, cx),
                        place,
                        named,
                        gap,
                        margin: WINDOW_MARGIN,
                    }
                });
                (popover, None)
            }
            (Some(share), Some((bounds, _))) => {
                // Built where gpui-base builds an open one's content, and laid
                // below (`Hosted`) where it lays it.
                let content = content.map(|content| {
                    window.with_id(base_name(), |window| {
                        state.update(cx, |state, cx| content(state, window, cx))
                    })
                });
                let panel = div()
                    .id("content")
                    .w(bounds.size.width)
                    .track_focus(&focus)
                    .child(surface(look, share, side, stood, content, window, cx));
                let placed = Positioner::corner(Anchor::TopLeft, bounds.origin)
                    .margin(WINDOW_MARGIN)
                    .child(Inert(panel.into_any_element()));
                (popover, Some(popup::layer(placed, cx)))
            }
            _ => {
                stood.painted.set(false);
                (popover, None)
            }
        };
        Hosted {
            id,
            popover: popover.into_any_element(),
            leaving,
        }
    }
}

/// The name gpui-base's popover is drawn under, its type's.
///
/// What an element keeps by name is found again only under the same names
/// above it, and both engines name a component by its type as it is laid out,
/// placed and painted (`gpui::ViewElement`; on GPUI Fast its
/// `fast/retained.rs`). Below the name of this crate's [`Popover`], an open
/// one's content is built and laid like this, however it was opened, by its
/// trigger, by `default_open` or by the application's `open`, each of which
/// only sets the one state:
///
/// - `gpui_base::Popover`: its `render` keeps the `PopoverState` here, by
///   the popover's id, and calls the content's closure here;
/// - `gpui_base::Popup`: the trigger and the layer over the page;
/// - the popover's id: the element round the two; the layer, which both
///   engines place later, keeps the names it was met under, and neither it
///   nor its `Positioner` adds one;
/// - `"content"`: the box round the content.
///
/// A leaving one's goes the same way: [`Popover`]'s `render` reads the state
/// and builds the content under the first, [`Hosted`] lays it under the
/// first three, and its box has the fourth.
fn base_name() -> ElementId {
    ElementId::Name(SharedString::new_static(std::any::type_name::<
        gpui_base::Popover,
    >()))
}

/// The name its trigger and its layer are drawn under ([`base_name`]).
fn base_popup_name() -> ElementId {
    ElementId::Name(SharedString::new_static(std::any::type_name::<
        gpui_base::Popup,
    >()))
}

/// `share` of the popover's panel round `content`, as the theme's `look` has
/// it, or gpui-component's.
fn surface(
    look: Option<PopoverLook>,
    share: f32,
    side: Placement,
    stood: Rc<Place>,
    content: Option<AnyElement>,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let panel = match look {
        Some(look) => look.drawn(share, side, stood, content, window, cx),
        None => Some(
            div()
                .popover_style(cx)
                .p(gpui::rems(KIT_ROOM))
                .children(content)
                .into_any_element(),
        ),
    };
    div().children(panel).into_any_element()
}

/// A popover, and the layer of its panel on its way out: laid out as the
/// popover alone, so that nothing beside it moves for the other.
struct Hosted {
    id: ElementId,
    popover: AnyElement,
    leaving: Option<AnyElement>,
}

impl Element for Hosted {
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
        (self.popover.request_layout(window, cx), ())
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
        self.popover.prepaint(window, cx);
        if let Some(leaving) = &mut self.leaving {
            // Under the names gpui-base lays an open one's under
            // (`base_name`).
            let id = self.id.clone();
            window.with_id(base_name(), |window| {
                window.with_id(base_popup_name(), |window| {
                    window.with_id(id, |window| {
                        let room = window.viewport_size().into();
                        leaving.prepaint_as_root(Point::default(), room, window, cx);
                    });
                });
            });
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
        self.popover.paint(window, cx);
        if let Some(leaving) = &mut self.leaving {
            leaving.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32) -> Point<Pixels> {
        point(px(x), px(y))
    }

    /// GNOME's arrow (gnome.md E54), 24 wide and 12 high, on a panel on each
    /// side of its trigger: its tip 12 outside the panel on the trigger's
    /// middle, or as near to it as the round corners let it; without the
    /// clearance the last would stand on the corner.
    #[test]
    fn an_arrow_aims_at_its_trigger_from_every_side() {
        let arrow = Arrow {
            base: 24.,
            depth: 12.,
            fill: gpui::white(),
            line: None,
        };
        let panel = Bounds::from_corners(at(100., 100.), at(200., 180.));
        let about = |x: f32, y: f32| Bounds::from_corners(at(x - 5., y - 5.), at(x + 5., y + 5.));
        for (side, trigger, points) in [
            (
                Placement::Bottom,
                about(150., 83.),
                [at(138., 100.), at(150., 88.), at(162., 100.)],
            ),
            (
                Placement::Top,
                about(150., 197.),
                [at(138., 180.), at(150., 192.), at(162., 180.)],
            ),
            (
                Placement::Right,
                about(83., 140.),
                [at(100., 128.), at(88., 140.), at(100., 152.)],
            ),
            (
                Placement::Left,
                about(217., 140.),
                [at(200., 128.), at(212., 140.), at(200., 152.)],
            ),
            (
                Placement::Bottom,
                about(105., 83.),
                [at(115., 100.), at(127., 88.), at(139., 100.)],
            ),
        ] {
            assert_eq!(arrow.points(panel, trigger, side, 15.), points, "{side:?}");
        }
    }

    /// An arrow's line lies inside it: 1 thick in GNOME's arrow, its inner
    /// edge runs 1 from either side and ends on the foot; as thick as the
    /// arrow it leaves nothing within. Centred on the sides, half of it would
    /// stand over the trigger.
    #[test]
    fn an_arrows_line_lies_inside_it() {
        let arrow = [at(138., 100.), at(150., 88.), at(162., 100.)];
        let [from, tip, to] = inside_line(arrow, 1.);
        // Its sides are at 45 degrees, so 1 across is the square root of 2
        // along either axis.
        let off = std::f32::consts::SQRT_2;
        for (got, want) in [
            (from, at(138. + off, 100.)),
            (tip, at(150., 88. + off)),
            (to, at(162. - off, 100.)),
        ] {
            let away = f32::from(got.x - want.x).hypot(f32::from(got.y - want.y));
            assert!(away < 0.001, "{got:?} against {want:?}");
        }
        assert_eq!(inside_line(arrow, 20.), [at(150., 100.); 3]);
    }

    /// The strip the arrow stands in is taken off the edge towards the
    /// trigger alone.
    #[test]
    fn the_panel_lies_beside_the_arrows_strip() {
        let host = Bounds::from_corners(at(0., 0.), at(100., 80.));
        for (anchor, from, to) in [
            (Anchor::TopLeft, at(0., 12.), at(100., 80.)),
            (Anchor::BottomRight, at(0., 0.), at(100., 68.)),
            (Anchor::LeftCenter, at(12., 0.), at(100., 80.)),
            (Anchor::RightCenter, at(0., 0.), at(88., 80.)),
        ] {
            let panel = without_strip(host, side_of(anchor), px(12.));
            assert_eq!(panel, Bounds::from_corners(from, to), "{anchor:?}");
        }
    }
}
