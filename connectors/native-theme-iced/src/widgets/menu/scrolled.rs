//! A context menu taller than its window, cut to it and scrolled: under
//! `menu.interaction` `QMenu` by its scrollers, its wheel and its keys as a
//! `QMenu` scrolls one (kde-more.md K823, K1005, K1090 to K1092), else by
//! the wheel as `iced_aw`'s `Menu` scrolls: [`ScrolledRows`], the rows of
//! [`super::context`]'s panel.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use iced_core::layout::{self, Layout};
use iced_core::time::Instant;
use iced_core::widget::{self, Tree};
use iced_core::{
    Background, Clipboard, Color, Element, Event, Length, Pixels, Point, Rectangle, Shell, Size,
    Theme, Widget, alignment, mouse, overlay, renderer, svg, text, window,
};
use native_theme::{IconStated, ResolvedTheme, WidgetState};

use super::leave::Kept;
use super::{MenuLook, Spots, at_opacity};
use crate::Mapped;
use crate::opacity::{faded, ink};
use crate::widgets::appear::unroll::{self, Cut};
use crate::widgets::mark::{MarkPaint, Turn, Written};

/// How much less than its window's height a menu cut to it is, where its
/// scrollers are `QMenu`'s: one pixel (kde-more.md K1005, amended: 599 high
/// on a 600 high screen at 1, 299 on 300 at 2).
const SHORT_OF_WINDOW: f32 = 1.0;

/// How far a wheel's line moves a menu that has no scrollers: `iced_aw`'s
/// own `ScrollSpeed::line` (iced_aw 0.14.1 `src/widget/menu/menu_bar.rs`,
/// `MenuBar::new`), as its `Menu` scrolls.
const AW_LINE: f32 = 60.0;

/// How far a wheel's pixel moves a menu that has no scrollers: `iced_aw`'s
/// own `ScrollSpeed::pixel` (as [`AW_LINE`]).
const AW_PIXEL: f32 = 1.0;

/// How near an edge a row's edge still counts as at it.
const EDGE: f32 = crate::scale::WHOLE;

/// A menu's scrollers as the theme states them: `menu.scroller`'s height
/// and fill, `menu.scroller_arrow`'s size, pen and colour, and the arrow's
/// shape, `marks.arrow`.
#[derive(Clone, Debug)]
pub(super) struct Scrollers {
    /// A scroller's height: `menu.scroller(NONE).min_size[1]`.
    height: f32,
    /// `menu.scroller(NONE)`'s own fill where it states one; else the
    /// menu's ground, the panel's fill, shows under the arrow (K1005: no
    /// fill of its own).
    fill: Option<Color>,
    /// The arrow pointing down and the one pointing up, where the theme
    /// states `marks.arrow` and the arrow's size.
    arrows: Option<[Written; 2]>,
    /// The arrow's colour and opacity where stated.
    paint: MarkPaint,
    /// The arrow's size where stated, for the renderer's own chevron.
    size: Option<f32>,
    /// How often the pointer resting on a scroller scrolls the rows a step:
    /// `menu.scroll_step_ms`. `None` where the theme states no such time:
    /// the resting pointer scrolls nothing, and the wheel and the keys still
    /// move the menu.
    every: Option<Duration>,
}

impl Scrollers {
    /// The scrollers of `r`'s menus where it states `menu.interaction`
    /// `QMenu` (`qt`) and a scroller's height above 0; `None` elsewhere.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where `menu.scroller(NONE)` states a fill iced
    /// cannot paint.
    pub(super) fn of(r: &ResolvedTheme, qt: bool) -> Mapped<Option<Self>> {
        if !qt {
            return Ok(None);
        }
        let part = r.menu.scroller(WidgetState::NONE);
        let Some(height) = part.min_size[1].filter(|h| h.is_finite() && *h > 0.0) else {
            return Ok(None);
        };
        let fill = crate::fill_of(&part, "menu.scroller(NONE).fill")?.filter(|fill| fill.a > 0.0);
        let arrow = r.menu.scroller_arrow(WidgetState::NONE);
        let arrows = r.marks.arrow.as_ref().and_then(|shape| {
            let down = Written::of(shape, &arrow, Turn::Down).ok()?;
            let up = Written::of(shape, &arrow, Turn::Up).ok()?;
            Some([down, up])
        });
        let size = Some(arrow.size).filter(|size| {
            arrow.stated.contains(IconStated::SIZE) && size.is_finite() && *size > 0.0
        });
        Ok(Some(Self {
            height,
            fill,
            arrows,
            paint: MarkPaint::of(&arrow),
            size,
            every: (r.menu.scroll_step_ms)
                .filter(|ms| *ms > 0)
                .map(|ms| Duration::from_millis(u64::from(ms))),
        }))
    }

    /// The arrow of the scroller laid at `rect`, the top one's where `up`,
    /// where the theme states its shape, and the point it is drawn centred
    /// on: the box's centre, the arrow's square centred in the box, as
    /// K1005's chevrons lie (the top one from 6 to 10.5 in its box from 4
    /// to 14, K42's arrow in its square of 10).
    fn arrow(&self, rect: Rectangle, up: bool) -> (Option<&Written>, Point) {
        let written = (self.arrows.as_ref()).map(|[down, upward]| if up { upward } else { down });
        (written, rect.center())
    }
}

/// A scrolled menu as its last layout laid it, in the menu's coordinates:
/// y from its outer top edge, before the scroll.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Laid {
    /// The menu's height, cut to its window.
    height: f32,
    /// How far its rows scroll at most.
    end: f32,
    /// Each entry's top and bottom, the panel's top padding and line above
    /// the first.
    spans: Vec<(f32, f32)>,
    /// The panel's padding and line above and below the rows.
    pads: [f32; 2],
    /// The scrollers' height, where the theme states `QMenu`'s.
    reach: Option<f32>,
    /// How often a resting pointer steps the rows ([`Scrollers`]).
    every: Option<Duration>,
    /// The part of the rows' view a page key turns them by, where it is
    /// [`Scroll::turn`]'s: [`page_scroll`].
    turn: Option<f32>,
}

/// The part of its view Page Up and Page Down scroll a menu of `r` by:
/// `menu.page_scroll`. `None` where the theme states no such part:
/// [`Scroll::turn`] moves nothing, and the wheel and the other keys still
/// move the menu.
pub(super) fn page_scroll(r: &ResolvedTheme) -> Option<f32> {
    r.menu
        .page_scroll
        .filter(|part| part.is_finite() && *part > 0.0)
}

impl Laid {
    /// Whether rows scrolled `offset` show the top scroller (`up`) or the
    /// bottom one: the top one once they have scrolled, the bottom one until
    /// they reach their end (kde-more.md K1005); none without scrollers.
    fn shown(&self, offset: f32, up: bool) -> bool {
        self.reach.is_some()
            && if up {
                offset > EDGE
            } else {
                offset < self.end - EDGE
            }
    }

    /// The lines a row is brought to, from the menu's top: with scrollers
    /// a scroller's height from the menu's outer edges, the panel's margin
    /// not counted (kde-more.md K1005: a row ends at 589 of 599, starts at
    /// 10); without, the rows' view's edges.
    fn lines(&self) -> (f32, f32) {
        let [above, below] = self.pads;
        match self.reach {
            Some(reach) => (reach, self.height - reach),
            None => (above, self.height - below),
        }
    }

    /// The part of the menu the rows show in at `offset`: inside the
    /// panel's margin and the scrollers shown, from the menu's top.
    fn view(&self, offset: f32) -> (f32, f32) {
        let [above, below] = self.pads;
        let mut top = above;
        let mut bottom = self.height - below;
        if let Some(reach) = self.reach {
            if self.shown(offset, true) {
                top += reach;
            }
            if self.shown(offset, false) {
                bottom -= reach;
            }
        }
        (top, bottom.max(top))
    }

    /// The rows' scroll after a scroller's step from `offset`, down or up
    /// (kde-more.md K1005): down, the first row whose bottom lies past the
    /// bottom line ([`Self::lines`]) ends at it, the menu's end where none
    /// does; up, the last row whose top lies before the top line starts at
    /// it, the menu's start where none does. So the first step moves only as
    /// far as brings a row's edge to its line (K1005: 24 at 1 and 5 at 2
    /// down, 1 at 1 and 11 at 2 up), each later one a row.
    fn step(&self, offset: f32, down: bool) -> f32 {
        let (top, bottom) = self.lines();
        if down {
            let edge = offset + bottom;
            let to = match self.spans.iter().find(|(_, end)| *end > edge + EDGE) {
                Some((_, end)) => end - bottom,
                None => self.end,
            };
            to.max(offset).min(self.end)
        } else {
            let edge = offset + top;
            let to = match self
                .spans
                .iter()
                .rev()
                .find(|(start, _)| *start < edge - EDGE)
            {
                Some((start, _)) => start - top,
                // The line at the menu's top edge: the clamp below takes
                // the rows to their start.
                None => offset - edge,
            };
            to.min(offset).max(0.0)
        }
    }

    /// The scroll from `offset` that shows the entry at `index` between the
    /// lines ([`Self::lines`]): a key's reveal stops where a scroller's
    /// step stops (kde-more.md K1005, K1092: Down past the view moves 24
    /// the first time at 1, 5 at 2, then 29), clamped at the ends; as it is
    /// where the entry lies between them already.
    fn reveal(&self, offset: f32, index: usize) -> f32 {
        let Some((start, end)) = self.spans.get(index).copied() else {
            return offset;
        };
        let (top, bottom) = self.lines();
        let to = if start - offset < top {
            start - top
        } else if end - offset > bottom {
            end - bottom
        } else {
            offset
        };
        to.clamp(0.0, self.end)
    }

    /// Page Down (`forward`) or Page Up from `offset` (kde-more.md K1090,
    /// K1091): the entry under the middle of the bottom scroller's first
    /// pixel row (`height − reach`), or of the top one's last
    /// (`reach − 1`), and where `enabled` says a key can make it current,
    /// the scroll that brings its top to the scroller's height under the
    /// menu's outer top edge where the top scroller is shown, else to that
    /// edge, or its bottom to the scroller's height over the outer bottom
    /// edge where the bottom scroller is shown, else to that edge; clamped.
    /// `None` without scrollers; `Some(None)` where no entry lies there or a
    /// key cannot make it current (a separator, a heading, a disabled row:
    /// not measured), the scroll as it is.
    fn page(
        &self,
        offset: f32,
        forward: bool,
        enabled: impl Fn(usize) -> bool,
    ) -> Option<Option<(usize, f32)>> {
        let reach = self.reach?;
        let at = offset
            + if forward {
                self.height - reach + 0.5
            } else {
                reach - 0.5
            };
        let Some(index) = (self.spans.iter()).position(|(start, end)| *start <= at && at < *end)
        else {
            return Some(None);
        };
        let Some((start, end)) = self.spans.get(index).copied().filter(|_| enabled(index)) else {
            return Some(None);
        };
        let to = if forward {
            if self.shown(offset, true) {
                start - reach
            } else {
                start
            }
        } else if self.shown(offset, false) {
            end - (self.height - reach)
        } else {
            end - self.height
        };
        Some(Some((index, to.clamp(0.0, self.end))))
    }
}

/// The pointer resting on a scroller: the bottom one (`down`) or the top
/// one, since when, and the steps it has made.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hover {
    down: bool,
    since: Instant,
    done: u32,
}

/// What a context menu keeps of its scroll from frame to frame, kept with
/// its open state, so a menu opened again starts at its top
/// ([`super::ContextWait::closed`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Scroll {
    /// How far the rows are scrolled.
    offset: f32,
    /// The menu as last laid, where it is taller than its window.
    laid: Option<Laid>,
    hover: Option<Hover>,
    /// The wheel's turn short of a whole line.
    turned: f32,
    /// The scrollers shown, top and bottom, as last laid, in the window.
    boxes: [Option<Rectangle>; 2],
}

impl Scroll {
    /// Whether `point`, where the menu is laid out, lies on a scroller
    /// shown.
    pub(super) fn on_scroller(&self, point: Point) -> bool {
        self.boxes.iter().flatten().any(|b| b.contains(point))
    }

    /// The rows scrolled to `to`; whether they moved.
    fn go(&mut self, to: f32) -> bool {
        if !to.is_finite() {
            return false;
        }
        let moved = (to - self.offset).abs() > EDGE;
        self.offset = to;
        moved
    }

    /// The scroll that shows the entry at `index` ([`Laid::reveal`]);
    /// whether the rows moved.
    pub(super) fn reveal(&mut self, index: usize) -> bool {
        let to = match &self.laid {
            Some(laid) => laid.reveal(self.offset, index),
            None => return false,
        };
        self.go(to)
    }

    /// The rows at their start (Home: kde-more.md K1092); whether they
    /// moved.
    pub(super) fn go_start(&mut self) -> bool {
        self.laid.is_some() && self.go(0.0)
    }

    /// The rows at their end (End: kde-more.md K1092); whether they moved.
    pub(super) fn go_end(&mut self) -> bool {
        let to = match &self.laid {
            Some(laid) => laid.end,
            None => return false,
        };
        self.go(to)
    }

    /// Page Down (`forward`) or Page Up in a menu that scrolls by its
    /// scrollers ([`Laid::page`]): the entry it makes current, the rows
    /// scrolled for it; `Some(None)` where it makes none; `None` where the
    /// menu has no scrollers or fits its window.
    pub(super) fn page(
        &mut self,
        forward: bool,
        enabled: impl Fn(usize) -> bool,
    ) -> Option<Option<usize>> {
        let paged = self.laid.as_ref()?.page(self.offset, forward, enabled)?;
        Some(paged.map(|(index, to)| {
            let _ = self.go(to);
            index
        }))
    }

    /// The rows `menu.page_scroll` of their view further down, or up, as
    /// GTK's page keys turn them (gnome-rows.md GN-89.15), and as they are
    /// where the theme states no part; whether they moved.
    pub(super) fn turn(&mut self, down: bool) -> bool {
        let Some(laid) = &self.laid else {
            return false;
        };
        let Some(part) = laid.turn else {
            return false;
        };
        let (top, bottom) = laid.view(self.offset);
        let page = (bottom - top) * part;
        let by = if down { page } else { -page };
        let to = (self.offset + by).clamp(0.0, laid.end.max(0.0));
        self.go(to)
    }

    /// A scroller's step down or up ([`Laid::step`]); whether the rows
    /// moved.
    fn step(&mut self, down: bool) -> bool {
        let to = match &self.laid {
            Some(laid) => laid.step(self.offset, down),
            None => return false,
        };
        self.go(to)
    }

    /// The wheel turned by `delta` over the menu: with scrollers a step a
    /// whole line, the rest kept for the next turn, and a turn by pixels by
    /// them (a touchpad's: not measured); without, as `iced_aw`'s `Menu`
    /// scrolls ([`AW_LINE`], [`AW_PIXEL`]). Whether the rows moved.
    fn wheel(&mut self, delta: mouse::ScrollDelta) -> bool {
        let Some((end, scrollers)) = self.laid.as_ref().map(|l| (l.end, l.reach.is_some())) else {
            return false;
        };
        let by = |offset: f32, points: f32| (offset - points).clamp(0.0, end);
        match delta {
            mouse::ScrollDelta::Lines { y, .. } if scrollers => {
                if !y.is_finite() {
                    return false;
                }
                self.turned += y;
                let whole = self.turned.trunc();
                self.turned -= whole;
                // A turn towards the rows' start, a positive y, scrolls up.
                let down = whole < 0.0;
                let mut left = whole.abs();
                let mut moved = false;
                while left >= 1.0 {
                    if !self.step(down) {
                        break;
                    }
                    moved = true;
                    left -= 1.0;
                }
                moved
            }
            mouse::ScrollDelta::Lines { y, .. } => self.go(by(self.offset, y * AW_LINE)),
            mouse::ScrollDelta::Pixels { y, .. } if scrollers => self.go(by(self.offset, y)),
            mouse::ScrollDelta::Pixels { y, .. } => self.go(by(self.offset, y * AW_PIXEL)),
        }
    }

    /// The pointer on the bottom scroller (`down`) or the top one at `now`:
    /// a step each `menu.scroll_step_ms` since it came there, none where the
    /// theme states no such time. Whether the rows moved, and when the next
    /// step is due.
    fn hover(&mut self, down: bool, now: Instant) -> (bool, Option<Instant>) {
        let Some(every) = self.laid.as_ref().and_then(|laid| laid.every) else {
            return (false, None);
        };
        let (since, mut done) = match self.hover {
            Some(hover) if hover.down == down => (hover.since, hover.done),
            _ => (now, 0),
        };
        let gone = now.saturating_duration_since(since).as_secs_f64();
        // `as` saturates: a count past `u32::MAX` steps is not reached.
        let due = (gone / every.as_secs_f64()).floor() as u32;
        let mut moved = false;
        while done < due {
            if !self.step(down) {
                break;
            }
            moved = true;
            done = done.saturating_add(1);
        }
        self.hover = Some(Hover { down, since, done });
        let next = every
            .checked_mul(done.saturating_add(1))
            .and_then(|after| since.checked_add(after));
        (moved, next)
    }

    /// The scrollers shown, top and bottom, of the menu laid at `bounds` in
    /// the window, inside the panel's side padding and line `inset`.
    fn boxes_at(&self, bounds: Rectangle, [left, right]: [f32; 2]) -> [Option<Rectangle>; 2] {
        let Some(laid) = &self.laid else {
            return [None, None];
        };
        let Some(reach) = laid.reach else {
            return [None, None];
        };
        let [above, below] = laid.pads;
        let at = |up: bool, y: f32| {
            laid.shown(self.offset, up).then(|| Rectangle {
                x: bounds.x + left,
                y,
                width: (bounds.width - left - right).max(0.0),
                height: reach,
            })
        };
        [
            at(true, bounds.y + above),
            at(false, bounds.y + laid.height - below - reach),
        ]
    }
}

/// The rows of a context menu's panel, one under the other, the panel's top
/// and bottom padding and line (`pads`) above and below them, as a column
/// lays them; where they are taller than the window, cut to it and
/// scrolled.
///
/// Where the theme states `QMenu`'s scrollers ([`Scrollers`]; kde-breeze),
/// as a `QMenu` scrolls (kde-more.md K823, K1005, K1090 to K1092): the menu
/// is one pixel less high than its window, the rows scroll with no bar, the
/// top scroller shown once they have scrolled and the bottom one until they
/// reach their end, each `menu.scroller`'s height high inside the panel's
/// padding and line, the rows' painting cut where it lies, the menu's
/// ground (`menu.scroller`'s fill, else the panel's) under the arrow
/// (`marks.arrow` at `menu.scroller_arrow`'s size and colour, else the
/// renderer's chevron) centred in it, pointing the way it scrolls. A step
/// brings the next hidden row's edge to the scroller's height from the
/// menu's outer edge ([`Laid::step`]); the pointer resting on a scroller
/// scrolls a step every `menu.scroll_step_ms`, a wheel's line a step; a row under a
/// scroller is not under the pointer, and a press or a release on a
/// scroller goes to no row. Elsewhere the menu is cut to its window and
/// scrolled by the wheel as `iced_aw`'s `Menu` scrolls. The keys are the
/// menu's ([`super::ContextLed`]): a key that makes a row past the view
/// current scrolls it in ([`Laid::reveal`]), Home and End go to the ends,
/// and with scrollers Page Down and Page Up as [`Laid::page`] has them.
pub(super) struct ScrolledRows<'a, Message, Renderer> {
    pub(super) rows: Vec<Element<'a, Message, Theme, Renderer>>,
    pub(super) pads: [f32; 2],
    pub(super) look: Rc<MenuLook>,
    pub(super) scrollers: Option<Rc<Scrollers>>,
    pub(super) spots: Spots,
    /// How many menus lie above this one ([`super::Shared::depth`]).
    pub(super) depth: usize,
    pub(super) scroll: Rc<RefCell<Scroll>>,
}

impl<Message, Renderer> ScrolledRows<'_, Message, Renderer> {
    /// The rows' view at `bounds`, where the rows are scrolled: the part of
    /// the menu they show in ([`Laid::view`]).
    fn view(&self, bounds: Rectangle) -> Option<Rectangle> {
        let scroll = self.scroll.try_borrow().ok()?;
        let laid = scroll.laid.as_ref()?;
        let (top, bottom) = laid.view(scroll.offset);
        Some(Rectangle {
            y: bounds.y + top,
            height: bottom - top,
            ..bounds
        })
    }

    /// `cursor` as the rows meet it: away where the rows are scrolled and
    /// it lies outside their view or on a scroller.
    fn for_rows(&self, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Cursor {
        match self.view(bounds) {
            Some(view) if !cursor.is_over(view) => mouse::Cursor::Unavailable,
            _ => cursor,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for ScrolledRows<'_, Message, Renderer>
where
    Renderer: text::Renderer<Font = iced_core::Font> + svg::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn children(&self) -> Vec<Tree> {
        self.rows.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.rows);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let max = limits.max();
        // Each row its own height, however many there are.
        let free = layout::Limits::new(Size::ZERO, Size::new(max.width, f32::INFINITY));
        let [above, below] = self.pads;
        let mut y = above;
        let mut width: f32 = 0.0;
        let mut nodes = Vec::with_capacity(self.rows.len());
        for (row, state) in self.rows.iter_mut().zip(&mut tree.children) {
            let node = row.as_widget_mut().layout(state, renderer, &free);
            let size = node.size();
            width = width.max(size.width);
            nodes.push(node.move_to(Point::new(0.0, y)));
            y += size.height;
        }
        let natural = y + below;
        let reach = self.scrollers.as_ref().map(|s| s.height);
        let height = match reach {
            Some(_) => max.height - SHORT_OF_WINDOW,
            None => max.height,
        }
        .max(0.0);
        let Ok(mut scroll) = self.scroll.try_borrow_mut() else {
            return layout::Node::with_children(Size::new(width, natural), nodes);
        };
        if !(height.is_finite() && natural > height + EDGE) {
            *scroll = Scroll::default();
            return layout::Node::with_children(Size::new(width, natural), nodes);
        }
        let end = natural - height;
        scroll.offset = scroll.offset.clamp(0.0, end);
        scroll.laid = Some(Laid {
            height,
            end,
            spans: (nodes.iter())
                .map(|node| {
                    let b = node.bounds();
                    (b.y, b.y + b.height)
                })
                .collect(),
            pads: self.pads,
            reach,
            every: self.scrollers.as_ref().and_then(|s| s.every),
            turn: self.look.page_scroll,
        });
        let up = -scroll.offset;
        let nodes = nodes
            .into_iter()
            .map(|node| node.translate(iced_core::Vector::new(0.0, up)))
            .collect();
        layout::Node::with_children(Size::new(width, height), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((row, state), layout) in self
                .rows
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                row.as_widget_mut()
                    .operate(state, layout, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => Instant::now(),
        };
        let moved = match self.scroll.try_borrow_mut() {
            Ok(mut scroll) if scroll.laid.is_some() => {
                let boxes = scroll.boxes_at(bounds, self.look.inset);
                scroll.boxes = boxes;
                let mut moved = false;
                if let Event::Mouse(mouse::Event::WheelScrolled { delta }) = event
                    && cursor.is_over(bounds)
                {
                    moved |= scroll.wheel(*delta);
                    shell.capture_event();
                }
                let [top, bottom] = scroll.boxes;
                let on = cursor.position().and_then(|point| {
                    if bottom.is_some_and(|b| b.contains(point)) {
                        Some(true)
                    } else if top.is_some_and(|b| b.contains(point)) {
                        Some(false)
                    } else {
                        None
                    }
                });
                match on {
                    Some(down) => {
                        let (stepped, next) = scroll.hover(down, now);
                        moved |= stepped;
                        if let Some(next) = next {
                            shell.request_redraw_at(next);
                        }
                    }
                    None => scroll.hover = None,
                }
                let boxes = scroll.boxes_at(bounds, self.look.inset);
                scroll.boxes = boxes;
                moved
            }
            _ => false,
        };
        if moved {
            shell.invalidate_layout();
            shell.request_redraw();
        }
        let cursor = self.for_rows(bounds, cursor);
        // The rows are drawn with the window's pointer as they meet it.
        let pointer = self.spots.borrow().pointer;
        self.spots.borrow_mut().pointer = self.for_rows(bounds, pointer);
        for ((row, state), layout) in self
            .rows
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            row.as_widget_mut().update(
                state, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        self.spots.borrow_mut().pointer = pointer;
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let cursor = self.for_rows(layout.bounds(), cursor);
        self.rows
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((row, state), layout)| {
                row.as_widget()
                    .mouse_interaction(state, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let view = self.view(bounds);
        let shown = match view {
            Some(view) => view.intersection(viewport),
            None => bounds.intersection(viewport),
        };
        let Some(shown) = shown else {
            return;
        };
        // A row the view does not reach is not drawn, as a column draws
        // none outside its viewport; the panel is painted by the first row
        // drawn.
        let rows_cursor = self.for_rows(bounds, cursor);
        let clip = if view.is_some() { shown } else { *viewport };
        for ((row, state), layout) in self
            .rows
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .filter(|(_, layout)| layout.bounds().intersects(&shown))
        {
            row.as_widget()
                .draw(state, renderer, theme, style, layout, rows_cursor, &clip);
        }
        if view.is_some() {
            self.draw_scrollers(renderer, theme, style, bounds);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: iced_core::Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        overlay::from_children(
            &mut self.rows,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<Message, Renderer> ScrolledRows<'_, Message, Renderer>
where
    Renderer: text::Renderer<Font = iced_core::Font> + svg::Renderer,
{
    /// The scrollers shown of the menu laid at `bounds`, moved with the
    /// panel laid as a window (rule WIN), each in a layer after the rows':
    /// the menu's ground over the rows under it, and the arrow centred in
    /// it.
    fn draw_scrollers(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        bounds: Rectangle,
    ) {
        let Some(scrollers) = &self.scrollers else {
            return;
        };
        let boxes = match self.scroll.try_borrow() {
            Ok(scroll) => scroll.boxes_at(bounds, self.look.inset),
            Err(_) => return,
        };
        let (shift, window, cut, opacity) = match self.spots.try_borrow() {
            Ok(record) => (
                record.moves.get(self.depth).copied().flatten(),
                record.menus.get(self.depth).copied().flatten(),
                record.cuts.get(self.depth).copied().flatten(),
                record.opacities.get(self.depth).copied().flatten(),
            ),
            Err(_) => (None, None, None, None),
        };
        let shown = ShownScrollers {
            scrollers: Rc::clone(scrollers),
            look: Rc::clone(&self.look),
            boxes: boxes.map(|rect| match (rect, shift) {
                (Some(rect), Some(shift)) => Some(shift.shown(rect)),
                _ => rect,
            }),
            window,
            cut,
        };
        shown.paint(renderer, theme, style.text_color, opacity);
        let drawings = (self.spots.try_borrow().ok()).and_then(|record| record.drawings.clone());
        if let Some(drawings) = drawings {
            (drawings.borrow_mut()).push(Kept::scrollers(self.depth, shown));
        }
    }
}

/// A scrolled menu's scrollers as one frame draws them.
pub(super) struct ShownScrollers {
    scrollers: Rc<Scrollers>,
    look: Rc<MenuLook>,
    /// The top one's box and the bottom one's, where each is shown.
    boxes: [Option<Rectangle>; 2],
    /// The menu's panel, laid as a window.
    window: Option<Rectangle>,
    cut: Option<Cut>,
}

impl ShownScrollers {
    /// Paints them, at `opacity` where their menu fades, an arrow whose
    /// colour the theme does not state in `text_color`.
    pub(super) fn paint<Renderer>(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        text_color: Color,
        opacity: Option<f32>,
    ) where
        Renderer: text::Renderer<Font = iced_core::Font> + svg::Renderer,
    {
        let text_color = match opacity {
            Some(opacity) => text_color.scale_alpha(opacity),
            None => text_color,
        };
        at_opacity(opacity, || self.paint_in(renderer, theme, text_color));
    }

    fn paint_in<Renderer>(&self, renderer: &mut Renderer, theme: &Theme, text_color: Color)
    where
        Renderer: text::Renderer<Font = iced_core::Font> + svg::Renderer,
    {
        let scrollers = &*self.scrollers;
        let ground = match scrollers.fill {
            Some(fill) => Background::Color(fill),
            None => {
                crate::toolkit::styles::aw::menu_from(&self.look.source)(
                    theme,
                    iced_aw::style::Status::Active,
                )
                .menu_background
            }
        };
        let text = self
            .look
            .labels
            .first()
            .copied()
            .flatten()
            .map_or(text_color, ink);
        let color = scrollers.paint.over(text);
        let [top, bottom] = self.boxes;
        for (up, rect) in [(true, top), (false, bottom)] {
            let Some(rect) = rect else {
                continue;
            };
            let window = self.window.unwrap_or(rect);
            unroll::drawn(self.cut, renderer, window, rect, |renderer| {
                let (quad, ground) = faded((
                    renderer::Quad {
                        bounds: rect,
                        ..renderer::Quad::default()
                    },
                    ground,
                ));
                renderer.fill_quad(quad, ground);
                let (written, centre) = scrollers.arrow(rect, up);
                match written {
                    Some(arrow) => {
                        arrow.draw(renderer, centre, color, scrollers.paint.opacity, rect);
                    }
                    None => {
                        let side = scrollers.size.unwrap_or(renderer.default_size().0);
                        renderer.fill_text(
                            text::Text {
                                content: if up {
                                    Renderer::SCROLL_UP_ICON
                                } else {
                                    Renderer::SCROLL_DOWN_ICON
                                }
                                .to_string(),
                                bounds: Size::new(side, side),
                                size: Pixels(side),
                                line_height: text::LineHeight::default(),
                                font: Renderer::ICON_FONT,
                                align_x: text::Alignment::Center,
                                align_y: alignment::Vertical::Center,
                                shaping: text::Shaping::Basic,
                                wrapping: text::Wrapping::None,
                            },
                            centre,
                            color,
                            rect,
                        );
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests;
