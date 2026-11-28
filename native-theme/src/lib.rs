//! # native-theme
//!
//! Cross-platform native theme detection and loading for Rust GUI applications.
//!
//! Any Rust GUI app can look native on any platform by loading a single theme
//! file or reading live OS settings, without coupling to any specific toolkit.
//!
//! A [`Theme`] is sparse and TOML-shaped: every field is an `Option`, and it
//! holds a light and a dark variant. Resolving one variant fills every field
//! the model requires and checks its ranges, giving a [`ResolvedTheme`] that
//! UI code reads without unwrapping. Most applications use a toolkit
//! connector, which does this and converts the result:
//! `native-theme-iced`, `native-theme-gpui` or `native-theme-egui`.
//!
//! # Quick start
//!
//! Read the OS theme and pick its active variant (the OS readers need the
//! `native` feature, or `kde`, `portal`, `macos`, `windows`):
//!
//! ```no_run
//! use native_theme::SystemTheme;
//!
//! let sys = SystemTheme::from_system()?;
//! let active = sys.pick(sys.mode); // &ResolvedTheme
//! let _accent = active.defaults.accent_color;
//! # Ok::<(), native_theme::Error>(())
//! ```
//!
//! Load a bundled preset and resolve one mode (no features needed):
//!
//! ```
//! use native_theme::{ColorMode, Theme};
//!
//! let resolved = Theme::preset("nord")?.resolve(ColorMode::Dark)?;
//! assert_eq!(resolved.mode, ColorMode::Dark);
//! let _background = resolved.variant.defaults.background_color;
//! # Ok::<(), native_theme::Error>(())
//! ```
//!
//! Apply an overlay to the OS theme; the overlay states only what it changes:
//!
//! ```no_run
//! use native_theme::{SystemTheme, Theme};
//!
//! let sys = SystemTheme::from_system()?;
//! let overlay = Theme::from_toml(r##"
//!     [light.defaults]
//!     accent_color = "#ff6600"
//!
//!     [dark.defaults]
//!     accent_color = "#ff6600"
//! "##)?;
//! let customised = sys.with_overlay(&overlay)?;
//! # Ok::<(), native_theme::Error>(())
//! ```
//!
//! Hand the result to a connector: `native-theme-iced`, `native-theme-gpui`
//! and `native-theme-egui` each have `from_system` and `from_preset`, which do
//! the steps above, and `to_theme`, which converts a [`ResolvedTheme`] you
//! resolved yourself into the toolkit's theme.
//!
//! Watch for OS theme changes (the `watch` feature). The callback runs on a
//! background thread and carries no theme: read the OS theme again. Before
//! each call the watcher clears the detection caches, which hold the dark
//! mode, reduced motion, accessibility preferences, icon theme and, on
//! Linux, desktop detected before (the OS read takes its icon theme and
//! desktop from them). Keep the subscription alive; dropping it stops
//! watching:
//!
//! ```no_run
//! # #[cfg(feature = "watch")]
//! # {
//! let _subscription = native_theme::watch::on_theme_change(|_event| {
//!     // Tell the UI thread to call `SystemTheme::from_system()` again.
//! })?;
//! # }
//! # Ok::<(), native_theme::Error>(())
//! ```
//!
//! # Presets
//!
//! 17 presets are bundled, each a TOML file with a light and a dark variant,
//! loaded by key with [`Theme::preset`] and listed by
//! [`Theme::list_presets`] (or [`Theme::list_presets_for_platform`], the ones
//! offered on the running platform):
//!
//! - Platform: `kde-breeze`, `adwaita`, `windows-11`, `macos-monterey`
//!   (macOS 12 Monterey to 15 Sequoia), `macos-tahoe` (macOS 26 Tahoe),
//!   `material-3` and `ios-13` (the flat look of iOS 13 to 18).
//! - Community: `catppuccin-latte`, `catppuccin-frappe`,
//!   `catppuccin-macchiato`, `catppuccin-mocha`, `nord`, `dracula`,
//!   `gruvbox`, `solarized`, `tokyo-night` and `one-dark`.
//!
//! `material-3` and `ios-13` have no OS reader; an application chooses them
//! as a look. `ios-13`'s SF Symbols icons load only on macOS (with
//! `system-icons`); elsewhere its icons are `None`, never another set's.
//!
//! # Platform readers
//!
//! [`SystemTheme::from_system`] reads the OS theme with the running
//! platform's reader and merges what it reads over that platform's preset; a
//! field the reader does not supply keeps the preset's value. Both variants
//! are resolved, so [`SystemTheme::pick`] serves either mode.
//!
//! | Platform | Feature | Reads | Preset |
//! |---|---|---|---|
//! | KDE Plasma | `kde` | `kdeglobals`; with `portal`, the portal's accent colour | `kde-breeze` |
//! | GNOME, Budgie | `portal` | the XDG Desktop Portal settings and gsettings | `adwaita` |
//! | macOS 11 and later | `macos` | `NSColor` under both appearances, `NSFont`, the scroller style and the accessibility options | `macos-monterey` before 26 (it covers 12 to 15), `macos-tahoe` from 26 |
//! | Windows | `windows` | `UISettings`, the system metrics, the fonts and the caret's blink time | `windows-11` |
//!
//! The KDE, GNOME and Windows readers read the active variant only, and the
//! other variant is the preset's; the macOS reader reads both. On another
//! Linux desktop, or without the desktop's reader feature, `from_system`
//! returns the desktop's preset (`kde-breeze` on KDE, `adwaita` elsewhere)
//! with no live reading, in the mode [`detect::detect_is_dark`] reads. On macOS and Windows without the reader feature it returns
//! [`Error::FeatureDisabled`], and on other platforms
//! [`Error::PlatformUnsupported`].
//!
//! On macOS and Windows the preset is the one of the running OS version's
//! visual generation. [`SystemTheme::version_match`] tells how the running
//! version relates to it ([`VersionMatch`]): macOS 27, which has no preset of
//! its own yet, gets `macos-tahoe` as [`VersionMatch::PresetOlder`], and
//! Windows 10 gets `windows-11` as [`VersionMatch::PresetNewer`].
//! [`SystemTheme::from_system_with_preset`] merges over another generation of
//! the running platform instead.
//! [`pipeline::diagnose_platform_support`] reports what detection can see.
//!
//! # Feature flags
//!
//! No feature is needed to load, merge and resolve presets and TOML files.
//! Each OS-specific dependency is compiled only on its own target, so
//! `native` on macOS pulls in only the macOS dependencies.
//!
//! | Feature | Enables |
//! |---|---|
//! | `kde`, `portal`, `macos`, `windows` | The platform readers above |
//! | `linux-kde`, `linux-portal` | Aliases of `kde` and `portal` |
//! | `linux` | `linux-kde` and `linux-portal` |
//! | `native` | `linux`, `macos` and `windows`: every reader |
//! | `watch` | `watch::on_theme_change`, for the platforms whose reader feature is on |
//! | `material-icons`, `lucide-icons` | The bundled Material Symbols and Lucide icon sets |
//! | `system-icons` | The platform icon sets: freedesktop icon themes (Linux), SF Symbols (macOS), Segoe Fluent Icons and stock icons (Windows); also enables `material-icons` |
//! | `svg-rasterize` | `rasterize::rasterize_svg`, SVG icons to RGBA through resvg |
//! | `system-fonts` | `fonts::system_face`, the platform's own typeface for a family; on macOS the system UI font's file through Core Text |
//!
//! The minimum supported Rust version is 1.88.0.
//!
//! # Modules
//!
//! - The crate root: [`Theme`], [`ColorMode`], [`SystemTheme`],
//!   [`ResolvedTheme`], [`Resolved`], [`ResolutionContext`],
//!   [`AccessibilityPreferences`], [`Rgba`], [`Error`] and [`Result`], and
//!   from [`pipeline`] [`VersionMatch`], [`PlatformPreset`] and
//!   [`DiagnosticEntry`].
//! - [`prelude`]: the ten most-used items, for a glob import.
//! - [`theme`]: the data model, the sparse types and their resolved
//!   counterparts, widget by widget.
//! - [`presets`]: [`PresetInfo`](presets::PresetInfo), the description of a
//!   bundled preset that [`Theme::list_presets`] returns; [`Theme::preset`]
//!   loads one.
//! - [`resolve`]: the resolution-time inputs.
//! - [`detect`]: OS detection: dark mode, reduced motion, accessibility
//!   preferences, icon theme and set, desktop environment.
//! - [`icons`]: the per-set icon loaders, the icon data types and the
//!   icon-set choice.
//! - [`fonts`]: font face matching; the platform's own typeface with the
//!   `system-fonts` feature.
//! - [`pipeline`]: the running platform's preset and a diagnosis of its
//!   theme support.
//! - [`error`] and [`color`]: the error and colour types.
//! - `watch` (the `watch` feature): OS theme-change notifications.
//! - `rasterize` (the `svg-rasterize` feature): SVG icons to RGBA.

#![warn(missing_docs)]
#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

/// The README's code blocks, compiled as doctests so they cannot drift from the API; the
/// theme-change block needs feature `watch`.
#[cfg(all(doctest, feature = "watch"))]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

/// Generates `merge()` and `is_empty()` methods for theme structs.
///
/// Three field categories:
/// - `option { field1, field2, ... }` -- `Option<T>` leaf fields
/// - `nested { field1, field2, ... }` -- nested struct fields with their own `merge()`
/// - `optional_nested { field1, field2, ... }` -- `Option<T>` where T has its own `merge()`
///
/// For `option` fields, `Some` values in the overlay replace the
/// corresponding fields in self; `None` fields are left unchanged.
/// For `nested` fields, merge is called recursively.
/// For `optional_nested` fields: if both base and overlay are `Some`, the inner values
/// are merged recursively. If base is `None` and overlay is `Some`, overlay is cloned.
/// If overlay is `None`, the base field is preserved unchanged.
///
/// # Examples
///
/// ```ignore
/// impl_merge!(MyColors {
///     option { accent, background }
/// });
/// ```
macro_rules! impl_merge {
    (
        $struct_name:ident {
            $(option { $($opt_field:ident),* $(,)? })?
            $(nested { $($nest_field:ident),* $(,)? })?
            $(optional_nested { $($on_field:ident),* $(,)? })*
        }
    ) => {
        impl $struct_name {
            /// Merge an overlay into this value. `Some` fields in the overlay
            /// replace the corresponding fields in self; `None` fields are
            /// left unchanged. Nested structs are merged recursively.
            pub fn merge(&mut self, overlay: &Self) {
                $($(
                    if overlay.$opt_field.is_some() {
                        self.$opt_field = overlay.$opt_field.clone();
                    }
                )*)?
                $($(
                    self.$nest_field.merge(&overlay.$nest_field);
                )*)?
                $($(
                    match (&mut self.$on_field, &overlay.$on_field) {
                        (Some(base), Some(over)) => base.merge(over),
                        (None, Some(over)) => self.$on_field = Some(over.clone()),
                        _ => {}
                    }
                )*)*
            }

            /// Returns true if all fields are at their default (None/empty) state.
            pub fn is_empty(&self) -> bool {
                true
                $($(&& self.$opt_field.is_none())*)?
                $($(&& self.$nest_field.is_empty())*)?
                $($(&& self.$on_field.as_ref().map_or(true, |v| v.is_empty()))*)*
            }
        }
    };
}

/// Color types and sRGB utilities.
pub mod color;
pub mod detect;
/// Error types for theme operations.
pub mod error;
pub mod fonts;
/// GNOME portal theme reader.
///
/// Requires the `portal` feature, and Linux.
#[cfg(all(target_os = "linux", feature = "portal"))]
pub(crate) mod gnome;
/// Icon loading.
///
/// - The semantic roles, [`IconRole`], and the icon data, [`IconData`] and
///   [`AnimatedIcon`].
/// - A typed loader per icon set ([`IconSet`]): [`MaterialLoader`] and
///   [`LucideLoader`] for the bundled sets, [`FreedesktopLoader`] (Linux),
///   [`SfSymbolsLoader`] (macOS) and [`SegoeFluentLoader`] (Windows) for the
///   platform sets. Each needs its set's feature, `material-icons`,
///   `lucide-icons` or `system-icons`, and gives `None` without it.
/// - [`load_icon`] and [`load_icon_indicator`], which load from whichever set
///   they are given.
/// - The icon-set choice of a settings UI,
///   [`IconSetChoice`](icons::IconSetChoice).
pub mod icons;
#[cfg(all(target_os = "linux", feature = "kde"))]
pub mod kde;
/// Theme data model types, public through [`theme`].
mod model;
/// The 0.8.0 theme model, under construction beside this one.
///
/// Not a stable API: it changes with every step of the 0.8.0 work, and none
/// of it is re-exported from the crate root.
pub mod next;
pub mod presets;
/// Theme resolution engine (inheritance + validation).
///
/// Public surface: [`resolve::ResolutionContext`] — the resolution-time
/// inputs struct consumed by
/// [`ThemeMode::into_resolved`](crate::theme::ThemeMode::into_resolved).
/// Inheritance rules, validation machinery, and the range-check helpers
/// are all crate-internal (no stability guarantee).
pub mod resolve;
#[cfg(any(
    feature = "material-icons",
    feature = "lucide-icons",
    feature = "system-icons"
))]
mod spinners;
#[cfg(feature = "watch")]
pub mod watch;

/// Theme data model: types, defaults, fonts, borders, widgets.
///
/// Core types: [`Theme`], [`ThemeMode`],
/// [`ResolvedTheme`], [`ResolvedDefaults`].
pub mod theme {
    pub use crate::model::widgets::*;
    pub use crate::model::{
        ArrowSide, ColorMode, DefaultsBorderSpec, DialogButtonOrder, DialogEntranceStyle, FontSize,
        FontSpec, FontStyle, IconSet, IconSizes, Resolved, ResolvedDefaults,
        ResolvedDefaultsBorder, ResolvedFontSpec, ResolvedIconSizes, ResolvedPadding,
        ResolvedTextScale, ResolvedTextScaleEntry, ResolvedTheme, ResolvedWidgetBorder,
        TabIndicatorSide, TextScale, TextScaleEntry, Theme, ThemeDefaults, ThemeMode,
        WidgetBorderSpec, intern_font_family,
    };
    pub use crate::presets::PresetInfo;
}

/// Freedesktop icon theme lookup (Linux).
///
/// Requires the `system-icons` feature, and Linux.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
pub(crate) mod freedesktop;
/// macOS platform helpers.
pub(crate) mod macos;
/// SVG-to-RGBA rasterization utilities.
///
/// Requires the `svg-rasterize` feature.
#[cfg(feature = "svg-rasterize")]
pub mod rasterize;
/// SF Symbols icon loader (macOS).
///
/// Requires the `system-icons` feature, and macOS.
#[cfg(all(target_os = "macos", feature = "system-icons"))]
pub(crate) mod sficons;
/// Windows platform theme reader.
#[cfg(target_os = "windows")]
#[cfg_attr(not(feature = "windows"), allow(dead_code))]
pub(crate) mod windows;
#[cfg(not(target_os = "windows"))]
#[allow(dead_code, unused_variables)]
pub(crate) mod windows;
/// Windows Segoe Fluent / stock icon loader.
///
/// Requires the `system-icons` feature, and Windows.
#[cfg(all(target_os = "windows", feature = "system-icons"))]
pub(crate) mod winicons;
#[cfg(all(not(target_os = "windows"), feature = "system-icons"))]
#[allow(dead_code, unused_imports)]
pub(crate) mod winicons;

/// Convenience Result type alias for this crate.
pub type Result<T> = std::result::Result<T, error::Error>;

// Internal re-exports: keep crate::Type paths working for internal modules
// without exposing them in the public API. External users access types via
// native_theme::theme::*, native_theme::icons::*, native_theme::detect::*, etc.
#[allow(unused_imports)]
pub(crate) use color::ParseColorError;
pub use color::Rgba;
#[cfg(target_os = "linux")]
#[allow(unused_imports)]
pub(crate) use detect::LinuxDesktop;
#[cfg(target_os = "linux")]
#[allow(unused_imports)]
pub(crate) use detect::detect_linux_desktop;
#[allow(unused_imports)]
pub(crate) use detect::{detect_icon_theme, system_icon_set, system_icon_theme};
#[allow(unused_imports)]
pub(crate) use detect::{
    detect_is_dark, detect_reduced_motion, invalidate_caches, prefers_reduced_motion,
    system_is_dark,
};
pub use error::Error;
#[allow(unused_imports)]
pub(crate) use error::{ErrorKind, RangeViolation};
#[allow(unused_imports)]
pub(crate) use icons::{
    FreedesktopLoader, IconId, LucideLoader, MaterialLoader, SegoeFluentLoader, SfSymbolsLoader,
    is_freedesktop_theme_available, load_icon, load_icon_indicator,
};
#[allow(unused_imports)]
pub(crate) use model::icons::icon_name;
#[allow(unused_imports)]
pub(crate) use model::{
    AnimatedIcon, ButtonTheme, CardTheme, CheckboxTheme, ComboBoxTheme, DefaultsBorderSpec,
    DialogButtonOrder, DialogTheme, ExpanderTheme, FontSize, FontSpec, FontStyle, IconData,
    IconProvider, IconRole, IconSet, IconSizes, InputTheme, LayoutTheme, LinkTheme, ListTheme,
    MenuTheme, PopoverTheme, ProgressBarTheme, ResolvedDefaults, ResolvedDefaultsBorder,
    ResolvedFontSpec, ResolvedIconSizes, ResolvedPadding, ResolvedTextScale,
    ResolvedTextScaleEntry, ResolvedWidgetBorder, ScrollbarTheme, SegmentedControlTheme,
    SeparatorTheme, SidebarTheme, SliderTheme, SpinnerTheme, SplitterTheme, StatusBarTheme,
    SwitchTheme, TabTheme, TextScale, TextScaleEntry, ThemeDefaults, ThemeMode, ToolbarTheme,
    TooltipTheme, TransformAnimation, WidgetBorderSpec, WindowTheme, bundled_icon_by_name,
    bundled_icon_svg,
};
pub use resolve::ResolutionContext;
pub use theme::{ColorMode, Resolved, ResolvedTheme, Theme};

/// OS-detected accessibility preferences.
///
/// What [`AccessibilityPreferences::from_system`] and
/// [`detect::accessibility_preferences`] read. These are runtime values
/// detected from the OS -- not stored in TOML presets. Outside this crate,
/// start from [`AccessibilityPreferences::DEFAULT`] (or `default()`) and set
/// fields.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AccessibilityPreferences {
    /// Text scaling factor (1.0 = no scaling): the factor of the user's
    /// preference for larger text that the toolkit has not applied. Multiply
    /// font sizes by it ([`scaled`](Self::scaled)) to honour the preference.
    /// Where the toolkit's own scale factor carries the preference, it is
    /// 1.0: on a GNOME or Budgie X11 session, where winit and gpui take their
    /// scale factor from the `Xft.dpi` gnome-settings-daemon writes as
    /// 96 × `text-scaling-factor` × the window scale (gnome-settings-daemon
    /// 51.0 `plugins/xsettings/gsd-xsettings-manager.c:666-668`, `:742`,
    /// `:797-798`; winit 0.30.13 `src/platform_impl/linux/x11/util/randr.rs:41-53`,
    /// `:145-146`; gpui-pre-linux 0.3.12 `src/linux/x11/client.rs:2674-2681`).
    /// They do so only while `WINIT_X11_SCALE_FACTOR` and
    /// `GPUI_X11_SCALE_FACTOR` are unset (`randr.rs:112-154`,
    /// `client.rs:2623-2669`); with an override the application owns the
    /// scale, and the factor is applied nowhere.
    pub text_scaling_factor: f32,
    /// Whether the user has requested reduced motion.
    pub reduce_motion: bool,
    /// Whether a high-contrast mode is active.
    pub high_contrast: bool,
    /// Whether the user has requested reduced transparency.
    pub reduce_transparency: bool,
}

impl Default for AccessibilityPreferences {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl AccessibilityPreferences {
    /// No text scaling and no flag set: what [`Default::default`] returns,
    /// usable in a `const` or `static`.
    pub const DEFAULT: Self = Self {
        text_scaling_factor: 1.0,
        reduce_motion: false,
        high_contrast: false,
        reduce_transparency: false,
    };

    /// Read the OS accessibility preferences without resolving a theme.
    ///
    /// Runs the same platform reader [`next::Theme::from_system`] runs (KDE
    /// `kdeglobals`, GNOME portal + gsettings, macOS `NSWorkspace`, Windows
    /// `UISettings`) and takes the accessibility settings of its context.
    /// Fields no reader supplies keep their defaults.
    /// Never fails: with no reader or a failing reader the defaults are
    /// returned, with `reduce_motion` the platform's read
    /// ([`crate::detect::detect_reduced_motion`], the one the readers make).
    ///
    /// Use it on the preset path, where accessibility is orthogonal to the
    /// theme choice (a user with large text wants it under a preset too).
    #[must_use]
    pub fn from_system() -> Self {
        detect::reader_accessibility()
    }

    /// The text-scaling multiplier the toolkit has not applied:
    /// [`text_scaling_factor`](Self::text_scaling_factor) when it is finite
    /// and positive, else `1.0`, so a factor no platform could mean (NaN,
    /// zero, negative, infinite) leaves text at its size.
    #[must_use]
    pub fn text_scale_factor(&self) -> f32 {
        let s = self.text_scaling_factor;
        if s.is_finite() && s > 0.0 { s } else { 1.0 }
    }

    /// A text size times [`text_scale_factor`](Self::text_scale_factor).
    ///
    /// For every text size alike: a widget's font, a `text_scale` role's
    /// size, the default fonts. No other length is scaled. Where the product
    /// is not a normal positive number (a finite factor large enough to
    /// overflow `f32`, or one small enough to make it subnormal or zero),
    /// `size` is returned unscaled, as for a factor that is not finite and
    /// positive.
    #[must_use]
    pub fn scaled(&self, size: f32) -> f32 {
        let product = size * self.text_scale_factor();
        if product.is_normal() && product > 0.0 {
            product
        } else {
            size
        }
    }
}

// =============================================================================
// Tests -- AccessibilityPreferences text scaling
// =============================================================================

#[cfg(test)]
mod accessibility_tests {
    use super::*;

    fn prefs(text_scaling_factor: f32) -> AccessibilityPreferences {
        AccessibilityPreferences {
            text_scaling_factor,
            ..AccessibilityPreferences::default()
        }
    }

    #[test]
    fn text_scale_factor_keeps_a_finite_positive_factor() {
        assert_eq!(prefs(2.0).text_scale_factor(), 2.0);
        assert_eq!(prefs(2.0).scaled(10.0), 20.0);
        assert_eq!(AccessibilityPreferences::default().text_scale_factor(), 1.0);
    }

    #[test]
    fn text_scale_factor_ignores_a_factor_that_is_not_finite_and_positive() {
        for f in [f32::NAN, 0.0, -0.0, -1.0, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(prefs(f).text_scale_factor(), 1.0, "{f}");
            assert_eq!(prefs(f).scaled(10.0), 10.0, "{f}");
        }
    }

    #[test]
    fn scaled_keeps_a_size_whose_product_is_not_a_normal_positive_number() {
        // A finite factor whose product overflows f32, one whose product is
        // subnormal, and one whose product underflows to zero.
        assert_eq!(prefs(f32::MAX).scaled(13.0), 13.0);
        assert_eq!(prefs(3e37).scaled(13.0), 13.0);
        assert!((13.0 * 1e-45_f32).is_subnormal());
        assert_eq!(prefs(1e-45).scaled(13.0), 13.0);
        assert_eq!(
            prefs(f32::MIN_POSITIVE).scaled(f32::MIN_POSITIVE),
            f32::MIN_POSITIVE
        );
        // A product that stays finite and positive is scaled, however large.
        assert_eq!(prefs(2e37).scaled(13.0), 13.0 * 2e37);
    }

    /// §11.2: `from_system()` never returns a non-finite or non-positive
    /// text scale.
    #[test]
    fn accessibility_preferences_from_system_has_a_finite_positive_text_scale() {
        let prefs = AccessibilityPreferences::from_system();
        assert!(prefs.text_scaling_factor.is_finite());
        assert!(prefs.text_scaling_factor > 0.0);
    }
}
