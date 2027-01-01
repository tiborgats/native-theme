//! The theme change watcher of the Linux desktops without a reader
//! ([`crate::reader::readerless`]): the portal's signals, and for the
//! desktop's own text scale setting, which the portal does not forward, the
//! monitor command of the desktop's tool, or a watch of the file it is kept
//! in.

use std::any::Any;
use std::io::{self, BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::Watcher;

use super::ThemeChangeEvent;
use crate::detect::LinuxDesktop;
use crate::reader::readerless::{Source, text_scale_setting};

/// Watch the settings of `desktop`, one that no reader reads: those the
/// portal forwards, as [`super::gnome::watch_gnome`] does, and the desktop's
/// own text scale setting, where it has one ([`monitor`]). One change of
/// either kind fires once per burst.
///
/// Returns once subscribed, or with `Error::ReaderFailed` when a setup step
/// of the portal's signals failed. Dropping the subscription ends the
/// monitor command.
pub(crate) fn watch_readerless(
    desktop: LinuxDesktop,
    callback: impl Fn(ThemeChangeEvent) + Send + 'static,
) -> crate::Result<super::ThemeSubscription> {
    super::gnome::watch_portal(
        crate::reader_names::DESKTOP_WATCHER,
        move |changed| {
            let config_home = crate::detect::xdg_config_home();
            text_scale_setting(desktop)
                .and_then(|setting| monitor(&setting.source, config_home, changed))
        },
        callback,
    )
}

/// Send a message into `changed` for every change of `source`, a file of
/// which lies in `config_home`, until what this returns is dropped. Where the
/// tool is not installed no message comes, and `None` is returned where the
/// watch cannot start (the file's folder does not exist): the portal's
/// settings are watched all the same, and a read reports what is missing.
fn monitor(
    source: &Source,
    config_home: Option<PathBuf>,
    changed: mpsc::Sender<()>,
) -> Option<Box<dyn Any>> {
    match source {
        Source::Command {
            program,
            monitor,
            named,
            ..
        } => {
            let monitor = CommandMonitor::start(program, monitor, named, changed).ok()?;
            Some(Box::new(monitor))
        }
        Source::File { path, .. } => {
            let watcher = watch_file(config_home?.join(path), changed).ok()?;
            Some(Box::new(watcher))
        }
    }
}

/// The shell script that runs a monitor command, its arguments, for as long
/// as the script's stdin is open. Only this process holds the other end, and
/// the kernel closes it however the process ends, by a signal or a crash too,
/// where no `Drop` runs: started alone, the command would run on until it
/// next prints.
///
/// The command is ended by a second process, which waits for the end of
/// stdin; the script waits for the command and ends that process, so that a
/// command that ends by itself leaves nothing behind, and no process that has
/// its number later is signalled.
const WHILE_STDIN_IS_OPEN: &str = r#"exec 3<&0
"$@" 3<&- &
command=$!
{ read -r _ <&3; kill "$command"; } >/dev/null &
ender=$!
wait "$command"
kill "$ender""#;

/// The longest a drop waits for the script to end its command, which takes
/// some milliseconds. A design value.
const LONGEST_END: Duration = Duration::from_millis(500);

/// A running monitor command, in [`WHILE_STDIN_IS_OPEN`], ended on drop.
struct CommandMonitor(Child);

impl CommandMonitor {
    /// Run `program` with `args`, and send a message into `changed` for each
    /// line it prints that holds `named` ([`forward`]), on a thread that ends
    /// with its output. Both reach the program as they are given: they are
    /// the script's arguments, no part of its text. A program that is not
    /// installed is no error here: its output ends at once.
    fn start(
        program: &str,
        args: &[&str],
        named: &'static str,
        changed: mpsc::Sender<()>,
    ) -> io::Result<Self> {
        let mut child = Command::new("sh")
            .args(["-c", WHILE_STDIN_IS_OPEN, "sh", program])
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let output = child.stdout.take();
        // Held from here on, so that an error below ends the command.
        let monitor = Self(child);
        let output = output.ok_or_else(|| io::Error::other("the command has no output"))?;
        std::thread::Builder::new().spawn(move || forward(output, named, &changed))?;
        Ok(monitor)
    }
}

impl Drop for CommandMonitor {
    fn drop(&mut self) {
        // The output's thread is not joined: a process the command started
        // may hold the output open.
        drop(self.0.stdin.take());
        let start = Instant::now();
        for pause in crate::detect::poll_intervals() {
            match self.0.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) if start.elapsed() < LONGEST_END => std::thread::sleep(pause),
                _ => break,
            }
        }
        if self.0.kill().is_ok() {
            let _ = self.0.wait();
        }
    }
}

/// The most bytes of one line that are kept at once: a longer line is taken
/// in pieces, so that output without a line end takes no more memory than
/// this. A design value.
const LONGEST_LINE: u64 = 4096;

/// Send a message into `changed` for each line of `output` that holds
/// `named`, the setting's name: `gsettings` prints `dpi: 144.0` (gnome.md
/// E114), `xfconf-query` `set: /Xft/DPI`, and when it starts two lines of
/// which neither is a change (E115). What the line says of the value, which
/// `xfconf-query` leaves out, is not read; the next read of the settings
/// checks it. Returns when `output` ends or nobody receives.
fn forward(output: impl Read, named: &str, changed: &mpsc::Sender<()>) {
    let mut output = BufReader::new(output);
    let mut line = Vec::new();
    loop {
        line.clear();
        match output
            .by_ref()
            .take(LONGEST_LINE)
            .read_until(b'\n', &mut line)
        {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if String::from_utf8_lossy(&line).contains(named) && changed.send(()).is_err() {
            break;
        }
    }
}

/// Send a message into `changed` for every write, creation and removal of
/// the file at `path`, whose folder must exist, until the returned watcher is
/// dropped. The folder is watched, as the file is replaced by a rename.
/// Reads are not changes: the callback's own read would raise the next event.
fn watch_file(
    path: PathBuf,
    changed: mpsc::Sender<()>,
) -> notify::Result<notify::RecommendedWatcher> {
    let folder = path
        .parent()
        .ok_or_else(notify::Error::path_not_found)?
        .to_path_buf();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        let written = event.is_ok_and(|event| {
            matches!(
                event.kind,
                notify::EventKind::Modify(_)
                    | notify::EventKind::Create(_)
                    | notify::EventKind::Remove(_)
            ) && event.paths.contains(&path)
        });
        if written {
            let _ = changed.send(());
        }
    })?;
    watcher.watch(&folder, notify::RecursiveMode::NonRecursive)?;
    Ok(watcher)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
