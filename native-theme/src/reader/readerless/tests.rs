use std::cell::RefCell;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

use super::*;
use crate::query::DisplayBackend;

/// The desktops whose text scale a command prints, with the command.
const BY_COMMAND: [(LinuxDesktop, &str); 3] = [
    (
        LinuxDesktop::Cinnamon,
        "gsettings get org.cinnamon.desktop.interface text-scaling-factor",
    ),
    (
        LinuxDesktop::Mate,
        "gsettings get org.mate.font-rendering dpi",
    ),
    (LinuxDesktop::Xfce, "xfconf-query -c xsettings -p /Xft/DPI"),
];

/// A run that ended with `code` and wrote these.
fn ended(code: i32, stdout: &[u8], stderr: &str) -> io::Result<Output> {
    Ok(Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: stdout.to_vec(),
        stderr: stderr.as_bytes().to_vec(),
    })
}

/// A successful run that printed `value` and a line end.
fn prints(value: &str) -> io::Result<Output> {
    ended(0, format!("{value}\n").as_bytes(), "")
}

/// The default context with the text scale of `desktop`, whose one command gives `output`.
fn by_command(
    desktop: LinuxDesktop,
    output: io::Result<Output>,
) -> (ThemeContext, Option<DiagnosticEntry>) {
    lay_text_scale(ThemeContext::default(), desktop, |_, _| output)
}

/// Backlog 1155: each desktop's text scale is its own setting's, Cinnamon's factor or a font resolution
/// over 96, and the X11 font size holds all of it (gnome.md E41 to E49). Before, the context's scale was
/// 1.0 on all three.
#[test]
fn each_desktop_s_setting_is_its_text_scale() {
    for (desktop, value, scale) in [
        (LinuxDesktop::Cinnamon, "1.5", 1.5),
        (LinuxDesktop::Cinnamon, "0.5", 0.5),
        (LinuxDesktop::Cinnamon, "3.0", 3.0),
        (LinuxDesktop::Cinnamon, "1.0", 1.0),
        (LinuxDesktop::Mate, "120.0", 1.25),
        (LinuxDesktop::Mate, "96.0", 1.0),
        (LinuxDesktop::Xfce, "144", 1.5),
        (LinuxDesktop::Xfce, "96", 1.0),
        (LinuxDesktop::Xfce, "48", 0.5),
        (LinuxDesktop::Xfce, "384", 4.0),
    ] {
        let (context, diagnostic) = by_command(desktop, prints(value));
        assert_eq!(context.text_scale, scale, "{desktop:?} {value}");
        assert_eq!(
            context.x11_font_text_scale,
            Some(scale),
            "{desktop:?} {value}"
        );
        assert_eq!(diagnostic, None, "{desktop:?} {value}");
    }
}

/// Each desktop's own tool is run, with the arguments that print its key.
#[test]
fn each_desktop_s_own_tool_is_run() {
    for (desktop, command) in BY_COMMAND {
        let ran = RefCell::new(String::new());
        let _ = lay_text_scale(ThemeContext::default(), desktop, |program, args| {
            *ran.borrow_mut() = format!("{program} {}", args.join(" "));
            prints("96")
        });
        assert_eq!(*ran.borrow(), command, "{desktop:?}");
    }
}

/// MATE's default, 0.0, and Xfce's -1 are no resolution (E111, E112), not one out of range. Neither
/// scales the text, and neither is a fault to report.
#[test]
fn a_setting_that_is_not_set_scales_nothing() {
    for (context, diagnostic) in [
        by_command(LinuxDesktop::Mate, prints("0.0")),
        by_command(LinuxDesktop::Xfce, prints("-1")),
    ] {
        assert_eq!(context, ThemeContext::default());
        assert_eq!(diagnostic, None);
    }
}

/// A desktop no source names a setting for keeps the default: nothing is run. LXQt is one of them: its
/// `[Font] dpi` enlarges no text and reaches no X11 font size (E50, E52).
#[test]
fn another_desktop_is_asked_nothing() {
    for desktop in [
        LinuxDesktop::LxQt,
        LinuxDesktop::Hyprland,
        LinuxDesktop::Sway,
        LinuxDesktop::River,
        LinuxDesktop::Niri,
        LinuxDesktop::Wayfire,
        LinuxDesktop::CosmicDe,
        LinuxDesktop::Unknown,
    ] {
        let ran = RefCell::new(String::new());
        let (context, diagnostic) = lay_text_scale(ThemeContext::dark(), desktop, |program, _| {
            *ran.borrow_mut() = program.to_owned();
            prints("1.5")
        });
        assert_eq!(*ran.borrow(), "", "{desktop:?}");
        assert_eq!(context, ThemeContext::dark());
        assert_eq!(diagnostic, None);
    }
}

/// On X11 the toolkit's own scale holds the text scale already, so no text is scaled twice: in an X11
/// session, where no backend is told, and where the program tells it, in any session. On Cinnamon at 1.5
/// `Xft.dpi` is 144 (E43), and the factor applied again would make the text 2.25 times as large.
#[test]
fn a_text_scale_is_not_applied_again_on_x11() {
    let read = [
        by_command(LinuxDesktop::Cinnamon, prints("1.5")).0,
        by_command(LinuxDesktop::Mate, prints("144.0")).0,
        by_command(LinuxDesktop::Xfce, prints("144")).0,
    ];
    for context in read {
        for (backend, session, applied) in [
            (None, "x11", 1.0),
            (None, "wayland", 1.5),
            (Some(DisplayBackend::X11), "wayland", 1.0),
            (Some(DisplayBackend::Wayland), "x11", 1.5),
        ] {
            let mut context = context.clone();
            context.display_backend = backend;
            assert_eq!(
                context.applied_text_scale(|| Some(session.to_owned())),
                applied,
                "{context:?} {session}"
            );
        }
    }
}

/// `read` is the default context with one diagnostic, which names `source` and says `reason`.
#[track_caller]
fn assert_not_taken(
    (context, diagnostic): (ThemeContext, Option<DiagnosticEntry>),
    source: &str,
    reason: &str,
) {
    assert_eq!(context, ThemeContext::default(), "{reason}");
    let Some(diagnostic) = diagnostic else {
        panic!("{source}: {reason} is not reported");
    };
    let message = diagnostic.message;
    assert!(message.contains(source), "{message:?} names no {source}");
    assert!(
        message.contains(reason),
        "{message:?} does not say {reason}"
    );
    assert!(
        message.ends_with("; the text scale stays 1.0"),
        "{message:?}"
    );
    assert!(message.len() < 1000, "{} bytes", message.len());
}

/// A command that is missing, hangs, fails or prints no text gives no scale, and the theme says why.
#[test]
fn a_command_that_gives_nothing_is_reported() {
    for (desktop, command) in BY_COMMAND {
        let not_found = Err(io::Error::from(io::ErrorKind::NotFound));
        assert_not_taken(by_command(desktop, not_found), command, "command not found");
        let hung = Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "timed out after 2s",
        ));
        assert_not_taken(by_command(desktop, hung), command, "timed out after 2s");
        let denied = Err(io::Error::from(io::ErrorKind::PermissionDenied));
        assert_not_taken(by_command(desktop, denied), command, "could not run");
        // What a failing command prints is not a value, though it reads as one.
        let failed = ended(1, b"120\n", "No such schema\n");
        assert_not_taken(by_command(desktop, failed), command, "No such schema");
        let not_text = ended(0, &[0xff, 0xfe, b'1'], "");
        assert_not_taken(by_command(desktop, not_text), command, "not UTF-8");
    }
}

/// What a command prints is used only where it is one number within the setting's range: Cinnamon's
/// schema's, and the resolutions that are a text scale of 0.5 to 4.0.
#[test]
fn nonsense_and_values_out_of_range_are_reported() {
    for (desktop, command) in BY_COMMAND {
        for nonsense in ["", "large", "1.5 2", "1,5", "'1.5'", "120\n120", "0x60"] {
            assert_not_taken(
                by_command(desktop, prints(nonsense)),
                command,
                "is not a number",
            );
        }
        for outside in ["NaN", "inf", "-inf", "-2", "-96", "1e30", "-1e30"] {
            assert_not_taken(by_command(desktop, prints(outside)), command, "is outside");
        }
    }
    for (desktop, outside) in [
        (LinuxDesktop::Cinnamon, "0.0"),
        (LinuxDesktop::Cinnamon, "0.49"),
        (LinuxDesktop::Cinnamon, "3.01"),
        (LinuxDesktop::Cinnamon, "-1.0"),
        (LinuxDesktop::Mate, "-1.0"),
        (LinuxDesktop::Mate, "47.9"),
        (LinuxDesktop::Mate, "384.1"),
        (LinuxDesktop::Xfce, "0"),
        (LinuxDesktop::Xfce, "47"),
        (LinuxDesktop::Xfce, "385"),
    ] {
        let read = by_command(desktop, prints(outside));
        assert_not_taken(read, "", "is outside");
    }
}

/// However much a tool prints, the report stays short ([`assert_not_taken`] bounds it).
#[test]
fn a_flood_of_output_is_reported_in_short() {
    let flood = "x".repeat(1_000_000);
    let printed = by_command(LinuxDesktop::Mate, prints(&flood));
    assert_not_taken(printed, "org.mate.font-rendering dpi", "xxx");
    let failed = by_command(LinuxDesktop::Xfce, ended(1, b"", &flood));
    assert_not_taken(failed, "/Xft/DPI", "xxx");
}

/// The commands of one read take no longer together than the GNOME reader's two deadlines of 2 s: with
/// none of that time left no command is started, and with some left a command that hangs is ended by it.
#[test]
fn a_read_s_commands_share_one_bound() {
    assert_eq!(READ_DEADLINE, Duration::from_secs(4));
    for elapsed in [READ_DEADLINE, READ_DEADLINE.saturating_mul(2)] {
        // Started, it would be a program that is not found.
        let not_run = run_after(elapsed, "nt-test-no-such-program", &[]);
        assert_eq!(
            not_run.map(|_| ()).map_err(|e| e.kind()),
            Err(io::ErrorKind::TimedOut)
        );
    }
    let started = run_after(Duration::ZERO, "nt-test-no-such-program", &[]);
    assert_eq!(
        started.map(|_| ()).map_err(|e| e.kind()),
        Err(io::ErrorKind::NotFound)
    );
    // 50 ms are left of the read, where one command alone has 2 s; its sleep is 30 s.
    let left = Duration::from_millis(50);
    let start = Instant::now();
    let hung = run_after(READ_DEADLINE.saturating_sub(left), "sleep", &["30"]);
    assert_eq!(
        hung.map(|_| ()).map_err(|e| e.to_string()),
        Err("timed out after 50ms".to_owned())
    );
    assert!(start.elapsed() < Duration::from_secs(20));
}
