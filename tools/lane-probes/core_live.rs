//! RW6 (the 0.8.4 Windows specification's §7; backlog 277, 1041): the core
//! watcher live, and the Windows icon loader's sizes. Copied by
//! os-probe.yml's `os-probe-live` job into the core lane as
//! `native-theme/examples/probe_live.rs` and built there with the lane's own
//! Cargo.lock:
//!
//! ```text
//! cargo build -p native-theme --example probe_live --features "watch system-icons windows"
//! probe_live watch <seconds> <out.txt>
//! probe_live icons <out.txt>
//! ```
//!
//! `watch`: subscribes with `native_theme::watch::on_theme_change` for the
//! seconds given and writes one line per callback: the Unix time in ms (the
//! clock tools/winui-host/live-run.ps1 stamps its changes with), the event,
//! and what `Theme::from_system` then reads (the body family, size and
//! weight, and the context). The first line is the same read at the start.
//!
//! `icons`: the size and a hash of the pixels `SegoeFluentLoader` gives for
//! every stock name it maps (SHGetStockIconInfo, the system's large icon
//! size) and for three glyph names at 16, 24, 32 and 48 px.
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use native_theme::IconData;
use native_theme::icons::SegoeFluentLoader;

const STOCK: [&str; 16] = [
    "SIID_WARNING",
    "SIID_ERROR",
    "SIID_INFO",
    "SIID_SHIELD",
    "SIID_DELETE",
    "SIID_FIND",
    "SIID_SETTINGS",
    "SIID_PRINTER",
    "SIID_DOCNOASSOC",
    "SIID_FOLDER",
    "SIID_FOLDEROPEN",
    "SIID_RECYCLER",
    "SIID_RECYCLERFULL",
    "SIID_USERS",
    "SIID_HELP",
    "SIID_LOCK",
];
const GLYPHS: [&str; 3] = ["Save", "Copy", "ChromeClose"];
const GLYPH_SIZES: [u32; 4] = [16, 24, 32, 48];

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default()
}

fn system_read() -> String {
    match native_theme::Theme::from_system() {
        Ok(theme) => {
            let resolved = theme.resolve(theme.context());
            let body = &resolved.typography.body;
            format!(
                "body {:?} {} px weight {}; context {:?}",
                body.family,
                body.size_px,
                body.weight,
                theme.context()
            )
        }
        Err(error) => format!("from_system error: {error}"),
    }
}

fn write(path: &str, text: &str) {
    if let Err(error) = std::fs::write(path, text) {
        eprintln!("{path}: {error}");
        std::process::exit(1);
    }
}

fn watch(seconds: u64, path: &str) {
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let start = format!("{} start {}", now_ms(), system_read());
    if let Ok(mut guard) = lines.lock() {
        guard.push(start);
    }
    let sink = Arc::clone(&lines);
    let subscription = native_theme::watch::on_theme_change(move |event| {
        let at = now_ms();
        let line = format!("{at} {event:?} {}", system_read());
        if let Ok(mut guard) = sink.lock() {
            guard.push(line);
        }
    });
    match subscription {
        Ok(subscription) => {
            if let Ok(mut guard) = lines.lock() {
                guard.push(format!("{} subscribed", now_ms()));
            }
            std::thread::sleep(Duration::from_secs(seconds));
            drop(subscription);
        }
        Err(error) => {
            if let Ok(mut guard) = lines.lock() {
                guard.push(format!("{} on_theme_change error: {error}", now_ms()));
            }
        }
    }
    let text = match lines.lock() {
        Ok(guard) => guard.join("\n"),
        Err(poisoned) => poisoned.into_inner().join("\n"),
    };
    write(path, &(text + "\n"));
}

fn fnv(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn icon_text(data: Option<IconData>) -> String {
    match data {
        Some(IconData::Rgba(rgba)) => format!(
            "{} x {} hash {:016x}",
            rgba.width(),
            rgba.height(),
            fnv(rgba.data())
        ),
        Some(IconData::Svg(bytes)) => format!("svg {} bytes", bytes.len()),
        Some(_) => "other".to_owned(),
        None => "none".to_owned(),
    }
}

fn icons(path: &str) {
    let mut out = String::new();
    for name in STOCK {
        let _ = writeln!(
            out,
            "{name} = {:?}",
            icon_text(SegoeFluentLoader::new(name).load())
        );
    }
    for name in GLYPHS {
        for size in GLYPH_SIZES {
            let _ = writeln!(
                out,
                "{name}.{size} = {:?}",
                icon_text(SegoeFluentLoader::new(name).size(size).load())
            );
        }
    }
    write(path, &out);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("watch") => {
            let seconds = args.get(2).and_then(|s| s.parse::<u64>().ok());
            match (seconds, args.get(3)) {
                (Some(seconds), Some(path)) => watch(seconds, path),
                _ => {
                    eprintln!("usage: probe_live watch <seconds> <out.txt>");
                    std::process::exit(2);
                }
            }
        }
        Some("icons") => match args.get(2) {
            Some(path) => icons(path),
            None => {
                eprintln!("usage: probe_live icons <out.txt>");
                std::process::exit(2);
            }
        },
        _ => {
            eprintln!("usage: probe_live watch <seconds> <out.txt> | icons <out.txt>");
            std::process::exit(2);
        }
    }
}
