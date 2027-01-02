//! # native-theme
//!
//! Cross-platform theme model for Rust GUI toolkits: semantic colour roles,
//! typography, icons, layout metrics, timings, the focus ring, the caret, the
//! window's chrome and the widgets, each part of a widget asked per state,
//! variant, size, surface, position or orientation. It builds any of eight
//! bundled platform presets ([`Preset`]), optionally coloured by one of the
//! bundled palettes ([`Palette`], feature `palettes`), reads the OS theme from
//! KDE Plasma, GNOME (via `xdg-desktop-portal`), macOS and Windows, and
//! resolves a [`ResolvedTheme`] for the context it is drawn in
//! ([`ThemeContext`]): every value the theme states, and nothing it does not
//! state.
//!
//! Most applications use a toolkit connector, which does this and converts the
//! result: `native-theme-iced`, `native-theme-gpui` or `native-theme-egui`.
//!
//! # Quick start
//!
//! Read the live OS theme, or the platform's preset where it cannot be read
//! (the OS readers need the `native` feature, or `kde`, `portal`, `macos`,
//! `windows`), and ask it what to draw:
//!
//! ```rust,no_run
//! use native_theme::{Theme, WidgetState};
//!
//! let theme = Theme::from_system_or_default();
//! let resolved = theme.resolve_current(); // ResolvedTheme, for the OS's context
//! let accent = resolved.colors.accent.fill; // Color
//! let window = resolved.colors.window.background; // Option<Color>: None where unstated
//! let hovered = resolved.button.body(WidgetState::HOVER); // PartStyle
//! let is_dark = resolved.is_dark();
//! ```
//!
//! A bundled preset needs no feature:
//!
//! ```rust
//! use native_theme::{Preset, Theme, ThemeContext};
//!
//! let resolved = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
//! let accent = resolved.colors.accent.fill; // Color
//! ```
//!
//! [`Theme::from_system`] lays what the running platform's reader reads over
//! that platform's preset, and the reader's context (the scheme, the contrast,
//! the motion, the text scale and the other preferences) becomes the theme's
//! ([`Theme::context`]); [`Theme::diagnostics`] lists the reader's non-fatal
//! fallbacks.
//!
//! [`prelude`] holds the items most applications use, for a glob import.
//!
//! The crate's README covers the rest: the core concepts, the platform
//! readers, recipes for palettes, user overrides, a theme file over the OS
//! theme, a cheap dark-mode check and watching the OS theme, the icon sets,
//! and the feature flags.
//!
//! # Spec citations
//!
//! A `spec §N` in these docs cites section N of the 0.8.0 design specification,
//! [`docs/archive/v0.8.0-spec.md`](https://github.com/tiborgats/native-theme/blob/main/docs/archive/v0.8.0-spec.md)
//! in the repository, which the published crate does not include. A citation of another
//! document names it.

#![warn(missing_docs)]
#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

/// The README's code blocks, compiled as doctests so they cannot drift from the API; the
/// theme-change block needs feature `watch`, the theme-file block `toml`.
#[cfg(all(doctest, feature = "watch", feature = "toml"))]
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
mod marks;
mod motion;
mod paint;
mod palette;
mod patch;
mod platform;
mod preset;
mod presets;
mod qt_clip;
mod qt_path;
mod qt_pen;
mod qt_rect;
mod query;
mod reader;
mod required;
mod roles;
mod rules;
#[cfg(feature = "serde")]
mod serial;
mod style;
#[cfg(feature = "toml")]
mod theme_file;
mod typography;
#[cfg(all(test, feature = "toml"))]
mod value_findings;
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
/// - The semantic roles, [`icons::IconRole`], and the icon data,
///   [`icons::IconData`] and [`icons::AnimatedIcon`].
/// - A typed loader per icon set ([`icons::IconSet`]):
///   [`icons::MaterialLoader`] and [`icons::LucideLoader`] for the bundled
///   sets, [`icons::FreedesktopLoader`] (Linux), [`icons::SfSymbolsLoader`]
///   (macOS), and [`icons::SegoeFluentLoader`] (Windows) for the platform
///   sets. Each needs its set's feature (`material-icons`, `lucide-icons`, or
///   `system-icons`) and returns `None` without it.
/// - [`icons::load_icon`] and [`icons::load_icon_indicator`], which load from
///   whichever set they are given.
/// - The icon-set choice of a settings UI, [`icons::IconSetChoice`].
/// - An icon in its greys, [`icons::gray`] and [`icons::gray_icon`], for a
///   style that states [`IconRenderingMode::Grayscale`].
/// - An icon lightened, [`icons::lightened`] and [`icons::lightened_icon`],
///   for a style that states [`IconRenderingMode::Lightened`].
pub mod icons;
#[cfg(all(target_os = "linux", feature = "kde"))]
pub(crate) mod kde;
pub mod prelude;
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
#[cfg_attr(not(feature = "windows"), allow(dead_code, unused_variables))]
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
    StrokeAlign, StrokeSide, Transform, continuous_corner,
};
pub use icons::{IconSizes, IconThemeSpec};
pub use layout::{
    ArrowSide, ContextMenuDismissal, DialogAreaLinePlacement, DialogButtonAlign, DialogButtonOrder,
    DialogButtonRole, DialogButtonShares, DialogDefaultButton, DialogPlacement, DialogTextAlign,
    DialogTitlePlacement, HeaderLinePlacement, LabelSide, LayoutMetrics, MenuCheckStyle,
    OverlayDialogPlacement, PopupPlacement, RasterRule, TabIndicatorSide, TitleAlign,
    TitlePlacement, WholePixelCentring,
};
pub use marks::{MarkShape, Marks};
pub use motion::{
    CaretDirectionMark, CaretShape, CaretSpec, DialogEntranceStyle, DragRule, MotionTokens,
    PanelSlide, PanelUnroll, ThemeChangePolicy, Timing, TooltipCharTime, TooltipReshowFrom,
    Transition, UiTimings,
};
pub use paint::{
    BlendMode, ComplexPaint, GradientStop, MaterialKind, MaterialSpec, Paint, PaintLayer,
};
pub use palette::Palette;
pub use patch::{
    AccentPatch, CaretPatch, ColorPatch, IconPatch, LayoutPatch, MarksPatch, PartPatch,
    SelectionPatch, StatusPatch, SurfacePatch, TextPatch, ThemePatch, TimingsPatch, WidgetPatchMap,
    WindowPatch,
};
pub use patch::{
    BadgePatch, BadgeRule, BreadcrumbPatch, BreadcrumbRule, CalendarPatch, CalendarRule,
    GroupBoxPatch, GroupBoxRule, MessagePatch, MessageRule, RichTextPatch, TagPatch, TagRule,
};
pub use patch::{
    ButtonPatch, ButtonRule, CardPatch, CardRule, CheckboxPatch, CheckboxRule, ComboBoxPatch,
    ComboBoxRule, DialogPatch, ExpanderPatch, ExpanderRule, InputPatch, InputRule, LinkPatch,
    LinkRule, ListPatch, ListRule, MenuBarPatch, MenuBarRule, MenuPatch, MenuRule, PopoverPatch,
    ProgressBarPatch, ProgressBarRule, RadioPatch, RadioRule, ScrollbarPatch, ScrollbarRule,
    SegmentedControlPatch, SegmentedControlRule, SeparatorPatch, SidebarPatch, SidebarRule,
    SliderPatch, SliderRule, SpinnerPatch, SplitterPatch, SplitterRule, StatusBarPatch,
    SwitchPatch, SwitchRule, TabPatch, TabRule, ToolbarPatch, ToolbarRule, TooltipPatch, TreePatch,
    TreeRule,
};
pub use preset::{Preset, Theme};
pub use qt_clip::QtClip;
pub use qt_path::{
    QtBoxPath, QtFillRule, QtPath, QtPathCoverage, QtPathElement, QtPenJoin, qt_clip_coverage,
    qt_clip_rect, qt_fill_path, qt_wide_pen_path,
};
pub use qt_pen::{
    QtPenCap, QtPenLaid, QtPenPass, QtThinPen, qt_pen_path, qt_raster_composite, qt_raster_source8,
    qt_thin_pen_box, qt_thin_pen_line, qt_thin_pen_path,
};
pub use qt_rect::{
    DevicePixels, QtAliasedRect, QtFillEdges, QtPen, QtRectCall, qt_aliased_rect, qt_fill_rect,
    qt_wide_line,
};
pub use query::{
    ButtonKind, ButtonQuery, ButtonShape, ButtonVariant, CalendarDay, CalendarQuery, Contrast,
    ControlSize, Direction, DisplayBackend, GroupPosition, InputQuery, InputVariant, ListKind,
    ListQuery, ListVariant, MotionPreference, Orientation, Scheme, StatusQuery, StyleQuery,
    Surface, TabQuery, TabVariant, ThemeContext, WidgetState,
};
#[cfg(feature = "__reader-cases")]
#[doc(hidden)]
pub use reader::cases::reader_cases;
pub use reader::{
    DiagnosticEntry, FaceLineMetrics, KdeColorEffect, KdeColorEffects, KdeContrastEffect,
    KdeIntensityEffect, KdeSchemeFile, KdeStateEffects, OsColors, OsFont, OsSelectionColors,
    OsSurfaceOverrides, StrikeLineMetrics, SystemOverrides, SystemSnapshot, WindowsAccentRamp,
};
pub use required::RequiredValue;
pub use roles::{
    AccentColors, ColorRoles, RoleOrigin, SelectionColors, StatusColors, StatusKind, SurfaceColors,
};
pub use rules::{
    ButtonMatcher, IconProp, ListMatcher, PartProp, RuleSelector, RuleSet, TextProp, VariantMatcher,
};
pub use style::{
    DecorationKind, FadeDrawn, FlagFade, FocusIndicator, FocusKind, FocusTravel, FocusTrigger,
    FontSize, FontStyle, FontWidth, IconRenderingMode, IconStated, IconStyle, IndicatorFill,
    IndicatorPass, PartClip, PartStated, PartStyle, RippleSpec, TextDecoration, TextStated,
    TextStyle, fade_states, indicator_passes, scrollbar_thumb_line_states,
};
pub use typography::{
    Antialiasing, FontHinting, MnemonicLinePlacement, MnemonicUnderline, SubpixelOrder,
    TextCoverage, TextMetrics, TextRendering, Typography,
};
#[cfg(feature = "text-search")]
pub use widgets::win_ui_search_key;
pub use widgets::{
    ArcMotion, ArcTurns, IndeterminateMotion, IndeterminateSegment, RowCheckPlacement,
    ScrollbarReveal, SidebarWidth, SpinnerDiameters, SpinnerSpokes, StepButtons,
    ToolbarButtonFocus,
};
pub use widgets::{
    BadgeParts, BadgeWidget, BevelFrame, BreadcrumbParts, BreadcrumbWidget, CalendarParts,
    CalendarWidget, DateTablePlacement, DayStrike, GroupBoxParts, GroupBoxWidget, MessageParts,
    MessageWidget, RichTextLayout, RichTextWidget, TagParts, TagWidget,
};
pub use widgets::{
    ButtonInteraction, CalendarInteraction, DialogInteraction, DotReveal, ScrollbarInteraction,
    SlideFill, SliderInteraction, TabInteraction, TooltipDismissal,
};
pub use widgets::{
    ButtonParts, ButtonWidget, CheckboxParts, CheckboxWidget, ListParts, ListWidget, RadioParts,
    RadioWidget, ResolvedTheme, RowEdge, ScrollbarParts, ScrollbarWidget, SelectedEdgeFill,
    TooltipWidget, WidgetOrigin,
};
pub use widgets::{
    CardParts, CardWidget, ColorSwatch, ComboBoxParts, ComboBoxWidget, DialogButtonPlaces,
    DialogWidget, ExpanderParts, ExpanderWidget, PopoverWidget, SegmentedControlParts,
    SegmentedControlWidget, SwitchParts, SwitchWidget,
};
pub use widgets::{
    CaretTyping, ComboBoxInteraction, InputInteraction, ListInteraction, MarkReveal,
    MenuInteraction, ProgressLabelLayout, ProgressShortFill, SidebarInteraction,
};
pub use widgets::{
    InputParts, InputWidget, LinkParts, LinkWidget, ProgressBarParts, ProgressBarWidget,
    ProgressStripes, SeparatorWidget, SliderParts, SliderWidget, SpinnerKind, SpinnerWidget,
    SplitterParts, SplitterWidget,
};
pub use widgets::{
    MenuBarParts, MenuBarWidget, MenuParts, MenuSection, MenuWidget, SidebarParts, SidebarWidget,
    StatusBarWidget, TabLayout, TabParts, TabWidget, ToolbarLayout, ToolbarParts, ToolbarWidget,
    TreeParts, TreeWidget,
};
pub use window::{
    CaptionButtonKind, CaptionLayout, EdgeFlags, TiledFrame, ToolsAreaPlacement, WindowChrome,
    WindowIconRule, WindowState,
};
pub use windows::set_title_bar_scheme;

/// OS-detected accessibility preferences.
///
/// Returned by [`AccessibilityPreferences::from_system`] and
/// [`detect::accessibility_preferences`]. These are runtime values detected
/// from the OS — not part of bundled presets. Outside this crate, start from
/// [`AccessibilityPreferences::DEFAULT`] (or `default()`) and set fields.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AccessibilityPreferences {
    /// Text scaling factor (`1.0` = no scaling): the user's preference for
    /// larger text that the windowing toolkit has not already applied.
    /// Multiply unscaled font sizes by it ([`scaled`](Self::scaled)) to honour
    /// the preference; note that [`Theme::resolve`] already applies
    /// [`ThemeContext::text_scale`] to every text size in [`ResolvedTheme`].
    ///
    /// On a GNOME or Budgie X11 session it is `1.0`: winit and gpui take their
    /// scale factor from the `Xft.dpi` gnome-settings-daemon writes as
    /// 96 × `text-scaling-factor` × the window scale, so the toolkit applies
    /// the preference. It is so on a Cinnamon X11 session, whose daemon writes
    /// 96 × its factor there, and on a MATE or Xfce one, whose setting
    /// is that font resolution itself. Where `WINIT_X11_SCALE_FACTOR`
    /// or `GPUI_X11_SCALE_FACTOR` overrides that scale, the application owns
    /// the scale and the factor is applied nowhere.
    ///
    /// The session's type decides here. For a window on X11 in a session of
    /// another type, resolve a theme whose context is told the backend
    /// ([`ThemeContext::with_display_backend`]).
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

    /// Multiply a font size by [`text_scale_factor`](Self::text_scale_factor).
    ///
    /// Applies to font sizes only (typography slots or widget text styles) —
    /// never to layout geometry. Note that [`Theme::resolve`] already applies
    /// [`ThemeContext::text_scale`] to every text size in [`ResolvedTheme`], so do
    /// not scale resolved sizes a second time. Returns `size` unchanged if the
    /// product is not a normal positive number (overflow, subnormal, or zero).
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

    /// v0.5.8 spec §11.2: `from_system()` never returns a non-finite or
    /// non-positive text scale.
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
        // 264, not 256, since `stroke_inset` (design-pen-inset.md); Clone stays allocation-free.
        assert!(size_of::<PartStyle>() <= 264);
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
        assert_send_sync_clone_debug::<TooltipCharTime>();
        assert_send_sync_clone_debug::<TooltipReshowFrom>();
        assert_send_sync_clone_debug::<PanelUnroll>();
        assert_send_sync_clone_debug::<PanelSlide>();
        assert_send_sync_clone_debug::<MotionTokens>();
        assert_send_sync_clone_debug::<CaretSpec>();
        assert_send_sync_clone_debug::<CaptionLayout>();
        assert_send_sync_clone_debug::<SystemOverrides>();
        assert_send_sync_clone_debug::<SystemSnapshot>();
    }
}
