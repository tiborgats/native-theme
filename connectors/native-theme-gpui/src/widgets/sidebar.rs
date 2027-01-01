//! `Sidebar` (0.8.3 spec, the gpui part, G17): a panel of items at a
//! window's side, drawn from `sidebar.*` (K167).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, ElementId, FocusHandle, Hsla, InteractiveElement as _,
    IntoElement, KeyDownEvent, KeyboardButton, KeyboardClickEvent, ParentElement as _, Pixels,
    RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Window, canvas, div, point, prelude::FluentBuilder as _, px,
};
use gpui_base::{LayoutDirection, LogicalStyledExt as _};
use gpui_component::menu::ShowContextMenu;
use gpui_component::{ActiveTheme as _, Collapsible, Side, StyledExt as _, window_paddings};
use native_theme::{
    Color, IconStated, IconStyle, Paint, PartStated, PartStyle, ResolvedTheme, SidebarWidth,
    Stroke, StrokeSide, WidgetState,
};

use super::button::bands_inside;
use super::dim::Dim;
use super::frame::{
    FramePointer, Place, Spot, line_room, or_filled, or_rounded, padding_inside, pointer_area,
    under_pointer,
};
use super::inert::keep_focus_out;
use super::interaction::Toolkit;
use super::list_keys::{RowAsk, TypedLetters, hear_keys, leave, letter_in, letter_of};
use super::list_row::margin_of;
use super::list_select::{reveal_left, stroke_key, watched};
use super::menu::{Build, ItemMenus};
use super::table::is_menu_key;
use super::{
    A11yDisabled, BUTTON_ICON_SIZE, ButtonIcon, CurrentKey, FrameParts, LabelFont, MenuBuilder,
    PartFrame, RingHomes, ThemeSource, at_opacity, colour_at, focus_seen, item_icon_opacity,
    item_opacity, item_own_colours, scroll_area,
};
use crate::icons::OwnColours;
use crate::{Mapped, Unmapped};

/// The width where neither the theme nor the application gives one:
/// gpui-component's `Sidebar`'s (`sidebar/mod.rs`, `DEFAULT_WIDTH`).
pub const SIDEBAR_WIDTH: Pixels = px(255.);

/// A section header's height and side padding, gpui-component's `h_8` and
/// `px_2` (`sidebar/group.rs`, `SidebarItem for SidebarGroup`), which no
/// theme states.
const HEADER_HEIGHT: gpui::Rems = gpui::rems(2.);
const HEADER_PADDING: gpui::Rems = gpui::rems(0.5);

/// How strong a section header's text is where the theme states none:
/// gpui-component's (`sidebar/group.rs`).
const HEADER_OPACITY: f32 = 0.7;

/// The space between an icon and its text where the theme leaves it
/// unstated: gpui-component's `gap_x_2` (`sidebar/menu.rs`), at the
/// window's rem.
const ICON_GAP: gpui::Rems = gpui::rems(0.5);

/// An item's least height and side padding, the space between two items and
/// the panel's padding where the theme states nothing of an item at rest:
/// gpui-component's `h_7` and `p_2`, whose upper and lower part a row that
/// high leaves no room for, `gap_2` (`sidebar/menu.rs`), and `px_3`, `pt_3`
/// and `pb_3` (`sidebar/mod.rs`).
const ROW_HEIGHT: gpui::Rems = gpui::rems(1.75);
const ROW_PADDING: gpui::Rems = gpui::rems(0.5);
const ROW_GAP: gpui::Rems = gpui::rems(0.5);
const PANEL_PADDING: gpui::Rems = gpui::rems(0.75);

/// The group an item's text takes its hovered colour from.
const GROUP: &str = "native-sidebar-item";

/// The homes of `sidebar.container`'s own focus indicator.
const RING: RingHomes = RingHomes {
    kind: "sidebar.container(FOCUSED).focus.kind",
    stroke: "sidebar.container(FOCUSED).focus.stroke.color",
    inner_stroke: "sidebar.container(FOCUSED).focus.inner_stroke.color",
    corners: "sidebar.container(FOCUSED).focus.corners",
    offset: "sidebar.container(FOCUSED).focus.offset",
};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One item of a [`Sidebar`].
pub struct SidebarItem {
    label: SharedString,
    icon: Option<ButtonIcon>,
    selected: bool,
    disabled: bool,
    menu: Option<Build>,
    on_click: Option<ClickHandler>,
}

impl SidebarItem {
    /// An item saying `label`.
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            selected: false,
            disabled: false,
            menu: None,
            on_click: None,
        }
    }

    /// Whether it is disabled: drawn at its state with DISABLED, and neither
    /// a click, a key nor a typed letter chooses it or opens its menu. The
    /// keys pass over it.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its context menu, which `f` builds each time it opens: at the
    /// pointer by a press of the right button, and at the item's top start
    /// corner by Shift+F10. Where the theme states GNOME's side bar
    /// (`sidebar.interaction` `GtkListBox`) Shift+F10, and the Menu key too,
    /// open the chosen item's, wherever Control has moved the focus
    /// (gnome-rows.md GN-89.14); elsewhere Shift+F10 opens the current
    /// item's. Closed, it gives the focus back to the item that had it.
    /// gpui-component's `Sidebar`, where it stands in, opens none.
    #[must_use]
    pub fn context_menu(mut self, f: impl Fn(MenuBuilder) -> MenuBuilder + 'static) -> Self {
        self.menu = Some(Rc::new(f));
        self
    }

    /// An icon before the text. An element is not shown where
    /// gpui-component's `Sidebar` stands in, which takes an `Icon` alone.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Whether it is the chosen one.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// What a click on it, Enter and Space, and, where the theme states
    /// `sidebar.interaction`, a key that chooses it ([`Sidebar`]) do:
    /// choosing it is the application's.
    #[must_use]
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

/// The items under one header, or those before the first.
struct Section {
    label: Option<SharedString>,
    items: Vec<SidebarItem>,
}

/// A panel of items at a window's side: `sidebar.container` in a
/// [`PartFrame`], its line on the edge towards the content alone, or on the
/// sides the theme states one by one, `sidebar.width` wide, a fixed width or
/// a part of the window's within bounds, unless the
/// application sets a width, and as high as its place;
/// items that pass its height scroll inside its padding, the scroll bar at
/// the panel's edge.
///
/// Each item is a row of `sidebar.item` at its state, inset by its margin:
/// at rest, hovered, pressed, at SELECTED for the chosen one, and with
/// UNFOCUSED_VIEW while the sidebar does not have the focus, as Qt draws a
/// view's rows; over its fill, where the theme states
/// `sidebar.selection_indicator`'s at that state, a bar at its start. Its
/// text is `sidebar.item_label`'s; its icon stands
/// `sidebar.icon_inset` from the item's side, at `sidebar.item_icon`'s
/// size. Every size is the resting item's, so no state moves anything;
/// where the theme states nothing of an item at rest, as every preset but
/// kde-breeze, it has no fill there and the rows and the panel's padding
/// are laid as gpui-component's. A
/// section's header is `sidebar.section_header`, in gpui-component's look
/// where the theme states none.
///
/// The whole sidebar is one Tab stop. Where the theme leaves
/// `sidebar.interaction` unstated, a click on an item chooses it, telling
/// its handler, no other button does, and the keys are gpui-component's
/// `SidebarMenu`'s (`sidebar/menu.rs`, `navigate_menu`): Up, Down, Home and
/// End move the current item, at first the chosen one, and choose nothing;
/// Enter and Space tell its handler; none with a modifier.
///
/// Where it states GNOME's list box it answers as `AdwSidebar`
/// (gnome-rows.md GN-89.13, GN-89.14): the keys choose the item they reach,
/// Page Up and Page Down too, and past an end give the focus to the control
/// there; with Control they move the focus alone; Space, Ctrl+Space and
/// Enter choose the focused item; the focus coming back goes to the chosen
/// one; an item clicked that is shown in part is scrolled whole at once, a
/// click gives the focus as it chooses, a press dragged off its item and
/// back chooses nothing, and the other buttons move no focus; Shift+F10 and
/// the Menu key open the chosen item's menu
/// ([`SidebarItem::context_menu`]). A disabled item
/// ([`SidebarItem::disabled`]) is passed over, where `AdwSidebar`'s keys
/// choose it while the focus stays. Where it states macOS's
/// outline view Up and Down choose, End scrolls to the last item and
/// chooses nothing, a letter chooses the first item that begins with the
/// letters typed, a press chooses, and an item pressed that is shown in part
/// is scrolled whole after the theme's wait (`timings.row_reveal_wait_ms()`).
/// Where the theme says when a left press chooses its item
/// (`sidebar.selects_at_press`), at once or by the click at its release, as
/// macOS 27, that holds under every one of these.
/// Every other key is gpui-component's in both, and GNOME's click chooses at
/// its release. Where it states WinUI 3's navigation view the keys are
/// gpui-component's, a click gives the focus as it chooses, and the focus
/// coming by another way goes to the chosen item, where none is to the
/// first, by Shift+Tab to the last. What follows is KDE's page list, where
/// the theme states it (kde-breeze).
///
/// Its current item is the chosen one, as
/// KDE's page list always has its current item selected (kde-more.md
/// K278). Up, Down, Home and End move through the items of every section
/// and choose the item they reach, as a click on it does (its
/// [`SidebarItem::on_click`], told as Enter); a key that reaches no other
/// item chooses nothing. Enter and Return on the current item tell its
/// handler, told as Enter, and go on to what holds the sidebar, as KDE's
/// page list lets them go on to its dialog's default button (kde-more.md
/// K363); Space on it does nothing where it is drawn selected. Control with Space, or with a press on the current item, leaves a
/// chosen current item current and drawn unselected, the application's
/// choice unchanged, as KDE's does (K278); the next key that moves, click
/// or Control with Space or a press on it, or the application choosing
/// another item, draws it selected again, and a key that cannot move
/// leaves it unselected (K301). On a current item drawn unselected, as
/// KDE's (kde-more.md K360): Enter and Return activate it alone, telling
/// its handler and leaving it unselected; Space selects it again, through
/// its handler, told as Space. Control
/// with Space on a current item that is not chosen chooses it. After a key
/// the current item has the focus ring the theme states for `sidebar.item`,
/// by its own offset from the item's fill, none where it states none for
/// it; where it states nothing for the item, the one it states for
/// `sidebar.container`, or the theme's own where it states nothing there
/// either; a click takes it away until the next key. The current item goes back to the
/// chosen one when the application chooses another or changes how many
/// there are, and stays where it was, unselected, when the application
/// chooses none.
///
/// While the sidebar has the focus its current item takes
/// `sidebar.item_focus` at the item's state with `FOCUSED`, `FOCUS_VISIBLE`
/// too where the keys gave the focus, at rest, under the pointer and pressed
/// as the item is asked, over the item's fill: its fill and line in the
/// item's box inset by its margin, with its corners; in an item with an
/// icon the box begins the item's leading margin and padding before the
/// text, the icon outside it, as a list's current row
/// ([`super::ListRow::current`]). kde-breeze states it on an unselected
/// item alone, so it frames the current item left unselected by Control,
/// #23262a in dark; in light it shows nothing (K278).
///
/// gpui-component's `Sidebar` fixes its rows' sizes itself;
/// `geometry::sidebar` gives it the theme's width. It stands in without a
/// native theme, and where the theme states neither an item, in any state,
/// nor a panel.
pub struct Sidebar {
    id: ElementId,
    sections: Vec<Section>,
    side: Side,
    disabled: bool,
    style: StyleRefinement,
}

impl Sidebar {
    /// An empty sidebar named `id`, on the window's start side.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            sections: Vec::new(),
            side: Side::Left,
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the whole sidebar is disabled: each part is drawn at its
    /// state with DISABLED, the chosen item at DISABLED and SELECTED, and
    /// the item under the pointer with HOVER, as Qt draws a disabled view,
    /// only where the theme states `sidebar.interaction` (kde-breeze), as
    /// gpui-component's disabled item takes no hover style; where the theme
    /// states a part's look with DISABLED as without it,
    /// `colors.disabled_opacity` dims the part, an item's icon with its
    /// label.
    /// It takes no press, no wheel and no focus.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds an item, to the last section if there is one.
    #[must_use]
    pub fn item(mut self, item: SidebarItem) -> Self {
        match self.sections.last_mut() {
            Some(section) => section.items.push(item),
            None => self.sections.push(Section {
                label: None,
                items: vec![item],
            }),
        }
        self
    }

    /// Starts a section with `label` as its header; the items added after
    /// it are in it.
    #[must_use]
    pub fn section(mut self, label: impl Into<SharedString>) -> Self {
        self.sections.push(Section {
            label: Some(label.into()),
            items: Vec::new(),
        });
        self
    }

    /// The window's side it stands at, by the reading direction as
    /// gpui-component's is: `Left` is the start side, `Right` the end side.
    /// Its line is on the edge away from it.
    #[must_use]
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    fn fallback(self, window: &Window, cx: &App) -> AnyElement {
        use gpui_component::sidebar::{
            Sidebar as Upstream, SidebarGroup, SidebarMenu, SidebarMenuItem,
        };
        let faded = ThemeSource::of(cx)
            .filter(|_| self.disabled)
            .map(|ThemeSource::Next(r)| Dim::of(r));
        let sections = self.sections.into_iter().map(|section| {
            if let Some(dim) = faded {
                let row = |item: SidebarItem| FadedRow {
                    label: item.label,
                    icon: item.icon.and_then(|icon| icon.upstream().ok()),
                    selected: item.selected,
                };
                return UpstreamSection::Faded(FadedSection {
                    label: section.label,
                    rows: section.items.into_iter().map(row).collect(),
                    dim,
                });
            }
            let items = section.items.into_iter().enumerate();
            let menu = SidebarMenu::new().children(items.map(|(ix, item)| {
                // An item follows the pointer only while it is not chosen
                // (`sidebar/menu.rs`, `is_hoverable`): one that kept its id
                // when another was chosen would keep the hovered letters of
                // before until the pointer moves.
                let id = if item.selected { "chosen" } else { "item" };
                SidebarMenuItem::new(item.label)
                    .id((id, ix))
                    .active(item.selected)
                    .disable(self.disabled || item.disabled)
                    .when_some(
                        item.icon.and_then(|icon| icon.upstream().ok()),
                        |row, icon| row.icon(icon),
                    )
                    .when_some(item.on_click, |row, f| {
                        row.on_click(move |event, window, cx| f(event, window, cx))
                    })
            }));
            match section.label {
                None => UpstreamSection::Menu(Box::new(menu)),
                Some(label) => UpstreamSection::Group(SidebarGroup::new(label).child(menu)),
            }
        });
        let width = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| crate::geometry::sidebar(r, window_width(window))))
            .unwrap_or_default();
        Upstream::new(self.id)
            .side(self.side)
            .children(sections)
            .when_some(
                faded.and_then(|dim| dim.at(WidgetState::DISABLED)),
                |panel, opacity| {
                    let t = cx.theme();
                    panel
                        .bg(t.sidebar.opacity(opacity))
                        .border_color(t.sidebar_border.opacity(opacity))
                },
            )
            .refine_style(&width)
            .refine_style(&self.style)
            .into_any_element()
    }
}

/// A section as gpui-component's sidebar takes it.
#[derive(Clone)]
enum UpstreamSection {
    Menu(Box<gpui_component::sidebar::SidebarMenu>),
    Group(gpui_component::sidebar::SidebarGroup<gpui_component::sidebar::SidebarMenu>),
    Faded(FadedSection),
}

/// A disabled section in gpui-component's look (`sidebar/group.rs`,
/// `sidebar/menu.rs`) as the theme dims: under one that dims by an opacity
/// its heading and its chosen item's fill and label, which `SidebarGroup`
/// and `SidebarMenuItem` draw undimmed and take no colour for, at that
/// opacity, its other labels in the grey `SidebarMenuItem` gives a disabled
/// one; under one that dims by its colours every label in the theme's
/// disabled text's colour ([`Dim::own_label`]), but the chosen item's on
/// whose fill that could hardly be read ([`Dim::on`]).
#[derive(Clone)]
struct FadedSection {
    label: Option<SharedString>,
    rows: Vec<FadedRow>,
    dim: Dim,
}

#[derive(Clone)]
struct FadedRow {
    label: SharedString,
    icon: Option<gpui_component::Icon>,
    selected: bool,
}

impl FadedSection {
    fn drawn(self, id: ElementId, window: &Window, cx: &App) -> AnyElement {
        let t = cx.theme();
        let off = WidgetState::DISABLED;
        let opacity = self.dim.at(off);
        let chosen = {
            let filled = |colour| or_filled(PartStyle::default(), colour);
            let gpui::Rgba { r, g, b, a } = t.background.into();
            let under = Color::new(r, g, b, a);
            let panel = super::dim::filled_over(under, &filled(colour_at(t.sidebar, opacity)));
            let item = |at: WidgetState| match at.contains(WidgetState::SELECTED) {
                true => filled(t.sidebar_accent),
                false => PartStyle::default(),
            };
            let on = off | WidgetState::SELECTED;
            self.dim
                .on(on, Some(panel), item)
                .own_label(on, t.sidebar_accent_foreground)
        };
        let idle = match opacity {
            Some(_) => t.muted_foreground,
            None => self.dim.own_label(off, t.muted_foreground),
        };
        let rows = self.rows.into_iter().enumerate().map(|(ix, row)| {
            let drawn = div()
                .id(ix)
                .role(Role::TreeItem)
                .aria_label(row.label.clone())
                .aria_selected(row.selected)
                .flex()
                .flex_row_dir(cx)
                .flex_shrink_0()
                .items_center()
                .overflow_x_hidden()
                .w_full()
                .h_7()
                .p_2()
                .gap_x_2()
                .rounded(t.radius)
                .text_sm()
                .text_color(idle)
                .when(row.selected, |drawn| {
                    drawn
                        .font_medium()
                        .bg(colour_at(t.sidebar_accent, opacity))
                        .text_color(chosen)
                })
                .children(row.icon)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_start(cx)
                        .child(row.label),
                );
            A11yDisabled::new(drawn, true)
        });
        div()
            .id(id)
            .flex()
            .flex_col()
            .when_some(self.label.clone(), |group, name| {
                group.role(Role::Group).aria_label(name)
            })
            .children(
                self.label
                    .map(|label| header(None, Some(self.dim), label, window, cx)),
            )
            .child(
                div()
                    .id("menu")
                    .role(Role::Tree)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(rows),
            )
            .into_any_element()
    }
}

impl Collapsible for UpstreamSection {
    fn is_collapsed(&self) -> bool {
        match self {
            Self::Menu(menu) => menu.is_collapsed(),
            Self::Group(group) => group.is_collapsed(),
            Self::Faded(_) => false,
        }
    }

    fn collapsed(self, collapsed: bool) -> Self {
        match self {
            Self::Menu(menu) => Self::Menu(Box::new(menu.collapsed(collapsed))),
            Self::Group(group) => Self::Group(group.collapsed(collapsed)),
            Self::Faded(section) => Self::Faded(section),
        }
    }
}

impl gpui_component::sidebar::SidebarItem for UpstreamSection {
    fn render(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        use gpui_component::sidebar::SidebarItem as Upstream;
        match self {
            Self::Menu(menu) => Upstream::render(*menu, id, window, cx).into_any_element(),
            Self::Group(group) => Upstream::render(group, id, window, cx).into_any_element(),
            Self::Faded(section) => section.drawn(id.into(), window, cx),
        }
    }
}

impl Styled for Sidebar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `part`, which a theme states for a panel at the start side in its own
/// reading direction, with the lines of its left and right side changed
/// over, for one at the end side.
pub(super) fn mirrored(mut part: PartStyle) -> PartStyle {
    if let Stroke::Complex(sides) = &part.stroke {
        part.stroke = Stroke::sides(
            sides.top.clone(),
            sides.left.clone(),
            sides.bottom.clone(),
            sides.right.clone(),
            sides.align,
        );
    }
    part
}

/// `part` with a line the theme states for every side alike, the general
/// border with no word of sides, on the edge towards the content alone, the
/// left one where `left`, as gpui-component's `Sidebar` lays its line
/// (`sidebar/mod.rs`, `border_r_1`, `border_l_1`); one stated by sides stays.
fn edged(mut part: PartStyle, left: bool) -> PartStyle {
    if let Stroke::Uniform {
        width,
        color,
        align,
    } = part.stroke
    {
        let line = StrokeSide {
            width,
            paint: Paint::Solid(color),
        };
        let none = StrokeSide::default;
        let (left, right) = if left { (line, none()) } else { (none(), line) };
        part.stroke = Stroke::sides(none(), right, none(), left, align);
    }
    part
}

/// `part`, a panel the theme states nothing of, in gpui-component's fill
/// and line (`sidebar/mod.rs`, `Sidebar::render`), dimmed by `opacity`.
fn own_panel(part: PartStyle, left: bool, opacity: Option<f32>, cx: &App) -> PartStyle {
    let t = cx.theme();
    let mut part = or_filled(part, colour_at(t.sidebar, opacity));
    let gpui::Rgba { r, g, b, a } = colour_at(t.sidebar_border, opacity).into();
    part.stroke = Stroke::uniform(1.0, Color::new(r, g, b, a));
    part.stated |= PartStated::STROKE;
    edged(part, left)
}

/// What a sidebar paints, from `SidebarWidget`.
struct Look {
    container: PartStyle,
    /// Whether the theme states nothing of an item at rest: its rows, the
    /// gaps between them and the panel's padding are gpui-component's where
    /// unstated ([`ROW_HEIGHT`], [`ROW_PADDING`], [`PANEL_PADDING`]).
    own_rows: bool,
    width: Option<SidebarWidth>,
    /// `None` where the theme leaves it unstated ([`ROW_GAP`] in rows of
    /// gpui-component's sizes, else none).
    gap: Option<Pixels>,
    /// A header's font and colour, where the theme states them.
    header: Option<(LabelFont, Hsla)>,
    /// What dims a disabled one's colour the theme leaves unstated.
    faded: Option<Dim>,
    inset: Option<f32>,
    /// `None` where the theme leaves it unstated ([`ICON_GAP`]).
    icon_gap: Option<Pixels>,
    icon_room: Pixels,
    icon: Option<Pixels>,
    /// Whether `sidebar.interaction` is KDE's `KPageView` (kde-breeze's):
    /// its keys, its press rules and its wait; where it is not, a click
    /// chooses an item.
    page_view: bool,
    /// The toolkit whose rules the side bar follows, as the theme states it;
    /// `None` for gpui-component's.
    toolkit: Option<Toolkit>,
    /// Whether a left press chooses its item, not the click at its release:
    /// as the theme states it (`sidebar.selects_at_press`), else macOS's
    /// alone, as on macOS 15 and 26 (macos-rows.md MAC-57.22).
    at_press: bool,
}

impl Look {
    /// The look of a panel at `side` at `state`, `NONE` or `DISABLED`, read
    /// from right to left where `rtl`. An error where the theme states
    /// neither the panel nor an item in any state.
    fn of(r: &ResolvedTheme, side: Side, rtl: bool, state: WidgetState) -> Mapped<Self> {
        let s = &r.sidebar;
        let container = Dim::of(r).part(state, |at| s.container(at));
        let item_states = [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::SELECTED,
        ];
        if container.stated.is_empty() && item_states.iter().all(|at| s.item(*at).stated.is_empty())
        {
            return Err(Unmapped("sidebar.item"));
        }
        let container = match side {
            Side::Left => container,
            Side::Right => mirrored(container),
        };
        let container = edged(container, (side == Side::Right) != rtl);
        PartFrame::new(&container, "sidebar.container")?;
        ItemLook::of(r, WidgetState::NONE, &container)?;
        let header = Dim::of(r).label(state, |at| s.section_header(at));
        let header = if header.stated.is_empty() {
            None
        } else {
            let opacity = item_opacity(r, state, |at| s.section_header(at));
            Some((
                LabelFont::of(
                    &header,
                    r.typography.line_height_multiplier,
                    "sidebar.section_header",
                )?,
                colour_at(
                    crate::text_color(&header, "sidebar.section_header.color")?,
                    opacity,
                ),
            ))
        };
        let icon = s.item_icon(WidgetState::NONE);
        Ok(Self {
            container,
            own_rows: s.item(WidgetState::NONE).stated.is_empty(),
            width: s.width,
            gap: s.item_gap.and_then(super::length),
            header,
            faded: state.contains(WidgetState::DISABLED).then(|| Dim::of(r)),
            inset: s.icon_inset.filter(|v| v.is_finite()),
            icon_gap: s.icon_text_gap.and_then(super::length),
            icon_room: s.icon_room.and_then(super::length).unwrap_or_default(),
            icon: icon
                .stated
                .contains(IconStated::SIZE)
                .then(|| super::length(icon.size))
                .flatten(),
            page_view: Toolkit::sidebar(r) == Some(Toolkit::Qt),
            toolkit: Toolkit::sidebar(r),
            at_press: s
                .selects_at_press
                .unwrap_or(Toolkit::sidebar(r) == Some(Toolkit::AppKit)),
        })
    }
}

/// What an item paints at a state.
struct ItemLook {
    parts: FrameParts,
    /// The bar at the item's start, `sidebar.selection_indicator`.
    bar: Option<Spot>,
    /// The item at rest, whose sizes hold in every state.
    rest: PartStyle,
    colour: Hsla,
    hovered: Hsla,
    /// Pressed, under the pointer that presses it ([`FrameParts::pointed`]);
    /// a disabled item's is the hovered one.
    pressed: Hsla,
    font: LabelFont,
    /// What an icon of one colour is painted in, at the state, under the
    /// pointer and pressed: the theme's, else the text's.
    icon: Hsla,
    icon_hovered: Hsla,
    icon_pressed: Hsla,
    /// How an icon in its own colours is drawn.
    own: OwnColours,
    /// `sidebar.item_icon` at the state, and `sidebar.item_label`'s colour
    /// in the enabled item, under the pointer and pressed
    /// ([`ButtonIcon::ink`]).
    style: IconStyle,
    enabled: [Hsla; 3],
    /// What dims the label and the icon ([`item_opacity`],
    /// [`item_icon_opacity`]), whose colours above are drawn inside it
    /// ([`Dim::inside`]).
    opacity: Option<f32>,
    icon_opacity: Option<f32>,
    /// [`Dim::on`] the item at the state, under the pointer and pressed.
    dims: [Dim; 3],
}

impl ItemLook {
    /// The look of an item at `state` in `panel`, as that is drawn.
    fn of(r: &ResolvedTheme, state: WidgetState, panel: &PartStyle) -> Mapped<Self> {
        let s = &r.sidebar;
        // Where the theme states no corners, gpui-component's item's
        // (`sidebar/menu.rs`, `rounded(cx.theme().radius)`).
        let item = |at| or_rounded(s.item(at), r.layout.corner_radius);
        let answers = Toolkit::sidebar(r) == Some(Toolkit::Qt);
        let parts = if state.contains(WidgetState::DISABLED) {
            FrameParts::inert(state, answers, |at| Dim::of(r).part(at, item))
        } else {
            FrameParts::pointed(state, item)
        };
        PartFrame::answering("look", &parts, "sidebar.item")?;
        let bar = |at: WidgetState| s.selection_indicator(at);
        let bar = if state.contains(WidgetState::DISABLED) {
            FrameParts::inert(state, answers, |at| Dim::of(r).part(at, bar))
        } else {
            FrameParts::pointed(state, bar)
        };
        let bar = Spot::of(&bar, "sidebar.selection_indicator", Place::Start)?;
        let panel = super::dim::ground_of(r, [panel.clone()]);
        let dim_at = |at| Dim::of(r).on(at, panel, |at| s.item(at));
        let colour = |at| {
            let label = dim_at(at).label(at, |at| s.item_label(at));
            crate::text_color(&label, "sidebar.item_label.color")
        };
        let style = dim_at(state).mark(state, |at| s.item_icon(at), |at| s.item_label(at));
        let pointed = under_pointer(state, answers);
        let pressed = if state.contains(WidgetState::DISABLED) {
            pointed
        } else {
            pointed | WidgetState::PRESSED
        };
        let dims = [state, pointed, pressed].map(dim_at);
        let enabled = [
            colour(state.difference(WidgetState::DISABLED))?,
            colour(pointed.difference(WidgetState::DISABLED))?,
            colour(pressed.difference(WidgetState::DISABLED))?,
        ];
        let (colour, hovered, pressed) = (colour(state)?, colour(pointed)?, colour(pressed)?);
        let icon = |text| {
            if style.stated.contains(IconStated::COLOR) {
                crate::icon_color(&style)
            } else {
                crate::at_icon_opacity(&style, text)
            }
        };
        let opacity = item_opacity(r, state, |at| s.item_label(at));
        let icon_opacity = item_icon_opacity(opacity, |at| s.item_icon(at));
        let [rest, over, down] = dims;
        Ok(Self {
            parts,
            bar,
            opacity,
            icon_opacity,
            rest: s.item(WidgetState::NONE),
            icon: rest.inside(icon_opacity, icon(colour)),
            icon_hovered: over.inside(icon_opacity, icon(hovered)),
            icon_pressed: down.inside(icon_opacity, icon(pressed)),
            colour: rest.inside(opacity, colour),
            hovered: over.inside(opacity, hovered),
            pressed: down.inside(opacity, pressed),
            dims,
            font: LabelFont::of(
                &s.item_label(WidgetState::NONE),
                r.typography.line_height_multiplier,
                "sidebar.item_label",
            )?,
            own: item_own_colours(r, opacity, state, |at| s.item_icon(at)),
            style,
            enabled,
        })
    }
}

/// The item the keyboard is at, kept from one frame to the next while the
/// chosen item and the number of items stay the same.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Walk {
    /// Where a key or a click moved it; `None` at the chosen item.
    current: Option<usize>,
    /// Whether its mark is shown, where a key or a click said so since the
    /// sidebar got the focus; else as that focus came ([`focus_seen`]).
    shown: Option<bool>,
    /// Whether Control left the chosen current item unselected
    /// ([`turn_over`]).
    unselected: bool,
    /// Whether the sidebar had the focus.
    focused: bool,
    /// The chosen item and the number of items it was kept for.
    among: (Option<usize>, usize),
}

/// The wait after a press on an item, at whose end the current item is
/// scrolled into view ([`press_on_item`]).
#[derive(Default)]
struct Wait {
    /// The timer that ends it; dropped, it ends nothing.
    end: Option<gpui::Task<()>>,
    /// The scroll offsets it last saw drawn.
    seen: super::ScrollSeen,
    /// The last press in the sidebar, on the item that took it.
    last: Option<super::current_item::PressSeen>,
    /// Whether the last press made a double click, whose click then
    /// chooses nothing and tells the application nothing again.
    doubled: bool,
    /// The current item as the sidebar was last drawn.
    current: Option<usize>,
    /// The panel's paddings above and below the items, as last drawn.
    room: [f32; 2],
    /// When the last press in the sidebar was.
    at: Option<Instant>,
    /// The letters typed in it ([`Toolkit::letters_choose`]).
    letters: TypedLetters,
    /// The item the left button was last pressed on under GNOME's rules,
    /// and whether the pointer left it since, whose release then chooses
    /// nothing (gnome-rows.md GN-89.9).
    held: Option<usize>,
    strayed: bool,
}

impl Wait {
    /// A press `event` of any button anywhere in the sidebar, before an
    /// item takes it ([`press_on_item`]): it pairs with the press before
    /// it, on an item or not, or not
    /// ([`super::current_item::PressSeen::new`]).
    fn pressed(&mut self, event: &gpui::MouseDownEvent, cx: &App) {
        let now = cx.background_executor().now();
        self.at = Some(now);
        self.letters.clear();
        self.last = Some(super::current_item::PressSeen::new(
            now,
            event.position,
            event.button,
            self.last,
            &timings(cx),
        ));
        self.doubled = false;
        self.held = None;
        self.strayed = false;
    }
}

/// The theme's timings, none stated where no theme is set.
fn timings(cx: &App) -> native_theme::UiTimings {
    use crate::ActiveNativeTheme as _;
    cx.native_theme()
        .and_then(|theme| theme.resolved(cx))
        .map(|r| r.timings)
        .unwrap_or_default()
}

/// A press `event` of any button on the item `ix`: it scrolls nothing; the
/// theme's double-click interval and 100 ms later
/// (`timings.row_reveal_wait_ms()`, counted from the press) the item then
/// current is scrolled the least that shows it whole, as KDE's page list
/// does (probe Q1, K466: 477 to 530 ms after the press at 400, both faces),
/// unless a key the sidebar receives or a scroll ends the wait first; a
/// second press anew, of another button too (probe Q10, K537: left,
/// right, left within the interval three presses, the scroll after the
/// third). A press that makes a double click with the press before it
/// ([`super::current_item::PressSeen::doubled`]: the press before it
/// anywhere in the sidebar, the press after a pair a first press, probe
/// Q11, K549) starts no wait, and its click chooses nothing again:
/// Control and a double click on the current item turn it over once, as
/// KDE's views do (K446; K554); of the left button it ends the wait
/// with nothing scrolled (K465, K501, measured in a list), of the right or
/// the middle it leaves the wait the first press started (K552). The
/// sidebar has no double-click handler to tell. Where the theme states no
/// double-click distance, a double click is gpui's own count
/// ([`super::current_item::PressSeen::stated`]). None where the theme
/// states no interval.
fn press_on_item(
    (wait, scroll, places): (&gpui::Entity<Wait>, &ScrollHandle, &Places),
    ix: usize,
    event: &gpui::MouseDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let timings = timings(cx);
    let Some(length) = timings.row_reveal_wait_ms() else {
        return;
    };
    let stated = super::current_item::PressSeen::stated(&timings);
    let left = event.button == gpui::MouseButton::Left;
    let double = wait.update(cx, |wait, _| {
        wait.last = wait.last.map(|seen| seen.on((ix, 0)));
        wait.doubled = if stated {
            wait.last.is_some_and(|seen| seen.doubled())
        } else {
            event.click_count == 2
        };
        if wait.doubled && left {
            wait.end = None;
        }
        wait.doubled
    });
    if double {
        return;
    }
    let length = Duration::from_millis(u64::from(length));
    reveal_after((wait, scroll, places), length, window, cx);
}

/// The item `ix`, just clicked, scrolled whole as `toolkit`'s side bar
/// scrolls one shown in part: GNOME's at once (gnome-rows.md GN-83.22),
/// macOS's after the theme's wait, counted from the press (macos-rows.md
/// MAC-48.1), Qt's by its press alone ([`press_on_item`]).
fn show_clicked(
    toolkit: Toolkit,
    (wait, scroll, places): &(gpui::Entity<Wait>, ScrollHandle, Places),
    ix: usize,
    window: &mut Window,
    cx: &mut App,
) {
    if toolkit == Toolkit::Qt {
        return;
    }
    let now = cx.background_executor().now();
    let held = wait
        .read(cx)
        .at
        .map_or(Duration::ZERO, |at| now.saturating_duration_since(at));
    let Some(left) = reveal_left(toolkit, held, cx) else {
        return;
    };
    if left.is_zero() {
        let room = wait.read(cx).room;
        if let Some(place) = places.borrow().get(ix) {
            reveal(scroll, *place, room);
        }
    } else {
        reveal_after((wait, scroll, places), left, window, cx);
    }
}

/// Scrolls the item that is current when `length` is over the least that
/// shows it whole, unless a key the sidebar receives or a scroll ends the
/// wait first; it takes the place of a wait that runs.
fn reveal_after(
    (wait, scroll, places): (&gpui::Entity<Wait>, &ScrollHandle, &Places),
    length: Duration,
    window: &mut Window,
    cx: &mut App,
) {
    let at = super::ScrollSeen::at(Some(scroll.offset()));
    let (ended, scroll, places) = (wait.downgrade(), scroll.clone(), places.clone());
    let end = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(length).await;
        // An error is a window gone, and the wait with it.
        let _ = cx.update(|window, cx| {
            let Ok((Some(current), room)) =
                ended.update(cx, |wait, _| (wait.end.take().and(wait.current), wait.room))
            else {
                return;
            };
            if let Some(place) = places.borrow().get(current) {
                reveal(&scroll, *place, room);
            }
            window.refresh();
        });
    });
    wait.update(cx, |wait, _| {
        wait.end = Some(end);
        wait.seen = at;
    });
}

/// Control with Space or with a press on the current item `current`,
/// `chosen` the application's chosen item, `by_key` where a key: the
/// chosen item is left current and unselected, the application's choice
/// unchanged, and selected again at the second (kde-more.md K278); an item
/// not chosen is chosen by `handler`, as a click on it, `click`.
fn turn_over(
    walk: &gpui::Entity<Walk>,
    (current, chosen): (usize, Option<usize>),
    by_key: bool,
    (handler, click): (Option<ClickHandler>, &ClickEvent),
    window: &mut Window,
    cx: &mut App,
) {
    let is_chosen = chosen == Some(current);
    walk.update(cx, |walk, _| {
        walk.current = Some(current);
        walk.shown = Some(by_key);
        walk.unselected = is_chosen && !walk.unselected;
    });
    if !is_chosen && let Some(f) = handler {
        f(click, window, cx);
    }
    window.refresh();
}

/// Where each item was laid out in the last frame.
type Places = Rc<RefCell<Vec<Bounds<Pixels>>>>;

/// The rows Page Up and Page Down move in a view `view` high of rows `row`
/// high, as KDE's page list moves them: the whole rows it shows less one,
/// so none with one whole row and a part, and one with less than one whole
/// row or exactly one (probe Q1, K469: 6.19 rows, 5; probe Q6, K506 and
/// K507, both faces).
fn page_rows(view: f32, row: f32) -> usize {
    if row <= 0.0 || view <= 0.0 {
        return 0;
    }
    let shown = view / row;
    let whole = shown.floor();
    if whole < 1.0 || shown == 1.0 {
        return 1;
    }
    (whole - 1.0) as usize
}

/// [`page_rows`] for items `row` high with `gap` between two: n items and
/// the n - 1 gaps between them fit in a view `view` high where n times
/// `row + gap` fits in it and one gap more.
fn page_items(view: f32, row: f32, gap: f32) -> usize {
    page_rows(view + gap, row + gap)
}

/// The item a key that asks for the item `target`, `forward` or back, goes
/// to from `current` among items of which `off` says which are disabled: the
/// first enabled one from `target` on, past the last one the nearest before
/// it, `current` where there is none.
fn enabled_at(target: usize, forward: bool, current: usize, off: &[bool]) -> usize {
    let on = |ix: &usize| off.get(*ix) == Some(&false);
    let (ahead, short) = if forward {
        (
            (target..off.len()).find(on),
            (current..target).rev().find(on),
        )
    } else {
        ((0..=target).rev().find(on), (target..=current).find(on))
    };
    ahead.or(short).unwrap_or(current)
}

/// What a key does in a side bar of another toolkit's than Qt's.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Walked {
    /// The item it goes to, which is scrolled into view.
    target: usize,
    /// Whether that item is then the current one.
    moves: bool,
    /// Whether that item is chosen, where it is not already.
    chooses: bool,
}

/// What the key `event` does in a side bar whose items are disabled as `off`
/// says, which the key passes over ([`enabled_at`]), `current` the
/// current one and `page` the rows a page moves, as `toolkit`'s list asks
/// ([`Toolkit::row_ask`]); `None` for a key that list does not take. At an
/// end no key goes round, and one that moves nothing chooses nothing.
///
/// GNOME's (`GtkListBox`, gnome-rows.md GN-83.19, GN-89.13): the keys that
/// move choose the item they reach, with Control the focus moves alone, and
/// Space, Ctrl+Space and Enter choose the focused item; Shift changes
/// nothing. A key past an end is [`past_the_end`]'s.
/// macOS's (`NSOutlineView`, macos-rows.md F2I-3.1, F2I-3.2): Up and Down
/// choose, End scrolls to the last item and chooses nothing. WinUI 3's
/// (`NavigationView`, windows.md E45 to E47) takes none here: its keys are
/// those of gpui-component's `SidebarMenu`, which move the focus alone and
/// choose by Enter and Space.
fn walked_by(
    toolkit: Toolkit,
    event: &KeyDownEvent,
    (current, off): (usize, &[bool]),
    page: &dyn Fn() -> Option<usize>,
    cx: &App,
) -> Option<Walked> {
    let last = off.len().saturating_sub(1);
    let plain = !event.keystroke.modifiers.modified();
    let enter = toolkit
        .enter_asks()
        .filter(|_| plain && event.keystroke.key == "enter");
    let ask = match enter {
        Some(ask) => ask,
        None => {
            let (key, shift) = stroke_key(event, false, cx)?;
            if shift && toolkit != Toolkit::Gtk {
                return None;
            }
            toolkit.row_ask(key, shift)?
        }
    };
    let reached = |key| {
        let (target, forward) = match key {
            CurrentKey::Up => (current.saturating_sub(1), false),
            CurrentKey::Down => (current.saturating_add(1).min(last), true),
            CurrentKey::Home => (0, true),
            CurrentKey::End => (last, false),
            CurrentKey::PageUp => (current.saturating_sub(page().unwrap_or_default()), false),
            CurrentKey::PageDown => {
                let page = page().unwrap_or_default();
                (current.saturating_add(page).min(last), true)
            }
            _ => return current,
        };
        enabled_at(target, forward, current, off)
    };
    Some(match ask {
        RowAsk::Move(key, _) => {
            let target = reached(key);
            Walked {
                target,
                moves: true,
                chooses: target != current,
            }
        }
        RowAsk::MoveAlone(key) => Walked {
            target: reached(key),
            moves: true,
            chooses: false,
        },
        // GNOME's item is never turned back: what Ctrl+Space does on the
        // chosen one is not measured (gnome-rows.md GN-89.13). WinUI 3's
        // navigation view has no such key.
        RowAsk::TurnOver if toolkit != Toolkit::Gtk => return None,
        RowAsk::Select | RowAsk::TurnOver => Walked {
            target: current,
            moves: true,
            chooses: true,
        },
        RowAsk::ScrollToEnd => Walked {
            target: last,
            moves: false,
            chooses: false,
        },
        RowAsk::Go(..)
        | RowAsk::Choose
        | RowAsk::ChooseShifted { .. }
        | RowAsk::Step(..)
        | RowAsk::Take(_) => return None,
    })
}

/// Whether `event` is a key that moves past an end of GNOME's side bar whose
/// items are disabled as `off` says, `current` the current one, back past
/// the first enabled one where `true`: the focus then goes to the next
/// control that way and the choice stays (gnome-rows.md GN-89.13). With
/// Control, which is not measured there, it stays.
fn past_the_end(event: &KeyDownEvent, (current, off): (usize, &[bool]), cx: &App) -> Option<bool> {
    let first = off.iter().take(current).all(|off| *off);
    let last = off.iter().skip(current.saturating_add(1)).all(|off| *off);
    match stroke_key(event, false, cx)?.0 {
        CurrentKey::Up | CurrentKey::PageUp if first => Some(true),
        CurrentKey::Down | CurrentKey::PageDown if last => Some(false),
        _ => None,
    }
}

/// Scrolls `handle` by as much as brings `place` into its view, the panel's
/// paddings `above` and `below` kept free.
pub(super) fn reveal(handle: &ScrollHandle, place: Bounds<Pixels>, [above, below]: [f32; 2]) {
    let view = handle.bounds();
    let at = handle.offset();
    let (top, bottom) = (f32::from(place.top()), f32::from(place.bottom()));
    let (view_top, view_bottom) = (
        f32::from(view.top()) + above,
        f32::from(view.bottom()) - below,
    );
    // An item taller than the view stands with its top at the view's top
    // (probe Q6, K506, K507).
    let taller = bottom - top > view_bottom - view_top;
    let down = if top < view_top || taller {
        view_top - top
    } else if bottom > view_bottom {
        view_bottom - bottom
    } else {
        return;
    };
    handle.set_offset(point(at.x, px(f32::from(at.y) + down)));
}

/// The window's width without the shadow it draws itself.
fn window_width(window: &Window) -> Pixels {
    super::overlay::within(window.viewport_size(), &window_paddings(window)).width
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = if self.disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let rtl = LayoutDirection::global(cx).is_rtl();
        let look = ThemeSource::of(cx).and_then(|t| t.look(|r| Look::of(r, self.side, rtl, state)));
        let Some(mut look) = look else {
            return self.fallback(window, cx);
        };
        let in_window = f32::from(window_width(window));
        let width = look
            .width
            .and_then(|width| super::length(width.in_window(in_window)));
        if look.container.stated.is_empty() {
            let left = (self.side == Side::Right) != rtl;
            let opacity = look.faded.and_then(|dim| dim.at(state));
            look.container = own_panel(look.container, left, opacity, cx);
        }
        let rem = window.rem_size();
        let row_gap = look.gap.unwrap_or(if look.own_rows {
            ROW_GAP.to_pixels(rem)
        } else {
            px(0.)
        });
        let Ok(panel) = PartFrame::new(&look.container, "sidebar.container") else {
            return self.fallback(window, cx);
        };
        // The panel holds its line's width, and the scrolled items its
        // padding inside that, so the scroll bar stands at the panel's edge.
        let own = if look.own_rows {
            f32::from(PANEL_PADDING.to_pixels(rem))
        } else {
            0.0
        };
        let lines =
            bands_inside(&look.container, "sidebar.container").map(Option::unwrap_or_default);
        let mut padding = padding_inside(&look.container, [own; 4], "sidebar.container");
        for (side, line) in padding.iter_mut().zip(lines) {
            *side = (*side - line).max(0.0);
        }
        let [top, right, bottom, left] = padding;
        let room = [top, bottom];
        super::keys::claim(cx);
        let Self {
            id,
            sections,
            disabled,
            style,
            ..
        } = self;
        let focus = window
            .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let walk = window.use_keyed_state((id.clone(), "walk"), cx, |window, cx| {
            super::regained_focus_by_no_key(window, cx, |walk: &mut Walk| walk.shown = None);
            Walk::default()
        });
        let scroll = window
            .use_keyed_state((id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let places = window
            .use_keyed_state((id.clone(), "places"), cx, |_, _| Places::default())
            .read(cx)
            .clone();
        keep_focus_out(&focus, disabled, window, cx);
        let focused = !disabled && focus.is_focused(window);
        let by_key = focus_seen((id.clone(), "focus-visible"), focused, window, cx) == Some(true);
        let items = || sections.iter().flat_map(|section| &section.items);
        let off: Vec<bool> = items().map(|item| item.disabled).collect();
        let handlers: Vec<Option<ClickHandler>> = items()
            .map(|item| item.on_click.clone().filter(|_| !item.disabled))
            .collect();
        let count = handlers.len();
        places.borrow_mut().resize(count, Bounds::default());
        let chosen = items().position(|item| item.selected);
        let last = *walk.read(cx);
        let mut at = last;
        if at.among != (chosen, count) {
            // A choice cleared by the application leaves the current item
            // where it was, unselected (kde-more.md K278).
            let (was, counted) = last.among;
            at.current = if chosen.is_none() && counted == count {
                last.current.or(was)
            } else {
                None
            };
            at.unselected = false;
            at.among = (chosen, count);
        }
        let menus = ItemMenus::of((id.clone(), "item-menu"), window, cx);
        if !focused {
            // The focus comes back to WinUI 3's chosen item (windows.md E49),
            // and where none is chosen no item is remembered (E108); to
            // GNOME's chosen one too (gnome-rows.md GN-89.13); from an
            // item's menu to the item that had it (GN-89.14).
            if !menus.is_open(cx) {
                at.shown = None;
                if matches!(look.toolkit, Some(Toolkit::WinUi | Toolkit::Gtk)) {
                    at.current = None;
                }
            }
        } else if look.toolkit == Some(Toolkit::WinUi)
            && !last.focused
            && at.current.or(chosen).is_none()
            && by_key
            && window.modifiers().shift
        {
            at.current = off.iter().rposition(|off| !off);
        }
        at.focused = focused;
        if at != last {
            walk.update(cx, |walk, _| *walk = at);
        }
        let current = at
            .current
            .or(chosen)
            .or_else(|| off.iter().position(|off| !off))
            .unwrap_or_default();
        // GN-89.14: GNOME's the chosen item's.
        let asked = if look.toolkit == Some(Toolkit::Gtk) {
            chosen
        } else {
            Some(current)
        };
        let opens = {
            let menu = asked.and_then(|ix| {
                let item = items().nth(ix).filter(|item| !item.disabled)?;
                Some((ix, item.menu.clone()?))
            });
            let (menus, places) = (menus.clone(), places.clone());
            move |window: &mut Window, cx: &mut App| {
                let Some((ix, menu)) = &menu else {
                    return false;
                };
                let Some(on) = places.borrow().get(*ix).copied() else {
                    return false;
                };
                menus.open_by_key(menu, on, window, cx);
                true
            }
        };
        let wait = window.use_keyed_state((id.clone(), "wait"), cx, |_, _| Wait::default());
        // A scroll since the press ends the wait with nothing scrolled.
        let now = Some(scroll.offset());
        let scale = window.scale_factor();
        wait.update(cx, |wait, _| {
            wait.current = (count > 0).then_some(current);
            wait.room = room;
            if !focused {
                wait.letters.clear();
            }
            if wait.end.is_some() && wait.seen.drawn(now, scale) {
                wait.end = None;
            }
        });
        let shown = focused && at.shown.unwrap_or(by_key);
        let (_, counted) = last.among;
        let row = RowContext {
            id: &id,
            look: &look,
            focus: &focus,
            walk: &walk,
            wait: &wait,
            scroll: &scroll,
            places: &places,
            menus: &menus,
            focused,
            disabled,
            marked: shown.then_some(current),
            renumbered: counted > 0 && counted != count,
            current: (focused && count > 0).then_some(current),
            at: (current, chosen),
            unselected: at.unselected.then_some(current),
            by_key,
        };
        let letters = look.toolkit.is_some_and(Toolkit::letters_choose);
        if letters {
            let heard = wait.downgrade();
            hear_keys((id.clone(), "heard"), window, cx, move |stroke, cx| {
                if letter_in(stroke).is_none() {
                    let _ = heard.update(cx, |wait, _| wait.letters.clear());
                }
            });
        }
        let labels: Vec<Option<SharedString>> = if letters {
            items()
                .map(|item| (!item.disabled).then(|| item.label.clone()))
                .collect()
        } else {
            Vec::new()
        };
        let mut ix = 0;
        let mut groups = Vec::new();
        for section in sections {
            let mut rows = Vec::new();
            for item in section.items {
                rows.push(row.drawn(ix, item, window, cx));
                ix = ix.saturating_add(1);
            }
            let header = section
                .label
                .clone()
                .map(|label| header(look.header.as_ref(), look.faded, label, window, cx));
            groups.push(
                div()
                    .id(("section", groups.len()))
                    .flex()
                    .flex_col()
                    .when_some(section.label, |group, name| {
                        group.role(Role::Group).aria_label(name)
                    })
                    .children(header)
                    .child(div().flex().flex_col().gap(row_gap).children(rows)),
            );
        }
        let gap = f32::from(row_gap);
        let keys = {
            let (walk, scroll, places) = (walk.clone(), scroll.clone(), places.clone());
            let (wait, page_view) = (wait.clone(), look.page_view);
            let other = look.toolkit.filter(|toolkit| *toolkit != Toolkit::Qt);
            let opens = opens.clone();
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                // Any key the sidebar receives ends the wait a press
                // started, with nothing scrolled (kde-more.md K363).
                wait.update(cx, |wait, _| wait.end = None);
                let modifiers = event.keystroke.modifiers;
                let key = event.keystroke.key.as_str();
                if count == 0 {
                    return;
                }
                let click = |ix: usize, button| {
                    let place = places.borrow().get(ix).copied();
                    ClickEvent::Keyboard(KeyboardClickEvent {
                        button,
                        bounds: place.unwrap_or_default(),
                    })
                };
                let handler = |ix: usize| handlers.get(ix).cloned().flatten();
                // The rows a page moves, from the view's height, the
                // current item's and the gap between two items, none before
                // the item was laid.
                let page = || {
                    let view = f32::from(scroll.bounds().size.height) - top - bottom;
                    let row = places
                        .borrow()
                        .get(current)
                        .map(|b| f32::from(b.size.height));
                    row.map(|row| page_items(view, row, gap))
                };
                if let Some(toolkit) = other {
                    if toolkit == Toolkit::Gtk && is_menu_key(event) && opens(window, cx) {
                        cx.stop_propagation();
                        return;
                    }
                    let past = past_the_end(event, (current, &off), cx)
                        .filter(|_| toolkit == Toolkit::Gtk);
                    if let Some(back) = past {
                        cx.stop_propagation();
                        leave(back, window, cx);
                        return;
                    }
                    let typed = toolkit
                        .letters_choose()
                        .then(|| letter_of(event))
                        .flatten()
                        .map(|letter| {
                            wait.update(cx, |wait, _| wait.letters.typed(&letter, &labels))
                        });
                    let walked = match typed {
                        Some(Some(row)) => Some(Walked {
                            target: row,
                            moves: true,
                            chooses: true,
                        }),
                        // No item begins with it.
                        Some(None) => {
                            cx.stop_propagation();
                            return;
                        }
                        None => walked_by(toolkit, event, (current, &off), &page, cx),
                    };
                    // A key no row measured is gpui-component's, below.
                    if let Some(walked) = walked {
                        cx.stop_propagation();
                        let target = walked.target;
                        if walked.moves {
                            walk.update(cx, |walk, _| {
                                walk.current = Some(target);
                                walk.shown = Some(true);
                            });
                        }
                        let tells = walked.chooses && (chosen != Some(target) || key == "enter");
                        if tells
                            && !(event.is_held && target == current)
                            && let Some(f) = handler(target)
                        {
                            f(&click(target, KeyboardButton::Enter), window, cx);
                        }
                        if let Some(place) = places.borrow().get(target) {
                            reveal(&scroll, *place, room);
                        }
                        window.refresh();
                        return;
                    }
                }
                let control =
                    page_view && modifiers.secondary(cx) && modifiers.number_of_modifiers() == 1;
                if key == "space" && control {
                    cx.stop_propagation();
                    if !event.is_held {
                        let click = click(current, KeyboardButton::Space);
                        let pressed = (handler(current), &click);
                        turn_over(&walk, (current, chosen), true, pressed, window, cx);
                    }
                    return;
                }
                // Page Up and Page Down, Left and Right are the same with
                // Control as without (probe Q1, K468, K469).
                let either = matches!(key, "pageup" | "pagedown" | "left" | "right");
                if modifiers.modified() && !(either && control) {
                    return;
                }
                let last = count.saturating_sub(1);
                let (target, forward) = match key {
                    "up" => (current.saturating_sub(1), false),
                    "down" => (current.saturating_add(1).min(last), true),
                    "home" => (0, true),
                    "end" => (last, false),
                    "pageup" | "pagedown" if page_view => {
                        let Some(page) = page() else {
                            cx.stop_propagation();
                            return;
                        };
                        if key == "pageup" {
                            (current.saturating_sub(page), false)
                        } else {
                            (current.saturating_add(page).min(last), true)
                        }
                    }
                    // A list with a current item keeps Left and Right and
                    // does nothing with them (probe Q1, K468: 64 of 64), and
                    // so does gpui-component's menu without submenus.
                    "left" | "right" => {
                        cx.stop_propagation();
                        return;
                    }
                    "enter" | "space" => {
                        // KDE's Enter goes on to what holds the side bar, a
                        // dialog's default button (kde-more.md K363).
                        if key == "space" || !page_view {
                            cx.stop_propagation();
                        }
                        // Enter and Return activate the current item alone,
                        // its handler told, drawn unselected or not; KDE's
                        // Space selects an unselected one again and does
                        // nothing on a selected one (kde-more.md K360).
                        let unselected = chosen != Some(current) || walk.read(cx).unselected;
                        let tells = key != "space" || unselected || !page_view;
                        if key == "space" && unselected {
                            walk.update(cx, |walk, _| walk.unselected = false);
                        }
                        if let Some(f) = handler(current).filter(|_| tells && !event.is_held) {
                            let button = if key == "enter" {
                                KeyboardButton::Enter
                            } else {
                                KeyboardButton::Space
                            };
                            f(&click(current, button), window, cx);
                        }
                        window.refresh();
                        return;
                    }
                    _ => return,
                };
                let target = enabled_at(target, forward, current, &off);
                cx.stop_propagation();
                // A key that cannot move leaves the item as it was, unselected
                // too (kde-more.md K301).
                walk.update(cx, |walk, _| {
                    walk.current = Some(target);
                    walk.shown = Some(true);
                    walk.unselected &= target == current;
                });
                // The page list chooses the item a key reaches (K278).
                if page_view
                    && target != current
                    && let Some(f) = handler(target)
                {
                    f(&click(target, KeyboardButton::Enter), window, cx);
                }
                if let Some(place) = places.borrow().get(target) {
                    reveal(&scroll, *place, room);
                }
                window.refresh();
            }
        };
        let list = scroll_area(
            (id.clone(), "items"),
            &scroll,
            div()
                .flex()
                .flex_col()
                .w_full()
                .pt(px(top))
                .pr(px(right))
                .pb(px(bottom))
                .pl(px(left))
                .children(groups),
        )
        .of_view(&focus)
        .disabled(disabled)
        .on_panel(crate::fill_color(&look.container))
        .size_full();
        let scale = window.scale_factor();
        let [line_top, line_right, line_bottom, line_left] =
            lines.map(|width| px(line_room(width, scale)));
        let name = id.clone();
        let pressed = wait.clone();
        let root = div()
            .id(id)
            .debug_selector(move || format!("{name}"))
            .role(Role::Tree)
            .track_focus(&focus.tab_stop(count > 0 && !disabled))
            .when(!disabled, |panel| {
                panel
                    .key_context(super::keys::SIDEBAR)
                    .on_key_down(keys)
                    .on_action(move |_: &ShowContextMenu, window, cx| {
                        if !opens(window, cx) {
                            cx.propagate();
                        }
                    })
            })
            // A press on a disabled sidebar moves no focus: gpui focuses a
            // tracked element at any press whose default is not prevented.
            .when(disabled, |panel| {
                panel.capture_any_mouse_down(|_, window, _| window.prevent_default())
            })
            // Every press, on an item or not, before an item takes it
            // (`Wait::pressed`). A press on no item, under the last one or
            // on the panel's edge, gives the sidebar the focus and changes
            // nothing else, as KDE's page list (probe Q10, K538,
            // K539; K467).
            .when(look.toolkit.is_some(), |panel| {
                panel.capture_any_mouse_down(move |event, _, cx| {
                    pressed.update(cx, |wait, cx| wait.pressed(event, cx))
                })
            })
            .flex()
            .flex_none()
            .h_full()
            .w(width.unwrap_or(SIDEBAR_WIDTH))
            .child(
                panel
                    .flex_1()
                    .min_w_0()
                    .pt(line_top)
                    .pr(line_right)
                    .pb(line_bottom)
                    .pl(line_left)
                    .child(list),
            )
            .children(menus.layers(cx))
            .refine_style(&style);
        A11yDisabled::new(root, disabled).into_any_element()
    }
}

/// A section's header: `stated`, the theme's font and its colour, else
/// gpui-component's look, a disabled one's as `off` dims it.
fn header(
    stated: Option<&(LabelFont, Hsla)>,
    off: Option<Dim>,
    label: SharedString,
    window: &Window,
    cx: &App,
) -> impl IntoElement + use<> {
    let text = match stated {
        Some((font, colour)) => font.text().text_color(*colour),
        None => {
            let own = cx.theme().sidebar_foreground.opacity(HEADER_OPACITY);
            let colour = off.map_or(own, |dim| dim.own_label(WidgetState::DISABLED, own));
            div().text_xs().text_color(colour)
        }
    };
    let rem = window.rem_size();
    div()
        .flex()
        .flex_none()
        .flex_row_dir(cx)
        .items_center()
        .min_h(HEADER_HEIGHT.to_pixels(rem))
        .px(HEADER_PADDING.to_pixels(rem))
        .debug_selector(|| "native-sidebar-header".into())
        .child(text.child(label))
}

/// What every row of a sidebar is drawn with.
struct RowContext<'a> {
    id: &'a ElementId,
    look: &'a Look,
    focus: &'a FocusHandle,
    walk: &'a gpui::Entity<Walk>,
    wait: &'a gpui::Entity<Wait>,
    scroll: &'a ScrollHandle,
    places: &'a Places,
    menus: &'a ItemMenus,
    /// Whether the sidebar has the focus.
    focused: bool,
    /// Whether the sidebar is disabled.
    disabled: bool,
    /// The item a key is at, while that is shown.
    marked: Option<usize>,
    /// Whether the number of items is another than in the last frame, so that
    /// a place in the list may hold another item: no ring is on its way then.
    renumbered: bool,
    /// The current item, the one the keys act on, while the sidebar has the
    /// focus.
    current: Option<usize>,
    /// The current item, with the focus or without, and the chosen one.
    at: (usize, Option<usize>),
    /// The current item, where Control left it unselected.
    unselected: Option<usize>,
    /// Whether the keys gave the sidebar the focus.
    by_key: bool,
}

impl RowContext<'_> {
    /// The item `item`, the `ix`th of all.
    fn drawn(&self, ix: usize, item: SidebarItem, window: &mut Window, cx: &mut App) -> AnyElement {
        let icon_gap = self
            .look
            .icon_gap
            .unwrap_or_else(|| ICON_GAP.to_pixels(window.rem_size()));
        let marked = self.marked == Some(ix);
        let disabled = self.disabled || item.disabled;
        let selected = item.selected && self.unselected != Some(ix);
        let mut state = WidgetState::NONE;
        if selected {
            state |= WidgetState::SELECTED;
        }
        if !self.focused {
            state |= WidgetState::UNFOCUSED_VIEW;
        }
        if disabled {
            state |= WidgetState::DISABLED;
        }
        let fade = super::ring_fade::RingFade::of(
            ElementId::from((self.id.clone(), format!("item-{ix}-focus-ring"))),
            window,
            cx,
        );
        if self.renumbered {
            fade.settle(marked);
        }
        let theme = ThemeSource::of(cx);
        let ring = theme
            .filter(|_| marked)
            .and_then(|t| super::part_rings::item_ring(t, state, RING));
        let ring = fade.drawn(ring, window, cx);
        // `Look::of` mapped the item at rest; a state it cannot draw shows
        // the resting one.
        let look = theme.and_then(|t| {
            let panel = &self.look.container;
            t.look(|r| {
                ItemLook::of(r, state, panel).or_else(|_| ItemLook::of(r, WidgetState::NONE, panel))
            })
        });
        let Some(look) = look else {
            return div().into_any_element();
        };
        let id = ElementId::from((self.id.clone(), format!("item-{ix}")));
        let frame = PartFrame::answering((id.clone(), "fill"), &look.parts, "sidebar.item").ok();
        let margin = margin_of(&look.rest);
        let rem = window.rem_size();
        let own = if self.look.own_rows {
            let side = f32::from(ROW_PADDING.to_pixels(rem));
            [0.0, side, 0.0, side]
        } else {
            [0.0; 4]
        };
        let mut room = padding_inside(&look.rest, own, "sidebar.item");
        for (side, margin) in room.iter_mut().zip(margin) {
            *side += margin;
        }
        let [top, mut right, bottom, mut left] = room;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let leading = if rtl { right } else { left };
        let icon = item.icon.map(|icon| {
            if let Some(inset) = self.look.inset {
                let [_, band_right, _, band_left] =
                    bands_inside(&look.rest, "sidebar.item").map(Option::unwrap_or_default);
                let [_, margin_right, _, margin_left] = margin;
                if rtl {
                    right = margin_right + band_right + inset;
                } else {
                    left = margin_left + band_left + inset;
                }
            }
            let size = self
                .look
                .icon
                .unwrap_or_else(|| BUTTON_ICON_SIZE.to_pixels(window.rem_size()));
            (size, icon)
        });
        let line = look
            .font
            .line_height
            .to_pixels(look.font.size.into(), window.rem_size());
        let high = match &icon {
            Some((size, _)) => f32::from(line.max(*size)) + f32::from(self.look.icon_room),
            None => f32::from(line),
        };
        let high = if self.look.own_rows {
            high.max(f32::from(ROW_HEIGHT.to_pixels(rem)))
        } else {
            high
        };
        // The item's least height is its box's, inside its margins.
        let least = look.rest.min_size[1].and_then(super::length);
        let high = high + top + bottom;
        let high = match least {
            Some(least) => {
                let [over, _, under, _] = margin;
                high.max(over + f32::from(least) + under)
            }
            None => high,
        };
        // The focused view's chosen row is the one lettered in the
        // selection's text colour, which the icon takes too.
        let on_selection = selected && self.focused;
        let (hovered, held) = (look.hovered, look.pressed);
        let own = look.own;
        let ink = |dim: Dim, drawn: Hsla, enabled: Hsla| match &icon {
            Some((_, icon)) => icon.ink((own, dim), drawn, &look.style, enabled),
            None => drawn,
        };
        let [enabled, enabled_hovered, enabled_pressed] = look.enabled;
        let [dim, dim_hovered, dim_pressed] = look.dims;
        let (icon_colour, icon_hovered, icon_pressed) = (
            ink(dim, look.icon, enabled),
            ink(dim_hovered, look.icon_hovered, enabled_hovered),
            ink(dim_pressed, look.icon_pressed, enabled_pressed),
        );
        let pointer = FramePointer::default();
        let [margin_top, margin_right, margin_bottom, margin_left] = margin.map(px);
        let frame = frame.map(|frame| {
            let frame = frame
                .sharing(&pointer)
                .absolute()
                .top(margin_top)
                .right(margin_right)
                .bottom(margin_bottom)
                .left(margin_left);
            match ring {
                Some(ring) => ring.draw(frame, window),
                None => frame,
            }
        });
        let bar = look.bar.map(|bar| {
            div()
                .absolute()
                .top(margin_top)
                .right(margin_right)
                .bottom(margin_bottom)
                .left(margin_left)
                .child(bar.sharing(&pointer).over())
        });
        // In an item with an icon the box begins the item's leading margin
        // and padding before the text, the icon outside it; without one it
        // is the item's whole box.
        let lead = match &icon {
            Some((size, _)) => {
                let start = if rtl { right } else { left };
                start + f32::from(*size) + f32::from(icon_gap) - leading
            }
            None => 0.0,
        };
        let current = self
            .current
            .filter(|current| *current == ix)
            .and_then(|_| {
                let mut asked = state | WidgetState::FOCUSED;
                if self.by_key {
                    asked |= WidgetState::FOCUS_VISIBLE;
                }
                theme?.look(|r| Ok(FrameParts::pointed(asked, |s| r.sidebar.item_focus(s))))
            })
            .filter(|parts| {
                [&parts.rest, &parts.hovered, &parts.pressed]
                    .iter()
                    .any(|part| {
                        part.stated
                            .intersects(PartStated::FILL | PartStated::STROKE)
                    })
            })
            .and_then(|parts| {
                let frame =
                    PartFrame::answering((id.clone(), "current"), &parts, "sidebar.item_focus")
                        .ok()?;
                let [top, right, bottom, left] = margin_of(&parts.rest);
                let (left, right) = if rtl {
                    (left, right + lead)
                } else {
                    (left + lead, right)
                };
                let [top, right, bottom, left] = [top, right, bottom, left].map(px);
                Some(
                    frame
                        .sharing(&pointer)
                        .absolute()
                        .top(top)
                        .right(right)
                        .bottom(bottom)
                        .left(left),
                )
            });
        let places = self.places.clone();
        let place = canvas(
            move |bounds, _, _| {
                if let Some(slot) = places.borrow_mut().get_mut(ix) {
                    *slot = bounds;
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let (walk, focus) = (self.walk.clone(), self.focus.clone());
        let pressed = (self.wait.clone(), self.scroll.clone(), self.places.clone());
        let handler = item.on_click;
        let (at, chosen) = self.at;
        let page_view = self.look.page_view;
        let menu = item.menu.filter(|_| !disabled);
        // GNOME's disabled item takes nothing (gnome-rows.md GN-89.13), the
        // focus neither.
        let inert = item.disabled && self.look.toolkit == Some(Toolkit::Gtk);
        let row = div()
            .id(id)
            .debug_selector(move || format!("native-sidebar-item-{ix}"))
            .role(Role::TreeItem)
            .aria_label(item.label.clone())
            .aria_selected(selected)
            .when(marked, |row| row.aria_active_descendant())
            .group(GROUP)
            .relative()
            .flex()
            .w_full()
            .flex_none()
            .flex_row_dir(cx)
            .items_center()
            .h(px(high))
            .pt(px(top))
            .pr(px(right))
            .pb(px(bottom))
            .pl(px(left))
            .gap(icon_gap)
            // gpui tells an element's listeners last added first, so the
            // press has done what it does to the items before.
            .when_some(menu, |row, menu| {
                let (menus, focus) = (self.menus.clone(), self.focus.clone());
                row.on_mouse_down(gpui::MouseButton::Right, move |event, window, cx| {
                    if !window.default_prevented() {
                        window.focus(&focus, cx);
                    }
                    menus.open_by_press(&menu, event.position, window, cx);
                })
            })
            .when(inert, |row| {
                row.on_any_mouse_down(|_, window, _| window.prevent_default())
            })
            .when(!disabled, |row| {
                let doubled = self.wait.clone();
                let (toolkit, clicked) = (self.look.toolkit, pressed.clone());
                // The item chosen by a click, or by a right or a middle press.
                let choose = Rc::new(
                    move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                        window.focus(&focus, cx);
                        if page_view && doubled.read(cx).doubled {
                            return;
                        }
                        let modifiers = event.modifiers();
                        if page_view
                            && ix == at
                            && modifiers.secondary(cx)
                            && modifiers.number_of_modifiers() == 1
                        {
                            let pressed = (handler.clone(), event);
                            turn_over(&walk, (ix, chosen), false, pressed, window, cx);
                            return;
                        }
                        walk.update(cx, |walk, _| {
                            walk.current = Some(ix);
                            walk.shown = Some(false);
                            walk.unselected = false;
                        });
                        if let Some(f) = &handler {
                            f(event, window, cx);
                        }
                        // WinUI 3's is not measured.
                        if let Some(toolkit) = toolkit.filter(|by| *by != Toolkit::WinUi) {
                            show_clicked(toolkit, &clicked, ix, window, cx);
                        }
                        window.refresh();
                    },
                );
                // A right or a middle press chooses the item at the press,
                // as a list's (K467: the page changes at the press, its
                // release gives no click), and starts the wait as a left
                // press (probe Q10, K537); the application is told a
                // click of that button, released where it was pressed.
                let at_press = {
                    let choose = choose.clone();
                    move |event: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App| {
                        let click = ClickEvent::Mouse(gpui::MouseClickEvent {
                            down: event.clone(),
                            up: gpui::MouseUpEvent {
                                button: event.button,
                                position: event.position,
                                modifiers: event.modifiers,
                                click_count: event.click_count,
                            },
                        });
                        choose(&click, window, cx);
                    }
                };
                let other = {
                    let (pressed, at_press) = (pressed.clone(), at_press.clone());
                    move |event: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App| {
                        let (wait, scroll, places) = &pressed;
                        press_on_item((wait, scroll, places), ix, event, window, cx);
                        at_press(event, window, cx);
                    }
                };
                let at_once = self.look.at_press;
                let gnome = toolkit == Some(Toolkit::Gtk);
                let strayed = self.wait.clone();
                row.when(page_view, |row| {
                    let row = if at_once {
                        row.on_mouse_down(gpui::MouseButton::Left, other.clone())
                    } else {
                        row.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
                            let (wait, scroll, places) = &pressed;
                            press_on_item((wait, scroll, places), ix, event, window, cx);
                        })
                    };
                    row.on_mouse_down(gpui::MouseButton::Right, other.clone())
                        .on_mouse_down(gpui::MouseButton::Middle, other)
                })
                .when(at_once && !page_view, |row| {
                    row.on_mouse_down(gpui::MouseButton::Left, at_press)
                })
                // WinUI 3's item takes the focus at the release, as the
                // click chooses it (windows.md E48).
                .when(toolkit == Some(Toolkit::WinUi), |row| {
                    row.on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                        window.prevent_default();
                    })
                })
                // So does GNOME's, and the other buttons move no focus; a
                // press dragged off the item and back chooses nothing
                // (gnome-rows.md GN-89.9, GN-89.14).
                .when(gnome, |row| {
                    let (held, left) = (self.wait.clone(), self.wait.downgrade());
                    row.on_any_mouse_down(move |event, window, cx| {
                        window.prevent_default();
                        if event.button == gpui::MouseButton::Left {
                            held.update(cx, |wait, _| wait.held = Some(ix));
                        }
                    })
                    .child(watched(move |cx| {
                        let _ = left.update(cx, |wait, _| wait.strayed |= wait.held == Some(ix));
                    }))
                })
                .on_click(move |event, window, cx| {
                    let mouse = matches!(event, ClickEvent::Mouse(_));
                    let dragged = gnome && strayed.read(cx).strayed;
                    if !(mouse && (at_once || dragged)) {
                        choose(event, window, cx);
                    }
                })
            })
            .child(place)
            .child(pointer_area(&pointer))
            .children(frame)
            .children(bar)
            .children(current)
            .children(icon.map(|(size, icon)| {
                at_opacity(div(), look.icon_opacity)
                    .id("icon")
                    .flex()
                    .flex_none()
                    .debug_selector(move || format!("native-sidebar-icon-{ix}"))
                    .relative()
                    .text_color(icon_colour)
                    .group_hover(GROUP, move |s| s.text_color(icon_hovered))
                    .group_active(GROUP, move |s| s.text_color(icon_pressed))
                    .child(icon.drawn_as(size, own, on_selection))
            }))
            .child(
                at_opacity(look.font.text(), look.opacity)
                    // A text's colour is laid out: gpui gives it the hovered
                    // one there only of an element with an id.
                    .id("label")
                    .debug_selector(move || format!("native-sidebar-text-{ix}"))
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_start(cx)
                    .text_color(look.colour)
                    .group_hover(GROUP, move |s| s.text_color(hovered))
                    .group_active(GROUP, move |s| s.text_color(held))
                    .child(item.label),
            );
        A11yDisabled::new(row, item.disabled).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// KDE's page list's Page Down and Page Up, the viewports and rows
    /// measured: FlatList rows 26 high (probe Q1, K469: 161, 5 rows;
    /// probe Q6, K506: 22 and 24 one, 27 to 40 none, 61 one), List face
    /// rows 60 high (K507: 40 and 60 one, 90 none, 150 one).
    #[test]
    fn a_page_is_the_whole_rows_shown_less_one_as_kdes_page_list() {
        for (view, row, rows) in [
            (161.0, 26.0, 5),
            (22.0, 26.0, 1),
            (24.0, 26.0, 1),
            (27.0, 26.0, 0),
            (29.0, 26.0, 0),
            (32.0, 26.0, 0),
            (40.0, 26.0, 0),
            (61.0, 26.0, 1),
            (40.0, 60.0, 1),
            (60.0, 60.0, 1),
            (90.0, 60.0, 0),
            (150.0, 60.0, 1),
        ] {
            assert_eq!(page_rows(view, row), rows, "{view} high, rows {row}");
            assert_eq!(page_items(view, row, 0.0), rows, "no gap");
        }
    }

    /// With a gap between two items a page counts the items whole in view
    /// with the gaps between them (review 17, minor 3): 161 high, items 26
    /// high and 4 apart, 5 whole (146 high) and a page of 4, where the
    /// items alone would make 6 whole and a page of 5.
    #[test]
    fn a_page_counts_the_gaps_between_the_items() {
        assert_eq!(page_items(161.0, 26.0, 4.0), 4);
        assert_eq!(page_items(161.0, 26.0, 0.0), 5);
        assert_eq!(page_items(56.0, 26.0, 4.0), 1, "two whole, 56 high");
        assert_eq!(page_items(55.0, 26.0, 4.0), 0, "one whole and a part");
    }

    /// A uniform line, a preset's own or a patch's, stands on the edge
    /// towards the content alone, and one stated by sides is drawn as
    /// stated, mirrored at the window's other side: under every preset, at
    /// both sides, in both reading directions.
    #[test]
    fn a_uniform_line_stands_on_the_contents_edge_alone() -> Mapped<()> {
        use native_theme::{Direction, PartPatch, Preset, SidebarRule};
        use native_theme::{StrokeAlign, Theme, ThemeContext, ThemePatch};
        let patched = |r: &ResolvedTheme, line: Stroke| {
            let mut r = r.clone();
            let panel = SidebarRule::new().container(PartPatch::new().stroke(line));
            r.apply_patch(&ThemePatch::new().sidebar(panel));
            r
        };
        let wide = |width| StrokeSide {
            width,
            paint: Paint::Solid(Color::BLACK),
        };
        let mut own = 0;
        for &preset in Preset::ALL {
            for direction in [Direction::Ltr, Direction::Rtl] {
                let ctx = ThemeContext::light().with_direction(direction);
                let r = Theme::preset(preset).resolve(&ctx);
                let rtl = direction == Direction::Rtl;
                let align = StrokeAlign::default();
                let by_sides = Stroke::sides(wide(1.0), wide(2.0), wide(3.0), wide(4.0), align);
                let by_sides = patched(&r, by_sides);
                let uniform = patched(&r, Stroke::uniform(2.0, Color::BLACK));
                for (side, stated) in [
                    (Side::Left, [1.0, 2.0, 3.0, 4.0]),
                    (Side::Right, [1.0, 4.0, 3.0, 2.0]),
                ] {
                    let what = format!("{preset:?} {direction:?} {side:?}");
                    let drawn = |r: &ResolvedTheme| {
                        let look = Look::of(r, side, rtl, WidgetState::NONE)?;
                        let line = bands_inside(&look.container, "sidebar.container");
                        Ok::<_, Unmapped>(line.map(Option::unwrap_or_default))
                    };
                    let edge = |width| match (side == Side::Right) != rtl {
                        true => [0.0, 0.0, 0.0, width],
                        false => [0.0, width, 0.0, 0.0],
                    };
                    assert_eq!(drawn(&uniform)?, edge(2.0), "{what}, uniform");
                    assert_eq!(drawn(&by_sides)?, stated, "{what}, by sides");
                    if let Stroke::Uniform { width, .. } =
                        r.sidebar.container(WidgetState::NONE).stroke
                    {
                        own += 1;
                        assert_eq!(drawn(&r)?, edge(width), "{what}, its own");
                    }
                }
            }
        }
        assert!(own > 0, "precondition: a preset states a uniform line");
        Ok(())
    }

    /// The line is on the edge away from the window's side, in both reading
    /// directions.
    #[test]
    fn the_line_is_on_the_edge_towards_the_content() -> Mapped<()> {
        use native_theme::{Direction, Preset, Theme, ThemeContext};
        const ON_LEFT: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
        const ON_RIGHT: [f32; 4] = [0.0, 1.0, 0.0, 0.0];
        for (direction, side, want) in [
            (Direction::Ltr, Side::Left, ON_RIGHT),
            (Direction::Ltr, Side::Right, ON_LEFT),
            (Direction::Rtl, Side::Left, ON_LEFT),
            (Direction::Rtl, Side::Right, ON_RIGHT),
        ] {
            let ctx = ThemeContext::light().with_direction(direction);
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            let rtl = direction == Direction::Rtl;
            let look = Look::of(&r, side, rtl, WidgetState::NONE)?;
            let line = bands_inside(&look.container, "sidebar.container");
            assert_eq!(
                line.map(Option::unwrap_or_default),
                want,
                "{direction:?} {side:?}"
            );
        }
        Ok(())
    }
}
