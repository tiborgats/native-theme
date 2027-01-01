use super::*;
use crate::Color;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The settings of a read where nothing answered.
fn nothing_read() -> GnomePortalData {
    GnomePortalData {
        is_dark: false,
        accent_rgb: None,
        gsettings_accent: None,
        high_contrast: false,
        reduce_motion: None,
        font_name: None,
        monospace_font_name: None,
        font_hinting: None,
        text_scaling_factor: None,
        overlay_scrolling: None,
        cursor_blink: None,
        cursor_blink_time: None,
        cursor_blink_timeout: None,
        icon_theme: None,
        cursor_theme: None,
        cursor_size: None,
        button_layout: None,
        double_click: None,
        drag_threshold: None,
        gsettings_high_contrast: None,
        show_status_shapes: None,
    }
}

/// A read where nothing answered states the scheme (light), the name and
/// the font DPI alone, in the default context, on `adwaita`.
#[test]
fn nothing_read_states_the_three_slots_the_reader_always_sets() {
    let snapshot = snapshot_from_gnome_data(&nothing_read());
    assert_eq!(snapshot.preset, Preset::Adwaita);
    assert_eq!(snapshot.context, ThemeContext::default());
    let expected = SystemOverrides {
        scheme: Some(Scheme::Light),
        theme_name: Some(Arc::from("GNOME")),
        font_dpi: Some(crate::detect::LINUX_FONT_DPI),
        ..SystemOverrides::default()
    };
    assert_eq!(snapshot.overrides, expected);
}

/// Each setting reaches its slot: the scheme, the accent in 8 bits, the two
/// fonts, the icon theme, the overlay scroll bars and the caret's times as
/// the 0.7.2 reader computes them (the cycle halved, the time-out in
/// milliseconds).
#[test]
fn each_setting_reaches_its_slot() -> TestResult {
    let data = GnomePortalData {
        is_dark: true,
        accent_rgb: Some((
            0x35 as f64 / 255.0,
            0x84 as f64 / 255.0,
            0xe4 as f64 / 255.0,
        )),
        font_name: Some("Cantarell 11".to_owned()),
        monospace_font_name: Some("Source Code Pro 10".to_owned()),
        overlay_scrolling: Some(false),
        cursor_blink_time: Some(1000),
        cursor_blink_timeout: Some(5),
        icon_theme: Some("Papirus".to_owned()),
        ..nothing_read()
    };
    let overrides = overrides_from_gnome_data(&data);
    assert_eq!(overrides.scheme, Some(Scheme::Dark));
    assert_eq!(overrides.accent, Some(Color::from_hex("#3584e4")?));
    let font = |family: &str, size: f32, weight: u16| OsFont {
        family: Some(Arc::from(family)),
        size: Some(FontSize::Pt(size)),
        weight: Some(weight),
        style: Some(FontStyle::Normal),
        width: None,
        line_metrics: None,
        bold_line_metrics: None,
    };
    assert_eq!(overrides.ui_font, Some(font("Cantarell", 11.0, 400)));
    assert_eq!(
        overrides.monospace_font,
        Some(font("Source Code Pro", 10.0, 400))
    );
    assert_eq!(overrides.title_bar_font, None);
    assert_eq!(overrides.icon_theme.as_deref(), Some("Papirus"));
    assert_eq!(overrides.icon_sizes, None);
    assert_eq!(overrides.overlay_scrollbars, Some(false));
    assert_eq!(
        (
            overrides.caret_blink_on_ms,
            overrides.caret_blink_off_ms,
            overrides.caret_blink_timeout_ms
        ),
        (Some(500), Some(500), Some(5000))
    );
    assert!(overrides.color_schemes.is_empty());
    Ok(())
}

/// The settings 0.8.4 reads reach their slots, and through the builder the
/// theme; the hinting brings the grey GNOME draws in whatever it is, and the
/// preset's coverage stands beside it. A slot the builder does not lay leaves
/// the preset's value.
#[test]
fn the_pointer_the_buttons_and_the_hinting_reach_the_theme() {
    use crate::preset::Theme;
    use crate::typography::{FontHinting, TextCoverage};
    let data = GnomePortalData {
        font_hinting: Some(FontHinting::Full),
        cursor_theme: Some("Bibata".to_owned()),
        cursor_size: Some(48),
        button_layout: Some("close,minimize:appmenu,maximize".to_owned()),
        double_click: Some(600),
        drag_threshold: Some(12),
        show_status_shapes: Some(true),
        ..nothing_read()
    };
    let snapshot = snapshot_from_gnome_data(&data);
    let theme = Theme::preset(snapshot.preset)
        .with_system_overrides(snapshot.overrides)
        .resolve(&snapshot.context);
    assert_eq!(
        theme.typography.rendering,
        TextRendering::new(
            Some(Antialiasing::Grayscale),
            Some(FontHinting::Full),
            None,
            None,
            Some(TextCoverage::Linear)
        )
    );
    assert_eq!(theme.layout.cursor_theme.as_deref(), Some("Bibata"));
    assert_eq!(theme.layout.cursor_size_px, Some(48.0));
    let buttons = theme.window.caption_layout;
    assert_eq!(
        buttons.as_ref().map(|layout| &*layout.leading),
        Some([CaptionButtonKind::Close, CaptionButtonKind::Minimize].as_slice())
    );
    assert_eq!(
        buttons.as_ref().map(|layout| &*layout.trailing),
        Some([CaptionButtonKind::Maximize].as_slice())
    );
    assert_eq!(theme.timings.double_click_ms, Some(600));
    assert_eq!(theme.timings.drag_threshold_px, Some(12.0));
    assert_eq!(theme.switch.show_state_glyphs, Some(true));
}

/// GNOME's default session, every setting at its schema's default
/// (gnome-rows.md GN-1, GN-72) and its blue from the portal or from gsettings, is exactly the
/// preset in both schemes but for the theme's name, which is the system's
/// ([`THEME_NAME`]): a value the preset states otherwise than GNOME's
/// default, or a place the accent reaches and the preset's own constant does
/// not equal, fails.
#[test]
fn gnome_s_default_session_is_the_preset() {
    use crate::gnome::accent::Accent;
    use crate::preset::Theme;
    for (is_dark, by_portal) in [(false, true), (false, false), (true, true), (true, false)] {
        let data = GnomePortalData {
            is_dark,
            accent_rgb: by_portal.then_some((
                f64::from(0x35_u8) / 255.0,
                f64::from(0x84_u8) / 255.0,
                f64::from(0xe4_u8) / 255.0,
            )),
            gsettings_accent: (!by_portal).then_some(Accent::Blue),
            font_name: Some("Adwaita Sans 11".to_owned()),
            monospace_font_name: Some("Adwaita Mono 11".to_owned()),
            text_scaling_factor: Some(1.0),
            overlay_scrolling: Some(true),
            cursor_blink: Some(true),
            cursor_blink_time: Some(1200),
            cursor_blink_timeout: Some(10),
            icon_theme: Some("Adwaita".to_owned()),
            cursor_theme: Some("Adwaita".to_owned()),
            cursor_size: Some(24),
            button_layout: Some("appmenu:close".to_owned()),
            double_click: Some(400),
            drag_threshold: Some(8),
            gsettings_high_contrast: Some(false),
            show_status_shapes: Some(false),
            ..nothing_read()
        };
        let snapshot = snapshot_from_gnome_data(&data);
        let preset = Theme::preset(Preset::Adwaita).resolve(&snapshot.context);
        let mut theme = Theme::preset(snapshot.preset)
            .with_system_overrides(snapshot.overrides)
            .resolve(&snapshot.context);
        assert_eq!(&*theme.name, THEME_NAME);
        assert_eq!(&*preset.name, Preset::Adwaita.display_name());
        theme.name = preset.name.clone();
        assert_eq!(theme, preset, "dark {is_dark}, by the portal {by_portal}");
    }
}

/// The icon theme is one setting for both schemes: it holds in the scheme the
/// system was not read in too, where the preset's own stood up to 0.8.3.
#[test]
fn the_icon_theme_holds_in_both_schemes() {
    use crate::preset::Theme;
    for is_dark in [false, true] {
        let data = GnomePortalData {
            is_dark,
            icon_theme: Some("Papirus".to_owned()),
            ..nothing_read()
        };
        let theme =
            Theme::preset(Preset::Adwaita).with_system_overrides(overrides_from_gnome_data(&data));
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            assert_eq!(
                theme.resolve(&ctx).icons.theme.as_deref(),
                Some("Papirus"),
                "read dark {is_dark}, {:?}",
                ctx.scheme
            );
        }
    }
}

/// The preset pinned on a system that names an icon theme for each scheme, as
/// KDE with its automatic switch does, shows each in its own scheme. With the
/// one theme for both, the dark theme's icons stand in the light scheme.
#[test]
fn a_system_with_two_icon_themes_shows_each_in_its_scheme() {
    use crate::preset::Theme;
    let theme = Theme::preset(Preset::Adwaita).with_system_overrides(SystemOverrides {
        scheme: Some(Scheme::Dark),
        icon_theme: Some(Arc::from("breeze-dark")),
        other_scheme_icon_theme: Some(Arc::from("breeze")),
        ..SystemOverrides::default()
    });
    for (ctx, name) in [
        (ThemeContext::light(), "breeze"),
        (ThemeContext::dark(), "breeze-dark"),
    ] {
        let icons = theme.resolve(&ctx).icons;
        assert_eq!(icons.theme.as_deref(), Some(name), "{:?}", ctx.scheme);
    }
}

/// A `button-layout` as GNOME writes it: two lists parted by a colon, one
/// list alone at the leading end, an empty one no button, and names that are
/// no caption button passed over.
#[test]
fn a_button_layout_is_two_lists() {
    use CaptionButtonKind::{Close, Maximize, Minimize};
    let cases: [(&str, &[CaptionButtonKind], &[CaptionButtonKind]); 7] = [
        ("", &[], &[]),
        ("appmenu:close", &[], &[Close]),
        (
            "appmenu:minimize,maximize,close",
            &[],
            &[Minimize, Maximize, Close],
        ),
        ("close:", &[Close], &[]),
        ("close", &[Close], &[]),
        (":", &[], &[]),
        (":spacer, close", &[], &[Close]),
    ];
    for (value, leading, trailing) in cases {
        let layout = caption_layout(value);
        assert_eq!(&*layout.leading, leading, "{value:?}");
        assert_eq!(&*layout.trailing, trailing, "{value:?}");
    }
}

/// The title is the UI font at weight 700 whatever `titlebar-font` says,
/// which the reader no longer reads (gnome.md 4.1).
#[test]
fn the_title_is_the_ui_font_in_bold() {
    use crate::preset::Theme;
    use crate::window::WindowState;
    let data = GnomePortalData {
        font_name: Some("Inter 12".to_owned()),
        ..nothing_read()
    };
    let snapshot = snapshot_from_gnome_data(&data);
    let theme = Theme::preset(snapshot.preset)
        .with_system_overrides(snapshot.overrides)
        .resolve(&snapshot.context);
    let title = theme.window.title(WindowState::default());
    assert_eq!(title.family.as_ref(), "Inter");
    assert_eq!(title.size_px, theme.typography.body.size_px);
    assert_eq!(title.weight, 700);
}

/// A caret that does not blink states an off time of 0 beside the half
/// cycle, as the 0.7.2 reader states it.
#[test]
fn a_caret_that_does_not_blink_is_off_for_0_ms() {
    let data = GnomePortalData {
        cursor_blink: Some(false),
        cursor_blink_time: Some(1200),
        ..nothing_read()
    };
    let overrides = overrides_from_gnome_data(&data);
    assert_eq!(overrides.caret_blink_on_ms, Some(600));
    assert_eq!(overrides.caret_blink_off_ms, Some(0));
}

/// An accent with a channel outside 0..=1 is not carried.
#[test]
fn an_accent_out_of_range_is_not_carried() {
    for accent in [(1.5, 0.0, 0.0), (0.0, -0.1, 0.0)] {
        let data = GnomePortalData {
            accent_rgb: Some(accent),
            ..nothing_read()
        };
        assert_eq!(overrides_from_gnome_data(&data).accent, None, "{accent:?}");
    }
}

/// High contrast is the portal's or gsettings'; reduced motion is the merged
/// answer's.
#[test]
fn contrast_and_motion_reach_the_context() {
    let portal = GnomePortalData {
        high_contrast: true,
        ..nothing_read()
    };
    let gsettings = GnomePortalData {
        gsettings_high_contrast: Some(true),
        ..nothing_read()
    };
    for data in [portal, gsettings] {
        assert_eq!(context_from_gnome_data(&data).0.contrast, Contrast::High);
    }
    let reduced = GnomePortalData {
        reduce_motion: Some(true),
        ..nothing_read()
    };
    assert_eq!(
        context_from_gnome_data(&reduced).0.motion,
        MotionPreference::Reduced
    );
    let full = GnomePortalData {
        reduce_motion: Some(false),
        ..nothing_read()
    };
    assert_eq!(
        context_from_gnome_data(&full).0.motion,
        MotionPreference::Full
    );
}

/// The snapshot of a read that gave the text-scaling factor `factor` alone.
fn scaled(factor: f32) -> SystemSnapshot {
    snapshot_from_gnome_data(&GnomePortalData {
        text_scaling_factor: Some(factor),
        ..nothing_read()
    })
}

/// The text scale is the factor, and the X11 font size's too; 1.0, with a
/// diagnostic and nothing in the X11 font size, where the factor is not a
/// finite number above 0.
#[test]
fn the_text_scale_is_the_x11_font_size_s_too_where_valid() {
    let read = |factor: f32| {
        let snapshot = scaled(factor);
        (
            snapshot.context.text_scale,
            snapshot.context.x11_font_text_scale,
            snapshot.overrides.diagnostics.len(),
        )
    };
    assert_eq!(read(1.5), (1.5, Some(1.5), 0));
    for invalid in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(read(invalid), (1.0, None, 1), "{invalid}");
    }
}

/// Backlog 5500: a window on X11 applies none of GNOME's factor, in a Wayland
/// session too once the program tells its backend, and in an X11 session
/// without being told; a Wayland window applies it all, and an application's
/// own zoom stays on both. Before, the reader looked at the session's type
/// alone, so an X11 window in a Wayland session drew the factor twice.
#[test]
fn a_window_on_x11_applies_no_text_scale_twice() {
    use crate::query::DisplayBackend::{Wayland, X11};
    let context = scaled(1.5).context;
    for (backend, session, applied) in [
        (None, "x11", 1.0),
        (None, "wayland", 1.5),
        (None, "tty", 1.5),
        (Some(X11), "wayland", 1.0),
        (Some(X11), "tty", 1.0),
        (Some(Wayland), "x11", 1.5),
    ] {
        for zoom in [1.0, 1.2] {
            let mut ctx = context.clone().with_text_scale(1.5 * zoom);
            ctx.display_backend = backend;
            let scale = ctx.applied_text_scale(|| Some(session.to_owned()));
            assert!(
                (scale - applied * zoom).abs() < 1e-6,
                "{backend:?} {session} {zoom}: {scale}"
            );
        }
    }
}

/// A font string as Pango reads it: the style words, a pixel size, the first
/// entry of a family list; no font where the string has no size or no
/// family.
#[test]
fn fonts_as_pango_reads_them() {
    let read = |s: &str| font(Some(s));
    let bold_italic = read("Cantarell Bold Italic 11");
    assert_eq!(
        bold_italic.as_ref().and_then(|f| f.weight),
        Some(700),
        "{bold_italic:?}"
    );
    assert_eq!(bold_italic.and_then(|f| f.style), Some(FontStyle::Italic));
    assert_eq!(
        read("Cantarell 15px").and_then(|f| f.size),
        Some(FontSize::Px(15.0))
    );
    assert_eq!(
        read("Cantarell,Sans 11").and_then(|f| f.family).as_deref(),
        Some("Cantarell")
    );
    assert_eq!(read("Adwaita Sans"), None);
    assert_eq!(read("11"), None);
    assert_eq!(read(""), None);
    assert_eq!(
        read("Sans Ultra-Heavy 11").and_then(|f| f.weight),
        Some(900)
    );
}
