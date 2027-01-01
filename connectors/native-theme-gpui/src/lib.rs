//! gpui toolkit connector for native-theme.
//!
//! Turns a native-theme [`ResolvedTheme`](native_theme::ResolvedTheme) into a
//! configured gpui-component theme and installs it:
//!
//! - **build** one with [`to_theme`], or **install** one with [`apply`], which
//!   also installs the base layer (gpui-base's scroll bars and resize
//!   handles) and an observer that keeps what the theme's `ThemeConfig`
//!   cannot carry installed across gpui-component's own light/dark switch;
//! - **per-widget geometry and colours** that `ThemeColor` cannot carry: the
//!   [`geometry`] builders and the [`variants`];
//! - **icons** in the theme's icon set, gpui-component's widgets' too:
//!   [`icons`];
//! - **theme-drawn controls** for the parts gpui-component draws from literals
//!   of its own: the `widgets` module (feature `widgets`, on by default).
//!
//! A value the theme leaves unstated where the connector installs one, or
//! states in a form gpui cannot take, comes back as [`Unmapped`], which names
//! the theme's home of it; `apply` then installs nothing.
//!
//! # Quick start
//!
//! A preset resolved in each scheme with the OS's context, both installed, so
//! that gpui-component's own `Theme::change` and `sync_system_appearance`
//! switch between the two native palettes:
//!
//! ```rust,no_run
//! use native_theme_gpui::native_theme::{Preset, Scheme, Theme};
//! use native_theme_gpui::{apply, display_backend};
//!
//! # fn f(cx: &mut gpui_kit::App) -> Result<(), Box<dyn std::error::Error>> {
//! let mut os = Theme::from_system_or_default().context().clone();
//! os.display_backend = display_backend(cx);
//! let theme = Theme::preset(Preset::Adwaita);
//! apply(&theme.resolve(&os.clone().with_scheme(Scheme::Light)), cx)?;
//! apply(&theme.resolve(&os.with_scheme(Scheme::Dark)), cx)?; // dark is now current; both are stored
//! # Ok(())
//! # }
//! ```
//!
//! Call `gpui_kit::init` (or `gpui_component::init`) before `apply`: an `init`
//! afterwards switches the theme to light mode and resets the scroll bar mode.
//!
//! The crate's README covers the rest: the OS theme in both schemes with the
//! widgets' own icons, the core API, the per-widget geometry and button
//! variants, the theme-drawn widgets, the widget icons, the features, the
//! GPUI backends and accessibility, the runtime theme change, role, custom
//! and animated icons, and the limits.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::disallowed_methods)]
// GPUI through gpui-kit, which re-exports the core it is built on: official
// GPUI, or GPUI Fast under `gpui-kit/gpui-fast` (gpui-kit `src/lib.rs:103-106`).
extern crate gpui_kit as gpui;

#[cfg(all(
    any(target_os = "linux", target_os = "freebsd"),
    feature = "system-fonts",
    not(feature = "gpui-fast")
))]
mod bold_faces;
pub(crate) mod colors;
#[cfg(test)]
mod compat;
pub(crate) mod config;
pub(crate) mod derive;
mod display_backend;
// The freedesktop icon-theme fixture the tests run in a child process.
#[cfg(all(test, target_os = "linux", feature = "system-icons"))]
use native_theme_test_fixtures as icon_fixture;
pub mod icons;
mod mapping;
#[cfg(test)]
mod showcase;
pub mod toolkit;
#[cfg(feature = "watch")]
mod watch;
#[cfg(feature = "widgets")]
pub mod widgets;

pub use display_backend::display_backend;
pub use mapping::*;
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
// Issue 8 + 48: re-export Result, the colour type, Error
pub use native_theme::AccessibilityPreferences;
pub use native_theme::icons::{
    AnimatedIcon, IconData, IconProvider, IconRole, IconSet, TransformAnimation,
};
#[cfg(feature = "watch")]
pub use native_theme::watch::{ThemeChangeEvent, ThemeSubscription};
pub use native_theme::{Color, DisplayBackend, Error, Result};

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

use gpui::{App, Global, Hsla, SharedString, TextRenderingMode, px};
use gpui_base::ReduceMotionPreference;
use gpui_base::input::CursorBlink;
use gpui_component::highlighter::HighlightThemeStyle;
use gpui_component::scroll::ScrollbarMode;
use gpui_component::theme::{Theme as GpuiTheme, ThemeMode as GpuiThemeMode};
use std::rc::Rc;
use std::time::Duration;

/// The values of the global theme beside its colours that [`to_theme`]
/// writes onto the theme and its `ThemeConfig`: the families as
/// [`font_family`] gives them, with sizes already scaled.
pub(crate) struct ThemeScalars {
    pub(crate) is_dark: bool,
    pub(crate) font_family: SharedString,
    pub(crate) font_size: f32,
    /// The monospace family, `None` where the theme states none: the
    /// theme's own default family stays.
    pub(crate) mono_font_family: Option<SharedString>,
    pub(crate) mono_font_size: f32,
    pub(crate) radius: f32,
    pub(crate) radius_lg: f32,
    pub(crate) shadow: bool,
    /// Whether gpui-component's focus band is on (`colors::focus_band`): on
    /// any focus round a text field, a `Select` and a `Combobox`, and since
    /// 0.13.0 round a `Button`, `Checkbox`, `Radio`, `Switch` and `Toggle` only
    /// while the last input was the keyboard.
    pub(crate) focus_band: bool,
    /// When gpui-base's own scrollbars show (`mapping::scrollbar_mode`).
    pub(crate) scrollbar_mode: ScrollbarMode,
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
    if let Some(family) = &s.mono_font_family {
        theme.mono_font_family = family.clone();
    }
    theme.mono_font_size = px(s.mono_font_size);
    theme.radius = px(s.radius);
    theme.radius_lg = px(s.radius_lg);
    theme.shadow = s.shadow;

    // §8.3 and D4: the band is drawn where the ring has a width and the
    // platform does not show it for keyboard focus only; its width and offset
    // have no receiver.
    theme.focus_ring = s.focus_band;

    // §8.3.
    theme.scrollbar_mode = s.scrollbar_mode;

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

/// Composite `layer` over `base` using straight-alpha Porter-Duff source-over
/// in sRGB (`layer.a + base.a × (1 − layer.a)`, via
/// [`Color::composite_over`]).
///
/// The theme-drawn widgets fade a disabled control over its ground, and the
/// tab bar lays a tab's hover over the bar, by this composite, so a state an
/// application draws itself matches theirs through it. An opaque `layer`
/// (or any layer over a transparent `base`) returns `layer` unchanged, and a
/// transparent `layer` returns `base`. Where `base` or `layer` is opaque this matches `Hsla::blend`;
/// where both are translucent, `Hsla::blend` keeps `base`'s alpha while this
/// combines both alphas.
#[must_use]
pub fn layer_over(base: Hsla, layer: Hsla) -> Hsla {
    colors::over(base, layer)
}

/// A colour of the theme as the `Hsla` gpui paints: the conversion the
/// connector maps every colour of a [`ResolvedTheme`](native_theme::ResolvedTheme) with, so a colour an
/// application converts for a widget of its own is the one the connector would
/// give. Each channel, alpha included, is the colour's, clamped to
/// `0.0..=1.0`, through `gpui::Rgba`; nothing is premultiplied or rounded.
///
/// # Examples
///
/// ```
/// use native_theme_gpui::{Color, to_hsla};
///
/// // An opaque colour stays opaque, a translucent one keeps its alpha.
/// assert_eq!(to_hsla(Color::from_srgb8(0x3d, 0xae, 0xe9, 0xff)).a, 1.0);
/// assert_eq!(to_hsla(Color::from_srgb8(0, 0, 0, 0x80)).a, 128.0 / 255.0);
/// ```
#[must_use]
pub fn to_hsla(color: Color) -> Hsla {
    hsla(color)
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

/// The family gpui is asked to draw a theme's `family` in.
///
/// On macOS, "SF Pro" and "SF Mono" (caselessly) become gpui's names of the
/// system fonts, `.SystemUIFont` and `.AppleSystemUIFontMonospaced`. With
/// feature `system-fonts`, a family the system lacks becomes the family the
/// platform substitutes for it (`native_theme::fonts::substitute_family_cached`:
/// fontconfig's match on Linux and the other fontconfig platforms), not gpui's
/// own fallback list. Every other family is passed as stated.
///
/// The platform is asked once per family and the answer kept for the
/// process, so a caller may ask every frame. The first ask for a family runs
/// on the calling thread: one `fc-match` process, with a 2 s timeout.
///
/// On Windows, "Segoe UI Variable" (caselessly) becomes the name DirectWrite
/// has its text design under, "Segoe UI Variable Text", where no family is
/// substituted for it.
#[must_use]
pub fn font_family(family: &std::sync::Arc<str>) -> SharedString {
    let alias = ui_font_family(family, cfg!(target_os = "macos"));
    if alias.as_ref() != family.as_ref() {
        return alias;
    }
    let drawn = segoe_ui_variable(family, cfg!(target_os = "windows"));
    let asked = match drawn {
        Some(_) => SEGOE_UI_VARIABLE,
        None => family.as_ref(),
    };
    match substituted_family(asked) {
        Some(substitute) => SharedString::from(substitute),
        None => drawn.map_or(alias, SharedString::from),
    }
}

/// Windows 11's variable interface font, by the family its `name` table
/// states, which WinUI and a font database such as fontdb know it by.
const SEGOE_UI_VARIABLE: &str = "Segoe UI Variable";

/// On Windows (`windows`), DirectWrite's name of the design `family` means
/// where it means one of "Segoe UI Variable", caselessly: that name itself
/// is the text design, and each design's own name is that design's.
///
/// gpui names a family to DirectWrite, which splits this one by its optical
/// sizes into three families and has none under the whole name: asked for
/// that, gpui draws the static Segoe UI (windows.md W-94). The platform is
/// a parameter so the unit test runs on every platform.
fn segoe_ui_variable(family: &str, windows: bool) -> Option<&'static str> {
    const TEXT: &str = "Segoe UI Variable Text";
    [
        (SEGOE_UI_VARIABLE, TEXT),
        (TEXT, TEXT),
        ("Segoe UI Variable Small", "Segoe UI Variable Small"),
        ("Segoe UI Variable Display", "Segoe UI Variable Display"),
    ]
    .into_iter()
    .find(|(name, _)| windows && name.eq_ignore_ascii_case(family))
    .map(|(_, design)| design)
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

/// The native theme installed by [`apply`]; one per `App`, read with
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
    /// How many times a theme was installed: a theme-drawn part takes a new
    /// theme's colours at once, not over its `transition`
    /// ([`NativeTheme::shown`]).
    installs: u64,
}

impl Global for NativeTheme {}

/// A resolved variant and the display name of the theme that stored it: a
/// 0.8.0 resolved theme with what the connector installs from it, which
/// [`apply`] stores.
#[derive(Debug)]
struct StoredVariant {
    name: SharedString,
    installed: Box<Installed>,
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

    fn source(&self, is_dark: bool) -> Option<&Installed> {
        self.stored(is_dark).map(|stored| &*stored.installed)
    }

    /// Which theme is shown: the install and the colour mode. A part frame
    /// that finds another than it last drew snaps to the new theme's look,
    /// as Breeze repaints a colour scheme change at once and animates only a
    /// widget's own change of state (hover, focus, check).
    #[cfg(feature = "widgets")]
    pub(crate) fn shown(&self, cx: &App) -> (u64, bool) {
        (self.installs, self.is_dark(cx))
    }

    /// The [`ResolvedTheme`](native_theme::ResolvedTheme) stored by [`apply`]
    /// for the styled theme's current colour mode, if any.
    #[must_use]
    pub fn resolved(&self, cx: &App) -> Option<&native_theme::ResolvedTheme> {
        self.source(self.is_dark(cx))
            .map(|installed| &installed.resolved)
    }

    /// The accessibility preferences last installed by [`apply`] or
    /// [`apply_accessibility`].
    #[must_use]
    pub fn accessibility(&self) -> &AccessibilityPreferences {
        &self.accessibility
    }
}

/// `cx.native_theme()`, mirroring gpui-component's `cx.theme()`.
pub trait ActiveNativeTheme {
    /// The installed [`NativeTheme`], or `None` before [`apply`] ran.
    fn native_theme(&self) -> Option<&NativeTheme>;
}

impl ActiveNativeTheme for App {
    fn native_theme(&self) -> Option<&NativeTheme> {
        self.try_global::<NativeTheme>()
    }
}

/// Apply a runtime change of accessibility preferences (a portal signal or
/// settings toggle): stores `prefs` in [`NativeTheme`], when installed, and
/// forwards `reduce_motion` to GPUI.
///
/// This does not rebuild the installed theme: because text scaling and
/// reduced transparency are baked into [`ResolvedTheme`](native_theme::ResolvedTheme)
/// at resolve time, follow changes to those by resolving the theme again with
/// the new [`ThemeContext`](native_theme::ThemeContext) and calling [`apply`].
/// Leaves `cursor_blink` unchanged.
pub fn apply_accessibility(prefs: &AccessibilityPreferences, cx: &mut App) {
    if cx.has_global::<NativeTheme>() {
        cx.global_mut::<NativeTheme>().accessibility = prefs.clone();
    }
    forward_reduce_motion(prefs.reduce_motion, cx);
}

/// The application's own choice of motion ([`set_motion_preference`]).
#[derive(Default)]
struct MotionChoice(ReduceMotionPreference);

impl Global for MotionChoice {}

/// Sets the application's own choice of motion, as a setting of its own, over
/// the system's and the theme's: gpui-base's `set_reduce_motion_preference`,
/// whose choice [`apply`] and [`apply_accessibility`] then keep.
///
/// `Allow` keeps motion on though the system or the theme's context asks for
/// less, `Reduce` keeps it reduced, and `System`, the default, hands the
/// decision back: what the installed theme's preferences ask for, else the
/// system. A theme resolved for less motion states durations of 0 all the
/// same, so for `Allow` resolve it with `MotionPreference::Full`.
///
/// Call this in place of gpui-base's function: a choice made there is not
/// seen here, and the next `apply` of a theme that asks for less motion
/// switches it on over an `Allow`.
pub fn set_motion_preference(choice: ReduceMotionPreference, cx: &mut App) {
    cx.default_global::<MotionChoice>().0 = choice;
    // The flag is gpui-base's from here on. `System` keeps the flag as it is
    // until a reading arrives, so the connector's own request is taken back
    // first.
    if std::mem::take(&mut cx.default_global::<ReduceMotionRequest>().0) {
        cx.set_reduce_motion(false);
    }
    gpui_base::set_reduce_motion_preference(choice, cx);
    let reduce = cx
        .try_global::<NativeTheme>()
        .is_some_and(|nt| nt.accessibility.reduce_motion);
    if reduce {
        forward_reduce_motion(reduce, cx);
    }
}

/// Whether the connector switched `App::reduce_motion` on and has not yet
/// switched it back (GPUI Kit 0.6.4 spec §5).
#[derive(Default)]
struct ReduceMotionRequest(bool);

impl Global for ReduceMotionRequest {}

/// `true` is a request: switch the flag on, remembering that the connector did
/// so if it was off. `false` is the absence of a request: undo the connector's
/// own switch, if any, and ask gpui-base (which reads the OS preference itself)
/// to re-read the system. gpui-base writes only a flag it still
/// owns, so a flag the application set is never cleared here. An explicit
/// choice the application made through [`set_motion_preference`] wins over
/// both; one made through gpui-base's `set_reduce_motion_preference` is
/// protected from gpui-base's readings only, as gpui-base tells nobody of it:
/// a request still switches the flag on over an `Allow` made there.
fn forward_reduce_motion(reduce: bool, cx: &mut App) {
    if cx.default_global::<MotionChoice>().0 != ReduceMotionPreference::System {
        return;
    }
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

/// Whether a movement the theme itself states runs: always where gpui is not
/// asked for less motion, and where it is, only under a theme resolved for
/// that (`MotionPreference::Reduced`), which then states what the platform
/// keeps, and only while the application has not chosen `Reduce` itself
/// ([`set_motion_preference`]). A flag the application switched on beside it
/// (`App::set_reduce_motion`) cannot be told from the system's.
#[cfg(feature = "widgets")]
pub(crate) fn stated_motion_runs(cx: &App) -> bool {
    if !cx.reduce_motion() {
        return true;
    }
    let chosen = cx
        .try_global::<MotionChoice>()
        .is_some_and(|choice| choice.0 == ReduceMotionPreference::Reduce);
    !chosen
        && cx
            .native_theme()
            .and_then(|theme| theme.resolved(cx))
            .is_some_and(|r| r.context.motion == native_theme::MotionPreference::Reduced)
}

/// A setting of the application's that the connector writes where the theme
/// states it: what the connector wrote last and the application's own value,
/// which a theme that states none brings back (GPUI Kit 0.7.3 spec §7.4).
#[derive(Default)]
struct Written<T> {
    /// What the connector last installed; `None` before its first write.
    last: Option<T>,
    /// The value installed before the connector's first write, or set by the
    /// application since.
    own: T,
}

impl<T: Copy + PartialEq> Written<T> {
    /// The value to install over `current`: `theme`'s, or the application's
    /// where the theme states none. A current value that is not the one the
    /// connector last wrote was set by the application (or is the toolkit's
    /// default, before the first write), so it becomes the application's.
    /// The result is recorded as the connector's last write. Decided by
    /// value, as gpui-base decides reduced motion: an application value equal
    /// to the one the connector last wrote is taken for the connector's.
    fn next(&mut self, current: T, theme: Option<T>) -> T {
        if self.last != Some(current) {
            self.own = current;
        }
        let value = theme.unwrap_or(self.own);
        self.last = Some(value);
        value
    }
}

/// The three values of gpui-base's `TooltipDefaults`, its delay, its grace
/// period and whether a tooltip glides, as the connector wrote them.
#[derive(Default)]
struct TooltipWrite {
    show: Written<Duration>,
    linger: Written<Duration>,
    glides: Written<bool>,
}

impl Global for TooltipWrite {}

/// Installs the tooltip timing of `theme` as gpui-base's `TooltipDefaults`,
/// each value the application's where the theme states none.
fn install_tooltip_timing(theme: TooltipTiming, cx: &mut App) {
    let current = gpui_base::TooltipDefaults::global(cx);
    let state = cx.default_global::<TooltipWrite>();
    let next = current
        .with_show_delay(state.show.next(current.show_delay(), theme.show))
        .with_grace_period(state.linger.next(current.grace_period(), theme.linger))
        .with_move_transition(state.glides.next(current.move_transition(), theme.glides));
    if next != current {
        next.install(cx);
    }
}

/// The two durations of gpui-component's `Theme::motion` the connector
/// writes, `duration_fast` and `duration_normal`.
#[derive(Default)]
struct MotionWrite {
    fast: Written<Duration>,
    normal: Written<Duration>,
}

impl Global for MotionWrite {}

/// Installs `theme`'s two durations on the styled theme, each the
/// application's where the theme states none, and returns whether either
/// changed: the caller then projects the styled theme onto gpui-base
/// (`sync_base`). `duration_slow`, the curves, the springs and the distances
/// stay as they are: no theme states the first, and gpui-component draws
/// each of the others with every duration and for many parts.
fn install_motion_durations([fast, normal]: [Option<Duration>; 2], cx: &mut App) -> bool {
    let motion = &GpuiTheme::global(cx).motion;
    let current = (motion.duration_fast, motion.duration_normal);
    let state = cx.default_global::<MotionWrite>();
    let next = (
        state.fast.next(current.0, fast),
        state.normal.next(current.1, normal),
    );
    if next == current {
        return false;
    }
    let motion = &mut GpuiTheme::global_mut(cx).motion;
    (motion.duration_fast, motion.duration_normal) = next;
    true
}

/// The styled theme's caret blink as the connector wrote it (rationale B5).
#[derive(Default)]
struct CursorBlinkWrite(Written<CursorBlink>);

impl Global for CursorBlinkWrite {}

/// The `cursor_blink` to install: `theme`'s blink, or the application's where
/// the theme states none ([`Written`]).
fn cursor_blink_to_install(theme: Option<CursorBlink>, cx: &mut App) -> CursorBlink {
    let current = GpuiTheme::global(cx).cursor_blink;
    let state = cx.default_global::<CursorBlinkWrite>();
    state.0.next(current, theme)
}

/// The `App`'s text rendering mode as the connector wrote it (G16).
#[derive(Default)]
struct TextRenderingWrite(Written<TextRenderingMode>);

impl Global for TextRenderingWrite {}

/// Installs `theme`'s text rendering mode on the `App`, or the application's
/// where the theme states none ([`Written`]).
fn install_text_rendering(theme: Option<TextRenderingMode>, cx: &mut App) {
    let current = cx.text_rendering_mode();
    let mode = cx
        .default_global::<TextRenderingWrite>()
        .0
        .next(current, theme);
    if mode != current {
        cx.set_text_rendering_mode(mode);
    }
}

/// What the stored variant of the styled theme's current mode states of the
/// tooltips' timing and of the two durations, or nothing where none is
/// stored.
fn variant_timings(cx: &App) -> (TooltipTiming, [Option<Duration>; 2]) {
    cx.try_global::<NativeTheme>()
        .and_then(|nt| nt.source(nt.is_dark(cx)))
        .map(|installed| (installed.tooltip, installed.durations))
        .unwrap_or_default()
}

/// [`install_tooltip_timing`] and [`install_motion_durations`], whose answer
/// it returns, for [`variant_timings`].
fn install_variant_timings(cx: &mut App) -> bool {
    let (tooltip, durations) = variant_timings(cx);
    install_tooltip_timing(tooltip, cx);
    install_motion_durations(durations, cx)
}

pub(crate) fn apply_inner(
    mut theme: GpuiTheme,
    light: Option<Box<Installed>>,
    dark: Option<Box<Installed>>,
    prefs: &AccessibilityPreferences,
    cx: &mut App,
) {
    let is_dark = theme.is_dark();
    // The display name of the config `to_theme` built for this mode; the other
    // variant's config takes the same name.
    let name: SharedString = theme.theme_name().clone();
    // The blink of the variant handed for the styled theme's mode, which
    // `apply` hands.
    let variant_blink = if is_dark { &dark } else { &light }
        .as_ref()
        .map(|installed| installed.caret_blink);
    // Its text rendering, likewise; none handed leaves the mode alone.
    let variant_rendering = if is_dark { &dark } else { &light }
        .as_ref()
        .map(|installed| installed.text_rendering);
    {
        let nt = cx.default_global::<NativeTheme>();
        // The stored pair is the two modes of one theme: another theme's
        // variant would be installed under this theme's name.
        nt.light.take_if(|stored| stored.name != name);
        nt.dark.take_if(|stored| stored.name != name);
        if let Some(light) = light {
            nt.light = Some(StoredVariant {
                name: name.clone(),
                installed: light,
            });
        }
        if let Some(dark) = dark {
            nt.dark = Some(StoredVariant {
                name: name.clone(),
                installed: dark,
            });
        }
        nt.accessibility = prefs.clone();
        nt.last_is_dark = is_dark;
        nt.installs = nt.installs.wrapping_add(1);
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
    // src/theme/schema.rs:1087-1136) leaves them, and so does `apply`, but
    // for the two durations of `motion` written below; the blink is the
    // theme's, or the application's where the theme states none.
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
            let mut config = (*other.config).clone();
            config.name = name.clone();
            config.mode = mode;
            Rc::new(config)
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

    install_variant_timings(cx);
    GpuiTheme::sync_base(cx);
    // `false`: this write's notification may be delivered before the observer
    // is active (§3.3), so it must not be marked as the observer's own.
    write_base_overrides(cx, false);
    forward_reduce_motion(prefs.reduce_motion, cx);
    if let Some(rendering) = variant_rendering {
        install_text_rendering(rendering, cx);
    }
    install_observer_once(cx);
    gpui_base::Root::register_plugin::<FocusBand>(cx, FocusBand::new);
    #[cfg(feature = "widgets")]
    {
        gpui_base::Root::register_plugin::<widgets::OverlayHost>(cx, widgets::OverlayHost::new);
        gpui_base::Root::register_plugin::<widgets::Tips>(cx, widgets::Tips::new);
        widgets::hear_presses(cx);
    }
    // D37: paint now. A change from a timer, portal signal or menu action must
    // not wait for the next input event. The theme is written through
    // `Theme::global_mut` and `sync_base`, which refresh nothing -- upstream
    // leaves the refresh to such a caller (gpui-component
    // src/theme/mod.rs:530-531), where its own `Theme::change` refreshes every
    // window (`:398`) -- and `refresh_windows` schedules every window (gpui
    // src/app.rs:1533).
    cx.refresh_windows();
}

/// The values to write onto gpui-base for `is_dark` (v0.5.8 spec §3.3 step 2):
/// the stored variant when there is one; otherwise geometry from the other
/// variant and colours from the styled theme, which is exactly upstream's own
/// projection (`scrollbar`, `scrollbar_thumb`, `scrollbar_thumb_hover` with
/// active = hover; `border` / `drag_border` for the handles).
fn base_overrides_for(
    nt: &NativeTheme,
    is_dark: bool,
    styled: Option<&GpuiTheme>,
) -> Option<(
    toolkit::base_layer::ScrollbarGeometry,
    gpui_base::ResizableTheme,
)> {
    if let Some(installed) = nt.source(is_dark) {
        return Some((installed.scrollbar.clone(), installed.resizable));
    }
    let other = nt.source(!is_dark)?;
    let (mut geometry, mut resizable) = (other.scrollbar.clone(), other.resizable);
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
    toolkit::base_layer::apply_overrides(&geometry, resizable, cx);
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
/// them to `ThemeColor::dark()` / `light()` (`:708-716`, `:1103-1107`) and
/// ends in `sync_base` (`theme/mod.rs:397`), whose `cx.set_global` of
/// `gpui_base::Theme` (`:535-540`) is the one write of it; its notification
/// reaches the base-theme observer. Writes only when a field differs; the
/// styled theme has no upstream observer, so the write triggers no rebuild.
/// After `apply` the connector is the sole writer of these 12 fields: it
/// writes them back on every notification of gpui-base's theme, so a value an
/// application sets on them does not stay (its own `Theme::update` causes such a
/// notification).
///
/// The two colours gpui-component caps (`list_active`, `table_active`) are
/// restored beside this repair by [`restore_capped_colors`], which, unlike it,
/// writes through `Theme::update`, which keeps the tokens in step and ends in
/// `sync_base`. Since gpui-component 0.13.0 a `selection` the config states is
/// kept as given (`src/theme/schema.rs:1069-1079`), so it is not restored.
fn repair_base_palette(cx: &mut App) {
    let Some(nt) = cx.try_global::<NativeTheme>() else {
        return;
    };
    let is_dark = nt.is_dark(cx);
    let Some(installed) = nt.source(is_dark) else {
        return;
    };
    let native = installed.palette;
    // Probe a copy first so an unchanged palette causes no notification.
    let differs = cx.try_global::<GpuiTheme>().is_some_and(|styled| {
        let mut probe = styled.clone();
        colors::copy_base_palette(&native, &mut probe)
    });
    if differs {
        colors::copy_base_palette(&native, GpuiTheme::global_mut(cx));
    }
}

/// Restore `list_active` and `table_active` of the styled theme, with their
/// tokens, from the stored variant for the current mode, where each holds what
/// gpui-component's alpha cap made of it; `true` when any was restored.
///
/// gpui-component caps their alpha at 0.2 whenever it applies a `ThemeConfig`,
/// a colour the config states included (gpui-component 0.13.0
/// `src/theme/schema.rs:1057-1067`), so after every `Theme::change`,
/// `sync_system_appearance` or registry reload they differ from what [`apply`]
/// installed. Since 0.13.0 it keeps a `selection` the config states as given
/// (`:1069-1079`), so `selection` is not restored. A field is restored only when
/// it holds exactly that cap of the native colour (`colors::restore_capped`);
/// any other value is the application's and stays. A value the application
/// sets to exactly the capped native colour cannot be told from the cap and is
/// replaced too.
///
/// The write goes through `Theme::update`, which keeps the tokens in step and
/// ends in `sync_base` (gpui-component 0.13.0 `src/theme/mod.rs:308-367`).
/// `sync_base` resets the base overrides, so a caller writes them after a
/// restore. A copy is probed first, as in [`repair_base_palette`], because
/// `Theme::update` notifies the base theme's observers even when nothing
/// changed.
fn restore_capped_colors(cx: &mut App) -> bool {
    let Some(nt) = cx.try_global::<NativeTheme>() else {
        return false;
    };
    let is_dark = nt.is_dark(cx);
    let Some(installed) = nt.source(is_dark) else {
        return false;
    };
    let native = installed.capped;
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
/// palette ([`repair_base_palette`]), installs the current mode's tooltip timing
/// and durations, and restores the two colours gpui-component caps
/// ([`restore_capped_colors`]); a changed duration and a restore end in
/// `sync_base`, which resets the base overrides, so each is
/// followed by a marked write of them and the delivery ends there. Otherwise the
/// delivery that carries the observer's own write is absorbed by `reapplying`,
/// and any other one is answered with a marked write. Terminates because
/// `global_mut` and `set_global` queue one deduplicated notification
/// (gpui-pre 0.3.12 `src/app.rs:2117-2131`, `:2555-2581`), delivered after the
/// pending mark is removed (`:2292-2297`): the observer's writes yield exactly one
/// further delivery, which finds nothing to restore and is absorbed.
///
/// The subscription activates through a deferred effect (gpui `src/app.rs:2865-2878`)
/// at the end of the flush that follows this call, so a base-theme write made by
/// other code in the same update as the first `apply` (a
/// `Theme::sync_system_appearance` right after it) would stand until the next
/// rebuild. One deferred re-write, queued after the activation, closes that gap
/// (D38): its write is the first notification the active observer receives, and
/// that delivery repairs the palette and restores the two as any other does.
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
        // the new mode's variant may state other timings. It writes only a
        // changed one; gpui-component's plot motion on gpui-base is made of
        // the durations, so they are projected again.
        let retimed = install_variant_timings(cx);
        if retimed {
            GpuiTheme::sync_base(cx);
        }
        // Before the branch below: a rebuild merged into the notification of
        // this observer's own write caps the two too, and the flag alone
        // would swallow it (v0.5.8 spec §3.3, limit). The restore ended in
        // `sync_base`, which reset the base overrides; this write's
        // notification, merged with the sync's, is the one further delivery,
        // and `reapplying` absorbs it.
        if restore_capped_colors(cx) || retimed {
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
            // would swallow it (v0.5.8 spec §3.3, limit). The handle colours are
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
/// in every window under gpui-base's `Root`: a plugin of `Root`, which [`apply`] registers.
/// It also sets the body's weight and slant on the root surface ([`root_text`]), so a
/// text in the window that sets none takes them.
///
/// Where the theme says the platform shows its ring for keyboard focus only
/// (`focus_ring.trigger`), `apply` leaves the band off: while it is on,
/// gpui-component draws it on any focus round a text field, a `Select` and a
/// `Combobox`, a click's included, and since 0.13.0 round a `Button`, `Checkbox`,
/// `Radio`, `Switch` and `Toggle` only while the last input was the keyboard, as since
/// 1.0.0 inside an `Accordion` header and round a `Stepper` step, so
/// this is what keeps the first three without a band after a click. Before a
/// window's `Root` builds its content, this sets `Theme::focus_ring` for that window:
/// on while its focus is one that followed a key press
/// (`Window::last_input_was_keyboard` when the focus arrived, kept until it moves or the
/// window is made active again: `FocusBand::new`), off otherwise. On GPUI Fast 0.1.23 a Ctrl or Cmd shortcut is no such key press: it leaves
/// the window's input mode as it was, unless the key types a character (gpui-fast 0.1.23
/// `src/fast/input_modality.rs:20-22`, `counts_as_keyboard`), so focus moved by one shows
/// the band only where the input before it was the keyboard. On any other theme it writes
/// nothing.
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

impl FocusBand {
    /// A window's plugin. Under a theme that shows its ring for keyboard focus only, a
    /// window made active again gives its focus back as no key's, and the band is off until
    /// a key moves the focus (kde-more.md K949, K1009, K1010).
    fn new(window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> Self {
        cx.observe_window_activation(window, |band, window, cx| {
            let keyboard_only = cx
                .native_theme()
                .and_then(|nt| nt.source(nt.is_dark(cx)))
                .is_some_and(|installed| installed.keyboard_focus_band);
            if window.is_window_active() && keyboard_only {
                band.by_key = false;
                cx.notify();
            }
        })
        .detach();
        Self::default()
    }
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
            .is_some_and(|installed| installed.keyboard_focus_band);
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

    // gpui-base `src/root.rs`, `RootPlugin::style`: the root surface takes
    // the plugins' styles first and the `Root`'s own refinement after them.
    fn style(
        &self,
        surface: &mut gpui::Stateful<gpui::Div>,
        _window: &mut gpui::Window,
        cx: &mut App,
    ) {
        use gpui::{Refineable as _, Styled as _};
        let text = cx
            .native_theme()
            .and_then(|nt| nt.source(nt.is_dark(cx)))
            .and_then(|installed| installed.root_text.clone());
        if let Some(text) = text {
            surface.style().refine(&text);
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
    fn every_theme_field_is_named() -> Mapped<()> {
        use native_theme::{Preset, Theme, ThemeContext};
        let theme = to_theme(&Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark()))?;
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
            // placement, list highlight default or sheet margin
            // (`ResolvedTheme` has no such field), so `to_theme` leaves
            // upstream's default and `apply` keeps the installed theme's.
            "notification",
            "list",
            "sheet",
            // The application's too, but for two durations, which `apply`
            // writes from `motion_tokens` (`install_motion_durations`).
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

    /// On Windows, WinUI's name of its font becomes DirectWrite's name of the
    /// text design, and a design's own name stays; elsewhere, and for every
    /// other family, nothing is renamed. Without it gpui draws the static
    /// Segoe UI on Windows 11 (windows.md W-94). The platform is a parameter,
    /// so this runs everywhere.
    #[test]
    fn the_windows_variable_font_is_directwrites_name_only_on_windows() {
        for (stated, drawn) in [
            ("Segoe UI Variable", "Segoe UI Variable Text"),
            ("segoe ui variable", "Segoe UI Variable Text"),
            ("Segoe UI Variable Text", "Segoe UI Variable Text"),
            ("Segoe UI Variable Small", "Segoe UI Variable Small"),
            ("Segoe UI Variable Display", "Segoe UI Variable Display"),
        ] {
            assert_eq!(segoe_ui_variable(stated, true), Some(drawn), "{stated}");
            assert_eq!(segoe_ui_variable(stated, false), None, "{stated}");
        }
        for stated in ["Segoe UI", "Segoe UI Variable Static", "Noto Sans"] {
            assert_eq!(segoe_ui_variable(stated, true), None, "{stated}");
        }
    }

    /// Where the system has "Segoe UI Variable" or names no other family for
    /// it, `font_family` gives the design's name on Windows and the stated
    /// one elsewhere; where the platform substitutes a family, as on Windows
    /// 10, that one.
    #[test]
    fn segoe_ui_variable_is_renamed_after_the_platform_is_asked() {
        let family = std::sync::Arc::<str>::from("Segoe UI Variable");
        let drawn = font_family(&family);
        match substituted_family(&family) {
            Some(substitute) => assert_eq!(drawn.as_ref(), substitute),
            None if cfg!(target_os = "windows") => {
                assert_eq!(drawn.as_ref(), "Segoe UI Variable Text");
            }
            None => assert_eq!(drawn.as_ref(), "Segoe UI Variable"),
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

    /// The crate root re-exports native-theme, so an application names its
    /// API through `native_theme_gpui::native_theme` with no dependency of
    /// its own, and it is the copy the connector's own types come from.
    #[test]
    fn native_theme_is_reached_through_the_connector() -> Mapped<()> {
        use crate::native_theme::{Preset, Theme, ThemeContext};
        let _: fn() = crate::native_theme::detect::invalidate_caches;
        let resolved: crate::native_theme::ResolvedTheme =
            Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        to_theme(&resolved)?;
        Ok(())
    }
}
