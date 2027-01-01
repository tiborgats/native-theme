//! Reads of the running Windows after a watcher has ended.
//!
//! The watcher's thread makes the first WinRT objects of the process and leaves
//! COM (`CoUninitialize`) as it ends, while `windows-core` keeps the factories
//! it made them with for the whole process. The test is alone in this file, so
//! that it is alone in its process and no other read came before.

#![cfg(all(target_os = "windows", feature = "windows", feature = "watch"))]
#![allow(clippy::unwrap_used)]

use native_theme::Theme;
use native_theme::watch::{UnwatchedSettings, on_theme_change};

#[test]
fn settings_are_read_after_a_watcher_has_ended() {
    drop(on_theme_change(|_| {}).unwrap());
    let unwatched = UnwatchedSettings::read();
    let shown = format!("{unwatched:?}");
    assert!(!shown.contains("Err("), "{shown}");
    let theme = Theme::from_system().unwrap();
    let system = theme.system_overrides().unwrap();
    assert!(
        system.overlay_scrollbars.is_some() && system.double_click_ms.is_some(),
        "{system:?}"
    );
    assert_eq!(UnwatchedSettings::read(), unwatched);
}
