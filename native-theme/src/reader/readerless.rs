//! The Linux desktops without a reader (Cinnamon, MATE, Xfce, LXQt and every
//! other but KDE, GNOME and Budgie; 0.8.4's specification §3, "Desktops
//! without a reader"): [`read`] gives the context they are in, the scheme and
//! the reduced motion as [`crate::detect`] detects them, and the text scale
//! of the desktop's own settings ([`text_scale_setting`]), for the `adwaita`
//! preset.
//!
//! The settings' names, types and defaults are the desktops' published
//! schemas' and what their daemons were measured to make of them
//! (`docs/todo_v0.8.3_correct-values-facts/gnome.md` E41 to E52, E110 to
//! E115).
//! What a tool prints or a file holds is not trusted: a value that is no
//! number, or one outside the setting's range, is reported and not used.
//!
//! # Sources
//!
//! - `org.gnome.desktop.interface color-scheme`: light or dark.
//! - `org.gnome.desktop.interface enable-animations`: reduced motion.
//! - `org.cinnamon.desktop.interface text-scaling-factor`: Cinnamon's text
//!   scale (E41).
//! - `org.mate.font-rendering dpi`: MATE's font resolution (E44).
//! - `xsettings /Xft/DPI`: Xfce's font resolution (E47).
//! - `lxqt/session.conf`: LXQt's font resolution, `[Font] dpi` (E50).
//!
//! # Sources not watched
//!
//! - `kdeglobals` and `gtk-3.0/settings.ini`: light or dark, where
//!   `color-scheme` does not answer.
//!
//! # High contrast
//!
//! No source: no desktop of the four has a setting that says it, so the
//! contrast stays normal. Cinnamon's `high-contrast` is "not currently used"
//! by its own schema, and its high contrast is a change of `gtk-theme`, whose
//! name no schema gives (E42); MATE, Xfce and LXQt have no key for it (E45,
//! E48, E51).

use std::io;
use std::ops::RangeInclusive;
use std::process::Output;
use std::time::{Duration, Instant};

use super::DiagnosticEntry;
use crate::detect::{LINUX_FONT_DPI, LinuxDesktop, SUBPROCESS_TIMEOUT};
use crate::query::{MotionPreference, Scheme, TEXT_SCALE_MAX, TEXT_SCALE_MIN, ThemeContext};

/// Where a desktop keeps a setting.
#[derive(Debug)]
#[cfg_attr(
    not(all(feature = "watch", feature = "portal")),
    allow(dead_code, reason = "the watcher alone reads `monitor` and `named`")
)]
pub(crate) enum Source {
    /// A tool of the desktop's.
    Command {
        /// The tool.
        program: &'static str,
        /// The arguments with which it prints the setting's value and ends.
        get: &'static [&'static str],
        /// The arguments with which it runs on and prints a line for every
        /// change of the setting.
        monitor: &'static [&'static str],
        /// The setting's name as such a line gives it.
        named: &'static str,
    },
    /// A key of a file that no tool reads or watches.
    File {
        /// The file's path in the user's config directory
        /// ([`crate::detect::xdg_config_home`]).
        path: &'static str,
        /// The key's section.
        section: &'static str,
        /// The key.
        key: &'static str,
    },
}

/// A desktop's setting that says how large its text is.
#[derive(Debug)]
pub(crate) struct TextScaleSetting {
    /// Where it is kept.
    pub(crate) source: Source,
    /// The value by which it says that nothing is set.
    unset: Option<f32>,
    /// The value of a text scale of 1.
    one: f32,
    /// The values taken.
    range: RangeInclusive<f32>,
}

/// The font resolutions that are a text scale the context can hold
/// ([`ThemeContext::text_scale`]), over [`LINUX_FONT_DPI`]: no schema states a
/// range of its own.
const FONT_DPI_RANGE: RangeInclusive<f32> =
    (LINUX_FONT_DPI * TEXT_SCALE_MIN)..=(LINUX_FONT_DPI * TEXT_SCALE_MAX);

/// Cinnamon's (E41): a factor from 0.5 to 3.0, default 1.0, which its daemon
/// writes into the X11 font size (E43).
static CINNAMON: TextScaleSetting = TextScaleSetting {
    source: Source::Command {
        program: "gsettings",
        get: &[
            "get",
            "org.cinnamon.desktop.interface",
            "text-scaling-factor",
        ],
        monitor: &[
            "monitor",
            "org.cinnamon.desktop.interface",
            "text-scaling-factor",
        ],
        named: "text-scaling-factor",
    },
    unset: None,
    one: 1.0,
    range: 0.5..=3.0,
};

/// MATE's (E44): the resolution font sizes are turned into pixels with, which
/// is the X11 font size's own (E46). Its default, 0.0, is no resolution: the
/// daemon then writes the X server's own (E111).
static MATE: TextScaleSetting = TextScaleSetting {
    source: Source::Command {
        program: "gsettings",
        get: &["get", "org.mate.font-rendering", "dpi"],
        monitor: &["monitor", "org.mate.font-rendering", "dpi"],
        named: "dpi",
    },
    unset: Some(0.0),
    one: LINUX_FONT_DPI,
    range: FONT_DPI_RANGE,
};

/// Xfce's (E47): the X11 font resolution itself (E49), default 96, which a
/// fresh profile prints too. -1 is no resolution: the daemon then writes none
/// (E112).
static XFCE: TextScaleSetting = TextScaleSetting {
    source: Source::Command {
        program: "xfconf-query",
        get: &["-c", "xsettings", "-p", "/Xft/DPI"],
        monitor: &["-c", "xsettings", "-p", "/Xft/DPI", "-m"],
        named: "/Xft/DPI",
    },
    unset: Some(-1.0),
    one: LINUX_FONT_DPI,
    range: FONT_DPI_RANGE,
};

/// LXQt's (E50): the fonts' resolution, the one value there is (E52), default
/// 96. The user's file is taken where `lxqt.conf` lies, whose icon theme
/// [`crate::detect::detect_icon_theme`] reads. Where LXQt keeps it, and
/// whether a fresh account has one, no source says and no session was run
/// (E50), so a missing file is reported and not taken for the default.
static LXQT: TextScaleSetting = TextScaleSetting {
    source: Source::File {
        path: "lxqt/session.conf",
        section: "Font",
        key: "dpi",
    },
    unset: None,
    one: LINUX_FONT_DPI,
    range: FONT_DPI_RANGE,
};

/// The setting of `desktop` that says how large its text is; `None` where no
/// source names one.
pub(crate) fn text_scale_setting(desktop: LinuxDesktop) -> Option<&'static TextScaleSetting> {
    match desktop {
        LinuxDesktop::Cinnamon => Some(&CINNAMON),
        LinuxDesktop::Mate => Some(&MATE),
        LinuxDesktop::Xfce => Some(&XFCE),
        LinuxDesktop::LxQt => Some(&LXQT),
        _ => None,
    }
}

impl TextScaleSetting {
    /// The text scale that `value`, the setting's text, says: `None` where it
    /// says that nothing is set; an error, with the reason, where it is no
    /// number or outside the setting's range.
    fn scale(&self, value: &str) -> Result<Option<f32>, String> {
        let number: f32 = value
            .parse()
            .map_err(|_| format!("{value:?} is not a number"))?;
        if self.unset == Some(number) {
            return Ok(None);
        }
        if !self.range.contains(&number) {
            return Err(format!(
                "{number} is outside {} to {}",
                self.range.start(),
                self.range.end()
            ));
        }
        Ok(Some(number / self.one))
    }
}

/// The longest the commands of one [`read`] run together: what the GNOME
/// reader's two deadlines, the portal's and gsettings', make together, so
/// that a desktop without a reader is not waited for longer than one with.
const READ_DEADLINE: Duration = SUBPROCESS_TIMEOUT.saturating_mul(2);

/// The context `desktop`, one that no reader reads, is in: dark where
/// `detect_is_dark` (uncached, as the readers read the mode fresh),
/// `MotionPreference::Reduced` where `detect_reduced_motion`, the text scale
/// of the desktop's own setting ([`lay_text_scale`]), every other field the
/// default; and what was not taken, with the reason. The commands take at
/// most [`READ_DEADLINE`] together.
pub(crate) fn read(desktop: LinuxDesktop) -> (ThemeContext, Option<DiagnosticEntry>) {
    let start = Instant::now();
    let scheme = if crate::detect::detect_is_dark() {
        Scheme::Dark
    } else {
        Scheme::Light
    };
    let motion = if crate::detect::detect_reduced_motion() {
        MotionPreference::Reduced
    } else {
        MotionPreference::Full
    };
    lay_text_scale(
        ThemeContext::default()
            .with_scheme(scheme)
            .with_motion(motion),
        desktop,
        |program, args| run_after(start.elapsed(), program, args),
        read_config_file,
    )
}

/// Run `program` with `args` where the read's commands took `elapsed` so far:
/// within the bound one command has ([`SUBPROCESS_TIMEOUT`]) and what is left
/// of [`READ_DEADLINE`]. Where nothing is left it is not started.
fn run_after(elapsed: Duration, program: &str, args: &[&str]) -> io::Result<Output> {
    let left = READ_DEADLINE
        .saturating_sub(elapsed)
        .min(SUBPROCESS_TIMEOUT);
    if left.is_zero() {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("not run: the settings read before it took {READ_DEADLINE:?}"),
        ));
    }
    crate::detect::run_with_timeout(program, args, left)
}

/// The file at `path` in the user's config directory.
fn read_config_file(path: &str) -> io::Result<String> {
    let dir = crate::detect::xdg_config_home()
        .ok_or_else(|| io::Error::other(crate::detect::CONFIG_HOME_UNRESOLVED))?;
    std::fs::read_to_string(dir.join(path))
}

/// `context` with the text scale of `desktop`'s setting, a command run by
/// `run` or a file in the config directory read by `read_file`, and with it
/// what the X11 font size holds of it, which is all of it on each of these
/// desktops (E43, E46, E49, E52). Where nothing is set, where the file lacks
/// the key (the scale is then the schema's default, 1) and on a desktop
/// without such a setting `context` stays as it is; and so it does where the
/// setting cannot be read or used, which the diagnostic says.
fn lay_text_scale(
    mut context: ThemeContext,
    desktop: LinuxDesktop,
    run: impl FnOnce(&str, &[&str]) -> io::Result<Output>,
    read_file: impl FnOnce(&str) -> io::Result<String>,
) -> (ThemeContext, Option<DiagnosticEntry>) {
    let Some(setting) = text_scale_setting(desktop) else {
        return (context, None);
    };
    let scale = match &setting.source {
        Source::Command { program, get, .. } => crate::detect::printed(run(program, get))
            .and_then(|printed| setting.scale(printed.trim())),
        Source::File { path, section, key } => read_file(path)
            .map_err(|e| format!("unreadable ({e})"))
            .and_then(
                |content| match crate::icons::ini_entry(&content, section, key) {
                    Some(value) => setting.scale(value),
                    None => Ok(None),
                },
            ),
    };
    match scale {
        Ok(Some(scale)) => {
            context = context.with_text_scale(scale);
            context.x11_font_text_scale = Some(context.text_scale);
            (context, None)
        }
        Ok(None) => (context, None),
        Err(reason) => (context, Some(not_taken(&setting.source, &reason))),
    }
}

/// The longest reason a diagnostic gives, in characters: a reason holds what
/// a tool printed, which may be of any length. A design value.
const LONGEST_REASON: usize = 200;

/// The diagnostic of a text scale that `source` did not give, for `reason`.
fn not_taken(source: &Source, reason: &str) -> DiagnosticEntry {
    let (name, setting) = match source {
        Source::Command { program, get, .. } => {
            (*program, format!("`{program} {}`", get.join(" ")))
        }
        Source::File { path, section, key } => (*path, format!("`[{section}] {key}`")),
    };
    let reason: String = reason.chars().take(LONGEST_REASON).collect();
    DiagnosticEntry::new(
        name,
        format!("{setting}: {reason}; the text scale stays 1.0"),
    )
}

#[cfg(test)]
mod tests;
