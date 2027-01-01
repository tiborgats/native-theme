use std::path::Path;
use std::time::{Duration, Instant};

use super::*;

/// How long a test waits for an event or a drop before it fails.
const TIMEOUT: Duration = Duration::from_secs(5);

/// A fake monitor: `sh` running `script`, whose lines that hold `dpi` count.
fn fake_monitor(script: &str) -> (CommandMonitor, mpsc::Receiver<()>) {
    let (changed_tx, changed_rx) = mpsc::channel();
    let monitor = CommandMonitor::start("sh", &["-c", script], "dpi", changed_tx).unwrap();
    (monitor, changed_rx)
}

/// A folder of a test's own in the temporary directory, removed on drop.
struct Folder(PathBuf);

impl Folder {
    fn new(tag: &str) -> io::Result<Self> {
        let path = std::env::temp_dir().join(format!(
            "native-theme-desktop-watcher-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A fake monitor that prints one change and then sleeps for 30 s, with the `/proc` folder of its
/// process, not of the script around it: the process writes its number into `folder` first.
fn sleeping_monitor(folder: &Folder) -> io::Result<(CommandMonitor, mpsc::Receiver<()>, PathBuf)> {
    let number = folder.0.join("number");
    let script = r#"echo $$ > "$1"; echo started; echo 'dpi: 120.0'; exec sleep 30"#;
    let (changed_tx, changed_rx) = mpsc::channel();
    let number_path = number.to_string_lossy();
    let args = ["-c", script, "sh", &*number_path];
    let monitor = CommandMonitor::start("sh", &args, "dpi", changed_tx)?;
    assert_eq!(changed_rx.recv_timeout(TIMEOUT), Ok(()));
    let process = Path::new("/proc").join(std::fs::read_to_string(&number)?.trim());
    assert!(process.exists());
    Ok((monitor, changed_rx, process))
}

/// How many messages `output` gives for the setting `named`.
fn messages(output: &[u8], named: &str) -> usize {
    let (changed_tx, changed_rx) = mpsc::channel();
    forward(output, named, &changed_tx);
    drop(changed_tx);
    changed_rx.iter().count()
}

/// The setting's name in the lines of `desktop`'s monitor; `None` where it has no such command.
fn named(desktop: LinuxDesktop) -> Option<&'static str> {
    match text_scale_setting(desktop)?.source {
        Source::Command { named, .. } => Some(named),
        Source::File { .. } => None,
    }
}

/// The lines each desktop's monitor was seen to print for two changes, those it starts with among them
/// (gnome.md E114, E115).
const MONITORS: [(LinuxDesktop, &str); 3] = [
    (
        LinuxDesktop::Cinnamon,
        "text-scaling-factor: 1.25\ntext-scaling-factor: 1.0\n",
    ),
    (LinuxDesktop::Mate, "dpi: 144.0\ndpi: 0.0\n"),
    (
        LinuxDesktop::Xfce,
        "Start monitoring channel \"xsettings\":\n\nset: /Xft/DPI\nset: /Xft/DPI\n",
    ),
];

/// One message per line that names the setting, by the name each desktop's setting gives, whatever value
/// it gives, and none for the lines `xfconf-query` starts with, which would be a change at each start;
/// another property and bytes that are no text give none.
#[test]
fn a_line_that_names_the_setting_is_a_change() {
    for (desktop, lines) in MONITORS {
        let changes = named(desktop).map(|named| messages(lines.as_bytes(), named));
        assert_eq!(changes, Some(2), "{desktop:?}");
    }
    assert_eq!(messages(b"set: /Net/ThemeName\n", "/Xft/DPI"), 0);
    assert_eq!(messages(b"dpi: nonsense\n", "dpi"), 1);
    assert_eq!(messages(b"\xff\xfe\n\n", "dpi"), 0);
    assert_eq!(messages(b"", "dpi"), 0);
    // The last line counts without its line end.
    assert_eq!(messages(b"dpi: 96.0", "dpi"), 1);
}

/// Output that never ends its line is taken in pieces, and the reading ends once nobody receives. Read
/// line by line without a bound, it would fill the memory and give no message at all.
#[test]
fn an_endless_line_is_read_in_pieces() {
    let (changed_tx, changed_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    std::thread::spawn(move || {
        forward(io::repeat(b'd'), "d", &changed_tx);
        let _ = done_tx.send(());
    });
    assert_eq!(changed_rx.recv_timeout(TIMEOUT), Ok(()));
    drop(changed_rx);
    assert_eq!(done_rx.recv_timeout(TIMEOUT), Ok(()));
}

/// Dropping the monitor ends the command itself, which would sleep on for 30 s, and not only the script
/// around it.
#[test]
fn the_drop_ends_the_command() -> io::Result<()> {
    let folder = Folder::new("drop")?;
    let (monitor, _changed_rx, process) = sleeping_monitor(&folder)?;
    let start = Instant::now();
    drop(monitor);
    assert!(start.elapsed() < TIMEOUT, "took {:?}", start.elapsed());
    assert!(!process.exists(), "{} is still there", process.display());
    Ok(())
}

/// The command ends with the program where no `Drop` runs, as the kernel then closes the script's
/// stdin: here it is closed and nothing else is done. Started alone, the command would sleep on.
#[test]
fn the_command_ends_with_the_program() -> io::Result<()> {
    let folder = Folder::new("program")?;
    let (mut monitor, _changed_rx, process) = sleeping_monitor(&folder)?;
    drop(monitor.0.stdin.take());
    let start = Instant::now();
    while process.exists() {
        assert!(start.elapsed() < TIMEOUT, "still there");
        std::thread::sleep(Duration::from_millis(10));
    }
    monitor.0.wait().map(|_| ())
}

/// The arguments reach the command as they are, a quote, a variable and a command of the shell's among
/// them: `echo` prints them back.
#[test]
fn the_arguments_are_no_text_for_the_shell() {
    const ARGUMENT: &str = r#"a  b "c" '$HOME' $(exit 3); exit 4 *"#;
    let (changed_tx, changed_rx) = mpsc::channel();
    let monitor = CommandMonitor::start("echo", &[ARGUMENT], ARGUMENT, changed_tx).unwrap();
    assert_eq!(changed_rx.recv_timeout(TIMEOUT), Ok(()));
    drop(monitor);
}

/// Limits L51: a change a running monitor prints, in the lines each desktop's own was seen to print,
/// reaches the callback.
#[test]
fn a_monitor_s_line_fires() -> io::Result<()> {
    for (desktop, lines) in MONITORS {
        let named = named(desktop).ok_or_else(|| io::Error::other("no monitor command"))?;
        let (changed_tx, changed_rx) = mpsc::channel();
        let args = ["-c", r#"printf %s "$1"; exec sleep 30"#, "sh", lines];
        let monitor = CommandMonitor::start("sh", &args, named, changed_tx)?;
        let (shutdown_tx, shutdown_rx) = mpsc::channel::<()>();
        let (fired_tx, fired_rx) = mpsc::channel();
        let watcher = std::thread::spawn(move || {
            super::super::fire_debounced(&changed_rx, &shutdown_rx, |()| true, &|event| {
                let _ = fired_tx.send(event);
            });
        });
        assert_eq!(
            fired_rx.recv_timeout(TIMEOUT),
            Ok(ThemeChangeEvent::Changed),
            "{desktop:?}"
        );
        drop(shutdown_tx);
        assert!(watcher.join().is_ok());
        drop(monitor);
    }
    Ok(())
}

/// A monitor that ends at once sends nothing more and is no error: its output's thread ends, which the
/// receiver sees, and its drop returns.
#[test]
fn a_monitor_that_ends_is_silent() {
    for script in ["exit 1", "echo no such schema; exit 0"] {
        let (monitor, changed_rx) = fake_monitor(script);
        assert_eq!(
            changed_rx.recv_timeout(TIMEOUT),
            Err(mpsc::RecvTimeoutError::Disconnected),
            "{script}"
        );
        drop(monitor);
    }
}

/// A process the monitor leaves running holds its output open; the drop returns all the same, long
/// before that process ends.
#[test]
fn a_drop_does_not_wait_for_a_held_output() {
    let (monitor, changed_rx) = fake_monitor("sleep 10 & echo dpi; wait");
    assert_eq!(changed_rx.recv_timeout(TIMEOUT), Ok(()));
    let start = Instant::now();
    drop(monitor);
    assert!(start.elapsed() < TIMEOUT, "took {:?}", start.elapsed());
}

/// A tool that is not installed gives no message, and its sender is gone at once.
#[test]
fn a_missing_tool_is_silent() {
    let (changed_tx, changed_rx) = mpsc::channel();
    let missing = "nt-test-no-such-program";
    let monitor = CommandMonitor::start(missing, &[], "dpi", changed_tx).unwrap();
    assert_eq!(
        changed_rx.recv_timeout(TIMEOUT),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
    drop(monitor);
}

/// A setting a tool keeps is watched by its monitor arguments, for the lines that name it: with the
/// arguments of a read, which print another name here, or with no monitor, no message would come.
#[test]
fn a_command_s_setting_is_watched_by_its_monitor() {
    let (changed_tx, changed_rx) = mpsc::channel();
    let source = Source::Command {
        program: "sh",
        get: &["-c", "echo read; exit 1"],
        monitor: &["-c", "echo 'dpi: 120.0'; exec sleep 30"],
        named: "dpi",
    };
    let watch = monitor(&source, None, changed_tx);
    assert_eq!(changed_rx.recv_timeout(TIMEOUT), Ok(()));
    assert!(watch.is_some());
}

/// A setting a file keeps is watched in the config directory, and dropping the watch ends it; without
/// that directory, or without the file's folder in it, there is no watch.
#[test]
fn a_file_s_setting_is_watched_in_the_config_directory() -> io::Result<()> {
    let config_home = Folder::new("config")?;
    let source = Source::File {
        path: "lxqt/session.conf",
        section: "Font",
        key: "dpi",
    };
    for home in [None, Some(config_home.0.clone())] {
        let (changed_tx, _changed_rx) = mpsc::channel();
        assert!(monitor(&source, home, changed_tx).is_none());
    }
    std::fs::create_dir(config_home.0.join("lxqt"))?;
    let (changed_tx, changed_rx) = mpsc::channel();
    let watch = monitor(&source, Some(config_home.0.clone()), changed_tx);
    assert!(watch.is_some());
    std::fs::write(config_home.0.join("lxqt/session.conf"), "[Font]\ndpi=120\n")?;
    assert_eq!(changed_rx.recv_timeout(TIMEOUT), Ok(()));
    drop(watch);
    // The sender goes with the watch: what is left of the write's messages comes, and then the end.
    while changed_rx.recv_timeout(TIMEOUT).is_ok() {}
    assert_eq!(changed_rx.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    Ok(())
}

/// A write to the file, its replacement by a rename and its removal are changes; a write to its
/// neighbour and a read are not. A folder that does not exist is an error.
#[test]
fn a_file_is_watched_through_its_folder() -> io::Result<()> {
    let folder = Folder::new("file")?;
    let file = folder.0.join("session.conf");
    let neighbour = folder.0.join("session.conf.new");

    let (changed_tx, changed_rx) = mpsc::channel();
    let watcher = watch_file(file.clone(), changed_tx).unwrap();
    // No event is in the channel: the last one is older than the pause.
    let settled = || while changed_rx.recv_timeout(Duration::from_millis(300)).is_ok() {};

    std::fs::write(&neighbour, "[Font]\ndpi=120\n").unwrap();
    assert!(
        changed_rx.recv_timeout(Duration::from_millis(300)).is_err(),
        "a neighbour's write is a change"
    );
    std::fs::rename(&neighbour, &file).unwrap();
    assert_eq!(changed_rx.recv_timeout(TIMEOUT), Ok(()), "replaced");
    settled();
    std::fs::write(&file, "[Font]\ndpi=144\n").unwrap();
    assert_eq!(changed_rx.recv_timeout(TIMEOUT), Ok(()), "written");
    settled();
    std::fs::read_to_string(&file).unwrap();
    assert!(
        changed_rx.recv_timeout(Duration::from_millis(300)).is_err(),
        "a read is a change"
    );
    std::fs::remove_file(&file).unwrap();
    assert_eq!(changed_rx.recv_timeout(TIMEOUT), Ok(()), "removed");
    drop(watcher);

    let (changed_tx, _changed_rx) = mpsc::channel();
    assert!(watch_file(folder.0.join("missing/session.conf"), changed_tx).is_err());
    Ok(())
}
