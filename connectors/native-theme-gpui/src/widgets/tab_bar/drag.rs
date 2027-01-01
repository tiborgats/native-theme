//! A movable bar's drag ([`TabBar::on_reorder`](super::TabBar::on_reorder))
//! under `tab.interaction` `QTabBar` (native-theme `TabInteraction::QTabBar`,
//! "A drag"; kde-more.md K1175, K1178 to K1180, K1228, K1229): where the drag
//! starts, when the dragged tab swaps places with a neighbour, how the
//! neighbour and the released tab slide into their slots over
//! `timings.tab_slide`, and which of them shows the focus line. The
//! positions are logical pixels of the window, as the last frame laid the
//! tabs out; the times the executor's.

use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Entity, EntityId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, Styled as _, Window, canvas,
    point, px,
};

use super::TabReorder;
use crate::widgets::frame::Motion;
use crate::widgets::underline::Underline;

/// gpui's own drag start, where the theme states no distance
/// (`timings.drag_threshold_px` `None`): a move of more than 2 px from the
/// press, along a straight line (gpui 0.3.0 and gpui-fast 0.1.24
/// `src/elements/div.rs`, `DRAG_THRESHOLD`, `magnitude()`).
const TOOLKIT_DRAG_THRESHOLD: f32 = 2.0;

/// Where a press becomes a drag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum DragStart {
    /// KDE's rule: the pointer more than this many logical px from the
    /// press, as the Manhattan length |dx| + |dy| (native-theme
    /// `UiTimings::drag_threshold_px`; kde-more.md K544, K565, K566, K724).
    Manhattan(f32),
    /// gpui's own ([`TOOLKIT_DRAG_THRESHOLD`]).
    Toolkit,
}

impl DragStart {
    /// The rule `stated` gives (`timings.drag_threshold_px`): KDE's where it
    /// is a finite length of 0 or more, else gpui's own.
    pub(super) fn of(stated: Option<f32>) -> Self {
        match stated {
            Some(distance) if distance.is_finite() && distance >= 0.0 => Self::Manhattan(distance),
            _ => Self::Toolkit,
        }
    }

    /// Whether the pointer `dx` and `dy` from the press starts a drag.
    fn passed(self, dx: f32, dy: f32) -> bool {
        match self {
            Self::Manhattan(distance) => dx.abs() + dy.abs() > distance,
            Self::Toolkit => dx.hypot(dy) > TOOLKIT_DRAG_THRESHOLD,
        }
    }
}

/// A tab's slot as the bar lays it, its left edge and its width.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slot {
    left: f32,
    width: f32,
}

impl Slot {
    fn right(self) -> f32 {
        self.left + self.width
    }

    fn middle(self) -> f32 {
        self.left + self.width / 2.0
    }

    /// Whether the column at `x` lies in the slot.
    fn holds(self, x: f32) -> bool {
        x >= self.left && x < self.right()
    }
}

/// The tab whose slot holds the column at `x`, of `slots` by index.
fn tab_at(slots: &[Option<Slot>], x: f32) -> Option<usize> {
    slots
        .iter()
        .position(|slot| slot.is_some_and(|slot| slot.holds(x)))
}

/// The slots after the tabs at `a` and `b`, side by side, swap places, each
/// index then holding the other's tab: the one of the two further left
/// keeps its left edge, the other stands the gap between them further on,
/// each as wide as its new tab.
fn swap_slots(slots: &mut [Option<Slot>], a: usize, b: usize) {
    let (Some(Some(at_a)), Some(Some(at_b))) = (slots.get(a).copied(), slots.get(b).copied())
    else {
        return;
    };
    let ((first, first_slot), (second, second_slot)) = if at_a.left <= at_b.left {
        ((a, at_a), (b, at_b))
    } else {
        ((b, at_b), (a, at_a))
    };
    let gap = second_slot.left - first_slot.right();
    // The first place takes the second tab's width, and the second the
    // first's.
    let first_now = Slot {
        left: first_slot.left,
        width: second_slot.width,
    };
    let second_now = Slot {
        left: first_now.right() + gap,
        width: first_slot.width,
    };
    if let Some(slot) = slots.get_mut(first) {
        *slot = Some(first_now);
    }
    if let Some(slot) = slots.get_mut(second) {
        *slot = Some(second_now);
    }
}

/// A tab sliding into its slot: drawn `from` px off it at `start`, the
/// offset falling to 0 by `motion`, at once where there is none.
#[derive(Clone, Copy, Debug)]
struct Slide {
    tab: usize,
    from: f32,
    start: Instant,
    motion: Option<Motion>,
}

impl Slide {
    /// How far off its slot the tab is drawn at `now`: nothing once the
    /// slide has no motion.
    fn offset(&self, now: Instant) -> f32 {
        match self.motion {
            Some(motion) => {
                let passed = motion.passed(now.saturating_duration_since(self.start));
                self.from * (1.0 - motion.curve(passed))
            }
            None => 0.0,
        }
    }

    /// Whether the tab stands in its slot at `now`.
    fn ended(&self, now: Instant) -> bool {
        self.motion
            .is_none_or(|motion| motion.passed(now.saturating_duration_since(self.start)) >= 1.0)
    }
}

/// The left press on a tab that a move may turn into a drag.
#[derive(Clone, Copy, Debug)]
struct Press {
    tab: usize,
    at: (f32, f32),
}

/// Which line the dragged tab's picture shows (K1229), as the bar stood at
/// the drag's start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Picture {
    /// The line the tab had in place then.
    Own,
    /// The full line: no tab stood at the bar's column 1.
    Full,
    /// None: another tab stood there.
    None,
}

/// The drag under way.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dragged {
    /// The dragged tab's index now, swaps counted.
    pub(super) tab: usize,
    /// The pointer's x at the press, and now.
    press_x: f32,
    pointer_x: f32,
    /// The dragged tab's left edge at the drag's start, less what the
    /// pointer had moved by then, and its width.
    start_left: f32,
    width: f32,
    /// Which line its picture shows.
    pub(super) picture: Picture,
    /// That line, taken in the first frame of the drag and unchanged until
    /// the release (K1229); `None` until then.
    pub(super) line: Option<Option<Underline>>,
}

impl Dragged {
    /// The dragged tab's left edge as drawn: where it stood at the press,
    /// moved with the pointer (K1175: at +20 px its line 20 px on).
    fn drawn_left(&self) -> f32 {
        self.start_left + (self.pointer_x - self.press_x)
    }
}

/// A movable bar's drag and its tabs' slides, kept from frame to frame.
#[derive(Debug, Default)]
pub(super) struct Moving {
    press: Option<Press>,
    pub(super) drag: Option<Dragged>,
    slides: Vec<Slide>,
    /// The tab the release slides, while it slides.
    released: Option<usize>,
    /// The slots by index, as the last frame laid them, swaps counted.
    slots: Vec<Option<Slot>>,
    /// The bar's left edge, as the last frame laid it.
    bar_left: Option<f32>,
    /// By index, the number each tab's kept state goes by (its focus, its
    /// clicks, its line's clock), which a swap moves with its tab.
    order: Vec<usize>,
    /// The labels the bar last showed, in the order the swaps since asked
    /// the application for.
    labels: Vec<SharedString>,
    /// `order` before those swaps, where there is one.
    before: Option<Vec<usize>>,
    /// Whether the released tab's line was hidden in the frame before.
    pub(super) line_hidden: bool,
}

impl Moving {
    /// The bar about to draw the tabs labelled `labels`: where the swaps
    /// since the last frame asked for another order (the application did not
    /// move its tab) or the number of tabs changed, the drag and the slides
    /// end, every tab in its slot.
    pub(super) fn shows(&mut self, labels: Vec<SharedString>) {
        let before = self.before.take();
        let differs = match before {
            Some(_) => self.labels != labels,
            None => self.labels.len() != labels.len(),
        };
        if differs {
            self.stop();
            if let Some(before) = before {
                self.order = before;
            }
        }
        // The last places go with the tabs closed, whatever numbers the swaps
        // left there; a tab opened takes the smallest number no tab has.
        let total = labels.len();
        self.order.truncate(total);
        while self.order.len() < total {
            let unused = (0..total).find(|number| !self.order.contains(number));
            let Some(unused) = unused else { break };
            self.order.push(unused);
        }
        self.labels = labels;
    }

    /// No press, no drag and no slide: every tab in its slot.
    pub(super) fn stop(&mut self) {
        self.press = None;
        self.drag = None;
        self.slides.clear();
        self.released = None;
        self.slots.clear();
        self.line_hidden = false;
    }

    /// The number the kept state of the tab at `ix` goes by.
    pub(super) fn number(&self, ix: usize) -> usize {
        self.order.get(ix).copied().unwrap_or(ix)
    }

    /// A left press on the tab at `tab`, the pointer at `at`.
    pub(super) fn press(&mut self, tab: usize, at: (f32, f32)) {
        self.press = Some(Press { tab, at });
    }

    /// Whether a press or a drag waits for the pointer.
    fn tracking(&self) -> bool {
        self.press.is_some() || self.drag.is_some()
    }

    /// The slot of the tab at `ix` laid with its left edge at `left`,
    /// `width` wide; `total` tabs in the bar.
    fn lay(&mut self, ix: usize, total: usize, left: f32, width: f32) {
        self.slots.resize(total, None);
        if let Some(slot) = self.slots.get_mut(ix) {
            *slot = Some(Slot { left, width });
        }
    }

    /// The bar laid with its left edge at `left`.
    fn lay_bar(&mut self, left: f32) {
        self.bar_left = Some(left);
    }

    /// The pointer moved to `at` with the left button held, at `now`: a
    /// press becomes a drag where `start` says so; a drag swaps the dragged
    /// tab with each neighbour whose middle its leading edge passes, the
    /// neighbour sliding by `slide` from where it is drawn into the dragged
    /// tab's old slot (K1178). The swaps made, as `(from, to)` of the
    /// dragged tab, in order.
    fn moved(
        &mut self,
        at: (f32, f32),
        start: DragStart,
        slide: Option<Motion>,
        rtl: bool,
        now: Instant,
    ) -> Vec<(usize, usize)> {
        if self.drag.is_none() {
            let Some(press) = self.press else {
                return Vec::new();
            };
            if !start.passed(at.0 - press.at.0, at.1 - press.at.1) {
                return Vec::new();
            }
            let Some(Some(slot)) = self.slots.get(press.tab).copied() else {
                return Vec::new();
            };
            let start_left = slot.left + self.slid(press.tab, now).unwrap_or_default();
            self.slides.retain(|s| s.tab != press.tab);
            self.released = None;
            self.line_hidden = false;
            self.drag = Some(Dragged {
                tab: press.tab,
                press_x: press.at.0,
                pointer_x: press.at.0,
                start_left,
                width: slot.width,
                picture: self.picture(press.tab),
                line: None,
            });
        }
        let mut swaps = Vec::new();
        let Some(drag) = self.drag.as_mut() else {
            return swaps;
        };
        drag.pointer_x = at.0;
        let drag = *drag;
        let mut tab = drag.tab;
        for _ in 0..self.slots.len() {
            let Some(neighbour) = self.passed(tab, drag.drawn_left(), drag.width, rtl) else {
                break;
            };
            self.swap(tab, neighbour, slide, now);
            swaps.push((tab, neighbour));
            tab = neighbour;
        }
        if let Some(drag) = self.drag.as_mut() {
            drag.tab = tab;
        }
        swaps
    }

    /// The neighbour of the tab at `tab` whose middle its leading edge has
    /// passed, drawn at `left`, `width` wide: the one to the right where
    /// its right edge lies past that one's middle, the one to the left
    /// where its left edge lies before it; to the right is the next index
    /// left to right, the one before it right to left.
    fn passed(&self, tab: usize, left: f32, width: f32, rtl: bool) -> Option<usize> {
        let slot = |ix: Option<usize>| {
            ix.and_then(|ix| Some((ix, self.slots.get(ix).copied().flatten()?)))
        };
        let (next, before) = (tab.checked_add(1), tab.checked_sub(1));
        let (right, left_of) = if rtl { (before, next) } else { (next, before) };
        if let Some((ix, slot)) = slot(right)
            && left + width > slot.middle()
        {
            return Some(ix);
        }
        if let Some((ix, slot)) = slot(left_of)
            && left < slot.middle()
        {
            return Some(ix);
        }
        None
    }

    /// How far off its slot the slide of the tab at `ix` draws it at `now`,
    /// where it has one.
    fn slid(&self, ix: usize, now: Instant) -> Option<f32> {
        self.slides
            .iter()
            .find(|s| s.tab == ix)
            .map(|s| s.offset(now))
    }

    /// The dragged tab at `tab` and its neighbour at `neighbour` swap
    /// places at `now`: the neighbour slides by `slide` from where it is
    /// drawn into the slot `tab`, the dragged tab's old one, and every kept
    /// index follows its tab.
    fn swap(&mut self, tab: usize, neighbour: usize, slide: Option<Motion>, now: Instant) {
        let slid = self.slid(neighbour, now).unwrap_or_default();
        let drawn = self
            .slots
            .get(neighbour)
            .copied()
            .flatten()
            .map(|slot| slot.left + slid);
        swap_slots(&mut self.slots, tab, neighbour);
        // The neighbour's own slide gives way to the new one; the dragged
        // tab has none.
        self.slides.retain(|s| s.tab != neighbour && s.tab != tab);
        if let (Some(drawn), Some(Some(slot))) = (drawn, self.slots.get(tab).copied()) {
            self.slides.push(Slide {
                tab,
                from: drawn - slot.left,
                start: now,
                motion: slide,
            });
        }
        if self.before.is_none() {
            self.before = Some(self.order.clone());
        }
        if tab < self.order.len() && neighbour < self.order.len() {
            self.order.swap(tab, neighbour);
        }
        if tab < self.labels.len() && neighbour < self.labels.len() {
            self.labels.swap(tab, neighbour);
        }
    }

    /// The left button came up at `now`: a drag ends and the dragged tab
    /// slides from where it is drawn into its slot, by `slide` over the
    /// share of its duration its distance is of its width (K1179); a press
    /// that started none ends.
    fn released(&mut self, slide: Option<Motion>, now: Instant) {
        self.press = None;
        let Some(drag) = self.drag.take() else {
            return;
        };
        let Some(Some(slot)) = self.slots.get(drag.tab).copied() else {
            return;
        };
        let from = drag.drawn_left() - slot.left;
        // A tab of no width has no share to scale by: it stands in its
        // slot at once.
        let motion = (drag.width > 0.0)
            .then(|| slide.and_then(|motion| motion.scaled(from.abs() / drag.width)))
            .flatten();
        self.slides.retain(|s| s.tab != drag.tab);
        self.slides.push(Slide {
            tab: drag.tab,
            from,
            start: now,
            motion,
        });
        self.released = Some(drag.tab);
        self.line_hidden = false;
    }

    /// How far off its slot the tab at `ix` is drawn at `now`: the dragged
    /// tab at the pointer, a sliding one by its slide; `None` where it
    /// stands in its slot.
    fn offset(&self, ix: usize, now: Instant) -> Option<f32> {
        if let Some(drag) = self.drag.filter(|drag| drag.tab == ix) {
            let slot = self.slots.get(ix).copied().flatten()?;
            return Some(drag.drawn_left() - slot.left);
        }
        self.slid(ix, now)
    }

    /// Whether the tab at `ix` is drawn over the others: the dragged tab,
    /// and the released one while it slides.
    pub(super) fn on_top(&self, ix: usize) -> bool {
        self.drag.is_some_and(|drag| drag.tab == ix) || self.released == Some(ix)
    }

    /// Whether a tab still slides at `now`.
    pub(super) fn sliding(&self, now: Instant) -> bool {
        self.slides.iter().any(|s| !s.ended(now))
    }

    /// The slides ended by `now` forgotten, and the released tab once its
    /// slide ends.
    pub(super) fn settle(&mut self, now: Instant) {
        self.slides.retain(|s| !s.ended(now));
        if let Some(tab) = self.released
            && !self.slides.iter().any(|s| s.tab == tab)
        {
            self.released = None;
            self.line_hidden = false;
        }
    }

    /// Which line the picture of the tab at `dragged` shows, by the bar as
    /// last laid out (K1229): its own where the tab at the bar's column 1 is
    /// the dragged one, the full line where no tab stands there, none where
    /// another does or the bar was never laid out.
    fn picture(&self, dragged: usize) -> Picture {
        let Some(left) = self.bar_left else {
            return Picture::None;
        };
        match tab_at(&self.slots, left + 1.0) {
            Some(tab) if tab == dragged => Picture::Own,
            Some(_) => Picture::None,
            None => Picture::Full,
        }
    }

    /// Whether the released tab, at `ix`, shows its line at `now` (K1229):
    /// where the tab under the left end of its drawn box is its own slot's.
    /// `None` where it is not the released tab or its slide has ended.
    pub(super) fn released_line(&self, ix: usize, now: Instant) -> Option<bool> {
        if self.released != Some(ix) {
            return None;
        }
        let slide = self.slides.iter().find(|s| s.tab == ix)?;
        if slide.ended(now) {
            return None;
        }
        let slot = self.slots.get(ix).copied().flatten()?;
        let left = slot.left + slide.offset(now);
        Some(tab_at(&self.slots, left) == Some(ix))
    }
}

/// A movable bar's tab in its slot, which it records as laid
/// ([`Moving::lay`]), drawn as far along from it as the drag and the slides
/// have it at `now` ([`Moving::offset`]), read from the slot this frame
/// lays, and over the other tabs where `over`: painted after the page, in
/// the layer the bar stands in and under that layer's popups, inside the
/// strip's mask, which gpui's `deferred` would drop (gpui 0.3.0 and
/// gpui-fast 0.1.25 `src/elements/deferred.rs`).
pub(super) struct Placed {
    tab: Option<AnyElement>,
    moving: Entity<Moving>,
    /// Its index, of how many.
    at: (usize, usize),
    now: Instant,
    over: bool,
}

impl Placed {
    /// `tab`, the tab at `at`'s index of its total, placed as `moving`'s drag
    /// and slides have it at `now`.
    pub(super) fn new(
        tab: impl IntoElement,
        at: (usize, usize),
        moving: &Entity<Moving>,
        now: Instant,
        cx: &App,
    ) -> Self {
        Self {
            tab: Some(tab.into_any_element()),
            moving: moving.clone(),
            at,
            now,
            over: moving.read(cx).on_top(at.0),
        }
    }
}

impl IntoElement for Placed {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Placed {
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
        let laid = match self.tab.as_mut() {
            Some(tab) => tab.request_layout(window, cx),
            None => window.request_layout(gpui::Style::default(), [], cx),
        };
        (laid, ())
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
        let (ix, total) = self.at;
        let (left, width) = (f32::from(bounds.left()), f32::from(bounds.size.width));
        let now = self.now;
        let off = self.moving.update(cx, |moving, _| {
            moving.lay(ix, total, left, width);
            moving.offset(ix, now).unwrap_or_default()
        });
        if self.over {
            if let Some(tab) = self.tab.take() {
                let offset = window.element_offset();
                let at = point(px(f32::from(offset.x) + off), offset.y);
                let mask = window.content_mask();
                let priority = crate::widgets::popup::priority().saturating_sub(1);
                window.defer_draw(tab, at, priority, Some(mask));
            }
        } else if let Some(tab) = self.tab.as_mut() {
            window.with_element_offset(point(px(off), px(0.0)), |window| {
                tab.prepaint(window, cx);
            });
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(tab) = self.tab.as_mut() {
            tab.paint(window, cx);
        }
    }
}

/// What a movable bar's pointer listener works on ([`follow`]).
pub(super) struct Follow {
    pub(super) moving: Entity<Moving>,
    pub(super) start: DragStart,
    pub(super) slide: Option<Motion>,
    pub(super) rtl: bool,
    pub(super) on_reorder: TabReorder,
    pub(super) view: EntityId,
}

/// A box over a movable bar that records the bar's left edge as laid and
/// follows the pointer in the whole window, in the capture phase, while a
/// press on a tab or its drag waits for it ([`Moving`]): a move with the
/// left button held may start the drag and swaps the dragged tab past its
/// neighbours, each swap handed to the application's `on_reorder`; the left
/// button coming up, or a move without it, releases the tab into its slot.
/// It listens in every frame, so a release before the press is drawn is
/// heard too.
pub(super) fn follow(follow: Follow) -> impl IntoElement {
    let laid = follow.moving.clone();
    canvas(
        move |bounds, _, cx| {
            let left = f32::from(bounds.left());
            laid.update(cx, |moving, _| moving.lay_bar(left));
        },
        move |_, (), window, _| {
            let Follow {
                moving,
                start,
                slide,
                rtl,
                on_reorder,
                view,
            } = follow;
            let up = moving.clone();
            window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Capture || !moving.read(cx).tracking() {
                    return;
                }
                let now = cx.background_executor().now();
                if event.pressed_button != Some(gpui::MouseButton::Left) {
                    moving.update(cx, |moving, _| moving.released(slide, now));
                    cx.notify(view);
                    return;
                }
                let at = (f32::from(event.position.x), f32::from(event.position.y));
                let (swaps, dragging) = moving.update(cx, |moving, _| {
                    let swaps = moving.moved(at, start, slide, rtl, now);
                    (swaps, moving.drag.is_some())
                });
                for (from, to) in swaps {
                    on_reorder(from, to, window, cx);
                }
                if dragging {
                    cx.notify(view);
                }
            });
            window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, _, cx| {
                if phase != gpui::DispatchPhase::Capture
                    || event.button != gpui::MouseButton::Left
                    || !up.read(cx).tracking()
                {
                    return;
                }
                let now = cx.background_executor().now();
                up.update(cx, |moving, _| moving.released(slide, now));
                cx.notify(view);
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use native_theme::{Timing, Transition};

    use super::*;

    /// kde-breeze's `timings.tab_slide`: 250 ms, InOutQuad, no delay
    /// (K1178).
    fn tab_slide() -> Option<Motion> {
        Motion::drawn(Some(Transition {
            duration_ms: 250,
            delay_ms: 0,
            timing: Timing::QuadInOut,
        }))
    }

    fn labels(names: &[&'static str]) -> Vec<SharedString> {
        names.iter().map(|name| SharedString::from(*name)).collect()
    }

    /// The bar laid `before` px left of its leftmost tab.
    fn lay_bar(moving: &mut Moving, before: f32) {
        let lefts = moving.slots.iter().flatten().map(|slot| slot.left);
        let leftmost = lefts.fold(f32::INFINITY, f32::min);
        moving.lay_bar(leftmost - before);
    }

    /// Q64's bar: "Tab", "Second tab", "A much longer third tab", 80, 84
    /// and 162 wide at x 0, 80 and 164, the bar at 0.
    fn q64() -> Moving {
        let mut moving = Moving::default();
        moving.shows(labels(&["a", "b", "c"]));
        for (ix, (left, width)) in [(0.0, 80.0), (80.0, 84.0), (164.0, 162.0)]
            .into_iter()
            .enumerate()
        {
            moving.lay(ix, 3, left, width);
        }
        lay_bar(&mut moving, 0.0);
        moving
    }

    fn ms(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    /// The tab at `ix` drawn `expected` off its slot at `now`, a tab in its
    /// slot 0 off.
    fn off(moving: &Moving, ix: usize, now: Instant, expected: f32) -> bool {
        (moving.offset(ix, now).unwrap_or_default() - expected).abs() < 0.01
    }

    /// InOutQuad at `t` (Qt's `easeInOutQuad`).
    fn quad(t: f32) -> f32 {
        if t < 0.5 {
            2.0 * t * t
        } else {
            1.0 - (2.0 - 2.0 * t).powi(2) / 2.0
        }
    }

    const RULE: DragStart = DragStart::Manhattan(10.0);

    /// K544, K724: KDE's rule at 10, the Manhattan length; gpui's own more
    /// than 2 px along a line. Without the rule a drag would start at
    /// gpui's 2 px under kde-breeze.
    #[test]
    fn a_drag_starts_past_the_stated_distance() {
        let kde = DragStart::of(Some(10.0));
        assert!(!kde.passed(5.0, 5.0), "(5, 5) at 10 starts none");
        assert!(kde.passed(5.0, 6.0), "(5, 6) starts one");
        assert!(!kde.passed(10.0, 0.0), "exactly 10 starts none");
        assert!(kde.passed(-11.0, 0.0));
        let own = DragStart::of(None);
        assert_eq!(own, DragStart::Toolkit);
        assert!(!own.passed(2.0, 0.0));
        assert!(own.passed(2.0, 1.0));
        assert_eq!(DragStart::of(Some(f32::NAN)), DragStart::Toolkit);
    }

    /// K1178 case A: "Tab" dragged right swaps with "Second tab" at the move
    /// that takes its right edge past that one's middle, 122 here, not
    /// before; the neighbour slides 80 px into slot 0 over 250 ms on
    /// InOutQuad, half way at 125 ms, in its slot from 250 ms on; the third
    /// tab does not move. The kept numbers follow their tabs. Without the
    /// swap rule the tabs would change places at the drop alone, as
    /// gpui-component's do.
    #[test]
    fn the_neighbour_slides_by_the_dragged_tabs_width_over_tab_slide() {
        let mut moving = q64();
        let start = Instant::now();
        moving.press(0, (40.0, 15.0));
        let to =
            |moving: &mut Moving, x: f32| moving.moved((x, 15.0), RULE, tab_slide(), false, start);
        assert!(to(&mut moving, 50.0).is_empty());
        assert!(moving.drag.is_none(), "10 px starts no drag");
        assert!(to(&mut moving, 81.0).is_empty());
        assert!(off(&moving, 0, start, 41.0), "the tab at the pointer");
        assert!(to(&mut moving, 82.0).is_empty(), "right edge at the middle");
        assert_eq!(to(&mut moving, 84.0), vec![(0, 1)], "right edge 124");
        assert_eq!(moving.drag.map(|d| d.tab), Some(1));
        assert_eq!([0, 1, 2].map(|ix| moving.number(ix)), [1, 0, 2]);
        // "Second tab" now at index 0, slot 0..84; it was drawn at 80.
        assert!(off(&moving, 0, start, 80.0));
        assert!(off(&moving, 0, ms(start, 50), 80.0 * (1.0 - quad(0.2))));
        assert!(off(&moving, 0, ms(start, 125), 40.0));
        assert!(off(&moving, 0, ms(start, 200), 80.0 * (1.0 - quad(0.8))));
        assert!(off(&moving, 0, ms(start, 250), 0.0));
        assert!(moving.sliding(ms(start, 249)));
        assert!(!moving.sliding(ms(start, 250)));
        assert!(off(&moving, 2, ms(start, 125), 0.0), "the third tab stays");
        // The dragged tab, now at slot 1 (84..164), drawn at 44.
        assert!(off(&moving, 1, start, 44.0 - 84.0));
    }

    /// K1178 case B: the long third tab dragged left swaps with "Second tab"
    /// once its left edge passes that one's middle, 122 here; the neighbour
    /// slides by 162 to 242.
    #[test]
    fn a_tab_dragged_left_swaps_past_the_neighbours_middle() {
        let mut moving = q64();
        let start = Instant::now();
        moving.press(2, (245.0, 15.0));
        assert!(
            moving
                .moved((203.0, 15.0), RULE, tab_slide(), false, start)
                .is_empty(),
            "left edge 122, not before the middle"
        );
        let swaps = moving.moved((201.0, 15.0), RULE, tab_slide(), false, start);
        assert_eq!(swaps, vec![(2, 1)]);
        // "Second tab" at index 2, slot 242..326, drawn at 80.
        assert!(off(&moving, 2, start, 80.0 - 242.0));
        assert!(off(&moving, 2, ms(start, 125), (80.0 - 242.0) / 2.0));
    }

    /// Right to left the next index lies to the left: the first tab,
    /// rightmost, dragged left swaps with the second. Without the direction
    /// it would look for a tab before the first and never swap.
    #[test]
    fn right_to_left_the_next_tab_lies_to_the_left() {
        let mut moving = Moving::default();
        moving.shows(labels(&["a", "b"]));
        moving.lay(0, 2, 120.0, 80.0);
        moving.lay(1, 2, 40.0, 80.0);
        lay_bar(&mut moving, 40.0);
        let start = Instant::now();
        moving.press(0, (160.0, 15.0));
        assert_eq!(
            moving.moved((118.0, 15.0), RULE, tab_slide(), true, start),
            vec![(0, 1)],
            "left edge 78 past 80"
        );
    }

    /// K1179: released 40 px left of its slot, an 80 wide tab slides into it
    /// over 250 x 40 / 80 = 125 ms on InOutQuad; the released tab is drawn
    /// over the others until it arrives. Without the share it would take
    /// the whole 250 ms.
    #[test]
    fn the_released_tab_slides_over_its_share_of_tab_slide() {
        let mut moving = q64();
        let start = Instant::now();
        moving.press(0, (40.0, 15.0));
        let swaps = moving.moved((84.0, 15.0), RULE, tab_slide(), false, start);
        assert_eq!(swaps, vec![(0, 1)]);
        // Dropped at 44, its slot at 84.
        moving.released(tab_slide(), start);
        assert!(moving.drag.is_none());
        assert!(moving.on_top(1));
        assert!(off(&moving, 1, start, -40.0));
        assert!(off(&moving, 1, ms(start, 25), -40.0 * (1.0 - quad(0.2))));
        assert!(off(&moving, 1, ms(start, 100), -40.0 * (1.0 - quad(0.8))));
        assert!(off(&moving, 1, ms(start, 126), 0.0));
        assert!(moving.sliding(ms(start, 124)));
        moving.settle(ms(start, 126));
        assert!(!moving.on_top(1), "in its slot: drawn in its place");
    }

    /// A release short of a swap slides the tab back the same way, 20 px of
    /// a 162 wide tab over 250 x 20 / 162 ms (30.9); without motion
    /// (`tab_slide` 0 ms, or none stated) it stands in its slot at once.
    #[test]
    fn a_release_short_of_a_swap_slides_back() {
        let mut moving = q64();
        let start = Instant::now();
        moving.press(2, (245.0, 15.0));
        assert!(
            moving
                .moved((225.0, 15.0), RULE, tab_slide(), false, start)
                .is_empty()
        );
        moving.released(tab_slide(), start);
        assert!(off(&moving, 2, start, -20.0));
        assert!(moving.sliding(ms(start, 30)));
        assert!(!moving.sliding(ms(start, 31)));
        let mut still = q64();
        still.press(2, (245.0, 15.0));
        assert!(
            still
                .moved((225.0, 15.0), RULE, None, false, start)
                .is_empty()
        );
        still.released(None, start);
        assert!(off(&still, 2, start, 0.0));
        assert!(!still.sliding(start));
    }

    /// K1229: the picture's line is the tab's own where the dragged tab
    /// stands at the bar's column 1, none where another does, the full one
    /// where none does (right to left, tabs packed to the right). It is told
    /// by the bar at the drag's start: a first move that swaps at once does
    /// not change it.
    #[test]
    fn the_pictures_line_follows_the_tab_at_column_1() {
        let mut moving = q64();
        assert_eq!(moving.picture(0), Picture::Own);
        assert_eq!(moving.picture(1), Picture::None);
        let start = Instant::now();
        moving.press(0, (40.0, 15.0));
        let swaps = moving.moved((84.0, 15.0), RULE, tab_slide(), false, start);
        assert_eq!(swaps, vec![(0, 1)]);
        assert_eq!(moving.drag.map(|drag| drag.picture), Some(Picture::Own));
        let mut packed = Moving::default();
        packed.lay(0, 2, 300.0, 80.0);
        packed.lay(1, 2, 220.0, 80.0);
        lay_bar(&mut packed, 220.0);
        assert_eq!(packed.picture(1), Picture::Full);
    }

    /// K1229, K1180: after the release the line shows while the left end of
    /// the drawn tab lies over its own slot: a slide to the left keeps it,
    /// one to the right has none until the arrival.
    #[test]
    fn the_released_tabs_line_shows_over_its_own_slot() {
        let start = Instant::now();
        // Case A: slides right, from 44 into 84.
        let mut right = q64();
        right.press(0, (40.0, 15.0));
        assert_eq!(
            right.moved((84.0, 15.0), RULE, tab_slide(), false, start),
            vec![(0, 1)]
        );
        right.released(tab_slide(), start);
        assert_eq!(right.released_line(1, start), Some(false));
        assert_eq!(right.released_line(1, ms(start, 100)), Some(false));
        assert_eq!(right.released_line(1, ms(start, 126)), None, "arrived");
        // Case B: slides left, from 120 into 80.
        let mut left = q64();
        left.press(2, (245.0, 15.0));
        assert_eq!(
            left.moved((201.0, 15.0), RULE, tab_slide(), false, start),
            vec![(2, 1)]
        );
        left.released(tab_slide(), start);
        assert_eq!(left.released_line(1, start), Some(true));
        assert_eq!(left.released_line(1, ms(start, 40)), Some(true));
    }

    /// The application not moving its tab ends the drag, every tab in its
    /// slot and its kept number with its tab; one that moves it, or renames
    /// a tab meanwhile, keeps it.
    #[test]
    fn labels_that_do_not_follow_end_the_drag() {
        let start = Instant::now();
        let dragged = || {
            let mut moving = q64();
            moving.press(0, (40.0, 15.0));
            let none = moving.moved((60.0, 15.0), RULE, tab_slide(), false, start);
            assert!(none.is_empty());
            moving.shows(labels(&["a*", "b", "c"]));
            assert!(moving.drag.is_some(), "a renamed tab ends no drag");
            let swaps = moving.moved((84.0, 15.0), RULE, tab_slide(), false, start);
            assert_eq!(swaps, vec![(0, 1)]);
            moving
        };
        let mut followed = dragged();
        followed.shows(labels(&["b", "a*", "c"]));
        assert!(followed.drag.is_some());
        assert_eq!([0, 1, 2].map(|ix| followed.number(ix)), [1, 0, 2]);
        let mut left = dragged();
        left.shows(labels(&["a*", "b", "c"]));
        assert!(left.drag.is_none());
        assert!(off(&left, 0, start, 0.0));
        assert_eq!([0, 1, 2].map(|ix| left.number(ix)), [0, 1, 2]);
    }

    /// Tabs closed and opened after a swap: the tabs that stay keep their
    /// numbers, a tab opened takes one that is free, and no two tabs have
    /// the same: a tab of another number loses its focus, two of one number
    /// would share it. Cut by the number, not by the place, "b" would take
    /// the number of "a" closed.
    #[test]
    fn the_numbers_stay_one_to_a_tab() {
        let mut moving = q64();
        moving.press(0, (40.0, 15.0));
        let start = Instant::now();
        let swaps = moving.moved((84.0, 15.0), RULE, None, false, start);
        assert_eq!(swaps, vec![(0, 1)]);
        moving.shows(labels(&["b", "a", "c"]));
        moving.shows(labels(&["b"]));
        assert_eq!(moving.number(0), 1, "b keeps its own");
        moving.shows(labels(&["b", "d", "e"]));
        assert_eq!([0, 1, 2].map(|ix| moving.number(ix)), [1, 0, 2]);
    }
}
