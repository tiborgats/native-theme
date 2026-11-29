use super::*;
use crate::windows::{
    AccessibilityData, AllFonts, CARET_BLINK_FAILED, CARET_BLINK_NONE, WidgetSizing,
};
use crate::{Color, FontSize};

/// The opaque colour of these 8-bit channels, as the reader reads them.
fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_srgb8(r, g, b, 255)
}

/// A light read as 0.7.2's Windows reader tests make one (`windows.rs`,
/// `light_reader`): the accent `#0078D7`, a black foreground, no shade, no
/// font, no icon size, no accessibility setting, no system colour; the
/// scrollbar and border metrics of the reader's test stub
/// (`read_widget_sizing`) and no caret blink time.
fn light_read() -> WindowsSettings {
    WindowsSettings {
        accent: rgb(0, 120, 215),
        foreground: rgb(0, 0, 0),
        accent_shades: [None; 6],
        fonts: AllFonts {
            msg: OsFont::default(),
            caption: OsFont::default(),
            menu: OsFont::default(),
            status: OsFont::default(),
        },
        sizing: WidgetSizing {
            scrollbar_width: 17.0,
            min_thumb_length: 17.0,
            border_width: 1.0,
        },
        icon_sizes: None,
        accessibility: None,
        sys_colors: None,
        caret_blink_time: CARET_BLINK_FAILED,
    }
}

/// The accessibility settings of `high_contrast`, nothing else read.
fn accessibility(high_contrast: Option<bool>) -> AccessibilityData {
    AccessibilityData {
        text_scaling_factor: None,
        high_contrast,
        reduce_motion: None,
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

/// A light read states the scheme, the name, the font DPI, the accent, the
/// ramp of unread shades and the three metrics, in the default context, on
/// `windows-11`; no font, no caret time and no colour scheme.
#[test]
fn a_light_read_states_what_it_read() {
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
        font_dpi: Some(96.0),
        scrollbar_width_px: Some(17.0),
        scrollbar_min_thumb_length_px: Some(17.0),
        border_width_px: Some(1.0),
        ..SystemOverrides::default()
    };
    assert_eq!(snapshot.overrides, expected);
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

/// The four fonts reach their slots with 0.7.2's parse: family, points and
/// weight, no style; the icon sizes reach `small` and `large`.
#[test]
fn the_fonts_and_icon_sizes_reach_their_slots() {
    let spec = |size, weight| {
        OsFont::new(
            Some("Segoe UI".into()),
            Some(FontSize::Pt(size)),
            weight,
            None,
            None,
        )
    };
    let snapshot = snapshot_from_settings(&WindowsSettings {
        fonts: AllFonts {
            msg: spec(9.0, Some(400)),
            caption: spec(9.0, Some(700)),
            menu: spec(9.0, None),
            status: spec(8.0, Some(400)),
        },
        icon_sizes: Some((16.0, 32.0)),
        ..light_read()
    });
    let font = |size, weight| {
        Some(OsFont::new(
            Some(Arc::from("Segoe UI")),
            Some(FontSize::Pt(size)),
            weight,
            None,
            None,
        ))
    };
    let o = &snapshot.overrides;
    assert_eq!(o.ui_font, font(9.0, Some(400)));
    assert_eq!(o.title_bar_font, font(9.0, Some(700)));
    assert_eq!(o.menu_font, font(9.0, None));
    assert_eq!(o.status_bar_font, font(8.0, Some(400)));
    assert_eq!(o.tooltip_font, None);
    assert_eq!(
        o.icon_sizes,
        Some(IconSizes::new(None, Some(16.0), Some(32.0), None, None))
    );
}

/// The caret's times are 0.7.2's mapping of the blink time: a time states
/// both, `INFINITE` an off time of 0 alone, a failed read neither.
#[test]
fn the_caret_times_are_the_readers_mapping() {
    let times = |time| {
        let o = overrides_from_settings(&WindowsSettings {
            caret_blink_time: time,
            ..light_read()
        });
        (
            o.caret_blink_on_ms,
            o.caret_blink_off_ms,
            o.caret_blink_timeout_ms,
        )
    };
    assert_eq!(times(500), (Some(500), Some(500), None));
    assert_eq!(times(CARET_BLINK_NONE), (None, Some(0), None));
    assert_eq!(times(CARET_BLINK_FAILED), (None, None, None));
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
            text_scaling_factor: Some(factor),
            high_contrast: Some(false),
            reduce_motion: Some(true),
            advanced_effects_enabled: Some(false),
        }),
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
        accessibility: Some(AccessibilityData {
            text_scaling_factor: Some(0.0),
            ..accessibility(None)
        }),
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

/// The reader maps the system's blink time: its settings state what the
/// value just read gives, whatever it is (0.7.2's
/// `the_windows_reader_maps_the_systems_blink_time` in `windows.rs`).
#[cfg(all(target_os = "windows", feature = "windows"))]
#[test]
fn the_windows_reader_maps_the_systems_blink_time() -> Result<(), crate::Error> {
    let time = crate::windows::read_caret_blink_time();
    let caret = read()?.overrides;
    let want = match time {
        0 => (None, None, None),
        u32::MAX => (None, Some(0), None),
        time => (Some(time), Some(time), None),
    };
    assert_eq!(
        (
            caret.caret_blink_on_ms,
            caret.caret_blink_off_ms,
            caret.caret_blink_timeout_ms
        ),
        want,
        "{time}"
    );
    Ok(())
}
