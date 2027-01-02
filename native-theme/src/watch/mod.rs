//! Runtime theme change watching.
//!
//! Requires the `watch` feature.
//!
//! This module provides the public API for monitoring OS theme changes at
//! runtime. Call [`on_theme_change()`](crate::watch::on_theme_change) with a callback to start watching;
//! the returned [`ThemeSubscription`] keeps the watcher alive via RAII semantics
//! -- dropping it stops the watcher and joins the background thread (macOS has
//! no watcher thread: dropping it removes the notification observer).
//!
//! # RAII ownership model
//!
//! [`ThemeSubscription`] is an RAII guard. Dropping it stops the watcher and
//! joins the background thread. You **must** bind it to a variable -- if
//! you discard the return value, the watcher is dropped immediately and
//! no events are ever delivered.
//!
//! # Shutdown mechanism
//!
//! When a `ThemeSubscription` is dropped, shutdown proceeds in three phases
//! (on macOS only the first, which removes the observer):
//!
//! 1. **Platform-specific wakeup** -- where the backend has one, it runs
//!    first (GNOME closes its D-Bus connection, Windows posts `WM_QUIT`).
//!    This wakes the background thread's event loop so it can observe the
//!    disconnect.
//! 2. **Channel disconnect** -- the shutdown channel sender is dropped,
//!    causing the receiver in the background thread to see `Disconnected`
//!    on its next `recv()` or `try_recv()`.
//! 3. **Thread join** -- `JoinHandle::join()` blocks until the background
//!    thread exits, ensuring clean shutdown before the guard is gone.
//!
//! # Signal-only events
//!
//! [`ThemeChangeEvent`] carries no theme data. When you receive an event,
//! re-run [`Theme::from_system()`](crate::Theme::from_system)
//! to get the updated theme. Before each event the watcher calls
//! [`detect::invalidate_caches()`](crate::detect::invalidate_caches): the
//! detection values (dark mode, reduced motion, the accessibility
//! preferences, the icon theme and, on Linux, the desktop) stay cached until
//! the caches are cleared, and the OS read takes its icon theme and desktop
//! from them.
//!
//! # Settings no event reports
//!
//! Some settings the reader reads change without an event, or without one that
//! is known to come: on Windows the text scale, the animation switch and the
//! caret's blink time among them, on macOS full keyboard access and font
//! smoothing.
//! [`UnwatchedSettings`] holds them: an application compares it at each
//! activation of a window of its own, and reads the theme again where it
//! differs.
//!
//! # Example
//!
//! ```no_run
//! use std::sync::mpsc;
//!
//! let (tx, rx) = mpsc::channel();
//! let _watcher = native_theme::watch::on_theme_change(move |event| {
//!     let _ = tx.send(event);
//! })?;
//!
//! // On your UI thread:
//! // if let Ok(event) = rx.try_recv() {
//! //     let theme = native_theme::Theme::from_system()?;
//! //     // re-apply theme ...
//! // }
//! # Ok::<(), native_theme::Error>(())
//! ```

#[cfg(all(feature = "watch", feature = "kde", target_os = "linux"))]
mod kde;

#[cfg(all(feature = "watch", feature = "portal", target_os = "linux"))]
mod gnome;

#[cfg(all(feature = "watch", feature = "portal", target_os = "linux"))]
mod readerless;

#[cfg(all(feature = "watch", feature = "macos", target_os = "macos"))]
mod macos;

#[cfg(all(feature = "__watch-trial", target_os = "macos"))]
#[doc(hidden)]
pub use macos::watch_each;

#[cfg(all(feature = "watch", feature = "windows", target_os = "windows"))]
mod windows;

mod unwatched;

pub use unwatched::UnwatchedSettings;

use std::sync::mpsc;
use std::thread::JoinHandle;

/// A signal that the OS theme has changed.
///
/// This enum carries no theme data -- it is a notification only.
/// When you receive an event, call
/// [`Theme::from_system()`](crate::Theme::from_system)
/// to read the updated theme. The watcher has cleared the detection caches
/// ([`detect::invalidate_caches()`](crate::detect::invalidate_caches)) before
/// the event, so the detection values (dark mode, reduced motion, the
/// accessibility preferences, the icon theme and, on Linux, the desktop),
/// from which the OS read takes its icon theme and desktop, are read again.
///
/// # Non-exhaustive
///
/// Future versions may add new variants. Always include a wildcard arm:
///
/// ```ignore
/// match event {
///     ThemeChangeEvent::Changed => { /* ... */ }
///     _ => { /* handle future variants */ }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ThemeChangeEvent {
    /// The OS theme changed.
    Changed,
}

/// RAII guard that keeps a theme watcher alive.
///
/// Holds a background thread and a shutdown channel. When dropped, the
/// channel sender is dropped (signaling shutdown via disconnection) and
/// the background thread is joined. On macOS it holds the notification
/// observer instead, and dropping it removes the observer.
///
/// Note: `ThemeSubscription` is `Send` but not `Sync`. The background thread
/// handle and shutdown channel are not safe to share across threads, but the
/// guard can be moved to a different thread if needed.
///
/// # Dropping
///
/// `Drop` joins the watcher thread: a callback that is running when the drop
/// starts finishes before the drop returns, and none runs after it. A
/// callback may drop its own subscription: the drop then runs on the watcher
/// thread, so it does not join it but detaches it, and the thread exits once
/// the callback returns. On macOS, where there is no watcher thread,
/// dropping removes the observer and waits for a callback already queued to
/// finish; dropped from inside the callback, it returns without waiting, and
/// a notification already queued can still run the callback once.
///
/// Because the drop waits for the callback, it deadlocks if a callback waits
/// on a lock the dropping thread holds, or, on macOS, dispatches
/// synchronously to the main thread while the main thread drops the
/// subscription.
///
/// # Important
///
/// You **must** bind this to a variable. If you discard it, the watcher
/// stops immediately:
///
/// ```ignore
/// // WRONG -- watcher is dropped immediately:
/// on_theme_change(|e| println!("{e:?}"));
///
/// // RIGHT -- watcher lives as long as `_watcher`:
/// let _watcher = on_theme_change(|e| println!("{e:?}")).unwrap();
/// ```
#[must_use]
pub struct ThemeSubscription {
    shutdown_tx: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
    platform_shutdown: Option<Box<dyn FnOnce() + Send>>,
    diagnostics: Vec<crate::DiagnosticEntry>,
}

impl std::fmt::Debug for ThemeSubscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ThemeSubscription")
            .field("shutdown_tx", &self.shutdown_tx)
            .field("thread", &self.thread)
            .field(
                "platform_shutdown",
                &self.platform_shutdown.as_ref().map(|_| "..."),
            )
            .field("diagnostics", &self.diagnostics)
            .finish()
    }
}

impl ThemeSubscription {
    /// What the watcher runs without: one entry for each notification it
    /// watches by and the system refused to send, whose changes are then not
    /// reported. Only Windows' watcher starts so; the others fail to start, or
    /// have all of theirs.
    #[must_use]
    pub fn diagnostics(&self) -> &[crate::DiagnosticEntry] {
        &self.diagnostics
    }

    /// Create a new `ThemeSubscription` from a shutdown channel, thread handle,
    /// and optional platform-specific shutdown action.
    ///
    /// The `platform_shutdown` closure (if `Some`) is called **before** the
    /// channel is dropped during `Drop`, allowing platform backends to wake
    /// their blocked event loops so the thread can observe the disconnect.
    /// Pass `None` on KDE, where the inotify loop polls the channel; GNOME's
    /// backend closes its D-Bus connection here.
    ///
    /// Compiled where a backend exists to call it, and for tests.
    #[cfg(any(
        test,
        all(target_os = "linux", any(feature = "kde", feature = "portal")),
        all(target_os = "windows", feature = "windows"),
    ))]
    pub(crate) fn new(
        shutdown_tx: mpsc::Sender<()>,
        thread: JoinHandle<()>,
        platform_shutdown: Option<Box<dyn FnOnce() + Send>>,
    ) -> Self {
        Self {
            shutdown_tx: Some(shutdown_tx),
            thread: Some(thread),
            platform_shutdown,
            diagnostics: Vec::new(),
        }
    }

    /// The same subscription with these [`diagnostics`](Self::diagnostics).
    #[cfg(any(test, all(target_os = "windows", feature = "windows")))]
    pub(crate) fn with_diagnostics(mut self, diagnostics: Vec<crate::DiagnosticEntry>) -> Self {
        self.diagnostics = diagnostics;
        self
    }

    /// Create a `ThemeSubscription` for a watcher without a thread: dropping
    /// it only runs `platform_shutdown`.
    #[cfg(all(target_os = "macos", feature = "macos"))]
    pub(crate) fn from_platform_shutdown(platform_shutdown: Box<dyn FnOnce() + Send>) -> Self {
        Self {
            shutdown_tx: None,
            thread: None,
            platform_shutdown: Some(platform_shutdown),
            diagnostics: Vec::new(),
        }
    }
}

impl Drop for ThemeSubscription {
    fn drop(&mut self) {
        // Run the platform-specific shutdown action first (PostThreadMessageW
        // WM_QUIT on Windows, Connection::close on GNOME) to wake the blocked
        // event loop so it can observe the channel disconnect; on macOS it
        // removes the notification observer.
        if let Some(shutdown_fn) = self.platform_shutdown.take() {
            shutdown_fn();
        }
        // Drop the sender to signal shutdown (receiver sees Disconnected).
        drop(self.shutdown_tx.take());
        // Join the background thread so it finishes cleanly. A callback that
        // drops its own subscription runs on that thread, and a thread that
        // joins itself fails (EDEADLK): dropping the handle detaches the
        // thread instead, which exits once the callback returns.
        if let Some(handle) = self.thread.take()
            && handle.thread().id() != std::thread::current().id()
        {
            let _ = handle.join();
        }
    }
}

/// Call `callback` with [`ThemeChangeEvent::Changed`], containing a panic:
/// a callback that panics loses that one event, and the watcher keeps
/// running. This holds with the default `panic = "unwind"`; under
/// `panic = "abort"` a panicking callback aborts the process.
#[cfg(any(
    test,
    all(target_os = "linux", any(feature = "kde", feature = "portal")),
    all(target_os = "macos", feature = "macos"),
    all(target_os = "windows", feature = "windows"),
))]
fn fire(callback: &impl Fn(ThemeChangeEvent)) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        callback(ThemeChangeEvent::Changed)
    }));
}

/// How long a watcher waits after the last notification of a burst before
/// it fires: one user action can raise several notifications (KDE writes its
/// files in several steps, `QSaveFile`'s atomic writes; GNOME's portal sends
/// a gsettings key and the `org.freedesktop.appearance` setting it maps to),
/// and the callback fires once for all of them. The value is T20's KDE
/// window, reused on every platform to keep one user action one event: a
/// design value, not a platform fact.
#[cfg(any(
    test,
    all(target_os = "linux", any(feature = "kde", feature = "portal")),
    all(target_os = "macos", feature = "macos"),
    all(target_os = "windows", feature = "windows"),
))]
const DEBOUNCE_MS: u32 = 300;

/// [`DEBOUNCE_MS`] as a [`Duration`](std::time::Duration).
#[cfg(any(
    test,
    all(target_os = "linux", any(feature = "kde", feature = "portal")),
    all(target_os = "macos", feature = "macos"),
    all(target_os = "windows", feature = "windows"),
))]
const DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(DEBOUNCE_MS as u64);

/// The longest a watcher waits after the first notification of a burst
/// before it fires, should the notifications never pause for
/// [`DEBOUNCE_MS`]: a design value, not a platform fact, as no platform
/// states one. It is the bound the crate already gives one system query
/// (`detect::SUBPROCESS_TIMEOUT`, 2 s, which the portal's deadline equals),
/// so a change is reported at the latest about one read's patience after its
/// first message. A real change whose writes last longer is reported twice,
/// which costs one more read.
#[cfg(any(
    test,
    all(target_os = "linux", any(feature = "kde", feature = "portal")),
    all(target_os = "macos", feature = "macos"),
    all(target_os = "windows", feature = "windows"),
))]
const MAX_WAIT_MS: u32 = 2000;

/// [`MAX_WAIT_MS`] as a [`Duration`](std::time::Duration).
#[cfg(any(
    test,
    all(target_os = "linux", any(feature = "kde", feature = "portal")),
    all(target_os = "macos", feature = "macos"),
    all(target_os = "windows", feature = "windows"),
))]
const MAX_WAIT: std::time::Duration = std::time::Duration::from_millis(MAX_WAIT_MS as u64);

/// How long a pending burst still waits before it fires, `since_first` after
/// its first message and `since_last` after its last: until [`DEBOUNCE`]
/// after the last, or [`MAX_WAIT`] after the first where that is sooner;
/// zero once it is due. Every platform's watcher waits by it.
#[cfg(any(
    test,
    all(target_os = "linux", any(feature = "kde", feature = "portal")),
    all(target_os = "macos", feature = "macos"),
    all(target_os = "windows", feature = "windows"),
))]
fn burst_wait(
    since_first: std::time::Duration,
    since_last: std::time::Duration,
) -> std::time::Duration {
    DEBOUNCE
        .saturating_sub(since_last)
        .min(MAX_WAIT.saturating_sub(since_first))
}

/// Fire `callback` once per burst of relevant messages from `events`,
/// [`DEBOUNCE`] after the last of them, at most [`MAX_WAIT`] after the first
/// ([`Debounce`]); `is_relevant` sorts them. Returns
/// when `events` disconnects or `shutdown` is signalled or disconnected,
/// which is checked on every iteration, at least every 200ms.
#[cfg(any(
    test,
    all(target_os = "linux", any(feature = "kde", feature = "portal"))
))]
fn fire_debounced<T>(
    events: &mpsc::Receiver<T>,
    shutdown: &mpsc::Receiver<()>,
    mut is_relevant: impl FnMut(T) -> bool,
    callback: &impl Fn(ThemeChangeEvent),
) {
    use std::time::{Duration, Instant};

    let poll = Duration::from_millis(200);
    let mut debounce = Debounce::default();

    loop {
        match shutdown.try_recv() {
            Ok(()) | Err(mpsc::TryRecvError::Disconnected) => break,
            Err(mpsc::TryRecvError::Empty) => {}
        }

        match events.recv_timeout(debounce.wait(Instant::now(), poll)) {
            Ok(message) => {
                if is_relevant(message) {
                    debounce.note(Instant::now());
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }

        if debounce.take_due(Instant::now()) {
            fire(callback);
        }
    }
}

/// [`fire_debounced`]'s decision: when the first and the last relevant
/// message not yet fired arrived, and whether their burst is due
/// ([`burst_wait`]). Every method takes the time
/// as an argument, so the tests drive it with made-up instants: what a
/// burst fires does not depend on how the test machine schedules threads.
#[cfg(any(
    test,
    all(target_os = "linux", any(feature = "kde", feature = "portal"))
))]
#[derive(Debug, Default)]
struct Debounce {
    /// When the first and the last relevant message not yet fired arrived;
    /// `None` while no burst is pending.
    pending: Option<(std::time::Instant, std::time::Instant)>,
}

#[cfg(any(
    test,
    all(target_os = "linux", any(feature = "kde", feature = "portal"))
))]
impl Debounce {
    /// A relevant message arrived at `now`: the pending burst, or a new
    /// one, is due [`DEBOUNCE`] after it, at most [`MAX_WAIT`] after the
    /// burst's first message.
    fn note(&mut self, now: std::time::Instant) {
        let first = self.pending.map_or(now, |(first, _)| first);
        self.pending = Some((first, now));
    }

    /// How long the pending burst still waits at `now`, `None` while none
    /// is pending.
    fn remaining(&self, now: std::time::Instant) -> Option<std::time::Duration> {
        self.pending.map(|(first, last)| {
            burst_wait(
                now.saturating_duration_since(first),
                now.saturating_duration_since(last),
            )
        })
    }

    /// How long to wait at `now` for the next message: `poll`, or less when
    /// the pending burst is due sooner.
    fn wait(&self, now: std::time::Instant, poll: std::time::Duration) -> std::time::Duration {
        self.remaining(now).map_or(poll, |wait| wait.min(poll))
    }

    /// Whether the pending burst is due at `now` ([`burst_wait`]). A due
    /// burst is cleared, so it fires once.
    fn take_due(&mut self, now: std::time::Instant) -> bool {
        let due = self.remaining(now).is_some_and(|wait| wait.is_zero());
        if due {
            self.pending = None;
        }
        due
    }
}

/// Start watching for OS theme changes.
///
/// The `callback` is invoked on a **background thread** whenever the OS
/// theme changes. To marshal events to your UI thread, send them through
/// a channel:
///
/// ```no_run
/// use std::sync::mpsc;
/// use native_theme::watch::ThemeChangeEvent;
///
/// let (tx, rx) = mpsc::channel();
/// let _watcher = native_theme::watch::on_theme_change(move |event| {
///     let _ = tx.send(event);
/// })?;
///
/// // On UI thread:
/// // match rx.try_recv() {
/// //     Ok(ThemeChangeEvent::Changed) => {
/// //         let theme = native_theme::Theme::from_system()?;
/// //         // re-apply theme ...
/// //     }
/// //     _ => {}
/// // }
/// # Ok::<(), native_theme::Error>(())
/// ```
///
/// Before each call of `callback` the watcher calls
/// [`detect::invalidate_caches()`](crate::detect::invalidate_caches): the
/// detection values (dark mode, reduced motion, the accessibility
/// preferences, the icon theme and, on Linux, the desktop) are cached until
/// then, and the OS read takes its icon theme and desktop from them, so the
/// re-read above sees the changed settings.
///
/// On macOS the change arrives as a distributed notification, which is
/// delivered through the process's main run loop, so the application must be
/// running one in a common mode; every GUI toolkit's event loop does
/// (AppKit's `NSApplication::run`). See Apple's Notification Programming
/// Topics, ["Notification Centers"](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Notifications/Articles/NotificationCenters.html).
/// The callback then runs on a private serial queue, never on the main
/// thread and never twice at once.
///
/// The watcher observes what the platform's reader reads: on KDE `kdeglobals`
/// and `kdedefaults/kdeglobals` in the config directory; on GNOME and Budgie
/// the portal's `SettingChanged` for the `org.freedesktop.appearance` settings
/// and the `org.gnome.desktop.interface`, `org.gnome.desktop.wm.preferences`,
/// `org.gnome.desktop.a11y.interface` and
/// `org.gnome.desktop.peripherals.mouse` keys the reader reads (the last
/// where the portal sends them); on every other Linux desktop the same
/// signal, and the desktop's own text scale setting, which the portal does
/// not forward: Cinnamon's, MATE's and Xfce's
/// through the desktop's tool (`gsettings monitor`, `xfconf-query -m`), a
/// process that runs until the subscription is dropped or the program ends;
/// on macOS
/// the appearance, system-colour, scroller-style and accessibility-display
/// notifications; on Windows `UISettings::ColorValuesChanged`, by which a
/// change of high contrast arrives too, `AdvancedEffectsEnabledChanged`,
/// `TextScaleFactorChanged` and `AutoHideScrollBarsChanged`. The last two did
/// not come when a script had changed the setting and sent `WM_SETTINGCHANGE`.
/// Windows' own Settings app may send them; that was not tried. So the text
/// scale and whether scroll bars hide are in [`UnwatchedSettings`] too, beside
/// the settings no event reports, which an application compares at each
/// activation. An event Windows refuses is named
/// in [`ThemeSubscription::diagnostics`]. One change can raise several notifications, so the
/// callback fires once per burst, 300 ms after the last, and at the latest 2000 ms after the
/// first should they never pause for 300 ms.
///
/// A callback that panics loses that one event: the panic is contained, and
/// the watcher keeps running (with the default `panic = "unwind"`; under
/// `panic = "abort"` the process aborts). A callback may drop the returned
/// [`ThemeSubscription`]; see its "Dropping" section for what a drop waits
/// for.
///
/// On Linux the backend is the one of the desktop the reader is chosen by:
/// KDE's for KDE (with the `kde` feature), GNOME's for GNOME and Budgie (with
/// `portal`), and the portal's with the desktop's own setting for every other
/// (with `portal`). Where a desktop's tool is not installed, its own setting
/// is not watched, and [`Theme::diagnostics`](crate::Theme::diagnostics) of a
/// read names the tool. An unrecognised `XDG_CURRENT_DESKTOP` counts as the desktop of
/// its portal backend once a system read such as
/// [`Theme::from_system`](crate::Theme::from_system) has asked
/// it, else as KDE where the user's `kdeglobals` exists.
///
/// # Errors
///
/// - [`Error::PlatformUnsupported`](crate::Error::PlatformUnsupported) on
///   targets other than Linux, macOS, and Windows.
/// - [`Error::WatchUnavailable`](crate::Error::WatchUnavailable) if the
///   platform's reader feature (`kde` on KDE, `portal` on every other Linux
///   desktop, `macos`, or `windows`) is not enabled.
/// - [`Error::ReaderFailed`](crate::Error::ReaderFailed) if the backend could
///   not start: on KDE, the config directory is unresolved or cannot be
///   watched (missing directory or inotify limit reached); on every other
///   Linux desktop, the watcher thread could not connect to the session bus or
///   subscribe to `SettingChanged`; on Windows, the watcher thread failed to
///   start or subscribe to `UISettings` events. The KDE backend sets up its
///   watch on the calling thread, the portal and Windows backends return once
///   subscribed, and the macOS backend registers its observer on the calling
///   thread without failing.
pub fn on_theme_change(
    callback: impl Fn(ThemeChangeEvent) + Send + 'static,
) -> crate::Result<ThemeSubscription> {
    let callback = invalidating_caches_first(callback);
    #[cfg(target_os = "linux")]
    {
        #[cfg(not(any(feature = "kde", feature = "portal")))]
        let _ = callback;
        match linux_backend(crate::detect::system().refined_linux_desktop_sync()) {
            #[cfg(feature = "kde")]
            Some(LinuxBackend::Kde) => kde::watch_kde(callback),

            #[cfg(feature = "portal")]
            Some(LinuxBackend::Gnome) => gnome::watch_gnome(callback),

            #[cfg(feature = "portal")]
            Some(LinuxBackend::Readerless(desktop)) => {
                readerless::watch_readerless(desktop, callback)
            }

            _ => Err(crate::Error::WatchUnavailable {
                reason: "theme watching not supported for this desktop environment".to_owned(),
            }),
        }
    }

    #[cfg(target_os = "macos")]
    {
        #[cfg(feature = "macos")]
        {
            macos::watch_macos(callback)
        }
        #[cfg(not(feature = "macos"))]
        {
            let _ = callback;
            Err(crate::Error::WatchUnavailable {
                reason: "enable the 'macos' feature for macOS theme watching".to_owned(),
            })
        }
    }

    #[cfg(target_os = "windows")]
    {
        #[cfg(feature = "windows")]
        {
            windows::watch_windows(callback)
        }
        #[cfg(not(feature = "windows"))]
        {
            let _ = callback;
            Err(crate::Error::WatchUnavailable {
                reason: "enable the 'windows' feature for Windows theme watching".to_owned(),
            })
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = callback;
        Err(crate::Error::PlatformUnsupported {
            platform: std::env::consts::OS,
        })
    }
}

/// `callback`, after [`detect::invalidate_caches()`](crate::detect::invalidate_caches)
/// on each event (spec §8, "Watchers"), so that a read in the callback or
/// after it sees the changed settings.
fn invalidating_caches_first(
    callback: impl Fn(ThemeChangeEvent) + Send + 'static,
) -> impl Fn(ThemeChangeEvent) + Send + 'static {
    move |event| {
        crate::detect::invalidate_caches();
        callback(event);
    }
}

/// A Linux watcher backend.
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LinuxBackend {
    /// [`kde::watch_kde`].
    #[cfg(feature = "kde")]
    Kde,
    /// [`gnome::watch_gnome`].
    #[cfg(feature = "portal")]
    Gnome,
    /// [`readerless::watch_readerless`] of this desktop.
    #[cfg(feature = "portal")]
    Readerless(crate::LinuxDesktop),
}

/// The backend that watches `desktop`, the refined desktop the reader is
/// chosen by ([`crate::detect::refine_linux_desktop`]); `None` where there is
/// none without a feature that is off.
#[cfg(target_os = "linux")]
fn linux_backend(desktop: crate::LinuxDesktop) -> Option<LinuxBackend> {
    match desktop {
        #[cfg(feature = "kde")]
        crate::LinuxDesktop::Kde => Some(LinuxBackend::Kde),
        #[cfg(not(feature = "kde"))]
        crate::LinuxDesktop::Kde => None,
        #[cfg(feature = "portal")]
        crate::LinuxDesktop::Gnome | crate::LinuxDesktop::Budgie => Some(LinuxBackend::Gnome),
        #[cfg(feature = "portal")]
        desktop => Some(LinuxBackend::Readerless(desktop)),
        #[cfg(not(feature = "portal"))]
        _ => None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// The callback the watcher runs comes after the detection caches are
    /// cleared: a platform read that began before the event cannot store its
    /// now stale block afterwards. The cache is process-wide and `cargo test`
    /// runs tests as threads of one process, so other tests may fill it with
    /// the machine's own settings meanwhile; the assertions hold whatever
    /// they store, since no other test stores the stale block used here.
    #[test]
    fn the_callback_runs_after_the_caches_are_cleared() {
        let stale = crate::AccessibilityPreferences {
            text_scaling_factor: 1.75,
            ..crate::AccessibilityPreferences::default()
        };
        let detection = crate::detect::system();
        let read_before_the_event = detection.begin_reader_accessibility();
        let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
        let seen_by_callback = std::sync::Arc::clone(&seen);
        let callback = invalidating_caches_first(move |event| {
            *seen_by_callback.lock().unwrap() = Some(event);
        });
        callback(ThemeChangeEvent::Changed);
        assert_eq!(*seen.lock().unwrap(), Some(ThemeChangeEvent::Changed));
        detection.store_reader_accessibility(read_before_the_event, stale.clone());
        assert_ne!(
            detection.reader_accessibility_with(crate::AccessibilityPreferences::default),
            stale
        );
    }

    /// The watcher follows the reader on an unrecognised desktop: a KDE
    /// portal backend gets KDE's watcher (M4-36).
    #[cfg(all(target_os = "linux", feature = "kde"))]
    #[test]
    fn an_unknown_desktop_with_a_kde_portal_is_watched_as_kde() {
        for kdeglobals in [false, true] {
            let desktop = crate::detect::refine_linux_desktop(
                crate::LinuxDesktop::Unknown,
                Some(crate::LinuxDesktop::Kde),
                || kdeglobals,
            );
            assert_eq!(linux_backend(desktop), Some(LinuxBackend::Kde));
        }
    }

    /// A GNOME portal backend gets GNOME's watcher, `kdeglobals` or not.
    #[cfg(all(target_os = "linux", feature = "portal"))]
    #[test]
    fn an_unknown_desktop_with_a_gnome_portal_is_watched_as_gnome() {
        for kdeglobals in [false, true] {
            let desktop = crate::detect::refine_linux_desktop(
                crate::LinuxDesktop::Unknown,
                Some(crate::LinuxDesktop::Gnome),
                || kdeglobals,
            );
            assert_eq!(linux_backend(desktop), Some(LinuxBackend::Gnome));
        }
    }

    /// A desktop without a reader, an unrecognised one that nothing names among them, is watched
    /// through the portal (limits L51): without this nothing on it was. Without the `portal` feature
    /// it has no watcher, and KDE without its own has none either, as its settings are not read.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_desktop_without_a_reader_is_watched_through_the_portal() {
        use crate::LinuxDesktop;

        let unnamed = crate::detect::refine_linux_desktop(LinuxDesktop::Unknown, None, || false);
        for desktop in [
            LinuxDesktop::Cinnamon,
            LinuxDesktop::Mate,
            LinuxDesktop::Xfce,
            LinuxDesktop::LxQt,
            LinuxDesktop::Hyprland,
            LinuxDesktop::CosmicDe,
            unnamed,
        ] {
            #[cfg(feature = "portal")]
            assert_eq!(
                linux_backend(desktop),
                Some(LinuxBackend::Readerless(desktop))
            );
            #[cfg(not(feature = "portal"))]
            assert_eq!(linux_backend(desktop), None);
        }
        #[cfg(not(feature = "kde"))]
        assert_eq!(linux_backend(LinuxDesktop::Kde), None);
    }

    /// The source-to-notification table (M1-T6-08): for each reader, every
    /// source its module lists under `# Sources`, and the notification its
    /// watcher observes for it: a file in the config directory (KDE), a
    /// `namespace key` of the portal's `SettingChanged` (GNOME), a
    /// notification name (macOS) or a `UISettings` event (Windows).
    const SOURCE_NOTIFICATIONS: &[(&str, &str, &str)] = &[
        ("kde", "kdeglobals", "kdeglobals"),
        ("kde", "kdedefaults/kdeglobals", "kdedefaults/kdeglobals"),
        ("kde", "kwinrc", "kwinrc"),
        ("kde", "kdedefaults/kwinrc", "kdedefaults/kwinrc"),
        ("kde", "breezerc", "breezerc"),
        ("kde", "kdedefaults/breezerc", "kdedefaults/breezerc"),
        ("kde", "kcminputrc", "kcminputrc"),
        ("kde", "kdedefaults/kcminputrc", "kdedefaults/kcminputrc"),
        // xdg-desktop-portal-kde's accent is the palette's highlight, which
        // the colour scheme in kdeglobals sets.
        (
            "kde",
            "org.freedesktop.appearance accent-color",
            "kdeglobals",
        ),
        (
            "gnome",
            "org.freedesktop.appearance color-scheme",
            "org.freedesktop.appearance color-scheme",
        ),
        (
            "gnome",
            "org.freedesktop.appearance accent-color",
            "org.freedesktop.appearance accent-color",
        ),
        (
            "gnome",
            "org.freedesktop.appearance contrast",
            "org.freedesktop.appearance contrast",
        ),
        (
            "gnome",
            "org.freedesktop.appearance reduced-motion",
            "org.freedesktop.appearance reduced-motion",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface color-scheme",
            "org.gnome.desktop.interface color-scheme",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface enable-animations",
            "org.gnome.desktop.interface enable-animations",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface font-name",
            "org.gnome.desktop.interface font-name",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface monospace-font-name",
            "org.gnome.desktop.interface monospace-font-name",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface text-scaling-factor",
            "org.gnome.desktop.interface text-scaling-factor",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface overlay-scrolling",
            "org.gnome.desktop.interface overlay-scrolling",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface cursor-blink",
            "org.gnome.desktop.interface cursor-blink",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface cursor-blink-time",
            "org.gnome.desktop.interface cursor-blink-time",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface cursor-blink-timeout",
            "org.gnome.desktop.interface cursor-blink-timeout",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface icon-theme",
            "org.gnome.desktop.interface icon-theme",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface accent-color",
            "org.gnome.desktop.interface accent-color",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface font-rendering",
            "org.gnome.desktop.interface font-rendering",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface font-hinting",
            "org.gnome.desktop.interface font-hinting",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface cursor-theme",
            "org.gnome.desktop.interface cursor-theme",
        ),
        (
            "gnome",
            "org.gnome.desktop.interface cursor-size",
            "org.gnome.desktop.interface cursor-size",
        ),
        (
            "gnome",
            "org.gnome.desktop.wm.preferences button-layout",
            "org.gnome.desktop.wm.preferences button-layout",
        ),
        (
            "gnome",
            "org.gnome.desktop.peripherals.mouse double-click",
            "org.gnome.desktop.peripherals.mouse double-click",
        ),
        (
            "gnome",
            "org.gnome.desktop.peripherals.mouse drag-threshold",
            "org.gnome.desktop.peripherals.mouse drag-threshold",
        ),
        (
            "gnome",
            "org.gnome.desktop.a11y.interface show-status-shapes",
            "org.gnome.desktop.a11y.interface show-status-shapes",
        ),
        (
            "gnome",
            "org.gnome.desktop.a11y.interface high-contrast",
            "org.gnome.desktop.a11y.interface high-contrast",
        ),
        (
            "readerless",
            "org.gnome.desktop.interface color-scheme",
            "org.gnome.desktop.interface color-scheme",
        ),
        (
            "readerless",
            "org.gnome.desktop.interface enable-animations",
            "org.gnome.desktop.interface enable-animations",
        ),
        // The portal forwards no schema of these desktops' own: their tools
        // print each change.
        (
            "readerless",
            "org.cinnamon.desktop.interface text-scaling-factor",
            "gsettings monitor org.cinnamon.desktop.interface text-scaling-factor",
        ),
        (
            "readerless",
            "org.mate.font-rendering dpi",
            "gsettings monitor org.mate.font-rendering dpi",
        ),
        (
            "readerless",
            "xsettings /Xft/DPI",
            "xfconf-query -c xsettings -p /Xft/DPI -m",
        ),
        (
            "macos",
            "AppleInterfaceStyle",
            "AppleInterfaceThemeChangedNotification",
        ),
        ("macos", "NSColor", "NSSystemColorsDidChangeNotification"),
        (
            "macos",
            "NSScroller.preferredScrollerStyle",
            "NSPreferredScrollerStyleDidChangeNotification",
        ),
        (
            "macos",
            "NSWorkspace.accessibilityDisplayOptions",
            "NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification",
        ),
        ("windows", "UISettings.GetColorValue", "ColorValuesChanged"),
        (
            "windows",
            "UISettings.AdvancedEffectsEnabled",
            "AdvancedEffectsEnabledChanged",
        ),
        // Neither of these two came after a script's change (`windows.rs`,
        // "Sources"), so both settings are `UnwatchedSettings`' too.
        (
            "windows",
            "UISettings.TextScaleFactor",
            "TextScaleFactorChanged",
        ),
        (
            "windows",
            "UISettings.AutoHideScrollBars",
            "AutoHideScrollBarsChanged",
        ),
        // A contrast theme changes the system's colours: the watcher was
        // called back for it on both images measured (row W-100 of the 0.8.3
        // facts), by this event as far as can be told.
        ("windows", "SPI_GETHIGHCONTRAST", "ColorValuesChanged"),
        ("windows", "GetSysColor", "ColorValuesChanged"),
    ];

    /// Each reader's module source, whose docs list its sources.
    const READER_MODULES: &[(&str, &str)] = &[
        ("kde", include_str!("../kde/mod.rs")),
        ("gnome", include_str!("../gnome/mod.rs")),
        ("readerless", include_str!("../reader/readerless.rs")),
        ("macos", include_str!("../macos.rs")),
        ("windows", include_str!("../windows.rs")),
    ];

    /// The sources a reader module lists: the first code span of each item
    /// of its `# Sources` doc section.
    fn listed_sources(module: &'static str) -> Vec<&'static str> {
        module
            .lines()
            .skip_while(|line| line.trim_end() != "//! # Sources")
            .skip(1)
            .take_while(|line| line.starts_with("//!") && !line.starts_with("//! #"))
            .filter_map(|line| line.strip_prefix("//! - `"))
            .filter_map(|item| item.split('`').next())
            .collect()
    }

    /// The notifications the table gives for `reader`'s sources.
    #[cfg(any(
        all(target_os = "linux", any(feature = "kde", feature = "portal")),
        all(target_os = "macos", feature = "macos"),
        all(target_os = "windows", feature = "windows"),
    ))]
    fn table_notifications(reader: &str) -> impl Iterator<Item = &'static str> {
        SOURCE_NOTIFICATIONS
            .iter()
            .filter(move |(row_reader, _, _)| *row_reader == reader)
            .map(|(_, _, notification)| *notification)
    }

    /// Every source a reader lists has a row in [`SOURCE_NOTIFICATIONS`],
    /// and every row names a listed source.
    #[test]
    fn every_listed_source_has_a_table_row() {
        for (reader, module) in READER_MODULES {
            let sources = listed_sources(module);
            assert!(!sources.is_empty(), "{reader}: no `# Sources` list");
            for source in &sources {
                assert!(
                    SOURCE_NOTIFICATIONS
                        .iter()
                        .any(|(r, s, _)| r == reader && s == source),
                    "{reader}: the source `{source}` has no row in SOURCE_NOTIFICATIONS"
                );
            }
            for (_, source, _) in SOURCE_NOTIFICATIONS.iter().filter(|(r, _, _)| r == reader) {
                assert!(
                    sources.contains(source),
                    "{reader}: the row for `{source}` names a source the reader does not list"
                );
            }
        }
    }

    /// The KDE watcher observes the file of every KDE row, and no other file.
    #[cfg(all(target_os = "linux", feature = "kde"))]
    #[test]
    fn the_kde_watcher_observes_every_kde_source() {
        for file in table_notifications("kde") {
            assert!(
                kde::WATCHED_FILES.contains(&file),
                "the KDE watcher does not observe `{file}`"
            );
        }
        for file in kde::WATCHED_FILES {
            assert!(
                table_notifications("kde").any(|n| n == *file),
                "the KDE watcher observes `{file}`, which no KDE source row names"
            );
        }
    }

    /// The GNOME watcher fires on the `SettingChanged` of every GNOME row.
    #[cfg(all(target_os = "linux", feature = "portal"))]
    #[test]
    fn the_gnome_watcher_observes_every_gnome_source() {
        for setting in table_notifications("gnome") {
            let (namespace, key) = setting.split_once(' ').unwrap();
            assert!(
                gnome::watches(namespace, key),
                "the GNOME watcher ignores the SettingChanged of `{setting}`"
            );
        }
    }

    /// On the desktops without a reader the watcher observes every row: the portal's `SettingChanged`,
    /// or what the desktop's own setting is watched by; and every such watch has its row.
    #[cfg(all(target_os = "linux", feature = "portal"))]
    #[test]
    fn the_watcher_without_a_reader_observes_every_source() {
        use crate::LinuxDesktop;
        use crate::reader::readerless::text_scale_setting;

        let own: Vec<String> = [
            LinuxDesktop::Cinnamon,
            LinuxDesktop::Mate,
            LinuxDesktop::Xfce,
        ]
        .into_iter()
        .filter_map(text_scale_setting)
        .map(|setting| {
            format!(
                "{} {}",
                setting.tool.program,
                setting.tool.monitor.join(" ")
            )
        })
        .collect();
        assert_eq!(own.len(), 3);
        for notification in table_notifications("readerless") {
            let by_the_portal = notification
                .split_once(' ')
                .is_some_and(|(namespace, key)| gnome::watches(namespace, key));
            assert!(
                by_the_portal || own.iter().any(|watch| watch == notification),
                "nothing observes `{notification}`"
            );
        }
        for watch in &own {
            assert!(
                table_notifications("readerless").any(|n| n == watch),
                "`{watch}` is observed, which no source row names"
            );
        }
    }

    /// Every gsettings key the GNOME reader reads is a listed source.
    #[cfg(all(target_os = "linux", feature = "portal"))]
    #[test]
    fn the_gnome_reader_lists_every_gsetting_it_reads() {
        let sources = listed_sources(include_str!("../gnome/mod.rs"));
        let mut read = Vec::new();
        let _ = crate::gnome::gnome_data(
            None,
            None,
            ashpd::desktop::settings::Contrast::default(),
            None,
            |schema, key| {
                read.push(format!("{schema} {key}"));
                // what makes it read `font-hinting` too
                (key == "font-rendering").then(|| "manual".to_owned())
            },
        );
        assert!(!read.is_empty());
        for setting in &read {
            assert!(
                sources.contains(&setting.as_str()),
                "the GNOME reader reads `{setting}`, which its `# Sources` do not list"
            );
        }
    }

    /// The macOS watcher observes the notification of every macOS row.
    #[cfg(all(target_os = "macos", feature = "macos"))]
    #[test]
    fn the_macos_watcher_observes_every_macos_source() {
        let observed: Vec<&str> = macos::registrations().iter().map(|r| r.name_id).collect();
        for notification in table_notifications("macos") {
            assert!(
                observed.contains(&notification),
                "the macOS watcher does not observe `{notification}`"
            );
        }
    }

    /// The Windows watcher subscribes to the event of every Windows row.
    #[cfg(all(target_os = "windows", feature = "windows"))]
    #[test]
    fn the_windows_watcher_observes_every_windows_source() {
        for event in table_notifications("windows") {
            assert!(
                windows::SUBSCRIBED_EVENTS.contains(&event),
                "the Windows watcher does not subscribe to `{event}`"
            );
        }
    }

    #[test]
    fn theme_change_event_is_debug_clone_eq() {
        let event = ThemeChangeEvent::Changed;
        let cloned = event.clone();
        assert_eq!(event, cloned);
        // Debug
        let debug_str = format!("{:?}", event);
        assert!(debug_str.contains("Changed"));
    }

    /// On unsupported platforms, on_theme_change() returns PlatformUnsupported.
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    #[test]
    fn on_theme_change_returns_unsupported() {
        let result = on_theme_change(|_| {});
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(
            matches!(&err, crate::Error::PlatformUnsupported { .. }),
            "expected PlatformUnsupported, got: {err:?}"
        );
    }

    /// On Linux, on_theme_change() dispatches based on the detected DE.
    /// In CI (no DE running), XDG_CURRENT_DESKTOP is usually empty/Unknown,
    /// so we get ReaderFailed where there is no session bus, or
    /// WatchUnavailable without the `portal` feature. On a real DE it may
    /// succeed or return ReaderFailed. All outcomes are valid.
    #[cfg(target_os = "linux")]
    #[test]
    fn on_theme_change_dispatches_or_returns_error() {
        let result = on_theme_change(|_| {});
        assert!(
            matches!(
                &result,
                Ok(_)
                    | Err(crate::Error::WatchUnavailable { .. })
                    | Err(crate::Error::PlatformUnsupported { .. })
                    | Err(crate::Error::ReaderFailed { .. })
            ),
            "unexpected result: {result:?}"
        );
    }

    #[test]
    fn theme_subscription_drop_signals_shutdown() {
        use std::sync::mpsc;
        use std::thread;

        let (tx, rx) = mpsc::channel();
        let thread_handle = thread::spawn(move || {
            // Block until shutdown signal (channel disconnected)
            let _ = rx.recv();
        });

        let watcher = ThemeSubscription::new(tx, thread_handle, None);
        assert!(watcher.diagnostics().is_empty());
        let refused = vec![crate::DiagnosticEntry::new("watcher", "refused".to_owned())];
        let watcher = watcher.with_diagnostics(refused.clone());
        assert_eq!(watcher.diagnostics(), refused);
        // Drop the watcher -- should signal shutdown and join thread
        drop(watcher);
        // If we get here, the thread was joined successfully (did not hang)
    }

    /// A panicking callback is contained: `fire` returns, and the next call
    /// runs the callback again (M4-33).
    #[test]
    fn fire_contains_a_panicking_callback() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let calls = AtomicUsize::new(0);
        let callback = |_| {
            let call = calls.fetch_add(1, Ordering::SeqCst);
            assert!(call > 0, "the first call panics");
        };
        fire(&callback);
        fire(&callback);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    /// The instant `ms` milliseconds after `start`.
    fn after(start: std::time::Instant, ms: u64) -> std::time::Instant {
        start + std::time::Duration::from_millis(ms)
    }

    /// Messages closer together than [`DEBOUNCE`] are one burst, due once,
    /// [`DEBOUNCE`] after the last of them, not after the first
    /// (`docs/archive/todo_closed.md`, *Closed items from Theme watcher: OS
    /// changes it does not report*, "KDE: the 300 ms throttle keeps the first
    /// event of a burst").
    #[test]
    fn a_burst_is_due_once_after_its_last_message() {
        let start = std::time::Instant::now();
        let window = u64::from(DEBOUNCE_MS);
        let mut debounce = Debounce::default();
        for ms in [0, 50, 100, 150, 200, 250] {
            assert!(
                !debounce.take_due(after(start, ms)),
                "due at {ms} ms, inside the burst"
            );
            debounce.note(after(start, ms));
        }
        assert!(!debounce.take_due(after(start, 250 + window - 1)));
        assert!(debounce.take_due(after(start, 250 + window)));
        assert!(
            !debounce.take_due(after(start, 250 + 2 * window)),
            "a burst is due once"
        );
    }

    /// A burst whose messages never pause for [`DEBOUNCE`] is due
    /// [`MAX_WAIT`] after its first message; the next message starts a new
    /// burst.
    #[test]
    fn a_burst_that_never_pauses_fires_after_the_longest_wait() {
        let start = std::time::Instant::now();
        let longest = u64::from(MAX_WAIT_MS);
        let mut debounce = Debounce::default();
        let mut ms = 0;
        while ms < longest {
            assert!(
                !debounce.take_due(after(start, ms)),
                "due at {ms} ms, before the longest wait"
            );
            debounce.note(after(start, ms));
            ms += 100;
        }
        assert!(!debounce.take_due(after(start, longest - 1)));
        assert!(debounce.take_due(after(start, longest)));
        debounce.note(after(start, longest + 100));
        assert!(
            !debounce.take_due(after(start, longest + 200)),
            "a new burst waits its own window"
        );
        assert!(debounce.take_due(after(start, longest + 100 + u64::from(DEBOUNCE_MS))));
    }

    /// The wait of a pending burst: [`DEBOUNCE`] after its last message, at
    /// most [`MAX_WAIT`] after its first.
    #[test]
    fn the_burst_wait_is_the_sooner_of_both_ends() {
        use std::time::Duration;

        let ms = Duration::from_millis;
        assert_eq!(burst_wait(ms(0), ms(0)), DEBOUNCE);
        assert_eq!(burst_wait(ms(1900), ms(0)), ms(100));
        assert_eq!(burst_wait(ms(1000), ms(250)), ms(50));
        assert_eq!(burst_wait(ms(2500), ms(0)), Duration::ZERO);
        assert_eq!(burst_wait(ms(400), ms(400)), Duration::ZERO);
    }

    /// A gap of [`DEBOUNCE`] between two messages makes two bursts.
    #[test]
    fn a_gap_of_the_debounce_window_makes_two_bursts() {
        let start = std::time::Instant::now();
        let window = u64::from(DEBOUNCE_MS);
        let mut debounce = Debounce::default();
        assert!(!debounce.take_due(start), "nothing is due before a message");
        debounce.note(start);
        assert!(debounce.take_due(after(start, window)));
        debounce.note(after(start, window));
        assert!(!debounce.take_due(after(start, 2 * window - 1)));
        assert!(debounce.take_due(after(start, 2 * window)));
    }

    /// The loop waits `poll` while no burst is pending, then no longer than
    /// until the pending burst is due, and not at all once it is.
    #[test]
    fn the_wait_ends_when_the_burst_is_due() {
        use std::time::Duration;

        let start = std::time::Instant::now();
        let window = u64::from(DEBOUNCE_MS);
        let poll = Duration::from_millis(200);
        let mut debounce = Debounce::default();
        assert_eq!(debounce.wait(start, poll), poll);
        debounce.note(start);
        assert_eq!(debounce.wait(start, poll), poll);
        assert_eq!(
            debounce.wait(after(start, window - 50), poll),
            Duration::from_millis(50)
        );
        assert_eq!(debounce.wait(after(start, window), poll), Duration::ZERO);
        assert_eq!(
            debounce.wait(after(start, 2 * window), poll),
            Duration::ZERO
        );
    }

    /// `fire_debounced` on the real clock: an irrelevant message fires
    /// nothing; a burst of relevant ones fires [`DEBOUNCE`] after the last of
    /// them, at most once per relevant message; it returns when its channel
    /// disconnects. A loaded machine can stall a thread past [`DEBOUNCE`]
    /// and split the burst, so that it fires exactly once is checked on
    /// made-up instants ([`a_burst_is_due_once_after_its_last_message`]).
    #[test]
    fn fire_debounced_fires_after_the_last_relevant_message() {
        use std::time::{Duration, Instant};

        let (events_tx, events_rx) = mpsc::channel::<bool>();
        let (_shutdown_tx, shutdown_rx) = mpsc::channel::<()>();
        let (fired_tx, fired_rx) = mpsc::channel::<Instant>();
        let watcher = std::thread::spawn(move || {
            fire_debounced(&events_rx, &shutdown_rx, |relevant| relevant, &|_| {
                let _ = fired_tx.send(Instant::now());
            });
        });

        let _ = events_tx.send(false);
        assert!(
            fired_rx.recv_timeout(DEBOUNCE * 2).is_err(),
            "an irrelevant message fired"
        );

        let relevant_messages = [true, false, true, true];
        let mut before_last = Instant::now();
        for relevant in relevant_messages {
            std::thread::sleep(Duration::from_millis(50));
            if relevant {
                before_last = Instant::now();
            }
            let _ = events_tx.send(relevant);
        }
        // The last relevant message arrives after `before_last`, and its
        // burst fires DEBOUNCE after that.
        let due = before_last + DEBOUNCE;
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut fires = 0;
        let mut fired_when_due = false;
        while !fired_when_due {
            match fired_rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(fired) => {
                    fires += 1;
                    fired_when_due = fired >= due;
                }
                Err(_) => break,
            }
        }
        assert!(
            fired_when_due,
            "no fire DEBOUNCE after the last relevant message"
        );

        drop(events_tx);
        watcher.join().unwrap();
        fires += fired_rx.try_iter().count();
        let relevant = relevant_messages.iter().filter(|&&r| r).count();
        assert!(
            fires <= relevant,
            "{fires} fires for {relevant} relevant messages"
        );
    }

    #[test]
    fn theme_subscription_is_send() {
        fn assert_send<T: Send>() {}
        assert_send::<ThemeSubscription>();
    }

    /// Start the platform watcher and drop it at once, `rounds` times. Each
    /// round subscribes and drops on a helper thread, with nothing between
    /// the two, so a drop that hangs fails the test after `per_drop_timeout`
    /// instead of blocking it. A platform or desktop without a watcher
    /// (`WatchUnavailable`) skips the test, and so does a machine without a
    /// session bus, where the portal has nothing to subscribe to.
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    fn assert_subscribe_and_drop_returns(rounds: usize, per_drop_timeout: std::time::Duration) {
        for round in 0..rounds {
            let (done_tx, done_rx) = mpsc::channel();
            std::thread::spawn(move || {
                let result = on_theme_change(|_| {}).map(drop);
                let _ = done_tx.send(result);
            });
            match done_rx.recv_timeout(per_drop_timeout) {
                Ok(Ok(())) => {}
                Ok(Err(crate::Error::WatchUnavailable { .. })) => return,
                #[cfg(all(target_os = "linux", feature = "portal"))]
                Ok(Err(crate::Error::ReaderFailed { .. }))
                    if ashpd::zbus::blocking::Connection::session().is_err() =>
                {
                    return;
                }
                Ok(Err(err)) => panic!("round {round}: on_theme_change failed: {err:?}"),
                Err(_) => panic!(
                    "round {round}: subscribing and dropping did not return within {per_drop_timeout:?}"
                ),
            }
        }
    }

    #[cfg(all(target_os = "macos", feature = "watch"))]
    #[test]
    fn macos_subscribe_and_drop_returns() {
        assert_subscribe_and_drop_returns(1000, std::time::Duration::from_secs(5));
    }

    #[cfg(all(target_os = "windows", feature = "watch"))]
    #[test]
    fn windows_subscribe_and_drop_returns() {
        assert_subscribe_and_drop_returns(1000, std::time::Duration::from_secs(5));
    }

    /// The KDE watcher polls its shutdown channel every 200 ms, so a drop
    /// takes up to that long: a few rounds keep the test short.
    #[cfg(all(target_os = "linux", feature = "watch"))]
    #[test]
    fn linux_subscribe_and_drop_returns() {
        assert_subscribe_and_drop_returns(10, std::time::Duration::from_secs(5));
    }
}
