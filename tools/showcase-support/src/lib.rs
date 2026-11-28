//! What the gpui, iced and egui showcases share (dev-only, never published):
//! a dev-dependency of each connector, so the three read one command line,
//! check a capture of their window one way, write one layout dump, read
//! `docs/showcase-elements.toml` through one reader and show its Widget Info
//! values, rows and Copy text, its side panel's picker rows and its status
//! bar's text alike. It names no toolkit: each showcase keeps its window, its
//! pages and menus, the drawing of every panel, the rectangles its dump
//! takes and the "how" line of each Widget Info row, the one part of Widget
//! Info the list's header lets differ.
//!
//! - [`cli`]: the flags, their parser, one validator per flag with one
//!   error text, and the exit rules;
//! - [`capture`]: the capture's app id, the frame check, `--screenshot`'s
//!   capture on macOS and Windows and the Retina nudge;
//! - [`dump`]: the layout dump `--dump-layout` writes;
//! - [`elements`]: the element list, parsed once, and the order the
//!   showcases list their pages in;
//! - [`values`]: the text of what the theme leaves unstated, and a value
//!   with its swatch;
//! - [`info`]: a listed element's Widget Info rows and Copy text;
//! - [`menu`]: the menus' titles in the macOS system menu bar, and the
//!   check that AppKit holds them;
//! - [`rows`]: the preset and icon-theme pickers' rows;
//! - [`status`]: the status bar's desktop item and the labels of what a
//!   toolkit draws a theme's font family in;
//! - [`next`]: what reads the 0.8.0 model: a home's value in the text the
//!   three showcases agreed, a listed element's Widget Info, a table row's
//!   height under the text scale, the status bar's items, and the patch that
//!   states a colour at a home.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::time::Duration;

use native_theme::next::Preset;

pub mod capture;
pub mod cli;
pub mod dump;
pub mod elements;
pub mod info;
pub mod menu;
pub mod next;
pub mod rows;
pub mod status;
pub mod values;

/// The showcase a call is for, where its name or its capture script goes
/// into a text, an app id or the layout dump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The gpui connector's showcase.
    Gpui,
    /// The iced connector's showcase.
    Iced,
    /// The egui connector's showcase.
    Egui,
}

impl Kind {
    /// The showcase's name: `gpui`, `iced` or `egui`, the layout dump's
    /// `kind`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Gpui => "gpui",
            Kind::Iced => "iced",
            Kind::Egui => "egui",
        }
    }

    /// The script that captures the showcase on Linux, where `--screenshot`
    /// is refused.
    #[must_use]
    pub fn capture_script(self) -> &'static str {
        match self {
            Kind::Gpui => "scripts/generate_screenshots_gpui.sh",
            Kind::Iced => "scripts/generate_screenshots_iced.sh",
            Kind::Egui => "scripts/generate_screenshots_egui.sh",
        }
    }
}

/// The window's initial size, 1280 × 720 logical pixels: the maintainer's
/// default for every showcase, which the screenshots are taken at. The
/// model states no window size. Each showcase builds its toolkit-typed
/// `WINDOW_SIZE` from it, so one number holds the three, and the frame check
/// ([`capture::check_frame_capture`]) measures a capture against it.
pub const WINDOW_SIZE_PX: (u32, u32) = (1280, 720);

/// How long a new Widget Info choice must stay the choice before it is
/// shown. The model states no such value: its `tooltip.show_delay_ms` is how
/// long a tooltip waits, and Widget Info is not a tooltip. The gpui
/// showcase's (`connectors/native-theme-gpui/examples/showcase-gpui/info/registry.rs`,
/// `INFO_SETTLE`), which the iced and egui showcases take from here.
pub const INFO_SETTLE: Duration = Duration::from_millis(250);

/// How long a showcase's window and its layout dump are waited for before
/// the run that waits gives them up: 20 s, the time the capture scripts wait
/// for a showcase's window and its dump (`scripts/capture_window.sh`,
/// `SHOWCASE_WINDOW_TIMEOUT`), which `the_capture_wait_is_the_scripts` holds.
/// The Windows capture's window finder ([`capture::FrameCapture::poll`]),
/// the iced and egui showcases' `--dump-layout` and the gpui showcase's dump
/// readings wait as long. The showcases' own bound; the model states none.
pub const CAPTURE_WAIT: Duration = Duration::from_secs(20);

/// A dialog's padding on a side the theme's `dialog.border.padding` leaves
/// unstated, inside the dialog's border line: gpui-component's `Dialog`'s
/// own, `Edges::all(px(16.))`, which each stated side replaces
/// (gpui-component 0.10.0 `src/dialog/dialog.rs:697-709`), and which the gpui
/// showcase's dialogs keep. The iced and egui showcases pad their dialogs
/// so, as the shared chrome looks like gpui's; the model states no such
/// default.
/// Logical pixels, not a rem multiple: text scale leaves it alone.
pub const DIALOG_PADDING_PX: f32 = 16.0;

/// The presets meant for the platform this runs on, in [`Preset::ALL`]'s
/// order: 0.7.2's `Theme::list_presets_for_platform` filter
/// (`native-theme/src/presets.rs`, the platform tags of its `PRESET_INFOS`
/// and its `detect_platform`) without the community presets, whose colours
/// are palettes in the 0.8.0 model. A preset is offered where the
/// platform's tag starts with one of its tags, or everywhere where it has
/// none (Material 3). The tag is the target OS's, and on Linux `linux-kde`
/// where the desktop read at run time
/// ([`native_theme::detect::detect_linux_desktop`]) is KDE.
#[must_use]
pub fn platform_presets() -> Vec<Preset> {
    presets_for_tag(platform_tag())
}

/// [`platform_presets`] for the platform tag `tag` (`linux-kde`, `linux`,
/// `windows`, `macos` or `ios`).
fn presets_for_tag(tag: &str) -> Vec<Preset> {
    Preset::ALL
        .iter()
        .copied()
        .filter(|preset| {
            preset_platforms(*preset).is_some_and(|platforms| {
                platforms.is_empty() || platforms.iter().any(|p| tag.starts_with(p))
            })
        })
        .collect()
}

/// A preset's platform tags in 0.7.2's `PRESET_INFOS`; `None` for a preset
/// that table does not have, which is offered nowhere.
fn preset_platforms(preset: Preset) -> Option<&'static [&'static str]> {
    match preset {
        Preset::KdeBreeze => Some(&["linux-kde"]),
        Preset::Adwaita => Some(&["linux"]),
        Preset::Windows11 => Some(&["windows"]),
        Preset::MacosMonterey | Preset::MacosTahoe => Some(&["macos"]),
        Preset::Material3 => Some(&[]),
        Preset::Ios13 => Some(&["macos", "ios"]),
        _ => None,
    }
}

/// The platform's tag, as 0.7.2's `detect_platform` gives it.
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
        if native_theme::detect::detect_linux_desktop() == native_theme::detect::LinuxDesktop::Kde {
            "linux-kde"
        } else {
            "linux"
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Each platform tag offers 0.7.2's platform presets for it, in
    /// `Preset::ALL`'s order.
    #[test]
    fn each_platform_tag_offers_its_presets() {
        use Preset::{Adwaita, Ios13, KdeBreeze, MacosMonterey, MacosTahoe, Material3, Windows11};
        assert_eq!(
            presets_for_tag("linux-kde"),
            [Adwaita, KdeBreeze, Material3]
        );
        assert_eq!(presets_for_tag("linux"), [Adwaita, Material3]);
        assert_eq!(presets_for_tag("windows"), [Windows11, Material3]);
        assert_eq!(
            presets_for_tag("macos"),
            [MacosMonterey, MacosTahoe, Material3, Ios13]
        );
        assert_eq!(presets_for_tag("ios"), [Material3, Ios13]);
    }

    /// On Linux the presets follow the desktop: Breeze on KDE only.
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_offers_breeze_on_kde_alone() {
        use Preset::{Adwaita, KdeBreeze, Material3};
        let expected: &[Preset] = if native_theme::detect::detect_linux_desktop()
            == native_theme::detect::LinuxDesktop::Kde
        {
            &[Adwaita, KdeBreeze, Material3]
        } else {
            &[Adwaita, Material3]
        };
        assert_eq!(platform_presets(), expected);
    }

    /// Windows offers Windows 11 and Material 3.
    #[cfg(target_os = "windows")]
    #[test]
    fn windows_offers_its_presets() {
        assert_eq!(platform_presets(), [Preset::Windows11, Preset::Material3]);
    }

    /// macOS offers both of its generations, Material 3 and iOS.
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_offers_its_presets() {
        use Preset::{Ios13, MacosMonterey, MacosTahoe, Material3};
        assert_eq!(
            platform_presets(),
            [MacosMonterey, MacosTahoe, Material3, Ios13]
        );
    }

    /// The showcases wait as long as the capture scripts do.
    #[test]
    fn the_capture_wait_is_the_scripts() {
        let script = include_str!("../../../scripts/capture_window.sh");
        let timeout = script
            .lines()
            .find_map(|line| line.strip_prefix("SHOWCASE_WINDOW_TIMEOUT="))
            .and_then(|seconds| seconds.trim().parse::<u64>().ok());
        assert_eq!(timeout, Some(CAPTURE_WAIT.as_secs()));
    }

    /// The script a kind names is in the repository, under the kind's name.
    #[test]
    fn each_kind_names_its_capture_script() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        for kind in [Kind::Gpui, Kind::Iced, Kind::Egui] {
            let script = kind.capture_script();
            assert!(script.contains(kind.name()), "{script}");
            assert!(
                std::path::Path::new(root).join(script).is_file(),
                "{script} is not in the repository"
            );
        }
    }
}
