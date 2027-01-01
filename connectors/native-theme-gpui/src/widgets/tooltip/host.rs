//! A window's tooltips (0.8.3 spec, the gpui part, G15): when one shows,
//! how long it stays and how it vanishes, by the theme's `timings.tooltip_*`.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::task::{Poll, Waker};
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, DispatchPhase, Element, ElementId, Entity,
    FocusHandle, GlobalElementId, InspectorElementId, InteractiveElement as _, IntoElement,
    LayoutId, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement, Pixels, Point,
    Render, ScrollEvent, ScrollHandle, SharedString, StatefulInteractiveElement, Styled as _,
    Subscription, Task, WeakEntity, WeakFocusHandle, Window, canvas, deferred, div,
};
use gpui_base::{TooltipDefaults, TooltipOverlay, TooltipPositioner, TooltipRequest};
use native_theme::{TooltipDismissal, TooltipReshowFrom};

use super::Tooltip;
use crate::millis;
use crate::widgets::ThemeSource;
use crate::widgets::lengths::minus;

/// gpui-base's priority of a tooltip's layer (`tooltip.rs`,
/// `TOOLTIP_PRIORITY`, one above `TOP_PRIORITY`), for one on its way out:
/// over every dialog, the popups inside it and the toasts.
const PRIORITY: usize = gpui_base::TOP_PRIORITY.saturating_add(1);
const _: () = assert!(PRIORITY > gpui_base::TOP_PRIORITY);

/// Told when the window lets go of a control's [`Place`], which wakes the
/// host's task that then looks at its tooltips' controls again.
#[derive(Default)]
struct Gone {
    told: Cell<bool>,
    waker: RefCell<Option<Waker>>,
}

impl Gone {
    fn tell(&self) {
        self.told.set(true);
        if let Some(waker) = self.waker.borrow_mut().take() {
            waker.wake();
        }
    }

    /// Ready once told since the last time it was.
    async fn heard(&self) {
        std::future::poll_fn(|cx| {
            if self.told.replace(false) {
                Poll::Ready(())
            } else {
                *self.waker.borrow_mut() = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await;
    }
}

/// Where a control is, held by the window for as long as it draws the
/// control: letting go of it tells the host.
struct Place {
    /// Of the recorder as it was drawn last. GPUI Fast moves the content of a
    /// scrolled area without drawing it again (`fast/layers`) and tells where
    /// a part of it stands through a scroll handle alone.
    at: RefCell<ScrollHandle>,
    /// Where it was drawn last: another place tells the host, as the `Root`
    /// is not drawn with it on GPUI Fast.
    drawn: Cell<Bounds<Pixels>>,
    /// Never focused: its place in the focus tree, right inside the control,
    /// tells whether the focused element is the control.
    probe: FocusHandle,
    gone: Rc<Gone>,
}

impl Drop for Place {
    fn drop(&mut self) {
        self.gone.tell();
    }
}

/// The control a tooltip is of.
#[derive(Clone)]
struct Trigger {
    id: GlobalElementId,
    /// Where it is, held by the window for as long as it draws the control.
    place: Weak<Place>,
    text: SharedString,
}

impl Trigger {
    /// Where the control is; `None` once the window draws it no longer.
    fn bounds(&self) -> Option<Bounds<Pixels>> {
        self.place.upgrade().map(|place| place.at.borrow().bounds())
    }

    /// Whether `other`'s control lies inside this one: its path goes through
    /// this one's, which ends with the recorder's own two names.
    fn holds(&self, other: &Self) -> bool {
        let control = self.id.len().checked_sub(2);
        control
            .and_then(|names| self.id.get(..names))
            .is_some_and(|control| other.id.starts_with(control))
    }
}

/// How far a control may move and keep its tooltip: WinUI's half a pixel
/// (windows-rows.md W-125), and no rounding of a place drawn again is as much.
const STILL: Pixels = gpui::px(0.5);

/// Whether a control now at `now` still stands where it was, `at`.
fn still(now: Bounds<Pixels>, at: Bounds<Pixels>) -> bool {
    [
        (now.origin.x, at.origin.x),
        (now.origin.y, at.origin.y),
        (now.size.width, at.size.width),
        (now.size.height, at.size.height),
    ]
    .into_iter()
    .all(|(now, at)| minus(now, at).abs() <= STILL)
}

/// A tooltip that stands, and where its control was as it was shown.
struct Standing {
    trigger: Trigger,
    tooltip: Entity<Tooltip>,
    at: Bounds<Pixels>,
}

/// A tooltip's times: the theme's, gpui-base's `TooltipDefaults` where it
/// states none.
struct Times {
    /// From the pointer reaching the control to the tooltip.
    show: Duration,
    /// When the next one comes sooner than `show`, and how soon.
    again: Option<Again>,
    /// How long it stays once the pointer has left its control.
    linger: Duration,
}

/// The sooner coming of the next tooltip.
#[derive(Clone, Copy)]
struct Again {
    /// For how long after the last one was shown, or closed.
    within: Duration,
    /// Whether `within` counts from the closing
    /// (`timings.tooltip_reshow_from`), so that it cannot run out while a
    /// tooltip stands; else from the showing.
    from_closing: bool,
    /// From the pointer reaching the control to the tooltip.
    delay: Duration,
}

/// How long a tooltip saying `text` stays at all: longer by the theme's
/// time for each UTF-16 unit of it beyond those that add none.
fn stay(text: &str, cx: &App) -> Option<Duration> {
    let ThemeSource::Next(r) = ThemeSource::of(cx)?;
    let plain = r.timings.tooltip_hide_ms?;
    let Some(per) = r.timings.tooltip_hide_per_char else {
        return Some(millis(plain));
    };
    let units = u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX);
    let more = units.saturating_sub(per.after_chars).saturating_mul(per.ms);
    Some(millis(plain.saturating_add(more)))
}

/// What the theme states as `tooltip.dismissal`.
fn dismissal(cx: &App) -> Option<TooltipDismissal> {
    let ThemeSource::Next(r) = ThemeSource::of(cx)?;
    r.tooltip.dismissal
}

/// gpui's names of the modifiers it tells as a key at their release
/// (`window.rs`, `dispatch_key_event`).
const MODIFIERS: [&str; 5] = ["shift", "control", "alt", "platform", "function"];

impl Times {
    fn of(cx: &App) -> Self {
        let defaults = TooltipDefaults::global(cx);
        let Some(ThemeSource::Next(r)) = ThemeSource::of(cx) else {
            return Self {
                show: defaults.show_delay(),
                again: None,
                linger: defaults.grace_period(),
            };
        };
        let t = &r.timings;
        let show = t
            .tooltip_show_ms
            .map_or_else(|| defaults.show_delay(), millis);
        Self {
            show,
            again: t.tooltip_reshow_ms.map(|within| Again {
                within: millis(within),
                from_closing: t.tooltip_reshow_from == Some(TooltipReshowFrom::Closed),
                delay: t.tooltip_reshow_delay_ms.map_or(show, millis),
            }),
            linger: t
                .tooltip_linger_ms
                .map_or_else(|| defaults.grace_period(), millis),
        }
    }
}

/// The tooltips of one window, a plugin of its `gpui_base::Root`. gpui's own
/// `.tooltip()` takes its delay as the control is painted, so it cannot come
/// sooner for the next control; gpui-base's `TooltipOverlay` shows the next
/// at once while the last one stands. So the times are kept here, and the
/// overlay only draws the tooltip.
pub(crate) struct Tips {
    this: WeakEntity<Self>,
    overlay: Entity<TooltipOverlay>,
    /// The controls the pointer is on, each before those inside it.
    over: Vec<Trigger>,
    /// The innermost of them, which has the tooltip.
    on: Option<GlobalElementId>,
    /// The control pressed last, or whose tooltip something else closed for
    /// as long ([`hold`](Self::hold)), and where it is: it shows no tooltip
    /// until the pointer has left it.
    pressed: Option<(GlobalElementId, Bounds<Pixels>)>,
    /// Under [`TooltipDismissal::WinUiToolTip`], the controls whose tooltip a
    /// press, a scroll or the loss of the focus closed: until the pointer has
    /// left them the control round them is the innermost (W-126).
    forgotten: Vec<Trigger>,
    /// Whether the window went inactive and has not come back since.
    inactive: bool,
    /// Under [`TooltipDismissal::QToolTip`], where the pointer was as the
    /// window went inactive or came back, or as a key cancelled a tooltip
    /// still to come: none comes until it has moved from there in the active
    /// window (K974, K1063, K1284). Under [`TooltipDismissal::GtkTooltip`],
    /// where it was as a press, a key or the wheel closed one (GN-92.20), and
    /// under [`TooltipDismissal::WinUiToolTip`] as a control was forgotten.
    unmoved: Option<Point<Pixels>>,
    shown: Option<Standing>,
    /// When a tooltip was shown last, or closed where the theme counts from
    /// there ([`Again::from_closing`]); `None` once something has ended the
    /// time in which the next comes sooner ([`dismiss`](Self::dismiss)).
    last: Option<Instant>,
    /// The modifiers held as last heard.
    held: Modifiers,
    /// Whether one has closed a tooltip at its press, whose release gpui is
    /// yet to tell as a key.
    modifier: bool,
    /// The tooltips on their way out and where their controls were.
    leaving: Vec<(Entity<Tooltip>, Bounds<Pixels>)>,
    focus: Option<WeakFocusHandle>,
    waiting: Option<Task<()>>,
    lingering: Option<Task<()>>,
    staying: Option<Task<()>>,
    /// Told when the window lets go of a control's place.
    gone: Rc<Gone>,
    /// Looks at the controls again whenever `gone` is told: the `Root`, whose
    /// render prepares its plugins, is not drawn again each frame on GPUI
    /// Fast, which draws again only the views told of a change.
    _gone: Task<()>,
    _keys: Subscription,
    _active: Subscription,
}

impl Tips {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (tips, own) = (cx.weak_entity(), window.window_handle());
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() == own
                && let Some(tips) = tips.upgrade()
            {
                tips.update(cx, |tips, cx| tips.key(&event.keystroke.key, window, cx));
            }
        });
        let active = cx.observe_window_activation(window, Self::turned);
        let gone = Rc::new(Gone::default());
        let heard = gone.clone();
        let looks = cx.spawn_in(window, async move |tips, cx| {
            loop {
                heard.heard().await;
                // An error is a window or a host gone, and no tooltip with it.
                if tips.update_in(cx, Self::check_place).is_err() {
                    break;
                }
            }
        });
        Self {
            this: cx.weak_entity(),
            overlay: cx.new(|_| TooltipOverlay::new()),
            over: Vec::new(),
            on: None,
            pressed: None,
            forgotten: Vec::new(),
            inactive: false,
            unmoved: None,
            shown: None,
            last: None,
            held: Modifiers::default(),
            modifier: false,
            leaving: Vec::new(),
            focus: None,
            waiting: None,
            lingering: None,
            staying: None,
            gone,
            _gone: looks,
            _keys: keys,
            _active: active,
        }
    }

    /// Runs `then` in `after`, unless the task is dropped before.
    fn later(
        after: Duration,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        cx.spawn_in(window, async move |tips, cx| {
            cx.background_executor().timer(after).await;
            // An error is a window or a host gone, and no tooltip with it.
            let _ = tips.update_in(cx, then);
        })
    }

    /// The pointer came onto `trigger`.
    fn entered(&mut self, trigger: Trigger, window: &mut Window, cx: &mut Context<Self>) {
        self.over.retain(|over| over.id != trigger.id);
        let first_inside = self.over.iter().position(|over| trigger.holds(over));
        self.over
            .insert(first_inside.unwrap_or(self.over.len()), trigger);
        cx.defer_in(window, Self::follow);
    }

    /// The pointer left the control `id`.
    fn left(&mut self, id: &GlobalElementId, window: &mut Window, cx: &mut Context<Self>) {
        self.over.retain(|over| over.id != *id);
        cx.defer_in(window, Self::follow);
    }

    /// The innermost control the pointer is on, those forgotten aside.
    fn innermost(&self) -> Option<&Trigger> {
        let forgotten = |over: &Trigger| self.forgotten.iter().any(|gone| gone.id == over.id);
        self.over.iter().rev().find(|over| !forgotten(over))
    }

    /// Goes to the innermost control the pointer is on, once every control
    /// has heard where the pointer is.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let innermost = self.innermost().cloned();
        let on = innermost.as_ref().map(|trigger| trigger.id.clone());
        if self.on == on {
            return;
        }
        self.on = on;
        self.waiting = None;
        match innermost {
            Some(trigger) => self.await_tip(trigger, window, cx),
            None if self.shown.is_some() => {
                self.lingering = Some(Self::later(
                    Times::of(cx).linger,
                    |tips, _, cx| tips.take_down(true, cx),
                    window,
                    cx,
                ));
            }
            None => {}
        }
    }

    /// Shows `trigger`'s tooltip after the delay that is due.
    fn await_tip(&mut self, trigger: Trigger, window: &mut Window, cx: &mut Context<Self>) {
        if self.unmoved.is_some()
            || self
                .pressed
                .as_ref()
                .is_some_and(|(id, _)| *id == trigger.id)
        {
            return;
        }
        if self
            .shown
            .as_ref()
            .is_some_and(|shown| shown.trigger.id == trigger.id)
        {
            self.lingering = None;
            return;
        }
        let times = Times::of(cx);
        let now = cx.background_executor().now();
        let soon = match times.again {
            Some(again) => self
                .last
                .is_some_and(|last| {
                    (again.from_closing && self.shown.is_some())
                        || now.saturating_duration_since(last) < again.within
                })
                .then_some(again.delay),
            // gpui-base's own rule: at once while the last one stands.
            None => self.shown.is_some().then_some(Duration::ZERO),
        };
        let moves = self.shown.is_some() && soon.is_some();
        self.take_down(!moves, cx);
        let held = window.modifiers();
        self.waiting = Some(Self::later(
            soon.unwrap_or(times.show),
            move |tips, window, cx| {
                // A modifier pressed meanwhile and held still, whose release
                // gpui has yet to tell as a key.
                if dismissal(cx) == Some(TooltipDismissal::QToolTip)
                    && !window.modifiers().is_subset_of(&held)
                {
                    tips.key_to_q_tool_tip(window);
                } else {
                    tips.show(trigger, moves, window, cx);
                }
            },
            window,
            cx,
        ));
    }

    /// Shows `trigger`'s tooltip, whole at once where it `moves` there from
    /// another control.
    fn show(&mut self, trigger: Trigger, moves: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.waiting = None;
        let Some(at) = trigger.bounds() else {
            return;
        };
        let stay = stay(&trigger.text, cx);
        let tooltip = cx.new(|_| Tooltip::appearing(trigger.text.clone(), moves));
        let view = tooltip.clone();
        let request = TooltipRequest::new(at, move |_, _| view.clone().into())
            .with_show_delay(Duration::ZERO);
        self.overlay.update(cx, |overlay, cx| {
            overlay.request_show(request, window, cx);
        });
        self.shown = Some(Standing {
            trigger,
            tooltip,
            at,
        });
        self.last = Some(cx.background_executor().now());
        self.staying =
            stay.map(|stay| Self::later(stay, |tips, _, cx| tips.take_down(true, cx), window, cx));
        cx.notify();
    }

    /// Takes the tooltip away, which vanishes over its `exit_transition`
    /// where it `fades`.
    fn take_down(&mut self, fades: bool, cx: &mut Context<Self>) {
        self.lingering = None;
        self.staying = None;
        let Some(Standing { tooltip, at, .. }) = self.shown.take() else {
            return;
        };
        self.overlay.update(cx, |overlay, cx| overlay.hide(cx));
        if self.last.is_some() && Times::of(cx).again.is_some_and(|again| again.from_closing) {
            self.last = Some(cx.background_executor().now());
        }
        if fades {
            tooltip.update(cx, |tooltip, cx| tooltip.vanish(cx));
            self.leaving.push((tooltip, at));
        }
        cx.notify();
    }

    /// No tooltip, neither the one shown nor one still to come; where it
    /// `ends` the shorter delay too, the next one comes after the whole one.
    fn dismiss(&mut self, ends: bool, cx: &mut Context<Self>) {
        self.waiting = None;
        if ends {
            self.last = None;
        }
        self.take_down(true, cx);
    }

    /// As [`dismiss`](Self::dismiss) without ending the shorter delay, and
    /// the control is as one the pointer, now `at`, has just come onto, from
    /// its next move on (GN-92.20).
    fn start_anew(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.shown.is_some() || self.waiting.is_some() {
            self.unmoved = Some(at);
        }
        self.dismiss(false, cx);
    }

    /// Keeps the control the pointer is on without a tooltip until the
    /// pointer has left it.
    fn hold(&mut self) {
        let on = self
            .innermost()
            .and_then(|over| Some((over.id.clone(), over.bounds()?)));
        if on.is_some() {
            self.pressed = on;
        }
    }

    /// As [`dismiss`](Self::dismiss) without ending the shorter delay, and
    /// WinUI's service has forgotten `control`: none comes on it before the
    /// pointer, now `at`, has left it, and from the pointer's next move on
    /// the control round it is the one the pointer is on (W-126).
    fn forget(&mut self, control: Option<Trigger>, at: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(control) = control {
            self.forgotten.push(control);
            self.unmoved = Some(at);
        }
        self.dismiss(false, cx);
    }

    /// The control the shown tooltip is of.
    fn shown_of(&self) -> Option<Trigger> {
        self.shown.as_ref().map(|shown| shown.trigger.clone())
    }

    /// `key`, a modifier alone too, which gpui tells at its release.
    fn key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let told = MODIFIERS.contains(&key) && std::mem::take(&mut self.modifier);
        match dismissal(cx) {
            Some(TooltipDismissal::QToolTip) => self.key_to_q_tool_tip(window),
            // Its press was heard.
            Some(TooltipDismissal::GtkTooltip) if told => {}
            Some(TooltipDismissal::GtkTooltip) => self.start_anew(window.mouse_position(), cx),
            Some(TooltipDismissal::WinUiToolTip) => {
                if key == "control" && self.shown.is_some() {
                    self.hold();
                    self.dismiss(false, cx);
                }
            }
            _ => self.dismiss(false, cx),
        }
    }

    /// A key leaves a shown `QToolTip` (K930), ends the shorter delay
    /// (K931), and cancels one still to come until the pointer has moved
    /// (K1284).
    fn key_to_q_tool_tip(&mut self, window: &Window) {
        self.last = None;
        if self.waiting.take().is_some() {
            self.unmoved = Some(window.mouse_position());
        }
    }

    /// The modifiers held are `now` these: under `GtkTooltip` one closes the
    /// tooltip at its press, as any key does (GN-92.19).
    fn modifiers(&mut self, now: Modifiers, window: &mut Window, cx: &mut Context<Self>) {
        let pressed = !now.is_subset_of(&self.held);
        self.held = now;
        if now == Modifiers::default() {
            self.modifier = false;
        } else if pressed && dismissal(cx) == Some(TooltipDismissal::GtkTooltip) {
            self.modifier = true;
            self.start_anew(window.mouse_position(), cx);
        }
    }

    /// Whether `focus` is the shown tooltip's control, or holds it.
    fn on_focused(&self, focus: Option<&WeakFocusHandle>, window: &Window) -> bool {
        let (Some(focus), Some(shown)) = (focus.and_then(WeakFocusHandle::upgrade), &self.shown)
        else {
            return false;
        };
        let place = shown.trigger.place.upgrade();
        place.is_some_and(|place| focus.contains(&place.probe, window))
    }

    /// The window went inactive or came back.
    fn turned(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.inactive = !window.is_window_active();
        // What is pressed or let go in another window is not told here.
        self.held = Modifiers::default();
        self.modifier = false;
        match dismissal(cx) {
            // GN-92.21
            Some(TooltipDismissal::GtkTooltip) => {}
            // The focus leaves its control with the window's (W-125).
            Some(TooltipDismissal::WinUiToolTip) => {
                if self.inactive && self.on_focused(self.focus.as_ref(), window) {
                    self.forget(self.shown_of(), window.mouse_position(), cx);
                }
            }
            Some(TooltipDismissal::QToolTip) => {
                self.dismiss(true, cx);
                self.unmoved = Some(window.mouse_position());
                if self.inactive {
                    self.pressed = None;
                }
            }
            _ => {
                self.dismiss(true, cx);
                self.unmoved = None;
            }
        }
    }

    /// The focus went from `left` to another control, or to none.
    fn focus_left(
        &mut self,
        left: Option<&WeakFocusHandle>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let rule = dismissal(cx);
        match rule {
            Some(TooltipDismissal::GtkTooltip) => {}
            Some(TooltipDismissal::WinUiToolTip) => {
                if self.on_focused(left, window) {
                    let control = self.shown_of();
                    cx.defer_in(window, |tips, window, cx| {
                        tips.forget(control, window.mouse_position(), cx);
                    });
                }
            }
            _ => cx.defer_in(window, move |tips, _, cx| {
                tips.dismiss(rule == Some(TooltipDismissal::QToolTip), cx);
            }),
        }
    }

    /// Takes away the tooltip of a control that moved from where it was, or
    /// that the window no longer draws.
    fn check_place(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(shown) = &self.shown {
            let now = shown.trigger.bounds();
            if !now.is_some_and(|now| still(now, shown.at)) {
                if now.is_some() && dismissal(cx) == Some(TooltipDismissal::WinUiToolTip) {
                    self.forget(self.shown_of(), window.mouse_position(), cx);
                } else {
                    self.take_down(true, cx);
                }
            }
        }
        self.over.retain(|over| over.bounds().is_some());
        self.follow(window, cx);
    }

    /// The pointer came to `at`.
    fn moved(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        self.pressed.take_if(|(_, control)| !control.contains(&at));
        self.forgotten.retain(|control| {
            control
                .bounds()
                .is_some_and(|control| control.contains(&at))
        });
        let asleep = self.inactive && dismissal(cx) == Some(TooltipDismissal::QToolTip);
        if !asleep && self.unmoved.take_if(|rest| *rest != at).is_some() {
            self.on = None;
            cx.defer_in(window, Self::follow);
        }
    }

    /// The wheel, turned with the pointer `at`. Under `QToolTip` one turned
    /// over a control while the window is, or has just been, inactive keeps
    /// its tooltip away as a press does. WinUI's closes alone where its
    /// control moves, which [`check_place`](Self::check_place) sees: after
    /// each frame that draws the `Root`, so it is told to be in the next.
    fn wheeled(&mut self, at: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        match dismissal(cx) {
            Some(TooltipDismissal::GtkTooltip) => self.start_anew(at, cx),
            Some(TooltipDismissal::WinUiToolTip) => {
                if self.shown.is_some()
                    && let Some(root) = window.root::<gpui_base::Root>().flatten()
                {
                    root.update(cx, |_, cx| cx.notify());
                }
            }
            Some(TooltipDismissal::QToolTip) => {
                if self.unmoved.is_some() {
                    self.hold();
                }
                self.dismiss(true, cx);
            }
            _ => self.dismiss(false, cx),
        }
    }

    /// A press of `button` anywhere, the pointer `at`.
    fn pressed(&mut self, button: MouseButton, at: Point<Pixels>, cx: &mut Context<Self>) {
        let rule = dismissal(cx);
        match rule {
            Some(TooltipDismissal::GtkTooltip) => self.start_anew(at, cx),
            // The left button's alone takes the pointer for its control (W-125),
            // and there is none to forget before the next move.
            Some(TooltipDismissal::WinUiToolTip) => {
                if button == MouseButton::Left && self.unmoved.is_none() {
                    self.forget(self.innermost().cloned(), at, cx);
                }
            }
            _ => {
                self.hold();
                self.dismiss(rule == Some(TooltipDismissal::QToolTip), cx);
            }
        }
    }
}

/// The window's surface, whose pointer the host hears: before all that lies
/// in it, as a scroll area keeps the wheel to itself in the capture phase
/// already (gpui-base's `scroll_bounce.rs`, `WheelChain`, our scroll bar),
/// and gpui runs that phase in the order the listeners were painted in.
struct Heard {
    surface: AnyElement,
    tips: WeakEntity<Tips>,
}

impl Element for Heard {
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
        (self.surface.request_layout(window, cx), ())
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
        self.surface.prepaint(window, cx);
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
        let (moved, pressed, turned) = (self.tips.clone(), self.tips.clone(), self.tips.clone());
        let held = self.tips.clone();
        // Heard on this element's way to the focused one alone: with no focus
        // in the surface a modifier is told at its release, as a key.
        window.on_modifiers_changed(move |event, window, cx| {
            if let Some(tips) = held.upgrade() {
                tips.update(cx, |tips, cx| tips.modifiers(event.modifiers, window, cx));
            }
        });
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture
                && let Some(tips) = moved.upgrade()
            {
                tips.update(cx, |tips, cx| tips.moved(event.position, window, cx));
            }
        });
        window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture
                && let Some(tips) = pressed.upgrade()
            {
                tips.update(cx, |tips, cx| {
                    tips.pressed(event.button, event.position, cx);
                });
            }
        });
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture
                && let Some(tips) = turned.upgrade()
            {
                tips.update(cx, |tips, cx| tips.wheeled(event.position, window, cx));
            }
        });
        self.surface.paint(window, cx);
    }
}

impl gpui_base::RootPlugin for Tips {
    /// It notifies nothing itself, which it must not while the `Root` is
    /// drawn.
    fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = window.focused(cx).map(|focus| focus.downgrade());
        if self.focus != focus {
            let left = std::mem::replace(&mut self.focus, focus);
            self.focus_left(left.as_ref(), window, cx);
        }
        if !self.over.is_empty() || self.shown.is_some() {
            // The window lets go of what it no longer draws only once this
            // frame is drawn.
            cx.defer_in(window, Self::check_place);
        }
    }

    fn decorate(
        &self,
        surface: AnyElement,
        _: &gpui_base::Root,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        Heard {
            surface,
            tips: self.this.clone(),
        }
    }

    fn has_open_layers(&self, _: &App) -> bool {
        self.shown.is_some() || !self.leaving.is_empty()
    }
}

impl Render for Tips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.leaving.retain(|(tooltip, _)| !tooltip.read(cx).gone);
        let leaving: Vec<AnyElement> = self
            .leaving
            .iter()
            .map(|(tooltip, at)| {
                let layer = deferred(TooltipPositioner::new(*at).child(tooltip.clone()))
                    .with_priority(PRIORITY);
                #[cfg(feature = "gpui-fast")]
                let layer = if gpui_base::popups_beyond_window(cx) {
                    layer.beyond_window()
                } else {
                    layer
                };
                layer.into_any_element()
            })
            .collect();
        div().children(leaving).child(self.overlay.clone())
    }
}

/// The tooltips of `window`, where its `Root` was opened after the first
/// [`apply`](crate::apply). `None` on a phone, where gpui-base's overlay
/// shows none and gpui's own answers a long press.
fn tips(window: &Window, cx: &App) -> Option<Entity<Tips>> {
    if gpui_base::is_mobile() {
        return None;
    }
    window
        .root::<gpui_base::Root>()
        .flatten()?
        .read(cx)
        .plugin::<Tips>()
}

/// `element` with a tooltip saying `text`, drawn as [`Tooltip`] and shown at
/// the times the theme states (`timings.tooltip_*`): after
/// `tooltip_show_ms`, or after `tooltip_reshow_delay_ms` while less than
/// `tooltip_reshow_ms` have passed since the last one was shown, or, where
/// `tooltip_reshow_from` is `Closed`, since it closed. It stays
/// `tooltip_linger_ms` after the pointer has left, and `tooltip_hide_ms` at
/// most, a long text longer by `tooltip_hide_per_char`. It fades in over
/// `tooltip.panel`'s `transition` and out over `tooltip.exit_transition`,
/// and goes from one control to the next without either. Where the theme
/// states no time, gpui-base's `TooltipDefaults` hold.
///
/// What else takes it away is `tooltip.dismissal`'s to say:
///
/// * nothing stated: a press, a key, the wheel or a change of focus or of
///   window, and none comes on the same control before the pointer has left
///   it. A change of window ends the shorter delay;
/// * `QToolTip` (kde-breeze): the same but a key, which leaves a shown one.
///   Each ends the shorter delay. None comes in an inactive window, and after
///   one was inactive, or a key was pressed before the tooltip came, none
///   before the pointer has moved;
/// * `GtkTooltip` (adwaita): a press, a key or the wheel, and the pointer's
///   next move on the same control brings it back;
/// * `WinUiToolTip` (windows-11): the left button's press, Ctrl alone at its
///   release, and the focus leaving its control, with the window's too; none
///   comes before the pointer has left the control. The wheel closes it only
///   where the control moves. After each but Ctrl the pointer's next move
///   starts the wait for the tooltip of a control round this one.
///
/// That needs a `gpui_component::Root` opened after the first
/// [`apply`](crate::apply), as the theme's dialogs do
/// ([`has_overlay_host`](crate::widgets::has_overlay_host)). In another
/// window, and on a phone, it is gpui's own `.tooltip()` with the theme's
/// `tooltip_show_ms`.
///
/// Of controls inside one another the innermost under the pointer shows its
/// tooltip. A screen reader hears `text` as the element's description, in
/// place of one set before; an `.aria_description()` after this call stays.
///
/// Call it as the element is rendered, so that a theme applied since reaches
/// it. It takes the element's one `.on_hover()`, or its `.tooltip()`.
pub fn hosted_tooltip<E>(element: E, text: impl Into<SharedString>, window: &Window, cx: &App) -> E
where
    E: StatefulInteractiveElement + ParentElement,
{
    let text = text.into();
    undescribed(element.aria_description(text.clone()), text, window, cx)
}

/// [`hosted_tooltip`] for an element that tells a screen reader the text
/// itself.
pub(crate) fn undescribed<E>(element: E, text: SharedString, window: &Window, cx: &App) -> E
where
    E: StatefulInteractiveElement + ParentElement,
{
    let Some(tips) = tips(window, cx) else {
        let delay =
            ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| crate::tooltip_show_delay(r));
        let element =
            element.tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx));
        return match delay {
            Some(delay) => element.tooltip_show_delay(delay),
            None => element,
        };
    };
    let gone = tips.read(cx).gone.clone();
    let tips = tips.downgrade();
    let drawn: Rc<RefCell<Option<Trigger>>> = Rc::default();
    let seen = drawn.clone();
    let at = ScrollHandle::new();
    let tracked = at.clone();
    let recorder = canvas(
        move |bounds, window, cx| {
            let id = window.with_global_id("place".into(), |id, _| id.clone());
            let (place, probe) = window.with_element_state(&id, |held: Option<Rc<Place>>, _| {
                let held = held.unwrap_or_else(|| {
                    Rc::new(Place {
                        at: RefCell::new(at.clone()),
                        drawn: Cell::new(bounds),
                        probe: cx.focus_handle(),
                        gone,
                    })
                });
                held.at.replace(at);
                if !still(bounds, held.drawn.replace(bounds)) {
                    held.gone.tell();
                }
                ((Rc::downgrade(&held), held.probe.clone()), held)
            });
            window.set_focus_handle(&probe, cx);
            *drawn.borrow_mut() = Some(Trigger { id, place, text });
        },
        |_, (), _, _| {},
    )
    .size_full();
    // GPUI Fast tells the place of an element with children alone.
    let recorder = div()
        .id("native-tooltip-trigger")
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .track_scroll(&tracked)
        .child(recorder);
    element
        .child(recorder)
        // A key moves no pointer: by gpui's own mode the control is left at
        // each, and the tooltip goes once it has lingered (K930).
        .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
        .on_hover(move |entered, window, cx| {
            let (Some(tips), Some(trigger)) = (tips.upgrade(), seen.borrow().clone()) else {
                return;
            };
            tips.update(cx, |tips, cx| {
                if *entered {
                    tips.entered(trigger, window, cx);
                } else {
                    tips.left(&trigger.id, window, cx);
                }
            });
        })
}
