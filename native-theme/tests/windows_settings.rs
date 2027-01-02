//! Settings of the running Windows changed while a program watches them: the
//! watcher's callback and the theme read after it, and `UnwatchedSettings`
//! for a setting no event reports, or none that is known to come.
//!
//! The tests change the user's own settings, each through a PowerShell
//! script, and put them back, so they are ignored by default; CI runs them on
//! its Windows image:
//!
//! `cargo test -p native-theme --features windows,watch --test windows_settings -- --ignored --test-threads=1`
//!
//! The scheme's test waits for a callback, and [`PATIENCE`] only ends a wait for
//! one that will never come; then until none has come for [`QUIET`]; and reads
//! once. The others wait for nothing.

#![cfg(all(target_os = "windows", feature = "windows", feature = "watch"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fmt::Debug;
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use native_theme::watch::{UnwatchedSettings, on_theme_change};
use native_theme::{Scheme, Theme};

/// How long a test waits for a callback before it fails.
const PATIENCE: Duration = Duration::from_secs(120);

/// How long no callback comes before a test takes the last one for the last:
/// longer than the watcher's longest wait for a burst, 2 s.
const QUIET: Duration = Duration::from_secs(3);

/// Runs `script` in a PowerShell of its own and returns what it printed.
fn powershell(script: &str) -> String {
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{script}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// A registry value of the current user, put back as it was when dropped.
struct RegistryValue {
    key: &'static str,
    name: &'static str,
    /// The `lParam` of the `WM_SETTINGCHANGE` that announces it.
    area: &'static str,
    before: String,
}

impl RegistryValue {
    fn new(key: &'static str, name: &'static str, area: &'static str) -> Self {
        let before = powershell(&format!(
            "(Get-ItemProperty -Path '{key}' -Name '{name}' -ErrorAction SilentlyContinue).'{name}'"
        ));
        Self {
            key,
            name,
            area,
            before,
        }
    }

    /// Writes the value, or removes it where `value` is empty, and announces
    /// the change to the top-level windows.
    fn set(&self, value: &str) {
        let Self {
            key, name, area, ..
        } = self;
        let write = if value.is_empty() {
            format!("Remove-ItemProperty -Path '{key}' -Name '{name}'")
        } else {
            format!("Set-ItemProperty -Path '{key}' -Name '{name}' -Value {value} -Type DWord")
        };
        powershell(&format!(
            "$ErrorActionPreference = 'Stop'
            if (-not (Test-Path '{key}')) {{ New-Item -Path '{key}' -Force | Out-Null }}
            {write}
            $user = Add-Type -PassThru -Namespace NativeTheme -Name User -MemberDefinition '
                [DllImport(\"user32.dll\", CharSet = CharSet.Unicode)]
                public static extern System.IntPtr SendMessageTimeout(System.IntPtr window,
                    uint message, System.UIntPtr wParam, string lParam, uint flags, uint timeout,
                    out System.UIntPtr result);'
            $result = [System.UIntPtr]::Zero
            [void]$user::SendMessageTimeout([System.IntPtr]0xFFFF, 0x1A, [System.UIntPtr]::Zero, '{area}', 2, 5000, [ref]$result)"
        ));
    }
}

impl Drop for RegistryValue {
    fn drop(&mut self) {
        self.set(&self.before);
    }
}

/// Changes `setting` to `value` while the watcher runs, with every event it
/// watches by subscribed: a callback comes, and after the last of them the
/// system's theme read is `right`.
fn assert_the_change_is_reported(
    setting: &RegistryValue,
    value: &str,
    right: impl Fn(&Theme) -> bool,
) {
    assert!(
        !right(&Theme::from_system().unwrap()),
        "the setting is `{value}` already"
    );
    let (tx, rx) = mpsc::channel();
    let watcher = on_theme_change(move |event| {
        let _ = tx.send(event);
    })
    .unwrap();
    assert!(watcher.diagnostics().is_empty(), "{watcher:?}");
    setting.set(value);
    assert!(rx.recv_timeout(PATIENCE).is_ok(), "no callback");
    while rx.recv_timeout(QUIET).is_ok() {}
    assert!(
        right(&Theme::from_system().unwrap()),
        "the theme read after the last callback is not right"
    );
}

/// Changes `setting` to `value`: `UnwatchedSettings` differs, and what `read`
/// takes from the system's theme is `new`; the setting put back makes both what
/// they were.
fn assert_the_change_differs<T: PartialEq + Debug>(
    setting: RegistryValue,
    value: &str,
    read: impl Fn(&Theme) -> T,
    new: T,
) {
    let now = || {
        (
            UnwatchedSettings::read(),
            read(&Theme::from_system().unwrap()),
        )
    };
    let before = now();
    assert_ne!(before.1, new, "the setting is `{value}` already");
    setting.set(value);
    let changed = now();
    assert_eq!(changed.1, new, "{changed:?}");
    assert_ne!(changed.0, before.0);
    drop(setting);
    assert_eq!(now(), before);
}

/// Its event did not come after this change (`watch/windows.rs`), so the test
/// waits for none.
#[test]
#[ignore = "changes the user's own text scale; CI runs it"]
fn a_change_of_the_text_scale_differs() {
    let setting = RegistryValue::new(
        r"HKCU:\Software\Microsoft\Accessibility",
        "TextScaleFactor",
        "",
    );
    assert_the_change_differs(setting, "150", |theme| theme.context().text_scale, 1.5);
}

/// As the text scale: its event did not come either. The value is the one WinUI
/// reads, on where it is missing (row V8 of the 0.8.3 facts' `windows.md`).
#[test]
#[ignore = "changes whether the user's own scroll bars hide; CI runs it"]
fn a_change_of_the_hiding_scroll_bars_differs() {
    let hide = |theme: &Theme| {
        theme
            .system_overrides()
            .unwrap()
            .overlay_scrollbars
            .unwrap()
    };
    let before = hide(&Theme::from_system().unwrap());
    let setting = RegistryValue::new(
        r"HKCU:\Control Panel\Accessibility",
        "DynamicScrollbars",
        "",
    );
    let other = if before { "0" } else { "1" };
    assert_the_change_differs(setting, other, hide, !before);
}

#[test]
#[ignore = "changes the user's own colour scheme; CI runs it"]
fn a_change_of_the_scheme_is_reported() {
    let before = Theme::from_system().unwrap().context().scheme;
    let setting = RegistryValue::new(
        r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
        "ImmersiveColorSet",
    );
    let light = if before == Scheme::Dark { "1" } else { "0" };
    assert_the_change_is_reported(&setting, light, |theme| theme.context().scheme != before);
}

/// The caret's blink time, put back as it was when dropped.
struct CaretBlinkTime(String);

/// What `call` of the class `[NativeTheme.Caret]` returns.
fn caret(call: &str) -> String {
    powershell(&format!(
        "$caret = Add-Type -PassThru -Namespace NativeTheme -Name Caret -MemberDefinition '
            [DllImport(\"user32.dll\")] public static extern uint GetCaretBlinkTime();
            [DllImport(\"user32.dll\")] public static extern bool SetCaretBlinkTime(uint time);'
        $caret::{call}"
    ))
}

impl Drop for CaretBlinkTime {
    fn drop(&mut self) {
        caret(&format!("SetCaretBlinkTime({})", self.0));
    }
}

/// A script that changes the caret's blink time makes `UnwatchedSettings`
/// differ, and the time put back makes it equal again.
#[test]
#[ignore = "changes the user's own caret blink time; CI runs it"]
fn a_change_of_the_carets_blink_time_differs() {
    let before = CaretBlinkTime(caret("GetCaretBlinkTime()"));
    let unwatched = UnwatchedSettings::read();
    let other = if before.0 == "800" { 900 } else { 800 };
    assert_eq!(caret(&format!("SetCaretBlinkTime({other})")), "True");
    assert_ne!(UnwatchedSettings::read(), unwatched);
    drop(before);
    assert_eq!(UnwatchedSettings::read(), unwatched);
}
