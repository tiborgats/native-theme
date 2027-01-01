//! What the window's chrome reports about itself (showcase-app spec §2).

use std::time::Duration;

#[cfg(not(feature = "widgets"))]
use gpui::Hsla;
use gpui::Pixels;
use gpui_component::{Colorize as _, theme::Theme};
#[cfg(feature = "widgets")]
use native_theme::MenuInteraction;
use native_theme::{ResolvedTheme as NtTheme, WidgetState, WindowState};
#[cfg(not(feature = "widgets"))]
use native_theme_gpui::state_text_color_of;
use native_theme_gpui::{self, fill_of, state_fill_of, text_color_of};

use super::{ColorClaim, WidgetInfo, buttons::ToolSize, claim, px_text, stated_claim};
use super::{edge_claim, stroke_color_of};
#[cfg(not(feature = "widgets"))]
use super::{radius_of, state_stroke_color_of, stroke_width_of};
use crate::demo::{PanelToggle, Severity, SheetSide};
use crate::support::ChromeIcon;
#[cfg(not(feature = "widgets"))]
use crate::support::drawn_state_fill;

/// The window's `TitleBar` (showcase-app spec §2.1; unstated-sizes spec §3.4; showcase-layout S8),
/// reading `label`: the window's title bar where the window was granted client-side decorations.
/// Its geometry line is recorded where `demo::title_bar` applies the
/// builder. `native` and `inactive` as `title_bar_colours`'.
pub fn title_bar(
    t: &Theme,
    label: &str,
    native: Option<&NtTheme>,
    inactive: Option<&NtTheme>,
) -> WidgetInfo {
    // macOS draws no window controls of upstream's (title_bar.rs:376-378).
    let info = title_bar_colours(t, cfg!(not(target_os = "macos")), native, inactive);
    let info = if cfg!(target_os = "macos") {
        info
    } else {
        info.not_themeable(
            "own icons",
            super::own_icons("the window controls' WindowMinimize, WindowMaximize or WindowRestore, and WindowClose (title_bar.rs, ControlIcon)"),
        )
    };
    let window = match native.and_then(|r| r.window.frame_borders) {
        Some(edges) if cfg!(not(target_os = "macos")) => format!(
            "the window asked the window manager to draw its frame, and was granted client-side decorations instead, so this bar is the window's title bar, and the showcase draws the rest of the frame: window.frame_borders' widths beside and below the client area ({}px left, {}px right, {}px bottom), in the title bar's fill, the inactive theme's while the window is inactive (kde-more.md K1134, K1136 to K1138), only in a normal window: none maximised, at full screen or tiled at an edge (showcase-gpui/chrome.rs, frame_borders)",
            px_text(edges.left),
            px_text(edges.right),
            px_text(edges.bottom),
        ),
        _ => "the window asked the window manager to draw its frame, and was granted client-side decorations instead -- a Wayland compositor that offers none, as GNOME's Mutter, leaves the frame to the application -- so this bar is the window's title bar, and Root draws the rest of the frame (window_border.rs, WindowBorder)".to_string(),
    };
    let info = title_bar_notes(info, native, inactive);
    let info = match native.and_then(|r| r.window.fullscreen_title_bar) {
        Some(false) if cfg!(feature = "widgets") => info.config("full screen", "the connector's widgets::TitleBar draws no bar in a full-screen window: window.fullscreen_title_bar is false (kde-more.md K107)"),
        _ => info,
    };
    let info = match native.and_then(|r| r.window.title_align) {
        Some(align) if cfg!(feature = "widgets") => info.config(
            "title alignment",
            format!("window.title_align: {align:?}, by the connector's widgets::TitleBar (native-theme-gpui/widgets/caption_bar/title.rs, Titled::row)"),
        ),
        _ => info,
    };
    let info = match native.and_then(|r| r.window.inactive_content_opacity) {
        Some(opacity) if cfg!(feature = "widgets") => info.config(
            "content, inactive window",
            format!("the menus at window.inactive_content_opacity, {}; the title, the buttons and the fill are the inactive theme's own (native-theme-gpui/widgets/caption_bar.rs, TitleBar)", px_text(opacity)),
        ),
        _ => info,
    };
    let tiled_line = native
        .and_then(|r| r.window.tiled.as_ref())
        .is_some_and(|tiled| tiled.line.is_some());
    let info = if tiled_line {
        info.not_themeable("frame's line, tiled window", "Root draws its own, window_border inside the frame at the sides that are not tiled, one colour for every state of a window; window.tiled.line states another (gpui-component/window_border.rs, WindowBorder)")
    } else {
        info
    };
    info.instance("window", window)
    .instance(
        "label",
        format!("\"{label}\", this crate's name and version: the same string, WINDOW_TITLE, is the title the OS shows and the one the Windows screenshot capture finds the window by. The installed preset and colour mode are in the status bar. Plain text rather than a Label: a Label paints foreground on its own element (gpui-component/label.rs, Label), which would hide the colour native_theme_gpui::geometry::title_bar gives the bar"),
    )
    .instance(
        "window controls",
        if cfg!(target_os = "windows") {
            "the OS hit-tests these buttons and upstream discards the close handler (title_bar.rs, TitleBar::on_close_window), so the X closes the window itself instead of dispatching Quit. TitleBar::window_controls(false) hides them, on Windows and Linux (gpui-component/title_bar.rs, window_controls)"
        } else if cfg!(target_os = "macos") {
            "none of upstream's: the system draws the traffic lights, which the bar leaves room for (title_bar.rs, TITLE_BAR_LEFT_PADDING)"
        } else if cfg!(feature = "widgets")
            && native.is_some_and(|r| r.window.caption_layout.is_some())
        {
            "the connector's widgets::TitleBar draws them, upstream's turned off (TitleBar::window_controls(false)): the theme's window.caption_layout, each end's buttons in its list's order from that end in the title bar's direction, close the leftmost from right to left (kde-more.md K915, K972), each where the window supports it (Window::window_controls), sized and coloured as window.caption_button and window.caption_icon state them: under window.window_icon_rule KWinDecoration a hovered or pressed state whose fill they leave unstated is drawn as the button at rest, elsewhere what they leave unstated is upstream's; while the window is inactive the looks are those of the theme resolved for an inactive window (TitleBar::inactive; kde-more.md K1125); the close button dispatches Quit. They are drawn only while the window is client-decorated: under server-side decorations the window manager draws its own"
        } else {
            "the close button dispatches Quit, which quits the application (title_bar.rs, TitleBar::on_close_window); dragging the bar moves the window and a double click zooms it. They are drawn only while the window is client-decorated: under server-side decorations the window manager draws its own (title_bar.rs, WindowControls). Upstream reads the desktop's button layout with cx.button_layout(), else WindowButtonLayout::linux_default() -- Minimize, Maximize and Close at the right --, follows its changes, and renders the controls at the start of the bar (window-controls-start), at its end (window-controls) or both (gpui-component/title_bar.rs, window_button_layout). TitleBar::window_controls(false) hides them, on Windows and Linux (gpui-component/title_bar.rs, window_controls)"
        },
    )
    .instance(
        "menus",
        if cfg!(target_os = "macos") {
            "in the system's menu bar, through cx.set_menus; the bar holds none"
        } else if native.is_some_and(|r| {
            r.window.window_icon_rule == Some(native_theme::WindowIconRule::KWinDecoration)
        }) {
            "in the menu-bar row under the bar: window.window_icon_rule KWinDecoration states the whole bar KWin's, which holds only the window's icon, its caption and its buttons (kde-more.md K809)"
        } else {
            "the showcase's menus are the bar's second child, after the label"
        },
    )
}

/// The Layout page's `TitleBar` sample (showcase-layout S8), reading `label`, shown
/// while the window manager draws the window's frame. Its geometry line is
/// recorded by `native_info` where `demo::title_bar_sample` applies the
/// builder. `native` as `title_bar_colours`'.
pub fn title_bar_sample(t: &Theme, label: &str, native: Option<&NtTheme>) -> WidgetInfo {
    // Upstream draws its controls on Windows in any window, on Linux only in
    // a client-decorated one, and on macOS never (title_bar.rs:376-392).
    let info = title_bar_colours(t, cfg!(target_os = "windows"), native, None);
    let info = if cfg!(target_os = "windows") {
        info.not_themeable(
            "own icons",
            super::own_icons("the window controls' WindowMinimize, WindowMaximize or WindowRestore, and WindowClose (title_bar.rs, ControlIcon)"),
        )
    } else {
        info
    };
    title_bar_notes(info, native, None)
        .instance("sample", sample_window(std::env::consts::OS))
        .instance(
            "label",
            format!("\"{label}\", the window's title, which the window's own TitleBar reads"),
        )
        .instance(
            "pointer",
            "a box laid over the bar takes the pointer and carries this info. A TitleBar acts on the window it is in -- a drag moves it and a double click zooms it (title_bar.rs, RenderOnce for TitleBar) -- and gpui leaves every hitbox under the box out of the hit test (window.rs, HitboxBehavior), so this one moves, zooms and closes nothing",
        )
        .instance(
            "window controls",
            if cfg!(target_os = "windows") {
                "drawn, as upstream draws them in any Windows window (title_bar.rs, WindowControls); the OS would hit-test them as the window's own, and the box keeps them out of that hit test"
            } else if cfg!(target_os = "macos") {
                "none: upstream draws none on macOS (title_bar.rs, WindowControls)"
            } else {
                "none: upstream draws them only in a client-decorated window, and this one is server-decorated (title_bar.rs, WindowControls); under client-side decorations their placement follows cx.button_layout() (gpui-component/title_bar.rs, window_button_layout)"
            },
        )
}

/// Why the Layout page shows a `TitleBar` sample, on the platform `os` names
/// (`std::env::consts::OS`): the window's frame is drawn for it, by the
/// system on macOS and Windows, which report nothing but server-side
/// decorations (gpui platform.rs, `PlatformWindow::window_decorations`),
/// and by the window manager on Linux, which may leave it to the
/// application instead.
pub fn sample_window(os: &str) -> String {
    let drawer = crate::support::frame_drawer(os);
    match os {
        "macos" | "windows" => format!(
            "{drawer} draws this window's frame, so the window has no TitleBar of its own: this one is drawn as the window's title bar is under client-side decorations, which gpui grants only on Linux"
        ),
        _ => format!(
            "{drawer} draws this window's frame, so the window has no TitleBar of its own: this one is drawn as the window's title bar is where the window manager leaves the frame to the application"
        ),
    }
}

/// Why the menus sit in a row of their own, on the platform `os` names
/// (`std::env::consts::OS`): the frame is drawn for the window, by the
/// window manager on Linux and the system on Windows. On macOS the menus
/// are in the system's menu bar and no row is drawn (`chrome::window_top`).
pub fn menu_row_window(os: &str) -> String {
    let drawer = crate::support::frame_drawer(os);
    match os {
        "macos" => format!(
            "{drawer} draws this window's frame, and the menus are in the system's menu bar, through cx.set_menus, so the window draws no row of them"
        ),
        "windows" => format!(
            "{drawer} draws this window's frame, so the menus sit in a row of their own at the top of the window, under its title bar and above the toolbar"
        ),
        _ => format!(
            "{drawer} draws this window's frame, so the menus sit in a row of their own at the top of the window, above the toolbar, as a KDE application places them"
        ),
    }
}

/// What a `TitleBar` paints: its fill and border, with `controls` drawn its
/// window controls' colours, and the homes of its title bar the theme
/// leaves unstated, for which gpui-component's own stays
/// (`native_theme_gpui::geometry::title_bar_unmapped`, and
/// `title_bar_inactive_unmapped` of `inactive`). `inactive` is the theme
/// resolved for an inactive window while the window is not the active one:
/// the bar is then `native_theme_gpui::geometry::title_bar` of that theme,
/// refined by `native_theme_gpui::geometry::title_bar_inactive`, whose
/// geometry line names the fill.
///
/// The controls draw their icons at rest in the bar's text colour, which
/// they inherit (gpui-component/title_bar.rs, `RenderOnce for TitleBar`):
/// upstream's `foreground`, claimed, where nothing refines the bar's text,
/// the theme the bar is drawn from stating no title colour included; where
/// `native_theme_gpui::geometry::title_bar` refines it under the installed
/// 0.8.0 theme `native`, `window.title(normal)`'s colour, claimed; and the
/// inactive theme's where the bar is drawn from that, which a config line
/// names: the claim's value would read another theme than the one the gate
/// resolves.
fn title_bar_colours(
    t: &Theme,
    controls: bool,
    native: Option<&NtTheme>,
    inactive: Option<&NtTheme>,
) -> WidgetInfo {
    let normal = WindowState::default();
    let drawn = inactive
        .or(native)
        .filter(|r| native_theme_gpui::geometry::title_bar(r).is_ok());
    let inactive_fill = inactive.is_some_and(|r| {
        r.window
            .title_bar(normal)
            .stated
            .contains(native_theme::PartStated::FILL)
    });
    let info = WidgetInfo::new("TitleBar");
    let info = if inactive_fill {
        info
    } else {
        info.color(claim(
            "bg",
            "title_bar",
            t.title_bar,
            "gpui-component/title_bar.rs:528",
        ))
    };
    let info = match inactive {
        Some(r) => info.config(
            "border",
            if native_theme_gpui::geometry::title_bar_inactive_unmapped(r)
                .iter()
                .any(|u| u.home() == "window.frame(normal).stroke.color, inactive")
            {
                "the line along the bar's foot in gpui-component's own window_border, which native_theme_gpui::geometry::title_bar_inactive gives it while the window is not the active one: the theme resolved for an inactive window states no window.frame(normal) line gpui draws in one colour, and no colour stands in, the active window's neither (title_bar.rs, border_b_1)"
            } else if r
                .window
                .title_bar(normal)
                .stated
                .contains(native_theme::PartStated::STROKE)
            {
                "the line along the bar's foot is the bottom line window.title_bar(normal).stroke states, none where it states none, of the theme resolved for an inactive window, which native_theme_gpui::geometry::title_bar_inactive gives it while the window is not the active one (title_bar.rs, border_b_1)"
            } else {
                "the line along the bar's foot in window.frame(normal).stroke.color of the theme resolved for an inactive window, which native_theme_gpui::geometry::title_bar_inactive gives it while the window is not the active one (title_bar.rs, border_b_1)"
            },
        ),
        None => info.color(claim(
            "border",
            "title_bar_border",
            t.title_bar_border,
            "gpui-component/title_bar.rs:526",
        )),
    };
    let mut unread = native
        .map(native_theme_gpui::geometry::title_bar_unmapped)
        .unwrap_or_default();
    unread.extend(
        inactive
            .map(native_theme_gpui::geometry::title_bar_inactive_unmapped)
            .unwrap_or_default(),
    );
    let info = if unread.is_empty() {
        info
    } else {
        let homes: Vec<&str> = unread
            .iter()
            .map(native_theme_gpui::Unmapped::home)
            .collect();
        info.config(
            "unread colours",
            format!(
                "gpui-component's own at {}: the theme states no value there gpui can draw (a scheme colour the reader could not read, or a frame line of more than one colour), and no colour stands in (native_theme_gpui::geometry::title_bar_unmapped and title_bar_inactive_unmapped name them)",
                homes.join(", ")
            ),
        )
    };
    if !controls {
        return info;
    }
    let titled = drawn.filter(|r| text_color_of(&r.window.title(normal)).is_some());
    let info = match (inactive.is_some(), titled) {
        (true, Some(_)) => info.config(
            "window control icons",
            "at rest in the bar's text colour, which they inherit: the window.title(normal).color of the theme resolved for an inactive window, which native_theme_gpui::geometry::title_bar of that theme gives the bar while the window is not the active one, in place of upstream's foreground (title_bar.rs, RenderOnce for TitleBar)",
        ),
        (false, Some(r)) => info.colors(stated_claim(
            "window control icon at rest, the bar's text colour",
            "window.title(normal).color",
            text_color_of(&r.window.title(WindowState::default())),
            "showcase",
        )),
        (_, None) => info.color(claim(
            "window control icon at rest, the bar's text colour",
            "foreground",
            t.foreground,
            "gpui-component/title_bar.rs:533",
        )),
    };
    info.color(claim(
        "control hover",
        "secondary_hover",
        t.secondary_hover,
        "gpui-component/title_bar.rs:248",
    ))
    .color(claim(
        "control hover icon",
        "secondary_foreground",
        t.secondary_foreground,
        "gpui-component/title_bar.rs:239",
    ))
    .color(claim(
        "control pressed",
        "secondary_active",
        t.secondary_active,
        "gpui-component/title_bar.rs:257",
    ))
    .color(claim(
        "close hover",
        "danger",
        t.danger,
        "gpui-component/title_bar.rs:246",
    ))
    .color(claim(
        "close hover icon",
        "danger_foreground",
        t.danger_foreground,
        "gpui-component/title_bar.rs:237",
    ))
    .color(claim(
        "close pressed",
        "danger_active",
        t.danger_active,
        "gpui-component/title_bar.rs:255",
    ))
    .not_themeable(
        "control corners",
        "the outermost control's hover and pressed fill is rounded to its share of the window's corner, the others square (gpui-component/title_bar.rs, control_corner_radii): the radius is the window's, not a theme value of the control",
    )
}

/// What cannot be given to a `TitleBar`, and its height under the installed
/// 0.8.0 theme `native`; `inactive` as `title_bar_colours`'.
fn title_bar_notes(
    info: WidgetInfo,
    native: Option<&NtTheme>,
    inactive: Option<&NtTheme>,
) -> WidgetInfo {
    let info = match native.and_then(|r| r.window.title_bar_height(WindowState::default())) {
        Some(height) => info.config(
            "height",
            format!(
                "{}px, window.title_bar(normal).min_size[1], which native_theme_gpui::geometry::title_bar gives the bar in place of upstream's TITLE_BAR_HEIGHT, 34px: TitleBar applies the caller's refinement after it (title_bar.rs, TitleBar). The window controls stay 34px wide where window.caption_button states no size",
                px_text(height)
            ),
        ),
        None => info.not_themeable(
            "height",
            "TITLE_BAR_HEIGHT, 34px, and settable: TitleBar applies the caller's refinement after it (title_bar.rs, TitleBar). The theme states no window.title_bar(normal).min_size[1]. Only the window controls stay 34px wide",
        ),
    };
    let stated_fill = |r: &NtTheme| {
        r.window
            .title_bar(WindowState::default())
            .stated
            .contains(native_theme::PartStated::FILL)
    };
    let kwin = |r: &NtTheme| {
        r.window.window_icon_rule == Some(native_theme::WindowIconRule::KWinDecoration)
    };
    // The theme the bar's fill is drawn from: the inactive window's while the
    // window is not the active one.
    match inactive.or(native) {
        Some(r) if !stated_fill(r) => info.config(
            "fill",
            "a gradient between title_bar and background, gpui-component's own: the theme the bar is drawn from states no window.title_bar(normal).fill, a scheme colour the reader could not read, and no colour stands in (native_theme_gpui::geometry::title_bar_unmapped and title_bar_inactive_unmapped name it; title_bar.rs, default_title_bar_background)",
        ),
        Some(r) if kwin(r) => info.config(
            "fill",
            "window.title_bar(normal).fill, flat, as KWin's Breeze decoration fills its bar (kde-more.md K1037), which native_theme_gpui::geometry::title_bar gives the bar under window.window_icon_rule KWinDecoration in place of upstream's gradient (title_bar.rs, default_title_bar_background); while the window is not the active one, the fill of the theme resolved for an inactive window, flat too, which native_theme_gpui::geometry::title_bar of that theme gives the bar. A translucent title or caption colour is laid over that fill",
        ),
        Some(_) if inactive.is_some() => info.config(
            "fill",
            "a gradient between window.title_bar(normal).fill of the theme resolved for an inactive window and window.frame(normal).fill, upstream's gradient drawn from the inactive colour, which native_theme_gpui::geometry::title_bar_inactive gives the bar while the window is not the active one, over native_theme_gpui::geometry::title_bar of that theme, which gives the bar that theme's window.title(normal).color (title_bar.rs, default_title_bar_background)",
        ),
        _ => info.not_themeable(
            "fill",
            "a gradient between title_bar and background (title_bar.rs, default_title_bar_background); while the window is not the active one, the same gradient from window.title_bar(normal).fill of the theme resolved for an inactive window, through native_theme_gpui::geometry::title_bar_inactive, where that theme states it",
        ),
    }
}

/// What the application's menus sit in, and so what shows through them.
#[derive(Clone, Copy)]
pub enum MenuHost {
    /// The menu-bar row, under the window manager's frame.
    Row,
    /// The window's own TitleBar, under client-side decorations.
    TitleBar,
}

/// Whether `r` states the window's tools area's fill, which
/// `chrome::tools_area` draws only where stated.
pub(crate) fn tools_area_fill_stated(r: &NtTheme) -> bool {
    crate::chrome::tools_area_paints(r).is_some_and(|paints| paints.fill_stated())
}

/// The menu-bar row (showcase-layout S8), at the top of a window whose frame the window
/// manager draws, filled with the installed 0.8.0 theme `native`'s
/// `menu_bar.bar(NONE).fill` where it states one. `tools` is the theme
/// `chrome::tools_area` draws the window's tools area from, the one resolved
/// for an inactive window while the window is not the active one. `margin`
/// is the installed layout's `layout.container_margin`, which the row
/// borrows, and `own` the showcase's `MENU_BAR_PADDING`.
pub fn menu_bar(
    t: &Theme,
    native: Option<&NtTheme>,
    tools: Option<&NtTheme>,
    margin: Option<Pixels>,
    own: Pixels,
) -> WidgetInfo {
    let sides = match margin {
        Some(m) => format!(
            "left and right {}px, layout.container_margin, borrowed",
            px_text(m.as_f32())
        ),
        None => format!(
            "left and right {}px, MENU_BAR_PADDING, the showcase's own choice rather than a platform's: the theme states no layout.container_margin to borrow either, and the row is the application's own element, with no toolkit default to keep (unstated-sizes spec §3.1)",
            px_text(own.as_f32())
        ),
    };
    let info = WidgetInfo::new("Menu bar");
    let fill = native.map(|r| {
        fill_of(
            &r.menu_bar.bar(WidgetState::NONE),
            "menu_bar.bar(NONE).fill",
        )
    });
    let none = native.is_some_and(|r| {
        r.menu_bar.bar(WidgetState::NONE).fill == native_theme::Paint::None
            && r.menu_bar
                .bar(WidgetState::NONE)
                .stated
                .contains(native_theme::PartStated::FILL)
    });
    let info = match (native, fill, tools) {
        (Some(_), Some(Err(unmapped)), _) => info
            .color(claim("bg (the window's)", "background", t.background, "showcase"))
            .fill_unmapped("bar bg", unmapped),
        (Some(_), _, Some(r))
            if none
                && r.window.tools_area_placement.is_some()
                && !tools_area_fill_stated(r) =>
        {
            info.color(claim("bg (the window's)", "background", t.background, "showcase"))
                .config(
                    "fill",
                    "none of its own: the theme states menu_bar.bar(NONE).fill as none, and the window's tools area under the row is not drawn: the theme states no window.tools_area(normal).fill, and nothing stands in; the window's fill shows (datums decision §16.4)",
                )
        }
        (Some(_), _, Some(r)) if none && r.window.tools_area_placement.is_some() => info
            .colors(stated_claim(
                "bg (the tools area's)",
                "window.tools_area(normal).fill",
                fill_of(
                    &r.window.tools_area(WindowState::default()),
                    "window.tools_area(normal).fill",
                ),
                "showcase",
            ))
            .config(
                "fill",
                "none of its own: the theme states menu_bar.bar(NONE).fill as none, so the window's tools area under the row shows, drawn by chrome::tools_area (datums decision §16.4, kde-more.md K950, K968)",
            ),
        (Some(_), _, _) if none => info
            .color(claim("bg (the window's)", "background", t.background, "showcase"))
            .config(
                "fill",
                "none of its own: the theme states menu_bar.bar(NONE).fill as none, so the window's fill shows through (datums decision §16.4)",
            ),
        (Some(r), Some(Ok(Some(_))), _) => info
            .colors(stated_claim(
                "bg",
                "menu_bar.bar(NONE).fill",
                fill_of(&r.menu_bar.bar(WidgetState::NONE), "menu_bar.bar(NONE).fill"),
                "showcase",
            ))
            .config(
                "fill",
                "menu_bar.bar(NONE).fill, the menu bar's own fill (platform-facts §2.6)",
            ),
        (Some(_), _, _) => info
            .color(claim("bg (the window's)", "background", t.background, "showcase"))
            .config(
                "fill",
                "none of its own: the theme states no menu_bar.bar(NONE).fill, and the row is the application's own element, with no toolkit fill to keep, so the view's background shows through",
            ),
        (None, _, _) => info
            .color(claim("bg (the window's)", "background", t.background, "showcase"))
            .not_themeable(
                "fill",
                "none of its own: the view's background, which the showcase paints under the whole window, shows through",
            ),
    };
    #[cfg(feature = "widgets")]
    let info = info
        .colors(edge_claim(
            "line",
            "menu_bar.bar(NONE).stroke.color",
            native.and_then(|r| stroke_color_of(&r.menu_bar.bar(WidgetState::NONE))),
            native.and_then(|r| {
                let bar = r.menu_bar.bar(WidgetState::NONE);
                native_theme_gpui::widgets::stroke_sides_of(&bar, "menu_bar.bar(NONE)")
                    .ok()?
                    .into_iter()
                    .flatten()
                    .map(|(_, width)| width)
                    .max_by(f32::total_cmp)
            }),
            "showcase",
        ))
        .config(
            "line",
            "menu_bar.bar(NONE).stroke where the theme states one, along the row and outside the titles, its width the row's room there (adwaita: 1px below the titles, gnome-black-box.md GN-48; widgets::PartFrame)",
        );
    info.not_themeable(
            "widget",
            "gpui-component has no menu-bar row, so this row is the application's own h_flex around its menus, filled as the model's menu_bar.bar (platform-facts §2.6)",
        )
        .not_themeable(
            "inset",
            "a side of menu_bar.bar(NONE)'s padding the theme leaves unstated borrows layout.container_margin, the padding inside containers, so the menus start where the toolbar's buttons do wherever toolbar.bar(NONE) states no left padding of its own: the showcase's choice",
        )
        .instance("window", menu_row_window(std::env::consts::OS))
        .instance(
            "padding",
            format!("{sides}; top and bottom none: the menu titles set the row's height"),
        )
}

/// The application's menus as the showcase draws them (showcase-app spec §2.2), in
/// `host`: their titles, and the popups they open, in `native`'s menu theme
/// where a native theme is installed (`demo::app_menus`).
#[cfg(feature = "widgets")]
pub fn app_menus(t: &Theme, host: MenuHost, native: Option<&NtTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("Menus").variant("native_theme_gpui::widgets::MenuBar");
    widget_menu(info, t, native, false)
        .config(
            "titles",
            "menu_bar.item(state) and menu_bar.item_label(state): at rest, under the pointer, and OPEN while its menu is open, under the pointer too; where the theme states no fill, line, corners or text colour of a title in any state, a menu row's, menu.item(state) and menu.item_label(state), instead; where the one it takes states no fill under the pointer or open, gpui-component's own ghost Button's: accent lettered accent_foreground under the pointer, at half its opacity in a dark theme, and secondary_active open, lettered as a menu row at rest in a row's look, else secondary_foreground; menu_bar.item_gap apart (widgets/menu.rs, MenuBar)",
        )
        .instance(
            "keyboard",
            match native.and_then(|r| r.menu.interaction) {
                Some(MenuInteraction::GtkPopoverMenu) => "as GtkPopoverMenu and its bar, the first item highlighted as it opens: Up and Down (Tab and Shift+Tab alike) move between the items, wrapping; Home, End, Page Up and Page Down scroll a long menu and leave the item; Enter and Space run the item, or open its submenu, at the key's press, and a marked letter runs its item; Right opens a submenu, Left closes it, Left and Right else move to the neighbouring menu; Escape closes every level, the focus on the title; an item runs at the release of any button whose press began on it; F10 gives the first title the focus, where Down, Up, Enter and Space open its menu and Left and Right go round the titles; an open menu keeps every other key but a shortcut (gnome-rows.md GN-89.15 to GN-89.24; widgets/menu.rs, Menu, MenuBar)",
                Some(MenuInteraction::NsMenu) => "as NSMenu, no item highlighted as it opens: Down and Up move between the items and stop at the ends, a letter goes to the first item that begins with it, Enter runs the highlighted one, Right opens a submenu, Left closes it, Left and Right else move to the neighbouring menu, Escape closes the menu; an open menu keeps every other key but a shortcut (macos-rows.md F2I-11.1 to F2I-11.4; widgets/menu.rs, Menu, MenuBar)",
                Some(MenuInteraction::WinUiMenuFlyout) => "as MenuFlyout and MenuBar: Up and Down move between the items, wrapping; Enter and Space run the focused one at their release and open a submenu at the press; Right opens a submenu, Left and Escape close one level, Left and Right else move to the neighbouring menu; the bar is one Tab stop, whose title with the focus opens its menu by Down, Enter and Space, an empty one nothing; an open menu keeps every other key but a shortcut (windows.md E50 to E55, E116; widgets/menu.rs, Menu, MenuBar)",
                _ => "as QMenu and QMenuBar under Breeze: Up and Down (Tab and Shift+Tab alike) move between the items over the separators, wrapping; Home and End go to the first and the last; Page Up and Page Down move by a view in a menu that scrolls; Enter runs the highlighted one, or highlights the first where none is; Space does nothing; Left and Right move to the neighbouring menu, or out of and into a submenu; Escape closes the menu and hands the focus back, the bar keeping no title current; one row is highlighted at a time, so an open submenu's is at rest while the pointer is on another (widgets/menu.rs, Menu, MenuBar)",
            },
        )
        .not_themeable(
            "fill",
            match host {
                MenuHost::Row if native.is_some() => "none behind the titles: the row's, menu_bar.bar(NONE).fill where the theme states one, shows through, as the row draws it, and the bar's line, round its own padding too (MenuBar::unfilled; platform-facts §2.6, §2.13)",
                MenuHost::Row => "none behind the titles: the window's background shows through, as no native theme is installed",
                MenuHost::TitleBar => "none behind the titles: the title bar's fill shows through (MenuBar::unfilled); the model's menu-bar fill, menu_bar.bar(NONE).fill, applies to the menu-bar row (platform-facts §2.6, §2.13)",
            },
        )
        .instance(
            "menus",
            "File, View, Theme and Help, built from the application's gpui::Menus (MenuBar::new); each item runs a gpui action, and where the item has a key binding it shows it, and the binding runs the same action",
        )
        .instance(
            "mnemonics",
            "each title and row written with a letter marked by hand as a KDE application writes its labels, &File, B&uttons, the titles' letters apart and each menu's rows' letters apart (chrome::marked), and read so (MenuBar::mnemonics): shown without the &; where the theme states a mnemonic mode (kde-breeze), Alt and a title's letter opens its menu and a row's letter in an open menu runs it (fonts::mnemonic_in_window, mnemonic_in_open_menu; kde-more.md K171, K580); while Alt is held, after typography.mnemonic_delay_ms where stated, the line under the letter shows, antialiased under a title and solid under a row (mnemonic::line_under, fonts::qt_mnemonic_line; K593, K612, K613), or as gpui underlines text where the theme states no typography.mnemonic_line; the window's outer element hears Alt (widgets::mnemonic_line_root)",
        )
}

/// `info`, the menus' Widget Info, with what the titles' colours are where
/// `native`, the installed 0.8.0 theme, or `inactive`, the one resolved for
/// an inactive window, leaves them unstated
/// (`native_theme_gpui::widgets::menu_bar_title_unmapped`), and the theme
/// an inactive window's bar is drawn from.
#[cfg(feature = "widgets")]
pub fn menu_titles_unread(
    info: WidgetInfo,
    native: Option<&NtTheme>,
    inactive: Option<&NtTheme>,
) -> WidgetInfo {
    let Some(native) = native else {
        return info;
    };
    let homes = |r: &NtTheme| {
        native_theme_gpui::widgets::menu_bar_title_unmapped(r)
            .iter()
            .map(native_theme_gpui::Unmapped::home)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let active = homes(native);
    let info = if active.is_empty() {
        info
    } else {
        info.config(
            "unread title colours",
            format!(
                "the colour a title inherits at {active}: the theme states no value there (core leaves it so where it could not read the Header text), and no colour stands in (native_theme_gpui::widgets::menu_bar_title_unmapped names them)"
            ),
        )
    };
    let Some(inactive) = inactive else {
        return info.config(
            "inactive window",
            "the installed theme's titles: no theme resolved for an inactive window is given (MenuBar::inactive)",
        );
    };
    let unread = homes(inactive);
    info.config(
        "inactive window",
        if unread.is_empty() {
            "the bar drawn from the theme resolved for an inactive window, its titles in that theme's menu_bar.item_label colours (MenuBar::inactive)".to_string()
        } else {
            format!(
                "the bar drawn from the theme resolved for an inactive window (MenuBar::inactive), whose titles take the colour they inherit at {unread}: that theme states no value there (core leaves it so where it could not read the inactive Header text, or where that differs from the active one), and no colour stands in, the active window's neither (native_theme_gpui::widgets::menu_bar_title_unmapped names them)"
            )
        },
    )
}

/// The application's menus as the showcase draws them without `widgets`
/// (showcase-app spec §2.2), in `host`: their titles, and the popups they
/// open, in `native`'s menu theme where a native theme is installed
/// (`demo::app_menus`).
#[cfg(not(feature = "widgets"))]
pub fn app_menus(t: &Theme, host: MenuHost, native: Option<&NtTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("Menus").variant("drawn by the showcase");
    let info = match native {
        Some(r) => menu_look(info, t, r),
        None => info
            .color(claim(
                "menu bg",
                "popover",
                t.popover,
                "gpui-component/styled.rs:324",
            ))
            .color(claim("hovered item", "accent", t.accent, "showcase"))
            .color(claim("menu separator", "border", t.border, "showcase"))
            .not_themeable(
                "menu shadow",
                "popover_style's ring and shadow, the popover's own (styled.rs, popover_style)",
            )
            .not_themeable(
                "font",
                "text_sm, a rem step, and upstream's look: no native theme is installed",
            ),
    };
    info.not_themeable(
        "widget",
        "the showcase's own titles, each opening the showcase's own popup under it as upstream's AppMenu places its menu: upstream's AppMenuBar builds its titles as Small ghost Buttons and its menus as PopupMenus, which set text_sm, a rounded hover in accent and the popover fill on themselves (menu/app_menu_bar.rs, AppMenu::render; menu/popup_menu.rs, PopupMenu::render_item), so menu.item_label's font, the rectangular items and menu.panel's fill would not reach them",
    )
    .instance(
        "keyboard",
        "as the AppMenuBar and its PopupMenus answer it (menu/app_menu_bar.rs, AppMenuBar; menu/popup_menu.rs, PopupMenu): with a menu open, Left and Right move to the neighbouring menu, Up and Down between its items, Enter runs the highlighted one and Escape closes the menu, handing the focus back",
    )
    .not_themeable(
        "fill",
        match host {
            MenuHost::Row if native.is_some() => "none behind the titles: the menu bar's, menu_bar.bar(NONE).fill where the theme states one, shows through (platform-facts §2.6, §2.13)",
            MenuHost::Row => "none behind the titles: the window's background shows through, as no native theme is installed",
            MenuHost::TitleBar => "none behind the titles: the title bar's fill shows through, as the showcase does not repaint under them; the model's menu-bar fill, menu_bar.bar(NONE).fill, applies to the menu-bar row (platform-facts §2.6, §2.13)",
        },
    )
    .instance(
        "menus",
        "File, View, Theme and Help; each item runs a gpui action, and where the item has a key binding it shows it, and the binding runs the same action",
    )
}

/// The padding sides `sides` states (top, right, bottom, left, as
/// `native_theme_gpui::padding_of` gives them), each as `<home>.padding.<side>, <v>px`,
/// joined; `None` where it states none.
#[cfg(not(feature = "widgets"))]
fn stated_sides(home: &str, sides: [Option<f32>; 4]) -> Option<String> {
    let [top, right, bottom, left] = sides;
    let named: Vec<String> = [
        ("top", top),
        ("right", right),
        ("bottom", bottom),
        ("left", left),
    ]
    .into_iter()
    .filter_map(|(side, v)| v.map(|v| format!("{home}.padding.{side}, {}px", px_text(v))))
    .collect();
    (!named.is_empty()).then(|| named.join(", "))
}

/// Where a hovered menu row's text is from (`demo::menu_hover_of`): the
/// colour a rule states for `menu.item_label(HOVER)`; over a hover fill a
/// rule states, the text at rest; else gpui-component's `accent_foreground`.
#[cfg(not(feature = "widgets"))]
#[derive(Clone, Copy)]
pub(super) enum HoverText {
    Stated,
    AtRest,
    Accent,
}

/// What the menus painted in the menu look the installed 0.8.0 theme `r`
/// states (`demo::MenuLook::of`) claim and say.
#[cfg(not(feature = "widgets"))]
fn menu_look(info: WidgetInfo, t: &Theme, r: &NtTheme) -> WidgetInfo {
    let (m, bar) = (&r.menu, &r.menu_bar);
    let hovered = m.item(WidgetState::HOVER);
    let rest = m.item(WidgetState::NONE);
    let panel = m.panel(WidgetState::NONE);
    let bar_hover = drawn_state_fill(&bar.item(WidgetState::HOVER));
    let bar_open =
        native_theme_gpui::state_fill_of(&bar.item(WidgetState::OPEN), "menu_bar.item(OPEN).fill");
    let bar_hover_text =
        native_theme_gpui::state_text_color_of(&bar.item_label(WidgetState::HOVER));
    let bar_open_text = native_theme_gpui::state_text_color_of(&bar.item_label(WidgetState::OPEN));
    let edge = native_theme_gpui::state_stroke_color_of(&hovered);
    let edge_width = stroke_width_of(&hovered).filter(|width| *width > 0.0);
    let active = drawn_state_fill(&m.item(WidgetState::PRESSED));
    let active_text = native_theme_gpui::state_text_color_of(&m.item_label(WidgetState::PRESSED));
    let look = crate::demo::MenuLook::of(r, t);
    let rows = look.rows();
    // Which titles the item's hover colours still reach: a title takes the
    // bar's hover colours under the pointer, else those; while open, the
    // bar's open ones, else gpui-component's own open title
    // (demo::MenuLook).
    let title_stated = text_color_of(&r.menu_bar.item_label(WidgetState::NONE)).is_some();
    let info = info.colors(stated_claim(
        "title text",
        "menu_bar.item_label(NONE).color",
        text_color_of(&r.menu_bar.item_label(WidgetState::NONE)),
        "showcase",
    ));
    let info = match text_color_of(&r.menu.item_label(WidgetState::NONE)) {
        Some(_) if title_stated => info.colors(stated_claim(
            "item text",
            "menu.item_label(NONE).color",
            text_color_of(&r.menu.item_label(WidgetState::NONE)),
            "showcase",
        )),
        Some(_) => info.colors(stated_claim(
            "title and item text",
            "menu.item_label(NONE).color",
            text_color_of(&r.menu.item_label(WidgetState::NONE)),
            "showcase",
        )),
        None if title_stated => info.color(claim(
            "item text, none stated: the popup's own",
            "popover_foreground",
            t.popover_foreground,
            "gpui-component/styled.rs:325",
        )),
        None => info
            .color(claim(
                "item text, none stated: the popup's own",
                "popover_foreground",
                t.popover_foreground,
                "gpui-component/styled.rs:325",
            ))
            .not_themeable(
                "title text",
                "the menu bar's own: the theme states neither menu_bar.item_label(NONE).color nor menu.item_label(NONE).color",
            ),
    };
    let info = info.instance(
        "inactive window",
        "a title at rest is lettered in menu_bar.item_label(NONE).color of the theme resolved for an inactive window, where it states one (support::inactive), and the row behind it filled by that theme's menu_bar.bar(NONE).fill",
    );
    // A hovered item's fill and text where a rule states them for the hover
    // state, else what gpui-component paints, the accent the connector
    // writes (demo::menu_hover_of).
    let hover_fill = state_fill_of(&hovered, "menu.item(HOVER).fill");
    let hover_stated = matches!(hover_fill, Ok(Some(_)));
    let info = info.fill_read("hovered item", &hover_fill);
    let hover_text_from = match (
        state_text_color_of(&m.item_label(WidgetState::HOVER)).is_some(),
        hover_stated,
    ) {
        (true, _) => HoverText::Stated,
        (false, true) => HoverText::AtRest,
        (false, false) => HoverText::Accent,
    };
    let info = match (bar_hover, hover_fill) {
        (None, Ok(Some(_))) => info.colors(stated_claim(
            "hovered title, hovered item",
            "menu.item(HOVER).fill",
            state_fill_of(&r.menu.item(WidgetState::HOVER), "menu.item(HOVER).fill"),
            "showcase",
        )),
        (None, Ok(None)) => info.color(claim(
            "hovered title, hovered item, none stated: gpui-component's own",
            "accent",
            t.accent,
            "showcase",
        )),
        (None, Err(_)) => info.color(claim(
            "hovered title, hovered item, gpui-component's own",
            "accent",
            t.accent,
            "showcase",
        )),
        (Some(_), Ok(Some(_))) => info.colors(stated_claim(
            "hovered item",
            "menu.item(HOVER).fill",
            state_fill_of(&r.menu.item(WidgetState::HOVER), "menu.item(HOVER).fill"),
            "showcase",
        )),
        (Some(_), Ok(None)) => info.color(claim(
            "hovered item, none stated: gpui-component's own",
            "accent",
            t.accent,
            "showcase",
        )),
        (Some(_), Err(_)) => info.color(claim(
            "hovered item, gpui-component's own",
            "accent",
            t.accent,
            "showcase",
        )),
    };
    let info = match (bar_hover_text, hover_text_from) {
        (None, HoverText::Stated) => info.colors(stated_claim(
            "a hovered title's text, a hovered item's",
            "menu.item_label(HOVER).color",
            state_text_color_of(&r.menu.item_label(WidgetState::HOVER)),
            "showcase",
        )),
        (None, HoverText::AtRest) => info.colors(stated_claim(
            "a hovered title's text, a hovered item's, none stated over the stated hover fill: the text at rest",
            "menu.item_label(NONE).color",
            text_color_of(&r.menu.item_label(WidgetState::NONE)),
            "showcase",
        )),
        (None, HoverText::Accent) => info.color(claim(
            "a hovered title's text, a hovered item's, none stated: gpui-component's own",
            "accent_foreground",
            t.accent_foreground,
            "showcase",
        )),
        (Some(_), HoverText::Stated) => info.colors(stated_claim(
            "a hovered item's text",
            "menu.item_label(HOVER).color",
            state_text_color_of(&r.menu.item_label(WidgetState::HOVER)),
            "showcase",
        )),
        (Some(_), HoverText::AtRest) => info.colors(stated_claim(
            "a hovered item's text, none stated over the stated hover fill: the text at rest",
            "menu.item_label(NONE).color",
            text_color_of(&r.menu.item_label(WidgetState::NONE)),
            "showcase",
        )),
        (Some(_), HoverText::Accent) => info.color(claim(
            "a hovered item's text, none stated: gpui-component's own",
            "accent_foreground",
            t.accent_foreground,
            "showcase",
        )),
    };
    // An open title where the bar states no open look is gpui-component's
    // own, a selected Ghost button: its fill secondary_active, its text the
    // title's at rest (demo::MenuLook).
    let info = match bar_open {
        Ok(Some(_)) | Err(_) => info.colors(
            stated_claim(
                "open title",
                "menu_bar.item(OPEN).fill",
                state_fill_of(
                    &r.menu_bar.item(WidgetState::OPEN),
                    "menu_bar.item(OPEN).fill",
                ),
                "showcase",
            )
            .or_own(claim(
                "open title, gpui-component's own selected Ghost",
                "secondary_active",
                t.secondary_active,
                "gpui-component/button/button.rs:1442",
            )),
        ),
        Ok(None) => info.color(claim(
            "open title, none stated: gpui-component's own selected Ghost",
            "secondary_active",
            t.secondary_active,
            "gpui-component/button/button.rs:1442",
        )),
    };
    let info = match (bar_open_text, text_color_of(&m.item_label(WidgetState::NONE))) {
        (Some(_), _) => info.colors(stated_claim(
            "open title's text",
            "menu_bar.item_label(OPEN).color",
            state_text_color_of(&r.menu_bar.item_label(WidgetState::OPEN)),
            "showcase",
        )),
        (None, _) if title_stated => info.colors(stated_claim(
            "open title's text, none stated: the title's at rest",
            "menu_bar.item_label(NONE).color",
            text_color_of(&r.menu_bar.item_label(WidgetState::NONE)),
            "showcase",
        )),
        (None, Some(_)) => info.colors(stated_claim(
            "open title's text, none stated: the title's at rest",
            "menu.item_label(NONE).color",
            text_color_of(&r.menu.item_label(WidgetState::NONE)),
            "showcase",
        )),
        (None, None) => info.not_themeable(
            "open title text",
            "the title's at rest, the menu bar's own: the theme states neither menu_bar.item_label(OPEN).color nor menu.item_label(NONE).color",
        ),
    };
    let info = info
        .colors(stated_claim(
            "hovered title",
            "menu_bar.item(HOVER).fill",
            state_fill_of(
                &r.menu_bar.item(WidgetState::HOVER),
                "menu_bar.item(HOVER).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "hovered title's text",
            "menu_bar.item_label(HOVER).color",
            state_text_color_of(&r.menu_bar.item_label(WidgetState::HOVER)),
            "showcase",
        ))
        .colors(edge_claim(
            "hovered item edge",
            "menu.item(HOVER).stroke.color",
            state_stroke_color_of(&r.menu.item(WidgetState::HOVER)),
            edge_width,
            "showcase",
        ))
        .colors(stated_claim(
            "pressed item",
            "menu.item(PRESSED).fill",
            state_fill_of(
                &r.menu.item(WidgetState::PRESSED),
                "menu.item(PRESSED).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "pressed item text",
            "menu.item_label(PRESSED).color",
            state_text_color_of(&r.menu.item_label(WidgetState::PRESSED)),
            "showcase",
        ));
    let info = match (active, active_text) {
        (None, None) => info,
        (Some(_), _) => info.config("pressed item", "the fill a rule states for menu.item(PRESSED), asked of the pressed state alone (0.8.0 spec §2, from_state), while the mouse button is held on an item, and the colour one states for menu.item_label(PRESSED), else the hover text"),
        (None, Some(_)) => info.config("pressed item", "the hover fill, lettered in the colour a rule states for menu.item_label(PRESSED) while the mouse button is held on an item: no rule states a fill for menu.item(PRESSED)"),
    };
    let pressed_edge = crate::demo::menu_pressed_edge(&m.item(WidgetState::PRESSED));
    let info = info.colors(edge_claim(
        "pressed item edge",
        "menu.item(PRESSED).stroke.color",
        state_stroke_color_of(&r.menu.item(WidgetState::PRESSED)),
        pressed_edge.map(|(_, width)| width.as_f32()),
        "showcase",
    ));
    let info = pressed_menu_edge(
        info,
        pressed_edge,
        edge.is_some() && edge_width.is_some(),
        &m.item(WidgetState::PRESSED),
    );
    let info = match (edge, edge_width) {
        (Some(_), Some(width)) => info.config("hovered item edge", format!("the stroke a rule states for menu.item(HOVER), {}px, a box over the highlighted item, its padding included, so nothing moves, rounded as the highlight", px_text(width))),
        (Some(_), None) => info.config("hovered item edge", "none: the stroke a rule states for menu.item(HOVER) is 0 wide"),
        (None, _) => hovered_menu_edge_unmapped(info, &hovered),
    };
    let info = match stated_sides(
        "menu_bar.item(NONE)",
        native_theme_gpui::padding_of(&bar.item(WidgetState::NONE)),
    ) {
        Some(sides) => info.config(
            "title padding",
            format!("{sides} of each title, over menu.item(NONE)'s sides"),
        ),
        None => info,
    };
    let radius = rows.frame_radius.0.as_f32();
    let info = match rows.frame_width {
        (_, None) => info.not_themeable(
            "menu edge",
            format!("popover_style's ring, foreground at 10% inside its shadow (styled.rs, popover_ring), rounded {}px: neither menu.panel(NONE) nor popover.panel states a stroke width", px_text(radius)),
        ),
        (width, Some(from)) => {
            let width = width.as_f32();
            let (home, edge) = match from {
                crate::demo::FrameFrom::Menu => (
                    "menu.panel(NONE)",
                    edge_claim(
                        "menu edge",
                        "menu.panel(NONE).stroke.color",
                        stroke_color_of(&r.menu.panel(WidgetState::NONE)),
                        Some(width),
                        "showcase",
                    ),
                ),
                crate::demo::FrameFrom::Popover => (
                    "popover.panel",
                    edge_claim(
                        "menu edge",
                        "popover.panel.stroke.color",
                        stroke_color_of(&r.popover.panel),
                        Some(width),
                        "showcase",
                    ),
                ),
            };
            info.colors(edge)
                .config("menu edge", if width > 0.0 {
                    format!("{home}'s stroke, {}px, rounded {}px (platform-facts §2.6: a menu's popup border is §2.16's; the popover's where the menu's panel states none)", px_text(width), px_text(radius))
                } else {
                    format!("none: {home}'s stroke is 0 wide; the popup is still rounded {}px (platform-facts §2.6: a menu's popup border is §2.16's)", px_text(radius))
                })
        }
    };
    let [top, _, bottom, _] = native_theme_gpui::padding_of(&rest);
    let [panel_top, _, panel_bottom, _] = native_theme_gpui::padding_of(&panel);
    let info = match fill_of(&panel, "menu.panel(NONE).fill") {
        Ok(Some(_)) | Err(_) => info.colors(
            stated_claim(
                "menu bg",
                "menu.panel(NONE).fill",
                fill_of(&r.menu.panel(WidgetState::NONE), "menu.panel(NONE).fill"),
                "showcase",
            )
            .or_own(claim(
                "menu bg, the popup's own",
                "popover",
                t.popover,
                "gpui-component/styled.rs:324",
            )),
        ),
        Ok(None) => info.color(claim(
            "menu bg, none stated: the popup's own",
            "popover",
            t.popover,
            "gpui-component/styled.rs:324",
        )),
    };
    let info = match fill_of(&m.separator(WidgetState::NONE), "menu.separator(NONE).fill") {
        Ok(Some(_)) | Err(_) => info.colors(
            stated_claim(
                "menu separator",
                "menu.separator(NONE).fill",
                fill_of(
                    &r.menu.separator(WidgetState::NONE),
                    "menu.separator(NONE).fill",
                ),
                "showcase",
            )
            .or_own(claim(
                "menu separator, gpui-component's own",
                "border",
                t.border,
                "showcase",
            )),
        ),
        Ok(None) => info.color(claim(
            "menu separator, none stated",
            "border",
            t.border,
            "showcase",
        )),
    };
    let font = match native_theme_gpui::geometry::menu_item(r) {
        Ok(_) => format!(
            "menu.item_label(NONE): {}, on the titles and the items, as native_theme_gpui::geometry::menu_item sets it",
            super::drawn_font(
                &m.item_label(WidgetState::NONE),
                super::LINE_AT_THE_MULTIPLIER
            )
        ),
        Err(unmapped) => format!(
            "text_sm, a rem step, upstream's (menu/popup_menu.rs, PopupMenu::render_item), on the titles and the items, which are MENU_ROW_HEIGHT tall where no top or bottom padding is stated: the theme states no value gpui can take at {}",
            unmapped.home()
        ),
    };
    let shadow = match (rows.frame_width.1, r.popover.panel.stated.contains(native_theme::PartStated::SHADOWS), crate::demo::menu_popup_shadow(&r.popover.panel, super::stated(r.colors.shadow))) {
        (None, _, _) => "popover_style's ring and shadow, the popover's own (styled.rs, popover_style): the ring is the popup's edge where neither panel states a stroke width".to_string(),
        (Some(_), _, Err(home)) => format!("popover_style's ring and shadow, the popover's own (styled.rs, popover_style): the theme states shadow layers at {home}, which gpui cannot take"),
        (Some(_), true, Ok(_)) => "none: popover.panel states no shadows".to_string(),
        (Some(_), false, Ok(_)) => "upstream's popover_shadow, two layers (gpui-component/styled.rs, popover_shadow), in colors.shadow: the theme states no popover.panel.shadows (0.8.0 spec §10, rule 0), and popover_style's ring gives way to the frame".to_string(),
    };
    info.config("font", font)
        .config("highlight", match radius_of(&rest) {
            Some(radius) => format!("rounded by menu.item(NONE).corners, {}px (platform-facts §2.6: the items are rectangular where it is 0)", px_text(radius)),
            None => "gpui-component's own rounding, the theme's radius less 0.25rem, 0 at least: the theme states no menu.item(NONE).corners gpui can take (native-theme-gpui/widgets/menu.rs, RowParts; menu/popup_menu.rs, PopupMenu::render)".to_string(),
        })
        .config("padding", format!("menu.item(NONE)'s stated padding sides on each title and item, an item's through native_theme_gpui::geometry::menu_item; on a side left unstated, upstream's own: a title's px_1p5 / py_0p5, and an item's {} at the sides (MENU_ROW_PADDING_X) and nothing above or below, its height the item-height line's (menu/app_menu_bar.rs, AppMenu::render; menu/popup_menu.rs, PopupMenu::render_item)", super::rems_text(crate::demo::MENU_ROW_PADDING_X, t)))
        .config("item height", match (rest.max_size[1], rest.min_size[1]) {
            (Some(h), _) => format!("menu.item(NONE).max_size[1], {}px, by native_theme_gpui::geometry::menu_item's control-height rule: the height at a text scale of 1 or less, a minimum with an automatic height above 1", px_text(h)),
            (None, Some(least)) => format!("at least menu.item(NONE).min_size[1], {}px, by native_theme_gpui::geometry::menu_item: the font's line and menu.item(NONE)'s padding where they are taller (platform-facts §2.6)", px_text(least)),
            (None, None) if top.is_none() && bottom.is_none() => format!("{}, upstream's PopupMenu row (menu/popup_menu.rs, PopupMenu::render_item), by the connector's control-height rule: the height at a text scale of 1 or less, a minimum with an automatic height above 1; the theme states neither a size of menu.item(NONE) nor a top or bottom padding", super::rems_text(crate::demo::MENU_ROW_HEIGHT, t)),
            (None, None) => "the font's line and menu.item(NONE)'s padding: the theme states no size of menu.item(NONE), the item sizes to its font (platform-facts §2.6)".to_string(),
        })
        .config("menu inset", {
            let rows = if panel_top.is_some() || panel_bottom.is_some() {
                "the items touching".to_string()
            } else {
                format!("the items {} apart, upstream's gap_y_0p5 (MENU_POPUP_ROW_GAP; menu/popup_menu.rs, PopupMenu::render)", super::rems_text(crate::demo::MENU_POPUP_ROW_GAP, t))
            };
            match stated_sides("menu.panel(NONE)", native_theme_gpui::padding_of(&panel)) {
                None => format!("popover.panel's stated padding sides round the items, upstream's p_1 on an unstated side (menu/popup_menu.rs, PopupMenu::render); {rows}"),
                Some(sides) => format!("{sides} inside the frame's line, over popover.panel's padding sides; {rows}"),
            }
        })
        .config("menu shadow", shadow)
        .config("menu separator", match m.separator(WidgetState::NONE).min_size[1] {
            Some(thick) => format!("menu.separator(NONE).min_size[1], {}px, one device pixel at least (native-theme-gpui/widgets/menu.rs, line_height)", px_text(thick)),
            None => format!("separator.thickness, {}px, one device pixel at least: the theme states no menu.separator(NONE).min_size[1] (native-theme-gpui/widgets/menu.rs, line_height)", px_text(r.separator.thickness)),
        })
}

/// How long a menu or a drop-down's list stands after a click on one of its
/// rows (widgets/popup.rs, `Linger`).
#[cfg(feature = "widgets")]
pub(super) fn lingers(r: &NtTheme) -> String {
    match r.timings.menu_linger_ms {
        Some(ms) => format!(
            "what was clicked runs at once; the panel stands {ms}ms, timings.menu_linger_ms, hearing nothing, and then goes (native-theme-gpui/widgets/popup.rs, Linger)"
        ),
        None => "what was clicked runs and the panel goes at once: the theme states no timings.menu_linger_ms".to_string(),
    }
}

/// What a menu `native_theme_gpui::widgets::Menu` draws paints under the
/// installed 0.8.0 theme `native`, home by home (widgets/menu.rs,
/// `MenuLook::of`), or in gpui-component's tokens where none is installed
/// or it states what gpui cannot draw (`Skin::Kit`).
#[cfg(feature = "widgets")]
pub(super) fn widget_menu(
    info: WidgetInfo,
    t: &Theme,
    native: Option<&NtTheme>,
    danger: bool,
) -> WidgetInfo {
    let look = native.map(|r| native_theme_gpui::widgets::MenuLook::of(r).map(|_| r));
    let Some(Ok(r)) = look else {
        let info = if danger {
            info.color(claim(
                "danger item text",
                "danger",
                t.danger,
                "native-theme-gpui/widgets/menu.rs:3973",
            ))
            .color(claim(
                "danger item, hovered",
                "danger",
                t.danger.opacity(0.12),
                "native-theme-gpui/widgets/menu.rs:3980",
            ))
        } else {
            info
        };
        return info
            .color(claim("menu bg", "popover", t.popover, "gpui-component/styled.rs:324"))
            .color(claim(
                "menu edge ring, at 10%",
                "foreground",
                t.foreground.alpha(0.1),
                "gpui-component/styled.rs:155",
            ))
            .color(claim(
                "menu item text",
                "popover_foreground",
                t.popover_foreground,
                "native-theme-gpui/widgets/menu.rs:3977",
            ))
            .color(claim("menu item hover", "accent", t.accent, "native-theme-gpui/widgets/menu.rs:3981"))
            .config(
                "panel",
                "as gpui-component's PopupMenu: its ring and shadow, no line, 0.25rem of padding, the rows 0.125rem apart and rounded 0.25rem less than the panel, a separator a row 2px high with a 1px line of border along its foot (gpui-component/styled.rs, popover_style; menu/popup_menu.rs, PopupMenu::render and render_item)",
            )
            .config(
                "look",
                match look {
                    Some(Err(e)) => format!("gpui-component's tokens, as the whole menu is: {e} (widgets/menu.rs, Skin::Kit)"),
                    _ => "gpui-component's tokens: no native theme is installed (widgets/menu.rs, Skin::Kit)".to_string(),
                },
            );
    };
    let m = &r.menu;
    let info = if matches!(
        fill_of(&m.panel(WidgetState::NONE), "menu.panel(NONE).fill"),
        Ok(Some(_))
    ) {
        info.colors(stated_claim(
            "menu bg",
            "menu.panel(NONE).fill",
            fill_of(&r.menu.panel(WidgetState::NONE), "menu.panel(NONE).fill"),
            "showcase",
        ))
    } else {
        info.colors(stated_claim(
            "menu bg",
            "popover.panel.fill",
            fill_of(&r.popover.panel, "popover.panel.fill"),
            "showcase",
        ))
    };
    let info = info.config("after a click on an item", lingers(r));
    let info = match (danger, m.is_native()) {
        (false, _) => info,
        (true, true) => info.config(
            "danger row",
            "drawn as any other row: the theme's menu is the platform's, whose menus have no such look (Qt's QMenu, Breeze)",
        ),
        (true, false) => info
            .color(claim(
                "danger item text",
                "danger",
                t.danger,
                "native-theme-gpui/widgets/menu.rs:3732",
            ))
            .color(claim(
                "danger item, hovered",
                "danger",
                t.danger.opacity(0.12),
                "native-theme-gpui/widgets/menu.rs:3816",
            ))
            .config(
                "danger row",
                "in the theme's danger role as gpui-component's PopupMenu draws it: its text in danger, its highlighted fill danger at 12% (menu/menu_item.rs, MenuItemElement::render)",
            ),
    };
    info.colors(stated_claim(
        "menu item text",
        "menu.item_label(NONE).color",
        text_color_of(&r.menu.item_label(WidgetState::NONE)),
        "showcase",
    ))
    .colors(stated_claim(
        "menu item hover",
        "menu.item(HOVER).fill",
        state_fill_of(&r.menu.item(WidgetState::HOVER), "menu.item(HOVER).fill"),
        "showcase",
    ))
    .colors(stated_claim(
        "menu separator",
        "menu.separator(NONE).fill",
        fill_of(&r.menu.separator(WidgetState::NONE), "menu.separator(NONE).fill"),
        "showcase",
    ))
    .config(
        "panel",
        "menu.panel(NONE) property by property over popover.panel: its fill, line, corners, padding and shadows, the popover's where the menu states none (widgets/menu.rs, panel_of), and where neither does, gpui-component's own popover shadow, its ring too for a line neither states (widgets/shadows.rs, menu), and 0.25rem of padding, upstream's p_1",
    )
    .config(
        "rows",
        "menu.item(state) in one frame per row, at rest, highlighted by the pointer or a key (HOVER), pressed and disabled; the text in menu.item_label(state)'s font and colour, a shortcut in menu.shortcut(state), or as the text where the theme states no colour of it, a submenu's arrow menu.submenu_arrow_shape, else marks.arrow, at menu.submenu_arrow(state), a checked item's mark menu.check_shape, else marks.check, a bare one at menu.check(state)'s size, stroke width and colour, else the check box's mark's size and stroke width in the text's colour; a highlight whose corners the theme does not state rounded as gpui-component's (widgets/menu.rs, RowParts); a row whose height and padding above and below the theme all leaves unstated gpui-component's 1.625rem high, at least that at a text scale above 1; the rows touching where menu.panel(NONE) states a padding above or below them, else 0.125rem apart, upstream's gap_y_0p5",
    )
    .config(
        "font",
        format!(
            "menu.item_label(NONE): {}, on the titles and the items (widgets/menu.rs, MenuLook::of)",
            super::drawn_font(
                &m.item_label(WidgetState::NONE),
                super::LINE_AT_THE_MULTIPLIER
            )
        ),
    )
    .config(
        "separator",
        "menu.separator(NONE)'s fill as a line menu.separator(NONE).min_size[1] thick, else separator.thickness, its margins round it",
    )
}

/// What every `PopupMenu` the showcase opens paints -- the Overlays page's
/// ContextMenu's and its dropdown menu's -- and what cannot
/// be given to it. Its menus hold plain items, separators and a submenu, so
/// every row is one `MenuItemElement` of upstream's.
pub(super) fn popup_menu(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.color(claim(
        "menu bg",
        "popover",
        t.popover,
        "gpui-component/styled.rs:324",
    ))
    // POPOVER_RING_INK, a literal 0.1 (gpui-component/styled.rs:39).
    .color(claim(
        "menu edge ring, at 10%",
        "foreground",
        t.foreground.alpha(0.1),
        "gpui-component/styled.rs:155",
    ))
    .color(claim(
        "menu item text",
        "foreground",
        t.foreground,
        "gpui-component/menu/menu_item.rs:155",
    ))
    .color(claim(
        "menu item hover",
        "accent",
        t.accent,
        "gpui-component/menu/menu_item.rs:168",
    ))
    .color(claim(
        "menu item hover text",
        "accent_foreground",
        t.accent_foreground,
        "gpui-component/menu/menu_item.rs:169",
    ))
    .color(claim(
        "menu separator",
        "border",
        t.border,
        "gpui-component/menu/popup_menu.rs:1673",
    ))
    .config(
        "menu border-radius",
        format!("radius: {}px", t.radius.as_f32()),
    )
    .not_themeable(
        "menu text",
        "foreground on every item but a danger one, which sets danger over it: the menu sets popover_foreground on itself (menu/popup_menu.rs, PopupMenu::render) and each item sets foreground over it (menu/menu_item.rs, MenuItemElement::render), so popover_foreground reaches none of its text",
    )
    .not_themeable(
        "menu edge",
        "no border: popover_style draws a shadow ring, foreground at 10%, a literal (styled.rs, popover_ring); the border token is the separator between items (menu/popup_menu.rs)",
    )
    .not_themeable(
        "menu separator",
        "a square row 2px tall with a 1px line along its bottom, literals (menu/popup_menu.rs, PopupMenu::render_item)",
    )
    .not_themeable(
        "menu items",
        format!(
            "PopupMenu builds its own; geometry::menu_item has no receiver here (native-theme-gpui/mapping/geometry.rs, menu_item; menu/menu_item.rs: MenuItemElement is pub(crate)). An item is {} tall at the default Size, a rem being the theme's font_size, which gpui-component makes the window's rem (gpui-component/menu/popup_menu.rs, PopupMenu::render_item; gpui-component/root.rs, WindowState::prepare), rounded with the theme radius less 0.25rem, the items list's inset, and at least 0 at every Size (menu/popup_menu.rs, RenderOptions; gpui-component/styled.rs, concentric_radius)",
            super::rems_text(crate::demo::MENU_ROW_HEIGHT, t)
        ),
    )
    .instance(
        "menu shortcut",
        "a Kbd, shown when the item's action has a key binding (menu/popup_menu.rs, binding_for_action_in)",
    )
}

/// Where the toolbar row's gap between items comes from: `stated` is the
/// `toolbar.item_gap` the theme states, `widget_gap` its
/// `layout.widget_gap`, and `own` the showcase's `TOOLBAR_GAP`.
pub struct ToolbarGap {
    pub stated: Option<f32>,
    pub widget_gap: Option<Pixels>,
    pub own: Pixels,
}

impl ToolbarGap {
    /// The gap line: the first of the three that is stated.
    fn text(&self) -> String {
        match (self.stated, self.widget_gap) {
            (Some(g), _) => format!("{}px, toolbar.item_gap", px_text(g)),
            (None, Some(g)) => format!(
                "{}px, layout.widget_gap: the theme states no toolbar.item_gap",
                px_text(g.as_f32())
            ),
            (None, None) => format!(
                "{}px, TOOLBAR_GAP, the showcase's own choice rather than a platform's: the theme states neither toolbar.item_gap nor layout.widget_gap, and the row is the application's own element, with no toolkit default to keep",
                px_text(self.own.as_f32())
            ),
        }
    }
}

/// The window's toolbar row (showcase-app spec §2.3; unstated-sizes spec §3.1, §3.3). Its geometry
/// line is recorded by `native_info` where `demo::toolbar` applies the builder;
/// `stated` is the `toolbar.bar(NONE)` padding the theme states, `margin` its
/// `layout.container_margin`, `own` the showcase's `TOOLBAR_PADDING`, and
/// `gap` where the gap between the items comes from.
pub fn toolbar(
    stated: [Option<f32>; 4],
    margin: Option<Pixels>,
    own: Pixels,
    gap: ToolbarGap,
) -> WidgetInfo {
    let [top, right, bottom, left] = stated;
    let side = |name: &str, value: Option<f32>| match (value, margin) {
        (Some(v), _) => format!("{name} {}px, toolbar.bar(NONE).padding.{name}", px_text(v)),
        (None, Some(m)) => format!("{name} {}px, layout.container_margin", px_text(m.as_f32())),
        (None, None) => format!(
            "{name} {}px, TOOLBAR_PADDING, the showcase's own",
            px_text(own.as_f32())
        ),
    };
    WidgetInfo::new("Toolbar")
        .not_themeable(
            "widget",
            "gpui-base's Toolbar, which draws nothing of its own (gpui-base/toolbar.rs, Toolbar), not gpui-component's, which sizes its items and which the Buttons page shows (rationale K12): native_theme_gpui::geometry::toolbar gives it the height, gap, fill and padding sides the theme states, and the showcase pads the sides and spaces the items where the theme leaves them unstated, which the padding and gap lines below name",
        )
        .config(
            "edge",
            "the bar's edges, toolbar.bar(NONE)'s stroke on each side it states and none on the others, inside the bar: native_theme_gpui::geometry::toolbar draws them as the installed theme states them",
        )
        .instance(
            "padding",
            format!(
                "{}; {}; {}; {}. A side toolbar.bar(NONE) leaves unstated takes layout.container_margin, and where that is unstated too, TOOLBAR_PADDING, {}px, the showcase's own choice rather than a platform's: the row is the application's own element, with no toolkit default to keep (unstated-sizes spec §3.1)",
                side("top", top),
                side("right", right),
                side("bottom", bottom),
                side("left", left),
                px_text(own.as_f32()),
            ),
        )
        .instance("gap", gap.text())
        .instance(
            "items",
            "icon Buttons for the command palette, a theme reload and the Preferences sheet",
        )
        .instance(
            "keys",
            "Tab goes through the items; Left and Right move the focus between them, round at either end, and Home and End go to the first and the last. These are gpui-base's, as the model states no keys for a tool bar (gpui-base/toolbar.rs, Toolbar)",
        )
        .instance(
            "screen reader",
            "a toolbar, by the name \"Main toolbar\" (gpui-base/toolbar.rs, Toolbar)",
        )
}

/// The status bar's panel toggle (unstated-sizes spec §3.2; showcase-layout S4) `spec`, its info's
/// "action" line `spec.about`, showing `spec.drawn` of the icon theme named
/// `spec.set`, selected while its panel is `spec.open`, which `spec.state`
/// describes. Its icon-size line is recorded where `demo::panel_toggle`
/// applies the builder; `tooltip_delay` is the delay its tooltip is given,
/// the theme's `timings.tooltip_show_ms`; it is sized as
/// `buttons::tool_button_size` says under the installed 0.8.0 theme
/// `native`. `checked` is what it is drawn with while it is on
/// (`demo::checked_toggle`), `None` while it is off.
pub fn panel_toggle(
    t: &Theme,
    spec: &PanelToggle<'_>,
    tooltip_styled: bool,
    tooltip_delay: Option<Duration>,
    native: Option<&NtTheme>,
    checked: Option<super::buttons::GhostChecked>,
) -> WidgetInfo {
    let (icon, set, open) = (&spec.drawn, spec.set, spec.open);
    let drawn = !matches!(icon, ChromeIcon::Missing(_) | ChromeIcon::Unlisted(_));
    let info = WidgetInfo::new("Button").variant(match (drawn, open) {
        (true, true) => "Ghost, icon, selected",
        (true, false) => "Ghost, icon",
        (false, true) => "Ghost, labelled, selected",
        (false, false) => "Ghost, labelled",
    });
    let info = if let Some(checked) = checked {
        let variant = match checked {
            super::buttons::GhostChecked::Checked { .. } => "checked",
            super::buttons::GhostChecked::Ghost(_) => "ghost",
        };
        super::buttons::native_ghost_checked(info, t, native, checked).not_themeable(
            "fill",
            format!("the {variant} variant's active colour while selected, and no hover or press style: upstream paints a selected Button with its variant's selected style, and its hover style, which it registers on every Button, only on one that is neither disabled, loading nor selected (button/button.rs, ButtonVariant::selected; RenderOnce for Button)"),
        )
    } else {
        super::buttons::native_ghost(info, t, native).not_themeable(
            "fill",
            "none until hovered: the custom variant's fill is transparent (button/button.rs, ButtonCustomVariant::new)",
        )
    };
    let info = action_tooltip(info, t, tooltip_styled, tooltip_delay);
    let info = if drawn {
        info.not_themeable("icon", child_icon_line(icon))
    } else {
        info
    };
    // Open, `native_theme_gpui::geometry::ghost_button_checked` edges it in the checked
    // flat pen, closed, `native_theme_gpui::geometry::ghost_button_rest` in a transparent
    // one of the hovered flat pen's width; each takes that width off each
    // stated padding side.
    let edge = if open {
        super::buttons::Edge::ghost_checked(native)
    } else {
        super::buttons::Edge::ghost_rest(native)
    };
    let info = super::buttons::tool_button_size(info, ToolSize::Small, drawn, native, edge);
    info.instance(
        "icon",
        chrome_icon_note(
            icon,
            set,
            "the toggle shows the tooltip's text as its label instead",
        ),
    )
    .instance(
        "place",
        "at the end of the status bar on the side of the panel it controls, the pattern Zed's status bar follows; the selection, not a changing icon, shows whether the panel is open",
    )
    .instance("action", spec.about)
    .instance("state", spec.state)
}

/// The side panel (showcase-layout S2): the theme settings, a Separator and the
/// inspector. `sidebar` is `sidebar.container(NONE)`'s padding sides (top,
/// right, bottom, left) where the installed 0.8.0 theme states any of them,
/// which then pad the whole panel, and `container_margin` the installed
/// layout's, which pads a side `sidebar` leaves unstated, or the settings
/// where there is no `sidebar`. Its geometry line is recorded where
/// `demo::side_panel` pads with the margin.
pub fn side_panel(
    t: &Theme,
    container_margin: Option<Pixels>,
    sidebar: Option<[Option<f32>; 4]>,
) -> WidgetInfo {
    WidgetInfo::new("Side panel")
        .not_themeable(
            "widget",
            "the application's own column of plain elements, not upstream's Sidebar: a Sidebar's children must implement SidebarItem (sidebar/mod.rs, SidebarItem), and neither the theme settings nor the inspector is an item",
        )
        .color(claim("fill", "sidebar", t.sidebar, "showcase"))
        .color(claim(
            "text",
            "sidebar_foreground",
            t.sidebar_foreground,
            "showcase",
        ))
        .config(
            "colours",
            "sidebar.container(NONE).fill and sidebar.item_label(NONE).color, the sidebar and sidebar_foreground tokens the connector installs, which the showcase paints the panel with",
        )
        .instance(
            "holds",
            "from the top: the theme settings, a Separator, then the inspector -- its TabBar, and below it its content, which fills the rest of the panel's height and scrolls, the bar kept clear of it by geometry::scrollbar_gutter as on the content panel. Where the three are taller than the panel (a large text scale), they scroll as one, the inspector its TabBar's height, so every control stays reachable in the fixed window",
        )
        .instance(
            "padding",
            match (sidebar, container_margin) {
                (Some([top, right, bottom, left]), _) => {
                    let side = |name: &str, stated: Option<f32>| match (stated, container_margin) {
                        (Some(v), _) => format!("{name} {}px, sidebar.container(NONE)'s", px_text(v)),
                        (None, Some(m)) => {
                            format!("{name} {}px, layout.container_margin", px_text(m.as_f32()))
                        }
                        (None, None) => format!("{name} none: sidebar.container(NONE) and layout.container_margin leave it unstated"),
                    };
                    format!(
                        "the whole panel, by sidebar.container(NONE)'s padding, a side it leaves unstated by layout.container_margin: {}; {}; {}; {}. The theme settings, the inspector's tab row and its content add none",
                        side("top", top),
                        side("right", right),
                        side("bottom", bottom),
                        side("left", left),
                    )
                }
                (None, Some(margin)) => format!(
                    "{}px around the theme settings, layout.container_margin, the padding the inspector's content takes too",
                    px_text(margin.as_f32()),
                ),
                (None, None) => "none around the theme settings: layout.container_margin, which pads them and the inspector's content, is unstated".to_string(),
            },
        )
        .not_themeable(
            "swatches",
            format!(
                "in the inspector's list of an unlisted widget's colours, each a {}px square, SWATCH_SIZE, {} from its label, SWATCH_GAP: the showcase's own choices rather than a platform's, as the theme states no swatch (unstated-sizes spec §3.1)",
                px_text(crate::inspector::SWATCH_SIZE.as_f32()),
                super::rems_text(crate::inspector::SWATCH_GAP, t)
            ),
        )
        .instance(
            "width",
            "the first panel of the window's resizable group: LEFT_PANEL_WIDTH, 300px, the showcase's own default -- the model states no such width -- until its handle is dragged",
        )
        .instance(
            "hidden",
            "by the status bar's side-panel toggle, View > Toggle Side Panel or Ctrl+B (Cmd+B on macOS), the whole panel at once: no rail stays. Shown again, it takes the width it had",
        )
}

/// A label of the side panel's theme settings: plain text in `native`'s
/// `sidebar.item_label(NONE)` where a 0.8.0 theme is installed and states a
/// font gpui can letter it in (`demo::sidebar_label`).
pub fn sidebar_label(t: &Theme, native: Option<&native_theme::ResolvedTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("Side panel label").color(claim(
        "text, inherited",
        "sidebar_foreground",
        t.sidebar_foreground,
        "showcase",
    ));
    let Some(r) = native else {
        return info.not_themeable(
            "font",
            "text_sm, a rem step: no native theme is installed, so there is no sidebar.item_label(NONE)",
        );
    };
    info.config(
        "font",
        sidebar_label_font(
            &r.typography,
            &r.sidebar.item_label(native_theme::WidgetState::NONE),
        ),
    )
}

/// The font line of a side panel label of the installed 0.8.0 theme, whose
/// `typography` and `sidebar.item_label(NONE)`, `label`, it is lettered in
/// (`demo::text_in`) where `label` gives a font gpui can letter it in;
/// else gpui's own `text_sm`.
pub fn sidebar_label_font(
    typography: &native_theme::Typography,
    label: &native_theme::TextStyle,
) -> String {
    match native_theme_gpui::label_font_unmapped(label, "sidebar.item_label(NONE)") {
        None => format!(
            "sidebar.item_label(NONE): {}: plain text, not a Label, whose render paints foreground over the side panel's colour (gpui-component/label.rs, Label::render)",
            super::drawn_font(label, &super::typography::line_box_text(typography, label))
        ),
        Some(unstated) => format!(
            "text_sm, a rem step, gpui's own: the theme states no value gpui can take at {} (0.8.0 spec §10, rule 0)",
            unstated.home()
        ),
    }
}

/// The theme settings (unstated-sizes spec §3.1, §3.3; showcase-layout S2), each a label above its
/// control. `widget_gap` is the installed layout's, and `own` the showcase's
/// `THEME_SETTINGS_GAP`.
pub fn theme_settings(widget_gap: Option<Pixels>, own: Pixels) -> WidgetInfo {
    WidgetInfo::new("Theme settings")
        .not_themeable(
            "widget",
            "the application's own column of plain elements, in the side panel",
        )
        .instance(
            "rows",
            "Theme, the preset switch; Mode, the colour mode; Icon theme, the icon theme the chrome and the Icons page take their icons from. Each is a Label above its control, and each control takes the settings' width",
        )
        .instance(
            "gaps",
            match widget_gap {
                Some(gap) => format!(
                    "{}px between the rows and between each label and its control, layout.widget_gap. Where that is unstated, THEME_SETTINGS_GAP, {}px, the showcase's own choice rather than a platform's: the settings are the application's own element, with no toolkit default to keep (unstated-sizes spec §3.1)",
                    px_text(gap.as_f32()),
                    px_text(own.as_f32()),
                ),
                None => format!(
                    "{}px between the rows and between each label and its control: THEME_SETTINGS_GAP, the showcase's own choice rather than a platform's, as layout.widget_gap is unstated and the settings are the application's own element, with no toolkit default to keep (unstated-sizes spec §3.1)",
                    px_text(own.as_f32()),
                ),
            },
        )
        .instance(
            "padding",
            "none of its own: the side panel pads around them with layout.container_margin",
        )
}

/// What an Underline `TabBar` at upstream's default size paints and how it is laid
/// out, under `variant`: gpui-component's, each Tab given `native`'s
/// `tab.tab(NONE).min_size[1]` where a 0.8.0 theme is installed and states
/// it (`demo::tab_bar`, `demo::tab`).
fn underline_tab_bar(t: &Theme, variant: &'static str, native: Option<&NtTheme>) -> WidgetInfo {
    WidgetInfo::new("TabBar")
        .variant(variant)
        .color(claim(
            "text",
            "tab_foreground",
            t.tab_foreground,
            "gpui-component/tab/tab.rs:219",
        ))
        .color(claim(
            "hover text",
            "tab_active_foreground",
            t.tab_active_foreground,
            "gpui-component/tab/tab.rs:273",
        ))
        .color(claim(
            "active text",
            "tab_active_foreground",
            t.tab_active_foreground,
            "gpui-component/tab/tab.rs:325",
        ))
        .color(claim(
            "active underline",
            "primary",
            t.primary,
            "gpui-component/tab/tab_bar.rs:579",
        ))
        .color(claim(
            "bottom rule",
            "border",
            t.border,
            "gpui-component/tab/tab_bar.rs:1107",
        ))
        .not_themeable(
            "tab fill",
            "the tab token has no reader anywhere in gpui-component or gpui-base: an inactive tab is transparent, and the connector writes the slot from tab.tab(NONE).fill for nothing (Tier U)",
        )
        .not_themeable(
            "fill",
            "none, on the bar or on a tab: an Underline bar is transparent, and marks the active tab with its sliding indicator, a 2px primary bar under the tab (tab/tab_bar.rs:572-579). The active tab's own 2px primary bottom border (tab/tab.rs:324-333) is transparent once the indicator is drawn (tab/tab.rs:851-859, border_color). tab_active and tab_bar are the Tab variant's (tab/tab_bar.rs, TabBar::render; tab/tab.rs, TabVariant::selected)",
        )
        .not_themeable(
            "corners",
            "square: an Underline bar and its tabs take no radius, whatever the theme's (tab/tab.rs, TabVariant::radius)",
        )
        .not_themeable(
            "spacing",
            "a per-Size gap between the tabs, on an inner row the bar's refinement does not reach; an Underline tab has no horizontal padding at all (tab/tab_bar.rs, TabBar::render; tab/tab.rs, TabVariant::inner_paddings). tab.item_gap does not reach that row either",
        )
        .not_themeable(
            "height",
            tab_height_note(native.map(|r| r.tab.tab(WidgetState::NONE).min_size[1])),
        )
}

/// An upstream Underline tab's height note, where `min_height` is the
/// installed 0.8.0 theme's `tab.tab(NONE).min_size[1]` (`None` where no
/// 0.8.0 theme is installed, `Some(None)` where it states none).
pub(crate) fn tab_height_note(min_height: Option<Option<f32>>) -> String {
    match min_height {
        Some(Some(height)) => format!(
            "a per-Size literal set with .h() over the caller's style, which tab.tab(NONE).min_size[1], {}px, raises: demo::tab_bar gives each Tab it as min_h through the Tab's style, which its own h does not clear (tab/tab.rs, Tab::render)",
            px_text(height)
        ),
        Some(None) => "a per-Size literal set with .h() over the caller's style, upstream's own, as the theme states no tab.tab(NONE).min_size[1] for demo::tab_bar to give each Tab as min_h (tab/tab.rs, Tab::render)".to_string(),
        None => "a per-Size literal set with .h() over the caller's style, but a Tab never sets min_h, which leaves tab.tab(NONE).min_size[1] a receiver. Nothing applies it: there is no geometry::tab -- our gap (tab/tab.rs, Tab::render)".to_string(),
    }
}

/// The inspector's TabBar (showcase-app spec §2.6, §4.4): chrome, so it reports itself,
/// unlike the content below it. `native` is the installed 0.8.0 theme, whose
/// `tab.tab(NONE).min_size[1]` each Tab takes.
pub fn inspector_tab_bar(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    underline_tab_bar(t, "Underline", native).instance(
        "tabs",
        "Widget, the info the pointer settled on, and Theme, what the theme and the window set that no widget carries",
    )
}

/// What `native`'s tab theme sets on a chrome TabBar's tabs where a 0.8.0
/// theme is installed (`demo::tab_bar`, `demo::tab`): each label a
/// child in `tab.label(NONE)` where it gives a font gpui can letter it in,
/// each tab at least `tab.tab(NONE)`'s stated least size.
pub fn tab_font(info: WidgetInfo, native: Option<&NtTheme>) -> WidgetInfo {
    match native {
        Some(r) => info
            .config(
                "font",
                super::layout::folder_tab_font(&r.typography, &r.tab.label(WidgetState::NONE)),
            )
            .config(
                "size",
                super::layout::folder_tab_size(r.tab.tab(WidgetState::NONE).min_size),
            ),
        None => info.not_themeable(
            "font",
            "text_sm, the Tab's own: no native theme is installed (tab/tab.rs, RenderOnce for Tab)",
        ),
    }
}

/// A TabBar's left and right padding: `container_margin`, the installed
/// layout's, where it states one.
pub fn tab_bar_padding(container_margin: Option<Pixels>) -> String {
    match container_margin {
        Some(margin) => format!(
            "left and right {}px, layout.container_margin, as the side panel's settings and the inspector's content take: upstream's Underline bar pads neither itself nor its tabs (tab/tab.rs, TabVariant::inner_paddings; tab/tab_bar.rs, TabBar::render), leaving the inset to its container. The bottom rule still runs the bar's full width",
            px_text(margin.as_f32()),
        ),
        None => "none: upstream's Underline bar pads neither itself nor its tabs (tab/tab.rs, TabVariant::inner_paddings; tab/tab_bar.rs, TabBar::render), and layout.container_margin, which the showcase would inset it by, is unstated".to_string(),
    }
}

/// A theme-drawn tab row's padding, the bar over its pages, framed:
/// `tab.bar`'s own as `widgets::TabBar` lays it under `r`'s `tab.layout`,
/// and round it, for the page row (`pages`), `margin`,
/// `layout.container_margin`, under no stated `tab.layout`, else none; for
/// the inspector's, the side panel's content `margin`.
#[cfg(feature = "widgets")]
pub fn native_tab_bar_padding(r: &NtTheme, pages: bool, margin: Option<Pixels>) -> String {
    use native_theme::{TabLayout, TabQuery};
    let place = match margin {
        Some(margin) if pages => format!(
            "the bar stands {}px, layout.container_margin, in from the left and the right, as the rest of the chrome, the theme stating no tab.layout to say where a tab widget stands; the rule under it runs from edge to edge",
            px_text(margin.as_f32())
        ),
        None if pages && !crate::demo::tab_bar_draws_its_line(r) => "none round the bar: the theme states no tab.layout, and no layout.container_margin to inset it by".to_string(),
        _ if pages =>"the bar stands where its tab widget stands, with no layout margin (layout.container_margin is not laid round it), as a QTabWidget that is a window's central widget (kde-more.md K814)".to_string(),
        Some(margin) => format!(
            "the tab widget stands in the side panel's content margin, {}px of layout.container_margin at the left and the right, where its container's layout puts it, the bar's line and padding inside that margin",
            px_text(margin.as_f32())
        ),
        None if native_theme_gpui::padding_of(&r.sidebar.container(WidgetState::NONE))
            .iter()
            .any(Option::is_some) =>
        {
            "the tab widget stands where the side panel's own padding puts it, with no layout margin of its own".to_string()
        }
        None => "the tab widget stands at the side panel's edge: the theme states no padding of sidebar.container and no layout.container_margin".to_string(),
    };
    let sides = |query: TabQuery, home: &str| {
        let [_, right, _, left] = native_theme_gpui::padding_of(&r.tab.bar(query));
        let side = |side: Option<f32>| {
            side.map_or_else(|| "none".to_string(), |v| format!("{}px", px_text(v)))
        };
        format!(
            "its tabs start at {home}'s padding, which widgets::TabBar lays itself: {} at the left, {} at the right",
            side(left),
            side(right)
        )
    };
    let tabs = match r.tab.layout {
        Some(TabLayout::QTabBar) => {
            sides(TabQuery::new(WidgetState::NONE), "tab.bar") + " (K813, K814)"
        }
        Some(TabLayout::GtkNotebook) => {
            sides(TabQuery::new(WidgetState::NONE), "tab.bar")
                + " (gnome-black-box.md GN-80), none beside a notebook's scroll button (GN-77)"
        }
        _ => "the bar lays no padding of tab.bar's under this tab.layout".to_string(),
    };
    format!("{place}; {tabs}")
}

/// The content panel's page TabBar (showcase-layout S3), with upstream's menu of every
/// tab. `native` is the installed 0.8.0 theme, whose
/// `tab.tab(NONE).min_size[1]` each Tab takes.
pub fn page_tab_bar(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    underline_tab_bar(t, "Underline, menu", native)
        .instance(
            "tabs",
            "one per page, the shown page's selected; a click dispatches ShowPage, the action the View menu's page items and the command palette's page entries run",
        )
        .not_themeable(
            "menu",
            "after the tabs, an extra-small ghost Button with a caret opens a menu of every page, the shown one checked, whose rows show their pages too: the showcase builds it as the bar's suffix as menu(true) would, since upstream's names each tab by a label, and a tab's label here is a child in tab.label(NONE). The Button shows whether or not the tabs overflow, and the tabs scroll sideways where they do not fit, under a mouse wheel's vertical turns too until the strip reaches its end (tab/tab_bar.rs, TabBar::render; gpui-base/scrollable_mask.rs, ScrollableMask::vertical_wheel)",
        )
        .not_themeable(
            "own icons",
            super::own_icons("the menu Button's caret, ChevronDown (select.rs, Caret), and Check beside the shown page in its menu (menu/popup_menu.rs, PopupMenu)"),
        )
}

/// What an upstream Ghost Button (`.ghost()`) holds, which its content's
/// swatches are named after.
#[derive(Clone, Copy)]
pub(super) enum GhostContent {
    Text,
    Icon,
    TextAndIcon,
}

/// What an upstream Ghost Button paints at rest and hovered: no fill at
/// rest and its content in secondary_foreground; hovered, the fill
/// `ghost_hover` names and the content in accent_foreground.
pub(super) fn ghost_rest_and_hover(t: &Theme, content: GhostContent) -> Vec<ColorClaim> {
    let (rest, hovered) = match content {
        GhostContent::Text => (
            claim(
                "text",
                "secondary_foreground",
                t.secondary_foreground,
                "gpui-component/button/button.rs:1160",
            ),
            claim(
                "hover text",
                "accent_foreground",
                t.accent_foreground,
                "gpui-component/button/button.rs:1337",
            ),
        ),
        GhostContent::Icon => (
            claim(
                "icon",
                "secondary_foreground",
                t.secondary_foreground,
                "gpui-component/button/button.rs:1160",
            ),
            claim(
                "icon on hover",
                "accent_foreground",
                t.accent_foreground,
                "gpui-component/button/button.rs:1337",
            ),
        ),
        GhostContent::TextAndIcon => (
            claim(
                "text and icon",
                "secondary_foreground",
                t.secondary_foreground,
                "gpui-component/button/button.rs:1160",
            ),
            claim(
                "text and icon on hover",
                "accent_foreground",
                t.accent_foreground,
                "gpui-component/button/button.rs:1337",
            ),
        ),
    };
    vec![rest, ghost_hover(t), hovered]
}

/// What an upstream Ghost Button paints at rest, hovered and pressed:
/// `ghost_rest_and_hover`, and a press fills it with button_active, the
/// content keeping its rest colour (button/button.rs, ButtonVariant::active).
pub(super) fn ghost_colours(t: &Theme, content: GhostContent) -> Vec<ColorClaim> {
    let mut claims = ghost_rest_and_hover(t, content);
    claims.push(claim(
        "pressed",
        "button_active",
        t.button_active,
        "gpui-component/button/button.rs:1377",
    ));
    claims
}

/// What a Ghost Button is filled with while hovered: accent, at half alpha
/// in dark mode (button/button.rs:1321-1327).
fn ghost_hover(t: &Theme) -> ColorClaim {
    if t.is_dark() {
        claim(
            "hover, at 50% (dark mode)",
            "accent",
            t.accent.opacity(0.5),
            "gpui-component/button/button.rs:1324",
        )
    } else {
        claim(
            "hover",
            "accent",
            t.accent,
            "gpui-component/button/button.rs:1322",
        )
    }
}

/// What `Theme::input_background()` paints, the fill of an Input and of
/// every widget styled like one: the window background in light mode, and in
/// dark mode an Oklab mix of 30% input and 70% transparent -- `mix_oklab`'s
/// factor is the first colour's share (theme/color.rs:45-50) -- read at
/// theme/mod.rs:547-552. The swatch is that mix, not input at full strength.
pub(super) fn input_background(t: &Theme) -> ColorClaim {
    if t.is_dark() {
        claim(
            "bg, 30% input mixed with 70% transparent",
            "input",
            t.input.mix_oklab(t.transparent, 0.3),
            "gpui-component/theme/mod.rs:549",
        )
    } else {
        claim(
            "bg",
            "background",
            t.background,
            "gpui-component/theme/mod.rs:551",
        )
    }
}

/// What a disabled Input and every widget styled like one is filled with
/// where the theme gives no disabled fill: `input_background`'s colour at
/// DISABLED_OPACITY, 0.5 (gpui-component/styled.rs).
pub(super) fn disabled_input_background(t: &Theme) -> ColorClaim {
    if t.is_dark() {
        claim(
            "bg, 30% input mixed with 70% transparent, at 50%",
            "input",
            t.input.mix_oklab(t.transparent, 0.3).opacity(0.5),
            "gpui-component/theme/mod.rs:549",
        )
    } else {
        claim(
            "bg, at 50%",
            "background",
            t.background.opacity(0.5),
            "gpui-component/theme/mod.rs:551",
        )
    }
}

/// The theme settings' preset drop-down (unstated-sizes spec §3.3), the
/// showcase's preset switch.
#[cfg(feature = "widgets")]
pub fn preset_combobox(t: &Theme, native: Option<&native_theme::ResolvedTheme>) -> WidgetInfo {
    // The connector's drop-down, drawn as a Select where the theme does not
    // state its look (native-theme-gpui/widgets/drop_down.rs, fallback).
    super::inputs::select(t, native)
        .variant("searchable")
        .instance(
            "switch",
            "choosing a row installs that preset. The rows are default -- the desktop's own theme, read from the system and labelled with the preset it builds on -- and the presets meant for this platform, as Preset::list_for_platform lists them; typing filters them by name or key",
        )
        .instance(
            "delegate",
            "PresetDelegate, a SearchableListDelegate implemented in this showcase, in the connector's DropDownState",
        )
}

/// The theme settings' preset Combobox (unstated-sizes spec §3.3), the showcase's preset
/// switch.
#[cfg(not(feature = "widgets"))]
pub fn preset_combobox(t: &Theme, native: Option<&native_theme::ResolvedTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("Combobox").variant("searchable").not_themeable(
        "own icons",
        super::own_icons("the caret's ChevronDown (select.rs, Caret), and in its open list Check beside the chosen row (searchable_list/item.rs, SearchableListItemElement) and Inbox while the search matches nothing (gpui-component/combobox.rs, ComboboxState::new)"),
    );
    let info = super::inputs::combo_fill(info, t, native, true);
    let info = match native.filter(|r| native_theme_gpui::geometry::combobox(r).is_ok()) {
        Some(_) => info.instance("trigger text", "combo_box.label(NONE).color, which geometry::combobox letters the trigger in over upstream's foreground: the trigger sets its text colour and then refines its style (gpui-component/combobox.rs, render_trigger_container)"),
        None => info.color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/input/input.rs:214",
        )),
    };
    info.color(claim(
            "popup bg",
            "popover",
            t.popover,
            "gpui-component/styled.rs:324",
        ))
        .color(claim(
            "row hover, accent at 70%",
            "accent",
            t.accent.opacity(0.7),
            "gpui-component/searchable_list/item.rs:118",
        ))
        .color(claim(
            "row hover text",
            "accent_foreground",
            t.accent_foreground,
            "gpui-component/searchable_list/item.rs:119",
        ))
        .color(claim(
            "selected row",
            "accent",
            t.accent,
            "gpui-component/searchable_list/item.rs:124",
        ))
        .color(claim(
            "selected row text",
            "accent_foreground",
            t.accent_foreground,
            "gpui-component/searchable_list/item.rs:125",
        ))
        .color(claim(
            "focused border",
            "ring",
            t.ring,
            "gpui-component/combobox.rs:1103",
        ))
        .not_themeable(
            "rows",
            "SearchableList's own, not ListItems: a hovered row is accent at 70% and a selected one accent in full, each lettered accent_foreground after the caller's style, and the check beside the chosen row takes the row's text colour (searchable_list/item.rs, SearchableListItemElement)",
        )
        .not_themeable(
            "caret",
            "its colour is themed -- upstream paints it with muted_foreground (select.rs, Caret) -- and its size is not: Caret maps Size::Size into the same arm as Medium (gpui-component/select.rs, Caret::render), so combo_box.chevron(NONE).size has no route at all. Tier U for the size",
        )
        .instance(
            "switch",
            "choosing a row installs that preset. The rows are default -- the desktop's own theme, read from the system and labelled with the preset it builds on -- and the presets meant for this platform, as Preset::list_for_platform lists them; typing filters them by name or key",
        )
        .instance(
            "delegate",
            "SearchableListDelegate, implemented in this showcase (gpui-component/combobox.rs, Combobox)",
        )
        .instance("match highlight", HIGHLIGHT_OFF)
}

/// Why the showcase's own searchable chrome leaves gpui-component's match
/// highlight off.
const HIGHLIGHT_OFF: &str = "off: highlight_matches(true) would draw the part of each row that matches the query in list_highlight_foreground (gpui-component/label.rs, highlight_matches), and the showcase leaves it off in its own chrome, where it would change how its rows read: with a native theme that colour is the resting text colour, which falls below a contrast of 1.5 on the selected row on some presets. The Inputs page's searchable Select shows it on";

/// The theme settings' colour-mode Select (unstated-sizes spec §3.3): the Inputs page's
/// Select, choosing System, Light or Dark.
pub fn color_mode_select(t: &Theme, native: Option<&native_theme::ResolvedTheme>) -> WidgetInfo {
    super::inputs::select(t, native)
        .instance(
            "modes",
            "System, Light and Dark; choosing one dispatches SetColorMode, the action the Theme menu's items run. System's row is the mode alone: the mode the desktop is in shows in the status bar's environment text while System is chosen",
        )
        .instance(
            "shows",
            "the mode chosen, whichever way it was chosen: here, from the Theme menu, from the command palette or by the --variant flag (Showcase::show_color_mode)",
        )
        .instance(
            "width",
            "the settings': the trigger takes it and truncates its text (gpui-component/select.rs, SelectState::render), so its text never widens it past the side panel",
        )
}

/// The theme settings' palette Select: the Inputs page's Select, choosing
/// the palette laid over the installed theme.
pub fn palette_select(t: &Theme, native: Option<&native_theme::ResolvedTheme>) -> WidgetInfo {
    super::inputs::select(t, native)
        .instance(
            "palettes",
            "none, the theme's own colours, then the palettes native_theme::Palette::BUNDLED_NAMES names; choosing one installs the chosen theme again with it laid over (native_theme_gpui::Theme::with_palette), which locks the scheme to the palette's, so the colour mode chosen does not change it while the palette is chosen (Showcase::choose_palette)",
        )
        .instance(
            "under a palette",
            "gpui-component's theme colours, the connector's widgets::* and the showcase's own refinements are drawn from the 0.8.0 theme with the palette, and so is the colour the icons of the chosen icon theme are tinted with (Showcase::original_font, typography.body.color); the tooltip says so",
        )
        .instance(
            "width",
            "the settings': the trigger takes it and truncates its text (gpui-component/select.rs, SelectState::render), so its text never widens it past the side panel",
        )
}

/// The theme settings' icon-theme Select (unstated-sizes spec §3.3; showcase-layout S6): the Inputs
/// page's Select, choosing the icon theme.
pub fn icon_set_select(t: &Theme, native: Option<&native_theme::ResolvedTheme>) -> WidgetInfo {
    #[cfg(feature = "svg-rasterize")]
    let answered = "which the connector's widget icons answer from the chosen icon theme where they can (below)";
    #[cfg(not(feature = "svg-rasterize"))]
    let answered = "which this build has no widget icons for (feature svg-rasterize), so the widgets keep gpui-component's own";
    super::inputs::select(t, native)
        .instance(
            "choices",
            "the icon theme the showcase loads its icons from: the preset's own where it names one, the system's, each installed freedesktop theme, gpui-component's built-in Lucide, and the bundled Lucide and Material",
        )
        .instance(
            "on a theme switch",
            "the rows are built again, the default row the installed preset's. A choice that follows the preset -- its default row, or the system's where the preset's own icon theme is not installed, as native_theme::icons::default_icon_choice decides -- becomes the new preset's; any other row the user picked stays chosen",
        )
        .instance(
            "follows the choice",
            "the Icons page's galleries, the chrome's own icons -- the toolbar's Command Palette, Reload System Theme and Preferences buttons, the status bar's side-panel toggle, the command palette's entries, and the icon of the Alert that reports a theme that failed to load -- the items of the Layout page's Sidebar samples, and every icon the pages' samples are given: the Buttons page's icon Buttons, its loading Button's spinner and its Toggles, the input groups' Search icon and Copy button, the Attachments, the Empty state, the Plain Marker, the Collapsible's toggle, the icon Stepper, the Dialog's and the AlertDialog's icons and the menu rows. Each shows the chosen icon theme's icon for its IconName -- gpui-component's own where its built-in icons are chosen -- and none where the icon theme has none: no other icon theme's icon stands in",
        )
        .instance(
            "raster sets",
            "on macOS and Windows the system icon sets come as pixels, not SVG -- native-theme's loaders there return IconData::Rgba (native-theme/sficons.rs, load_sf_icon_by_name; native-theme/winicons.rs, hicon_to_rgba) -- and an Icon draws only a path or SVG bytes (icon.rs, Icon::data), so a symbol or a glyph, of one colour, is drawn as every Icon is, its pixels inside an SVG (native-theme-gpui/icons/mask.rs, mask_svg); the icons gpui-component's widgets draw of their own are the set's in the same way. An icon in several colours, one of Windows' stock icons or a freedesktop theme's, is drawn in its own: pixels as images (gpui::img, demo::Glyph) and an SVG as one too, wherever the widget takes any element, at the size an Icon would take; only the widgets that take an Icon alone -- a Toggle, a Button's icon beside its label, a command-palette entry, the Alert, a Stepper step and a Sidebar item -- show none of it, each info saying so, since a mask would show its outline in one colour (native-theme-gpui/icons.rs, mask_drawable). An icon whose one colour is its own, as Breeze's trash can's red, is drawn as an image too, and in the widget's colour in those widgets (native-theme-gpui/icons/mask.rs, has_own_colour)",
        )
        .not_themeable(
            "widgets' own icons",
            format!("the icons a widget names as it renders, with no setter, {answered}: this Select's and the preset Combobox's caret (select.rs, Caret), the check mark on their chosen row (searchable_list/item.rs, SearchableListItemElement) and an empty list's Inbox (gpui-component/select.rs, SelectState::new; gpui-component/combobox.rs, ComboboxState::new); the page row's menu Button's caret where the chosen icon theme has no ChevronDown, upstream's Caret too, which the showcase lays in as the Button's child (demo::native_tab_bar) and the check mark on the shown page's row in its menu (menu/popup_menu.rs, PopupMenu); the window controls (title_bar.rs, ControlIcon); a Dialog's close button (dialog/dialog.rs, Dialog::render) and a Sheet's (gpui-component/sheet.rs, Sheet::render); the command palette's search icon and check mark (command/state.rs, CommandState); and in the Preferences sheet the search field's icon (setting/settings.rs, Settings) and the text scale's minus and plus (input/number_input.rs, NumberInput)"),
        )
        .not_themeable(
            "how they are drawn",
            super::own_icons("those icons, and every icon a sample's widget draws of its own, which that sample's info names"),
        )
        .instance(
            "pages",
            "the samples on the other pages show the chosen icon theme's icons for the icons they are given, as the chrome does, and none where it has none; the icons their widgets draw of their own are drawn as the widgets' own icons above say",
        )
}

/// One of the toolbar's icon Buttons (showcase-app spec §2.3), running `action` and
/// showing `icon` of the icon theme named `set`, coloured as
/// `buttons::native_toolbar` says and sized as `buttons::tool_button_size`
/// says under the installed 0.8.0 theme `native`, its variant built from
/// `from`. Its icon-size line is recorded where `demo::toolbar_button`
/// applies the builder; `tooltip_delay` is the delay its tooltip is given,
/// the theme's `timings.tooltip_show_ms`.
#[allow(clippy::too_many_arguments)]
pub fn toolbar_button(
    t: &Theme,
    action: &'static str,
    icon: &ChromeIcon,
    set: &str,
    tooltip_styled: bool,
    tooltip_delay: Option<Duration>,
    native: Option<&NtTheme>,
    from: super::buttons::ToolVariant,
) -> WidgetInfo {
    let drawn = !matches!(icon, ChromeIcon::Missing(_) | ChromeIcon::Unlisted(_));
    let info = WidgetInfo::new("Button").variant(if drawn {
        "Toolbar, icon"
    } else {
        "Toolbar, labelled"
    });
    let info = action_tooltip(
        super::buttons::native_toolbar(info, t, native, from),
        t,
        tooltip_styled,
        tooltip_delay,
    )
    .not_themeable("fill", super::buttons::toolbar_fill(native, from));
    let info = if drawn {
        info.not_themeable("icon", child_icon_line(icon))
    } else {
        info
    };
    super::buttons::toolbar_button_size(info, ToolSize::Medium, drawn, native)
        .instance(
            "icon",
            chrome_icon_note(
                icon,
                set,
                "the button shows the tooltip's text as its label instead",
            ),
        )
        .instance("action", action)
}

/// What a chrome Button's tooltip paints: built by the application on the
/// element around the Button (`demo::action_tooltip`) and refined by
/// `native_theme_gpui::geometry::tooltip` where `styled`, whose line the helper records;
/// upstream's colours where no native theme refined it. `delay` is the
/// theme's `timings.tooltip_show_ms`, which the element is given.
pub(crate) fn action_tooltip(
    info: WidgetInfo,
    t: &Theme,
    styled: bool,
    delay: Option<Duration>,
) -> WidgetInfo {
    let info = if styled {
        info
    } else {
        info.colors(super::feedback::tooltip_colours(t, true))
    };
    let info = info.instance(
        "tooltip",
        "Tooltip::new with the action, which shows its key binding where one is bound (tooltip.rs, Tooltip::action), built by the showcase on the element around the Button: Button::tooltip_with_action would have the Button build its own as it renders (button/button.rs, RenderOnce for Button), which the platform's tooltip fill, edge, padding, radius and text colour could not reach. Where the installed theme states it, the bubble is given tooltip.panel.max_size[0] as its max width, so the bubble, the key binding included, keeps within it and the text wraps beside the key. The text as an element refined by native_theme_gpui::geometry::tooltip_content would not: that width counts the text alone, so with a key binding the bubble would be wider than tooltip.panel.max_size[0] by the key and the gap before it; without one the two are the same bubble (gpui-component/tooltip.rs, Tooltip::render)",
);
    match delay {
        Some(delay) => info.config(
            "tooltip delay",
            format!(
                "timings.tooltip_show_ms, {}ms: gpui's own tooltip, set on an element rather than through the Button, which the showcase gives the theme's delay through the element's own tooltip_show_delay (native-theme-gpui/mapping.rs, tooltip_show_delay; gpui/elements/div.rs, tooltip_show_delay)",
                delay.as_millis()
            ),
        ),
        None => info.not_themeable(
            "tooltip delay",
            "500ms: gpui's own tooltip, set on an element rather than through the Button, so it waits gpui's default (gpui/elements/div.rs, DEFAULT_TOOLTIP_SHOW_DELAY) unless the element's own tooltip_show_delay sets another (gpui/elements/div.rs, tooltip_show_delay), which the showcase sets to the theme's timings.tooltip_show_ms where the theme states one; this one states none, or no native theme is installed",
        ),
    }
}

/// The "icon" line of a tool button that draws `icon` as its child: why a
/// child, and the colour it shows: the tint an "icon colour" line names
/// where the theme states one (`demo::tool_icon_tinted`), else the text
/// colour.
pub(crate) fn child_icon_line(icon: &ChromeIcon) -> String {
    let colour = if icon.is_raster() {
        format!("is in its own colours, drawn as an image (gpui::img), {RASTER_ICON_COLOUR}")
    } else {
        "is tinted in the colour the \"icon colour\" line names where that line is shown, else takes the text colour above".to_string()
    };
    format!(
        "a child of the Button, not its icon: Button::icon resizes whatever it is given to a size derived from the Button's own Size (button/button.rs, RenderOnce for Button), and an Icon's size set last wins over its own style (icon.rs, Icon::into_svg). As a child the icon keeps the size it was built at, and {colour}"
    )
}

/// The colour an icon of the chosen set in its own colours is drawn in
/// (`ChromeIcon::Raster`), which no widget's colour reaches.
pub(crate) const RASTER_ICON_COLOUR: &str = "which takes no text colour: a stock icon of Windows, a freedesktop theme's raster icon or its SVG in several colours shows the colours of its own, and an SVG whose one colour is not the text's in the theme's colour scheme, as Breeze's trash can in its negative text, shows that colour";

/// What a chrome icon's info says it is: `icon` as the icon theme named
/// `set` gives it, and `absent` what its widget shows where the icon theme
/// has none.
pub(crate) fn chrome_icon_note(icon: &ChromeIcon, set: &str, absent: &str) -> String {
    match icon {
        ChromeIcon::Builtin(name) => format!(
            "gpui-component's own {name}: its built-in icons are the icon theme the theme settings' Icon theme Select chose"
        ),
        ChromeIcon::Loaded(name, _) => format!(
            "{set}'s icon for {name}, the icon theme the theme settings' Icon theme Select chose. It is drawn as every Icon is, as a mask in its widget's text colour (gpui/window.rs, Window::paint_svg), which carries an icon of one colour"
        ),
        ChromeIcon::Raster(name, _) => format!(
            "{set}'s icon for {name}, the icon theme the theme settings' Icon theme Select chose. {set} gives it in colours of its own, which a mask of one colour cannot show (native-theme-gpui/icons.rs, mask_drawable; native-theme-gpui/icons/mask.rs, has_own_colour), so it is drawn as the Icons page draws it, as an image (gpui::img), {RASTER_ICON_COLOUR}"
        ),
        ChromeIcon::Missing(name) => format!(
            "none: {set} holds no SVG of one colour for {name}, and no other icon theme's icon stands in -- {absent}"
        ),
        ChromeIcon::Unlisted(path) => format!(
            "none: {path} is not in the Icons page's gallery, so nothing of {set} was loaded for it, and no other icon theme's icon stands in -- {absent}"
        ),
    }
}

/// The window's `StatusBar` (showcase-app spec §2.7). Its geometry line is recorded by
/// `native_info` where `demo::status_bar` applies the builder; `styled`
/// is whether it does, which decides the colour of the text, and `edge`
/// whether the builder draws the bar's sides, the theme stating them. `environment` is the whole
/// text the bar draws after its toggle, which a bar too narrow for it cuts
/// short.
pub fn status_bar(t: &Theme, styled: bool, edge: bool, environment: &str) -> WidgetInfo {
    let info = WidgetInfo::new("StatusBar")
        .color(claim(
            "bg",
            "status_bar",
            t.status_bar,
            "gpui-component/status_bar.rs:102",
        ))
        .color(claim(
            "border",
            "status_bar_border",
            t.status_bar_border,
            "gpui-component/status_bar.rs:101",
        ));
    // native_theme_gpui::geometry::status_bar paints the text with status_bar.label's colour,
    // which no ThemeColor field holds, over upstream's.
    let info = if styled {
        info
    } else {
        info.color(claim(
            "text",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/status_bar.rs:104",
        ))
    };
    let info = info
        .not_themeable(
            "region gap",
            "gap_2, 0.5rem, between the regions: upstream sets it on the bar before refine_style (status_bar.rs:97, :105), so a refinement could replace it, but native_theme_gpui::geometry::status_bar sets none, and the regions' own gap_2 inside them stays (item gap)",
        )
        .not_themeable(
            "item gap",
            "gap_2, 0.5rem, between the items of each region, on the region elements the refinement does not reach (status_bar.rs:86-92); the middle region opens with one item, the side-panel toggle and the environment text, which demo::status_bar spaces by status_bar.item_gap, by layout.widget_gap where that is unstated, none where both are",
        );
    // Where the theme states it, native_theme_gpui::geometry::status_bar
    // draws status_bar.bar.stroke's sides over upstream's border_t_1, and
    // demo::status_bar lists them in its "edges" line.
    let info = if edge {
        info
    } else {
        info.not_themeable(
            "edge",
            "border_t_1, upstream's 1px rule along the top: where the installed theme states no status_bar.bar.stroke, or none is installed, native_theme_gpui::geometry::status_bar sets no side over it (status_bar.rs, StatusBar::render)",
        )
    };
    info.instance(
        "left",
        if cfg!(target_os = "linux") {
            "the side-panel toggle at the bar's left end, then the desktop native_theme::detect recognises in XDG_CURRENT_DESKTOP, or Unknown where it recognises none -- native_theme_gpui::Theme::from_system reads the desktop with the reader of the platform's preset (Preset::detect), and the preset names the one it read; the installed preset and colour mode; the font the installed theme states as typography.body, in the unit its source stated, or (family not stated); the installed text-scale factor; and each installed accessibility preference that is set, by its field name"
        } else {
            "the side-panel toggle at the bar's left end, then the operating system; the installed preset and colour mode; the font the installed theme states as typography.body, in the unit its source stated, or (family not stated); the installed text-scale factor; and each installed accessibility preference that is set, by its field name"
        },
    )
    .instance(
        "environment",
        format!(
            "{environment} -- drawn whole where it fits, else cut short with an ellipsis (truncate) in the room the toggle and the shown title leave it: demo::status_bar puts the toggle and the environment in the middle region, which takes what the right one leaves, since upstream's left region would shrink with the right one and cut the shown title short too (status_bar.rs, RenderOnce for StatusBar)"
        ),
    )
    .instance(
        "right",
        "the title of what the inspector's Widget tab shows, where it shows one, at the bar's right end",
    )
    .instance(
        "text",
        "the environment and the shown title are plain text rather than Labels: a Label paints foreground on its own element (gpui-component/label.rs, Label), which would hide the colour native_theme_gpui::geometry::status_bar gives the bar",
    )
}

/// `info` saying how wide the strip is where the pointer takes hold of a
/// splitter under `r`.
fn grab_width(info: WidgetInfo, r: &NtTheme) -> WidgetInfo {
    /// gpui-base's own band (`resizable/resize_handle.rs`, `HANDLE_SIZE`,
    /// `HANDLE_PADDING`).
    const BAND: f32 = 9.0;
    let stated = r.splitter.grab_width;
    match stated.map(|width| width.max(r.splitter.divider_width)) {
        Some(width) if width > BAND => info.config(
            "grab width",
            format!(
                "splitter.grab_width, {}px, centred on the line's box: gpui-base's band and beside it a strip that hands a press on to it (native-theme-gpui/widgets/splitter/grab.rs, Grab)",
                px_text(width)
            ),
        ),
        _ => info.not_themeable(
            "grab width",
            "gpui-base's own band: the theme states no splitter.grab_width, or one narrower than the band, which is not taken (native-theme-gpui/widgets/splitter.rs, splitter_unmapped)",
        ),
    }
}

/// A handle of the window's resizable group (showcase-app spec §1.1, §4.3.5), between the
/// panels `between` names, under the installed 0.8.0 theme `native`, or
/// gpui-component's `t` where none is.
pub fn resize_handle(t: &Theme, between: &'static str, native: Option<&NtTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("ResizeHandle").variant(between).instance(
        "hit area",
        "the line's box, 1px past the boundary, with 4px on each side, gpui-base's band, which keeps the cursor and the drag and tells the renderer whether the pointer is on it, pressed or dragging (gpui-base/resizable/resize_handle.rs, ResizeHandle, ResizeHandleState); this info lies over it",
    );
    #[cfg(not(feature = "widgets"))]
    let native = native.filter(|_| false);
    let info = match native {
        Some(r) => grab_width(info, r)
            .instance(
                "drawn by",
                "native_theme_gpui::widgets::splitter_handle, which widgets::h_resizable installs (native-theme-gpui/widgets/splitter.rs, splitter_handle): splitter.handle in a PartFrame at the state gpui-base tells, its colours mixed over the look's transition, where the theme states one",
            )
            .colors(stated_claim(
                "line",
                "splitter.handle(NONE).fill",
                fill_of(
                    &r.splitter.handle(WidgetState::NONE),
                    "splitter.handle(NONE).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "line under the pointer",
                "splitter.handle(HOVER).fill",
                fill_of(
                    &r.splitter.handle(WidgetState::HOVER),
                    "splitter.handle(HOVER).fill",
                ),
                "showcase",
            ))
            .colors(stated_claim(
                "line pressed and dragged",
                "splitter.handle(PRESSED).fill",
                fill_of(
                    &r.splitter.handle(WidgetState::PRESSED),
                    "splitter.handle(PRESSED).fill",
                ),
                "showcase",
            ))
            .config(
                "grip",
                match r.splitter.grip(WidgetState::NONE) {
                    grip if !grip.stated.contains(native_theme::PartStated::FILL) => {
                        "none at rest: the theme states no fill for splitter.grip".to_string()
                    }
                    grip => match grip.min_size {
                        [Some(across), Some(along)] => format!(
                            "{}px across the split and {}px along it, over the line's middle: splitter.grip",
                            px_text(across),
                            px_text(along)
                        ),
                        _ => "none: the theme states a fill and no size for splitter.grip (native-theme-gpui/widgets/splitter.rs, splitter_unmapped)".to_string(),
                    },
                },
            )
            .config(
                "width",
                format!(
                    "splitter.divider_width, {}px, from the boundary back over the side panel's edge: the handle gives its line a 1px box past the boundary and lays it out absolutely (native-theme-gpui/widgets/splitter.rs, HANDLE_SIZE), so the side panel's content keeps clear of the line by the width beyond that 1px (native-theme-gpui/widgets/splitter.rs, splitter_reserve), and the line takes a margin of neither panel",
                    px_text(r.splitter.divider_width)
                ),
            ),
        None => info
            .instance(
                "drawn by",
                "gpui-component's resize_handle_appearance: no native theme the connector's splitter draws is installed (gpui-component/resizable.rs, resize_handle_appearance)",
            )
            .color(claim(
                "line",
                "border",
                t.border,
                "gpui-component/resizable.rs:119",
            ))
            .color(claim(
                "pill under the pointer",
                "muted_foreground",
                t.muted_foreground,
                "gpui-component/resizable.rs:134",
            ))
            .not_themeable(
                "width",
                "a 1px hairline, and under the pointer a 3px pill along it, 20px long hovered, 28px pressed and 44px dragged, at 35%, 60% and 90% (gpui-component/resizable.rs, INDICATOR_THICKNESS, indicator): literals",
            ),
    };
    info
        .instance(
            "drag",
            "moves the boundary to the pointer until a panel reaches PANEL_MIN_SIZE, 100px, the least a panel takes unless it sets a size range of its own (gpui-base/resizable/mod.rs, PANEL_MIN_SIZE; gpui-base/resizable/panel.rs, size_range); the body's panels set none. The side panel keeps the width it leaves when it hides and comes back",
        )
}

/// `info` saying where a rule states `hovered`'s stroke (`menu.item(HOVER)`)
/// in a form gpui cannot draw, which no outline then takes: the home is
/// unmapped, not unstated (`demo::state_stroke_unmapped`).
#[cfg(not(feature = "widgets"))]
pub(super) fn hovered_menu_edge_unmapped(
    info: WidgetInfo,
    hovered: &native_theme::PartStyle,
) -> WidgetInfo {
    if crate::demo::state_stroke_unmapped(hovered) {
        info.config(
            "hovered item edge",
            "not mapped: a rule states menu.item(HOVER).stroke for the hover state in a form gpui cannot draw (not one stroke of one colour, nor none), so a hovered item has no outline, as gpui-component's own has none (0.8.0 spec §10, rule 0; menu/menu_item.rs, MenuItemElement::render)",
        )
    } else {
        info
    }
}

/// What a menu row's outline is while the mouse button is held on it, where
/// `edge` is `demo::menu_pressed_edge`'s: the stroke a rule states for
/// `menu.item(PRESSED)`, or where none does, the hover outline, which
/// `hovered` says the row has.
#[cfg(not(feature = "widgets"))]
pub(super) fn pressed_menu_edge(
    info: WidgetInfo,
    edge: Option<(Hsla, Pixels)>,
    hovered: bool,
    pressed: &native_theme::PartStyle,
) -> WidgetInfo {
    let unmapped = crate::demo::state_stroke_unmapped(pressed);
    match edge {
        None if unmapped => info.config(
            "pressed item edge",
            if hovered {
                "not mapped: a rule states menu.item(PRESSED).stroke for the pressed state in a form gpui cannot draw (not one stroke of one colour, nor none), so a pressed item keeps the hover outline, gpui-component's own, which draws a pressed item as a hovered one (0.8.0 spec §10, rule 0; menu/menu_item.rs, MenuItemElement::render)"
            } else {
                "not mapped: a rule states menu.item(PRESSED).stroke for the pressed state in a form gpui cannot draw (not one stroke of one colour, nor none), so a pressed item has no outline, as gpui-component's own has none (0.8.0 spec §10, rule 0; menu/menu_item.rs, MenuItemElement::render)"
            },
        ),
        Some((_, width)) if width.as_f32() > 0.0 => info.config(
            "pressed item edge",
            format!(
                "the stroke a rule states for menu.item(PRESSED), asked of the pressed state alone (0.8.0 spec §2, from_state), {}px, in place of the hover outline while the mouse button is held on an item",
                px_text(width.as_f32())
            ),
        ),
        Some(_) => info.config(
            "pressed item edge",
            "none while the mouse button is held on an item: the stroke a rule states for menu.item(PRESSED) is none or 0 wide (0.8.0 spec §10, rule 2)",
        ),
        None if hovered => info.config(
            "pressed item edge",
            "the hover outline, while the mouse button is held on an item too: no rule states a stroke for menu.item(PRESSED), and gpui-component draws a pressed item as a hovered one, with a hover style and no pressed one (menu/menu_item.rs, MenuItemElement::render)",
        ),
        None => info,
    }
}

/// How a Dialog enters, as `geometry::dialog_entrance` gives the installed
/// 0.8.0 theme's `dialog.entrance` (`demo::entrance_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemedEntrance {
    /// The theme states an entrance without motion, which the Dialog takes
    /// as `DialogEntrance::None`.
    NoneStated,
    /// No 0.8.0 theme is installed, or it states no `dialog.entrance`: the
    /// Dialog keeps upstream's default entrance.
    Unstated,
    /// The theme states the entrance in a form gpui cannot take, at the
    /// home named (0.8.0 spec §10, rule 4): the Dialog keeps upstream's default
    /// entrance, and the note says why.
    Unmapped(&'static str),
    /// The theme states an entrance with motion, which the Dialog takes as
    /// `DialogEntrance::Fade`.
    Stated,
}

/// The animation `note` of a Dialog entering as `entrance`, with the home
/// gpui cannot take where the theme states the entrance in such a form.
fn entrance_note(entrance: ThemedEntrance, note: &str) -> String {
    match entrance {
        ThemedEntrance::Unmapped(home) => format!(
            "{note}; the theme states the entrance in a form gpui cannot take ({home}), so the showcase keeps that default entrance"
        ),
        _ => note.to_string(),
    }
}

/// The Dialog's own colours, which every Dialog the showcase opens paints:
/// the surface, its edge, and the backdrop behind it; and what upstream
/// builds around the parts it is given. `close_button` is whether the Dialog
/// draws its close button, `reported` the parts that report it,
/// `reduce_motion` gpui's reduced motion while it is drawn, `entrance`
/// how it enters as `geometry::dialog_entrance` gives the theme's
/// `dialog.entrance`, and `styled` whether `geometry::dialog` refined it,
/// whose geometry line then names the surface's fill and edge.
pub(super) fn dialog_surface(
    info: WidgetInfo,
    t: &Theme,
    reduce_motion: bool,
    entrance: ThemedEntrance,
    styled: bool,
    close_button: bool,
    reported: &str,
) -> WidgetInfo {
    let info = if close_button {
        info.not_themeable(
            "own icons",
            super::own_icons("the close button's Close (dialog/dialog.rs, Dialog::render)"),
        )
    } else {
        info
    };
    // geometry::dialog paints the surface and its edge with
    // dialog.panel.fill and dialog.panel.stroke.color, which no ThemeColor
    // field holds, over upstream's.
    let info = if styled {
        info
    } else {
        info.color(claim(
            "bg",
            "background",
            t.background,
            "gpui-component/dialog/dialog.rs:909",
        ))
        .color(claim(
            "border",
            "border",
            t.border,
            "gpui-component/dialog/dialog.rs:911",
        ))
        .not_themeable(
            "fill",
            "the window's own background, not the popover colour: a dialog is a surface, not a popup (dialog/dialog.rs, Dialog); geometry::dialog gives it dialog.panel.fill where a native theme is installed",
        )
    };
    info.color(claim(
        "backdrop",
        "overlay",
        t.overlay,
        "gpui-component/dialog/dialog.rs:421",
    ))
    .not_themeable(
        "width",
        "upstream's 448px default, the showcase setting none of its own (dialog/dialog.rs, DialogProps); where a native theme is installed geometry::dialog holds it at least dialog.panel.min_size[0] and geometry::dialog_max_width caps it at dialog.panel.max_size[0]. Where max_w caps it below the width asked for, the Dialog is centred on the capped width (dialog/dialog.rs, Dialog::render)",
    )
    .not_themeable(
        "backdrop motion",
        "the backdrop is painted with the Dialog's own layer, so it fades in and out with the Dialog wherever the Dialog fades (dialog/dialog.rs, Dialog::render, paint_overlay)",
    )
    .not_themeable(
        "placement",
        "anchored at its top a tenth of the viewport's height down, 16px lower for each dialog open beneath it, and moved up to gpui-component's lg spacing from the edge where it is too tall to fit there: upstream's default where the caller sets no Dialog::margin_top, and the showcase sets none (dialog/dialog.rs, Dialog::render, lines 757-770). Where the theme states dialog.placement, geometry::dialog_placement centres it in the window instead (dialog/dialog.rs, Dialog::centered)",
    )
    .not_themeable(
        "animation",
        entrance_note(entrance, match (entrance, reduce_motion) {
            (ThemedEntrance::NoneStated, _) => "none: the theme states an entrance without motion (dialog.entrance), which geometry::dialog_entrance gives as DialogEntrance::None, so the Dialog appears at rest at once and leaves at once, reduced motion on or off (dialog/entrance.rs, DialogEntrance::None; dialog/dialog.rs, Dialog::exit_duration)",
            (ThemedEntrance::Unstated | ThemedEntrance::Unmapped(_), true) => "none: reduced motion is on, so the Dialog appears at rest at once and leaves at once (dialog/dialog.rs, Dialog::exit_duration, lines 653-655), where it would slide and fade in as it opens, and out as it closes, over 0.25s on a literal curve, the same both ways, not the theme's motion tokens -- the default entrance, which the showcase keeps where the theme states no dialog.entrance (dialog/entrance.rs, DialogEntrance::SlideDown; dialog/dialog.rs, ANIMATION_DURATION; dialog/dialog.rs, Dialog::exit_duration, lines 652-662; dialog/dialog.rs, Dialog::motion_transition, lines 664-674; gpui-component/root.rs, WindowState::dialog_layer, lines 439-445)",
            (ThemedEntrance::Unstated | ThemedEntrance::Unmapped(_), false) => "a 0.25s slide and fade on a literal curve, not the theme's motion tokens, in as the Dialog opens and out as it closes, on the same curve and duration both ways: the default entrance, which the showcase keeps where the theme states no dialog.entrance; Dialog::entrance's Fade and FadeSlide take the motion tokens instead (dialog/entrance.rs, DialogEntrance::SlideDown; dialog/dialog.rs, ANIMATION_DURATION; dialog/dialog.rs, Dialog::exit_duration, lines 652-662; dialog/dialog.rs, Dialog::motion_transition, lines 664-674; gpui-component/root.rs, WindowState::dialog_layer, lines 439-445)",
            (ThemedEntrance::Stated, true) => "none: reduced motion is on, so the Dialog appears at rest at once and leaves at once (dialog/dialog.rs, Dialog::exit_duration, lines 653-655), where it would fade in place as it opens, and out as it closes, over the motion tokens' duration_normal on their easing_enter, the same both ways, held within 0 to 1 since it drives the opacity (dialog/dialog.rs:672, clamp) -- DialogEntrance::Fade, which geometry::dialog_entrance gives the theme's dialog.entrance (dialog/entrance.rs, DialogEntrance::Fade; dialog/dialog.rs, Dialog::entrance; dialog/dialog.rs, Dialog::exit_duration, lines 652-662; dialog/dialog.rs, Dialog::motion_transition, lines 664-674; gpui-component/root.rs, WindowState::dialog_layer, lines 439-445)",
            (ThemedEntrance::Stated, false) => "a fade in place over the motion tokens' duration_normal on their easing_enter, held within 0 to 1 since it drives the opacity (dialog/dialog.rs:672, clamp), not a literal, in as the Dialog opens and out as it closes, on the same curve and duration both ways: DialogEntrance::Fade, which geometry::dialog_entrance gives the theme's dialog.entrance, the nearest entrance gpui-component draws (dialog/entrance.rs, DialogEntrance::Fade; dialog/dialog.rs, Dialog::entrance; dialog/dialog.rs, Dialog::exit_duration, lines 652-662; dialog/dialog.rs, Dialog::motion_transition, lines 664-674; gpui-component/root.rs, WindowState::dialog_layer, lines 439-445)",
        }),
    )
    .instance(
        "unreported",
        if close_button {
            format!(
                "the surface's padding and its close button show no info of their own: upstream builds the surface, and the button on it, around what the showcase passes in, with no hook for an element of the caller's (dialog/dialog.rs, Dialog::render, lines 888-1004), so only {reported} report"
            )
        } else {
            format!(
                "the surface's padding shows no info of its own: upstream builds the surface around what the showcase passes in, with no hook for an element of the caller's (dialog/dialog.rs, Dialog::render, lines 888-1004), so only {reported} report"
            )
        },
    )
}

/// The command palette's Dialog (showcase-app spec §2.8), drawn while gpui's
/// `reduce_motion` is as given. Its geometry lines are recorded where
/// `demo::command_palette` applies the builders; its info target is the
/// title, because the Command fills the rest of its content. `entrance` as
/// `dialog_surface`'s.
pub fn palette_dialog(
    t: &Theme,
    reduce_motion: bool,
    entrance: ThemedEntrance,
    styled: bool,
) -> WidgetInfo {
    dialog_surface(
        WidgetInfo::new("Dialog").variant("Command Palette"),
        t,
        reduce_motion,
        entrance,
        styled,
        true,
        "the title and the content",
    )
    .instance(
        "opens",
        "on OpenCommandPalette: View > Command Palette, Ctrl+K (Cmd+K on macOS), or the toolbar's Command Palette button",
    )
    .instance(
        "closes",
        "when an entry runs, on Escape with an empty query, from its close button, or on a click on the backdrop 34px or more below the window's top -- TITLE_BAR_HEIGHT, whether or not a title bar is drawn there (title_bar.rs:21; dialog/dialog.rs:850; gpui-base/dialog.rs:778). Under client-side decorations upstream anchors the dialog's host and backdrop inside window_paddings, the inset of the client decoration's shadow (gpui-component/dialog/dialog.rs:838-844)",
    )
}

/// The command palette's `Command` (showcase-app spec §2.8), unbordered inside its
/// Dialog, its entries' icons from the icon theme named `set`.
pub fn command_palette(t: &Theme, set: &str) -> WidgetInfo {
    WidgetInfo::new("Command")
        .instance("match highlight", HIGHLIGHT_OFF)
        .not_themeable(
            "own icons",
            super::own_icons("Search before its query field, and Check beside a checked entry (command/state.rs, CommandState)"),
        )
        .color(claim(
            "surface bg",
            "popover",
            t.popover,
            "gpui-component/command/state.rs:1398",
        ))
        .color(claim(
            "surface text",
            "popover_foreground",
            t.popover_foreground,
            "gpui-component/command/state.rs:1399",
        ))
        .color(claim(
            "search divider",
            "border",
            t.border,
            "gpui-component/command/state.rs:1415",
        ))
        .color(claim(
            "search icon",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/command/state.rs:1427",
        ))
        .color(claim(
            "group label",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/command/state.rs:1158",
        ))
        .color(claim(
            "row icon",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/command/state.rs:1275",
        ))
        .color(claim(
            "highlighted row",
            "accent",
            t.accent,
            "gpui-component/command/state.rs:1146",
        ))
        .color(claim(
            "highlighted row text",
            "accent_foreground",
            t.accent_foreground,
            "gpui-component/command/state.rs:1147",
        ))
        .color(claim(
            "empty text",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/command/state.rs:1350",
        ))
        .not_themeable(
            "geometry",
            "none: no geometry:: builder reaches it. Rows are text_sm with rem paddings, and the list is at most 18.75rem tall (command/command.rs, CommandOptions)",
        )
        .not_themeable(
            "edge",
            "none: bordered(false), as upstream advises for a palette inside a frame of its own such as a Dialog (command/command.rs, Command::bordered)",
        )
        .not_themeable(
            "query field",
            "an Input with appearance(false): it draws no background and no border of its own, so the surface shows through (command/state.rs, CommandState)",
        )
        .instance(
            "accent is the menu highlight",
            "the highlighted row takes the token a menu row's hover takes, which the connector fills from the platform's menu hover colour, so the palette follows the platform's menu hover rather than a list selection (native-theme-gpui/colors.rs, assign_core)",
        )
        .not_themeable(
            "scrollbar",
            "the list scrolls inside the Command, with a Scrollbar laid over it, on an element no refinement reaches, so geometry::scrollbar_gutter cannot keep the rows clear of the bar -- Tier U (command/state.rs, CommandState)",
        )
        .instance(
            "entries",
            "every page, then the presets the theme settings' preset switch offers -- default, and those Preset::list_for_platform lists -- then the three colour modes. Each runs an action: ShowPage, SetPreset or SetColorMode",
        )
        .instance(
            "entry icons",
            format!("{set}'s, the icon theme the theme settings' Icon theme Select chose, in the row icon colour above; an entry whose icon that icon theme holds no SVG of one colour for shows its label alone, and no other icon theme's icon stands in. The search icon is upstream's own (command/state.rs, CommandState)"),
        )
        .instance(
            "keys",
            "typing filters the entries by label and keyword, Up and Down move the highlight, Enter runs the highlighted entry and closes the palette, and Escape clears the query, then closes it (command/state.rs, on_action_cancel)",
        )
}

/// What every `Sheet` the showcase opens paints -- at the `side` edge of the
/// window, drawn while gpui's `reduce_motion` is as given -- and what upstream
/// builds around its title, which alone reports it; `rest` names the part of
/// the surface that shows no info.
pub(super) fn sheet_surface(
    info: WidgetInfo,
    t: &Theme,
    side: SheetSide,
    reduce_motion: bool,
    rest: &str,
) -> WidgetInfo {
    let info = info
        .color(claim(
            "bg",
            "background",
            t.background,
            "gpui-component/sheet.rs:220",
        ))
        .color(claim(
            "border",
            "border",
            t.border,
            "gpui-component/sheet.rs:221",
        ))
        .color(claim(
            "backdrop",
            "overlay",
            t.overlay,
            "gpui-component/dialog/dialog.rs:421",
        ))
        .not_themeable(
            "fill",
            "the window's own background, not the popover colour, as a Dialog's (gpui-component/sheet.rs, Sheet)",
        )
        .not_themeable(
            "own icons",
            super::own_icons("the close button's Close (gpui-component/sheet.rs, Sheet::render)"),
        );
    let info = match side {
        SheetSide::Right => info
            .not_themeable(
                "edge",
                "a 1px rule of border along its left edge, the one facing the window, a literal (gpui-component/sheet.rs, Sheet::render)",
            )
            .not_themeable(
                "top margin",
                "Theme::sheet.margin_top, a gpui-component setting the connector leaves at its default of TITLE_BAR_HEIGHT, 34px (sheet.rs, SheetSettings). native-theme states no sheet",
            ),
        SheetSide::Bottom => info
            .not_themeable(
                "edge",
                "a 1px rule of border along its top edge, the one facing the window, a literal (gpui-component/sheet.rs, Sheet::render)",
            )
            .not_themeable(
                "top margin",
                "none: a bottom Sheet sits on the window's bottom edge and spans its width, so Theme::sheet.margin_top does not reach it (gpui-component/sheet.rs, Sheet::render)",
            ),
    };
    info.not_themeable(
        "scrollbar",
        "the body scrolls on an element the Sheet builds itself, and a Sheet's refinement lands on its surface, not there -- Tier U (gpui-component/sheet.rs, Sheet)",
    )
    .not_themeable(
        "animation",
        if reduce_motion {
            "none: reduced motion is on, so the Sheet appears in place at once, where it would slide in over 0.15s, a literal, not the theme's motion tokens (gpui-component/sheet.rs, Sheet::render; gpui/elements/animation.rs, AnimationExt)"
        } else {
            "a 0.15s literal slide, not the theme's motion tokens (gpui-component/sheet.rs, Sheet)"
        },
    )
    .instance(
        "unreported",
        format!(
            "only the title reports the Sheet: upstream builds the surface, its title row, padding and close button around what the showcase passes in, with no hook for an element of the caller's (gpui-component/sheet.rs, Sheet::render, lines 205-301), so {rest} shows no info"
        ),
    )
}

/// The Preferences `Sheet` (showcase-app spec §2.8), drawn while gpui's `reduce_motion`
/// is as given; its info target is its title.
pub fn preferences_sheet(t: &Theme, reduce_motion: bool) -> WidgetInfo {
    sheet_surface(
        WidgetInfo::new("Sheet").variant("Preferences"),
        t,
        SheetSide::Right,
        reduce_motion,
        "the rest of the surface around the Settings",
    )
    .instance(
        "width",
        "PREFERENCES_WIDTH, the showcase's own: the model states no sheet",
    )
    .instance(
        "opens",
        "on OpenPreferences: Theme > Preferences…, Ctrl+, (Cmd+, on macOS) or the toolbar's Preferences button",
    )
}

/// What every `Settings` the showcase builds paints and cannot be given:
/// the Preferences sheet's and the Layout page's, named `variant`.
pub(super) fn settings(t: &Theme, variant: &'static str) -> WidgetInfo {
    WidgetInfo::new("Settings")
        .variant(variant)
        .color(claim(
            "sidebar bg",
            "sidebar",
            t.sidebar,
            "gpui-component/sidebar/mod.rs:457",
        ))
        .color(claim(
            "sidebar text",
            "sidebar_foreground",
            t.sidebar_foreground,
            "gpui-component/sidebar/mod.rs:458",
        ))
        .color(claim(
            "page item",
            "sidebar_accent",
            t.sidebar_accent,
            "gpui-component/sidebar/menu.rs:990",
        ))
        .color(claim(
            "header rule",
            "border",
            t.border,
            "gpui-component/setting/page.rs:311",
        ))
        .color(claim(
            "page description",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/setting/page.rs:347",
        ))
        .color(claim(
            "item description",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/setting/item.rs:388",
        ))
        .not_themeable(
            "group",
            "no fill and no edge: a Settings uses GroupBoxVariant::Normal unless with_group_variant picks another (setting/settings.rs, with_group_variant). A SettingGroup is not an element the showcase can wrap -- the page renders it (setting/group.rs, SettingGroup) -- so it reports here",
        )
        .not_themeable(
            "scrollbar",
            "the page lays its scrollbar over the body's right edge and takes no refinement -- Tier U (setting/page.rs, SettingPage); the group is padded by the platform's groove width instead (setting/group.rs, SettingGroup)",
        )
        .not_themeable(
            "divider",
            "gpui-component's own renderer, a border hairline with a muted_foreground pill, installed inside Settings (setting/settings.rs, Settings; resizable.rs, resize_handle_appearance), which no caller can replace, so splitter.* does not reach it",
        )
        .instance(
            "keyboard",
            "the sidebar's search box is one Tab stop and the rows of all its sections one more, a SidebarMenu per section sharing it (gpui-component/setting/settings.rs, Settings; gpui-component/sidebar/menu.rs, SidebarKeyboard); Up, Down, Home and End move the focused row across the sections, and Enter and Space choose it (gpui-component/sidebar/menu.rs, navigate_menu)",
        )
        .not_themeable(
            "focused row",
            "marked as a focused control is (gpui-component/sidebar/menu.rs:1082-1083, focus_ring_style): the 3px band in ring at alpha 0.5 round it while Theme::focus_ring is on, else a 1px line at its edge in ring (gpui-component/styled.rs, focus_style), only while the last input was the keyboard, so after a key press and until the next pointer move or press",
        )
}

/// The Settings inside the Preferences sheet (showcase-app spec §2.8). Its geometry line
/// is recorded where `demo::preferences` applies the builder to its group.
pub fn preferences_settings(t: &Theme) -> WidgetInfo {
    settings(t, "Preferences")
        .not_themeable(
            "own icons",
            super::own_icons("Search before its sidebar's search field (setting/settings.rs, Settings), Undo2 on the reset button a page shows while one of its settings can be reset (setting/page.rs, SettingPage), and Minus and Plus on the text scale's step buttons (setting/fields/number.rs, NumberField; input/number_input.rs, NumberInput)"),
        )
        .not_themeable(
            "layout",
            "the label above the field wherever the page is at most 480px wide, as it is in this sheet (setting/settings.rs, STACKED_LAYOUT_MAX_WIDTH)",
        )
        .instance(
            "preferences",
            "the four AccessibilityPreferences fields the installed native theme was asked for; a change is recorded, and the showcase's _preferences observer installs the theme again: resolved for the context they make and installed with native_theme_gpui::apply (Showcase::install). A theme without the contrast level asked for is resolved at the nearest level below it, which the High contrast switch's info says. The desktop's own settings are not changed. A preference set here stays across theme switches and reloads; the others are the desktop's, read again at every theme install, so a change made on the desktop while the showcase runs lands with the next switch or reload",
        )
        .instance(
            "text scale",
            "1.0 to 2.25 in steps of 0.25: Windows' TextScaleFactor range (platform-facts §1.2.7) in the showcase's own steps; the model states no range",
        )
        .color(claim(
            "step glyph at a bound, at 50%",
            "secondary_foreground",
            t.secondary_foreground.opacity(0.5),
            "gpui-component/input/number_input.rs:164",
        ))
        .instance(
            "text scale bounds",
            "the field's bounds are 1.0 and 2.25, and a step button at its bound is disabled (gpui-base/number_input.rs, is_at_bound), so at a text scale of 1 the minus button is disabled",
        )
}

/// What the Preferences sheet's "Right to left" switch sets.
pub const LAYOUT_DIRECTION: &str = "gpui-base's LayoutDirection global, which gpui-component's and the connector's widgets and the showcase's own rows follow, and the direction of the ThemeContext the installed native theme is then resolved for again (Showcase::install). The showcase starts left to right whatever the desktop's language; the desktop's own settings are not changed";

/// One of the Preferences sheet's switches, `checked` or not, `disabled`
/// while no native theme is installed, its checked track handed the
/// installed 0.8.0 theme `native`'s `switch.track(CHECKED).fill` through
/// `native_theme_gpui::variants::switch_color` where that maps it.
pub fn preference_switch(
    t: &Theme,
    field: &'static str,
    checked: bool,
    disabled: bool,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let info = WidgetInfo::new("Switch").variant(match (checked, disabled) {
        (_, true) => "disabled",
        (true, false) => "on",
        (false, false) => "off",
    });
    // Where `variants::switch_color` cannot map the installed theme's checked
    // track, the switch keeps upstream's and the info names the home.
    let info = match native.map(native_theme_gpui::variants::switch_color) {
        Some(read) => info.fill_read("on track", &read),
        None => info,
    };
    let native = native.filter(|r| native_theme_gpui::variants::switch_color(r).is_ok());
    let on = native
        .map(|r| {
            stated_claim(
                "track",
                "switch.track(CHECKED).fill",
                fill_of(
                    &r.switch.track(WidgetState::CHECKED),
                    "switch.track(CHECKED).fill",
                ),
                "showcase",
            )
        })
        .unwrap_or_default();
    let info = match (checked, disabled, on) {
        (_, true, _) => info.not_themeable(
            "disabled",
            "the title and description at half opacity, and the field, which the showcase draws itself through SettingField::render, at half opacity too, over the Switch's own disabled look (setting/item.rs, SettingItem): its track at half alpha, and its thumb at half alpha over an opaque disc of the background's colour (gpui-component/switch.rs, Switch)",
        ),
        (true, false, on) => info.colors(on.or_own(claim(
            "track",
            "primary",
            t.primary,
            "gpui-component/switch.rs:207",
        ))),
        (false, false, _) => info.color(claim(
            "track",
            "switch",
            t.switch,
            "gpui-component/switch.rs:208",
        )),
    };
    info.color(if disabled {
        claim(
            "thumb, at 50%",
            "switch_thumb",
            t.switch_thumb.opacity(0.5),
            "gpui-component/switch.rs:214",
        )
    } else {
        claim(
            "thumb",
            "switch_thumb",
            t.switch_thumb,
            "gpui-component/switch.rs:214",
        )
    })
    .not_themeable(
        "size",
        "Tier U: track and thumb are rem literals per Size, on children of the wrapper a refinement lands on (gpui-component/switch.rs, Switch), while the model states switch.track(NONE).min_size[0], switch.track(NONE).min_size[1] and switch.thumb(CHECKED).min_size[0]",
    )
    .not_themeable(
        "on track",
        "primary by default; Switch::color replaces it, and the showcase hands it native_theme_gpui::variants::switch_color, the model's switch.track(CHECKED).fill, where a 0.8.0 theme that states it is installed (gpui-component/switch.rs, Switch; native-theme-gpui/mapping/variants.rs, switch_color)",
    )
    .instance(
        "preference",
        match field {
            "reduce_motion" => "reduce_motion: a click installs the preferences with it flipped: the theme is resolved again with its motion reduced or full, and native_theme_gpui::apply forwards it to gpui's reduced motion; off is no request: it undoes only the connector's own switch (native-theme-gpui lib.rs, forward_reduce_motion), so an OS request keeps motion reduced whatever the switch shows",
            "high_contrast" => "high_contrast: a click installs the preferences with it flipped",
            _ => "reduce_transparency: a click installs the preferences with it flipped",
        },
    )
    .instance(
        "field",
        "the showcase's own Switch, built as upstream's switch field builds one (setting/fields/bool.rs, BoolField) but in a SettingField::render slot, so it can report itself",
    )
}

/// The About dialog (showcase-app spec §2.8). Its geometry lines are recorded where
/// `demo::about` applies the builders; its title and its content report it.
/// `gapped` is whether the installed theme states the gap between its lines,
/// `reduce_motion` gpui's reduced motion while it is drawn, `entrance` and
/// `styled` as `dialog_surface`'s.
pub fn about_dialog(
    t: &Theme,
    gapped: bool,
    reduce_motion: bool,
    entrance: ThemedEntrance,
    styled: bool,
) -> WidgetInfo {
    dialog_surface(
        WidgetInfo::new("Dialog").variant("About"),
        t,
        reduce_motion,
        entrance,
        styled,
        true,
        "the title and the content",
    )
    .instance(
            "content",
            "this crate's name and the version Cargo built it at. Upstream's versions are not repeated: the link opens the README's Compatibility table, which states them",
        )
        .instance(
            "line gap",
            if gapped {
                "layout.widget_gap, as the installed theme states it now"
            } else {
                "none: no installed theme states layout.widget_gap, and the showcase sets no gap of its own"
            },
        )
        .instance("opens", "on OpenAbout: Help > About")
}

/// The About dialog's link to the README's Compatibility table: the
/// Typography page's Link, pointing somewhere else, refined by
/// `native_theme_gpui::geometry::link` by `underline`, whether the installed 0.8.0
/// theme's `link.label(NONE).decoration` underlines it, as every Link is.
pub fn about_link(t: &Theme, underline: Option<bool>) -> WidgetInfo {
    super::typography::link(t, underline).instance(
        "target",
        "the connector README at this version's tag, v-prefixed as the text says, at its Compatibility heading. The tag exists once the version is released; before that the page is missing",
    )
}

/// The Alert that reports a theme that failed to load (showcase-app spec §2.5): the
/// Feedback page's Error Alert, as a banner, showing `icon` of the icon theme
/// named `set`.
pub fn theme_error_alert(t: &Theme, icon: &ChromeIcon, set: &str) -> WidgetInfo {
    super::feedback::alert(t, Severity::Error, true)
        .instance(
            "message",
            "why the theme failed to load, as the loader reported it. The theme installed before stays, in the colour mode asked for, and the next theme that loads clears the Alert",
        )
        .instance(
            "icon",
            chrome_icon_note(
                icon,
                set,
                "an Alert always holds an Icon (alert.rs, Alert), so the showcase hands it an empty one, sized to nothing and invisible, which gpui never paints (gpui/elements/div.rs, Interactivity::paint); the message keeps the gap an icon would have beside it",
            ),
        )
}
