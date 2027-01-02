use super::*;
use crate::windows::{
    AccessibilityData, CARET_BLINK_FAILED, CARET_BLINK_NONE, FALLBACK_LANGUAGE,
    UnwatchedWindowsSettings,
};

/// The opaque colour of these 8-bit channels, as the reader reads them.
fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_srgb8(r, g, b, 255)
}

/// A light read as 0.7.2's Windows reader tests make one (`windows.rs`,
/// `light_reader`): the accent `#0078D7`, a black foreground, no shade, no
/// accessibility setting, no system colour; the family "Segoe UI Variable" and
/// [`default_unwatched`].
fn light_read() -> WindowsSettings {
    WindowsSettings {
        accent: rgb(0, 120, 215),
        foreground: rgb(0, 0, 0),
        accent_shades: [None; 6],
        ui_font_family: Ok("Segoe UI Variable".to_owned()),
        accessibility: None,
        sys_colors: None,
        unwatched: default_unwatched(),
    }
}

/// The settings of a Windows 11 nobody changed, as its images answer (rows
/// W-31, W-70, W-85 and W-86 of the 0.8.3 facts' `measured/windows-rows.md`,
/// V7 of their `windows.md`; the text scale: the OS probe's `probe.toml` of
/// `os-probe-windows-11-arm`).
fn default_unwatched() -> UnwatchedWindowsSettings {
    UnwatchedWindowsSettings {
        reduce_motion: Some(false),
        text_scaling_factor: Some(1.0),
        auto_hide_scroll_bars: Ok(true),
        caret_blinking: true,
        caret_blink_time: 530,
        hover_time: Ok(400),
        double_click_time: Ok(500),
        drag_distance: 4.0,
        double_click_width: 4.0,
        border_width: 1.0,
        icon_sizes: (16.0, 32.0),
        accent_on_title_bars: Ok(Some(0)),
        menu_show_delay: Ok(Some("400".to_owned())),
        language: FALLBACK_LANGUAGE.to_owned(),
    }
}

/// The accessibility settings of `high_contrast`, nothing else read.
fn accessibility(high_contrast: Option<bool>) -> AccessibilityData {
    AccessibilityData {
        high_contrast,
        advanced_effects_enabled: None,
    }
}

/// A distinct value per system colour, as 0.7.2's tests make them
/// (`windows.rs`, `distinct_sys_colors`).
fn distinct_sys_colors() -> SysColors {
    SysColors {
        window_bg: rgb(1, 1, 1),
        window_text: rgb(2, 2, 2),
        btn_face: rgb(3, 3, 3),
        btn_text: rgb(4, 4, 4),
        highlight: rgb(5, 5, 5),
        highlight_text: rgb(6, 6, 6),
        hotlight: rgb(8, 8, 8),
        gray_text: rgb(7, 7, 7),
    }
}

/// A light read of Windows' own settings reaches their slots and no other, in
/// the default context, on `windows-11`: the scheme, the name, the font DPI,
/// the accent, the ramp of unread shades, the metrics and the times; of the
/// font the family alone, no title bar's, menu's or status bar's; no scroll
/// bar size and no colour scheme.
#[test]
fn windows_own_settings_reach_their_slots() {
    let snapshot = snapshot_from_settings(&light_read());
    assert_eq!(snapshot.preset, Preset::Windows11);
    assert_eq!(snapshot.context, ThemeContext::default());
    let expected = SystemOverrides {
        scheme: Some(Scheme::Light),
        theme_name: Some(Arc::from("Windows")),
        accent: Some(Color::from_srgb8(0, 120, 215, 255)),
        windows_accent_ramp: Some(WindowsAccentRamp {
            light: [None; 3],
            dark: [None; 3],
        }),
        ui_font: Some(OsFont::new(
            Some(Arc::from("Segoe UI Variable")),
            None,
            None,
            None,
            None,
        )),
        font_dpi: Some(96.0),
        icon_sizes: Some(IconSizes::new(None, Some(16.0), Some(32.0), None, None)),
        overlay_scrollbars: Some(true),
        tooltip_show_ms: Some(800),
        tooltip_reshow_delay_ms: Some(400),
        double_click_ms: Some(500),
        menu_hover_open_ms: Some(400),
        drag_threshold_px: Some(4.0),
        // half of SM_CXDOUBLECLK 4 (windows.md E131)
        double_click_distance_px: Some(2.0),
        border_width_px: Some(1.0),
        caret_blink_on_ms: Some(530),
        caret_blink_off_ms: Some(530),
        caret_blink_timeout_ms: Some(4240),
        ..SystemOverrides::default()
    };
    assert_eq!(snapshot.overrides, expected);
}

/// The settings of a Windows 11 nobody changed resolve to the preset, in both
/// schemes, but for the family, which the preset leaves to the reader, and the
/// theme's name, which is the system's ([`THEME_NAME`]), not the preset's: the
/// two are compared on their own, everything else at once. The accent and its
/// shades are those of Windows 11 25H2 (the OS probe's `probe.toml` of
/// `os-probe-windows-2025`).
#[test]
fn windows_own_settings_are_the_preset_but_for_the_family() {
    use crate::preset::Theme;
    let hex = |color: u32| {
        let [_, r, g, b] = color.to_be_bytes();
        rgb(r, g, b)
    };
    for (scheme, foreground) in [
        (Scheme::Light, rgb(0, 0, 0)),
        (Scheme::Dark, rgb(255, 255, 255)),
    ] {
        let mut snapshot = snapshot_from_settings(&WindowsSettings {
            accent: hex(0x0078d4),
            foreground,
            accent_shades: [0x0067c0, 0x003e92, 0x001a68, 0x0091f8, 0x4cc2ff, 0x99ebff]
                .map(|shade| Some(hex(shade))),
            accessibility: Some(AccessibilityData {
                high_contrast: Some(false),
                advanced_effects_enabled: Some(true),
            }),
            ..light_read()
        });
        assert!(snapshot.overrides.diagnostics.is_empty());
        let preset =
            Theme::preset(Preset::Windows11).resolve(&ThemeContext::default().with_scheme(scheme));
        let resolve = |overrides| {
            Theme::preset(snapshot.preset)
                .with_system_overrides(overrides)
                .resolve(&snapshot.context)
        };
        let family = resolve(snapshot.overrides.clone()).typography.body.family;
        assert_eq!(&*family, "Segoe UI Variable");
        assert_ne!(family, preset.typography.body.family);
        snapshot.overrides.ui_font = None;
        let mut theme = resolve(snapshot.overrides);
        assert_eq!(&*theme.name, THEME_NAME);
        assert_eq!(&*preset.name, Preset::Windows11.display_name());
        theme.name = preset.name.clone();
        assert!(
            theme == preset,
            "{scheme:?}: the theme differs from the preset"
        );
    }
}

/// A white foreground is the dark scheme, in the context and the slot.
#[test]
fn a_light_foreground_is_the_dark_scheme() {
    let snapshot = snapshot_from_settings(&WindowsSettings {
        foreground: rgb(255, 255, 255),
        ..light_read()
    });
    assert_eq!(snapshot.context.scheme, Scheme::Dark);
    assert_eq!(snapshot.overrides.scheme, Some(Scheme::Dark));
}

/// The shades reach the ramp by their names: `[AccentDark1..3,
/// AccentLight1..3]` as read, `AccentLight1` carried too.
#[test]
fn the_shades_reach_the_ramp() {
    let shade = |b| Some(rgb(0, 0, b));
    let snapshot = snapshot_from_settings(&WindowsSettings {
        accent_shades: [shade(1), shade(2), None, shade(4), shade(5), shade(6)],
        ..light_read()
    });
    let c = |b| Some(Color::from_srgb8(0, 0, b, 255));
    assert_eq!(
        snapshot.overrides.windows_accent_ramp,
        Some(WindowsAccentRamp {
            light: [c(4), c(5), c(6)],
            dark: [c(1), c(2), None],
        })
    );
}

/// The caret's fields are `windows::caret_blink`'s of the time and the
/// switch.
#[test]
fn the_caret_follows_the_time_and_the_switch() {
    let caret = |caret_blinking, caret_blink_time| {
        let o = overrides_from_settings(&WindowsSettings {
            unwatched: UnwatchedWindowsSettings {
                caret_blinking,
                caret_blink_time,
                ..default_unwatched()
            },
            ..light_read()
        });
        (
            o.caret_blink_on_ms,
            o.caret_blink_off_ms,
            o.caret_blink_timeout_ms,
        )
    };
    assert_eq!(caret(true, 500), (Some(500), Some(500), Some(5000)));
    assert_eq!(caret(true, CARET_BLINK_NONE), (None, Some(0), None));
    assert_eq!(caret(true, CARET_BLINK_FAILED), (None, None, None));
    assert_eq!(caret(false, 500), (None, Some(0), None));
}

/// The accent on title bars is the accent under white text, in both schemes
/// and with nothing else stated; without the setting, and under high
/// contrast, no such entry is made.
#[test]
fn the_accent_on_title_bars_is_the_accent_in_both_schemes() -> Result<(), &'static str> {
    let read = |accent_on_title_bars| WindowsSettings {
        unwatched: UnwatchedWindowsSettings {
            accent_on_title_bars,
            ..default_unwatched()
        },
        ..light_read()
    };
    let overrides = overrides_from_settings(&read(Ok(Some(1))));
    assert_eq!(overrides.color_schemes.len(), 2);
    for scheme in [Scheme::Light, Scheme::Dark] {
        let colors = overrides
            .colors_for(scheme, Contrast::Normal)
            .ok_or("no entry")?;
        let expected = OsColors {
            surfaces: Some(OsSurfaceOverrides {
                title_bar: Some(SurfaceColors::new(
                    Some(rgb(0, 120, 215)),
                    Some(rgb(255, 255, 255)),
                    None,
                    None,
                    None,
                )),
                ..OsSurfaceOverrides::default()
            }),
            ..OsColors::default()
        };
        assert_eq!(colors, &expected);
    }
    for off in [Ok(Some(0)), Ok(None), Err("access denied".to_owned())] {
        assert!(overrides_from_settings(&read(off)).color_schemes.is_empty());
    }
    let high = overrides_from_settings(&WindowsSettings {
        accessibility: Some(accessibility(Some(true))),
        sys_colors: Some(distinct_sys_colors()),
        ..read(Ok(Some(1)))
    });
    let keys: Vec<_> = high.color_schemes.iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, [(Scheme::Light, Contrast::High)]);
    Ok(())
}

/// Settings that cannot be read state nothing, a metric's 0 among them, and
/// each is named in a diagnostic of its own.
#[test]
fn an_unreadable_setting_is_diagnosed() {
    let error = |text: &str| text.to_owned();
    let snapshot = snapshot_from_settings(&WindowsSettings {
        ui_font_family: Err(error("no font group")),
        unwatched: UnwatchedWindowsSettings {
            auto_hide_scroll_bars: Err(error("no such interface")),
            caret_blink_time: CARET_BLINK_FAILED,
            hover_time: Err(error("no hover time")),
            double_click_time: Err(error("call failed")),
            drag_distance: 0.0,
            double_click_width: 0.0,
            border_width: 0.0,
            icon_sizes: (0.0, 0.0),
            accent_on_title_bars: Err(error("access denied")),
            menu_show_delay: Ok(Some("soon".to_owned())),
            ..default_unwatched()
        },
        ..light_read()
    });
    let messages = [
        "no font group",
        "AutoHideScrollBars cannot be read: no such interface",
        "GetCaretBlinkTime cannot be read",
        "MouseHoverTime cannot be read: no hover time",
        "DoubleClickTime cannot be read: call failed",
        "SM_CXDRAG cannot be read",
        "SM_CXDOUBLECLK cannot be read",
        "SM_CXBORDER cannot be read",
        "SM_CXSMICON cannot be read",
        "SM_CXICON cannot be read",
        "ColorPrevalence cannot be read: access denied",
        "MenuShowDelay \"soon\" is not a number of milliseconds",
    ];
    let expected = SystemOverrides {
        scheme: Some(Scheme::Light),
        theme_name: Some(Arc::from("Windows")),
        accent: Some(rgb(0, 120, 215)),
        windows_accent_ramp: Some(WindowsAccentRamp {
            light: [None; 3],
            dark: [None; 3],
        }),
        font_dpi: Some(96.0),
        diagnostics: messages
            .map(|message| DiagnosticEntry::new(SOURCE, message.to_owned()))
            .to_vec(),
        ..SystemOverrides::default()
    };
    assert_eq!(snapshot.overrides, expected);
}

/// Under high contrast the context is `High` and the entry `(scheme, High)`
/// holds the eight system colours in their slots.
#[test]
fn high_contrast_holds_the_system_colours() -> Result<(), Box<dyn std::error::Error>> {
    let snapshot = snapshot_from_settings(&WindowsSettings {
        foreground: rgb(255, 255, 255),
        accessibility: Some(accessibility(Some(true))),
        sys_colors: Some(distinct_sys_colors()),
        ..light_read()
    });
    assert_eq!(snapshot.context.contrast, Contrast::High);
    assert_eq!(snapshot.overrides.color_schemes.len(), 1);
    let colors = snapshot
        .overrides
        .colors_for(Scheme::Dark, Contrast::High)
        .ok_or("no high-contrast entry")?;
    let c = |v| Some(Color::from_srgb8(v, v, v, 255));
    let surfaces = colors.surfaces.as_ref().ok_or("no surfaces")?;
    let window = surfaces.window.ok_or("no window")?;
    let button = surfaces.button.ok_or("no button")?;
    assert_eq!((window.background, window.foreground), (c(1), c(2)));
    assert_eq!((button.background, button.foreground), (c(3), c(4)));
    let selection = colors.selection.ok_or("no selection")?;
    assert_eq!((selection.background, selection.foreground), (c(5), c(6)));
    assert_eq!(colors.link, c(8));
    assert_eq!(colors.disabled_text, c(7));
    Ok(())
}

/// Outside high contrast no entry is made, the colours being unread.
#[test]
fn outside_high_contrast_no_colour_scheme() {
    for high_contrast in [Some(false), None] {
        let snapshot = snapshot_from_settings(&WindowsSettings {
            accessibility: Some(accessibility(high_contrast)),
            ..light_read()
        });
        assert_eq!(snapshot.context.contrast, Contrast::Normal);
        assert!(snapshot.overrides.color_schemes.is_empty());
    }
}

/// Animations off are `MotionPreference::None`, transparency effects off
/// reduced transparency, the text scale factor the text scale; a factor
/// that is not a finite number above 0 is not carried and is diagnosed.
#[test]
fn the_accessibility_settings_reach_the_context() {
    let read = |factor| WindowsSettings {
        accessibility: Some(AccessibilityData {
            high_contrast: Some(false),
            advanced_effects_enabled: Some(false),
        }),
        unwatched: UnwatchedWindowsSettings {
            reduce_motion: Some(true),
            text_scaling_factor: Some(factor),
            ..default_unwatched()
        },
        ..light_read()
    };
    let snapshot = snapshot_from_settings(&read(1.5));
    assert_eq!(snapshot.context.motion, MotionPreference::None);
    assert!(snapshot.context.reduced_transparency);
    assert_eq!(snapshot.context.text_scale, 1.5);
    assert!(snapshot.overrides.diagnostics.is_empty());
    for factor in [0.0, -1.0, f32::NAN] {
        let snapshot = snapshot_from_settings(&read(factor));
        assert_eq!(snapshot.context.text_scale, 1.0);
        assert_eq!(snapshot.overrides.diagnostics.len(), 1);
    }
}

/// A build outside `windows-11`'s verified builds is diagnosed with the
/// version, the preset and the match; a verified one is not (spec §8, the
/// comment above the readers; 0.7.2's
/// `the_diagnostic_names_the_version_and_its_preset` in `pipeline.rs`).
#[test]
fn a_build_outside_windows_11s_is_diagnosed() {
    use crate::detect::OsVersion;
    let message = |version| version_diagnostic(version).map(|d| (d.source, d.message));
    assert_eq!(
        message(OsVersion::new(10, 0, 19045)),
        Some((
            "OS version",
            "10.0.19045 (windows-11, preset newer than the OS)".to_string()
        ))
    );
    assert_eq!(
        message(OsVersion::new(10, 0, 26300)),
        Some((
            "OS version",
            "10.0.26300 (windows-11, preset older than the OS)".to_string()
        ))
    );
    assert_eq!(message(OsVersion::new(10, 0, 26200)), None);
    assert_eq!(message(OsVersion::new(10, 0, 22000)), None);
}

/// `read`'s snapshot of a read on a running build (`snapshot_on_version`)
/// carries that build's OS-version diagnostic after the settings' own
/// entries, and nothing more on a verified build.
#[test]
fn the_read_carries_the_os_version_diagnostic() {
    use crate::detect::OsVersion;
    let settings = WindowsSettings {
        unwatched: UnwatchedWindowsSettings {
            text_scaling_factor: Some(0.0),
            ..default_unwatched()
        },
        ..light_read()
    };
    let own = snapshot_from_settings(&settings).overrides.diagnostics;
    assert_eq!(own.len(), 1, "the settings' own entry: {own:?}");
    assert_eq!(
        snapshot_on_version(&settings, OsVersion::new(10, 0, 26200))
            .overrides
            .diagnostics,
        own
    );
    let diagnostics = snapshot_on_version(&settings, OsVersion::new(10, 0, 19045))
        .overrides
        .diagnostics;
    let mut want = own;
    want.push(DiagnosticEntry::new(
        "OS version",
        "10.0.19045 (windows-11, preset newer than the OS)".to_string(),
    ));
    assert_eq!(diagnostics, want);
}

/// The system's own settings, read through the whole reader, state the family
/// and leave no setting unread.
#[cfg(all(target_os = "windows", feature = "windows"))]
#[test]
fn the_reader_states_this_systems_settings() -> Result<(), crate::Error> {
    let overrides = read()?.overrides;
    assert!(overrides.ui_font.is_some_and(|font| font.family.is_some()));
    assert!(overrides.overlay_scrollbars.is_some());
    assert!(overrides.tooltip_show_ms.is_some());
    assert!(overrides.double_click_ms.is_some());
    assert!(overrides.drag_threshold_px.is_some());
    assert!(overrides.double_click_distance_px.is_some());
    let unread: Vec<_> = overrides
        .diagnostics
        .iter()
        .filter(|entry| entry.source == SOURCE)
        .collect();
    assert!(unread.is_empty(), "{unread:?}");
    Ok(())
}
