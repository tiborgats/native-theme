//! OS generations: which preset carries the look of a running macOS or
//! Windows version, and how the version relates to it.

use std::fmt;

/// The preset of an OS generation ([`preset_for_version`]). The `name` field
/// is the user-facing preset name (e.g. `"macos-monterey"`).
///
/// `Display` returns the user-facing name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlatformPreset {
    /// User-facing preset name (e.g. "kde-breeze", "adwaita", "macos-monterey").
    pub name: &'static str,
}

impl fmt::Display for PlatformPreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

/// How the running OS version relates to the generation of the preset the
/// macOS and Windows readers read over (the diagnostic
/// `reader::os_version_diagnostic` makes of it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum VersionMatch {
    /// The running version lies between the first version of the preset's
    /// generation and the newest version its values were verified on.
    Exact,
    /// The running OS is newer than any version the preset was verified on:
    /// the preset may carry an older look than the OS draws (macOS 28 under
    /// `macos-golden-gate`).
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
}

#[cfg_attr(
    not(any(
        test,
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )),
    allow(dead_code)
)]
impl GenerationTable {
    /// The rows, oldest first.
    fn rows(&self) -> impl Iterator<Item = Generation> + '_ {
        std::iter::once(self.oldest).chain(self.newer.iter().copied())
    }

    /// The row whose preset is `preset`, as 0.7.2's `GenerationTable::row`
    /// finds a pinned preset's.
    fn row(&self, preset: &str) -> Option<Generation> {
        self.rows().find(|row| row.preset == preset)
    }
}

/// macOS. `macos-monterey`: the look from macOS 12, whose AppKit release notes
/// end the accent highlight of a clicked button (M2a Step 7, plan D8), verified
/// on 14.8.9 and 15.7.9 by the OS probe; `macos-tahoe`: Liquid Glass from 26
/// (M2a Step 1's version map), verified on 26.6.2 (`docs/evidence/os-probe/
/// 2026-10-11-run-38129819806`); `macos-golden-gate`: Liquid Glass as macOS 27
/// draws it, verified on 27.0.1 (`docs/todo_v0.8.3_correct-values-facts/
/// measured/macos-rows.md`, MAC-56 to MAC-59). Apple's generations change at a
/// major version, so [`macos_generation`] compares majors. A later macOS gets
/// no row until a preset is verified on it (plan D4): it maps to
/// `macos-golden-gate`, reported as [`VersionMatch::PresetOlder`].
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
/// (no OS probe verified 16), which `generation_tests` pins. Whether the
/// system's file ([`macos_product_version`]) gives a program built against an
/// old SDK such a number too is not verified.
pub(crate) const MACOS_GENERATIONS: GenerationTable = GenerationTable {
    oldest: Generation {
        preset: "macos-monterey",
        first: OsVersion::new(12, 0, 0),
        last_verified: OsVersion::new(15, 0, 0),
    },
    newer: &[
        Generation {
            preset: "macos-tahoe",
            first: OsVersion::new(26, 0, 0),
            last_verified: OsVersion::new(26, 0, 0),
        },
        Generation {
            preset: "macos-golden-gate",
            first: OsVersion::new(27, 0, 0),
            last_verified: OsVersion::new(27, 0, 0),
        },
    ],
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

/// The version `plist`, the text of macOS' `SystemVersion.plist`, gives under
/// the key `ProductVersion`, of one to three numbers, those left out 0;
/// `None` where it holds no such key or no version under it.
#[cfg_attr(
    not(any(test, all(target_os = "macos", not(feature = "macos")))),
    allow(dead_code)
)]
fn macos_product_version(plist: &str) -> Option<OsVersion> {
    let (_, after) = plist.split_once("<key>ProductVersion</key>")?;
    let (version, _) = after
        .trim_start()
        .strip_prefix("<string>")?
        .split_once("</string>")?;
    let mut parts = version.trim().split('.').map(|part| {
        part.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| part.parse::<u32>().ok())
            .flatten()
    });
    let major = parts.next()??;
    let [minor, build] = [parts.next(), parts.next()];
    if parts.next().is_some() {
        return None;
    }
    Some(OsVersion::new(
        major,
        minor.unwrap_or(Some(0))?,
        build.unwrap_or(Some(0))?,
    ))
}

/// The running macOS version as the system's own file gives it, for a program
/// built without AppKit; `None` where the file cannot be read or gives none
/// ([`macos_product_version`]).
#[cfg(all(target_os = "macos", not(feature = "macos")))]
pub(crate) fn macos_version_of_the_system_file() -> Option<OsVersion> {
    std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist")
        .ok()
        .as_deref()
        .and_then(macos_product_version)
}

/// `running` reduced to its major version, the macOS table's granularity.
pub(crate) fn macos_major(running: OsVersion) -> OsVersion {
    OsVersion::new(running.major, 0, 0)
}

/// The macOS generation of a running macOS version, by its major version.
pub(crate) fn macos_generation(running: OsVersion) -> (PlatformPreset, VersionMatch) {
    preset_for_version(&MACOS_GENERATIONS, macos_major(running))
}

/// The Windows generation of a running Windows build.
#[cfg_attr(not(all(target_os = "windows", feature = "windows")), allow(dead_code))]
pub(crate) fn windows_generation(running: OsVersion) -> (PlatformPreset, VersionMatch) {
    preset_for_version(&WINDOWS_GENERATIONS, running)
}

/// The generation of `table` whose preset is `preset`, pinned, with how
/// `running` relates to it, as 0.7.2's `pinned_pipeline` matched the pinned
/// row; `None` where no row's preset is `preset`.
#[cfg_attr(
    not(any(
        test,
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows")
    )),
    allow(dead_code)
)]
fn pinned_generation(
    table: &GenerationTable,
    preset: &str,
    running: OsVersion,
) -> Option<(PlatformPreset, VersionMatch)> {
    let row = table.row(preset)?;
    Some((
        PlatformPreset { name: row.preset },
        version_match(&row, running),
    ))
}

/// The macOS generation whose preset is `preset`, with how a running macOS
/// version relates to it by its major version; `None` where `preset` is no
/// macOS generation's.
#[cfg_attr(
    not(any(test, all(target_os = "macos", feature = "macos"))),
    allow(dead_code)
)]
pub(crate) fn pinned_macos_generation(
    preset: &str,
    running: OsVersion,
) -> Option<(PlatformPreset, VersionMatch)> {
    pinned_generation(&MACOS_GENERATIONS, preset, macos_major(running))
}

/// The Windows generation whose preset is `preset`, with how a running
/// Windows build relates to it; `None` where `preset` is no Windows
/// generation's.
#[cfg_attr(
    not(any(test, all(target_os = "windows", feature = "windows"))),
    allow(dead_code)
)]
pub(crate) fn pinned_windows_generation(
    preset: &str,
    running: OsVersion,
) -> Option<(PlatformPreset, VersionMatch)> {
    pinned_generation(&WINDOWS_GENERATIONS, preset, running)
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
        assert_eq!(macos_preset_for_version(27), "macos-golden-gate");
        // macOS 28 until a preset is verified on it (D4)
        assert_eq!(macos_preset_for_version(28), "macos-golden-gate");
        assert_eq!(
            macos_generation(OsVersion::new(28, 0, 1)).1,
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
            OsVersion::new(27, 0, 1),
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
        // 10.16, a number no macOS 10 had, is taken as 11 is
        assert_eq!(
            macos_generation(OsVersion::new(10, 16, 0)),
            macos_generation(OsVersion::new(11, 0, 0))
        );
    }

    /// A `SystemVersion.plist` as Apple writes it, `version` its product
    /// version's element.
    fn system_version(version: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
             \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\">\n<dict>\n\
             \t<key>ProductBuildVersion</key>\n\t<string>26A434</string>\n\
             \t<key>ProductName</key>\n\t<string>macOS</string>\n\
             \t<key>ProductUserVisibleVersion</key>\n\t<string>1.2.3</string>\n\
             {version}\
             \t<key>iOSSupportVersion</key>\n\t<string>4.5</string>\n\
             </dict>\n</plist>\n"
        )
    }

    #[test]
    fn the_system_file_gives_the_product_version() {
        for (stated, want) in [
            ("27.0.1", Some(OsVersion::new(27, 0, 1))),
            ("26.0", Some(OsVersion::new(26, 0, 0))),
            ("14", Some(OsVersion::new(14, 0, 0))),
            ("", None),
            ("macOS", None),
            ("26.x", None),
            ("26.", None),
            ("+26.0", None),
            ("26.0.1.2", None),
            ("99999999999", None),
        ] {
            let element = format!("\t<key>ProductVersion</key>\n\t<string>{stated}</string>\n");
            assert_eq!(
                macos_product_version(&system_version(&element)),
                want,
                "{stated:?}"
            );
        }
        // no such key, a value of another kind, and a text that ends early
        for element in ["", "\t<key>ProductVersion</key>\n\t<integer>27</integer>\n"] {
            assert_eq!(
                macos_product_version(&system_version(element)),
                None,
                "{element:?}"
            );
        }
        assert_eq!(
            macos_product_version("<key>ProductVersion</key><string>27"),
            None
        );
    }

    /// The file this Mac has gives the version `sw_vers` gives, and the
    /// preset of it is the one detected without AppKit.
    #[cfg(all(target_os = "macos", not(feature = "macos")))]
    #[test]
    fn the_file_of_this_mac_gives_its_version() {
        let told = std::process::Command::new("sw_vers")
            .arg("-productVersion")
            .output()
            .expect("sw_vers runs");
        let told = String::from_utf8(told.stdout).expect("a version in UTF-8");
        let element = format!("<key>ProductVersion</key><string>{}</string>", told.trim());
        let told = macos_product_version(&element).expect("sw_vers gives a version");
        assert_eq!(macos_version_of_the_system_file(), Some(told));
        assert_eq!(crate::Preset::detect(), crate::Preset::on_macos(told));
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
    fn every_table_is_ordered() {
        for table in [MACOS_GENERATIONS, WINDOWS_GENERATIONS] {
            let rows: Vec<Generation> = table.rows().collect();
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
            for row in table.rows() {
                let key = row.preset;
                assert!(crate::Preset::from_name(key).is_some(), "{key}");
            }
        }
    }
}
