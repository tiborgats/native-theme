//! The window's chrome: title bar or menu-bar row, menus, toolbar, side panel, page tabs, status bar and overlays.

use gpui::{
    Action, AnyElement, App, Context, Corners, Decorations, InteractiveElement as _, IntoElement,
    Menu, MenuItem, ParentElement as _, Pixels, SharedString, Styled as _, StyledText, Window, px,
};
use gpui_component::{ActiveTheme as _, ElementExt as _, IconName, WindowExt as _};
use native_theme_showcase_support::status;

use crate::Page;
use crate::app::{
    AppColorMode, CloseWindow, Hide, HideOthers, Minimize, OpenAbout, OpenCommandPalette,
    OpenPreferences, Quit, ReloadTheme, SetColorMode, SetPreset, ShowAll, ShowPage, Showcase,
    ToggleSidePanel, Zoom,
};
use crate::demo::{SeparatorKind, TabBarKind};
use crate::support::{metric, preset_items};
use crate::{
    CHROME_LABEL_ICON_THEME, CHROME_LABEL_MODE, CHROME_LABEL_PALETTE, CHROME_LABEL_THEME,
    CHROME_MENU_BAR, CHROME_PAGE_TABS, CHROME_SIDE_PANEL, CHROME_SIDE_PANEL_SEPARATOR,
    CHROME_SIDE_PANEL_TOGGLE, CHROME_STATUS_BAR, CHROME_TITLE_BAR, CHROME_TOOLBAR,
    CHROME_TOOLBAR_PALETTE, CHROME_TOOLBAR_PREFERENCES, CHROME_TOOLBAR_RELOAD, PROBE_COLOR_MODE,
    PROBE_COMBOBOX, PROBE_ICON_THEME, PROBE_PALETTE, WINDOW_TITLE, demo, demo::PaletteEntry,
};

/// The showcase's application menus (showcase-app spec §2.2), built fresh for each
/// consumer: gpui's `Menu` is handed over by value, and the platform bar and
/// the showcase's own menus (`demo::app_menus`) each take their own copy.
pub(crate) fn menus() -> Vec<Menu> {
    vec![
        Menu::new("File").items([MenuItem::action("Quit", Quit)]),
        Menu::new("View").items(
            Page::ALL
                .map(|page| MenuItem::action(page.label(), ShowPage(page.index())))
                .into_iter()
                .chain([
                    MenuItem::separator(),
                    MenuItem::action("Toggle Side Panel", ToggleSidePanel),
                    MenuItem::action("Command Palette", OpenCommandPalette),
                ]),
        ),
        Menu::new("Theme").items(
            [
                MenuItem::action("Reload System Theme", ReloadTheme),
                MenuItem::separator(),
            ]
            .into_iter()
            .chain(
                AppColorMode::ALL
                    .map(|mode| MenuItem::action(mode.short_label(), SetColorMode(mode))),
            )
            .chain([
                MenuItem::separator(),
                MenuItem::action("Preferences…", OpenPreferences),
            ]),
        ),
        Menu::new("Help").items([MenuItem::action("About", OpenAbout)]),
    ]
}

/// The labels of [`menus`] as they are written with mnemonics, by hand, as a
/// KDE application writes its own: the titles' letters apart, and within
/// each menu one letter a row of its own, so that a row's letter runs it
/// rather than taking turns with another (K580, K606).
#[cfg(feature = "widgets")]
const MARKS: [(&str, &str); 24] = [
    ("File", "&File"),
    ("View", "&View"),
    ("Theme", "&Theme"),
    ("Help", "&Help"),
    ("Quit", "&Quit"),
    ("Basic", "&Basic"),
    ("Buttons", "B&uttons"),
    ("Inputs", "&Inputs"),
    ("Data", "&Data"),
    ("Feedback", "&Feedback"),
    ("Typography", "T&ypography"),
    ("Layout", "&Layout"),
    ("Overlays", "&Overlays"),
    ("Charts", "C&harts"),
    ("Icons", "I&cons"),
    ("Theme Map", "&Theme Map"),
    ("Toggle Side Panel", "Toggle &Side Panel"),
    ("Command Palette", "Command &Palette"),
    ("Reload System Theme", "&Reload System Theme"),
    ("System", "&System"),
    ("Light", "&Light"),
    ("Dark", "&Dark"),
    ("Preferences…", "&Preferences…"),
    ("About", "&About"),
];

/// `menus` with their titles and rows written with mnemonics, as [`MARKS`]
/// writes them, for a bar that reads them (`widgets::MenuBar::mnemonics`);
/// a label it does not write is marked nowhere, a `&` it holds written
/// `&&`.
#[cfg(feature = "widgets")]
pub(crate) fn marked(menus: Vec<Menu>) -> Vec<Menu> {
    fn mark(label: &str) -> SharedString {
        match MARKS.iter().find(|(plain, _)| *plain == label) {
            Some((_, written)) => (*written).into(),
            None => label.replace('&', "&&").into(),
        }
    }
    fn marked_menu(mut menu: Menu) -> Menu {
        menu.name = mark(&menu.name);
        menu.items = menu
            .items
            .into_iter()
            .map(|item| match item {
                MenuItem::Submenu(menu) => MenuItem::Submenu(marked_menu(menu)),
                mut item => {
                    if let MenuItem::Action { name, .. } = &mut item {
                        *name = mark(name);
                    }
                    item
                }
            })
            .collect();
        menu
    }
    menus.into_iter().map(marked_menu).collect()
}

/// The application's name, as the macOS app menu takes it: its title, and
/// the name its About, Hide and Quit rows give.
pub(crate) const APP_NAME: &str = env!("CARGO_BIN_NAME");

/// The showcase's menus in the macOS system menu bar, as the iced and egui
/// showcases put theirs there: Apple's HIG list (*The menu bar*), under the
/// titles the shared crate gives the three showcases
/// (`menu::macos_menu_titles`):
///
/// - the app menu, under [`APP_NAME`]: About, then Settings… ⌘, (the
///   Preferences sheet, the in-window Theme menu's Preferences…), the OS's
///   Services menu (gpui-pre 0.3.12 `MenuItem::os_submenu`,
///   `src/platform/app_menu.rs:118`, which the macOS platform makes AppKit's
///   `servicesMenu`, gpui-pre-macos 0.3.12 `src/platform.rs:463-466`),
///   Hide ⌘H, Hide Others ⌥⌘H, Show All, and Quit ⌘Q, with the HIG's
///   separators;
/// - File: Close ⌘W;
/// - View: the in-window View menu's rows;
/// - Theme: the in-window Theme menu's rows, less Preferences…;
/// - Window: Minimize ⌘M and Zoom. gpui's macOS platform makes the menu
///   titled `Window` AppKit's windows menu (gpui-pre-macos 0.3.12
///   `src/platform.rs:296-299`, in `create_menu_bar`), to which AppKit adds
///   its window-switching items. Bring All to Front, which the HIG and the
///   iced and egui showcases' Window menus hold, is left out: gpui offers
///   neither a call for it nor an `OsAction` (gpui-pre 0.3.12
///   `src/platform/app_menu.rs:311-329`, `OsAction`: cut, copy, paste, select
///   all, undo and redo only).
///
/// The keys beside the rows are the bindings of their actions
/// (`app::init`, `app::macos_bindings`). The rows the in-window menus also
/// hold take the in-window rows' actions, so a list built from
/// [`menus`] cannot drift from them.
pub(crate) fn macos_menus() -> Vec<Menu> {
    let [app, file, view, theme, window] =
        native_theme_showcase_support::menu::macos_menu_titles(APP_NAME);
    let in_window = |title: &str| -> Vec<MenuItem> {
        menus()
            .into_iter()
            .filter(|menu| menu.name.as_ref() == title)
            .flat_map(|menu| menu.items)
            .collect()
    };
    let view_items = in_window(&view);
    let mut theme_items = in_window(&theme);
    theme_items.retain(|item| {
        !matches!(item, MenuItem::Action { action, .. } if action.partial_eq(&OpenPreferences))
    });
    while matches!(theme_items.last(), Some(MenuItem::Separator)) {
        theme_items.pop();
    }
    vec![
        Menu::new(app).items([
            MenuItem::action(format!("About {APP_NAME}"), OpenAbout),
            MenuItem::separator(),
            MenuItem::action("Settings…", OpenPreferences),
            MenuItem::separator(),
            MenuItem::os_submenu("Services", gpui::SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action(format!("Hide {APP_NAME}"), Hide),
            MenuItem::action("Hide Others", HideOthers),
            MenuItem::action("Show All", ShowAll),
            MenuItem::separator(),
            MenuItem::action(format!("Quit {APP_NAME}"), Quit),
        ]),
        Menu::new(file).items([MenuItem::action("Close", CloseWindow)]),
        Menu::new(view).items(view_items),
        Menu::new(theme).items(theme_items),
        Menu::new(window).items([
            MenuItem::action("Minimize", Minimize),
            MenuItem::action("Zoom", Zoom),
        ]),
    ]
}

/// The top of the window, by the decorations it was granted, `frame` (showcase-layout
/// S8). Where the window manager draws the frame, the menu-bar row -- none on
/// macOS, whose menus are in the system's menu bar. Where it leaves the
/// frame to the application, the window's TitleBar, drawn as inactive while
/// the window is not `active`.
pub(crate) fn window_top(
    app: &Showcase,
    frame: Decorations,
    active: bool,
    cx: &App,
) -> Option<AnyElement> {
    match frame {
        Decorations::Client { .. } => Some(title_bar(app, active, cx).into_any_element()),
        Decorations::Server if cfg!(target_os = "macos") => None,
        Decorations::Server => Some(menu_bar(app, active, cx).into_any_element()),
    }
}

/// The window's top and its toolbar: under client-side decorations the
/// TitleBar ([`window_top`]), standing for the window manager's frame, over
/// the toolbar on the tools area, and between them the menu-bar row where
/// the bar is the window manager's own and holds no menus
/// (`demo::title_bar_holds_menus`; none on macOS); elsewhere the menu-bar
/// row and the toolbar on it ([`tools_area`]). The title bar, where there is
/// one, apart from the rest, which stands inside the frame's borders
/// ([`frame_borders`]).
pub(crate) fn window_top_and_tools(
    app: &Showcase,
    frame: Decorations,
    active: bool,
    cx: &App,
) -> (Option<AnyElement>, AnyElement) {
    let top = window_top(app, frame, active, cx);
    let (title, menu) = match frame {
        Decorations::Client { .. } => (
            top,
            (cfg!(not(target_os = "macos")) && !demo::title_bar_holds_menus(cx))
                .then(|| menu_bar(app, active, cx).into_any_element()),
        ),
        Decorations::Server => (None, top),
    };
    let tools = toolbar(app, active, cx).into_any_element();
    (title, tools_area(menu, Some(tools), active, cx))
}

/// The frame's borders beside and below the client area under client-side
/// decorations: `window.frame_borders`' widths (the top 0, the title bar
/// standing there), in the title bar's fill, `window.title_bar(normal).fill`,
/// of the theme resolved for an inactive window while the window is not
/// `active` (kde-more.md K1134, K1136 to K1138: every border pixel the bar's
/// fill). The caption buttons' outermost margins already count the side
/// border (K1134, `window.caption_button`'s margin). `None` under the window
/// manager's frame, in a window that is not a normal one ([`normal_window`]:
/// the datum states a normal window's borders alone), where the theme
/// states no borders, or where the bar's fill is not one colour.
pub(crate) fn frame_borders(
    frame: Decorations,
    active: bool,
    window: &gpui::Window,
    cx: &App,
) -> Option<(gpui::Edges<Pixels>, gpui::Hsla)> {
    if !normal_window(frame, window.is_maximized(), window.is_fullscreen()) {
        return None;
    }
    let r = crate::support::resolved(cx)?;
    let edges = r.window.frame_borders?;
    let theme = if active {
        r
    } else {
        crate::support::inactive(cx)?
    };
    let fill = border_fill(
        &theme
            .window
            .title_bar(native_theme::WindowState::default())
            .fill,
    )?;
    let widths = gpui::Edges {
        top: px(0.),
        right: px(edges.right),
        bottom: px(edges.bottom),
        left: px(edges.left),
    };
    Some((widths, fill))
}

/// The colour the frame's borders are drawn in, of the title bar's fill
/// `paint`: `None` where it is not one colour (no fill, or layers).
pub(crate) fn border_fill(paint: &native_theme::Paint) -> Option<gpui::Hsla> {
    match paint {
        native_theme::Paint::Solid(c) => Some(native_theme_gpui::to_hsla(*c)),
        _ => None,
    }
}

/// Whether a window of the decorations `frame`, `maximized` and
/// `fullscreen` or not, is the normal window `window.frame_borders` states
/// the borders of: client-decorated, neither maximised nor full screen,
/// and tiled at no edge (a tiled window is laid by the window manager as a
/// maximised one is along that edge).
pub(crate) fn normal_window(frame: Decorations, maximized: bool, fullscreen: bool) -> bool {
    match frame {
        Decorations::Client { tiling } => !maximized && !fullscreen && !tiling.is_tiled(),
        Decorations::Server => false,
    }
}

/// The window's first logical row, where the tools area's line stands with
/// neither a menu bar nor a top tool bar (`ToolsAreaPlacement::foot_row`
/// `None`; kde-more.md K951).
const FIRST_ROW: f32 = 0.0;

/// The theme [`tools_area`] draws the window's tools area from: the
/// installed one, the one resolved for an inactive window while the window
/// is not `active`; `None` before `native_theme_gpui::apply` ran.
pub(crate) fn tools_theme(active: bool, cx: &App) -> Option<&native_theme::ResolvedTheme> {
    if active {
        crate::support::resolved(cx)
    } else {
        crate::support::inactive(cx)
    }
}

/// What [`tools_area`] draws of `r`'s tools area: its placement, the
/// block's fill and the line's width and colour, each `Err` naming its home
/// where `r` states it as a paint gpui cannot draw as one colour (it is then
/// not drawn, and the toolbar's Widget Info says so); a paint `r` leaves
/// unstated (its stated bit off, a scheme colour the reader could not read)
/// is not drawn either; `None` where `r` states no placement.
pub(crate) fn tools_area_paints(r: &native_theme::ResolvedTheme) -> Option<ToolsAreaPaints> {
    let placement = r.window.tools_area_placement?;
    Some(paints_of(
        placement,
        &r.window.tools_area(native_theme::WindowState::default()),
    ))
}

/// [`tools_area_paints`] of the tools area `part` at `placement`.
pub(crate) fn paints_of(
    placement: native_theme::ToolsAreaPlacement,
    part: &native_theme::PartStyle,
) -> ToolsAreaPaints {
    let stated = |bit: native_theme::PartStated| part.stated.contains(bit);
    let fill = match part.fill {
        _ if !stated(native_theme::PartStated::FILL) => Ok(None),
        native_theme::Paint::Solid(c) => Ok(Some(native_theme_gpui::to_hsla(c))),
        native_theme::Paint::None => Ok(None),
        _ => Err("window.tools_area.fill"),
    };
    let line = match &part.stroke {
        _ if !stated(native_theme::PartStated::STROKE) => Ok(None),
        native_theme::Stroke::Uniform { width, color, .. } => {
            Ok(Some((*width, native_theme_gpui::to_hsla(*color))))
        }
        native_theme::Stroke::Complex(sides) => match sides.bottom.paint {
            native_theme::Paint::Solid(c) if sides.bottom.width > 0. => {
                Ok(Some((sides.bottom.width, native_theme_gpui::to_hsla(c))))
            }
            native_theme::Paint::Solid(_) | native_theme::Paint::None => Ok(None),
            _ => Err("window.tools_area.stroke.bottom"),
        },
        _ => Ok(None),
    };
    let unstated = [
        (
            native_theme::PartStated::FILL,
            "window.tools_area(normal).fill",
        ),
        (
            native_theme::PartStated::STROKE,
            "window.tools_area(normal).stroke",
        ),
    ]
    .map(|(bit, home)| (!stated(bit)).then_some(home));
    ToolsAreaPaints {
        placement,
        fill,
        line,
        unstated,
    }
}

/// [`tools_area_paints`]' answer.
pub(crate) struct ToolsAreaPaints {
    placement: native_theme::ToolsAreaPlacement,
    fill: Result<Option<gpui::Hsla>, &'static str>,
    line: Result<Option<(f32, gpui::Hsla)>, &'static str>,
    /// The homes of the fill and the line the theme leaves unstated.
    unstated: [Option<&'static str>; 2],
}

impl ToolsAreaPaints {
    /// The homes of the paints gpui cannot draw.
    pub(crate) fn undrawn(&self) -> impl Iterator<Item = &'static str> {
        [self.fill.err(), self.line.err()].into_iter().flatten()
    }

    /// The homes of the paints the theme leaves unstated (a scheme colour
    /// the reader could not read), which are not drawn either.
    pub(crate) fn unstated(&self) -> impl Iterator<Item = &'static str> {
        self.unstated.into_iter().flatten()
    }

    /// The block's fill and the line [`tools_area`] draws, as read.
    #[cfg(test)]
    #[allow(clippy::type_complexity, reason = "the two fields as they are")]
    pub(crate) fn drawn(
        &self,
    ) -> (
        Result<Option<gpui::Hsla>, &'static str>,
        Result<Option<(f32, gpui::Hsla)>, &'static str>,
    ) {
        (self.fill, self.line)
    }

    /// Whether the theme states the block's fill.
    pub(crate) fn fill_stated(&self) -> bool {
        let [fill, _] = self.unstated;
        fill.is_none()
    }
}

/// The window's top bars, `menu` (the menu-bar row, where the window has
/// one under the window manager's frame) over `tools` (the toolbar), on the
/// window's tools area where the theme states `window.tools_area_placement`
/// `QtMainWindow` (kde-breeze; kde-more.md K950, K951): the block in
/// `tools_area`'s fill over the logical rows 0 to F, under the bars' own
/// fills, and the line in its stroke's bottom side on row F over them, F
/// being `ToolsAreaPlacement::foot_row` of the two bars' laid heights;
/// the line on the device rows `ToolsAreaPlacement::line_device_rows`
/// states (rows 0 and 1 at scale 2 on row 0; kde-more.md K950, K1016), at
/// a scale it states none on K721's rule R's. The theme is the
/// one resolved for an inactive window while the window is not `active`.
/// Under no placement the bars alone, as before.
pub(crate) fn tools_area(
    menu: Option<AnyElement>,
    tools: Option<AnyElement>,
    active: bool,
    cx: &App,
) -> AnyElement {
    use std::cell::Cell;
    use std::rc::Rc;
    // The block shows where the bars do not cover it (its last row above
    // scale 1, a bar with no fill), so an inactive window's is the theme's
    // resolved for one.
    let drawn = tools_theme(active, cx)
        .and_then(tools_area_paints)
        .map(|paints| {
            (
                paints.placement,
                paints.fill.ok().flatten(),
                paints.line.ok().flatten(),
            )
        });
    let Some((placement, fill, line)) = drawn else {
        return gpui::div()
            .flex()
            .flex_col()
            .children(menu)
            .children(tools)
            .into_any_element();
    };
    let heights: Rc<Cell<[Option<f32>; 2]>> = Rc::default();
    let (menu_seen, tools_seen) = (heights.clone(), heights.clone());
    // A bar's height is recorded only where the bar is laid.
    let foot = move |heights: [Option<f32>; 2]| {
        let [menu, tools] = heights;
        placement.foot_row(menu, tools)
    };
    let (under, over) = (heights.clone(), heights);
    let block = gpui::canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let (Some(fill), Some(foot)) = (fill, foot(under.get())) else {
                return;
            };
            let rows = gpui::size(bounds.size.width, px(foot + 1.));
            window.paint_quad(gpui::fill(gpui::Bounds::new(bounds.origin, rows), fill));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    let line = gpui::canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let Some((width, color)) = line else {
                return;
            };
            let foot = foot(over.get());
            let row = foot.unwrap_or(FIRST_ROW);
            let s = window.scale_factor();
            // The measured rows where the core states them; elsewhere K721's
            // rule R: the device rows whose centre lies in
            // (s (F − w/2), s (F + w/2)].
            let [first, last] = placement.line_device_rows(foot, s).unwrap_or_else(|| {
                let first = (s * (row - width / 2.) - 0.5).floor() + 1.;
                [first, ((s * (row + width / 2.) - 0.5).floor()).max(first)]
            });
            let at = gpui::point(bounds.origin.x, px(f32::from(bounds.origin.y) + first / s));
            let size = gpui::size(bounds.size.width, px((last - first + 1.) / s));
            window.paint_quad(gpui::fill(gpui::Bounds::new(at, size), color));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    gpui::div()
        .relative()
        .flex()
        .flex_col()
        .child(block)
        .children(menu.map(|menu| {
            gpui::div()
                .on_prepaint(move |b, _, _| {
                    let [_, tools] = menu_seen.get();
                    menu_seen.set([Some(f32::from(b.size.height)), tools]);
                })
                .child(menu)
        }))
        .children(tools.map(|tools| {
            gpui::div()
                .on_prepaint(move |b, _, _| {
                    let [menu, _] = tools_seen.get();
                    tools_seen.set([menu, Some(f32::from(b.size.height))]);
                })
                .child(tools)
        }))
        .child(line)
        .into_any_element()
}

/// The window's title bar under client-side decorations (showcase-app spec §2.1; unstated-sizes
/// spec §3.4; showcase-layout S8): this crate's name and version, the window's title, and the
/// application's menus where the platform has no menu bar of its own.
fn title_bar(app: &Showcase, active: bool, cx: &App) -> impl IntoElement {
    demo::title_bar(
        &app.info_ui,
        cx,
        WINDOW_TITLE,
        &app.menus,
        active,
        app.window_icon.as_ref(),
    )
    .debug_selector(|| CHROME_TITLE_BAR.into())
}

/// The menu-bar row under the window manager's frame (showcase-layout S8): the
/// application's menus at the top of the window, their sides borrowing the
/// installed layout's `container_margin`: the model states no menu-bar inset.
/// `active` is whether the window is the active one.
fn menu_bar(app: &Showcase, active: bool, cx: &App) -> impl IntoElement {
    demo::menu_bar(
        &app.info_ui,
        cx,
        metric(cx, native_theme_gpui::geometry::container_margin),
        &app.menus,
        active,
    )
    .debug_selector(|| CHROME_MENU_BAR.into())
}

/// The installed preset, the default one by the platform preset it stands
/// for (`Showcase::default_label`, as the preset switch names it), with the
/// palette laid over it after a `+` where one is, and the colour mode, as
/// the status bar names them.
fn preset_and_mode(app: &Showcase) -> (String, &str) {
    let preset = if app.current_theme_name == "default" {
        app.default_label()
    } else {
        app.current_theme_name.clone()
    };
    let preset = match app.palette {
        Some(palette) => format!("{preset} + {palette}"),
        None => preset,
    };
    (preset, if app.is_dark { "dark" } else { "light" })
}

/// The window's toolbar (showcase-app spec §2.3; unstated-sizes spec §3.3; showcase-layout S8),
/// under the title bar or the menu-bar row: buttons for three of the actions -- the command
/// palette, a theme reload and the Preferences sheet -- their icons of the chosen icon
/// theme. `active` is whether the window is the active one.
pub(crate) fn toolbar(app: &Showcase, active: bool, cx: &App) -> impl IntoElement {
    let ui = &app.info_ui;
    let set = app.icon_set_label();
    demo::toolbar(
        ui,
        cx,
        active,
        metric(cx, native_theme_gpui::geometry::container_margin),
        metric(cx, native_theme_gpui::geometry::widget_gap),
        [
            demo::toolbar_button(
                ui,
                cx,
                demo::ToolbarButton {
                    button_id: "toolbar-command-palette",
                    icon: IconName::SquareTerminal,
                    drawn: app.chrome_icon(&IconName::SquareTerminal),
                    set: &set,
                    tooltip: "Command Palette",
                    action: &OpenCommandPalette,
                    about: "dispatches OpenCommandPalette, the action View > Command Palette and Ctrl+K (Cmd+K on macOS) run: the command palette opens",
                },
            )
            .debug_selector(|| CHROME_TOOLBAR_PALETTE.into())
            .into_any_element(),
            demo::toolbar_button(
                ui,
                cx,
                demo::ToolbarButton {
                    button_id: "toolbar-reload-theme",
                    icon: IconName::RefreshCw,
                    drawn: app.chrome_icon(&IconName::RefreshCw),
                    set: &set,
                    tooltip: "Reload System Theme",
                    action: &ReloadTheme,
                    about: "dispatches ReloadTheme, the action Theme > Reload System Theme runs: the desktop's settings are read again and the current theme is installed from them",
                },
            )
            .debug_selector(|| CHROME_TOOLBAR_RELOAD.into())
            .into_any_element(),
            demo::toolbar_button(
                ui,
                cx,
                demo::ToolbarButton {
                    button_id: "toolbar-preferences",
                    icon: IconName::Settings,
                    drawn: app.chrome_icon(&IconName::Settings),
                    set: &set,
                    tooltip: "Preferences",
                    action: &OpenPreferences,
                    about: "dispatches OpenPreferences, the action Theme > Preferences… and Ctrl+, (Cmd+, on macOS) run: the Preferences sheet opens",
                },
            )
            .debug_selector(|| CHROME_TOOLBAR_PREFERENCES.into())
            .into_any_element(),
        ],
    )
    .debug_selector(|| CHROME_TOOLBAR.into())
}

/// The side panel (showcase-layout S2): the theme settings -- the preset switch, the
/// palette, the colour mode and the icon theme, each labelled -- padded by the installed
/// layout's `container_margin`, as the inspector's content is; a Separator;
/// then the inspector, which fills the rest of the panel's height. All three
/// scroll, on `side_panel_scroll`, where they are taller than the panel.
pub(crate) fn side_panel(app: &Showcase, cx: &Context<Showcase>) -> impl IntoElement {
    let ui = &app.info_ui;
    let margin = metric(cx, native_theme_gpui::geometry::container_margin);
    let settings = demo::theme_settings(
        ui,
        cx,
        metric(cx, native_theme_gpui::geometry::widget_gap),
        [
            (
                CHROME_LABEL_THEME,
                "Theme",
                demo::preset_combobox(ui, cx, &app.preset_combobox)
                    .debug_selector(|| PROBE_COMBOBOX.into())
                    .into_any_element(),
            ),
            (
                CHROME_LABEL_PALETTE,
                "Palette",
                demo::palette_select(ui, cx, &app.palette_select)
                    .debug_selector(|| PROBE_PALETTE.into())
                    .into_any_element(),
            ),
            (
                CHROME_LABEL_MODE,
                "Mode",
                demo::color_mode_select(ui, cx, &app.color_mode_select)
                    .debug_selector(|| PROBE_COLOR_MODE.into())
                    .into_any_element(),
            ),
            (
                CHROME_LABEL_ICON_THEME,
                "Icon theme",
                demo::icon_set_select(ui, cx, &app.icon_theme_select, app.icon_theme_unavailable())
                    .debug_selector(|| PROBE_ICON_THEME.into())
                    .into_any_element(),
            ),
        ],
    );
    demo::side_panel(
        ui,
        cx,
        margin,
        settings,
        demo::separator(
            ui,
            cx,
            CHROME_SIDE_PANEL_SEPARATOR,
            SeparatorKind::Horizontal,
        ),
        app.inspector.clone(),
        &app.side_panel_scroll,
        {
            let this = cx.entity().downgrade();
            move |cx: &mut App| {
                this.update(cx, |_, cx| cx.notify()).ok();
            }
        },
    )
    .debug_selector(|| CHROME_SIDE_PANEL.into())
}

/// The content panel's TabBar (showcase-layout S3): a tab per page, the shown one
/// selected, and a click shows its page. It is inset by the installed
/// layout's `container_margin` where the theme states no `tab.layout`; where
/// it states one the bar starts at the panel's edge, with `tab.bar`'s own
/// padding (`demo::tab_bar`).
pub(crate) fn page_tabs(app: &Showcase, cx: &App) -> impl IntoElement {
    demo::tab_bar(
        &app.info_ui,
        cx,
        TabBarKind::Pages,
        metric(cx, native_theme_gpui::geometry::container_margin),
        Page::ALL.map(|page| (page.label(), page.tab())),
        app.active_page.index(),
        Some(&app.sample_icon(IconName::ChevronDown)),
        show_page,
    )
    .debug_selector(|| CHROME_PAGE_TABS.into())
}

/// Shows the page `ix`, as a choice in the page tabs does.
fn show_page(ix: &usize, window: &mut Window, cx: &mut App) {
    window.dispatch_action(Box::new(ShowPage(*ix)), cx)
}

/// The shown `page` under the page tabs, with the keys their theme gives a
/// page of tabs (`demo::tab_page`).
#[cfg(feature = "widgets")]
pub(crate) fn under_page_tabs(app: &Showcase, page: AnyElement) -> AnyElement {
    demo::tab_page(
        "page-under-tabs",
        Page::ALL.map(|page| page.label()),
        app.active_page.index(),
        show_page,
        page,
    )
    .into_any_element()
}

/// The shown `page` under the page tabs: gpui-component's `TabBar` gives its
/// page no key.
#[cfg(not(feature = "widgets"))]
pub(crate) fn under_page_tabs(_: &Showcase, page: AnyElement) -> AnyElement {
    page
}

/// The window's status bar (showcase-app spec §2.7; unstated-sizes spec §3.2; showcase-layout S4),
/// below the body: at its left end the side-panel toggle, then `environment_text` drawing
/// `environment`, the text of `status_environment`; at its right end
/// `shown`, the title of what the inspector shows. The toggle sits at the
/// edge of the panel it controls, and is selected while that panel is shown.
/// The bar fills the window's bottom corners, so it rounds them by
/// `corners`, the window's (`gpui_component::window_corner_radii`): GPUI
/// clips a child to a rectangle, and the bar's fill would square the corners
/// a client-decorated window rounds (gpui-component 0.9.1
/// window_border.rs:19-27).
pub(crate) fn status_bar(
    app: &Showcase,
    cx: &App,
    environment: &str,
    environment_text: StyledText,
    shown: Option<SharedString>,
    corners: Corners<Pixels>,
) -> impl IntoElement {
    let ui = &app.info_ui;
    let set = app.icon_set_label();
    let visible = app.side_panel_visible;
    let toggle = demo::panel_toggle(
        ui,
        cx,
        demo::PanelToggle {
            button_id: "status-toggle-side-panel",
            icon: IconName::PanelLeft,
            drawn: app.chrome_icon(&IconName::PanelLeft),
            set: &set,
            tooltip: "Toggle Side Panel",
            action: &ToggleSidePanel,
            open: visible,
            about: "dispatches ToggleSidePanel, the action View > Toggle Side Panel and Ctrl+B (Cmd+B on macOS) run: the side panel -- the theme settings and the inspector -- is hidden, or shown again at the width it had",
            state: if visible {
                "selected: the side panel is shown"
            } else {
                "not selected: the side panel is hidden"
            },
        },
    )
    .debug_selector(|| CHROME_SIDE_PANEL_TOGGLE.into());
    demo::status_bar(
        ui,
        cx,
        toggle,
        environment,
        environment_text,
        shown,
        metric(cx, native_theme_gpui::geometry::widget_gap),
    )
    // The window's own corners, whatever the layout direction.
    .rounded_bl(corners.bottom_left)
    .rounded_br(corners.bottom_right)
    .debug_selector(|| CHROME_STATUS_BAR.into())
}

/// The status bar's environment text (showcase-app spec §2.7), the shared crate's items
/// (`native_theme_gpui::status::environment_drawn`): the desktop, the preset and colour
/// mode, the installed theme's `typography.body` (`Showcase::original_font`,
/// a style stating nothing where no theme could be read) by the family gpui
/// draws and the size in the unit its source stated, and, once a native
/// theme is installed, its text-scale factor and each of its accessibility
/// preferences that is set, by its 0.7.2 field name: those of the context it
/// was asked for (`support::requested_context`), not the level the theme
/// resolved to, which the Preferences sheet's High contrast switch gives
/// where it is lower. The drawn family is
/// `inspector::DrawnFamilies::drawn` of the stated one and
/// `Theme::font_family`, the connector's `font_family` of it, once a native
/// theme is installed; before that no preferences are installed, and the
/// placeholder is named alone.
pub(crate) fn status_environment(app: &Showcase, cx: &App) -> Vec<String> {
    let (preset, mode) = preset_and_mode(app);
    let families = crate::inspector::DrawnFamilies::installed(app, cx);
    let asked = &cx.theme().font_family;
    let drawn = families
        .as_deref()
        .map_or(status::DrawnFamily::Stated, |families| {
            families.drawn(&app.original_font.family, asked)
        });
    let context = crate::support::requested_context(cx);
    native_theme_showcase_support::status::environment_drawn(
        &preset,
        mode,
        &app.original_font,
        drawn,
        context,
    )
}

// ---------------------------------------------------------------------------
// Overlays (showcase-app spec §2.8)
// ---------------------------------------------------------------------------

/// The connector README's Compatibility table, at the tag of this version:
/// the upstream versions the About dialog does not repeat. `#compatibility`
/// is the anchor of the README's `## Compatibility` heading, which the
/// README's own opening lines link to.
pub(crate) const COMPATIBILITY_URL: &str = concat!(
    env!("CARGO_PKG_REPOSITORY"),
    "/blob/v",
    env!("CARGO_PKG_VERSION"),
    "/connectors/native-theme-gpui/README.md#compatibility"
);

/// The width of the Preferences sheet. The model states no sheet, so no
/// such width either (showcase-app spec §1.3): this is the showcase's own layout default.
/// It overrides upstream's 350px (gpui-component sheet.rs:81) because the Settings inside
/// starts its sidebar at 250px (setting/settings.rs:64): a 350px sheet, less
/// its 1px left border (sheet.rs:234) and the body's 16px padding on each
/// side (sheet.rs:177, 272-273), holds 317px, which would leave the
/// preferences at most 67px beside the sidebar.
const PREFERENCES_WIDTH: Pixels = px(600.);

/// The presets the command palette offers, as `(key, display name)`: the
/// preset switch's, from the same list (`support::preset_items`), `default`
/// labelled with `default_preset`, the preset it is built on.
pub(crate) fn palette_presets(default_preset: &str) -> Vec<(SharedString, SharedString)> {
    preset_items(default_preset)
        .into_iter()
        .map(|item| (item.key, item.display_name))
        .collect()
}

/// One entry of the command palette, its icon of `app`'s chosen icon theme.
fn palette_entry(
    app: &Showcase,
    label: impl Into<SharedString>,
    keywords: Vec<SharedString>,
    icon: IconName,
    action: Box<dyn Action>,
) -> PaletteEntry {
    PaletteEntry {
        label: label.into(),
        keywords,
        // `CommandItem::icon` takes an `Icon` alone (command/item.rs).
        drawn: app.chrome_icon(&icon).svg_only(),
        icon,
        action,
    }
}

/// The command palette's entries (showcase-app spec §2.8), as `(group, entries)`: every
/// page, every preset the preset switch offers, and the three colour modes,
/// each running the action its menu item or theme setting runs, their icons
/// of `app`'s chosen icon theme.
pub(crate) fn palette_groups(app: &Showcase) -> Vec<(&'static str, Vec<PaletteEntry>)> {
    let pages = Page::ALL
        .map(|page| {
            palette_entry(
                app,
                page.label(),
                Vec::new(),
                page.icon(),
                Box::new(ShowPage(page.index())),
            )
        })
        .into_iter()
        .collect();
    let presets = palette_presets(&app.default_preset)
        .into_iter()
        .map(|(key, name)| {
            palette_entry(
                app,
                name,
                vec![key.clone()],
                IconName::Palette,
                Box::new(SetPreset(key)),
            )
        })
        .collect();
    let modes = AppColorMode::ALL
        .map(|mode| {
            let icon = match mode {
                AppColorMode::System => IconName::Settings,
                AppColorMode::Light => IconName::Sun,
                AppColorMode::Dark => IconName::Moon,
            };
            palette_entry(
                app,
                mode.label(),
                Vec::new(),
                icon,
                Box::new(SetColorMode(mode)),
            )
        })
        .into_iter()
        .collect();
    vec![
        ("Pages", pages),
        ("Presets", presets),
        ("Colour mode", modes),
    ]
}

/// Whether a Dialog or a Sheet is open. Upstream stacks a new Dialog over any
/// open one (root.rs, WindowState::open_dialog pushes a layer each time), so the
/// three overlays open only while none is: a second Ctrl+K would otherwise
/// lay a second palette over the first, on the same state. A modal keeps the
/// application's other windows out until it is dismissed, as a desktop
/// application's does.
fn an_overlay_is_open(window: &mut Window, cx: &mut App) -> bool {
    window.has_active_dialog(cx) || window.has_active_sheet(cx)
}

/// Open the command palette, its query cleared and focused, unless an
/// overlay is open.
pub(crate) fn open_command_palette(app: &Showcase, window: &mut Window, cx: &mut App) {
    if an_overlay_is_open(window, cx) {
        return;
    }
    let (ui, state) = (app.info_ui.clone(), app.palette_state.clone());
    state.update(cx, |state, cx| state.set_query("", window, cx));
    let groups = palette_groups(app);
    let set = SharedString::from(app.icon_set_label());
    window.open_dialog(cx, move |dialog, _window, cx| {
        demo::command_palette(&ui, cx, dialog, &state, groups.clone(), set.clone())
    });
    // After the Dialog took the focus for itself (root.rs, WindowState::open_dialog),
    // so typing reaches the query at once. Focusing the query here pre-empts
    // upstream's move to the first tab stop after the first frame, which
    // leaves a control the application focused itself alone
    // (gpui-component/root.rs, schedule_initial_focus).
    app.palette_state
        .clone()
        .update(cx, |state, cx| state.focus(window, cx));
}

/// Open the Preferences sheet, unless an overlay is open.
pub(crate) fn open_preferences(app: &Showcase, window: &mut Window, cx: &mut App) {
    if an_overlay_is_open(window, cx) {
        return;
    }
    let ui = app.info_ui.clone();
    window.open_sheet(cx, move |sheet, _window, cx| {
        demo::preferences(&ui, cx, sheet, PREFERENCES_WIDTH)
    });
}

/// This crate's name and version, as the About dialog states them.
const ABOUT_NAME_VERSION: &str = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));

/// Open the About dialog, unless an overlay is open.
pub(crate) fn open_about(app: &Showcase, window: &mut Window, cx: &mut App) {
    if an_overlay_is_open(window, cx) {
        return;
    }
    let ui = app.info_ui.clone();
    window.open_dialog(cx, move |dialog, _window, cx| {
        demo::about(&ui, cx, dialog, ABOUT_NAME_VERSION, COMPATIBILITY_URL)
    });
}
