//! Menus (0.8.3 spec, the gpui part, G9): [`Menu`], a popup of rows built
//! by [`MenuBuilder`] and drawn from `menu.*` at each row's state;
//! [`MenuBar`], titles in `menu_bar.*` that open such menus;
//! [`ContextMenuExt`], a menu at the pointer on a right click; and the menu
//! under a button ([`super::Button::menu`]).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Action, AnyElement, App, AppContext as _, Bounds, BoxShadow, ClickEvent, Context, DismissEvent,
    Element, ElementId, Entity, EntityId, EventEmitter, FocusHandle, Focusable, Global,
    GlobalElementId, Hsla, InspectorElementId, InteractiveElement as _, IntoElement, KeyDownEvent,
    KeyUpEvent, Keystroke, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement as _, Pixels, Point, Position, Render, RenderOnce, Role, ScrollEvent,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, Style, Styled, Subscription, Task,
    WeakEntity, Window, canvas, deferred, div, prelude::FluentBuilder as _, px, rems, svg,
};
use gpui_base::{
    Align, DeferredPopover, GlobalState, LayoutDirection, LogicalStyledExt as _, Placement,
    Positioner,
};
use gpui_component::{ActiveTheme as _, Icon, IconName, IconNamed as _, ThemeStyled as _};
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
use native_theme::fonts::MnemonicLineHost;
use native_theme::fonts::{
    BarKey, MenuBarAction, MnemonicAction, MnemonicItem, menu_bar_key_on_lit_title,
    mnemonic_in_context_menu, mnemonic_in_open_menu, qt_mnemonic,
};
use native_theme::{
    ContextMenuDismissal, Direction, IconStated, IconStyle, MarkShape, MenuCheckStyle, MenuSection,
    PartStated, PartStyle, PopupPlacement, ResolvedTheme, TextStated, TextStyle,
    WholePixelCentring, WidgetState,
};

use super::button::bands_inside;
use super::dim::Dim;
use super::frame::{Fade, Motion, or_rounded, padding_inside};
use super::interaction::Toolkit;
use super::list_keys::letter_of;
use super::mnemonic::{mnemonic_key, mnemonic_keys_on};
use super::popup::{Linger, QtPlaced};
use super::unroll::{Unroll, Unrolling};
use super::{
    A11yDisabled, CheckboxLook, LabelFont, Mark, PartFrame, ThemeSource, at_opacity,
    item_icon_opacity, item_opacity, item_own_colours, keys, laid_over, length,
};
use crate::Mapped;
use crate::icons::OwnColours;

/// What a checkable row shows: a check box or a radio button, checked or
/// not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Check {
    Box(bool),
    Radio(bool),
}

impl Check {
    fn checked(self) -> bool {
        match self {
            Self::Box(on) | Self::Radio(on) => on,
        }
    }

    fn round(self) -> bool {
        matches!(self, Self::Radio(_))
    }
}

/// How a row's icon the application draws ([`MenuItem::icon_drawn`]) is
/// painted at the row's state: `menu.icon` at that state.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RowIconPaint {
    /// The menu's icon size.
    pub size: Pixels,
    /// The colour of an icon of one colour: `menu.icon`'s where stated, else
    /// the row's text's, in its grey where the icon states `Grayscale`, at
    /// the icon's opacity; `None` where neither is known.
    pub colour: Option<Hsla>,
    /// Whether an icon in its own colours is drawn in its greys (the icon
    /// states `Grayscale`, as kde-breeze's disabled row does, K224).
    pub gray: bool,
    /// Whether an icon in its own colours is drawn lightened, each colour
    /// as `native_theme::icons::lightened` gives it (the icon states
    /// `Lightened`, K268).
    pub lightened: bool,
    /// The opacity an icon in its own colours is drawn at, where stated; in
    /// a disabled row whose label the theme dims by its colour alone,
    /// `colors.disabled_opacity`, which that colour does not give it.
    pub opacity: Option<f32>,
    /// `menu.icon` at the row's state; the default style without a theme.
    pub style: IconStyle,
}

impl RowIconPaint {
    /// The paint of `style` at `size`, an icon of one colour taking `text`
    /// where `style` states no colour, one in its own colours drawn as
    /// `own` says.
    fn of(style: IconStyle, own: OwnColours, size: Pixels, text: Option<Hsla>) -> Self {
        let colour = icon_colour(&style)
            .or_else(|| text.map(|text| crate::mapping::at_icon_opacity(&style, text)));
        Self {
            size,
            colour,
            gray: own.gray,
            lightened: own.lightened,
            opacity: own.opacity,
            style,
        }
    }
}

/// A row's icon: an svg [`Icon`], or what the application draws as the
/// row's [`RowIconPaint`] says.
#[derive(Clone)]
enum RowIcon {
    Icon(Box<Icon>),
    Drawn(Rc<dyn Fn(&RowIconPaint) -> AnyElement>),
}

impl RowIcon {
    fn at(&self, paint: &RowIconPaint) -> AnyElement {
        match self {
            Self::Icon(icon) => (**icon)
                .clone()
                .size(paint.size)
                .when_some(paint.colour, |icon, colour| icon.text_color(colour))
                .into_any_element(),
            Self::Drawn(draw) => draw(paint),
        }
    }
}

/// A menu's row: its label, and what it does when chosen.
pub struct MenuItem {
    label: SharedString,
    icon: Option<RowIcon>,
    check: Option<Check>,
    disabled: bool,
    danger: bool,
    action: Option<Box<dyn Action>>,
    on_click: Option<Handler>,
}

/// A row's handler, called after the menu closed.
type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A menu bar's bounds and its titles' bounds, as last laid.
type BarPlace = (
    Rc<Cell<Option<Bounds<Pixels>>>>,
    Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>,
);

impl Clone for MenuItem {
    fn clone(&self) -> Self {
        Self {
            label: self.label.clone(),
            icon: self.icon.clone(),
            check: self.check,
            disabled: self.disabled,
            danger: self.danger,
            action: self.action.as_ref().map(|action| action.boxed_clone()),
            on_click: self.on_click.clone(),
        }
    }
}

impl MenuItem {
    /// A row labelled `label` that does nothing until given an action or a
    /// handler.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            check: None,
            disabled: false,
            danger: false,
            action: None,
            on_click: None,
        }
    }

    /// Dispatches `action` when chosen, from the element that had the focus
    /// before the menu opened; its key binding there is the row's shortcut.
    #[must_use]
    pub fn action(mut self, action: Box<dyn Action>) -> Self {
        self.action = Some(action);
        self
    }

    /// Calls `f` when chosen, after the menu closed.
    #[must_use]
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    /// Shows `icon` before the label.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(RowIcon::Icon(Box::new(icon.into())));
        self
    }

    /// Shows what `draw` gives before the label, handed how the row's icon
    /// is painted at its state ([`RowIconPaint`]): an icon that is not an
    /// svg [`Icon`], such as an icon theme's raster image, which draws itself
    /// in its greys where `gray`, lightened where `lightened`, and at
    /// `opacity`.
    #[must_use]
    pub fn icon_drawn(mut self, draw: impl Fn(&RowIconPaint) -> AnyElement + 'static) -> Self {
        self.icon = Some(RowIcon::Drawn(Rc::new(draw)));
        self
    }

    /// Makes the row checkable, a check box `checked` or not.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.check = Some(Check::Box(checked));
        self
    }

    /// Makes the row one of a group of exclusive choices, a radio button
    /// `checked` or not.
    #[must_use]
    pub fn radio(mut self, checked: bool) -> Self {
        self.check = Some(Check::Radio(checked));
        self
    }

    /// A disabled row is drawn so and is neither highlighted nor chosen.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the row destructive. Where the theme's menu is native it is
    /// drawn as any other row (Qt's menus have no such look); else in the
    /// theme's danger colour, as gpui-component's `PopupMenu` draws it
    /// (`menu/menu_item.rs`, `MenuItemElement::render`).
    #[must_use]
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }
}

/// A menu's content: a function of a [`MenuBuilder`] runs each time the
/// menu is built, so its checks follow the application's state.
pub(super) type Build = Rc<dyn Fn(MenuBuilder) -> MenuBuilder>;

/// A row of a menu.
#[derive(Clone)]
enum Row {
    Item(MenuItem),
    Separator,
    Section(SharedString),
    Submenu(MenuItem, Build),
}

impl Row {
    /// The row's item, where the keys and the pointer can highlight it: an
    /// enabled item or submenu.
    fn chosen(&self) -> Option<&MenuItem> {
        match self {
            Self::Item(item) | Self::Submenu(item, _) if !item.disabled => Some(item),
            _ => None,
        }
    }

    /// The row's item, enabled or not.
    fn item(&self) -> Option<&MenuItem> {
        match self {
            Self::Item(item) | Self::Submenu(item, _) => Some(item),
            _ => None,
        }
    }
}

/// The rows of a menu, in order.
#[derive(Clone, Default)]
pub struct MenuBuilder {
    rows: Vec<Row>,
    over: Option<usize>,
    most: Option<Pixels>,
    mnemonics: bool,
}

impl MenuBuilder {
    /// An empty menu.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the menu has no row.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Reads the rows' labels, and its submenus', as KDE's Qt reads them:
    /// `&x` marks x as the row's mnemonic and `&&` is a literal `&`
    /// (`native_theme::fonts::qt_mnemonic`); a label shows with its marks
    /// stripped. Where the theme states a mnemonic mode
    /// (`typography.mnemonic_underline`), a letter in the open menu, with or
    /// without Alt, triggers the row that marks it and closes every menu,
    /// opens the submenu of one with a submenu, its first row highlighted,
    /// and makes rows sharing it highlighted in turn (kde-more.md K580, K606,
    /// K643; `native_theme::fonts::mnemonic_in_open_menu`). Without it a
    /// label shows as written, `&` included.
    #[must_use]
    pub fn mnemonics(mut self) -> Self {
        self.mnemonics = true;
        self
    }

    /// A row labelled `label` that dispatches `action`.
    #[must_use]
    pub fn action(self, label: impl Into<SharedString>, action: Box<dyn Action>) -> Self {
        self.item(MenuItem::new(label).action(action))
    }

    /// The row `item`.
    #[must_use]
    pub fn item(mut self, item: MenuItem) -> Self {
        self.rows.push(Row::Item(item));
        self
    }

    /// A line between two groups of rows.
    #[must_use]
    pub fn separator(mut self) -> Self {
        self.rows.push(Row::Separator);
        self
    }

    /// A heading over the rows after it.
    #[must_use]
    pub fn section(mut self, label: impl Into<SharedString>) -> Self {
        self.rows.push(Row::Section(label.into()));
        self
    }

    /// A row labelled `label` that opens the menu `f` builds.
    #[must_use]
    pub fn submenu(
        self,
        label: impl Into<SharedString>,
        f: impl Fn(MenuBuilder) -> MenuBuilder + 'static,
    ) -> Self {
        self.submenu_item(MenuItem::new(label), f)
    }

    /// The row `item`, which opens the menu `f` builds.
    #[must_use]
    pub fn submenu_item(
        mut self,
        item: MenuItem,
        f: impl Fn(MenuBuilder) -> MenuBuilder + 'static,
    ) -> Self {
        self.rows.push(Row::Submenu(item, Rc::new(f)));
        self
    }

    /// Opens the menu with the row `ix`, by its index among those built,
    /// highlighted and where the menu is opened, so that it covers the
    /// control there, as `QMenu::popup`'s documentation places a menu at an
    /// action (KDE's month menu: K1061, K1079, the shown month's row over the
    /// button, its top 4 below the button's); as far as the window has room ([`popup_at`]).
    #[must_use]
    pub(super) fn opened_at(mut self, ix: usize) -> Self {
        self.over = Some(ix);
        self
    }

    /// Lets the rows take `height` at most, and scroll within it.
    #[must_use]
    pub(super) fn at_most(mut self, height: Pixels) -> Self {
        self.most = Some(height);
        self
    }

    /// The rows of `menu`, one of gpui's application menus: its actions
    /// (a checked one with its box checked: gpui's item cannot say that a
    /// row is checkable and off), separators and submenus.
    #[must_use]
    pub fn of_gpui_menu(self, menu: gpui::Menu) -> Self {
        menu.items
            .into_iter()
            .fold(self, |builder, item| match item {
                gpui::MenuItem::Separator => builder.separator(),
                gpui::MenuItem::Action {
                    name,
                    action,
                    checked,
                    disabled,
                    ..
                } => {
                    let item = MenuItem::new(name).action(action).disabled(disabled);
                    builder.item(if checked { item.checked(true) } else { item })
                }
                gpui::MenuItem::Submenu(menu) => {
                    let name = menu.name.clone();
                    let rows = MenuBuilder::new().of_gpui_menu(menu).rows;
                    builder.submenu(name, move |b| {
                        let mut b = b;
                        b.rows.extend(rows.iter().cloned());
                        b
                    })
                }
                _ => builder,
            })
    }
}

/// `menu` opened at `at`, a press's place (`pointer`) or an element's
/// corner, as [`at_point`] places it. A menu with a row to cover what it
/// opened over ([`MenuBuilder::opened_at`]) has that row's corner there.
pub(super) fn popup_at(
    menu: Entity<Menu>,
    at: Point<Pixels>,
    pointer: bool,
    cx: &App,
) -> AnyElement {
    if menu.read(cx).over.is_none() {
        return by_pointer(menu, at, true, pointer, cx);
    }
    let blocker = wheel_blocker(&menu);
    layer(div().child(blocker).child(CoveredBy::new(menu, at)))
}

/// `menu` placed at the pointer `at` as [`at_point`] lays it, open (taking
/// input, as [`popup_by`]) or on its way out (as [`vanishing_by`]): where
/// the theme places it as KDE's Qt does ([`placed_as_kdes`]), moved from
/// there as [`QtPlaced::at_pointer`] says, `at` the pointer's where
/// `pointer`, else an element's corner.
fn by_pointer(
    menu: Entity<Menu>,
    at: Point<Pixels>,
    open: bool,
    pointer: bool,
    cx: &App,
) -> AnyElement {
    let positioner = at_point(at, cx);
    if !placed_as_kdes(cx) {
        return if open {
            popup_by(menu, positioner, cx)
        } else {
            vanishing_by(menu, positioner, cx)
        };
    }
    let positioner = telling(&menu, positioner, cx);
    let rtl = LayoutDirection::global(cx).is_rtl();
    let positioner = if open {
        positioner.child(wheel_blocker(&menu))
    } else {
        positioner
    };
    layer(positioner.child(QtPlaced::at_pointer(menu, at, rtl, open, pointer).cut_to_window()))
}

/// Where [`popup_at`] places a menu. Where the theme places a context menu
/// as KDE's Qt does ([`placed_as_kdes`]): below `at`, its start edge there
/// (its right edge right to left, K701), above it, its bottom there, where
/// it does not fit below (K703), slid back to the window's edge where it
/// passes it on its end side (left to right at the right edge, K702), with
/// no margin: Qt's menu reaches the screen's last column (K702) and flips
/// only where it does not fit (K703). Right to left at the left edge,
/// where gpui-base's `Positioner` slides it in, [`QtPlaced::at_pointer`]
/// flips it to the pointer's right (K702), and on X11 rounds its place as
/// Qt does (K701); the edges are the window's, where Qt's are the screen's
/// (limits.md). Elsewhere as gpui-component's `ContextMenu`: its top start
/// corner at `at` (its top right corner right to left), slid into the
/// window, not flipped, and kept [`CONTEXT_MENU_MARGIN`] from its edges.
fn at_point(at: Point<Pixels>, cx: &App) -> Positioner {
    if placed_as_kdes(cx) {
        return Positioner::side(Bounds::new(at, gpui::size(px(0.), px(0.))))
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(px(0.))
            .margin(px(0.));
    }
    let anchor = if LayoutDirection::global(cx).is_rtl() {
        gpui::Anchor::TopRight
    } else {
        gpui::Anchor::TopLeft
    };
    Positioner::corner(anchor, at).margin(px(CONTEXT_MENU_MARGIN))
}

/// `menu`, opened by a view's Menu key, placed with its top left corner at
/// `at` in both directions, as KDE's Qt item views place it left to right
/// and, the pointer last seen away from `at`, right to left (kde-more.md
/// K1186, K1223); open (taking input) or on its way out. Where the theme
/// places a context menu as KDE's Qt does it flips above `at` where it does
/// not fit below, as a pointer's menu (K703; the keyboard's menu at the
/// window's edges not measured), and is not rounded as a pointer's place;
/// elsewhere it is slid into the window as gpui-component's.
fn by_key_start(menu: Entity<Menu>, at: Point<Pixels>, open: bool, cx: &App) -> AnyElement {
    if !placed_as_kdes(cx) {
        let positioner =
            Positioner::corner(gpui::Anchor::TopLeft, at).margin(px(CONTEXT_MENU_MARGIN));
        return if open {
            popup_by(menu, positioner, cx)
        } else {
            vanishing_by(menu, positioner, cx)
        };
    }
    // `Align::Start` follows the layout direction; right to left `End` lays
    // the menu's left edge at `at`.
    let align = if LayoutDirection::global(cx).is_rtl() {
        Align::End
    } else {
        Align::Start
    };
    let positioner = Positioner::side(Bounds::new(at, gpui::size(px(0.), px(0.))))
        .placement(Placement::Bottom)
        .align(align)
        .offset(px(0.))
        .margin(px(0.));
    let positioner = telling(&menu, positioner, cx);
    let positioner = if open {
        positioner.child(wheel_blocker(&menu))
    } else {
        positioner
    };
    layer(positioner.child(QtPlaced::at_pointer(menu, at, false, open, false).cut_to_window()))
}

/// How a context menu of a [`NativeContextMenu`] was opened, which decides
/// where it lies against its point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Opened {
    /// At the pointer, by a right press, or by a view's Menu key right to
    /// left with the pointer last seen near its point ([`KeyMenuSlot`]).
    Pointer,
    /// At the element's corner, by `ShowContextMenu`.
    Corner,
    /// By a view's Menu key, its top left corner at the point
    /// ([`by_key_start`]).
    KeyStart,
}

/// `menu`, opened as `opened` at `at`, open or on its way out.
fn context_at(
    menu: Entity<Menu>,
    at: Point<Pixels>,
    open: bool,
    opened: Opened,
    cx: &App,
) -> AnyElement {
    match opened {
        Opened::KeyStart => by_key_start(menu, at, open, cx),
        Opened::Pointer | Opened::Corner if open => {
            popup_at(menu, at, opened == Opened::Pointer, cx)
        }
        Opened::Pointer | Opened::Corner => {
            by_pointer(menu, at, false, opened == Opened::Pointer, cx)
        }
    }
}

/// How far a context menu the theme does not place as KDE's keeps from the
/// window's edges: gpui-component's `ContextMenu`'s
/// (`menu/context_menu.rs`, `snap_to_window_with_margin(px(8.))`), in px.
pub(super) const CONTEXT_MENU_MARGIN: f32 = 8.0;

/// Whether the theme places a context menu at the pointer as KDE's Qt does
/// (`layout.popup_placement` `PopupPlacement::GlobalRounded`, K701 to
/// K703).
fn placed_as_kdes(cx: &App) -> bool {
    ThemeSource::of(cx)
        .and_then(|t| t.look(|r| Ok(r.layout.popup_placement)))
        .flatten()
        == Some(PopupPlacement::GlobalRounded)
}

/// Whether the theme states Qt's menus (`menu.interaction` `QMenu`): the
/// bar's keys, and a button's menu opening at Space's press and Enter's
/// release. Where it does not, a button's menu opens at the left press, as
/// gpui-base's `Popover` opens one, and at Enter and Space by gpui's keyboard
/// click.
fn qmenu(cx: &App) -> bool {
    Toolkit::installed(cx, Toolkit::menu) == Some(Toolkit::Qt)
}

/// Whether the theme states WinUI 3's menus (`menu.interaction`
/// `WinUiMenuFlyout`).
fn winui(cx: &App) -> bool {
    Toolkit::installed(cx, Toolkit::menu) == Some(Toolkit::WinUi)
}

/// Whether the theme states GNOME's menus (`menu.interaction`
/// `GtkPopoverMenu`).
fn gtk(cx: &App) -> bool {
    Toolkit::installed(cx, Toolkit::menu) == Some(Toolkit::Gtk)
}

/// Whether a menu bar's title can have the focus with no menu open, and keys
/// of its own then: WinUI 3's (windows.md E55, E116) and GNOME's
/// (gnome-rows.md GN-89.22 to GN-89.24).
fn title_focuses(cx: &App) -> bool {
    winui(cx) || gtk(cx)
}

/// Whether the pointer on a submenu's row opens the submenu: in GNOME's menu
/// only where the theme states the time it does after
/// (`timings.menu_hover_open_ms`), as a sliding submenu's row is only lit
/// (gnome-rows.md GN-27, GN-84.7); in every other one.
fn opens_by_pointer(cx: &App) -> bool {
    let skin = Skin::of(cx);
    skin.look()
        .is_none_or(|look| look.toolkit != Some(Toolkit::Gtk) || look.hover_open.is_some())
}

/// Whether the theme has a press outside an open context menu close it and
/// go no further (`layout.context_menu_dismissal`
/// `ContextMenuDismissal::OutsidePressConsumed`, K705, K706).
fn outside_press_consumed(cx: &App) -> bool {
    ThemeSource::of(cx)
        .and_then(|t| t.look(|r| Ok(r.layout.context_menu_dismissal)))
        .flatten()
        == Some(ContextMenuDismissal::OutsidePressConsumed)
}

/// The vanishing menus of `leaving`, each where [`popup_at`] placed it.
pub(super) fn vanishing_at(leaving: &Leaving<Point<Pixels>>, cx: &App) -> Vec<AnyElement> {
    leaving
        .shown(cx)
        .into_iter()
        .map(|(menu, at)| by_pointer(menu, at, false, true, cx))
        .collect()
}

/// A closed `menu` where `positioner` places it, in the layer
/// [`popup_by`] drew it in. It takes no input: KWin fades the picture of a
/// window that is closed already, and what lies under it has the pointer.
fn vanishing_by(menu: Entity<Menu>, positioner: Positioner, cx: &App) -> AnyElement {
    layer(telling(&menu, positioner, cx).child(QtPlaced::new(menu).cut_to_window()))
}

/// `positioner`, telling `menu` whether it is placed above its opener.
fn telling(menu: &Entity<Menu>, positioner: Positioner, cx: &App) -> Positioner {
    let above = menu.read(cx).above.clone();
    positioner.on_position(move |at| above.set(at.placement == Some(Placement::Top)))
}

/// `popup` over a dialog, a sheet or a popover it opened in: gpui draws the
/// deferred layers of a window in the order of their priorities, those of
/// one priority in the order they are laid out in.
fn layer(popup: impl IntoElement) -> AnyElement {
    deferred(popup)
        .with_priority(super::popup::priority())
        .into_any_element()
}

/// `menu` where `positioner` places it, kept as far inside the window as
/// its margin says, in its [`layer`].
fn popup_by(menu: Entity<Menu>, positioner: Positioner, cx: &App) -> AnyElement {
    layer(
        telling(&menu, positioner, cx)
            .occlude()
            .child(wheel_blocker(&menu))
            .child(QtPlaced::new(menu).cut_to_window()),
    )
}

/// While `menu` is open a wheel outside it scrolls nothing, as under
/// gpui-component's context menu (`DeferredMenu::scroll_blocker`,
/// context_menu.rs).
fn wheel_blocker(menu: &Entity<Menu>) -> impl IntoElement + use<> {
    let open = menu.clone();
    // Painted after the window's content, so its listener runs first.
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, _, cx| {
                if phase.bubble() && !open.read(cx).contains(event.position, cx) {
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// The row of a menu that covers what the menu opened over.
struct OverRow {
    ix: usize,
    /// Its place in this frame's layout.
    laid: Laid,
    /// How far the rows end above the panel's lower edge.
    below: Cell<f32>,
    /// How far it lies below the menu's top, as last laid out: GPUI Fast
    /// keeps the layout of a menu nothing changed in.
    down: Cell<Option<f32>>,
}

/// An invisible box over its parent whose bounds are known once the layout
/// is computed, before anything in it has its place
/// (`Window::layout_bounds`).
#[derive(Clone, Default)]
struct Laid(Rc<Cell<Option<LayoutId>>>);

impl Laid {
    /// Its bounds, once in a frame that laid it out.
    fn bounds(&self, window: &mut Window) -> Option<Bounds<Pixels>> {
        Some(window.layout_bounds(self.0.take()?))
    }
}

impl Element for Laid {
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
        let style = Style {
            position: Position::Absolute,
            inset: gpui::Edges::all(px(0.0).into()),
            ..Style::default()
        };
        let id = window.request_layout(style, None, cx);
        self.0.set(Some(id));
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

/// A menu whose [`OverRow`] lies at `at`, kept in the window as [`popup_by`]
/// keeps one. Where the row lies in the menu is known once the menu is laid
/// out, so that comes first and the menu's place after it.
struct CoveredBy {
    menu: Entity<Menu>,
    at: Point<Pixels>,
    laid: Laid,
    popup: AnyElement,
}

impl CoveredBy {
    fn new(menu: Entity<Menu>, at: Point<Pixels>) -> Self {
        let laid = Laid::default();
        let popup = div()
            .flex()
            .child(QtPlaced::new(menu.clone()).cut_to_window())
            .child(laid.clone());
        Self {
            menu,
            at,
            laid,
            popup: popup.into_any_element(),
        }
    }
}

impl Element for CoveredBy {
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
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let room = window.viewport_size().into();
        let size = self.popup.layout_as_root(room, window, cx);
        let up = self
            .laid
            .bounds(window)
            .and_then(|panel| self.menu.read(cx).covering(panel, window))
            .unwrap_or_default();
        let at = Point::new(self.at.x, px(f32::from(self.at.y) - up));
        let placed = Rc::new(Cell::new(at));
        let place = placed.clone();
        // Its corner at the place, slid into the window where it does not
        // fit (K187).
        let anchor = if LayoutDirection::global(cx).is_rtl() {
            gpui::Anchor::TopRight
        } else {
            gpui::Anchor::TopLeft
        };
        Positioner::corner(anchor, at)
            .margin(px(VIEWPORT_MARGIN))
            .on_position(move |position| place.set(position.bounds.origin))
            .child(div().w(size.width).h(size.height))
            .into_any_element()
            .prepaint_as_root(bounds.origin, room, window, cx);
        let at = placed.get();
        self.popup
            .prepaint_at(Point::new(at.x.round(), at.y.round()), window, cx);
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
        self.popup.paint(window, cx);
    }
}

/// The parts a menu's row is drawn from at one state.
#[derive(Clone, Debug)]
struct RowState {
    frame: PartStyle,
    text: Option<Hsla>,
    shortcut: Option<Hsla>,
    arrow: Option<Hsla>,
    icon: IconStyle,
    /// `menu.check`, the bare mark's.
    check: IconStyle,
    /// How an icon in its own colours is drawn ([`item_own_colours`]).
    own: OwnColours,
    /// The opacity of the label, of the shortcut, of the arrow, of the icon
    /// and of a bare check mark ([`item_opacity`], [`item_icon_opacity`]).
    opacity: RowOpacity,
}

/// The opacities that dim a row's parts ([`RowState::opacity`]), `None`
/// where nothing is to dim.
#[derive(Clone, Copy, Debug, Default)]
struct RowOpacity {
    text: Option<f32>,
    shortcut: Option<f32>,
    arrow: Option<f32>,
    icon: Option<f32>,
    check: Option<f32>,
}

impl RowOpacity {
    /// `r`'s for a row at `state`.
    fn of(r: &ResolvedTheme, state: WidgetState) -> Self {
        let m = &r.menu;
        let text = item_opacity(r, state, |s| m.item_label(s));
        Self {
            text,
            shortcut: match crate::text_color_of(&m.shortcut(state)) {
                Some(_) => item_opacity(r, state, |s| m.shortcut(s)),
                None => text,
            },
            arrow: item_icon_opacity(text, |s| m.submenu_arrow(s)),
            icon: item_icon_opacity(text, |s| m.icon(s)),
            check: item_icon_opacity(text, |s| m.check(s)),
        }
    }
}

/// What a [`Menu`] paints under a 0.8.0 theme, read from `menu.*`.
#[derive(Clone, Debug)]
pub struct MenuLook {
    /// `menu.panel(NONE)` property by property over `popover.panel(NONE)`.
    panel: PartStyle,
    /// A row at rest, highlighted (`HOVER`), pressed (`HOVER | PRESSED`)
    /// and disabled.
    rows: [RowState; 4],
    /// `menu.item(NONE)`'s padding, top, right, bottom, left (physical: the
    /// resolved theme's sides follow its direction already).
    padding: [Option<f32>; 4],
    /// `menu.item(NONE)`'s line, as deep as it lies inside each side, inside
    /// which its padding starts; 0 where none.
    bands: [f32; 4],
    /// `menu.item(NONE).max_size[1]`, the row's exact height, else
    /// `min_size[1]`, its least.
    height: Option<f32>,
    /// Whether the theme states a row neither a height nor a padding above
    /// or below its content: it has gpui-component's [`KIT_ROW_HEIGHT`].
    bare: bool,
    /// Whether the row's height is exact: `max_size[1]` is stated or the
    /// row is [`bare`](Self::bare), and no text scale above 1 makes the text
    /// grow past it (`crate::geometry`, the control-height rule).
    exact: bool,
    /// `menu.item(NONE)`'s margin.
    margin: [Option<f32>; 4],
    font: LabelFont,
    icon_size: Option<f32>,
    icon_text_gap: f32,
    check_style: Option<MenuCheckStyle>,
    check_column: Option<[f32; 2]>,
    label_inset: Option<f32>,
    /// `menu.label_centring`.
    label_centring: Option<WholePixelCentring>,
    /// `menu.trailing_padding_without_shortcuts`: the trailing padding of a
    /// menu no item of which has a shortcut, in place of the item's.
    trailing_without_shortcuts: Option<f32>,
    arrow_column: Option<[f32; 2]>,
    arrow: Option<(MarkShape, f32, f32)>,
    check_mark: Option<MarkShape>,
    separator: PartStyle,
    /// The separator's thickness, `menu.separator(NONE).min_size[1]`, else
    /// `separator.thickness`.
    thick: f32,
    /// Whether `menu.panel` states no padding above or below the rows, which
    /// then lie [`KIT_ROW_GAP`] apart, the separators among them.
    spaced: bool,
    /// gpui-component's shadow, for a panel that states none.
    shadow: Vec<BoxShadow>,
    section: Option<MenuSection>,
    section_font: Option<LabelFont>,
    section_text: Option<Hsla>,
    submenu_offset: Option<[f32; 2]>,
    hover_open: Option<Duration>,
    /// `timings.menu_hover_close_ms`.
    hover_close: Option<Duration>,
    /// How the panel vanishes, `menu.exit_transition`; `None`, at once,
    /// where it is unstated or its curve is one nothing can draw.
    exit: Option<Motion>,
    /// How a menu's panel and a submenu's unroll, `menu.unroll` and
    /// `menu.submenu_unroll`, the first where the second is unstated.
    pub(super) unrolls: [Option<Unroll>; 2],
    native: bool,
    /// Whose menu's keys and pointer the menu then takes
    /// (`menu.interaction`).
    toolkit: Option<Toolkit>,
    /// The scrollers of a menu that does not fit, under `QMenu`.
    scrollers: Option<scrollers::ScrollersLook>,
}

/// The four states a row is drawn at.
const ROW_STATES: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::HOVER.union(WidgetState::PRESSED),
    WidgetState::DISABLED,
];

/// Which of [`ROW_STATES`] a row is at.
fn row_state(highlighted: bool, pressed: bool, disabled: bool) -> usize {
    match (disabled, highlighted, pressed) {
        (true, _, _) => 3,
        (false, true, true) => 2,
        (false, true, false) => 1,
        (false, false, _) => 0,
    }
}

/// `over`'s stated properties, each in place of `under`'s: a menu's panel
/// over the popover's (backlog 2102).
fn part_over(over: &PartStyle, under: &PartStyle) -> PartStyle {
    let mut part = under.clone();
    let has = |bit: PartStated| over.stated.contains(bit);
    if has(PartStated::FILL) {
        part.fill = over.fill.clone();
    }
    if has(PartStated::STROKE) {
        part.stroke = over.stroke.clone();
    }
    if has(PartStated::CORNERS) {
        part.corners = over.corners;
    }
    if has(PartStated::SHADOWS) {
        part.shadows = over.shadows.clone();
    }
    if has(PartStated::OPACITY) {
        part.opacity = over.opacity;
    }
    if has(PartStated::TRANSITION) {
        part.transition = over.transition;
    }
    if has(PartStated::PADDING_TOP) {
        part.padding.top = over.padding.top;
    }
    if has(PartStated::PADDING_RIGHT) {
        part.padding.right = over.padding.right;
    }
    if has(PartStated::PADDING_BOTTOM) {
        part.padding.bottom = over.padding.bottom;
    }
    if has(PartStated::PADDING_LEFT) {
        part.padding.left = over.padding.left;
    }
    for (slot, v) in part.min_size.iter_mut().zip(over.min_size) {
        if v.is_some() {
            *slot = v;
        }
    }
    part.stated |= over.stated;
    part
}

/// A menu's panel under `r`: `menu.panel(NONE)` property by property over
/// `popover.panel`, but for how it comes, its own alone: macOS' popover zooms
/// from its arrow (macos-rows.md MAC-60.35), where how its menu opens is not
/// known (MAC-60.33).
pub(super) fn panel_of(r: &ResolvedTheme) -> PartStyle {
    let own = r.menu.panel(WidgetState::NONE);
    let mut panel = part_over(&own, &r.popover.panel);
    panel.transition = own.transition;
    panel
}

/// `over`'s stated font, property by property in place of `under`'s: a menu
/// title's over the menu's. A size stated without a line leaves the line
/// unstated, as `under`'s belongs to its own size.
fn font_over(over: &TextStyle, under: &TextStyle) -> TextStyle {
    let mut text = under.clone();
    let has = |bit: TextStated| over.stated.contains(bit);
    if has(TextStated::FAMILY) {
        text.family = over.family.clone();
    }
    if has(TextStated::WEIGHT) {
        text.weight = over.weight;
    }
    if has(TextStated::STYLE) {
        text.style = over.style;
    }
    if has(TextStated::SIZE_PX) {
        text.size_px = over.size_px;
        text.stated = text.stated.difference(TextStated::LINE_HEIGHT);
    }
    if has(TextStated::LINE_HEIGHT) {
        text.line_height = over.line_height;
    }
    text.stated |= over.stated;
    text
}

/// `part`'s stated margin, top, right, bottom, left.
fn margin_of(part: &PartStyle) -> [Option<f32>; 4] {
    let side = |bit: PartStated, v: f32| {
        (part.stated.contains(bit) && v.is_finite()).then_some(v.max(0.0))
    };
    let m = &part.margin;
    [
        side(PartStated::MARGIN_TOP, m.top),
        side(PartStated::MARGIN_RIGHT, m.right),
        side(PartStated::MARGIN_BOTTOM, m.bottom),
        side(PartStated::MARGIN_LEFT, m.left),
    ]
}

/// An icon style's colour where stated.
fn icon_colour(icon: &native_theme::IconStyle) -> Option<Hsla> {
    icon.stated
        .contains(IconStated::COLOR)
        .then(|| crate::icon_color(icon))
}

impl MenuLook {
    /// The font a row's text is laid in.
    #[cfg(test)]
    pub(super) fn label_font(&self) -> &LabelFont {
        &self.font
    }

    /// The look `r` gives a menu.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where `r` states the panel, a row or the
    /// separator in a form gpui cannot draw, or leaves the row's font
    /// without a value a label needs.
    pub fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let m = &r.menu;
        let panel = panel_of(r);
        PartFrame::new(&panel, "menu.panel")?;
        let [above, _, below, _] = crate::padding_of(&m.panel(WidgetState::NONE));
        let dim = Dim::of(r);
        let rows = ROW_STATES.map(|s| {
            let opacity = RowOpacity::of(r, s);
            RowState {
                frame: m.item(s),
                text: crate::text_color_of(&dim.label(s, |s| m.item_label(s))),
                shortcut: crate::text_color_of(&dim.label(s, |s| m.shortcut(s))),
                arrow: icon_colour(&dim.mark(s, |s| m.submenu_arrow(s), |s| m.item_label(s))),
                icon: dim.mark(s, |s| m.icon(s), |s| m.item_label(s)),
                check: dim.mark(s, |s| m.check(s), |s| m.item_label(s)),
                own: item_own_colours(r, opacity.text, s, |s| m.icon(s)),
                opacity,
            }
        });
        for row in &rows {
            PartFrame::new(&row.frame, "menu.item")?;
        }
        let rest = m.item(WidgetState::NONE);
        let height = rest.max_size[1].or(rest.min_size[1]);
        let [over, _, under, _] = crate::padding_of(&rest);
        let bare = height.is_none() && over.is_none() && under.is_none();
        let separator = m.separator(WidgetState::NONE);
        PartFrame::new(&separator, "menu.separator")?;
        let arrow_style = m.submenu_arrow(WidgetState::NONE);
        let arrow_shape = m.submenu_arrow_shape.as_ref().or(r.marks.arrow.as_ref());
        let arrow = arrow_shape.cloned().and_then(|shape| {
            let size = arrow_style
                .stated
                .contains(IconStated::SIZE)
                .then_some(arrow_style.size)?;
            let stroke = arrow_style
                .stated
                .contains(IconStated::STROKE_WIDTH)
                .then_some(arrow_style.stroke_width)
                .flatten()?;
            Some((shape, size, stroke))
        });
        let icon = m.icon(WidgetState::NONE);
        let line = r.typography.line_height_multiplier;
        let scrollers = (m.interaction == Some(native_theme::MenuInteraction::QMenu))
            .then(|| scrollers::ScrollersLook::of(r, &panel))
            .flatten();
        Ok(Self {
            scrollers,
            shadow: super::shadows::menu(r, &panel),
            spaced: above.is_none() && below.is_none(),
            thick: match separator.min_size[1] {
                Some(thick) => thick,
                None => r.separator.thickness,
            },
            panel,
            padding: crate::padding_of(&rest),
            bands: bands_inside(&rest, "menu.item").map(Option::unwrap_or_default),
            height,
            bare,
            exact: (bare || rest.max_size[1].is_some()) && r.context.text_scale <= 1.0,
            margin: margin_of(&rest),
            font: LabelFont::of(&m.item_label(WidgetState::NONE), line, "menu.item_label")?,
            icon_size: icon.stated.contains(IconStated::SIZE).then_some(icon.size),
            icon_text_gap: m.icon_text_gap,
            check_style: m.check_style,
            check_column: m.check_column,
            label_inset: m.label_inset,
            label_centring: m.label_centring,
            trailing_without_shortcuts: m.trailing_padding_without_shortcuts,
            arrow_column: m.arrow_column,
            arrow,
            check_mark: m.check_shape.clone().or_else(|| r.marks.check.clone()),
            separator,
            section: m.section,
            section_font: LabelFont::of(&m.section_label, line, "menu.section_label").ok(),
            // gpui-component's heading colour where it states none (`section`).
            section_text: crate::text_color_of(&m.section_label),
            submenu_offset: m.submenu_offset,
            hover_open: r
                .timings
                .menu_hover_open_ms
                .map(|ms| Duration::from_millis(u64::from(ms))),
            hover_close: r
                .timings
                .menu_hover_close_ms
                .map(|ms| Duration::from_millis(u64::from(ms))),
            exit: Motion::drawn(m.exit_transition),
            unrolls: [
                Unroll::of(m.unroll.as_ref()),
                Unroll::of(m.submenu_unroll.as_ref().or(m.unroll.as_ref())),
            ],
            native: m.is_native(),
            toolkit: Toolkit::menu(r),
            rows,
        })
    }

    /// The row's look at `state`, an index into [`ROW_STATES`].
    fn row(&self, state: usize) -> Option<&RowState> {
        self.rows.get(state)
    }

    /// The height of a row whose content and padding are `content` high: the
    /// exact one the theme states, else the greater of its least and
    /// `content`; for a [bare](Self::bare) row gpui-component's, in `rem`s.
    fn row_height(&self, content: f32, rem: Pixels) -> f32 {
        let own = || self.bare.then(|| f32::from(rem) * KIT_ROW_HEIGHT);
        match self.height.or_else(own) {
            Some(height) if self.exact => height,
            Some(least) => least.max(content),
            None => content,
        }
    }

    /// Where `menu.label_centring` is `OddPixelBelow`, how far below the
    /// row's top padding its label and shortcut stand: the row `H` high as
    /// it is laid, its stated height or the tallest of its line `L`, its icon
    /// and its check box (`beside`, the taller of the two) plus its padding,
    /// the room `H` less the top padding `t` at each end, so
    /// `floor((H − 2t − L) / 2)` (the field's doc, kde-more.md K181). `None`
    /// where the theme states no centring, the row centring them as gpui
    /// does.
    fn label_drop(&self, beside: f32, rem: Pixels) -> Option<f32> {
        match self.label_centring? {
            WholePixelCentring::OddPixelBelow => {
                let top = self.padding[0].unwrap_or_default() + self.bands[0];
                let bottom = self.padding[2].unwrap_or_default() + self.bands[2];
                let line = self.font.line_px()?;
                let content = line.max(beside);
                let high = self.row_height(content + top + bottom, rem);
                Some(((high - 2.0 * top - line) / 2.0).floor().max(0.0))
            }
            _ => None,
        }
    }
}

/// A menu's skin: the theme's look, or gpui-component's tokens where no
/// theme is installed or it states what gpui cannot draw.
#[derive(Clone)]
enum Skin {
    Theme(Box<MenuLook>),
    Kit,
}

impl Skin {
    fn of(cx: &App) -> Self {
        ThemeSource::of(cx)
            .and_then(|source| source.look(MenuLook::of))
            .map_or(Self::Kit, |look| Self::Theme(Box::new(look)))
    }

    fn look(&self) -> Option<&MenuLook> {
        match self {
            Self::Theme(look) => Some(look),
            Self::Kit => None,
        }
    }
}

/// gpui-component's own where the theme states none (0.8.0 spec §10, rule
/// 0), in rems: a row's height and side padding (`menu/popup_menu.rs`,
/// `PopupMenu::render_item`: `rems(1.625)`, `INNER_PADDING`), the panel's
/// least and greatest width, padding and the gap before a shortcut
/// (`PopupMenu::render`: `min_w(rems(8.))`, `max_w(rems(31.25))`, `p_1`;
/// `gap_3`), an item's icon (`item_icon`,
/// `xsmall`: gpui's `size_3`), and a menu title's padding
/// (`menu/app_menu_bar.rs`: a Small compact ghost Button, `px_1p5`,
/// `py_0p5`).
const KIT_ROW_HEIGHT: f32 = 1.625;
const KIT_ROW_PADDING: f32 = 0.5;
const KIT_MIN_WIDTH: f32 = 8.0;
const KIT_MAX_WIDTH: f32 = 31.25;
pub(super) const KIT_PANEL_PADDING: f32 = 0.25;
const KIT_SHORTCUT_GAP: f32 = 0.75;
const KIT_ICON: f32 = 0.75;
const KIT_TITLE_PADDING_X: f32 = 0.375;
const KIT_TITLE_PADDING_Y: f32 = 0.125;

/// A hovered ghost Button's accent in gpui-component's dark mode
/// (`button/button.rs`, `ButtonVariant::hovered`).
const KIT_TITLE_DARK_ALPHA: f32 = 0.5;

/// How far a popup keeps from the window's edges: gpui-base's
/// `Positioner`'s own viewport margin (`positioner.rs`, `Positioner::side`
/// and `Positioner::corner`: `margin: px(4.)`), in px. A menu higher than
/// the window scrolls within what is left, but where the theme cuts it to
/// the window ([`cut_to_window`]).
pub(super) const VIEWPORT_MARGIN: f32 = 4.0;

/// How much less high than the window a menu cut to it is
/// ([`cut_to_window`]): kde-more.md K1005, the menu 599 high on a screen
/// 600 high at scale 1, and 299 on 300 at 2, in logical px.
pub(super) const CUT_SHORT: f32 = 1.0;

/// Whether the theme cuts a menu higher than the window to it
/// (`menu.interaction` `QMenu`): the menu stands from the window's top and
/// is [`CUT_SHORT`] less high than it, where KDE's Qt cuts it to the screen
/// (kde-more.md K1005: popped up at (100, 40) on a screen 800 by 600, at
/// y 0 and 599 high); the edges are the window's, where Qt's are the
/// screen's. Elsewhere gpui-component's own: the menu keeps
/// [`VIEWPORT_MARGIN`] from the window's edges.
pub(super) fn cut_to_window(cx: &App) -> bool {
    ThemeSource::of(cx)
        .and_then(|t| t.look(|r| Ok(r.menu.interaction)))
        .flatten()
        == Some(native_theme::MenuInteraction::QMenu)
}

/// gpui-component's separator, a row 2 px high with a 1 px line along its
/// foot and 0.125 rem above and below (`PopupMenu::render_item`:
/// `h(px(2.))`, `border_b_1`, `my_0p5`), for a menu without a theme.
const KIT_SEPARATOR: f32 = 2.0;
const KIT_SEPARATOR_ROOM: f32 = 0.125;

/// The room between gpui-component's rows (`menu/popup_menu.rs`,
/// `gap_y_0p5`), in rems.
const KIT_ROW_GAP: f32 = 0.125;

/// A danger row's highlighted fill, the danger colour at this alpha
/// (`menu/menu_item.rs`, `MenuItemElement::render`).
const KIT_DANGER_FILL_ALPHA: f32 = 0.12;

/// Where a submenu lies where the theme states no offset: gpui-component's
/// target, the item grown 0.5 rem across and 0.25 rem up and down
/// (`menu/popup_menu.rs`, `submenu_target`), in rems.
const KIT_SUBMENU_ACROSS: f32 = 0.5;
const KIT_SUBMENU_UP: f32 = 0.25;

/// A part of a [`MenuBar`] or a [`Menu`], as [`MenuPartBounds`] names it:
/// a menu by its index among a bar's menus, 0 for a menu of its own; a row
/// by its index among the rows built, separators and headings counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MenuPart {
    /// The bar's title of this menu.
    Title(usize),
    /// This menu's panel.
    Panel(usize),
    /// This row of this menu.
    Row(usize, usize),
    /// The shortcut of this row of this menu.
    Shortcut(usize, usize),
}

/// Where a menu reports the bounds each of its parts was laid out at, in
/// window coordinates, as [`super::PartBounds`] reports a control's: called
/// while a frame lays the part out, for a top-level menu's parts (a
/// submenu's are not reported).
pub type MenuPartBounds = Rc<dyn Fn(MenuPart, Bounds<Pixels>, &mut Window, &mut App)>;

/// An invisible box over its parent that hands `observer` its bounds as
/// `part`'s.
fn reporter(observer: MenuPartBounds, part: MenuPart) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| observer(part, bounds, window, cx),
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The key that shows a row of WinUI 3's menu pressed until its own release
/// runs it (windows.md E51), and what hears the other keys meanwhile.
struct Armed {
    key: String,
    row: usize,
    _others: Subscription,
}

/// The step `stroke` is in GNOME's menu, forward or back (gnome-rows.md
/// GN-89.15, GN-89.16): Down and Up, with Control too, and Tab and
/// Shift+Tab, but in a menu laid in place where `inline`, which leaves them
/// to the window.
fn gtk_step(stroke: &Keystroke, inline: bool, cx: &App) -> Option<bool> {
    let held = stroke.modifiers;
    let control = held.secondary(cx) && held.number_of_modifiers() == 1;
    match stroke.key.as_str() {
        "down" if control || !held.modified() => Some(true),
        "up" if control || !held.modified() => Some(false),
        "tab" if !inline && !held.modified() => Some(true),
        "tab" if !inline && held == gpui::Modifiers::shift() => Some(false),
        _ => None,
    }
}

/// What a menu tells the element that opened it, beside `DismissEvent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuEvent {
    /// Left on a top-level menu, or Right on a row without a submenu in it
    /// or any menu under it (mirrored right to left): the neighbouring menu
    /// of a bar, `true` for the next one.
    Neighbour(bool),
    /// Escape closed the top-level menu.
    Escaped,
}

/// A menu: its rows in `menu.panel`, each row in `menu.item` at its state
/// (rest, highlighted by the pointer or a key, pressed, disabled), its text
/// in `menu.item_label`'s font and colour, its shortcut in
/// `menu.shortcut`'s colour, the label's as it is drawn in that state where
/// the theme states none, a submenu's arrow `menu.submenu_arrow_shape`, else
/// `marks.arrow`, in `menu.submenu_arrow`'s, a heading in
/// `menu.section_label` with its line, a separator in `menu.separator` with
/// its margins. A checkable row shows its check box or radio button at
/// `check_column` in a menu whose check style is `Indicator` (empty where
/// off; the hover look in a highlighted row, K40), or the bare mark where it
/// is `Mark`, the check `menu.check_shape`, else `marks.check`, sized and
/// coloured as `menu.check` states it at the row's state, in the label's
/// colour where it states none. Without an installed theme, or where it
/// states what gpui cannot draw, the menu is drawn in gpui-component's
/// tokens.
///
/// Where the theme leaves `menu.interaction` unstated, a menu and a menu
/// bar answer no key but Escape, which closes them, a click choosing a row.
/// Where it states GNOME's menu, macOS's or Windows', the keys are theirs
/// (`Menu::key_of`): Up and Down go to the enabled row before and after, but
/// in macOS's round the ends, in GNOME's Tab and Shift+Tab too; Enter runs
/// the highlighted one, in GNOME's and Windows' Space too, in Windows' at
/// its release; Right and Left open and close a submenu and Escape closes
/// the menu, in Windows' one level; GNOME's and Windows' open with their
/// first row current, and macOS's with none, where a letter goes to the
/// first row that begins with it. In GNOME's Home, End and the page keys
/// scroll a long menu alone. The pointer leaves Windows' current row, lights
/// the one under it, and runs the one its press began on. In GNOME's the row
/// under it is current, and stays so, unlit, when it goes; any button runs
/// the row its press began on, and the pointer off the menu closes nothing
/// (gnome-rows.md GN-89.15 to GN-89.21). The keys and the pointer below are
/// where it states `QMenu` (kde-breeze).
///
/// Keys, as `QMenu` takes them under Breeze: Up and Down (Tab and
/// Shift+Tab alike, not measured) move the highlight over the enabled rows,
/// round from the last to the first (`SH_Menu_SelectionWrap`, K225), and
/// scroll a menu higher than the window so the row is in view; Home and
/// End go to the first and the last, as a scrollable menu does
/// (`SH_Menu_Scrollable`), and Page Up and Page Down move the highlight by
/// the height of a menu that scrolls; Enter chooses, or highlights the first
/// row where none is; Space does nothing (`SH_Menu_SpaceActivatesItem`
/// false; both measured 2026-12-16, `kde-measure/menubar-keys/menu_hints.py`);
/// Right (Left right to left) opens a row's submenu and Left closes it;
/// Escape closes the innermost menu alone. The keys are bound in key
/// contexts of the menu's own (a popup's `NativePopup` and
/// `NativePopupList`, `NativeInlineMenu` laid in place), so no ancestor's
/// binding takes them.
///
/// The row under the pointer is highlighted; the highlight goes, one a key
/// set too, when the pointer leaves the menu or moves over a separator, a
/// heading or a disabled row, and a key's stays while the pointer rests
/// (not measured). A submenu opens after
/// `timings.menu_hover_open_ms` under the pointer (at once where unstated,
/// as gpui-component's), closes `timings.menu_hover_close_ms` after the
/// pointer went to another row (at once where unstated, and kept open when
/// the pointer leaves the menus, as gpui-component's), and opens at once by
/// key or a click, its first row
/// highlighted by a key alone, at `submenu_offset` from its menu's edge and
/// its row's top, on the other side where it does not fit. Choosing a row
/// closes every level, hands the focus back to the element that had it, then
/// dispatches the row's action from there. A press outside the menu and its
/// submenus closes it; where the theme says so
/// (`layout.context_menu_dismissal`), a context menu's
/// ([`ContextMenuExt`], a text field's) goes no further, to no element and
/// to open no menu (K705, K706). It opens over a dialog, a sheet or a popover it is
/// in, which a press on a row leaves open; a press outside that closes it
/// leaves this crate's [`Dialog`](super::Dialog) and [`Sheet`](super::Sheet)
/// open, while gpui-component's dialog and popover close with it. A closed
/// menu vanishes over `menu.exit_transition`, where the theme states one,
/// taking no press meanwhile; in an element that goes on drawing it, it
/// draws nothing once it is gone. It is laid
/// at gpui-base's `POPUP_PRIORITY` over the base of the dialog layer it
/// opens in (`gpui_base::layer_priority`; over the page alone, `POPUP_PRIORITY`
/// itself), so a menu opened from an application's own `deferred` layer is
/// over it only where that layer's priority is no higher.
///
/// Its panel is as wide as `menu.width_columns` makes it; where the theme
/// states none, as wide as its rows from gpui-component's least to its
/// greatest width, a longer label ending with an ellipsis.
pub struct Menu {
    rows: Vec<Row>,
    over: Option<OverRow>,
    /// The rows' greatest height ([`MenuBuilder::at_most`]).
    most: Option<Pixels>,
    highlighted: Option<usize>,
    pressed: Option<usize>,
    /// Under WinUI 3's rules, where `highlighted` is the row the keys act on
    /// and the pointer leaves it (windows.md E54): the row under the
    /// pointer; whether `highlighted` shows, the keyboard having opened the
    /// menu or moved it (E53); the row whose press the button's release now
    /// heard began on; and the key that shows a row pressed until its own
    /// release runs it (E51).
    pointed: Option<usize>,
    keyed: bool,
    let_up: Option<usize>,
    armed: Option<Armed>,
    /// Under GNOME's rules: whether `highlighted`, which the keys still act
    /// on, shows no highlight, the pointer having left it for none
    /// (gnome-rows.md GN-89.19); whether a press on a title of its bar is
    /// still held, whose release runs the row it is over (GN-89.22); and the
    /// focus of its bar, which a row run gives the title (GN-89.24).
    unlit: bool,
    title_held: Option<Rc<Cell<bool>>>,
    title_focus: Option<FocusHandle>,
    submenu: Option<(usize, Entity<Menu>, Subscription)>,
    focus: FocusHandle,
    restore: Option<FocusHandle>,
    parent: Option<WeakEntity<Menu>>,
    depth: usize,
    rows_at: Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>,
    panel_at: Rc<RefCell<Option<Bounds<Pixels>>>>,
    /// Where the pointer last moved over this menu's own panel, while it is
    /// on it: a row's index, or none of the rows.
    under: Option<Option<usize>>,
    hover_task: Option<Task<()>>,
    sloppy_task: Option<Task<()>>,
    scroll: ScrollHandle,
    /// The scrollers laid at the last render, under `QMenu`
    /// (`MenuLook::scrollers`); the steps the pointer resting on one makes;
    /// the wheel's turn short of a whole notch.
    scrollers: Option<scrollers::Laid>,
    scroller_task: Option<Task<()>>,
    turned: f32,
    label: Option<SharedString>,
    parts: Option<(usize, MenuPartBounds)>,
    /// The bar a menu bar's menu opened from and its titles, as last laid:
    /// a press of another button than the left one on the bar's empty part
    /// leaves the menu open (probe Q15, K572, which pressed the right
    /// button; the middle one not tried).
    spared: Option<BarPlace>,
    inline: bool,
    /// A context menu, an element's ([`ContextMenuExt`]) or a text field's:
    /// where the theme says so ([`outside_press_consumed`]), the press
    /// outside that closes it goes no further, neither to the element under
    /// it nor to open another menu (K705, K706). A button's, a bar's and a
    /// drop-down's menus are no context menus; their outside press was not
    /// measured.
    pressed_open: bool,
    /// Held by the first menu of a chain while it, or the submenu of one
    /// laid in place, is open, so that gpui-base and a dialog know of it.
    popover: Option<DeferredPopover>,
    /// How it comes and goes.
    fade: Fade,
    /// How its panel unrolls, and whether it stands above its opener, which
    /// what places it tells ([`telling`]).
    unrolling: Unrolling,
    above: Rc<Cell<bool>>,
    /// Closed: on its way out, or gone.
    closed: bool,
    /// How long it still stands, closed by a click on an item.
    linger: Linger,
    /// Closed and vanished: nothing is drawn of it any more.
    gone: bool,
    /// Its submenus closed and still on their way out, by their rows.
    leaving: Leaving<usize>,
    /// Where its labels are read with mnemonics ([`MenuBuilder::mnemonics`]):
    /// the titles of the menu bar it opened from, none for another menu.
    mnemonics: Option<Rc<[MnemonicItem]>>,
    /// Whether it is a context menu or one of its submenus, which keeps the
    /// keys its entries do not take (`mnemonic_in_context_menu`, K643),
    /// where a bar's menu passes them on.
    context: bool,
}

/// The menus an element has closed that still vanish, the last one closed on
/// top, each with where it stands.
pub(super) struct Leaving<P>(Vec<(Entity<Menu>, P)>);

impl<P> Default for Leaving<P> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<P: Clone> Leaving<P> {
    /// Keeps `menu`, closed at `place`, until it has vanished.
    pub(super) fn add(&mut self, menu: Entity<Menu>, place: P, cx: &App) {
        self.0.retain(|(menu, _)| !menu.read(cx).gone);
        self.0.push((menu, place));
    }

    /// The menus still to be drawn.
    pub(super) fn shown(&self, cx: &App) -> Vec<(Entity<Menu>, P)> {
        self.0
            .iter()
            .filter(|(menu, _)| !menu.read(cx).gone)
            .cloned()
            .collect()
    }
}

impl EventEmitter<DismissEvent> for Menu {}
impl EventEmitter<MenuEvent> for Menu {}

impl Focusable for Menu {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Menu {
    /// A menu of the rows `f` builds, which takes the focus and hands it
    /// back to the element focused now when it closes.
    pub fn build(
        window: &mut Window,
        cx: &mut App,
        f: impl FnOnce(MenuBuilder) -> MenuBuilder,
    ) -> Entity<Self> {
        keys::claim(cx);
        let restore = window.focused(cx);
        let built = f(MenuBuilder::new());
        let titles = super::mnemonic::bar_titles(window, cx);
        let menu = cx.new(|cx| {
            let mut menu = Self::with(built, cx.focus_handle(), restore, None, 0);
            // A context menu or a button's takes the letters as a bar's
            // menu, the window's titles with it (K643).
            if menu.mnemonics.is_some() {
                menu.mnemonics = Some(titles);
            }
            menu.context = true;
            menu.popover = Some(GlobalState::register_deferred_popover(cx));
            menu.highlighted = menu
                .highlighted
                .or_else(|| menu.current_at_opening(false, cx));
            menu
        });
        menu.read(cx).focus.clone().focus(window, cx);
        menu
    }

    fn with(
        built: MenuBuilder,
        focus: FocusHandle,
        restore: Option<FocusHandle>,
        parent: Option<WeakEntity<Menu>>,
        depth: usize,
    ) -> Self {
        let chosen = |ix: &usize| built.rows.get(*ix).and_then(Row::chosen).is_some();
        Self {
            highlighted: built.over.filter(chosen),
            over: built.over.map(|ix| OverRow {
                ix,
                laid: Laid::default(),
                below: Cell::default(),
                down: Cell::default(),
            }),
            most: built.most,
            rows: built.rows,
            pressed: None,
            pointed: None,
            keyed: false,
            let_up: None,
            armed: None,
            unlit: false,
            title_held: None,
            title_focus: None,
            submenu: None,
            focus,
            restore,
            parent,
            depth,
            rows_at: Rc::default(),
            panel_at: Rc::default(),
            under: None,
            hover_task: None,
            sloppy_task: None,
            scroll: ScrollHandle::new(),
            scrollers: None,
            scroller_task: None,
            turned: 0.0,
            label: None,
            parts: None,
            spared: None,
            inline: false,
            pressed_open: false,
            popover: None,
            fade: Fade::default(),
            unrolling: Unrolling::default(),
            above: Rc::default(),
            closed: false,
            linger: Linger::default(),
            gone: false,
            leaving: Leaving::default(),
            mnemonics: built.mnemonics.then(|| Rc::from([])),
            context: false,
        }
    }

    /// Makes the menu a context menu opened at a press, as a text field's
    /// (`Menu::pressed_open`).
    pub(super) fn as_context(&mut self) {
        self.pressed_open = true;
    }

    /// A menu of the rows `f` builds that stays where it is laid, among the
    /// application's own elements, as a sample of a menu's rows: it takes
    /// the focus only when a row is pressed, Tab and Escape stay the
    /// window's, a press outside it does not close it, and a row chosen runs
    /// its action and handler with the menu left open. A submenu of it
    /// closes when the pointer leaves both or presses outside them, and
    /// hands the focus back.
    pub fn inline(cx: &mut App, f: impl FnOnce(MenuBuilder) -> MenuBuilder) -> Entity<Self> {
        keys::claim(cx);
        let built = f(MenuBuilder::new());
        cx.new(|cx| {
            let mut menu = Self::with(built, cx.focus_handle(), None, None, 0);
            menu.inline = true;
            menu
        })
    }

    /// Reports, to `observer`, the bounds of the menu's panel, rows and
    /// shortcuts, as menu 0 ([`MenuPart`]).
    pub fn part_bounds(&mut self, observer: MenuPartBounds) {
        self.parts = Some((0, observer));
    }

    /// Names the menu for a screen reader.
    pub fn accessibility_label(&mut self, label: impl Into<SharedString>) {
        self.label = Some(label.into());
    }

    /// The highlighted row, by its index among the rows built: the one the
    /// keys act on, which under WinUI 3's rules (`menu.interaction`
    /// `WinUiMenuFlyout`) the pointer does not move.
    pub fn highlighted(&self) -> Option<usize> {
        self.highlighted
    }

    /// The open submenu.
    pub fn submenu(&self) -> Option<&Entity<Menu>> {
        self.submenu.as_ref().map(|(_, menu, _)| menu)
    }

    /// How far its [`OverRow`] lies below the top of the menu laid out in
    /// `panel`, the rows scrolled, when it opens, the least that brings that
    /// row into view.
    fn covering(&self, panel: Bounds<Pixels>, window: &mut Window) -> Option<f32> {
        let over = self.over.as_ref()?;
        let Some(row) = over.laid.bounds(window) else {
            return over.down.get();
        };
        let f = f32::from;
        let hidden = (f(row.bottom()) - f(panel.bottom()) + over.below.get()).max(0.0);
        let down = f(row.top()) - f(panel.top()) - hidden;
        if over.down.replace(Some(down)).is_none() {
            self.scroll.set_offset(Point::new(px(0.0), px(-hidden)));
        }
        Some(down)
    }

    /// Highlights the first enabled row, as a menu opened by key does.
    pub fn highlight_first(&mut self, cx: &mut Context<Self>) {
        self.highlighted = self.next(None, true);
        self.keyed = true;
        self.unlit = false;
        cx.notify();
    }

    /// The indices of the enabled rows, in order.
    fn enabled(&self) -> Vec<usize> {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.chosen().is_some())
            .map(|(ix, _)| ix)
            .collect()
    }

    /// The next enabled row from `from`, forward or back, wrapping; the
    /// first or the last where `from` is none.
    fn next(&self, from: Option<usize>, forward: bool) -> Option<usize> {
        let enabled = self.enabled();
        let at = from.and_then(|from| enabled.iter().position(|&ix| ix == from));
        let count = enabled.len();
        let next = match (at, forward) {
            (None, true) => Some(0),
            (None, false) => count.checked_sub(1),
            (Some(at), true) => at.saturating_add(1).checked_rem(count),
            (Some(at), false) => at
                .saturating_add(count.saturating_sub(1))
                .checked_rem(count),
        };
        next.and_then(|at| enabled.get(at).copied())
    }

    /// The row highlighted as the menu opens, `by_key` where a key opened
    /// it: GNOME's first, however it opened (gnome-rows.md GN-27), a
    /// submenu's by a key alone, as it is not measured; none in macOS's
    /// (macos-rows.md F2I-11.1, MENUS-4.7); WinUI 3's first at every opening
    /// (windows.md E53), which shows by a key alone ([`Menu::lit`]); else
    /// the first by a key alone.
    fn current_at_opening(&self, by_key: bool, cx: &App) -> Option<usize> {
        let first = match Toolkit::installed(cx, Toolkit::menu) {
            Some(Toolkit::WinUi) => true,
            Some(Toolkit::Gtk) => by_key || self.depth == 0,
            Some(Toolkit::AppKit) => false,
            Some(Toolkit::Qt) | None => by_key,
        };
        first.then(|| self.next(None, true)).flatten()
    }

    /// Whether row `ix` is drawn lit: the highlighted one, but where the
    /// pointer left GNOME's ([`Menu::unlit`]), and under WinUI
    /// 3's rules where `winui` the one under the pointer, the one whose
    /// submenu is open (windows-rows.md W-76), and the highlighted one once
    /// the keyboard showed it, so that two may be (windows.md E53, E54).
    fn lit(&self, ix: usize, winui: bool) -> bool {
        let highlighted = self.highlighted == Some(ix) && !self.unlit;
        if !winui {
            return highlighted;
        }
        self.pointed == Some(ix)
            || (highlighted && self.keyed)
            || self.submenu.as_ref().is_some_and(|(at, ..)| *at == ix)
    }

    /// The enabled row after the highlighted one, or before it, which at an
    /// end is none (macos-rows.md F2I-11.1, MENUS-4.7: Down stops at the
    /// last item); the first or the last where none is highlighted.
    fn beside(&self, forward: bool) -> Option<usize> {
        let Some(from) = self.highlighted else {
            return self.next(None, forward);
        };
        let mut enabled = self.enabled().into_iter();
        if forward {
            enabled.find(|&ix| ix > from)
        } else {
            enabled.rfind(|&ix| ix < from)
        }
    }

    /// The first enabled row whose label begins with `letter`, lower-cased.
    fn beginning_with(&self, letter: &str) -> Option<usize> {
        self.enabled().into_iter().find(|&ix| {
            self.rows
                .get(ix)
                .and_then(Row::item)
                .is_some_and(|item| self.shown(&item.label).to_lowercase().starts_with(letter))
        })
    }

    /// The menu at the root of this one's chain, where this one is a
    /// submenu.
    fn root(&self, cx: &App) -> Option<Entity<Self>> {
        let mut at = self.parent.as_ref().and_then(WeakEntity::upgrade)?;
        while let Some(parent) = at.read(cx).parent.as_ref().and_then(WeakEntity::upgrade) {
            at = parent;
        }
        Some(at)
    }

    /// [`Self::dismiss`] as an item runs: by a click the menu still stands
    /// `timings.menu_linger_ms`, hearing nothing, before it goes, and its
    /// submenu goes at once.
    fn dismiss_by(&mut self, key: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !key && !self.closed {
            self.linger = Linger::stated(cx);
        }
        self.dismiss(window, cx);
    }

    /// Closes the whole chain, hands the focus back and tells the opener.
    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.closed {
            return;
        }
        self.leave(cx);
        if let Some(focus) = &self.restore {
            focus.focus(window, cx);
        }
        cx.emit(DismissEvent);
    }

    /// Closes the menu and those under it, with no focus handed back: it is
    /// no open popup any more and takes no input, and vanishes as it was
    /// drawn last, over `menu.exit_transition`, wherever it is still drawn.
    pub(super) fn leave(&mut self, cx: &mut Context<Self>) {
        if self.closed {
            return;
        }
        self.closed = true;
        self.hover_task = None;
        self.sloppy_task = None;
        self.popover = None;
        self.let_submenu_go(cx);
        cx.notify();
    }

    /// Closes the open submenu where it stands; whether one was open.
    fn let_submenu_go(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((row, menu, _)) = self.submenu.take() else {
            return false;
        };
        self.leaving.add(menu.clone(), row, cx);
        // After this update: the submenu may be the one that closes its
        // menu.
        cx.defer(move |cx| menu.update(cx, |menu, cx| menu.leave(cx)));
        true
    }

    /// Escape: an open submenu closes alone, whether it or its menu has the
    /// focus, and its menu takes the keys again; else a top-level menu
    /// closes. A menu laid in place hears the key only while its submenu is
    /// open.
    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.submenu.is_some() {
            self.close_submenu(window, cx);
            return;
        }
        match self.parent.as_ref().and_then(WeakEntity::upgrade) {
            Some(parent) => parent.update(cx, |parent, cx| parent.close_submenu(window, cx)),
            None => {
                cx.emit(MenuEvent::Escaped);
                self.dismiss(window, cx);
            }
        }
    }

    /// Escape where the theme states no `menu.interaction`: the menu closes
    /// with every menu it opened from, as gpui-component's `PopupMenu`
    /// (`popup_menu.rs`, `dismiss`); a menu laid in place stays, its
    /// submenu closing.
    fn kit_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.parent.as_ref().and_then(WeakEntity::upgrade) {
            Some(parent) => parent.update(cx, |parent, cx| {
                if parent.inline {
                    parent.close_submenu(window, cx);
                } else {
                    parent.kit_escape(window, cx);
                }
            }),
            None => {
                cx.emit(MenuEvent::Escaped);
                self.dismiss(window, cx);
            }
        }
    }

    /// Closes the open submenu and takes the keys back; a menu laid in place
    /// hands them back to the element that had them before the submenu.
    fn close_submenu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sloppy_task = None;
        if self.let_submenu_go(cx) {
            let before = if self.inline {
                self.popover = None;
                self.restore.take()
            } else {
                None
            };
            before
                .unwrap_or_else(|| self.focus.clone())
                .focus(window, cx);
            cx.notify();
        }
    }

    /// Opens the submenu of row `ix`, if it is an enabled one, its first
    /// row highlighted where `by_key`, but in macOS's menu
    /// ([`Menu::current_at_opening`]).
    fn open_submenu(
        &mut self,
        ix: usize,
        by_key: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((at, menu, _)) = &self.submenu
            && *at == ix
        {
            let menu = menu.clone();
            menu.update(cx, |menu, cx| {
                if by_key {
                    menu.highlighted = menu.current_at_opening(true, cx);
                    menu.keyed = true;
                    menu.unlit = false;
                    cx.notify();
                }
                menu.focus.focus(window, cx);
            });
            return;
        }
        let (built, label) = match self.rows.get(ix) {
            Some(Row::Submenu(item, build)) if !item.disabled => {
                (build(MenuBuilder::new()), item.label.clone())
            }
            _ => {
                self.close_submenu(window, cx);
                return;
            }
        };
        if self.inline && self.submenu.is_none() {
            self.restore = window.focused(cx);
            self.popover = Some(GlobalState::register_deferred_popover(cx));
        }
        let parent = cx.entity().downgrade();
        let depth = self.depth.saturating_add(1);
        let restore = self.restore.clone();
        let mnemonics = self.mnemonics.clone();
        let context = self.context;
        let label = self.shown(&label);
        let menu = cx.new(|cx| {
            let mut menu = Self::with(built, cx.focus_handle(), restore, Some(parent), depth);
            if mnemonics.is_some() {
                menu.mnemonics = mnemonics;
            }
            menu.context = context;
            menu.label = Some(label);
            menu.keyed = by_key;
            if let Some(row) = menu.current_at_opening(by_key, cx) {
                menu.highlighted = Some(row);
            }
            menu
        });
        menu.read(cx).focus.clone().focus(window, cx);
        let subscription =
            cx.subscribe_in(&menu, window, |this, _, _: &DismissEvent, window, cx| {
                this.dismiss(window, cx);
            });
        self.let_submenu_go(cx);
        self.submenu = Some((ix, menu, subscription));
        self.sloppy_task = None;
        cx.notify();
    }

    /// Chooses row `ix`: opens its submenu, the first row highlighted where
    /// `by_key`, or closes the chain and runs its action and handler from
    /// the focus handed back. In a menu of GNOME's bar the title has the focus
    /// before the handler runs (gnome-rows.md GN-89.24), which may give it to
    /// another, the element that had it before too.
    fn choose(&mut self, ix: usize, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let item = match self.rows.get(ix) {
            Some(Row::Submenu(..)) => {
                self.open_submenu(ix, by_key, window, cx);
                return;
            }
            Some(Row::Item(item)) if !item.disabled => item.clone(),
            _ => return,
        };
        let title = match self.root(cx) {
            None if self.inline => {
                self.close_submenu(window, cx);
                None
            }
            None => {
                self.dismiss_by(by_key, window, cx);
                self.title_focus.clone()
            }
            Some(root) => root.update(cx, |root, cx| {
                if root.inline {
                    root.close_submenu(window, cx);
                } else {
                    root.dismiss_by(by_key, window, cx);
                }
                root.title_focus.clone()
            }),
        };
        // gpui sends it, later, to what has the focus now.
        if let Some(action) = item.action {
            window.dispatch_action(action, cx);
        }
        if let Some(title) = title {
            title.focus(window, cx);
        }
        if let Some(on_click) = item.on_click {
            on_click(window, cx);
        }
    }

    /// Scrolls the rows the least that brings the highlighted row into
    /// view, by where it was last painted, as `QMenu` scrolls to the row a
    /// key moves to.
    fn reveal(&self) {
        let Some(row) = self
            .highlighted
            .and_then(|ix| self.rows_at.borrow().get(ix).copied().flatten())
        else {
            return;
        };
        let view = self.scroll.bounds();
        let offset = self.scroll.offset();
        let (top, bottom) = (f32::from(row.top()), f32::from(row.bottom()));
        // Under scrollers, a row ends and starts where a scroller's step
        // leaves it, the scroller's height from the menu's outer edge, or
        // at the view's ends where the scroll reaches them (kde-more.md
        // K1005: Down past the last row shown, 24 the first time at 1).
        let (view_top, view_bottom) = match self.scrollers {
            Some(laid) => (
                f32::from(view.top()) + laid.reach(true),
                f32::from(view.bottom()) - laid.reach(false),
            ),
            None => (f32::from(view.top()), f32::from(view.bottom())),
        };
        let by = if top < view_top {
            view_top - top
        } else if bottom > view_bottom {
            view_bottom - bottom
        } else {
            return;
        };
        let lowest = (-f32::from(self.scroll.max_offset().y)).min(0.);
        let y = (f32::from(offset.y) + by).clamp(lowest, 0.);
        self.scroll.set_offset(Point::new(offset.x, px(y)));
    }

    /// Highlights `row` for a key, in view.
    fn highlight(&mut self, row: Option<usize>, cx: &mut Context<Self>) {
        self.highlighted = row;
        self.keyed = true;
        self.unlit = false;
        self.reveal();
        cx.notify();
    }

    /// Home, End, Page Up or Page Down, `key`, in GNOME's menu: a long one
    /// scrolls to its start or its end, or by the part of the height in view
    /// that `menu.page_scroll` states, the current row staying
    /// (gnome-rows.md GN-89.15). Where the theme states none the page keys
    /// do nothing, as in gpui-component's menu, which has neither
    /// (`menu/popup_menu.rs`).
    fn scrolled_by(&self, key: &str, cx: &mut Context<Self>) {
        let offset = self.scroll.offset();
        let lowest = (-f32::from(self.scroll.max_offset().y)).min(0.0);
        let page = ThemeSource::of(cx)
            .and_then(|ThemeSource::Next(r)| r.menu.page_scroll)
            .filter(|share| share.is_finite())
            .map(|share| f32::from(self.scroll.bounds().size.height) * share);
        let y = match (key, page) {
            ("home", _) => 0.0,
            ("end", _) => lowest,
            ("pageup", Some(page)) => f32::from(offset.y) + page,
            ("pagedown", Some(page)) => f32::from(offset.y) - page,
            _ => return,
        };
        let y = y.clamp(lowest, 0.0);
        self.scroll.set_offset(Point::new(offset.x, px(y)));
        cx.notify();
    }

    /// Page Up or Page Down: the highlight moves to the farthest row that
    /// fits in view with the one it leaves, in a menu that does not scroll
    /// the first or the last enabled row (probe Q15, K574); with none
    /// highlighted nothing happens, as in `QMenu` (kde-more.md K1092). In a
    /// menu that scrolls by its scrollers, as
    /// [`page_by_scrollers`](Self::page_by_scrollers) says.
    fn page(&mut self, forward: bool, cx: &mut Context<Self>) {
        let view = f32::from(self.scroll.bounds().size.height);
        let Some(from) = self.highlighted else {
            return;
        };
        if let Some(laid) = self.scrollers {
            self.page_by_scrollers(forward, laid, cx);
            return;
        }
        let span = |ix: usize| {
            let row = self.rows_at.borrow().get(ix).copied().flatten()?;
            Some((f32::from(row.top()), f32::from(row.bottom())))
        };
        let Some((top, bottom)) = span(from) else {
            return;
        };
        let mut fits = self.enabled().into_iter().filter(|&ix| {
            span(ix).is_some_and(|(to_top, to_bottom)| {
                if forward {
                    ix >= from && to_bottom - top <= view
                } else {
                    ix <= from && bottom - to_top <= view
                }
            })
        });
        let to = if forward {
            fits.next_back()
        } else {
            fits.next()
        };
        if to.is_some() {
            self.highlight(to, cx);
        }
    }

    /// Page Down in a menu that scrolls by its scrollers (`QMenu`;
    /// kde-more.md K1090): the row under the first pixel row of the bottom
    /// scroller, the scroller's height from the menu's outer bottom edge,
    /// becomes the highlighted one, whichever row was, and the rows scroll
    /// until its top lies the scroller's height under the menu's outer top
    /// edge, just under the top scroller, or on that edge where the rows
    /// were not scrolled yet; clamped at their end. Page Up mirrors it
    /// (K1091): the row under the last pixel row of the top scroller, its
    /// bottom brought to the scroller's height over the outer bottom edge,
    /// or to that edge where the rows were at their end; clamped at their
    /// start. A row under that pixel row that is disabled or no row
    /// (a separator, a section) highlights nothing (not measured).
    fn page_by_scrollers(&mut self, forward: bool, laid: scrollers::Laid, cx: &mut Context<Self>) {
        let view = self.scroll.bounds();
        let offset = self.scroll.offset();
        let end = f32::from(self.scroll.max_offset().y).max(0.0);
        let scrolled = -f32::from(offset.y);
        let height = f32::from(view.size.height);
        let [above, below] = laid.margins;
        // The middle of the pixel row, from the view's top.
        let line = if forward {
            height - laid.reach(false) + 0.5
        } else {
            laid.reach(true) - 0.5
        };
        let span = |ix: usize| {
            let row = self.rows_at.borrow().get(ix).copied().flatten()?;
            let from = f32::from(view.top());
            Some((f32::from(row.top()) - from, f32::from(row.bottom()) - from))
        };
        let Some((to, (top, bottom))) = self.enabled().into_iter().find_map(|ix| {
            span(ix)
                .filter(|&(top, bottom)| top <= line && line < bottom)
                .map(|span| (ix, span))
        }) else {
            return;
        };
        let by = if forward {
            let at = if scrollers::shown(scrolled, end, true) {
                laid.reach(true)
            } else {
                -above
            };
            at - top
        } else {
            let at = if scrollers::shown(scrolled, end, false) {
                height - laid.reach(false)
            } else {
                height + below
            };
            at - bottom
        };
        let y = (f32::from(offset.y) + by).clamp(-end, 0.0);
        self.scroll.set_offset(Point::new(offset.x, px(y)));
        self.highlighted = Some(to);
        cx.notify();
    }

    /// A key pressed in the menu. A popup keeps those of [`keys::LIST`] it
    /// has no use for too; a menu laid in place leaves Tab and Escape. Its
    /// mnemonics were asked already, the menu offering itself to the
    /// window's interceptor as it is drawn (`mnemonic::offer_menu`).
    fn key_pressed(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let toolkit = Toolkit::installed(cx, Toolkit::menu);
        if let Some(toolkit) = toolkit.filter(|toolkit| *toolkit != Toolkit::Qt) {
            self.key_of(toolkit, event, window, cx);
            return;
        }
        let held = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let back = gpui::Modifiers::shift();
        if held.modified() && !(key == "tab" && held == back) {
            return;
        }
        let rtl = LayoutDirection::global(cx).is_rtl();
        match key {
            "enter" => match self.highlighted {
                Some(ix) => self.choose(ix, true, window, cx),
                None => self.highlight(self.next(None, true), cx),
            },
            "up" => self.highlight(self.next(self.highlighted, false), cx),
            "down" => self.highlight(self.next(self.highlighted, true), cx),
            "left" => self.sideways(rtl, window, cx),
            "right" => self.sideways(!rtl, window, cx),
            "home" => self.highlight(self.next(None, true), cx),
            "end" => self.highlight(self.next(None, false), cx),
            "pageup" => self.page(false, cx),
            "pagedown" => self.page(true, cx),
            "escape" if self.submenu.is_some() => self.escape(window, cx),
            _ if self.inline => return,
            "tab" => self.highlight(self.next(self.highlighted, held != back), cx),
            "escape" => self.escape(window, cx),
            _ if keys::stays(key, window) => {}
            _ => return,
        }
        cx.stop_propagation();
    }

    /// A key pressed in the menu of `toolkit`, another than Qt's. Measured:
    ///
    /// * GNOME's `GtkPopoverMenu` (gnome-rows.md GN-89.15 to GN-89.18): Up
    ///   and Down, with Control too (Up with it, Down's mirror, was not
    ///   read), go to the item before and after, round the ends, and so do
    ///   Shift+Tab and Tab; Home, End and the page keys leave the item and
    ///   scroll a long menu; Enter and Space run the item, or open its
    ///   submenu, at the press; Right opens a submenu and Left closes it,
    ///   right to left too, else they ask the bar for its neighbour; a
    ///   letter no item marks does nothing ([`Menu::mnemonic`]); Escape
    ///   closes every level, the focus back where it was.
    /// * macOS's `NSMenu` (macos-rows.md F2I-11.1 to F2I-11.4, MENUS-4.7):
    ///   Down goes to the first item where none is highlighted, else to the
    ///   next one that is enabled, and stops at the last; a letter goes to
    ///   the first item that begins with it; Right opens a submenu, its item
    ///   staying highlighted and none in the submenu; Left closes it; Escape
    ///   closes the menu.
    ///
    /// * WinUI 3's `MenuFlyout` (windows.md E50 to E52, E55): Up and Down go
    ///   to the item before and after, round the ends; Home, End, Tab and
    ///   letters do nothing; Enter and Space open a submenu at the press, and
    ///   show another item pressed until their release runs it
    ///   ([`Menu::key_released`]); Right opens a submenu, Left and Escape
    ///   close one level, right to left too; else Left and Right ask the bar
    ///   for its neighbour.
    ///
    /// What no row says of macOS's Enter, and of Escape in its submenus, is
    /// as gpui-component's `PopupMenu` (`menu/popup_menu.rs`): Enter runs
    /// the highlighted item, or does nothing with none; Escape closes every
    /// menu. macOS's Home and End, and its Up, were not
    /// measured: Up is Down's mirror, the two do nothing. An open menu owns
    /// the keyboard (gnome-rows.md GN-27, GN-84.8): every other key does
    /// nothing, in it or behind it, an application's shortcut alone, the
    /// secondary modifier with a character, going on.
    fn key_of(
        &mut self,
        toolkit: Toolkit,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if toolkit == Toolkit::AppKit
            && !self.inline
            && let Some(letter) = letter_of(event)
        {
            let row = self.beginning_with(&letter);
            if row.is_some() {
                self.highlight(row, cx);
            }
            cx.stop_propagation();
            return;
        }
        let gtk = toolkit == Toolkit::Gtk;
        if gtk && let Some(forward) = gtk_step(&event.keystroke, self.inline, cx) {
            self.highlight(self.next(self.highlighted, forward), cx);
            cx.stop_propagation();
            return;
        }
        if event.keystroke.modifiers.modified() {
            self.disarm(cx);
            if !self.inline && !keys::is_shortcut(&event.keystroke, cx) {
                cx.stop_propagation();
            }
            return;
        }
        let rtl = LayoutDirection::global(cx).is_rtl();
        let key = event.keystroke.key.as_str();
        let winui = toolkit == Toolkit::WinUi;
        if !(event.is_held && self.armed.as_ref().is_some_and(|armed| armed.key == key)) {
            self.disarm(cx);
        }
        match key {
            "up" | "down" if winui => {
                self.highlight(self.next(self.highlighted, key == "down"), cx);
            }
            "enter" | "space" if winui => {
                if let Some(ix) = self.highlighted.filter(|_| !event.is_held) {
                    if matches!(self.rows.get(ix), Some(Row::Submenu(..))) {
                        self.choose(ix, true, window, cx);
                    } else {
                        // A key bound to an application's action, which the
                        // menu's own listener does not hear, drops it too.
                        let others = cx.observe_keystrokes(|this, event, _, cx| {
                            let key = &event.keystroke.key;
                            if this.armed.as_ref().is_some_and(|armed| armed.key != *key) {
                                this.disarm(cx);
                            }
                        });
                        self.armed = Some(Armed {
                            key: key.to_owned(),
                            row: ix,
                            _others: others,
                        });
                        self.keyed = true;
                        cx.notify();
                    }
                }
            }
            "left" if winui && self.parent.is_some() => self.sideways(false, window, cx),
            // E55: on a submenu's item the bar hears neither key.
            "left" if winui && self.on_a_submenu() => {}
            "right" if winui && self.on_a_submenu() => self.sideways(true, window, cx),
            "left" | "right" if winui => self.neighbour((key == "right") != rtl, cx),
            "home" | "end" if winui => {}
            "escape" if winui && !self.inline => self.escape(window, cx),
            "enter" | "space" if gtk => {
                if let Some(ix) = self.highlighted.filter(|_| !event.is_held) {
                    self.choose(ix, true, window, cx);
                }
            }
            "left" | "right" if gtk => self.sideways(key == "right", window, cx),
            "home" | "end" | "pageup" | "pagedown" if gtk => self.scrolled_by(key, cx),
            "up" | "down" => {
                let row = self.beside(key == "down");
                if row.is_some() {
                    self.highlight(row, cx);
                }
            }
            "enter" => {
                if let Some(ix) = self.highlighted {
                    self.choose(ix, true, window, cx);
                }
            }
            "left" => self.sideways(rtl, window, cx),
            "right" => self.sideways(!rtl, window, cx),
            "home" | "end" => {}
            "escape" if self.inline && self.submenu.is_some() => self.close_submenu(window, cx),
            _ if self.inline => return,
            "escape" => self.kit_escape(window, cx),
            _ => {}
        }
        cx.stop_propagation();
    }

    /// The key that showed a row pressed is over, unheard at its release.
    fn disarm(&mut self, cx: &mut Context<Self>) {
        if self.armed.take().is_some() {
            cx.notify();
        }
    }

    /// A key let go in WinUI 3's menu: the one that showed a row pressed
    /// runs it (windows.md E51).
    fn key_released(&mut self, event: &KeyUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        let released = |armed: &mut Armed| armed.key == event.keystroke.key;
        if let Some(armed) = self.armed.take_if(released) {
            self.choose(armed.row, true, window, cx);
            cx.stop_propagation();
        }
    }

    /// Whether the highlighted row opens a submenu.
    fn on_a_submenu(&self) -> bool {
        self.highlighted
            .is_some_and(|ix| matches!(self.rows.get(ix), Some(Row::Submenu(..))))
    }

    /// Asks the bar this menu, or the one it is a submenu of, opened from
    /// for the menu after it, or before it.
    fn neighbour(&mut self, forward: bool, cx: &mut Context<Self>) {
        match self.root(cx) {
            Some(root) => root.update(cx, |_, cx| cx.emit(MenuEvent::Neighbour(forward))),
            None => cx.emit(MenuEvent::Neighbour(forward)),
        }
    }

    /// `label` as the menu shows it: its mnemonics' marks stripped where it
    /// reads them ([`MenuBuilder::mnemonics`]), else as written.
    fn shown(&self, label: &SharedString) -> SharedString {
        super::mnemonic::shown(label, self.mnemonics.is_some())
    }

    /// Does what `keystroke` does to the open menu as a mnemonic
    /// ([`mnemonic_in_open_menu`], a context menu's and its submenus'
    /// [`mnemonic_in_context_menu`]), where the menu reads mnemonics and the
    /// theme states a mode; whether it took the key. A key core passes on is
    /// used up, as it reaches no shortcut in Qt (K694); a case core leaves
    /// unmeasured and a key that is no mnemonic go on as before. Only
    /// where the menu is open and itself has the focus: a key its open submenu left
    /// bubbles here (gpui keeps a deferred element's dispatch parent), and
    /// the parent's letters do nothing in a submenu (K642).
    ///
    /// In GNOME's menu the marked letter runs its item, or opens its
    /// submenu, with Alt it does nothing, and no title's letter counts
    /// (gnome-rows.md GN-89.16, GN-89.22); every other key is the menu's own
    /// ([`Menu::key_of`]). A letter two items share, not measured there, is
    /// as in Qt's.
    pub(super) fn mnemonic(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.closed || !self.focus.is_focused(window) {
            return false;
        }
        let Some(titles) = self.mnemonics.clone() else {
            return false;
        };
        let Some(key) = mnemonic_key(keystroke).filter(|_| mnemonic_keys_on(cx)) else {
            return false;
        };
        let gtk = gtk(cx);
        if gtk && keystroke.modifiers.alt {
            return false;
        }
        let entries: Vec<(usize, MnemonicItem)> = self
            .rows
            .iter()
            .enumerate()
            .filter_map(|(ix, row)| {
                let item = row.item()?;
                let opens = match row {
                    Row::Submenu(_, build) => !build(MenuBuilder::new()).is_empty(),
                    _ => false,
                };
                let mark = qt_mnemonic(&item.label).map(|(mark, _)| mark);
                Some((ix, MnemonicItem::new(mark, !item.disabled, opens)))
            })
            .collect();
        let items: Vec<MnemonicItem> = entries.iter().map(|(_, item)| *item).collect();
        let active = self
            .highlighted
            .and_then(|at| entries.iter().position(|(ix, _)| *ix == at));
        let row = |at: usize| entries.get(at).map(|(ix, _)| *ix);
        let action = if gtk {
            mnemonic_in_open_menu(&items, &[], active, key)
        } else if self.context {
            mnemonic_in_context_menu(&items, &titles, active, key)
        } else {
            mnemonic_in_open_menu(&items, &titles, active, key)
        };
        match action {
            Some(MnemonicAction::Nothing | MnemonicAction::PassOn) if gtk => return false,
            Some(MnemonicAction::Nothing) => {}
            // Qt sends the key on as a plain press to the menu, the bar and
            // the window, no shortcut firing and nothing opening or closing
            // (K694); gpui hands a key to the bindings and the elements'
            // listeners on one route, so it is used up here: no binding and
            // no focused field gets it (K580, K605, K682). A menu laid in
            // place is no popup and passes it on to the window.
            Some(MnemonicAction::PassOn) if self.inline => return false,
            Some(MnemonicAction::PassOn) => {}
            // An entry whose submenu holds no rows is triggered as core
            // says: it opens nothing and every menu closes.
            Some(MnemonicAction::Trigger(at)) => match row(at) {
                Some(ix) if matches!(self.rows.get(ix), Some(Row::Submenu(..))) => {
                    self.dismiss(window, cx);
                }
                Some(ix) => self.choose(ix, true, window, cx),
                None => {}
            },
            Some(MnemonicAction::OpenSubmenu(at)) => {
                if let Some(ix) = row(at) {
                    self.highlight(Some(ix), cx);
                    self.open_submenu(ix, true, window, cx);
                }
            }
            Some(MnemonicAction::Activate(at)) => {
                if let Some(ix) = row(at) {
                    self.close_submenu(window, cx);
                    self.highlight(Some(ix), cx);
                }
            }
            _ => return false,
        }
        true
    }

    /// Left or Right: `opens` a submenu, or the bar's next menu where the
    /// row has none, at any depth (kde-more.md K629, K576: the key goes on
    /// to the bar); else closes a submenu, or asks for the
    /// bar's menu before.
    fn sideways(&mut self, opens: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !opens {
            match self.parent.as_ref().and_then(WeakEntity::upgrade) {
                Some(parent) => parent.update(cx, |parent, cx| parent.close_submenu(window, cx)),
                None => cx.emit(MenuEvent::Neighbour(false)),
            }
            return;
        }
        match self.highlighted {
            Some(ix) if matches!(self.rows.get(ix), Some(Row::Submenu(..))) => {
                self.open_submenu(ix, true, window, cx);
            }
            _ => self.neighbour(true, cx),
        }
    }

    /// The row laid at `at`, where it is in view.
    fn row_at(&self, at: Point<Pixels>) -> Option<usize> {
        if !self.scroll.bounds().contains(&at) || self.on_a_scroller(at) {
            return None;
        }
        self.rows_at
            .borrow()
            .iter()
            .position(|row| row.is_some_and(|row| row.contains(&at)))
    }

    /// The pointer moved over the panel: it highlights the enabled row under
    /// it, or none.
    fn pointer_moved(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let at = self.row_at(event.position);
        let row = at.filter(|ix| self.rows.get(*ix).and_then(Row::chosen).is_some());
        if self.under == Some(at) && self.pointers(cx) == row {
            return;
        }
        self.under = Some(at);
        // Leaving WinUI 3's pressed item drops its press (windows.md E54).
        if winui(cx) && self.pressed.is_some() && self.pressed != row {
            self.pressed = None;
        }
        self.hovered(row, window, cx);
    }

    /// The pointer came onto the panel, or left it for a submenu, for the
    /// menu this one is a submenu of, or for neither.
    fn pointer_crossed(&mut self, inside: &bool, window: &mut Window, cx: &mut Context<Self>) {
        // GPUI Fast tells a panel no longer drawn that the pointer left it.
        if self.closed {
            return;
        }
        if *inside {
            if let Some(parent) = self.parent.as_ref().and_then(WeakEntity::upgrade) {
                parent.update(cx, |parent, cx| parent.child_entered(cx));
            }
            return;
        }
        self.under = None;
        self.hover_task = None;
        let winui = winui(cx);
        if winui {
            self.pressed = None;
            self.pointed = None;
            cx.notify();
        }
        // GNOME's keeps its current row, unlit, and its submenu open
        // (gnome-rows.md GN-89.19, GN-89.21).
        let gtk = gtk(cx);
        if self.submenu.is_none() {
            if gtk {
                self.unlit = true;
                cx.notify();
            } else if !winui && self.highlighted.take().is_some() {
                cx.notify();
            }
        } else if !self.holds_pointer(cx) && (!gtk || self.inline) {
            self.close_submenu_soon(true, window, cx);
        }
        if let Some(root) = self.root(cx).filter(|root| root.read(cx).inline) {
            // After this update: the root reads the menus under it, this one
            // among them.
            window.defer(cx, move |window, cx| {
                root.update(cx, |root, cx| {
                    if !root.holds_pointer(cx) {
                        root.close_submenu_soon(true, window, cx);
                    }
                });
            });
        }
    }

    /// Whether the pointer is on this menu or a menu under it.
    fn holds_pointer(&self, cx: &App) -> bool {
        self.under.is_some()
            || self
                .submenu
                .as_ref()
                .is_some_and(|(_, menu, _)| menu.read(cx).holds_pointer(cx))
    }

    /// Closes the open submenu after `timings.menu_hover_close_ms`, unless
    /// the pointer is in it by then or back on its row. Where the theme
    /// states no such time, as gpui-component's `PopupMenu` does
    /// (`render_item`'s hover): the pointer on another row closes it at
    /// once, and the pointer leaving the menus (`left`) leaves it open.
    fn close_submenu_soon(&mut self, left: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.submenu.is_none() || self.sloppy_task.is_some() {
            return;
        }
        let Some(stays) = Skin::of(cx).look().and_then(|look| look.hover_close) else {
            if !left {
                self.settle_hover(window, cx);
            }
            return;
        };
        self.sloppy_task = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(stays).await;
            this.update_in(cx, |this, window, cx| {
                this.sloppy_task = None;
                if this.under.is_none() {
                    if gtk(cx) {
                        this.unlit = true;
                    } else if !winui(cx) {
                        this.highlighted = None;
                    }
                }
                this.settle_hover(window, cx);
            })
            .ok();
        }));
    }

    /// The pointer came onto the enabled row `row`, or onto none. With a
    /// submenu open, a row without one takes the highlight and the submenu
    /// stays open for `menu_hover_close_ms`, so the pointer can cross others
    /// on its way into it; once there, the submenu's row is highlighted
    /// again (Qt's sloppy submenus, which Breeze turns on: kde-more.md
    /// K225). WinUI 3's pointer only lights the row, the keys and the row
    /// they act on staying where they were (windows.md E54); on none of
    /// GNOME's rows the current one stays so, unlit (gnome-rows.md
    /// GN-89.19).
    fn hovered(&mut self, row: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        if winui(cx) {
            self.pointed = row;
        } else {
            self.unlit = row.is_none() && gtk(cx);
            if !self.unlit {
                self.highlighted = row;
            }
            if row.is_some() && !self.inline && !self.focus.is_focused(window) {
                self.focus.focus(window, cx);
            }
        }
        let open_at = self.submenu.as_ref().map(|(at, ..)| *at);
        let wants = row
            .and_then(|ix| self.rows.get(ix))
            .is_some_and(|row| matches!(row, Row::Submenu(..)))
            && opens_by_pointer(cx);
        if row.is_some() && open_at == row {
            self.hover_task = None;
            self.sloppy_task = None;
            cx.notify();
            return;
        }
        if !wants {
            self.hover_task = None;
            self.close_submenu_soon(false, window, cx);
            cx.notify();
            return;
        }
        match Skin::of(cx).look().and_then(|look| look.hover_open) {
            Some(delay) if !delay.is_zero() => {
                self.hover_task = Some(cx.spawn_in(window, async move |this, cx| {
                    cx.background_executor().timer(delay).await;
                    this.update_in(cx, |this, window, cx| this.settle_hover(window, cx))
                        .ok();
                }));
            }
            _ => self.settle_hover(window, cx),
        }
        cx.notify();
    }

    /// A button came up, on the menu or off it: no row stays pressed. The
    /// row under the pointer runs from its own handler where it is the
    /// highlighted one, wherever the press was (not measured).
    fn released(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        // The row's own handler hears the release after this one.
        self.let_up = self.pressed.take();
        if self.let_up.is_some() {
            cx.notify();
        }
    }

    /// Whether the button now let go was pressed on a title of the bar this
    /// menu, or the one it is a submenu of, opened from
    /// ([`Menu::title_held`]).
    fn pressed_from_title(&self, cx: &App) -> bool {
        let held = match self.root(cx) {
            Some(root) => root.read(cx).title_held.clone(),
            None => self.title_held.clone(),
        };
        held.is_some_and(|held| held.get())
    }

    /// The row the pointer lights: the highlighted one, none where it left
    /// GNOME's ([`Menu::unlit`]), under WinUI 3's rules its own.
    fn pointers(&self, cx: &App) -> Option<usize> {
        if winui(cx) {
            self.pointed
        } else {
            self.highlighted.filter(|_| !self.unlit)
        }
    }

    /// The pointer came into this menu's open submenu, or a menu under it:
    /// what was waiting to close it or open another is dropped, and its row
    /// is highlighted again, up the whole chain (kde-more.md K225: the
    /// pointer entering the submenu stops the timer; the chain above not
    /// measured).
    fn child_entered(&mut self, cx: &mut Context<Self>) {
        self.hover_task = None;
        self.sloppy_task = None;
        if let Some((at, ..)) = self.submenu.as_ref().filter(|_| !winui(cx)) {
            self.highlighted = Some(*at);
            self.unlit = false;
        }
        if let Some(parent) = self.parent.as_ref().and_then(WeakEntity::upgrade) {
            parent.update(cx, |parent, cx| parent.child_entered(cx));
        }
        cx.notify();
    }

    /// Opens the submenu of the highlighted row, or closes the open one
    /// where the highlighted row has none.
    fn settle_hover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hover_task = None;
        match self.pointers(cx) {
            Some(ix)
                if matches!(self.rows.get(ix), Some(Row::Submenu(..))) && opens_by_pointer(cx) =>
            {
                self.open_submenu(ix, false, window, cx);
            }
            _ => {
                self.close_submenu(window, cx);
                cx.notify();
            }
        }
    }

    /// Whether `at` lies in this menu's panel or one of its submenus'.
    fn contains(&self, at: Point<Pixels>, cx: &App) -> bool {
        self.panel_at.borrow().is_some_and(|b| b.contains(&at))
            || self
                .submenu
                .as_ref()
                .is_some_and(|(_, menu, _)| menu.read(cx).contains(at, cx))
    }

    fn on_mouse_down_out(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.parent.is_some() || self.contains(event.position, cx) {
            return;
        }
        let on_the_bars_empty_part = self.spared.as_ref().is_some_and(|(bar, titles)| {
            bar.get().is_some_and(|bar| bar.contains(&event.position))
                && !titles
                    .borrow()
                    .iter()
                    .flatten()
                    .any(|title| title.contains(&event.position))
        });
        if on_the_bars_empty_part && event.button != MouseButton::Left {
            return;
        }
        if self.inline {
            self.close_submenu(window, cx);
        } else {
            self.dismiss(window, cx);
            if self.pressed_open && outside_press_consumed(cx) {
                cx.stop_propagation();
            }
        }
    }

    /// The shortcut of `action`: its key binding where the element that had
    /// the focus is, as gpui-component's `Kbd::format` writes it, without
    /// the key cap (K124).
    fn shortcut(&self, action: &dyn Action, window: &Window) -> Option<SharedString> {
        let focus = self.restore.as_ref().unwrap_or(&self.focus);
        let binding = window.highest_precedence_binding_for_action_in(action, focus)?;
        let chords: Vec<String> = binding
            .keystrokes()
            .iter()
            .map(|key| {
                gpui_component::kbd::Kbd::format(&gpui::Keystroke {
                    modifiers: *key.modifiers(),
                    key: key.key().into(),
                    key_char: None,
                })
            })
            .collect();
        (!chords.is_empty()).then(|| chords.join(", ").into())
    }

    /// The panel's least width (a wider row, an icon above its room, widens
    /// it) by `menu.width_columns`' rule (kde-more.md K897 to K903, K938):
    /// `sides`, the panel's line and padding at either side, plus the widest
    /// item, plus the widest shortcut. An item is `menu.label_inset`, its
    /// label's natural width (Qt's, [`super::bounding::natural_width`], as shown),
    /// then, where it has a shortcut, `menu.shortcut_gap` and the item's
    /// trailing padding, else `menu.trailing_padding_without_shortcuts`, plus
    /// the icon room where any item has an icon and the check room where any
    /// is checkable. The widest shortcut is the greatest whole-pixel advance
    /// ([`whole_advance`]) of the shortcuts as the menu shows them,
    /// gpui-component's `Kbd::format` text (the coordinator's ruling: the
    /// datum sizes what the menu shows), added to every item. `None`, the
    /// toolkit's own width, where `r` states none of it, a term is unstated,
    /// or a label or a shortcut cannot be measured.
    #[cfg(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    ))]
    fn stated_width(
        &self,
        (look, r): (&MenuLook, &ResolvedTheme),
        sides: [f32; 4],
        (icons, checks): (bool, bool),
        rtl: bool,
        window: &Window,
    ) -> Option<f32> {
        let m = &r.menu;
        let [icon_room, check_room] = m.width_columns?;
        let inset = look.label_inset?;
        let gap = m.shortcut_gap?;
        let [_, right, _, left] = look.padding;
        let trailing = if rtl { left } else { right };
        let without = look.trailing_without_shortcuts?;
        let text = m.item_label(WidgetState::NONE);
        let family = std::sync::Arc::<str>::from(look.font.family.as_ref());
        let face = (&family, text.weight, text.style);
        let size = f32::from(look.font.size);
        let scale = window.scale_factor();
        let icon_room = if icons { icon_room } else { 0.0 };
        let rooms = icon_room + if checks { check_room } else { 0.0 };
        let mut widest_item = 0.0_f32;
        let mut widest_shortcut = 0_u32;
        for item in self.rows.iter().filter_map(Row::item) {
            let label =
                super::bounding::natural_width(face, size, &self.shown(&item.label), scale)?;
            let shortcut = item
                .action
                .as_ref()
                .and_then(|action| self.shortcut(action.as_ref(), window));
            let end = match shortcut {
                Some(shortcut) => {
                    let advance = super::bounding::advance(face, size, &shortcut)?;
                    widest_shortcut = widest_shortcut.max(whole_advance(advance));
                    gap + trailing?
                }
                None => without,
            };
            widest_item = widest_item.max(inset + label + end + rooms);
        }
        // a shortcut's width in pixels lies far inside f32's exact integers
        #[allow(clippy::cast_precision_loss)]
        let widest_shortcut = widest_shortcut as f32;
        Some(sides[1] + sides[3] + widest_item + widest_shortcut)
    }

    /// [`Self::stated_width`] where the system's faces cannot be read: none,
    /// the toolkit's own width.
    #[cfg(not(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    )))]
    fn stated_width(
        &self,
        _: (&MenuLook, &ResolvedTheme),
        _: [f32; 4],
        _: (bool, bool),
        _: bool,
        _: &Window,
    ) -> Option<f32> {
        let _ = self;
        None
    }
}

/// A text's whole-pixel advance from its advance in 1/64 px, as Qt's integer
/// `QFontMetrics::horizontalAdvance` gives it for a menu's widest shortcut
/// (kde-more.md K897; K938: the integer advance rounds, "Open" at 10 pt
/// 33.48 to 33): the nearest whole pixel, an exact half rounded up (K1053:
/// 89 ties of 89 over 5,519 strings, at scales 1, 1.25, 1.5 and 2), as
/// `QFontMetrics` rounds its `QFixed` advance; the one place to
/// change were a face to round otherwise.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
pub(super) fn whole_advance(advance: u32) -> u32 {
    let whole = advance.div_euclid(64);
    if advance.rem_euclid(64) < 32 {
        whole
    } else {
        whole.saturating_add(1)
    }
}

/// Where row content begins from a row's leading edge, and where the icon
/// and the check stand.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Leading {
    /// The label's start.
    label: f32,
    /// The icon's start, where the menu has icons.
    icon: Option<f32>,
    /// The check's start, where the menu has checkable rows.
    check: Option<f32>,
}

/// The leading geometry of a menu's rows under `look`: `icon`, the icon's
/// size, where the menu has icons; `check`, the check's width, where it has
/// checkable rows; `lead`, the rows' leading padding. A menu with any icon
/// keeps the icon column in every row (labels at the padding, the icon's
/// size and the gap); without icons the label is at `menu.label_inset`,
/// else at the padding. In a menu with checkable rows the check stands at
/// `check_column[0]` from the leading edge whatever the padding, and icon
/// and label move by `check_column[1]` (K41, K89); where the theme states
/// no column, the check stands at the padding and icon and label after it
/// and the gap.
fn leading(look: &MenuLook, icon: Option<f32>, check: Option<f32>, lead: f32) -> Leading {
    let (check_at, room) = match (check, look.check_column) {
        (Some(_), Some([at, room])) => (Some(at), room),
        (Some(width), None) => (Some(lead), width + look.icon_text_gap),
        (None, _) => (None, 0.0),
    };
    match icon {
        Some(size) => {
            let at = lead + room;
            Leading {
                label: at + size + look.icon_text_gap,
                icon: Some(at),
                check: check_at,
            }
        }
        None => Leading {
            label: look.label_inset.unwrap_or(lead) + room,
            icon: None,
            check: check_at,
        },
    }
}

/// `el` placed `at` from its parent's leading edge, filling its height,
/// its content centred across it.
fn at_leading<E: Styled>(el: E, at: f32, rtl: bool) -> E {
    let el = el.absolute().top_0().bottom_0().flex().items_center();
    if rtl {
        el.right(px(at))
    } else {
        el.left(px(at))
    }
}

/// The check of a checkable row under `r`: the check box or radio button of
/// `checkbox.*` or `radio.*` at the row's state (checked or empty, its hover
/// look in a `highlighted` row, K40, disabled where the row is) where the
/// theme's check style is `Indicator`; the bare check mark where it is
/// `Mark`, only where checked, as `bare`, `menu.check` at the row's state,
/// states it, its size and its stroke width else the check box's mark's, in
/// the row's text colour `text` (else gpui-component's menu's) where it
/// states none; `None` where the theme states no look gpui can draw. Its
/// width is [`check_width`].
fn indicator(
    r: &ResolvedTheme,
    look: &MenuLook,
    check: Check,
    highlighted: bool,
    disabled: bool,
    (bare, text): (Option<&IconStyle>, Option<Hsla>),
    cx: &App,
) -> Option<AnyElement> {
    let on = check.checked();
    let box_look = if check.round() {
        CheckboxLook::radio(r, on, disabled)
    } else {
        CheckboxLook::of(r, on, disabled)
    }
    .ok()?;
    if look.check_style != Some(MenuCheckStyle::Indicator) {
        let text = text.unwrap_or(cx.theme().popover_foreground);
        let box_mark = r.checkbox.checkmark(WidgetState::NONE);
        let own = laid_over::mark(bare.cloned().unwrap_or_default(), &box_mark);
        let size = stated_size(&own).unwrap_or(box_look.mark_size);
        let stroke = own
            .stroke_width
            .filter(|_| own.stated.contains(IconStated::STROKE_WIDTH))
            .and_then(length)
            .or(box_look.mark_stroke);
        let colour = match bare {
            Some(bare) => icon_colour(bare).unwrap_or_else(|| crate::at_icon_opacity(bare, text)),
            None => text,
        };
        return on.then(|| match (&look.check_mark, stroke) {
            (Some(shape), Some(stroke)) => {
                Mark::new(shape, size, stroke, colour).into_any_element()
            }
            _ => svg()
                .size(size)
                .text_color(colour)
                .path(gpui_component::resolve_icon_path(
                    IconName::Check.path(),
                    cx,
                ))
                .into_any_element(),
        });
    }
    let mut state = WidgetState::NONE;
    if highlighted {
        state |= WidgetState::HOVER;
    }
    if disabled {
        state |= WidgetState::DISABLED;
    }
    let shape = look.check_mark.as_ref();
    super::checkbox::indicator_alone(r, check.round(), on, shape, state, cx)
}

/// A mark's stated size.
fn stated_size(mark: &IconStyle) -> Option<Pixels> {
    length(mark.size).filter(|_| mark.stated.contains(IconStated::SIZE))
}

/// The width a menu's checks take under `r` where the theme states no
/// column: the check box's side for `Indicator`, the mark's otherwise,
/// `menu.check`'s where stated, else the check box's mark's.
fn check_width(r: &ResolvedTheme, look: &MenuLook) -> Option<f32> {
    let box_look = CheckboxLook::of(r, true, false).ok()?;
    Some(f32::from(
        if look.check_style == Some(MenuCheckStyle::Indicator) {
            box_look.indicator
        } else {
            let rest = WidgetState::NONE;
            let mark = laid_over::mark(r.menu.check(rest), &r.checkbox.checkmark(rest));
            stated_size(&mark).unwrap_or(box_look.mark_size)
        },
    ))
}

/// A recorder of its parent's bounds into `slot`.
fn recorder(slot: impl Fn(Bounds<Pixels>) + 'static) -> impl IntoElement {
    canvas(move |bounds, _, _| slot(bounds), |_, (), _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

impl Render for Menu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.mnemonics.is_some() {
            super::mnemonic::offer_menu(cx.weak_entity(), cx);
        }
        // A menu laid in place has no holder to close it.
        if self.inline && super::popup::leaving() && self.let_submenu_go(cx) {
            self.popover = None;
            self.restore = None;
        }
        let skin = Skin::of(cx);
        let toolkit = skin.look().and_then(|look| look.toolkit);
        let answers = toolkit.is_some();
        let winui = toolkit == Some(Toolkit::WinUi);
        let gtk = toolkit == Some(Toolkit::Gtk);
        // The buttons that run an item (gnome-rows.md GN-89.20).
        let buttons: &[MouseButton] = if gtk {
            &[MouseButton::Left, MouseButton::Middle, MouseButton::Right]
        } else {
            &[MouseButton::Left]
        };
        // The panel's padding from its line's inner edge (K88: Breeze's
        // items 3 inside the 1 px line); the frame paints the line without
        // taking room in the layout.
        let themed_panel = skin.look().and_then(|look| {
            let frame = PartFrame::new(&look.panel, "menu.panel").ok()?;
            let own = [f32::from(window.rem_size()) * KIT_PANEL_PADDING; 4];
            let frame = frame.casting(&look.panel, look.shadow.clone());
            Some((frame, padding_inside(&look.panel, own, "menu.panel")))
        });
        let goes = self.closed && !(themed_panel.is_some() && self.linger.lasts(cx));
        let motion = skin
            .look()
            .filter(|_| themed_panel.is_some())
            .and_then(|look| {
                if goes {
                    look.exit
                } else {
                    Motion::drawn(look.panel.transition)
                }
            });
        let Some(shown) = self.fade.sample(goes, motion, window, cx) else {
            self.gone = true;
            self.leaving = Leaving::default();
            return div().into_any_element();
        };
        // A menu laid in place unrolls from nothing.
        let unroll = skin
            .look()
            .filter(|_| themed_panel.is_some() && !self.inline && !goes)
            .and_then(|look| {
                let [menu, submenu] = look.unrolls;
                if self.depth == 0 { menu } else { submenu }
            });
        let (cut, _) = self.unrolling.sample(goes, unroll, window, cx);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let rem = window.rem_size();
        let theme = ThemeSource::of(cx).map(|ThemeSource::Next(r)| r.clone());
        // Where the theme states no width rule the panel is no wider than
        // gpui-component's, and a longer label ends with an ellipsis.
        let capped = theme
            .as_ref()
            .is_none_or(|r| r.menu.width_columns.is_none());
        let icons = self
            .rows
            .iter()
            .filter_map(Row::item)
            .any(|i| i.icon.is_some());
        let checks = self
            .rows
            .iter()
            .filter_map(Row::item)
            .any(|i| i.check.is_some());
        let shortcuts = self.rows.iter().filter_map(Row::item).any(|i| {
            i.action
                .as_ref()
                .is_some_and(|action| self.shortcut(action.as_ref(), window).is_some())
        });
        let count = self.rows.len();
        self.rows_at.borrow_mut().resize(count, None);
        let closed = self.closed;
        let report = self.parts.clone().filter(|_| self.depth == 0 && !closed);
        let set_size = self.rows.iter().filter(|row| row.item().is_some()).count();
        let mut position = 0_usize;
        let mut children: Vec<AnyElement> = Vec::with_capacity(count);
        for (ix, row) in self.rows.iter().enumerate() {
            let rows_at = self.rows_at.clone();
            let record = recorder(move |bounds| {
                if let Some(slot) = rows_at.borrow_mut().get_mut(ix) {
                    *slot = Some(bounds);
                }
            });
            let element = match row {
                Row::Separator => separator(skin.look(), window, cx),
                Row::Section(label) => {
                    section(skin.look(), label.clone(), (rtl, capped), window, cx)
                }
                Row::Item(item) | Row::Submenu(item, _) => {
                    position = position.saturating_add(1);
                    // One row alone, `QMenu`'s current action (K225): an open
                    // submenu's is at rest while the pointer is on another.
                    let highlighted = self.lit(ix, winui);
                    let armed = self.armed.as_ref().is_some_and(|armed| armed.row == ix);
                    let pressed = highlighted && (self.pressed == Some(ix) || armed);
                    let label = self.shown(&item.label);
                    let parts = RowParts {
                        ix,
                        depth: self.depth,
                        item,
                        label: label.clone(),
                        marked: self.mnemonics.is_some().then(|| item.label.clone()),
                        submenu: matches!(row, Row::Submenu(..)),
                        state: row_state(highlighted, pressed, item.disabled),
                        shortcut: item
                            .action
                            .as_ref()
                            .and_then(|action| self.shortcut(action.as_ref(), window)),
                        icons,
                        checks,
                        shortcuts,
                        rtl,
                        rem,
                        report: report.clone(),
                    };
                    let drawn = match (&skin, &theme) {
                        (Skin::Theme(look), Some(r)) => parts.themed(look, r, cx),
                        _ => parts.kit(cx),
                    };
                    if closed {
                        drawn.into_any_element()
                    } else {
                        drawn
                            .role(Role::MenuItem)
                            .aria_label(label)
                            .aria_position_in_set(position)
                            .aria_size_of_set(set_size)
                            .aria_selected(highlighted)
                            .when_some(item.check, |row, check| {
                                row.aria_toggled(if check.checked() {
                                    gpui::Toggled::True
                                } else {
                                    gpui::Toggled::False
                                })
                            })
                            .when(!item.disabled, |el| {
                                buttons.iter().fold(el, |el, &button| {
                                    el.on_mouse_down(
                                        button,
                                        cx.listener(move |this, _, window, cx| {
                                            window.prevent_default();
                                            if this.inline {
                                                this.focus.focus(window, cx);
                                            }
                                            this.pressed = Some(ix);
                                            if winui {
                                                this.pointed = Some(ix);
                                            } else {
                                                this.highlighted = Some(ix);
                                                this.unlit = false;
                                            }
                                            cx.notify();
                                        }),
                                    )
                                    .on_mouse_up(
                                        button,
                                        cx.listener(move |this, _, window, cx| {
                                            this.pressed = None;
                                            // WinUI 3 and GNOME run the item
                                            // the press began on (windows.md
                                            // E54, gnome-rows.md GN-89.20),
                                            // or that on the bar's title
                                            // (GN-89.22).
                                            let began = this.let_up.take() == Some(ix);
                                            let runs = if winui {
                                                began
                                            } else if gtk {
                                                began || this.pressed_from_title(cx)
                                            } else {
                                                this.highlighted == Some(ix)
                                            };
                                            if runs {
                                                this.choose(ix, false, window, cx);
                                            }
                                        }),
                                    )
                                })
                            })
                            .into_any_element()
                    }
                }
            };
            let depth = self.depth;
            let reported = report
                .clone()
                .map(|(m, observer)| reporter(observer, MenuPart::Row(m, ix)));
            children.push(
                div()
                    .relative()
                    .when(!closed, |row| {
                        row.debug_selector(move || format!("native-menu-row-{depth}-{ix}"))
                    })
                    .child(element)
                    .child(record)
                    .children(
                        self.over
                            .as_ref()
                            .filter(|over| over.ix == ix)
                            .map(|over| over.laid.clone()),
                    )
                    .children(reported)
                    .into_any_element(),
            );
        }
        let panel_at = self.panel_at.clone();
        let panel_report = report.clone();
        let record_panel = canvas(
            move |bounds, window, cx| {
                *panel_at.borrow_mut() = Some(bounds);
                if let Some((m, observer)) = &panel_report {
                    observer(MenuPart::Panel(*m), bounds, window, cx);
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let rows = div()
            .id("native-menu-rows")
            .flex()
            .flex_col()
            .when(skin.look().is_none_or(|look| look.spaced), |rows| {
                rows.gap(rems(KIT_ROW_GAP))
            })
            // Inside what scrolls, so that the separators reach the sides.
            .when(themed_panel.is_none(), |rows| {
                rows.p(rems(KIT_PANEL_PADDING))
            })
            .children(children);
        let [above, below] = match &themed_panel {
            Some((_, [top, _, bottom, _])) => [*top, *bottom],
            None => [0.0; 2],
        };
        if let Some(over) = &self.over {
            over.below.set(below);
        }
        // A popup cut to the window ([`QtPlaced::cut_to_window`]); one laid
        // in place, or under another theme, kept from its edges.
        let margins = if !self.inline && cut_to_window(cx) {
            CUT_SHORT
        } else {
            VIEWPORT_MARGIN + VIEWPORT_MARGIN
        };
        let room = f32::from(window.viewport_size().height) - margins - above - below;
        let room = px(room.max(0.0));
        let cap = self.most.map_or(room, |most| room.min(most));
        let scrollers = skin.look().and_then(|look| look.scrollers.clone());
        self.scrollers = scrollers.as_ref().map(|look| scrollers::Laid {
            height: look.height,
            margins: [above, below],
        });
        let rows = match &scrollers {
            Some(look) => self.scrolled_rows(look, rows, cap, cx),
            None => {
                let fill = match (&themed_panel, skin.look()) {
                    (Some(_), Some(look)) => crate::fill_color(&look.panel),
                    _ => Some(cx.theme().popover),
                };
                super::scroll_area(("native-menu-scroll", self.depth), &self.scroll, rows)
                    .on_panel(fill)
                    .max_h(cap)
                    .into_any_element()
            }
        };
        let stated = |sides| {
            let look = skin.look()?;
            let r = theme.as_ref()?;
            self.stated_width((look, r), sides, (icons, checks), rtl, window)
        };
        let panel = match themed_panel {
            Some((frame, [top, right, bottom, left])) => frame
                .shown_by(shown)
                .flex()
                .flex_col()
                .map(|panel| match stated([top, right, bottom, left]) {
                    Some(width) => panel.min_w(px(width)),
                    None => panel.min_w(rems(KIT_MIN_WIDTH)),
                })
                .when(capped, |panel| panel.max_w(rems(KIT_MAX_WIDTH)))
                .pt(px(top))
                .pr(px(right))
                .pb(px(bottom))
                .pl(px(left))
                .child(rows)
                .into_any_element(),
            None => kit_panel(rows, cx),
        };
        let above = self.above.clone();
        // Recorded apart from what slides as the panel unrolls: the whole
        // panel covers its place from the first frame.
        let panel = div()
            .relative()
            .child(cut.laid(panel, move || above.get()))
            .child(record_panel)
            .into_any_element();
        let vanishing: Vec<AnyElement> = self
            .leaving
            .shown(cx)
            .into_iter()
            .filter_map(|(menu, at)| {
                let place = self.submenu_at(at, &skin, rem, rtl)?;
                Some(vanishing_by(menu, place, cx))
            })
            .collect();
        let menu = div().id(("native-menu", self.depth));
        if closed {
            let depth = self.depth;
            return menu
                .debug_selector(move || format!("native-menu-vanishing-{depth}"))
                .child(super::popup::Inert(panel))
                .children(vanishing)
                .into_any_element();
        }
        let submenu = self.submenu.as_ref().and_then(|(at, menu, _)| {
            let place = self.submenu_at(*at, &skin, rem, rtl)?;
            Some(
                deferred(
                    place
                        .margin(px(VIEWPORT_MARGIN))
                        .occlude()
                        .child(QtPlaced::new(menu.clone()).cut_to_window()),
                )
                .with_priority(super::popup::priority()),
            )
        });
        menu.role(Role::Menu)
            .when_some(self.label.clone(), |menu, label| menu.aria_label(label))
            .when(answers, |menu| {
                menu.when(winui, |menu| {
                    menu.on_key_up(cx.listener(Self::key_released))
                })
                .key_context(match (self.inline, self.submenu.is_some()) {
                    (false, _) if toolkit == Some(Toolkit::Qt) => keys::LIST,
                    (false, _) => keys::MENU,
                    (true, false) => keys::INLINE_MENU,
                    (true, true) => keys::INLINE_MENU_OPEN,
                })
                .on_key_down(cx.listener(Self::key_pressed))
            })
            .when(!answers && !self.inline, |menu| {
                menu.on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                        cx.stop_propagation();
                        this.kit_escape(window, cx);
                    }
                }))
            })
            .track_focus(&self.focus)
            .on_mouse_move(cx.listener(Self::pointer_moved))
            // A key press must not count as the pointer leaving the panel.
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(Self::pointer_crossed))
            .on_mouse_down_out(cx.listener(Self::on_mouse_down_out))
            .capture_any_mouse_up(cx.listener(Self::released))
            .map(|menu| {
                buttons.iter().fold(menu, |menu, &button| {
                    menu.on_mouse_up_out(button, cx.listener(Self::released))
                })
            })
            // A popup takes the pointer from what lies under it; a menu laid
            // in place lets its own elements see it.
            .when(!self.inline, |menu| menu.occlude())
            .debug_selector({
                let depth = self.depth;
                move || format!("native-menu-panel-{depth}")
            })
            .child(panel)
            .children(vanishing)
            .children(submenu)
            .into_any_element()
    }
}

impl Menu {
    /// Where the submenu of row `at` stands, by its row's and this panel's
    /// bounds of the last frame.
    fn submenu_at(&self, at: usize, skin: &Skin, rem: Pixels, rtl: bool) -> Option<Positioner> {
        let row = self.rows_at.borrow().get(at).copied().flatten()?;
        let panel = (*self.panel_at.borrow())?;
        let f = f32::from;
        let (trigger, offset) = match skin.look().and_then(|look| look.submenu_offset) {
            Some([across, down]) => (
                Bounds::new(
                    gpui::point(panel.origin.x, px(f(row.origin.y) + down)),
                    gpui::size(panel.size.width, row.size.height),
                ),
                px(across),
            ),
            None => {
                let across = f(rem) * KIT_SUBMENU_ACROSS;
                let up = f(rem) * KIT_SUBMENU_UP;
                (
                    Bounds::new(
                        gpui::point(px(f(row.origin.x) - across), px(f(row.origin.y) - up)),
                        gpui::size(
                            px(f(row.size.width) + across + across),
                            px(f(row.size.height) + up + up),
                        ),
                    ),
                    px(0.0),
                )
            }
        };
        let side = if rtl {
            Placement::Left
        } else {
            Placement::Right
        };
        Some(
            Positioner::side(trigger)
                .placement(side)
                .align(Align::Start)
                .offset(offset)
                .margin(px(VIEWPORT_MARGIN)),
        )
    }
}

/// gpui-component's panel round `rows`, for a menu without a theme: its
/// ring and shadow, no line (`PopupMenu::render`).
fn kit_panel(rows: impl IntoElement, cx: &App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .min_w(rems(KIT_MIN_WIDTH))
        .max_w(rems(KIT_MAX_WIDTH))
        .popover_style(cx)
        .text_color(cx.theme().popover_foreground)
        .child(rows)
        .into_any_element()
}

/// `stated` px where the theme states it, else gpui-component's `kit` rems.
fn or_kit(stated: Option<f32>, kit: f32) -> gpui::DefiniteLength {
    match stated {
        Some(v) => px(v).into(),
        None => rems(kit).into(),
    }
}

/// How thick a separator's line is drawn: a device pixel at least, which
/// gpui would lay a thinner one out as none.
fn line_height(look: &MenuLook, window: &Window) -> Pixels {
    px(look.thick.max(1.0 / window.scale_factor()))
}

/// The separator's line: `menu.separator`'s fill [`MenuLook::thick`] with
/// the part's margins round it (K86, K87); where the theme states no room,
/// the rows' gap alone, gpui-component's where they lie on each other.
fn separator(look: Option<&MenuLook>, window: &Window, cx: &App) -> AnyElement {
    let kit_room = rems(KIT_SEPARATOR_ROOM);
    match look {
        Some(look) => {
            let part = &look.separator;
            let [top, right, bottom, left] = margin_of(part);
            let room = if look.spaced { 0.0 } else { KIT_SEPARATOR_ROOM };
            let fill = crate::fill_of(part, "menu.separator").ok().flatten();
            div()
                .debug_selector(|| "native-menu-separator".into())
                .mt(or_kit(top, room))
                .mb(or_kit(bottom, room))
                .when_some(right, |line, v| line.mr(px(v)))
                .when_some(left, |line, v| line.ml(px(v)))
                .h(line_height(look, window))
                .when_some(fill, |line, fill| line.bg(fill))
                .into_any_element()
        }
        None => div()
            .debug_selector(|| "native-menu-separator".into())
            .flex_none()
            .my(kit_room)
            .mx(rems(-KIT_PANEL_PADDING))
            .h(px(KIT_SEPARATOR))
            .border_b_1()
            .border_color(cx.theme().border)
            .into_any_element(),
    }
}

/// A heading: its text in `menu.section_label` (where it states nothing, the item's font, and
/// gpui-component's heading's `muted_foreground`, `PopupMenuItem::Label` drawn disabled) at its
/// padding's leading side, centred in the box below the top padding, then the separator's line
/// from the text's end and `gap` to the trailing padding (S §2.6). In a panel no wider than
/// gpui-component's (`capped`) a longer text ends with an ellipsis.
fn section(
    look: Option<&MenuLook>,
    label: SharedString,
    (rtl, capped): (bool, bool),
    window: &Window,
    cx: &App,
) -> AnyElement {
    let Some(look) = look else {
        return div()
            .debug_selector(|| "native-menu-section".into())
            .px(rems(KIT_ROW_PADDING))
            .min_w_0()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(label)
            .into_any_element();
    };
    let text = match &look.section_font {
        Some(font) => font.text(),
        None => look.font.text(),
    }
    .map(|text| {
        if capped {
            text.min_w_0().whitespace_nowrap().text_ellipsis()
        } else {
            text.flex_none()
        }
    })
    .debug_selector(|| "native-menu-section-text".into())
    .text_color(look.section_text.unwrap_or(cx.theme().muted_foreground))
    .child(label);
    let line = div()
        .debug_selector(|| "native-menu-section-line".into())
        .flex_1()
        .h(line_height(look, window))
        .when_some(
            crate::fill_of(&look.separator, "menu.separator")
                .ok()
                .flatten(),
            |line, fill| line.bg(fill),
        );
    let heading = div()
        .debug_selector(|| "native-menu-section".into())
        .flex()
        .flex_row_dir(cx)
        .items_center();
    let heading = match look.section {
        Some(room) => {
            // The padding's left is the leading side, as every row's is
            // (K89): on the right right to left.
            let p = room.padding;
            let heading = heading
                .gap(px(room.gap))
                .pt(px(p.top))
                .pb(px(p.bottom))
                .min_h(px(room.min_height));
            if rtl {
                heading.pr(px(p.left)).pl(px(p.right))
            } else {
                heading.pl(px(p.left)).pr(px(p.right))
            }
        }
        None => heading.gap(px(look.icon_text_gap)),
    };
    heading.child(text).child(line).into_any_element()
}

/// One row being drawn.
struct RowParts<'a> {
    ix: usize,
    depth: usize,
    item: &'a MenuItem,
    /// Its label as shown ([`Menu::shown`]).
    label: SharedString,
    /// Its label as written, marks and all, where the menu reads mnemonics.
    marked: Option<SharedString>,
    submenu: bool,
    state: usize,
    shortcut: Option<SharedString>,
    icons: bool,
    checks: bool,
    /// Whether any item of the menu shows a shortcut.
    shortcuts: bool,
    rtl: bool,
    rem: Pixels,
    report: Option<(usize, MenuPartBounds)>,
}

impl RowParts<'_> {
    fn highlighted(&self) -> bool {
        self.state == 1 || self.state == 2
    }

    /// What reports the shortcut's bounds, where the menu reports its parts.
    fn shortcut_report(&self) -> Option<impl IntoElement + use<>> {
        let ix = self.ix;
        self.report
            .clone()
            .map(|(m, observer)| reporter(observer, MenuPart::Shortcut(m, ix)))
    }

    /// The debug selector of the row's part `what`: `native-menu-{what}`,
    /// the menu's depth and the row's index.
    fn selector(&self, what: &'static str) -> impl FnOnce() -> String + use<> {
        let (depth, ix) = (self.depth, self.ix);
        move || format!("native-menu-{what}-{depth}-{ix}")
    }

    /// Its label with the line under its mark, where the menu reads
    /// mnemonics (`mnemonic::line_under`, an entry's: not antialiased, K613,
    /// K671).
    fn line(&self, cx: &App) -> Option<AnyElement> {
        #[cfg(all(
            feature = "system-fonts",
            any(target_os = "linux", target_os = "freebsd")
        ))]
        {
            let marked = self.marked.as_ref()?;
            super::mnemonic::line_under(marked, MnemonicLineHost::MenuEntry, cx)
        }
        #[cfg(not(all(
            feature = "system-fonts",
            any(target_os = "linux", target_os = "freebsd")
        )))]
        {
            super::mnemonic_line::under(self.marked.as_ref()?, cx)
        }
    }

    /// The row in `look` under `r`.
    fn themed(&self, look: &MenuLook, r: &ResolvedTheme, cx: &App) -> gpui::Stateful<gpui::Div> {
        let state = look.row(self.state).or_else(|| look.row(0));
        // A disabled row takes the theme's disabled look, danger or not, as
        // without a theme.
        let danger = self.item.danger && !look.native && !self.item.disabled;
        let text = match state.and_then(|s| s.text) {
            _ if danger => Some(cx.theme().danger),
            text => text,
        };
        let opacity = state.map(|s| s.opacity).unwrap_or_default();
        let [top, right, bottom, left] = look.padding;
        let [top_line, right_line, bottom_line, left_line] = look.bands;
        let kit_padding = f32::from(self.rem) * KIT_ROW_PADDING;
        let left = left.unwrap_or(kit_padding) + left_line;
        let right = right.unwrap_or(kit_padding) + right_line;
        let (lead, trail) = if self.rtl {
            (right, left)
        } else {
            (left, right)
        };
        // A menu without shortcuts takes its own trailing padding where the
        // theme states one (`menu.trailing_padding_without_shortcuts`).
        let trail = match look.trailing_without_shortcuts {
            Some(padding) if !self.shortcuts => {
                padding + if self.rtl { left_line } else { right_line }
            }
            _ => trail,
        };
        let icon_size = self.icons.then(|| match look.icon_size {
            Some(size) => size,
            None => f32::from(self.rem) * KIT_ICON,
        });
        let check_size = if self.checks {
            check_width(r, look)
        } else {
            None
        };
        let at = leading(look, icon_size, check_size, lead);
        // The icon and the check box are laid at their place, outside the
        // row's flow, so the row is made as high as the taller of them and
        // its padding, as an icon in the flow would make it.
        let beside = icon_size
            .unwrap_or_default()
            .max(check_size.unwrap_or_default());
        let (pad_top, pad_bottom) = (
            top.unwrap_or_default() + top_line,
            bottom.unwrap_or_default() + bottom_line,
        );
        let height = px(look.row_height(beside + pad_top + pad_bottom, self.rem));
        let row = div()
            .id(("native-menu-row", self.ix))
            .relative()
            .flex()
            .flex_row_dir(cx)
            .items_center()
            .w_full()
            .pt(px(pad_top))
            .pb(px(pad_bottom))
            .map(|row| {
                if look.exact {
                    row.flex_none().h(height)
                } else {
                    row.min_h(height)
                }
            });
        let row = if self.rtl {
            row.pl(px(trail)).pr(px(at.label))
        } else {
            row.pr(px(trail)).pl(px(at.label))
        };
        let [mt, mr, mb, ml] = look.margin;
        let row = row
            .when_some(mt, |row, v| row.mt(px(v)))
            .when_some(mr, |row, v| row.mr(px(v)))
            .when_some(mb, |row, v| row.mb(px(v)))
            .when_some(ml, |row, v| row.ml(px(v)));
        // Where the theme states no corners, component's row's, as far inside
        // the panel's as its padding (`PopupMenu::render`).
        let nested = f32::from(cx.theme().radius) - f32::from(self.rem) * KIT_PANEL_PADDING;
        let part = state.map(|s| or_rounded(s.frame.clone(), nested.max(0.0)));
        let frame = if danger && self.highlighted() {
            Some(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .when_some(part.as_ref().and_then(crate::radius_of), |fill, r| {
                        fill.rounded(px(r))
                    })
                    .bg(cx.theme().danger.opacity(KIT_DANGER_FILL_ALPHA))
                    .into_any_element(),
            )
        } else {
            part.and_then(|part| PartFrame::new(&part, "menu.item").ok())
                .map(|frame| {
                    frame
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .into_any_element()
                })
        };
        let drop = look.label_drop(beside, self.rem);
        let label = at_opacity(look.font.text(), opacity.text)
            .debug_selector(self.selector("label"))
            .flex_1()
            .min_w_0()
            // A row that does not grow has no room for a second line, and
            // gpui-component's ends a label its panel is too narrow for.
            .when(look.exact || r.menu.width_columns.is_none(), |label| {
                label.whitespace_nowrap().text_ellipsis()
            })
            .when_some(drop, |label, drop| label.self_start().mt(px(drop)))
            .when_some(text, |label, colour| label.text_color(colour))
            .child(match self.line(cx) {
                Some(underlined) => underlined,
                None => self.label.clone().into_any_element(),
            });
        let shortcut = self.shortcut.clone().map(|keys| {
            at_opacity(look.font.text(), opacity.shortcut)
                .relative()
                .flex_none()
                .debug_selector(self.selector("shortcut"))
                .when_some(drop, |s, drop| s.self_start().mt(px(drop)))
                .ml(rems(KIT_SHORTCUT_GAP))
                .when_some(state.and_then(|s| s.shortcut).or(text), |s, colour| {
                    s.text_color(colour)
                })
                .child(keys)
                .children(self.shortcut_report())
        });
        let check = self
            .item
            .check
            .and_then(|check| {
                indicator(
                    r,
                    look,
                    check,
                    self.highlighted(),
                    self.item.disabled,
                    (state.map(|s| &s.check), text),
                    cx,
                )
            })
            .zip(at.check)
            .map(|(check, x)| {
                // A check box or a radio button dims as its own control does.
                let own = look.check_style == Some(MenuCheckStyle::Indicator);
                let opacity = opacity.check.filter(|_| !own);
                at_leading(at_opacity(div(), opacity), x, self.rtl)
                    .debug_selector(self.selector("check"))
                    .child(check)
                    .into_any_element()
            });
        let icon = self
            .item
            .icon
            .clone()
            .zip(at.icon)
            .zip(icon_size)
            .map(|((icon, x), size)| {
                let style = state.map(|s| s.icon.clone()).unwrap_or_default();
                let own = state.map(|s| s.own).unwrap_or_default();
                let paint = RowIconPaint::of(style, own, px(size), text);
                at_leading(at_opacity(div(), opacity.icon), x, self.rtl)
                    .child(icon.at(&paint))
                    .into_any_element()
            });
        let arrow = self.submenu.then(|| self.arrow(look, state, text, cx));
        row.children(frame)
            .children(check)
            .children(icon)
            .child(label)
            .children(shortcut)
            .children(arrow)
    }

    /// A submenu row's arrow: [`MenuLook::arrow`] pointing to the side the
    /// submenu opens on, in `menu.submenu_arrow`'s colour at the row's
    /// state, centred in `arrow_column` where stated, else the row's last
    /// content.
    fn arrow(
        &self,
        look: &MenuLook,
        state: Option<&RowState>,
        text: Option<Hsla>,
        cx: &App,
    ) -> AnyElement {
        let colour = state
            .and_then(|s| s.arrow)
            .or(text)
            .unwrap_or(cx.theme().foreground);
        let opacity = state.map(|s| s.opacity).unwrap_or_default().arrow;
        let way = if self.rtl {
            Placement::Left
        } else {
            Placement::Right
        };
        let mark = match &look.arrow {
            Some((shape, size, stroke)) => Mark::new(shape, px(*size), px(*stroke), colour)
                .pointing(way)
                .into_any_element(),
            None => Icon::new(if self.rtl {
                IconName::ChevronLeft
            } else {
                IconName::ChevronRight
            })
            .text_color(colour)
            .into_any_element(),
        };
        match look.arrow_column {
            Some([from, width]) => {
                let column = at_opacity(div(), opacity)
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(px(width))
                    .flex()
                    .items_center()
                    .justify_center()
                    .debug_selector(self.selector("arrow"))
                    .child(mark);
                if self.rtl {
                    column.left(px(from))
                } else {
                    column.right(px(from))
                }
                .into_any_element()
            }
            None => at_opacity(div(), opacity)
                .flex_none()
                .debug_selector(self.selector("arrow"))
                .child(mark)
                .into_any_element(),
        }
    }

    /// The row in gpui-component's tokens.
    fn kit(&self, cx: &App) -> gpui::Stateful<gpui::Div> {
        let t = cx.theme();
        let nested = f32::from(t.radius) - f32::from(self.rem) * KIT_PANEL_PADDING;
        let text = if self.item.disabled {
            t.muted_foreground
        } else if self.item.danger {
            t.danger
        } else if self.highlighted() {
            t.accent_foreground
        } else {
            t.popover_foreground
        };
        let fill = match (self.highlighted(), self.item.danger) {
            (true, true) => Some(t.danger.opacity(KIT_DANGER_FILL_ALPHA)),
            (true, false) => Some(t.accent),
            (false, _) => None,
        };
        div()
            .id(("native-menu-row", self.ix))
            .flex()
            .flex_row_dir(cx)
            .items_center()
            .gap_2()
            .px(rems(KIT_ROW_PADDING))
            .h(rems(KIT_ROW_HEIGHT))
            .text_sm()
            .rounded(px(nested.max(0.0)))
            .text_color(text)
            .when_some(fill, |row, fill| row.bg(fill))
            .when(self.checks, |row| {
                row.child(
                    div()
                        .size(rems(KIT_ICON))
                        .flex_none()
                        .when(self.item.check.is_some_and(Check::checked), |slot| {
                            slot.child(Icon::new(IconName::Check).text_color(text))
                        }),
                )
            })
            .when_some(self.item.icon.clone(), |row, icon| {
                let size = px(f32::from(self.rem) * KIT_ICON);
                row.child(icon.at(&RowIconPaint::of(
                    IconStyle::default(),
                    OwnColours::default(),
                    size,
                    Some(text),
                )))
            })
            .child(
                div()
                    .debug_selector(self.selector("label"))
                    .flex_1()
                    .min_w_0()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(self.label.clone()),
            )
            .when_some(self.shortcut.clone(), |row, keys| {
                row.child(
                    div()
                        .relative()
                        .debug_selector(self.selector("shortcut"))
                        .ml(rems(KIT_SHORTCUT_GAP))
                        .text_color(t.muted_foreground)
                        .child(keys)
                        .children(self.shortcut_report()),
                )
            })
            .when(self.submenu, |row| {
                row.child(Icon::new(if self.rtl {
                    IconName::ChevronLeft
                } else {
                    IconName::ChevronRight
                }))
            })
    }
}

// ---------------------------------------------------------------------------
// The menu bar
// ---------------------------------------------------------------------------

/// A menu of a [`MenuBar`]: its title and its rows.
enum BarMenu {
    Fixed(SharedString, MenuBuilder),
    Built(SharedString, Build),
}

impl BarMenu {
    fn title(&self) -> &SharedString {
        match self {
            Self::Fixed(title, _) | Self::Built(title, _) => title,
        }
    }

    fn rows(&self) -> MenuBuilder {
        match self {
            Self::Fixed(_, rows) => rows.clone(),
            Self::Built(_, build) => build(MenuBuilder::new()),
        }
    }
}

/// A menu bar: `menu_bar.bar`'s fill and its line, which runs along the
/// bar's whole width (adwaita's, below the titles), a title per menu in `menu_bar.item`
/// and `menu_bar.item_label` (in the menus' font, `menu.item_label`'s, where
/// the theme states none for the titles; at rest, under the pointer, and `OPEN` while
/// its menu is open, under the pointer too; where the theme states no fill,
/// line, corners or text colour of a title in any state, in a menu row's
/// look, `menu.item`'s and `menu.item_label`'s; where the one it takes
/// states no fill under the pointer or `OPEN`, gpui-component's own, as its
/// `AppMenuBar` draws a title) `menu_bar.item_gap` apart, inside `menu_bar.bar`'s
/// padding, each opening its [`Menu`] under it, `menu_bar.menu_offset` from
/// it where the theme states that (kde-more.md K809, K810). A title at rest
/// or disabled whose colour the theme leaves unstated is lettered in the
/// colour it inherits ([`menu_bar_title_unmapped`] names the home); in an
/// inactive window the bar is drawn from the theme [`MenuBar::inactive`]
/// gives it. Left and Right move between the open
/// menus. Escape closes the open menu and hands the focus back at once: the
/// bar keeps no title current and takes no keys of its own, as Qt's menu bar
/// under Plasma's platform theme, which states no menu-bar keyboard
/// navigation (`SH_MenuBar_AltKeyNavigation` false, kde-more.md K171;
/// measured with Breeze 6.8.4 and Qt 6.12.1: Alt alone does nothing, and
/// after Escape the title is at rest and the keys reach the focused field).
///
/// A title whose menu has no rows opens nothing: a press lights it `OPEN`
/// and it stays lit, whatever is pressed after, until the pointer onto
/// another title opens that title's menu or Escape reaches the bar; the
/// pointer onto it with a menu open closes that menu and lights it, the
/// focus going back where it was before the menu opened, as `QMenuBar`
/// under Plasma (probe Q13, K555 to K557). A title lit by a press
/// takes no key (probe Q14, K567). One lit by the pointer from an open
/// menu, with nothing focused before, holds the focus: Left and Right open
/// the menu before and after it, wrapping, its first row highlighted; Up,
/// Down, Enter and Space do nothing; Escape lets it go (K568). With a
/// field focused before, the field keeps the keys and the title stays lit
/// (K568). With nothing focused before, Left or Right from an open menu
/// gives the bar the focus, which Escape then leaves with it, idle: no key
/// opens a menu, but a title a click lights then takes Left and Right as
/// one lit by the pointer, and so it does after two clicks on a title with
/// the bar focused (kde-more.md K634 to K636). Right to left Right goes to
/// the title right of it on the screen (K630). A lit title's Left, Right,
/// Down, Enter and Escape are core's `fonts::menu_bar_key_on_lit_title`:
/// Down and Enter go on to the window (K635), and Left or Right to a title
/// whose menu has no rows does nothing, which no probe measured.
///
/// Where `menu.interaction` states WinUI 3's `MenuFlyout` the bar is one Tab
/// stop instead, its first title the one that takes the focus, drawn at rest
/// with the theme's ring where the keyboard gave it: Left and Right go to the
/// title beside it, Down, Enter and Space open its menu, and Escape closes the
/// menu and leaves the focus on the title. Of a title whose menu has no rows
/// they open nothing; Left or Right from an open menu leaves the focus on it,
/// and goes on from it (windows.md W-76, E55, E116).
///
/// Where it states GNOME's `GtkPopoverMenuBar` a title has the focus too, by
/// F10, which gives it to the first one and opens nothing, unless the
/// application binds the key, and once Escape closed its menu or a row of it
/// ran, drawn as in Windows': Down, Up, Enter and Space open its menu, Left
/// and Right go round the titles, right to left too, Escape does nothing and
/// Tab, which never comes to the bar, goes on from it. A row let go over
/// after the press on the title runs (gnome-rows.md GN-89.18, GN-89.22 to
/// GN-89.24). A title whose menu has no rows is not measured there: as
/// Windows'.
///
/// [`MenuBar::mnemonics`] reads the labels with mnemonics, `&File`, as
/// KDE's Qt does.
///
/// A menu built from a `gpui::Menu` ([`MenuBar::new`]) cannot say that a
/// row is checkable and off, so it shows a box only on checked rows; give a
/// menu with checkable rows by [`MenuBar::menu`], whose builder runs at each
/// opening. On macOS the system's bar holds the application's menus.
pub struct MenuBar {
    menus: Vec<BarMenu>,
    open: Option<(usize, Entity<Menu>, [Subscription; 2])>,
    /// The title lit with no menu under it.
    lit: Option<usize>,
    leaving: Leaving<usize>,
    restore: Option<FocusHandle>,
    /// The bar's own focus, which it takes from a menu that closes as a
    /// title is lit.
    focus: FocusHandle,
    titles_at: Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>,
    /// The bar as last laid.
    bar_at: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Whether the left button is held since a press on a title.
    title_held: Rc<Cell<bool>>,
    parts: Option<MenuPartBounds>,
    unfilled: bool,
    disabled: bool,
    /// Whether it reads its labels with mnemonics ([`MenuBar::mnemonics`]).
    mnemonics: bool,
    /// Its titles as the keys see them, kept at each frame where it reads
    /// mnemonics.
    mnemonic_titles: Rc<[MnemonicItem]>,
    /// The theme resolved for an inactive window ([`MenuBar::inactive`]).
    inactive: Option<Rc<ResolvedTheme>>,
}

impl MenuBar {
    /// A bar of `menus`, gpui's application menus.
    pub fn new(menus: Vec<gpui::Menu>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::of(menus, cx))
    }

    /// The bar of [`new`](Self::new) before it is an entity, to add menus
    /// to by [`menu`](Self::menu): `cx.new(|cx| MenuBar::of(menus,
    /// cx).menu("View", view_menu))`.
    pub fn of(menus: Vec<gpui::Menu>, cx: &mut App) -> Self {
        keys::claim(cx);
        let menus = menus
            .into_iter()
            .map(|menu| {
                let title = menu.name.clone();
                BarMenu::Fixed(title, MenuBuilder::new().of_gpui_menu(menu))
            })
            .collect();
        Self {
            menus,
            open: None,
            lit: None,
            leaving: Leaving::default(),
            restore: None,
            focus: cx.focus_handle(),
            titles_at: Rc::default(),
            bar_at: Rc::default(),
            title_held: Rc::default(),
            parts: None,
            unfilled: false,
            disabled: false,
            mnemonics: false,
            mnemonic_titles: Rc::from([]),
            inactive: None,
        }
    }

    /// Reads the titles' labels and their menus' rows', submenus' too, as
    /// KDE's Qt reads them: `&x` marks x as the label's mnemonic and `&&` is
    /// a literal `&` (`native_theme::fonts::qt_mnemonic`); a label shows
    /// with its marks stripped. Where the theme states a mnemonic mode
    /// (`typography.mnemonic_underline`), Alt with a title's letter opens its
    /// menu with its first row highlighted, wherever the focus is in the
    /// window, unless a popup or a dialog has it, titles sharing a letter in
    /// turn, the turn kept per letter for the whole process (kde-more.md
    /// K171, K590, K605), with the window's controls read with mnemonics
    /// ([`super::Button::mnemonics`]; `native_theme::fonts::mnemonic_in_window`), or lights a
    /// title whose menu has no rows, the focus staying where it is (K653,
    /// K654), and the open
    /// menus take their rows' letters ([`MenuBuilder::mnemonics`]). Without
    /// it a label shows as written, `&` included.
    #[must_use]
    pub fn mnemonics(mut self) -> Self {
        self.mnemonics = true;
        self
    }

    /// The titles as core's key rules see them: each its mark, enabled where
    /// the bar is, opening a menu where its menu has rows.
    fn title_items(&self) -> Vec<MnemonicItem> {
        self.menus
            .iter()
            .map(|menu| {
                let mark = qt_mnemonic(menu.title()).map(|(mark, _)| mark);
                MnemonicItem::new(mark, !self.disabled, !menu.rows().is_empty())
            })
            .collect()
    }

    /// Title `ix`'s label as shown: its marks stripped where the bar reads
    /// mnemonics.
    fn shown_title(&self, ix: usize) -> Option<SharedString> {
        let title = self.menus.get(ix)?.title();
        Some(super::mnemonic::shown(title, self.mnemonics))
    }

    /// Whether the bar is disabled ([`MenuBar::set_disabled`]).
    pub(super) fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// The titles as core's key rules see them, as of the bar's last frame
    /// ([`title_items`](Self::title_items)); none where it does not read
    /// mnemonics.
    pub(super) fn mnemonic_titles(&self) -> Rc<[MnemonicItem]> {
        self.mnemonic_titles.clone()
    }

    /// Offers the bar to its window's mnemonics
    /// (`mnemonic::offer_bar`), which open or light its titles on Alt and a
    /// letter with its menus closed, and keeps its titles' items for the
    /// keys of this frame; only where it reads mnemonics.
    fn hear_mnemonics(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.mnemonics {
            return;
        }
        self.mnemonic_titles = Rc::from(self.title_items());
        super::mnemonic::offer_bar(cx.weak_entity(), window, cx);
    }

    /// Draws no fill and no line of its own and keeps no room for the line,
    /// for a bar in an application's row that is wider than its titles and
    /// draws `menu_bar.bar`'s fill and line itself, or in a title bar, whose
    /// fill shows through.
    #[must_use]
    pub fn unfilled(mut self) -> Self {
        self.unfilled = true;
        self
    }

    /// A bar disabled or not ([`MenuBar::set_disabled`]).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Disables the bar or enables it again. A disabled bar asks its fill
    /// and every title with `DISABLED`, a title under the pointer with
    /// `HOVER` too where the theme states `menu.interaction` (kde-breeze),
    /// each dimmed by `colors.disabled_opacity` where the theme states it no
    /// disabled look, and opens no menu; one open is closed.
    pub fn set_disabled(&mut self, disabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if disabled && self.held().is_some() {
            self.close(window, cx);
        }
        if self.disabled && !disabled && self.mnemonics {
            super::mnemonic::bar_back(cx);
        }
        self.disabled = disabled;
        cx.notify();
    }

    /// The theme resolved for an inactive window
    /// (`ThemeContext::window_active` false), as
    /// [`TitleBar::inactive`](super::TitleBar::inactive) takes it: while the
    /// window is not the active one (gpui's `Window::is_window_active`) the
    /// bar is drawn from it, its titles lettered in its
    /// `menu_bar.item_label` colours, so that no value of the active window
    /// lies under the inactive bar; where it states none, the title keeps
    /// the colour it inherits, and [`menu_bar_title_unmapped`] of it names
    /// the home. Without it the bar keeps the installed theme's in either
    /// window state.
    #[must_use]
    pub fn inactive(mut self, inactive: Rc<ResolvedTheme>) -> Self {
        self.inactive = Some(inactive);
        self
    }

    /// Gives the bar the theme resolved for an inactive window
    /// ([`MenuBar::inactive`]), or takes it away, as the installed theme
    /// changes.
    pub fn set_inactive(&mut self, inactive: Option<Rc<ResolvedTheme>>, cx: &mut Context<Self>) {
        self.inactive = inactive;
        cx.notify();
    }

    /// Reports, to `observer`, the bounds each title and, while one is open,
    /// its menu's panel, rows and shortcuts were laid out at, the menu by
    /// its index among the bar's menus ([`MenuPart`]).
    pub fn part_bounds(&mut self, observer: MenuPartBounds) {
        self.parts = Some(observer);
    }

    /// Adds a menu titled `title` whose rows `f` builds at each opening.
    #[must_use]
    pub fn menu(
        mut self,
        title: impl Into<SharedString>,
        f: impl Fn(MenuBuilder) -> MenuBuilder + 'static,
    ) -> Self {
        self.menus.push(BarMenu::Built(title.into(), Rc::new(f)));
        self
    }

    /// The open menu's index and entity.
    pub fn open_menu(&self) -> Option<(usize, &Entity<Menu>)> {
        self.open.as_ref().map(|(ix, menu, _)| (*ix, menu))
    }

    /// The number of menus the bar holds.
    pub fn len(&self) -> usize {
        self.menus.len()
    }

    /// Whether the bar holds no menu.
    pub fn is_empty(&self) -> bool {
        self.menus.is_empty()
    }

    /// The title of menu `ix`.
    pub fn title_of(&self, ix: usize) -> Option<&SharedString> {
        self.menus.get(ix).map(BarMenu::title)
    }

    /// Opens menu `ix`, its first row highlighted where `by_key`; a disabled
    /// bar opens none. A menu with no rows opens nothing: its title is lit.
    pub fn open(&mut self, ix: usize, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        let Some((rows, title)) = self.menus.get(ix).map(|m| (m.rows(), m.title().clone())) else {
            return;
        };
        if rows.is_empty() {
            // An empty title of WinUI 3's opens nothing (windows.md E55).
            if !title_focuses(cx) {
                self.light(ix, window, cx);
            }
            return;
        }
        // The bar's own focus came from a menu: the focus before it stays
        // the one handed back, or the bar's own where none was (a second
        // click on the title leaves the bar holding it, K636).
        if self.open.is_none() {
            if !self.focus.is_focused(window) {
                self.restore = window.focused(cx);
            } else if self.restore.is_none() {
                self.restore = Some(self.focus.clone());
            }
        }
        let restore = self.restore.clone();
        let parts = self.parts.clone();
        let bar_at = (self.bar_at.clone(), self.titles_at.clone());
        let mnemonics = self
            .mnemonics
            .then(|| Rc::from(self.title_items().as_slice()));
        let title = self.shown_title(ix).unwrap_or(title);
        let title_held = self.title_held.clone();
        let title_focus = gtk(cx).then(|| self.focus.clone());
        let menu = cx.new(|cx| {
            let mut menu = Menu::with(rows, cx.focus_handle(), restore, None, 0);
            menu.title_held = Some(title_held);
            menu.title_focus = title_focus;
            menu.keyed = by_key;
            if let Some(row) = menu.current_at_opening(by_key, cx) {
                menu.highlighted = Some(row);
            }
            if mnemonics.is_some() {
                menu.mnemonics = mnemonics;
            }
            menu.parts = parts.map(|observer| (ix, observer));
            menu.spared = Some(bar_at);
            menu.label = Some(title);
            menu.popover = Some(GlobalState::register_deferred_popover(cx));
            menu
        });
        menu.read(cx).focus.clone().focus(window, cx);
        let dismissed = cx.subscribe_in(
            &menu,
            window,
            move |this, _, _: &DismissEvent, window, cx| {
                if this.open.as_ref().is_some_and(|(at, ..)| *at == ix) {
                    this.let_menu_go(cx);
                    // The title that had the focus before has it again, and
                    // GNOME's whose row ran ([`Menu::choose`]).
                    if title_focuses(cx) && this.focus.is_focused(window) {
                        this.lit = Some(ix);
                    }
                }
                cx.notify();
            },
        );
        let moved = cx.subscribe_in(
            &menu,
            window,
            move |this, _, event: &MenuEvent, window, cx| match event {
                MenuEvent::Neighbour(forward) => this.step(ix, *forward, window, cx),
                MenuEvent::Escaped if title_focuses(cx) => this.hold(ix, window, cx),
                MenuEvent::Escaped => this.close(window, cx),
            },
        );
        self.let_menu_go(cx);
        self.lit = None;
        self.open = Some((ix, menu, [dismissed, moved]));
        cx.notify();
    }

    /// Lights title `ix`, whose menu has no rows, with nothing under it
    /// (K555). An open menu closes, and the focus goes back where it was
    /// before the menu opened, the bar taking it where nothing had it, so the
    /// bar's keys reach it (K557, K568); with none open the focus stays
    /// where it is and the bar takes no key (K555, K556, K567).
    pub(super) fn light(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_some() {
            self.let_menu_go(cx);
            match &self.restore {
                Some(focus) => focus.focus(window, cx),
                None => self.focus.focus(window, cx),
            }
        }
        self.lit = Some(ix);
        cx.notify();
    }

    /// Escape in title `ix`'s menu under WinUI 3's rules, or a step onto one
    /// with no rows: the open menu closes and the focus is the title's
    /// (windows-rows.md W-76, windows.md E116), which is ringed while
    /// it has it, and whose keys [`MenuBar::title_key`] takes. So does
    /// GNOME's (gnome-rows.md GN-89.24).
    fn hold(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.let_menu_go(cx);
        self.lit = Some(ix);
        self.focus.focus(window, cx);
        cx.notify();
    }

    /// A key on WinUI 3's focused title `lit` (windows.md E55): Down, Enter
    /// and Space open its menu, Left and Right go to the next title, round
    /// the ends and turned right to left. Escape, which is not measured,
    /// hands the focus back where a menu took it from elsewhere. On GNOME's
    /// Up opens the menu too, Left and Right are not turned, and Escape does
    /// nothing (gnome-rows.md GN-89.18, GN-89.23, GN-89.24); nor does Enter
    /// or Space still held since it ran an item, whose title then has the
    /// focus. Whether the title took the key.
    fn title_key(
        &mut self,
        lit: usize,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = event.keystroke.key.as_str();
        let count = self.menus.len();
        let gtk = gtk(cx);
        let forward = (key == "right") != (LayoutDirection::global(cx).is_rtl() && !gtk);
        match key {
            "enter" | "space" if gtk && event.is_held => {}
            "down" | "enter" | "space" => self.open(lit, true, window, cx),
            "up" if gtk => self.open(lit, true, window, cx),
            "escape" if gtk => {}
            "left" | "right" => {
                let on = if forward { 1 } else { count.saturating_sub(1) };
                self.lit = lit.saturating_add(on).checked_rem(count);
                cx.notify();
            }
            "escape" if self.restore.as_ref().is_some_and(|had| *had != self.focus) => {
                self.close(window, cx);
            }
            _ => return false,
        }
        true
    }

    /// F10 pressed in the window: the first title of GNOME's bar takes the
    /// focus, and nothing opens (gnome-rows.md GN-89.22), where no popup has
    /// the focus, no dialog is open and the application binds nothing to the
    /// key. Whether the bar took it.
    fn f10(&mut self, stroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let here = stroke.key == "f10" && !stroke.modifiers.modified();
        if !here || !gtk(cx) || self.disabled || self.is_empty() || self.open.is_some() {
            return false;
        }
        if keys::within(keys::POPUP, window)
            || super::overlay::modal_shown(window, cx)
            || super::mnemonic::shortcuts_on(stroke, window, cx) > 0
        {
            return false;
        }
        // On a title it does nothing (GN-89.23).
        if !self.focus.is_focused(window) {
            self.restore = window.focused(cx);
            self.hold(0, window, cx);
        }
        true
    }

    /// Hears F10 in the window as long as the bar is drawn
    /// ([`MenuBar::f10`]), before what has the focus does.
    fn hear_f10(&self, window: &mut Window, cx: &mut Context<Self>) {
        let bar = cx.weak_entity();
        let id = ("native-menu-bar-f10", cx.entity_id());
        window.use_keyed_state(id, cx, move |window, cx| {
            let of = window.window_handle();
            App::intercept_keystrokes(cx, move |event, window, cx| {
                let taken = window.window_handle() == of
                    && bar
                        .update(cx, |bar, cx| bar.f10(&event.keystroke, window, cx))
                        .unwrap_or(false);
                if taken {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            })
        });
    }

    /// The title the bar holds open: its menu's, or one lit with none.
    fn held(&self) -> Option<usize> {
        self.open.as_ref().map(|(ix, ..)| *ix).or(self.lit)
    }

    /// Closes the open menu under its title.
    fn let_menu_go(&mut self, cx: &mut Context<Self>) {
        if let Some((ix, menu, _)) = self.open.take() {
            menu.update(cx, |menu, cx| menu.leave(cx));
            self.leaving.add(menu, ix, cx);
        }
    }

    /// Opens the menu next to `from`, wrapping. With nothing focused before
    /// the menus opened, the bar takes the focus to be handed back: after
    /// such a step Escape leaves the bar holding it, idle, and a title a
    /// click lights then takes the bar's keys (K629, K634, K635). A title
    /// of WinUI 3's with no rows takes the focus, nothing open (windows.md
    /// E116).
    fn step(&mut self, from: usize, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.restore.is_none() {
            self.restore = Some(self.focus.clone());
        }
        let count = self.menus.len();
        let next = if forward {
            from.saturating_add(1).checked_rem(count)
        } else {
            from.saturating_add(count.saturating_sub(1))
                .checked_rem(count)
        };
        let Some(next) = next else {
            return;
        };
        let empty = self.menus.get(next).is_some_and(|m| m.rows().is_empty());
        if empty && title_focuses(cx) {
            self.hold(next, window, cx);
        } else {
            self.open(next, true, window, cx);
        }
    }

    /// Closes the open menu, or lets the lit title go, and hands the focus
    /// back: under WinUI 3's rules to the same title where a title had it
    /// (windows.md E116), and under GNOME's, where it is not measured.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.held().filter(|_| title_focuses(cx));
        self.let_menu_go(cx);
        self.lit = None;
        if let Some(focus) = self.restore.take() {
            focus.focus(window, cx);
        }
        if self.focus.is_focused(window) {
            self.lit = title;
        }
        cx.notify();
    }

    /// Title `ix`'s label with the line under its mark, where the bar reads
    /// mnemonics (`mnemonic::line_under`, a title's: antialiased, K612,
    /// K671).
    fn title_line(&self, ix: usize, cx: &App) -> Option<AnyElement> {
        #[cfg(all(
            feature = "system-fonts",
            any(target_os = "linux", target_os = "freebsd")
        ))]
        {
            let title = self.menus.get(ix).filter(|_| self.mnemonics)?.title();
            super::mnemonic::line_under(title, MnemonicLineHost::MenuBarTitle, cx)
        }
        #[cfg(not(all(
            feature = "system-fonts",
            any(target_os = "linux", target_os = "freebsd")
        )))]
        {
            let title = self.menus.get(ix).filter(|_| self.mnemonics)?.title();
            super::mnemonic_line::under(title, cx)
        }
    }

    /// Title `ix` at `state` under `r`. A padding side `r` states none of for
    /// a title is a menu row's, `menu.item(NONE)`'s, then gpui-component's.
    /// Where `r` states no look of a title in any state, its look is a menu
    /// row's at that state ([`titles_look_as_rows`]), dimmed as a disabled
    /// row is. Where the one it takes states no fill hovered or open,
    /// gpui-component's own stays (0.8.0 spec §10, rule 0): its menu titles'
    /// ghost Button's, with the text it gives each where `r` states none
    /// (`button/button.rs`, `ButtonVariant::hovered` and `selected`).
    fn title(
        &self,
        ix: usize,
        state: WidgetState,
        r: Option<&ResolvedTheme>,
        font: Option<&LabelFont>,
        rem: Pixels,
        cx: &App,
    ) -> Option<gpui::Div> {
        let title = self.shown_title(ix)?;
        // With an id, as a text takes its colour in layout, where gpui knows
        // a group's hover only from the state such an element keeps
        // (`elements/div.rs`, `Interactivity::compute_style_internal`).
        let text = match font {
            Some(font) => font.text(),
            None => div().text_sm(),
        }
        .id(("native-menu-title-label", ix))
        .debug_selector(|| "native-menu-title-label".into())
        .child(match self.title_line(ix, cx) {
            Some(underlined) => underlined,
            None => title.into_any_element(),
        });
        let t = cx.theme();
        let open = state == WidgetState::OPEN;
        let disabled = state.contains(WidgetState::DISABLED);
        let hovered = if open {
            state
        } else {
            state | WidgetState::HOVER
        };
        let (kit_fill, kit_text): (gpui::Background, Hsla) = if open {
            (t.tokens.secondary_active.into(), t.secondary_foreground)
        } else {
            let accent: gpui::Background = t.tokens.accent.into();
            let fill = if t.mode.is_dark() {
                accent.opacity(KIT_TITLE_DARK_ALPHA)
            } else {
                accent
            };
            (fill, t.accent_foreground)
        };
        let filled = |fill: gpui::Background, radius: Pixels| {
            let kit = div().absolute().top_0().left_0().size_full();
            let kit = kit.rounded(radius);
            if open {
                kit.bg(fill)
            } else {
                kit.group_hover(TITLE_GROUP, move |kit| kit.bg(fill))
            }
        };
        let Some(r) = r else {
            return Some(
                div()
                    .relative()
                    .px(rems(KIT_TITLE_PADDING_X))
                    .py(rems(KIT_TITLE_PADDING_Y))
                    .when(!disabled, |title| title.child(filled(kit_fill, t.radius)))
                    .child(
                        text.relative()
                            .when(open, |text| text.text_color(kit_text))
                            .when(!open && !disabled, |text| {
                                text.group_hover(TITLE_GROUP, move |s| s.text_color(kit_text))
                            }),
                    ),
            );
        };
        let bar = &r.menu_bar;
        let row = r.menu.item(WidgetState::NONE);
        let as_row = titles_look_as_rows(r);
        let item = |state| match as_row {
            true => r.menu.item(state),
            false => bar.item(state),
        };
        let label = |state| {
            Dim::of(r).label(state, |state| match as_row {
                true => r.menu.item_label(state),
                false => bar.item_label(state),
            })
        };
        // A disabled menu row does not answer the pointer, a disabled title
        // of the bar's own look only where the theme states Qt's menus.
        let hovered = if disabled && (as_row || Toolkit::menu(r) != Some(Toolkit::Qt)) {
            state
        } else {
            hovered
        };
        // A disabled title has no gpui-component fill to keep: its ghost
        // Button does not answer the pointer disabled.
        let stated = disabled
            || matches!(
                crate::state_fill_of(&item(hovered), "menu_bar.item"),
                Ok(Some(_))
            );
        let radius = crate::radius_of(&item(WidgetState::NONE)).map_or(t.radius, px);
        let drawn = |state| Dim::of(r).part(state, item);
        let parts = super::FrameParts {
            rest: drawn(state),
            hovered: drawn(hovered),
            pressed: drawn(hovered),
        };
        let frame = PartFrame::answering(("native-menu-title-frame", ix), &parts, "menu_bar.item")
            .ok()
            .map(|f| f.absolute().top_0().left_0().size_full());
        // From rest, so that no state changes the title's size; a side the
        // bar states none of is a menu row's.
        let mut room = [
            KIT_TITLE_PADDING_Y,
            KIT_TITLE_PADDING_X,
            KIT_TITLE_PADDING_Y,
            KIT_TITLE_PADDING_X,
        ]
        .map(|side| side * f32::from(rem));
        for (side, stated) in room.iter_mut().zip(crate::padding_of(&row)) {
            *side = stated.unwrap_or(*side);
        }
        let [top, right, bottom, left] =
            padding_inside(&bar.item(WidgetState::NONE), room, "menu_bar.item").map(px);
        // On gpui-component's fill, its own text unless the theme states one
        // for the state; an open title in a menu row's look keeps its text at
        // rest there, as a selected ghost Button does.
        let text_at = |state: WidgetState| {
            if stated || state == WidgetState::NONE {
                return crate::text_color_of(&label(state));
            }
            let rest = || crate::text_color_of(&label(WidgetState::NONE)).filter(|_| open);
            crate::state_text_color_of(&label(state))
                .or_else(|| rest().filter(|_| as_row))
                .or(Some(kit_text))
        };
        let rest_text = text_at(state);
        let hover_text = if disabled {
            crate::state_text_color_of(&label(hovered)).or(rest_text)
        } else {
            text_at(hovered)
        };
        let dim = item_opacity(r, state, label);
        Some(
            div()
                .relative()
                .pt(top)
                .pb(bottom)
                .pr(right)
                .pl(left)
                .when(!stated, |title| title.child(filled(kit_fill, radius)))
                .children(frame)
                .child(
                    at_opacity(text, dim)
                        .relative()
                        .when_some(rest_text, |t, c| t.text_color(c))
                        .when_some(hover_text, |t, c| {
                            t.group_hover(TITLE_GROUP, move |s| s.text_color(c))
                        }),
                ),
        )
    }
}

/// The homes of a title's own focus indicator.
const RING: super::RingHomes = super::RingHomes {
    kind: "menu_bar.item(FOCUSED).focus.kind",
    stroke: "menu_bar.item(FOCUSED).focus.stroke.color",
    inner_stroke: "menu_bar.item(FOCUSED).focus.inner_stroke.color",
    corners: "menu_bar.item(FOCUSED).focus.corners",
    offset: "menu_bar.item(FOCUSED).focus.offset",
};

/// The group a title's text takes its hovered colour from.
const TITLE_GROUP: &str = "native-menu-title";

/// Whether a menu bar's titles take the look of a menu's rows, `menu.item`'s
/// fill, line and corners and `menu.item_label`'s colour at each state:
/// where `r` states none of these of a title in any state (a padding is no
/// look). Where it states any, what it leaves out is one it does not know
/// (core's `OsColors::kde_header_unread`), and no row's stands in.
fn titles_look_as_rows(r: &ResolvedTheme) -> bool {
    let look = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    let bar = &r.menu_bar;
    [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::OPEN,
        WidgetState::PRESSED,
        WidgetState::DISABLED,
    ]
    .into_iter()
    .all(|state| {
        !bar.item(state).stated.intersects(look)
            && crate::text_color_of(&bar.item_label(state)).is_none()
    })
}

/// The homes of `r`'s menu-bar titles' colours it leaves unstated, which a
/// [`MenuBar`] drawn from `r` (the installed theme, or the one
/// [`MenuBar::inactive`] gives it in an inactive window) letters in the
/// colour a title inherits, no colour standing in: a title's text at rest,
/// `menu_bar.item_label(NONE).color`, and a disabled one's,
/// `menu_bar.item_label(DISABLED).color` (core's `OsColors::kde_header_unread`,
/// a Header text the reader could not read, and in an inactive window an
/// inactive Header text that differs from the active one). Empty where `r`
/// states both, and where the titles take a menu row's look, whose
/// `menu.item_label` states them.
#[must_use]
pub fn menu_bar_title_unmapped(r: &ResolvedTheme) -> Vec<crate::Unmapped> {
    [
        (WidgetState::NONE, "menu_bar.item_label(NONE).color"),
        (WidgetState::DISABLED, "menu_bar.item_label(DISABLED).color"),
    ]
    .into_iter()
    .filter(|&(state, _)| {
        let label = if titles_look_as_rows(r) {
            r.menu.item_label(state)
        } else {
            r.menu_bar.item_label(state)
        };
        crate::text_color_of(&label).is_none()
    })
    .map(|(_, home)| crate::Unmapped(home))
    .collect()
}

impl Render for MenuBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.hear_mnemonics(window, cx);
        if super::popup::leaving() {
            self.let_menu_go(cx);
        }
        let rem = window.rem_size();
        let inactive = self
            .inactive
            .as_ref()
            .filter(|_| !window.is_window_active());
        let theme = ThemeSource::of(cx).map(|ThemeSource::Next(r)| match inactive {
            Some(inactive) => ResolvedTheme::clone(inactive),
            None => r.clone(),
        });
        // WinUI 3's title is lit by the focus alone ([`MenuBar::hold`]),
        // and the bar is one stop of Tab, which finds its first title
        // (windows.md E116; which one is not read). GNOME's is too, but no
        // stop of Tab (gnome-rows.md GN-89.23).
        let (winui, focuses) = (winui(cx), title_focuses(cx));
        // A press on a title whose release never came is over.
        let lost = gtk(cx).then(|| {
            self.hear_f10(window, cx);
            let held = self.title_held.clone();
            let id = ("native-menu-bar-lost", cx.entity_id());
            super::list_select::losses(id, window, cx, move |_| held.set(false))
        });
        let focused = focuses && !self.disabled && self.focus.is_focused(window);
        if focuses && self.lit.is_some() && !focused {
            self.lit = None;
            self.restore = None;
        } else if focused && self.held().is_none() && !self.is_empty() {
            self.lit = Some(0);
            // Where the focus was before an earlier menu is no longer news.
            self.restore = None;
        }
        // Drawn at rest in the focus ring (windows-rows.md W-76).
        let open = if focuses {
            self.open.as_ref().map(|(ix, ..)| *ix)
        } else {
            self.held()
        };
        let key = ("native-menu-bar-focus", cx.entity_id());
        let ring = super::focus_seen(key, focused, window, cx)
            .zip(theme.as_ref())
            .and_then(|(by_key, r)| {
                ThemeSource::Next(r).ring(
                    by_key,
                    super::OwnTrigger::KeyboardOnly,
                    |r, state| r.menu_bar.item(state),
                    RING,
                )
            });
        let lit = self.lit;
        let count = self.menus.len();
        self.titles_at.borrow_mut().resize(count, None);
        let font = theme.as_ref().and_then(|r| {
            let title = font_over(
                &r.menu_bar.item_label(WidgetState::NONE),
                &r.menu.item_label(WidgetState::NONE),
            );
            let line = r.typography.line_height_multiplier;
            LabelFont::of(&title, line, "menu_bar.item_label").ok()
        });
        let mut titles: Vec<AnyElement> = Vec::with_capacity(count);
        let disabled = self.disabled;
        for ix in 0..count {
            let state = if disabled {
                WidgetState::DISABLED
            } else if open == Some(ix) {
                WidgetState::OPEN
            } else {
                WidgetState::NONE
            };
            let Some(title) = self.title(ix, state, theme.as_ref(), font.as_ref(), rem, cx) else {
                continue;
            };
            let titles_at = self.titles_at.clone();
            let record = recorder(move |bounds| {
                if let Some(slot) = titles_at.borrow_mut().get_mut(ix) {
                    *slot = Some(bounds);
                }
            });
            let reported = self
                .parts
                .clone()
                .map(|observer| reporter(observer, MenuPart::Title(ix)));
            let name = self.shown_title(ix);
            let title = div()
                .id(("native-menu-title", ix))
                .debug_selector(move || format!("native-menu-title-{ix}"))
                .group(TITLE_GROUP)
                .relative()
                .role(Role::MenuItem)
                .when_some(name, |t, name| t.aria_label(name))
                .child(title)
                .child(record)
                .children(reported)
                .when(!disabled, |title| {
                    title
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                window.prevent_default();
                                cx.stop_propagation();
                                // A lit title stays lit at a press (K556);
                                // WinUI 3's, which has the focus alone,
                                // opens (windows.md E55), and GNOME's.
                                if lit == Some(ix) && !focuses {
                                    return;
                                }
                                this.title_held.set(true);
                                if open == Some(ix) && lit != Some(ix) {
                                    this.close(window, cx);
                                } else {
                                    this.open(ix, false, window, cx);
                                }
                            }),
                        )
                        .on_hover(cx.listener(move |this, hovered: &bool, window, cx| {
                            // WinUI 3's only while a menu is open (E55), and
                            // GNOME's (gnome-rows.md GN-89.22).
                            let by = this.held().filter(|_| this.open.is_some() || !focuses);
                            if *hovered && by.is_some_and(|held| held != ix) {
                                this.open(ix, false, window, cx);
                            }
                        }))
                });
            let title = match ring.filter(|_| lit == Some(ix)) {
                Some(ring) => {
                    let part = theme.as_ref().map(|r| match titles_look_as_rows(r) {
                        true => r.menu.item(WidgetState::NONE),
                        false => r.menu_bar.item(WidgetState::NONE),
                    });
                    let radius = part.as_ref().and_then(crate::radius_of);
                    let radius = radius.map_or(cx.theme().radius, px);
                    ring.draw(title.rounded(radius), window)
                }
                None => title,
            };
            titles.push(A11yDisabled::new(title, disabled).into_any_element());
        }
        // Where the theme states it, the menu's place against its title
        // (`menu_bar.menu_offset`, kde-more.md K810): its leading edge that
        // far from the title's, mirrored right to left, and its top that far
        // below the title's bottom; else gpui-base's own place.
        let offset = theme.as_ref().and_then(|r| r.menu_bar.menu_offset);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let under = |ix: usize| {
            let title = self.titles_at.borrow().get(ix).copied().flatten()?;
            let positioner = match offset {
                Some([along, down]) => {
                    let along = if rtl { -along } else { along };
                    let moved = Bounds {
                        origin: gpui::point(px(f32::from(title.origin.x) + along), title.origin.y),
                        ..title
                    };
                    Positioner::side(moved).offset(px(down))
                }
                None => Positioner::side(title),
            };
            Some(
                positioner
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .margin(px(VIEWPORT_MARGIN)),
            )
        };
        let popups: Vec<AnyElement> = self
            .leaving
            .shown(cx)
            .into_iter()
            .filter_map(|(menu, ix)| Some(vanishing_by(menu, under(ix)?, cx)))
            .chain(
                self.open
                    .as_ref()
                    .and_then(|(ix, menu, _)| Some(popup_by(menu.clone(), under(*ix)?, cx))),
            )
            .collect();
        // At the bar's corner, not centred in its row: gpui rounds each part
        // of a menu at the place it is laid out at.
        let popups =
            (!popups.is_empty()).then(|| div().absolute().top_0().left_0().children(popups));
        let at = if disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let part = theme
            .as_ref()
            .map(|r| Dim::of(r).part(at, |s| r.menu_bar.bar(s)));
        // Its fill and its line, the line outside the titles and their
        // padding (adwaita's 1 px along the bar's bottom row, GN-48).
        let framed = part.as_ref().filter(|_| !self.unfilled).and_then(|part| {
            let frame = PartFrame::new(part, "menu_bar.bar").ok()?;
            Some((frame, bands_inside(part, "menu_bar.bar")))
        });
        let (frame, bands) = match framed {
            Some((frame, bands)) => (Some(frame), bands),
            None => (None, [None; 4]),
        };
        let gap = theme.as_ref().and_then(|r| r.menu_bar.item_gap);
        // The room round the titles, each side where the theme states it
        // (`menu_bar.bar`'s padding: kde-breeze 0, the first title at the
        // bar's corner, kde-more.md K809; adwaita 0, gnome-black-box.md
        // GN-48), inside the line.
        let mut room = part.as_ref().map(crate::padding_of).unwrap_or_default();
        for (side, band) in room.iter_mut().zip(bands) {
            if let Some(band) = band {
                *side = Some(side.unwrap_or_default() + band);
            }
        }
        let [pad_top, pad_right, pad_bottom, pad_left] = room;
        // The bar's focus, in an element of no size that a press cannot
        // reach.
        let toolkit = theme.as_ref().and_then(Toolkit::menu);
        let answers = matches!(toolkit, Some(Toolkit::Qt | Toolkit::WinUi | Toolkit::Gtk));
        let focus = self.focus.clone().tab_stop(winui && !disabled && count > 0);
        let own_focus = div()
            .absolute()
            .track_focus(&focus)
            .when(answers, |bar| bar.key_context(keys::MENU_BAR));
        let own_focus = if !answers {
            own_focus
        } else {
            own_focus.on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                let Some(lit) = this.lit.filter(|_| !key.modifiers.modified()) else {
                    return;
                };
                if focuses {
                    if this.title_key(lit, event, window, cx) {
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                    return;
                }
                let bar_key = match key.key.as_str() {
                    "left" => BarKey::Left,
                    "right" => BarKey::Right,
                    "down" => BarKey::Down,
                    "enter" => BarKey::Return,
                    "escape" => BarKey::Escape,
                    // K568: they do nothing.
                    "up" | "space" => {
                        window.prevent_default();
                        cx.stop_propagation();
                        return;
                    }
                    _ => return,
                };
                let direction = if LayoutDirection::global(cx).is_rtl() {
                    Direction::Rtl
                } else {
                    Direction::Ltr
                };
                let titles = this.title_items();
                match menu_bar_key_on_lit_title(&titles, lit, true, direction, bar_key) {
                    Some(MenuBarAction::OpenTitle(next)) => {
                        if this.restore.is_none() {
                            this.restore = Some(this.focus.clone());
                        }
                        this.open(next, true, window, cx);
                    }
                    Some(MenuBarAction::Unlight) => this.close(window, cx),
                    _ => return,
                }
                window.prevent_default();
                cx.stop_propagation();
            }))
        };
        let bar_at = self.bar_at.clone();
        // The button let go anywhere, once the row under it heard it.
        let let_go = |held: Rc<Cell<bool>>| {
            move |_: &MouseUpEvent, _: &mut Window, cx: &mut App| {
                let held = held.clone();
                cx.defer(move |_| held.set(false));
            }
        };
        div()
            .id("native-menu-bar")
            .on_mouse_up(MouseButton::Left, let_go(self.title_held.clone()))
            .on_mouse_up_out(MouseButton::Left, let_go(self.title_held.clone()))
            .debug_selector(|| "native-menu-bar".into())
            .role(Role::MenuBar)
            .flex()
            .flex_row_dir(cx)
            .items_center()
            .when_some(gap, |bar, gap| bar.gap(px(gap)))
            .when_some(pad_top, |bar, v| bar.pt(px(v)))
            .when_some(pad_right, |bar, v| bar.pr(px(v)))
            .when_some(pad_bottom, |bar, v| bar.pb(px(v)))
            .when_some(pad_left, |bar, v| bar.pl(px(v)))
            .relative()
            .children(frame.map(|frame| frame.absolute().top_0().left_0().size_full()))
            .child(recorder(move |bounds| bar_at.set(Some(bounds))))
            // A left press on the bar's empty part lets a lit title go, the
            // focus where it is; another button's changes nothing (probe
            // Q15, K570, K571, the right button; the middle one not
            // tried). A title takes its own press.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    // WinUI 3's goes with the focus alone, and GNOME's.
                    if !focuses && this.lit.take().is_some() {
                        this.restore = None;
                        cx.notify();
                    }
                }),
            )
            .child(own_focus)
            .children(titles)
            .children(lost)
            .children(popups)
    }
}

// ---------------------------------------------------------------------------
// The context menu
// ---------------------------------------------------------------------------

/// The open context menu of a [`NativeContextMenu`]. Elements built at one
/// line of code share it; one of them draws it ([`OpenMenu`]).
#[derive(Default)]
struct ContextState {
    menu: Option<OpenContext>,
    leaving: Leaving<(Point<Pixels>, Opened, Drawn)>,
}

/// An open context menu, where it opened (a pointer's place or, opened by
/// a key, the element's corner or a view's Menu key's point) and which
/// element draws it.
struct OpenContext {
    menu: Entity<Menu>,
    place: (Point<Pixels>, Opened, Drawn),
    _dismissed: Subscription,
}

/// Where a view's Menu key opens the menu of a [`NativeContextMenu`] round
/// the view ([`NativeContextMenu::key_menu`]): the element hands it its
/// menu each time it is drawn, and the view's Menu key opens that menu at
/// the [`KeyMenuPlace`](super::KeyMenuPlace) it computes
/// ([`super::TableSource::menu_key`]). The slot holds the element weakly:
/// one no longer drawn has no menu to open.
#[derive(Clone, Default)]
pub struct KeyMenuSlot(Rc<RefCell<Option<(WeakEntity<ContextState>, Build)>>>);

impl KeyMenuSlot {
    /// A slot no element has filled yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the menu of the element that last filled the slot, as KDE's Qt
    /// item views open it from the Menu key (kde-more.md K1185, K1186,
    /// K1218 to K1223): its top left corner at `menu.at`, in both
    /// directions; right to left where `menu.ends_at` (the pointer last
    /// seen near `menu.at`), as a menu the pointer opens at the pointer's x
    /// on `menu.at`'s line, its top right corner there (K701). The menu
    /// takes the focus and hands it back to the view when it closes.
    /// Whether an element still drawn had filled the slot, and so the menu
    /// opened.
    pub fn open(&self, menu: super::KeyMenuPlace, window: &mut Window, cx: &mut App) -> bool {
        let held = self.0.borrow().clone();
        let Some((state, build)) = held.and_then(|(state, build)| Some((state.upgrade()?, build)))
        else {
            return false;
        };
        if menu.ends_at {
            let at = gpui::point(window.mouse_position().x, menu.at.y);
            open_context(&state, &build, at, (Opened::Pointer, true), window, cx);
        } else {
            let opened = (Opened::KeyStart, true);
            open_context(&state, &build, menu.at, opened, window, cx);
        }
        true
    }
}

/// A right press on a [`NativeContextMenu`], for a table or a tree inside
/// it that stops the press: gpui-component's `DataTable` and each row of its
/// `Tree` open a menu of their own on a right press and stop it with none to
/// open too, and hand it on to component's own triggers alone
/// (`menu/context_menu.rs`, `open_menu`).
pub(super) struct PassedPress {
    state: WeakEntity<ContextState>,
    build: Build,
    at: Point<Pixels>,
    /// The table the press lies in ([`PassedPress::in_table`]).
    table: Option<EntityId>,
}

/// The right press gpui is telling, of the innermost [`NativeContextMenu`]
/// under it, until one opens its menu by it or it has been told.
#[derive(Default)]
struct Passing(Option<PassedPress>);

impl Global for Passing {}

impl PassedPress {
    /// Keeps the press at `at` on the element of `state` and `build` until
    /// it has been told, and what a table inside the element told of it.
    fn keep(
        state: &Entity<ContextState>,
        build: &Build,
        at: Point<Pixels>,
        window: &Window,
        cx: &mut App,
    ) {
        cx.default_global::<Passing>().0 = Some(Self {
            state: state.downgrade(),
            build: build.clone(),
            at,
            table: None,
        });
        // The events the press makes stand before the second of the two.
        window.defer(cx, |window, cx| {
            window.defer(cx, |_, cx| Self::forget(cx));
        });
    }

    /// Forgets the press: its menu opened, or it has been told.
    fn forget(cx: &mut App) {
        cx.default_global::<Passing>().0 = None;
    }

    /// The press told now lies in the table `table`.
    pub(super) fn in_table(table: EntityId, cx: &mut App) {
        if let Some(press) = &mut cx.default_global::<Passing>().0 {
            press.table = Some(table);
        }
    }

    /// The press told now, which a tree's row answers.
    pub(super) fn take(cx: &mut App) -> Option<Self> {
        cx.default_global::<Passing>().0.take()
    }

    /// The press told now, which the table `table` answers, where it lies
    /// in that one.
    pub(super) fn take_of(table: EntityId, cx: &mut App) -> Option<Self> {
        let passing = cx.default_global::<Passing>();
        let of = passing.0.as_ref().and_then(|press| press.table);
        if of == Some(table) {
            passing.0.take()
        } else {
            None
        }
    }

    /// Opens the menu of the element the press lies on, where it was
    /// pressed.
    pub(super) fn open(self, window: &mut Window, cx: &mut App) {
        if let Some(state) = self.state.upgrade() {
            let opened = (Opened::Pointer, false);
            open_context(&state, &self.build, self.at, opened, window, cx);
        }
    }
}

/// What the element that draws a frame's context menu holds: gpui drops it
/// with the frame's elements, so the next frame's first one takes it anew.
type Drawn = Rc<RefCell<std::rc::Weak<()>>>;

/// The layer of an open or a vanishing menu, drawn by the first element of
/// the frame that shares the menu, so rows built at one line of code show it
/// once, and it stays where it opened however the rows under it move.
struct OpenMenu {
    menu: AnyElement,
    drawn: Drawn,
    draws: Option<Rc<()>>,
}

impl Element for OpenMenu {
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
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.drawn.borrow().upgrade().is_some() {
            return;
        }
        let own = Rc::new(());
        *self.drawn.borrow_mut() = Rc::downgrade(&own);
        self.draws = Some(own);
        self.menu
            .prepaint_as_root(bounds.origin, window.viewport_size().into(), window, cx);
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
        if self.draws.is_some() {
            self.menu.paint(window, cx);
        }
    }
}

/// An element with a [`Menu`] at the pointer on a right click, and at its
/// top start corner on gpui-component's `ShowContextMenu` (Shift+F10) while
/// it or an element inside it holds the focus
/// ([`ContextMenuExt::native_context_menu`]). Where the theme places a
/// context menu as KDE's Qt does (`layout.popup_placement`
/// `PopupPlacement::GlobalRounded`) the menu opens below that point, its
/// top start corner there (its top right corner right to left, K701), and
/// above it, its bottom there, where it does not fit below (K703), slid to
/// the window's edge on its end side (K702); elsewhere its top start corner
/// lies there, the menu slid into the window.
///
/// gpui-component's `DataTable` and `Tree` stop a right press, with no menu
/// of their own too, so the element's menu opens over them by a right click
/// only where they are a table in a [`super::TablePlace`], on a row without
/// a menu of its own ([`super::TableSource::context_menu`]), and a
/// [`super::SelectingTree`].
pub struct NativeContextMenu<E> {
    id: ElementId,
    element: E,
    build: Build,
    /// Where a view's Menu key finds the menu ([`KeyMenuSlot`]).
    slot: Option<KeyMenuSlot>,
}

/// A [`Menu`] opened by a right click on an element, or by gpui-component's
/// `ShowContextMenu` key.
pub trait ContextMenuExt: IntoElement + Sized {
    /// `self` with the menu `f` builds at a right click on it, at the
    /// pointer, placed as [`NativeContextMenu`] says.
    #[track_caller]
    fn native_context_menu(
        self,
        f: impl Fn(MenuBuilder) -> MenuBuilder + 'static,
    ) -> NativeContextMenu<Self> {
        let caller = std::panic::Location::caller();
        NativeContextMenu {
            id: ElementId::CodeLocation(*caller),
            element: self,
            build: Rc::new(f),
            slot: None,
        }
    }
}

impl<E: IntoElement> ContextMenuExt for E {}

impl<E> NativeContextMenu<E> {
    /// Names the menu's state, where two such elements share a line of
    /// code (a list's rows).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Hands the menu to `slot` each time the element is drawn, where the
    /// Menu key of a view inside it opens it ([`KeyMenuSlot::open`]).
    #[must_use]
    pub fn key_menu(mut self, slot: &KeyMenuSlot) -> Self {
        self.slot = Some(slot.clone());
        self
    }
}

impl<E: IntoElement + 'static> IntoElement for NativeContextMenu<E> {
    type Element = gpui::ViewElement<Self>;

    #[track_caller]
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

/// Opens `build`'s menu at `at`, placed as `opened` says, kept in `state`;
/// `by_key` where a key opened it.
fn open_context(
    state: &Entity<ContextState>,
    build: &Build,
    at: Point<Pixels>,
    (opened, by_key): (Opened, bool),
    window: &mut Window,
    cx: &mut App,
) {
    let closed = |state: &mut ContextState, cx: &App| {
        if let Some(open) = state.menu.take() {
            state.leaving.add(open.menu, open.place, cx);
        }
    };
    let (menu, dismissed) = opened_for(state, build, by_key, closed, window, cx);
    menu.update(cx, |menu, _| menu.pressed_open = true);
    state.update(cx, |state, cx| {
        state.menu = Some(OpenContext {
            menu,
            place: (at, opened, Drawn::default()),
            _dismissed: dismissed,
        });
        cx.notify();
    });
}

/// Opens `build`'s menu for the element that keeps it in `state`, which
/// `closed` puts among the vanishing when it closes; the current row of one
/// opened `by_key` shows under WinUI 3's rules (windows.md E53). The state
/// holds the menu, so what
/// hears it close holds the state weakly: an element gone with its menu open
/// leaves neither behind.
fn opened_for<S: 'static>(
    state: &Entity<S>,
    build: &Build,
    by_key: bool,
    closed: fn(&mut S, &App),
    window: &mut Window,
    cx: &mut App,
) -> (Entity<Menu>, Subscription) {
    let menu = Menu::build(window, cx, |b| build(b));
    menu.update(cx, |menu, _| menu.keyed = by_key);
    let held = state.downgrade();
    let dismissed = window.subscribe(&menu, cx, move |_, _: &DismissEvent, _, cx| {
        if let Some(state) = held.upgrade() {
            state.update(cx, |state, cx| {
                closed(state, cx);
                cx.notify();
            });
        }
    });
    (menu, dismissed)
}

/// The context menus of one element, of which one is open at a time: a
/// [`NativeContextMenu`]'s, and those of a view's items that the view opens
/// itself ([`super::SidebarItem::context_menu`]).
#[derive(Clone)]
pub(super) struct ItemMenus(Entity<ContextState>);

impl ItemMenus {
    /// Those whose state is kept under `id`.
    pub(super) fn of(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let state = window.use_keyed_state(id, cx, |_, _| ContextState::default());
        if super::popup::leaving() {
            state.update(cx, |state, cx| {
                if let Some(open) = state.menu.take() {
                    open.menu.update(cx, |menu, cx| menu.leave(cx));
                    state.leaving.add(open.menu, open.place, cx);
                }
            });
        }
        Self(state)
    }

    /// Whether one is open, which has the focus then and hands it back.
    pub(super) fn is_open(&self, cx: &App) -> bool {
        self.0.read(cx).menu.is_some()
    }

    /// Opens `build`'s by a right press at `at`, which no element outside
    /// answers any more.
    pub(super) fn open_by_press(
        &self,
        build: &Build,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        cx.stop_propagation();
        PassedPress::forget(cx);
        open_context(&self.0, build, at, (Opened::Pointer, false), window, cx);
    }

    /// Opens `build`'s by a key, at the top start corner of `on`.
    pub(super) fn open_by_key(
        &self,
        build: &Build,
        on: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let at = if LayoutDirection::global(cx).is_rtl() {
            on.top_right()
        } else {
            on.origin
        };
        open_context(&self.0, build, at, (Opened::Corner, true), window, cx);
    }

    /// The open menu and those on their way out, to be drawn in the element.
    pub(super) fn layers(&self, cx: &App) -> Vec<AnyElement> {
        let held = self.0.read(cx);
        held.leaving
            .shown(cx)
            .into_iter()
            .map(|(menu, (at, opened, drawn))| (context_at(menu, at, false, opened, cx), drawn))
            .chain(held.menu.as_ref().map(|open| {
                let (at, opened, drawn) = open.place.clone();
                (context_at(open.menu.clone(), at, true, opened, cx), drawn)
            }))
            .map(|(menu, drawn)| {
                OpenMenu {
                    menu,
                    drawn,
                    draws: None,
                }
                .into_any_element()
            })
            .collect()
    }
}

impl<E: IntoElement + 'static> RenderOnce for NativeContextMenu<E> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menus = ItemMenus::of(self.id.clone(), window, cx);
        let layers = menus.layers(cx);
        // This element's bounds as last painted.
        let bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
        let recorded = bounds.clone();
        let record = recorder(move |own| recorded.set(Some(own)));
        if let Some(slot) = &self.slot {
            *slot.0.borrow_mut() = Some((menus.0.downgrade(), self.build.clone()));
        }
        let (by_pointer, by_key) = (self.build.clone(), self.build);
        let (kept_state, kept_build) = (menus.0.clone(), by_pointer.clone());
        let pointer_menus = menus.clone();
        div()
            .id(self.id)
            .relative()
            .child(self.element)
            .child(record)
            // An outer element's before an inner one's, whose press it is.
            .capture_any_mouse_down(move |event: &MouseDownEvent, window, cx| {
                if event.button == MouseButton::Right {
                    PassedPress::keep(&kept_state, &kept_build, event.position, window, cx);
                }
            })
            .on_mouse_down(
                MouseButton::Right,
                move |event: &MouseDownEvent, window, cx| {
                    pointer_menus.open_by_press(&by_pointer, event.position, window, cx);
                },
            )
            .on_action(
                move |_: &gpui_component::menu::ShowContextMenu, window, cx| {
                    if let Some(on) = bounds.get() {
                        menus.open_by_key(&by_key, on, window, cx);
                    }
                },
            )
            .children(layers)
    }
}

// ---------------------------------------------------------------------------
// A button's menu
// ---------------------------------------------------------------------------

/// The open menu of a button, and what hears it close.
#[derive(Default)]
pub(super) struct ButtonState {
    menu: Option<(Entity<Menu>, Subscription)>,
    leaving: Leaving<()>,
    /// Whether the last press on the button closed its menu, the release
    /// then opening none under GNOME's rules.
    closed_it: bool,
}

impl ButtonState {
    pub(super) fn is_open(&self) -> bool {
        self.menu.is_some()
    }

    /// Closes the menu where it stands, with no focus handed back.
    pub(super) fn let_go(&mut self, cx: &mut App) {
        if let Some((menu, _)) = self.menu.take() {
            menu.update(cx, |menu, cx| menu.leave(cx));
            self.leaving.add(menu, (), cx);
        }
    }
}

/// The menu of a button ([`super::Button::menu`]) as one frame has it.
#[derive(Clone)]
pub(super) struct ButtonMenu {
    state: Entity<ButtonState>,
    build: Build,
    /// The menu open in this frame.
    open: Option<Entity<Menu>>,
    /// Those closed before it that still vanish.
    leaving: Vec<(Entity<Menu>, ())>,
}

impl ButtonMenu {
    /// The menu `build` builds, its state kept under `id`.
    pub(super) fn of(id: ElementId, build: Build, window: &mut Window, cx: &mut App) -> Self {
        let state = window.use_keyed_state(id, cx, |_, _| ButtonState::default());
        if super::popup::leaving() {
            state.update(cx, |state, cx| state.let_go(cx));
        }
        Self::with(state, build, cx)
    }

    /// The menu `build` builds, kept in `state`.
    pub(super) fn with(state: Entity<ButtonState>, build: Build, cx: &App) -> Self {
        let held = state.read(cx);
        let open = held.menu.as_ref().map(|(menu, _)| menu.clone());
        let leaving = held.leaving.shown(cx);
        Self {
            state,
            build,
            open,
            leaving,
        }
    }

    pub(super) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Closes the open menu once this frame is drawn: its button takes no
    /// input any more.
    pub(super) fn close_soon(&self, window: &Window, cx: &mut App) {
        if let Some(menu) = self.open.clone() {
            window.defer(cx, move |window, cx| {
                menu.update(cx, |menu, cx| menu.dismiss(window, cx));
            });
        }
    }

    /// Whether the open menu hands the focus back to `focus`, which its
    /// button then counts as its own: a `QMenu` takes the keys while the
    /// button that opened it keeps the focus.
    pub(super) fn returns_to(&self, focus: &FocusHandle, cx: &App) -> bool {
        self.open
            .as_ref()
            .is_some_and(|menu| menu.read(cx).restore.as_ref() == Some(focus))
    }

    /// Opens the menu, `focus` focused first where the button takes the
    /// focus at a press, `by_key` where a key does; closes the one open in
    /// this frame, which a press outside it has closed already.
    pub(super) fn toggle(
        &self,
        focus: Option<&FocusHandle>,
        by_key: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(menu) = &self.open {
            menu.update(cx, |menu, cx| menu.dismiss(window, cx));
            return;
        }
        if let Some(focus) = focus {
            focus.focus(window, cx);
        }
        let closed = |state: &mut ButtonState, cx: &App| {
            if let Some((menu, _)) = state.menu.take() {
                state.leaving.add(menu, (), cx);
            }
        };
        let menu = opened_for(&self.state, &self.build, by_key, closed, window, cx);
        self.state.update(cx, |state, cx| {
            state.menu = Some(menu);
            cx.notify();
        });
    }

    /// `button` opening the menu at a press of the left button, and of
    /// Space where the theme states `menu.interaction` ([`qmenu`];
    /// `QPushButton` opens its menu at the press, K1080). Elsewhere
    /// the left press opens it as gpui-base's `Popover` does, which a
    /// gpui-component button's menu is (`popover.rs`, `on_mouse_down`: the
    /// press stopped there, the focus moving as gpui moves it), and Enter
    /// and Space open it by gpui's keyboard click ([`Self::clicked`]). Under
    /// GNOME's menus the press gives `focus` the focus and closes an open menu
    /// alone, and the release over the button opens it (gnome-rows.md
    /// GN-89.20, GN-89.25).
    pub(super) fn pressed<E: gpui::InteractiveElement>(
        &self,
        button: E,
        focus: Option<FocusHandle>,
    ) -> E {
        let (by_pointer, by_key) = (self.clone(), self.clone());
        button
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if qmenu(cx) {
                    window.prevent_default();
                } else {
                    cx.stop_propagation();
                }
                if gtk(cx) {
                    let open = by_pointer.is_open();
                    by_pointer
                        .state
                        .update(cx, |state, _| state.closed_it = open);
                    if !open {
                        if let Some(focus) = &focus {
                            focus.focus(window, cx);
                        }
                        return;
                    }
                }
                by_pointer.toggle(focus.as_ref(), false, window, cx);
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                if qmenu(cx) && key.key == "space" && !key.modifiers.modified() {
                    window.prevent_default();
                    cx.stop_propagation();
                    if !event.is_held {
                        by_key.toggle(None, true, window, cx);
                    }
                }
            })
    }

    /// What a click on the button does: one by a key or by touch opens the
    /// menu; the mouse's has opened it at its press ([`Self::pressed`]), but
    /// under GNOME's menus opens it now, unless its press closed it.
    pub(super) fn clicked(
        &self,
        focus: Option<FocusHandle>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let menu = self.clone();
        move |event, window, cx| {
            let at_release = gtk(cx) && !menu.state.read(cx).closed_it;
            if at_release || !matches!(event, ClickEvent::Mouse(_)) {
                let by_key = matches!(event, ClickEvent::Keyboard(_));
                menu.toggle(focus.as_ref(), by_key, window, cx);
            }
        }
    }

    /// `button` with the open menu under it, or over it
    /// ([`MenuBuilder::opened_at`]).
    pub(super) fn under(self, button: AnyElement) -> AnyElement {
        MenuUnder {
            button,
            menu: self.open,
            leaving: self.leaving,
            popups: Vec::new(),
        }
        .into_any_element()
    }
}

/// A button and its open menu: laid out as the button alone, the menu under
/// the button as this frame lays it out, at its start edge, over it where
/// the window has no room below (not measured), or a row of it over the
/// button ([`MenuBuilder::opened_at`]).
/// The menu is not inside the button, whose text style and opacity it would
/// take.
struct MenuUnder {
    button: AnyElement,
    menu: Option<Entity<Menu>>,
    leaving: Vec<(Entity<Menu>, ())>,
    popups: Vec<AnyElement>,
}

impl Element for MenuUnder {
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
        (self.button.request_layout(window, cx), ())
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
        self.button.prepaint(window, cx);
        let under = || {
            Positioner::side(bounds)
                .placement(Placement::Bottom)
                .align(Align::Start)
                .margin(px(VIEWPORT_MARGIN))
        };
        let corner = if LayoutDirection::global(cx).is_rtl() {
            bounds.top_right()
        } else {
            bounds.origin
        };
        let covers = |menu: &Entity<Menu>| menu.read(cx).over.is_some();
        self.popups = std::mem::take(&mut self.leaving)
            .into_iter()
            .map(|(menu, ())| {
                if covers(&menu) {
                    layer(CoveredBy::new(menu, corner))
                } else {
                    vanishing_by(menu, under(), cx)
                }
            })
            .chain(self.menu.take().map(|menu| {
                if covers(&menu) {
                    popup_at(menu, corner, false, cx)
                } else {
                    popup_by(menu, under(), cx)
                }
            }))
            .collect();
        for popup in &mut self.popups {
            popup.prepaint_as_root(bounds.origin, window.viewport_size().into(), window, cx);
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
        self.button.paint(window, cx);
        for popup in &mut self.popups {
            popup.paint(window, cx);
        }
    }
}

impl Menu {
    /// The rows in a view `cap` high at most that scrolls with no bars,
    /// under `look`'s scrollers, as `QMenu` scrolls a menu that does not
    /// fit (kde-more.md K823, K1005): the top one once the rows have
    /// scrolled, the bottom one until they reach their end, each covering
    /// the rows under it with the menu's ground. The pointer resting on one
    /// scrolls a step every [`scrollers::step_every`], and a wheel notch a
    /// step ([`Menu::scroller_step`]); a press on one goes to no row. A
    /// wheel that turns by pixels, a touchpad's, scrolls as gpui's view does
    /// (not measured).
    fn scrolled_rows(
        &self,
        look: &scrollers::ScrollersLook,
        rows: impl IntoElement,
        cap: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let depth = self.depth;
        let shown_now = |handle: &ScrollHandle| {
            let scrolled = -f32::from(handle.offset().y);
            let end = f32::from(handle.max_offset().y);
            [true, false].map(|up| scrollers::shown(scrolled, end, up))
        };
        let shown = shown_now(&self.scroll);
        let view = div()
            .id(("native-menu-scroll", depth))
            .w_full()
            .max_h(cap)
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(rows);
        let scroller = |up: bool| {
            scrollers::scroller(look, up, depth)
                .on_hover(cx.listener(move |this, hovered: &bool, window, cx| {
                    this.scroller_hovered(hovered.then_some(!up), window, cx);
                }))
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        };
        let up = shown[0].then(|| scroller(true));
        let down = shown[1].then(|| scroller(false));
        let menu = cx.entity().downgrade();
        let wheel = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    if phase != gpui::DispatchPhase::Capture || !hitbox.should_handle_scroll(window)
                    {
                        return;
                    }
                    let notches = match event.delta {
                        gpui::ScrollDelta::Lines(delta) => {
                            delta.y / super::number_field::NOTCH_LINES
                        }
                        // A notch of GPUI Fast's Windows wheel set to a
                        // screen at a time.
                        #[cfg(feature = "gpui-fast")]
                        gpui::ScrollDelta::Pages(delta) => delta.y,
                        gpui::ScrollDelta::Pixels(_) => return,
                    };
                    cx.stop_propagation();
                    if let Some(menu) = menu.upgrade() {
                        menu.update(cx, |menu, cx| menu.wheel_turned(notches, cx));
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        // The scrollers come in the frame after the one that finds the
        // rows scrolled, or at their end, otherwise than this render did.
        let handle = self.scroll.clone();
        let probe = canvas(
            move |_, window, _| {
                if shown_now(&handle) != shown {
                    window.request_animation_frame();
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_0();
        div()
            .relative()
            .child(view)
            .child(wheel)
            .children(up)
            .children(down)
            .child(probe)
            .into_any_element()
    }

    /// Scrolls the rows a step under the scrollers laid at the last render,
    /// down (`down`) or up ([`scrollers::step`]), by the rows as last
    /// painted; whether they moved.
    fn scroller_step(&mut self, down: bool) -> bool {
        let Some(laid) = self.scrollers else {
            return false;
        };
        let rows: Vec<Bounds<Pixels>> = self.rows_at.borrow().iter().flatten().copied().collect();
        let Some(first) = rows.first().map(|row| f32::from(row.top())) else {
            return false;
        };
        let spans: Vec<(f32, f32)> = rows
            .iter()
            .map(|row| {
                (
                    f32::from(row.top()) - first,
                    f32::from(row.bottom()) - first,
                )
            })
            .collect();
        let offset = self.scroll.offset();
        let scrolled = -f32::from(offset.y);
        let to = scrollers::step(
            &spans,
            scrolled,
            f32::from(self.scroll.bounds().size.height),
            f32::from(self.scroll.max_offset().y),
            laid.reach(!down),
            down,
        );
        if (to - scrolled).abs() <= f32::EPSILON {
            return false;
        }
        self.scroll.set_offset(Point::new(offset.x, px(-to)));
        true
    }

    /// The pointer came onto a scroller, the bottom one (`Some(true)`) or
    /// the top one, or left it (`None`): while it rests there the rows
    /// scroll a step every [`scrollers::step_every`], until they reach
    /// their end.
    fn scroller_hovered(
        &mut self,
        down: Option<bool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let every = ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| scrollers::step_every(r));
        self.scroller_task = down.zip(every).map(|(down, every)| {
            cx.spawn_in(window, async move |this, cx| {
                loop {
                    cx.background_executor().timer(every).await;
                    let moved = this.update_in(cx, |this, _, cx| {
                        let moved = this.scroller_step(down);
                        cx.notify();
                        moved
                    });
                    if !matches!(moved, Ok(true)) {
                        break;
                    }
                }
            })
        });
    }

    /// The wheel turned by `notches`, a positive turn towards the rows'
    /// start: a step for each whole notch, the rest kept for the next turn.
    fn wheel_turned(&mut self, notches: f32, cx: &mut Context<Self>) {
        if !notches.is_finite() {
            return;
        }
        self.turned += notches;
        let whole = self.turned.trunc();
        self.turned -= whole;
        let down = whole < 0.0;
        for _ in 0..whole.abs() as usize {
            if !self.scroller_step(down) {
                break;
            }
        }
        cx.notify();
    }

    /// Whether `at` lies on a scroller shown at the last render.
    fn on_a_scroller(&self, at: Point<Pixels>) -> bool {
        let Some(height) = self.scrollers.map(|laid| laid.height) else {
            return false;
        };
        let view = self.scroll.bounds();
        let scrolled = -f32::from(self.scroll.offset().y);
        let end = f32::from(self.scroll.max_offset().y);
        let y = f32::from(at.y);
        (scrollers::shown(scrolled, end, true) && y < f32::from(view.top()) + height)
            || (scrollers::shown(scrolled, end, false) && y >= f32::from(view.bottom()) - height)
    }
}

// A menu's rows in a popup that is no menu.
mod laid_rows;
pub(super) use laid_rows::{LaidRow, laid_rows};

// The scrollers of a menu that does not fit, under `menu.interaction`
// `QMenu`.
pub(super) mod scrollers;
