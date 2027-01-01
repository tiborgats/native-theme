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

/// The default context with the text scale of `desktop`, whose one command gives `output`; no file
/// may be read.
fn by_command(
    desktop: LinuxDesktop,
    output: io::Result<Output>,
) -> (ThemeContext, Option<DiagnosticEntry>) {
    lay_text_scale(
        ThemeContext::default(),
        desktop,
        |_, _| output,
        |path| panic!("{path} is read"),
    )
}

/// The default context with the text scale of LXQt, whose file gives `content`; no command may run.
fn by_file(content: io::Result<String>) -> (ThemeContext, Option<DiagnosticEntry>) {
    lay_text_scale(
        ThemeContext::default(),
        LinuxDesktop::LxQt,
        |program, _| panic!("{program} is run"),
        |_| content,
    )
}

/// Backlog 1155: each desktop's text scale is its own setting's, a font resolution over 96, and the X11
/// font size holds it where the setting is that font's resolution (gnome.md E41 to E52). Before, the
/// context's scale was 1.0 on all four.
#[test]
fn each_desktop_s_setting_is_its_text_scale() {
    for (desktop, value, scale) in [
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
    let session = "[General]\ndpi=48\n\n[Font]\nantialias=true\ndpi=144\nhinting=true\n";
    let (context, diagnostic) = by_file(Ok(session.to_owned()));
    assert_eq!(context.text_scale, 1.5);
    assert_eq!(context.x11_font_text_scale, Some(1.5));
    assert_eq!(diagnostic, None);
}

/// Whether Cinnamon's X11 font size holds its factor is not known (E43): the factor is the text scale,
/// none of it is applied on X11, and the theme says so. Applied there, a font size that holds it would
/// scale the text twice, 2.25 times for 1.5, where it was right before the factor was read.
#[test]
fn a_scale_the_x11_font_may_hold_is_not_applied_on_x11_and_reported() {
    for (value, scale) in [("1.5", 1.5), ("0.5", 0.5), ("3.0", 3.0)] {
        let (context, diagnostic) = by_command(LinuxDesktop::Cinnamon, prints(value));
        assert_eq!(context.text_scale, scale, "{value}");
        assert_eq!(context.x11_font_text_scale, Some(scale), "{value}");
        let message = diagnostic.map(|diagnostic| diagnostic.message);
        assert!(
            message.as_ref().is_some_and(|message| message
                .contains(&format!("text-scaling-factor`: a text scale of {scale}"))
                && message.ends_with("; it is not applied to a window on X11")),
            "{message:?}"
        );
    }
}

/// Each desktop's own tool is run, with the arguments that print its key, and LXQt's own file is read.
#[test]
fn each_desktop_s_own_tool_or_file_is_read() {
    for (desktop, command) in BY_COMMAND {
        let ran = RefCell::new(String::new());
        let _ = lay_text_scale(
            ThemeContext::default(),
            desktop,
            |program, args| {
                *ran.borrow_mut() = format!("{program} {}", args.join(" "));
                prints("96")
            },
            |path| panic!("{path} is read"),
        );
        assert_eq!(*ran.borrow(), command, "{desktop:?}");
    }
    let read = RefCell::new(String::new());
    let _ = lay_text_scale(
        ThemeContext::default(),
        LinuxDesktop::LxQt,
        |program, _| panic!("{program} is run"),
        |path| {
            *read.borrow_mut() = path.to_owned();
            Ok(String::new())
        },
    );
    assert_eq!(*read.borrow(), "lxqt/session.conf");
}

/// MATE's default, 0.0, is no resolution (E44), not one out of range; a `session.conf` without the key
/// leaves LXQt's default, 96 (E50). Neither scales the text, and neither is a fault to report.
#[test]
fn a_setting_that_is_not_set_scales_nothing() {
    for (context, diagnostic) in [
        by_command(LinuxDesktop::Mate, prints("0.0")),
        by_file(Ok(String::new())),
        by_file(Ok("[General]\ndpi=144\n[Font]\nhinting=true\n".to_owned())),
    ] {
        assert_eq!(context, ThemeContext::default());
        assert_eq!(diagnostic, None);
    }
}

/// A desktop no source names a setting for keeps the default: nothing is run and nothing read.
#[test]
fn another_desktop_is_asked_nothing() {
    for desktop in [
        LinuxDesktop::Hyprland,
        LinuxDesktop::Sway,
        LinuxDesktop::River,
        LinuxDesktop::Niri,
        LinuxDesktop::Wayfire,
        LinuxDesktop::CosmicDe,
        LinuxDesktop::Unknown,
    ] {
        let (context, diagnostic) = lay_text_scale(
            ThemeContext::dark(),
            desktop,
            |program, _| panic!("{desktop:?}: {program} is run"),
            |path| panic!("{desktop:?}: {path} is read"),
        );
        assert_eq!(context, ThemeContext::dark());
        assert_eq!(diagnostic, None);
    }
}

/// On X11 the toolkit's own scale holds a font resolution already, so no text is scaled twice: in an
/// X11 session, where no backend is told, and where the program tells it, in any session. Cinnamon's
/// factor is not applied there either, as it may be held (E43).
#[test]
fn a_text_scale_is_not_applied_again_on_x11() {
    let read = [
        by_command(LinuxDesktop::Cinnamon, prints("1.5")).0,
        by_command(LinuxDesktop::Mate, prints("144.0")).0,
        by_command(LinuxDesktop::Xfce, prints("144")).0,
        by_file(Ok("[Font]\ndpi=144\n".to_owned())).0,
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
        for outside in ["NaN", "inf", "-inf", "-1", "-96", "1e30", "-1e30"] {
            assert_not_taken(by_command(desktop, prints(outside)), command, "is outside");
        }
    }
    for (desktop, outside) in [
        (LinuxDesktop::Cinnamon, "0.0"),
        (LinuxDesktop::Cinnamon, "0.49"),
        (LinuxDesktop::Cinnamon, "3.01"),
        (LinuxDesktop::Mate, "47.9"),
        (LinuxDesktop::Mate, "384.1"),
        (LinuxDesktop::Xfce, "0"),
        (LinuxDesktop::Xfce, "47"),
        (LinuxDesktop::Xfce, "385"),
    ] {
        let read = by_command(desktop, prints(outside));
        assert_not_taken(read, "", "is outside");
    }
    for file in ["[Font]\ndpi=\n", "[Font]\ndpi=large\n"] {
        assert_not_taken(
            by_file(Ok(file.to_owned())),
            "`[Font] dpi`",
            "is not a number",
        );
    }
    for file in ["[Font]\ndpi=0\n", "[Font]\ndpi=96000\n"] {
        assert_not_taken(by_file(Ok(file.to_owned())), "`[Font] dpi`", "is outside");
    }
}

/// A `session.conf` that cannot be read is reported.
#[test]
fn a_file_that_cannot_be_read_is_reported() {
    let missing = Err(io::Error::from(io::ErrorKind::NotFound));
    assert_not_taken(by_file(missing), "`[Font] dpi`", "unreadable");
    assert_eq!(
        by_file(Err(io::Error::from(io::ErrorKind::PermissionDenied)))
            .1
            .map(|diagnostic| diagnostic.source),
        Some("lxqt/session.conf")
    );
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
