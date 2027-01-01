//! GNOME theme change watcher using XDG Desktop Portal D-Bus signals.

use std::sync::mpsc;

use super::ThemeChangeEvent;

/// The `SettingChanged` namespaces and keys the watcher fires on: the GNOME
/// reader's sources (`gnome/mod.rs`, "Sources"). The portal's GNOME and GTK
/// backends forward a change of a key in `org.gnome.desktop.interface`,
/// `org.gnome.desktop.wm.preferences` or `org.gnome.desktop.a11y.interface`
/// under its schema's name, and the `org.freedesktop.appearance` settings
/// with them (xdg-desktop-portal-gnome 51.0 `src/settings.c:389-438`,
/// `:444-455`; xdg-desktop-portal-gtk 1.15.3 `src/settings.c:266-297`,
/// `:303-314`), and the portal passes each on (xdg-desktop-portal 1.22.1
/// `src/settings.c:240-250`). Whether they forward
/// `org.gnome.desktop.peripherals.mouse` was not read or measured: where they
/// do not, a change of its two keys shows at the next read.
const WATCHED: &[(&str, &str)] = &[
    ("org.freedesktop.appearance", "color-scheme"),
    ("org.freedesktop.appearance", "accent-color"),
    ("org.freedesktop.appearance", "contrast"),
    ("org.freedesktop.appearance", "reduced-motion"),
    ("org.gnome.desktop.interface", "color-scheme"),
    ("org.gnome.desktop.interface", "enable-animations"),
    ("org.gnome.desktop.interface", "font-name"),
    ("org.gnome.desktop.interface", "monospace-font-name"),
    ("org.gnome.desktop.interface", "text-scaling-factor"),
    ("org.gnome.desktop.interface", "overlay-scrolling"),
    ("org.gnome.desktop.interface", "cursor-blink"),
    ("org.gnome.desktop.interface", "cursor-blink-time"),
    ("org.gnome.desktop.interface", "cursor-blink-timeout"),
    ("org.gnome.desktop.interface", "icon-theme"),
    ("org.gnome.desktop.interface", "accent-color"),
    ("org.gnome.desktop.interface", "font-rendering"),
    ("org.gnome.desktop.interface", "font-hinting"),
    ("org.gnome.desktop.interface", "cursor-theme"),
    ("org.gnome.desktop.interface", "cursor-size"),
    ("org.gnome.desktop.wm.preferences", "button-layout"),
    ("org.gnome.desktop.peripherals.mouse", "double-click"),
    ("org.gnome.desktop.peripherals.mouse", "drag-threshold"),
    ("org.gnome.desktop.a11y.interface", "high-contrast"),
    ("org.gnome.desktop.a11y.interface", "show-status-shapes"),
];

/// Whether the watcher fires on the `SettingChanged` of `namespace` `key`.
pub(super) fn watches(namespace: &str, key: &str) -> bool {
    WATCHED.contains(&(namespace, key))
}

/// Whether `signal`, a `SettingChanged`, is of a setting the watcher fires
/// on ([`watches`]); a body that does not decode is not.
fn is_watched(signal: &ashpd::zbus::Message) -> bool {
    signal
        .body()
        .deserialize::<(&str, &str, ashpd::zbus::zvariant::Value<'_>)>()
        .is_ok_and(|(namespace, key, _)| watches(namespace, key))
}

/// Spawn a background thread that watches for GNOME theme changes via D-Bus.
///
/// Subscribes to the `SettingChanged` signal on the
/// `org.freedesktop.portal.Settings` interface, and fires on the settings of
/// [`WATCHED`], once per burst, 300ms after the last of them, at the latest
/// 2000ms after the first ([`super::fire_debounced`]): one change raises a gsettings key's signal
/// and its `org.freedesktop.appearance` setting's. Uses `zbus::blocking` so
/// no async runtime (tokio) is exposed to the consumer.
///
/// The signal iterator is blocking -- it waits for the next D-Bus signal --
/// so it runs on a thread of its own, which passes the watched signals to
/// the watcher thread's debounce. Dropping the
/// [`ThemeSubscription`](super::ThemeSubscription) closes the bus connection
/// first (its platform shutdown), which ends the iterator and its thread,
/// and then drops the `shutdown_tx` sender, which the debounce also checks.
///
/// Returns once the thread is subscribed, or with `Error::ReaderFailed` when
/// a setup step failed.
pub(crate) fn watch_gnome(
    callback: impl Fn(ThemeChangeEvent) + Send + 'static,
) -> crate::Result<super::ThemeSubscription> {
    watch_portal(crate::reader_names::GNOME_WATCHER, |_| {}, callback)
}

/// Watch the portal as [`watch_gnome`] does, its errors under the name
/// `reader`, and with it what `beside` starts: a source of its own that
/// sends a message into the same debounce for each change it sees. What
/// `beside` returns is kept until the watcher ends and is then dropped,
/// which has to end that source. `beside` runs on the watcher thread, before
/// this returns.
pub(super) fn watch_portal<S>(
    reader: &'static str,
    beside: impl FnOnce(mpsc::Sender<()>) -> S + Send + 'static,
    callback: impl Fn(ThemeChangeEvent) + Send + 'static,
) -> crate::Result<super::ThemeSubscription> {
    let (shutdown_tx, shutdown_rx) = mpsc::channel::<()>();

    // The thread hands its bus connection back once it is subscribed, so
    // that the platform shutdown can close it, or the setup step that failed.
    let (ready_tx, ready_rx) = mpsc::channel::<crate::Result<ashpd::zbus::blocking::Connection>>();

    let thread = std::thread::spawn(move || {
        let setup_failed = |step: &str, err: ashpd::zbus::Error| crate::Error::ReaderFailed {
            reader,
            message: format!("{step} failed: {err}"),
        };

        // Create a blocking D-Bus session connection.
        let conn = match ashpd::zbus::blocking::Connection::session() {
            Ok(c) => c,
            Err(err) => {
                let _ = ready_tx.send(Err(setup_failed("connecting to the session bus", err)));
                return;
            }
        };

        // Create a proxy to the XDG Desktop Portal Settings interface.
        let proxy = match ashpd::zbus::blocking::Proxy::new(
            &conn,
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
        ) {
            Ok(p) => p,
            Err(err) => {
                let _ = ready_tx.send(Err(setup_failed("creating the portal Settings proxy", err)));
                return;
            }
        };

        // Subscribe to every SettingChanged: the watched settings span five
        // namespaces, and `is_watched` picks them.
        let signals = match proxy.receive_signal("SettingChanged") {
            Ok(s) => s,
            Err(err) => {
                let _ = ready_tx.send(Err(setup_failed("subscribing to SettingChanged", err)));
                return;
            }
        };

        let (changed_tx, changed_rx) = mpsc::channel::<()>();
        let beside = beside(changed_tx.clone());

        if ready_tx.send(Ok(conn.clone())).is_err() {
            return;
        }

        // Ends when the connection is closed from `ThemeSubscription::drop`:
        // the closed socket ends zbus's message stream, and the iterator
        // returns `None`.
        let signal_thread = std::thread::spawn(move || {
            pass_on(signals.map(|signal| is_watched(&signal)), &changed_tx);
        });
        // Returns when the signal thread and what `beside` started have both
        // ended, or when the subscription is dropped.
        super::fire_debounced(&changed_rx, &shutdown_rx, |()| true, &callback);
        drop(beside);
        drop(changed_rx);
        let _ = signal_thread.join();
    });

    // Receive the connection, or the setup error, from the watcher thread.
    let conn = match ready_rx.recv() {
        Ok(Ok(conn)) => conn,
        Ok(Err(err)) => {
            let _ = thread.join();
            return Err(err);
        }
        Err(_) => {
            let _ = thread.join();
            return Err(crate::Error::ReaderFailed {
                reader,
                message: "failed to start the theme watcher thread".to_owned(),
            });
        }
    };

    // Build the platform shutdown closure: closing the connection fails the
    // socket read the watcher thread is blocked in, so its signal iterator
    // returns `None` and the thread exits before `Drop` joins it. The
    // shutdown is signalled before, so that the debounce finds it when the
    // iterator's end wakes it ([`pass_on`]).
    let shutdown = shutdown_tx.clone();
    let platform_shutdown = Box::new(move || {
        let _ = shutdown.send(());
        let _ = conn.close();
    });

    Ok(super::ThemeSubscription::new(
        shutdown_tx,
        thread,
        Some(platform_shutdown),
    ))
}

/// Send a message into `changed` for each signal that is `watched`, and one
/// more when the signals end. The last wakes the debounce, which sees the
/// shutdown then and not only at its next poll, 200ms later at most: the
/// channel stays open while another source (`watch_portal`'s `beside`) holds
/// a sender. Where the bus went away by itself it counts as a change, or as
/// nothing where no other source is left.
fn pass_on(watched: impl Iterator<Item = bool>, changed: &mpsc::Sender<()>) {
    for is_watched in watched {
        if is_watched && changed.send(()).is_err() {
            return;
        }
    }
    let _ = changed.send(());
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use ashpd::zbus::zvariant::Value;

    /// The signals' end wakes the debounce though another source still holds a sender, as a monitor
    /// does: with the shutdown signalled before, it returns at once, and fires nothing. Without the
    /// last message it would wait out its poll of 200 ms, and with it the thread that drops the
    /// subscription. The quickest of ten is taken, so that a loaded machine does not decide.
    #[test]
    fn the_end_of_the_signals_ends_the_debounce_beside_another_source() {
        let quickest = (0..10)
            .map(|_| {
                let (changed_tx, changed_rx) = mpsc::channel::<()>();
                let (shutdown_tx, shutdown_rx) = mpsc::channel::<()>();
                let (fired_tx, fired_rx) = mpsc::channel();
                let other_source = changed_tx.clone();
                let debounce = std::thread::spawn(move || {
                    super::super::fire_debounced(&changed_rx, &shutdown_rx, |()| true, &|_| {
                        let _ = fired_tx.send(());
                    });
                });
                // The debounce waits for a message by now: 150 ms of its poll are left.
                std::thread::sleep(Duration::from_millis(50));
                let start = Instant::now();
                shutdown_tx.send(()).unwrap();
                super::pass_on([false].into_iter(), &changed_tx);
                assert!(debounce.join().is_ok());
                let elapsed = start.elapsed();
                drop(other_source);
                assert!(fired_rx.try_recv().is_err(), "the end fired");
                elapsed
            })
            .min();
        assert!(
            quickest.is_some_and(|quickest| quickest < Duration::from_millis(50)),
            "{quickest:?}"
        );
    }

    /// One message for each watched signal, and one for their end.
    #[test]
    fn a_watched_signal_and_the_end_are_passed_on() {
        let (changed_tx, changed_rx) = mpsc::channel();
        super::pass_on([true, false, true].into_iter(), &changed_tx);
        assert_eq!(changed_rx.try_iter().count(), 3);
    }

    /// A `SettingChanged` signal for `namespace` `key`, as the portal sends it.
    fn setting_changed(namespace: &str, key: &str, value: Value<'_>) -> ashpd::zbus::Message {
        ashpd::zbus::Message::signal(
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
            "SettingChanged",
        )
        .unwrap()
        .build(&(namespace, key, value))
        .unwrap()
    }

    /// The watcher picks a watched setting out of every `SettingChanged`,
    /// in a gsettings namespace as in `org.freedesktop.appearance`, and
    /// ignores the rest.
    #[test]
    fn a_watched_setting_is_picked_and_the_rest_ignored() {
        let watched = [
            (
                "org.gnome.desktop.interface",
                "font-name",
                Value::from("Cantarell 11"),
            ),
            (
                "org.gnome.desktop.a11y.interface",
                "high-contrast",
                Value::from(true),
            ),
            (
                "org.freedesktop.appearance",
                "color-scheme",
                Value::from(1u32),
            ),
        ];
        for (namespace, key, value) in watched {
            assert!(
                super::is_watched(&setting_changed(namespace, key, value)),
                "{namespace} {key} is not picked"
            );
        }
        let ignored = [
            (
                "org.gnome.desktop.interface",
                "clock-format",
                Value::from("24h"),
            ),
            (
                "org.gnome.desktop.sound",
                "theme-name",
                Value::from("freedesktop"),
            ),
        ];
        for (namespace, key, value) in ignored {
            assert!(
                !super::is_watched(&setting_changed(namespace, key, value)),
                "{namespace} {key} is picked"
            );
        }
    }

    /// egui spec §10.2: dropping the subscription must not wait for the next
    /// `org.freedesktop.appearance` signal. It discriminates only where a
    /// session bus runs `xdg-desktop-portal` (KDE's portal serves
    /// `org.freedesktop.portal.Settings` too); with no bus the watcher thread
    /// ends at once, or `watch_gnome` errs, and the test passes vacuously.
    #[test]
    fn dropping_a_gnome_subscription_returns_without_a_signal() {
        let subscription = match super::watch_gnome(|_| {}) {
            Ok(subscription) => subscription,
            Err(_) => return, // no session bus: nothing to discriminate
        };
        let (done_tx, done_rx) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            drop(subscription);
            let _ = done_tx.send(());
        });
        assert!(
            done_rx.recv_timeout(Duration::from_secs(5)).is_ok(),
            "dropping the GNOME subscription blocked for 5 s: the watcher thread is still \
             inside the blocking signal iterator"
        );
    }
}
