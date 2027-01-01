//! The chrome: menu bar, toolbar, status bar, side panel, page tabs, overlays (spec §10.4).

use egui::IntoAtoms as _;
use native_theme::icons::{IconProvider, IconSet, message_symbol_name};
use native_theme::icons::{IconRole, IconSetChoice};
use native_theme::{
    IconRenderingMode, IconStated, IconStyle, PartStated, StatusKind, TitleAlign, WidgetState,
};
use native_theme_egui::convert::{to_corner_radius, to_margin};
use native_theme_egui::icons::{IconKey, custom_icon_to_image};
use native_theme_egui::{NativeThemeUiExt as _, PanelSide, Role, RoleVariant, Surface, to_color32};
use native_theme_egui_widgets::button::{Button as ThemedButton, ButtonKind, in_tool_margin};
use native_theme_egui_widgets::combo_box::{self, ComboBox};
use native_theme_egui_widgets::dialog::Dialog;
use native_theme_egui_widgets::line_field::LineField;
use native_theme_egui_widgets::menu;
use native_theme_egui_widgets::switch::Switch;
use native_theme_showcase_support::{cli, rows, status};

use crate::{
    LEFT_PANEL_WIDTH,
    app::{App, ModeChoice, Page, ThemeChoice},
    demo::{self, PanelSeams, Registry},
    pages::basic::{ToggleOn, toggle_on_at},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    ShowPage(Page),
    ToggleSidePanel,
    OpenCommandPalette,
    ReloadTheme,
    SetMode(ModeChoice),
    OpenPreferences,
    OpenAbout,
    Quit,
}

impl Action {
    /// The menus, in order; `None` is a separator (the gpui showcase's menus,
    /// `connectors/native-theme-gpui/examples/showcase-gpui/chrome.rs:30-60`).
    pub(crate) const MENUS: &[(&str, &[Option<Action>])] = &[
        ("File", &[Some(Action::Quit)]),
        (
            "View",
            &[
                Some(Action::ShowPage(Page::Basic)),
                Some(Action::ShowPage(Page::Buttons)),
                Some(Action::ShowPage(Page::Inputs)),
                Some(Action::ShowPage(Page::Selection)),
                Some(Action::ShowPage(Page::Range)),
                Some(Action::ShowPage(Page::Data)),
                Some(Action::ShowPage(Page::Text)),
                Some(Action::ShowPage(Page::Containers)),
                Some(Action::ShowPage(Page::Overlays)),
                Some(Action::ShowPage(Page::Colour)),
                Some(Action::ShowPage(Page::Icons)),
                Some(Action::ShowPage(Page::ThemeMap)),
                None,
                Some(Action::ToggleSidePanel),
                Some(Action::OpenCommandPalette),
            ],
        ),
        (
            "Theme",
            &[
                Some(Action::ReloadTheme),
                None,
                Some(Action::SetMode(ModeChoice::System)),
                Some(Action::SetMode(ModeChoice::Light)),
                Some(Action::SetMode(ModeChoice::Dark)),
                None,
                Some(Action::OpenPreferences),
            ],
        ),
        ("Help", &[Some(Action::OpenAbout)]),
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Action::ShowPage(page) => page.label(),
            Action::ToggleSidePanel => "Toggle Side Panel",
            Action::OpenCommandPalette => "Command Palette",
            Action::ReloadTheme => "Reload System Theme",
            Action::SetMode(mode) => mode.short_label(),
            Action::OpenPreferences => "Preferences…",
            Action::OpenAbout => "About",
            Action::Quit => "Quit",
        }
    }

    /// [`Action::label`] with its mnemonic marked by Qt's `&`, as a KDE application's menu marks
    /// its entries (`&Quit`, `&About`), one letter each menu's entries do not share; the in-window
    /// menu bar shows it stripped, the letter underlined and its key working where the theme
    /// states a mnemonic mode (`menu::Item::mnemonic`, the mnemonics ruling's slice 1).
    #[cfg(not(all(target_os = "macos", not(test))))]
    pub(crate) fn marked_label(self) -> &'static str {
        match self {
            Action::ShowPage(page) => match page {
                Page::Basic => "&Basic",
                Page::Buttons => "B&uttons",
                Page::Selection => "&Selection",
                Page::Inputs => "&Inputs",
                Page::Range => "&Range",
                Page::Text => "&Text",
                Page::Colour => "Co&lour",
                Page::Containers => "&Containers",
                Page::Data => "&Data",
                Page::Overlays => "&Overlays",
                Page::Icons => "Ico&ns",
                Page::ThemeMap => "Theme &Map",
            },
            Action::ToggleSidePanel => "Toggle Side &Panel",
            Action::OpenCommandPalette => "Comm&and Palette",
            Action::ReloadTheme => "&Reload System Theme",
            Action::SetMode(ModeChoice::System) => "&System",
            Action::SetMode(ModeChoice::Light) => "&Light",
            Action::SetMode(ModeChoice::Dark) => "&Dark",
            Action::OpenPreferences => "&Preferences…",
            Action::OpenAbout => "&About",
            Action::Quit => "&Quit",
        }
    }

    /// The title `menu` of [`Action::MENUS`] with its mnemonic marked by hand, as a KDE
    /// application's titles are (`&File`, `&View`, `&Help`), one letter the bar's titles do not
    /// share; a title not in the list as it is, unmarked.
    #[cfg(not(all(target_os = "macos", not(test))))]
    pub(crate) fn marked_title(menu: &str) -> &str {
        match menu {
            "File" => "&File",
            "View" => "&View",
            "Theme" => "&Theme",
            "Help" => "&Help",
            other => other,
        }
    }

    /// `Modifiers::COMMAND` is Ctrl, and Cmd on macOS (`egui/src/data/input/modifiers.rs:115`).
    pub(crate) fn shortcut(self) -> Option<egui::KeyboardShortcut> {
        let key = match self {
            Action::Quit => egui::Key::Q,
            Action::ToggleSidePanel => egui::Key::B,
            Action::OpenCommandPalette => egui::Key::K,
            Action::OpenPreferences => egui::Key::Comma,
            _ => return None,
        };
        Some(egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, key))
    }
}

/// No minimum height for the menu bar's panel: egui gives a top or bottom panel a 20-point one
/// (`egui/src/containers/panel.rs:287-290`), a size no theme states, which would hold a bar of
/// shorter titles (Adwaita's) above their height. Not a style value.
#[cfg(not(all(target_os = "macos", not(test))))]
const NO_MINIMUM: f32 = 0.0;

/// The menu bar's side padding where the theme states no `layout.container_margin` (unstated-sizes
/// spec §3.1): the gpui showcase's `MENU_BAR_PADDING` (`showcase-gpui/demo.rs`), so the shared
/// chrome looks as gpui's does. The model states no menu bar, and the row is the application's
/// own element, with no toolkit default to keep: the showcases' own choice, not a platform's
/// value, which the menu bar's Widget Info names.
#[cfg(not(all(target_os = "macos", not(test))))]
pub(crate) const MENU_BAR_PADDING: f32 = 8.0;

/// The toolbar's padding on a side the theme leaves unstated twice over, neither
/// `toolbar.bar(NONE).padding` nor `layout.container_margin` stating it (unstated-sizes spec §3.1):
/// the gpui showcase's `TOOLBAR_PADDING` (`showcase-gpui/demo.rs`), the showcases' own choice,
/// which the toolbar's Widget Info names.
pub(crate) const TOOLBAR_PADDING: f32 = 8.0;

/// The gap between the toolbar's items where the theme leaves it unstated twice over, neither
/// `toolbar.item_gap` nor `layout.widget_gap` stating it: the gpui showcase's `TOOLBAR_GAP`
/// (`showcase-gpui/demo.rs`), the showcases' own choice, which the toolbar's Widget Info names.
pub(crate) const TOOLBAR_GAP: f32 = 4.0;

/// The gap between the theme settings' rows, and between each row's label and its control,
/// where `layout.widget_gap` is unstated (unstated-sizes spec §3.1): the gpui showcase's
/// `THEME_SETTINGS_GAP` (`showcase-gpui/demo.rs`), the showcases' own choice, which the settings'
/// Widget Info names.
pub(crate) const THEME_SETTINGS_GAP: f32 = 8.0;

/// The Theme menu's rows in `docs/showcase-elements.toml`, in `Action::MENUS`'s order.
#[cfg(not(all(target_os = "macos", not(test))))]
const THEME_MENU_ROWS: [&str; 7] = [
    "chrome.menu.theme.reload",
    "chrome.menu.theme.separator_1",
    "chrome.menu.theme.system",
    "chrome.menu.theme.light",
    "chrome.menu.theme.dark",
    "chrome.menu.theme.separator_2",
    "chrome.menu.theme.preferences",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PaletteState {
    pub query: String,
    /// The highlighted row, counted across the groups among the rows the query keeps: the
    /// first when the palette opens and whenever the query changes, as gpui-component's
    /// `Command` (gpui-component 0.9.1 `src/command/state.rs:441-450`); then the one the keys or
    /// the moving pointer came to last.
    pub selected: usize,
}

/// The highlighted row after `down` presses of Down and `up` of Up, among `len` rows, from
/// `selected`, or from the first row where the query has changed (`reset_selection`,
/// gpui-component 0.9.1 `src/command/state.rs:441-450`), wrapping at either end as its `Command`
/// does (`select_by`, `:553-579`); `None` where there are no rows.
pub(crate) fn palette_highlight(
    selected: usize,
    query_changed: bool,
    down: usize,
    up: usize,
    len: usize,
) -> Option<usize> {
    let from = if query_changed { 0 } else { selected };
    let forward = from
        .checked_rem(len)?
        .saturating_add(down.checked_rem(len)?);
    forward
        .checked_rem(len)?
        .saturating_add(len.saturating_sub(up.checked_rem(len)?))
        .checked_rem(len)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InspectorTab {
    Widget,
    Theme,
}

/// The chrome bar: `Role::Toolbar` live on the root `Ui` while the panel is
/// shown, and again inside it (§4.4's recipe, §6.18); the panel's frame is the
/// top panel surface fed from `theme.toolbar`.
pub(crate) fn chrome_bar(app: &mut App, ui: &mut egui::Ui) {
    // the window's tools area under the bars (§14.4): its block under their fills, its line over
    // them, before the content below
    let window = ui.max_rect();
    let block_at = ui.painter().add(egui::Shape::Noop);
    // On macOS outside `cfg(test)` the menus are the system menu bar's.
    #[cfg(not(all(target_os = "macos", not(test))))]
    let menu_bar = Some(menu_panel(app, ui));
    #[cfg(all(target_os = "macos", not(test)))]
    let menu_bar = None;
    let toolbar_role = Some((Role::Toolbar, RoleVariant::Normal));
    let mut seams = PanelSeams::apply(
        ui,
        Surface::Panel(PanelSide::Top),
        toolbar_role,
        toolbar_role,
    );
    // A side of `toolbar.bar(NONE).padding` the theme leaves unstated is
    // `layout.container_margin`, and `TOOLBAR_PADDING` where that is unstated too, as the other
    // two showcases pad their toolbars, where the panel frame would keep egui's own (8 across, 2
    // down).
    let own_margin = seams.frame.inner_margin;
    let margin = demo::metric(ui, |l| l.container_margin);
    let bar = demo::value(ui, |r| r.toolbar.bar(WidgetState::NONE));
    let stated = bar
        .as_ref()
        .map_or([None; 4], native_theme_egui::padding_of);
    // inside the lines the bar's frame draws on its sides, as the frame's own margin is
    let lines = bar
        .as_ref()
        .map_or([None; 4], |bar| demo::bar_side_lines(bar, 2));
    seams.frame.inner_margin = demo::pad_unstated(
        seams.frame.inner_margin,
        stated,
        demo::inside_lines([margin.unwrap_or(TOOLBAR_PADDING); 4], lines),
    );
    // Where the theme states the bar's height, `toolbar.bar(NONE).min_size[1]`, the bar stays
    // that tall: the toolbar scope's row (`interact_size.y`) is the stated height less the frame
    // egui's own panel preset would pad it by, so the room the margin above grew by comes off
    // the row, as the other two showcases lay their padding inside the stated height.
    let stated_height = bar.is_some_and(|bar| bar.min_size[1].is_some());
    let shrink = if stated_height {
        seams.frame.inner_margin.sum().y - own_margin.sum().y
    } else {
        0.0
    };
    // The panel's own height, `interact_size.y` of the `Ui` it is shown in plus its frame
    // (`egui/src/containers/panel.rs:1068-1073`).
    fit_row(ui, shrink);
    // A line under the bar alone is the panel's own, in `toolbar.bar(NONE).stroke`'s colour and
    // width (the toolbar scope's `noninteractive.bg_stroke`, `egui/src/containers/panel.rs:909-911`),
    // as the status bar's line above it alone is `status_bar.bar.stroke`'s; any other stated
    // stroke the bar's frame draws on the sides it states, and the panel then shows no
    // separator line (`native_separator_line`).
    let out = egui::Panel::top("chrome-bar")
        .frame(seams.frame)
        .show_separator_line(ui.native_separator_line(Surface::Panel(PanelSide::Top)))
        .show(ui, |ui| {
            seams.enter(ui);
            fit_row(ui, shrink);
            toolbar(app, ui, shrink);
        });
    seams.record(&mut app.registry, &out.response, "Toolbar");
    app.registry.tag("chrome.toolbar", &out.response);
    let heights = (menu_bar, Some(out.response.rect.height()));
    let ppp = ui.ctx().pixels_per_point();
    if let Some((block, line)) =
        demo::value(ui, |r| demo::tools_area_shapes(r, window, heights, ppp)).flatten()
    {
        if let Some(block) = block {
            ui.painter().set(block_at, block);
        }
        if let Some(line) = line {
            ui.painter().add(line);
        }
    }
    if let Some(sides) = demo::unstated_sides(stated) {
        let note = match margin {
            Some(margin) => format!(
                "not stated by the theme on {sides}: layout.container_margin, {margin}px, as \
                 the gpui showcase's toolbar takes it"
            ),
            None => format!(
                "not stated by the theme on {sides}, nor layout.container_margin: \
                 TOOLBAR_PADDING, {TOOLBAR_PADDING}px, the gpui showcase's own constant \
                 (unstated-sizes spec §3.1)"
            ),
        };
        app.registry
            .note_element("chrome.toolbar", "padding", &note);
    }
    if toolbar_gap_unstated(ui) {
        app.registry.note_element(
            "chrome.toolbar",
            "the gap between items",
            &format!(
                "not stated by the theme (toolbar.item_gap, layout.widget_gap): TOOLBAR_GAP, \
                 {TOOLBAR_GAP}px, the gpui showcase's own constant"
            ),
        );
    }
}

/// Whether the installed 0.8.0 theme leaves the gap between the toolbar's items unstated twice
/// over, neither `toolbar.item_gap` nor `layout.widget_gap` stating it, as without one: the
/// toolbar's items are then [`TOOLBAR_GAP`] apart.
fn toolbar_gap_unstated(ui: &egui::Ui) -> bool {
    demo::value(ui, |r| {
        r.toolbar.item_gap.is_none() && r.layout.widget_gap.is_none()
    })
    .unwrap_or(true)
}

/// A toolbar row `shrink` less tall than its scope's `interact_size.y` makes it.
fn fit_row(ui: &mut egui::Ui, shrink: f32) {
    let row = &mut ui.spacing_mut().interact_size.y;
    *row = (*row - shrink).max(0.0);
}

/// The menu bar, a strip of its own above the toolbar, as a desktop application's is: on the
/// menu bar's own fill, `menu_bar.bar(NONE).fill` (Breeze fills the menu bar and the toolbars as
/// one tools area, docs/platform-facts.md §2.13; elsewhere than kde-breeze it is the window's),
/// egui's own top panel's `panel_fill` where the theme states none (`Frame::side_top_panel`,
/// egui-0.37.0 `src/containers/frame.rs:185-189`), its menus `layout.container_margin` in from
/// the window's sides, and [`MENU_BAR_PADDING`] where the theme states no such margin, as the
/// gpui showcase's menu bar; the bar's own line, `menu_bar.bar(NONE).stroke`, on each side the
/// theme states one, outside that padding (adwaita's 1 px along the bottom, under titles 26 high
/// in a bar of 27: GN-48), none where it states none. Its height, for the window's tools area.
#[cfg(not(all(target_os = "macos", not(test))))]
fn menu_panel(app: &mut App, ui: &mut egui::Ui) -> f32 {
    let fill = demo::value(ui, |r| demo::drawn_fill(&r.menu_bar.bar(WidgetState::NONE)))
        .flatten()
        .unwrap_or(ui.visuals().panel_fill);
    // The bar's padding where the theme states it, `menu_bar.bar(NONE).padding` (kde-breeze:
    // none, kde-more.md K809); a side it leaves unstated across `layout.container_margin`, else
    // `MENU_BAR_PADDING`, and none above and below.
    let margin = demo::metric(ui, |l| l.container_margin);
    let side = Some(margin.unwrap_or(MENU_BAR_PADDING));
    let stated = demo::value(ui, |r| {
        native_theme_egui::padding_of(&r.menu_bar.bar(WidgetState::NONE))
    })
    .unwrap_or([None; 4]);
    let [top, right, bottom, left] = stated;
    let bar = demo::value(ui, |r| r.menu_bar.bar(WidgetState::NONE));
    let lines = bar.as_ref().map(native_theme_egui::edge_strokes_of);
    let mut insets = [top, right.or(side), bottom, left.or(side)];
    for (inset, line) in insets.iter_mut().zip(lines.into_iter().flatten()) {
        // the titles inside the padding, the padding inside the line
        if let Some(line) = line {
            *inset = Some(inset.iter().sum::<f32>() + line.width);
        }
    }
    let frame = egui::Frame::NONE
        .fill(fill)
        .inner_margin(native_theme_egui::convert::to_margin(
            egui::Margin::ZERO,
            insets,
        ));
    let out = egui::Panel::top("menu-bar")
        .frame(frame)
        .min_size(NO_MINIMUM)
        .show_separator_line(false)
        .show(ui, |ui| {
            // The bar is as tall as its titles (`demo::menu_bar`).
            ui.spacing_mut().interact_size.y = 0.0;
            menu_bar(app, ui)
        });
    if let Some(bar) = &bar {
        native_theme_egui::paint_edges(ui.painter(), out.response.rect, bar);
    }
    app.registry.name("chrome.menu_bar", &out.inner);
    app.registry.place(ui, "chrome.menu_bar", out.response.rect);
    if margin.is_none() && (right.is_none() || left.is_none()) {
        let sides = match (right, left) {
            (None, None) => "left, right",
            (None, Some(_)) => "right",
            _ => "left",
        };
        app.registry.note_element(
            "chrome.menu_bar",
            "padding",
            &format!(
                "not stated by the theme on {sides} (menu_bar.bar(NONE).padding, \
                 layout.container_margin): MENU_BAR_PADDING, {MENU_BAR_PADDING}px, the gpui \
                 showcase's own constant (unstated-sizes spec §3.1)"
            ),
        );
    }
    out.response.rect.height()
}

/// The in-window menu bar (Linux, Windows, and macOS under `cfg(test)`; macOS has the system
/// menu bar otherwise). `MenuBar::style` takes `menu_bar_modifier(ui)`, the `Role::Menu` cell
/// with the theme's menu-bar title fields, and `MenuConfig::style` `Role::Menu` through
/// `role_modifier` (§4.2); each open menu's own `Ui` is styled and recorded as `Role::Menu`
/// too.
#[cfg(not(all(target_os = "macos", not(test))))]
fn menu_bar(app: &mut App, ui: &mut egui::Ui) -> egui::Response {
    let App {
        registry,
        pending,
        open_menu,
        ..
    } = app;
    let normal = RoleVariant::Normal;
    demo::menu_bar(
        registry,
        ui,
        Role::Menu,
        normal,
        "Menu bar",
        |ui, bar, menu_seam, registry| {
            bar.ui(ui, |ui| {
                for (menu, items) in Action::MENUS {
                    let key = menu.to_lowercase();
                    let title =
                        demo::lined(ui, Action::marked_title(menu), egui::TextStyle::Button);
                    // The title of the open menu is the bar's current item, drawn in the bar's
                    // open look, `menu_bar.item(OPEN)` and `menu_bar.item_label(OPEN)`, whether
                    // or not the pointer is over it, as a desktop menu bar marks the item whose
                    // menu is open: the widgets crate's `BarTitle`.
                    let (title_response, _) = menu::BarTitle::mnemonic(title).show(ui, |ui| {
                        // The popup's frame, built from the menu's modifier before the body's
                        // cell style replaces it (`egui-0.37.0/src/containers/popup.rs:650-651`).
                        let (margin, stroke) =
                            (ui.spacing().menu_margin, ui.visuals().window_stroke.width);
                        let open = demo::styled_menu(registry, ui, Role::Menu, normal);
                        // The Theme menu's rows, the one menu the three showcases share.
                        let ids: &[&str] = if key == "theme" {
                            &THEME_MENU_ROWS
                        } else {
                            &[]
                        };
                        for (index, item) in items.iter().enumerate() {
                            let id = ids.get(index).copied();
                            match item {
                                None => {
                                    let r = open.add(registry, ui, "Separator · menu", |ui| {
                                        menu::separator(ui)
                                    });
                                    if let Some(id) = id {
                                        // The element is the line, not the room around it.
                                        registry.name(id, &r);
                                        registry.place(ui, id, menu_separator_line(ui, &r));
                                    }
                                }
                                Some(action) => {
                                    // The label one line box tall, as the menu bar's titles are.
                                    let label = demo::lined(
                                        ui,
                                        action.marked_label(),
                                        egui::TextStyle::Button,
                                    );
                                    let mut item = menu::Item::mnemonic(label);
                                    let shortcut =
                                        action.shortcut().map(|s| shortcut_text(ui.ctx(), &s));
                                    if let Some(shortcut) = &shortcut {
                                        item = item.shortcut(shortcut.clone());
                                    }
                                    let r = open.add(registry, ui, "Menu item", |ui| ui.add(item));
                                    if let Some(id) = id {
                                        registry.tag(id, &r);
                                        if let Some(shortcut) = &shortcut {
                                            // The item lays the shortcut out flush right in its
                                            // right padding, in the button's font.
                                            let size = egui::WidgetText::from(shortcut.clone())
                                                .into_galley(
                                                    ui,
                                                    Some(egui::TextWrapMode::Extend),
                                                    f32::INFINITY,
                                                    egui::FontSelection::Style(
                                                        egui::TextStyle::Button,
                                                    ),
                                                )
                                                .size();
                                            let pad = menu_item_right_padding(ui);
                                            let rect = egui::Rect::from_min_size(
                                                egui::pos2(
                                                    r.rect.right() - pad - size.x,
                                                    r.rect.center().y - 0.5 * size.y,
                                                ),
                                                size,
                                            );
                                            registry.place(ui, &format!("{id}.shortcut"), rect);
                                        }
                                    }
                                    if r.clicked() {
                                        pending.push(*action);
                                        ui.close();
                                    }
                                }
                            }
                        }
                        if key == "theme" {
                            // The popup's frame around its rows: its margin and its stroke,
                            // spelled in `f32` as egui's `Rect + Margin` computes it
                            // (`epaint/src/margin.rs:241-251`).
                            let rows = ui.min_rect();
                            let rect = egui::Rect::from_min_max(
                                egui::pos2(rows.min.x - margin.leftf(), rows.min.y - margin.topf()),
                                egui::pos2(
                                    rows.max.x + margin.rightf(),
                                    rows.max.y + margin.bottomf(),
                                ),
                            )
                            .expand(stroke);
                            registry.place(ui, "chrome.menu.theme", rect);
                        }
                    });
                    menu_seam.record(registry, &title_response, "Menu button");
                    registry.tag(&format!("chrome.menu_bar.{key}"), &title_response);
                    let popup = egui::Popup::default_response_id(&title_response);
                    // `--open-menu`: the menu opens as a click on its title opens it, through
                    // the popup's memory (`egui/src/containers/popup.rs:237-243`, `:679-681`),
                    // and shows from the next pass on.
                    if open_menu.as_deref() == Some(key.as_str()) {
                        egui::Popup::open_id(ui.ctx(), popup);
                        *open_menu = None;
                    }
                }
            })
            .response
        },
    )
}

/// What a chrome button shows: gpui-component's `IconName` by its name in the chosen set, or
/// the one an `IconRole` stands for.
#[derive(Clone, Copy)]
enum ChromeButtonIcon {
    Named(demo::ChromeIcon),
    Role(IconRole),
}

/// A chrome button's icon of the chosen set and theme at `size`, or `None` where they lack it.
fn chrome_button_image(
    cache: &mut demo::IconCache,
    ui: &egui::Ui,
    icon: ChromeButtonIcon,
    (set, icon_theme): &(IconSet, Option<String>),
    size: f32,
) -> Option<egui::Image<'static>> {
    match icon {
        ChromeButtonIcon::Named(icon) => {
            demo::named_image(cache, ui, icon, *set, icon_theme.as_deref(), size)
        }
        ChromeButtonIcon::Role(role) => {
            demo::role_image(ui, role, *set, icon_theme.as_deref(), size)
        }
    }
}

/// The side-panel toggle while on, a flat button that is checked (0.8.0 spec §10, rule 0a), at
/// rest: its colours, `button.body(CHECKED; variant=Flat).fill` and
/// `button.label(CHECKED; variant=Flat).color` where the theme states each, as the widgets
/// crate's button reads them and the Basic page's toggle reads its own ([`ToggleOn`],
/// `pages::basic::toggle_on_at`).
pub(crate) fn toggle_checked(r: Option<&native_theme::ResolvedTheme>) -> ToggleOn {
    toggle_on_at(
        r,
        native_theme::ButtonQuery::flat().with_state(WidgetState::CHECKED),
    )
}

/// The side-panel toggle's icon colour, `button.icon(<state>; variant=Flat).color` in the state
/// `(hovered, pressed)` of the toggle's previous response, `PRESSED`'s pressed and `HOVER`'s
/// hovered, with `CHECKED` while on (`(CHECKED | <state>)`), where the theme states it, as
/// [`demo::tool_icon_color`] takes the tool buttons' and the edit switch's: egui has no
/// treatment of `CHECKED` for a button's image (a selected button changes only its fills and
/// text stroke, egui-0.37.0 `src/theme/default_style.rs`) and draws the image alike in every
/// state (`Button::image_tint_follows_text_color` is off by default, `src/widgets/button.rs`),
/// so the plain query's answer holds wherever it is stated, a colour stated at rest holding in
/// every state no rule states one for (0.8.0 spec §10, rule 0). `None` where it states none: the
/// toggle's icon then takes the label's ([`toggle_label_colour`]). The Pages menu's caret, a flat
/// button's icon that is never checked, takes it closed, in the state of the menu button's previous
/// response ([`page_tabs`]), and where it is `None` the text colour it loads in.
pub(crate) fn toggle_icon_colour(
    r: Option<&native_theme::ResolvedTheme>,
    open: bool,
    (hovered, pressed): (bool, bool),
) -> Option<egui::Color32> {
    use native_theme::{ButtonQuery, IconStated};
    let r = r?;
    let state = if pressed {
        WidgetState::PRESSED
    } else if hovered {
        WidgetState::HOVER
    } else {
        WidgetState::NONE
    };
    let state = if open {
        WidgetState::CHECKED | state
    } else {
        state
    };
    let icon = r.button.icon(ButtonQuery::flat().with_state(state));
    icon.stated
        .contains(IconStated::COLOR)
        .then(|| demo::icon_colour(&icon))
}

/// The colour the side-panel toggle, `open` or not, letters a label in, in the state
/// `(hovered, pressed)` of its previous response, as the widgets crate's flat button does
/// (`native_theme_egui_widgets::button::Button`): while on, the colour a rule of the installed
/// 0.8.0 theme states for `CHECKED` in that state or at rest, else egui's selected button's, on
/// whose fill the toggle then stands (material-3 states no checked flat button); while off,
/// `button.label(<state>; variant=Flat).color`, else the scope's own for the state. The toggle's
/// icon takes it where the theme states no icon colour ([`toggle_icon_colour`]), as the gpui and
/// iced showcases' toggles draw theirs.
pub(crate) fn toggle_label_colour(
    ui: &egui::Ui,
    open: bool,
    (hovered, pressed): (bool, bool),
) -> egui::Color32 {
    use native_theme::ButtonQuery;
    use native_theme_egui::{state_text_color_of, text_color_of};
    let variant = if open {
        RoleVariant::Selected
    } else {
        RoleVariant::Normal
    };
    let mut visuals = demo::scope_style(ui, Role::Button, variant).visuals;
    let scheme = ui.ctx().theme();
    let state = if pressed {
        WidgetState::HOVER | WidgetState::PRESSED
    } else if hovered {
        WidgetState::HOVER
    } else {
        WidgetState::NONE
    };
    let stated = demo::value(ui, |r| {
        let _ = native_theme_egui::flat_button(r, scheme, &mut visuals);
        let label = |state, asked| {
            let query = ButtonQuery::flat().with_state(state);
            r.button.label(query.asking(asked))
        };
        if open {
            let on = WidgetState::CHECKED;
            let rest = state_text_color_of(&label(on, on));
            let own = label(on | state, on);
            let ruled = rest.is_some() || state_text_color_of(&own).is_some();
            text_color_of(&own).filter(|_| ruled).or(rest)
        } else if state == WidgetState::NONE {
            text_color_of(&label(state, state))
        } else {
            None
        }
    })
    .flatten();
    stated.unwrap_or(if open {
        visuals.selection.stroke.color
    } else if pressed {
        visuals.widgets.active.text_color()
    } else if hovered {
        visuals.widgets.hovered.text_color()
    } else {
        visuals.widgets.inactive.text_color()
    })
}

/// The notes naming the checked colours and outline `r` states for the side-panel toggle while
/// on, `[fill, text, outline]`, each `None` where no rule states it for `CHECKED` in any state
/// the toggle is drawn in: at the flat button's own homes, with the theme's values, which the
/// Widget Info rows, at the push button's homes, do not show, as the gpui showcase names them
/// (`info::buttons::native_ghost_checked`). The widgets crate's button draws, in each state, the
/// theme's answer for it with `CHECKED` where the theme states the value for `CHECKED` by 0.8.0
/// spec §2's two queries (`native_theme_egui_widgets::button::Button`): where a value is unstated
/// at rest but so stated under the pointer (`CHECKED|HOVER`), pressed (`CHECKED|HOVER|PRESSED`)
/// or focused (`CHECKED|FOCUS_VISIBLE` by a key, `CHECKED|FOCUSED` otherwise), the note names
/// those states' homes and values.
pub(crate) fn toggle_stated_notes(
    r: Option<&native_theme::ResolvedTheme>,
) -> [Option<(&'static str, String)>; 3] {
    use native_theme::{ButtonQuery, Paint, PartStated, Stroke, TextStated};
    let Some(r) = r else {
        return [None, None, None];
    };
    // the query at `CHECKED | state`, asking `CHECKED`
    let at = |state: WidgetState| {
        ButtonQuery::flat()
            .with_state(WidgetState::CHECKED | state)
            .asking(WidgetState::CHECKED)
    };
    let paint = |fill: &Paint| match fill {
        Paint::Solid(colour) => format!(" {colour}"),
        _ => ", its layers as egui paints them".to_owned(),
    };
    let line = |stroke: &Stroke| match stroke.prevailing() {
        Stroke::Uniform { width, color, .. } => format!(" {width} px {color}"),
        _ => " none".to_owned(),
    };
    let states = [
        (WidgetState::HOVER, "under the pointer", "HOVER"),
        (
            WidgetState::HOVER | WidgetState::PRESSED,
            "pressed",
            "HOVER|PRESSED",
        ),
        (
            WidgetState::FOCUS_VISIBLE,
            "focused by a key",
            "FOCUS_VISIBLE",
        ),
        (WidgetState::FOCUSED, "focused otherwise", "FOCUSED"),
    ];
    // The values of a value unstated at rest, each `<when> <home> <value>` where the state's own
    // query states it for `CHECKED`, joined; `None` where none does.
    let in_states = |part: &str, property: &str, value: &dyn Fn(WidgetState) -> Option<String>| {
        let drawn: Vec<String> = states
            .into_iter()
            .filter_map(|(state, when, name)| {
                value(state).map(|value| {
                    format!("{when} button.{part}(CHECKED|{name}; variant=Flat).{property}{value}")
                })
            })
            .collect();
        (!drawn.is_empty()).then(|| {
            format!(
                "not stated at rest; {}, where a rule states it for CHECKED with that state \
                 (0.8.0 spec §2's two queries)",
                drawn.join(", ")
            )
        })
    };
    let fill_at = |state| {
        let body = r.button.body(at(state));
        (body.from_state.contains(PartStated::FILL) && demo::drawn_fill(&body).is_some())
            .then(|| paint(&body.fill))
    };
    let text_at = |state| {
        let label = r.button.label(at(state));
        (label.from_state.contains(TextStated::COLOR)
            && native_theme_egui::text_color_of(&label).is_some())
        .then(|| format!(" {}", label.color))
    };
    let pen_at = |state| {
        let body = r.button.body(at(state));
        (body.from_state.contains(PartStated::STROKE) && demo::stated_pen(&body).is_some())
            .then(|| line(&body.stroke))
    };
    let rest_or = |home: &str, rest: Option<String>, part: &str, property: &str, value| match rest {
        Some(value) => Some(format!(
            "{home}{value} at rest; in each other state the theme's answer for it with \
             CHECKED, where stated"
        )),
        None => in_states(part, property, value),
    };
    let fill = rest_or(
        "button.body(CHECKED; variant=Flat).fill",
        fill_at(WidgetState::NONE),
        "body",
        "fill",
        &fill_at,
    )
    .map(|stated| ("fill while on", format!("{stated} ({DRAWN_BY_WIDGET})")));
    let text = rest_or(
        "button.label(CHECKED; variant=Flat).color",
        text_at(WidgetState::NONE),
        "label",
        "color",
        &text_at,
    )
    .map(|stated| {
        (
            "text colour while on",
            format!("{stated} ({DRAWN_BY_WIDGET})"),
        )
    });
    let outline = rest_or(
        "button.body(CHECKED; variant=Flat).stroke",
        pen_at(WidgetState::NONE),
        "body",
        "stroke",
        &pen_at,
    )
    .map(|stated| ("outline while on", format!("{stated} ({DRAWN_BY_WIDGET})")));
    [fill, text, outline]
}

/// The call that draws a button of the widgets crate, as a note names it.
const DRAWN_BY_WIDGET: &str = "native-theme-egui-widgets button::Button";

/// A Ghost button, as the gpui showcase's toolbar and status-bar buttons are (parity rule R4),
/// for a `Ui` made Ghost with `demo::ghost`: unframed at rest (`frame_when_inactive(false)`) and
/// filled on hover. Its icon in its square (`demo::in_icon_square`) where the set has one, else
/// its tooltip's text as its label, as gpui's (`showcase-gpui/demo.rs`).
fn ghost_button(
    image: Option<(egui::Image<'static>, f32)>,
    label: &'static str,
) -> egui::Button<'static> {
    match image {
        Some((image, size)) => egui::Button::new(demo::in_icon_square(image, size)),
        None => egui::Button::new(label),
    }
    .frame_when_inactive(false)
}

/// The kind a Ghost button records, as the gpui showcase names its toolbar and status-bar
/// buttons (`showcase-gpui/info/chrome.rs:491-496`, `:1023-1027`).
fn ghost_kind(drawn: bool, selected: bool) -> &'static str {
    match (drawn, selected) {
        (true, true) => "Button · Ghost, icon, selected",
        (true, false) => "Button · Ghost, icon",
        (false, true) => "Button · Ghost, labelled, selected",
        (false, false) => "Button · Ghost, labelled",
    }
}

/// The gpui showcase's toolbar (`showcase-gpui/chrome.rs:191-248`): three tool buttons in its
/// order — the command palette, a theme reload, Preferences — each with a tooltip naming it
/// and its shortcut. Each is a toolbar item, drawn in the toolbar's own scope: its icon at
/// `toolbar.button_icon(NONE).size` of the installed 0.8.0 theme (`demo::tool_icon_size`; where
/// it states none, the button's label in place of its icon, which its Widget Info names), a
/// label in the scope's `Button` text, the items the scope's `item_spacing.x` apart
/// (`toolbar.item_gap`, else the connector's `layout.widget_gap`, else [`TOOLBAR_GAP`]), the
/// row as tall as the scope's `interact_size.y` — `toolbar.bar(NONE).min_size[1]` less the
/// bar's padding where the theme states a bar height (connector spec §6.10), less `shrink`, the
/// room the panel's margin grew by in [`chrome_bar`]. Each is a toolbar button
/// (`demo::toolbar_button`) inside `toolbar.button(NONE).margin` where the theme states one, its
/// own height, at least `toolbar.button(NONE).min_size` where stated, and with its icon
/// `toolbar.image_button_width` wide where that is (`demo::tool_least_size`),
/// centred in the row, the odd point below (kde-more.md K266)
/// (`native_theme_egui_widgets::button::in_tool_margin`, as the widgets crate's tool button):
/// filled at rest in `toolbar.button(NONE).fill` where the theme states it, else
/// Ghost, transparent at rest, padded by `button.body(NONE).padding`, and
/// hovered and pressed in the scope's own fills and outlines; one showing its label alone the
/// widgets crate's tool button, a push button, where the theme draws such a button so
/// (`demo::text_tool_pushed`).
/// The icons are gpui's: `SquareTerminal` and `RotateCw` by their names in the chosen set,
/// Settings by its role, loaded as the Icons page loads them — a freedesktop icon from the
/// chosen theme in the text colour, a bundled key tinted it (§9.2, §10.4), or in the colour
/// `toolbar.button_icon(<state>).color` states for the state of the button's previous response
/// (`demo::tool_icon_color`).
fn toolbar(app: &mut App, ui: &mut egui::Ui, shrink: f32) {
    let chosen = app.chosen_icons();
    let App {
        registry,
        atlas,
        pending,
        icon_cache,
        ..
    } = app;
    let r = atlas.shown(ui.ctx());
    let icon_size = demo::tool_icon_size(r);
    let gap_unstated = toolbar_gap_unstated(ui);
    let toolbar_row = |ui: &mut egui::Ui, bar: demo::Applied, registry: &mut Registry| {
        fit_row(ui, shrink);
        // egui centres each widget in the row as high as it is when the widget is laid, so a
        // label before a taller icon button would stand above its middle: the row starts at the
        // tallest button's height of the last pass
        let tallest_key = egui::Id::unique(("chrome state", "chrome.toolbar tallest"));
        let kept = ui.ctx().data(|d| d.get_temp::<f32>(tallest_key));
        let bar_height = ui.spacing().interact_size.y;
        let laid = bar_height.max(kept.unwrap_or_default());
        ui.spacing_mut().interact_size.y = laid;
        let mut tallest = 0.0_f32;
        let row = ui.horizontal(|ui| {
            // `TOOLBAR_GAP` where the theme states neither gap, at the chrome's toolbar alone:
            // the Basic page's icon row keeps the scope's own, as gpui's has no constant.
            if gap_unstated {
                ui.spacing_mut().item_spacing.x = TOOLBAR_GAP;
            }
            for (icon, label, action, id) in [
                (
                    ChromeButtonIcon::Named(demo::ChromeIcon::SquareTerminal),
                    "Command Palette",
                    Action::OpenCommandPalette,
                    "chrome.toolbar.command_palette",
                ),
                (
                    ChromeButtonIcon::Named(demo::ChromeIcon::RotateCw),
                    "Reload System Theme",
                    Action::ReloadTheme,
                    "chrome.toolbar.reload_theme",
                ),
                (
                    ChromeButtonIcon::Role(IconRole::ActionSettings),
                    "Preferences",
                    Action::OpenPreferences,
                    "chrome.toolbar.preferences",
                ),
            ] {
                let key = egui::Id::unique(("chrome state", id));
                let was = demo::previous_state(ui, key);
                let mut filled = false;
                let tint = demo::tool_icon_color(r, was, false);
                let image = demo::loaded_in(ui, tint, |ui| {
                    icon_size
                        .and_then(|size| chrome_button_image(icon_cache, ui, icon, &chosen, size))
                });
                let kind = ghost_kind(image.is_some(), false);
                let drawn = image.is_some().then_some(icon_size).flatten();
                let pushed = image.is_none() && demo::text_tool_pushed(r);
                let response = if pushed {
                    // its label alone, a push button, as the widgets crate's tool button draws it
                    bar.add(registry, ui, kind, |ui| {
                        let r = ui.add(ThemedButton::new(label).kind(ButtonKind::Tool));
                        r.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, true, label)
                        });
                        r
                    })
                } else {
                    in_tool_margin(ui, |ui| {
                        ui.scope(|ui| {
                            filled = demo::toolbar_button(ui, r);
                            bar.add(registry, ui, kind, |ui| {
                                // framed at rest where the theme fills it at rest, at least the
                                // tool button's least size where stated
                                let button = ghost_button(image.zip(icon_size), label);
                                let button = demo::tool_least_size(ui, button, r, drawn.is_some())
                                    .frame_when_inactive(filled);
                                let r = ui.add(button);
                                r.widget_info(|| {
                                    egui::WidgetInfo::labeled(egui::Role::Button, true, label)
                                });
                                r
                            })
                        })
                        .inner
                    })
                };
                demo::remember_state(ui, key, was, &response);
                tallest = tallest.max(demo::tool_box_height(response.rect, r, pushed));
                if pushed {
                    registry.pushed_tool_last(RoleVariant::Normal);
                } else {
                    registry.tool_rest_last(filled);
                }
                if icon_size.is_none() {
                    registry.note_last(
                        "icon size",
                        "not stated by the theme (toolbar.button_icon(NONE).size): the button's \
                         label in place of its icon",
                    );
                }
                registry.tag(id, &response);
                if let Some(size) = drawn {
                    place_icon(registry, ui, id, &response, size);
                }
                tooltip(registry, ui, &response, label, action.shortcut());
                if response.clicked() {
                    pending.push(action);
                }
            }
            // The bar spans the window, as a toolbar does: the rest of the row is its own surface.
            ui.allocate_space(egui::Vec2 {
                x: ui.available_width(),
                ..egui::Vec2::ZERO
            });
        });
        if kept != Some(tallest) {
            ui.ctx().data_mut(|d| d.insert_temp(tallest_key, tallest));
        }
        if bar_height.max(tallest) != laid {
            ui.ctx()
                .request_discard("the toolbar's buttons are centred in the tallest one's row");
        }
        row.response
    };
    let row = demo::scoped_container(
        registry,
        ui,
        Role::Toolbar,
        RoleVariant::Normal,
        "Toolbar",
        toolbar_row,
    );
    registry.name("chrome.toolbar", &row);
}

/// The icon part `<id>.icon` of an icon-only button: egui centres a `Button::image`'s image,
/// `size` square, in the button's padding.
pub(crate) fn place_icon(
    registry: &mut Registry,
    ui: &egui::Ui,
    id: &str,
    button: &egui::Response,
    size: f32,
) {
    let rect = egui::Rect::from_center_size(button.rect.center(), egui::Vec2::splat(size));
    registry.place(ui, &format!("{id}.icon"), rect);
}

/// `Tooltip::for_enabled`, its `popup` given the tooltip surface's frame and the `Role::Tooltip`
/// modifier through `demo::surfaced`, the Overlays page's spelling (§10.4;
/// `Response::on_hover_text` takes neither): `text`, then the action's shortcut in the
/// menus' spelling (`shortcut_text`), weak, as gpui's `action_tooltip`
/// shows the key binding (`showcase-gpui/demo.rs`, `action_tooltip`).
fn tooltip(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    response: &egui::Response,
    text: &str,
    shortcut: Option<egui::KeyboardShortcut>,
) {
    let tooltip_role = Some((Role::Tooltip, RoleVariant::Normal));
    let shortcut = shortcut.map(|s| shortcut_text(ui.ctx(), &s));
    demo::surfaced(
        reg,
        ui,
        Surface::Tooltip,
        false,
        tooltip_role,
        "Tooltip",
        |_, chrome, reg| {
            let mut tip = egui::Tooltip::for_enabled(response);
            tip.popup = tip.popup.frame(chrome.frame);
            if let Some(modifier) = chrome.modifier {
                tip.popup = tip.popup.style(modifier);
            }
            tip.show(|ui| {
                demo::scoped_container(
                    reg,
                    ui,
                    Role::Tooltip,
                    RoleVariant::Normal,
                    "Tooltip row",
                    |ui, label, reg| {
                        ui.horizontal(|ui| {
                            label.add(reg, ui, "Label · tooltip", |ui| ui.label(text));
                            if let Some(shortcut) = shortcut {
                                label.add(reg, ui, "Label · shortcut", |ui| ui.weak(shortcut));
                            }
                        })
                        .response
                    },
                );
            })
            .map(|out| out.response)
        },
    );
}

/// The status bar, as the gpui showcase's (`showcase-gpui/chrome.rs:325-365`,
/// `showcase-gpui/demo.rs:1123-1202`, `:1552-1605`): the side-panel toggle, a small Ghost button
/// with gpui's `PanelLeft` icon at `icons.sizes.small` (its label where the theme states no such
/// size), selected while the panel shows; then the environment as one line joined by " · ", cut
/// short in the room the title leaves; the shown Widget Info's title flush right. The items
/// stand `status_bar.item_gap` apart where the theme states it (kde-more.md K811), else egui's
/// `item_spacing.x`, noted. A side `status_bar.bar.padding` leaves unstated is padded as gpui-component pads its
/// `StatusBar`, which the gpui showcase's keeps ([`status_bar_padding`]), where the panel frame
/// would keep egui's own (8 across, 2 down).
pub(crate) fn status_bar(app: &mut App, ui: &mut egui::Ui) {
    let status_role = Some((Role::StatusBar, RoleVariant::Normal));
    let mut seams = PanelSeams::apply(
        ui,
        Surface::Panel(PanelSide::Bottom),
        status_role,
        status_role,
    );
    let stated =
        demo::value(ui, |r| native_theme_egui::padding_of(&r.status_bar.bar)).unwrap_or([None; 4]);
    let (vertical, horizontal) = status_bar_padding(ui);
    // inside the lines the bar's frame draws on its sides, as the frame's own margin is
    let lines =
        demo::value(ui, |r| demo::bar_side_lines(&r.status_bar.bar, 0)).unwrap_or([None; 4]);
    seams.frame.inner_margin = demo::pad_unstated(
        seams.frame.inner_margin,
        stated,
        demo::inside_lines([vertical, horizontal, vertical, horizontal], lines),
    );
    let chosen = app.chosen_icons();
    // the space between the bar's items, the toggle, the environment and the title, where the
    // theme states it (`status_bar.item_gap`, kde-more.md K811), else egui's own
    let stated_gap = demo::value(ui, |r| r.status_bar.item_gap);
    let gap = stated_gap.flatten();
    let gap_unstated = stated_gap == Some(None);
    let out = egui::Panel::bottom("status-bar")
        .frame(seams.frame)
        .show_separator_line(ui.native_separator_line(Surface::Panel(PanelSide::Bottom)))
        .show(ui, |ui| {
            let bar = seams.enter(ui);
            let environment = environment(app, ui.ctx()).join(" · ");
            let title = app.status_title();
            let icon_size = demo::small_icon_size(ui);
            // The model states no status-bar height: the bar sizes to its content, one line of
            // `status_bar.label` (`Body` in the bar's scope) and the side-panel toggle, a flat
            // button, and its padding. `ui.horizontal` makes its row
            // `interact_size.y` tall and centres what it holds on that height
            // (`egui/src/ui.rs:2376-2379`), so the row is set to the taller of the two.
            // The toggle's icon, where the theme states its size and the set has it; without
            // one the toggle is its label, whose button egui sizes itself. It loads in the
            // colour the theme states for it ([`toggle_icon_colour`]) in the state of the
            // toggle's previous response, else in the one it letters a label in there
            // ([`toggle_label_colour`]).
            let toggle_key = egui::Id::unique(("chrome state", "chrome.status_bar.toggle"));
            let was = demo::previous_state(ui, toggle_key);
            let colour = toggle_icon_colour(app.atlas.shown(ui.ctx()), app.side_panel_visible, was)
                .unwrap_or_else(|| toggle_label_colour(ui, app.side_panel_visible, was));
            let image = demo::loaded_in(ui, Some(colour), |ui| {
                icon_size.and_then(|size| {
                    chrome_button_image(
                        &mut app.icon_cache,
                        ui,
                        ChromeButtonIcon::Named(demo::ChromeIcon::PanelLeft),
                        &chosen,
                        size,
                    )
                })
            });
            let line = ui.text_style_height(&egui::TextStyle::Body);
            let toggle = icon_size
                .filter(|_| image.is_some())
                .map_or(line, |size| demo::tool_button_height(ui, size));
            ui.spacing_mut().interact_size.y = line.max(toggle);
            ui.horizontal(|ui| {
                if let Some(gap) = gap {
                    ui.spacing_mut().item_spacing.x = gap;
                }
                let label = "Toggle Side Panel";
                let open = app.side_panel_visible;
                let rest = open.then(|| toggle_checked(app.atlas.shown(ui.ctx())));
                let stated = open.then(|| toggle_stated_notes(app.atlas.shown(ui.ctx())));
                let App {
                    registry,
                    side_panel_visible,
                    ..
                } = app;
                let kind = ghost_kind(image.is_some(), open);
                let drawn = image.is_some().then_some(icon_size).flatten();
                // The widgets crate's flat button, held on while the side panel shows: drawn in
                // the theme's `button.body(<state>; variant=Flat)` and `.label` of the state it
                // is drawn in, with `CHECKED` while on, its frame hidden at rest while off.
                let toggle = demo::widget(
                    registry,
                    ui,
                    Role::Button,
                    RoleVariant::Normal,
                    kind,
                    |ui| {
                        let atoms = match image.zip(icon_size) {
                            Some((image, size)) => demo::in_icon_square(image, size).into_atoms(),
                            None => label.into_atoms(),
                        };
                        let r = ui.add(
                            ThemedButton::new(atoms)
                                .kind(ButtonKind::Flat)
                                .selected(open),
                        );
                        r.widget_info(|| {
                            egui::WidgetInfo::selected(egui::Role::Button, true, open, label)
                        });
                        r
                    },
                );
                demo::remember_state(ui, toggle_key, was, &toggle);
                if !open {
                    registry.ghost_last();
                }
                // Where the theme states no checked colour, what the toggle that is on is drawn
                // in instead.
                let unstated = rest.map(|on| {
                    [
                        on.fill_note("button.body(CHECKED; variant=Flat).fill"),
                        on.text_note("button.label(CHECKED; variant=Flat).color")
                            .filter(|_| drawn.is_none()),
                    ]
                });
                for (what, note) in unstated.into_iter().flatten().flatten() {
                    registry.note_last(what, &note);
                }
                // Where it states them, the checked colours drawn, at their own homes.
                let stated = stated
                    .map(|[fill, text, outline]| [fill, text.filter(|_| drawn.is_none()), outline]);
                for (what, note) in stated.into_iter().flatten().flatten() {
                    registry.note_last(what, &note);
                }
                if icon_size.is_none() {
                    registry.note_last(
                        "icon size",
                        "not stated by the theme (icons.sizes.small): the button's label in \
                         place of its icon",
                    );
                }
                registry.tag("chrome.status_bar.toggle", &toggle);
                if let Some(size) = drawn {
                    place_icon(registry, ui, "chrome.status_bar.toggle", &toggle, size);
                }
                tooltip(
                    registry,
                    ui,
                    &toggle,
                    label,
                    Action::ToggleSidePanel.shortcut(),
                );
                if toggle.clicked() {
                    *side_panel_visible = !open;
                }
                // The bar's own role, not the base style: its separator line and its text are
                // `status_bar`'s (§10.4).
                let Some(bar) = bar else { return };
                // The shown Widget Info's title, flush right (§10.4), laid out first so it keeps
                // its width; the environment then takes the room left of it, cut short with an
                // ellipsis where it is wider, its whole text on hover (egui 0.36.2
                // `widgets/label.rs:284-293`), as the gpui showcase's environment shrinks alone
                // (`showcase-gpui/demo.rs`, `status_bar`'s `truncate`).
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !title.is_empty() {
                        let label = bar.add(registry, ui, "Label · shown info", |ui| {
                            ui.label(demo::lined(ui, title, egui::TextStyle::Body))
                        });
                        registry.tag("chrome.status_bar.shown", &label);
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let label = bar.add(registry, ui, "Label · environment", |ui| {
                            let text = demo::lined(ui, environment, egui::TextStyle::Body);
                            ui.add(egui::Label::new(text).truncate())
                        });
                        registry.tag("chrome.status_bar.environment", &label);
                    });
                });
            });
        });
    seams.record(&mut app.registry, &out.response, "Status bar");
    app.registry.tag("chrome.status_bar", &out.response);
    if gap_unstated {
        app.registry.note_element(
            "chrome.status_bar",
            "item gap",
            "not stated by the theme (status_bar.item_gap): egui's item_spacing.x between the \
             toggle, the environment and the title",
        );
    }
    if let Some(sides) = demo::unstated_sides(stated) {
        app.registry.note_element(
            "chrome.status_bar",
            "padding",
            &format!(
                "not stated by the theme on {sides}: gpui-component's StatusBar padding, which \
                 the gpui showcase's status bar keeps (py_1 / px_2: a quarter of \
                 typography.body.size_px above and below, {vertical}px, and a half at the sides, \
                 {horizontal}px, each rounded to a whole point with a half toward zero, as gpui \
                 rounds a padding)"
            ),
        );
    }
}

/// gpui-component's `StatusBar` padding, `.py_1().px_2()` (gpui-component 0.9.1
/// `src/status_bar.rs:89-90`, `StatusBar`'s `render`): `rems(0.25)` above and below and
/// `rems(0.5)` at the sides, at the rem gpui-component sets to the theme's font size
/// (`src/root.rs:714`, `window.set_rem_size(cx.theme().font_size)`), which the gpui connector
/// fills with the body text's size, on the 0.8.0 model `typography.body.size_px`, which the
/// theme's resolve has scaled already (`native_theme_egui::font_size`; egui's own `Body` size without an
/// installed 0.8.0 theme); the padding the gpui showcase's status bar keeps where the theme
/// states none, as `(vertical, horizontal)` in logical pixels. egui's frame margin is whole
/// points, so each side is rounded to one as gpui rounds a padding before layout, a half toward
/// zero (gpui-pre 0.3.12 `src/taffy.rs:534-538`, `round_to_device_pixel`; `src/util.rs:130-133`,
/// `round_half_toward_zero`): at a scale of 1 the two bars are padded alike, 3 px above and
/// below a 14 px font, a quarter of it 3.5.
fn status_bar_padding(ui: &egui::Ui) -> (f32, f32) {
    let rem = demo::value(ui, native_theme_egui::font_size)
        .unwrap_or_else(|| egui::TextStyle::Body.resolve(ui.style()).size);
    let whole = |length: f32| (length.abs() - 0.5).ceil().copysign(length);
    (whole(rem / 4.0), whole(rem / 2.0))
}

/// The status bar's environment items (`native_theme_egui::status::environment_drawn`, the three showcases'
/// text): the desktop, the preset by its key (`default` by the preset it builds on), with the
/// palette laid over it, and the mode, then, of the installed 0.8.0 theme the window shows
/// (`OldAtlas::shown`), the body text's font by the family egui draws
/// (`demo::DrawnFamilies`) in its defined unit (§8.7), and the context it was resolved in: its
/// text scale and the preferences it sets (`native_theme_egui::status::environment_drawn`), where a level the
/// user asked for is held back the one used (`OldAtlas::contrast_held`), as Widget Info states
/// what is drawn and as the iced showcase's `status_environment`. The mode is the scheme the
/// theme was resolved in (`context.scheme`), which a palette may lock against the mode asked
/// for (`Theme::with_palette`), as the gpui showcase's status bar names it; without a
/// 0.8.0 theme, the scheme egui draws, and the desktop and the preset and mode alone.
pub(crate) fn environment(app: &App, ctx: &egui::Context) -> Vec<String> {
    let shown = app.atlas.shown(ctx);
    let dark = match shown {
        Some(t) => t.is_dark(),
        None => ctx.theme() == egui::Theme::Dark,
    };
    let mode = if dark { "dark" } else { "light" };
    let preset = match &app.settings.theme {
        ThemeChoice::Default => rows::default_label(&app.default_preset),
        ThemeChoice::Preset(key) => key.clone(),
    };
    // The palette laid over it, as the gpui showcase's status bar names it (`kde-breeze +
    // dracula`).
    let preset = match app.settings.palette {
        Some(palette) => format!("{preset} + {palette}"),
        None => preset,
    };
    let (Some(t), Some(families)) = (shown, crate::demo::DrawnFamilies::of(ctx, &app.atlas)) else {
        return vec![status::desktop(), format!("{preset} {mode}")];
    };
    let body = &t.typography.body;
    native_theme_showcase_support::status::environment_drawn(
        &preset,
        mode,
        body,
        families.drawn_at(&body.family, false),
        Some(&t.context),
    )
}

/// The side panel: `Role::Splitter` live on the root while it is shown, its body
/// in `Role::Sidebar`; not inside a scope (§10.4, the panel-in-scope note). As the gpui
/// showcase's (`showcase-gpui/demo.rs:1686-1720`): the settings padded by `container_margin`,
/// a separator and the inspector's tabs from edge to edge, the inspector's content padded too.
/// Where the theme states the side panel's own padding (`sidebar.container(NONE).padding`, the
/// left panel surface's inner margin) on any side, the panel keeps the stated sides, a side it
/// leaves unstated takes `container_margin` (none where that is unstated too), as the gpui
/// showcase's panel, where the panel frame would keep egui's own (8 across, 2 down), and its
/// content adds none. The settings' rows, and each label and its control, are
/// `layout.widget_gap` apart (the panel's `item_spacing`), or [`THEME_SETTINGS_GAP`] where the
/// theme states none. The panel as shown, for the splitter's mark ([`splitter_grip`]).
pub(crate) fn side_panel(app: &mut App, ui: &mut egui::Ui) -> Option<egui::Response> {
    let padding = demo::value(ui, |r| {
        native_theme_egui::padding_of(&r.sidebar.container(WidgetState::NONE))
    })
    .unwrap_or([None; 4]);
    let stated = padding.iter().any(Option::is_some);
    let container_margin = demo::metric(ui, |l| l.container_margin);
    let widget_gap = demo::metric(ui, |l| l.widget_gap);
    let mut seams = PanelSeams::apply(
        ui,
        Surface::Panel(PanelSide::Left),
        Some((Role::Splitter, RoleVariant::Normal)),
        Some((Role::Sidebar, RoleVariant::Normal)),
    );
    let (seams, margin) = if stated {
        seams.frame.inner_margin = demo::pad_unstated(
            seams.frame.inner_margin,
            padding,
            [container_margin.unwrap_or_default(); 4],
        );
        (seams, None)
    } else {
        (seams.unpadded(), container_margin)
    };
    let mut visible = app.side_panel_visible;
    app.hold_zone = None; // set again while the inspector is drawn
    // The splitter's line lies after the panel, in room the panel's frame reserves for it in its
    // outer margin (`egui/src/containers/panel.rs:917-925`), which the panel's size holds.
    let splitter = ui.visuals().widgets.noninteractive.bg_stroke.width;
    // The width the theme states for a side bar (`sidebar.width`), which egui's panel takes from
    // the application; `LEFT_PANEL_WIDTH` where it states none.
    let side_bar = demo::value(ui, |r| r.sidebar.width).flatten();
    let stated_width = side_bar.map(|width| width.in_window(ui.ctx().content_rect().width()));
    let panel = egui::Panel::left("side-panel").default_size(LEFT_PANEL_WIDTH + splitter);
    let out = native_theme_egui::sidebar_panel(ui, panel, ("side-panel", splitter), side_bar)
        .resizable(true)
        .frame(seams.frame)
        .show_collapsible(ui, &mut visible, |ui| {
            let Some(body) = seams.enter(ui) else {
                return;
            };
            // The settings, the separator, the tabs and the inspector follow one another with
            // no room between them: the separator is its line, the settings and the inspector
            // pad themselves; the settings keep the panel's spacing between their rows.
            let spacing = ui.spacing().item_spacing;
            ui.spacing_mut().item_spacing.y = 0.0;
            // The settings in a box of their own inside the padding, which Widget Info shows
            // over the room between their rows, as the gpui showcase's theme settings carry
            // their own info inside the side panel's padding (`demo::theme_settings`).
            let settings = padded(ui, margin, |ui| {
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing = spacing;
                    if widget_gap.is_none() {
                        ui.spacing_mut().item_spacing.y = THEME_SETTINGS_GAP;
                    }
                    settings_rows(app, ui, body);
                })
                .response
            });
            app.registry.record(
                &settings,
                demo::info(
                    "Theme settings",
                    vec![demo::Seam::Role(Role::Sidebar, RoleVariant::Normal)],
                ),
                true,
            );
            app.registry.tag("chrome.side_panel.settings", &settings);
            if widget_gap.is_none() {
                app.registry.note_element(
                    "chrome.side_panel.settings",
                    "the gap between rows",
                    &format!(
                        "not stated by the theme (layout.widget_gap): THEME_SETTINGS_GAP, \
                         {THEME_SETTINGS_GAP}px between the rows and between each label and its \
                         control, the gpui showcase's own constant (unstated-sizes spec §3.1)"
                    ),
                );
            }
            let mut line = 0.0;
            let separator = demo::scoped(
                &mut app.registry,
                ui,
                Role::Separator,
                RoleVariant::Normal,
                "Separator · side panel",
                |ui| {
                    line = ui.visuals().widgets.noninteractive.bg_stroke.width;
                    ui.add(egui::Separator::default().horizontal().spacing(line))
                },
            );
            app.registry.name("chrome.side_panel.separator", &separator);
            app.registry.place(
                ui,
                "chrome.side_panel.separator",
                separator_line(&separator, line),
            );
            inspector_tabs(app, ui, margin);
            // The inspector takes the rest of the panel and never sizes it. A resizable panel
            // keeps its content's width as its own (`egui/src/containers/panel.rs:893-896`),
            // and while a solid scroll bar's show animation leaves the area's inner width
            // fractional, egui rounds the content's room to whole pixels
            // (`egui/src/containers/scroll_area.rs:800-803`): content as wide as that room — the
            // Widget tab's title row with Copy flush right — is up to half a pixel wider than
            // the area, which `auto_shrink([false, false])` widens to it (`:1184-1195`), and the
            // panel kept every such fraction. So the area is laid out in a child `Ui` the panel
            // does not measure, and the panel advances past the room it gave it.
            let room = ui.available_rect_before_wrap();
            let mut inspector =
                ui.new_child(egui::UiBuilder::new().id_salt("inspector").max_rect(room));
            let area = inspector.native_scroll(
                egui::ScrollArea::vertical().auto_shrink([false, false]),
                false,
                |ui| padded(ui, margin, |ui| inspector_content(app, ui)),
            );
            ui.advance_cursor_after_rect(room);
            // The inspector is the room below the tabs, its scroll bar's included.
            app.registry.place(ui, "chrome.side_panel.inspector", room);
            // The content records nothing and is Widget Info's hold zone (§10.4).
            app.hold_zone = Some(area.inner_rect);
            #[cfg(test)]
            {
                app.inspector_scrolls = area.content_size.y > area.inner_rect.height();
            }
        });
    app.side_panel_visible = visible;
    if let Some(out) = &out {
        seams.record(&mut app.registry, &out.response, "Side panel");
        app.registry.name("chrome.side_panel", &out.response);
        let opened = match stated_width {
            Some(w) => format!(
                "sidebar.width, {w}px, handed to egui's Panel::default_size; the user resizes it"
            ),
            None => format!(
                "not stated by the theme (sidebar.width): LEFT_PANEL_WIDTH, {LEFT_PANEL_WIDTH}px, \
                 the gpui showcase's own constant; the user resizes it"
            ),
        };
        app.registry
            .note_element("chrome.side_panel", "the width it opens at", &opened);
        if let Some(sides) = demo::unstated_sides(padding).filter(|_| stated) {
            let note = match container_margin {
                Some(margin) => format!(
                    "not stated by the theme on {sides}: layout.container_margin, {margin}px, as \
                     the gpui showcase's side panel takes it"
                ),
                None => format!(
                    "not stated by the theme on {sides}, nor layout.container_margin: none, as \
                     the gpui showcase's side panel draws"
                ),
            };
            app.registry
                .note_element("chrome.side_panel", "padding", &note);
        }
        app.registry.note_element(
            "chrome.side_panel",
            "the splitter under the pointer",
            "its highlight fades in over animation_time (egui-0.38.0 src/ui.rs:977, \
             Ui::delayed_highlight), and is immediate under reduced motion, where the connector \
             sets animation_time to 0",
        );
        // egui paints the panel's line in its outer margin, at its outer edge, in the
        // splitter scope's `noninteractive.bg_stroke` (`egui/src/containers/panel.rs:909-931`).
        let rect = out.response.rect;
        let edge = rect.right();
        app.registry.place(
            ui,
            "chrome.side_panel",
            egui::Rect::from_x_y_ranges(rect.left()..=edge - splitter, rect.y_range()),
        );
        app.registry.place(
            ui,
            "chrome.splitter",
            egui::Rect::from_x_y_ranges(edge - splitter..=edge, rect.y_range()),
        );
    }
    out.map(|out| out.response)
}

/// The mark in the middle of the splitter's line (`splitter.grip`), over the side panel `panel`
/// and the central panel, which it may reach into: after both.
pub(crate) fn splitter_grip(ui: &egui::Ui, panel: &egui::Response) {
    native_theme_egui::splitter_grip(ui, (panel, PanelSide::Left), "side-panel");
}

/// The line a `Separator` paints across its response: `width` tall, centred in the room the
/// separator allocates (`egui/src/widgets/separator.rs`).
pub(crate) fn separator_line(separator: &egui::Response, width: f32) -> egui::Rect {
    egui::Rect::from_center_size(
        separator.rect.center(),
        egui::vec2(separator.rect.width(), width),
    )
}

/// The right padding of a menu item the widgets crate draws (`menu::Item`):
/// `menu.item(NONE).padding.right` where the theme states it, else the scope's
/// `spacing.button_padding.x`. Read for the in-window menu bar alone, as it is built.
#[cfg(not(all(target_os = "macos", not(test))))]
fn menu_item_right_padding(ui: &egui::Ui) -> f32 {
    let atlas = native_theme_egui::ThemeAtlas::from_ctx(ui.ctx());
    let [_, right, _, _] = atlas
        .as_ref()
        .and_then(|a| a.resolved(ui.ctx()))
        .map(|r| native_theme_egui::padding_of(&r.menu.item(WidgetState::NONE)))
        .unwrap_or_default();
    right.unwrap_or(ui.spacing().button_padding.x)
}

/// The line of a menu's separator the widgets crate draws (`menu::separator`): the
/// separator's room less `menu.separator(NONE)`'s margin, as high as its `min_size[1]`, where
/// the theme states them; else egui's own line in the room's middle ([`separator_line`]). Read
/// for the in-window menu bar alone, as it is built.
#[cfg(not(all(target_os = "macos", not(test))))]
fn menu_separator_line(ui: &egui::Ui, separator: &egui::Response) -> egui::Rect {
    let atlas = native_theme_egui::ThemeAtlas::from_ctx(ui.ctx());
    let part = atlas
        .as_ref()
        .and_then(|a| a.resolved(ui.ctx()))
        .map(|r| r.menu.separator(WidgetState::NONE));
    match part {
        Some(part) if matches!(part.min_size, [_, Some(_)]) => {
            let (m, room) = (&part.margin, separator.rect);
            egui::Rect::from_min_max(
                egui::pos2(room.left() + m.left, room.top() + m.top),
                egui::pos2(room.right() - m.right, room.bottom() - m.bottom),
            )
        }
        _ => separator_line(
            separator,
            ui.visuals().widgets.noninteractive.bg_stroke.width,
        ),
    }
}

/// A key binding as the menus and tooltips print it: the modifiers' names and the key's
/// symbol, `Ctrl+,`, as the iced and gpui showcases print theirs (`showcase-iced.rs:4488-4496`,
/// `showcase-gpui/chrome.rs:240`). `Context::format_shortcut` spells a key by its name outside
/// macOS (`Ctrl+Comma`: `ModifierNames::NAMES` is not short,
/// `egui/src/data/input/keyboard_shortcut.rs:30-34`); on macOS it is kept, its symbols short.
pub(crate) fn shortcut_text(ctx: &egui::Context, shortcut: &egui::KeyboardShortcut) -> String {
    if ctx.os().is_mac() {
        return ctx.format_shortcut(shortcut);
    }
    let names = egui::ModifierNames {
        is_short: true,
        ..egui::ModifierNames::NAMES
    };
    shortcut.format(&names, false)
}

/// `add` padded by `margin`, `layout.container_margin`, where the theme states one, and not at
/// all where it states none, as the gpui showcase's `with_padding`.
fn padded<R>(ui: &mut egui::Ui, margin: Option<f32>, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::NONE
        .inner_margin(margin.unwrap_or_default())
        .show(ui, add)
        .inner
}

/// A theme setting's label, above its control and as wide as its text, as the gpui showcase's
/// (`showcase-gpui/demo.rs:1652-1671`), in the side panel's font (`sidebar.item_label(NONE)`,
/// `Body` in the sidebar scope), recorded with the side panel body's role; the control names it
/// as its AccessKit label.
fn setting_label(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    body: demo::Applied,
    text: &'static str,
) -> egui::Response {
    body.add(reg, ui, "Label · theme setting", |ui| {
        ui.label(demo::lined(ui, text, egui::TextStyle::Body))
    })
}

/// Theme (`ComboBox` of `default` and the platform's presets), Palette (`ComboBox` of `none`
/// and the bundled palettes, [`crate::app::palette_rows`]), Mode (`ComboBox` of System, Light
/// and Dark), Icon theme (`ComboBox`), each under its label and as wide as the panel: the gpui
/// showcase's theme settings (`showcase-gpui/demo.rs:1620-1645`, `chrome.rs:254-299`), the
/// Palette row between Theme and Mode as there. The Palette row's label's hover text says what
/// the pages still on the 0.7.2 model show under a palette ([`crate::app::PALETTE_TOOLTIP`]).
fn settings_rows(app: &mut App, ui: &mut egui::Ui, body: demo::Applied) {
    let ctx = ui.ctx().clone();
    let theme = ctx.theme();
    let theme_rows = app.theme_rows();
    let current_theme = theme_rows
        .iter()
        .find(|(choice, _)| *choice == app.settings.theme)
        .map(|(_, label)| label.clone())
        .unwrap_or_default();
    let palette_rows = crate::app::palette_rows();
    let current_palette = app.settings.palette.unwrap_or(cli::NO_PALETTE).to_owned();
    // Where High contrast resolved the theme without the palette chosen (0.8.0 spec §6, resolution
    // step 1), the hover text says that too.
    let mut palette_hover = crate::app::PALETTE_TOOLTIP.to_owned();
    if let Some(held) = app
        .atlas
        .contrast_held(theme)
        .filter(|held| held.by_palette)
    {
        palette_hover.push(' ');
        palette_hover.push_str(&held.sentence());
        palette_hover.push('.');
    }
    let current_mode = app.settings.mode;
    // The shared crate's icon-theme rows (`rows::icon_rows`): `default` where the theme names an
    // available icon theme, `system`, the installed themes, Lucide, Material; the gpui
    // showcase adds its gpui-component row to them.
    let icon_rows: Vec<(IconSetChoice, String)> = rows::icon_rows(
        app.atlas.icon_set(),
        app.atlas.icon_theme(theme),
        &app.settings.installed_themes,
    )
    .into_iter()
    .map(|choice| {
        let text = choice.to_string();
        (choice, text)
    })
    .collect();
    let mode_rows: Vec<(ModeChoice, String)> = ModeChoice::ALL
        .into_iter()
        .map(|mode| (mode, Action::SetMode(mode).label().to_string()))
        .collect();
    let current_icon = app.settings.icon.clone();

    let registry = &mut app.registry;
    let picked_theme = setting(
        registry,
        ui,
        body,
        Setting {
            label: "Theme",
            element: "chrome.side_panel.settings.theme",
            kind: "ComboBox · Theme",
            row_kind: "Theme row",
            rows: &theme_rows,
            current: &app.settings.theme,
            current_text: current_theme,
            hover: None,
        },
    );
    let picked_palette = setting(
        registry,
        ui,
        body,
        Setting {
            label: "Palette",
            element: "chrome.side_panel.settings.palette",
            kind: "ComboBox · Palette",
            row_kind: "Palette row",
            rows: &palette_rows,
            current: &app.settings.palette,
            current_text: current_palette,
            hover: Some(palette_hover),
        },
    );
    let picked_mode = setting(
        registry,
        ui,
        body,
        Setting {
            label: "Mode",
            element: "chrome.side_panel.settings.mode",
            kind: "ComboBox · Mode",
            row_kind: "Mode row",
            current_text: Action::SetMode(current_mode).label().to_string(),
            rows: &mode_rows,
            current: &current_mode,
            hover: None,
        },
    );
    let picked_icon = setting(
        registry,
        ui,
        body,
        Setting {
            label: "Icon theme",
            element: "chrome.side_panel.settings.icon_theme",
            kind: "ComboBox · Icon theme",
            row_kind: "Icon theme row",
            current_text: current_icon.to_string(),
            rows: &icon_rows,
            current: &current_icon,
            // Why the system icon theme is unavailable, where its detection failed: the
            // `system` row's label leaves the reason out, `system (unavailable)`.
            hover: (app.detect_icon_theme)()
                .err()
                .map(|e| rows::icon_theme_unavailable(&e)),
        },
    );

    if let Some(choice) = picked_theme {
        app.settings.theme = choice;
        app.install(&ctx);
    }
    if let Some(palette) = picked_palette {
        app.choose_palette(palette, &ctx);
    }
    if let Some(mode) = picked_mode {
        app.set_mode(mode, &ctx);
    }
    if let Some(choice) = picked_icon {
        let before = app.settings.icon.clone();
        app.settings.pick_icon(Some(choice));
        app.settings.theme_installed(&app.atlas, theme);
        app.icons_chosen(&before);
    }
}

/// One theme setting, as `setting` draws it.
struct Setting<'a, T> {
    label: &'static str,
    /// The drop-down's element in `docs/showcase-elements.toml`; its label's is `<element>_label`.
    element: &'static str,
    kind: &'static str,
    row_kind: &'static str,
    rows: &'a [(T, String)],
    current: &'a T,
    current_text: String,
    /// The drop-down's hover text, where it has one.
    hover: Option<String>,
}

/// A theme setting: its label, then the companion crate's drop-down (egui's `ComboBox` as tall
/// as `combo_box.*` states it, docs/archive/todo_egui-widgets-spec.md §4.6) as wide as the panel in
/// `Role::ComboBox`, its popup through `popup_style` (§10.4), a `combo_box::row` per row: the
/// list's one current row with its line, as KDE's (kde-more.md K132).
/// Returns the row picked.
fn setting<T: Clone + PartialEq>(
    registry: &mut Registry,
    ui: &mut egui::Ui,
    body: demo::Applied,
    setting: Setting<'_, T>,
) -> Option<T> {
    let label = setting_label(registry, ui, body, setting.label);
    let element = setting.element;
    registry.tag(&format!("{element}_label"), &label);
    let label = label.id;
    let mut picked = None;
    let list_role = demo::combo_list_role(ui);
    let combo = demo::scoped_popup(
        registry,
        ui,
        (Role::ComboBox, list_role),
        RoleVariant::Normal,
        setting.kind,
        |ui, modifier, row, registry| {
            // The selected text truncated to the panel's width, as the rows are: a wider text
            // would widen the drop-down, and the resizable panel keeps its content's width
            // (`egui/src/containers/panel.rs:893-896`), so the content panel would leave the
            // window. An installed icon theme's name can run that wide.
            let mut combo = ComboBox::from_id_salt(setting.label)
                .width(ui.available_width())
                .truncate()
                .selected_text(demo::lined(
                    ui,
                    setting.current_text,
                    egui::TextStyle::Button,
                ));
            if let Some(modifier) = modifier {
                combo = combo.popup_style(modifier);
            }
            let combo = combo
                .show_ui(ui, |ui| {
                    // Truncated to the drop-down's width, the whole text on hover: a longer
                    // row, an installed icon theme's name, would widen the popup past the
                    // window.
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                    for (value, text) in setting.rows {
                        let selected = value == setting.current;
                        if row
                            .add(registry, ui, setting.row_kind, |ui| {
                                combo_box::row(ui, selected, text).on_hover_text(text)
                            })
                            .clicked()
                        {
                            picked = Some(value.clone());
                        }
                    }
                })
                .response
                .labelled_by(label);
            match setting.hover {
                Some(hover) => combo.on_hover_text(hover),
                None => combo,
            }
        },
    );
    registry.tag(element, &combo);
    picked
}

/// The inspector's two tabs, drawn as the page tabs are (`demo::tab_bar`), their rule from edge
/// to edge: the gpui showcase's inspector `TabBar` (`showcase-gpui/inspector.rs`). The
/// tab widget stands where the side panel lays it, in its content margin `margin` across, and its
/// tabs from there by `tab.bar(NONE).padding`: only the central page tabs start at the tab bar's
/// padding alone (ruling T-1, 2026-12-25).
fn inspector_tabs(app: &mut App, ui: &mut egui::Ui, margin: Option<f32>) {
    let look = demo::TabLook::of(app.atlas.shown(ui.ctx()));
    // The tab widget's own place is in the side panel's content margin, and its tabs stand from
    // there by `tab.bar(NONE).padding` (ruling T-1).
    let [top, right, bottom, left] = demo::tab_bar_padding(ui);
    let within = |side: Option<f32>| match (margin, side) {
        (None, None) => None,
        (margin, side) => Some(margin.unwrap_or_default() + side.unwrap_or_default()),
    };
    let padding = [top, within(right), bottom, within(left)];
    let picked = demo::tab_bar(
        &mut app.registry,
        ui,
        &look,
        demo::TabBar {
            kind: "TabBar · Inspector",
            tab_kind: "Tab · Inspector",
            tabs: &[
                (InspectorTab::Widget, "Widget"),
                (InspectorTab::Theme, "Theme"),
            ],
            current: app.inspector_tab,
            padding,
            scroll: false,
            full_width: true,
            element: "chrome.side_panel.inspector_tabs",
            tab_elements: &[
                "chrome.side_panel.inspector_tabs.widget",
                "chrome.side_panel.inspector_tabs.theme",
            ],
            alone: false,
            icons: None,
        },
        |_, _| {},
    );
    if let Some(tab) = picked {
        app.inspector_tab = tab;
    }
}

/// The inspector's content below the tabs: the Widget tab or the Theme tab (§10.4).
fn inspector_content(app: &mut App, ui: &mut egui::Ui) {
    match app.inspector_tab {
        InspectorTab::Widget => {
            let view = app.registry.shown().map(|shown| {
                match (
                    &app.elements,
                    &app.manifest,
                    app.json.get(&app.atlas, ui.ctx()),
                ) {
                    (Ok(elements), Ok(manifest), Ok(json)) => Ok(crate::info::InfoView::of(
                        shown,
                        elements,
                        manifest,
                        (json, app.preset_key()),
                        (&app.atlas, ui.ctx()),
                    )),
                    (Err(error), _, _) | (_, Err(error), _) | (_, _, Err(error)) => {
                        Err(error.clone())
                    }
                }
            });
            let r = app.atlas.shown(ui.ctx());
            crate::info::widget_tab(ui, r, view, &mut app.registry);
        }
        InspectorTab::Theme => crate::info::theme_tab(ui, &app.atlas, &app.semibold, &app.manifest),
    }
}

/// The page tabs, the gpui showcase's page `TabBar` (`showcase-gpui/chrome.rs:304-318`): the
/// underline tabs of `demo::tab_bar` in one `Role::Tab` scope (§10.4), padded by
/// `tab.bar(NONE).padding`, or by `layout.container_margin` across where the theme states neither
/// it nor a `tab.layout`, scrolling sideways where the content is too narrow for them, and at the
/// row's right end a Ghost menu button listing every page, the current one selected, as
/// gpui-component's tab-bar menu does (gpui-component 0.9.1 `src/tab/tab_bar.rs:699-732`,
/// `TabBar::render`'s Ghost `menu` button, the selected tab's item `checked`). Its caret is the
/// chosen icon theme's `NavDown` at `icons.sizes.small`, loaded in the flat button's icon colour
/// in the state of the button's previous response, `button.icon(NONE; variant=Flat).color` at
/// rest, `HOVER`'s under the pointer and `PRESSED`'s pressed, where the theme states it
/// ([`toggle_icon_colour`] closed), else in the `Ui`'s text colour; where the icon
/// theme has none, or the
/// theme states no such size, the button reads "Pages" (§10.4's icon rule). The tabs and the
/// button are of the installed 0.8.0 theme (`demo::TabLook::of`, `demo::flat_box`). Where
/// the theme lays its bar as GTK's notebook (adwaita, `TabLayout::GtkNotebook`), the row is the
/// notebook's, with no menu and, where the tabs overflow, a scroll button at each end whose
/// arrow is the chosen set's `ChevronStart` or `ChevronEnd` (`demo::tab_bar`, GN-77).
pub(crate) fn page_tabs(app: &mut App, ui: &mut egui::Ui) {
    let (set, icon_theme) = app.chosen_icons();
    // The row from the tab widget's own place, the content's edge, padded by
    // `tab.bar(NONE).padding` where the theme states it (kde-more.md K813, K814; ruling T-1).
    // Where it states no `tab.layout` (the windows, macos and material presets), a side it leaves
    // unstated is `layout.container_margin`, as in 0.8.2.
    let [top, right, bottom, left] = demo::tab_bar_padding(ui);
    let across = demo::value(ui, |r| match r.tab.layout {
        Some(_) => None,
        None => r.layout.container_margin,
    })
    .flatten();
    let padding = [top, right.or(across), bottom, left.or(across)];
    let App {
        registry,
        settings,
        pending,
        atlas,
        ..
    } = app;
    let r = atlas.shown(ui.ctx());
    let caret_size = demo::small_icon_size(ui);
    let menu_key = egui::Id::unique(("chrome state", "chrome.page_tabs.menu"));
    let was = demo::previous_state(ui, menu_key);
    let caret_colour = toggle_icon_colour(r, false, was);
    let tabs: Vec<(Page, &'static str)> = Page::ALL.map(|page| (page, page.label())).to_vec();
    let current = settings.page;
    let mut from_menu = None;
    let picked = demo::tab_bar(
        registry,
        ui,
        &demo::TabLook::of(r),
        demo::TabBar {
            kind: "TabBar · Pages",
            tab_kind: "Tab · Page",
            tabs: &tabs,
            current,
            padding,
            scroll: true,
            full_width: true,
            element: "chrome.page_tabs",
            tab_elements: &["chrome.page_tabs.basic", "chrome.page_tabs.buttons"],
            alone: false,
            icons: Some((set, icon_theme.as_deref())),
        },
        |ui, registry| {
            // a flat button in the push button's scope, padded by `button.body(NONE).padding`
            // as its homes are, not by the tab row's padding
            demo::in_scope(ui, Role::Button, RoleVariant::Normal, |ui, seam| {
                let caret = caret_size.and_then(|size| {
                    demo::loaded_in(ui, caret_colour, |ui| {
                        demo::role_image(ui, IconRole::NavDown, set, icon_theme.as_deref(), size)
                    })
                });
                let drawn = caret.is_some().then_some(caret_size).flatten();
                let button = match caret.zip(caret_size) {
                    Some((image, size)) => egui::Button::new(demo::in_icon_square(image, size)),
                    None => egui::Button::new("Pages"),
                }
                .frame_when_inactive(false);
                let (flat, response) = demo::flat_box(ui, |ui| {
                    let flat = demo::flat(ui);
                    let response = demo::menu_button(
                        registry,
                        ui,
                        seam,
                        "Menu button · Pages",
                        button,
                        (Role::Menu, RoleVariant::Normal),
                        |ui, item, registry| {
                            for page in Page::ALL {
                                // the page shown a checked item, as a menu marks the one it shows
                                let label = demo::lined(ui, page.label(), egui::TextStyle::Button);
                                let button = menu::Item::new(label).checked(page == current);
                                if item
                                    .add(registry, ui, "Menu item · Pages", |ui| ui.add(button))
                                    .clicked()
                                {
                                    from_menu = Some(page);
                                    ui.close();
                                }
                            }
                        },
                    );
                    (flat, response)
                });
                demo::remember_state(ui, menu_key, was, &response);
                registry.ghost_last();
                registry.flat_last(&flat);
                registry.tag("chrome.page_tabs.menu", &response);
                if let Some(size) = drawn {
                    place_icon(registry, ui, "chrome.page_tabs.menu", &response, size);
                }
                response
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Pages"));
            });
        },
    );
    if let Some(page) = picked.or(from_menu) {
        pending.push(Action::ShowPage(page));
    }
}

/// The rule under the page tabs, across the content, between the tab row and the page: where
/// the theme states the bar's stroke, the line the tab bar lays itself (`demo::tab_bar`), which
/// the rule only places; else a separator line in a row of its own,
/// `separator.thickness` tall in `separator.color` of the installed 0.8.0 theme; without one,
/// egui's own separator's line, the `noninteractive.bg_stroke` (egui-0.37.0
/// `src/theme/default_style.rs:207-215`).
fn page_rule(app: &mut App, ui: &mut egui::Ui) {
    let laid = ui
        .ctx()
        .data(|d| d.get_temp::<egui::Rect>(demo::page_line_id("chrome.page_tabs")));
    if let Some(rect) = laid {
        app.registry
            .place_on(ui.ctx(), ui.layer_id(), "chrome.page_tabs.rule", rect);
        return;
    }
    // none where the theme states the bar's stroke with no line under the tabs; where it states
    // no stroke, the separator's line, `separator.thickness` in `separator.color`, from edge to
    // edge, as the gpui showcase's
    let stroked = demo::value(ui, |r| {
        let stated = r.tab.bar(WidgetState::NONE).stated;
        stated.contains(native_theme::PartStated::STROKE)
    });
    let (width, colour) = if stroked == Some(true) {
        (0.0, egui::Color32::TRANSPARENT)
    } else {
        demo::value(ui, |r| {
            (
                r.separator.thickness,
                native_theme_egui::to_color32(r.separator.color),
            )
        })
        .unwrap_or_else(|| {
            let own = ui.visuals().widgets.noninteractive.bg_stroke;
            (own.width, own.color)
        })
    };
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), width),
        egui::Sense::hover(),
    );
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::ZERO, colour);
    app.registry
        .place_on(ui.ctx(), response.layer_id, "chrome.page_tabs.rule", rect);
}

/// The content: the central panel surface fed from `colors.window.background` and
/// `layout.window_margin` (`Surface::CentralPanel`); the page tabs flush at its
/// top, then a theme error in a card, padded by the surface's own inner margin but for its
/// bottom, and `add`, handed that margin to pad the page with inside the scroll area that holds
/// it, so the area, and its bar, span the panel, as the gpui and iced content panels' do.
pub(crate) fn central_panel(
    app: &mut App,
    ui: &mut egui::Ui,
    add: impl FnOnce(&mut App, &mut egui::Ui, egui::Margin),
) {
    let mut seams = PanelSeams::apply(ui, Surface::CentralPanel, None, None);
    let page_margin = seams.lift_margin();
    let out = egui::CentralPanel::default()
        .frame(seams.frame)
        .show(ui, |ui| {
            app.demo_state.content_width = ui.max_rect().width();
            // The tabs, the rule under them and the page follow one another with no room
            // between them; the page keeps the panel's spacing.
            let spacing = ui.spacing().item_spacing;
            ui.spacing_mut().item_spacing.y = 0.0;
            page_tabs(app, ui);
            page_rule(app, ui);
            let banner = egui::Margin {
                bottom: 0,
                ..page_margin
            };
            let errors = app.theme_errors();
            let note = app.watcher_note();
            if !errors.is_empty() || note.is_some() {
                egui::Frame::NONE.inner_margin(banner).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = spacing;
                    if !errors.is_empty() {
                        theme_error_banner(app, ui, errors.join("\n"));
                    }
                    if let Some(note) = note {
                        watcher_note_banner(app, ui, note);
                    }
                });
            }
            ui.spacing_mut().item_spacing = spacing;
            add(app, ui, page_margin);
        });
    seams.record(&mut app.registry, &out.response, "Central panel");
    app.registry.tag("chrome.content", &out.response);
    app.registry.untarget(&out.response);
}

/// What a [`message`] takes of the theme's `message` for its status kind, each where stated.
struct MessageLook {
    frame: egui::Frame,
    label: Option<egui::Color32>,
    icon: Option<Picture>,
    /// What lies on the icon.
    symbol: Option<Picture>,
    gap: Option<f32>,
    align: Option<TitleAlign>,
}

/// A picture of a message: its size, and its colour where the theme draws it in one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Picture {
    pub(crate) size: f32,
    pub(crate) colour: Option<egui::Color32>,
}

impl Picture {
    /// `None` where `icon` states no size.
    pub(crate) fn of(icon: &IconStyle) -> Option<Self> {
        let in_one = icon.stated.contains(IconStated::COLOR)
            && icon.stated.contains(IconStated::RENDERING_MODE)
            && icon.rendering_mode == IconRenderingMode::Monochrome;
        icon.stated.contains(IconStated::SIZE).then(|| Self {
            size: icon.size,
            colour: in_one.then(|| to_color32(icon.color)),
        })
    }
}

/// The picture a platform lays on a message's icon (`native_theme::icons::message_symbol_name`).
#[derive(Clone, Copy, Debug)]
struct Symbol(StatusKind);

impl IconProvider for Symbol {
    fn icon_name(&self, set: IconSet) -> Option<&str> {
        message_symbol_name(self.0, set)
    }

    fn icon_svg(&self, _set: IconSet) -> Option<std::borrow::Cow<'static, [u8]>> {
        None
    }
}

impl MessageLook {
    /// `None` where the theme states nothing of a message of `kind`.
    fn of(ui: &egui::Ui, kind: StatusKind) -> Option<Self> {
        use native_theme_egui::{
            fill_of, padding_of, radius_of, stroke_color_of, stroke_width_of, text_color_of,
        };
        demo::value(ui, |r| {
            let parts = r.message.parts(kind);
            let box_ = &parts.container;
            if box_.stated == PartStated::default() {
                return None;
            }
            let mut frame = egui::Frame::group(ui.style());
            if let Some(fill) = fill_of(box_, "message.container.fill").ok().flatten() {
                frame = frame.fill(fill);
            }
            if let (Some(width), Some(colour)) = (stroke_width_of(box_), stroke_color_of(box_)) {
                frame = frame.stroke(egui::Stroke::new(width, colour));
            }
            if let Some(radius) = radius_of(box_) {
                frame = frame.corner_radius(to_corner_radius(frame.corner_radius, radius));
            }
            let margin = to_margin(frame.inner_margin, padding_of(box_));
            Some(Self {
                frame: frame.inner_margin(margin),
                label: text_color_of(&parts.label),
                icon: Picture::of(&parts.icon),
                symbol: Picture::of(&parts.symbol),
                gap: r.message.icon_text_gap,
                align: r.message.label_align,
            })
        })
        .flatten()
    }
}

/// `text` across the content in the theme's `message` of `kind`: the icon of
/// `IconRole::for_message(kind)` from the chosen icon theme first, where it has one and the theme
/// states its size, in its own shape in the middle of that size's square, so the text starts
/// where it does beside a square icon, in the theme's colour where it draws the icon in one, and
/// on it the theme's `message.symbol` where the icon set has that picture. Its frame, its icon and its text are recorded as `frame`,
/// `image` and `words`.
fn message(
    app: &mut App,
    ui: &mut egui::Ui,
    (kind, look): (StatusKind, &MessageLook),
    [frame, image, words]: [&'static str; 3],
    text: String,
) {
    let (set, icon_theme) = app.chosen_icons();
    demo::contained(&mut app.registry, ui, frame, |ui, reg| {
        let shown = look.frame.show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let gap = ui.spacing().item_spacing.x;
                ui.spacing_mut().item_spacing.x = look.gap.unwrap_or(gap);
                let role = IconRole::for_message(kind);
                let theme = icon_theme.as_deref();
                let icon = look.icon.and_then(|Picture { size, colour }| {
                    let icon = match colour {
                        Some(colour) => demo::role_image_in(ui, (role, set), theme, size, colour),
                        None => demo::role_image(ui, role, set, theme, size),
                    };
                    icon.map(|icon| (icon, size))
                });
                // what lies on the icon, in its own size and colour, where the set has one
                let symbol = look.symbol.and_then(|Picture { size, colour }| {
                    let colour = colour.unwrap_or_else(|| ui.visuals().text_color());
                    let [r, g, b, alpha] = colour.to_srgba_unmultiplied();
                    let key = IconKey::name(message_symbol_name(kind, set)?, set)
                        .size(size)
                        .tint(egui::Color32::from_rgb(r, g, b));
                    let symbol = custom_icon_to_image(ui.ctx(), &Symbol(kind), &key)?;
                    Some((symbol.tint(egui::Color32::from_white_alpha(alpha)), size))
                });
                if let Some((icon, size)) = icon {
                    // in its own shape in the middle of its square (`Ui::add_sized` centres it),
                    // which egui's `Image` alone does not keep for an icon that is no square
                    demo::contained(reg, ui, image, |ui, _| {
                        let shown = ui.add_sized(egui::Vec2::splat(size), icon);
                        if let Some((symbol, size)) = symbol {
                            let (middle, size) = (shown.rect.center(), egui::Vec2::splat(size));
                            symbol.paint_at(ui, egui::Rect::from_center_size(middle, size));
                        }
                        shown
                    });
                }
                let text = egui::RichText::new(text);
                let text = match look.label {
                    Some(colour) => text.color(colour),
                    None => text,
                };
                // the share of the room beside the icon that stays before the text, and where the
                // lines of a text that fills the room stand
                let end = match ui.layout().main_dir() {
                    egui::Direction::RightToLeft => egui::Align::Min,
                    _ => egui::Align::Max,
                };
                let placed = match look.align {
                    Some(TitleAlign::Center) => Some((0.5, egui::Align::Center)),
                    Some(TitleAlign::End) => Some((1.0, end)),
                    _ => None,
                };
                if let Some((before, _)) = placed {
                    let room = ui.available_width();
                    let laid = egui::WidgetText::from(text.clone()).into_galley(
                        ui,
                        None,
                        room,
                        egui::TextStyle::Body,
                    );
                    let spare = (room - laid.size().x).max(0.0);
                    ui.add_space(before * spare);
                }
                demo::contained(reg, ui, words, |ui, _| {
                    let label = egui::Label::new(text);
                    ui.add(match placed {
                        Some((_, halign)) => label.halign(halign),
                        None => label,
                    })
                });
            });
        });
        shown.response
    });
    app.registry.note_last(
        "message",
        "read by the showcase with the connector's public readers, as neither egui nor this \
         crate's companion draws one: message.container's fill, line, corners and padding of the \
         message's status kind, message.label's colour, message.icon's size and, where the theme \
         draws it in one, its colour, message.symbol's on it where the icon set has one, \
         message.icon_text_gap and message.label_align",
    );
}

/// The theme errors, one per line, in an error message across the content, or in a card where the
/// theme states no message.
fn theme_error_banner(app: &mut App, ui: &mut egui::Ui, error: String) {
    if let Some(look) = MessageLook::of(ui, StatusKind::Error) {
        let names = ["theme error", "Image · theme error", "theme error text"];
        message(app, ui, (StatusKind::Error, &look), names, error);
        return;
    }
    // As the gpui showcase's error banner (`showcase-gpui/demo.rs:3124-3148`):
    // across the content, the chosen icon theme's error icon first, where it
    // has one — `IconRole::DialogError`, the role gpui's `CircleX` maps to
    // (`showcase-gpui/support.rs:515-526`, `role_for_gpui_icon`) — at
    // `icons.sizes.small`; where the theme states no such size, the text alone.
    let (set, icon_theme) = app.chosen_icons();
    let size = demo::small_icon_size(ui);
    demo::framed(
        &mut app.registry,
        ui,
        Surface::Card,
        None,
        "theme error",
        |ui, reg| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let icon = size.and_then(|size| {
                    demo::role_image(ui, IconRole::DialogError, set, icon_theme.as_deref(), size)
                        .map(|icon| (icon, size))
                });
                if let Some((icon, size)) = icon {
                    // in its own shape in the middle of its square, as `message`'s
                    demo::base(reg, ui, "Image · theme error", |ui| {
                        ui.add_sized(egui::Vec2::splat(size), icon)
                    });
                }
                demo::base(reg, ui, "theme error text", |ui| {
                    ui.colored_label(ui.visuals().error_fg_color, error)
                });
            });
        },
    );
}

/// The watcher's note, in an information message across the content under the errors, or, where
/// the theme states no message, in a card in the body text's colour: it reports no failed theme,
/// only that the OS's changes are not followed.
fn watcher_note_banner(app: &mut App, ui: &mut egui::Ui, note: String) {
    if let Some(look) = MessageLook::of(ui, StatusKind::Information) {
        let names = ["watcher note", "Image · watcher note", "watcher note text"];
        message(app, ui, (StatusKind::Information, &look), names, note);
        return;
    }
    demo::framed(
        &mut app.registry,
        ui,
        Surface::Card,
        None,
        "watcher note",
        |ui, reg| {
            ui.set_min_width(ui.available_width());
            demo::base(reg, ui, "watcher note text", |ui| ui.label(note));
        },
    );
}

/// What a palette row runs: an action, or a preset to install.
enum Pick {
    Action(Action),
    Theme(ThemeChoice),
}

/// A palette row: its label, what the query matches, what it runs.
type PaletteRow = (String, String, Pick);

/// The command palette's groups, as the gpui showcase's (`showcase-gpui/chrome.rs:453-500`):
/// the pages, the presets the Theme row offers by their display names, found by their keys too,
/// and the colour modes, System named by the scheme it follows now.
fn palette_groups(app: &App, ctx: &egui::Context) -> [(&'static str, Vec<PaletteRow>); 3] {
    let pages = Page::ALL
        .into_iter()
        .map(|page| {
            let label = page.label().to_string();
            (label.clone(), label, Pick::Action(Action::ShowPage(page)))
        })
        .collect();
    let presets = app
        .theme_rows()
        .into_iter()
        .map(|(choice, name)| {
            let key = match &choice {
                ThemeChoice::Default => "default".to_string(),
                ThemeChoice::Preset(key) => key.clone(),
            };
            (name.clone(), format!("{name} {key}"), Pick::Theme(choice))
        })
        .collect();
    // The scheme `System` follows: what the integration reports, else the atlas's own reading
    // of the OS (`ThemeAtlas::os_mode`, §10.3).
    let system = ctx
        .system_theme()
        .map(|theme| theme == egui::Theme::Dark)
        .or_else(|| {
            app.atlas
                .os_mode()
                .map(|mode| mode == native_theme::Scheme::Dark)
        });
    let modes = ModeChoice::ALL
        .into_iter()
        .map(|mode| {
            let label = match (mode, system) {
                (ModeChoice::System, Some(true)) => "System (Dark)".to_string(),
                (ModeChoice::System, Some(false)) => "System (Light)".to_string(),
                _ => Action::SetMode(mode).label().to_string(),
            };
            (label.clone(), label, Pick::Action(Action::SetMode(mode)))
        })
        .collect();
    [
        ("Pages", pages),
        ("Presets", presets),
        ("Colour mode", modes),
    ]
}

/// A row of the command palette, `label` on the selection where it is the `highlighted` one. A
/// row under a pointer at rest that the keys have left is drawn as any other, without egui's
/// hover fill and line, so one row looks marked, as in gpui's `Command`, whose rows have no
/// hovered look (gpui-component 1.2.0 `src/command/state.rs`).
fn palette_row(ui: &mut egui::Ui, highlighted: bool, label: &str) -> egui::Response {
    let kept = ui.visuals().widgets.hovered;
    if !highlighted {
        let text = ui.visuals().widgets.inactive.fg_stroke;
        let hovered = &mut ui.visuals_mut().widgets.hovered;
        hovered.weak_bg_fill = egui::Color32::TRANSPARENT;
        // the line's width stays, which the frame takes out of its margin
        hovered.bg_stroke.color = egui::Color32::TRANSPARENT;
        hovered.fg_stroke = text;
    }
    let response = ui.selectable_label(highlighted, label);
    ui.visuals_mut().widgets.hovered = kept;
    response
}

/// The command palette (§10.4), as the gpui showcase's (`showcase-gpui/demo.rs:2741-2778`): the
/// widgets crate's `Dialog`, called every pass, closed too, so that it leaves as the theme says,
/// its body in `Role::Dialog`, titled "Command Palette", a focused field, then rows in
/// `Role::List` grouped under small weak headers, which scroll under the field.
/// Its keys are those of gpui-component 0.9.1's `Command` (`src/command/state.rs:65-68`): Up and
/// Down move the highlighted row, Enter runs it, and Escape clears, then closes. They are the
/// palette's while its field has the focus or nothing has; a row or the close button that has it
/// keeps its own keys. They are matched as egui matches `Modifiers::NONE`, logically, extra
/// Shift and Alt ignored (`egui/src/input_state/mod.rs:682-691`), so Shift+Up and Shift+Down move
/// the highlight too, and select no text in the field, and Shift+Enter runs the highlighted row,
/// where gpui-component binds the bare keys. A pointer that moves over a row moves the highlight
/// to it too.
pub(crate) fn command_palette(app: &mut App, ui: &mut egui::Ui) {
    let open = app.palette.is_some();
    if let Some(palette) = &app.palette {
        app.palette_shown = Some(palette.clone());
    }
    // while it leaves it shows what it showed last
    let palette = app.palette_shown.clone().unwrap_or_default();
    let groups = app
        .palette_shown
        .is_some()
        .then(|| palette_groups(app, ui.ctx()));
    let mut query = palette.query.clone();
    let mut selected = palette.selected;
    let query_id = egui::Id::unique("command-palette").with("query");
    // where the pointer was in the palette's last pass
    let pointer_id = query_id.with("pointer");
    let mut chosen: Option<Action> = None;
    let mut chosen_theme: Option<ThemeChoice> = None;
    let closed = std::cell::Cell::new(false);
    let App {
        registry, settings, ..
    } = app;
    let shown = demo::surfaced(
        registry,
        ui,
        Surface::Dialog,
        false,
        None,
        "command palette dialog",
        |ui, chrome, registry| {
            let out = Dialog::new(egui::Id::unique("command-palette"))
                .title("Command Palette")
                .open(open)
                .on_close(|| closed.set(true))
                .scroll_body(false)
                .frame(chrome.frame)
                .show(
                    ui.ctx(),
                    |ui| {
                        let dialog = demo::styled(
                            registry,
                            ui,
                            Role::Dialog,
                            RoleVariant::Normal,
                            "command palette",
                        );
                        // Escape: clear the query first; only an empty query lets it close the
                        // dialog (§10.4). It is consumed before the field, so the cleared query is a
                        // changed one below, and the dialog sees it only when the query was already
                        // empty; a click beside the dialog closes it whatever the query holds.
                        if open
                            && !query.is_empty()
                            && ui.input_mut(|i| {
                                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                            })
                        {
                            query.clear();
                            // egui takes the focus from any widget on Escape
                            ui.memory_mut(|m| m.request_focus(query_id));
                        }
                        // Up, Down and Enter, consumed before the field reads them: a single-line
                        // `TextEdit` moves its cursor on Up and Down and gives up the focus on Enter.
                        let palette_keys =
                            open && ui.memory(|m| m.focused().is_none_or(|id| id == query_id));
                        let (down, up, enter) = if palette_keys {
                            ui.input_mut(|i| {
                                (
                                    i.count_and_consume_key(
                                        egui::Modifiers::NONE,
                                        egui::Key::ArrowDown,
                                    ),
                                    i.count_and_consume_key(
                                        egui::Modifiers::NONE,
                                        egui::Key::ArrowUp,
                                    ),
                                    i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
                                )
                            })
                        } else {
                            (0, 0, false)
                        };
                        // as wide as the dialog, whose width the rows give where it is as wide as
                        // its content
                        let width = if ui.is_sizing_pass() {
                            0.0
                        } else {
                            ui.available_width()
                        };
                        // the widgets crate's line field, all its text selected where Tab brings
                        // the focus in as the theme states (kde-more.md K957)
                        dialog.add(registry, ui, "palette query", |ui| {
                            let field = ui.add(
                                LineField::new(&mut query)
                                    .id(query_id)
                                    .hint_text("A page, a preset or a colour mode…")
                                    .width(width),
                            );
                            // the field takes the focus as the palette opens, gpui-component's
                            // `Command` focusing its input, under every dialog rule
                            let given = query_id.with("given");
                            if open && !ui.data(|d| d.get_temp::<bool>(given).unwrap_or(false)) {
                                if field.has_focus() {
                                    ui.data_mut(|d| d.insert_temp(given, true));
                                } else {
                                    field.request_focus();
                                }
                            }
                            field
                        });
                        registry.note_last(
                            "padding",
                            "the widgets crate's LineField, in the input scope: \
                         input.field(NONE).padding, each side as stated \
                         (native_theme_egui::input_frame); egui's own field where the theme \
                         states no field",
                        );
                        let needle = query.to_lowercase();
                        let groups: Vec<_> = groups
                            .into_iter()
                            .flatten()
                            .map(|(header, rows)| {
                                let rows: Vec<_> = rows
                                    .into_iter()
                                    .filter(|(_, matched, _)| {
                                        matched.to_lowercase().contains(&needle)
                                    })
                                    .collect();
                                (header, rows)
                            })
                            .filter(|(_, rows)| !rows.is_empty())
                            .collect();
                        let query_changed = query != palette.query;
                        let count = groups.iter().map(|(_, rows)| rows.len()).sum();
                        if let Some(highlight) =
                            palette_highlight(selected, query_changed, down, up, count)
                        {
                            selected = highlight;
                        } else if query_changed {
                            selected = 0;
                        }
                        // The highlighted row is scrolled into view wherever it moved, as gpui's
                        // `pending_scroll` is set by `select_by` and `reset_selection`.
                        let reveal = query_changed || down > 0 || up > 0;
                        // The row the pointer moved to in this pass takes the highlight, without
                        // scrolling, as gpui's `Command` selects a hovered row (gpui-component
                        // 1.2.0 `src/command/state.rs`, `select`). A pointer at rest leaves it to
                        // the keys, and where the palette opens under one, at the first row.
                        let pointer = ui.input(|i| i.pointer.latest_pos());
                        let before = ui.data_mut(|d| {
                            let before = d.get_temp::<Option<egui::Pos2>>(pointer_id);
                            d.insert_temp(pointer_id, pointer);
                            before
                        });
                        let moved = open && before.is_some_and(|before| before != pointer);
                        let mut pointed = None;
                        let mut index = 0usize;
                        demo::scoped_container(
                            registry,
                            ui,
                            Role::List,
                            RoleVariant::Normal,
                            "palette rows",
                            |ui, row, registry| {
                                // The rows scroll within the dialog's height and span its width, as
                                // gpui's `Command` list's do; the focus stays in the field.
                                let area = egui::ScrollArea::vertical()
                                    .auto_shrink([ui.is_sizing_pass(), true]);
                                ui.native_scroll(area, false, |ui| {
                                    ui.with_layout(
                                        egui::Layout::top_down_justified(egui::Align::Min),
                                        |ui| {
                                            for (header, rows) in groups {
                                                // A command group's header, small and muted.
                                                row.add(registry, ui, "palette group", |ui| {
                                                    ui.label(
                                                        egui::RichText::new(header).small().weak(),
                                                    )
                                                });
                                                for (label, _, pick) in rows {
                                                    let row_index = index;
                                                    let highlighted = row_index == selected;
                                                    index = index.saturating_add(1);
                                                    let r = row.add(
                                                        registry,
                                                        ui,
                                                        "palette row",
                                                        |ui| palette_row(ui, highlighted, &label),
                                                    );
                                                    if moved && !reveal && r.hovered() {
                                                        pointed = Some(row_index);
                                                    }
                                                    if highlighted && reveal {
                                                        r.scroll_to_me(None);
                                                    }
                                                    if r.clicked() || (highlighted && enter) {
                                                        match pick {
                                                            Pick::Action(action) => {
                                                                chosen = Some(action)
                                                            }
                                                            Pick::Theme(choice) => {
                                                                chosen_theme = Some(choice);
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        },
                                    )
                                    .response
                                })
                                .inner
                            },
                        );
                        if let Some(row) = pointed.filter(|row| *row != selected) {
                            selected = row;
                            ui.ctx().request_repaint();
                        }
                    },
                    |_| {},
                )?;
            Some(out.response)
        },
    );
    if !open {
        if shown.is_none() {
            app.palette_shown = None;
        }
        ui.data_mut(|d| {
            d.remove::<bool>(query_id.with("given"));
            d.remove::<Option<egui::Pos2>>(pointer_id);
        });
        return;
    }
    let state = PaletteState { query, selected };
    let close = chosen.is_some() || chosen_theme.is_some() || closed.get();
    app.palette = (!close).then(|| state.clone());
    app.palette_shown = Some(state);
    if let Some(choice) = chosen_theme {
        settings.theme = choice;
        let ctx = ui.ctx().clone();
        app.install(&ctx);
    }
    if let Some(action) = chosen {
        app.pending.push(action);
    }
}

/// The text-scaling field's range and step: the gpui showcase's Preferences number field
/// (`connectors/native-theme-gpui/examples/showcase-gpui/demo.rs:2963-2970`), whose range is
/// Windows' `UISettings.TextScaleFactor` (platform-facts §1.2.7) and whose step divides it
/// evenly. The model states none; they are not style values.
const TEXT_SCALE_MIN: f32 = 1.0;
pub(crate) const TEXT_SCALE_MAX: f32 = 2.25;
const TEXT_SCALE_STEP: f32 = 0.25;

/// A Preferences row, as a gpui `SettingItem` lays one out: `control` flush right, the title and
/// its weak description on the left, wrapping in the room left of it. Returns the control's
/// response.
fn preference_row(
    registry: &mut Registry,
    ui: &mut egui::Ui,
    body: demo::Applied,
    (title, description): (&str, &str),
    control: impl FnOnce(&mut egui::Ui, &mut Registry) -> egui::Response,
) -> egui::Response {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let response = control(ui, registry);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                body.add(registry, ui, "Label · preference", |ui| ui.label(title));
                body.add(registry, ui, "Label · preference description", |ui| {
                    ui.label(egui::RichText::new(description).small().weak())
                });
            });
            response
        })
        .inner
    })
    .inner
}

/// Preferences: a `Window` in the window surfaces, its body `Role::Window`, its
/// title in the title-bar font and colour (§4.7, §14 item 2b); a change
/// resolves the 0.8.0 theme again in the context the preferences give, and builds the 0.7.2
/// atlas with `Builder::accessibility`, through `App::install` (§4.3).
pub(crate) fn preferences(app: &mut App, ui: &mut egui::Ui) {
    if !app.preferences_open {
        return;
    }
    let ctx = ui.ctx().clone();
    // The title in an active window's title font and colour of the installed 0.8.0 theme
    // (`window.title(normal)`), each egui's own window title's where the theme states none.
    let r = app.atlas.resolved(ctx.theme());
    let mut title = egui::RichText::new("Preferences");
    if let Ok(font) = app.atlas.window_title_bar_font(ctx.theme()) {
        title = title.font(font);
    }
    if let Some(colour) = r.and_then(|r| native_theme_egui::window_title_bar_text_color(r).ok()) {
        title = title.color(colour);
    }
    let title = match r {
        Some(r) => native_theme_egui::window_title(r, title),
        None => egui::Atoms::new(title),
    };
    // `dialog.panel.max_size[0]`, where the theme states it.
    let dialog_width = r.and_then(|r| r.dialog.panel.max_size[0]);
    // The user's request: the preferences the install asked for are the effective ones, which
    // carry the OS's Reduce motion request, so with no request of the user's the switch starts
    // off. Not the installed theme's context, which holds back a contrast level the theme does
    // not define (`OldAtlas::contrast_held`).
    let mut prefs = app.settings.prefs.clone().unwrap_or_else(|| {
        let mut prefs = app.atlas.asked().clone();
        prefs.reduce_motion = false;
        prefs
    });
    let high_contrast = high_contrast_text(app.atlas.contrast_held(ctx.theme()));
    let before = prefs.clone();
    // Whether the text-scaling field is still being dragged, or was just let go of.
    let mut scale_dragged = false;
    let mut scale_settled = false;
    let mut open = app.preferences_open;
    demo::surfaced(
        &mut app.registry,
        ui,
        Surface::Window,
        true,
        None,
        "preferences window",
        |_, chrome, registry| {
            // As wide as the theme lets a dialog be: the gpui showcase's sheet is its own 600px
            // (`PREFERENCES_WIDTH`), which the model states nothing of; egui's own default width
            // where the theme states no dialog width.
            let mut window = egui::Window::new(title)
                .id(egui::Id::unique("preferences"))
                .open(&mut open)
                .frame(chrome.frame);
            if let Some(width) = dialog_width {
                window = window.default_width(width);
            }
            if let Some(title_frame) = chrome.title_frame {
                window = window.title_frame(title_frame);
            }
            window
                .show(&ctx, |ui| {
                    let body = demo::styled(
                        registry,
                        ui,
                        Role::Window,
                        RoleVariant::Normal,
                        "preferences",
                    );
                    // The gpui showcase's Settings page (`showcase-gpui/demo.rs:3040-3122`): its
                    // title and description, then a row per preference — its title and a weak
                    // description on the left, its control on the right.
                    body.add(registry, ui, "heading", |ui| {
                        let heading = demo::heading_text(ui, "Accessibility");
                        ui.label(heading)
                    });
                    body.add(registry, ui, "Label · description", |ui| {
                        ui.label(
                            egui::RichText::new(
                                "Resolved into the 0.8.0 theme's context, installed with ThemeAtlas::builder",
                            )
                            .small()
                            .weak(),
                        )
                    });
                    let scale = preference_row(
                        registry,
                        ui,
                        body,
                        (
                            "Text scale",
                            "text_scaling_factor: every text size the atlas writes is multiplied by it",
                        ),
                        |ui, registry| {
                            demo::scoped(
                                registry,
                                ui,
                                Role::Input,
                                RoleVariant::Normal,
                                "text scaling factor",
                                |ui| {
                                    ui.add(
                                        egui::DragValue::new(&mut prefs.text_scaling_factor)
                                            .range(TEXT_SCALE_MIN..=TEXT_SCALE_MAX)
                                            // The OS's own factor is shown as it is until the user edits it.
                                            .clamp_existing_to_range(false)
                                            .speed(TEXT_SCALE_STEP),
                                    )
                                },
                            )
                        },
                    );
                    if scale.changed() {
                        // The field's steps: a drag moves the value continuously (`speed` is per point).
                        let steps = (prefs.text_scaling_factor / TEXT_SCALE_STEP).round();
                        prefs.text_scaling_factor =
                            (steps * TEXT_SCALE_STEP).clamp(TEXT_SCALE_MIN, TEXT_SCALE_MAX);
                    }
                    scale_dragged = scale.dragged();
                    scale_settled = scale.drag_stopped() || scale.lost_focus();
                    // Switches, as gpui's Settings rows have: the companion crate's
                    // (docs/archive/todo_egui-widgets-spec.md §4.1), `switch.*`'s track and thumb.
                    for (kind, title, description, flag) in [
                                (
                                    "switch · reduce motion",
                                    "Reduce motion",
                                    "reduce_motion: every style's animation time is zero and its scroll animation is off; off is no request: an OS request still stops the animations",
                                    &mut prefs.reduce_motion,
                                ),
                                (
                                    "switch · high contrast",
                                    "High contrast",
                                    high_contrast.as_str(),
                                    &mut prefs.high_contrast,
                                ),
                                (
                                    "switch · reduce transparency",
                                    "Reduce transparency",
                                    "reduce_transparency: the context the 0.8.0 theme is resolved in carries it; macOS' translucent panels appear only in an application that blurs what is behind its window, which this showcase does not",
                                    &mut prefs.reduce_transparency,
                                ),
                            ] {
                                let mut on = *flag;
                                let r = preference_row(registry, ui, body, (title, description), |ui, registry| {
                                    demo::widget(
                                        registry,
                                        ui,
                                        Role::Switch,
                                        RoleVariant::Normal,
                                        kind,
                                        |ui| {
                                            let r = ui.add(Switch::new(&mut on));
                                            // Named by the row's title, which it sits right of.
                                            ui.ctx().accesskit_node_builder(r.id, |node| {
                                                node.set_label(title);
                                            });
                                            r
                                        },
                                    )
                                });
                                if r.changed() {
                                    *flag = on;
                                }
                            }
                })
                .map(|out| out.response)
        },
    );
    app.preferences_open = open;
    let changed = prefs != before;
    if changed {
        app.settings.prefs = Some(prefs);
    }
    // A rebuild per pass of a drag would re-read the OS for `default` and rebuild the font
    // atlas on every frame: the drag installs once, when it ends. The request is compared
    // with the atlas's effective preferences: where the two are equal, an install would build
    // the same atlas. An OR of the atlas's `reduce_motion` into the request would hide the
    // user's switch-off of their own request, whose atlas holds the user's `true`.
    let differs = app
        .settings
        .prefs
        .as_ref()
        .is_some_and(|p| p != app.atlas.asked());
    if differs && !scale_dragged && (changed || scale_settled) {
        app.install(&ctx);
    }
}

/// What the Preferences dialog's High contrast row says: the switch shows the preference asked
/// for, and the 0.8.0 theme, which the installed styles are built from, is resolved at High
/// contrast where it defines that level; where it is resolved at a lower one, why
/// ([`crate::app::ContrastHeld::sentence`]), as the iced showcase's `high_contrast_text`.
fn high_contrast_text(held: Option<&crate::app::ContrastHeld>) -> String {
    let asked = "high_contrast: the 0.8.0 theme, which the installed styles are built from, is \
                 resolved at High contrast where its preset or the desktop defines that level";
    match held {
        Some(held) => format!("{asked}; {}", held.sentence()),
        None => asked.to_string(),
    }
}

/// The connector README's Compatibility table at this version's tag, as the gpui showcase links
/// its own (`showcase-gpui/chrome.rs:405-410`, `COMPATIBILITY_URL`).
const COMPATIBILITY_URL: &str = concat!(
    env!("CARGO_PKG_REPOSITORY"),
    "/blob/v",
    env!("CARGO_PKG_VERSION"),
    "/connectors/native-theme-egui/README.md#compatibility"
);

/// About: the widgets crate's `Dialog`, called every pass, closed too, so that it leaves as the
/// theme says, with the crate's name and version and a button that copies them, a `Hyperlink` to
/// the README's Compatibility section, and Close, its default button.
pub(crate) fn about(app: &mut App, ui: &mut egui::Ui) {
    let version = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));
    let close = std::cell::Cell::new(false);
    let App {
        registry,
        about_open,
        ..
    } = app;
    demo::surfaced(
        registry,
        ui,
        Surface::Dialog,
        false,
        None,
        "about",
        |ui, chrome, registry| {
            // the body and the footer both record what they add
            let registry = std::cell::RefCell::new(registry);
            let button = |ui: &mut egui::Ui, label: &str, kind| {
                demo::widget(
                    &mut registry.borrow_mut(),
                    ui,
                    Role::Button,
                    RoleVariant::Normal,
                    "about button",
                    |ui| ui.add(ThemedButton::new(label).kind(kind)),
                )
            };
            let out = Dialog::new(egui::Id::unique("about"))
                .title("About")
                .open(*about_open)
                .on_close(|| close.set(true))
                .frame(chrome.frame)
                .show(
                    ui.ctx(),
                    // The gpui showcase's About (`showcase-gpui/demo.rs:2783-2856`): its title,
                    // the name and version, then the description in `dialog.body` — the dialog
                    // role's `Body` slot and text colour (§5) — ending in the link to the
                    // Compatibility table at this version's tag.
                    |ui| {
                        let body = demo::styled(
                            &mut registry.borrow_mut(),
                            ui,
                            Role::Dialog,
                            RoleVariant::Normal,
                            "about body",
                        );
                        ui.horizontal(|ui| {
                            body.add(&mut registry.borrow_mut(), ui, "about version", |ui| {
                                ui.label(version)
                            });
                            if button(ui, "Copy version", ButtonKind::Push).clicked() {
                                ui.ctx().copy_text(version.to_string());
                            }
                        });
                        // The link on a line of its own: a widget in a role scope of its own sits
                        // in a child `Ui` a wrapping row cannot carry on to its next line
                        // (`demo::Applied`).
                        let registry = &mut registry.borrow_mut();
                        body.add(registry, ui, "Label · about description", |ui| {
                            ui.label(
                                "The egui and egui_extras versions it requires, and those it was \
                                 verified against, are in",
                            )
                        });
                        demo::scoped(
                            registry,
                            ui,
                            Role::Link,
                            RoleVariant::Normal,
                            "compatibility link",
                            |ui| {
                                ui.hyperlink_to(
                                    concat!(
                                        "the README's Compatibility table at v",
                                        env!("CARGO_PKG_VERSION")
                                    ),
                                    COMPATIBILITY_URL,
                                )
                            },
                        );
                    },
                    |ui| {
                        // at the end of the dialog's width, which a sizing pass finds out
                        let layout = if ui.is_sizing_pass() {
                            egui::Layout::left_to_right(egui::Align::TOP)
                        } else {
                            egui::Layout::right_to_left(egui::Align::TOP)
                        };
                        ui.with_layout(layout, |ui| {
                            if button(ui, "Close", ButtonKind::Default).clicked() {
                                close.set(true);
                            }
                        });
                    },
                )?;
            Some(out.response)
        },
    );
    if close.get() {
        *about_open = false;
    }
}

#[cfg(any(target_os = "macos", test))]
pub(crate) mod system_menu {
    //! The showcase's menus in the macOS system menu bar (spec §10.4), as the gpui and iced
    //! showcases put theirs there: Apple's HIG list (*The menu bar*), under the titles the shared
    //! crate gives the three showcases (`menu::macos_menu_titles`):
    //!
    //! - the app menu, under [`APP_NAME`]: About, then Settings… ⌘, (the Preferences dialog, the
    //!   in-window Theme menu's Preferences…), Services, Hide ⌘H, Hide Others ⌥⌘H, Show All, and
    //!   Quit ⌘Q, with the HIG's separators;
    //! - File: Close ⌘W;
    //! - View: the in-window View menu's rows (`Action::MENUS`);
    //! - Theme: the in-window Theme menu's rows, less Preferences…;
    //! - Window: Minimize ⌘M, Zoom and Bring All to Front.
    //!
    //! About and Settings… are the showcase's own rows, which run the in-window rows' actions, so
    //! About opens the showcase's one About dialog; the rest of the app, File and Window menus
    //! are muda's predefined items, which AppKit runs itself, with the keys muda gives them
    //! (muda 0.20.0 `src/items/predefined.rs:617-670`). There is no Help menu: the HIG
    //! describes it as access to help documentation, which the showcase has none of.
    //!
    //! There is no Edit menu either: egui-winit 0.36.2 turns ⌘X, ⌘C and ⌘V into `Event::Cut`,
    //! `Event::Copy` and `Event::Paste` itself (`src/lib.rs:1019-1035`, `is_cut_command`,
    //! `is_copy_command` and `is_paste_command` at `:1418-1434`), so egui's text fields take the
    //! editing keys without one.
    //!
    //! The list ([`menus`]) is built on every host, so the tests read it; the menu bar itself
    //! ([`build`]) is built on macOS outside `cfg(test)`.

    use native_theme_showcase_support::menu::macos_menu_titles;

    use super::Action;

    /// The application's name, as the app menu takes it: its title, and the name its About,
    /// Hide and Quit rows give.
    pub(crate) const APP_NAME: &str = env!("CARGO_BIN_NAME");

    /// A row of a system menu.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub(crate) enum Row {
        /// One of the showcase's own: its label and the action it runs, with that action's
        /// shortcut as its key.
        Own {
            label: String,
            action: Action,
        },
        /// A muda predefined item, which AppKit runs.
        System(SystemItem),
        Separator,
    }

    /// The muda predefined items the menus hold.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum SystemItem {
        Services,
        Hide,
        HideOthers,
        ShowAll,
        Quit,
        Close,
        Minimize,
        Zoom,
        BringAllToFront,
    }

    impl SystemItem {
        /// The text the item is given where muda's own is not the three showcases' wording: on
        /// macOS muda 0.20.0 names Hide and Quit after the running application's
        /// `localizedName` (`src/items/predefined.rs:464-481`,
        /// `src/platform_impl/macos/util.rs:9-13`), which need not be [`APP_NAME`], and Close
        /// "Close Window" (`predefined.rs:441`). `None` keeps muda's.
        pub(crate) fn wording(self) -> Option<String> {
            match self {
                SystemItem::Hide => Some(format!("Hide {APP_NAME}")),
                SystemItem::Quit => Some(format!("Quit {APP_NAME}")),
                SystemItem::Close => Some("Close".to_string()),
                SystemItem::Services
                | SystemItem::HideOthers
                | SystemItem::ShowAll
                | SystemItem::Minimize
                | SystemItem::Zoom
                | SystemItem::BringAllToFront => None,
            }
        }
    }

    /// The rows of the in-window menu titled `title` (`Action::MENUS`), each under its action's
    /// label.
    fn in_window(title: &str) -> Vec<Row> {
        Action::MENUS
            .iter()
            .filter(|(menu, _)| *menu == title)
            .flat_map(|(_, items)| items.iter())
            .map(|item| match item {
                Some(action) => Row::Own {
                    label: action.label().to_string(),
                    action: *action,
                },
                None => Row::Separator,
            })
            .collect()
    }

    /// The five menus, in the menu bar's order, each under its title.
    pub(crate) fn menus() -> [(String, Vec<Row>); 5] {
        let [app, file, view, theme, window] = macos_menu_titles(APP_NAME);
        let own = |label: String, action| Row::Own { label, action };
        let pages = in_window(&view);
        let mut theme_rows = in_window(&theme);
        theme_rows.retain(
            |row| !matches!(row, Row::Own { action, .. } if *action == Action::OpenPreferences),
        );
        while theme_rows.last() == Some(&Row::Separator) {
            theme_rows.pop();
        }
        [
            (
                app,
                vec![
                    own(format!("About {APP_NAME}"), Action::OpenAbout),
                    Row::Separator,
                    own("Settings…".to_string(), Action::OpenPreferences),
                    Row::Separator,
                    Row::System(SystemItem::Services),
                    Row::Separator,
                    Row::System(SystemItem::Hide),
                    Row::System(SystemItem::HideOthers),
                    Row::System(SystemItem::ShowAll),
                    Row::Separator,
                    Row::System(SystemItem::Quit),
                ],
            ),
            (file, vec![Row::System(SystemItem::Close)]),
            (view, pages),
            (theme, theme_rows),
            (
                window,
                vec![
                    Row::System(SystemItem::Minimize),
                    Row::System(SystemItem::Zoom),
                    Row::Separator,
                    Row::System(SystemItem::BringAllToFront),
                ],
            ),
        ]
    }

    /// The installed menu bar: AppKit keeps it while the muda `Menu` lives.
    #[cfg(not(test))]
    pub(crate) struct SystemMenu {
        _menu: muda::Menu,
    }

    /// `action`'s shortcut as muda's accelerator: egui's `Modifiers::COMMAND` is Cmd on macOS,
    /// muda's `Modifiers::META`; a key this match does not map gets no accelerator.
    #[cfg(not(test))]
    fn accelerator(action: Action) -> Option<muda::accelerator::Accelerator> {
        use muda::accelerator::{Accelerator, Code, Modifiers};

        let code = match action.shortcut()?.logical_key {
            egui::Key::B => Code::KeyB,
            egui::Key::K => Code::KeyK,
            egui::Key::Comma => Code::Comma,
            _ => return None,
        };
        Some(Accelerator::new(Modifiers::META, code))
    }

    /// Build [`menus`] in muda, install them as the application's main menu, the last of them
    /// as its Window menu, to which AppKit adds its window-switching items (muda 0.20.0
    /// `src/items/submenu.rs:334-349`, set once the menu is installed), and route every click
    /// on an own row to `tx` with a repaint, so `logic` runs the action on the next pass.
    #[cfg(not(test))]
    pub(crate) fn build(
        ctx: &egui::Context,
        tx: std::sync::mpsc::Sender<Action>,
    ) -> muda::Result<SystemMenu> {
        use muda::{IsMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};

        let predefined = |item: SystemItem| {
            let text = item.wording();
            let text = text.as_deref();
            match item {
                SystemItem::Services => PredefinedMenuItem::services(text),
                SystemItem::Hide => PredefinedMenuItem::hide(text),
                SystemItem::HideOthers => PredefinedMenuItem::hide_others(text),
                SystemItem::ShowAll => PredefinedMenuItem::show_all(text),
                SystemItem::Quit => PredefinedMenuItem::quit(text),
                SystemItem::Close => PredefinedMenuItem::close_window(text),
                SystemItem::Minimize => PredefinedMenuItem::minimize(text),
                SystemItem::Zoom => PredefinedMenuItem::zoom(text),
                SystemItem::BringAllToFront => PredefinedMenuItem::bring_all_to_front(text),
            }
        };
        let menu = Menu::new();
        let mut actions = Vec::new();
        let mut window = None;
        for (title, rows) in menus() {
            let owned: Vec<Box<dyn IsMenuItem>> = rows
                .into_iter()
                .map(|row| -> Box<dyn IsMenuItem> {
                    match row {
                        Row::Own { label, action } => {
                            let id = MenuId::new(actions.len().to_string());
                            actions.push(action);
                            Box::new(MenuItem::with_id(id, label, true, accelerator(action)))
                        }
                        Row::System(item) => Box::new(predefined(item)),
                        Row::Separator => Box::new(PredefinedMenuItem::separator()),
                    }
                })
                .collect();
            let refs: Vec<&dyn IsMenuItem> = owned.iter().map(|b| b.as_ref()).collect();
            let submenu = Submenu::with_items(title, true, &refs)?;
            menu.append(&submenu)?;
            window = Some(submenu);
        }
        menu.init_for_nsapp();
        if let Some(window) = window {
            window.set_as_windows_menu_for_nsapp();
        }
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
            if let Some(action) = event
                .id()
                .0
                .parse::<usize>()
                .ok()
                .and_then(|i| actions.get(i).copied())
            {
                let _ = tx.send(action);
                ctx.request_repaint();
            }
        })));
        Ok(SystemMenu { _menu: menu })
    }
}
