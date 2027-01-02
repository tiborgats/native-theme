//! The inspector (showcase-app spec §2.6): what the theme sets on the widget the pointer
//! settled on, and what the theme and the window set that no widget carries.
//!
//! Only its TabBar reports itself. Everything below the TabBar is built
//! without `.info()` (showcase-app spec §4.4), so moving the pointer into the inspector to
//! read or copy leaves the info in place.

use gpui::{
    ClipboardItem, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled,
    Subscription, WeakEntity, Window, div, prelude::*,
};
use gpui_component::{
    ActiveTheme, Sizable as _, StyledExt,
    button::{Button, ButtonVariants as _},
    label::Label,
    v_flex, window_paddings,
};
use native_theme_gpui::ActiveNativeTheme as _;
use native_theme_showcase_support::info::{InfoRow, ListedInfo};
use native_theme_showcase_support::status::{DrawnFamily, defined_size};
use native_theme_showcase_support::{info as support_info, values as support_values};
use std::borrow::Cow;
use std::sync::Arc;

use crate::app::Showcase;
use crate::demo::TabBarKind;
use crate::elements::{self, ListedExt as _};
use crate::info::{InfoRegistry, Note, WidgetInfo, as_rgba, leaves, stated};
use crate::support::{
    NativeStyled, frame_drawer, geometry, ghost_variant, h_row, metric, refined, with_gap,
    with_padding,
};
use crate::{
    INSPECTOR_COPY, INSPECTOR_HINT, INSPECTOR_INFO, INSPECTOR_PANEL, INSPECTOR_TABS,
    INSPECTOR_TITLE, INSPECTOR_TOKENS_NOTE, demo, probe,
};

/// The inspector's two views, in the order its TabBar shows them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum InspectorTab {
    Widget,
    Theme,
}

impl InspectorTab {
    const ALL: [Self; 2] = [Self::Widget, Self::Theme];

    fn index(self) -> usize {
        match self {
            Self::Widget => 0,
            Self::Theme => 1,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Widget => "Widget",
            Self::Theme => "Theme",
        }
    }

    /// The debug selector of the view's tab.
    pub(crate) fn tab(self) -> &'static str {
        match self {
            Self::Widget => "inspector-tab-widget",
            Self::Theme => "inspector-tab-theme",
        }
    }
}

pub(crate) struct Inspector {
    ui: Entity<InfoRegistry>,
    /// Where the inspector reads the installed theme's fonts and layout, and
    /// the look the Widget tab is drawn in (`Showcase::panel_look`).
    showcase: WeakEntity<Showcase>,
    pub(crate) tab: InspectorTab,
    /// The title of what the last frame drew under the TabBar; `None` for
    /// the hint shown before any hover.
    pub(crate) title_drawn: Option<SharedString>,
    /// Where its content is scrolled (`support::gutter_scroll`).
    pub(crate) scroll: gpui::ScrollHandle,
    _registry: Subscription,
}

impl Inspector {
    pub(crate) fn new(
        ui: Entity<InfoRegistry>,
        showcase: WeakEntity<Showcase>,
        cx: &mut Context<Self>,
    ) -> Self {
        // The registry notifies when what it shows changes.
        let _registry = cx.observe(&ui, |_: &mut Self, _, cx| cx.notify());
        Self {
            ui,
            showcase,
            tab: InspectorTab::Widget,
            title_drawn: None,
            scroll: gpui::ScrollHandle::new(),
            _registry,
        }
    }

    /// The title of what the Widget tab shows, `None` for the hint: the
    /// status bar names the widget by this, so the two never disagree.
    pub(crate) fn shown_title(&self, cx: &gpui::App) -> Option<String> {
        self.ui.read(cx).shown().map(|info| shown_title(info))
    }

    /// The Widget tab: the shown info's title, a Copy button and its
    /// sections, or a hint before anything was hovered. An element
    /// of docs/showcase-elements.toml, under a native theme, shows in the
    /// list's form, as the iced and egui showcases show it
    /// ([`listed_info`]). With no native theme installed, a note says the
    /// swatches may not be what is painted.
    fn widget_tab(&mut self, gap: Option<gpui::Pixels>, cx: &mut Context<Self>) -> gpui::Div {
        let showcase = self.showcase.upgrade();
        let look = showcase
            .as_ref()
            .and_then(|showcase| showcase.read(cx).panel_look.as_ref());
        let shown = self.ui.read(cx).shown();
        let listed = shown.and_then(|info| {
            let element = elements::element(info.listed?)?;
            Some((element, info))
        });
        if let (Some(look), Some((element, info))) = (look, listed) {
            let (panel, title) = listed_info(&self.ui, look, element, info, cx);
            self.title_drawn = Some(title);
            return panel;
        }
        let muted = cx.theme().muted_foreground;
        let (title, copied, body) = match shown {
            Some(info) => (info.title(), info.to_text(), info_sections(info, gap, cx)),
            None => {
                self.title_drawn = None;
                // Prose, not a value's line: it wraps in the panel's width, as
                // the iced and egui showcases wrap it; its element is the
                // text's box, as wide as its widest line.
                let hint = div()
                    .debug_selector(|| INSPECTOR_HINT.into())
                    .relative()
                    .w_full()
                    .child(INFO_HINT)
                    .child(elements::record_text(
                        &self.ui,
                        "chrome.info.hint",
                        INFO_HINT,
                    ));
                return v_flex().items_start_dir(cx).child(match look {
                    Some(look) => look.text(hint).whitespace_normal().text_color(look.muted),
                    None => hint.text_sm().text_color(muted),
                });
            }
        };
        let title = SharedString::from(title);
        self.title_drawn = Some(title.clone());
        with_gap(v_flex(), gap)
            .debug_selector(|| INSPECTOR_INFO.into())
            .child(
                h_row(cx)
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .min_w_0()
                            .debug_selector(|| INSPECTOR_TITLE.into())
                            .child(Label::new(title).text_sm().font_semibold()),
                    )
                    // The 0.8.0 flat button, edged in its hovered outline
                    // where the theme states one. The theme states no
                    // padding for this small box, so upstream's stays and
                    // the edge lies around it.
                    .child(probe(
                        INSPECTOR_COPY,
                        refined(
                            demo::labelled(
                                &self.ui,
                                cx,
                                Button::new("inspector-copy"),
                                "inspector-copy",
                                "Copy",
                            )
                            .small(),
                            geometry(
                                cx,
                                native_theme_gpui::geometry::ghost_button_rest_own_padding,
                            )
                            .and_then(Result::ok)
                            .as_ref(),
                        )
                        .custom(ghost_variant(cx))
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()))
                        }),
                    )),
            )
            // A claim's value is the ThemeColor field it names, and upstream
            // paints many widgets from `Theme::tokens` instead, which a theme
            // can set apart from its fields (theme/schema.rs:1036, and the
            // test at :1370 asserting a pair that differs). Said only before
            // the connector's `apply` has run, while gpui-component's own
            // theme is up.
            .when(cx.native_theme().is_none(), |tab| {
                tab.child(
                    div().debug_selector(|| INSPECTOR_TOKENS_NOTE.into()).child(
                        Label::new(
                            "No native theme is installed, so the theme is gpui-component's own. \
                             The swatches show its ThemeColor fields, but upstream paints many \
                             widgets from Theme::tokens, which a theme can set apart from those \
                             fields: a swatch may not be the colour on screen.",
                        )
                        .text_sm()
                        .text_color(muted),
                    ),
                )
            })
            .child(body)
    }

    /// The Theme tab: what the Theme Config Inspector showed, and the facts
    /// of the window no hover target carries.
    fn theme_tab(
        &self,
        gap: Option<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let theme = cx.theme();
        let rows = vec![
            ("radius", format!("{}px", theme.radius.as_f32())),
            ("radius_lg", format!("{}px", theme.radius_lg.as_f32())),
            ("shadow", theme.shadow.to_string()),
            ("scrollbar_mode", format!("{:?}", theme.scrollbar_mode)),
        ];
        let font_rows = self
            .showcase
            .upgrade()
            .map(|showcase| font_rows(showcase.read(cx), cx))
            .unwrap_or_default();

        // The decorations the chrome was drawn for (`Showcase::frame`), so the
        // section and the chrome never disagree.
        let frame = self
            .showcase
            .upgrade()
            .map_or_else(|| window.window_decorations(), |s| s.read(cx).frame(window));
        let window_rows = window_rows(
            frame,
            window.client_inset(),
            window_paddings(window),
            crate::support::resolved(cx),
        );

        with_gap(v_flex(), gap)
            .child(section("Theme config"))
            .children(rows.into_iter().map(|(what, value)| row(what, value, cx)))
            .child(section("Fonts"))
            .children(
                font_rows
                    .into_iter()
                    .map(|(what, value)| row(what, value, cx)),
            )
            .child(section("Window"))
            .children(
                window_rows
                    .into_iter()
                    .map(|(what, value)| row(what, value, cx)),
            )
    }
}

/// The Theme tab's Fonts section: the installed theme's `typography.body`
/// and `typography.monospace` of `app`, each family by the family gpui draws
/// ([`DrawnFamilies::label`] of the stated family and `Theme::font_family`
/// or `mono_font_family`, the connector's `font_family` of it, once a native
/// theme is installed; the stated family alone before that, and
/// `(family not stated)` where the style states none), each size in the
/// unit the platform stated, like the Widget Info: these rows report the
/// theme's own definition, not the pixel value gpui lays out with.
pub(crate) fn font_rows(app: &Showcase, cx: &gpui::App) -> Vec<(&'static str, String)> {
    let (font, mono) = (&app.original_font, &app.original_mono_font);
    let theme = cx.theme();
    let families = DrawnFamilies::installed(app, cx);
    let label = |style: &native_theme::TextStyle, asked: &SharedString| {
        if !style.stated.contains(native_theme::TextStated::FAMILY) {
            return "(family not stated)".to_string();
        }
        families.as_deref().map_or_else(
            || style.family.to_string(),
            |f| f.label(&style.family, asked),
        )
    };
    vec![
        ("font_family", label(font, &theme.font_family)),
        ("font_size", defined_size(font)),
        ("mono_font_family", label(mono, &theme.mono_font_family)),
        ("mono_font_size", defined_size(mono)),
    ]
}

/// gpui's fallback stack, in its order: what `TextSystem::resolve_font` draws text in where
/// its text system finds no face of the family asked for, the first family it finds a face of.
/// The engine the showcase is built on picks its own list: [`OFFICIAL_GPUI_FALLBACK_STACK`]
/// or, with the `gpui-fast` feature, [`GPUI_FAST_FALLBACK_STACK`].
pub(crate) const GPUI_FALLBACK_STACK: [&str; 10] = if cfg!(feature = "gpui-fast") {
    GPUI_FAST_FALLBACK_STACK
} else {
    OFFICIAL_GPUI_FALLBACK_STACK
};

/// Official GPUI's fallback stack (gpui 0.3.0 `src/text_system.rs:264-275`, private).
/// `.ZedMono` and `.ZedSans` are aliases, which the platform text systems load as Lilex and
/// IBM Plex Sans (`gpui::font_name_with_fallbacks`, gpui 0.3.0 `:1390-1395`). Held against
/// the engine's lines by `tests::the_fallback_stack_copy_is_gpuis`.
pub(crate) const OFFICIAL_GPUI_FALLBACK_STACK: [&str; 10] = [
    ".ZedMono",
    ".ZedSans",
    "Helvetica",
    "Segoe UI",
    "Ubuntu",
    "Adwaita Sans",
    "Cantarell",
    "Noto Sans",
    "DejaVu Sans",
    "Arial",
];

/// GPUI Fast's fallback stack (gpui-fast 0.1.25 `src/text_system.rs:330-341`, private), which
/// names Lilex and IBM Plex Sans themselves: its `gpui::font_name_with_fallbacks` maps
/// `.SystemUIFont` alone (`:1453-1458`). Held against the engine's lines by
/// `tests::the_fallback_stack_copy_is_gpuis`.
pub(crate) const GPUI_FAST_FALLBACK_STACK: [&str; 10] = [
    "Lilex",
    "IBM Plex Sans",
    "Helvetica",
    "Segoe UI",
    "Ubuntu",
    "Adwaita Sans",
    "Cantarell",
    "Noto Sans",
    "DejaVu Sans",
    "Arial",
];

/// What gpui draws each family it is asked for under the installed theme
/// in, as the status bar, the Theme tab and Widget Info name it (the shared
/// crate's `status::DrawnFamily`): the family gpui's text system resolves it
/// to, which is the family itself where the text system finds a face of it
/// and otherwise the first family of gpui's fallback stack it finds
/// (`TextSystem::resolve_font`: gpui-pre 0.3.12 `src/text_system.rs:351-358` and `:569-629`, over
/// the stack of `:261-272`; gpui-fast 0.1.15 `src/text_system.rs:353-355`, over `:262-273`, and
/// `src/fast/text.rs:1085-1155`), read back from the face's id (`TextSystem::get_font_for_id`,
/// gpui `src/text_system.rs:338-346`, gpui-fast `:405-413`). It caches a family it finds a
/// face of as `CachedFont::Direct` and one it finds none of as `Fallback`, holding the id of the
/// stack family drawn, itself `Direct` (gpui `:247-251`, gpui-fast `:313-317`, there with the
/// features asked for); `get_font_for_id` reads `Direct` alone. The platform text systems give a
/// face an id of its own per family asked for (gpui-pre-wgpu 0.3.12, gpui-fast-wgpu 0.1.15
/// `src/cosmic_text_system.rs:44-47`, `:400-443`; gpui-pre-apple `src/text_system.rs:382`,
/// gpui-fast-apple `:370`; gpui-pre-windows `src/direct_write.rs:220`, gpui-fast-windows
/// `:222`), so it names the family.
/// Built once an install, with the panel's look (`PanelLook::of`), as the
/// text system is read through the app.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DrawnFamilies(Vec<(SharedString, Option<SharedString>)>);

impl DrawnFamilies {
    /// The family the text system of `cx` resolves each of `asked` to, each
    /// asked once. It is asked only where it lists a family of gpui's
    /// fallback stack ([`GPUI_FALLBACK_STACK`], each by the family its
    /// platform loads for it, `gpui::font_name_with_fallbacks`), in
    /// `TextSystem::all_font_names` (gpui `:293-298`, gpui-fast
    /// `:359-364`); elsewhere the answer is `None`, so the test platform's
    /// `NoopTextSystem`, which lists none and resolves every family to one
    /// face (gpui `src/platform.rs:1724-1730`), is not asked.
    /// `resolve_font` panics where its text system finds no face of the
    /// family asked for nor of any stack family (gpui
    /// `src/text_system.rs:629-636`, gpui-fast `:691-698`, reached from `src/fast/text.rs:1227`),
    /// so the one case where this call panics is a family the text system
    /// finds no face of where every stack family it lists has no face it
    /// loads; there gpui's own layout of text in that family panics too,
    /// through the same call (gpui `src/text_system.rs:875`, `:1002`).
    pub(crate) fn of(asked: impl IntoIterator<Item = SharedString>, cx: &gpui::App) -> Self {
        let text_system = cx.text_system();
        let names = text_system.all_font_names();
        let listed = GPUI_FALLBACK_STACK.iter().any(|family| {
            let loaded = gpui::font_name_with_fallbacks(family, family);
            names.iter().any(|name| name == loaded)
        });
        let mut drawn: Vec<(SharedString, Option<SharedString>)> = Vec::new();
        for family in asked {
            if drawn.iter().any(|(known, _)| *known == family) {
                continue;
            }
            let resolved = if listed {
                #[allow(
                    clippy::disallowed_methods,
                    reason = "asked only where the text system lists a family of gpui's fallback \
                              stack (`listed`); the one case where it panics is stated in the doc"
                )]
                let id = text_system.resolve_font(&gpui::font(family.clone()));
                text_system.get_font_for_id(id).map(|font| font.family)
            } else {
                None
            };
            drawn.push((family, resolved));
        }
        Self(drawn)
    }

    /// The installed theme's: kept with the panel's look
    /// (`Showcase::panel_look`), or, where the frame that keeps it has not
    /// run since the install, built now for `Theme::font_family` and
    /// `mono_font_family`; `None` where no native theme is installed.
    pub(crate) fn installed<'a>(app: &'a Showcase, cx: &gpui::App) -> Option<Cow<'a, Self>> {
        if let Some(look) = &app.panel_look {
            return Some(Cow::Borrowed(&look.families));
        }
        cx.native_theme()?;
        let theme = cx.theme();
        Some(Cow::Owned(Self::of(
            [theme.font_family.clone(), theme.mono_font_family.clone()],
            cx,
        )))
    }

    /// What gpui draws text of a theme font whose family is `stated` in,
    /// gpui having been asked for `asked` (the connector's `font_family` of
    /// it): where the text system resolves `asked` to another family, the
    /// first family of gpui's fallback stack it finds, named by the family
    /// its platform loads for it (`gpui::font_name_with_fallbacks`: Lilex
    /// for `.ZedMono`, IBM Plex Sans for `.ZedSans`), with `asked` named
    /// where it is not `stated`; else `asked` itself
    /// (`DrawnFamily::Named`, the stated name alone where `asked` is it), and
    /// so where the text system was not asked or does not say.
    pub(crate) fn drawn<'a>(&'a self, stated: &str, asked: &'a str) -> DrawnFamily<'a> {
        let resolved = self
            .0
            .iter()
            .find(|(known, _)| known.as_ref() == asked)
            .and_then(|(_, resolved)| resolved.as_deref());
        match resolved {
            Some(family) if family != asked => DrawnFamily::FallbackStack {
                toolkit: "gpui",
                asked: (asked != stated).then_some(asked),
                family: gpui::font_name_with_fallbacks(family, family),
            },
            _ => DrawnFamily::from(Some(asked)),
        }
    }

    /// `stated` as a label that says what gpui draws ([`Self::drawn`]).
    pub(crate) fn label(&self, stated: &str, asked: &str) -> String {
        self.drawn(stated, asked).label(stated)
    }
}

/// Every font family `value`, a resolved theme's JSON, states: the `family`
/// string of each object it holds, each once.
fn stated_families(value: &serde_json::Value, families: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            if let Some(family) = map.get("family").and_then(serde_json::Value::as_str)
                && !families.iter().any(|known| known == family)
            {
                families.push(family.to_string());
            }
            for value in map.values() {
                stated_families(value, families);
            }
        }
        serde_json::Value::Array(values) => {
            for value in values {
                stated_families(value, families);
            }
        }
        _ => {}
    }
}

/// Who draws the frame of a window granted server-side decorations, on the
/// platform `os` names (`std::env::consts::OS`): the window manager on
/// Linux, the system on macOS and Windows, as the iced showcase's
/// `window_decorations` says.
pub(crate) fn window_decorations(os: &str) -> String {
    format!("{} draws the frame", frame_drawer(os))
}

/// The frame of a window granted server-side decorations, on the platform
/// `os` names (`std::env::consts::OS`), as the iced showcase's
/// `window_frame` names it. gpui's default options keep the system's title
/// bar on macOS and Windows (`window_options`); on Linux the window manager
/// draws the frame where it grants server-side decorations, and where a
/// Wayland compositor grants none the window is client-side, which
/// `window_rows`' other arm says.
pub(crate) fn window_frame(os: &str) -> &'static str {
    match os {
        "macos" => "the system's title bar: the window's own, with its traffic-light controls",
        "windows" => "the system's title bar: the window's own caption, controls and border",
        _ => {
            "the window manager's (KWin: Breeze's title bar, controls, corners and shadow; \
             Mutter under X11: the desktop's decoration)"
        }
    }
}

/// The resize band of a window granted server-side decorations, on the
/// platform `os` names (`std::env::consts::OS`): its owner's, the one that
/// draws the frame ([`frame_drawer`]), since the WindowBorder lays none.
pub(crate) fn resize_band(os: &str) -> String {
    format!(
        "{}'s: the WindowBorder lays none (window_border.rs, WindowBorder)",
        frame_drawer(os)
    )
}

/// The colour of the client frame's line, the theme's `window_border`: the
/// line `native`, the installed 0.8.0 theme, states at
/// `window.frame(normal).stroke.color`; gpui-component's own where it states
/// none gpui draws in one colour, which
/// `native_theme_gpui::geometry::title_bar_unmapped` names, and where no
/// 0.8.0 theme is installed. In an inactive window too: the WindowBorder
/// knows no window's activation, which no refinement reaches.
pub(crate) fn frame_colour(native: Option<&native_theme::ResolvedTheme>) -> &'static str {
    let unread = |r: &native_theme::ResolvedTheme| {
        native_theme_gpui::geometry::title_bar_unmapped(r)
            .iter()
            .any(|unmapped| unmapped.home() == "window.frame(normal).stroke.color")
    };
    match native {
        Some(r) if unread(r) => {
            "the theme's window_border, gpui-component's own: the theme states no window.frame(normal).stroke.color gpui draws in one colour, a scheme colour the reader could not read among them, and no colour stands in (native_theme_gpui::geometry::title_bar_unmapped names it; window_border.rs, WindowBorder); the same in an inactive window, as the WindowBorder reads the one installed window_border and knows no window's activation, which no refinement reaches"
        }
        Some(_) => {
            "the theme's window_border, from window.frame(normal).stroke.color (window_border.rs, WindowBorder); the installed theme's in an inactive window too, whatever line the theme resolved for an inactive window states, as the WindowBorder reads the one installed window_border and knows no window's activation, which no refinement reaches"
        }
        None => {
            "the theme's window_border, gpui-component's own: no 0.8.0 theme is installed (window_border.rs, WindowBorder)"
        }
    }
}

/// The Theme tab's Window section (showcase-layout S8): what draws the window's frame
/// under `decorations`, the decorations the window was granted, with
/// the client inset and the frame's insets the window reports. Under
/// server-side decorations the platform draws the frame (the system on macOS
/// and Windows, the window manager on Linux); under client-side ones,
/// gpui-component's client frame and the window's TitleBar do; the frame's
/// colour is the installed 0.8.0 theme `native`'s line where it states one
/// ([`frame_colour`]).
pub(crate) fn window_rows(
    decorations: gpui::Decorations,
    inset: Option<gpui::Pixels>,
    paddings: gpui::Edges<gpui::Pixels>,
    native: Option<&native_theme::ResolvedTheme>,
) -> Vec<(&'static str, String)> {
    // gpui-component's `WindowState` root plugin wraps everything the window
    // holds in `window_border()` (gpui-component 0.9.1 root.rs:734-742,
    // `WindowState::decorate`). Its client-side arm alone sets the client
    // inset (window_border.rs:236), lays hit zones and draws a frame; under
    // server-side decorations it hands back the content in a plain backdrop
    // that draws nothing (window_border.rs:210-220).
    let inset = match inset {
        Some(inset) => format!("{}px, set by the WindowBorder", inset.as_f32()),
        None => "none: nothing has called set_client_inset".to_string(),
    };
    let frame_insets = format!(
        "top {}px, right {}px, bottom {}px, left {}px (window_border.rs, window_paddings)",
        paddings.top.as_f32(),
        paddings.right.as_f32(),
        paddings.bottom.as_f32(),
        paddings.left.as_f32(),
    );
    match decorations {
        gpui::Decorations::Server => vec![
            (
                "decorations",
                format!("server-side: {}", window_decorations(std::env::consts::OS)),
            ),
            (
                "frame",
                format!(
                    "{}. The WindowBorder gpui-component wraps the window in draws nothing (window_border.rs, WindowBorder)",
                    window_frame(std::env::consts::OS)
                ),
            ),
            ("client inset", inset),
            ("frame insets", frame_insets),
            ("resize band", resize_band(std::env::consts::OS)),
        ],
        gpui::Decorations::Client { tiling } => vec![
            (
                "decorations",
                format!("client-side, tiled {tiling:?}: the window manager leaves the frame to the application"),
            ),
            (
                "frame",
                "the client frame gpui-component draws: a WindowBorder, which its WindowState root plugin wraps around everything the window holds (root.rs, WindowState::decorate), with the window's TitleBar at its top"
                    .to_string(),
            ),
            ("client inset", inset),
            ("frame insets", frame_insets),
            (
                "resize band",
                "the WindowBorder's, along each edge not tiled (window_border.rs, resize_hit_zones)"
                    .to_string(),
            ),
            (
                "frame fill",
                "none: the WindowBorder's backdrop and frame are transparent (window_border.rs, WindowBorder)"
                    .to_string(),
            ),
            ("frame colour", frame_colour(native).to_string()),
            (
                "frame corners",
                "the theme's window_radius, from window.frame(normal).corners, on each corner not next to a tiled edge, and on the root surface and the TitleBar under them (window_border.rs, window_corner_radii)"
                    .to_string(),
            ),
            (
                "frame shadow",
                "a literal two-layer box shadow (window_border.rs, WindowBorder), cast by a box of the frame's size inside clips around the frame, so it does not show through translucent content (gpui-component/window_border.rs, frame_shadow)".to_string(),
            ),
        ],
    }
}

/// A section's heading. Its id is its title's: one panel shows several
/// headings, all built by the one `Label::new` here, which would otherwise
/// share the id gpui-component takes from the call site (label.rs,
/// `Label::id`).
fn section(title: &'static str) -> Label {
    Label::new(title)
        .id(SharedString::from(format!("inspector-section-{title}")))
        .text_sm()
        .font_semibold()
}

/// One `what: value` row, the name muted. Its id is `what`'s, for the reason
/// [`section`] gives.
fn row(what: &'static str, value: String, cx: &gpui::App) -> gpui::Stateful<gpui::Div> {
    v_flex()
        .id(SharedString::from(format!("inspector-row-{what}")))
        .child(
            Label::new(what)
                .text_xs()
                .text_color(cx.theme().muted_foreground),
        )
        .child(Label::new(value).text_xs())
}

/// The side of a swatch's square. A swatch is the inspector's own element,
/// which the model states nothing of, so this is the showcase's own choice,
/// not a platform's.
pub(crate) const SWATCH_SIZE: gpui::Pixels = gpui::px(16.);

/// The gap between a swatch's square and its label, gpui's `gap_2`: the
/// showcase's own choice, as [`SWATCH_SIZE`] is. The side panel's info,
/// which the inspector's content reports through, says both.
pub(crate) const SWATCH_GAP: gpui::Rems = gpui::rems(0.5);

/// A colour swatch labelled `name` and the colour's hex value, its square
/// in `frame`, the showcase's frame, built once by the caller. The label
/// breaks where the panel ends, the square keeps its size.
fn swatch(
    name: &str,
    color: gpui::Hsla,
    frame: &gpui::StyleRefinement,
    cx: &gpui::App,
) -> gpui::Div {
    let label = SharedString::from(format!("{name} {}", as_rgba(color)));
    h_row(cx)
        .gap(SWATCH_GAP)
        .items_center()
        .child(
            div()
                .flex_none()
                .size(SWATCH_SIZE)
                .bg(color)
                .refine_style(frame),
        )
        .child(div().min_w_0().child(Label::new(label).text_sm()))
}

/// The Widget tab's line before anything was hovered, the iced and egui
/// showcases' too.
pub(crate) const INFO_HINT: &str = "Hover any widget to see what the theme sets on it.";

/// The title Widget Info and the status bar name `info` by: the element's
/// name and state where it is one of docs/showcase-elements.toml, else the
/// widget's own.
pub(crate) fn shown_title(info: &WidgetInfo) -> String {
    info.listed
        .and_then(elements::element)
        .map_or_else(|| info.title(), elements::ShowcaseElement::title)
}

/// The route line of a home `info::leaves` has none for:
/// `every_listed_leaf_has_a_route` keeps it off screen.
const NO_ROUTE: &str = "gpui: no route recorded";

/// The approved semibold (R2): the weight of Widget Info's title and
/// section names, in all three showcases.
const SEMIBOLD: gpui::FontWeight = gpui::FontWeight(600.);

/// The height of Widget Info's Copy, a `Button` at `Size::Small` with a
/// child: upstream's `h_6` (gpui-component 0.10.0 `button/button.rs`,
/// `RenderOnce for Button`, the `Size::Small` arm of a Button that is no
/// icon button), 1.5 rem (gpui-pre-macros 0.3.12 `src/styles.rs`, the `6`
/// suffix), the border it is refined with laid out inside it.
pub(crate) const COPY_HEIGHT: gpui::Rems = gpui::rems(1.5);

/// What Widget Info is drawn in under an installed 0.8.0 theme, the same in
/// the three showcases (docs/showcase-elements.toml, "The Widget Info
/// format"), each value read at its home and, where the theme leaves it
/// unstated, upstream's own for that property alone (0.8.0 spec §10, rule 0): every
/// text in `sidebar.item_label(NONE)`'s family, size and weight (else the
/// family and size upstream's `Root` sets, `font_family` and the rem size
/// `font_size`, root.rs, and gpui's default weight), one line of it tall (its
/// `line_height`, else its size by `typography.line_height_multiplier`), in
/// its colour (else upstream's `sidebar_foreground`, sidebar/mod.rs), a route
/// in `colors.window.foreground_muted` (else `muted_foreground`);
/// `layout.widget_gap` before each row, none where the layout states none, and
/// `support::section_gap_of` before each section; a swatch framed in
/// `colors.window.border` (else `border`), `layout.border_width` wide and
/// rounded by `layout.corner_radius`; the Copy button the flat `Button` the
/// unlisted info's Copy is, [`COPY_HEIGHT`] tall ([`listed_info`]).
/// With it, what the rows' values are read from: the installed 0.8.0
/// resolved theme and its serialised form (`native_theme_gpui::values::home_value`).
#[cfg_attr(test, derive(Clone, Debug, PartialEq))]
pub(crate) struct PanelLook {
    family: SharedString,
    size: gpui::Pixels,
    line: gpui::Pixels,
    weight: gpui::FontWeight,
    text: gpui::Hsla,
    pub(crate) muted: gpui::Hsla,
    row_gap: Option<gpui::Pixels>,
    section_gap: gpui::Pixels,
    frame: (gpui::Hsla, gpui::Pixels, gpui::Pixels),
    /// The Copy button's height, [`COPY_HEIGHT`] at upstream's rem,
    /// `Theme::font_size` (gpui-component 0.10.0 `root.rs`,
    /// `WindowState::prepare`, `set_rem_size`).
    copy_height: gpui::Pixels,
    /// The installed 0.8.0 resolved theme.
    theme: native_theme::ResolvedTheme,
    /// `theme`'s serialised form ([`theme_json`]).
    json: serde_json::Value,
    /// What gpui draws each family of `json` in, and `Theme::font_family`
    /// and `mono_font_family`.
    families: DrawnFamilies,
}

impl PanelLook {
    /// The look under the installed 0.8.0 theme; `None` before
    /// `native_theme_gpui::apply` ran. The showcase keeps it from one
    /// install to the next (`Showcase::panel_look`).
    pub(crate) fn of(cx: &gpui::App) -> Option<Self> {
        use native_theme::{TextStated, WidgetState};
        let r = crate::support::resolved(cx)?;
        let json = theme_json(r);
        let mut named = Vec::new();
        stated_families(&json, &mut named);
        let theme = cx.theme();
        let asked = named
            .iter()
            .map(|family| native_theme_gpui::font_family(&Arc::from(family.as_str())))
            .chain([theme.font_family.clone(), theme.mono_font_family.clone()]);
        let families = DrawnFamilies::of(asked, cx);
        let label = r.sidebar.item_label(WidgetState::NONE);
        let says = |bit: TextStated| label.stated.contains(bit);
        let size = if says(TextStated::SIZE_PX) {
            gpui::px(label.size_px)
        } else {
            theme.font_size
        };
        let line = if says(TextStated::LINE_HEIGHT) {
            gpui::px(label.line_height)
        } else {
            gpui::px(size.as_f32() * r.typography.line_height_multiplier)
        };
        let gap = |metric: fn(
            &native_theme::ResolvedTheme,
        ) -> native_theme_gpui::Mapped<Option<gpui::Pixels>>| {
            metric(r).ok().flatten()
        };
        Some(Self {
            family: if says(TextStated::FAMILY) {
                native_theme_gpui::font_family(&label.family)
            } else {
                theme.font_family.clone()
            },
            size,
            line,
            weight: if says(TextStated::WEIGHT) {
                gpui::FontWeight(f32::from(label.weight))
            } else {
                gpui::FontWeight::default()
            },
            text: native_theme_gpui::text_color_of(&label).unwrap_or(theme.sidebar_foreground),
            muted: r
                .colors
                .window
                .foreground_muted
                .map_or(theme.muted_foreground, crate::info::stated),
            row_gap: gap(native_theme_gpui::geometry::widget_gap),
            section_gap: crate::support::section_gap_of(r),
            frame: (
                r.colors
                    .window
                    .border
                    .map_or(theme.border, crate::info::stated),
                gpui::px(r.layout.border_width),
                gpui::px(r.layout.corner_radius.max(0.)),
            ),
            copy_height: COPY_HEIGHT.to_pixels(theme.font_size),
            theme: r.clone(),
            json,
            families,
        })
    }

    /// The least height the inspector's content keeps below its TabBar,
    /// where the side panel's content scrolls (`demo::side_panel`): down to
    /// the end of its info's first row, as [`listed_info`] lays it out under
    /// `margin`, the content's padding (`demo::side_panel_content_margin`):
    /// the top margin; the title row, as tall as the Copy button
    /// ([`COPY_HEIGHT`]), and never shorter than the title's line;
    /// the section gap (`support::section_gap_of`) and the "Theme"
    /// section's name, one line; then `layout.widget_gap` and the first row's
    /// two lines, its home and value, and how gpui applies it. A margin,
    /// padding or row's gap the theme leaves unstated is none, and adds nothing.
    /// gpui lays each box out with its edges at whole device pixels of
    /// `scale`, the window's scale factor, so each part is counted taken up
    /// to the next device pixel, the most room its box can take: a line box
    /// of a fractional height (ios-13's 39.27 px at text scale 2) is laid out
    /// taller than its line.
    pub(crate) fn body_min_height(&self, margin: Option<gpui::Pixels>, scale: f32) -> gpui::Pixels {
        let laid = |height: f32| {
            if scale > 0. {
                (height * scale).ceil() / scale
            } else {
                height
            }
        };
        let added = |parts: &[Option<gpui::Pixels>]| -> f32 {
            parts.iter().flatten().map(|part| laid(part.as_f32())).sum()
        };
        let line = self.line.as_f32();
        let title_row = laid(self.copy_height.as_f32().max(line));
        let gaps = added(&[margin, Some(self.section_gap), self.row_gap]);
        gpui::px(gaps + title_row + laid(line) * 3.)
    }

    /// `text` in the panel's type: `sidebar.item_label(NONE)` at its line
    /// height.
    pub(crate) fn text(&self, text: gpui::Div) -> gpui::Div {
        text.font_family(self.family.clone())
            .text_size(self.size)
            .line_height(self.line)
            .font_weight(self.weight)
            .text_color(self.text)
            .whitespace_nowrap()
    }
}

/// The 0.8.0 resolved theme `r` in its serialised form
/// (`native_theme_gpui::values::theme_json`), which the panel's rows read their values
/// from beside `r`. Counted in the self-tests (`THEME_SERIALISATIONS`).
fn theme_json(r: &native_theme::ResolvedTheme) -> serde_json::Value {
    #[cfg(test)]
    THEME_SERIALISATIONS.with(|count| count.set(count.get().saturating_add(1)));
    support_values::theme_json(r).unwrap_or_default()
}

#[cfg(test)]
thread_local! {
    /// How often the inspector serialised a resolved theme ([`theme_json`])
    /// on this thread; a test reads how much an action adds to it.
    pub(crate) static THEME_SERIALISATIONS: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

/// The panel's text for `element` of docs/showcase-elements.toml, whose
/// widget reported `info`, under `look`: a row per home the list names, with
/// its value and how gpui applies it (`info::leaves`), each text style's
/// family by the family gpui draws ([`DrawnFamilies::label`] of the stated
/// family and the connector's `font_family` of it, as the Theme tab's
/// [`font_rows`]), and the widget's "Not themeable" notes.
pub(crate) fn listed(
    look: &PanelLook,
    element: &elements::ShowcaseElement,
    info: &WidgetInfo,
) -> ListedInfo<native_theme::Color> {
    support_info::listed_info(
        element,
        &look.theme,
        &look.json,
        |_, font| {
            look.families.label(
                &font.family,
                &native_theme_gpui::font_family(&Arc::from(font.family.as_str())),
            )
        },
        |home| {
            leaves::shown(&element.id, home)
                .unwrap_or(NO_ROUTE)
                .to_string()
        },
        info.not_themeable
            .iter()
            .map(|note| format!("{}: {}", note.what, note.text))
            .collect(),
    )
}

/// The parts of the panel for `element` ([`listed`]): its own and, where the
/// showcase builds its tooltip, the bubble's, which no pointer can rest on
/// ([`elements::bubble_under`]). The notes are the last part's: the info of
/// such a Button is its tooltip's.
pub(crate) fn listed_parts(
    look: &PanelLook,
    element: &elements::ShowcaseElement,
    info: &WidgetInfo,
) -> Vec<ListedInfo<native_theme::Color>> {
    let mut own = listed(look, element, info);
    let bubble = elements::bubble_under(element).map(|bubble| {
        let rows = listed(look, bubble, info);
        own.not_themeable.clear();
        rows
    });
    [own].into_iter().chain(bubble).collect()
}

/// The text Copy copies of `parts`: each part's (`ListedInfo::copy_text`),
/// a blank line before the next.
pub(crate) fn parts_text(parts: &[ListedInfo<native_theme::Color>]) -> String {
    let texts: Vec<String> = parts.iter().map(ListedInfo::copy_text).collect();
    texts.join("\n")
}

/// Widget Info for `element` of docs/showcase-elements.toml, whose widget
/// reported `info`, in the list's form (the shared crate's `ListedInfo`), a
/// part after another where there are two ([`listed_parts`]): the
/// title row -- its name and state, Copy at the end -- then the "Theme"
/// section, a row per home the list names: a swatch where the value is a
/// colour, `<home> <value>`, and under it how gpui applies the home
/// (`info::leaves`); then "Not themeable", where the widget's info says what
/// the theme states nothing for. The title, the Copy button, the section
/// name and the first row record where they were laid out. Copy copies the
/// text the panel shows (`ListedInfo::copy_text`); it is the flat `Button`
/// the unlisted info's Copy is (`Inspector::widget_tab`), its label in the
/// panel's text. Also the title.
fn listed_info(
    ui: &Entity<InfoRegistry>,
    look: &PanelLook,
    element: &elements::ShowcaseElement,
    info: &WidgetInfo,
    cx: &gpui::App,
) -> (gpui::Div, SharedString) {
    let parts = listed_parts(look, element, info);
    let title = SharedString::from(element.title());
    // Left to right the panel cuts a line too long for it at its end. Right to
    // left the cut would be at the line's start, the texts being English, so
    // there a long line breaks instead, its pieces at the right.
    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
    let long = |text: gpui::Div| match rtl {
        true => text.max_w_full().whitespace_normal().text_right(),
        false => text,
    };
    let drawn_row = |first: bool, row: &InfoRow<native_theme::Color>| {
        let recorded = |id: &'static str| first.then(|| elements::record(ui, id));
        // Each line its own width, clipped at the row's end left to right.
        let lines = v_flex()
            .flex_1()
            .min_w_0()
            .items_start_dir(cx)
            .child(
                long(look.text(div().relative()))
                    .max_w_full()
                    .overflow_hidden()
                    .child(format!("{} {}", row.leaf, row.value))
                    .children(recorded("chrome.info.row_1.text")),
            )
            .child(
                long(look.text(div().relative()))
                    .max_w_full()
                    .overflow_hidden()
                    .text_color(look.muted)
                    .child(row.how.clone())
                    .children(recorded("chrome.info.row_1.how")),
            );
        let (frame, width, radius) = look.frame;
        let swatch = row.colour.map(|colour| {
            div()
                .relative()
                .flex_none()
                .size(look.line)
                .bg(stated(colour))
                .border(width)
                .border_color(frame)
                .rounded(radius)
        });
        // The row is the panel's text column.
        h_row(cx)
            .relative()
            .w_full()
            .items_start()
            .when_some(look.row_gap, |row, gap| row.gap(gap).mt(gap))
            .when_some(swatch, |row, swatch| {
                row.child(swatch.children(first.then(|| {
                    // Out over the swatch's frame: an absolute child is
                    // laid out inside it.
                    let out = gpui::px(-f32::from(width));
                    div()
                        .absolute()
                        .top(out)
                        .left(out)
                        .right(out)
                        .bottom(out)
                        .child(elements::record(ui, "chrome.info.row_1.swatch"))
                })))
            })
            .child(lines)
            .children(recorded("chrome.info.row_1"))
            .into_any_element()
    };
    let drawn_note = |note: &String| {
        long(look.text(div()))
            .text_color(look.muted)
            .when_some(look.row_gap, |note, gap| note.mt(gap))
            .child(note.clone())
            .into_any_element()
    };
    // The name of a section, and of a part after the first.
    let name = |name: String| {
        look.text(div().relative())
            .font_weight(SEMIBOLD)
            .mt(look.section_gap)
            .child(name)
    };
    let sections: Vec<gpui::AnyElement> = parts
        .iter()
        .enumerate()
        .flat_map(|(part, listed)| {
            let first = part == 0;
            let mut drawn = Vec::new();
            if !first {
                drawn.push(name(listed.title.clone()).into_any_element());
            }
            let theme = name("Theme".to_string())
                .children(first.then(|| elements::record(ui, "chrome.info.section.theme")));
            drawn.push(theme.into_any_element());
            let rows = listed.rows.iter().enumerate();
            drawn.extend(rows.map(|(ix, row)| drawn_row(first && ix == 0, row)));
            if !listed.not_themeable.is_empty() {
                drawn.push(name("Not themeable".to_string()).into_any_element());
                drawn.extend(listed.not_themeable.iter().map(&drawn_note));
            }
            drawn
        })
        .collect();
    let copy_text = parts_text(&parts);
    // The label in the panel's text, its colour in every state, as the
    // other showcases letter it at rest; the Button is the unlisted Copy's.
    let label = look.text(div()).child("Copy");
    #[cfg(test)]
    let label = label.child(elements::label_probe(ui, "chrome.info.copy".to_string()));
    let copy = refined(
        Button::new("inspector-copy")
            .small()
            .accessibility_label("Copy")
            .child(label),
        geometry(
            cx,
            native_theme_gpui::geometry::ghost_button_rest_own_padding,
        )
        .and_then(Result::ok)
        .as_ref(),
    )
    .custom(ghost_variant(cx))
    .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(copy_text.clone())))
    .listed(ui, "chrome.info.copy");
    // Every text its own width, the title row the panel's: a title too long
    // for it is cut short with an ellipsis, so Copy stays in the panel and
    // the title one line, as `PanelLook::body_min_height` counts it.
    let panel = v_flex()
        .w_full()
        .items_start_dir(cx)
        .text_left()
        .overflow_hidden()
        .child(
            h_row(cx)
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    look.text(div().relative())
                        .min_w_0()
                        .truncate()
                        .font_weight(SEMIBOLD)
                        .debug_selector(|| INSPECTOR_TITLE.into())
                        .child(title.clone())
                        .child(elements::record(ui, "chrome.info.title")),
                )
                .child(probe(INSPECTOR_COPY, copy)),
        )
        .children(sections);
    (panel, title)
}

/// The four sections of `info` (showcase-app spec §2.6), each only where it has lines.
fn info_sections(info: &WidgetInfo, gap: Option<gpui::Pixels>, cx: &gpui::App) -> gpui::Div {
    let muted = cx.theme().muted_foreground;
    let frame = gpui::StyleRefinement::default().demo_frame(cx);
    // Each line has an id of its own, its index: the lines' labels are built
    // by one `Label::new` each, which would otherwise give all of them the
    // id gpui-component takes from the call site (label.rs, `Label::id`).
    let colors = info.colors.iter().enumerate().map(|(ix, c)| {
        v_flex()
            .id(("inspector-colour", ix))
            .child(swatch(
                &format!("{}: {}", c.role, c.field),
                c.value,
                &frame,
                cx,
            ))
            .child(Label::new(c.cited_at).text_xs().text_color(muted))
    });
    let notes = |title: &'static str, notes: &[Note]| {
        (!notes.is_empty()).then(|| {
            v_flex()
                .child(section(title))
                .children(notes.iter().enumerate().map(|(ix, n)| {
                    v_flex()
                        .id((title, ix))
                        .child(Label::new(n.what).text_xs().text_color(muted))
                        .child(Label::new(n.text.clone()).text_xs())
                }))
        })
    };
    with_gap(v_flex(), gap)
        .when(!info.colors.is_empty(), |this| {
            this.child(section("Theme colors")).children(colors)
        })
        .children(notes("Theme config", &info.config))
        .children(notes("Not themeable", &info.not_themeable))
        .children(notes("This instance", &info.instance))
}

impl Render for Inspector {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scale = window.scale_factor();
        let (gap, margin, body_min) = self
            .showcase
            .upgrade()
            .map(|showcase| {
                let showcase = showcase.read(cx);
                let margin = demo::side_panel_content_margin(
                    cx,
                    metric(cx, native_theme_gpui::geometry::container_margin),
                );
                (
                    metric(cx, native_theme_gpui::geometry::widget_gap),
                    margin,
                    showcase
                        .panel_look
                        .as_ref()
                        .map(|look| look.body_min_height(margin, scale)),
                )
            })
            .unwrap_or_default();
        let tabs = demo::tab_bar(
            &self.ui,
            cx,
            TabBarKind::Inspector,
            margin,
            InspectorTab::ALL.map(|tab| (tab.label(), tab.tab())),
            self.tab.index(),
            None,
            cx.listener(|this, ix: &usize, _window, cx| {
                if let Some(&tab) = InspectorTab::ALL.get(*ix) {
                    this.tab = tab;
                    cx.notify();
                }
            }),
        )
        .debug_selector(|| INSPECTOR_TABS.into());
        let body = match self.tab {
            InspectorTab::Widget => self.widget_tab(gap, cx),
            InspectorTab::Theme => self.theme_tab(gap, window, cx),
        };
        v_flex()
            .size_full()
            .debug_selector(|| INSPECTOR_PANEL.into())
            .child(tabs)
            .child(
                // The room below the tabs, grown from nothing over the rest
                // of the inspector, and never shorter than its info down to
                // the first row (`PanelLook::body_min_height`): that minimum
                // is all of it that counts in the side panel's height, the
                // scroll area being laid over the room, out of the flow, so
                // the info it scrolls never makes the panel taller.
                div()
                    .relative()
                    .w_full()
                    .flex_grow_1()
                    .flex_basis(gpui::px(0.))
                    .min_h(body_min.unwrap_or_default())
                    .child(
                        // The bar is drawn over the edge of the scroll area a
                        // line ends at, as on the content panel (`gutter_scroll`).
                        crate::support::gutter_scroll(
                            "inspector-scroll",
                            &self.scroll,
                            div().child(with_padding(v_flex(), margin).child(body)),
                            {
                                let this = cx.entity().downgrade();
                                move |cx: &mut gpui::App| {
                                    this.update(cx, |_, cx| cx.notify()).ok();
                                }
                            },
                            cx,
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        // The room below the tabs, its scroll bar's included.
                        .child(elements::record(&self.ui, "chrome.side_panel.inspector")),
                    ),
            )
    }
}
