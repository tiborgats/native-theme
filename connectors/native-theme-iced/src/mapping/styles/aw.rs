//! Style functions for the `iced_aw` widgets iced core does not have.
//!
//! Requires the `iced_aw` feature.
//!
//! native-theme models a card, a menu, a tab bar, a sidebar, a spinner, a
//! list, a badge and a group box, and the panels and rows a picker is made
//! of. iced itself has no card widget, menu bar, tab bar, sidebar, spinner,
//! selection list, badge, frame or picker; its drop-down menu is styled by
//! [`crate::styles::menu`] and a container drawn as a card by
//! [`crate::styles::container_card`]. `iced_aw` 0.14 supplies the
//! missing widgets, and its styling is iced's own shape: a `Style` struct of
//! public fields, a `Catalog` whose `Class` is a `StyleFn`, and a
//! `.style(..)` setter on the widget. So these functions follow the same
//! rules as [`crate::styles`] -- every field named, each value read at
//! its home in the table of homes and captured by value, and a value the
//! theme leaves unstated read from `iced_aw`'s own default class for that
//! status (spec §10, rule 0) rather than written as a literal, except where
//! the platform draws nothing (a transparent fill, a zero width or radius,
//! `Border::default()`, `Shadow::default()`). Every closure here is `Clone`, as
//! [`crate::styles`]' are, because `SelectionList::new_with` demands
//! it.
//!
//! `iced_aw` states one `Status` enum for every widget
//! (`iced_aw/src/style/status.rs`), of which each widget requests only the
//! values it has a meaning for; each function's doc comment names them and
//! says where the others come from.
//!
//! One of these functions does not style its widget directly: `Spinner` has no
//! `Style`, no `Catalog` and no style setter at all, so `spinner` styles the
//! container a consumer wraps it in. `ContextMenu` gets no function: its
//! `Style` is a one-field backdrop scrim (`style/context_menu.rs:9-14`) rather
//! than the menu styling, and no platform paints one.
//!
//! Upstream citations in this module are read at iced_aw 0.14.1, with
//! iced_widget 0.14.2 and iced_core 0.14.0 beneath it.

use iced_aw::style::Status;
use iced_core::theme::Theme;
use native_theme::{
    CalendarDay, CalendarQuery, Paint, PartStated, PartStyle, ResolvedTheme, StatusKind, Stroke,
    WidgetState,
};

use super::super::borders::{line_or_none, part_radii, state_line, stroke_width};
use super::super::{Mapped, fill_of, state_fill_of, state_text_color, text_color_of, to_color};
use super::shown::Shown;
use super::{radius_or_iced, shadow};
use crate::toolkit::styles::Line;
use crate::toolkit::styles::aw::{
    self as old, BoxSource, CardSource, DatePickerSource, ListSource, MenuSource, TabBarSource,
};

/// A part's stroke and its width where the theme states the stroke, a
/// stated `Stroke::None` being no stroke ([`Line::none`]) 0 wide; `None`
/// for each where it states none, `iced_aw`'s own then.
fn edge_or_own(
    part: &PartStyle,
    color_home: &'static str,
    width_home: &'static str,
) -> Mapped<(Option<Line>, Option<f32>)> {
    if !part.stated.contains(PartStated::STROKE) {
        return Ok((None, None));
    }
    let width = stroke_width(part, width_home)?;
    Ok((Some(line_or_none(part, color_home)?), Some(width)))
}

/// The platform's own card, for `Card::style(..)`.
///
/// Replaces `iced_aw::style::card::primary` (`style/card.rs:89`), the class a
/// `Card` gets with no `.style(..)`: it paints the head in the crate's own
/// `colors::PRIMARY` and labels it white, neither of which is a platform
/// value.
///
/// The card is one surface: `card.container(NONE)`'s fill fills it and its
/// stroke outlines it, all round. `iced_aw` 0.14.1 paints that fill and the
/// border first, as one quad over the card's bounds, and then fills the
/// head, the body and the foot each across the card's whole width
/// (`widget/card.rs:604-633`, `draw_head` `:883-920`, `draw_body`
/// `:974-988`, `draw_foot` `:1024-1038`), so a section fill hides the border
/// at the card's sides and leaves it showing only where two sections' edges
/// leave a pixel between them. The three section fills are therefore
/// transparent: the one fill, painted once under the border, shows through
/// them, and the border shows where the theme states it. The three section
/// labels are the window's foreground, `colors.window.foreground`: the
/// model's card states no text of its own, so the text on a card is the
/// platform's own, which is what [`crate::styles::container_card`]
/// leaves inherited for the same reason.
///
/// `close_color` is set to that foreground as well, but `iced_aw` 0.14.1
/// does not use it for the close button. `Card::on_close` styles that button
/// with a closure that reads `iced_aw`'s *default* card class rather than the
/// one passed to `.style(..)` (`widget/card.rs:193-206`), and an iced button
/// draws its content in its own style's `text_color`, ignoring the one the
/// card hands it (`button.rs:368`, `:401-407`). The default class is
/// `primary`, whose close color is white (`style/card.rs:78-80`, `:141-149`),
/// so the icon is white on every theme. A card that must be dismissible on a
/// light theme is better given a button of its own in the head or the foot.
///
/// A `Card` asks for `Status::Active` and nothing else (`card.rs:194-197`,
/// `:601`), and `iced_aw`'s own class ignores the status as well, so this
/// closure answers every status with the one appearance the platform states.
///
/// An outline the theme leaves unstated (the table of homes, `card.border.*`:
/// `unstated_if_unset`), a fill or a foreground it leaves unstated, is
/// `iced_aw`'s own (spec §10, rule 0).
///
/// # Errors
///
/// [`super::super::Unmapped`] where the theme states an outline iced cannot
/// take.
pub fn card(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme, Status) -> iced_aw::style::card::Style + Clone + use<>> {
    Ok(old::card_from(&card_source(r)?))
}

/// [`CardSource`] of the 0.8.0 model.
pub(super) fn card_source(r: &ResolvedTheme) -> Mapped<CardSource> {
    let c = r.card.container(WidgetState::NONE);
    let (line, width) = edge_or_own(
        &c,
        "card.container(NONE).stroke.color",
        "card.container(NONE).stroke.width",
    )?;
    Ok(CardSource {
        background: fill_of(&c, "card.container(NONE).fill")?,
        label: r.colors.window.foreground.map(to_color),
        line,
        width,
        radius: radius_or_iced(&c, "card.container(NONE).corners")?,
    })
}

/// The platform's own menu bar and menus, for `MenuBar::style(..)`.
///
/// Replaces `iced_aw::style::menu_bar::primary` (`style/menu_bar.rs:83`),
/// which paints both surfaces in the palette's base background and the open
/// path in its weak primary.
///
/// The bar is `menu_bar.bar(NONE)`'s fill. It has no frame
/// (`Border::default()`): the menu's stroke is no bar's. A menu is the
/// menu's panel, `menu.panel(NONE)`'s fill, framed and rounded by its own
/// stroke and corners where the theme states them, else by the popover's,
/// `popover.panel` (spec §5, notes to the table, the menu's popup frame):
/// the platforms frame a menu as they frame every popup
/// (`docs/platform-facts.md` §2.6: the popup border is §2.16's). Its shadow
/// is the first outset layer of the menu panel's, or else the popover's,
/// shadows. `path` -- the highlight under the item the pointer is on -- is
/// `menu.item(HOVER)`'s fill where a `HOVER` rule states it, emitted as
/// given: it is a row highlight painted over a panel the widget also paints,
/// so the platform's layering happens by itself.
///
/// The bar's shadow has no native source and comes from
/// `menu_bar::primary(theme, status)`.
///
/// `path_border` outlines the highlight where a `HOVER` rule states
/// `menu.item(HOVER)`'s stroke: its colour, composited over the highlight,
/// its width, rounded by `menu.item(NONE)`'s corners. iced paints a quad's
/// border in place of its fill, where Breeze lays the line over the fill, so
/// the colour is flattened onto the highlight first (an opaque line, as
/// kde-breeze's, comes back as it is). Where the theme states no outline,
/// `path_border` is `menu_bar::primary`'s.
///
/// `iced_aw` paints `path` and `path_border` only under `DrawPath::Backdrop`
/// (`widget/menu/menu_bar.rs:598-621` under the open title,
/// `widget/menu/menu_tree.rs:783-801` under the active item); under its
/// default, `DrawPath::FakeHovering` (`menu_bar.rs:143`), it draws no path
/// and hands the item a pointer at its centre instead, so the highlight is
/// the item's own button style. Under `Backdrop` it also outlines an open
/// bar title, which Breeze does not.
///
/// The menu's item labels, shortcuts, icons, submenu arrows and separators,
/// its pressed item, its `icon_text_gap` and its panel's padding, and the
/// menu bar's items and their labels have no receiver: `menu_bar::Style`
/// states no text color and no geometry, its path has no pressed status
/// (`menu_bar.rs:587` asks for `Active` alone), and an `iced_aw` menu's
/// items, its bar's titles and its panel's padding (`Menu::padding`) are the
/// consumer's own. Padding is per physical side; a right-to-left application
/// swaps it.
///
/// Each value the theme leaves unstated is `iced_aw`'s own (spec §10, rule
/// 0).
///
/// # Errors
///
/// [`super::super::Unmapped`] where the theme states a frame, corners or
/// highlight iced cannot take.
pub fn menu(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme, Status) -> iced_aw::style::menu_bar::Style + Clone + use<>> {
    let style = old::menu_from(&menu_source(r)?);
    let shown = Shown::of(&r.menu.panel(WidgetState::NONE));
    Ok(move |theme: &Theme, status| {
        let style = style(theme, status);
        iced_aw::style::menu_bar::Style {
            menu_background: shown.in_place_of(style.menu_background),
            ..style
        }
    })
}

/// [`MenuSource`] of the 0.8.0 model.
pub(crate) fn menu_source(r: &ResolvedTheme) -> Mapped<MenuSource> {
    let m = &r.menu;
    let panel = m.panel(WidgetState::NONE);
    let popover = &r.popover.panel;
    let (frame_line, frame_width) = if panel.stated.contains(PartStated::STROKE) {
        edge_or_own(
            &panel,
            "menu.panel(NONE).stroke.color",
            "menu.panel(NONE).stroke.width",
        )?
    } else {
        edge_or_own(
            popover,
            "popover.panel.stroke.color",
            "popover.panel.stroke.width",
        )?
    };
    let frame_radius = if panel.stated.contains(PartStated::CORNERS) {
        radius_or_iced(&panel, "menu.panel(NONE).corners")?
    } else {
        radius_or_iced(popover, "popover.panel.corners")?
    };
    let hover = m.item(WidgetState::HOVER);
    let hover_line = state_line(&hover, "menu.item(HOVER).stroke.color")?;
    let hover_width = match hover_line {
        Some(_) => Some(stroke_width(&hover, "menu.item(HOVER).stroke.width")?),
        None => None,
    };
    Ok(MenuSource {
        bar: fill_of(
            &r.menu_bar.bar(WidgetState::NONE),
            "menu_bar.bar(NONE).fill",
        )?,
        panel: fill_of(&panel, "menu.panel(NONE).fill")?,
        highlight: state_fill_of(&hover, "menu.item(HOVER).fill")?,
        frame_line,
        frame_width,
        frame_radius,
        shadow: shadow(&panel).or_else(|| shadow(popover)),
        hover_line,
        hover_width,
        item_radius: radius_or_iced(&m.item(WidgetState::NONE), "menu.item(NONE).corners")?,
    })
}

/// The platform's own tab bar, for `TabBar::style(..)` and for
/// `Tabs::tab_bar_style(..)` (`tabs.rs:253-257`, which forwards it to the bar
/// it owns).
///
/// Replaces `iced_aw::style::tab_bar::primary` (`style/tab_bar.rs:92`), which
/// paints every tab label in the palette's primary family and leaves the strip
/// behind them transparent.
///
/// **A `TabBar` spells its three tab states in the shared `Status`
/// unusually** (`tab_bar.rs:589-595`): `Hovered` is the tab under the pointer,
/// `Active` is the *selected* tab, and `Disabled` is a tab that is merely not
/// selected -- not a tab that cannot be clicked. The pointer is tested first,
/// so the *selected* tab under the pointer also arrives as `Hovered` and this
/// function is not told it is the selected one: it shows the hover fill and
/// label while the pointer is on it. `iced_aw` offers no way to tell the two
/// apart. So the three are `tab.tab(HOVER)`'s fill with
/// `tab.label(HOVER)`'s colour, `tab.tab(SELECTED)`'s with
/// `tab.label(SELECTED)`'s, and `tab.tab(NONE)`'s with `tab.label(NONE)`'s.
/// A hovered fill or label no `HOVER` rule states is as `in_state` gives it
/// (spec §2, `from_state`). All three are emitted as given -- a tab label is
/// painted over the strip this same function fills, so the platform's
/// layering happens by itself.
///
/// The strip is `tab.bar(NONE)`'s fill, and `tab.tab(SELECTED)`'s stroke
/// outlines the `Active` label, the radius of its top left corner rounding
/// that label's top corners, the bottom ones square (spec §5, `tab.border`:
/// the selected tab's stroke and corners). `iced_aw` draws one border all
/// round, so a stroke on three sides (kde-breeze's, open to the page) is
/// drawn as none, and has no place for a tab's indicator (adwaita's line
/// along the selected tab's foot, by which alone that theme marks it): wrap
/// the bar, or the `Tabs`, in [`crate::tab_selected_line()`], which draws both
/// over the selected tab. An outline so placed is the platforms' own
/// (`docs/platform-facts.md` §2.11): Breeze strokes the selected tab only,
/// rounding its top corners, and draws an unselected one with no pen; WinUI's
/// selected tab has a top-only radius and an unselected one a transparent
/// stroke. `Hovered` and `Disabled` are outlined by `tab.tab(NONE)`'s stroke
/// where the theme states one, with square corners; where it states none,
/// `iced_aw`'s own outlines every tab 1px (`style/tab_bar.rs:57-58`).
/// `icon_color` is the label color, which is what a tab's icon is: every one
/// of `iced_aw`'s own tab themes states the two as the same color
/// (`style/tab_bar.rs:115-212`).
///
/// Four fields come from `tab_bar::primary(theme, status)`: the strip's own
/// `border_color` and `border_width`, and the close icon's `icon_background`
/// and `icon_border_radius`. So do the label colors in `Pressed`, `Focused`
/// and `Selected`, three statuses a `TabBar` never asks for.
///
/// Where the theme states `tab.active_outward_corner_radius`, the selected
/// tab curves out into the bar at its feet: wrap the bar, or the `Tabs`, in
/// [`crate::tab_flares()`], which draws the flares and covers the
/// selected tab's bottom edge after the bar, with the room for them in a
/// container's padding outside it. The selected tab under the pointer is
/// `Hovered` here, so it is outlined as an unselected tab is -- by
/// `tab.tab(NONE)`'s stroke where the theme states one, by none where it
/// states none, by `iced_aw`'s own 1px where it leaves it unstated -- with
/// square corners, while the flares stay.
///
/// A tab's `min_size` has no receiver in the `Style`, and no faithful one
/// anywhere: it is a **minimum**, and every `iced_aw` receiver that could
/// carry it takes a fixed extent -- `TabBar::tab_width(Length)`
/// (`tab_bar.rs:309`), `::width(..)` (`:351`) and `::height(..)` (`:223`),
/// none of which has a minimum form. A consumer who passes the platform's
/// minimum to one of them gets a tab that is *exactly* its minimum rather
/// than *at least* it, which is the closest iced_aw allows.
///
/// An outline, a fill or a label the theme leaves unstated is `iced_aw`'s
/// own in the status (spec §10, rule 0).
///
/// # Errors
///
/// [`super::super::Unmapped`] where the theme states a value in a form iced
/// cannot draw (a layered fill with no fallback colour, a concentric
/// radius).
pub fn tab_bar(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme, Status) -> iced_aw::style::tab_bar::Style + Clone + use<>> {
    Ok(old::tab_bar_from(&tab_bar_source(r)?))
}

/// [`TabBarSource`] of the 0.8.0 model.
pub(super) fn tab_bar_source(r: &ResolvedTheme) -> Mapped<TabBarSource> {
    let t = &r.tab;
    let selected = t.tab(WidgetState::SELECTED);
    let idle = t.tab(WidgetState::NONE);
    let (line, width) = edge_or_own(
        &selected,
        "tab.tab(SELECTED).stroke.color",
        "tab.tab(SELECTED).stroke.width",
    )?;
    let (idle_line, idle_width) = edge_or_own(
        &idle,
        "tab.tab(NONE).stroke.color",
        "tab.tab(NONE).stroke.width",
    )?;
    Ok(TabBarSource {
        bar_background: fill_of(&t.bar(WidgetState::NONE), "tab.bar(NONE).fill")?,
        background: fill_of(&idle, "tab.tab(NONE).fill")?,
        idle_line,
        idle_width,
        active_background: fill_of(&selected, "tab.tab(SELECTED).fill")?,
        hover_background: state_fill_of(&t.tab(WidgetState::HOVER), "tab.tab(HOVER).fill")?,
        label: text_color_of(&t.label(WidgetState::NONE)),
        active_label: text_color_of(&t.label(WidgetState::SELECTED)),
        hover_label: state_text_color(&t.label(WidgetState::HOVER), "tab.label(HOVER).color")?,
        line,
        width,
        radius: if selected.stated.contains(PartStated::CORNERS) {
            Some(part_radii(&selected, "tab.tab(SELECTED).corners")?.top_left)
        } else {
            None
        },
    })
}

/// The platform's own sidebar, for `Sidebar::style(..)`
/// (`sidebar/sidebar.rs:361`) and for `SidebarWithContent::sidebar_style(..)`
/// (`:1308`) -- the compound widget spells the setter differently and has no
/// `style` of its own.
///
/// Replaces `iced_aw::style::sidebar::primary` (`style/sidebar.rs:85`), which
/// paints every item in the palette's primary family and leaves the panel
/// behind them transparent.
///
/// A `Sidebar` reads the shared `Status` the way a `TabBar` does
/// (`sidebar/sidebar.rs:980-986`): `Hovered` is the item under the pointer,
/// `Active` is the selected item, `Disabled` is an unselected one. The pointer
/// is tested first here too, so the *selected* item under the pointer also
/// arrives as `Hovered` and this function cannot tell it apart from an
/// unselected one: it shows the hover fill while the pointer is on it. So the
/// three are `sidebar.item(HOVER)`'s fill with `sidebar.item_label(HOVER)`'s
/// colour, each where a `HOVER` rule states it, `sidebar.item(SELECTED)`'s
/// fill with `sidebar.item_label(SELECTED)`'s colour, and the panel's own
/// fill, `sidebar.container(NONE)`'s, with `sidebar.item_label(NONE)`'s
/// colour: an unselected item shows the panel. The fills are emitted as
/// given: an item is painted over the panel this same function fills.
///
/// The panel is `sidebar.container(NONE)`'s fill and stroke -- the stroke's
/// color and its width, because its corners have no receiver:
/// `sidebar::Style` carries no radius but the close icon's, and `iced_aw`
/// rounds the panel and the items with a hardcoded `(0.0).into()`
/// (`sidebar/sidebar.rs:616`, `:992`). `icon_color` is the item's label
/// color, as it is on a tab.
///
/// Five fields have no native source and come from
/// `sidebar::primary(theme, status)`: the items' own `tab_label_border_color`
/// and `tab_label_border_width`, the close icon's `icon_background` and
/// `icon_border_radius`, and the label colors in `Pressed`, `Focused` and
/// `Selected` -- statuses a `Sidebar` never asks for.
///
/// A hovered fill or label no `HOVER` rule states is as `in_state` gives it
/// (spec §2, `from_state`), and an outline, a fill or a label the theme
/// leaves unstated is `iced_aw`'s own (spec §10, rule 0).
///
/// # Errors
///
/// [`super::super::Unmapped`] where the theme states a value in a form iced
/// cannot draw (a layered fill with no fallback colour).
pub fn sidebar(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme, Status) -> iced_aw::style::sidebar::Style + Clone + use<>> {
    Ok(old::sidebar_from(&sidebar_source(r)?))
}

/// [`ListSource`] of the 0.8.0 model's sidebar.
pub(super) fn sidebar_source(r: &ResolvedTheme) -> Mapped<ListSource> {
    let s = &r.sidebar;
    let panel = s.container(WidgetState::NONE);
    let (line, width) = edge_or_own(
        &panel,
        "sidebar.container(NONE).stroke.color",
        "sidebar.container(NONE).stroke.width",
    )?;
    let label = text_color_of(&s.item_label(WidgetState::NONE));
    Ok(ListSource {
        background: fill_of(&panel, "sidebar.container(NONE).fill")?,
        selection_background: fill_of(
            &s.item(WidgetState::SELECTED),
            "sidebar.item(SELECTED).fill",
        )?,
        hover_background: state_fill_of(&s.item(WidgetState::HOVER), "sidebar.item(HOVER).fill")?,
        label,
        selection_label: text_color_of(&s.item_label(WidgetState::SELECTED)),
        hover_label: state_text_color(
            &s.item_label(WidgetState::HOVER),
            "sidebar.item_label(HOVER).color",
        )?,
        disabled_label: label,
        line,
        width,
    })
}

/// The platform's own selection list, for `SelectionList::style(..)` -- and
/// for the `style` argument of `SelectionList::new_with(..)`, which is the
/// one that reaches the rows.
///
/// `SelectionList::new` gives the outer list *and* the inner `List` that
/// draws the rows `Catalog::default()`, and `.style(..)` replaces only the
/// outer one (`selection_list.rs:72-97`, `:159-167`). A consumer who wants
/// the rows themed too must pass this function's closure as the fifth
/// argument of `new_with` (`selection_list.rs:100-110`), which sets both.
/// That argument is `impl Fn(&Theme, Status) -> Style + 'a + Clone`, which is
/// why this function's return type says `+ Clone`.
///
/// Replaces `iced_aw::style::selection_list::primary`
/// (`style/selection_list.rs:47`), which paints the hovered and the selected
/// row in the palette's primary family.
///
/// A `SelectionList` asks for `Active` for the list itself and for an
/// unselected row, `Hovered` for the row under the pointer and `Selected` for
/// the selected one (`selection_list.rs:302`,
/// `selection_list/list.rs:241-258`), which are `list.container(NONE)`'s fill
/// with `list.item_label(NONE)`'s colour, `list.highlight(HOVER)`'s fill with
/// `list.item_label(HOVER)`'s colour, each where a `HOVER` rule states it,
/// and `list.highlight(SELECTED)`'s fill with `list.item_label(SELECTED)`'s
/// colour. Selection wins over the pointer here (`list.rs:237-247`,
/// `:251-256`), so a selected row keeps its selected look while hovered --
/// unlike a tab or a sidebar item, whose widgets test the pointer first.
/// `Disabled` is `list.item_label(DISABLED)`'s colour, faded by the theme's
/// `colors.disabled_opacity` (the list stating none of its own), on the
/// list's own fill -- a mapping the model does describe but that nothing
/// paints today, because `iced_aw` 0.14.1 asks a row only for `Selected`,
/// `Hovered` and `Active` (`selection_list/list.rs:241-258`). The row fills
/// are emitted as given: a row is painted over the list this same function
/// fills.
///
/// The outline is `list.container(NONE)`'s stroke -- its color and its width,
/// because its corners have no receiver: `selection_list::Style` carries no
/// radius at all, and `iced_aw` outlines the list with a hardcoded
/// `(0.0).into()` (`selection_list.rs:309`). `Pressed` and `Focused`, which a
/// `SelectionList` never asks for and the model describes no row in, come from
/// `selection_list::primary(theme, status)`.
///
/// A row's height is reachable **only indirectly**: `iced_aw` 0.14.1 has no
/// `item_height` setter anywhere, and a row's height is the sum
/// `text_size + padding.y()` of two of the arguments `new_with` takes
/// (`selection_list/list.rs:118`, `:209`, `:223`, `:294`). So a consumer
/// passes the row label's size as `text_size` and, as the padding, the
/// vertical remainder the label leaves in the row's least height,
/// `list.row(NONE)`'s `min_size`, where the theme states one taller than the
/// label, and `list.row(NONE)`'s padding where it states none (KDE's rows
/// size to their content). Nothing horizontal is implied: the label is drawn at the
/// row's own `bounds.x` (`selection_list/list.rs:274`), while the list's
/// intrinsic width does read `padding.x()` (`selection_list.rs:237`, `:244`).
///
/// The rows' own fills (a table's striping), the highlight's stroke, the
/// column headers, their labels and separators, and `list.grid_color` have
/// no receiver at all -- a selection list has no striping, fills a hovered
/// row with a quad whose border is hardcoded 0 wide
/// (`selection_list/list.rs:226-249`), and has no column header and no grid.
///
/// A hovered fill or label no `HOVER` rule states is as `in_state` gives it
/// (spec §2, `from_state`), and an outline, a fill or a label the theme
/// leaves unstated is `iced_aw`'s own (spec §10, rule 0).
///
/// # Errors
///
/// [`super::super::Unmapped`] where the theme states a value in a form iced
/// cannot draw (a layered fill with no fallback colour).
pub fn selection_list(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme, Status) -> iced_aw::style::selection_list::Style + Clone + use<>> {
    Ok(old::selection_list_from(&list_source(r)?))
}

/// [`ListSource`] of the 0.8.0 model's list.
pub(super) fn list_source(r: &ResolvedTheme) -> Mapped<ListSource> {
    let l = &r.list;
    let panel = l.container(WidgetState::NONE);
    let (line, width) = edge_or_own(
        &panel,
        "list.container(NONE).stroke.color",
        "list.container(NONE).stroke.width",
    )?;
    Ok(ListSource {
        background: fill_of(&panel, "list.container(NONE).fill")?,
        selection_background: fill_of(
            &l.highlight(WidgetState::SELECTED),
            "list.highlight(SELECTED).fill",
        )?,
        hover_background: state_fill_of(
            &l.highlight(WidgetState::HOVER),
            "list.highlight(HOVER).fill",
        )?,
        label: text_color_of(&l.item_label(WidgetState::NONE)),
        selection_label: text_color_of(&l.item_label(WidgetState::SELECTED)),
        hover_label: state_text_color(
            &l.item_label(WidgetState::HOVER),
            "list.item_label(HOVER).color",
        )?,
        disabled_label: text_color_of(&l.item_label(WidgetState::DISABLED))
            .map(|label| crate::toolkit::styles::faded(label, r.colors.disabled_opacity)),
        line,
        width,
    })
}

/// `part`'s fill, stroke and corners, each where the theme states it; the
/// homes are of its fill, its stroke's colour and width, and its corners.
pub(crate) fn box_source(part: &PartStyle, homes: [&'static str; 4]) -> Mapped<BoxSource> {
    let [fill, color, width, corners] = homes;
    let (line, width) = edge_or_own(part, color, width)?;
    Ok(BoxSource {
        background: fill_of(part, fill)?,
        line,
        width,
        radius: radius_or_iced(part, corners)?,
    })
}

/// [`box_source`] of `popover.panel`.
fn popover_source(r: &ResolvedTheme) -> Mapped<BoxSource> {
    box_source(
        &r.popover.panel,
        [
            "popover.panel.fill",
            "popover.panel.stroke.color",
            "popover.panel.stroke.width",
            "popover.panel.corners",
        ],
    )
}

/// The platform's own badge of `kind`, for `Badge::style(..)`:
/// `badge.container`'s fill, line and corners and `badge.label`'s colour,
/// the same in every status, as Kirigami's badge shows none (K123). A pill is
/// a radius the renderers clamp to half the shorter side: the badge of one
/// line, as `iced_aw`'s `Style` is told no height. Its padding
/// (`badge.container`'s, inside the line, where `Badge::padding` counts from
/// the badge's edge) and its label's font (`badge.label`'s) are the
/// application's calls.
///
/// A value the theme leaves unstated is `iced_aw`'s own for the kind
/// (`badge::info`, `success`, `warning`, `danger`; spec §10, rule 0), under
/// the pointer as at rest.
///
/// # Errors
///
/// [`super::super::Unmapped`] where the theme states a fill, a line or
/// corners iced cannot draw.
pub fn badge(
    r: &ResolvedTheme,
    kind: StatusKind,
) -> Mapped<impl Fn(&Theme, Status) -> iced_aw::style::badge::Style + Clone + use<>> {
    let container = box_source(
        &r.badge.container(kind),
        [
            "badge.container.fill",
            "badge.container.stroke.color",
            "badge.container.stroke.width",
            "badge.container.corners",
        ],
    )?;
    use iced_aw::style::badge;
    let own = match kind {
        StatusKind::Error => badge::danger,
        StatusKind::Warning => badge::warning,
        StatusKind::Success => badge::success,
        // `Information`, and a kind added to the non-exhaustive enum.
        _ => badge::info,
    };
    Ok(old::badge_from(
        own,
        &container,
        text_color_of(&r.badge.label(kind)),
    ))
}

/// The platform's own group box line, for `LabeledFrame::style(..)`:
/// `group_box.container(NONE)`'s line colour. `LabeledFrame` draws no fill,
/// stands its title in the line, which KDE does not do, and takes the line's
/// width from its builder: [`crate::widgets::labeled_frame`] sets both. The
/// style holds the theme's corners, which the widget does not show: it draws
/// the line as five quads as thin as the line, and iced rounds a quad by no
/// more than half its thickness. [`crate::widgets::group_box`] is the
/// platform's own box.
///
/// A value the theme leaves unstated is `iced_aw`'s own (spec §10, rule 0).
///
/// # Errors
///
/// [`super::super::Unmapped`] where the theme states a line or corners iced
/// cannot draw.
pub fn labeled_frame(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme) -> iced_aw::widget::labeled_frame::Style + Clone + use<>> {
    let part = r.group_box.container(WidgetState::NONE);
    let (line, _) = edge_or_own(
        &part,
        "group_box.container(NONE).stroke.color",
        "group_box.container(NONE).stroke.width",
    )?;
    let radius = if part.stated.contains(PartStated::CORNERS) {
        Some(part_radii(&part, "group_box.container(NONE).corners")?)
    } else {
        None
    };
    Ok(old::labeled_frame_from(line, radius))
}

/// The platform's own calendar, as far as a `DatePicker`'s seven fields
/// reach, for `DatePicker::style(..)`: the panel in `calendar.popup`'s
/// fill, line and corners where it states one of them, else in
/// `menu.panel(NONE)`'s, as KDE's date field opens its calendar in a menu
/// (`popover.panel`'s where the theme leaves one unstated, as [`menu`]
/// takes them; kde-breeze states no popup until a probe reads KDE's
/// `KPopupFrame`, K241); the days in `list.item_label(NONE)`'s colour, those
/// of other months in `list.item_label(DISABLED)`'s (K187); the chosen day
/// on `list.highlight(SELECTED)`'s fill in `list.item_label(SELECTED)`'s
/// colour, the one under the pointer on `(HOVER)`'s in its label's colour.
/// Each of these fills and colours is `calendar.day`'s or
/// `calendar.day_label`'s at the state where the theme states it there. A
/// chosen day that a theme shows by a line of its own and no fill keeps the
/// list's fill, as `iced_aw` draws no day's line, its number in the list's
/// colour too where its own is that fill's.
/// [`crate::widgets::calendar_days_unmapped`] names what else those state.
///
/// What the picker focuses by its own keys is drawn in `iced_aw`'s own line
/// (`Status::Focused`), and its arrows, its two buttons and its layout are
/// its own: the README's *Limits* name what no style reaches. The arrows and
/// the buttons' marks need `iced_aw`'s font, which the application loads
/// (`.font(iced_aw::ICED_AW_FONT_BYTES)`).
///
/// A value the theme leaves unstated is `iced_aw`'s own in the status
/// (`date_picker::primary`; spec §10, rule 0), a hovered one no `HOVER` rule
/// states as `in_state` gives it (spec §2, `from_state`).
///
/// # Errors
///
/// [`super::super::Unmapped`] where the theme states a fill, a line or
/// corners iced cannot draw.
pub fn date_picker(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme, Status) -> iced_aw::style::date_picker::Style + Clone + use<>> {
    let popup = &r.calendar.popup;
    let drawn = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    let panel = if popup.stated.intersects(drawn) {
        box_source(
            popup,
            [
                "calendar.popup.fill",
                "calendar.popup.stroke.color",
                "calendar.popup.stroke.width",
                "calendar.popup.corners",
            ],
        )?
    } else {
        let own = box_source(
            &r.menu.panel(WidgetState::NONE),
            [
                "menu.panel(NONE).fill",
                "menu.panel(NONE).stroke.color",
                "menu.panel(NONE).stroke.width",
                "menu.panel(NONE).corners",
            ],
        )?;
        let popover = popover_source(r)?;
        let (line, width) = match own.width {
            Some(_) => (own.line, own.width),
            None => (popover.line, popover.width),
        };
        BoxSource {
            background: own.background.or(popover.background),
            line,
            width,
            radius: own.radius.or(popover.radius),
        }
    };
    let l = &r.list;
    // A day's own fill and colour, each where the calendar states it.
    let day = |state: WidgetState, home: &'static str| {
        let day = (r.calendar).day(CalendarQuery::from(CalendarDay::InMonth).state(state));
        fill_of(&day, home)
    };
    let number = |day: CalendarDay, state: WidgetState| {
        text_color_of(&r.calendar.day_label(CalendarQuery::from(day).state(state)))
    };
    let in_month = |state| number(CalendarDay::InMonth, state);
    let chosen = {
        let state = WidgetState::SELECTED;
        let own = (r.calendar).day(CalendarQuery::from(CalendarDay::InMonth).state(state));
        // Shown by a line of its own alone, which the picker cannot draw.
        let by_line = own.from_state.contains(PartStated::STROKE)
            && !matches!(own.stroke, Stroke::None)
            && matches!(own.fill, Paint::None);
        let fill = match fill_of(&own, "calendar.day(SELECTED).fill")? {
            Some(fill) if !by_line => Some(fill),
            _ => fill_of(&l.highlight(state), "list.highlight(SELECTED).fill")?,
        };
        let label = (in_month(state))
            .filter(|label| fill != Some(*label))
            .or_else(|| text_color_of(&l.item_label(state)));
        (fill, label)
    };
    Ok(old::date_picker_from(&DatePickerSource {
        panel,
        day: day(WidgetState::NONE, "calendar.day(NONE).fill")?,
        label: in_month(WidgetState::NONE)
            .or_else(|| text_color_of(&l.item_label(WidgetState::NONE))),
        attenuated: number(CalendarDay::OtherMonth, WidgetState::NONE)
            .or_else(|| text_color_of(&l.item_label(WidgetState::DISABLED))),
        selected: chosen,
        hovered: (
            match day(WidgetState::HOVER, "calendar.day(HOVER).fill")? {
                Some(fill) => Some(fill),
                None => state_fill_of(
                    &l.highlight(WidgetState::HOVER),
                    "list.highlight(HOVER).fill",
                )?,
            },
            match in_month(WidgetState::HOVER) {
                Some(color) => Some(color),
                None => state_text_color(
                    &l.item_label(WidgetState::HOVER),
                    "list.item_label(HOVER).color",
                )?,
            },
        ),
    }))
}

/// The platform's own panel for `ColorPicker::style(..)`: `popover.panel`'s
/// fill, line and corners. Its bars, its saturation and its hue area are
/// `iced_aw`'s own: no part of the model is a colour picker's, and KDE has
/// none in the picker's form. What the picker
/// focuses by its own keys is drawn in `iced_aw`'s own line
/// (`Status::Focused`), and the marks of its two buttons need `iced_aw`'s
/// font, which the application loads (`.font(iced_aw::ICED_AW_FONT_BYTES)`).
///
/// A value the theme leaves unstated is `iced_aw`'s own in the status
/// (`color_picker::primary`; spec §10, rule 0).
///
/// # Errors
///
/// [`super::super::Unmapped`] where the theme states a fill, a line or
/// corners iced cannot draw.
pub fn color_picker(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme, Status) -> iced_aw::style::color_picker::Style + Clone + use<>> {
    Ok(old::color_picker_from(&popover_source(r)?))
}

/// The platform's own panel for `TimePicker::style(..)`: `popover.panel`'s
/// fill, line and corners, and `popover.text`'s colour for its text and the
/// clock's numbers. The hand, the dots, and the number chosen with the fill
/// under it are `iced_aw`'s own, as no part of the model is a clock's, and
/// so is the line of what the picker focuses by its
/// own keys (`Status::Focused`). Its arrows and the marks of its two buttons
/// need `iced_aw`'s font, which the application loads
/// (`.font(iced_aw::ICED_AW_FONT_BYTES)`). KDE has no clock face: its time
/// picker is two number fields (K133), which an application builds from two
/// `widgets::NumberField`s.
///
/// A value the theme leaves unstated is `iced_aw`'s own in the status
/// (`time_picker::primary`; spec §10, rule 0).
///
/// # Errors
///
/// [`super::super::Unmapped`] where the theme states a fill, a line or
/// corners iced cannot draw.
pub fn time_picker(
    r: &ResolvedTheme,
) -> Mapped<impl Fn(&Theme, Status) -> iced_aw::style::time_picker::Style + Clone + use<>> {
    Ok(old::time_picker_from(
        &popover_source(r)?,
        text_color_of(&r.popover.text),
    ))
}

/// The platform's own spinner, for the container a `Spinner` is wrapped in:
/// `container(iced_aw::Spinner::new()).style(styles::aw::spinner(&resolved))`.
///
/// It styles a container because `iced_aw` 0.14.1 gives `Spinner` no `Style`,
/// no `Catalog` and no style setter at all (`spinner.rs:16-66`): it paints its
/// circle in the **inherited** color, `fill_circle(.., style.text_color)`
/// where `style: &renderer::Style` (`spinner.rs:151`). A container is what
/// states that inherited color for its children -- it draws them with
/// `renderer::Style { text_color: style.text_color.unwrap_or(renderer_style
/// .text_color) }` (`container.rs:354-362`) -- so a container carrying
/// `spinner.color` is how the platform's spinner color reaches the widget. A
/// spinner has no `Status`, so the closure takes the theme alone.
///
/// `text_color` is the only field with a native source. The rest come from
/// `container::Style::default()`, which paints nothing: the wrapper exists to
/// state a color, not to draw a panel behind the spinner.
///
/// The spinner's other native fields are the consumer's, like any other
/// builder geometry: `spinner.diameter` is `Spinner::width(..)` and
/// `::height(..)` (`spinner.rs:47-58`), and `spinner.stroke_width`,
/// `.min_diameter` and `.period_ms` have no receiver at all --
/// `Spinner::circle_radius(..)` (`:62-65`) sizes the orbiting dot rather
/// than an arc's stroke, iced_aw states no minimum anywhere, and its rate is
/// a private field with no setter, one turn a second (`spinner.rs:24`,
/// `:34`).
#[must_use = "this returns the style function; it does not apply it"]
pub fn spinner(
    r: &ResolvedTheme,
) -> impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<> {
    old::spinner_from(to_color(r.spinner.color))
}
