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

/// How many messages `output` gives for the setting `named`.
fn messages(output: &[u8], named: &str) -> usize {
    let (changed_tx, changed_rx) = mpsc::channel();
    forward(output, named, &changed_tx);
    drop(changed_tx);
    changed_rx.iter().count()
}

/// One message per line that names the setting, whatever value it gives: the line `xfconf-query` starts
/// with, another property and bytes that are no text give none.
#[test]
fn a_line_that_names_the_setting_is_a_change() {
    let gsettings = b"text-scaling-factor: 1.25\ntext-scaling-factor: nonsense\n";
    assert_eq!(messages(gsettings, "text-scaling-factor"), 2);
    let xfconf = b"Start monitoring channel \"xsettings\":\n\nset: /Xft/DPI\nset: /Net/ThemeName\n";
    assert_eq!(messages(xfconf, "/Xft/DPI"), 1);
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

/// Limits L51: a change a running monitor prints reaches the callback, and dropping the monitor ends its
/// process, which would sleep on for 30 s.
#[test]
fn a_monitor_s_line_fires_and_the_drop_ends_it() {
    let (monitor, changed_rx) = fake_monitor("echo started; echo 'dpi: 120.0'; exec sleep 30");
    let process = format!("/proc/{}", monitor.0.id());
    let (shutdown_tx, shutdown_rx) = mpsc::channel::<()>();
    let (fired_tx, fired_rx) = mpsc::channel();
    let watcher = std::thread::spawn(move || {
        super::super::fire_debounced(&changed_rx, &shutdown_rx, |()| true, &|event| {
            let _ = fired_tx.send(event);
        });
    });
    assert_eq!(
        fired_rx.recv_timeout(TIMEOUT),
        Ok(ThemeChangeEvent::Changed)
    );
    assert!(Path::new(&process).exists());
    drop(shutdown_tx);
    watcher.join().unwrap();

    let start = Instant::now();
    drop(monitor);
    assert!(start.elapsed() < TIMEOUT, "took {:?}", start.elapsed());
    assert!(!Path::new(&process).exists(), "{process} is still there");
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

/// A tool that is not installed is no monitor, and its sender is gone with it.
#[test]
fn a_missing_tool_is_not_monitored() {
    let (changed_tx, changed_rx) = mpsc::channel();
    let source = Source::Command {
        program: "nt-test-no-such-program",
        get: &[],
        monitor: &[],
        named: "dpi",
    };
    assert!(monitor(&source, changed_tx).is_none());
    assert_eq!(changed_rx.try_recv(), Err(mpsc::TryRecvError::Disconnected));
}

/// A write to the file, its replacement by a rename and its removal are changes; a write to its
/// neighbour and a read are not. A folder that does not exist is an error.
#[test]
fn a_file_is_watched_through_its_folder() {
    struct Folder(PathBuf);
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let folder = Folder(std::env::temp_dir().join(format!(
        "native-theme-desktop-watcher-{}",
        std::process::id()
    )));
    let _ = std::fs::remove_dir_all(&folder.0);
    std::fs::create_dir_all(&folder.0).unwrap();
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
}
