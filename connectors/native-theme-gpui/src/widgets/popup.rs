//! What the date field opens: a popup in `calendar.popup`'s or `menu.panel`'s
//! frame, appearing and leaving as a menu does; and what draws a panel, this
//! one's or another's (`popover.rs`), in its layer and on its way out.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, BoxShadow, ContentMask, Context, Element, ElementId, GlobalElementId,
    InspectorElementId, InteractiveElement as _, IntoElement as _, KeyDownEvent, LayoutId,
    ParentElement as _, Pixels, Point, Styled as _, Task, Window, deferred, div, px, rems,
};
use gpui_base::{Align, Placement, Positioner};
use gpui_component::ThemeStyled as _;
use native_theme::{PartStated, PartStyle, PopupPlacement, ResolvedTheme};

use super::frame::{Fade, Motion, padding_inside};
use super::unroll::{Unroll, Unrolling};
use super::{PartFrame, ThemeSource, shadows};
use crate::Mapped;

/// The priority of the deferred layer of a popup, a menu or a drop-down's
/// list, read while the element that opens it is laid out: `POPUP_PRIORITY`
/// over the base of the dialog layer it is laid out in, so that it paints
/// over the dialog it opened in and under one opened after that, and over
/// the page alone where no dialog holds it (gpui-base `popup.rs`,
/// `layer_priority`, as gpui-component's `Select` and `PopupMenu` lay theirs).
/// `layer_priority` is gpui-base's `#[doc(hidden)]` export: the base it adds
/// is a private value its dialogs set while they lay out their content, and
/// its one public user, `gpui_base::Popup`, owns the trigger and the placing
/// these widgets do themselves.
pub(super) fn priority() -> usize {
    gpui_base::layer_priority(gpui_base::POPUP_PRIORITY)
}

/// `child`, a placed popup, in a layer over the page at [`priority`], past
/// the window's edge where the application lets popups lie there.
pub(super) fn layer(child: impl gpui::IntoElement, cx: &App) -> AnyElement {
    let layer = deferred(child).with_priority(priority());
    #[cfg(feature = "gpui-fast")]
    let layer = if gpui_base::popups_beyond_window(cx) {
        layer.beyond_window()
    } else {
        layer
    };
    #[cfg(not(feature = "gpui-fast"))]
    let _ = cx;
    layer.into_any_element()
}

/// How much of the panel named `id` is drawn in this frame, on its way in by
/// the first of its motions while it is `open`, else out by the second from
/// where it stands; `None` once it is out.
pub(super) fn share_shown(
    id: &ElementId,
    open: bool,
    [enter, leave]: [Option<Motion>; 2],
    window: &mut Window,
    cx: &mut App,
) -> Option<f32> {
    let policy = Motion::policy(if open { enter } else { leave });
    Fade::kept((id.clone(), "shown"), !open, policy, window, cx)
}

/// The time a menu or a drop-down's list, closed by a click on one of its
/// rows, still stands before it goes (`timings.menu_linger_ms`); none by
/// default.
#[derive(Default)]
pub(super) struct Linger {
    until: Option<Instant>,
    _wake: Option<Task<()>>,
}

impl Linger {
    /// The time the installed theme states, from now on, and a frame of `cx`'s
    /// view at its end.
    pub(super) fn stated<T: 'static>(cx: &mut Context<T>) -> Self {
        let stated = ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| r.timings.menu_linger_ms);
        let Some(stands) = stated.map(|ms| Duration::from_millis(u64::from(ms))) else {
            return Self::default();
        };
        let Some(until) = cx.background_executor().now().checked_add(stands) else {
            return Self::default();
        };
        Self {
            until: Some(until),
            _wake: Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(stands).await;
                this.update(cx, |_, cx| cx.notify()).ok();
            })),
        }
    }

    /// Whether the panel still stands.
    pub(super) fn lasts(&self, cx: &App) -> bool {
        (self.until).is_some_and(|until| cx.background_executor().now() < until)
    }
}

thread_local! {
    /// Whether what is laid out now is on its way out ([`Inert`]).
    static LEAVING: Cell<bool> = const { Cell::new(false) };
}

/// Whether what is laid out now is inside a panel on its way out. A popup
/// open in there is then closed where it stands, with no focus moved and
/// nobody told: its layer, as every deferred one, is placed after the panel
/// and behind no mask of it, so open it would go on hearing the pointer.
pub(super) fn leaving() -> bool {
    LEAVING.get()
}

/// Runs `f` with what it lays out on its way out ([`leaving`]).
fn as_leaving<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            LEAVING.set(self.0);
        }
    }
    let _restore = Restore(LEAVING.replace(true));
    f()
}

/// What is on its way out, painted in full and heard by nobody: laid out
/// behind a mask that lets nothing through, so that no pointer is on any part
/// of it, and a move, a press or the wheel goes to what lies under it. What
/// opens a layer of its own inside it reads [`leaving`].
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
        (as_leaving(|| self.0.request_layout(window, cx)), ())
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
            as_leaving(|| self.0.prepaint(window, cx));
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

/// A popup the connector places, laid out as its child is and moved so that
/// its device origin is where KDE's Qt puts a popup on X11, where the theme
/// states that placement (`layout.popup_placement`
/// `PopupPlacement::GlobalRounded`, K558; [`global_rounded_shift`]); in
/// place elsewhere, and under Wayland, whose compositor tells the client
/// neither its window's logical place nor its device one (K559).
pub(super) struct QtPlaced {
    element: AnyElement,
    pointer: Option<AtPointer>,
    /// Whether a menu higher than the window stands from its top
    /// ([`QtPlaced::cut_to_window`]).
    cut: bool,
}

/// How far short of the cut height a menu still counts as cut to the
/// window: layout's rounding.
const CUT_EDGE: f32 = 0.01;

/// A context menu's pointer, for [`QtPlaced::at_pointer`].
#[derive(Clone, Copy)]
struct AtPointer {
    at: Point<Pixels>,
    rtl: bool,
    /// Whether it blocks the pointer where it is drawn.
    occludes: bool,
    /// Whether `at` is the pointer's, where a menu opened by a key has an
    /// element's corner: only a pointer's place is rounded as K701 read it.
    pointer: bool,
}

impl QtPlaced {
    /// `element`, placed as [`QtPlaced`] says.
    pub(super) fn new(element: impl gpui::IntoElement) -> Self {
        Self {
            element: element.into_any_element(),
            pointer: None,
            cut: false,
        }
    }

    /// A menu cut to the window where the theme cuts one
    /// ([`menu::cut_to_window`](super::menu::cut_to_window)): laid out as
    /// high as the window less [`CUT_SHORT`](super::menu::CUT_SHORT) (the
    /// menu's own room), it stands from the window's top, wherever it was
    /// opened (kde-more.md K1005).
    pub(super) fn cut_to_window(mut self) -> Self {
        self.cut = true;
        self
    }

    /// `element`, a context menu a theme stating
    /// `PopupPlacement::GlobalRounded` opened at the pointer `at` (K701 to
    /// K703), right to left where `rtl`, which gpui-base's `Positioner` laid
    /// on the pointer's side of it: right to left, where that slid it in at
    /// the window's left edge, flipped to the pointer's right where it fits
    /// there (K702); on X11, its place from the pointer's global logical
    /// place rounded ([`pointer_offset`]) where gpui rounds the press's
    /// place in the window, then as [`QtPlaced`] places a popup. Where `at`
    /// is not the `pointer`'s but an element's corner (a menu opened by a
    /// key, which K701 did not read), that corner is kept and not rounded
    /// as a pointer's. Where `occludes`, it blocks the pointer where it is
    /// drawn, which the `Positioner` cannot, not knowing the move.
    pub(super) fn at_pointer(
        element: impl gpui::IntoElement,
        at: Point<Pixels>,
        rtl: bool,
        occludes: bool,
        pointer: bool,
    ) -> Self {
        Self {
            element: element.into_any_element(),
            pointer: Some(AtPointer {
                at,
                rtl,
                occludes,
                pointer,
            }),
            cut: false,
        }
    }
}

impl Element for QtPlaced {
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
        (self.element.request_layout(window, cx), ())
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
        let rounded = on_x11(cx)
            && ThemeSource::of(cx)
                .and_then(|t| t.look(|r| Ok(r.layout.popup_placement)))
                .flatten()
                == Some(PopupPlacement::GlobalRounded);
        let origin = window.bounds().origin;
        let scale = window.scale_factor();
        let f = |v: Pixels| f32::from(v);
        let [mut x, mut y] = [0.0_f32; 2];
        let at_moved =
            |x: f32, y: f32| gpui::point(px(f(bounds.left()) + x), px(f(bounds.top()) + y));
        if let Some(AtPointer {
            at, rtl, pointer, ..
        }) = self.pointer
        {
            let width = f(bounds.size.width);
            let room = f(window.viewport_size().width);
            if rtl && f(at.x) - width < 0.0 && f(at.x) + width <= room {
                x = f(at.x) - f(bounds.left());
            }
            let laid = Bounds::new(at_moved(x, y), bounds.size);
            if let Some(offset) = (rounded && pointer)
                .then(|| pointer_offset(laid, at, origin, scale))
                .flatten()
            {
                x += f(offset.x);
                y += f(offset.y);
            }
        }
        if let Some(shift) = rounded
            .then(|| global_rounded_shift(at_moved(x, y), origin, scale))
            .flatten()
        {
            x += f(shift.x);
            y += f(shift.y);
        }
        let cut = f(window.viewport_size().height) - super::menu::CUT_SHORT;
        if self.cut && f(bounds.size.height) >= cut - CUT_EDGE && super::menu::cut_to_window(cx) {
            y = -f(bounds.top());
        }
        if self.pointer.is_some_and(|pointer| pointer.occludes) {
            window.insert_hitbox(
                Bounds::new(at_moved(x, y), bounds.size),
                gpui::HitboxBehavior::BlockMouse,
            );
        }
        window.with_element_offset(gpui::point(px(x), px(y)), |window| {
            self.element.prepaint(window, cx);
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
        self.element.paint(window, cx);
    }
}

/// How far a context menu `laid` in its window at the pointer `at`, the
/// window's logical origin on the screen `window`, moves at `scale` to
/// stand where KDE's Qt lays it in logical pixels on X11, before
/// [`global_rounded_shift`] (K701): Qt's `g` is the pointer's global
/// logical place rounded, `floor(W / s + at + 0.5)` on each axis, `W` the
/// window's device place, and the menu's offset in the window `g − w`, `w`
/// the window's logical place as Qt holds it, `floor(W / s + 0.5)`; gpui
/// rounds the pointer's place in the window, which differs where `W / s`
/// is no whole number. On an axis where the menu's start edge lies at the
/// pointer (its left, or its top) it moves to `g − w`; where its end edge
/// does (its right right to left, its bottom flipped above, K701, K703), to
/// `g − w` less its size; where it was slid in (K702), not at all. How a
/// half rounds was not measured (`PopupPlacement::GlobalRounded`'s doc).
/// `None` at a scale that is not positive and finite.
pub(super) fn pointer_offset(
    laid: Bounds<Pixels>,
    at: Point<Pixels>,
    window: Point<Pixels>,
    scale: f32,
) -> Option<Point<Pixels>> {
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    let s = f64::from(scale);
    let f = |v: Pixels| f64::from(f32::from(v));
    let axis = |start: Pixels, size: Pixels, at: Pixels, window: Pixels| {
        let device = (f(window) * s).round();
        let logical = device / s;
        let offset = (logical + f(at) + 0.5).floor() - (logical + 0.5).floor();
        let (start, size, at) = (f(start), f(size), f(at));
        let place = if (start - at).abs() <= 0.5 {
            offset
        } else if (start + size - at).abs() <= 0.5 {
            offset - size
        } else {
            start
        };
        let moved = place - start;
        moved.is_finite().then_some(px(moved as f32))
    };
    Some(gpui::point(
        axis(laid.left(), laid.size.width, at.x, window.x)?,
        axis(laid.top(), laid.size.height, at.y, window.y)?,
    ))
}

#[cfg(test)]
thread_local! {
    /// Whether a test has [`QtPlaced`] take its window for X11's, which
    /// gpui's test platform does not name.
    static X11_IN_TEST: Cell<bool> = const { Cell::new(false) };
}

/// Has [`QtPlaced`] on this thread take its window for X11's, or not.
#[cfg(test)]
pub(super) fn take_x11_in_test(on: bool) {
    X11_IN_TEST.with(|x11| x11.set(on));
}

/// Whether gpui's compositor is X11 (`App::compositor_name`).
fn on_x11(cx: &App) -> bool {
    #[cfg(test)]
    if X11_IN_TEST.with(Cell::get) {
        return true;
    }
    cx.compositor_name() == "X11"
}

/// How far a popup laid at `place` in its window, whose logical origin on
/// the screen is `window`, moves at `scale` to stand where KDE's Qt puts it
/// on X11 (K558, `PopupPlacement::GlobalRounded`): Qt holds the window's
/// logical place as its device place `W` over the scale rounded, `w =
/// floor(W / s + 0.5)`, the popup's global place `g` as `w` plus its offset
/// `o` in the window, and lays it at `floor(s × g + 0.5)`, that is
/// `floor(s × g + 0.5) − W` in the window, on each axis; gpui lays it at
/// `W` plus `s × place` rounded half toward zero, a device pixel off where
/// the two differ (at 1.25 with `W` 127 and `o` 10: Qt's 140, gpui's 139).
/// `W` is `window` times the scale, a whole number as gpui got it from the
/// window's device place, rounded back to it. Qt's offsets are whole
/// pixels; a `place` that is not is taken as it is. `None` at a scale that
/// is not positive and finite.
pub(super) fn global_rounded_shift(
    place: Point<Pixels>,
    window: Point<Pixels>,
    scale: f32,
) -> Option<Point<Pixels>> {
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    let s = f64::from(scale);
    let axis = |place: Pixels, window: Pixels| {
        let device = (f64::from(f32::from(window)) * s).round();
        let w = (device / s + 0.5).floor();
        let o = f64::from(f32::from(place));
        let at = (s * (w + o) + 0.5).floor() - device;
        let shift = at / s - o;
        shift.is_finite().then_some(px(shift as f32))
    };
    Some(gpui::point(
        axis(place.x, window.x)?,
        axis(place.y, window.y)?,
    ))
}

/// What closing a popup does.
pub(super) type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// A popup in its [`Panel`], under a control, at its leading edge, or over
/// it where the window has no room below; in gpui-component's popover's
/// where the theme states no panel that can be drawn.
pub(super) struct Popup {
    pub(super) id: ElementId,
    /// Open, or leaving (or gone).
    pub(super) open: bool,
    pub(super) under: Bounds<Pixels>,
    /// Run by a press outside it and by Escape.
    pub(super) close: Close,
    /// The panel it is drawn in.
    pub(super) panel: Panel,
    /// Where the panel's outer top left corner is set as it is prepainted,
    /// before its content.
    pub(super) left: Option<PanelOrigin>,
}

/// The panel a [`Popup`] is drawn in.
pub(super) enum Panel {
    /// `menu.panel`, appearing over its transition and leaving over
    /// `menu.exit_transition`.
    Menu,
    /// [`CalendarPanel::of`]'s: `calendar.popup`, or where it states nothing
    /// (`CalendarWidget::popup`) the menu's, appearing over its transition
    /// and leaving over `menu.exit_transition`.
    Calendar,
    /// A box of its own, which appears and leaves at once: its fill,
    /// corners and padding, the padding counted from the box's edge.
    Own(Box<PartStyle>),
}

/// A panel's outer top left corner, in the window ([`Popup::left`]).
pub(super) type PanelOrigin = Rc<Cell<Option<gpui::Point<Pixels>>>>;

/// The popup's [`Panel`], and how it appears and leaves.
struct PanelLook {
    part: PartStyle,
    home: &'static str,
    /// The padding on a side the part states none of, in rems.
    room: f32,
    /// gpui-component's shadow, for a part that states none.
    shadow: Vec<BoxShadow>,
    enter: Option<Motion>,
    leave: Option<Motion>,
    /// How it unrolls as it comes.
    unroll: Option<Unroll>,
}

/// The padding gpui-component's date picker gives its calendar's popover
/// (`time/date_picker.rs`, `p_3`), in rems.
const CALENDAR_ROOM: f32 = 0.75;

/// The home of the panel a date field's calendar opens in.
const CALENDAR_HOME: &str = "calendar.popup";

/// The panel a date field's calendar opens in.
pub(super) struct CalendarPanel {
    pub(super) part: PartStyle,
    /// Where the theme states it.
    pub(super) home: &'static str,
    /// The padding on a side the part states none of, in rems.
    pub(super) room: f32,
}

impl CalendarPanel {
    /// `calendar.popup`, or where it states nothing the menu's panel
    /// ([`panel_of`](super::menu::panel_of)), padded as gpui-component pads
    /// its date picker's: the menu's own padding is its rows'.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) at the home of a panel gpui cannot draw,
    /// and at `calendar.popup` where the theme states no panel at all.
    pub(super) fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let own = &r.calendar.popup;
        let panel = if own.stated.is_empty() {
            let mut part = super::menu::panel_of(r);
            let padding = PartStated::PADDING_TOP
                | PartStated::PADDING_RIGHT
                | PartStated::PADDING_BOTTOM
                | PartStated::PADDING_LEFT;
            part.stated = part.stated.difference(padding);
            if part.stated.is_empty() {
                return Err(crate::Unmapped(CALENDAR_HOME));
            }
            Self {
                part,
                home: "menu.panel",
                room: CALENDAR_ROOM,
            }
        } else {
            Self {
                part: own.clone(),
                home: CALENDAR_HOME,
                room: 0.0,
            }
        };
        PartFrame::new(&panel.part, panel.home)?;
        Ok(panel)
    }
}

impl PanelLook {
    fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let part = super::menu::panel_of(r);
        Ok(Self {
            room: super::menu::KIT_PANEL_PADDING,
            shadow: shadows::menu(r, &part),
            unroll: Unroll::of(r.menu.unroll.as_ref()),
            ..Self::menus(r, part, "menu.panel")?
        })
    }

    /// The panel a calendar opens in ([`CalendarPanel::of`]).
    fn calendar(r: &ResolvedTheme) -> Mapped<Self> {
        let CalendarPanel { part, home, room } = CalendarPanel::of(r)?;
        let look = Self::menus(r, part, home)?;
        if home == CALENDAR_HOME {
            return Ok(look);
        }
        Ok(Self {
            room,
            shadow: shadows::menu(r, &look.part),
            unroll: Unroll::of(r.menu.unroll.as_ref()),
            ..look
        })
    }

    /// `part`, read at `home`, appearing over its transition and leaving as
    /// a menu does.
    fn menus(r: &ResolvedTheme, part: PartStyle, home: &'static str) -> Mapped<Self> {
        PartFrame::new(&part, home)?;
        Ok(Self {
            room: 0.0,
            shadow: shadows::popover(r, &part),
            enter: Motion::drawn(part.transition),
            leave: Motion::drawn(r.menu.exit_transition),
            unroll: None,
            part,
            home,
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
        let look = match self.panel {
            Panel::Own(part) => Some(PanelLook {
                part: *part,
                home: "calendar.year_popup",
                room: 0.0,
                shadow: Vec::new(),
                enter: None,
                leave: None,
                unroll: None,
            }),
            Panel::Menu => ThemeSource::of(cx).and_then(|t| t.look(PanelLook::of)),
            Panel::Calendar => ThemeSource::of(cx).and_then(|t| t.look(PanelLook::calendar)),
        };
        let motions = look.as_ref().map_or([None; 2], |l| [l.enter, l.leave]);
        let share = share_shown(&self.id, self.open, motions, window, cx);
        let rolls = window.use_keyed_state((self.id.clone(), "unrolled"), cx, |_, _| {
            Unrolling::default()
        });
        let Some(share) = share else {
            // Opened again, it unrolls anew.
            rolls.update(cx, |rolls, _| *rolls = Unrolling::default());
            return None;
        };
        let unroll = look.as_ref().and_then(|l| l.unroll).filter(|_| self.open);
        let (cut, _) = rolls.update(cx, |rolls, cx| rolls.sample(!self.open, unroll, window, cx));
        let content = content(window, cx);
        let frame = look
            .as_ref()
            .and_then(|l| Some((PartFrame::new(&l.part, l.home).ok()?, l)));
        let panel = match frame {
            Some((frame, l)) => {
                let own = [f32::from(window.rem_size()) * l.room; 4];
                let [top, right, bottom, left] = padding_inside(&l.part, own, l.home).map(px);
                frame
                    .casting(&l.part, l.shadow.clone())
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
            None => div()
                .popover_style(cx)
                .p(rems(CALENDAR_ROOM))
                .child(content)
                .into_any_element(),
        };
        let above = Rc::new(Cell::new(false));
        let panel = cut.laid(panel, {
            let above = above.clone();
            move || above.get()
        });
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
            .align(Align::Start)
            .on_position(move |at| above.set(at.placement == Some(Placement::Top)));
        Some(layer(positioner.child(QtPlaced::new(surface)), cx))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px};

    use super::global_rounded_shift;

    /// K558: a popup `o` px into a window at device `W` lands, in the
    /// window, at `floor(s × (floor(W / s + 0.5) + o) + 0.5) − W`: at 0.75,
    /// `W` 76, `o` 10, at 83 − 76 (the doc's example of
    /// `PopupPlacement::GlobalRounded`); at 1.25, `W` 127, `o` 10, at 140 −
    /// 127, where gpui's `W` plus 12.5 rounded half toward zero is 139; at a
    /// scale of 1 in place; at no scale, no answer.
    #[test]
    fn a_popup_moves_to_qts_rounded_global_place() {
        for (scale, device, place, at) in [
            (0.75_f32, 76.0_f32, 10.0_f32, 7.0_f32),
            (1.25, 127.0, 10.0, 13.0),
            (1.0, 40.0, 10.0, 10.0),
        ] {
            let window = px(device / scale);
            let Some(shift) =
                global_rounded_shift(point(px(place), px(place)), point(window, window), scale)
            else {
                panic!("{scale}: no shift");
            };
            for moved in [shift.x, shift.y] {
                let device_at = (place + f32::from(moved)) * scale;
                assert!(
                    (device_at - at).abs() < 1e-3,
                    "{scale}: at {device_at}, not {at}"
                );
            }
        }
        assert_eq!(
            global_rounded_shift(point(px(1.0), px(1.0)), point(px(0.0), px(0.0)), 0.0),
            None
        );
    }
}
