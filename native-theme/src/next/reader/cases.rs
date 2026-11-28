//! The readers' test cases: the data of 0.7.2's GNOME, Windows and macOS reader tests, each case named,
//! which the presets' snapshot tests feed to the readers' pure entries
//! (`portal::snapshot_from_gnome_data`, `windows::snapshot_from_settings`,
//! `macos::snapshot_from_settings`) and compare with the case's snapshot.

/// The portal's data of 0.7.2's GNOME reader tests (`gnome/mod.rs`, `default_gnome_data`): light, no
/// accent, the fonts `Cantarell 11`, `Source Code Pro 10` and `Cantarell Bold 11`, a text-scaling factor
/// of 1.0, overlay scroll bars, the icon theme `Adwaita`.
#[cfg(all(target_os = "linux", feature = "portal", feature = "serde"))]
fn default_gnome_data() -> crate::gnome::GnomePortalData {
    crate::gnome::GnomePortalData {
        is_dark: false,
        accent_rgb: None,
        high_contrast: false,
        reduce_motion: None,
        font_name: Some("Cantarell 11".to_owned()),
        monospace_font_name: Some("Source Code Pro 10".to_owned()),
        titlebar_font: Some("Cantarell Bold 11".to_owned()),
        text_scaling_factor: Some(1.0),
        session_type: None,
        overlay_scrolling: Some(true),
        cursor_blink: None,
        cursor_blink_time: None,
        cursor_blink_timeout: None,
        icon_theme: Some("Adwaita".to_owned()),
        gsettings_high_contrast: None,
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
            "a text scale on Wayland",
            with(|d| {
                d.text_scaling_factor = Some(1.5);
                d.session_type = Some("wayland".to_owned());
            }),
        ),
        (
            "a text scale on X11",
            with(|d| {
                d.text_scaling_factor = Some(1.5);
                d.session_type = Some("x11".to_owned());
            }),
        ),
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
                d.titlebar_font = None;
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

/// The settings of 0.7.2's Windows reader tests (`windows.rs`, `light_reader`): light (a black
/// foreground), the accent `#0078D7`, no shade, no font, no icon size, no accessibility setting, no
/// system colour; the scrollbar and border metrics of the reader's test stub (`read_widget_sizing`) and
/// no caret blink time.
#[cfg(feature = "serde")]
fn default_windows_settings() -> crate::windows::WindowsSettings {
    use crate::windows::{AllFonts, CARET_BLINK_FAILED, WidgetSizing, WindowsSettings};
    WindowsSettings {
        accent: crate::Rgba::rgb(0, 120, 215),
        foreground: crate::Rgba::rgb(0, 0, 0),
        accent_shades: [None; 6],
        fonts: AllFonts {
            msg: crate::model::FontSpec::default(),
            caption: crate::model::FontSpec::default(),
            menu: crate::model::FontSpec::default(),
            status: crate::model::FontSpec::default(),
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

/// Windows' reader cases: the data of 0.7.2's Windows reader tests (`windows.rs`: its `SHADES`,
/// `named_fonts`, `distinct_sys_colors`, `reader_with_high_contrast` and caret times), and, where those
/// tests use the preset's own value, another test input, so that a snapshot proves the builder reads the
/// setting; each named.
#[cfg(feature = "serde")]
pub(crate) fn windows_cases() -> Vec<(&'static str, crate::windows::WindowsSettings)> {
    use crate::windows::{
        AccessibilityData, AllFonts, CARET_BLINK_NONE, SysColors, WidgetSizing, WindowsSettings,
    };
    const WHITE: crate::Rgba = crate::Rgba::rgb(255, 255, 255);
    let shades = || [1, 2, 3, 4, 5, 6].map(|b| Some(crate::Rgba::rgb(0, 0, b)));
    let named_fonts = || {
        let spec = |size, weight| crate::model::FontSpec {
            family: Some("Segoe UI".into()),
            size: Some(crate::model::font::FontSize::Pt(size)),
            weight: Some(weight),
            ..Default::default()
        };
        AllFonts {
            msg: spec(9.0, 400),
            caption: spec(9.0, 700),
            menu: spec(9.0, 400),
            status: spec(8.0, 400),
        }
    };
    let high_contrast = |foreground| WindowsSettings {
        foreground,
        accent_shades: [Some(crate::Rgba::rgb(0, 90, 170)); 6],
        accessibility: Some(AccessibilityData {
            text_scaling_factor: None,
            high_contrast: Some(true),
            reduce_motion: None,
            advanced_effects_enabled: None,
        }),
        sys_colors: Some(SysColors {
            window_bg: crate::Rgba::rgb(1, 1, 1),
            window_text: crate::Rgba::rgb(2, 2, 2),
            btn_face: crate::Rgba::rgb(3, 3, 3),
            btn_text: crate::Rgba::rgb(4, 4, 4),
            highlight: crate::Rgba::rgb(5, 5, 5),
            highlight_text: crate::Rgba::rgb(6, 6, 6),
            hotlight: crate::Rgba::rgb(8, 8, 8),
            gray_text: crate::Rgba::rgb(7, 7, 7),
        }),
        ..default_windows_settings()
    };
    let base = default_windows_settings;
    vec![
        ("light, no shade", base()),
        (
            "dark, no shade",
            WindowsSettings {
                foreground: WHITE,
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
                foreground: WHITE,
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
                foreground: WHITE,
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
            "the named fonts, light",
            WindowsSettings {
                fonts: named_fonts(),
                ..base()
            },
        ),
        (
            "the named fonts, dark",
            WindowsSettings {
                foreground: WHITE,
                fonts: named_fonts(),
                ..base()
            },
        ),
        (
            "the icon sizes",
            WindowsSettings {
                icon_sizes: Some((16.0, 32.0)),
                ..base()
            },
        ),
        (
            "other icon sizes and metrics",
            WindowsSettings {
                icon_sizes: Some((20.0, 40.0)),
                sizing: WidgetSizing {
                    scrollbar_width: 21.0,
                    min_thumb_length: 23.0,
                    border_width: 2.0,
                },
                ..base()
            },
        ),
        (
            "high contrast, light",
            high_contrast(crate::Rgba::rgb(0, 0, 0)),
        ),
        ("high contrast, dark", high_contrast(WHITE)),
        (
            "a caret blink time",
            WindowsSettings {
                caret_blink_time: 530,
                ..base()
            },
        ),
        (
            "another caret blink time",
            WindowsSettings {
                caret_blink_time: 1200,
                ..base()
            },
        ),
        (
            "a caret that does not blink",
            WindowsSettings {
                caret_blink_time: CARET_BLINK_NONE,
                ..base()
            },
        ),
        (
            "animations and transparency off, a text scale",
            WindowsSettings {
                accessibility: Some(AccessibilityData {
                    text_scaling_factor: Some(1.5),
                    high_contrast: Some(false),
                    reduce_motion: Some(true),
                    advanced_effects_enabled: Some(false),
                }),
                ..base()
            },
        ),
    ]
}

/// A font of 0.7.2's macOS reader tests' shape (`macos.rs`, `sample_widget_fonts`): a family, a size in
/// points and a weight where given.
fn macos_font(family: &str, size: f32, weight: Option<u16>) -> crate::model::FontSpec {
    crate::model::FontSpec {
        family: Some(family.into()),
        size: Some(crate::model::font::FontSize::Pt(size)),
        weight,
        ..Default::default()
    }
}

/// The settings of 0.7.2's macOS reader tests (`macos.rs`: `sample_light_defaults`,
/// `sample_dark_defaults`, `sample_widget_fonts`): under Aqua the accent `#007AFF`, the window `#F6F6F6`,
/// black text, a white view and the separator `#C8C8C8`; under Dark Aqua the accent `#0A84FF`, the window
/// `#1E1E1E`, white text, the view `#2C2C2E` and the separator `#38383A`; no other colour; SF Pro and SF
/// Mono at 13 pt without a weight, the menu's SF Pro 14 pt at 400, the tooltip's 11 pt at 400 and the
/// title bar's 13 pt at 700; light, on macOS 15.7.9 (the version 0.7.2's tests give `macos-monterey`);
/// no scroller and no accessibility flag read.
fn default_macos_settings() -> crate::macos::MacosSettings {
    use crate::macos::{AppearanceColors, MacosSettings, WidgetFontData};
    MacosSettings {
        light: Some(AppearanceColors {
            control_accent: Some(crate::Rgba::rgb(0, 122, 255)),
            window_background: Some(crate::Rgba::rgb(246, 246, 246)),
            label: Some(crate::Rgba::rgb(0, 0, 0)),
            control_background: Some(crate::Rgba::rgb(255, 255, 255)),
            separator: Some(crate::Rgba::rgb(200, 200, 200)),
            ..AppearanceColors::default()
        }),
        dark: Some(AppearanceColors {
            control_accent: Some(crate::Rgba::rgb(10, 132, 255)),
            window_background: Some(crate::Rgba::rgb(30, 30, 30)),
            label: Some(crate::Rgba::rgb(255, 255, 255)),
            control_background: Some(crate::Rgba::rgb(44, 44, 46)),
            separator: Some(crate::Rgba::rgb(56, 56, 58)),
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
        reduce_motion: None,
        increase_contrast: None,
        reduce_transparency: None,
        is_dark: false,
        version: crate::pipeline::OsVersion::new(15, 7, 9),
    }
}

/// A distinct colour for each of the 24 colours the reader reads (spec §8, "The macOS part",
/// *Colours*), `(n, n + offset, 2n)` for the `n`th in the order of `macos::AppearanceColors`, as 0.7.2's
/// Windows reader tests make a distinct value per system colour; no 0.7.2 test reads these colours, so
/// they are test inputs.
fn every_macos_colour(offset: u8) -> crate::macos::AppearanceColors {
    let c = |n: u8| {
        Some(crate::Rgba::rgb(
            n,
            n.saturating_add(offset),
            n.saturating_mul(2),
        ))
    };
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
        grid: c(23),
        window_frame_text: c(24),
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
    Option<crate::next::preset::Preset>,
)> {
    use crate::macos::{AppearanceColors, MacosSettings, WidgetFontData};
    use crate::next::preset::Preset;
    use crate::pipeline::OsVersion;
    let base = default_macos_settings;
    let every = || MacosSettings {
        light: Some(every_macos_colour(100)),
        dark: Some(every_macos_colour(200)),
        ..base()
    };
    let scroller = |overlay: bool, width: f32| {
        Some(crate::ScrollbarTheme {
            groove_width: Some(width),
            overlay_mode: Some(overlay),
            ..Default::default()
        })
    };
    let red = Some(crate::Rgba::rgb(224, 56, 62));
    let tahoe = OsVersion::new(26, 6, 2);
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
                font: crate::model::FontSpec {
                    size: Some(crate::model::font::FontSize::Pt(12.0)),
                    ..Default::default()
                },
                mono_font: crate::model::FontSpec::default(),
                widget_fonts: WidgetFontData {
                    menu_font: crate::model::FontSpec::default(),
                    tooltip_font: crate::model::FontSpec::default(),
                    title_bar_font: crate::model::FontSpec::default(),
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
                reduce_motion: Some(true),
                increase_contrast: Some(true),
                reduce_transparency: Some(true),
                ..every()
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
