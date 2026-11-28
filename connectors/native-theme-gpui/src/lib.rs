//! gpui toolkit connector for native-theme.
//!
//! Maps [`ResolvedTheme`] data to gpui-component's theming system:
//!
//! - **build** a gpui-component theme: `from_system()` (the OS theme),
//!   `from_preset()` (a bundled preset) or `to_theme()` (a
//!   `ResolvedTheme` you already hold);
//! - **install** it: `apply`, or `apply_system_theme` for both variants
//!   of the OS theme at once, and [`apply_accessibility`] when a preference
//!   changes at run time;
//! - **per-widget geometry and colours** that `ThemeColor` cannot carry: the
//!   [`geometry`] builders and the [`variants`], fed by
//!   `cx.native()`;
//! - **scrollbars and resize handles**, which gpui-base draws: [`base_layer`],
//!   which `apply` installs and keeps installed;
//! - **icons** in the theme's icon set, gpui-component's widgets' too:
//!   [`icons`];
//! - **theme-drawn controls** for the parts gpui-component draws from literals
//!   of its own: the `widgets` module (feature `widgets`, on by default).
//!
//! # Quick Start
//!
//! Initialise gpui-component, then install the OS theme, or a bundled preset
//! where the OS theme cannot be read:
//!
//! ```no_run
//! use native_theme_gpui::{
//!     AccessibilityPreferences, SystemTheme, apply, apply_system_theme, from_preset,
//! };
//!
//! gpui_kit::application().run(|cx| {
//!     // Before `apply`: an `init` afterwards switches to light and resets the scroll bar mode.
//!     gpui_kit::init(cx);
//!     match SystemTheme::from_system() {
//!         // Both variants, so `Theme::sync_system_appearance` switches between them.
//!         Ok(sys) => apply_system_theme(&sys, cx),
//!         Err(_) => {
//!             let prefs = AccessibilityPreferences::from_system();
//!             if let Ok((theme, resolved)) = from_preset("adwaita", false, &prefs) {
//!                 apply(theme, &resolved, &prefs, cx);
//!             }
//!         }
//!     }
//!     // Then open the windows with `gpui_kit::open_window`.
//! });
//! ```
//!
//! `SystemTheme::from_system()` reads the OS theme with the `native` feature
//! (see [Features](#features)). Nothing reaches the windows until `apply` or
//! `apply_system_theme` runs; `from_preset()`, `from_system()` and
//! `to_theme()` only build a theme. Once one is installed,
//! `cx.native()` is the input of the [`geometry`]
//! builders. To have gpui-component's widgets draw their own icons in the
//! theme's set, an application installs an `icons::WidgetIcons` handle
//! (feature `svg-rasterize`; see the README's *The widgets' own icons*).
//!
//! # Manual Path
//!
//! For full control over the resolve/validate/convert pipeline:
//!
//! ```no_run
//! use native_theme_gpui::{AccessibilityPreferences, ColorMode, Theme, to_theme};
//!
//! let nt = Theme::preset("catppuccin-mocha")?;
//! let resolved = nt.resolve(ColorMode::Dark)?;
//! let prefs = AccessibilityPreferences::from_system();
//! let theme = to_theme(&resolved.variant, &nt.name, resolved.mode.is_dark(), &prefs);
//! // Then `apply(theme, &resolved.variant, &prefs, cx)`.
//! # Ok::<(), native_theme_gpui::Error>(())
//! ```
//!
//! # Single-Mode Behavior
//!
//! Each call to `from_preset()` or `to_theme()` produces a theme for exactly
//! one mode (light or dark). The `is_dark` parameter selects which variant to
//! load from the preset's TOML. Presets that only define one variant will return
//! that variant for both `is_dark=true` and `is_dark=false` (the resolution
//! pipeline falls back to the available variant), and `from_preset()` builds
//! the theme in that variant's mode
//! ([`Resolved::mode`](crate::native_theme::theme::Resolved::mode)). To support
//! runtime light/dark switching, call `from_preset()` once per mode and
//! `apply` both: each `apply` stores its variant, and gpui-component's
//! `Theme::change` / `sync_system_appearance` then switch between the two
//! native palettes, the observer `apply` installs restoring after each switch
//! what the installed `ThemeConfig` cannot carry or gpui-component caps: the 12
//! base-palette colours and the native `selection`, `list_active` and
//! `table_active` (`apply`, step 8).
//!
//! # What each flag does
//!
//! The four [`AccessibilityPreferences`] flags reach the connector through the
//! preferences `from_preset()`, `to_theme()`, `apply` and
//! [`apply_accessibility`] take; `from_system()` and `apply_system_theme`
//! use the OS reading.
//!
//! | Flag | The connector applies | The application forwards |
//! |------|-----------------------|--------------------------|
//! | `text_scaling_factor` | `font_size` and `mono_font_size` times [`AccessibilityPreferences::text_scale_factor`], through [`AccessibilityPreferences::scaled`] (a size the factor would make infinite, subnormal or zero stays as stated); `font_size` is the window rem, so every rem-relative size in gpui-component follows; the [`geometry`] builders scale the widget fonts they set | a size it sets itself, through [`scaled_text_size()`] |
//! | `reduce_motion` | `apply` and [`apply_accessibility`] switch gpui's `App::reduce_motion` on, which the `widgets` spinner reads | its own animations read `cx.reduce_motion()` |
//! | `reduce_transparency` | no dialog or sheet scrim: `ThemeColor::overlay` is transparent | translucent surfaces of its own |
//! | `high_contrast` | nothing, by design: high contrast belongs in the theme data, which a reader fills with what the platform draws under it (the Windows reader writes the high-contrast system colours, the GNOME reader libadwaita's high-contrast focus ring, and the macOS reader's system colours follow Increase Contrast, `docs/evidence/os-probe/2026-10-26-run-40320895749/os-probe-macos-14/increase-contrast-on/probe.toml`), so the theme carries it already; `is_high_contrast` reads the flag | its own colours, if they should change |
//!
//! # Theme Field Coverage
//!
//! The connector maps [`ResolvedTheme`] onto gpui-component's `ThemeColor`
//! (all 140 colour fields), `ThemeConfig` (fonts, radii, the window's corner
//! radius, shadow, highlighter), the styled `Theme`'s `focus_ring`,
//! `scrollbar_mode`, `highlight_theme` and `cursor_blink`,
//! and gpui-base's scrollbar and resize-handle styles.
//!
//! | Category | Mapped | Notes |
//! |----------|--------|-------|
//! | `defaults` colors | 14 of 25 | text_color, muted_color, accent_color, border.color, focus_ring_color, shadow_color (the dialog overlay's colour, at an alpha of its own), and the four status colours with their text colours; the window background comes from `window.background_color` |
//! | `defaults` geometry | radius, radius_lg, shadow, focus ring | fonts scaled by the text-scaling factor |
//! | `button` | all 28 `button*` plus `primary*` / `secondary*` | solid native surfaces, the semantic colours each variant read in gpui-component 0.5.1, not upstream's tinted house style; flat buttons via [`variants::ghost_button`]; the hover border via `variants::bordered_button`; a dialog's default button via `variants::default_button` and [`geometry::default_button_rest`] |
//! | `tab` | 5 of 10 colours | geometry is upstream work (`Tab`'s render writes its own height, radius and text size into the style bag the caller's setters fill, `tab/tab.rs:986-994` at gpui-component 0.10.0) |
//! | `sidebar` | 5 of 6 | background, font.color, selection_background, selection_text_color, border.color |
//! | `window` | 6 of 6 | background_color, title_bar_background, border colour and corner radius (`window_radius`, the corners of a client-decorated window); title_bar_font family, size, weight, style and colour via `geometry::title_bar`; the inactive title bar's fill and text via `geometry::title_bar_inactive` |
//! | `input` | 6 of 16 + geometry | border, caret, selection_background; the caret's blink (`caret_blink_on`, `caret_blink_off`, `caret_blink_timeout`) as `cursor_blink`, installed by `apply`; height, line height, padding, radius, border, text and its colour via `geometry::input`; the fill, and a disabled field's fill and text colour, via `geometry::input_fill`; the code `Editor`'s fill, and where it is translucent its gutter's, the fill over `window.background_color`, through the highlight theme (its current line, line numbers and syntax colours stay upstream's scheme, and so do the status colours the scheme states: a hint's in both modes, a warning's in light mode, several backgrounds and borders in dark mode, and 0.9's `created`, `modified` and `deleted`; see [the backlog](https://github.com/tiborgats/native-theme/blob/main/docs/todo.md), *gpui: the editor's status colours are partly upstream's scheme*), and its line height via `geometry::editor` |
//! | `scrollbar` | colours + geometry | track/thumb colours, widths, inset, min length via `base_layer` |
//! | `status_bar` | 3 of 3 | background, border colour; the border's padding sides and the font's family, size, weight, style and colour via `geometry::status_bar` |
//! | `table` | head, from `list.header_background` / `list.header_font` | the model states no footer colour, so `table_foot*` are derived |
//! | `slider`, `switch` | 2 colours each | fill/thumb colours; a checked switch's track, `switch.checked_background`, via `variants::switch_color` for `Switch::color`; geometry upstream; the slider thumb's outline via the `widgets` module's `ThumbOutline` (feature `widgets`) |
//! | `progress_bar` | fill + geometry | height, radius, min width via `geometry::progress` |
//! | `list` | 7 of 16 + geometry | background, alternate row, selection, hover, grid, header background and header font colour; the background and the frame via `geometry::list`, the receiver of the fill (the `list` token has no reader in gpui-component 0.10.0); row height, padding, font via `geometry::list_item`; a selected row's text colour via `geometry::list_item_selected`; header height via `geometry::list_header_height` for `DataTable::header_row_height`; the part of a searchable list's row that matches the query, `list_highlight_foreground`, in the resting text colour, `defaults.text_color`, since the model states no colour for a match |
//! | `menu` | 2 colours + geometry | hover_background, hover_text_color → `accent`, `accent_foreground` (upstream's item highlight); row height, the least row height, padding, icon gap, font via `geometry::menu_item` on an application-drawn row |
//! | `segmented_control` | 1 of 9 | background → `tab_bar_segmented`, the track of a segmented `TabBar` |
//! | `popover` | 2 of 3 + geometry | background, font.color; padding, radius and edge (`border.color` at `border.line_width`) via `geometry::popover` |
//! | `combo_box` | geometry | height, width, padding, radius, font via `geometry::select` and `geometry::combobox`; the fill, and a disabled trigger's fill and text colour, via `geometry::combo_box_fill` |
//! | `card`, `expander` | geometry | the card's padding, radius, edge and fill via `geometry::group_box_content`; the expander's title height and colour via `geometry::accordion_title`, its edge colour via `geometry::accordion`, its hover fill via `geometry::accordion_hover` |
//! | `tooltip` | show delay + geometry | `show_delay` installed by `apply` as gpui-base's `TooltipDefaults` show delay, and `tooltip_show_delay` for GPUI's own `.tooltip()` on an element; background, font, padding, border, radius via `geometry::tooltip`, max width as `max_w(tooltip.max_width)` on a `Tooltip::new` bubble, or via `geometry::tooltip_content` for a tooltip without a key binding |
//! | `dialog` | entrance + geometry | `entrance` via `geometry::dialog_entrance`, both styles as `DialogEntrance::Fade` (gpui-component draws neither a scaling nor a rising entrance); padding, min width, min height, radius, fill and edge colour via `geometry::dialog`, max width via `geometry::dialog_max_width`, button gap via `geometry::dialog_footer`, fonts via `geometry::dialog_title` and `geometry::dialog_description` |
//! | `link` | 3 of 8 + geometry | font.color, hover_text_color, active_text_color; background_color via `geometry::link`, where the `Link` widget paints no background of its own (`link.rs:73-90`); `link.hover_background` has no receiver — the `Link` widget paints no background in any state, a `ButtonVariant::Link` button paints `Theme::transparent` in every state, and that field is not one of the 140 `ThemeColor` colours |
//! | `separator` | 2 of 2 | line_color → `chart_grid`, the grid of gpui-component's charts; line_color and line_width via the `widgets` module's `Separator` (feature `widgets`), where gpui-component's own `Separator` draws a literal 1 px line |
//! | `splitter` | colours | divider/hover colours via `base_layer::resizable_theme`, drawn by gpui-base's resizables at their 1 px width (not gpui-component's, `Settings` or dock edges) |
//!
//! **Accessors.** The free functions of the crate root read what an application
//! needs beside the theme; one that returns one `ResolvedTheme` leaf is named
//! after the leaf's path, without the leading `defaults.` and a unit suffix:
//! `defaults.border.corner_radius` is `border_corner_radius`,
//! `scrollbar.groove_width` is `scrollbar_groove_width`, the same name in the
//! iced, gpui and egui connectors (`scripts/check_connector_parity.py` checks
//! it). Two helpers draw as the connector does: [`to_hsla`] converts a theme
//! colour to the `Hsla` gpui paints, and [`layer_over`] composites a state
//! layer over the fill it covers.
//!
//! **Per-widget geometry.** Heights, paddings, radii, borders and text sizes
//! reach the widgets through the [`geometry`] module: pure builders returning a
//! `StyleRefinement` that the application applies with
//! `gpui_component::StyledExt::refine_style`, where gpui-component applies the
//! caller's style after its own geometry. `apply` installs the theme, the
//! base-layer overrides and the observer that keeps them installed.
//!
//! **Limits.** Geometry on inner elements the caller's style cannot reach
//! (checkbox and radio indicators, switch, slider, separator thickness,
//! splitter width, button icon gap, popup-menu rows), and tab
//! height, radius and text size, which `Tab`'s render writes into the same
//! style bag the caller's setters fill (`tab/tab.rs:986-994` at gpui-component 0.10.0), stay upstream
//! work; the roadmap's *Upstream receivers for the gpui connector*
//! (<https://github.com/tiborgats/native-theme/blob/main/ROADMAP.md#upstream-receivers-for-the-gpui-connector>)
//! lists the requests to upstream, read at gpui-component 0.10.0. For
//! the checkbox, radio, switch, slider, progress bar, spinner, tab bar and
//! separator, the `widgets` module (feature `widgets`) draws controls of its own on
//! gpui-base's headless primitives, every part from the theme.
//!
//! # Features
//!
//! The first six are on by default; `gpui-fast` is off, because it changes the
//! GPUI core rather than adding to it, and `native` and `watch` are off, as in
//! native-theme.
//!
//! | Feature | Enables |
//! |---------|---------|
//! | `widgets` | the `widgets` module: a checkbox, radio, switch, slider, progress bar, spinner, tab bar and separator drawn from the theme, for the parts gpui-component draws from literals of its own |
//! | `material-icons` | the bundled Material Symbols set (`native-theme/material-icons`) |
//! | `lucide-icons` | the bundled Lucide set (`native-theme/lucide-icons`) |
//! | `system-icons` | the platform's own icons (`native-theme/system-icons`) |
//! | `svg-rasterize` | SVG icons rasterized by this crate (`native-theme/svg-rasterize`), and the widget icons (`icons::WidgetIcons`) |
//! | `system-fonts` | a theme family the system lacks is drawn in the family the platform substitutes for it ([`font_family`]; `native-theme/system-fonts`) |
//! | `gpui-fast` | the crate built on GPUI Kit's GPUI Fast core instead of gpui-pre (`gpui-kit/gpui-fast`, `gpui-component/gpui-fast`) |
//! | `native` | the OS readers, `native-theme/native`; without one (or native-theme's `kde`, `portal`, `macos`, `windows`), `from_system()` is the platform preset on Linux and an error on macOS and Windows |
//! | `watch` | `on_theme_change`, a closure run on gpui's foreground, with a window, when the OS theme changes, through `native-theme/watch` and `futures` (see [Runtime theme change](#runtime-theme-change)) |
//!
//! The crate names GPUI through gpui-kit, so it is built on whichever core
//! gpui-kit is: an application that enables `gpui-kit/gpui-fast` with
//! gpui-kit's `component` feature (on by default) gets this crate on GPUI Fast
//! without `gpui-fast` here. Enable `gpui-fast` here only for an application
//! on GPUI Fast otherwise (one that depends on gpui-component directly, or
//! uses gpui-kit without `component`): it switches gpui-kit and
//! gpui-component together, since the two cores' types are distinct. The
//! README's *Backends* section has the details.
//!
//! Without `svg-rasterize` an SVG icon is still converted: [`icons`] hands
//! gpui the (colorized) SVG bytes as an undecoded `ImageSource::Image`, which
//! paints nothing the first time it comes up and is rasterized at a size gpui
//! chooses. [`icons::to_image_source`] documents it.
//!
//! # Runtime theme change
//!
//! With the `watch` feature and a reader feature (`native`),
//! `on_theme_change(window, cx, f)` runs `f` on gpui's foreground, with the
//! window and the `App`, each time the OS theme changes, for as long as the
//! `ThemeSubscription` it returns is held and the window is open; register
//! it on the main window, since events stop once that window closes. In
//! `f`, call `native_theme_gpui::native_theme::detect::invalidate_caches()`
//! (the source crate, re-exported, so no second dependency names it), read
//! the theme again with the entry point the application used
//! (`SystemTheme::from_system()`, or
//! `SystemTheme::from_system_with_preset` for a pinned preset), and
//! `apply_system_theme` it; gpui-component's `Theme::sync_system_appearance`
//! keeps switching between its light and dark palettes after that:
//!
//! ```rust,ignore
//! use native_theme_gpui::native_theme::detect::invalidate_caches;
//! use native_theme_gpui::{SystemTheme, apply_system_theme, on_theme_change};
//!
//! // Held while the application follows the OS theme; dropping it stops
//! // the watcher.
//! let watcher = on_theme_change(window, cx, |_event, _window, cx| {
//!     invalidate_caches();
//!     if let Ok(sys) = SystemTheme::from_system() {
//!         apply_system_theme(&sys, cx);
//!     }
//! })?;
//! ```

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::disallowed_methods)]
// GPUI through gpui-kit, which re-exports the core it is built on: gpui-pre,
// or GPUI Fast under `gpui-kit/gpui-fast` (gpui-kit `src/lib.rs:94, 101-103`).
extern crate gpui_kit as gpui;

pub mod base_layer;
pub(crate) mod colors;
#[cfg(test)]
mod compat;
pub(crate) mod config;
pub(crate) mod derive;
pub mod geometry;
// The freedesktop icon-theme fixture the tests run in a child process.
#[cfg(all(test, target_os = "linux", feature = "system-icons"))]
use native_theme_test_fixtures as icon_fixture;
pub mod icons;
pub mod next;
#[cfg(test)]
mod showcase;
pub mod variants;
#[cfg(feature = "watch")]
mod watch;
#[cfg(feature = "widgets")]
pub mod widgets;

#[cfg(feature = "watch")]
pub use watch::on_theme_change;

// The source crate, re-exported as the egui and iced connectors do, so an
// application reaches the rest of native-theme's API
// (`native_theme_gpui::native_theme::detect::invalidate_caches()`) without a
// dependency of its own: a downstream `Cargo.toml` need not add a second
// one, whose version could drift from the connector's.
pub use native_theme;

// Re-export native-theme types that appear in public signatures so downstream
// crates don't need native-theme as a direct dependency.
// Issue 8 + 48: re-export Result, Rgba, Error
pub use native_theme::color::Rgba;
pub use native_theme::error::Error;
pub use native_theme::icons::{
    AnimatedIcon, IconData, IconProvider, IconRole, IconSet, TransformAnimation,
};
pub use native_theme::theme::{ColorMode, ResolvedTheme, Theme};
#[cfg(feature = "watch")]
pub use native_theme::watch::{ThemeChangeEvent, ThemeSubscription};
pub use native_theme::{AccessibilityPreferences, Result};

#[cfg(target_os = "linux")]
pub use native_theme::detect::LinuxDesktop;

/// The README's code blocks, compiled as doctests so they cannot drift from the API; the
/// runtime-theme-change block needs `watch`, the theme-drawn widgets block `widgets`, and
/// the widget icons' blocks `svg-rasterize`.
#[cfg(all(
    doctest,
    feature = "watch",
    feature = "widgets",
    feature = "svg-rasterize"
))]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

use gpui::{App, Global, Hsla, SharedString, px};
use gpui_base::input::CursorBlink;
use gpui_component::highlighter::HighlightThemeStyle;
use gpui_component::scroll::ScrollbarMode;
use gpui_component::theme::{Theme as GpuiTheme, ThemeMode as GpuiThemeMode};
use std::rc::Rc;
use std::time::Duration;

/// The values of the global theme beside its colours that [`next::to_theme`]
/// writes onto the theme and its `ThemeConfig`, read from the 0.8.0 model by
/// the connector's `next` module: the families as [`font_family`] gives
/// them, the sizes already scaled.
pub(crate) struct ThemeScalars {
    pub(crate) is_dark: bool,
    pub(crate) font_family: SharedString,
    pub(crate) font_size: f32,
    pub(crate) mono_font_family: SharedString,
    pub(crate) mono_font_size: f32,
    pub(crate) radius: f32,
    pub(crate) radius_lg: f32,
    pub(crate) shadow: bool,
    /// Whether gpui-component's focus band is on for any focus
    /// (`colors::focus_band`).
    pub(crate) focus_band: bool,
    /// Whether the platform draws overlay scrollbars.
    pub(crate) overlay_scrollbars: bool,
    /// The corner radius of a client-decorated window.
    pub(crate) window_radius: f32,
    /// The caret's blink, `None` where the theme states none
    /// ([`caret_blink_of`]).
    pub(crate) cursor_blink: Option<CursorBlink>,
    /// The highlighter style of the theme's mode
    /// ([`config::highlight_style_of`]).
    pub(crate) highlight: HighlightThemeStyle,
}

/// gpui-component's mode of a dark (`is_dark`) or light theme.
fn mode_of(is_dark: bool) -> GpuiThemeMode {
    if is_dark {
        GpuiThemeMode::Dark
    } else {
        GpuiThemeMode::Light
    }
}

/// Write `s` onto `theme`: its `mode`, fonts, radii, `shadow`, `focus_ring`,
/// `scrollbar_mode`, `window_radius`, `cursor_blink` where `s` states a
/// blink, and `highlight_theme`.
pub(crate) fn apply_scalars(theme: &mut GpuiTheme, s: &ThemeScalars) {
    theme.mode = mode_of(s.is_dark);
    theme.font_family = s.font_family.clone();
    // §3.4: gpui-component's `WindowState` root plugin sets the window rem
    // to font_size (gpui-component 0.10.0 src/root.rs:725), so scaling these two sizes scales every rem-relative
    // size in gpui-component, as the platform toolkit scales its own text.
    theme.font_size = px(s.font_size);
    theme.mono_font_family = s.mono_font_family.clone();
    theme.mono_font_size = px(s.mono_font_size);
    theme.radius = px(s.radius);
    theme.radius_lg = px(s.radius_lg);
    theme.shadow = s.shadow;

    // §8.3 and D4: the band is drawn where the ring has a width and the
    // platform does not show it for keyboard focus only; its width and offset
    // have no receiver.
    theme.focus_ring = s.focus_band;

    // §8.3: Scrolling (overlay, auto-hide) when the platform draws overlay
    // scrollbars, Always otherwise.
    theme.scrollbar_mode = if s.overlay_scrollbars {
        ScrollbarMode::Scrolling
    } else {
        ScrollbarMode::Always
    };

    // The corner radius of a client-decorated window, which gpui-component's
    // WindowBorder, Root and TitleBar round (gpui-component
    // src/window_border.rs:28-29): the window's own.
    theme.window_radius = px(s.window_radius);

    // Rationale B5: the theme's caret blink; where it states none, upstream's
    // default stays, and `apply` installs the application's.
    if let Some(blink) = s.cursor_blink {
        theme.cursor_blink = blink;
    }

    // Issue 43/44: the highlight theme follows the mode, so syntax
    // highlighting takes the mode's colours. Its style is the one the config
    // carries, which fills the code editor and its gutter from the
    // platform's field fill.
    let highlight = if s.is_dark {
        gpui_component::highlighter::HighlightTheme::default_dark()
    } else {
        gpui_component::highlighter::HighlightTheme::default_light()
    };
    let mut highlight = (*highlight).clone();
    highlight.style = s.highlight.clone();
    theme.highlight_theme = std::sync::Arc::new(highlight);
}

/// Scales a text size from the resolved theme by the user's text-scaling
/// preference, as `to_theme` scales `font_size` and the `geometry` builders
/// scale the widget fonts they apply.
///
/// For a size the connector does not apply itself: a `text_scale` role's
/// (`resolved.text_scale.caption.size`, …) or a widget font set by hand. The
/// factor applies to every text size alike. A factor that is not finite and
/// positive is ignored, and a size whose product with the factor is not a
/// normal positive number is returned as it is
/// ([`AccessibilityPreferences::scaled`]). `native_theme_egui::scaled_text_size`
/// returns that product as it is, by the egui connector's spec, §8.6, and the
/// egui atlas writes egui's own size in its place, with a `Note::ValueSanitised`.
#[must_use]
pub fn scaled_text_size(size: f32, prefs: &AccessibilityPreferences) -> f32 {
    prefs.scaled(size)
}

/// `layer` composited over `base` as the connector composites a theme's
/// state layers: source-over with straight alpha in sRGB, so the result
/// covers `layer.a + base.a × (1 − layer.a)`
/// ([`native_theme::color::composite_over`], which takes the layer first,
/// through `gpui::Rgba`). The filled buttons' hover and pressed fills of a
/// 0.7.2 theme, whose model states them as layers
/// (`ThemeColor::button_hover`, `button_active`, …), and the widgets' hover
/// states are this composite of the theme's layer over the fill it covers,
/// so an application drawing a layered state of its own — a stated
/// `hover_background` over a control's fill — matches them through it. An
/// opaque layer, and any layer over a transparent base, comes back as it
/// is, and a transparent one gives `base`. Where `base` or `layer` is opaque this equals `Hsla::blend`;
/// where both are translucent `blend` keeps `base`'s alpha, and this does
/// not.
#[must_use]
pub fn layer_over(base: Hsla, layer: Hsla) -> Hsla {
    colors::over(base, layer)
}

/// A colour of the theme as the `Hsla` gpui paints: the conversion the
/// connector maps every colour of a [`ResolvedTheme`] with, so a colour an
/// application converts for a widget of its own is the one the connector would
/// give. Each channel, alpha included, is the byte over 255, through
/// `gpui::Rgba`; nothing is premultiplied or rounded.
///
/// # Examples
///
/// ```
/// use native_theme_gpui::{Rgba, to_hsla};
///
/// // An opaque colour stays opaque, a translucent one keeps its alpha.
/// assert_eq!(to_hsla(Rgba::rgb(0x3d, 0xae, 0xe9)).a, 1.0);
/// assert_eq!(to_hsla(Rgba::new(0, 0, 0, 0x80)).a, 128.0 / 255.0);
/// ```
#[must_use]
pub fn to_hsla(rgba: Rgba) -> Hsla {
    colors::rgba_to_hsla(rgba)
}

/// The family gpui is asked to draw `family` in. On macOS (`macos`), the
/// system UI font's stated family — "SF Pro" caselessly,
/// `native_theme::fonts::is_macos_system_ui_family` — becomes gpui's own
/// alias `.SystemUIFont`, "used to identify the system UI font, which varies
/// based on platform" (gpui-pre 0.3.12 `src/text_system.rs` line 1137): gpui's
/// macOS text system maps it to `.AppleSystemUIFont` through
/// `font_name_with_fallbacks` (gpui-pre 0.3.12 `src/text_system.rs` lines 1262–1272,
/// gpui-pre-apple 0.3.12 `src/text_system.rs` line 290) and looks that up among
/// its memory fonts first, then in the system source (lines 294–297), so Core
/// Text supplies its own system UI font. Its twin, the system monospaced
/// font's stated family — "SF Mono" caselessly,
/// `native_theme::fonts::is_macos_system_mono_family` — becomes the font's
/// family name, `.AppleSystemUIFontMonospaced` (`docs/platform-facts.md:65`;
/// the familyName macOS 26 reports for `+monospacedSystemFontOfSize:weight:`,
/// `docs/evidence/os-probe/2026-10-11-run-38129819806/os-probe-macos-26/probe.toml:162`),
/// which the same lookup takes as it takes `.AppleSystemUIFont`: font-kit's
/// `select_family_by_name`, memory fonts first, then the system source
/// (gpui-pre-apple 0.3.12 `src/text_system.rs` lines 290–297), a Core Text
/// query by `NSFontFamilyAttribute` (zed-font-kit 0.14.1-zed
/// `src/sources/core_text.rs` lines 69–80); "SF Mono" is in no font database
/// of the runners (M9-167). Every other family, and every
/// family elsewhere, is passed as stated: fontdb-style databases file the
/// font under `.SF NS`, but gpui does not draw from one. The platform is a
/// parameter so the unit tests run on every platform; the callers pass
/// `cfg!(target_os = "macos")`.
pub(crate) fn ui_font_family(family: &std::sync::Arc<str>, macos: bool) -> SharedString {
    if macos && native_theme::fonts::is_macos_system_ui_family(family) {
        SharedString::from(".SystemUIFont")
    } else if macos && native_theme::fonts::is_macos_system_mono_family(family) {
        SharedString::from(".AppleSystemUIFontMonospaced")
    } else {
        SharedString::from(family.clone())
    }
}

/// The family gpui is asked to draw a theme's `family` in: the macOS alias
/// of `ui_font_family`; with feature `system-fonts`, where the system
/// lacks `family`, the family the platform substitutes for it
/// (`native_theme::fonts::substitute_family_cached`: fontconfig's match on
/// Linux and the other non-Apple, non-Android unix systems, the font every
/// native application of the system gets); else `family` as
/// stated. gpui's own answer to a family its text system cannot find is a
/// list of its own, `.ZedMono` first (gpui-pre 0.3.12 `src/text_system.rs`
/// lines 261-272, 604-614), not the platform's. The platform is asked once
/// per family and the answer kept for the process, so a caller may ask
/// every frame. The first ask for a family runs on the calling thread: on
/// Linux and the other non-Apple, non-Android unix systems one `fc-match`
/// process, about 12.5 ms measured on one Linux machine, with a 2 s timeout.
/// A thread asking for another family, or for one already answered, does
/// not wait for it.
#[must_use]
pub fn font_family(family: &std::sync::Arc<str>) -> SharedString {
    let alias = ui_font_family(family, cfg!(target_os = "macos"));
    if alias.as_ref() != family.as_ref() {
        return alias;
    }
    match substituted_family(family) {
        Some(substitute) => SharedString::from(substitute),
        None => alias,
    }
}

/// A theme's font style as gpui's, for the `geometry` builders and the
/// widgets' labels alike.
pub(crate) fn font_style(style: native_theme::theme::FontStyle) -> gpui::FontStyle {
    match style {
        native_theme::theme::FontStyle::Normal => gpui::FontStyle::Normal,
        native_theme::theme::FontStyle::Italic => gpui::FontStyle::Italic,
        native_theme::theme::FontStyle::Oblique => gpui::FontStyle::Oblique,
    }
}

/// [`font_family`]'s substitute for `family`, asked of the platform once.
#[cfg(feature = "system-fonts")]
fn substituted_family(family: &str) -> Option<String> {
    native_theme::fonts::substitute_family_cached(family)
}

/// Without feature `system-fonts`, no family is substituted.
#[cfg(not(feature = "system-fonts"))]
fn substituted_family(_family: &str) -> Option<String> {
    None
}

/// The caret's blink as gpui-base's `CursorBlink`, of the durations `on`,
/// `off` and `timeout`, in milliseconds, each `None` where unstated; `None`
/// where `off` is unstated.
///
/// An `off` of 0 is a caret that does not blink, `CursorBlink::steady()`.
/// Otherwise it is `CursorBlink::blinking` with each phase half of `on` and
/// `off` together, and `timeout`, where stated, as its idle time-out.
/// gpui-base blinks in equal phases only (gpui-base 0.10.0
/// `src/input/base/blink_cursor.rs`, `CursorBlink::blinking`), so the half-sum
/// keeps the platform's rate and loses the share of the cycle the caret is
/// shown (rationale B5 (b)). An `off` without an `on` gives `None`.
pub(crate) fn caret_blink_of(
    on: Option<u32>,
    off: Option<u32>,
    timeout: Option<u32>,
) -> Option<CursorBlink> {
    match off? {
        0 => Some(CursorBlink::steady()),
        off => {
            let on = on?;
            let half_sum = Duration::from_micros(
                u64::from(on)
                    .saturating_add(u64::from(off))
                    .saturating_mul(500),
            );
            let blink = CursorBlink::blinking(half_sum);
            Some(match timeout {
                Some(timeout) => blink.with_idle_timeout(Duration::from_millis(u64::from(timeout))),
                None => blink,
            })
        }
    }
}

// ---------------------------------------------------------------------------
// Installation: NativeTheme global, apply family, base-layer observer (§8.1, §3.3)
// ---------------------------------------------------------------------------

/// The native theme installed by [`next::apply`]; one per `App`, read with
/// [`ActiveNativeTheme::native_theme`].
///
/// Stores both resolved variants of one theme (when known) because upstream's
/// `Theme::change` switches modes without going through the connector, and the
/// re-apply observer must then find the variant of the mode upstream switched
/// to. Each variant is kept with the display name of the theme that stored it, so
/// a later `apply` of another theme drops it. Every field's default is the
/// right initial state, so `Default` is derived (a hand-written impl would
/// trip clippy's `derivable_impls`).
#[derive(Debug, Default)]
pub struct NativeTheme {
    light: Option<StoredVariant>,
    dark: Option<StoredVariant>,
    accessibility: AccessibilityPreferences,
    /// Set by the observer around its own write of `gpui_base::Theme`, so it
    /// can tell that notification from an upstream rebuild (§3.3).
    reapplying: bool,
    observer_installed: bool,
    /// Mode `apply` last installed; the fallback when the styled theme global
    /// is absent (D29).
    last_is_dark: bool,
}

impl Global for NativeTheme {}

/// A resolved variant and the display name of the theme that stored it.
#[derive(Debug)]
struct StoredVariant {
    name: SharedString,
    variant: Variant,
}

/// A stored variant: a 0.8.0 resolved theme with what the connector installs
/// from it, which [`next::apply`] stores.
#[derive(Debug)]
pub(crate) enum Variant {
    Next(Box<next::Installed>),
}

impl Variant {
    /// The tooltip show delay to install.
    fn tooltip_show_delay(&self) -> Option<Duration> {
        match self {
            Self::Next(installed) => installed.tooltip_delay,
        }
    }

    /// The caret's blink to install.
    fn caret_blink(&self) -> Option<CursorBlink> {
        match self {
            Self::Next(installed) => installed.caret_blink,
        }
    }

    /// The variant's `ThemeConfig`, under the display name `name` and in the
    /// mode `mode`.
    fn config(
        &self,
        name: &SharedString,
        mode: GpuiThemeMode,
    ) -> Rc<gpui_component::theme::ThemeConfig> {
        match self {
            Self::Next(installed) => {
                let mut config = (*installed.config).clone();
                config.name = name.clone();
                config.mode = mode;
                Rc::new(config)
            }
        }
    }

    /// The scroll bar's and the resize handles' values for gpui-base.
    fn base_overrides(&self) -> (base_layer::ScrollbarGeometry, gpui_base::ResizableTheme) {
        match self {
            Self::Next(installed) => (installed.scrollbar.clone(), installed.resizable),
        }
    }

    /// The colours whose 12 base-palette fields the observer restores.
    fn base_palette(&self) -> gpui_component::theme::ThemeColor {
        match self {
            Self::Next(installed) => installed.palette,
        }
    }

    /// The native colours of the three fields gpui-component caps.
    fn capped_natives(&self) -> colors::CappedNatives {
        match self {
            Self::Next(installed) => installed.capped,
        }
    }

    /// Whether the platform shows its focus ring for keyboard focus only,
    /// and the ring has a width (`focus_ring.trigger`, the ring's width).
    fn keyboard_focus_band(&self) -> bool {
        match self {
            Self::Next(installed) => installed.keyboard_focus_band,
        }
    }
}

impl NativeTheme {
    fn is_dark(&self, cx: &App) -> bool {
        cx.try_global::<GpuiTheme>()
            .map(GpuiTheme::is_dark)
            .unwrap_or(self.last_is_dark)
    }

    fn stored(&self, is_dark: bool) -> Option<&StoredVariant> {
        if is_dark {
            self.dark.as_ref()
        } else {
            self.light.as_ref()
        }
    }

    fn source(&self, is_dark: bool) -> Option<&Variant> {
        self.stored(is_dark).map(|stored| &stored.variant)
    }

    /// The 0.8.0 theme [`next::apply`] stored for the styled theme's current
    /// mode, if any.
    #[must_use]
    pub fn next_resolved(&self, cx: &App) -> Option<&native_theme::next::ResolvedTheme> {
        match self.source(self.is_dark(cx))? {
            Variant::Next(installed) => Some(&installed.resolved),
        }
    }

    /// The preferences `apply` / `apply_accessibility` last installed.
    #[must_use]
    pub fn accessibility(&self) -> &AccessibilityPreferences {
        &self.accessibility
    }
}

/// `cx.native_theme()`, mirroring gpui-component's `cx.theme()`.
pub trait ActiveNativeTheme {
    /// The installed [`NativeTheme`], or `None` before [`next::apply`] ran.
    fn native_theme(&self) -> Option<&NativeTheme>;
}

impl ActiveNativeTheme for App {
    fn native_theme(&self) -> Option<&NativeTheme> {
        self.try_global::<NativeTheme>()
    }
}

/// Borrowed inputs of every `geometry` builder: the resolved theme the values
/// come from, and the accessibility preferences, whose text-scaling factor
/// scales its text sizes.
#[derive(Clone, Copy, Debug)]
pub struct Native<'a> {
    /// The resolved theme the values come from.
    pub resolved: &'a ResolvedTheme,
    /// Accessibility preferences; only `text_scaling_factor` affects geometry.
    pub accessibility: &'a AccessibilityPreferences,
}

impl<'a> Native<'a> {
    /// Unscaled, no reductions: for the preset path and tests.
    #[must_use]
    pub fn unscaled(resolved: &'a ResolvedTheme) -> Self {
        Self {
            resolved,
            accessibility: &AccessibilityPreferences::DEFAULT,
        }
    }
}

/// Apply a runtime change of the accessibility preferences (a portal signal,
/// a settings toggle): stores `prefs` in [`NativeTheme`], where one is
/// installed, and forwards their reduced motion. The installed theme is not
/// rebuilt: a 0.8.0 theme is resolved for its context (text scale, reduced
/// transparency), so to follow a change of those, resolve the theme again
/// for the new context and [`next::apply`] it. It leaves `cursor_blink` as it
/// is installed.
pub fn apply_accessibility(prefs: &AccessibilityPreferences, cx: &mut App) {
    if cx.has_global::<NativeTheme>() {
        cx.global_mut::<NativeTheme>().accessibility = prefs.clone();
    }
    forward_reduce_motion(prefs.reduce_motion, cx);
}

/// Whether the connector switched `App::reduce_motion` on and has not yet
/// switched it back (spec v0.5.9 §5).
#[derive(Default)]
struct ReduceMotionRequest(bool);

impl Global for ReduceMotionRequest {}

/// `true` is a request: switch the flag on, remembering that the connector did
/// so if it was off. `false` is the absence of a request: undo the connector's
/// own switch, if any, and ask gpui-base (which reads the OS preference itself)
/// to re-read the system. gpui-base writes only a flag it still
/// owns, so a flag the application set is never cleared here. An explicit
/// choice through gpui-base's `set_reduce_motion_preference`
/// (`ReduceMotionPreference`, gpui-base 0.10.0 `src/reduce_motion.rs:85-127`)
/// is protected from gpui-base's readings only: a request still switches the
/// flag on over an explicit `Allow`.
fn forward_reduce_motion(reduce: bool, cx: &mut App) {
    if reduce {
        if !cx.reduce_motion() {
            cx.default_global::<ReduceMotionRequest>().0 = true;
            cx.set_reduce_motion(true);
        }
        return;
    }
    if std::mem::take(&mut cx.default_global::<ReduceMotionRequest>().0) {
        cx.set_reduce_motion(false);
    }
    gpui_base::apply_system_reduce_motion(cx);
}

/// The show delay the connector last installed on gpui-base's
/// `TooltipDefaults`, and the application's own, which a theme without a
/// delay brings back (spec §7.4).
#[derive(Default)]
struct TooltipDelayWrite {
    /// What the connector last installed; `None` before its first write.
    last_written: Option<Duration>,
    /// The delay installed before the connector's first write, or set by the
    /// application since.
    app_delay: Duration,
}

impl Global for TooltipDelayWrite {}

/// Install `theme`'s delay as the `TooltipDefaults` show delay, or the
/// application's where the theme states none. A show delay that is not the
/// one the connector last wrote was set by the application (or is gpui-base's
/// default, before the first write), so it becomes the application's delay.
/// The grace period is never touched. Decided by value, as gpui-base decides
/// reduced motion: an application delay equal to the one the connector last
/// wrote is taken for the connector's.
fn install_tooltip_delay(theme: Option<Duration>, cx: &mut App) {
    let current = gpui_base::TooltipDefaults::global(cx);
    let state = cx.default_global::<TooltipDelayWrite>();
    if state.last_written != Some(current.show_delay()) {
        state.app_delay = current.show_delay();
    }
    let delay = theme.unwrap_or(state.app_delay);
    state.last_written = Some(delay);
    if delay != current.show_delay() {
        current.with_show_delay(delay).install(cx);
    }
}

/// The caret blink the connector last installed on the styled theme, and the
/// application's own, which a theme without a blink brings back (rationale
/// B5).
#[derive(Default)]
struct CursorBlinkWrite {
    /// What the connector last installed; `None` before its first write.
    last_written: Option<CursorBlink>,
    /// The blink installed before the connector's first write, or set by the
    /// application since.
    app_blink: CursorBlink,
}

impl Global for CursorBlinkWrite {}

/// The `cursor_blink` to install: `theme`'s blink, or the application's where
/// the theme states none. An installed blink that is not the one the
/// connector last wrote was set by the application (or is gpui-component's
/// default, before the first write), so it becomes the application's blink.
/// The result is recorded as the connector's last write. Decided by value, as
/// [`install_tooltip_delay`] decides: an application blink equal to the one
/// the connector last wrote is taken for the connector's.
fn cursor_blink_to_install(theme: Option<CursorBlink>, cx: &mut App) -> CursorBlink {
    let current = GpuiTheme::global(cx).cursor_blink;
    let state = cx.default_global::<CursorBlinkWrite>();
    if state.last_written != Some(current) {
        state.app_blink = current;
    }
    let blink = theme.unwrap_or(state.app_blink);
    state.last_written = Some(blink);
    blink
}

/// [`install_tooltip_delay`] for the stored variant of the styled theme's
/// current mode, or for no delay where none is stored.
fn install_variant_tooltip_delay(cx: &mut App) {
    let delay = cx
        .try_global::<NativeTheme>()
        .and_then(|nt| nt.source(nt.is_dark(cx)))
        .and_then(Variant::tooltip_show_delay);
    install_tooltip_delay(delay, cx);
}

pub(crate) fn apply_inner(
    mut theme: GpuiTheme,
    light: Option<Variant>,
    dark: Option<Variant>,
    prefs: &AccessibilityPreferences,
    cx: &mut App,
) {
    let is_dark = theme.is_dark();
    // The display name of the config `to_theme` built for this mode; the other
    // variant's config takes the same name.
    let name: SharedString = theme.theme_name().clone();
    // The blink of the variant handed for the styled theme's mode, which
    // `next::apply` hands.
    let variant_blink = if is_dark { &dark } else { &light }
        .as_ref()
        .map(Variant::caret_blink);
    {
        let nt = cx.default_global::<NativeTheme>();
        // The stored pair is the two modes of one theme: another theme's
        // variant would be installed under this theme's name.
        nt.light.take_if(|stored| stored.name != name);
        nt.dark.take_if(|stored| stored.name != name);
        if let Some(light) = light {
            nt.light = Some(StoredVariant {
                name: name.clone(),
                variant: light,
            });
        }
        if let Some(dark) = dark {
            nt.dark = Some(StoredVariant {
                name: name.clone(),
                variant: dark,
            });
        }
        nt.accessibility = prefs.clone();
        nt.last_is_dark = is_dark;
    }

    // D29: the styled accessors panic on a missing global; init creates it.
    if !cx.has_global::<GpuiTheme>() {
        gpui_component::init(cx);
    }
    let cursor_blink = match variant_blink {
        Some(blink) => cursor_blink_to_install(blink, cx),
        None => GpuiTheme::global(cx).cursor_blink,
    };
    // The four settings are the application's, not theme data: upstream's own
    // switch (`Theme::change` -> `apply_config`, gpui-component
    // src/theme/schema.rs:1082-1129) leaves them, and so does `apply`; the
    // blink is the theme's, or the application's where the theme states none.
    let installed = GpuiTheme::global_mut(cx);
    theme.notification = installed.notification.clone();
    theme.list = installed.list.clone();
    theme.sheet = installed.sheet.clone();
    theme.motion = installed.motion.clone();
    theme.cursor_blink = cursor_blink;
    *installed = theme;

    // D34: the other mode's config from its stored variant, so Theme::change
    // reproduces the native palette instead of the registry default.
    let other_config = cx.try_global::<NativeTheme>().and_then(|nt| {
        nt.source(!is_dark).map(|other| {
            let mode = if is_dark {
                GpuiThemeMode::Light
            } else {
                GpuiThemeMode::Dark
            };
            other.config(&name, mode)
        })
    });
    if let Some(cfg) = other_config {
        let styled = GpuiTheme::global_mut(cx);
        if is_dark {
            styled.light_theme = cfg;
        } else {
            styled.dark_theme = cfg;
        }
    }

    GpuiTheme::sync_base(cx);
    // `false`: this write's notification may be delivered before the observer
    // is active (§3.3), so it must not be marked as the observer's own.
    write_base_overrides(cx, false);
    forward_reduce_motion(prefs.reduce_motion, cx);
    install_variant_tooltip_delay(cx);
    install_observer_once(cx);
    gpui_base::Root::register_plugin::<FocusBand>(cx, |_, _| FocusBand::default());
    // D37: paint now. A change from a timer, portal signal or menu action must
    // not wait for the next input event. The theme is written through
    // `Theme::global_mut` and `sync_base`, which refresh nothing -- upstream
    // leaves the refresh to such a caller (gpui-component
    // src/theme/mod.rs:476-477), where its own `Theme::change` refreshes every
    // window (`:343`) -- and `refresh_windows` schedules every window (gpui-pre
    // src/app.rs:1420).
    cx.refresh_windows();
}

/// The values to write onto gpui-base for `is_dark` (spec §3.3 step 2):
/// the stored variant when there is one; otherwise geometry from the other
/// variant and colours from the styled theme, which is exactly upstream's own
/// projection (`scrollbar`, `scrollbar_thumb`, `scrollbar_thumb_hover` with
/// active = hover; `border` / `drag_border` for the handles).
fn base_overrides_for(
    nt: &NativeTheme,
    is_dark: bool,
    styled: Option<&GpuiTheme>,
) -> Option<(base_layer::ScrollbarGeometry, gpui_base::ResizableTheme)> {
    if let Some(variant) = nt.source(is_dark) {
        return Some(variant.base_overrides());
    }
    let (mut geometry, mut resizable) = nt.source(!is_dark)?.base_overrides();
    if let Some(styled) = styled {
        geometry.track = styled.scrollbar;
        geometry.track_active_border = styled.border;
        geometry.thumb = styled.scrollbar_thumb;
        geometry.thumb_hover = styled.scrollbar_thumb_hover;
        geometry.thumb_active = styled.scrollbar_thumb_hover;
        resizable.handle = Some(styled.border);
        resizable.active_handle = Some(styled.drag_border);
    }
    Some((geometry, resizable))
}

/// Compute and write the overrides for the current mode. `mark` flags the
/// write as the observer's own so the observer ignores its notification
/// (§3.3); only the observer passes `true`, because a flag set by `apply`
/// could be delivered before the observer is active and would then never be
/// cleared (rationale errors 40, 42).
fn write_base_overrides(cx: &mut App, mark: bool) {
    let Some(nt) = cx.try_global::<NativeTheme>() else {
        return;
    };
    let is_dark = nt.is_dark(cx);
    let Some((geometry, resizable)) = base_overrides_for(nt, is_dark, cx.try_global::<GpuiTheme>())
    else {
        return;
    };
    if mark {
        cx.global_mut::<NativeTheme>().reapplying = true;
    }
    base_layer::apply_overrides(&geometry, resizable, cx);
}

/// Whether gpui-base's resize-handle colours are the ones the connector would
/// write for the current mode. `ResizableTheme` derives no `PartialEq`, so both
/// fields are compared. `true` when nothing is stored (nothing to repair).
fn handles_hold_native_values(cx: &App) -> bool {
    let Some(nt) = cx.try_global::<NativeTheme>() else {
        return true;
    };
    let Some((_, expected)) = base_overrides_for(nt, nt.is_dark(cx), cx.try_global::<GpuiTheme>())
    else {
        return true;
    };
    let Some(current) = cx.try_global::<gpui_base::Theme>().map(|t| t.resizable) else {
        return true;
    };
    current.handle == expected.handle && current.active_handle == expected.active_handle
}

/// Restore the 12 base-palette colours (`red` … `cyan_light`) of the styled
/// theme, and their tokens, from the stored variant for the current mode
/// (D43).
///
/// `ThemeConfigColors` keeps them private (gpui-component
/// `src/theme/schema.rs:660-694`), so the config `apply` installs for a variant
/// cannot carry them; every `Theme::change` / `sync_system_appearance` resets
/// them to `ThemeColor::dark()` / `light()` (`:708-716`, `:1097-1101`) and
/// ends in `sync_base` (`theme/mod.rs:342`), whose `cx.set_global` of
/// `gpui_base::Theme` (`:481-486`) is the one write of it; its notification
/// reaches the base-theme observer. Writes only when a field differs; the
/// styled theme has no upstream observer, so the write triggers no rebuild.
/// After `apply` the connector is the sole writer of these 12 fields: it
/// writes them back on every notification of gpui-base's theme, so a value an
/// application sets on them does not stay (its own `Theme::update` causes such a
/// notification).
///
/// The three colours gpui-component caps (`selection`, `list_active`,
/// `table_active`) are restored beside this repair by [`restore_capped_colors`],
/// which, unlike it, writes through `Theme::update`: gpui-base keeps copies of
/// `selection` that only `sync_base` refreshes.
fn repair_base_palette(cx: &mut App) {
    let Some(nt) = cx.try_global::<NativeTheme>() else {
        return;
    };
    let is_dark = nt.is_dark(cx);
    let Some(variant) = nt.source(is_dark) else {
        return;
    };
    let native = variant.base_palette();
    // Probe a copy first so an unchanged palette causes no notification.
    let differs = cx.try_global::<GpuiTheme>().is_some_and(|styled| {
        let mut probe = styled.clone();
        colors::copy_base_palette(&native, &mut probe)
    });
    if differs {
        colors::copy_base_palette(&native, GpuiTheme::global_mut(cx));
    }
}

/// Restore `selection`, `list_active` and `table_active` of the styled theme,
/// with their tokens, from the stored variant for the current mode, where
/// each holds what gpui-component's alpha cap made of it; `true` when any was
/// restored.
///
/// gpui-component caps their alpha at 0.3, 0.2 and 0.2 whenever it applies a
/// `ThemeConfig` (gpui-component 0.10.0 `src/theme/schema.rs:1043-1074`, a
/// colour the config states included, `src/theme/color.rs:777-791`), so after
/// every `Theme::change`, `sync_system_appearance` or registry reload they
/// differ from what [`next::apply`] installed. A field is restored only when it holds
/// exactly that cap of the native colour (`colors::restore_capped`); any other
/// value is the application's and stays. A value the application sets to
/// exactly the capped native colour cannot be told from the cap and is
/// replaced too.
///
/// The write goes through `Theme::update`, which keeps the tokens in step and
/// ends in `sync_base`: gpui-base keeps copies of `selection` in its colour
/// tokens (gpui-component `src/theme/mod.rs:547`) and in the text view's
/// defaults (`src/text/mod.rs:54`), and paints selected text from the first
/// (gpui-base 0.9.1 `src/selectable_text.rs:221-223`). `sync_base` resets the
/// base overrides, so a caller writes them after a restore. A copy is probed
/// first, as in [`repair_base_palette`], because `Theme::update` notifies the
/// base theme's observers even when nothing changed.
fn restore_capped_colors(cx: &mut App) -> bool {
    let Some(nt) = cx.try_global::<NativeTheme>() else {
        return false;
    };
    let is_dark = nt.is_dark(cx);
    let Some(variant) = nt.source(is_dark) else {
        return false;
    };
    let native = variant.capped_natives();
    let capped = cx.try_global::<GpuiTheme>().is_some_and(|styled| {
        let mut probe = styled.clone();
        colors::restore_capped(&native, &mut probe)
    });
    if !capped {
        return false;
    }
    GpuiTheme::update(cx, |styled| colors::restore_capped(&native, styled))
}

/// Observe `gpui_base::Theme` (§3.3). On every delivery it repairs the base
/// palette ([`repair_base_palette`]), installs the current mode's tooltip delay,
/// and restores the three colours gpui-component caps ([`restore_capped_colors`]);
/// a restore ends in `sync_base`, which resets the base overrides, so it is
/// followed by a marked write of them and the delivery ends there. Otherwise the
/// delivery that carries the observer's own write is absorbed by `reapplying`,
/// and any other one is answered with a marked write. Terminates because
/// `global_mut` and `set_global` queue one deduplicated notification
/// (gpui-pre 0.3.12 `src/app.rs:2117-2131`, `:2555-2581`), delivered after the
/// pending mark is removed (`:2292-2297`): the observer's writes yield exactly one
/// further delivery, which finds nothing to restore and is absorbed.
///
/// The subscription activates through a deferred effect (`src/app.rs:2602-2615`)
/// at the end of the flush that follows this call, so a base-theme write made by
/// other code in the same update as the first `apply` (a
/// `Theme::sync_system_appearance` right after it) would stand until the next
/// rebuild. One deferred re-write, queued after the activation, closes that gap
/// (D38): its write is the first notification the active observer receives, and
/// that delivery repairs the palette and restores the three as any other does.
fn install_observer_once(cx: &mut App) {
    if cx
        .try_global::<NativeTheme>()
        .is_none_or(|nt| nt.observer_installed)
    {
        return;
    }
    cx.global_mut::<NativeTheme>().observer_installed = true;
    cx.observe_global::<gpui_base::Theme>(|cx| {
        // A rebuild also resets the 12 private base-palette colours (D43);
        // a plain comparison makes this safe on every delivery.
        repair_base_palette(cx);
        // A mode switch upstream (`Theme::change`) ends in this rebuild, and
        // the new mode's variant may state another delay. It writes only a
        // changed delay, to `TooltipDefaults`, which this observer does not
        // watch.
        install_variant_tooltip_delay(cx);
        // Before the branch below: a rebuild merged into the notification of
        // this observer's own write caps the three too, and the flag alone
        // would swallow it (spec §3.3, limit). The restore ended in
        // `sync_base`, which reset the base overrides; this write's
        // notification, merged with the sync's, is the one further delivery,
        // and `reapplying` absorbs it.
        if restore_capped_colors(cx) {
            write_base_overrides(cx, true);
            return;
        }
        let Some(nt) = cx.try_global::<NativeTheme>() else {
            return;
        };
        if nt.reapplying {
            cx.global_mut::<NativeTheme>().reapplying = false;
            // A rebuild another effect performs between this observer's write
            // and the delivery of its notification is merged into that
            // notification by GPUI's per-type deduplication, so the flag alone
            // would swallow it (spec §3.3, limit). The handle colours are
            // comparable and upstream's rebuild changes them, so repair when
            // they no longer hold the native values; the scrollbar styles are
            // opaque and cannot be checked.
            if !handles_hold_native_values(cx) {
                write_base_overrides(cx, true);
            }
            return;
        }
        write_base_overrides(cx, true);
    })
    .detach();
    // Effects are FIFO, so this runs after the activation above and after any
    // same-update write. `false`: the active observer re-applies once on its
    // delivery and absorbs its own write, like any other rebuild (§3.3).
    cx.defer(|cx| {
        write_base_overrides(cx, false);
        repair_base_palette(cx);
    });
}

/// Makes gpui-component's own focus band follow the theme's rule for when the ring shows,
/// in every window under gpui-base's `Root`: a plugin of `Root`, which [`next::apply`] registers.
///
/// Where the theme says the platform shows its ring for keyboard focus only
/// (`focus_ring.trigger`), `apply` leaves the band off, since gpui-component
/// draws it on a click as well. Before a window's `Root` builds its content, this sets
/// `Theme::focus_ring` for that window: on while its focus is one that followed a key press
/// (`Window::last_input_was_keyboard` when the focus arrived, kept until it moves), off
/// otherwise. On any other theme it writes nothing.
///
/// `Theme::focus_ring` is one value for the application, so each window's `Root` sets it
/// when it renders: a view drawn again without its `Root`, after another window's `Root`
/// rendered, reads that window's value until its own `Root` renders again. A `Root` made
/// before the first `apply` has no plugin.
///
/// Each write of the flag notifies the observers of gpui-component's `Theme` global
/// (gpui-pre 0.3.12 `src/app.rs:2555-2557`). Nothing in gpui-component, gpui-base, gpui-kit
/// or this crate observes it, but an application that observes it and refreshes its
/// windows, with two windows whose focus answers differ, re-renders on every frame.
#[derive(Default)]
struct FocusBand {
    /// The window's focus at the last render of its `Root`.
    focus: Option<gpui::WeakFocusHandle>,
    /// `Window::last_input_was_keyboard` at the render that first saw that focus.
    by_key: bool,
}

impl gpui::Render for FocusBand {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        gpui::Empty
    }
}

impl gpui_base::RootPlugin for FocusBand {
    // gpui-base 0.10.0 `src/root.rs:74-80`: `Root::render` runs every plugin's
    // `prepare` before it builds the window's content (`:246-252`), and it must
    // not notify (`:66-70`).
    fn prepare(&mut self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        let now = window.focused(cx).map(|handle| handle.downgrade());
        if self.focus != now {
            self.by_key = now.is_some() && window.last_input_was_keyboard();
            self.focus = now;
        }
        let keyboard_only = cx
            .native_theme()
            .and_then(|nt| nt.source(nt.is_dark(cx)))
            .is_some_and(Variant::keyboard_focus_band);
        if !keyboard_only {
            return;
        }
        let want = self.by_key;
        // A write queues the global's observers (gpui-pre 0.3.12
        // `src/app.rs:2555-2557`), so none is made where the value stands.
        if GpuiTheme::global(cx).focus_ring != want {
            GpuiTheme::global_mut(cx).focus_ring = want;
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    /// Tripwire: `gpui_component::Theme` has exactly these 22 fields in
    /// 0.10.0. Upstream carried three `tile_*` fields through 0.6.0 and 0.6.1
    /// that this connector never set, and nothing noticed until 0.6.2 removed
    /// them again; a field *added* in a release would be left at upstream's
    /// default just as silently. The struct is `#[non_exhaustive]` since
    /// 0.9.0, so a pattern naming every field no longer compiles without `..`;
    /// the names are read from its derived `Debug` instead, which prints every
    /// field, `#[serde(skip)]` ones included, so either change fails here by
    /// name.
    #[test]
    fn every_theme_field_is_named() -> next::Mapped<()> {
        use native_theme::next::{Preset, Theme, ThemeContext};
        let theme =
            next::to_theme(&Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark()))?;
        let named = [
            // Set by `to_theme` from the resolved native theme
            // (`cursor_blink` where the theme states a blink).
            "mode",
            "font_family",
            "font_size",
            "mono_font_family",
            "mono_font_size",
            "radius",
            "radius_lg",
            "window_radius",
            "shadow",
            "focus_ring",
            "scrollbar_mode",
            "highlight_theme",
            "cursor_blink",
            // `to_theme` fills the slot for `mode` only; the other keeps
            // `Theme::from(&ThemeColor)`'s empty `ThemeConfig::default()` until
            // a later `apply` stores the other variant (D34).
            "light_theme",
            "dark_theme",
            // Written by `Theme::from(&ThemeColor)`: the 140-field colour map,
            // the tokens upstream derives from it, and `transparent` (Issue 53).
            "colors",
            "tokens",
            "transparent",
            // Left to the application: native-theme models no notification
            // placement, list highlight default, sheet margin or motion
            // tokens (`ResolvedTheme` has no such field), so `to_theme`
            // leaves upstream's default and `apply` keeps the installed
            // theme's.
            "notification",
            "list",
            "sheet",
            "motion",
        ];
        // `{:#?}` puts each top-level field on a line of its own, indented
        // by four spaces; nested fields are indented further.
        let debug = format!("{theme:#?}");
        let mut fields: Vec<&str> = debug
            .lines()
            .filter_map(|line| line.strip_prefix("    "))
            .filter(|rest| !rest.starts_with(' '))
            .filter_map(|rest| rest.split_once(": ").map(|(name, _)| name))
            .collect();
        let mut expected = named.to_vec();
        fields.sort_unstable();
        expected.sort_unstable();
        assert_eq!(fields, expected, "gpui_component::Theme's fields changed");
        Ok(())
    }

    /// A family the system lacks is drawn in the family the platform
    /// substitutes for it, where feature `system-fonts` asks it; the answer
    /// is kept, so asking again gives the same family.
    #[test]
    fn a_missing_family_is_the_platforms_substitute() {
        let family = std::sync::Arc::<str>::from("native-theme: no such family");
        let drawn = font_family(&family);
        let platform = if cfg!(feature = "system-fonts") {
            substituted_family(&family)
        } else {
            None
        };
        match platform {
            Some(substitute) => assert_eq!(drawn.as_ref(), substitute),
            None => assert_eq!(drawn.as_ref(), family.as_ref()),
        }
        assert_eq!(font_family(&family), drawn, "asked again, another family");
    }

    /// On macOS the system UI font's stated family becomes gpui's own alias
    /// for it, `.SystemUIFont`; every other family, and every family on
    /// another platform, stays as stated (egui spec §8.8). The platform is
    /// a parameter, so this runs everywhere.
    #[test]
    fn the_macos_system_ui_font_is_gpuis_alias_only_on_macos() {
        for name in ["SF Pro", "sf pro"] {
            let family = std::sync::Arc::<str>::from(name);
            assert_eq!(ui_font_family(&family, true).as_ref(), ".SystemUIFont");
            assert_eq!(ui_font_family(&family, false).as_ref(), name);
        }
        for name in ["SF Pro Text", "SF Mono Text", "Inter", "Menlo"] {
            let family = std::sync::Arc::<str>::from(name);
            assert_eq!(ui_font_family(&family, true).as_ref(), name);
            assert_eq!(ui_font_family(&family, false).as_ref(), name);
        }
    }

    /// M9x CI item 10 (M9-167): on macOS the system monospaced font's stated
    /// family, "SF Mono" caselessly, becomes the face's own name,
    /// `.AppleSystemUIFontMonospaced` (docs/platform-facts.md:65), which gpui's
    /// macOS text system looks up as it does `.AppleSystemUIFont`; on another
    /// platform it stays as stated. The platform is a parameter, so this runs
    /// everywhere.
    #[test]
    fn the_macos_system_mono_font_is_its_face_only_on_macos() {
        for name in ["SF Mono", "sf mono", "SF MONO"] {
            let family = std::sync::Arc::<str>::from(name);
            assert_eq!(
                ui_font_family(&family, true).as_ref(),
                ".AppleSystemUIFontMonospaced",
                "{name} on macOS"
            );
            assert_eq!(ui_font_family(&family, false).as_ref(), name);
        }
    }

    /// The durations a theme states map to gpui-base's blink: an off phase of
    /// 0 is a steady caret, each phase otherwise half the on and off phases
    /// together, the time-out where stated, and an off phase without an on
    /// phase none.
    #[test]
    fn caret_blink_maps_each_case() {
        let ms = Duration::from_millis;
        assert_eq!(
            caret_blink_of(Some(600), Some(600), Some(10000)),
            Some(CursorBlink::blinking(ms(600)).with_idle_timeout(ms(10000)))
        );
        assert_eq!(
            caret_blink_of(Some(650), Some(350), None),
            Some(CursorBlink::blinking(ms(500)))
        );
        assert_eq!(
            caret_blink_of(Some(600), Some(0), Some(10000)),
            Some(CursorBlink::steady())
        );
        assert_eq!(
            caret_blink_of(Some(501), Some(500), None),
            Some(CursorBlink::blinking(Duration::from_micros(500_500)))
        );
        assert_eq!(caret_blink_of(None, Some(500), None), None);
        assert_eq!(caret_blink_of(None, None, None), None);
    }

    /// A text size the connector does not apply itself scales as the ones it
    /// does, and a degenerate factor leaves it as the theme states it.
    #[test]
    fn scaled_text_size_scales_every_size_alike() {
        use native_theme::next::{Preset, Theme, ThemeContext, WidgetState};
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
        let mut prefs = AccessibilityPreferences::default();
        for size in [
            r.button.label(WidgetState::NONE).size_px,
            next::text_scale(&r).caption.size_px,
        ] {
            prefs.text_scaling_factor = 1.5;
            assert_eq!(scaled_text_size(size, &prefs), size * 1.5);
            for factor in [0.0, -1.0, f32::NAN, f32::INFINITY] {
                prefs.text_scaling_factor = factor;
                assert_eq!(scaled_text_size(size, &prefs), size, "factor {factor}");
            }
        }
    }

    /// The crate root re-exports native-theme, so an application names its
    /// API through `native_theme_gpui::native_theme` with no dependency of
    /// its own, and it is the copy the connector's own types come from.
    #[test]
    fn native_theme_is_reached_through_the_connector() -> next::Mapped<()> {
        use crate::native_theme::next::{Preset, Theme, ThemeContext};
        let _: fn() = crate::native_theme::detect::invalidate_caches;
        let resolved: crate::native_theme::next::ResolvedTheme =
            Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        next::to_theme(&resolved)?;
        Ok(())
    }

    #[test]
    fn native_unscaled_has_factor_one() -> Result<()> {
        let resolved = Theme::preset("catppuccin-mocha")?
            .resolve(ColorMode::Dark)?
            .variant;
        let n = Native::unscaled(&resolved);
        assert_eq!(n.accessibility.text_scale_factor(), 1.0);
        assert!(!n.accessibility.reduce_motion);
        Ok(())
    }
}
