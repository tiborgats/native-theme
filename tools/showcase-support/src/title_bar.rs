//! The title bar Windows draws for a showcase's window, in the scheme the
//! showcase shows.
//!
//! Every toolkit gives it the system's scheme again, whatever the showcase
//! shows: gpui when the system's changes, winit, which egui and iced stand on,
//! whenever Windows reports a changed setting. So each showcase calls
//! [`show_scheme`] once its window is open, when the scheme it shows changes,
//! at each event of the theme's watcher, at each activation of the window and
//! at the toolkit's own event for a change of the system's scheme. A change
//! none of these reports leaves the system's scheme until the next of them.

use native_theme::Scheme;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::cell::Cell;
use std::num::NonZeroIsize;

thread_local! {
    /// The calls of [`show_scheme`] on this thread, as [`take_asked`] tells
    /// them.
    static ASKED: Cell<(u32, Option<Scheme>)> = const { Cell::new((0, None)) };
}

/// How many times [`show_scheme`] was called on this thread since the last
/// call of this function, and the scheme of its last call: counted on every
/// platform, so that the showcases' self-tests see the call itself.
#[must_use]
pub fn take_asked() -> (u32, Option<Scheme>) {
    ASKED.take()
}

/// Gives the title bar of `window` the scheme `scheme`
/// ([`native_theme::set_title_bar_scheme`]) on Windows, and does nothing on
/// another platform. A title bar that cannot be set is reported on stderr and
/// stays as it is.
pub fn show_scheme(window: &(impl HasWindowHandle + ?Sized), scheme: Scheme) {
    ASKED.set((ASKED.get().0.saturating_add(1), Some(scheme)));
    if !cfg!(target_os = "windows") {
        return;
    }
    let shown = window
        .window_handle()
        .map_err(|error| error.to_string())
        .and_then(|handle| hwnd(handle.as_raw()))
        .and_then(|window| {
            native_theme::set_title_bar_scheme(window, scheme).map_err(|error| error.to_string())
        });
    if let Err(error) = shown {
        eprintln!("the title bar keeps the system's scheme: {error}");
    }
}

/// The `HWND` of `handle`, or why it has none.
fn hwnd(handle: RawWindowHandle) -> Result<NonZeroIsize, String> {
    match handle {
        RawWindowHandle::Win32(window) => Ok(window.hwnd),
        other => Err(format!("{other:?} is no Win32 window")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raw_window_handle::{Win32WindowHandle, XlibWindowHandle};

    /// The handle the core is given is the window's own `HWND`, and another
    /// platform's handle is an error that names it. Were the instance handle
    /// taken in its place, the core would be asked for a window that is none.
    #[test]
    fn the_handle_is_the_windows_own() {
        let window = NonZeroIsize::MIN;
        let mut handle = Win32WindowHandle::new(window);
        handle.hinstance = Some(NonZeroIsize::MAX);
        assert_eq!(hwnd(handle.into()), Ok(window));

        let other = hwnd(XlibWindowHandle::new(7).into());
        assert!(
            other.as_ref().is_err_and(|error| error.contains("Xlib")),
            "{other:?}"
        );
    }
}
