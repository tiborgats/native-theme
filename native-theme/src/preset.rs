//! The bundled presets and what a platform builder resolves from (spec §6).

use std::collections::BTreeMap;
use std::sync::Arc;

use super::color::Color;
use super::error::Error;
use super::geometry::Stroke;
use super::icons::{IconSizes, IconThemeSpec};
use super::layout::LayoutMetrics;
use super::marks::Marks;
use super::motion::{CaretSpec, MotionTokens, UiTimings};
use super::palette::Palette;
use super::patch::ThemePatch;
use super::presets::kde;
use super::query::{Contrast, Scheme, ThemeContext};
use super::reader::{
    DiagnosticEntry, OS_VERSION_SOURCE, OsColors, SystemOverrides, SystemSnapshot,
};
use super::required::Unstated;
use super::roles::{
    AccentColors, ColorRoles, RoleOrigin, SelectionColors, StatusColors, SurfaceColors,
};
use super::rules::{RuleBuilder, RuleSet};
use super::style::{FocusIndicator, FocusKind, IconStyle, PartStyle, TextStyle};
use super::typography::{TextRendering, Typography};
use super::widgets::{
    BadgeWidget, BreadcrumbWidget, CalendarWidget, GroupBoxWidget, MessageWidget, RichTextWidget,
    TagWidget,
};
use super::widgets::{
    ButtonWidget, CheckboxWidget, ListWidget, RadioWidget, ResolvedTheme, ScrollbarWidget,
    TooltipWidget, TreeWidget, WidgetOrigin,
};
use super::widgets::{
    CardWidget, ComboBoxWidget, DialogWidget, ExpanderWidget, PopoverWidget,
    SegmentedControlWidget, SwitchWidget,
};
use super::widgets::{
    InputWidget, LinkWidget, ProgressBarWidget, SeparatorWidget, SliderWidget, SpinnerWidget,
    SplitterWidget,
};
use super::widgets::{
    MenuBarWidget, MenuWidget, SidebarWidget, StatusBarWidget, TabWidget, ToolbarWidget,
};
use super::window::WindowChrome;
use crate::IconSet;

/// A bundled platform preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Preset {
    /// GNOME's Adwaita.
    Adwaita,
    /// KDE Plasma's Breeze.
    KdeBreeze,
    /// macOS Monterey.
    MacosMonterey,
    /// macOS Tahoe.
    MacosTahoe,
    /// macOS Golden Gate.
    MacosGoldenGate,
    /// Windows 11.
    Windows11,
    /// Material 3.
    Material3,
    /// iOS 13.
    Ios13,
}

impl Preset {
    /// Every preset, in declaration order.
    pub const ALL: &'static [Self] = &[
        Self::Adwaita,
        Self::KdeBreeze,
        Self::MacosMonterey,
        Self::MacosTahoe,
        Self::MacosGoldenGate,
        Self::Windows11,
        Self::Material3,
        Self::Ios13,
    ];

    /// The preset of the platform this runs on: Linux by the desktop
    /// (KDE → `KdeBreeze`, else `Adwaita`), macOS by its generation
    /// (≥ 27 → `MacosGoldenGate`, 26 → `MacosTahoe`, else `MacosMonterey`),
    /// Windows → `Windows11`, iOS → `Ios13`, Android → `Material3`, any other
    /// target → `Adwaita`.
    ///
    /// Works without any reader feature enabled: on Linux it takes the
    /// desktop a system read refines
    /// (`DetectionContext::refined_linux_desktop_sync`, which exists on Linux alone:
    /// `XDG_CURRENT_DESKTOP`, where that names no known desktop the portal's
    /// backend with the `portal` feature, then a `kdeglobals` file with the
    /// `kde` feature); on macOS it takes the version AppKit gives with the
    /// `macos` feature, and without it the one of
    /// `/System/Library/CoreServices/SystemVersion.plist`, and returns
    /// `MacosMonterey`, the oldest macOS preset, where that file cannot be
    /// read or holds no version.
    #[must_use]
    pub fn detect() -> Self {
        #[cfg(target_os = "linux")]
        {
            match crate::detect::system().refined_linux_desktop_sync() {
                crate::detect::LinuxDesktop::Kde => Self::KdeBreeze,
                _ => Self::Adwaita,
            }
        }
        #[cfg(all(target_os = "macos", feature = "macos"))]
        {
            Self::on_macos(crate::macos::os_version())
        }
        #[cfg(all(target_os = "macos", not(feature = "macos")))]
        {
            crate::detect::generation::macos_version_of_the_system_file()
                .map_or(Self::MacosMonterey, Self::on_macos)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            Self::on_os(std::env::consts::OS)
        }
    }

    /// The preset of the operating system `os`, a name of
    /// [`std::env::consts::OS`], where the system alone decides: on `linux`
    /// and `macos` [`detect`](Self::detect) chooses by the desktop and the
    /// version among presets of this one's icon set. A system it does not
    /// know has a freedesktop desktop, as the BSDs do.
    pub(crate) fn on_os(os: &str) -> Self {
        match os {
            "macos" => Self::MacosMonterey,
            "windows" => Self::Windows11,
            "ios" => Self::Ios13,
            "android" => Self::Material3,
            _ => Self::Adwaita,
        }
    }

    /// The preset of the running macOS version `version`: the one 0.7.2's
    /// generation table (`detect::macos_generation`) names. Every row of the
    /// table names one (`every_generation_is_a_bundled_preset`), so the
    /// fallback, the oldest row's, is never taken.
    pub(crate) fn on_macos(version: crate::detect::OsVersion) -> Self {
        Self::from_name(crate::detect::macos_generation(version).0.name)
            .unwrap_or(Self::MacosMonterey)
    }

    /// The icon set of the platform the preset is of.
    // 0.7.2's preset files, `icon_set` in `src/presets/<preset>.toml`.
    pub(crate) const fn icon_set(self) -> IconSet {
        match self {
            Self::Adwaita | Self::KdeBreeze => IconSet::Freedesktop,
            Self::MacosMonterey | Self::MacosTahoe | Self::MacosGoldenGate | Self::Ios13 => {
                IconSet::SfSymbols
            }
            Self::Windows11 => IconSet::SegoeFluent,
            Self::Material3 => IconSet::Material,
        }
    }

    /// The preset of the machine-readable name `name` (`"kde-breeze"`), if
    /// there is one.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|p| p.as_str() == name)
    }

    /// The kebab-case identifier of this preset (for example `"kde-breeze"`),
    /// accepted by [`Preset::from_name`] and TOML `base` fields.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Adwaita => "adwaita",
            Self::KdeBreeze => "kde-breeze",
            Self::MacosMonterey => "macos-monterey",
            Self::MacosTahoe => "macos-tahoe",
            Self::MacosGoldenGate => "macos-golden-gate",
            Self::Windows11 => "windows-11",
            Self::Material3 => "material-3",
            Self::Ios13 => "ios-13",
        }
    }

    /// The human-readable display name of this preset (for example
    /// `"KDE Breeze"`).
    #[must_use]
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Adwaita => "Adwaita",
            Self::KdeBreeze => "KDE Breeze",
            Self::MacosMonterey => "macOS Monterey",
            Self::MacosTahoe => "macOS Tahoe",
            Self::MacosGoldenGate => "macOS Golden Gate",
            Self::Windows11 => "Windows 11",
            Self::Material3 => "Material",
            Self::Ios13 => "iOS",
        }
    }

    /// The presets meant for the platform this runs on, in [`Preset::ALL`]'s
    /// order: `Adwaita`, `KdeBreeze` and `Material3` on KDE Linux (the desktop
    /// [`Preset::detect`] takes); `Adwaita`
    /// and `Material3` on other Linux desktops and on any target other than
    /// Linux, Windows, macOS and iOS; `Windows11` and `Material3` on Windows;
    /// `MacosMonterey`, `MacosTahoe`, `MacosGoldenGate`, `Material3` and
    /// `Ios13` on macOS; `Material3` and `Ios13` on iOS.
    ///
    /// Community colour schemes (Catppuccin, Nord, Dracula, …) are
    /// [`Palette`]s layered over any preset rather than presets of their own
    /// (see [`Palette::BUNDLED_NAMES`]).
    #[must_use]
    pub fn list_for_platform() -> Vec<Self> {
        Self::for_platform_tag(platform_tag())
    }

    /// [`Preset::list_for_platform`] for the platform tag `tag` (`linux-kde`,
    /// `linux`, `windows`, `macos` or `ios`).
    fn for_platform_tag(tag: &str) -> Vec<Self> {
        Self::ALL
            .iter()
            .copied()
            .filter(|preset| {
                let platforms = preset.platforms();
                platforms.is_empty() || platforms.iter().any(|p| tag.starts_with(p))
            })
            .collect()
    }

    /// The preset's platform tags in 0.7.2's `PRESET_INFOS`; none for a
    /// preset offered everywhere.
    fn platforms(self) -> &'static [&'static str] {
        match self {
            Self::KdeBreeze => &["linux-kde"],
            Self::Adwaita => &["linux"],
            Self::Windows11 => &["windows"],
            Self::MacosMonterey | Self::MacosTahoe | Self::MacosGoldenGate => &["macos"],
            Self::Material3 => &[],
            Self::Ios13 => &["macos", "ios"],
        }
    }
}

/// The platform's tag, as 0.7.2's `detect_platform` gives it
/// (`native-theme/src/presets.rs`); on Linux by the desktop
/// [`Preset::detect`] takes ([`linux_platform_tag`]).
fn platform_tag() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "macos"
    }
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
    #[cfg(target_os = "linux")]
    {
        linux_platform_tag(crate::detect::system().refined_linux_desktop_sync())
    }
    #[cfg(target_os = "ios")]
    {
        "ios"
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "windows",
        target_os = "macos",
        target_os = "ios"
    )))]
    {
        "linux"
    }
}

/// The Linux platform tag of the desktop `desktop`: `linux-kde` on KDE, else
/// `linux`.
#[cfg(target_os = "linux")]
fn linux_platform_tag(desktop: crate::detect::LinuxDesktop) -> &'static str {
    if desktop == crate::detect::LinuxDesktop::Kde {
        "linux-kde"
    } else {
        "linux"
    }
}

/// A function run on the resolved theme (spec §6, resolution step 4).
type Transform = Arc<dyn Fn(&mut ResolvedTheme) + Send + Sync>;

/// A theme's palettes (spec §6, the three palette methods): one that locks
/// the effective scheme to its own, or one slot per scheme.
#[derive(Clone, Debug, PartialEq)]
enum Palettes {
    /// [`Theme::with_palette`]'s palette.
    Lock(Arc<Palette>),
    /// [`Theme::with_palettes`]' and [`Theme::with_palette_for`]'s palettes.
    Slots {
        light: Option<Arc<Palette>>,
        dark: Option<Arc<Palette>>,
    },
}

impl Palettes {
    /// No palette.
    const NONE: Self = Self::Slots {
        light: None,
        dark: None,
    };

    /// The palette for `scheme`: the locking palette, else the slot of
    /// `scheme`.
    fn active(&self, scheme: Scheme) -> Option<&Palette> {
        match self {
            Self::Lock(palette) => Some(palette),
            Self::Slots { light, dark } => match scheme {
                Scheme::Light => light.as_deref(),
                Scheme::Dark => dark.as_deref(),
            },
        }
    }
}

/// A configurable theme recipe that resolves into a [`ResolvedTheme`] for a
/// given [`ThemeContext`].
///
/// A `Theme` layers its inputs from lowest to highest precedence:
///
/// 1. Base [`Preset`] (one of the eight compiled platform presets)
/// 2. Optional live OS settings ([`SystemOverrides`], populated by
///    [`Theme::from_system`])
/// 3. Optional [`Palette`] (single or light/dark pair) and explicit accent
///    [`Color`]
/// 4. Optional [`ThemePatch`]es and post-resolve transform closures
///
/// Nothing is resolved until you call [`resolve`](Self::resolve) or
/// [`resolve_current`](Self::resolve_current). Start from
/// [`Theme::from_system`], [`Theme::from_system_or_default`],
/// [`Theme::preset`], [`Theme::for_current_platform`], or (with the `toml`
/// feature) `Theme::from_toml`.
#[derive(Clone)]
pub struct Theme {
    preset: Preset,
    name: Option<Arc<str>>,
    context: ThemeContext,
    system: Option<Arc<SystemOverrides>>,
    palettes: Palettes,
    accent: Option<Color>,
    preserve_palette_in_high_contrast: bool,
    patches: Vec<ThemePatch>,
    transforms: Vec<Transform>,
}

impl std::fmt::Debug for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Theme")
            .field("preset", &self.preset)
            .field("name", &self.name)
            .field("context", &self.context)
            .field("system", &self.system)
            .field("palettes", &self.palettes)
            .field("accent", &self.accent)
            .field(
                "preserve_palette_in_high_contrast",
                &self.preserve_palette_in_high_contrast,
            )
            .field("patches", &self.patches)
            .field("transforms", &self.transforms.len())
            .finish()
    }
}

impl Theme {
    /// The theme of `preset`, for the default context, without system
    /// settings, name, palette, accent, patch or transform.
    #[must_use]
    pub fn preset(preset: Preset) -> Self {
        Self {
            preset,
            name: None,
            context: ThemeContext::default(),
            system: None,
            palettes: Palettes::NONE,
            accent: None,
            preserve_palette_in_high_contrast: false,
            patches: Vec::new(),
            transforms: Vec::new(),
        }
    }

    /// The theme of the platform's preset ([`Preset::detect`]), as
    /// [`preset`](Self::preset) makes it.
    #[must_use]
    pub fn for_current_platform() -> Self {
        Self::preset(Preset::detect())
    }

    /// Read the running OS's theme and lay it over the platform's preset.
    ///
    /// Uses the platform reader for the running environment: KDE Plasma
    /// (`kde`), GNOME and Budgie (`portal`), macOS (`macos`), or Windows
    /// (`windows`). On other Linux desktops, and on GNOME and Budgie without
    /// the `portal` feature, which [`diagnostics`](Self::diagnostics) then
    /// reports, returns the `adwaita` preset with the detected light/dark
    /// scheme and reduced-motion preference, and on Cinnamon, MATE and Xfce
    /// at the text scale of their own settings; LXQt has none that enlarges
    /// its programs' text. None of these four has a setting for high
    /// contrast.
    ///
    /// The returned theme carries the OS's [`ThemeContext`] (readable via
    /// [`context`](Self::context)), the live [`SystemOverrides`] (readable via
    /// [`system_overrides`](Self::system_overrides)), and any non-fatal reader
    /// fallbacks (readable via [`diagnostics`](Self::diagnostics)).
    ///
    /// # Errors
    ///
    /// Returns [`Error::FeatureDisabled`] when the platform's reader feature
    /// is disabled (on GNOME and Budgie the preset instead, as above),
    /// [`Error::PlatformUnsupported`] on operating systems
    /// without a reader and below macOS 11, or [`Error::ReaderFailed`] when
    /// the reader fails.
    pub fn from_system() -> Result<Self, Error> {
        Self::from_read(Self::read_system_cached(Preset::detect()), None)
    }

    /// Like [`from_system`](Self::from_system), but lays the OS's live
    /// settings over `preset` instead of the detected platform preset.
    ///
    /// On macOS and Windows, if `preset` belongs to one of that platform's
    /// visual generations, [`diagnostics`](Self::diagnostics) reports any
    /// mismatch between the running OS version and `preset`'s verified range.
    ///
    /// # Errors
    ///
    /// Same as [`from_system`](Self::from_system).
    pub fn from_system_with_preset(preset: Preset) -> Result<Self, Error> {
        Self::from_read(
            Self::read_system_cached(Preset::detect()),
            Some((preset, pinned_version_diagnostic(preset))),
        )
    }

    /// [`read_system`](Self::read_system) through
    /// [`read_cached`](Self::read_cached) into the process-wide cache.
    fn read_system_cached(detected: Preset) -> Result<SystemRead, Error> {
        Self::read_cached(crate::detect::system(), || Self::read_system(detected))
    }

    /// `read`, whose context fills `detection`'s cache of
    /// [`crate::detect::accessibility_preferences`] where the read succeeds
    /// ([`crate::detect::accessibility_from_context`]), as 0.7.2's
    /// `SystemTheme::from_system` filled it (`read_through_pipeline`): a
    /// later `accessibility_preferences()` does not run the reader again. The
    /// same read fills the cache of [`crate::detect::prefers_reduced_motion`]
    /// with the block's `reduce_motion`, so the two agree. A read a cache was
    /// invalidated or filled during is not stored in it.
    fn read_cached(
        detection: &crate::detect::DetectionContext,
        read: impl FnOnce() -> Result<SystemRead, Error>,
    ) -> Result<SystemRead, Error> {
        let fill = detection.begin_reader_accessibility();
        let motion_fill = detection.begin_reduced_motion();
        let read = read();
        if let Ok(read) = &read {
            let context = match read {
                SystemRead::Snapshot(snapshot) => &snapshot.context,
                SystemRead::PresetOnly(_, context) => context,
            };
            let accessibility = crate::detect::accessibility_from_context(context);
            detection.store_reduced_motion(motion_fill, accessibility.reduce_motion);
            detection.store_reader_accessibility(fill, accessibility);
        }
        read
    }

    /// The theme [`from_system`](Self::from_system) reads, else, where that
    /// fails, [`for_current_platform`](Self::for_current_platform)'s.
    #[must_use]
    pub fn from_system_or_default() -> Self {
        Self::from_system().unwrap_or_else(|_| Self::for_current_platform())
    }

    /// The theme of `read`, a reader's snapshot or the preset alone; `read`'s
    /// error where it failed. Where `pin` gives a preset
    /// ([`from_system_with_preset`](Self::from_system_with_preset)), that
    /// preset stands in place of the read's, and the OS-version diagnostic
    /// `pin` gives for it in place of the reader's, which is made for the
    /// read's preset.
    fn from_read(
        read: Result<SystemRead, Error>,
        pin: Option<(Preset, Option<DiagnosticEntry>)>,
    ) -> Result<Self, Error> {
        match read? {
            SystemRead::Snapshot(snapshot) => {
                let SystemSnapshot {
                    preset,
                    context,
                    mut overrides,
                } = *snapshot;
                let preset = match pin {
                    Some((pinned, version_diagnostic)) => {
                        overrides
                            .diagnostics
                            .retain(|entry| entry.source != OS_VERSION_SOURCE);
                        overrides.diagnostics.extend(version_diagnostic);
                        pinned
                    }
                    None => preset,
                };
                Ok(Self::preset(preset)
                    .with_context(context)
                    .with_system_overrides(overrides))
            }
            SystemRead::PresetOnly(read_preset, context) => {
                Ok(Self::preset(pin.map_or(read_preset, |(pinned, _)| pinned))
                    .with_context(context))
            }
        }
    }

    /// The system's settings, read by the reader of `detected`, the
    /// platform's preset: for `kde-breeze` and `adwaita` the reader of the
    /// desktop [`read_desktop`](Self::read_desktop) chooses; macOS' for
    /// `macos-monterey`, `macos-tahoe` and `macos-golden-gate`; Windows' for
    /// `windows-11`. The other platforms' readers are not written yet (plan,
    /// M2): `PlatformUnsupported`.
    ///
    /// Both desktop presets are read by the refined desktop, the one
    /// [`Preset::detect`] takes too (`refined_linux_desktop_sync`, which
    /// asks the portal's backend where `XDG_CURRENT_DESKTOP` names none, as
    /// 0.7.2's `select_reader` did), so the reader is the detected preset's
    /// whether or not the desktop cache was filled before.
    fn read_system(detected: Preset) -> Result<SystemRead, Error> {
        match detected {
            Preset::KdeBreeze | Preset::Adwaita => Self::read_desktop(),
            Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate => {
                Self::read_macos().map(SystemRead::from)
            }
            Preset::Windows11 => Self::read_windows().map(SystemRead::from),
            _ => Err(Error::PlatformUnsupported {
                platform: std::env::consts::OS,
            }),
        }
    }

    /// The read of a desktop whose preset is `kde-breeze` or `adwaita`: on
    /// Linux, by the desktop 0.7.2's pipeline refines
    /// (`refined_linux_desktop`, which asks the portal's backend where
    /// `XDG_CURRENT_DESKTOP` names none), as
    /// [`read_linux_desktop`](Self::read_linux_desktop) chooses; elsewhere
    /// the GNOME reader's error.
    fn read_desktop() -> Result<SystemRead, Error> {
        #[cfg(target_os = "linux")]
        {
            Self::read_linux_desktop(
                crate::detect::system().refined_linux_desktop(),
                Self::read_gnome,
                Self::read_kde,
                super::reader::readerless::read,
            )
        }
        #[cfg(not(target_os = "linux"))]
        {
            Self::read_gnome().map(SystemRead::from)
        }
    }

    /// The read on the refined Linux desktop `refined`, by 0.7.2's choice of
    /// reader (`pipeline::linux_reader_kind`): `gnome` on GNOME and Budgie;
    /// `kde` on KDE, with the portal's accent (`true`) unless `kdeglobals`
    /// alone named the desktop (`by_kdeglobals`: no portal backend answered,
    /// so an accent read would ask a portal that is not KDE's, or wait out a
    /// second deadline); and on every other desktop no reader, the `adwaita`
    /// preset alone in the context `readerless` gives for it
    /// (`reader::readerless::read`). Where `readerless` also says that a
    /// setting was not taken, that diagnostic stands alone in the system's
    /// settings, which is where a theme reports it.
    #[cfg(target_os = "linux")]
    fn read_linux_desktop(
        refined: crate::detect::RefinedDesktop,
        gnome: impl FnOnce() -> Result<SystemSnapshot, Error>,
        kde: impl FnOnce(bool) -> Result<SystemSnapshot, Error>,
        readerless: impl FnOnce(crate::detect::LinuxDesktop) -> (ThemeContext, Option<DiagnosticEntry>),
    ) -> Result<SystemRead, Error> {
        use crate::detect::LinuxDesktop;
        match refined.desktop {
            LinuxDesktop::Gnome | LinuxDesktop::Budgie => gnome().map(SystemRead::from),
            LinuxDesktop::Kde => kde(!refined.by_kdeglobals).map(SystemRead::from),
            desktop => Ok(match readerless(desktop) {
                (context, None) => SystemRead::PresetOnly(Preset::Adwaita, context),
                (context, Some(diagnostic)) => {
                    let overrides = SystemOverrides {
                        diagnostics: vec![diagnostic],
                        ..SystemOverrides::default()
                    };
                    SystemSnapshot::new(Preset::Adwaita, context, overrides).into()
                }
            }),
        }
    }

    /// The GNOME reader's snapshot (`reader::portal::read`): on Linux with
    /// the `portal` feature; on Linux without it the `adwaita` preset in the
    /// context read without a reader (`reader::readerless::read`), with a
    /// diagnostic that says so; `PlatformUnsupported` elsewhere.
    fn read_gnome() -> Result<SystemSnapshot, Error> {
        #[cfg(all(target_os = "linux", feature = "portal"))]
        {
            super::reader::portal::read()
        }
        #[cfg(all(target_os = "linux", not(feature = "portal")))]
        {
            let (context, not_taken) =
                super::reader::readerless::read(crate::detect::LinuxDesktop::Gnome);
            let disabled = DiagnosticEntry::new(
                "portal",
                "the `portal` feature is disabled: GNOME's settings are not read, and the \
                 theme is the adwaita preset's own"
                    .to_owned(),
            );
            let overrides = SystemOverrides {
                diagnostics: std::iter::once(disabled).chain(not_taken).collect(),
                ..SystemOverrides::default()
            };
            Ok(SystemSnapshot::new(Preset::Adwaita, context, overrides))
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(Error::PlatformUnsupported {
                platform: std::env::consts::OS,
            })
        }
    }

    /// The KDE reader's snapshot (`reader::kde::read`), with the portal's
    /// accent where `with_portal_accent`: with the `kde` feature;
    /// `FeatureDisabled` without it.
    #[cfg(target_os = "linux")]
    #[cfg_attr(not(feature = "kde"), allow(unused_variables))]
    fn read_kde(with_portal_accent: bool) -> Result<SystemSnapshot, Error> {
        #[cfg(feature = "kde")]
        {
            super::reader::kde::read(with_portal_accent)
        }
        #[cfg(not(feature = "kde"))]
        {
            Err(Error::FeatureDisabled {
                feature: "kde",
                needed_for: "reading the KDE desktop's settings",
            })
        }
    }

    /// The macOS reader's snapshot (`reader::macos::read`): on macOS with
    /// the `macos` feature; `FeatureDisabled` on macOS without it,
    /// `PlatformUnsupported` below macOS 11 and elsewhere.
    fn read_macos() -> Result<SystemSnapshot, Error> {
        #[cfg(all(target_os = "macos", feature = "macos"))]
        {
            super::reader::macos::read()
        }
        #[cfg(all(target_os = "macos", not(feature = "macos")))]
        {
            Err(Error::FeatureDisabled {
                feature: "macos",
                needed_for: "reading the macOS settings",
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            Err(Error::PlatformUnsupported {
                platform: std::env::consts::OS,
            })
        }
    }

    /// The Windows reader's snapshot (`reader::windows::read`): on Windows
    /// with the `windows` feature; `FeatureDisabled` on Windows without it,
    /// `PlatformUnsupported` elsewhere.
    fn read_windows() -> Result<SystemSnapshot, Error> {
        #[cfg(all(target_os = "windows", feature = "windows"))]
        {
            super::reader::windows::read()
        }
        #[cfg(all(target_os = "windows", not(feature = "windows")))]
        {
            Err(Error::FeatureDisabled {
                feature: "windows",
                needed_for: "reading the Windows settings",
            })
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(Error::PlatformUnsupported {
                platform: std::env::consts::OS,
            })
        }
    }

    /// This theme with the explicit display name `name`, which names every
    /// resolved theme.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<Arc<str>>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The context [`resolve_current`](Self::resolve_current) resolves for.
    #[must_use]
    pub fn context(&self) -> &ThemeContext {
        &self.context
    }

    /// This theme with `ctx` as its context.
    #[must_use]
    pub fn with_context(mut self, ctx: ThemeContext) -> Self {
        self.context = ctx;
        self
    }

    /// The system's settings, where given.
    #[must_use]
    pub fn system_overrides(&self) -> Option<&SystemOverrides> {
        self.system.as_deref()
    }

    /// This theme with the system's settings `overrides`.
    #[must_use]
    pub fn with_system_overrides(mut self, overrides: SystemOverrides) -> Self {
        self.system = Some(Arc::new(overrides));
        self
    }

    /// This theme with the palette `palette`, which locks the effective
    /// scheme to the palette's own. It replaces the palettes of
    /// [`with_palettes`](Self::with_palettes) and
    /// [`with_palette_for`](Self::with_palette_for).
    #[must_use]
    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palettes = Palettes::Lock(Arc::new(palette));
        self
    }

    /// This theme with the palette `light` for the light scheme and `dark`
    /// for the dark one, which follow the context's scheme. It replaces the
    /// palette of [`with_palette`](Self::with_palette).
    #[must_use]
    pub fn with_palettes(mut self, light: Palette, dark: Palette) -> Self {
        self.palettes = Palettes::Slots {
            light: Some(Arc::new(light)),
            dark: Some(Arc::new(dark)),
        };
        self
    }

    /// This theme with the palette `palette` for `scheme`, the other
    /// scheme's palette kept where [`with_palettes`](Self::with_palettes) or
    /// this method gave one. It replaces the palette of
    /// [`with_palette`](Self::with_palette).
    #[must_use]
    pub fn with_palette_for(mut self, scheme: Scheme, palette: Palette) -> Self {
        let (mut light, mut dark) = match self.palettes {
            Palettes::Lock(_) => (None, None),
            Palettes::Slots { light, dark } => (light, dark),
        };
        let palette = Some(Arc::new(palette));
        match scheme {
            Scheme::Light => light = palette,
            Scheme::Dark => dark = palette,
        }
        self.palettes = Palettes::Slots { light, dark };
        self
    }

    /// Control whether a custom [`Palette`] or explicit accent stays active
    /// when resolving for [`Contrast::High`].
    ///
    /// By default (`false`), requesting `Contrast::High` suspends any palette
    /// and explicit accent where the preset or the OS supplies high-contrast
    /// colours for the context's scheme, so the accessibility colours win;
    /// where neither does, the palette and accent stay and the nearest
    /// available contrast level below `High` is resolved with them. Pass
    /// `true` to keep the palette and accent under `Contrast::High` as well:
    /// `High` is then resolved with them where it is available for the
    /// effective scheme.
    #[must_use]
    pub fn preserve_palette_in_high_contrast(mut self, preserve: bool) -> Self {
        self.preserve_palette_in_high_contrast = preserve;
        self
    }

    /// This theme with the explicit accent `accent`, layered over any
    /// palette's accent and recolouring the preset using its platform's own
    /// accent derivation rules.
    #[must_use]
    pub fn with_accent(mut self, accent: Color) -> Self {
        self.accent = Some(accent);
        self
    }

    /// This theme with `patch` applied onto every resolved theme, after any
    /// earlier patches and before transforms (see
    /// [`ResolvedTheme::apply_patch`]).
    #[must_use]
    pub fn with_patch(mut self, patch: ThemePatch) -> Self {
        self.patches.push(patch);
        self
    }

    /// This theme with `f` run on every resolved theme, after all patches and
    /// earlier transforms.
    #[must_use]
    pub fn with_transform(
        mut self,
        f: impl Fn(&mut ResolvedTheme) + Send + Sync + 'static,
    ) -> Self {
        self.transforms.push(Arc::new(f));
        self
    }

    /// The preset.
    #[must_use]
    pub fn preset_id(&self) -> Preset {
        self.preset
    }

    /// The non-fatal fallbacks the reader reported with the system's
    /// settings; empty where the theme has none.
    #[must_use]
    pub fn diagnostics(&self) -> &[DiagnosticEntry] {
        self.system
            .as_deref()
            .map_or(&[], |system| system.diagnostics.as_slice())
    }

    /// Resolve this theme for `ctx`:
    ///
    /// 1. Compute the effective [`ThemeContext`] and active [`Palette`].
    /// 2. Build the base [`ResolvedTheme`] from the preset, system overrides,
    ///    palette, and accent.
    /// 3. Apply each [`ThemePatch`] in insertion order.
    /// 4. Run each transform closure in insertion order.
    ///
    /// The resolved theme's `name` is the explicit name (`with_name`), else
    /// the active palette's name, else the system theme name (when the
    /// effective scheme matches the one read from the OS), else the preset's
    /// display name.
    #[must_use]
    pub fn resolve(&self, ctx: &ThemeContext) -> ResolvedTheme {
        let (effective, inputs) = self.effective_inputs(ctx);
        let scheme = effective.scheme;
        let mut resolved = build(self.preset, effective.clone(), &inputs);
        resolved.context = effective;
        resolved.name = self
            .name
            .clone()
            .or_else(|| inputs.palette.map(|palette| palette.name.clone()))
            .or_else(|| {
                inputs
                    .system
                    .filter(|system| system.scheme.is_none_or(|s| s == scheme))
                    .and_then(|system| system.theme_name.clone())
            })
            .unwrap_or_else(|| Arc::from(self.preset.display_name()));
        for patch in &self.patches {
            resolved.apply_patch(patch);
        }
        for transform in &self.transforms {
            transform(&mut resolved);
        }
        resolved
    }

    /// Resolution step 1 (spec §6): the effective context for `ctx` and the
    /// inputs the preset's builder gets.
    ///
    /// The text scale is the one the context applies
    /// ([`ThemeContext::x11_font_text_scale`]), sanitized (clamped to
    /// `0.5..=4.0`, 1.0 where it is not finite); what the X11 font size holds
    /// is none once it is taken out of the scale, so that the effective
    /// context resolves to the same scale again. A contrast level is available for a scheme where the
    /// preset defines it ([`contrast_levels`]) or the system's settings carry
    /// colours for that scheme and level (an entry of `color_schemes` that
    /// states at least one colour, [`OsColors::states_a_colour`]). Where
    /// `High` is requested and available for `ctx.scheme`, and the theme does
    /// not [preserve](Self::preserve_palette_in_high_contrast) its palette, no
    /// palette and no explicit accent are passed on. Otherwise the active
    /// palette (the locking one, else the slot of the context's scheme) sets
    /// the effective scheme to its own. The effective contrast is the
    /// requested level where it is available for the effective scheme, else
    /// the nearest level below it that is available for the effective
    /// scheme; `High` meets an active palette or a passed accent only where
    /// the theme preserves them, and otherwise is not taken either.
    fn effective_inputs(&self, ctx: &ThemeContext) -> (ThemeContext, ResolveInputs<'_>) {
        let system = self.system.as_deref();
        let levels = contrast_levels(self.preset);
        let available = |scheme: Scheme, level: Contrast| {
            levels.contains(&level)
                || system
                    .and_then(|s| s.colors_for(scheme, level))
                    .is_some_and(OsColors::states_a_colour)
        };
        let mut effective = ctx.clone();
        effective.text_scale = ctx.applied_text_scale(crate::detect::session_type);
        if ctx.held_text_scale(crate::detect::session_type).is_some() {
            effective.x11_font_text_scale = None;
        }
        let requested = ctx.contrast;
        let suspended = requested == Contrast::High
            && available(ctx.scheme, Contrast::High)
            && !self.preserve_palette_in_high_contrast;
        let palette = if suspended {
            None
        } else {
            self.palettes.active(ctx.scheme)
        };
        if let Some(palette) = palette {
            effective.scheme = palette.scheme;
        }
        let accent = if suspended { None } else { self.accent };
        let high_withheld = requested == Contrast::High
            && !self.preserve_palette_in_high_contrast
            && (palette.is_some() || accent.is_some());
        effective.contrast = if !high_withheld && available(effective.scheme, requested) {
            requested
        } else {
            nearest_below(requested, |level| available(effective.scheme, level))
        };
        let inputs = ResolveInputs {
            system,
            palette,
            accent,
            requested_contrast: requested,
        };
        (effective, inputs)
    }

    /// The theme resolved for its own [`context`](Self::context).
    #[must_use]
    pub fn resolve_current(&self) -> ResolvedTheme {
        self.resolve(self.context())
    }
}

/// What a system read gives: a reader's snapshot, or, on a desktop no reader
/// reads, a preset alone in the context the system is in.
#[derive(Debug)]
enum SystemRead {
    /// A reader's snapshot.
    Snapshot(Box<SystemSnapshot>),
    /// The preset alone, with no system settings, in the context.
    // Built only on Linux, where a desktop may have no reader.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    PresetOnly(Preset, ThemeContext),
}

impl From<SystemSnapshot> for SystemRead {
    fn from(snapshot: SystemSnapshot) -> Self {
        Self::Snapshot(Box::new(snapshot))
    }
}

/// The OS-version diagnostic of `preset` pinned on the running OS
/// ([`Theme::from_system_with_preset`]): on macOS and Windows with their
/// reader's feature, the running version against `preset`'s generation where
/// `preset` is one of the platform's (`reader::macos::pinned_version_diagnostic`,
/// `reader::windows::pinned_version_diagnostic`); `None` for any other preset
/// and on every other platform.
#[cfg_attr(
    not(any(
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )),
    allow(unused_variables)
)]
fn pinned_version_diagnostic(preset: Preset) -> Option<DiagnosticEntry> {
    #[cfg(all(target_os = "macos", feature = "macos"))]
    {
        super::reader::macos::pinned_version_diagnostic(crate::macos::os_version(), preset)
    }
    #[cfg(all(target_os = "windows", feature = "windows"))]
    {
        super::reader::windows::pinned_version_diagnostic(crate::windows::os_version(), preset)
    }
    #[cfg(not(any(
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )))]
    {
        None
    }
}

/// The preset's builder run for `context` and `inputs`: for a preset whose
/// builder is not written yet (plan, M1, M2), the theme with nothing stated.
fn build(preset: Preset, context: ThemeContext, inputs: &ResolveInputs<'_>) -> ResolvedTheme {
    match preset {
        Preset::Adwaita => super::presets::adwaita::resolve(&context, inputs),
        Preset::KdeBreeze => kde::resolve(&context, inputs),
        Preset::MacosMonterey => super::presets::macos::resolve_monterey(&context, inputs),
        Preset::MacosTahoe => super::presets::macos::resolve_tahoe(&context, inputs),
        Preset::MacosGoldenGate => super::presets::macos::resolve_golden_gate(&context, inputs),
        Preset::Windows11 => super::presets::windows::resolve(&context, inputs),
        Preset::Material3 => super::presets::material::resolve(&context, inputs),
        Preset::Ios13 => super::presets::ios::resolve(&context, inputs),
    }
}

/// The contrast levels `preset`'s builder defines (spec §1, "Axis values
/// without data"), each list holding `Normal`.
fn contrast_levels(preset: Preset) -> &'static [Contrast] {
    match preset {
        Preset::Adwaita => super::presets::adwaita::CONTRAST_LEVELS,
        Preset::KdeBreeze => kde::CONTRAST_LEVELS,
        Preset::Windows11 => super::presets::windows::CONTRAST_LEVELS,
        Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate => {
            super::presets::macos::CONTRAST_LEVELS
        }
        Preset::Material3 => super::presets::material::CONTRAST_LEVELS,
        Preset::Ios13 => super::presets::ios::CONTRAST_LEVELS,
    }
}

/// The nearest level below `requested` for which `has` holds, `Normal` where
/// it holds for none above it: every preset defines `Normal`
/// ([`contrast_levels`]).
fn nearest_below(requested: Contrast, has: impl Fn(Contrast) -> bool) -> Contrast {
    match requested {
        Contrast::High if has(Contrast::Increased) => Contrast::Increased,
        Contrast::Normal | Contrast::Increased | Contrast::High => Contrast::Normal,
    }
}

/// What a platform builder resolves from besides the context: the system's
/// settings, the active palette, an explicit accent (spec §6, resolution
/// step 2) and the contrast the context asked for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ResolveInputs<'a> {
    /// The system's settings, where read.
    pub(crate) system: Option<&'a SystemOverrides>,
    /// The active palette, where there is one.
    pub(crate) palette: Option<&'a Palette>,
    /// An explicit accent.
    pub(crate) accent: Option<Color>,
    /// The contrast the context asked for, before the effective level is
    /// chosen: the accessibility preference
    /// ([`AccessibilityPreferences::high_contrast`](crate::AccessibilityPreferences::high_contrast)
    /// where it is not `Normal`).
    pub(crate) requested_contrast: Contrast,
}

/// The theme of `preset` for `context` that states nothing: every `Option`
/// `None`, every `stated` bit clear, every rule set empty over a default
/// base, `name` the preset's display name. A field the spec declares without
/// `Option` holds its type's default; the three whose types have none hold
/// what their sources state:
/// every widget's origin is
/// [`WidgetOrigin::Native`] (spec §5: `Synthesized` is only for a control
/// the platform does not have, and an unsourced property of a native control
/// is left unstated), a status colour's origin is the preset's provenance
/// (spec §4, `RoleOrigin`) and the icon set is the preset's (0.7.2's preset
/// files, `icon_set`).
///
/// Scaffolding until each preset's builder lands (plan, M1), not a theme to
/// draw with; every builder is written, so the tests alone use it.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "every preset's builder is written; the tests compare against it"
    )
)]
pub(crate) fn nothing_stated(preset: Preset, context: ThemeContext) -> ResolvedTheme {
    fn part<M>() -> RuleSet<PartStyle, super::rules::PartProp, M> {
        RuleBuilder::new(PartStyle::default()).build()
    }
    fn text<M>() -> RuleSet<TextStyle, super::rules::TextProp, M> {
        RuleBuilder::new(TextStyle::default()).build()
    }
    fn icon<M>() -> RuleSet<IconStyle, super::rules::IconProp, M> {
        RuleBuilder::new(IconStyle::default()).build()
    }
    let surface = SurfaceColors::default();
    let selection = SelectionColors::new(Color::default(), Color::default(), None, None);
    let status = |origin| StatusColors {
        fill: Color::default(),
        foreground: Color::default(),
        standalone: None,
        origin,
    };
    // Spec §4, the comment on `RoleOrigin`: `[error, warning, success, info]`.
    let [error, warning, success, info] = match preset {
        Preset::Adwaita | Preset::KdeBreeze | Preset::Windows11 => [RoleOrigin::Native; 4],
        Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate | Preset::Ios13 => {
            [RoleOrigin::SystemColor; 4]
        }
        Preset::Material3 => [
            RoleOrigin::Native,
            RoleOrigin::Harmonized,
            RoleOrigin::Harmonized,
            RoleOrigin::Harmonized,
        ],
    };
    let icon_set = preset.icon_set();
    let native = WidgetOrigin::Native;
    ResolvedTheme {
        name: Arc::from(preset.display_name()),
        preset,
        context,
        colors: ColorRoles {
            window: surface,
            view: surface,
            header: surface,
            sidebar: surface,
            card: surface,
            dialog: surface,
            popover: surface,
            tooltip: surface,
            osd: surface,
            selection,
            text_selection: selection,
            find_highlight: None,
            scrim: None,
            spelling_error: None,
            accent: AccentColors {
                fill: Color::default(),
                foreground: Color::default(),
                standalone: None,
            },
            focus_ring: Color::default(),
            caret: Color::default(),
            link: Color::default(),
            link_visited: None,
            disabled_text: Color::default(),
            shadow: Color::default(),
            disabled_opacity: f32::default(),
            error: status(error),
            warning: status(warning),
            success: status(success),
            info: status(info),
        },
        typography: Typography {
            display: None,
            title1: None,
            title2: None,
            title3: None,
            title4: None,
            headline: None,
            body: TextStyle::default(),
            callout: None,
            subheadline: None,
            caption: None,
            monospace: TextStyle::default(),
            line_height_multiplier: f32::default(),
            fallbacks: Arc::from([]),
            emoji_family: None,
            rendering: TextRendering::default(),
            composition_underline: None,
            mnemonic_underline: None,
            font_dpi: f32::default(),
            font_whole_pixels: None,
            text_metrics: None,
            mnemonic_line: None,
            mnemonic_delay_ms: None,
        },
        icons: IconThemeSpec {
            set: icon_set,
            theme: None,
            theme_explicit: bool::default(),
            sizes: IconSizes::new(None, None, None, None, None),
            follows_scheme: None,
        },
        layout: LayoutMetrics {
            widget_gap: None,
            container_margin: None,
            window_margin: None,
            section_gap: None,
            corner_radius: f32::default(),
            corner_radius_lg: f32::default(),
            border_width: f32::default(),
            border_opacity: f32::default(),
            shadow_enabled: bool::default(),
            scroll_edge_fade: None,
            scroll_chaining: None,
            overscroll: None,
            cursor_size_px: None,
            cursor_theme: None,
            popup_placement: None,
            context_menu_dismissal: None,
            overlay_dialog_placement: None,
            raster_rule: None,
        },
        timings: UiTimings {
            tooltip_show_ms: None,
            tooltip_hide_ms: None,
            tooltip_hide_per_char: None,
            tooltip_reshow_ms: None,
            tooltip_reshow_from: None,
            tooltip_reshow_delay_ms: None,
            tooltip_linger_ms: None,
            menu_linger_ms: None,
            double_click_ms: None,
            drag_threshold_px: None,
            drag_rule: None,
            double_click_distance_px: None,
            scrollbar_auto_hide_ms: None,
            menu_hover_open_ms: None,
            menu_hover_close_ms: None,
            key_repeat_delay_ms: None,
            key_repeat_interval_ms: None,
            spin_repeat_delay_ms: None,
            spin_repeat_interval_ms: None,
            row_reveal_extra_ms: None,
            long_press_clicks: None,
            tab_slide: None,
        },
        motion_tokens: MotionTokens {
            fast: None,
            standard: None,
            emphasized: None,
            spring_spatial: None,
            spring_effects: None,
            theme_change: None,
        },
        focus_ring: FocusIndicator::new(
            FocusKind::default(),
            Stroke::default(),
            Stroke::default(),
            f32::default(),
            None,
            None,
        ),
        caret: CaretSpec::default(),
        elevations: Arc::from([]),
        marks: Marks::default(),
        unstated: Unstated::default(),
        button: ButtonWidget::new(native, part(), text(), icon(), f32::default(), None),
        checkbox: CheckboxWidget::new(native, part(), icon(), text(), part(), f32::default(), None),
        radio: RadioWidget::new(native, part(), part(), text(), part(), f32::default(), None),
        scrollbar: ScrollbarWidget::new(native, part(), part(), f32::default(), bool::default()),
        list: ListWidget::new(
            native,
            part(),
            part(),
            part(),
            text(),
            part(),
            text(),
            part(),
            Color::default(),
        ),
        tree: TreeWidget::unstated(native),
        tab: TabWidget::unstated(native),
        menu: MenuWidget::unstated(native),
        menu_bar: MenuBarWidget::unstated(native),
        sidebar: SidebarWidget::unstated(native),
        toolbar: ToolbarWidget::unstated(native),
        status_bar: StatusBarWidget::unstated(native),
        tooltip: TooltipWidget::new(native, PartStyle::default(), TextStyle::default()),
        window: WindowChrome::unstated(native),
        input: InputWidget::unstated(native),
        text_area: InputWidget::unstated(native),
        link: LinkWidget::unstated(native),
        slider: SliderWidget::unstated(native),
        progress_bar: ProgressBarWidget::unstated(native),
        splitter: SplitterWidget::unstated(native),
        separator: SeparatorWidget::unstated(native),
        spinner: SpinnerWidget::unstated(native),
        popover: PopoverWidget::unstated(native),
        switch: SwitchWidget::unstated(native),
        dialog: DialogWidget::unstated(native),
        combo_box: ComboBoxWidget::unstated(native),
        segmented_control: SegmentedControlWidget::unstated(native),
        card: CardWidget::unstated(native),
        expander: ExpanderWidget::unstated(native),
        group_box: GroupBoxWidget::unstated(native),
        message: MessageWidget::unstated(native),
        tag: TagWidget::unstated(native),
        badge: BadgeWidget::unstated(native),
        breadcrumb: BreadcrumbWidget::unstated(native),
        calendar: CalendarWidget::unstated(native),
        rich_text: RichTextWidget::unstated(native),
        custom_colors: BTreeMap::new(),
        custom_metrics: BTreeMap::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::reader::{KdeColorEffects, OsSelectionColors, OsSurfaceOverrides};
    use super::*;

    #[test]
    fn names_round_trip_and_are_distinct() {
        for preset in Preset::ALL {
            assert_eq!(Preset::from_name(preset.as_str()), Some(*preset));
            let same_name = Preset::ALL
                .iter()
                .filter(|p| {
                    p.as_str() == preset.as_str() || p.display_name() == preset.display_name()
                })
                .count();
            assert_eq!(same_name, 1, "{preset:?}");
        }
        assert_eq!(Preset::from_name("kde-breeze"), Some(Preset::KdeBreeze));
        assert_eq!(Preset::KdeBreeze.display_name(), "KDE Breeze");
        assert_eq!(Preset::from_name("KDE Breeze"), None);
        assert_eq!(Preset::from_name("catppuccin-mocha"), None);
    }

    /// Each platform tag offers 0.7.2's platform presets for it, in
    /// `Preset::ALL`'s order.
    #[test]
    fn each_platform_tag_offers_its_presets() {
        use Preset::{
            Adwaita, Ios13, KdeBreeze, MacosGoldenGate, MacosMonterey, MacosTahoe, Material3,
            Windows11,
        };
        assert_eq!(
            Preset::for_platform_tag("linux-kde"),
            [Adwaita, KdeBreeze, Material3]
        );
        assert_eq!(Preset::for_platform_tag("linux"), [Adwaita, Material3]);
        assert_eq!(Preset::for_platform_tag("windows"), [Windows11, Material3]);
        assert_eq!(
            Preset::for_platform_tag("macos"),
            [MacosMonterey, MacosTahoe, MacosGoldenGate, Material3, Ios13]
        );
        assert_eq!(Preset::for_platform_tag("ios"), [Material3, Ios13]);
    }

    /// `Preset::ALL` lists the presets in declaration order, the order
    /// `list_for_platform` keeps.
    #[test]
    fn all_is_in_declaration_order() {
        use Preset::{
            Adwaita, Ios13, KdeBreeze, MacosGoldenGate, MacosMonterey, MacosTahoe, Material3,
            Windows11,
        };
        assert_eq!(
            Preset::ALL,
            [
                Adwaita,
                KdeBreeze,
                MacosMonterey,
                MacosTahoe,
                MacosGoldenGate,
                Windows11,
                Material3,
                Ios13
            ]
        );
    }

    /// On Linux the presets follow the desktop [`Preset::detect`] takes:
    /// Breeze on KDE only.
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_offers_breeze_on_kde_alone() {
        use Preset::{Adwaita, KdeBreeze, Material3};
        let expected: &[Preset] = if crate::detect::system().refined_linux_desktop_sync()
            == crate::detect::LinuxDesktop::Kde
        {
            &[Adwaita, KdeBreeze, Material3]
        } else {
            &[Adwaita, Material3]
        };
        assert_eq!(Preset::list_for_platform(), expected);
    }

    /// The platform list maps the refined desktop: Breeze where it is KDE,
    /// not where it is unknown.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_platform_list_follows_the_refined_desktop() {
        use crate::detect::LinuxDesktop;
        assert!(
            Preset::for_platform_tag(linux_platform_tag(LinuxDesktop::Kde))
                .contains(&Preset::KdeBreeze)
        );
        assert!(
            !Preset::for_platform_tag(linux_platform_tag(LinuxDesktop::Unknown))
                .contains(&Preset::KdeBreeze)
        );
        assert!(
            !Preset::for_platform_tag(linux_platform_tag(LinuxDesktop::Gnome))
                .contains(&Preset::KdeBreeze)
        );
    }

    /// Windows offers Windows 11 and Material 3.
    #[cfg(target_os = "windows")]
    #[test]
    fn windows_offers_its_presets() {
        assert_eq!(
            Preset::list_for_platform(),
            [Preset::Windows11, Preset::Material3]
        );
    }

    /// macOS offers its three generations, Material 3 and iOS.
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_offers_its_presets() {
        use Preset::{Ios13, MacosGoldenGate, MacosMonterey, MacosTahoe, Material3};
        assert_eq!(
            Preset::list_for_platform(),
            [MacosMonterey, MacosTahoe, MacosGoldenGate, Material3, Ios13]
        );
    }

    #[test]
    fn for_current_platform_is_the_detected_preset() {
        let theme = Theme::for_current_platform();
        assert_eq!(theme.preset_id(), Preset::detect());
    }

    /// The kdeglobals files of `tests/fixtures/kde/`: breeze-dark, breeze-light, custom-accent,
    /// font-rendering, high-dpi, malformed-values, minimal, missing-groups.
    #[cfg(all(target_os = "linux", feature = "kde"))]
    const KDE_KDEGLOBALS_FIXTURES: usize = 8;

    /// On every KDE fixture, the theme of the KDE reader's snapshot (`from_system`'s pure part) is
    /// the snapshot's preset with its context and settings, and resolves as that preset given
    /// them; with a preset given (`from_system_with_preset`'s), that preset, the rest unchanged.
    #[cfg(all(target_os = "linux", feature = "kde"))]
    #[test]
    fn the_theme_of_a_kde_snapshot_on_the_fixtures() -> Result<(), Box<dyn std::error::Error>> {
        use super::super::reader::kde::snapshot_from_kdeglobals;

        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/kde");
        let mut files = 0usize;
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.extension().is_none_or(|ext| ext != "ini") {
                continue;
            }
            files = files.saturating_add(1);
            let mut ini = crate::kde::create_kde_parser();
            crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(&path)?);
            let snapshot = snapshot_from_kdeglobals(&ini, None, None);
            let theme = Theme::from_read(Ok(SystemRead::from(snapshot.clone())), None)?;
            assert_eq!(theme.preset_id(), Preset::KdeBreeze, "{path:?}");
            assert_eq!(theme.context(), &snapshot.context, "{path:?}");
            assert_eq!(
                theme.system_overrides(),
                Some(&snapshot.overrides),
                "{path:?}"
            );
            assert_eq!(
                theme.diagnostics(),
                snapshot.overrides.diagnostics.as_slice(),
                "{path:?}"
            );
            let expected = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context);
            assert_eq!(theme.resolve_current(), expected, "{path:?}");
            let pinned = Theme::from_read(
                Ok(SystemRead::from(snapshot.clone())),
                Some((Preset::Adwaita, None)),
            )?;
            assert_eq!(pinned.preset_id(), Preset::Adwaita, "{path:?}");
            assert_eq!(pinned.context(), &snapshot.context, "{path:?}");
            assert_eq!(
                pinned.system_overrides(),
                Some(&snapshot.overrides),
                "{path:?}"
            );
        }
        assert_eq!(
            files, KDE_KDEGLOBALS_FIXTURES,
            "the kdeglobals files of {dir:?}"
        );
        Ok(())
    }

    /// `diagnostics` returns what the snapshot's settings carry, and nothing for a preset alone.
    #[test]
    fn diagnostics_are_the_snapshots() -> Result<(), Box<dyn std::error::Error>> {
        assert!(Theme::preset(Preset::KdeBreeze).diagnostics().is_empty());
        let entry = DiagnosticEntry::new("kde", "no colour scheme file".to_owned());
        let overrides = SystemOverrides {
            diagnostics: vec![entry.clone()],
            ..SystemOverrides::default()
        };
        let snapshot = SystemSnapshot::new(Preset::KdeBreeze, ThemeContext::dark(), overrides);
        let theme = Theme::from_read(Ok(SystemRead::from(snapshot)), None)?;
        assert_eq!(theme.diagnostics(), [entry].as_slice());
        assert_eq!(theme.context(), &ThemeContext::dark());
        Ok(())
    }

    /// A platform without a written reader, every preset but `kde-breeze` and `adwaita`, and
    /// `windows-11` on Windows and the three macOS presets on macOS, is unsupported, and both entry
    /// points' pure part passes the reader's error on.
    #[test]
    fn a_platform_without_a_reader_is_unsupported() {
        for preset in Preset::ALL.iter().filter(|p| {
            !matches!(p, Preset::KdeBreeze | Preset::Adwaita)
                && !(cfg!(target_os = "windows") && **p == Preset::Windows11)
                && !(cfg!(target_os = "macos")
                    && matches!(
                        p,
                        Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate
                    ))
        }) {
            let read = Theme::read_system(*preset);
            assert!(
                matches!(
                    read,
                    Err(Error::PlatformUnsupported { platform }) if platform == std::env::consts::OS
                ),
                "{preset:?}: {read:?}"
            );
            for pinned in [None, Some((Preset::KdeBreeze, None))] {
                let theme = Theme::from_read(Theme::read_system(*preset), pinned.clone());
                assert!(
                    matches!(theme, Err(Error::PlatformUnsupported { .. })),
                    "{preset:?}, {pinned:?}: {theme:?}"
                );
            }
        }
    }

    /// On Windows without the `windows` feature, the Windows reader is a disabled feature.
    #[cfg(all(target_os = "windows", not(feature = "windows")))]
    #[test]
    fn windows_without_its_feature_is_a_disabled_feature() {
        let read = Theme::read_system(Preset::Windows11);
        assert!(
            matches!(
                read,
                Err(Error::FeatureDisabled {
                    feature: "windows",
                    ..
                })
            ),
            "{read:?}"
        );
    }

    /// Each macOS preset is sent to the macOS reader, which off macOS and without the `macos`
    /// feature fails as `read_macos` does, and on macOS with it reads the system.
    #[test]
    fn every_macos_preset_is_read_by_the_macos_reader() {
        for preset in [
            Preset::MacosMonterey,
            Preset::MacosTahoe,
            Preset::MacosGoldenGate,
        ] {
            let read = Theme::read_system(preset);
            match Theme::read_macos() {
                Ok(_) => assert!(read.is_ok(), "{preset:?}: {read:?}"),
                Err(error) => assert_eq!(
                    read.err().map(|e| e.to_string()),
                    Some(error.to_string()),
                    "{preset:?}"
                ),
            }
        }
    }

    /// On macOS without the `macos` feature, the macOS reader is a disabled feature, for each of
    /// its presets.
    #[cfg(all(target_os = "macos", not(feature = "macos")))]
    #[test]
    fn macos_without_its_feature_is_a_disabled_feature() {
        for preset in [
            Preset::MacosMonterey,
            Preset::MacosTahoe,
            Preset::MacosGoldenGate,
        ] {
            let read = Theme::read_system(preset);
            assert!(
                matches!(
                    read,
                    Err(Error::FeatureDisabled {
                        feature: "macos",
                        ..
                    })
                ),
                "{preset:?}: {read:?}"
            );
        }
    }

    /// On Linux without the `kde` feature, the KDE desktop's reader is a disabled feature, with
    /// or without the portal's accent; the desktop is given, not read from the machine, so the
    /// result does not depend on the desktop the test runs on.
    #[cfg(all(target_os = "linux", not(feature = "kde")))]
    #[test]
    fn kde_without_its_feature_is_a_disabled_feature() {
        use crate::detect::{LinuxDesktop, RefinedDesktop};
        for by_kdeglobals in [false, true] {
            let read = Theme::read_linux_desktop(
                RefinedDesktop {
                    desktop: LinuxDesktop::Kde,
                    by_kdeglobals,
                },
                Theme::read_gnome,
                Theme::read_kde,
                |_| (ThemeContext::light(), None),
            );
            assert!(
                matches!(read, Err(Error::FeatureDisabled { feature: "kde", .. })),
                "{by_kdeglobals}: {read:?}"
            );
        }
    }

    /// On Linux without the `portal` feature, GNOME gives the `adwaita` preset with one diagnostic,
    /// which is the theme's: an error, as in 0.8.0 to 0.8.3, would leave the application without
    /// a theme, and the preset without the diagnostic would hide that no setting was read.
    #[cfg(all(target_os = "linux", not(feature = "portal")))]
    #[test]
    fn gnome_without_its_feature_is_the_preset_with_a_diagnostic()
    -> Result<(), Box<dyn std::error::Error>> {
        let theme = Theme::from_read(Theme::read_gnome().map(SystemRead::from), None)?;
        assert_eq!(theme.preset_id(), Preset::Adwaita);
        let sources: Vec<&str> = theme.diagnostics().iter().map(|d| d.source).collect();
        assert_eq!(sources, ["portal"]);
        let ctx = theme.context().clone();
        assert_eq!(
            theme.resolve(&ctx),
            Theme::preset(Preset::Adwaita).resolve(&ctx)
        );
        Ok(())
    }

    /// On Linux the reader is 0.7.2's for the desktop: the GNOME reader, which reads the portal,
    /// on GNOME and Budgie alone, the KDE reader on KDE; on every other desktop no reader runs and
    /// the theme is `adwaita` alone, with no system settings, in the readerless context.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_reader_is_chosen_by_the_desktop_as_0_7_2_chooses_it()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::detect::{LinuxDesktop, RefinedDesktop};
        use std::cell::Cell;

        let gnome_context = ThemeContext::light().with_contrast(Contrast::High);
        let readerless = ThemeContext::dark();
        let read_on = |desktop: LinuxDesktop| {
            let runs = Cell::new([0u8; 3]);
            let ran = |i: usize| {
                let mut counts = runs.get();
                if let Some(count) = counts.get_mut(i) {
                    *count = count.saturating_add(1);
                }
                runs.set(counts);
            };
            let read = Theme::read_linux_desktop(
                RefinedDesktop {
                    desktop,
                    by_kdeglobals: false,
                },
                || {
                    ran(0);
                    Ok(SystemSnapshot::new(
                        Preset::Adwaita,
                        gnome_context.clone(),
                        SystemOverrides::default(),
                    ))
                },
                |_| {
                    ran(1);
                    Ok(SystemSnapshot::new(
                        Preset::KdeBreeze,
                        ThemeContext::light(),
                        SystemOverrides::default(),
                    ))
                },
                |asked| {
                    ran(2);
                    assert_eq!(asked, desktop);
                    (readerless.clone(), None)
                },
            );
            (read, runs.get())
        };
        for desktop in [LinuxDesktop::Gnome, LinuxDesktop::Budgie] {
            let (read, runs) = read_on(desktop);
            assert_eq!(runs, [1, 0, 0], "{desktop:?}");
            let theme = Theme::from_read(read, None)?;
            assert_eq!(theme.preset_id(), Preset::Adwaita, "{desktop:?}");
            assert_eq!(theme.context(), &gnome_context, "{desktop:?}");
            assert!(theme.system_overrides().is_some(), "{desktop:?}");
        }
        let (read, runs) = read_on(LinuxDesktop::Kde);
        assert_eq!(runs, [0, 1, 0]);
        assert_eq!(Theme::from_read(read, None)?.preset_id(), Preset::KdeBreeze);
        for desktop in [
            LinuxDesktop::Xfce,
            LinuxDesktop::Cinnamon,
            LinuxDesktop::Mate,
            LinuxDesktop::LxQt,
            LinuxDesktop::Hyprland,
            LinuxDesktop::Sway,
            LinuxDesktop::River,
            LinuxDesktop::Niri,
            LinuxDesktop::Wayfire,
            LinuxDesktop::CosmicDe,
            LinuxDesktop::Unknown,
        ] {
            let (read, runs) = read_on(desktop);
            assert_eq!(runs, [0, 0, 1], "{desktop:?}");
            let theme = Theme::from_read(read, None)?;
            assert_eq!(theme.preset_id(), Preset::Adwaita, "{desktop:?}");
            assert_eq!(theme.context(), &readerless, "{desktop:?}");
            assert!(theme.system_overrides().is_none(), "{desktop:?}");
            assert!(theme.diagnostics().is_empty(), "{desktop:?}");
            assert_eq!(
                theme.resolve_current(),
                Theme::preset(Preset::Adwaita).resolve(&readerless),
                "{desktop:?}"
            );
        }
        // Without the `portal` feature the preset with the diagnostic stands on GNOME and Budgie.
        #[cfg(not(feature = "portal"))]
        {
            let read = Theme::read_linux_desktop(
                RefinedDesktop {
                    desktop: LinuxDesktop::Gnome,
                    by_kdeglobals: false,
                },
                Theme::read_gnome,
                Theme::read_kde,
                |_| (ThemeContext::light(), None),
            );
            let theme = Theme::from_read(read, None)?;
            assert_eq!(theme.preset_id(), Preset::Adwaita);
            assert_eq!(theme.diagnostics().len(), 1);
        }
        Ok(())
    }

    /// A setting of a desktop without a reader that was not taken is reported by the theme, which
    /// resolves as it does without the report, on the detected preset and on a pinned one.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_readerless_desktop_reports_what_was_not_taken() -> Result<(), Box<dyn std::error::Error>> {
        use crate::detect::{LinuxDesktop, RefinedDesktop};
        let read = || {
            Theme::read_linux_desktop(
                RefinedDesktop {
                    desktop: LinuxDesktop::Mate,
                    by_kdeglobals: false,
                },
                Theme::read_gnome,
                Theme::read_kde,
                |_| {
                    (
                        ThemeContext::dark(),
                        Some(DiagnosticEntry::new("test", "not taken".to_owned())),
                    )
                },
            )
        };
        for (pin, preset) in [
            (None, Preset::Adwaita),
            (Some((Preset::KdeBreeze, None)), Preset::KdeBreeze),
            (Some((Preset::Windows11, None)), Preset::Windows11),
            (Some((Preset::MacosTahoe, None)), Preset::MacosTahoe),
        ] {
            let theme = Theme::from_read(read(), pin)?;
            assert_eq!(theme.preset_id(), preset);
            assert_eq!(theme.context(), &ThemeContext::dark(), "{preset:?}");
            let sources: Vec<&str> = theme.diagnostics().iter().map(|d| d.source).collect();
            assert_eq!(sources, ["test"], "{preset:?}");
            assert_eq!(
                theme.resolve_current(),
                Theme::preset(preset).resolve(&ThemeContext::dark()),
                "{preset:?}"
            );
        }
        Ok(())
    }

    /// RV-C2a MF1: with `XDG_CURRENT_DESKTOP` unset, a GNOME portal backend and a `kdeglobals`
    /// file, the refinement without the portal (`Preset::detect`'s before 0.8.3) names KDE, the one that asks
    /// the portal names GNOME, and the GNOME reader runs, as 0.7.2's `select_reader` chose: on
    /// Linux both desktop presets are read by the refined desktop (`read_system`'s
    /// `read_desktop`), never by the KDE reader straight from the detection.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_gnome_portal_with_kdeglobals_reads_gnome() -> Result<(), Box<dyn std::error::Error>> {
        use crate::detect::{LinuxDesktop, refine_desktop, refine_linux_desktop};
        assert_eq!(
            refine_linux_desktop(LinuxDesktop::Unknown, None, || true),
            LinuxDesktop::Kde,
            "the case this covers: the detection without the portal names KDE"
        );
        let refined = refine_desktop(LinuxDesktop::Unknown, Some(LinuxDesktop::Gnome), || true);
        assert_eq!(refined.desktop, LinuxDesktop::Gnome);
        let read = Theme::read_linux_desktop(
            refined,
            || {
                Ok(SystemSnapshot::new(
                    Preset::Adwaita,
                    ThemeContext::light(),
                    SystemOverrides::default(),
                ))
            },
            |_| {
                Err(Error::ReaderFailed {
                    reader: "kde",
                    message: "the KDE reader must not run".to_string(),
                })
            },
            |_| (ThemeContext::dark(), None),
        )?;
        assert!(
            matches!(&read, SystemRead::Snapshot(snapshot) if snapshot.preset == Preset::Adwaita),
            "the GNOME reader's snapshot"
        );
        Ok(())
    }

    /// 0.7.2's `an_unknown_desktop_without_a_portal_answer` and its neighbours
    /// (`pipeline::linux_reader_kind`'s tests): on an unrecognised desktop with no portal answer,
    /// `kdeglobals` gets the KDE reader without the portal's accent (0.7.2's plain `KdeReader`);
    /// a KDE named by `XDG_CURRENT_DESKTOP` or by a KDE portal backend, `kdeglobals` or not, gets
    /// it with the accent (`GnomePortalKdeReader`); with neither there is no reader.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_unknown_desktop_without_a_portal_answer() -> Result<(), Box<dyn std::error::Error>> {
        use crate::detect::{LinuxDesktop, RefinedDesktop, refine_desktop};
        use std::cell::Cell;

        // The read on `refined`, and whether the KDE reader was asked for the portal's accent
        // (`None` where it did not run).
        let read_on = |refined: RefinedDesktop| {
            let accent = Cell::new(None);
            let read = Theme::read_linux_desktop(
                refined,
                || {
                    Err(Error::ReaderFailed {
                        reader: "gnome",
                        message: "the GNOME reader must not run".to_string(),
                    })
                },
                |with_portal_accent| {
                    accent.set(Some(with_portal_accent));
                    Ok(SystemSnapshot::new(
                        Preset::KdeBreeze,
                        ThemeContext::light(),
                        SystemOverrides::default(),
                    ))
                },
                |_| (ThemeContext::dark(), None),
            );
            (read, accent.get())
        };
        let (read, accent) = read_on(refine_desktop(LinuxDesktop::Unknown, None, || true));
        assert_eq!(accent, Some(false), "kdeglobals alone: no portal accent");
        assert_eq!(Theme::from_read(read, None)?.preset_id(), Preset::KdeBreeze);
        for kdeglobals in [false, true] {
            let (read, accent) = read_on(refine_desktop(
                LinuxDesktop::Unknown,
                Some(LinuxDesktop::Kde),
                || kdeglobals,
            ));
            assert_eq!(accent, Some(true), "a KDE portal backend, {kdeglobals}");
            assert_eq!(Theme::from_read(read, None)?.preset_id(), Preset::KdeBreeze);
        }
        let (_, accent) = read_on(refine_desktop(LinuxDesktop::Kde, None, || false));
        assert_eq!(accent, Some(true), "XDG_CURRENT_DESKTOP=KDE");
        let (read, accent) = read_on(refine_desktop(LinuxDesktop::Unknown, None, || false));
        assert_eq!(accent, None);
        assert!(
            matches!(read, Ok(SystemRead::PresetOnly(Preset::Adwaita, _))),
            "no reader: {read:?}"
        );
        Ok(())
    }

    /// A snapshot of `adwaita` whose context states a text scale of 1.5, standing in for any
    /// platform reader's (0.7.2's `ScaledTextReader` in `pipeline.rs`).
    fn scaled_text_read() -> Result<SystemRead, Error> {
        Ok(SystemRead::from(SystemSnapshot::new(
            Preset::Adwaita,
            ThemeContext::default().with_text_scale(1.5),
            SystemOverrides::default(),
        )))
    }

    /// How many times `detection`'s accessibility cache runs its read where nothing is cached,
    /// and the block it returns.
    fn cached_accessibility(
        detection: &crate::detect::DetectionContext,
    ) -> (u8, crate::AccessibilityPreferences) {
        let runs = std::cell::Cell::new(0u8);
        let cached = detection.reader_accessibility_with(|| {
            runs.set(runs.get().saturating_add(1));
            crate::AccessibilityPreferences::default()
        });
        (runs.get(), cached)
    }

    /// 0.7.2's `the_system_read_fills_the_accessibility_cache` (`pipeline.rs`): the system read
    /// stores the accessibility block its context states, so the cache does not run the reader
    /// again.
    #[test]
    fn the_system_read_fills_the_accessibility_cache() -> Result<(), Box<dyn std::error::Error>> {
        let detection = crate::detect::DetectionContext::new();
        let theme = Theme::from_read(Theme::read_cached(&detection, scaled_text_read), None)?;
        let (runs, cached) = cached_accessibility(&detection);
        assert_eq!(runs, 0, "the cache was empty after the system read");
        assert_eq!(
            cached,
            crate::detect::accessibility_from_context(theme.context())
        );
        assert_eq!(cached.text_scaling_factor.to_bits(), 1.5f32.to_bits());
        Ok(())
    }

    /// A system read stores the reduced motion its context states over the one cached before,
    /// so `prefers_reduced_motion` agrees with `accessibility_preferences` (backlog 1911).
    #[test]
    fn a_system_read_refreshes_the_reduced_motion_slot() -> Result<(), Box<dyn std::error::Error>> {
        let detection = crate::detect::DetectionContext::new();
        detection.store_reduced_motion(detection.begin_reduced_motion(), false);
        assert!(!detection.prefers_reduced_motion());
        Theme::read_cached(&detection, || {
            Ok(SystemRead::from(SystemSnapshot::new(
                Preset::Adwaita,
                ThemeContext::default().with_motion(crate::MotionPreference::None),
                SystemOverrides::default(),
            )))
        })?;
        assert!(detection.prefers_reduced_motion());
        assert!(detection.accessibility_preferences().reduce_motion);
        Ok(())
    }

    /// 0.7.2's `a_system_read_across_an_invalidation_leaves_the_cache_empty` (`pipeline.rs`): a
    /// read the cache is invalidated during, as a watcher does when the OS changes mid-read, is
    /// not stored.
    #[test]
    fn a_system_read_across_an_invalidation_leaves_the_cache_empty()
    -> Result<(), Box<dyn std::error::Error>> {
        let detection = crate::detect::DetectionContext::new();
        Theme::read_cached(&detection, || {
            detection.invalidate_accessibility_preferences();
            scaled_text_read()
        })?;
        let (runs, _) = cached_accessibility(&detection);
        assert_eq!(runs, 1, "a block read before the invalidation was cached");
        Ok(())
    }

    /// 0.7.2's `a_pinned_older_generation_reports_preset_older` (`pipeline.rs`): a pinned preset's
    /// OS-version diagnostic is its own generation's (spec §8), in place of the reader's, which is
    /// made for the read's preset, which an unpinned read keeps. `macos-monterey` pinned on macOS
    /// 26, whose read is `macos-tahoe` and verified, is older than the OS, and so is `macos-tahoe`
    /// on macOS 27, whose read is `macos-golden-gate` and verified; on macOS 28 the
    /// reader's `macos-golden-gate` entry gives way
    /// to `macos-monterey`'s, and to none for a preset of no generation (`adwaita`) or of the
    /// other platform; the reader's other entries stay. Windows 10 with `windows-11` pinned is
    /// newer than the OS.
    #[test]
    fn a_pinned_older_generation_reports_preset_older() -> Result<(), Box<dyn std::error::Error>> {
        use super::super::reader::{macos, os_version_diagnostic, windows};
        use crate::detect::OsVersion;

        let other = DiagnosticEntry::new("macos", "a colour was not read".to_owned());
        let entry = |message: &str| DiagnosticEntry::new("OS version", message.to_owned());
        // The macOS reader's read on `version`, with its own OS-version entry (as
        // `reader::macos::snapshot_from_settings` makes it), pinned to `preset` where given, with
        // the diagnostic `from_system_with_preset` computes for it there.
        let read_on = |version: OsVersion, pin: Option<Preset>| {
            let (generation, matched) = crate::detect::macos_generation(version);
            let overrides = SystemOverrides {
                diagnostics: std::iter::once(other.clone())
                    .chain(os_version_diagnostic(version, generation.name, matched))
                    .collect(),
                ..SystemOverrides::default()
            };
            let snapshot =
                SystemSnapshot::new(Preset::on_macos(version), ThemeContext::dark(), overrides);
            Theme::from_read(
                Ok(SystemRead::from(snapshot)),
                pin.map(|preset| (preset, macos::pinned_version_diagnostic(version, preset))),
            )
        };
        let pinned_on = |version, preset| read_on(version, Some(preset));
        let macos_26 = OsVersion::new(26, 0, 0);
        let macos_27 = OsVersion::new(27, 0, 0);
        let macos_28 = OsVersion::new(28, 0, 0);
        for (version, preset) in [
            (macos_26, Preset::MacosTahoe),
            (macos_27, Preset::MacosGoldenGate),
        ] {
            let theme = read_on(version, None)?;
            assert_eq!(theme.preset_id(), preset);
            assert_eq!(theme.diagnostics(), [other.clone()].as_slice());
        }
        assert_eq!(
            read_on(macos_28, None)?.diagnostics(),
            [
                other.clone(),
                entry("28.0.0 (macos-golden-gate, preset older than the OS)")
            ]
            .as_slice()
        );

        let theme = pinned_on(macos_26, Preset::MacosMonterey)?;
        assert_eq!(theme.preset_id(), Preset::MacosMonterey);
        assert_eq!(
            theme.diagnostics(),
            [
                other.clone(),
                entry("26.0.0 (macos-monterey, preset older than the OS)")
            ]
            .as_slice()
        );
        assert_eq!(
            pinned_on(macos_28, Preset::MacosMonterey)?.diagnostics(),
            [
                other.clone(),
                entry("28.0.0 (macos-monterey, preset older than the OS)")
            ]
            .as_slice()
        );
        assert_eq!(
            pinned_on(macos_27, Preset::MacosTahoe)?.diagnostics(),
            [
                other.clone(),
                entry("27.0.0 (macos-tahoe, preset older than the OS)")
            ]
            .as_slice()
        );
        for preset in [Preset::Adwaita, Preset::Windows11] {
            assert_eq!(
                pinned_on(macos_28, preset)?.diagnostics(),
                [other.clone()].as_slice(),
                "{preset:?}"
            );
        }
        assert_eq!(
            macos::pinned_version_diagnostic(OsVersion::new(14, 8, 9), Preset::MacosMonterey),
            None
        );
        assert_eq!(
            windows::pinned_version_diagnostic(OsVersion::new(10, 0, 19045), Preset::Windows11),
            Some(entry("10.0.19045 (windows-11, preset newer than the OS)"))
        );
        assert_eq!(
            windows::pinned_version_diagnostic(OsVersion::new(10, 0, 26200), Preset::Windows11),
            None
        );
        assert_eq!(
            windows::pinned_version_diagnostic(OsVersion::new(10, 0, 19045), Preset::MacosTahoe),
            None
        );
        Ok(())
    }

    /// Where no reader reads the desktop (on Linux neither the `kde` nor the `portal` feature, on
    /// Windows not the `windows` feature, on macOS not the `macos` feature, or another platform),
    /// `from_system_or_default` is the platform's preset alone, which resolves; off Linux
    /// `from_system` fails without a read (on Linux a desktop without a reader is the preset alone
    /// too: `the_reader_is_chosen_by_the_desktop_as_0_7_2_chooses_it`).
    #[cfg(not(any(
        all(target_os = "linux", any(feature = "kde", feature = "portal")),
        all(target_os = "windows", feature = "windows"),
        all(target_os = "macos", feature = "macos")
    )))]
    #[test]
    fn from_system_or_default_falls_back_to_the_platform_preset() {
        #[cfg(not(target_os = "linux"))]
        {
            assert!(Theme::from_system().is_err());
            assert!(Theme::from_system_with_preset(Preset::Adwaita).is_err());
        }
        let theme = Theme::from_system_or_default();
        assert_eq!(theme.preset_id(), Preset::detect());
        // on GNOME and Budgie the preset comes with the diagnostic of the disabled `portal` feature
        #[cfg(target_os = "linux")]
        let reported = matches!(
            crate::detect::system().refined_linux_desktop().desktop,
            crate::detect::LinuxDesktop::Gnome | crate::detect::LinuxDesktop::Budgie
        );
        #[cfg(not(target_os = "linux"))]
        let reported = false;
        assert_eq!(theme.system_overrides().is_some(), reported);
        assert_eq!(theme.diagnostics().len(), usize::from(reported));
        assert_eq!(theme.resolve_current().context, *theme.context());
    }

    /// A palette named `name` for `scheme`, its colours the defaults.
    fn palette(name: &str, scheme: Scheme) -> Palette {
        let c = Color::default();
        Palette::new(
            name, scheme, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c,
        )
    }

    /// The name of the palette `theme` passes to its builder for `ctx`, and
    /// the effective scheme.
    fn active(theme: &Theme, ctx: &ThemeContext) -> (Option<String>, Scheme) {
        let (effective, inputs) = theme.effective_inputs(ctx);
        (inputs.palette.map(|p| p.name.to_string()), effective.scheme)
    }

    fn named(name: &str) -> Option<String> {
        Some(name.to_owned())
    }

    #[test]
    fn a_locking_palette_sets_the_scheme_a_pair_follows_the_context() {
        let light = ThemeContext::light();
        let dark = ThemeContext::dark();
        let locked = Theme::preset(Preset::KdeBreeze).with_palette(palette("D", Scheme::Dark));
        assert_eq!(active(&locked, &light), (named("D"), Scheme::Dark));
        assert_eq!(active(&locked, &dark), (named("D"), Scheme::Dark));
        assert_eq!(locked.resolve(&light).context.scheme, Scheme::Dark);
        assert!(locked.resolve(&light).is_dark());

        let pair = Theme::preset(Preset::KdeBreeze)
            .with_palettes(palette("L", Scheme::Light), palette("D", Scheme::Dark));
        assert_eq!(active(&pair, &light), (named("L"), Scheme::Light));
        assert_eq!(active(&pair, &dark), (named("D"), Scheme::Dark));
        assert_eq!(pair.resolve(&light).context.scheme, Scheme::Light);
        assert_eq!(pair.resolve(&dark).context.scheme, Scheme::Dark);

        let one = Theme::preset(Preset::KdeBreeze)
            .with_palette_for(Scheme::Dark, palette("D", Scheme::Dark));
        assert_eq!(active(&one, &dark), (named("D"), Scheme::Dark));
        assert_eq!(active(&one, &light), (None, Scheme::Light));

        // A slot's palette sets the effective scheme to its own.
        let crossed = Theme::preset(Preset::KdeBreeze)
            .with_palette_for(Scheme::Light, palette("D", Scheme::Dark));
        assert_eq!(active(&crossed, &light), (named("D"), Scheme::Dark));
    }

    #[test]
    fn the_three_palette_methods_replace_one_another() {
        let light = ThemeContext::light();
        let dark = ThemeContext::dark();
        let base = Theme::preset(Preset::KdeBreeze);
        let lock = || palette("X", Scheme::Dark);
        let pair = || (palette("L", Scheme::Light), palette("D", Scheme::Dark));

        // `with_palettes` clears the lock.
        let (l, d) = pair();
        let t = base.clone().with_palette(lock()).with_palettes(l, d);
        assert_eq!(active(&t, &light), (named("L"), Scheme::Light));

        // `with_palette` clears both slots.
        let (l, d) = pair();
        let t = base.clone().with_palettes(l, d).with_palette(lock());
        assert_eq!(active(&t, &light), (named("X"), Scheme::Dark));
        assert_eq!(active(&t, &dark), (named("X"), Scheme::Dark));

        // `with_palette_for` clears the lock and sets one slot only.
        let t = base
            .clone()
            .with_palette(lock())
            .with_palette_for(Scheme::Dark, palette("D2", Scheme::Dark));
        assert_eq!(active(&t, &light), (None, Scheme::Light));
        assert_eq!(active(&t, &dark), (named("D2"), Scheme::Dark));

        let (l, d) = pair();
        let t = base
            .clone()
            .with_palettes(l, d)
            .with_palette_for(Scheme::Dark, palette("D2", Scheme::Dark));
        assert_eq!(active(&t, &light), (named("L"), Scheme::Light));
        assert_eq!(active(&t, &dark), (named("D2"), Scheme::Dark));

        let t = base
            .with_palette_for(Scheme::Light, palette("L2", Scheme::Light))
            .with_palette_for(Scheme::Dark, palette("D2", Scheme::Dark));
        assert_eq!(active(&t, &light), (named("L2"), Scheme::Light));
        assert_eq!(active(&t, &dark), (named("D2"), Scheme::Dark));
    }

    fn with_contrast(ctx: ThemeContext, contrast: Contrast) -> ThemeContext {
        ThemeContext { contrast, ..ctx }
    }

    /// System settings whose entry for `(scheme, contrast)` is `colors`.
    fn system_entry(scheme: Scheme, contrast: Contrast, colors: OsColors) -> SystemOverrides {
        SystemOverrides {
            color_schemes: vec![((scheme, contrast), colors)],
            ..SystemOverrides::default()
        }
    }

    /// System settings carrying colours for `(scheme, contrast)`.
    fn system_with(scheme: Scheme, contrast: Contrast) -> SystemOverrides {
        let colors = OsColors {
            accent: Some(Color::WHITE),
            ..OsColors::default()
        };
        system_entry(scheme, contrast, colors)
    }

    #[test]
    fn only_an_entry_stating_a_colour_makes_a_level_available() {
        let ctx = with_contrast(ThemeContext::light(), Contrast::High);
        let theme = Theme::preset(Preset::KdeBreeze);
        let empty = theme.clone().with_system_overrides(system_entry(
            Scheme::Light,
            Contrast::High,
            OsColors::default(),
        ));
        assert_eq!(empty.effective_inputs(&ctx).0.contrast, Contrast::Normal);
        let stated = theme
            .clone()
            .with_system_overrides(system_with(Scheme::Light, Contrast::High));
        assert_eq!(stated.effective_inputs(&ctx).0.contrast, Contrast::High);

        // The contrast scalars, the effects and an empty status array state
        // no colour.
        let effects = KdeColorEffects::new(None, None, true);
        for colors in [
            OsColors {
                kde_contrast: Some(7),
                ..OsColors::default()
            },
            OsColors {
                kde_frame_contrast: Some(0.2),
                kde_effects: Some(effects),
                ..OsColors::default()
            },
            OsColors {
                status: Some([None; 4]),
                surfaces: Some(OsSurfaceOverrides {
                    window: Some(SurfaceColors::default()),
                    ..OsSurfaceOverrides::default()
                }),
                selection: Some(OsSelectionColors::default()),
                ..OsColors::default()
            },
        ] {
            assert!(!colors.states_a_colour(), "{colors:?}");
            let t = theme.clone().with_system_overrides(system_entry(
                Scheme::Light,
                Contrast::High,
                colors,
            ));
            assert_eq!(t.effective_inputs(&ctx).0.contrast, Contrast::Normal);
        }

        // A nested colour states one.
        let c = Some(Color::WHITE);
        let surface = SurfaceColors {
            divider: c,
            ..SurfaceColors::default()
        };
        for colors in [
            OsColors {
                status: Some([None, None, None, c]),
                ..OsColors::default()
            },
            OsColors {
                surfaces: Some(OsSurfaceOverrides {
                    button: Some(surface),
                    ..OsSurfaceOverrides::default()
                }),
                ..OsColors::default()
            },
            OsColors {
                text_selection: Some(OsSelectionColors {
                    unfocused_foreground: c,
                    ..OsSelectionColors::default()
                }),
                ..OsColors::default()
            },
            OsColors {
                kde_decoration_hover: c,
                ..OsColors::default()
            },
            OsColors {
                grid: c,
                ..OsColors::default()
            },
        ] {
            assert!(colors.states_a_colour(), "{colors:?}");
            let t = theme.clone().with_system_overrides(system_entry(
                Scheme::Light,
                Contrast::High,
                colors,
            ));
            assert_eq!(t.effective_inputs(&ctx).0.contrast, Contrast::High);
        }
    }

    /// Without the level requested, the nearest level below it that is
    /// available for the effective scheme: the system's `Increased` colours
    /// make it available, with or without an accent.
    #[test]
    fn a_missing_level_falls_back_to_the_nearest_available_below() {
        let ctx = with_contrast(ThemeContext::light(), Contrast::High);
        let theme = Theme::preset(Preset::KdeBreeze);
        let increased = theme
            .clone()
            .with_system_overrides(system_with(Scheme::Light, Contrast::Increased));
        assert_eq!(
            increased.effective_inputs(&ctx).0.contrast,
            Contrast::Increased
        );
        assert_eq!(
            increased.resolve(&ctx).context.contrast,
            Contrast::Increased
        );
        let accented = increased.with_accent(Color::WHITE);
        let (effective, inputs) = accented.effective_inputs(&ctx);
        assert_eq!(effective.contrast, Contrast::Increased);
        assert_eq!(inputs.accent, Some(Color::WHITE));
        assert_eq!(theme.effective_inputs(&ctx).0.contrast, Contrast::Normal);
        assert_eq!(
            theme
                .with_accent(Color::WHITE)
                .effective_inputs(&ctx)
                .0
                .contrast,
            Contrast::Normal
        );
    }

    /// The builder resolves for the effective context, not the one asked
    /// for: a dark palette resolved for a light context gives the dark
    /// scheme's icon theme.
    #[test]
    fn the_builder_receives_the_effective_context() {
        let theme = Theme::preset(Preset::KdeBreeze);
        let dark = theme.resolve(&ThemeContext::dark()).icons.theme;
        let light = theme.resolve(&ThemeContext::light()).icons.theme;
        assert_ne!(dark, light);
        let locked = theme.with_palette(palette("D", Scheme::Dark));
        assert_eq!(locked.resolve(&ThemeContext::light()).icons.theme, dark);
    }

    #[test]
    fn every_preset_defines_the_normal_contrast() {
        for preset in Preset::ALL {
            assert!(
                contrast_levels(*preset).contains(&Contrast::Normal),
                "{preset:?}"
            );
        }
        assert_eq!(contrast_levels(Preset::KdeBreeze), &[Contrast::Normal]);
    }

    #[test]
    fn a_contrast_without_data_resolves_to_the_nearest_defined_below() {
        let holds = |levels: &'static [Contrast]| move |level| levels.contains(&level);
        assert_eq!(
            nearest_below(Contrast::High, holds(&[Contrast::Normal])),
            Contrast::Normal
        );
        assert_eq!(
            nearest_below(
                Contrast::High,
                holds(&[Contrast::Normal, Contrast::Increased])
            ),
            Contrast::Increased
        );
        assert_eq!(
            nearest_below(
                Contrast::Increased,
                holds(&[Contrast::Normal, Contrast::High])
            ),
            Contrast::Normal
        );
        let theme = Theme::preset(Preset::KdeBreeze);
        for level in [Contrast::Increased, Contrast::High] {
            let ctx = with_contrast(ThemeContext::light(), level);
            assert_eq!(theme.resolve(&ctx).context.contrast, Contrast::Normal);
        }
        // The system's colours make a level available.
        let ctx = with_contrast(ThemeContext::light(), Contrast::Increased);
        let t = theme.with_system_overrides(system_with(Scheme::Light, Contrast::Increased));
        assert_eq!(t.resolve(&ctx).context.contrast, Contrast::Increased);
    }

    #[test]
    fn high_without_high_data_keeps_the_palette_and_the_accent() {
        let ctx = with_contrast(ThemeContext::light(), Contrast::High);
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_palettes(palette("L", Scheme::Light), palette("D", Scheme::Dark))
            .with_accent(Color::WHITE);
        for t in [
            theme.clone(),
            // Colours for the other scheme do not make `High` available here.
            theme
                .clone()
                .with_system_overrides(system_with(Scheme::Dark, Contrast::High)),
        ] {
            let (effective, inputs) = t.effective_inputs(&ctx);
            assert_eq!(effective.contrast, Contrast::Normal);
            assert_eq!(inputs.palette.map(|p| &*p.name), Some("L"));
            assert_eq!(inputs.accent, Some(Color::WHITE));
            assert_eq!(t.resolve(&ctx).context.contrast, Contrast::Normal);
        }
    }

    #[test]
    fn high_with_system_high_colours_suspends_the_palette_and_the_accent() {
        let ctx = with_contrast(ThemeContext::light(), Contrast::High);
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system_with(Scheme::Light, Contrast::High))
            .with_accent(Color::WHITE);
        for t in [
            theme.clone().with_palette(palette("X", Scheme::Dark)),
            theme
                .clone()
                .with_palettes(palette("L", Scheme::Light), palette("D", Scheme::Dark)),
        ] {
            let (effective, inputs) = t.effective_inputs(&ctx);
            assert_eq!(effective.contrast, Contrast::High);
            assert_eq!(effective.scheme, Scheme::Light);
            assert_eq!(inputs.palette, None);
            assert_eq!(inputs.accent, None);
            let resolved = t.resolve(&ctx);
            assert_eq!(resolved.context.contrast, Contrast::High);
            assert_eq!(&*resolved.name, "KDE Breeze");

            let kept = t.preserve_palette_in_high_contrast(true);
            let (effective, inputs) = kept.effective_inputs(&ctx);
            assert!(inputs.palette.is_some());
            assert_eq!(inputs.accent, Some(Color::WHITE));
            // The locking palette's scheme has no `High` colours: the nearest
            // level below that is available for it.
            let want = if effective.scheme == Scheme::Light {
                Contrast::High
            } else {
                Contrast::Normal
            };
            assert_eq!(effective.contrast, want);
            assert_eq!(kept.resolve(&ctx).context.contrast, want);
        }

        // `High` not available for the context's scheme keeps the palette;
        // its scheme has the system's `High` colours, but `High` meets an
        // active palette only where the theme preserves it.
        let t = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system_with(Scheme::Dark, Contrast::High))
            .with_palette(palette("X", Scheme::Dark))
            .with_accent(Color::WHITE);
        let (effective, inputs) = t.effective_inputs(&ctx);
        assert_eq!(inputs.palette.map(|p| &*p.name), Some("X"));
        assert_eq!(inputs.accent, Some(Color::WHITE));
        assert_eq!(effective.scheme, Scheme::Dark);
        assert_eq!(effective.contrast, Contrast::Normal);
        assert_eq!(t.resolve(&ctx).context.contrast, Contrast::Normal);
    }

    #[test]
    fn high_withheld_from_a_palette_takes_the_nearest_available_level() {
        let ctx = with_contrast(ThemeContext::light(), Contrast::High);
        let mut system = system_with(Scheme::Dark, Contrast::High);
        system
            .color_schemes
            .extend(system_with(Scheme::Dark, Contrast::Increased).color_schemes);
        let t = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .with_palette(palette("X", Scheme::Dark));
        assert_eq!(t.effective_inputs(&ctx).0.contrast, Contrast::Increased);
    }

    #[test]
    fn a_preserved_palette_meets_high_where_its_scheme_has_it() {
        let ctx = with_contrast(ThemeContext::light(), Contrast::High);
        let t = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system_with(Scheme::Dark, Contrast::High))
            .with_palette(palette("X", Scheme::Dark))
            .preserve_palette_in_high_contrast(true);
        let (effective, inputs) = t.effective_inputs(&ctx);
        assert_eq!(inputs.palette.map(|p| &*p.name), Some("X"));
        assert_eq!(effective.scheme, Scheme::Dark);
        assert_eq!(effective.contrast, Contrast::High);
        assert_eq!(t.resolve(&ctx).context.contrast, Contrast::High);
    }

    #[test]
    fn the_name_follows_its_precedence() {
        let system = SystemOverrides {
            theme_name: Some(Arc::from("System")),
            ..SystemOverrides::default()
        };
        let theme = Theme::preset(Preset::KdeBreeze);
        let with_system = theme.clone().with_system_overrides(system.clone());
        let with_palette = with_system
            .clone()
            .with_palettes(palette("Pal", Scheme::Light), palette("Pal", Scheme::Dark));
        let ctx = ThemeContext::light();
        assert_eq!(
            &*with_palette.clone().with_name("Mine").resolve(&ctx).name,
            "Mine"
        );
        assert_eq!(&*with_palette.resolve(&ctx).name, "Pal");
        assert_eq!(&*with_system.resolve(&ctx).name, "System");
        assert_eq!(&*theme.resolve(&ctx).name, "KDE Breeze");
        // A system read in one scheme names no resolve in the other.
        let read_light = theme.with_system_overrides(SystemOverrides {
            scheme: Some(Scheme::Light),
            ..system
        });
        assert_eq!(&*read_light.resolve(&ctx).name, "System");
        assert_eq!(
            &*read_light.resolve(&ThemeContext::dark()).name,
            "KDE Breeze"
        );
    }

    #[test]
    fn transforms_run_in_order_after_the_name() {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_name("Mine")
            .with_transform(|t| t.name = Arc::from("First"))
            .with_transform(|t| t.name = Arc::from("Second"));
        assert_eq!(&*theme.resolve_current().name, "Second");
        let debug = format!("{theme:?}");
        assert!(debug.contains("transforms: 2"), "{debug}");
        assert!(debug.contains("Mine"), "{debug}");
    }

    fn assert_clone_debug_send_sync<T: Clone + std::fmt::Debug + Send + Sync>() {}

    #[test]
    fn theme_is_clone_debug_send_sync() {
        assert_clone_debug_send_sync::<Theme>();
    }

    #[test]
    fn resolve_sanitizes_the_text_scale() {
        let theme = Theme::preset(Preset::KdeBreeze);
        for (given, used) in [
            (f32::NAN, 1.0),
            (f32::INFINITY, 1.0),
            (f32::NEG_INFINITY, 1.0),
            (0.1, 0.5),
            (9.0, 4.0),
            (0.5, 0.5),
            (4.0, 4.0),
            (1.25, 1.25),
        ] {
            let ctx = ThemeContext {
                text_scale: given,
                ..ThemeContext::default()
            };
            let resolved = theme.resolve(&ctx);
            assert_eq!(resolved.context.text_scale, used, "{given}");
            assert_eq!(
                ThemeContext::default().with_text_scale(given).text_scale,
                used,
                "{given}"
            );
            assert_eq!(
                resolved.context,
                ThemeContext {
                    text_scale: used,
                    ..ctx
                }
            );
        }
    }

    /// Backlog 5508: the preset and the icon set of an operating system are one answer, a system
    /// the crate does not know a freedesktop one in both; each preset states that set itself.
    #[test]
    fn a_system_s_preset_and_icon_set_agree() {
        for (os, preset, set) in [
            ("linux", Preset::Adwaita, IconSet::Freedesktop),
            ("macos", Preset::MacosMonterey, IconSet::SfSymbols),
            ("windows", Preset::Windows11, IconSet::SegoeFluent),
            ("ios", Preset::Ios13, IconSet::SfSymbols),
            ("android", Preset::Material3, IconSet::Material),
            ("freebsd", Preset::Adwaita, IconSet::Freedesktop),
            ("openbsd", Preset::Adwaita, IconSet::Freedesktop),
            ("an unknown one", Preset::Adwaita, IconSet::Freedesktop),
        ] {
            assert_eq!(Preset::on_os(os), preset, "{os}");
            assert_eq!(preset.icon_set(), set, "{os}");
        }
        for preset in Preset::ALL {
            let theme = Theme::preset(*preset).resolve_current();
            assert_eq!(theme.icons.set, preset.icon_set(), "{preset:?}");
        }
        assert_eq!(
            crate::detect::system_icon_set(),
            Preset::detect().icon_set()
        );
    }

    /// Backlog 5467 and gnome.md E30: the system's tooltip delays are `windows-11`'s and its
    /// switch glyphs `adwaita`'s, over what the preset states and under a patch; no other preset
    /// takes them, and where the system states none each preset keeps its own.
    #[test]
    fn the_system_s_tooltip_delays_and_switch_glyphs_reach_their_preset() {
        let system = SystemOverrides {
            tooltip_show_ms: Some(1234),
            tooltip_reshow_delay_ms: Some(77),
            switch_state_glyphs: Some(true),
            ..SystemOverrides::default()
        };
        let read = |t: &ResolvedTheme| {
            (
                t.timings.tooltip_show_ms,
                t.timings.tooltip_reshow_delay_ms,
                t.switch.show_state_glyphs,
            )
        };
        for preset in Preset::ALL {
            let alone = read(&Theme::preset(*preset).resolve_current());
            let theme = Theme::preset(*preset).with_system_overrides(system.clone());
            let want = match preset {
                Preset::Windows11 => (Some(1234), Some(77), alone.2),
                Preset::Adwaita => (alone.0, alone.1, Some(true)),
                _ => alone,
            };
            assert_eq!(read(&theme.resolve_current()), want, "{preset:?}");
            let empty = Theme::preset(*preset).with_system_overrides(SystemOverrides::default());
            assert_eq!(read(&empty.resolve_current()), alone, "{preset:?}");
        }
        let patched = Theme::preset(Preset::Windows11)
            .with_system_overrides(system)
            .with_patch(
                ThemePatch::new()
                    .timings(crate::patch::TimingsPatch::new().tooltip_reshow_delay_ms(5)),
            )
            .resolve_current();
        // windows.md E97: the preset's own, as a switch's glyphs are GNOME's setting
        assert_eq!(read(&patched), (Some(1234), Some(5), Some(false)));
    }

    /// Backlog 5500: under the X11 backend the text scale the X11 font size holds resolves as 1.0,
    /// the text as large as without a scale and the accessibility preferences saying so; under
    /// Wayland, and where none is held, it is applied.
    #[test]
    fn a_text_scale_the_x11_font_holds_resolves_as_one_on_x11() {
        use crate::query::DisplayBackend;

        for preset in [Preset::Adwaita, Preset::KdeBreeze] {
            let theme = Theme::preset(preset);
            let size = |ctx: &ThemeContext| theme.resolve(ctx).typography.body.size_px;
            let plain = size(&ThemeContext::light());
            let scaled = size(&ThemeContext::light().with_text_scale(2.0));
            assert!(scaled > plain, "{preset:?}");
            let mut held = ThemeContext::light().with_text_scale(2.0);
            held.x11_font_text_scale = Some(2.0);
            let x11 = held.clone().with_display_backend(DisplayBackend::X11);
            let wayland = held.with_display_backend(DisplayBackend::Wayland);
            let zoomed = x11.clone().with_text_scale(4.0);
            assert_eq!(size(&x11), plain, "{preset:?}");
            assert_eq!(size(&wayland), scaled, "{preset:?}");
            assert_eq!(size(&zoomed), scaled, "{preset:?}");
            let resolved = theme.resolve(&x11);
            assert_eq!(resolved.context.text_scale, 1.0);
            assert_eq!(resolved.context.display_backend, x11.display_backend);
            // The context of a resolved theme resolves to the same scale: divided again, 1.0 would
            // be 0.5 on X11, and the zoomed 2.0 would be 1.0.
            for ctx in [&x11, &wayland, &zoomed] {
                let once = theme.resolve(ctx).context;
                assert_eq!(theme.resolve(&once).context, once, "{preset:?}");
                assert_eq!(size(&once), size(ctx), "{preset:?}");
            }
            // What was resolved on Wayland can still be told X11.
            let moved = theme.resolve(&wayland).context;
            assert_eq!(
                size(&moved.with_display_backend(DisplayBackend::X11)),
                plain,
                "{preset:?}"
            );
            let preferences = crate::detect::accessibility_from_context;
            assert_eq!(preferences(&x11).text_scaling_factor, 1.0);
            assert_eq!(preferences(&wayland).text_scaling_factor, 2.0);
        }
    }

    #[test]
    fn the_preset_and_the_context_read_back() {
        let ctx = ThemeContext::dark().with_text_scale(1.5);
        let theme = Theme::preset(Preset::Windows11).with_context(ctx.clone());
        assert_eq!(theme.preset_id(), Preset::Windows11);
        assert_eq!(theme.context(), &ctx);
        assert_eq!(theme.system_overrides(), None);
        let resolved = theme.resolve_current();
        assert_eq!(resolved.preset, Preset::Windows11);
        assert_eq!(resolved.context, ctx);
        assert!(resolved.is_dark());
        // `resolve` uses the context it is given, not the theme's.
        assert_eq!(
            theme.resolve(&ThemeContext::light()).context,
            ThemeContext::light()
        );
    }

    #[test]
    fn the_name_is_the_system_theme_name_else_the_display_name() {
        let theme = Theme::preset(Preset::KdeBreeze);
        assert_eq!(&*theme.resolve_current().name, "KDE Breeze");
        let unnamed = theme
            .clone()
            .with_system_overrides(SystemOverrides::default());
        assert_eq!(&*unnamed.resolve_current().name, "KDE Breeze");
        let system = SystemOverrides {
            theme_name: Some(Arc::from("Breeze Dark")),
            ..SystemOverrides::default()
        };
        let named = theme.clone().with_system_overrides(system.clone());
        assert_eq!(named.system_overrides(), Some(&system));
        assert_eq!(&*named.resolve_current().name, "Breeze Dark");
        // A system read in one scheme names only a resolve for that scheme.
        let read_in = |scheme| {
            theme.clone().with_system_overrides(SystemOverrides {
                scheme: Some(scheme),
                theme_name: Some(Arc::from("BreezeLight")),
                ..SystemOverrides::default()
            })
        };
        let light = read_in(Scheme::Light);
        assert_eq!(&*light.resolve(&ThemeContext::light()).name, "BreezeLight");
        assert_eq!(&*light.resolve(&ThemeContext::dark()).name, "KDE Breeze");
        let dark = read_in(Scheme::Dark);
        assert_eq!(&*dark.resolve(&ThemeContext::light()).name, "KDE Breeze");
    }

    /// The position of `preset` in declaration order, by a `match` without a
    /// wildcard: a new variant fails to compile here until it is placed.
    fn position(preset: Preset) -> usize {
        match preset {
            Preset::Adwaita => 0,
            Preset::KdeBreeze => 1,
            Preset::MacosMonterey => 2,
            Preset::MacosTahoe => 3,
            Preset::MacosGoldenGate => 4,
            Preset::Windows11 => 5,
            Preset::Material3 => 6,
            Preset::Ios13 => 7,
        }
    }

    #[test]
    fn every_preset_resolves_through_the_builder_match() {
        let positions: Vec<usize> = Preset::ALL.iter().map(|p| position(*p)).collect();
        assert_eq!(positions, (0..8).collect::<Vec<_>>());
        let ctx = ThemeContext::dark();
        for preset in Preset::ALL {
            let resolved = Theme::preset(*preset).resolve(&ctx);
            // Every preset's builder is written.
            let built = matches!(
                preset,
                Preset::KdeBreeze
                    | Preset::Adwaita
                    | Preset::Windows11
                    | Preset::MacosMonterey
                    | Preset::MacosTahoe
                    | Preset::MacosGoldenGate
                    | Preset::Material3
                    | Preset::Ios13
            );
            assert_eq!(
                resolved != nothing_stated(*preset, ctx.clone()),
                built,
                "{preset:?}"
            );
            assert_eq!(resolved.preset, *preset);
            assert_eq!(&*resolved.name, preset.display_name());
        }
    }

    /// The design ruling on the class (d) items, items 19 and 18: kde-breeze states that its busy
    /// bar's stripes move whatever the motion preference is (kde-more.md K56, K110), in the
    /// reading direction (K56; K532) and that a full-screen window has no title bar (K107);
    /// adwaita that its bar moves too (gnome.md E74) and that a full-screen window keeps its
    /// header bar (E16); windows-11 that its bar moves too (windows.md E101), and the macOS
    /// presets that their busy bar runs on under Reduce Motion (macos.md E49); no other bundled
    /// preset states any of them.
    #[test]
    fn the_busy_bar_s_motion_and_the_full_screen_title_bar_are_stated_where_read() {
        for preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let t = Theme::preset(*preset).resolve(&ctx);
                let kde = *preset == Preset::KdeBreeze;
                let gnome = *preset == Preset::Adwaita;
                let windows = *preset == Preset::Windows11;
                let macos = matches!(
                    preset,
                    Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate
                );
                assert_eq!(
                    t.progress_bar.indeterminate_ignores_motion,
                    (kde || gnome || windows || macos).then_some(true),
                    "{preset:?}"
                );
                assert_eq!(
                    t.progress_bar.indeterminate_reversed,
                    kde.then_some(false),
                    "{preset:?}"
                );
                assert_eq!(
                    t.window.fullscreen_title_bar,
                    (kde || gnome).then_some(gnome),
                    "{preset:?}"
                );
            }
        }
    }

    /// The row reveal wait is KDE's measured rule (K503), stated wherever the double-click
    /// interval and the extra are: of the bundled presets only kde-breeze states both, 400 ms
    /// (K83) and 100 ms, and so the wait, 500 ms; adwaita, windows-11 and the macOS presets state
    /// the interval alone, 400 ms (gnome.md E25) or the reader's, and 500 ms (windows.md W-31,
    /// macos.md E16), so KDE's rule reaches no other platform's theme.
    #[test]
    fn only_kde_breeze_states_the_row_reveal_wait() -> Result<(), Box<dyn std::error::Error>> {
        for preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let t = Theme::preset(*preset).resolve(&ctx);
                assert_eq!(
                    (t.timings.double_click_ms, t.timings.row_reveal_wait_ms()),
                    match preset {
                        Preset::KdeBreeze => (Some(400), Some(500)),
                        Preset::Adwaita => (Some(400), None),
                        // windows.md W-70; no wait (E42)
                        Preset::Windows11 => (Some(500), None),
                        Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate => {
                            (Some(500), None)
                        }
                        _ => (None, None),
                    },
                    "{preset:?}"
                );
            }
        }
        let overrides = SystemOverrides {
            double_click_ms: Some(250),
            ..SystemOverrides::default()
        };
        let snapshot = SystemSnapshot::new(Preset::Adwaita, ThemeContext::light(), overrides);
        let t =
            Theme::from_read(Ok(SystemRead::from(snapshot)), None)?.resolve(&ThemeContext::light());
        assert_eq!(
            (t.timings.double_click_ms, t.timings.row_reveal_wait_ms()),
            (Some(250), None)
        );
        Ok(())
    }

    /// Probes Q8 and Q10 (K522, K523, K541 to K543): the double-click distance is Qt's 5 px on
    /// KDE where `QT_DBL_CLICK_DIST` states none, which none of the kdeglobals and `kcminputrc`
    /// keys tried changes; `windows-11`'s is half of SM_CXDOUBLECLK (windows.md E131); no other
    /// bundled preset states one.
    #[test]
    fn only_kde_breeze_and_windows_state_the_double_click_distance() {
        for preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let t = Theme::preset(*preset).resolve(&ctx);
                assert_eq!(
                    t.timings.double_click_distance_px,
                    match preset {
                        Preset::KdeBreeze => Some(5.0),
                        Preset::Windows11 => Some(2.0),
                        _ => None,
                    },
                    "{preset:?}"
                );
            }
        }
    }

    #[test]
    fn the_theme_with_nothing_stated_states_nothing() {
        use crate::query::ButtonQuery;
        use crate::query::WidgetState;
        let t = nothing_stated(Preset::Material3, ThemeContext::light());
        let q = ButtonQuery::new(WidgetState::HOVER);
        assert!(t.button.body(q).stated.is_empty());
        assert!(t.button.label(q).stated.is_empty());
        assert!(t.button.icon(q).stated.is_empty());
        assert!(t.tooltip.panel.stated.is_empty());
        assert!(t.tooltip.text.stated.is_empty());
        assert!(t.typography.body.stated.is_empty());
        assert_eq!(t.typography.caption, None);
        assert_eq!(t.window.caption_layout, None);
        assert_eq!(t.button.disabled_opacity, None);
        assert_eq!(t.colors.window, SurfaceColors::default());
        assert_eq!(t.icons.theme, None);
        assert!(t.elevations.is_empty());
        assert!(t.custom_colors.is_empty());
        // The fields without `Option` and without a type default: from their sources.
        assert!(t.button.is_native() && t.list.is_native() && t.tooltip.is_native());
        assert_eq!(t.colors.error.origin, RoleOrigin::Native);
        assert_eq!(t.colors.warning.origin, RoleOrigin::Harmonized);
        assert_eq!(t.icons.set, IconSet::Material);
        let apple = nothing_stated(Preset::MacosTahoe, ThemeContext::light());
        assert_eq!(apple.colors.info.origin, RoleOrigin::SystemColor);
        assert_eq!(apple.icons.set, IconSet::SfSymbols);
    }
}
