//! Windows theme change watcher using the `UISettings` change events.
//!
//! Creates a background thread with COM STA initialization and a
//! `GetMessageW`/`DispatchMessageW` message pump. The WinRT events
//! `UISettings::ColorValuesChanged` and `AdvancedEffectsEnabledChanged` fire
//! whenever the user changes the system colours (a contrast theme among
//! them) or the transparency effects; their handlers post a thread message to
//! the pump, which fires the callback on the watcher thread.
//! `TextScaleFactorChanged` and `AutoHideScrollBarsChanged`, for the text scale
//! and the hiding of scroll bars, are subscribed the same way, but did not come
//! after a script's change; `AnimationsEnabledChanged` and
//! `AccessibilitySettings::HighContrastChanged` are subscribed too where
//! Windows accepts them, but do not fire in an unpackaged process (see
//! [`watch_windows`]). Shutdown is handled by posting
//! `WM_QUIT` to the watcher thread via `PostThreadMessageW` from the
//! `ThemeSubscription` Drop handler.

// Windows FFI via the `windows` crate -- no safe alternative for COM/WinRT bindings.
// This follows the same pattern as src/windows.rs (the theme reader).
#![allow(unsafe_code)]

use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};

use ::windows::Foundation::TypedEventHandler;
use ::windows::UI::ViewManagement::{
    AccessibilitySettings, UISettings, UISettingsAnimationsEnabledChangedEventArgs,
    UISettingsAutoHideScrollBarsChangedEventArgs,
};
use ::windows::Win32::Foundation::{LPARAM, WPARAM};
use ::windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use ::windows::Win32::System::Threading::GetCurrentThreadId;
use ::windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, KillTimer, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    SetTimer, WM_APP, WM_QUIT, WM_TIMER, WM_USER,
};
use ::windows::core::{IInspectable, Ref};

use super::ThemeChangeEvent;

/// The WinRT events the watcher subscribes to: the Windows reader's sources
/// (`windows.rs`, "Sources"), and the two that do not fire in an unpackaged
/// process ([`watch_windows`]).
#[cfg(test)]
pub(super) const SUBSCRIBED_EVENTS: [&str; 6] = [
    COLOR_VALUES_CHANGED,
    TEXT_SCALE_FACTOR_CHANGED,
    HIGH_CONTRAST_CHANGED,
    ANIMATIONS_ENABLED_CHANGED,
    ADVANCED_EFFECTS_ENABLED_CHANGED,
    AUTO_HIDE_SCROLL_BARS_CHANGED,
];

/// `UISettings::ColorValuesChanged`, for `UISettings.GetColorValue`.
const COLOR_VALUES_CHANGED: &str = "ColorValuesChanged";

/// `UISettings::TextScaleFactorChanged`, for `UISettings.TextScaleFactor`.
const TEXT_SCALE_FACTOR_CHANGED: &str = "TextScaleFactorChanged";

/// `AccessibilitySettings::HighContrastChanged`, for `SPI_GETHIGHCONTRAST`.
#[cfg(test)]
const HIGH_CONTRAST_CHANGED: &str = "HighContrastChanged";

/// `UISettings::AnimationsEnabledChanged`, for `SPI_GETCLIENTAREAANIMATION`.
#[cfg(test)]
const ANIMATIONS_ENABLED_CHANGED: &str = "AnimationsEnabledChanged";

/// `UISettings::AdvancedEffectsEnabledChanged`, for
/// `UISettings.AdvancedEffectsEnabled`.
const ADVANCED_EFFECTS_ENABLED_CHANGED: &str = "AdvancedEffectsEnabledChanged";

/// `UISettings::AutoHideScrollBarsChanged`, for
/// `UISettings.AutoHideScrollBars`.
const AUTO_HIDE_SCROLL_BARS_CHANGED: &str = "AutoHideScrollBarsChanged";

/// The token of the subscription to `event`, without which the watcher starts
/// too: where Windows refused it, `None`, and an entry of `refused` says so.
fn token_or_entry<T>(
    subscribed: ::windows::core::Result<T>,
    event: &str,
    refused: &mut Vec<crate::DiagnosticEntry>,
) -> Option<T> {
    subscribed
        .map_err(|err| {
            refused.push(crate::DiagnosticEntry::new(
                crate::reader_names::WINDOWS_WATCHER,
                format!("{event} is not reported: {err}"),
            ));
        })
        .ok()
}

/// The thread message an event handler posts to the watcher thread.
const WM_THEME_CHANGED: u32 = WM_APP;

/// Post [`WM_THEME_CHANGED`] to the watcher thread `thread_id`, from an event
/// handler on whatever thread WinRT raises the event.
fn post_theme_changed(thread_id: u32) {
    // SAFETY: PostThreadMessageW is safe to call from any thread; the
    // watcher thread's message queue exists before any handler is
    // registered. A failure (the thread has ended) loses only this message.
    unsafe {
        let _ = PostThreadMessageW(thread_id, WM_THEME_CHANGED, WPARAM(0), LPARAM(0));
    }
}

/// Balances a successful `CoInitializeEx` when dropped. Declared before the
/// WinRT objects of the watcher thread, so it drops after them: every COM
/// object is released before `CoUninitialize` unloads the thread's DLLs.
/// The raw-pointer marker makes it `!Send`, so it stays on the thread that
/// initialized COM.
struct ComGuard(PhantomData<*const ()>);

impl Drop for ComGuard {
    fn drop(&mut self) {
        // SAFETY: A `ComGuard` exists only after `CoInitializeEx` succeeded
        // on this thread, and it is `!Send`, so it drops on that thread.
        unsafe { CoUninitialize() };
    }
}

/// Spawn a background thread that watches for Windows theme changes.
///
/// Initializes COM as STA, subscribes to `UISettings::ColorValuesChanged`,
/// `TextScaleFactorChanged`, `AdvancedEffectsEnabledChanged` and
/// `AutoHideScrollBarsChanged`, and runs a
/// `GetMessageW`/`DispatchMessageW` message pump. The callback fires on the
/// background thread, once per burst of events, 300ms after the last of them
/// and at the latest 2000ms after the first ([`super::burst_wait`]; a thread
/// timer the pump receives), whenever the system colours change
/// (e.g. the user switches between light and dark mode or picks an accent
/// colour) or the transparency effects setting does, and for the text scale
/// and the hiding of scroll bars where their events come.
///
/// Every event but the first two is subscribed where Windows accepts it
/// (`AdvancedEffectsEnabledChanged` is Windows 10 1703's), and the watcher
/// starts without those it refuses, each named in the subscription's
/// [`diagnostics`](super::ThemeSubscription::diagnostics).
///
/// `TextScaleFactorChanged` and `AutoHideScrollBarsChanged` did not come within
/// 120 s after a script had written the setting to the registry and sent
/// `WM_SETTINGCHANGE` (GitHub's Windows Server 2025 image, run 53284239913).
/// Windows' own Settings app may send them; that was not tried. So both
/// settings are [`UnwatchedSettings`](super::UnwatchedSettings)' too
/// (`tests/windows_settings.rs`).
///
/// Two more are subscribed that an unpackaged process does not get, their
/// refusal no diagnostic as nothing is lost by it:
///
/// - `AnimationsEnabledChanged` (Windows 10 2004 and later): the switch
///   turned, it did not come on either image measured, while Windows announced
///   the change to top-level windows (row W-100 of the 0.8.3 facts'
///   `measured/windows-rows.md`). The switch is one of
///   [`UnwatchedSettings`](super::UnwatchedSettings)'.
/// - `AccessibilitySettings::HighContrastChanged`: outside UWP it "never
///   fires", as it relies on the `CoreWindow` a Win32 process does not have
///   (Windows App SDK,
///   <https://github.com/microsoft/WindowsAppSDK/blob/main/specs/themes/ThemeSettings.md>),
///   and GitHub's `windows-latest` image refuses its registration with
///   "Element not found" (0x80070490). High contrast reaches the callback
///   nevertheless, 0.6 to 1.5 s after the switch (W-100), by
///   `ColorValuesChanged` as far as can be told: a contrast theme changes the
///   system's colours.
///
/// Returns once the thread has its message queue and the subscriptions are
/// in place, or with `Error::ReaderFailed` when COM, `UISettings`,
/// `ColorValuesChanged` or `TextScaleFactorChanged` failed to set up.
pub(crate) fn watch_windows(
    callback: impl Fn(ThemeChangeEvent) + Send + 'static,
) -> crate::Result<super::ThemeSubscription> {
    let (shutdown_tx, _shutdown_rx) = mpsc::channel::<()>();

    // Channel for the background thread to send back its OS thread ID and the
    // events Windows refused, or the setup step that failed.
    let (ready_tx, ready_rx) = mpsc::channel::<crate::Result<(u32, Vec<crate::DiagnosticEntry>)>>();

    // Set before WM_QUIT is posted, and read after each message: a full queue
    // refuses the WM_QUIT, but then messages wait that wake the pump.
    let stopped = Arc::new(AtomicBool::new(false));
    let stop = Arc::clone(&stopped);

    let thread = std::thread::spawn(move || {
        let setup_failed = |step: &str, err: ::windows::core::Error| crate::Error::ReaderFailed {
            reader: crate::reader_names::WINDOWS_WATCHER,
            message: format!("{step} failed: {err}"),
        };

        // Initialize COM as Single-Threaded Apartment (required for WinRT
        // UISettings on a background thread).
        // SAFETY: CoInitializeEx is safe to call once per thread. We pass
        // COINIT_APARTMENTTHREADED for STA mode.
        let com_result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if let Err(err) = com_result.ok() {
            let _ = ready_tx.send(Err(setup_failed("CoInitializeEx", err)));
            return;
        }
        let _com = ComGuard(PhantomData);

        // Create this thread's message queue before subscribing and before
        // announcing the thread ID: PostThreadMessageW fails on a thread
        // without one, and the message of an event, or the WM_QUIT of a
        // drop, would be lost.
        let mut msg = MSG::default();
        // SAFETY: `msg` is a valid, writable MSG. PM_NOREMOVE leaves any
        // message in the queue; the call only makes sure the queue exists.
        unsafe {
            let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        }

        // SAFETY: GetCurrentThreadId is always safe to call and returns the
        // calling thread's ID.
        let thread_id = unsafe { GetCurrentThreadId() };

        let settings = match UISettings::new() {
            Ok(s) => s,
            Err(err) => {
                let _ = ready_tx.send(Err(setup_failed("UISettings::new", err)));
                return;
            }
        };

        // Only for `HighContrastChanged`, which the watcher does without.
        let accessibility = AccessibilitySettings::new().ok();

        // The handlers only post a message to this thread, so the callback
        // runs on it alone, never twice at once, whichever thread raises the
        // event.
        let settings_changed = move |_: Ref<'_, UISettings>, _: Ref<'_, IInspectable>| {
            post_theme_changed(thread_id);
            Ok(())
        };
        let color_handler = TypedEventHandler::new(settings_changed);
        let text_scale_handler = TypedEventHandler::new(settings_changed);
        let advanced_effects_handler = TypedEventHandler::new(settings_changed);
        let high_contrast_handler = TypedEventHandler::new(
            move |_: Ref<'_, AccessibilitySettings>, _: Ref<'_, IInspectable>| {
                post_theme_changed(thread_id);
                Ok(())
            },
        );
        let animations_handler = TypedEventHandler::new(
            move |_: Ref<'_, UISettings>,
                  _: Ref<'_, UISettingsAnimationsEnabledChangedEventArgs>| {
                post_theme_changed(thread_id);
                Ok(())
            },
        );
        let scroll_bars_handler = TypedEventHandler::new(
            move |_: Ref<'_, UISettings>,
                  _: Ref<'_, UISettingsAutoHideScrollBarsChangedEventArgs>| {
                post_theme_changed(thread_id);
                Ok(())
            },
        );

        let color_token = match settings.ColorValuesChanged(&color_handler) {
            Ok(t) => t,
            Err(err) => {
                let _ = ready_tx.send(Err(setup_failed(COLOR_VALUES_CHANGED, err)));
                return;
            }
        };
        let text_scale_token = match settings.TextScaleFactorChanged(&text_scale_handler) {
            Ok(t) => t,
            Err(err) => {
                let _ = settings.RemoveColorValuesChanged(color_token);
                let _ = ready_tx.send(Err(setup_failed(TEXT_SCALE_FACTOR_CHANGED, err)));
                return;
            }
        };
        // Neither of the next two fires in an unpackaged process (this
        // function's documentation); Windows refuses the first on GitHub's
        // `windows-latest` image, and before 10 2004 lacks the second
        // (`IUISettings6`).
        let high_contrast_token = accessibility
            .as_ref()
            .and_then(|a| a.HighContrastChanged(&high_contrast_handler).ok());
        let animations_token = settings.AnimationsEnabledChanged(&animations_handler).ok();
        // Windows before 10 1703 lacks the event (`IUISettings4`), and the
        // property with it.
        let mut refused = Vec::new();
        let advanced_effects_token = token_or_entry(
            settings.AdvancedEffectsEnabledChanged(&advanced_effects_handler),
            ADVANCED_EFFECTS_ENABLED_CHANGED,
            &mut refused,
        );
        // `IUISettings5`, as the property.
        let scroll_bars_token = token_or_entry(
            settings.AutoHideScrollBarsChanged(&scroll_bars_handler),
            AUTO_HIDE_SCROLL_BARS_CHANGED,
            &mut refused,
        );

        if ready_tx.send(Ok((thread_id, refused))).is_ok() {
            // The thread timer of the pending burst, 0 for none.
            let mut timer: usize = 0;
            // When the pending burst's first event arrived; `None` for none.
            let mut burst_start: Option<std::time::Instant> = None;
            // Run the message pump. GetMessageW blocks until a message
            // arrives. When WM_QUIT is posted (via PostThreadMessageW from
            // the shutdown closure), GetMessageW returns FALSE (0), breaking
            // the loop; it returns -1 on an error, which ends the loop too
            // instead of spinning on it. `stopped` ends it where WM_QUIT
            // could not be posted.
            // SAFETY: GetMessageW and DispatchMessageW are standard Win32
            // message pump functions. We pass None for HWND (thread
            // messages), 0 for filter range (all messages). SetTimer and
            // KillTimer with no window create and destroy a thread timer of
            // this thread, whose WM_TIMER comes with no window and its ID in
            // `wParam` (https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-settimer).
            unsafe {
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 && !stopped.load(Ordering::SeqCst) {
                    let thread_message = msg.hwnd.is_invalid();
                    if thread_message && msg.message == WM_THEME_CHANGED {
                        // Restart the window: the callback fires once, after
                        // the last event of a burst, at the latest the
                        // longest wait after its first. Both windows are
                        // values of ours, not Windows values.
                        let first = *burst_start.get_or_insert_with(std::time::Instant::now);
                        let period = super::burst_wait(first.elapsed(), std::time::Duration::ZERO);
                        // At most DEBOUNCE_MS, so it fits.
                        let period_ms =
                            u32::try_from(period.as_millis()).unwrap_or(super::DEBOUNCE_MS);
                        if timer != 0 {
                            let _ = KillTimer(None, timer);
                            timer = 0;
                        }
                        // Past the longest wait the burst ends here: a timer of
                        // 0 would wait USER_TIMER_MINIMUM, and its WM_TIMER comes
                        // only while no posted message waits, so an endless
                        // stream of events would put it off for ever.
                        if period_ms != 0 {
                            timer = SetTimer(None, 0, period_ms, None);
                        }
                        if timer == 0 {
                            burst_start = None;
                            super::fire(&callback);
                        }
                    } else if thread_message
                        && msg.message == WM_TIMER
                        && timer != 0
                        && msg.wParam.0 == timer
                    {
                        let _ = KillTimer(None, timer);
                        timer = 0;
                        burst_start = None;
                        super::fire(&callback);
                    } else {
                        DispatchMessageW(&msg);
                    }
                }
                if timer != 0 {
                    let _ = KillTimer(None, timer);
                }
            }
        }

        // Cleanup: unregister the event handlers (ignore errors -- the
        // UISettings may already be torn down). The handlers, `settings` and
        // `accessibility` drop here, before `_com` uninitializes COM.
        let _ = settings.RemoveColorValuesChanged(color_token);
        let _ = settings.RemoveTextScaleFactorChanged(text_scale_token);
        if let (Some(accessibility), Some(token)) = (&accessibility, high_contrast_token) {
            let _ = accessibility.RemoveHighContrastChanged(token);
        }
        if let Some(token) = animations_token {
            let _ = settings.RemoveAnimationsEnabledChanged(token);
        }
        if let Some(token) = advanced_effects_token {
            let _ = settings.RemoveAdvancedEffectsEnabledChanged(token);
        }
        if let Some(token) = scroll_bars_token {
            let _ = settings.RemoveAutoHideScrollBarsChanged(token);
        }
    });

    // Receive the thread ID, or the setup error, from the background thread.
    let (thread_id, refused) = match ready_rx.recv() {
        Ok(Ok(ready)) => ready,
        Ok(Err(err)) => {
            let _ = thread.join();
            return Err(err);
        }
        Err(_) => {
            let _ = thread.join();
            return Err(crate::Error::ReaderFailed {
                reader: crate::reader_names::WINDOWS_WATCHER,
                message: "failed to start Windows theme watcher thread".to_owned(),
            });
        }
    };

    // Build the platform shutdown closure: posts WM_QUIT to the watcher
    // thread's message queue, causing GetMessageW to return FALSE.
    let platform_shutdown = Box::new(move || {
        stop.store(true, Ordering::SeqCst);
        // SAFETY: PostThreadMessageW is safe to call from any thread. The
        // thread has its message queue and runs the pump until this WM_QUIT
        // arrives, and we call this before joining the thread.
        unsafe {
            let _ = PostThreadMessageW(thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    });

    Ok(
        super::ThemeSubscription::new(shutdown_tx, thread, Some(platform_shutdown))
            .with_diagnostics(refused),
    )
}
