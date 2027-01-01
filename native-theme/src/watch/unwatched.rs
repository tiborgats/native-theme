//! The settings a theme is read from that no system event reports.

/// The settings [`Theme::from_system()`](crate::Theme::from_system) reads
/// whose change the system reports to no watcher, as they stand now.
///
/// [`on_theme_change`](super::on_theme_change) cannot report these. A user
/// changes them in the system's settings window and comes back, so an
/// application keeps the last value, reads it again each time one of its
/// windows is activated, and reads the theme again where the two differ. Read
/// it before the theme, not after: a change that comes between the two reads
/// then shows at the next activation, and is not lost.
///
/// ```no_run
/// use native_theme::watch::UnwatchedSettings;
///
/// let mut unwatched = UnwatchedSettings::read();
/// let mut theme = native_theme::Theme::from_system()?;
///
/// // Each time a window of the application is activated:
/// let now = UnwatchedSettings::read();
/// if now != unwatched {
///     unwatched = now;
///     native_theme::detect::invalidate_caches();
///     theme = native_theme::Theme::from_system()?;
///     // re-apply theme ...
/// }
/// # let _ = (unwatched, theme);
/// # Ok::<(), native_theme::Error>(())
/// ```
///
/// On Windows, with the feature `windows`, it holds the animation switch, the
/// caret's blink time and blink switch, the double-click time, the drag
/// distance, the border's width, the icon sizes, the accent on title bars, a
/// submenu's delay and the application's language; and whether scroll bars
/// hide, for which Windows has an event, but one not verified to come.
/// Everywhere else it holds nothing, and two of them are always equal.
#[derive(Clone, Debug, PartialEq)]
pub struct UnwatchedSettings {
    #[cfg(all(target_os = "windows", feature = "windows"))]
    windows: crate::windows::UnwatchedWindowsSettings,
}

impl UnwatchedSettings {
    /// Reads the settings. It asks the system each time and keeps nothing.
    #[must_use]
    pub fn read() -> Self {
        Self {
            #[cfg(all(target_os = "windows", feature = "windows"))]
            windows: crate::windows::read_unwatched_settings(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::UnwatchedSettings;

    /// Two reads of an unchanged system are equal, so an activation alone
    /// reads no theme again.
    #[test]
    fn two_reads_of_an_unchanged_system_are_equal() {
        assert_eq!(UnwatchedSettings::read(), UnwatchedSettings::read());
    }
}
