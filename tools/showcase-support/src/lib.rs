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
//! - [`values`]: a home's value in the text the three showcases agreed, read
//!   by a typed query and from the serialised form, the text of what the
//!   theme leaves unstated, and a value with its swatch;
//! - [`homes`]: the homes a theme states, walked from its serialised form,
//!   and the patterns a list names many of them by;
//! - [`info`]: a listed element's Widget Info rows and Copy text;
//! - [`menu`]: the menus' titles in the macOS system menu bar, and the
//!   check that AppKit holds them;
//! - [`rows`]: the preset and icon-theme pickers' rows, and a table row's
//!   height under the text scale;
//! - [`status`]: the status bar's items: the desktop, the labels of what a
//!   toolkit draws a theme's font family in, the font and the accessibility
//!   preferences;
//! - [`title_bar`]: the title bar Windows draws, in the scheme shown;
//! - [`patch`]: the patch that states a colour at a home, which the iced
//!   showcase's route tests and the iced connector's colour-home walk share.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::time::Duration;

pub mod capture;
pub mod cli;
pub mod dump;
pub mod elements;
pub mod homes;
pub mod info;
pub mod menu;
pub mod patch;
pub mod rows;
pub mod status;
pub mod title_bar;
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

/// The tool bar's padding on a side that neither the theme's `toolbar.bar`
/// nor its `layout.container_margin` states, in logical pixels: the
/// showcases' own choice, which the gpui showcase made first; the model
/// states no such default.
pub const TOOLBAR_PADDING: f32 = 8.0;

/// The gap between the tool bar's items where neither `toolbar.item_gap` nor
/// `layout.widget_gap` states it, in logical pixels: the showcases' own
/// choice, as [`TOOLBAR_PADDING`].
pub const TOOLBAR_GAP: f32 = 4.0;

/// The space between two sections of a page, in logical pixels: `stated`,
/// the theme's `layout.section_gap`, and where that is unstated `body_line`,
/// one line of the body's text, which grows with the text. No source gives
/// the gap on macOS (docs/todo_v0.8.3_correct-values-facts/macos.md, row 59),
/// so the line is the showcases' own choice, one for all three, and Widget
/// Info calls it "the showcase's own".
#[must_use]
pub fn section_gap(stated: Option<f32>, body_line: f32) -> f32 {
    stated.unwrap_or(body_line)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// A stated gap is kept, a stated 0 too; an unstated one is a line of the body's text.
    #[test]
    fn an_unstated_section_gap_is_a_line_of_text() {
        assert_eq!(section_gap(Some(24.0), 16.0), 24.0);
        assert_eq!(section_gap(Some(0.0), 16.0), 0.0);
        assert_eq!(section_gap(None, 16.0), 16.0);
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
