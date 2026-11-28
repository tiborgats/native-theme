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

/// The methods and operators of a bit set over an unsigned integer whose
/// `ALL` constant holds every defined bit: `bits`, `from_bits_truncate`,
/// `is_empty`, `contains`, `intersects`, `union`, `difference`, and `BitOr`,
/// `BitOrAssign`, `BitAnd`, `BitAndAssign` and `Not`, the last masked to `ALL`
/// so that no undefined bit is ever set.
macro_rules! bit_set {
    ($name:ident, $repr:ty) => {
        impl $name {
            /// The raw bits.
            #[must_use]
            pub const fn bits(self) -> $repr {
                self.0
            }

            /// The set of `bits`, with every bit outside `ALL` cleared.
            #[must_use]
            pub const fn from_bits_truncate(bits: $repr) -> Self {
                Self(bits & Self::ALL.0)
            }

            /// Whether no bit is set.
            #[must_use]
            pub const fn is_empty(self) -> bool {
                self.0 == 0
            }

            /// Whether every bit of `other` is set in `self`.
            #[must_use]
            pub const fn contains(self, other: Self) -> bool {
                self.0 & other.0 == other.0
            }

            /// Whether any bit of `other` is set in `self`.
            #[must_use]
            pub const fn intersects(self, other: Self) -> bool {
                self.0 & other.0 != 0
            }

            /// The bits set in `self` or in `other`.
            #[must_use]
            pub const fn union(self, other: Self) -> Self {
                Self(self.0 | other.0)
            }

            /// The bits set in `self` and not in `other`.
            #[must_use]
            pub const fn difference(self, other: Self) -> Self {
                Self(self.0 & !other.0)
            }
        }

        impl ::core::ops::BitOr for $name {
            type Output = Self;
            fn bitor(self, rhs: Self) -> Self {
                self.union(rhs)
            }
        }

        impl ::core::ops::BitOrAssign for $name {
            fn bitor_assign(&mut self, rhs: Self) {
                *self = self.union(rhs);
            }
        }

        impl ::core::ops::BitAnd for $name {
            type Output = Self;
            fn bitand(self, rhs: Self) -> Self {
                Self(self.0 & rhs.0)
            }
        }

        impl ::core::ops::BitAndAssign for $name {
            fn bitand_assign(&mut self, rhs: Self) {
                self.0 &= rhs.0;
            }
        }

        impl ::core::ops::Not for $name {
            type Output = Self;
            fn not(self) -> Self {
                Self(!self.0 & Self::ALL.0)
            }
        }
    };
}

mod color;
mod error;
mod geometry;
mod layout;
mod motion;
mod paint;
mod palette;
mod patch;
mod platform;
mod preset;
mod presets;
mod query;
mod reader;
mod roles;
mod rules;
#[cfg(feature = "serde")]
mod serial;
mod style;
#[cfg(feature = "toml")]
mod theme_file;
mod typography;
mod widgets;
mod window;

/// The animated icon types, public through [`icons`].
mod animated;
pub mod detect;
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
#[cfg(any(
    feature = "material-icons",
    feature = "lucide-icons",
    feature = "system-icons"
))]
mod spinners;
#[cfg(feature = "watch")]
pub mod watch;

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

// Internal re-exports: keep crate::Type paths working for internal modules
// without exposing them in the public API. External users access types via
// native_theme::icons::*, native_theme::detect::*, etc.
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
#[allow(unused_imports)]
pub(crate) use icons::{
    AnimatedIcon, FreedesktopLoader, IconData, IconId, IconProvider, IconRole, IconSet,
    LucideLoader, MaterialLoader, SegoeFluentLoader, SfSymbolsLoader, TransformAnimation,
    bundled_icon_by_name, bundled_icon_svg, icon_name, is_freedesktop_theme_available, load_icon,
    load_icon_indicator,
};

pub use color::Color;
#[allow(unused_imports)]
pub(crate) use color::Srgb8;
pub(crate) use error::reader_names;
pub use error::{Error, ErrorKind, Result};
pub use geometry::{
    ComplexStroke, CornerCurve, CornerRadius, Corners, Cursor, Edges, ShadowLayer, Stroke,
    StrokeAlign, StrokeSide, Transform,
};
pub use icons::{IconSizes, IconThemeSpec};
pub use layout::{ArrowSide, DialogButtonOrder, LabelSide, LayoutMetrics, TabIndicatorSide};
pub use motion::{
    CaretShape, CaretSpec, DialogEntranceStyle, MotionTokens, ThemeChangePolicy, Timing,
    Transition, UiTimings,
};
pub use paint::{
    BlendMode, ComplexPaint, GradientStop, MaterialKind, MaterialSpec, Paint, PaintLayer,
};
pub use palette::Palette;
pub use patch::{
    AccentPatch, ColorPatch, IconPatch, PartPatch, SelectionPatch, StatusPatch, SurfacePatch,
    TextPatch, ThemePatch, WidgetPatchMap,
};
pub use patch::{
    ButtonPatch, ButtonRule, CardPatch, CardRule, CheckboxPatch, CheckboxRule, ComboBoxPatch,
    ComboBoxRule, DialogPatch, ExpanderPatch, ExpanderRule, InputPatch, InputRule, LinkPatch,
    LinkRule, ListPatch, ListRule, MenuBarPatch, MenuBarRule, MenuPatch, MenuRule, PopoverPatch,
    ProgressBarPatch, ProgressBarRule, RadioPatch, RadioRule, ScrollbarPatch, ScrollbarRule,
    SegmentedControlPatch, SegmentedControlRule, SeparatorPatch, SidebarPatch, SidebarRule,
    SliderPatch, SliderRule, SpinnerPatch, SplitterPatch, SplitterRule, StatusBarPatch,
    SwitchPatch, SwitchRule, TabPatch, TabRule, ToolbarPatch, ToolbarRule, TooltipPatch,
};
pub use preset::{Preset, Theme};
pub use query::{
    ButtonKind, ButtonQuery, ButtonShape, ButtonVariant, Contrast, ControlSize, Direction,
    GroupPosition, InputQuery, InputVariant, ListKind, ListQuery, ListVariant, MotionPreference,
    Orientation, Scheme, StyleQuery, Surface, TabQuery, TabVariant, ThemeContext, WidgetState,
};
pub use reader::{
    DiagnosticEntry, KdeColorEffect, KdeColorEffects, KdeContrastEffect, KdeIntensityEffect,
    KdeStateEffects, OsColors, OsFont, OsSelectionColors, OsSurfaceOverrides, SystemOverrides,
    SystemSnapshot, WindowsAccentRamp,
};
pub use roles::{
    AccentColors, ColorRoles, RoleOrigin, SelectionColors, StatusColors, SurfaceColors,
};
pub use rules::{
    ButtonMatcher, IconProp, ListMatcher, PartProp, RuleSelector, RuleSet, TextProp, VariantMatcher,
};
pub use style::{
    DecorationKind, FocusIndicator, FocusKind, FocusTrigger, FontSize, FontStyle, FontWidth,
    IconRenderingMode, IconStated, IconStyle, PartStated, PartStyle, RippleSpec, TextDecoration,
    TextStated, TextStyle,
};
pub use typography::{Antialiasing, FontHinting, SubpixelOrder, TextRendering, Typography};
pub use widgets::{
    ButtonParts, ButtonWidget, CheckboxParts, CheckboxWidget, ListParts, ListWidget, RadioParts,
    RadioWidget, ResolvedTheme, ScrollbarParts, ScrollbarWidget, TooltipWidget, WidgetOrigin,
};
pub use widgets::{
    CardParts, CardWidget, ComboBoxParts, ComboBoxWidget, DialogWidget, ExpanderParts,
    ExpanderWidget, PopoverWidget, SegmentedControlParts, SegmentedControlWidget, SwitchParts,
    SwitchWidget,
};
pub use widgets::{
    InputParts, InputWidget, LinkParts, LinkWidget, ProgressBarParts, ProgressBarWidget,
    SeparatorWidget, SliderParts, SliderWidget, SpinnerWidget, SplitterParts, SplitterWidget,
};
pub use widgets::{
    MenuBarParts, MenuBarWidget, MenuParts, MenuWidget, SidebarParts, SidebarWidget,
    StatusBarWidget, TabParts, TabWidget, ToolbarParts, ToolbarWidget,
};
pub use window::{CaptionButtonKind, CaptionLayout, EdgeFlags, WindowChrome, WindowState};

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
    /// Runs the same platform reader [`Theme::from_system`] runs (KDE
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

#[cfg(test)]
mod model_tests {
    use super::*;
    use std::mem::size_of;

    // Spec §2, "Size-Bound Assertions".
    #[test]
    fn size_bounds_hold() {
        assert_eq!(size_of::<Color>(), 16);
        assert_eq!(size_of::<Edges>(), 16);
        assert!(size_of::<Paint>() <= 24);
        assert!(size_of::<Stroke>() <= 32);
        assert!(size_of::<PartStyle>() <= 256);
        assert_eq!(size_of::<StyleQuery<()>>(), 12);
        assert_eq!(size_of::<StyleQuery<ButtonKind>>(), 16);
    }

    fn assert_send_sync_clone_debug<T: Clone + std::fmt::Debug + Send + Sync>() {}

    // Spec §1, "Thread safety & traits".
    #[test]
    fn visual_types_are_clone_debug_send_sync() {
        assert_send_sync_clone_debug::<Paint>();
        assert_send_sync_clone_debug::<Stroke>();
        assert_send_sync_clone_debug::<PartStyle>();
        assert_send_sync_clone_debug::<TextStyle>();
        assert_send_sync_clone_debug::<IconStyle>();
        assert_send_sync_clone_debug::<RuleSet<PartStyle, PartProp>>();
        assert_send_sync_clone_debug::<RuleSet<TextStyle, TextProp>>();
        assert_send_sync_clone_debug::<RuleSet<IconStyle, IconProp>>();
        assert_send_sync_clone_debug::<ThemeContext>();
        assert_send_sync_clone_debug::<ColorRoles>();
        assert_send_sync_clone_debug::<Typography>();
        assert_send_sync_clone_debug::<IconThemeSpec>();
        assert_send_sync_clone_debug::<LayoutMetrics>();
        assert_send_sync_clone_debug::<UiTimings>();
        assert_send_sync_clone_debug::<MotionTokens>();
        assert_send_sync_clone_debug::<CaretSpec>();
        assert_send_sync_clone_debug::<CaptionLayout>();
        assert_send_sync_clone_debug::<SystemOverrides>();
        assert_send_sync_clone_debug::<SystemSnapshot>();
    }
}
