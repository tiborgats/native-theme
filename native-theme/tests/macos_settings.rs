//! Settings of the running macOS changed while the watcher's observers listen:
//! which notification comes on which center, and when the watcher's callback
//! comes.
//!
//! A trial: it changes the user's own accent and scroll bars by `defaults`, as
//! another process, and puts them back, so it runs only with `--ignored`, and CI
//! runs it on its macOS image (`scripts/check_macos_settings.sh`):
//!
//! `cargo test -p native-theme --features __watch-trial --test macos_settings -- --ignored`
//!
//! It prints what came at each step, and the accent and the scroll bars' style
//! of a theme read after it, and judges none of it: what System Settings
//! itself sends with such a change is not known here. So after each change it
//! also sends the distributed notification that browsers listen for beside the
//! change, `AppleColorPreferencesChangedNotification` (WebKit's
//! WebProcessPoolCocoa.mm) and `AppleAquaScrollBarVariantChanged` (Chromium's
//! theme_helper_mac.mm, Firefox's nsLookAndFeel.mm); what follows that is
//! AppKit's answer to it, not to System Settings.
//!
//! It fails where a setting was not written or put back, and where the
//! program's run loop hands on no notification at all.
//!
//! AppKit hands them on through the main thread's run loop, so the target has no
//! test harness: the main thread runs the application, another one the trial,
//! which ends the program.

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[cfg(target_os = "macos")]
mod trial {
    use std::process::Command;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;
    use std::time::{Duration, Instant};

    use dispatch2::run_on_main;
    use native_theme::watch::{on_theme_change, watch_each};
    use native_theme::{Color, Theme};
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

    /// The trial's own distributed notification, which shows that the run loop
    /// hands them on.
    const OWN: &str = "native-theme.watch.trial";
    const ACCENT: &str = "AppleColorPreferencesChangedNotification";
    const SCROLL_BARS: &str = "AppleAquaScrollBarVariantChanged";

    /// How long the run loop may take to hand on the first notification.
    const PATIENCE: Duration = Duration::from_secs(120);

    /// How long the trial listens after a step: longer than the watcher's
    /// longest wait for a burst, 2 s.
    const LISTEN: Duration = Duration::from_secs(8);

    /// What came: a notification and its center, or the watcher's callback.
    type Came = (&'static str, &'static str);

    pub fn run() {
        let mtm = MainThreadMarker::new().expect("main runs on the main thread");
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        let trial = thread::spawn(trial);
        thread::spawn(move || std::process::exit(i32::from(trial.join().is_err())));
        app.run();
    }

    fn trial() {
        let (tx, came) = mpsc::channel::<Came>();
        let each = tx.clone();
        let _each = watch_each(&[OWN, ACCENT, SCROLL_BARS], move |name, center| {
            let _ = each.send((name, center));
        });
        let _watcher = on_theme_change(move |_| {
            let _ = tx.send(("the watcher's callback", "its queue"));
        })
        .expect("the watcher starts");

        let start = Instant::now();
        loop {
            post(OWN);
            if came.recv_timeout(LISTEN).is_ok_and(|(name, _)| name == OWN) {
                break;
            }
            assert!(
                start.elapsed() < PATIENCE,
                "the run loop handed on no notification"
            );
        }
        report("the trial's own notification", &came);

        // The value under which the style is not what it is now.
        let scroll_bars = match read_theme().overlay_scrollbars {
            Some(true) => "Always",
            Some(false) => "WhenScrolling",
            None => panic!("the main thread reads the scroll bars' style"),
        };
        for (name, kind, other, notification) in [
            ("AppleAccentColor", "-int", "0", ACCENT),
            ("AppleShowScrollBars", "-string", scroll_bars, SCROLL_BARS),
        ] {
            let setting = Setting {
                name,
                kind,
                before: read(name),
            };
            // the system's own where the user has `other` already
            let value = (setting.before.as_deref() != Some(other)).then_some(other);
            println!("{name} was {:?}", setting.before);
            setting.set(value);
            assert_eq!(read(name).as_deref(), value, "{name} was not written");
            report(&format!("{name} {value:?} by defaults"), &came);
            post(notification);
            report(&format!("{notification} sent after it"), &came);
            let before = setting.before.clone();
            drop(setting);
            assert_eq!(read(name), before, "{name} was not put back");
            report(&format!("{name} put back"), &came);
            post(notification);
            report(&format!("{notification} sent after it"), &came);
        }
        println!("the settings are as they were");
    }

    /// Prints each thing that comes within [`LISTEN`] of `step`, then what a
    /// theme read holds after it.
    fn report(step: &str, came: &Receiver<Came>) {
        println!("{step}:");
        let start = Instant::now();
        let mut any = false;
        while let Ok((name, place)) = came.recv_timeout(LISTEN.saturating_sub(start.elapsed())) {
            any = true;
            println!("    {name} on {place}, {} ms", start.elapsed().as_millis());
        }
        if !any {
            println!("    nothing came");
        }
        println!("    then {:?}", read_theme());
    }

    /// What the trial changes, as a theme read holds it.
    #[derive(Debug)]
    #[allow(dead_code, reason = "the accent is only printed")]
    struct ThemeRead {
        /// Of the colours for the theme's own scheme and contrast.
        accent: Option<Color>,
        overlay_scrollbars: Option<bool>,
    }

    /// The theme read now, on the main thread: AppKit tells the scroll bars'
    /// style there alone.
    fn read_theme() -> ThemeRead {
        run_on_main(|_| {
            let theme = Theme::from_system().expect("the system's theme is read");
            let context = theme.context();
            let system = theme.system_overrides().expect("macOS' settings");
            ThemeRead {
                accent: system
                    .colors_for(context.scheme, context.contrast)
                    .and_then(|colors| colors.accent),
                overlay_scrollbars: system.overlay_scrollbars,
            }
        })
    }

    /// A global user default, put back as it was when dropped.
    struct Setting {
        name: &'static str,
        kind: &'static str,
        before: Option<String>,
    }

    impl Setting {
        /// Writes the default, or removes it where `value` is `None`.
        fn set(&self, value: Option<&str>) {
            let Self { name, kind, .. } = self;
            let status = match value {
                Some(value) => Command::new("defaults")
                    .args(["write", "-g", name, kind, value])
                    .status(),
                None => Command::new("defaults")
                    .args(["delete", "-g", name])
                    .status(),
            };
            assert!(status.expect("defaults runs").success(), "{name} {value:?}");
        }
    }

    impl Drop for Setting {
        fn drop(&mut self) {
            self.set(self.before.as_deref());
        }
    }

    /// The global user default `name`, `None` where it has none.
    fn read(name: &str) -> Option<String> {
        let output = Command::new("defaults")
            .args(["read", "-g", name])
            .output()
            .expect("defaults runs");
        let value = String::from_utf8(output.stdout).expect("a default in UTF-8");
        output.status.success().then(|| value.trim().to_owned())
    }

    /// Sends the distributed notification `name` from a process of its own.
    fn post(name: &str) {
        let script = format!(
            "ObjC.import('Foundation');
            $.NSDistributedNotificationCenter.defaultCenter
                .postNotificationNameObjectUserInfoDeliverImmediately('{name}', $(), $(), true);
            delay(1);"
        );
        let output = Command::new("osascript")
            .args(["-l", "JavaScript", "-e", &script])
            .output()
            .expect("osascript runs");
        assert!(
            output.status.success(),
            "{name}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn main() {
    let given = |wanted: &str| std::env::args().any(|argument| argument == wanted);
    // cargo nextest asks a target for its tests by `--list`.
    if given("--ignored") && !given("--list") {
        #[cfg(target_os = "macos")]
        trial::run();
    }
}
