//! OS generations: which preset carries the look of a running macOS or
//! Windows version, and how the version relates to it.

use std::fmt;

#[cfg(target_os = "linux")]
use super::LinuxDesktop;

/// Structured information about the platform's default preset.
///
/// Returned by `platform_preset_name()`. The `name` field is the
/// user-facing preset name (e.g. `"macos-monterey"`), the preset the OS-first
/// pipeline merges the platform reader's output over.
///
/// `Display` returns the user-facing name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlatformPreset {
    /// User-facing preset name (e.g. "kde-breeze", "adwaita", "macos-monterey").
    pub name: &'static str,
}

impl fmt::Display for PlatformPreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

/// How the running OS version relates to the generation of the preset the
/// pipeline merged the platform reader's output over
/// ([`SystemTheme::version_match`](crate::SystemTheme::version_match)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VersionMatch {
    /// The running version lies between the first version of the preset's
    /// generation and the newest version its values were verified on.
    Exact,
    /// The running OS is newer than any version the preset was verified on:
    /// the preset may carry an older look than the OS draws (macOS 27 under
    /// `macos-tahoe`).
    PresetOlder,
    /// The running OS predates the preset's generation: the preset carries a
    /// newer look than the OS draws (Windows 10 under `windows-11`).
    PresetNewer,
}

impl VersionMatch {
    /// A short label: `"exact"`, `"preset older than the OS"` or
    /// `"preset newer than the OS"`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::PresetOlder => "preset older than the OS",
            Self::PresetNewer => "preset newer than the OS",
        }
    }
}

impl fmt::Display for VersionMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An OS version as the generation tables compare it: macOS
/// `major.minor.patch`, Windows `10.0.build`.
#[cfg_attr(
    not(any(
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )),
    allow(dead_code)
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct OsVersion {
    pub(crate) major: u32,
    pub(crate) minor: u32,
    pub(crate) build: u32,
}

impl OsVersion {
    #[cfg_attr(
        not(any(
            all(target_os = "macos", feature = "macos"),
            all(target_os = "windows", feature = "windows")
        )),
        allow(dead_code)
    )]
    pub(crate) const fn new(major: u32, minor: u32, build: u32) -> Self {
        Self {
            major,
            minor,
            build,
        }
    }
}

impl fmt::Display for OsVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.build)
    }
}

/// One visual generation of a platform: the preset that carries its look,
/// the first OS version of that look, and the newest version its values were
/// verified on.
#[cfg_attr(
    not(any(
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )),
    allow(dead_code)
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Generation {
    pub(crate) preset: &'static str,
    pub(crate) first: OsVersion,
    pub(crate) last_verified: OsVersion,
}

/// A platform's generations, oldest first; never empty, `oldest` being a field.
#[cfg_attr(
    not(any(
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )),
    allow(dead_code)
)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct GenerationTable {
    pub(crate) oldest: Generation,
    /// The newer generations, in ascending order of `first`.
    pub(crate) newer: &'static [Generation],
    /// Every row's preset, oldest first: the names
    /// [`SystemTheme::from_system_with_preset`](crate::SystemTheme::from_system_with_preset)
    /// accepts on the platform.
    pub(crate) keys: &'static [&'static str],
}

#[cfg_attr(
    not(any(
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )),
    allow(dead_code)
)]
impl GenerationTable {
    /// The rows, oldest first.
    pub(crate) fn rows(&self) -> impl Iterator<Item = Generation> + '_ {
        std::iter::once(self.oldest).chain(self.newer.iter().copied())
    }

    /// The row whose preset is `preset`.
    pub(crate) fn row(&self, preset: &str) -> Option<Generation> {
        self.rows().find(|g| g.preset == preset)
    }
}

/// macOS. `macos-monterey`: the look from macOS 12, whose AppKit release notes
/// end the accent highlight of a clicked button (M2a Step 7, plan D8), verified
/// on 14.8.9 and 15.7.9 by the OS probe; `macos-tahoe`: Liquid Glass from 26
/// (M2a Step 1's version map), verified on 26.6.2 (`docs/evidence/os-probe/
/// 2026-10-11-run-38129819806`). Apple's generations change at a major version,
/// so [`macos_generation`] compares majors. macOS 27 refines Liquid Glass and
/// gets no row until a preset is verified on it (plan D4): it maps to
/// `macos-tahoe`, reported as [`VersionMatch::PresetOlder`].
///
/// Major version 16: early macOS 26 betas reported 16 to a binary built
/// against the macOS 15 SDK ("When built against the 15 SDK or earlier, Tahoe
/// returns 16 for compatibility with previous numbering and all existing
/// apps", <https://eclecticlight.co/2025/06/13/is-tahoe-really-macos-26-or-16/>,
/// 2025-06-13). From beta 3, `NSOperatingSystemVersion` reports 26 even for
/// such a build (that page's comments, 2025-07-28); Apple Developer Forums
/// thread 791906 reports the same for the `kern.osproductversion` sysctl
/// (<https://developer.apple.com/forums/thread/791906>). No
/// source covers what the released OS reports. If a major version 16 is ever
/// read, this table gives `macos-monterey` with [`VersionMatch::PresetOlder`]
/// (no OS probe verified 16), which `generation_tests` pins.
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
pub(crate) const MACOS_GENERATIONS: GenerationTable = GenerationTable {
    oldest: Generation {
        preset: "macos-monterey",
        first: OsVersion::new(12, 0, 0),
        last_verified: OsVersion::new(15, 0, 0),
    },
    newer: &[Generation {
        preset: "macos-tahoe",
        first: OsVersion::new(26, 0, 0),
        last_verified: OsVersion::new(26, 0, 0),
    }],
    keys: &["macos-monterey", "macos-tahoe"],
};

/// Windows. `windows-11`: the Fluent / WinUI 3 look from build 22000 (21H2;
/// M2b Step 1's version map), verified on build 26200 (25H2, the OS probe's
/// `windows-11-arm` image). Windows 10 has no preset of its own (M2b Step 7,
/// plan D9: a documented limit): it gets `windows-11`, reported as
/// [`VersionMatch::PresetNewer`].
#[cfg_attr(not(all(target_os = "windows", feature = "windows")), allow(dead_code))]
pub(crate) const WINDOWS_GENERATIONS: GenerationTable = GenerationTable {
    oldest: Generation {
        preset: "windows-11",
        first: OsVersion::new(10, 0, 22000),
        last_verified: OsVersion::new(10, 0, 26200),
    },
    newer: &[],
    keys: &["windows-11"],
};

/// How `running` relates to `row`'s generation.
#[cfg_attr(
    not(any(
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )),
    allow(dead_code)
)]
pub(crate) fn version_match(row: &Generation, running: OsVersion) -> VersionMatch {
    if running < row.first {
        VersionMatch::PresetNewer
    } else if running > row.last_verified {
        VersionMatch::PresetOlder
    } else {
        VersionMatch::Exact
    }
}

/// The generation of `running` in `table`: the newest row whose first version
/// is not newer than `running`, or the oldest row where `running` predates
/// them all; with how `running` relates to it.
#[cfg_attr(
    not(any(
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )),
    allow(dead_code)
)]
pub(crate) fn preset_for_version(
    table: &GenerationTable,
    running: OsVersion,
) -> (PlatformPreset, VersionMatch) {
    let row = table
        .newer
        .iter()
        .rev()
        .find(|g| g.first <= running)
        .copied()
        .unwrap_or(table.oldest);
    (
        PlatformPreset { name: row.preset },
        version_match(&row, running),
    )
}

/// `running` reduced to its major version, the macOS table's granularity.
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
pub(crate) fn macos_major(running: OsVersion) -> OsVersion {
    OsVersion::new(running.major, 0, 0)
}

/// The macOS generation of a running macOS version, by its major version.
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
pub(crate) fn macos_generation(running: OsVersion) -> (PlatformPreset, VersionMatch) {
    preset_for_version(&MACOS_GENERATIONS, macos_major(running))
}

/// The Windows generation of a running Windows build.
#[cfg_attr(not(all(target_os = "windows", feature = "windows")), allow(dead_code))]
pub(crate) fn windows_generation(running: OsVersion) -> (PlatformPreset, VersionMatch) {
    preset_for_version(&WINDOWS_GENERATIONS, running)
}

/// Map a Linux desktop environment to its matching platform preset.
///
/// `pipeline::select_reader` and [`platform_preset_name()`] both map the
/// refined desktop through it ([`super::refine_linux_desktop`]). For
/// `Unknown`, `select_reader` first asks the portal backend (async D-Bus,
/// with the `portal` feature) and uses its answer, KDE or GNOME, either way;
/// only where no portal backend answers does it check for `kdeglobals`.
/// [`platform_preset_name()`] cannot ask the portal: it takes the desktop a
/// system read refined, and before one only the `kdeglobals` check, so with
/// the `kde` and `portal` features the two can differ until then, in both
/// directions where a portal backend answers: a KDE backend without
/// `kdeglobals` gives `kde-breeze` in `from_system` and `adwaita` in
/// [`platform_preset_name()`], a GNOME backend with `kdeglobals` gives
/// `adwaita` in `from_system` and `kde-breeze` in [`platform_preset_name()`].
///
/// - KDE -> `PlatformPreset { name: "kde-breeze" }`
/// - All others (GNOME, XFCE, Cinnamon, MATE, LXQt, Budgie, Unknown)
///   -> `PlatformPreset { name: "adwaita" }`
#[cfg(target_os = "linux")]
pub(crate) fn linux_preset_for_de(de: LinuxDesktop) -> PlatformPreset {
    match de {
        LinuxDesktop::Kde => PlatformPreset { name: "kde-breeze" },
        _ => PlatformPreset { name: "adwaita" },
    }
}

/// Map the current platform to its matching platform preset.
///
/// The preset is the merge base in the OS-first pipeline: the platform
/// reader's output is merged over it.
///
/// - macOS -> the running version's generation: `macos-monterey` on 12 to 15,
///   `macos-tahoe` on 26 and later; `macos-monterey` without the `macos`
///   feature, which reads the version
/// - Windows -> `PlatformPreset { name: "windows-11" }`, the one Windows generation
/// - Linux KDE -> `PlatformPreset { name: "kde-breeze" }`; an unrecognised
///   desktop with a `kdeglobals` file counts as KDE (with the `kde` feature)
/// - Linux other/GNOME -> `PlatformPreset { name: "adwaita" }`
/// - Unknown platform -> `PlatformPreset { name: "adwaita" }`
///
/// On an unrecognised Linux desktop `from_system` first asks the portal
/// backend over D-Bus (with the `portal` feature) and uses its answer, KDE
/// or GNOME, either way; only where no portal backend answers does it check
/// for `kdeglobals`. This synchronous function does not ask the portal: it
/// takes the desktop the last system read (`from_system`, `from_system_async`,
/// [`AccessibilityPreferences::from_system`](crate::AccessibilityPreferences::from_system))
/// refined, until [`invalidate_caches()`](super::invalidate_caches);
/// before one it runs only the `kdeglobals` check, so with the `kde` and
/// `portal` features the two can then differ in both directions where a
/// portal backend answers: a KDE backend without `kdeglobals` gives
/// `kde-breeze` in `from_system` and `adwaita` here, a GNOME backend with
/// `kdeglobals` gives `adwaita` in `from_system` and `kde-breeze` here.
#[must_use]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn platform_preset_name() -> PlatformPreset {
    #[cfg(all(target_os = "macos", feature = "macos"))]
    {
        macos_generation(crate::macos::os_version()).0
    }
    // Without the reader feature the version cannot be read: the oldest
    // generation's preset.
    #[cfg(all(target_os = "macos", not(feature = "macos")))]
    {
        PlatformPreset {
            name: MACOS_GENERATIONS.oldest.preset,
        }
    }
    #[cfg(all(target_os = "windows", feature = "windows"))]
    {
        windows_generation(crate::windows::os_version()).0
    }
    #[cfg(all(target_os = "windows", not(feature = "windows")))]
    {
        PlatformPreset {
            name: WINDOWS_GENERATIONS.oldest.preset,
        }
    }
    #[cfg(target_os = "linux")]
    {
        linux_preset_for_de(super::system().refined_linux_desktop_sync())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        PlatformPreset { name: "adwaita" }
    }
}

/// The generation tables (M1-T1-01): pure functions of the version, tested on
/// every platform; CI's macOS and Windows legs run the readers against them.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod generation_tests {
    use super::*;

    /// The macOS preset of a running major version, as `select_reader` picks it.
    fn macos_preset_for_version(major: u32) -> &'static str {
        macos_generation(OsVersion::new(major, 0, 0)).0.name
    }

    #[test]
    fn macos_preset_follows_the_os_generation() {
        assert_eq!(macos_preset_for_version(12), "macos-monterey");
        assert_eq!(macos_preset_for_version(14), "macos-monterey");
        assert_eq!(macos_preset_for_version(15), "macos-monterey");
        assert_eq!(macos_preset_for_version(26), "macos-tahoe");
        // macOS 27 until a macos-golden-gate preset exists (D4)
        assert_eq!(macos_preset_for_version(27), "macos-tahoe");
        assert_eq!(
            macos_generation(OsVersion::new(27, 0, 1)).1,
            VersionMatch::PresetOlder
        );
        // 16: what early macOS 26 betas reported to a macOS 15 SDK build
        assert_eq!(
            macos_generation(OsVersion::new(16, 0, 0)),
            (
                PlatformPreset {
                    name: "macos-monterey"
                },
                VersionMatch::PresetOlder
            )
        );
        // An unreadable version reads as 0.0.0
        assert_eq!(
            macos_generation(OsVersion::new(0, 0, 0)),
            (
                PlatformPreset {
                    name: "macos-monterey"
                },
                VersionMatch::PresetNewer
            )
        );
    }

    #[test]
    fn macos_versions_inside_a_generation_match_exactly() {
        for v in [
            OsVersion::new(12, 0, 0),
            OsVersion::new(14, 8, 9),
            OsVersion::new(15, 7, 9),
            OsVersion::new(26, 6, 2),
        ] {
            assert_eq!(macos_generation(v).1, VersionMatch::Exact, "{v}");
        }
        // Big Sur began the look, before Monterey's change to a clicked button
        assert_eq!(
            macos_generation(OsVersion::new(11, 7, 10)),
            (
                PlatformPreset {
                    name: "macos-monterey"
                },
                VersionMatch::PresetNewer
            )
        );
    }

    #[test]
    fn windows_preset_follows_the_build() {
        // Windows 10 22H2: no preset of its own (M2b Step 7, D9)
        assert_eq!(
            windows_generation(OsVersion::new(10, 0, 19045)),
            (
                PlatformPreset { name: "windows-11" },
                VersionMatch::PresetNewer
            )
        );
        assert_eq!(
            windows_generation(OsVersion::new(10, 0, 22000)).1,
            VersionMatch::Exact
        );
        assert_eq!(
            windows_generation(OsVersion::new(10, 0, 26200)).1,
            VersionMatch::Exact
        );
        // 26H2 (26300): newer than the build the preset was verified on
        assert_eq!(
            windows_generation(OsVersion::new(10, 0, 26300)).1,
            VersionMatch::PresetOlder
        );
        // 26H1 (28000)
        assert_eq!(
            windows_generation(OsVersion::new(10, 0, 28000)),
            (
                PlatformPreset { name: "windows-11" },
                VersionMatch::PresetOlder
            )
        );
        // A failed version read gives 0.0.0
        assert_eq!(
            windows_generation(OsVersion::new(0, 0, 0)),
            (
                PlatformPreset { name: "windows-11" },
                VersionMatch::PresetNewer
            )
        );
    }

    #[test]
    fn every_table_is_ordered_and_lists_its_keys() {
        for table in [MACOS_GENERATIONS, WINDOWS_GENERATIONS] {
            let rows: Vec<Generation> = table.rows().collect();
            let keys: Vec<&str> = rows.iter().map(|g| g.preset).collect();
            assert_eq!(keys, table.keys);
            for g in &rows {
                assert!(g.first <= g.last_verified, "{}", g.preset);
            }
            for (older, newer) in rows.iter().zip(rows.iter().skip(1)) {
                assert!(
                    older.last_verified < newer.first,
                    "{} / {}",
                    older.preset,
                    newer.preset
                );
            }
        }
    }

    #[test]
    fn every_generation_is_a_bundled_preset() {
        for table in [MACOS_GENERATIONS, WINDOWS_GENERATIONS] {
            for key in table.keys {
                assert!(crate::next::Preset::from_name(key).is_some(), "{key}");
            }
        }
    }
}
