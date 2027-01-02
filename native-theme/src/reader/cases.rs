//! The readers' test cases: the data of 0.7.2's GNOME, Windows and macOS reader tests, each case named,
//! which the presets' snapshot tests feed to the readers' pure entries
//! (`portal::snapshot_from_gnome_data`, `windows::snapshot_from_settings`,
//! `macos::snapshot_from_settings`) and compare with the case's snapshot. With the private feature
//! `__reader-cases`, [`reader_cases`] gives each case's theme, and each KDE fixture's, to the
//! connectors' tests.

use crate::{Color, FontSize, OsFont};

/// The opaque colour of these 8-bit channels, as the readers read them.
fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_srgb8(r, g, b, 255)
}

/// The portal's data of 0.7.2's GNOME reader tests (`gnome/mod.rs`, `default_gnome_data`): light, no
/// accent, the fonts `Cantarell 11` and `Source Code Pro 10`, a text-scaling factor of 1.0, overlay
/// scroll bars, the icon theme `Adwaita`; none of the settings 0.7.2 did not read.
#[cfg(all(target_os = "linux", feature = "portal", feature = "serde"))]
fn default_gnome_data() -> crate::gnome::GnomePortalData {
    crate::gnome::GnomePortalData {
        is_dark: false,
        accent_rgb: None,
        gsettings_accent: None,
        high_contrast: false,
        reduce_motion: None,
        font_name: Some("Cantarell 11".to_owned()),
        monospace_font_name: Some("Source Code Pro 10".to_owned()),
        font_hinting: None,
        text_scaling_factor: Some(1.0),
        overlay_scrolling: Some(true),
        cursor_blink: None,
        cursor_blink_time: None,
        cursor_blink_timeout: None,
        icon_theme: Some("Adwaita".to_owned()),
        cursor_theme: None,
        cursor_size: None,
        button_layout: None,
        double_click: None,
        drag_threshold: None,
        gsettings_high_contrast: None,
        show_status_shapes: None,
    }
}

/// An accent of 0.7.2's GNOME reader tests as the portal gives it: each 8-bit channel over 255.
#[cfg(all(target_os = "linux", feature = "portal", feature = "serde"))]
fn portal_accent((r, g, b): (u8, u8, u8)) -> Option<(f64, f64, f64)> {
    Some((
        f64::from(r) / 255.0,
        f64::from(g) / 255.0,
        f64::from(b) / 255.0,
    ))
}

/// GNOME's reader cases: the data of 0.7.2's GNOME reader tests (`gnome/mod.rs`), each named. The
/// accents are libadwaita's blue and purple (`#3584e4`, `#9141ac`, the tests' documented accents).
#[cfg(all(target_os = "linux", feature = "portal", feature = "serde"))]
pub(crate) fn gnome_cases() -> Vec<(&'static str, crate::gnome::GnomePortalData)> {
    const BLUE: (u8, u8, u8) = (0x35, 0x84, 0xe4);
    const PURPLE: (u8, u8, u8) = (0x91, 0x41, 0xac);
    let base = default_gnome_data;
    let with = |f: fn(&mut crate::gnome::GnomePortalData)| {
        let mut data = base();
        f(&mut data);
        data
    };
    vec![
        ("the default data", base()),
        ("dark", with(|d| d.is_dark = true)),
        (
            "blue accent, light",
            with(|d| d.accent_rgb = portal_accent(BLUE)),
        ),
        (
            "blue accent, dark",
            with(|d| {
                d.is_dark = true;
                d.accent_rgb = portal_accent(BLUE);
            }),
        ),
        (
            "purple accent, light",
            with(|d| d.accent_rgb = portal_accent(PURPLE)),
        ),
        (
            "purple accent, dark",
            with(|d| {
                d.is_dark = true;
                d.accent_rgb = portal_accent(PURPLE);
            }),
        ),
        (
            "purple accent, high contrast from the portal",
            with(|d| {
                d.accent_rgb = portal_accent(PURPLE);
                d.high_contrast = true;
            }),
        ),
        (
            "blue accent, dark, high contrast from gsettings",
            with(|d| {
                d.is_dark = true;
                d.accent_rgb = portal_accent(BLUE);
                d.gsettings_high_contrast = Some(true);
            }),
        ),
        (
            "high contrast without an accent",
            with(|d| d.high_contrast = true),
        ),
        (
            "an accent out of range",
            with(|d| d.accent_rgb = Some((1.5, 0.0, 0.0))),
        ),
        ("reduced motion", with(|d| d.reduce_motion = Some(true))),
        (
            SCALED_ON_WAYLAND,
            with(|d| d.text_scaling_factor = Some(1.5)),
        ),
        (SCALED_ON_X11, with(|d| d.text_scaling_factor = Some(1.5))),
        (
            "Adwaita Sans 14",
            with(|d| d.font_name = Some("Adwaita Sans 14".to_owned())),
        ),
        (
            "Adwaita Sans 14px",
            with(|d| d.font_name = Some("Adwaita Sans 14px".to_owned())),
        ),
        (
            "Inter Bold 12",
            with(|d| d.font_name = Some("Inter Bold 12".to_owned())),
        ),
        (
            "Cantarell Bold Italic 11",
            with(|d| d.font_name = Some("Cantarell Bold Italic 11".to_owned())),
        ),
        // Pango stores 10.3 points as 10547/1024 (10.299805), its table's size for `Sans 10.3`.
        (
            "a size off Pango's grid",
            with(|d| d.font_name = Some("Sans 10.3".to_owned())),
        ),
        (
            "a font without a size",
            with(|d| d.font_name = Some("Adwaita Sans".to_owned())),
        ),
        (
            "no fonts",
            with(|d| {
                d.font_name = None;
                d.monospace_font_name = None;
            }),
        ),
        (
            "no overlay scroll bars",
            with(|d| d.overlay_scrolling = Some(false)),
        ),
        (
            "a blink cycle and a time-out",
            with(|d| {
                d.cursor_blink_time = Some(1000);
                d.cursor_blink_timeout = Some(5);
            }),
        ),
        (
            "a caret that does not blink",
            with(|d| {
                d.cursor_blink = Some(false);
                d.cursor_blink_time = Some(1200);
            }),
        ),
        (
            "another icon theme",
            with(|d| d.icon_theme = Some("Papirus".to_owned())),
        ),
    ]
}

/// GNOME's case of a text scale for a window on Wayland.
#[cfg(all(target_os = "linux", feature = "portal", feature = "serde"))]
const SCALED_ON_WAYLAND: &str = "a text scale on Wayland";

/// GNOME's case of a text scale for a window on X11.
#[cfg(all(target_os = "linux", feature = "portal", feature = "serde"))]
const SCALED_ON_X11: &str = "a text scale on X11";

/// The reader's snapshot of GNOME's case `name` with the settings `data`, its context told the window's
/// backend in the two cases of a text scale: where none is told, the type of the session the test runs in
/// decides whether the scale is applied (`ThemeContext::x11_font_text_scale`).
#[cfg(all(target_os = "linux", feature = "portal", feature = "serde"))]
pub(crate) fn gnome_snapshot(
    name: &str,
    data: &crate::gnome::GnomePortalData,
) -> super::SystemSnapshot {
    let mut snapshot = super::portal::snapshot_from_gnome_data(data);
    snapshot.context.display_backend = match name {
        SCALED_ON_WAYLAND => Some(crate::DisplayBackend::Wayland),
        SCALED_ON_X11 => Some(crate::DisplayBackend::X11),
        _ => None,
    };
    snapshot
}

/// The settings of 0.7.2's Windows reader tests (`windows.rs`, `light_reader`): light (a black
/// foreground), the accent `#0078D7`, no shade, no accessibility setting, no system colour; the family
/// "Segoe UI", a border 1 px wide and no other setting no event reports.
#[cfg(feature = "serde")]
fn default_windows_settings() -> crate::windows::WindowsSettings {
    use crate::windows::{
        CARET_BLINK_FAILED, FALLBACK_LANGUAGE, UnwatchedWindowsSettings, WindowsSettings,
    };
    WindowsSettings {
        accent: rgb(0, 120, 215),
        foreground: rgb(0, 0, 0),
        accent_shades: [None; 6],
        ui_font_family: Ok("Segoe UI".to_owned()),
        accessibility: None,
        sys_colors: None,
        unwatched: UnwatchedWindowsSettings {
            reduce_motion: None,
            auto_hide_scroll_bars: Err("not read".to_owned()),
            caret_blinking: true,
            caret_blink_time: CARET_BLINK_FAILED,
            hover_time: Err("not read".to_owned()),
            double_click_time: Err("not read".to_owned()),
            drag_distance: 0.0,
            double_click_width: 0.0,
            border_width: 1.0,
            icon_sizes: (0.0, 0.0),
            accent_on_title_bars: Ok(None),
            menu_show_delay: Ok(None),
            language: FALLBACK_LANGUAGE.to_owned(),
        },
    }
}

/// Windows' reader cases: the data of 0.7.2's Windows reader tests (`windows.rs`: its `SHADES`,
/// `distinct_sys_colors`, `reader_with_high_contrast` and caret times), a family of WinUI's rule, and,
/// where those tests use the preset's own value, another test input, so that a snapshot proves the
/// builder reads the setting; each named.
#[cfg(feature = "serde")]
pub(crate) fn windows_cases() -> Vec<(&'static str, crate::windows::WindowsSettings)> {
    use crate::windows::{
        AccessibilityData, CARET_BLINK_NONE, SysColors, UnwatchedWindowsSettings, WindowsSettings,
    };
    let white = rgb(255, 255, 255);
    let shades = || [1, 2, 3, 4, 5, 6].map(|b| Some(rgb(0, 0, b)));
    let japanese_family = || Ok("Yu Gothic UI".to_owned());
    let unwatched = || default_windows_settings().unwatched;
    let accent_on_title_bars = || UnwatchedWindowsSettings {
        accent_on_title_bars: Ok(Some(1)),
        ..unwatched()
    };
    let blink_time = |caret_blink_time| WindowsSettings {
        unwatched: UnwatchedWindowsSettings {
            caret_blink_time,
            ..unwatched()
        },
        ..default_windows_settings()
    };
    let high_contrast = |foreground| WindowsSettings {
        foreground,
        accent_shades: [Some(rgb(0, 90, 170)); 6],
        accessibility: Some(AccessibilityData {
            text_scaling_factor: None,
            high_contrast: Some(true),
            advanced_effects_enabled: None,
        }),
        sys_colors: Some(SysColors {
            window_bg: rgb(1, 1, 1),
            window_text: rgb(2, 2, 2),
            btn_face: rgb(3, 3, 3),
            btn_text: rgb(4, 4, 4),
            highlight: rgb(5, 5, 5),
            highlight_text: rgb(6, 6, 6),
            hotlight: rgb(8, 8, 8),
            gray_text: rgb(7, 7, 7),
        }),
        ..default_windows_settings()
    };
    let base = default_windows_settings;
    vec![
        ("light, no shade", base()),
        (
            "dark, no shade",
            WindowsSettings {
                foreground: white,
                ..base()
            },
        ),
        (
            "light, the shades",
            WindowsSettings {
                accent_shades: shades(),
                ..base()
            },
        ),
        (
            "dark, the shades",
            WindowsSettings {
                foreground: white,
                accent_shades: shades(),
                ..base()
            },
        ),
        (
            "light, AccentDark1 unread",
            WindowsSettings {
                accent_shades: {
                    let mut s = shades();
                    s[0] = None;
                    s
                },
                ..base()
            },
        ),
        (
            "dark, AccentLight2 and AccentLight3 unread",
            WindowsSettings {
                foreground: white,
                accent_shades: {
                    let mut s = shades();
                    s[4] = None;
                    s[5] = None;
                    s
                },
                ..base()
            },
        ),
        (
            "another family, light",
            WindowsSettings {
                ui_font_family: japanese_family(),
                ..base()
            },
        ),
        (
            "another family, dark",
            WindowsSettings {
                foreground: white,
                ui_font_family: japanese_family(),
                ..base()
            },
        ),
        (
            "the icon sizes",
            WindowsSettings {
                unwatched: UnwatchedWindowsSettings {
                    icon_sizes: (16.0, 32.0),
                    ..unwatched()
                },
                ..base()
            },
        ),
        (
            "other icon sizes and metrics",
            WindowsSettings {
                unwatched: UnwatchedWindowsSettings {
                    icon_sizes: (20.0, 40.0),
                    border_width: 2.0,
                    ..unwatched()
                },
                ..base()
            },
        ),
        ("high contrast, light", high_contrast(rgb(0, 0, 0))),
        ("high contrast, dark", high_contrast(white)),
        ("a caret blink time", blink_time(530)),
        ("another caret blink time", blink_time(1200)),
        ("a caret that does not blink", blink_time(CARET_BLINK_NONE)),
        (
            "other pointer times, scroll bars that stay",
            WindowsSettings {
                unwatched: UnwatchedWindowsSettings {
                    auto_hide_scroll_bars: Ok(false),
                    hover_time: Ok(300),
                    double_click_time: Ok(450),
                    drag_distance: 7.0,
                    double_click_width: 6.0,
                    menu_show_delay: Ok(Some("250".to_owned())),
                    ..unwatched()
                },
                ..base()
            },
        ),
        (
            "the accent on title bars, light",
            WindowsSettings {
                unwatched: accent_on_title_bars(),
                ..base()
            },
        ),
        (
            "the accent on title bars, dark",
            WindowsSettings {
                foreground: white,
                unwatched: accent_on_title_bars(),
                ..base()
            },
        ),
        (
            "animations and transparency off, a text scale",
            WindowsSettings {
                accessibility: Some(AccessibilityData {
                    text_scaling_factor: Some(1.5),
                    high_contrast: Some(false),
                    advanced_effects_enabled: Some(false),
                }),
                unwatched: UnwatchedWindowsSettings {
                    reduce_motion: Some(true),
                    ..unwatched()
                },
                ..base()
            },
        ),
    ]
}

/// A font of 0.7.2's macOS reader tests' shape (`macos.rs`, `sample_widget_fonts`): a family, a size in
/// points and a weight where given.
fn macos_font(family: &str, size: f32, weight: Option<u16>) -> OsFont {
    OsFont::new(
        Some(family.into()),
        Some(FontSize::Pt(size)),
        weight,
        None,
        None,
    )
}

/// The settings of 0.7.2's macOS reader tests (`macos.rs`: `sample_light_defaults`,
/// `sample_dark_defaults`, `sample_widget_fonts`): under Aqua the accent `#007AFF`, the window `#F6F6F6`,
/// black text, a white view and the separator `#C8C8C8`; under Dark Aqua the accent `#0A84FF`, the window
/// `#1E1E1E`, white text, the view `#2C2C2E` and the separator `#38383A`; no other colour; SF Pro and SF
/// Mono at 13 pt without a weight, the menu's SF Pro 14 pt at 400, the tooltip's 11 pt at 400 and the
/// title bar's 13 pt at 700; light, on macOS 15.7.9 (the version 0.7.2's tests give `macos-monterey`);
/// no scroller and no accessibility flag read, and no user default of
/// `UnwatchedMacosSettings` set.
fn default_macos_settings() -> crate::macos::MacosSettings {
    use crate::macos::{
        AccessibilityOptions, AppearanceColors, MacosSettings, UnwatchedMacosSettings,
        WidgetFontData,
    };
    MacosSettings {
        light: Some(AppearanceColors {
            control_accent: Some(rgb(0, 122, 255)),
            window_background: Some(rgb(246, 246, 246)),
            label: Some(rgb(0, 0, 0)),
            control_background: Some(rgb(255, 255, 255)),
            separator: Some(rgb(200, 200, 200)),
            ..AppearanceColors::default()
        }),
        dark: Some(AppearanceColors {
            control_accent: Some(rgb(10, 132, 255)),
            window_background: Some(rgb(30, 30, 30)),
            label: Some(rgb(255, 255, 255)),
            control_background: Some(rgb(44, 44, 46)),
            separator: Some(rgb(56, 56, 58)),
            ..AppearanceColors::default()
        }),
        font: macos_font("SF Pro", 13.0, None),
        mono_font: macos_font("SF Mono", 13.0, None),
        widget_fonts: WidgetFontData {
            menu_font: macos_font("SF Pro", 14.0, Some(400)),
            tooltip_font: macos_font("SF Pro", 11.0, Some(400)),
            title_bar_font: macos_font("SF Pro", 13.0, Some(700)),
        },
        scrollbar: None,
        accessibility: AccessibilityOptions::default(),
        unwatched: UnwatchedMacosSettings::default(),
        is_dark: false,
        version: crate::detect::OsVersion::new(15, 7, 9),
    }
}

/// A distinct colour for each of the 23 colours the reader reads (spec §8, "The macOS part",
/// *Colours*), `(n, n + offset, 2n)` for the `n`th in the order of `macos::AppearanceColors`, as 0.7.2's
/// Windows reader tests make a distinct value per system colour; no 0.7.2 test reads these colours, so
/// they are test inputs.
fn every_macos_colour(offset: u8) -> crate::macos::AppearanceColors {
    let c = |n: u8| Some(rgb(n, n.saturating_add(offset), n.saturating_mul(2)));
    crate::macos::AppearanceColors {
        label: c(1),
        control_accent: c(2),
        window_background: c(3),
        control_background: c(4),
        separator: c(5),
        secondary_label: c(6),
        alternate_selected_control_text: c(7),
        system_red: c(8),
        system_orange: c(9),
        system_green: c(10),
        system_blue: c(11),
        selected_content_background: c(12),
        unemphasized_selected_content_background: c(13),
        selected_text_background: c(14),
        selected_text: c(15),
        link: c(16),
        keyboard_focus_indicator: c(17),
        disabled_control_text: c(18),
        placeholder_text: c(19),
        text_insertion_point: c(20),
        alternate_row: c(21),
        header_text: c(22),
        window_frame_text: c(23),
    }
}

/// macOS' reader cases: the data of 0.7.2's macOS reader tests (`macos.rs`: the sample defaults and
/// fonts, the versions of its generation tests, the custom accent `#E0383E`, the scroller widths its
/// scroll bar test cites), and, for the reads no 0.7.2 test gives a value, a distinct colour per read
/// ([`every_macos_colour`]) and other fonts, so that a snapshot proves the builder reads the setting;
/// each named, with the preset it is pinned to (else the running version's generation).
pub(crate) fn macos_cases() -> Vec<(
    &'static str,
    crate::macos::MacosSettings,
    Option<crate::preset::Preset>,
)> {
    use crate::detect::OsVersion;
    use crate::macos::{
        AccessibilityOptions, AppearanceColors, MacosSettings, NumberDefault,
        UnwatchedMacosSettings, WidgetFontData,
    };
    use crate::preset::Preset;
    let base = default_macos_settings;
    let every = || MacosSettings {
        light: Some(every_macos_colour(100)),
        dark: Some(every_macos_colour(200)),
        ..base()
    };
    let scroller = |overlay: bool, width: f32| {
        Some(crate::macos::Scrollbar {
            groove_width: width,
            overlay_mode: overlay,
        })
    };
    let red = Some(rgb(224, 56, 62));
    let tahoe = OsVersion::new(26, 6, 2);
    let golden_gate = OsVersion::new(27, 0, 1);
    vec![
        ("0.7.2's sample data, light", base(), None),
        (
            "0.7.2's sample data, dark",
            MacosSettings {
                is_dark: true,
                ..base()
            },
            None,
        ),
        ("every colour, light", every(), None),
        (
            "every colour, dark",
            MacosSettings {
                is_dark: true,
                ..every()
            },
            None,
        ),
        (
            "macOS 26, every colour, light",
            MacosSettings {
                version: tahoe,
                ..every()
            },
            None,
        ),
        (
            "macOS 26, every colour, dark",
            MacosSettings {
                version: tahoe,
                is_dark: true,
                ..every()
            },
            None,
        ),
        (
            "macOS 27, every colour, light",
            MacosSettings {
                version: golden_gate,
                ..every()
            },
            None,
        ),
        (
            "macOS 27, every colour, dark",
            MacosSettings {
                version: golden_gate,
                is_dark: true,
                ..every()
            },
            None,
        ),
        (
            "macOS 13, no insertion point colour",
            MacosSettings {
                light: Some(AppearanceColors {
                    text_insertion_point: None,
                    ..every_macos_colour(100)
                }),
                version: OsVersion::new(13, 7, 8),
                ..every()
            },
            None,
        ),
        (
            "a custom accent, light",
            MacosSettings {
                light: Some(AppearanceColors {
                    control_accent: red,
                    ..AppearanceColors::default()
                }),
                ..base()
            },
            None,
        ),
        (
            "macOS 26, a custom accent, dark",
            MacosSettings {
                dark: Some(AppearanceColors {
                    control_accent: red,
                    ..AppearanceColors::default()
                }),
                is_dark: true,
                version: tahoe,
                ..base()
            },
            None,
        ),
        (
            "other fonts",
            MacosSettings {
                font: macos_font("Helvetica Neue", 12.0, Some(300)),
                mono_font: macos_font("Menlo", 11.0, Some(500)),
                widget_fonts: WidgetFontData {
                    menu_font: macos_font("Avenir", 15.0, Some(600)),
                    tooltip_font: macos_font("Optima", 10.0, Some(200)),
                    title_bar_font: macos_font("Futura", 14.0, Some(800)),
                },
                ..base()
            },
            None,
        ),
        (
            "fonts without a family or a weight",
            MacosSettings {
                font: OsFont::new(None, Some(FontSize::Pt(12.0)), None, None, None),
                mono_font: OsFont::default(),
                widget_fonts: WidgetFontData {
                    menu_font: OsFont::default(),
                    tooltip_font: OsFont::default(),
                    title_bar_font: OsFont::default(),
                },
                ..base()
            },
            None,
        ),
        (
            "the overlay scroller",
            MacosSettings {
                scrollbar: scroller(true, 16.0),
                ..base()
            },
            None,
        ),
        (
            "the legacy scroller",
            MacosSettings {
                scrollbar: scroller(false, 15.0),
                ..base()
            },
            None,
        ),
        (
            "macOS 26's legacy scroller",
            MacosSettings {
                scrollbar: scroller(false, 17.0),
                version: tahoe,
                ..base()
            },
            None,
        ),
        (
            "the accessibility flags",
            MacosSettings {
                accessibility: AccessibilityOptions {
                    reduce_motion: Some(true),
                    increase_contrast: Some(true),
                    reduce_transparency: Some(true),
                    differentiate_without_color: Some(true),
                },
                ..every()
            },
            None,
        ),
        (
            "full keyboard access, no font smoothing, toolbar button shapes",
            MacosSettings {
                unwatched: UnwatchedMacosSettings {
                    keyboard_ui_mode: NumberDefault::Number(2),
                    font_smoothing: NumberDefault::Number(0),
                    toolbar_button_shapes: NumberDefault::Number(1),
                    show_borders: NumberDefault::Absent,
                },
                ..base()
            },
            None,
        ),
        (
            "Aqua alone",
            MacosSettings {
                dark: None,
                ..every()
            },
            None,
        ),
        (
            "Aqua alone, dark",
            MacosSettings {
                dark: None,
                is_dark: true,
                ..base()
            },
            None,
        ),
        (
            "macOS 26 pinned to macos-monterey",
            MacosSettings {
                version: tahoe,
                ..every()
            },
            Some(Preset::MacosMonterey),
        ),
        (
            "macOS 15 pinned to macos-tahoe, dark",
            MacosSettings {
                is_dark: true,
                ..every()
            },
            Some(Preset::MacosTahoe),
        ),
    ]
}

/// The theme of a reader's snapshot: its preset (or `pinned`) with its context and settings, as
/// `Theme::from_system` makes it, but for one diagnostic: where a preset is pinned,
/// `Theme::from_system_with_preset` puts the pinned preset's OS-version diagnostic in place of the
/// reader's, and this keeps the reader's. The resolved values are the same.
#[cfg(any(
    feature = "__reader-cases",
    all(
        test,
        any(feature = "serde", all(target_os = "linux", feature = "kde"))
    )
))]
fn theme_of(
    snapshot: super::SystemSnapshot,
    pinned: Option<crate::preset::Preset>,
) -> crate::preset::Theme {
    crate::preset::Theme::preset(pinned.unwrap_or(snapshot.preset))
        .with_context(snapshot.context)
        .with_system_overrides(snapshot.overrides)
}

/// The theme of each case of GNOME's (on Linux with `portal`), Windows' and macOS' readers, named
/// `<reader>: <case>`.
#[cfg(any(feature = "__reader-cases", all(test, feature = "serde")))]
fn themes() -> Vec<(String, crate::preset::Theme)> {
    let mut themes = Vec::new();
    #[cfg(all(target_os = "linux", feature = "portal"))]
    themes.extend(gnome_cases().into_iter().map(|(name, data)| {
        let snapshot = gnome_snapshot(name, &data);
        (format!("GNOME: {name}"), theme_of(snapshot, None))
    }));
    themes.extend(windows_cases().into_iter().map(|(name, settings)| {
        let snapshot = super::windows::snapshot_from_settings(&settings);
        (format!("Windows: {name}"), theme_of(snapshot, None))
    }));
    themes.extend(macos_cases().into_iter().map(|(name, settings, pinned)| {
        let snapshot = super::macos::snapshot_from_settings(&settings);
        (format!("macOS: {name}"), theme_of(snapshot, pinned))
    }));
    themes
}

/// The kdeglobals files of `tests/fixtures/kde/`, by name.
#[cfg(all(
    target_os = "linux",
    feature = "kde",
    any(feature = "__reader-cases", test)
))]
const KDE_FIXTURES: [&str; 8] = [
    "breeze-dark",
    "breeze-light",
    "custom-accent",
    "font-rendering",
    "high-dpi",
    "malformed-values",
    "minimal",
    "missing-groups",
];

/// The folder of the KDE reader's fixtures, `tests/fixtures/kde/`.
#[cfg(all(
    target_os = "linux",
    feature = "kde",
    any(feature = "__reader-cases", test)
))]
pub(crate) fn kde_fixtures() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/kde")
}

/// The theme of each of [`KDE_FIXTURES`] in `dir`, read through the KDE reader, named
/// `KDE: <file stem>`; the first file that cannot be read is the error, naming it.
#[cfg(all(
    target_os = "linux",
    feature = "kde",
    any(feature = "__reader-cases", test)
))]
pub(crate) fn kde_themes(
    dir: &std::path::Path,
) -> crate::Result<Vec<(String, crate::preset::Theme)>> {
    KDE_FIXTURES
        .iter()
        .map(|name| {
            let path = dir.join(format!("{name}.ini"));
            let text = std::fs::read_to_string(&path).map_err(|err| {
                crate::Error::Io(std::io::Error::new(
                    err.kind(),
                    format!("{}: {err}", path.display()),
                ))
            })?;
            let mut ini = crate::kde::create_kde_parser();
            crate::kde::read_kconfig(&mut ini, &text);
            let snapshot = super::kde::snapshot_from_kdeglobals(&ini, None, None);
            Ok((format!("KDE: {name}"), theme_of(snapshot, None)))
        })
        .collect()
}

/// The readers' test cases, each named and its theme: GNOME's (on Linux), Windows' and macOS' reader
/// cases, then the KDE reader's fixtures (on Linux), `native-theme/tests/fixtures/kde/*.ini`, read
/// through the KDE reader. A name is `<reader>: <case>`, unique among them.
///
/// For the connectors' tests only (feature `__reader-cases`); not part of the API.
///
/// # Errors
///
/// [`Error::Io`](crate::Error::Io), naming the file, where a KDE fixture cannot be read.
#[cfg(feature = "__reader-cases")]
pub fn reader_cases() -> crate::Result<Vec<(String, crate::preset::Theme)>> {
    #[cfg_attr(not(all(target_os = "linux", feature = "kde")), allow(unused_mut))]
    let mut cases = themes();
    #[cfg(all(target_os = "linux", feature = "kde"))]
    cases.extend(kde_themes(&kde_fixtures())?);
    Ok(cases)
}

#[cfg(all(
    test,
    any(feature = "serde", all(target_os = "linux", feature = "kde"))
))]
mod tests {
    use super::*;

    /// The test data's own count: GNOME's 24 cases (on Linux with `portal`), Windows' 19 and macOS' 21,
    /// as the presets' snapshot tests count them.
    #[cfg(feature = "serde")]
    #[test]
    fn every_case_of_the_three_readers_gives_a_theme() {
        let cases = themes();
        let gnome = if cfg!(all(target_os = "linux", feature = "portal")) {
            24
        } else {
            0
        };
        assert_eq!(cases.len(), gnome + 19 + 22);
        let mut names = std::collections::BTreeSet::new();
        for (name, theme) in &cases {
            assert!(names.insert(name.clone()), "two cases named {name}");
            let _ = theme.resolve_current();
        }
        let first = cases.first().map(|(name, _)| name.as_str());
        if gnome > 0 {
            assert_eq!(first, Some("GNOME: the default data"));
        }
        assert!(names.contains("Windows: light, no shade"));
        assert!(names.contains("macOS: macOS 15 pinned to macos-tahoe, dark"));
    }

    /// A case's theme is its reader's snapshot: the snapshot's preset (or the pinned one), context and
    /// settings.
    #[cfg(feature = "serde")]
    #[test]
    fn a_case_s_theme_is_its_snapshot() {
        let cases = themes();
        let Some((_, theme)) = cases
            .iter()
            .find(|(name, _)| name == "macOS: macOS 26 pinned to macos-monterey")
        else {
            panic!("the pinned macOS case");
        };
        let Some((_, settings, _)) = macos_cases()
            .into_iter()
            .find(|(name, _, _)| *name == "macOS 26 pinned to macos-monterey")
        else {
            panic!("the pinned macOS case's settings");
        };
        let snapshot = super::super::macos::snapshot_from_settings(&settings);
        assert_eq!(theme.preset_id(), crate::Preset::MacosMonterey);
        assert_eq!(theme.context(), &snapshot.context);
        assert_eq!(theme.system_overrides(), Some(&snapshot.overrides));
    }

    /// KDE's cases are the eight kdeglobals files of `tests/fixtures/kde/`, each read through the KDE
    /// reader, named by its file.
    #[cfg(all(target_os = "linux", feature = "kde"))]
    #[test]
    fn kde_s_cases_are_the_eight_fixtures() -> Result<(), Box<dyn std::error::Error>> {
        let dir = kde_fixtures();
        let mut files = Vec::new();
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == "ini") {
                files.push(format!(
                    "KDE: {}",
                    path.file_stem().and_then(|s| s.to_str()).ok_or("a name")?
                ));
            }
        }
        files.sort();
        let cases = kde_themes(&dir)?;
        let names: Vec<String> = cases.iter().map(|(name, _)| name.clone()).collect();
        assert_eq!(names, files);
        assert_eq!(names.len(), 8);
        for (name, theme) in &cases {
            assert_eq!(theme.preset_id(), crate::Preset::KdeBreeze, "{name}");
            let _ = theme.resolve_current();
        }
        Ok(())
    }

    /// A fixture that cannot be read is an error naming its file, not a case left out.
    #[cfg(all(target_os = "linux", feature = "kde"))]
    #[test]
    fn a_missing_kde_fixture_is_an_error() {
        let dir = std::env::temp_dir().join("native-theme-no-kde-fixtures-here");
        let Err(err) = kde_themes(&dir) else {
            panic!("no fixture can be read from {}", dir.display());
        };
        assert_eq!(err.kind(), crate::ErrorKind::Io);
        assert!(err.to_string().contains("breeze-dark.ini"), "{err}");
    }

    /// With the feature, every case: the three readers' and KDE's.
    #[cfg(all(target_os = "linux", feature = "__reader-cases"))]
    #[test]
    fn reader_cases_gives_every_case() -> Result<(), crate::Error> {
        let cases = reader_cases()?;
        assert_eq!(cases.len(), 24 + 19 + 22 + 8);
        Ok(())
    }
}
