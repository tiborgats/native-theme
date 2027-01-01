//! The window's scale for the part painter (spec I1): iced 0.14 gives a
//! widget none (no accessor on `Renderer`; `Limits`, `Layout` and `Shell`
//! are logical; X11 sends no `Rescaled` at the start), so the application
//! hands it in through [`window_scale`], which [`window_scale_changes`]
//! tells it when to ask again.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::thread::LocalKey;

use iced_core::layout::{self, Layout};
use iced_core::widget::operation::{Focusable, Scrollable, TextInput};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    keyboard, mouse, overlay, renderer, window,
};
use iced_futures::Subscription;
use native_theme::{PopupPlacement, RasterRule};

/// The scale drawn at where no [`window_scale`] states one: the spec's I1
/// ("unwrapped, `None`, non-finite or not above 0: drawn as for scale 1").
const UNSTATED: f32 = 1.0;

/// How near a whole logical pixel a side counts as on it: what adding up a
/// layout's `f32`s leaves.
pub(crate) const WHOLE: f32 = 1.0 / 256.0;

thread_local! {
    /// The scale of the window being drawn or taking an event, as the
    /// innermost [`window_scale`] doing so now states it.
    static SCALE: Cell<Option<f32>> = const { Cell::new(None) };
    /// How far up the scroll areas drawing now move what they draw.
    static SCROLLED: Cell<f32> = const { Cell::new(0.0) };
    /// Whether a [`window_scale`] round the widgets taking an event now
    /// leaves the focus with one of them ([`one_focus`]).
    static ONE_FOCUS: Cell<bool> = const { Cell::new(false) };
    /// Whether a widget round which the innermost [`window_scale`] takes a
    /// key press now held the keyboard focus before it ([`focus_held`]).
    static FOCUS_HELD: Cell<Option<bool>> = const { Cell::new(None) };
    /// The box of the KDE widget whose parts are being painted, where its
    /// painter states one ([`with_widget`]).
    static WIDGET: Cell<Option<Rectangle>> = const { Cell::new(None) };
    /// Whether that box is an item view's row or cell ([`with_item`]).
    static ITEM: Cell<bool> = const { Cell::new(false) };
    /// The box of the part being painted whose theme cuts its fill and
    /// its stroke to it on whole device pixels ([`with_clip`]).
    static CLIP: Cell<Option<Rectangle>> = const { Cell::new(None) };
    /// The last scale [`device_scale`] was asked for and its decimal.
    static DECIMAL: Cell<(f32, f64)> = const { Cell::new((1.0, 1.0)) };
    /// Whether the frame being painted is a view's whose line lies in a
    /// column of its own beside the view's child ([`with_frame_column`]).
    static FRAME_COLUMN: Cell<bool> = const { Cell::new(false) };
    /// Whether the part being painted is one Qt Quick's scene graph draws
    /// ([`with_scene_graph`]).
    static SCENE_GRAPH: Cell<bool> = const { Cell::new(false) };
    /// The theme's raster rule (`layout.raster_rule`), as the innermost
    /// [`window_scale_ruled`] states it ([`qt_raster`]).
    static RASTER: Cell<Option<RasterRule>> = const { Cell::new(None) };
    /// The room the innermost [`window_scale`] laying out now is given, the
    /// window's where it wraps the window's view ([`window_size`]).
    static WINDOW: Cell<Option<Size>> = const { Cell::new(None) };
    /// The device origin of the window's client area on the screen, as the
    /// innermost [`window_scale_at`] states it ([`origin`]).
    static ORIGIN: Cell<Option<Point>> = const { Cell::new(None) };
    /// The opaque colour under the part being painted, where its painter
    /// knows it ([`with_ground`]).
    static GROUND: Cell<Option<Color>> = const { Cell::new(None) };
    /// Where the item view that took the Menu key now asks the context
    /// menu round it to open ([`menu_key_at`]).
    static MENU_KEY_AT: Cell<Option<Point>> = const { Cell::new(None) };
    /// What the item view that took the Menu key with no item current asks
    /// the context menu round it to set when that menu closes
    /// ([`menu_key_closing`]).
    static MENU_KEY_CLOSING: RefCell<Option<Rc<Cell<bool>>>> = const { RefCell::new(None) };
    /// Which way a widget that takes the key press now asks the focus to go
    /// on from it ([`leave_focus`]).
    static LEAVES: Cell<Option<bool>> = const { Cell::new(None) };
    /// Whether a bar's title takes the focus from the widget that holds it
    /// ([`take_focus`]).
    static TAKES: Cell<bool> = const { Cell::new(false) };
}

/// Asks the innermost [`window_scale`] to take the focus from the widget that
/// holds it, for a bar's title that has it and is no widget of its own; to
/// be called while the widgets take an event, and nothing where no
/// [`window_scale`] is round them.
#[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
pub(crate) fn take_focus() {
    if ONE_FOCUS.with(Cell::get) {
        TAKES.with(|takes| takes.set(true));
    }
}

/// Asks the innermost [`window_scale`] to give the focus to the control
/// after the one that takes the key press now, where `next`, else to the
/// one before it, as Tab and Shift+Tab do; nothing where none is round it,
/// a widget of iced's having no way to move the focus to another: the key
/// then goes on to the application.
pub(crate) fn leave_focus(next: bool) {
    if focus_held().is_some() {
        LEAVES.with(|leaves| leaves.set(Some(next)));
    }
}

/// Whether `event` is a press of the Menu key (iced's `Named::ContextMenu`),
/// a repeat too.
pub(crate) fn is_menu_key(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::ContextMenu),
            ..
        })
    )
}

/// Whether `event` is one an item view may ask the context menu round it at
/// ([`menu_key_at`]): a press of the Menu key ([`is_menu_key`]), its
/// release, or a press of Shift+F10. Which of them opens it is the view's.
pub(crate) fn asks_for_menu(event: &Event) -> bool {
    use keyboard::key::Named;
    is_menu_key(event)
        || match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::F10),
                modifiers,
                ..
            }) => *modifiers == keyboard::Modifiers::SHIFT,
            Event::Keyboard(keyboard::Event::KeyReleased {
                key: keyboard::Key::Named(Named::ContextMenu),
                ..
            }) => true,
            _ => false,
        }
}

/// States `point`, in the window, as where the context menu round the item
/// view that takes the Menu key now opens, as Qt's item view opens it at
/// the current item's centre (kde-more.md K1185); read and cleared by the
/// context menu round it ([`take_menu_key_at`]).
pub(crate) fn menu_key_at(point: Point) {
    MENU_KEY_AT.with(|at| at.set(Some(point)));
}

/// Where the Menu key opens the context menu round an item view for its
/// current item, whose box lies at `item` in the window and is drawn
/// `scrolled` up and left in the view whose top left corner is at `view`:
/// that box's centre as Qt's `QRect::center()` takes it in the view,
/// (left + right) / 2 and (top + bottom) / 2 with the right and bottom
/// edges inside the box, the division truncated toward zero, wherever the
/// box lies, out of view too, then placed in the window: x + (w − 1) / 2
/// and y + (h − 1) / 2 of the box in the view, the half rounded down where
/// that centre lies at or past the view's left or top edge and up where
/// before it. A row 24 high at −72 in a view at 2 opens at −58, not at the
/// −59 of rounding down (probe Q72, K1218, K1219; K1185).
pub(crate) fn menu_key_item_point(item: Rectangle, scrolled: Vector, view: Point) -> Point {
    let centre = |start: f32, length: f32, origin: f32| {
        let (start, half) = (start - origin, (length - 1.0) / 2.0);
        let half = if start + half < 0.0 {
            half.ceil()
        } else {
            half.floor()
        };
        origin + start + half
    };
    Point::new(
        centre(item.x - scrolled.x, item.width, view.x),
        centre(item.y - scrolled.y, item.height, view.y),
    )
}

/// Where the Menu key opens the context menu round an item view at `view`
/// in the window with no current item: w / 2 and (h − 1) / 2 of the view,
/// rounded down, in both directions (probe Q72, K1220).
pub(crate) fn menu_key_view_point(view: Rectangle) -> Point {
    Point::new(
        view.x + (view.width / 2.0).floor(),
        view.y + ((view.height - 1.0) / 2.0).floor(),
    )
}

/// The point [`menu_key_at`] stated, cleared.
pub(crate) fn take_menu_key_at() -> Option<Point> {
    MENU_KEY_AT.with(Cell::take)
}

/// States `closed` as what the context menu round the item view that took
/// the Menu key with no item current sets when the menu it opens closes, as
/// Qt's view, given the focus back by the closed menu, makes its first item
/// current, nothing selected (probe Q72, K1220; K1185); read and cleared
/// by that context menu ([`take_menu_key_closing`]).
pub(crate) fn menu_key_closing(closed: Rc<Cell<bool>>) {
    MENU_KEY_CLOSING.with(|closing| closing.replace(Some(closed)));
}

/// What [`menu_key_closing`] stated, cleared.
pub(crate) fn take_menu_key_closing() -> Option<Rc<Cell<bool>>> {
    MENU_KEY_CLOSING.with(RefCell::take)
}

/// What an item view stated at the Menu key for the context menu round it
/// ([`menu_key_at`], [`menu_key_closing`]) cleared at an `event` other than
/// the Menu key's and Shift+F10 ([`asks_for_menu`]), which no view states
/// anything at: where no context menu round the view took it at that key's
/// own event, none being round it or the one round it being open already,
/// it is nobody's after that event.
pub(crate) fn menu_key_settle(event: &Event) {
    if !asks_for_menu(event) {
        let _ = take_menu_key_at();
        let _ = take_menu_key_closing();
    }
}

/// `draw` with `ground` stated as the opaque colour under the part it
/// paints, where its painter knows it (an item view's row over the view's
/// own fill), none where `None` or not opaque, restored after it as
/// [`with_scale`] does: a part Qt's raster engine lays ([`qt_raster`]) is
/// then laid over that colour in Qt's 8-bit arithmetic on every pixel of
/// its box, as Qt paints it over what the view drew, so that a pixel its
/// brush and its pen cover in part holds Qt's colour (kde-more.md K306,
/// K461: a hovered row's corner pixels).
pub(crate) fn with_ground<R>(ground: Option<Color>, draw: impl FnOnce() -> R) -> R {
    with(&GROUND, ground.filter(|ground| ground.a >= 1.0), draw)
}

/// The colour [`with_ground`] states now, where one does and [`qt_raster`]
/// holds.
pub(crate) fn ground() -> Option<Color> {
    GROUND.with(Cell::get).filter(|_| qt_raster())
}

/// The room the innermost [`window_scale`] laying out its content or an
/// overlay of it now is given: the window's logical size where it wraps the
/// window's view, as the documentation of [`window_scale`] has it.
pub(crate) fn window_size() -> Option<Size> {
    WINDOW
        .with(Cell::get)
        .filter(|size| size.width.is_finite() && size.height.is_finite())
}

/// `draw` of a part Qt Quick's scene graph draws in KDE (a Kirigami item's
/// background), restored after it as [`with_scale`] does: below scale 1 its
/// line is a box's edge at s × its logical place, each physical pixel at the
/// part of it the line covers, not Qt's 1 px pen, and nothing clips it to a
/// widget's span (kde-more.md K269 (3), K412: the dialog's 1 px border one
/// partial physical pixel at 0.75, #e7e8ea where it covers half of it, the
/// fill from ceil(s (x + 1)) in 48 of 48 cases).
pub(crate) fn with_scene_graph<R>(draw: impl FnOnce() -> R) -> R {
    with(&WIDGET, None, || with(&SCENE_GRAPH, true, draw))
}

/// Whether a [`with_scene_graph`] holds now.
pub(crate) fn scene_graph() -> bool {
    SCENE_GRAPH.with(Cell::get)
}

/// Whether the part painter lays what it draws as Qt's raster engine and
/// its thin pen do: where the innermost [`window_scale_ruled`] drawing or
/// taking an event now states [`RasterRule::QtRaster`] (kde-breeze's
/// `layout.raster_rule`; kde-more.md K215, K252, K388, K389, K409). Where
/// it states none, or a [`window_scale`] or [`window_scale_at`] wraps what
/// is drawn, iced's own drawing is used: no Qt pen, brush or thin pen, and
/// no cut to a widget's device span.
pub(crate) fn qt_raster() -> bool {
    matches!(RASTER.with(Cell::get), Some(RasterRule::QtRaster))
}

/// `draw` with the raster rule `rule` stated ([`qt_raster`]), restored
/// after it as [`with_scale`] does.
#[cfg(test)]
pub(crate) fn with_raster<R>(rule: Option<RasterRule>, draw: impl FnOnce() -> R) -> R {
    with(&RASTER, rule, draw)
}

/// [`with_scale`] with Qt's raster rule stated too, as kde-breeze's
/// [`window_scale_ruled`] states them.
#[cfg(test)]
pub(crate) fn with_qt_scale<R>(scale: Option<f32>, draw: impl FnOnce() -> R) -> R {
    with_raster(Some(RasterRule::QtRaster), || with_scale(scale, draw))
}

/// `draw` of a frame whose per-side line lies in a column of its own,
/// outside the view's child, restored after it as [`with_scale`] does:
/// K167's page list, whose frame is its last logical column beside its
/// viewport (probe G9, K452), so below scale 1 the line is cut to that
/// column's device span. Every other per-side line is a pen line on its
/// middle (K404: a header's bottom line on floor(s × 189.5)).
pub(crate) fn with_frame_column<R>(draw: impl FnOnce() -> R) -> R {
    with(&FRAME_COLUMN, true, draw)
}

/// Whether a [`with_frame_column`] holds now.
pub(crate) fn frame_column() -> bool {
    FRAME_COLUMN.with(Cell::get)
}

/// Whether a [`window_scale`] round the widget taking an event now takes
/// the focus from the others where the event gives it to that one: else a
/// focus the widget took unheard would leave two widgets with it.
pub(crate) fn keeps_one_focus() -> bool {
    ONE_FOCUS.with(Cell::get)
}

/// Whether a widget held iced's keyboard focus before the key press the
/// widgets round which the innermost [`window_scale`] takes it now (iced's
/// own text input among them), of an overlay's the overlay's own: `None`
/// where no [`window_scale`] wraps them or the event is no key press.
#[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
pub(crate) fn focus_held() -> Option<bool> {
    FOCUS_HELD.with(Cell::get)
}

/// The scale the innermost [`window_scale`] drawing or taking an event now
/// states, where it is finite and above 0.
pub(crate) fn stated() -> Option<f32> {
    SCALE
        .with(Cell::get)
        .filter(|scale| scale.is_finite() && *scale > 0.0)
}

/// The scale the part painter draws at: the [`stated`] one, else
/// [`UNSTATED`].
pub(crate) fn current() -> f32 {
    stated().unwrap_or(UNSTATED)
}

/// `scale` as the double the platform states it: the shortest decimal that
/// gives back the `f32` (0.9, not 0.89999997615814209), which Qt holds as a
/// double. A rule of whole device pixels taken from KDE needs it: floor(s ×
/// c) by the `f32`'s own value lies a pixel low for 39 of the whole c below
/// 400 at 0.9 (10, 20, 30, ...) and 32 at 0.7 (the ruling on scales below
/// 1, part 2, section 2; K130's mark at 10 on 8 at 0.9, KDE 9).
/// The decimal is worked out once for each scale in turn: the last one
/// asked for is kept.
pub(crate) fn device_scale(scale: f32) -> f64 {
    let (kept, decimal) = DECIMAL.with(Cell::get);
    if kept.to_bits() == scale.to_bits() {
        return decimal;
    }
    let decimal = match scale.to_string().parse::<f64>() {
        Ok(stated) => stated,
        Err(_) => f64::from(scale),
    };
    DECIMAL.with(|cell| cell.set((scale, decimal)));
    decimal
}

/// `draw` with `bounds` stated as the box of the KDE widget whose parts it
/// paints, in the coordinates it draws in, restored after it as
/// [`with_scale`] does: below scale 1 the part painter cuts a part's fill
/// and its pen to that box's device span ([`on_span`]), as KDE clips a
/// widget's painting, or an item view's cell's, to it (rule CHILD; K217,
/// K413). A widget whose part fills its whole box states it; one whose
/// part lies inside its box (a combo box's margin) states the box.
pub(crate) fn with_widget<R>(bounds: Rectangle, draw: impl FnOnce() -> R) -> R {
    with(&ITEM, false, || with(&WIDGET, Some(bounds), draw))
}

/// [`with_widget`] of an item view's row or cell, `bounds` its rect: a fill
/// that reaches its side fills the device rows and columns of its span
/// whole (probe Q6, K508).
pub(crate) fn with_item<R>(bounds: Rectangle, draw: impl FnOnce() -> R) -> R {
    with(&ITEM, true, || with(&WIDGET, Some(bounds), draw))
}

/// The box [`with_widget`] states now, where one does and [`qt_raster`]
/// holds: a widget's painting is cut to its device span by Qt's rule only.
pub(crate) fn widget() -> Option<Rectangle> {
    WIDGET.with(Cell::get).filter(|_| qt_raster())
}

/// Whether the box [`widget`] gives is an item's ([`with_item`]).
pub(crate) fn item() -> bool {
    ITEM.with(Cell::get)
}

/// `bounds`, in the window less the scroll areas' move along y
/// ([`scrolled`]), cut to its device span at `scale` below 1 ([`span`]) on
/// both axes, the move put back: what KDE paints of a widget there, a
/// child's painting clipped to it (rule CHILD), under Qt's raster rule
/// ([`qt_raster`]). `bounds` itself at 1 and above, where the scale is not
/// finite and above 0, or where no such rule is stated.
pub(crate) fn on_span(bounds: Rectangle, scale: f32) -> Rectangle {
    if !(scale.is_finite() && scale > 0.0 && scale < 1.0 && qt_raster()) {
        return bounds;
    }
    on_device_pixels(bounds, scale)
}

/// `draw` with `clip` stated as the box of the part being painted whose
/// theme cuts its fill and its stroke to it on whole device pixels
/// (`PartClip::DevicePixelBox`; [`on_device_pixels`]), none where `None`,
/// restored after it as [`with_scale`] does.
pub(crate) fn with_clip<R>(clip: Option<Rectangle>, draw: impl FnOnce() -> R) -> R {
    with(&CLIP, clip, draw)
}

/// The box [`with_clip`] states now, where one does.
pub(crate) fn clip() -> Option<Rectangle> {
    CLIP.with(Cell::get)
}

/// `bounds`, in the window less the scroll areas' move along y
/// ([`scrolled`]), on whole device pixels at `scale` ([`span`]: each edge
/// times the scale, rounded halves away from zero), the move put back: the
/// box a part's `PartClip::DevicePixelBox` cuts its painting to, as Qt's
/// painter takes the clip of a rectangle (`native_theme::qt_clip_rect`).
/// `bounds` itself where the scale is not finite and above 0.
pub(crate) fn on_device_pixels(bounds: Rectangle, scale: f32) -> Rectangle {
    if !(scale.is_finite() && scale > 0.0) {
        return bounds;
    }
    let moved = scrolled();
    let s = device_scale(scale);
    let (left, right) = span(bounds.x, bounds.width, scale);
    let (top, bottom) = span(bounds.y - moved, bounds.height, scale);
    let logical = |v: f64| (v / s) as f32;
    let (x, y) = (logical(left), logical(top) + moved);
    Rectangle {
        x,
        y,
        width: (logical(right) - logical(left)).max(0.0),
        height: (logical(bottom) - logical(top)).max(0.0),
    }
}

/// `bounds`, a popup's (a drop-down's list, a menu), as the theme's
/// `layout.popup_placement` lays a window of its own at `scale`. Under
/// [`PopupPlacement::GlobalRounded`] (kde-breeze: kde-more.md K558, K559;
/// rule WIN, the ruling on scales below 1, part 2, section 1; K132-cont:
/// 150 wide is 113 device pixels at 0.75, 151 high 91 at 0.6 and 76 at
/// 0.5; K558: 380 x 241 is 475 x 301 at 1.25): from the device pixel
/// r(s × x) on, r(s × width) device pixels wide, the same along y,
/// r(v) = floor(v + 0.5), s the stated decimal ([`device_scale`]); where a
/// [`window_scale_at`] states the window's device origin W, the place is
/// r(s × g) less W, g = r(W / s) + x the place on the screen as Qt holds
/// it (K558: 24 of 24 placements at 0.75 and 1.25). A window is not
/// scrolled. `bounds` itself where the theme states no placement, or where
/// the scale is not finite and above 0.
pub(crate) fn on_window(
    bounds: Rectangle,
    scale: f32,
    placement: Option<PopupPlacement>,
) -> Rectangle {
    if !matches!(placement, Some(PopupPlacement::GlobalRounded))
        || !(scale.is_finite() && scale > 0.0)
    {
        return bounds;
    }
    let s = device_scale(scale);
    let r = |v: f64| (v + 0.5).floor();
    let device = |v: f32| r(s * f64::from(v));
    let on_screen = |v: f32, origin: f64| r(s * (r(origin / s) + f64::from(v))) - origin;
    let (x, y) = match origin() {
        Some((ox, oy)) => (on_screen(bounds.x, ox), on_screen(bounds.y, oy)),
        None => (device(bounds.x), device(bounds.y)),
    };
    let logical = |v: f64| (v / s) as f32;
    Rectangle {
        x: logical(x),
        y: logical(y),
        width: logical(device(bounds.width)),
        height: logical(device(bounds.height)),
    }
}

/// `point`, a place in the window laid out now, rounded to a whole logical
/// pixel as Qt rounds the pointer's place on the screen, r(v) =
/// floor(v + 0.5) (kde-more.md K701): where a [`window_scale_at`] states
/// the window's device origin W, r(W / s + v) less r(W / s), s the stated
/// decimal ([`device_scale`]), which [`on_window`] then puts at r(s × g)
/// less W, g the rounded place on the screen; else r(v), as though the
/// window started at the screen's origin.
#[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
pub(crate) fn pointer_on_screen(point: Point, scale: f32) -> Point {
    let r = |v: f64| (v + 0.5).floor();
    let (ox, oy) = match origin() {
        Some((ox, oy)) if scale.is_finite() && scale > 0.0 => {
            let s = device_scale(scale);
            (ox / s, oy / s)
        }
        _ => (0.0, 0.0),
    };
    let round = |v: f32, o: f64| (r(o + f64::from(v)) - r(o)) as f32;
    Point::new(round(point.x, ox), round(point.y, oy))
}

/// The logical length of a window `length` long at `scale` below 1 as KDE
/// lays it (rule WIN): r(r(s × `length`) / s), r(v) = floor(v + 0.5), s
/// the stated decimal ([`device_scale`]), the size of a Kirigami window's
/// overlay a dialog is placed in (kde-more.md K412: 801 is 802 at 0.6 and
/// 0.5, 799 is 798 at 0.6 and 800 at 0.5); `length` itself at 1 and above,
/// or where the scale is not finite and above 0.
pub(crate) fn window_length(length: f32, scale: f32) -> f32 {
    if !(scale.is_finite() && scale > 0.0 && scale < 1.0) {
        return length;
    }
    let s = device_scale(scale);
    let device = (s * f64::from(length) + 0.5).floor();
    (device / s + 0.5).floor() as f32
}

/// A widget's device span along one axis at `scale` below 1, as KDE lays a
/// child widget there (rule CHILD, the ruling on scales below 1, part 2,
/// sections 1 and 4; kde-more.md K409): from the device pixel r(s × `at`)
/// to r(fma(s, `length`, s × `at`)), that end not in it, `at` and `length`
/// logical from the window's origin, s the stated decimal
/// ([`device_scale`]), halves away from zero. Where s × (`at` + `length`)
/// is a decimal half at 0.7 (x 12, 13 wide) the far edge is not stated:
/// the fused sum is one Qt build's, the unfused another's (K409, K423), and
/// this crate's end there is the fused one, claimed by no test.
pub(crate) fn span(at: f32, length: f32, scale: f32) -> (f64, f64) {
    let s = device_scale(scale);
    let first = s * f64::from(at);
    (first.round(), s.mul_add(f64::from(length), first).round())
}

/// `draw` with the scale `scale` stated, the one stated before restored
/// after it, also where `draw` unwinds.
pub(crate) fn with_scale<R>(scale: Option<f32>, draw: impl FnOnce() -> R) -> R {
    with(&SCALE, scale, draw)
}

/// How far up, in logical pixels, the crate's scroll areas round what is
/// being drawn move it ([`with_scrolled`]).
pub(crate) fn scrolled() -> f32 {
    SCROLLED.with(Cell::get)
}

/// `draw` of a scroll area's content, moved up by `by` more than the area
/// itself, restored after it as [`with_scale`] does.
pub(crate) fn with_scrolled<R>(by: f32, draw: impl FnOnce() -> R) -> R {
    with(&SCROLLED, scrolled() + by, draw)
}

/// `bounds` with no side across a physical pixel it need not cross: where a
/// [`window_scale`] states the scale, a side off the whole logical pixels,
/// where room shared out or halved puts one, lies on the nearest physical
/// one. A side on a whole logical pixel stays there at every scale, as a KDE
/// widget's sides, which are whole numbers, do. Where the theme states no
/// `layout.raster_rule` `QtRaster` ([`qt_raster`]), `bounds` as they are,
/// for iced to place as its renderers do: the part painter hands such a
/// part's quads to iced snapped as its own are
/// (`crate::paint::snapped_as_iced`).
pub(crate) fn on_pixels(bounds: Rectangle) -> Rectangle {
    let Some(scale) = stated().filter(|_| qt_raster()) else {
        return bounds;
    };
    let side = |at: f32, scrolled: f32| {
        let at = at - scrolled;
        let placed = if (at - at.round()).abs() < WHOLE {
            at
        } else {
            (at * scale).round() / scale
        };
        placed + scrolled
    };
    let (x, y) = (side(bounds.x, 0.0), side(bounds.y, scrolled()));
    Rectangle {
        x,
        y,
        width: side(bounds.x + bounds.width, 0.0) - x,
        height: side(bounds.y + bounds.height, scrolled()) - y,
    }
}

/// `draw` with `value` in `cell`, the value before put back after it, also
/// where `draw` unwinds; where the thread's `cell` is already gone (the
/// thread ending), `draw` alone, as it cannot be set.
pub(crate) fn with<T: Copy + 'static, R>(
    cell: &'static LocalKey<Cell<T>>,
    value: T,
    draw: impl FnOnce() -> R,
) -> R {
    let _restore = set(cell, value);
    draw()
}

/// Puts the value it holds back in its cell when dropped.
pub(crate) struct Restore<T: Copy + 'static>(&'static LocalKey<Cell<T>>, T);

impl<T: Copy + 'static> Drop for Restore<T> {
    fn drop(&mut self) {
        let _ = self.0.try_with(|cell| cell.set(self.1));
    }
}

/// `value` in `cell` until what this returns is dropped, the value before
/// put back then; nothing where the thread's `cell` is already gone.
fn set<T: Copy + 'static>(cell: &'static LocalKey<Cell<T>>, value: T) -> Option<Restore<T>> {
    (cell.try_with(|cell| cell.replace(value)).ok()).map(|before| Restore(cell, before))
}

/// [`with_widget`] for the rest of a painter's `draw`: `bounds` stated as
/// the widget's box until what this returns is dropped.
#[must_use = "the box is stated only while what this returns is kept"]
pub(crate) fn widget_drawn(bounds: Rectangle) -> Option<Restore<Option<Rectangle>>> {
    set(&WIDGET, Some(bounds))
}

/// The windows whose scale may have changed, as an iced [`Subscription`]:
/// each window when it opens and when its scale changes. On each, ask
/// iced for the window's scale (`iced::window::scale_factor(id)`), multiply
/// it by the application's own `scale_factor` where it sets one, keep it
/// for that window, and hand it to [`window_scale`] in that window's
/// `view`. On Linux the window's handle then tells what draws it too, for the
/// same context
/// ([`with_display_backend`](native_theme::ThemeContext::with_display_backend);
/// the crate's README reads it).
///
/// ```rust,ignore
/// fn subscription(_state: &State) -> iced::Subscription<Message> {
///     native_theme_iced::window_scale_changes().map(Message::ScaleChanged)
/// }
///
/// // In update():
/// Message::ScaleChanged(id) => {
///     return iced::window::scale_factor(id).map(move |scale| Message::Scaled(id, scale));
/// }
/// Message::Scaled(id, scale) => {
///     let scale = scale * state.scale_factor;
///     state.scales.insert(id, scale);
///     // The theme for this window: KDE's text lines depend on the scale.
///     let context = state.theme.context().clone().with_display_scale(scale);
///     state.resolved.insert(id, state.theme.resolve(&context));
/// }
///
/// // In view(id):
/// native_theme_iced::window_scale(state.scales.get(&id).copied(), content)
/// ```
#[must_use = "the subscription tells nothing until `subscription()` returns it"]
pub fn window_scale_changes() -> Subscription<window::Id> {
    iced_futures::event::listen_with(|event, _status, id| match event {
        Event::Window(window::Event::Opened { .. } | window::Event::Rescaled(_)) => Some(id),
        _ => None,
    })
}

/// `content`, whose parts the part painter draws at `scale`, the window's
/// physical pixels per logical pixel ([`window_scale_changes`] says how to
/// keep it). Shadows are computed on the physical pixels: unwrapped, or
/// with a scale that is `None`, not finite or not above 0, they are drawn
/// as for scale 1, exact on a window at scale 1 and in cells of whole
/// logical pixels on another.
///
/// The wrapper is transparent: its tree, layout and events are
/// `content`'s. It states the scale while it lays out and draws `content`
/// and each of its overlays, nested ones too, and while they take an event,
/// and restores the one stated before after it: a label measured as Qt
/// measures it at a scale (K251, K257) is measured at the window's. Where a press of another button
/// than the left gives a widget the focus, as one on a
/// [`crate::widgets::Table`]'s header does, or the wheel does, as over a
/// [`crate::widgets::NumberField`], it takes the focus from the widget that
/// held it. It states no raster rule: the part painter draws as iced does,
/// with no Qt pixel; [`window_scale_ruled`] states the theme's.
pub fn window_scale<'a, Message, Renderer>(
    scale: Option<f32>,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    window_scale_at(scale, None, content)
}

/// [`window_scale`] with the theme's raster rule stated beside the scale:
/// `raster_rule`, the resolved theme's `layout.raster_rule`. Under
/// [`RasterRule::QtRaster`] (kde-breeze) the part painter lays a part's
/// brush and pen as Qt's raster engine does (kde-more.md K215, K448), a
/// line narrower than a device pixel as Qt's thin pen (K389, K388, K252,
/// K164), and below scale 1 a widget's painting inside its device span
/// (K409); arrows drawn with Qt's pen (K160). Where it is `None` (every
/// other preset), as under [`window_scale`], iced draws them its own way.
///
/// ```rust,ignore
/// // In view(id):
/// native_theme_iced::window_scale_ruled(
///     state.scales.get(&id).copied(),
///     state.resolved.layout.raster_rule,
///     content,
/// )
/// ```
pub fn window_scale_ruled<'a, Message, Renderer>(
    scale: Option<f32>,
    raster_rule: Option<RasterRule>,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(WindowScale {
        scale: Stated {
            scale,
            origin: None,
            raster: raster_rule,
        },
        content: content.into(),
    })
}

/// [`window_scale`] of a window whose client area's first device pixel on
/// the screen is `origin`, in physical pixels, where the application knows
/// it: below scale 1 a popup the connector lays (a drop-down's list, a
/// menu) then lies at
/// the device pixel r(s × g), r(v) = floor(v + 0.5), g its place on the
/// screen in logical pixels from the window's held as Qt holds it,
/// r(origin / s), as KDE places a popup on X11 (kde-more.md K558: 24 of 24
/// placements), where with `origin` unknown it lies r(s × its offset) from
/// the window's origin, a device pixel off KDE's where the two roundings
/// differ. iced gives a window's outer position only (`window::position`,
/// `window::Event::Moved`: winit's `outer_position`), the frame's under a
/// window manager that decorates the window; the client's is that only
/// where the window has no frame, as a window without decorations, and
/// is that position times the window's scale factor
/// (`window::scale_factor`) there. Under Wayland the compositor places a
/// window and its popups and tells the client neither (K559): `None`.
pub fn window_scale_at<'a, Message, Renderer>(
    scale: Option<f32>,
    origin: Option<Point>,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(WindowScale {
        scale: Stated {
            scale,
            origin,
            raster: None,
        },
        content: content.into(),
    })
}

/// [`window_scale_at`] and [`window_scale_ruled`] in one: the window's
/// scale, its client area's first device pixel on the screen where the
/// application knows it, and the theme's raster rule, for an application
/// that knows its window's origin under a theme that states the rule (each
/// of the two alone states the other as unknown).
///
/// ```rust,ignore
/// // In view(id):
/// native_theme_iced::window_scale_ruled_at(
///     state.scales.get(&id).copied(),
///     state.origins.get(&id).copied(),
///     state.resolved.layout.raster_rule,
///     content,
/// )
/// ```
pub fn window_scale_ruled_at<'a, Message, Renderer>(
    scale: Option<f32>,
    origin: Option<Point>,
    raster_rule: Option<RasterRule>,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(WindowScale {
        scale: Stated {
            scale,
            origin,
            raster: raster_rule,
        },
        content: content.into(),
    })
}

/// What a [`window_scale_at`], a [`window_scale_ruled`] or a
/// [`window_scale_ruled_at`] states: the
/// window's scale, its client area's device origin on the screen and the
/// theme's raster rule.
#[derive(Clone, Copy, Debug)]
struct Stated {
    scale: Option<f32>,
    origin: Option<Point>,
    raster: Option<RasterRule>,
}

/// `draw` with `stated` stated, as [`with_scale`] states the scale.
fn with_stated<R>(stated: Stated, draw: impl FnOnce() -> R) -> R {
    with(&RASTER, stated.raster, || {
        with(&ORIGIN, stated.origin, || with_scale(stated.scale, draw))
    })
}

/// The device pixel the client area of the window being laid out, drawn or
/// taking an event now starts at on the screen, where its
/// [`window_scale_at`] states one, finite and rounded to whole pixels.
fn origin() -> Option<(f64, f64)> {
    ORIGIN
        .with(Cell::get)
        .filter(|at| at.x.is_finite() && at.y.is_finite())
        .map(|at| {
            (
                (f64::from(at.x) + 0.5).floor(),
                (f64::from(at.y) + 0.5).floor(),
            )
        })
}

/// Whether each widget that can hold the keyboard focus holds it, in the
/// order an operation meets them.
#[derive(Default)]
struct Focused(Vec<bool>);

impl Operation for Focused {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.0.push(state.is_focused());
    }
}

/// Takes the focus from the widgets a [`Focused`] says held it.
struct Leave(std::vec::IntoIter<bool>);

impl Operation for Leave {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if self.0.next() == Some(true) {
            state.unfocus();
        }
    }
}

/// An operation that does not go into the submenus of an open `iced_aw`
/// menu bar.
///
/// `iced_aw` 0.14.1's `MenuBarOverlay::operate` (`src/widget/menu/
/// menu_bar_overlay.rs`) goes through an open menu twice: through its rows,
/// then through their submenus, where it indexes the tree of each, which a
/// submenu never opened has not. Each time it names the menu's node, the
/// one node laid out infinitely large, as a container without an id. The
/// second time in a row is not entered: the open menu's rows are still
/// reached, a submenu's are not.
struct Guarded<'o> {
    operation: &'o mut dyn Operation,
    /// The menu named last, not yet gone through.
    named: Option<Rectangle>,
    /// The menu whose rows were gone through last.
    entered: Option<Rectangle>,
}

impl Operation for Guarded<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let named = self.named.take();
        if named.is_some() && named == self.entered {
            self.entered = None;
            // A guard round this one counts the same two times.
            self.operation.traverse(&mut |_| {});
            return;
        }
        self.entered = named;
        self.operation
            .traverse(&mut |operation| guarded(operation, |guard| operate(guard)));
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        self.named = (id.is_none() && bounds.width.is_infinite() && bounds.height.is_infinite())
            .then_some(bounds);
        self.operation.container(id, bounds);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        self.operation
            .scrollable(id, bounds, content_bounds, translation, state);
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.operation.focusable(id, bounds, state);
    }

    fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        self.operation.text_input(id, bounds, state);
    }

    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.operation.text(id, bounds, text);
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn std::any::Any) {
        self.operation.custom(id, bounds, state);
    }
}

/// `operate` with `operation` [`Guarded`]: how this crate hands every
/// operation to an overlay that may hold an application's own menu bar.
pub(crate) fn guarded(operation: &mut dyn Operation, operate: impl FnOnce(&mut dyn Operation)) {
    operate(&mut Guarded {
        operation,
        named: None,
        entered: None,
    });
}

/// `operation` on `widgets`, how this crate goes through what may hold an
/// application's own context menu: an open one counts as a closed one.
///
/// `iced_aw` 0.14.1's `ContextMenu::operate` (`src/widget/context_menu.rs`)
/// goes, while its menu is open, through the menu's content laid out as the
/// widget under it is, and a content of more levels than that widget has
/// then asks for a layout there is none of (iced_widget 0.14.2's
/// `Container::operate`). Its state is put aside meanwhile, so the widget
/// under the menu is gone through; the menu's content is by its overlay.
pub(crate) fn operate_on<Message, Renderer>(
    widgets: &mut dyn Widget<Message, Theme, Renderer>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    operation: &mut dyn Operation,
) where
    Renderer: iced_core::Renderer,
{
    menus_closed(tree, renderer, |tree| {
        widgets.operate(tree, layout, renderer, operation);
    });
}

/// An `iced_aw` `ContextMenu` of nothing, closed.
#[cfg(feature = "iced_aw")]
fn closed_menu<'a, Renderer>() -> Element<'a, (), Theme, Renderer>
where
    Renderer: iced_core::Renderer + 'a,
{
    fn nothing<'a, Renderer: iced_core::Renderer + 'a>() -> Element<'a, (), Theme, Renderer> {
        iced_widget::Space::new().into()
    }
    iced_aw::ContextMenu::new(nothing::<Renderer>(), nothing::<Renderer>).into()
}

/// `run` with the state of each `iced_aw` `ContextMenu` in `tree` put aside
/// meanwhile, a closed one's in its place.
fn menus_closed<Renderer, R>(
    tree: &mut Tree,
    _renderer: &Renderer,
    run: impl FnOnce(&mut Tree) -> R,
) -> R
where
    Renderer: iced_core::Renderer,
{
    #[cfg(feature = "iced_aw")]
    {
        let closed = closed_menu::<Renderer>();
        let closed = closed.as_widget();
        let mut open = Vec::new();
        each_state(tree, closed.tag(), &mut |state| {
            open.push(std::mem::replace(state, closed.state()));
        });
        let done = run(tree);
        let mut open = open.into_iter();
        each_state(tree, closed.tag(), &mut |state| {
            if let Some(open) = open.next() {
                *state = open;
            }
        });
        done
    }
    #[cfg(not(feature = "iced_aw"))]
    run(tree)
}

/// `with` the state of each widget in `tree` whose tag is `tag`.
#[cfg(feature = "iced_aw")]
fn each_state(tree: &mut Tree, tag: tree::Tag, with: &mut dyn FnMut(&mut tree::State)) {
    if tree.tag == tag {
        with(&mut tree.state);
    }
    for child in &mut tree.children {
        each_state(child, tag, with);
    }
}

/// What the `iced_aw` `ContextMenu`s in a window's tree are to an operation
/// on the window's overlays, which hold the tree, so that no menu's state
/// can be put aside ([`operate_on`]).
#[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Menus {
    /// No overlay holds one: there is none, or the window shows no overlay
    /// but an open one's own, which goes through its content as laid out.
    Apart,
    /// An overlay may hold one, none of them open there.
    Closed,
    /// One is open inside an overlay, or may be: no operation goes through
    /// the overlays.
    Within,
}

/// The [`Menus`] of the window whose widgets are `content`. An overlay is
/// taken to hold a menu where the window shows one with every menu closed,
/// or where the menu lies in an open one's content.
fn menus_of<Message, Renderer>(
    content: &mut dyn Widget<Message, Theme, Renderer>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    viewport: &Rectangle,
) -> Menus
where
    Renderer: iced_core::Renderer,
{
    #[cfg(feature = "iced_aw")]
    {
        let mut found = Found::default();
        found.look(
            tree,
            false,
            closed_menu::<Renderer>().as_widget_mut(),
            renderer,
        );
        let another = found.any
            && menus_closed(tree, renderer, |tree| {
                content
                    .overlay(tree, layout, renderer, viewport, Vector::ZERO)
                    .is_some()
            });
        if found.open_inside || (another && found.open) {
            Menus::Within
        } else if found.inside || another {
            Menus::Closed
        } else {
            Menus::Apart
        }
    }
    #[cfg(not(feature = "iced_aw"))]
    {
        let _ = (content, tree, layout, renderer, viewport);
        Menus::Apart
    }
}

/// The `iced_aw` `ContextMenu`s [`menus_of`] finds in a tree: any, an open
/// one, and either inside an open one's content.
#[cfg(feature = "iced_aw")]
#[derive(Default)]
struct Found {
    any: bool,
    open: bool,
    inside: bool,
    open_inside: bool,
}

#[cfg(feature = "iced_aw")]
impl Found {
    /// The menus in `tree`, which lies in an open one's content where
    /// `inside`; `menu` a menu of nothing, whose overlay under the state of
    /// one found tells whether that one is open, as nothing else does.
    fn look<Renderer>(
        &mut self,
        tree: &mut Tree,
        inside: bool,
        menu: &mut dyn Widget<(), Theme, Renderer>,
        renderer: &Renderer,
    ) where
        Renderer: iced_core::Renderer,
    {
        let mut open = false;
        if tree.tag == menu.tag() {
            let mut probe = Tree {
                tag: tree.tag,
                state: std::mem::replace(&mut tree.state, tree::State::None),
                children: menu.children(),
            };
            let node = layout::Node::new(Size::ZERO);
            open = menu
                .overlay(
                    &mut probe,
                    Layout::new(&node),
                    renderer,
                    &Rectangle::with_size(Size::ZERO),
                    Vector::ZERO,
                )
                .is_some();
            tree.state = probe.state;
            self.any = true;
            self.open |= open;
            self.inside |= inside;
            self.open_inside |= open && inside;
        }
        // Under the menu, then its content.
        for (index, child) in tree.children.iter_mut().enumerate() {
            self.look(child, inside || (open && index > 0), menu, renderer);
        }
    }
}

/// Whether `event` may give a widget the focus without the others hearing
/// of it: a left press and a finger take the focus from every widget they
/// are not on, as iced's own text input has it; no other button does, nor
/// the wheel.
fn focuses_unheard(event: &Event) -> bool {
    matches!(event, Event::Mouse(
        mouse::Event::ButtonPressed(button)) if *button != mouse::Button::Left)
        || matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }))
}

/// `update` of widgets that `operate` goes through, by `event`: where it
/// leaves more than one of them with the focus, the one that held it before
/// loses it.
fn one_focus<W>(
    widgets: &mut W,
    event: &Event,
    operate: impl Fn(&mut W, &mut dyn Operation),
    update: impl FnOnce(&mut W),
) -> bool {
    if !focuses_unheard(event) {
        with(&ONE_FOCUS, true, || update(widgets));
        return false;
    }
    let mut before = Focused::default();
    operate(widgets, &mut before);
    with(&ONE_FOCUS, true, || update(widgets));
    let mut after = Focused::default();
    operate(widgets, &mut after);
    let two = after.0.iter().filter(|held| **held).count() > 1;
    if two {
        operate(widgets, &mut Leave(before.0.into_iter()));
    }
    two
}

/// Whether one of the widgets `operate` goes through holds the keyboard
/// focus as `event`, a key press, comes ([`focus_held`]); `None` for any other
/// event.
fn held_at(event: &Event, operate: impl FnOnce(&mut dyn Operation)) -> Option<bool> {
    let key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
    key.then(|| {
        let mut focused = Focused::default();
        operate(&mut focused);
        focused.0.contains(&true)
    })
}

/// Moves the focus among the widgets `operate` goes through as one of them
/// asked while it took an event ([`take_focus`], [`leave_focus`]).
fn move_focus<Message>(
    shell: &mut Shell<'_, Message>,
    mut operate: impl FnMut(&mut dyn Operation),
) {
    if TAKES.with(Cell::take) {
        operate(&mut iced_core::widget::operation::focusable::unfocus::<()>());
        shell.request_redraw();
    }
    if let Some(next) = LEAVES.with(Cell::take)
        && !shell.is_event_captured()
    {
        crate::widgets::tab_from(next, operate);
        shell.capture_event();
        shell.request_redraw();
    }
}

/// The widget [`window_scale`] returns.
struct WindowScale<'a, Message, Renderer> {
    scale: Stated,
    content: Element<'a, Message, Theme, Renderer>,
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer>
    for WindowScale<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        with(&WINDOW, Some(limits.max()), || {
            with_stated(self.scale, || {
                self.content.as_widget_mut().layout(tree, renderer, limits)
            })
        })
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
        with_stated(self.scale, || {
            self.content
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        });
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operate_on(
            self.content.as_widget_mut(),
            tree,
            layout,
            renderer,
            operation,
        );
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
        let scale = self.scale;
        let key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        let held = held_at(event, |operation| {
            self.operate(tree, layout, renderer, operation);
        });
        let _held = set(&FOCUS_HELD, held);
        // A bar's title that has the keys of the focused widget is given the
        // press first: that widget would take it too.
        if held == Some(true)
            && !shell.is_event_captured()
            && crate::widgets::lend(event, |operation| {
                self.operate(tree, layout, renderer, operation);
            })
        {
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        // Alt and a letter across the window: the controls and the bar's
        // titles marking it, in its widgets and then in its overlays, as one
        // window asks core; once, where a `window_scale` round this one has
        // asked (review 42, S3).
        let window = std::ptr::from_ref::<Tree>(tree).addr();
        let deferred = key && crate::widgets::deferred(event, window);
        let size = viewport.size();
        let dispatched = if crate::widgets::dispatched().is_some() {
            crate::widgets::Dispatch::On
        } else {
            crate::widgets::dispatch(event, |operation| {
                self.operate(tree, layout, renderer, operation);
                let content = self.content.as_widget_mut();
                let menus = menus_of(content, tree, layout, renderer, viewport);
                let mut overlays = |tree: &mut Tree| {
                    if let Some(overlay) =
                        content.overlay(tree, layout, renderer, viewport, Vector::ZERO)
                    {
                        let menus = Rc::new(Cell::new(Menus::Apart));
                        let mut overlay =
                            overlay::Nested::new(scaled(scale, window, menus, overlay));
                        let node = overlay.layout(renderer, size);
                        overlay.operate(Layout::new(&node), renderer, operation);
                    }
                };
                if menus == Menus::Within {
                    menus_closed(tree, renderer, overlays);
                } else {
                    overlays(tree);
                }
            })
        };
        let answer = match dispatched {
            crate::widgets::Dispatch::On => None,
            crate::widgets::Dispatch::UsedUp => {
                shell.capture_event();
                return;
            }
            crate::widgets::Dispatch::Taken => {
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            crate::widgets::Dispatch::Answered(action) => Some(action),
        };
        if answer.is_some() {
            shell.request_redraw();
        }
        let _answered = answer.map(crate::widgets::dispatching);
        // The press an overlay held back goes to the overlays first, as
        // iced hands it, now that the window marked its control.
        if deferred {
            let _forwarding = crate::widgets::forwarding();
            let content = self.content.as_widget_mut();
            let menus = menus_of(content, tree, layout, renderer, viewport);
            let menus = Rc::new(Cell::new(menus));
            if let Some(overlay) = content.overlay(tree, layout, renderer, viewport, Vector::ZERO) {
                let mut overlay = overlay::Nested::new(scaled(scale, window, menus, overlay));
                let node = overlay.layout(renderer, size);
                overlay.update(
                    event,
                    Layout::new(&node),
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                );
            }
            if shell.is_event_captured() {
                return;
            }
        }
        let mut content = (&mut self.content, &mut *tree);
        let left = one_focus(
            &mut content,
            event,
            |(content, tree), operation| {
                operate_on(content.as_widget_mut(), tree, layout, renderer, operation);
            },
            |(content, tree)| {
                with_stated(scale, || {
                    content.as_widget_mut().update(
                        tree, event, layout, cursor, renderer, clipboard, shell, viewport,
                    );
                });
            },
        );
        if left {
            shell.request_redraw();
        }
        move_focus(shell, |operation| {
            self.operate(tree, layout, renderer, operation);
        });
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let scale = self.scale;
        let window = std::ptr::from_ref::<Tree>(tree).addr();
        let content = self.content.as_widget_mut();
        let menus = menus_of(content, tree, layout, renderer, viewport);
        let menus = Rc::new(Cell::new(menus));
        content
            .overlay(tree, layout, renderer, viewport, translation)
            .map(|content| scaled(scale, window, menus, content))
    }
}

/// `content`, an overlay of the window whose tree lies at `window` and
/// holds `menus`, drawn with `scale` stated.
fn scaled<'a, Message, Renderer>(
    scale: Stated,
    window: usize,
    menus: Rc<Cell<Menus>>,
    content: overlay::Element<'a, Message, Theme, Renderer>,
) -> overlay::Element<'a, Message, Theme, Renderer>
where
    Renderer: iced_core::Renderer + 'a,
    Message: 'a,
{
    overlay::Element::new(Box::new(ScaledOverlay {
        scale,
        window,
        menus,
        content,
    }))
}

/// An overlay of [`window_scale`]'s content.
struct ScaledOverlay<'a, Message, Renderer> {
    scale: Stated,
    /// The address of the window's tree, which the overlay's held presses
    /// are kept under (`widgets::defers`).
    window: usize,
    /// The window's context menus, one record for the overlay and those it
    /// shows over itself.
    menus: Rc<Cell<Menus>>,
    content: overlay::Element<'a, Message, Theme, Renderer>,
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for ScaledOverlay<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        with(&WINDOW, Some(bounds), || {
            with_stated(self.scale, || {
                self.content.as_overlay_mut().layout(renderer, bounds)
            })
        })
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        with_stated(self.scale, || {
            self.content
                .as_overlay()
                .draw(renderer, theme, style, layout, cursor);
        });
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if self.menus.get() == Menus::Within {
            return;
        }
        guarded(operation, |operation| {
            self.content
                .as_overlay_mut()
                .operate(layout, renderer, operation);
        });
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        // The press may open a context menu in the overlay.
        if self.menus.get() == Menus::Closed
            && matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
            )
        {
            self.menus.set(Menus::Within);
        }
        // Alt and a letter a control in the overlay marks: the window under
        // it asks first, with the overlay's controls, and hands it the press.
        if crate::widgets::defers(event, self.window, |operation| {
            self.operate(layout, renderer, operation);
        }) {
            return;
        }
        let held = held_at(event, |operation| {
            self.operate(layout, renderer, operation);
        });
        let _held = set(&FOCUS_HELD, held);
        let scale = self.scale;
        let left = one_focus(
            self,
            event,
            |overlay, operation| overlay.operate(layout, renderer, operation),
            |overlay| {
                with_stated(scale, || {
                    overlay
                        .content
                        .as_overlay_mut()
                        .update(event, layout, cursor, renderer, clipboard, shell);
                });
            },
        );
        if left {
            shell.request_redraw();
        }
        move_focus(shell, |operation| {
            self.operate(layout, renderer, operation);
        });
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        layout: Layout<'b>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let (scale, window) = (self.scale, self.window);
        let menus = Rc::clone(&self.menus);
        self.content
            .as_overlay_mut()
            .overlay(layout, renderer)
            .map(|content| scaled(scale, window, menus, content))
    }

    fn index(&self) -> f32 {
        self.content.as_overlay().index()
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;

    /// A widget that keeps the scale stated while it is laid out.
    struct Probe(Rc<Cell<Option<f32>>>);

    impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer> for Probe
    where
        Renderer: iced_core::Renderer,
    {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Shrink, Length::Shrink)
        }

        fn layout(
            &mut self,
            _tree: &mut Tree,
            _renderer: &Renderer,
            _limits: &layout::Limits,
        ) -> layout::Node {
            self.0.set(stated());
            layout::Node::new(Size::ZERO)
        }

        fn draw(
            &self,
            _tree: &Tree,
            _renderer: &mut Renderer,
            _theme: &Theme,
            _style: &renderer::Style,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _viewport: &Rectangle,
        ) {
        }
    }

    /// A widget inside a [`window_scale`] is laid out at its scale, which
    /// is no longer stated after it.
    #[test]
    fn a_layout_inside_hears_the_scale() {
        let seen = Rc::new(Cell::new(None));
        let probe: Element<'_, (), Theme, ()> = Element::new(Probe(Rc::clone(&seen)));
        let mut element = window_scale(Some(1.25), probe);
        let mut tree = Tree::new(&element);
        let limits = layout::Limits::new(Size::ZERO, Size::new(10.0, 10.0));
        let _ = element.as_widget_mut().layout(&mut tree, &(), &limits);
        assert_eq!(seen.get(), Some(1.25));
        assert_eq!(stated(), None);
    }

    /// K558 (X11, no window manager, 0.75): beside a window at the device
    /// pixel (76, 50), held by Qt at (101, 67), a combo box's popup 10 from
    /// the window's left lies on device column 83, 7 from the window's
    /// (r(0.75 × 111)), not 8 (r(0.75 × 10)); beside one at (78, 49), held
    /// at (104, 65), a button's menu 82 down lies on row 110, 61 down
    /// (r(0.75 × 147)), not 62. Where no origin is stated it lies r(s × its
    /// offset) on. At 1.25 beside a window at (128, 83), held at (102, 66),
    /// the combo box's popup lies on device column 140, 12 in (r(1.25 ×
    /// 112)), not 13 (r(1.25 × 10)), and the button's menu on row 185, 102
    /// down, a popup of 380 x 241 is 475 x 301 (K558); at 1 a fractional
    /// place is rounded. All under kde-breeze's
    /// `PopupPlacement::GlobalRounded`.
    #[test]
    fn a_popup_lies_where_kdes_does_beside_a_window_at_a_stated_origin() {
        let scale = 0.75_f32;
        let at = |origin: Option<Point>, bounds: Rectangle, scale: f32| {
            with(&ORIGIN, origin, || {
                on_window(bounds, scale, Some(PopupPlacement::GlobalRounded))
            })
        };
        let combo = Rectangle::new(Point::new(10.0, 42.0), Size::new(87.0, 124.0));
        let button = Rectangle::new(Point::new(10.0, 82.0), Size::new(87.0, 124.0));
        let device = |v: f32| (v * scale).round();
        let placed = at(Some(Point::new(76.0, 50.0)), combo, scale);
        assert_eq!(device(placed.x), 7.0);
        let placed = at(Some(Point::new(78.0, 49.0)), button, scale);
        assert_eq!(device(placed.y), 61.0);
        assert_eq!(device(placed.height), 93.0, "r(0.75 × 124)");
        assert_eq!(device(at(None, combo, scale).x), 8.0);
        assert_eq!(device(at(None, button, scale).y), 62.0);
        let large = 1.25_f32;
        let device = |v: f32| (v * large).round();
        let combo = Rectangle::new(Point::new(10.0, 42.0), Size::new(380.0, 241.0));
        let placed = at(Some(Point::new(128.0, 83.0)), combo, large);
        assert_eq!(device(placed.x), 12.0, "K558 B128,83: X 140");
        assert_eq!(device(at(None, combo, large).x), 13.0, "r(1.25 × 10)");
        assert_eq!(
            (device(placed.width), device(placed.height)),
            (475.0, 301.0),
            "K558: 380 x 241 at 1.25"
        );
        let placed = at(Some(Point::new(128.0, 83.0)), button, large);
        assert_eq!(device(placed.y), 102.0, "K558 B128,83: button row 185");
        let fraction = Rectangle::new(Point::new(10.4, 42.6), Size::new(87.0, 124.0));
        let placed = at(None, fraction, 1.0);
        assert_eq!((placed.x, placed.y), (10.0, 43.0), "at 1: rounded");
        assert_eq!(origin(), None);
    }

    /// A theme that states no popup placement (every preset but
    /// kde-breeze) leaves a popup where iced lays it, at every scale and
    /// with an origin stated: no KDE rounding under another platform.
    #[test]
    fn a_popup_is_iced_s_where_the_theme_states_no_placement() {
        let r = native_theme::Theme::preset(native_theme::Preset::Adwaita)
            .resolve(&native_theme::ThemeContext::light());
        assert_eq!(r.layout.popup_placement, None);
        let kde = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
            .resolve(&native_theme::ThemeContext::light());
        assert_eq!(
            kde.layout.popup_placement,
            Some(PopupPlacement::GlobalRounded)
        );
        let bounds = Rectangle::new(Point::new(10.4, 42.6), Size::new(87.3, 124.0));
        for scale in [0.75_f32, 1.0, 1.25] {
            for origin in [None, Some(Point::new(76.0, 50.0))] {
                let placed = with(&ORIGIN, origin, || {
                    on_window(bounds, scale, r.layout.popup_placement)
                });
                assert_eq!(placed, bounds, "{scale}, {origin:?}");
            }
        }
    }

    /// A widget inside a [`window_scale_at`] is laid out with its origin
    /// stated, rounded to whole device pixels, which is no longer stated
    /// after it.
    #[test]
    fn a_window_scale_at_states_its_origin() {
        struct Origin(Rc<Cell<Option<(f64, f64)>>>);
        impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer> for Origin
        where
            Renderer: iced_core::Renderer,
        {
            fn size(&self) -> Size<Length> {
                Size::new(Length::Shrink, Length::Shrink)
            }

            fn layout(
                &mut self,
                _tree: &mut Tree,
                _renderer: &Renderer,
                _limits: &layout::Limits,
            ) -> layout::Node {
                self.0.set(origin());
                layout::Node::new(Size::ZERO)
            }

            fn draw(
                &self,
                _tree: &Tree,
                _renderer: &mut Renderer,
                _theme: &Theme,
                _style: &renderer::Style,
                _layout: Layout<'_>,
                _cursor: mouse::Cursor,
                _viewport: &Rectangle,
            ) {
            }
        }
        let seen = Rc::new(Cell::new(None));
        let probe: Element<'_, (), Theme, ()> = Element::new(Origin(Rc::clone(&seen)));
        let mut element = window_scale_at(Some(0.75), Some(Point::new(76.2, 49.8)), probe);
        let mut tree = Tree::new(&element);
        let limits = layout::Limits::new(Size::ZERO, Size::new(10.0, 10.0));
        let _ = element.as_widget_mut().layout(&mut tree, &(), &limits);
        assert_eq!(seen.get(), Some((76.0, 50.0)));
        assert_eq!(origin(), None);
    }

    /// A widget inside a [`window_scale_ruled_at`] is laid out with both
    /// its origin and Qt's raster rule stated, neither stated after it; one
    /// inside a [`window_scale_at`] with its origin and no rule.
    #[test]
    fn a_window_scale_ruled_at_states_its_origin_and_its_rule() {
        type Heard = Option<(Option<(f64, f64)>, bool)>;
        struct Seen(Rc<Cell<Heard>>);
        impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer> for Seen
        where
            Renderer: iced_core::Renderer,
        {
            fn size(&self) -> Size<Length> {
                Size::new(Length::Shrink, Length::Shrink)
            }

            fn layout(
                &mut self,
                _tree: &mut Tree,
                _renderer: &Renderer,
                _limits: &layout::Limits,
            ) -> layout::Node {
                self.0.set(Some((origin(), qt_raster())));
                layout::Node::new(Size::ZERO)
            }

            fn draw(
                &self,
                _tree: &Tree,
                _renderer: &mut Renderer,
                _theme: &Theme,
                _style: &renderer::Style,
                _layout: Layout<'_>,
                _cursor: mouse::Cursor,
                _viewport: &Rectangle,
            ) {
            }
        }
        let limits = layout::Limits::new(Size::ZERO, Size::new(10.0, 10.0));
        let seen = Rc::new(Cell::new(None));
        let probe: Element<'_, (), Theme, ()> = Element::new(Seen(Rc::clone(&seen)));
        let mut element = window_scale_ruled_at(
            Some(0.75),
            Some(Point::new(76.2, 49.8)),
            Some(RasterRule::QtRaster),
            probe,
        );
        let mut tree = Tree::new(&element);
        let _ = element.as_widget_mut().layout(&mut tree, &(), &limits);
        assert_eq!(seen.get(), Some((Some((76.0, 50.0)), true)));
        assert_eq!((origin(), qt_raster()), (None, false));

        let probe: Element<'_, (), Theme, ()> = Element::new(Seen(Rc::clone(&seen)));
        let mut element = window_scale_at(Some(0.75), Some(Point::new(76.2, 49.8)), probe);
        let mut tree = Tree::new(&element);
        let _ = element.as_widget_mut().layout(&mut tree, &(), &limits);
        assert_eq!(seen.get(), Some((Some((76.0, 50.0)), false)));
    }

    /// K1219: the list's row 1, 24 high, scrolled to row 4 in a view whose
    /// top is at 2, lies at −72 to −49 in the view; Qt opens the menu at y
    /// −58 (−121 / 2 truncated, −60, then + 2), rounding down in the window
    /// would give −59; row 11 below, scrolled to 0, at 277. Across, a cell
    /// 24 wide scrolled out to the left the same way (Qt's rule for x is
    /// its rule for y; not measured apart).
    #[test]
    fn the_menu_key_point_of_an_item_out_of_view_is_qts() {
        let view = Point::new(2.0, 2.0);
        let row = |i: f32| Rectangle::new(Point::new(0.0, 2.0 + 24.0 * i), Size::new(300.0, 24.0));
        let above = menu_key_item_point(row(1.0), Vector::new(0.0, 96.0), view);
        assert_eq!(above.y, -58.0);
        let below = menu_key_item_point(row(11.0), Vector::ZERO, view);
        assert_eq!(below.y, 277.0);
        let cell = Rectangle::new(Point::new(26.0, 2.0), Size::new(24.0, 24.0));
        let left = menu_key_item_point(cell, Vector::new(96.0, 0.0), view);
        assert_eq!((left.x, left.y), (-58.0, 13.0));
    }
}
