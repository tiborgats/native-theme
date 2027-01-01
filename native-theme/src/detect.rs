//! OS detection: dark mode, reduced motion, accessibility preferences, icon
//! theme and set, and desktop environment.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, PoisonError, RwLock};

pub(crate) mod generation;
mod icon_theme;

pub(crate) use generation::OsVersion;
pub(crate) use generation::VersionMatch;
#[cfg_attr(
    not(all(target_os = "macos", feature = "macos")),
    allow(unused_imports)
)]
pub(crate) use generation::macos_generation;
pub(crate) use generation::windows_generation;
pub(crate) use generation::{pinned_macos_generation, pinned_windows_generation};
pub(crate) use icon_theme::IconThemeFailure;
pub use icon_theme::{detect_icon_theme, system_icon_set, system_icon_theme};

/// Timeout for subprocess commands ([`run_with_timeout`]: gsettings,
/// xfconf-query, fc-match, macOS `defaults`).
///
/// Prevents D-Bus-dependent tools from blocking indefinitely when the
/// session bus is unresponsive or the display server is unavailable.
#[cfg(unix)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) const SUBPROCESS_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

/// Desktop environments recognized on Linux.
#[cfg(target_os = "linux")]
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinuxDesktop {
    /// KDE Plasma desktop.
    Kde,
    /// GNOME desktop.
    Gnome,
    /// Xfce desktop.
    Xfce,
    /// Cinnamon desktop (Linux Mint).
    Cinnamon,
    /// MATE desktop.
    Mate,
    /// LXQt desktop.
    LxQt,
    /// Budgie desktop.
    Budgie,
    /// Hyprland Wayland compositor.
    Hyprland,
    /// Sway Wayland compositor (i3-compatible).
    Sway,
    /// River Wayland compositor.
    River,
    /// Niri scrollable Wayland compositor.
    Niri,
    /// Wayfire scene-graph Wayland compositor (wlroots-based).
    Wayfire,
    /// COSMIC desktop environment (System76).
    CosmicDe,
    /// Unrecognized or unset desktop environment.
    Unknown,
}

/// Read the `XDG_CURRENT_DESKTOP` environment variable, returning an
/// empty string if unset or invalid UTF-8.
#[cfg(target_os = "linux")]
pub(crate) fn xdg_current_desktop() -> String {
    std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()
}

/// Detect the current Linux desktop environment.
///
/// Reads `XDG_CURRENT_DESKTOP` and returns the recognized desktop.
/// Returns [`LinuxDesktop::Unknown`] if the variable is unset or
/// contains no recognized value.
///
/// For testable parsing without environment access, use the
/// `pub` [`parse_linux_desktop()`] function instead.
///
/// # Examples
///
/// ```no_run
/// use native_theme::detect::{detect_linux_desktop, LinuxDesktop};
///
/// let de = detect_linux_desktop();
/// match de {
///     LinuxDesktop::Kde => println!("KDE Plasma"),
///     LinuxDesktop::Gnome => println!("GNOME"),
///     _ => println!("Other: {de:?}"),
/// }
/// ```
#[cfg(target_os = "linux")]
#[must_use]
pub fn detect_linux_desktop() -> LinuxDesktop {
    parse_linux_desktop(&xdg_current_desktop())
}

/// Parse `XDG_CURRENT_DESKTOP` (a colon-separated list) and return
/// the recognized desktop environment.
///
/// Checks components in order; first recognized DE wins. Budgie is checked
/// before GNOME because Budgie sets `Budgie:GNOME`.
#[cfg(target_os = "linux")]
#[must_use]
pub fn parse_linux_desktop(xdg_current_desktop: &str) -> LinuxDesktop {
    for component in xdg_current_desktop.split(':') {
        match component {
            "KDE" => return LinuxDesktop::Kde,
            "Budgie" => return LinuxDesktop::Budgie,
            "GNOME" => return LinuxDesktop::Gnome,
            "XFCE" => return LinuxDesktop::Xfce,
            "X-Cinnamon" | "Cinnamon" => return LinuxDesktop::Cinnamon,
            "MATE" => return LinuxDesktop::Mate,
            "LXQt" => return LinuxDesktop::LxQt,
            "Hyprland" => return LinuxDesktop::Hyprland,
            "sway" => return LinuxDesktop::Sway,
            "river" => return LinuxDesktop::River,
            "niri" => return LinuxDesktop::Niri,
            "Wayfire" => return LinuxDesktop::Wayfire,
            "COSMIC" => return LinuxDesktop::CosmicDe,
            _ => {}
        }
    }
    LinuxDesktop::Unknown
}

/// The desktop a theme is read by: `raw` ([`parse_linux_desktop`] of
/// `XDG_CURRENT_DESKTOP`) where it names one; for `Unknown`, the desktop of
/// the portal backend (`portal_backend`), else KDE where `kdeglobals_exists`,
/// else `Unknown`. The reader, the theme watcher and the icon-theme
/// detection all decide by it ([`DetectionContext::refined_linux_desktop`]),
/// so they agree. `kdeglobals_exists` is asked only where nothing before it
/// decides.
#[cfg(target_os = "linux")]
pub(crate) fn refine_linux_desktop(
    raw: LinuxDesktop,
    portal_backend: Option<LinuxDesktop>,
    kdeglobals_exists: impl FnOnce() -> bool,
) -> LinuxDesktop {
    refine_desktop(raw, portal_backend, kdeglobals_exists).desktop
}

/// A refined desktop ([`refine_linux_desktop`]), and whether only
/// `kdeglobals` named it.
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RefinedDesktop {
    /// The desktop.
    pub(crate) desktop: LinuxDesktop,
    /// KDE named by the user's `kdeglobals` alone: `XDG_CURRENT_DESKTOP`
    /// names no desktop and no portal backend answered.
    pub(crate) by_kdeglobals: bool,
}

/// [`refine_linux_desktop`], with what named the desktop.
#[cfg(target_os = "linux")]
pub(crate) fn refine_desktop(
    raw: LinuxDesktop,
    portal_backend: Option<LinuxDesktop>,
    kdeglobals_exists: impl FnOnce() -> bool,
) -> RefinedDesktop {
    let (desktop, by_kdeglobals) = match (raw, portal_backend) {
        (LinuxDesktop::Unknown, Some(backend)) => (backend, false),
        (LinuxDesktop::Unknown, None) if kdeglobals_exists() => (LinuxDesktop::Kde, true),
        (other, _) => (other, false),
    };
    RefinedDesktop {
        desktop,
        by_kdeglobals,
    }
}

/// Whether the user's `kdeglobals` exists, with the `kde` feature; `false`
/// without it, as no KDE file is read then.
#[cfg(target_os = "linux")]
fn kdeglobals_exists() -> bool {
    #[cfg(feature = "kde")]
    {
        crate::kde::kdeglobals_path().is_some_and(|path| path.exists())
    }
    #[cfg(not(feature = "kde"))]
    {
        false
    }
}

/// Detect whether the system is using a dark color scheme.
///
/// Uses synchronous, platform-specific checks so the result is available
/// immediately at window creation time (before any async portal response).
///
/// # Caching
///
/// The result is cached after the first call and reused on subsequent calls.
/// Call [`invalidate_caches()`] to clear the cached value so the next call
/// re-queries the OS. For a fresh reading without affecting the cache, use
/// [`detect_is_dark()`] instead.
///
/// For live dark-mode tracking, use `watch::on_theme_change` (feature
/// `watch`): it calls [`invalidate_caches()`] before each event; on each
/// event re-read [`crate::Theme::from_system()`].
///
/// # Platform Behavior
///
/// - **Linux:** On KDE (with the `kde` feature; the desktop the KDE reader
///   is chosen by, so an unrecognised one with a KDE portal backend or a
///   `kdeglobals` counts) the KDE reader's rule alone: dark where the grey of
///   `kdeglobals`' window colour is below 192, light where no file states
///   one. Elsewhere `gsettings` `color-scheme` (2-second timeout); then
///   `kdeglobals` where it states a window colour (with `kde`), by the same
///   rule; finally `gtk-3.0/settings.ini`
///   `gtk-application-prefer-dark-theme`. `GTK_THEME` is not read: it
///   changes what GTK draws in a GTK program, not the scheme the desktop
///   reports.
/// - **macOS:** Reads `AppleInterfaceStyle` via `NSUserDefaults` (with
///   `macos` feature) or `defaults` subprocess (without).
/// - **Windows:** Checks foreground color luminance from `UISettings` via
///   BT.601 coefficients (requires `windows` feature).
/// - **Other platforms / missing features:** Returns `false` (light).
#[must_use]
pub fn system_is_dark() -> bool {
    system().is_dark()
}

/// Reset all process-wide caches so the next call to [`system_is_dark()`],
/// [`prefers_reduced_motion()`], [`accessibility_preferences()`], or
/// [`system_icon_theme()`] re-queries the OS; a cached failure to detect the
/// icon theme is cleared too, and so, on Linux, is the detected desktop
/// environment, with the desktop refined from it. Font DPI is a fixed
/// per-platform constant (`96.0` on Linux/Windows, `72.0` on macOS) and is
/// not cached.
///
/// Call this when you detect that the user has changed system settings (e.g.,
/// dark mode toggle, icon theme switch, accessibility preferences).
///
/// The `detect_*()` family of functions are unaffected — they always query
/// the OS directly. The installed freedesktop icon themes are not re-read:
/// the icon lookup reads them once per process, and so do
/// [`is_freedesktop_theme_available()`](crate::icons::is_freedesktop_theme_available)
/// and [`list_freedesktop_themes()`](crate::icons::list_freedesktop_themes).
pub fn invalidate_caches() {
    system().invalidate_all();
}

/// Detect whether the system is using a dark color scheme without caching.
///
/// Unlike [`system_is_dark()`], this function queries the OS every time it is
/// called and never caches the result. Use this when polling for theme changes
/// or implementing live dark-mode tracking.
///
/// See [`system_is_dark()`] for platform behavior details.
#[must_use]
pub fn detect_is_dark() -> bool {
    detect_is_dark_inner()
}

/// The longest pause between two polls of a running command.
#[cfg(unix)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const POLL_INTERVAL_CAP: std::time::Duration = std::time::Duration::from_millis(50);

/// The pauses between polls of a running command: 1 ms, doubling up to
/// [`POLL_INTERVAL_CAP`], so a command that exits in a few milliseconds is
/// seen to exit within a few milliseconds, and a slow one costs a poll per
/// 50 ms.
#[cfg(unix)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn poll_intervals() -> impl Iterator<Item = std::time::Duration> {
    std::iter::successors(Some(std::time::Duration::from_millis(1)), |pause| {
        Some(pause.saturating_mul(2).min(POLL_INTERVAL_CAP))
    })
}

/// Run `program` with `args` and its stdin closed, waiting up to `timeout`
/// for it to exit and for its stdout and stderr to close.
///
/// Its output is what [`std::process::Command::output`] gives, an
/// unsuccessful exit included. Both pipes are read while the command runs,
/// each on a thread of its own, so a command that prints more than a pipe
/// holds (65,536 bytes on Linux, pipe(7)) is not stalled until it is
/// killed. The error is the spawn's, a reader thread's that cannot be
/// started, that of an output longer than [`LONGEST_OUTPUT`], or one of kind [`std::io::ErrorKind::TimedOut`] when the command
/// outlives `timeout` or a process it started still holds its output open
/// at `timeout`. A command that has not exited is killed and reaped on
/// every error; one the kill fails on is left unreaped rather than waited
/// for, and a reader still blocked at `timeout` is left to end when the pipe
/// closes, so `timeout` stays a bound on the call. The command is polled at
/// [`poll_intervals`].
#[cfg(unix)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn run_with_timeout(
    program: &str,
    args: &[&str],
    timeout: std::time::Duration,
) -> std::io::Result<std::process::Output> {
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc::{Receiver, RecvTimeoutError};
    use std::time::Instant;

    fn kill_and_reap(child: &mut Child) {
        if child.kill().is_ok() {
            let _ = child.wait();
        }
    }

    let timed_out = || {
        std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            format!("timed out after {timeout:?}"),
        )
    };

    let start = Instant::now();
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let readers = read_on_a_thread(child.stdout.take())
        .and_then(|stdout| Ok((stdout, read_on_a_thread(child.stderr.take())?)));
    let (stdout, stderr) = match readers {
        Ok(readers) => readers,
        Err(e) => {
            kill_and_reap(&mut child);
            return Err(e);
        }
    };

    let mut intervals = poll_intervals();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                let elapsed = start.elapsed();
                if elapsed >= timeout {
                    kill_and_reap(&mut child);
                    return Err(timed_out());
                }
                let pause = intervals.next().unwrap_or(POLL_INTERVAL_CAP);
                std::thread::sleep(pause.min(timeout.saturating_sub(elapsed)));
            }
            Err(e) => {
                kill_and_reap(&mut child);
                return Err(e);
            }
        }
    };

    let received = |reader: Receiver<std::io::Result<Vec<u8>>>| -> std::io::Result<Vec<u8>> {
        reader
            .recv_timeout(timeout.saturating_sub(start.elapsed()))
            .map_err(|e| match e {
                RecvTimeoutError::Timeout => timed_out(),
                RecvTimeoutError::Disconnected => {
                    std::io::Error::other("the output reader stopped without a result")
                }
            })?
    };
    Ok(std::process::Output {
        status,
        stdout: received(stdout)?,
        stderr: received(stderr)?,
    })
}

/// The most bytes read of one output of a command, 1 MiB: the commands run
/// print one setting or one property of a font, and one that prints without
/// end would fill the memory until its timeout. A design value.
#[cfg(unix)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const LONGEST_OUTPUT: u64 = 1024 * 1024;

/// Read `pipe` to its end on a new thread, which sends what it read, or an
/// error where that is more than [`LONGEST_OUTPUT`]: the pipe is then closed,
/// which ends a command that prints on. An absent pipe is read as empty. The
/// error returned is the thread's spawn error.
#[cfg(unix)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn read_on_a_thread(
    pipe: Option<impl std::io::Read + Send + 'static>,
) -> std::io::Result<std::sync::mpsc::Receiver<std::io::Result<Vec<u8>>>> {
    use std::io::Read;

    let (sender, receiver) = std::sync::mpsc::channel();
    match pipe {
        Some(pipe) => {
            std::thread::Builder::new()
                .name("native-theme-subprocess-output".to_string())
                .spawn(move || {
                    let mut pipe = pipe.take(LONGEST_OUTPUT.saturating_add(1));
                    let mut read = Vec::new();
                    let _ = pipe.read_to_end(&mut read);
                    drop(pipe);
                    let too_long = u64::try_from(read.len()).is_ok_and(|len| len > LONGEST_OUTPUT);
                    let _ = sender.send(if too_long {
                        Err(std::io::Error::other(format!(
                            "printed more than {LONGEST_OUTPUT} bytes"
                        )))
                    } else {
                        Ok(read)
                    });
                })?;
        }
        None => {
            let _ = sender.send(Ok(Vec::new()));
        }
    }
    Ok(receiver)
}

/// The stdout of `program` run with `args` ([`run_with_timeout`]) when it
/// exits successfully within `timeout` and prints UTF-8; `None` otherwise.
#[cfg(unix)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn stdout_with_timeout(
    program: &str,
    args: &[&str],
    timeout: std::time::Duration,
) -> Option<String> {
    let output = run_with_timeout(program, args, timeout).ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

/// What a command printed, from `output`, its run's ([`run_with_timeout`]),
/// or why there is nothing to read: it is not installed, could not run, did
/// not end in time, exited unsuccessfully (with what it wrote to stderr) or
/// printed something else than UTF-8.
#[cfg(target_os = "linux")]
pub(crate) fn printed(output: std::io::Result<std::process::Output>) -> Result<String, String> {
    match output {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err("command not found".to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::TimedOut => Err(e.to_string()),
        Err(e) => Err(format!("could not run ({e})")),
        Ok(output) if !output.status.success() => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(match stderr.trim() {
                "" => format!("unsuccessful ({})", output.status),
                stderr => format!("unsuccessful ({}): {stderr}", output.status),
            })
        }
        Ok(output) => String::from_utf8(output.stdout)
            .map_err(|_| "printed output that is not UTF-8".to_string()),
    }
}

/// The user's config directory: `$XDG_CONFIG_HOME`, else `$HOME/.config`;
/// `None` without either ([`xdg_config_home_from`] of the environment).
#[cfg(target_os = "linux")]
pub(crate) fn xdg_config_home() -> Option<std::path::PathBuf> {
    xdg_config_home_from(
        std::env::var_os("XDG_CONFIG_HOME").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

/// The config directory `$XDG_CONFIG_HOME` (`var`) names: itself when it is
/// absolute, else `<home>/.config` when `home` is non-empty, else `None`.
///
/// The XDG Base Directory Specification 0.8: "If `$XDG_CONFIG_HOME` is
/// either not set or empty, a default equal to `$HOME/.config` should be
/// used", and "All paths set in these environment variables must be
/// absolute. If an implementation encounters a relative path in any of
/// these variables it should consider the path invalid and ignore it"
/// (<https://specifications.freedesktop.org/basedir-spec/0.8/>).
#[cfg(target_os = "linux")]
fn xdg_config_home_from(
    var: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> Option<std::path::PathBuf> {
    var.map(std::path::PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .or_else(|| {
            home.filter(|home| !home.is_empty())
                .map(|home| std::path::Path::new(home).join(".config"))
        })
}

/// The file `name` in each of `config_dirs` (`$XDG_CONFIG_DIRS`), last
/// first, then the user's `user_file`, which is `None` without a config
/// directory: the KConfig files, lowest priority first, that the KDE reader
/// cascades and the icon theme's fallback without the `kde` feature reads.
///
/// KConfig reads every `kdeglobals` `QStandardPaths::locateAll` finds, in
/// reverse, so the user's file comes last and wins (kconfig
/// `src/core/kconfig.cpp:740`, `:761-766` at a4e32e9d). The config dirs are
/// `$XDG_CONFIG_DIRS`'s absolute entries without duplicates, `/etc/xdg` when
/// none is left (qtbase `src/corelib/io/qstandardpaths_unix.cpp:370-389`,
/// `:403-413` at 512d45ad). Plasma puts `kdedefaults` beside the user's file
/// first in `$XDG_CONFIG_DIRS` (plasma-workspace
/// `startkde/startplasma.cpp:419-426` at 8bd4f86a), and it is read only
/// where `config_dirs` names it, as KConfig reads it (K530, measured with
/// `breezerc` and kdeglobals: a `kdedefaults` folder no path names is not
/// read; the user's file wins over a config dir's, and a key the user's file
/// lacks is taken from a config dir's). Every KConfig file of the user's
/// settings, `kwinrc` and `breezerc` too, is found so.
#[cfg(target_os = "linux")]
pub(crate) fn kconfig_files_pure(
    name: &str,
    config_dirs: Option<&str>,
    user_file: Option<std::path::PathBuf>,
) -> Vec<std::path::PathBuf> {
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    for dir in config_dirs
        .unwrap_or_default()
        .split(':')
        .filter(|dir| dir.starts_with('/'))
    {
        let dir = std::path::PathBuf::from(dir);
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    if dirs.is_empty() {
        dirs.push(std::path::PathBuf::from("/etc/xdg"));
    }
    let mut files: Vec<std::path::PathBuf> = dirs.iter().rev().map(|dir| dir.join(name)).collect();
    if let Some(user_file) = user_file
        && !files.contains(&user_file)
    {
        files.push(user_file);
    }
    files
}

/// Why [`xdg_config_home`] is `None`.
#[cfg(target_os = "linux")]
pub(crate) const CONFIG_HOME_UNRESOLVED: &str = "the config directory is unresolved: \
    $XDG_CONFIG_HOME is not an absolute path and $HOME is unset or empty";

/// Run `gsettings get <schema> <key>`, waiting up to `timeout`.
///
/// Returns the trimmed stdout on success; `None` if the command fails, times
/// out, or produces empty output. The timeout keeps gsettings from blocking
/// indefinitely when D-Bus is unresponsive.
#[cfg(target_os = "linux")]
pub(crate) fn gsettings_get(
    schema: &str,
    key: &str,
    timeout: std::time::Duration,
) -> Option<String> {
    let out = stdout_with_timeout("gsettings", &["get", schema, key], timeout)?;
    let trimmed = out.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// The font DPI on every Linux desktop: 96. The toolkit's scale factor
/// already carries the display's scale: gpui and winit take it from the
/// compositor on Wayland (gpui-pre-linux 0.3.12
/// `src/linux/wayland/window.rs:1218-1222`; winit 0.30.13
/// `src/platform_impl/linux/wayland/types/wp_fractional_scaling.rs:71-72`) and
/// from `Xft.dpi` / 96 on X11 (gpui-pre-linux `src/linux/x11/client.rs:2674-2681`;
/// winit `src/platform_impl/linux/x11/util/randr.rs:40-53`, `:145-151`), and
/// Plasma writes `Xft.dpi` on Wayland as the largest output's scale × 96, so a
/// font DPI taken from `Xft.dpi` scaled text a second time. Qt lays a point
/// out at a logical DPI of 96 on both (qtbase v6.10.1 `qwaylandscreen.cpp:149-160`,
/// `qhighdpiscaling.cpp:241-256`, `:362-383`); GNOME at a fixed 96
/// (`DPI_FALLBACK`, gnome-settings-daemon 51.0
/// `plugins/xsettings/gsd-xsettings-manager.c:243`, `:583-595`; GTK 4.24.1
/// `gdk/wayland/gdksettings-wayland.c:166-168`), its text-scaling factor
/// carried in
/// [`AccessibilityPreferences::text_scaling_factor`](crate::AccessibilityPreferences::text_scaling_factor)
/// on Wayland and in the toolkit's `Xft.dpi` scale factor on X11
/// (`docs/issues/0004_kde-hand-overrides-rationale.md` §4.1).
#[cfg(target_os = "linux")]
pub(crate) const LINUX_FONT_DPI: f32 = 96.0;

/// The session type, `$XDG_SESSION_TYPE` (`x11`, `wayland`, …), as the
/// resolution of a text scale the X11 font size holds takes it (the KDE
/// reader reads it through its own lookup); `None` but on Linux.
pub(crate) fn session_type() -> Option<String> {
    if cfg!(target_os = "linux") {
        std::env::var("XDG_SESSION_TYPE").ok()
    } else {
        None
    }
}

/// Whether the colour scheme is dark: the portal's answer when it gave one,
/// else gsettings' `org.gnome.desktop.interface` `color-scheme` read through
/// `gsetting` (`prefer-dark` dark; `prefer-light` and `default` light);
/// `None` when neither answers. [`detect_is_dark`] (no portal) and the GNOME
/// reader both decide through it, so the two cannot disagree.
#[cfg(target_os = "linux")]
pub(crate) fn color_scheme_is_dark(
    portal: Option<bool>,
    gsetting: impl FnOnce(&str, &str) -> Option<String>,
) -> Option<bool> {
    if portal.is_some() {
        return portal;
    }
    let val = gsetting("org.gnome.desktop.interface", "color-scheme")?;
    if val.contains("prefer-dark") {
        Some(true)
    } else if val.contains("prefer-light") || val.contains("default") {
        Some(false)
    } else {
        None
    }
}

/// Dark or light from the desktop's settings. On KDE (`detection`'s refined
/// desktop, the one the KDE reader is chosen by), with the `kde` feature,
/// the KDE reader's rule decides alone: `kdeglobals`' window colour, light
/// where no file states one, as the reader takes Breeze Light's; gsettings
/// `color-scheme` is synced by xdg-desktop-portal-kde and can be stale or
/// inverted, and the reader asks none for the scheme. Elsewhere gsettings
/// (reliable on GNOME and GTK-based desktops), then `kdeglobals` where it
/// states a window colour. `kdeglobals` is `None` where no file states one.
#[cfg(target_os = "linux")]
fn desktop_is_dark(
    detection: &DetectionContext,
    kdeglobals: impl FnOnce() -> Option<bool>,
    gsettings: impl FnOnce() -> Option<bool>,
) -> Option<bool> {
    if detection.refined_linux_desktop_sync() == LinuxDesktop::Kde {
        if cfg!(feature = "kde") {
            Some(kdeglobals().unwrap_or(false))
        } else {
            gsettings()
        }
    } else {
        gsettings().or_else(kdeglobals)
    }
}

/// Dark or light on Linux: [`desktop_is_dark`], then the GTK 3 setting
/// `gtk-application-prefer-dark-theme` in the user's
/// `gtk-3.0/settings.ini`, found through `var` (`XDG_CONFIG_HOME`, `HOME`);
/// light where none answers.
///
/// `GTK_THEME` is not read: it changes what GTK draws in a GTK program, while
/// libadwaita's style manager goes on reporting the portal's scheme
/// (`adw_style_manager_constructed`, libadwaita 1.10.0
/// `src/adw-style-manager.c`), and so does the KDE reader.
#[cfg(target_os = "linux")]
fn linux_is_dark(
    detection: &DetectionContext,
    var: impl Fn(&str) -> Option<std::ffi::OsString>,
    kdeglobals: impl FnOnce() -> Option<bool>,
    gsettings: impl FnOnce() -> Option<bool>,
) -> bool {
    if let Some(dark) = desktop_is_dark(detection, kdeglobals, gsettings) {
        return dark;
    }
    let config_home =
        xdg_config_home_from(var("XDG_CONFIG_HOME").as_deref(), var("HOME").as_deref());
    let Some(content) =
        config_home.and_then(|dir| std::fs::read_to_string(dir.join("gtk-3.0/settings.ini")).ok())
    else {
        return false;
    };
    content.lines().any(|line| {
        let trimmed = line.trim();
        trimmed.starts_with("gtk-application-prefer-dark-theme")
            && trimmed
                .split('=')
                .nth(1)
                .is_some_and(|val| val.trim() == "1" || val.trim().eq_ignore_ascii_case("true"))
    })
}

/// Inner detection logic for [`system_is_dark()`].
///
/// Separated from the public function to allow caching.
fn detect_is_dark_inner() -> bool {
    #[cfg(target_os = "linux")]
    {
        linux_is_dark(
            system(),
            |name| std::env::var_os(name),
            || {
                #[cfg(feature = "kde")]
                {
                    crate::kde::kdeglobals_is_dark()
                }
                #[cfg(not(feature = "kde"))]
                {
                    None
                }
            },
            || {
                color_scheme_is_dark(None, |schema, key| {
                    gsettings_get(schema, key, SUBPROCESS_TIMEOUT)
                })
            },
        )
    }

    #[cfg(target_os = "macos")]
    {
        // AppleInterfaceStyle is "Dark" when dark mode is active.
        // The key is absent in light mode, so any failure means light.
        #[cfg(feature = "macos")]
        {
            use objc2_foundation::NSUserDefaults;
            let defaults = NSUserDefaults::standardUserDefaults();
            let key = objc2_foundation::ns_string!("AppleInterfaceStyle");
            defaults
                .stringForKey(key)
                .is_some_and(|value| value.to_string().eq_ignore_ascii_case("dark"))
        }
        #[cfg(not(feature = "macos"))]
        {
            stdout_with_timeout(
                "defaults",
                &["read", "-g", "AppleInterfaceStyle"],
                SUBPROCESS_TIMEOUT,
            )
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("dark"))
        }
    }

    #[cfg(target_os = "windows")]
    {
        #[cfg(feature = "windows")]
        {
            let Ok(settings) = ::windows::UI::ViewManagement::UISettings::new() else {
                return false;
            };
            let Ok(fg) =
                settings.GetColorValue(::windows::UI::ViewManagement::UIColorType::Foreground)
            else {
                return false;
            };
            crate::windows::is_dark_mode(&crate::windows::win_color_to_rgba(fg).into())
        }
        #[cfg(not(feature = "windows"))]
        {
            false
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        false
    }
}

/// Query whether the user prefers reduced motion.
///
/// Returns `true` when the OS accessibility setting indicates animations
/// should be reduced or disabled. Returns `false` (allow animations) on
/// unsupported platforms or when the query fails.
///
/// # Caching
///
/// The result is cached after the first call and reused on subsequent calls.
/// Call [`invalidate_caches()`] to clear the cached value so the next call
/// re-queries the OS. For live theme and accessibility tracking, use
/// `watch::on_theme_change` (with the `watch` feature), which invalidates
/// caches automatically before invoking your callback.
///
/// A system read ([`Theme::from_system`](crate::Theme::from_system),
/// `from_system_with_preset`) stores the reduced motion its context states,
/// as it stores [`accessibility_preferences()`]'s block, so the two agree
/// after it.
///
/// # Platform Behavior
///
/// Each platform's read is the one its theme reader makes, so the result is
/// the `reduce_motion` of
/// [`AccessibilityPreferences::from_system`](crate::AccessibilityPreferences::from_system)
/// and of the context [`Theme::from_system`](crate::Theme::from_system)
/// reads.
///
/// - **Linux:** by the desktop the reader is chosen by. KDE (with the `kde`
///   feature): `kdeglobals`' `[KDE] AnimationDurationFactor` is 0 or below. GNOME and
///   Budgie: the portal's `reduced-motion` (with the `portal` feature, 2-second
///   deadline), else `gsettings get org.gnome.desktop.interface enable-animations`
///   is `false` (2-second timeout). Other desktops, and KDE without the `kde`
///   feature: that gsettings key alone.
/// - **macOS:** Queries `NSWorkspace.accessibilityDisplayShouldReduceMotion`
///   (requires `macos` feature).
/// - **Windows:** Queries `SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION)`;
///   `true` when client-area animations are off (requires `windows` feature).
/// - **Other platforms:** Returns `false`.
///
/// # Examples
///
/// ```
/// let reduced = native_theme::detect::prefers_reduced_motion();
/// // On this platform, the result depends on OS accessibility settings.
/// // The function always returns a bool (false on unsupported platforms).
/// assert!(reduced == true || reduced == false);
/// ```
#[must_use]
pub fn prefers_reduced_motion() -> bool {
    system().prefers_reduced_motion()
}

/// Detect whether the user prefers reduced motion without caching.
///
/// Unlike [`prefers_reduced_motion()`], this function queries the OS every time
/// it is called and never caches the result. Use this when polling for
/// accessibility preference changes.
///
/// See [`prefers_reduced_motion()`] for platform behavior details.
#[must_use]
pub fn detect_reduced_motion() -> bool {
    detect_reduced_motion_inner()
}

/// The OS accessibility preferences (cached): what
/// [`AccessibilityPreferences::from_system`](crate::AccessibilityPreferences::from_system)
/// reads, without running the platform reader again.
///
/// The cache holds the accessibility preferences of the last platform reader
/// run: [`Theme::from_system`](crate::Theme::from_system) and
/// `from_system_with_preset` fill it, and [`prefers_reduced_motion()`]'s
/// cache with its `reduce_motion`; where neither has run since the
/// last [`invalidate_caches()`], the first call runs the reader itself.
/// [`invalidate_caches()`] clears it. A reader that fails is not reported:
/// the preferences used without a reader (the defaults, with the platform's
/// [`detect_reduced_motion()`]) stay cached until the next invalidation, as a
/// failure to detect the icon theme does.
///
/// For a preset switch, where the OS preferences apply under the preset and
/// the reader has usually just run. The theme watcher
/// (`watch::on_theme_change`) reports a change of every accessibility setting
/// the reader reads but one, Windows' high contrast, which Windows announces
/// only to top-level windows, as it does the non-client fonts; nothing clears
/// the cache when it changes. That holds from Windows 10 2004: before it the
/// watcher has no `AnimationsEnabledChanged`, so a reduced-motion change is
/// not reported either (and before 1703, with no
/// `AdvancedEffectsEnabledChanged`, a transparency change). Where the current
/// setting matters more than the cost, read [`AccessibilityPreferences::from_system`](crate::AccessibilityPreferences::from_system),
/// which runs the reader every time.
#[must_use]
pub fn accessibility_preferences() -> crate::AccessibilityPreferences {
    system().accessibility_preferences()
}

/// The accessibility preferences the platform's reader reads
/// ([`crate::Theme::from_system`]), uncached: those its context
/// states ([`accessibility_from_context`]); where the reader fails or the
/// platform has none, the defaults with `reduce_motion` the platform's
/// [`detect_reduced_motion()`].
pub(crate) fn reader_accessibility() -> crate::AccessibilityPreferences {
    match crate::Theme::from_system() {
        Ok(theme) => accessibility_from_context(theme.context()),
        Err(_) => crate::AccessibilityPreferences {
            reduce_motion: detect_reduced_motion(),
            ..Default::default()
        },
    }
}

/// The accessibility preferences `context`, a reader's context, states: the
/// text scale a theme applies for it, without what the X11 font size holds
/// ([`ThemeContext::x11_font_text_scale`](crate::ThemeContext::x11_font_text_scale));
/// reduced motion where its motion preference is not
/// `Full`; high contrast where its contrast is not `Normal` (macOS'
/// Increase contrast, which the reader reads as `Contrast::Increased`, is
/// 0.7.2's `high_contrast`); its reduced transparency.
pub(crate) fn accessibility_from_context(
    context: &crate::ThemeContext,
) -> crate::AccessibilityPreferences {
    crate::AccessibilityPreferences {
        text_scaling_factor: context.applied_text_scale(session_type),
        reduce_motion: context.motion != crate::MotionPreference::Full,
        high_contrast: context.contrast != crate::Contrast::Normal,
        reduce_transparency: context.reduced_transparency,
    }
}

/// Whether GNOME asks for reduced motion: the portal's answer when it gave
/// one, else gsettings' `org.gnome.desktop.interface` `enable-animations`
/// read through `gsetting` (`false` is reduced motion); `None` when neither
/// answers. [`detect_reduced_motion`] and the GNOME reader both decide
/// through it.
#[cfg(target_os = "linux")]
pub(crate) fn gnome_reduce_motion(
    portal: Option<bool>,
    gsetting: impl FnOnce(&str, &str) -> Option<String>,
) -> Option<bool> {
    if portal.is_some() {
        return portal;
    }
    let enabled = gsetting("org.gnome.desktop.interface", "enable-animations")?;
    enabled.trim().parse::<bool>().ok().map(|enabled| !enabled)
}

/// Reduced motion as the reader of `desktop` (the refined desktop) reads it:
/// on KDE `kdeglobals` (`None` without the `kde` feature, which reads no KDE
/// file), as the KDE reader does; on GNOME and Budgie the `portal`, then
/// gsettings ([`gnome_reduce_motion`]), as the GNOME reader does; elsewhere,
/// and on KDE where `kdeglobals` gives `None`, gsettings alone. `false` when
/// nothing answers.
#[cfg(target_os = "linux")]
fn desktop_reduce_motion(
    desktop: LinuxDesktop,
    kdeglobals: impl FnOnce() -> Option<bool>,
    portal: impl FnOnce() -> Option<bool>,
    gsetting: impl FnOnce(&str, &str) -> Option<String>,
) -> bool {
    match desktop {
        LinuxDesktop::Kde => kdeglobals().or_else(|| gnome_reduce_motion(None, gsetting)),
        LinuxDesktop::Gnome | LinuxDesktop::Budgie => gnome_reduce_motion(portal(), gsetting),
        _ => gnome_reduce_motion(None, gsetting),
    }
    .unwrap_or(false)
}

/// Inner detection logic for [`prefers_reduced_motion()`].
///
/// Separated from the public function to allow caching.
fn detect_reduced_motion_inner() -> bool {
    #[cfg(target_os = "linux")]
    {
        desktop_reduce_motion(
            system().refined_linux_desktop_sync(),
            || {
                #[cfg(feature = "kde")]
                {
                    Some(crate::kde::kdeglobals_reduce_motion())
                }
                #[cfg(not(feature = "kde"))]
                {
                    None
                }
            },
            || {
                #[cfg(feature = "portal")]
                {
                    pollster::block_on(crate::gnome::portal_reduce_motion())
                }
                #[cfg(not(feature = "portal"))]
                {
                    None
                }
            },
            |schema, key| gsettings_get(schema, key, SUBPROCESS_TIMEOUT),
        )
    }

    #[cfg(target_os = "macos")]
    {
        #[cfg(feature = "macos")]
        {
            crate::macos::reduce_motion()
        }
        #[cfg(not(feature = "macos"))]
        {
            false
        }
    }

    #[cfg(target_os = "windows")]
    {
        #[cfg(feature = "windows")]
        {
            crate::windows::read_reduce_motion().unwrap_or(false)
        }
        #[cfg(not(feature = "windows"))]
        {
            false
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        false
    }
}

// === DetectionContext ===

/// A value cached with the generation of its slot when its detection began.
struct Stamped<T> {
    generation: u64,
    value: T,
}

/// One cached detection: the value, and a generation every invalidation
/// bumps. A value is cached only if no invalidation landed while it was
/// detected, so a fill that began before an OS change and ends after a
/// watcher's invalidation does not cache what it read before the change.
///
/// The lock is held only to clone or replace the entry, never across a
/// detection. Nothing that can panic runs under it, so a poisoned lock still
/// holds a whole entry and is read and written as if it were not poisoned.
struct CacheSlot<T> {
    value: RwLock<Option<Arc<Stamped<T>>>>,
    generation: AtomicU64,
}

/// A fill in progress: the slot's generation and entry when it began.
pub(crate) struct CacheFill<T> {
    generation: u64,
    seen: Option<Arc<Stamped<T>>>,
}

impl<T> CacheFill<T> {
    /// The value the slot held for this fill's generation, if any.
    fn cached(&self) -> Option<&T> {
        self.seen
            .as_deref()
            .filter(|entry| entry.generation == self.generation)
            .map(|entry| &entry.value)
    }
}

impl<T> CacheSlot<T> {
    fn empty() -> Self {
        Self {
            value: RwLock::new(None),
            generation: AtomicU64::new(0),
        }
    }

    // The generation's Acquire loads pair with the Release bump in
    // `invalidate`, which follows its clearing store: a fill that reads the
    // bumped generation also sees the slot cleared, and an entry stamped with
    // an older generation than the one loaded is never returned.
    fn begin_fill(&self) -> CacheFill<T> {
        let generation = self.generation.load(Ordering::Acquire);
        let seen = self
            .value
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        CacheFill { generation, seen }
    }

    /// Cache `value` unless an invalidation landed after `fill` began, or
    /// another fill stored a value since.
    fn finish_fill(&self, fill: CacheFill<T>, value: T) {
        let mut entry = self.value.write().unwrap_or_else(PoisonError::into_inner);
        if self.generation.load(Ordering::Acquire) != fill.generation {
            return;
        }
        let unchanged = match (entry.as_ref(), fill.seen.as_ref()) {
            (Some(now), Some(seen)) => Arc::ptr_eq(now, seen),
            (None, None) => true,
            _ => false,
        };
        if unchanged {
            *entry = Some(Arc::new(Stamped {
                generation: fill.generation,
                value,
            }));
        }
    }

    /// The cached value, or `detect`'s, cached as [`finish_fill`](Self::finish_fill)
    /// caches it.
    fn get_or_fill(&self, detect: impl FnOnce() -> T) -> T
    where
        T: Clone,
    {
        let fill = self.begin_fill();
        if let Some(value) = fill.cached() {
            return value.clone();
        }
        let value = detect();
        self.finish_fill(fill, value.clone());
        value
    }

    /// The cached value, if any.
    #[cfg(test)]
    fn get(&self) -> Option<T>
    where
        T: Clone,
    {
        self.begin_fill().cached().cloned()
    }

    fn invalidate(&self) {
        let mut entry = self.value.write().unwrap_or_else(PoisonError::into_inner);
        *entry = None;
        self.generation.fetch_add(1, Ordering::Release);
    }
}

/// Process-wide detection cache.
///
/// Provides "cache on first read" semantics for OS detection queries
/// (`is_dark`, `reduced_motion`, `accessibility_preferences`, `icon_theme`,
/// `linux_desktop`) and
/// per-field invalidation for watchers that need fresh data.
///
/// Obtain the process-wide instance via [`system()`].
///
/// # Thread Safety
///
/// Each field is behind a [`std::sync::RwLock`], held only while its cached
/// value is read or replaced, never while a value is detected. A value
/// detected while an invalidation of its field lands is returned to its
/// caller but not cached.
pub struct DetectionContext {
    is_dark: CacheSlot<bool>,
    reduced_motion: CacheSlot<bool>,
    reader_accessibility: CacheSlot<crate::AccessibilityPreferences>,
    icon_theme: CacheSlot<Result<String, IconThemeFailure>>,
    #[cfg(target_os = "linux")]
    linux_desktop: CacheSlot<LinuxDesktop>,
    #[cfg(target_os = "linux")]
    refined_linux_desktop: CacheSlot<RefinedDesktop>,
}

impl DetectionContext {
    /// Create an empty context with no cached values.
    pub(crate) fn new() -> Self {
        Self {
            is_dark: CacheSlot::empty(),
            reduced_motion: CacheSlot::empty(),
            reader_accessibility: CacheSlot::empty(),
            icon_theme: CacheSlot::empty(),
            #[cfg(target_os = "linux")]
            linux_desktop: CacheSlot::empty(),
            #[cfg(target_os = "linux")]
            refined_linux_desktop: CacheSlot::empty(),
        }
    }

    /// Whether the system is using a dark color scheme (cached).
    ///
    /// The first call queries the OS and caches the result.
    /// Subsequent calls return the cached value.
    /// Call [`invalidate_is_dark()`](Self::invalidate_is_dark) to
    /// force a re-read on the next call.
    #[must_use]
    pub fn is_dark(&self) -> bool {
        self.is_dark.get_or_fill(detect_is_dark_inner)
    }

    /// Whether the user prefers reduced motion (cached).
    ///
    /// The first call queries the OS and caches the result.
    /// Call [`invalidate_reduced_motion()`](Self::invalidate_reduced_motion)
    /// to force a re-read.
    #[must_use]
    pub fn prefers_reduced_motion(&self) -> bool {
        self.reduced_motion.get_or_fill(detect_reduced_motion_inner)
    }

    /// Begin a platform read whose reduced motion
    /// [`store_reduced_motion`](Self::store_reduced_motion) stores.
    pub(crate) fn begin_reduced_motion(&self) -> CacheFill<bool> {
        self.reduced_motion.begin_fill()
    }

    /// Store the reduced motion a platform reader's context just stated,
    /// unless the cache was invalidated or filled since the read began
    /// (`fill`).
    pub(crate) fn store_reduced_motion(&self, fill: CacheFill<bool>, reduced: bool) {
        self.reduced_motion.finish_fill(fill, reduced);
    }

    /// The OS accessibility preferences (cached), as
    /// [`accessibility_preferences()`](crate::detect::accessibility_preferences)
    /// describes: the platform reader's accessibility block, run on the
    /// first call unless a system read stored it.
    /// Call
    /// [`invalidate_accessibility_preferences()`](Self::invalidate_accessibility_preferences)
    /// to force a re-read.
    #[must_use]
    pub fn accessibility_preferences(&self) -> crate::AccessibilityPreferences {
        self.reader_accessibility_with(reader_accessibility)
    }

    /// The cached reader accessibility block, with `read` run where
    /// nothing is cached.
    pub(crate) fn reader_accessibility_with(
        &self,
        read: impl FnOnce() -> crate::AccessibilityPreferences,
    ) -> crate::AccessibilityPreferences {
        self.reader_accessibility.get_or_fill(read)
    }

    /// Begin a platform read whose accessibility block
    /// [`store_reader_accessibility`](Self::store_reader_accessibility)
    /// stores.
    pub(crate) fn begin_reader_accessibility(&self) -> CacheFill<crate::AccessibilityPreferences> {
        self.reader_accessibility.begin_fill()
    }

    /// Store the accessibility block a platform reader just returned, unless
    /// the cache was invalidated or filled since the read began (`fill`).
    pub(crate) fn store_reader_accessibility(
        &self,
        fill: CacheFill<crate::AccessibilityPreferences>,
        prefs: crate::AccessibilityPreferences,
    ) {
        self.reader_accessibility.finish_fill(fill, prefs);
    }

    /// The current icon theme name (cached), or why none was detected.
    ///
    /// The first call detects the theme from the OS and caches the
    /// outcome, a failure included, so a failed detection is not
    /// repeated on every call; subsequent calls return the cached
    /// outcome. Call
    /// [`invalidate_icon_theme()`](Self::invalidate_icon_theme) to
    /// force a re-read.
    ///
    /// # Errors
    ///
    /// As [`system_icon_theme()`]: no theme stands in for one that could
    /// not be detected.
    pub fn icon_theme(&self) -> crate::Result<String> {
        self.icon_theme_with(detect_icon_theme_inner)
    }

    /// [`icon_theme()`](Self::icon_theme), with `detect` run where
    /// nothing is cached.
    fn icon_theme_with(
        &self,
        detect: impl FnOnce() -> Result<String, IconThemeFailure>,
    ) -> crate::Result<String> {
        self.icon_theme
            .get_or_fill(detect)
            .map_err(|failure| failure.to_error())
    }

    /// The current Linux desktop environment (cached).
    ///
    /// The first call reads `XDG_CURRENT_DESKTOP` and caches the
    /// result. Call
    /// [`invalidate_linux_desktop()`](Self::invalidate_linux_desktop)
    /// to force a re-read.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn linux_desktop(&self) -> LinuxDesktop {
        self.linux_desktop.get_or_fill(detect_linux_desktop)
    }

    /// The desktop the reader, the theme watcher and the icon-theme detection
    /// decide by ([`refine_linux_desktop`]), cached: on an
    /// unrecognised desktop the portal backend is asked over D-Bus (with the
    /// `portal` feature), blocking until it answers, then `kdeglobals` is
    /// looked for. The system reads (`Theme::from_system`,
    /// `from_system_with_preset`, `AccessibilityPreferences::from_system`)
    /// and [`refined_linux_desktop_sync()`](Self::refined_linux_desktop_sync)
    /// fill the cache.
    /// [`invalidate_linux_desktop()`](Self::invalidate_linux_desktop) clears it.
    #[cfg(target_os = "linux")]
    pub(crate) fn refined_linux_desktop(&self) -> RefinedDesktop {
        let fill = self.refined_linux_desktop.begin_fill();
        if let Some(v) = fill.cached() {
            return *v;
        }
        let raw = self.linux_desktop();
        #[cfg(feature = "portal")]
        let portal_backend = if raw == LinuxDesktop::Unknown {
            pollster::block_on(crate::gnome::detect_portal_backend())
        } else {
            None
        };
        #[cfg(not(feature = "portal"))]
        let portal_backend = None;
        let refined = refine_desktop(raw, portal_backend, kdeglobals_exists);
        let without_portal = refine_linux_desktop(raw, None, kdeglobals_exists);
        self.finish_refined_desktop(fill, refined, without_portal);
        refined
    }

    /// Cache `refined`, the desktop just refined. Where the portal changed
    /// the answer (`refined` is not `without_portal`, the desktop refined
    /// without it), the values detected from a desktop are cleared: the
    /// icon theme, dark mode and reduced motion.
    #[cfg(target_os = "linux")]
    fn finish_refined_desktop(
        &self,
        fill: CacheFill<RefinedDesktop>,
        refined: RefinedDesktop,
        without_portal: LinuxDesktop,
    ) {
        self.refined_linux_desktop.finish_fill(fill, refined);
        if refined.desktop != without_portal {
            self.invalidate_icon_theme();
            self.invalidate_is_dark();
            self.invalidate_reduced_motion();
        }
    }

    /// The desktop the platform readers use: the raw `XDG_CURRENT_DESKTOP`
    /// ([`linux_desktop()`](Self::linux_desktop)) where it names a desktop;
    /// for [`LinuxDesktop::Unknown`], the desktop the portal backend named at
    /// the last system read (`Theme::from_system`, `from_system_with_preset`,
    /// `AccessibilityPreferences::from_system`, with the `portal` feature),
    /// else KDE where the user's `kdeglobals` exists (with the `kde`
    /// feature), else `Unknown`. The reader, the theme watcher and the icon-theme
    /// detection decide by it, and the icon enums
    /// native-theme-build generates pick their per-desktop names by it.
    ///
    /// It is the desktop a system read refines and caches, so the answer is
    /// the same before and after one: where nothing is cached, this call
    /// refines it as a system read does, asking the portal backend on an
    /// unrecognised desktop (with the `portal` feature) and caching the
    /// answer. The first call on a desktop `XDG_CURRENT_DESKTOP` does not
    /// name can therefore block until the portal answers, at most its
    /// 2-second deadline.
    /// [`invalidate_linux_desktop()`](Self::invalidate_linux_desktop) clears
    /// the cached desktop.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn refined_linux_desktop_sync(&self) -> LinuxDesktop {
        self.refined_linux_desktop().desktop
    }

    /// Clear the cached dark-mode value.
    pub fn invalidate_is_dark(&self) {
        self.is_dark.invalidate();
    }

    /// Clear the cached reduced-motion value.
    pub fn invalidate_reduced_motion(&self) {
        self.reduced_motion.invalidate();
    }

    /// Clear the cached accessibility preferences.
    pub fn invalidate_accessibility_preferences(&self) {
        self.reader_accessibility.invalidate();
    }

    /// Clear the cached icon theme, or the cached failure to detect one.
    pub fn invalidate_icon_theme(&self) {
        self.icon_theme.invalidate();
    }

    /// Clear the cached Linux desktop environment, the desktop refined from
    /// it, and what was detected from that desktop: the icon theme, dark
    /// mode, reduced motion and the accessibility preferences.
    #[cfg(target_os = "linux")]
    pub fn invalidate_linux_desktop(&self) {
        self.linux_desktop.invalidate();
        self.refined_linux_desktop.invalidate();
        self.invalidate_icon_theme();
        self.invalidate_is_dark();
        self.invalidate_reduced_motion();
        self.invalidate_accessibility_preferences();
    }

    /// Clear all cached values.
    pub fn invalidate_all(&self) {
        self.invalidate_is_dark();
        self.invalidate_reduced_motion();
        self.invalidate_accessibility_preferences();
        self.invalidate_icon_theme();
        #[cfg(target_os = "linux")]
        self.invalidate_linux_desktop();
    }
}

/// Return the process-wide default [`DetectionContext`].
///
/// This is a lazily-initialized singleton. The first call creates it;
/// all subsequent calls return the same instance.
pub fn system() -> &'static DetectionContext {
    static INSTANCE: std::sync::OnceLock<DetectionContext> = std::sync::OnceLock::new();
    INSTANCE.get_or_init(DetectionContext::new)
}

/// Inner icon theme detection, delegating to platform-specific logic.
///
/// On Linux, dispatches by desktop environment. On macOS/iOS/Windows,
/// returns the compile-time constant; elsewhere, the platform's failure.
fn detect_icon_theme_inner() -> Result<String, IconThemeFailure> {
    icon_theme::detect_icon_theme_outcome()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod reduced_motion_tests {
    use super::*;

    #[test]
    fn prefers_reduced_motion_smoke_test() {
        // Smoke test: function should not panic on any platform.
        // Cannot assert a specific value because caching preserves the first call
        // and CI environments have varying accessibility settings.
        let _result = prefers_reduced_motion();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn detect_reduced_motion_inner_linux() {
        // Bypass caching to test actual detection logic.
        // On CI without gsettings, returns false (animations enabled).
        // On developer machines, depends on accessibility settings.
        let result = detect_reduced_motion_inner();
        // Just verify it returns a bool without panicking.
        let _ = result;
    }

    /// `gsetting` for [`desktop_reduce_motion`]: `enable-animations` is
    /// `enabled`; `asked` counts the reads.
    #[cfg(target_os = "linux")]
    fn animations<'a>(
        enabled: &'static str,
        asked: &'a std::cell::Cell<u32>,
    ) -> impl FnOnce(&str, &str) -> Option<String> + 'a {
        move |schema, key| {
            asked.set(asked.get() + 1);
            ((schema, key) == ("org.gnome.desktop.interface", "enable-animations"))
                .then(|| enabled.to_string())
        }
    }

    /// On KDE reduced motion is kdeglobals' `AnimationDurationFactor`, as the
    /// KDE reader reads it, not GNOME's `enable-animations`, which may be
    /// absent or stale there (M1-T6-04); gsettings answers only where
    /// kdeglobals is not read (no `kde` feature).
    #[cfg(target_os = "linux")]
    #[test]
    fn kde_reduced_motion_is_kdeglobals_not_gsettings() {
        let asked = std::cell::Cell::new(0);
        let portal = || -> Option<bool> { panic!("KDE does not ask the portal") };
        assert!(desktop_reduce_motion(
            LinuxDesktop::Kde,
            || Some(true),
            portal,
            animations("true", &asked)
        ));
        assert!(!desktop_reduce_motion(
            LinuxDesktop::Kde,
            || Some(false),
            portal,
            animations("false", &asked)
        ));
        assert_eq!(asked.get(), 0);
        assert!(desktop_reduce_motion(
            LinuxDesktop::Kde,
            || None,
            portal,
            animations("false", &asked)
        ));
        assert_eq!(asked.get(), 1);
    }

    /// On GNOME and Budgie the portal's answer decides, as in the GNOME
    /// reader; without one, gsettings' `enable-animations`.
    #[cfg(target_os = "linux")]
    #[test]
    fn gnome_reduced_motion_is_the_portal_then_gsettings() {
        let asked = std::cell::Cell::new(0);
        let kdeglobals = || -> Option<bool> { panic!("GNOME does not read kdeglobals") };
        for desktop in [LinuxDesktop::Gnome, LinuxDesktop::Budgie] {
            assert!(desktop_reduce_motion(
                desktop,
                kdeglobals,
                || Some(true),
                animations("true", &asked)
            ));
            assert!(!desktop_reduce_motion(
                desktop,
                kdeglobals,
                || Some(false),
                animations("false", &asked)
            ));
            assert_eq!(asked.get(), 0);
            assert!(desktop_reduce_motion(
                desktop,
                kdeglobals,
                || None,
                animations("false", &asked)
            ));
            assert_eq!(asked.get(), 1);
            asked.set(0);
        }
    }

    /// A desktop without a reader answers from gsettings alone.
    #[cfg(target_os = "linux")]
    #[test]
    fn other_desktops_reduced_motion_is_gsettings() {
        let asked = std::cell::Cell::new(0);
        assert!(desktop_reduce_motion(
            LinuxDesktop::Xfce,
            || -> Option<bool> { panic!("XFCE does not read kdeglobals") },
            || -> Option<bool> { panic!("XFCE does not ask the portal") },
            animations("false", &asked)
        ));
        assert!(!desktop_reduce_motion(
            LinuxDesktop::Unknown,
            || None,
            || None,
            |_, _| None
        ));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn detect_reduced_motion_inner_macos() {
        let result = detect_reduced_motion_inner();
        let _ = result;
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn detect_reduced_motion_inner_windows() {
        let result = detect_reduced_motion_inner();
        let _ = result;
    }
}

#[cfg(test)]
mod cache_slot_tests {
    use super::*;

    /// The slot every cached field uses ([`DetectionContext::is_dark`],
    /// [`DetectionContext::linux_desktop`] and the rest): a value detected
    /// across an invalidation is returned, not cached.
    #[test]
    fn a_value_detected_across_an_invalidation_is_not_cached() {
        let slot = CacheSlot::empty();
        assert!(slot.get_or_fill(|| {
            slot.invalidate();
            true
        }));
        assert!(slot.get().is_none());
        assert!(!slot.get_or_fill(|| false));
        assert_eq!(slot.get(), Some(false));
    }

    /// An entry of a generation older than the slot's, which a fill stores
    /// only if its generation check could pass before an invalidation and its
    /// store land after it, is returned by no read.
    #[test]
    fn an_entry_stamped_before_an_invalidation_is_not_returned() {
        let slot = CacheSlot::empty();
        let fill = slot.begin_fill();
        slot.invalidate();
        let stale = Arc::new(Stamped {
            generation: fill.generation,
            value: true,
        });
        *slot.value.write().unwrap_or_else(PoisonError::into_inner) = Some(stale);
        assert!(slot.get().is_none());
        assert!(!slot.get_or_fill(|| false));
        assert_eq!(slot.get(), Some(false));
    }

    #[test]
    fn a_fill_does_not_replace_a_value_stored_since_it_began() {
        let slot = CacheSlot::empty();
        let slow = slot.begin_fill();
        let _ = slot.get_or_fill(|| 2);
        slot.finish_fill(slow, 1);
        assert_eq!(slot.get(), Some(2));
    }

    /// A thread that panicked while it held the slot's lock leaves the slot
    /// read, invalidated and filled as before.
    #[test]
    fn a_poisoned_slot_is_read_and_written_as_before() {
        let slot = CacheSlot::empty();
        assert_eq!(slot.get_or_fill(|| 1), 1);
        let held = std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    let _guard = slot.value.write();
                    std::panic::resume_unwind(Box::new("poison the slot's lock"));
                })
                .join()
        });
        assert!(held.is_err());
        assert!(slot.value.is_poisoned());
        assert_eq!(slot.get(), Some(1));
        slot.invalidate();
        assert!(slot.get().is_none());
        assert_eq!(slot.get_or_fill(|| 2), 2);
        assert_eq!(slot.get(), Some(2));
    }
}

#[cfg(test)]
mod reader_accessibility_tests {
    use super::*;
    use crate::{Contrast, MotionPreference, ThemeContext};

    #[test]
    fn the_default_context_states_the_default_preferences() {
        assert_eq!(
            accessibility_from_context(&ThemeContext::default()),
            crate::AccessibilityPreferences::DEFAULT
        );
    }

    #[test]
    fn each_context_setting_is_its_preference() {
        let context = ThemeContext::default()
            .with_text_scale(1.5)
            .with_motion(MotionPreference::Reduced)
            .with_contrast(Contrast::High)
            .with_reduced_transparency(true);
        let prefs = accessibility_from_context(&context);
        assert_eq!(prefs.text_scaling_factor, 1.5);
        assert!(prefs.reduce_motion);
        assert!(prefs.high_contrast);
        assert!(prefs.reduce_transparency);
    }

    #[test]
    fn no_motion_is_reduced_motion_and_increased_contrast_is_high_contrast() {
        let context = ThemeContext::default()
            .with_motion(MotionPreference::None)
            .with_contrast(Contrast::Increased);
        let prefs = accessibility_from_context(&context);
        assert!(prefs.reduce_motion);
        assert!(prefs.high_contrast);
        assert!(!prefs.reduce_transparency);
        assert_eq!(prefs.text_scaling_factor, 1.0);
    }

    #[test]
    fn the_uncached_read_never_fails() {
        // Smoke test: the platform's reader runs, or its failure gives the
        // readerless preferences; either way a value is returned.
        let prefs = reader_accessibility();
        assert!(prefs.text_scaling_factor.is_finite());
    }
}

#[cfg(test)]
mod detection_context_tests {
    use super::*;

    #[test]
    fn system_returns_same_instance() {
        let a = system() as *const DetectionContext;
        let b = system() as *const DetectionContext;
        assert_eq!(a, b);
    }

    /// A context with every slot filled.
    fn filled() -> DetectionContext {
        let ctx = DetectionContext::new();
        ctx.is_dark.get_or_fill(|| true);
        ctx.reduced_motion.get_or_fill(|| true);
        ctx.reader_accessibility
            .get_or_fill(crate::AccessibilityPreferences::default);
        let _ = ctx.icon_theme.get_or_fill(|| Ok("breeze".to_string()));
        #[cfg(target_os = "linux")]
        ctx.linux_desktop.get_or_fill(|| LinuxDesktop::Kde);
        #[cfg(target_os = "linux")]
        ctx.refined_linux_desktop.get_or_fill(|| RefinedDesktop {
            desktop: LinuxDesktop::Kde,
            by_kdeglobals: false,
        });
        ctx
    }

    /// `invalidate_all` empties every slot. The pattern names each field, so
    /// a slot added to [`DetectionContext`] does not compile until it is
    /// checked here.
    #[test]
    fn invalidate_all_empties_every_slot() {
        let ctx = filled();
        ctx.invalidate_all();
        let DetectionContext {
            is_dark,
            reduced_motion,
            reader_accessibility,
            icon_theme,
            #[cfg(target_os = "linux")]
            linux_desktop,
            #[cfg(target_os = "linux")]
            refined_linux_desktop,
        } = &ctx;
        assert!(is_dark.get().is_none(), "is_dark");
        assert!(reduced_motion.get().is_none(), "reduced_motion");
        assert!(reader_accessibility.get().is_none(), "reader_accessibility");
        assert!(icon_theme.get().is_none(), "icon_theme");
        #[cfg(target_os = "linux")]
        assert!(linux_desktop.get().is_none(), "linux_desktop");
        #[cfg(target_os = "linux")]
        assert!(
            refined_linux_desktop.get().is_none(),
            "refined_linux_desktop"
        );
    }

    /// Clearing the desktop clears what was detected from it: the icon
    /// theme, dark mode, reduced motion and the accessibility preferences.
    #[cfg(target_os = "linux")]
    #[test]
    fn invalidating_the_desktop_clears_what_was_read_from_it() {
        let ctx = filled();
        ctx.invalidate_linux_desktop();
        assert!(ctx.linux_desktop.get().is_none(), "linux_desktop");
        assert!(ctx.refined_linux_desktop.get().is_none(), "refined");
        assert!(ctx.icon_theme.get().is_none(), "icon_theme");
        assert_eq!(ctx.is_dark.get(), None, "is_dark");
        assert_eq!(ctx.reduced_motion.get(), None, "reduced_motion");
        assert!(ctx.reader_accessibility.get().is_none(), "accessibility");
    }

    #[test]
    fn invalidate_is_dark_empties_only_is_dark() {
        let ctx = filled();
        ctx.invalidate_is_dark();
        assert_eq!(ctx.is_dark.get(), None);
        assert_eq!(ctx.reduced_motion.get(), Some(true));
    }

    fn undetected() -> Result<String, IconThemeFailure> {
        Err(IconThemeFailure::for_tests("the test's failing detection"))
    }

    #[test]
    fn a_failed_icon_theme_detection_is_cached_and_reported() {
        let ctx = DetectionContext::new();
        let runs = std::cell::Cell::new(0);
        let detect = || {
            runs.set(runs.get() + 1);
            undetected()
        };
        let first = ctx.icon_theme_with(detect);
        let second = ctx.icon_theme_with(detect);
        assert_eq!(runs.get(), 1, "a failed detection ran again");
        for outcome in [first, second] {
            match outcome {
                Ok(name) => panic!("a failed detection gave the theme {name}"),
                Err(e) => assert!(
                    e.to_string().contains("the test's failing detection"),
                    "got: {e}"
                ),
            }
        }
    }

    #[test]
    fn invalidate_icon_theme_clears_a_cached_failure() {
        let ctx = DetectionContext::new();
        assert!(ctx.icon_theme_with(undetected).is_err());
        ctx.invalidate_icon_theme();
        let theme = ctx.icon_theme_with(|| Ok("breeze".to_string()));
        assert_eq!(theme.ok().as_deref(), Some("breeze"));
    }

    #[test]
    fn invalidate_all_clears_a_cached_failure() {
        let ctx = DetectionContext::new();
        assert!(ctx.icon_theme_with(undetected).is_err());
        ctx.invalidate_all();
        let theme = ctx.icon_theme_with(|| Ok("breeze".to_string()));
        assert_eq!(theme.ok().as_deref(), Some("breeze"));
    }

    fn scaled_by(text_scaling_factor: f32) -> crate::AccessibilityPreferences {
        crate::AccessibilityPreferences {
            text_scaling_factor,
            ..crate::AccessibilityPreferences::default()
        }
    }

    #[test]
    fn a_second_accessibility_read_does_not_run_the_reader() {
        let ctx = DetectionContext::new();
        let runs = std::cell::Cell::new(0);
        let read = || {
            runs.set(runs.get() + 1);
            scaled_by(1.5)
        };
        assert_eq!(ctx.reader_accessibility_with(read), scaled_by(1.5));
        assert_eq!(ctx.reader_accessibility_with(read), scaled_by(1.5));
        assert_eq!(runs.get(), 1, "the second call ran the reader");
    }

    #[test]
    fn a_stored_accessibility_block_is_returned_until_invalidated() {
        let ctx = DetectionContext::new();
        let runs = std::cell::Cell::new(0);
        let read = || {
            runs.set(runs.get() + 1);
            scaled_by(1.25)
        };
        ctx.store_reader_accessibility(ctx.begin_reader_accessibility(), scaled_by(2.0));
        assert_eq!(ctx.reader_accessibility_with(read), scaled_by(2.0));
        assert_eq!(runs.get(), 0, "a stored block ran the reader");
        ctx.invalidate_all();
        assert_eq!(ctx.reader_accessibility_with(read), scaled_by(1.25));
        assert_eq!(runs.get(), 1);
        ctx.invalidate_accessibility_preferences();
        assert_eq!(ctx.reader_accessibility_with(read), scaled_by(1.25));
        assert_eq!(runs.get(), 2);
    }

    #[test]
    fn an_icon_theme_detected_across_an_invalidation_is_not_cached() {
        let ctx = DetectionContext::new();
        let stale = ctx.icon_theme_with(|| {
            ctx.invalidate_icon_theme();
            Ok("breeze".to_string())
        });
        assert_eq!(stale.ok().as_deref(), Some("breeze"));
        let theme = ctx.icon_theme_with(|| Ok("Adwaita".to_string()));
        assert_eq!(theme.ok().as_deref(), Some("Adwaita"));
    }

    #[test]
    fn an_accessibility_block_read_across_an_invalidation_is_not_cached() {
        let ctx = DetectionContext::new();
        let stale = ctx.reader_accessibility_with(|| {
            ctx.invalidate_all();
            scaled_by(1.5)
        });
        assert_eq!(stale, scaled_by(1.5));
        assert_eq!(
            ctx.reader_accessibility_with(|| scaled_by(2.0)),
            scaled_by(2.0)
        );
    }

    /// A synchronous caller gets the desktop a system read refined, portal
    /// answer included, until it is invalidated.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_sync_refined_desktop_is_the_cached_one() {
        let ctx = DetectionContext::new();
        let fill = ctx.refined_linux_desktop.begin_fill();
        let gnome = refine_desktop(LinuxDesktop::Gnome, None, || false);
        ctx.refined_linux_desktop.finish_fill(fill, gnome);
        assert_eq!(ctx.refined_linux_desktop_sync(), LinuxDesktop::Gnome);
        assert_eq!(ctx.refined_linux_desktop(), gnome);
        ctx.invalidate_linux_desktop();
        assert!(ctx.refined_linux_desktop.get().is_none());
    }

    /// A context whose raw desktop is `Unknown` and whose system read refined
    /// it with `portal_backend`, `kdeglobals` absent.
    #[cfg(target_os = "linux")]
    fn refined_unknown(portal_backend: Option<LinuxDesktop>) -> DetectionContext {
        let ctx = DetectionContext::new();
        ctx.linux_desktop
            .finish_fill(ctx.linux_desktop.begin_fill(), LinuxDesktop::Unknown);
        ctx.finish_refined_desktop(
            ctx.refined_linux_desktop.begin_fill(),
            refine_desktop(LinuxDesktop::Unknown, portal_backend, || false),
            LinuxDesktop::Unknown,
        );
        ctx
    }

    /// A portal answer that names another desktop than the refinement
    /// without the portal clears the icon theme, dark mode and reduced
    /// motion, so they are read again from the reader's desktop
    /// (docs/archive/todo_closed.md, *Closed
    /// items from Font DPI*, 'For M4: an unrecognised `XDG_CURRENT_DESKTOP`
    /// with a GNOME portal backend', M4-49).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_portal_answer_that_changes_the_desktop_clears_what_was_read_from_it() {
        let ctx = DetectionContext::new();
        assert_eq!(
            ctx.icon_theme_with(|| Ok("breeze".to_string()))
                .ok()
                .as_deref(),
            Some("breeze")
        );
        assert!(ctx.is_dark.get_or_fill(|| true));
        assert!(ctx.reduced_motion.get_or_fill(|| true));

        let refined = refine_desktop(LinuxDesktop::Unknown, Some(LinuxDesktop::Gnome), || true);
        ctx.finish_refined_desktop(
            ctx.refined_linux_desktop.begin_fill(),
            refined,
            LinuxDesktop::Kde,
        );
        assert_eq!(ctx.refined_linux_desktop_sync(), LinuxDesktop::Gnome);
        assert_eq!(
            ctx.icon_theme_with(|| Ok("Adwaita".to_string()))
                .ok()
                .as_deref(),
            Some("Adwaita")
        );
        assert_eq!(ctx.is_dark.get(), None);
        assert_eq!(ctx.reduced_motion.get(), None);
    }

    /// A portal answer that names the desktop the synchronous refinement
    /// already gave keeps what was read from it.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_portal_answer_that_keeps_the_desktop_keeps_what_was_read() {
        let ctx = DetectionContext::new();
        assert_eq!(
            ctx.icon_theme_with(|| Ok("breeze".to_string()))
                .ok()
                .as_deref(),
            Some("breeze")
        );
        let refined = refine_desktop(LinuxDesktop::Unknown, Some(LinuxDesktop::Kde), || true);
        ctx.finish_refined_desktop(
            ctx.refined_linux_desktop.begin_fill(),
            refined,
            LinuxDesktop::Kde,
        );
        assert_eq!(
            ctx.icon_theme_with(|| Ok("Adwaita".to_string()))
                .ok()
                .as_deref(),
            Some("breeze")
        );
    }

    /// On an unrecognised desktop a system read refined to KDE, dark mode
    /// comes from `kdeglobals` alone with the `kde` feature, as the KDE
    /// reader takes it, light where it states no window colour; on one
    /// refined to GNOME, from gsettings first, then `kdeglobals` where it
    /// states one.
    #[cfg(target_os = "linux")]
    #[test]
    fn dark_mode_follows_the_refined_desktop() {
        let kde = refined_unknown(Some(LinuxDesktop::Kde));
        if cfg!(feature = "kde") {
            assert_eq!(
                desktop_is_dark(&kde, || Some(true), || Some(false)),
                Some(true)
            );
            assert_eq!(desktop_is_dark(&kde, || None, || Some(true)), Some(false));
        } else {
            assert_eq!(desktop_is_dark(&kde, || None, || Some(true)), Some(true));
        }
        let gnome = refined_unknown(Some(LinuxDesktop::Gnome));
        assert_eq!(
            desktop_is_dark(&gnome, || Some(true), || Some(false)),
            Some(false)
        );
        assert_eq!(desktop_is_dark(&gnome, || Some(true), || None), Some(true));
        assert_eq!(desktop_is_dark(&gnome, || None, || None), None);
    }

    /// A `GTK_THEME` of `Adwaita:dark` leaves the desktop's answer, and light
    /// where the desktop gives none.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_gtk_theme_variable_leaves_the_desktop_s_answer() {
        let gnome = refined_unknown(Some(LinuxDesktop::Gnome));
        let var =
            |name: &str| (name == "GTK_THEME").then(|| std::ffi::OsString::from("Adwaita:dark"));
        assert!(!linux_is_dark(&gnome, var, || None, || Some(false)));
        assert!(!linux_is_dark(&gnome, var, || None, || None));
        assert!(linux_is_dark(&gnome, var, || None, || Some(true)));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod parse_linux_desktop_tests {
    use super::*;

    #[test]
    fn detect_kde_simple() {
        assert_eq!(parse_linux_desktop("KDE"), LinuxDesktop::Kde);
    }

    #[test]
    fn detect_kde_colon_separated_after() {
        assert_eq!(parse_linux_desktop("ubuntu:KDE"), LinuxDesktop::Kde);
    }

    #[test]
    fn detect_kde_colon_separated_before() {
        assert_eq!(parse_linux_desktop("KDE:plasma"), LinuxDesktop::Kde);
    }

    #[test]
    fn detect_gnome_simple() {
        assert_eq!(parse_linux_desktop("GNOME"), LinuxDesktop::Gnome);
    }

    #[test]
    fn detect_gnome_ubuntu() {
        assert_eq!(parse_linux_desktop("ubuntu:GNOME"), LinuxDesktop::Gnome);
    }

    #[test]
    fn detect_xfce() {
        assert_eq!(parse_linux_desktop("XFCE"), LinuxDesktop::Xfce);
    }

    #[test]
    fn detect_cinnamon() {
        assert_eq!(parse_linux_desktop("X-Cinnamon"), LinuxDesktop::Cinnamon);
    }

    #[test]
    fn detect_cinnamon_short() {
        assert_eq!(parse_linux_desktop("Cinnamon"), LinuxDesktop::Cinnamon);
    }

    #[test]
    fn detect_mate() {
        assert_eq!(parse_linux_desktop("MATE"), LinuxDesktop::Mate);
    }

    #[test]
    fn detect_lxqt() {
        assert_eq!(parse_linux_desktop("LXQt"), LinuxDesktop::LxQt);
    }

    #[test]
    fn detect_budgie() {
        assert_eq!(parse_linux_desktop("Budgie:GNOME"), LinuxDesktop::Budgie);
    }

    #[test]
    fn detect_empty_string() {
        assert_eq!(parse_linux_desktop(""), LinuxDesktop::Unknown);
    }

    // -- LNXDE-03: Hyprland, Sway, COSMIC, River, Niri map to their own variants --

    #[test]
    fn detect_hyprland() {
        assert_eq!(parse_linux_desktop("Hyprland"), LinuxDesktop::Hyprland);
    }

    #[test]
    fn detect_sway() {
        assert_eq!(parse_linux_desktop("sway"), LinuxDesktop::Sway);
    }

    #[test]
    fn detect_cosmic() {
        assert_eq!(parse_linux_desktop("COSMIC"), LinuxDesktop::CosmicDe);
    }

    #[test]
    fn detect_river() {
        assert_eq!(parse_linux_desktop("river"), LinuxDesktop::River);
    }

    #[test]
    fn detect_niri() {
        assert_eq!(parse_linux_desktop("niri"), LinuxDesktop::Niri);
    }

    #[test]
    fn parses_xdg_wayfire() {
        assert_eq!(parse_linux_desktop("Wayfire"), LinuxDesktop::Wayfire);
        assert_eq!(parse_linux_desktop("Wayfire:GNOME"), LinuxDesktop::Wayfire);
    }

    #[test]
    fn parses_xdg_empty_is_unknown() {
        // Regression guard -- empty XDG_CURRENT_DESKTOP must keep mapping to Unknown
        // even after the Wayfire variant addition.
        assert_eq!(parse_linux_desktop(""), LinuxDesktop::Unknown);
    }

    #[test]
    fn detect_cosmic_full_desktop() {
        assert_eq!(
            parse_linux_desktop("COSMIC:Freedesktop"),
            LinuxDesktop::CosmicDe
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod refine_linux_desktop_tests {
    use super::*;

    fn asked() -> bool {
        panic!("kdeglobals asked where the desktop is already decided")
    }

    /// `XDG_CURRENT_DESKTOP` decides where it names a desktop; the portal
    /// backend, then `kdeglobals`, only where it names none.
    #[test]
    fn the_raw_desktop_then_the_portal_backend_then_kdeglobals() {
        let refine = |raw, portal_backend, kdeglobals_exists: fn() -> bool| {
            refine_linux_desktop(raw, portal_backend, kdeglobals_exists)
        };
        assert_eq!(
            refine(LinuxDesktop::Gnome, Some(LinuxDesktop::Kde), asked),
            LinuxDesktop::Gnome
        );
        assert_eq!(refine(LinuxDesktop::Xfce, None, asked), LinuxDesktop::Xfce);
        assert_eq!(
            refine(LinuxDesktop::Unknown, Some(LinuxDesktop::Kde), asked),
            LinuxDesktop::Kde
        );
        assert_eq!(
            refine(LinuxDesktop::Unknown, Some(LinuxDesktop::Gnome), asked),
            LinuxDesktop::Gnome
        );
        assert_eq!(
            refine(LinuxDesktop::Unknown, None, || true),
            LinuxDesktop::Kde
        );
        assert_eq!(
            refine(LinuxDesktop::Unknown, None, || false),
            LinuxDesktop::Unknown
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod subprocess_tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    /// The timeout of a test whose command finishes: a loaded machine never
    /// takes that long, where it could take `SUBPROCESS_TIMEOUT`'s 2 s, the
    /// readers' design value.
    const GENEROUS: Duration = Duration::from_secs(10);

    /// Whether `program` is an executable file in a `$PATH` directory.
    fn on_path(program: &str) -> bool {
        std::env::var_os("PATH")
            .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(program).is_file()))
    }

    #[test]
    fn poll_intervals_double_from_1_ms_up_to_50_ms() {
        let intervals: Vec<Duration> = poll_intervals().take(10).collect();
        let expected: Vec<Duration> = [1, 2, 4, 8, 16, 32, 50, 50, 50, 50]
            .into_iter()
            .map(Duration::from_millis)
            .collect();
        assert_eq!(intervals, expected);
    }

    #[test]
    fn run_with_timeout_returns_stdout_of_a_successful_command() {
        if !on_path("echo") {
            eprintln!("skipped: echo is not installed");
            return;
        }
        let out = stdout_with_timeout("echo", &["hi"], GENEROUS);
        assert_eq!(out.as_deref().map(str::trim), Some("hi"));
    }

    /// An unsuccessful exit is an output, with its status and its stderr;
    /// [`stdout_with_timeout`] gives `None` for it.
    #[test]
    fn run_with_timeout_returns_the_status_and_stderr_of_a_failing_command() {
        if !on_path("sh") {
            eprintln!("skipped: sh is not installed");
            return;
        }
        let output = run_with_timeout("sh", &["-c", "echo oops >&2; exit 3"], GENEROUS).unwrap();
        assert_eq!(output.status.code(), Some(3));
        assert_eq!(output.stderr, b"oops\n");
        assert_eq!(stdout_with_timeout("sh", &["-c", "exit 3"], GENEROUS), None);
    }

    #[test]
    fn run_with_timeout_reports_a_missing_program_as_not_found() {
        let error = run_with_timeout("nt-test-no-such-program", &[], GENEROUS).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    }

    /// A command that exits at once with no output gives an empty stdout;
    /// the time it took is printed (the schedule test is the timing proof).
    #[test]
    fn run_with_timeout_returns_the_empty_stdout_of_a_quiet_command() {
        if !on_path("true") {
            eprintln!("skipped: true is not installed");
            return;
        }
        let start = Instant::now();
        assert_eq!(
            stdout_with_timeout("true", &[], GENEROUS).as_deref(),
            Some("")
        );
        eprintln!("`true` ran in {:?}", start.elapsed());
    }

    /// Whether a process runs with exactly the command line `cmdline`.
    fn running(cmdline: &str) -> Vec<PathBuf> {
        std::fs::read_dir("/proc")
            .unwrap()
            .flatten()
            .map(|entry| entry.path().join("cmdline"))
            .filter(|path| std::fs::read(path).is_ok_and(|bytes| bytes == cmdline.as_bytes()))
            .collect()
    }

    /// A command that outlives the timeout is killed and reaped, and the
    /// call ends at the timeout, not when the command would have: its sleep
    /// is 30 s, and the 5 s bound leaves a loaded machine room to stall.
    #[test]
    fn run_with_timeout_kills_a_command_that_outlives_the_timeout() {
        if !on_path("sleep") {
            eprintln!("skipped: sleep is not installed");
            return;
        }
        let timeout = Duration::from_millis(100);
        let seconds = format!("30.{}", std::process::id());
        let start = Instant::now();
        let error = run_with_timeout("sleep", &[&seconds], timeout).unwrap_err();
        let elapsed = start.elapsed();
        assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
        assert_eq!(error.to_string(), "timed out after 100ms");
        assert!(
            elapsed >= timeout && elapsed < Duration::from_secs(5),
            "took {elapsed:?}"
        );
        let still_running = running(&format!("sleep\0{seconds}\0"));
        assert!(still_running.is_empty(), "not killed: {still_running:?}");
    }

    /// 100 KiB is more than a Linux pipe holds (65,536 bytes, pipe(7)), so
    /// the command finishes only if its stdout is read while it runs.
    #[test]
    fn run_with_timeout_returns_all_of_an_output_larger_than_a_pipe() {
        if !on_path("sh") || !on_path("head") {
            eprintln!("skipped: sh or head is not installed");
            return;
        }
        let out = stdout_with_timeout("sh", &["-c", "head -c 102400 /dev/zero"], GENEROUS);
        assert_eq!(out.map(|out| out.len()), Some(102_400));
    }

    /// A command that prints without end is cut off at [`LONGEST_OUTPUT`] and reported as that, on
    /// either output: read to its end, it would be a time-out with the memory filled meanwhile.
    #[test]
    fn run_with_timeout_cuts_off_an_endless_output() {
        if !on_path("sh") || !on_path("cat") {
            eprintln!("skipped: sh or cat is not installed");
            return;
        }
        for script in ["exec cat /dev/zero", "exec cat /dev/zero >&2"] {
            let error = run_with_timeout("sh", &["-c", script], GENEROUS).unwrap_err();
            assert_eq!(
                error.to_string(),
                format!("printed more than {LONGEST_OUTPUT} bytes"),
                "{script}"
            );
        }
    }

    /// A process the command leaves running with its stdout keeps the pipe
    /// open after the command exits; the call still ends at the deadline,
    /// not when that process exits: it sleeps 10 s, and the 5 s bound leaves
    /// a loaded machine room to stall.
    #[test]
    fn run_with_timeout_ends_at_the_deadline_when_a_grandchild_holds_stdout() {
        if !on_path("sh") || !on_path("sleep") {
            eprintln!("skipped: sh or sleep is not installed");
            return;
        }
        let script = format!("sleep 10.{} & echo hi", std::process::id());
        let start = Instant::now();
        let error =
            run_with_timeout("sh", &["-c", &script], Duration::from_millis(100)).unwrap_err();
        let elapsed = start.elapsed();
        assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
        assert!(elapsed < Duration::from_secs(5), "took {elapsed:?}");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod config_home_tests {
    use super::*;
    use std::ffi::OsStr;
    use std::path::PathBuf;

    fn config_home(var: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
        xdg_config_home_from(var.map(OsStr::new), home.map(OsStr::new))
    }

    #[test]
    fn an_absolute_xdg_config_home_is_the_config_directory() {
        assert_eq!(
            config_home(Some("/tmp/cfg"), Some("/home/u")),
            Some(PathBuf::from("/tmp/cfg"))
        );
        assert_eq!(
            config_home(Some("/tmp/cfg"), None),
            Some(PathBuf::from("/tmp/cfg"))
        );
    }

    /// Unset, empty and relative are each "not set" (the XDG Base Directory
    /// Specification ignores a relative path).
    #[test]
    fn an_unset_empty_or_relative_xdg_config_home_falls_back_to_home() {
        for var in [None, Some(""), Some("relative/cfg"), Some(".config")] {
            assert_eq!(
                config_home(var, Some("/home/u")),
                Some(PathBuf::from("/home/u/.config")),
                "{var:?}"
            );
        }
    }

    #[test]
    fn without_xdg_config_home_and_home_there_is_no_config_directory() {
        for home in [None, Some("")] {
            for var in [None, Some(""), Some("relative")] {
                assert_eq!(config_home(var, home), None, "{var:?} {home:?}");
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod linux_font_dpi_tests {
    use super::*;

    #[test]
    fn the_font_dpi_is_96_on_every_linux_desktop() {
        assert_eq!(LINUX_FONT_DPI, 96.0);
    }
}
