use super::*;

use crate::geometry::Stroke;
use crate::kde::{create_kde_parser, parse_icon_sizes_from_content, read_kconfig};
use crate::paint::Paint;
use crate::query::WidgetState;
use crate::reader::FaceLineMetrics;
use crate::roles::StatusKind;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// `content` parsed as the 0.7.2 reader parses a kdeglobals file.
fn parsed(content: &str) -> Ini {
    let mut ini = create_kde_parser();
    read_kconfig(&mut ini, content);
    ini
}

/// The opaque colour of these 8-bit channels.
fn rgb(r: u8, g: u8, b: u8) -> Option<Color> {
    Some(Color::from_srgb8(r, g, b, u8::MAX))
}

fn os_font(family: &str, size: FontSize, weight: u16) -> Option<OsFont> {
    Some(OsFont {
        family: Some(Arc::from(family)),
        size: Some(size),
        weight: Some(weight),
        style: Some(FontStyle::Normal),
        width: None,
        line_metrics: None,
        bold_line_metrics: None,
    })
}

/// What `overrides_from_kdeglobals` states for every file, the scheme, the
/// font DPI and the name of a file without `[General] ColorScheme`, with
/// `colors` as the scheme's entry.
fn expected(scheme: Scheme, colors: Option<OsColors>) -> SystemOverrides {
    SystemOverrides {
        color_schemes: colors
            .map(|c| ((scheme, Contrast::Normal), c))
            .into_iter()
            .collect(),
        scheme: Some(scheme),
        theme_name: Some(Arc::from("KDE")),
        font_dpi: Some(96.0),
        ..SystemOverrides::default()
    }
}

const BREEZE_LIGHT: &str = include_str!("../../../tests/fixtures/kde/breeze-light.ini");
const BREEZE_INDEX: &str = include_str!("../../../tests/fixtures/kde/breeze-index.theme");
const MINIMAL: &str = include_str!("../../../tests/fixtures/kde/minimal.ini");
const MISSING_GROUPS: &str = include_str!("../../../tests/fixtures/kde/missing-groups.ini");
const MALFORMED: &str = include_str!("../../../tests/fixtures/kde/malformed-values.ini");
const FONT_RENDERING: &str = include_str!("../../../tests/fixtures/kde/font-rendering.ini");

// The expected values below are read from the fixtures by eye.

#[test]
fn breeze_light() {
    let icon_sizes = parse_icon_sizes_from_content(&parsed(BREEZE_INDEX));
    let got = overrides_from_kdeglobals(&parsed(BREEZE_LIGHT), Some(icon_sizes), None);
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: Some(SurfaceColors::new(
                rgb(239, 240, 241),
                rgb(35, 38, 41),
                rgb(112, 125, 138),
                None,
                None,
            )),
            view: Some(SurfaceColors::new(
                rgb(255, 255, 255),
                rgb(35, 38, 41),
                rgb(112, 125, 138),
                None,
                None,
            )),
            header: Some(SurfaceColors::new(
                rgb(222, 224, 226),
                rgb(35, 38, 41),
                None,
                None,
                None,
            )),
            tooltip: Some(SurfaceColors::new(
                rgb(247, 247, 247),
                rgb(35, 38, 41),
                None,
                None,
                None,
            )),
            // kde.md R1: the Header set's, as the file has a `[Colors:Header]` group; the
            // inactive one `[Colors:Header][Inactive]`'s, which the file writes as Plasma does
            // (the Window set's keys, kde-more.md K156 to K158).
            title_bar: Some(SurfaceColors::new(
                rgb(222, 224, 226),
                rgb(35, 38, 41),
                None,
                None,
                None,
            )),
            title_bar_inactive: Some(SurfaceColors::new(
                rgb(239, 240, 241),
                rgb(35, 38, 41),
                None,
                None,
                None,
            )),
            button: Some(SurfaceColors::new(
                rgb(252, 252, 252),
                rgb(35, 38, 41),
                None,
                None,
                None,
            )),
            ..OsSurfaceOverrides::default()
        }),
        selection: Some(OsSelectionColors::new(
            rgb(61, 174, 233),
            rgb(255, 255, 255),
            None,
            None,
        )),
        link: rgb(41, 128, 185),
        link_visited: rgb(155, 89, 182),
        status: Some([
            rgb(218, 68, 83),
            rgb(246, 116, 0),
            rgb(39, 174, 96),
            rgb(61, 174, 233),
        ]),
        alternate_row_background: rgb(247, 247, 247),
        kde_decoration_focus: rgb(61, 174, 233),
        kde_decoration_hover: rgb(61, 174, 233),
        kde_window_alternate_background: rgb(227, 229, 231),
        kde_window_decoration_focus: rgb(61, 174, 233),
        kde_window_decoration_hover: rgb(61, 174, 233),
        kde_title_bar_inactive_negative: rgb(218, 68, 83),
        ..OsColors::default()
    };
    let want = SystemOverrides {
        theme_name: Some(Arc::from("BreezeLight")),
        ui_font: os_font("Noto Sans", FontSize::Pt(10.0), 400),
        monospace_font: os_font("Hack", FontSize::Pt(10.0), 400),
        caption_font: os_font("Noto Sans", FontSize::Pt(7.0), 400),
        menu_font: os_font("Noto Sans", FontSize::Pt(9.0), 400),
        toolbar_font: os_font("Noto Sans", FontSize::Pt(8.0), 400),
        icon_theme: Some(Arc::from("breeze")),
        // breeze-index.theme: MainToolbarDefault, SmallDefault, DesktopDefault, DialogDefault,
        // PanelDefault.
        icon_sizes: Some(IconSizes::new(
            Some(22.0),
            Some(16.0),
            Some(48.0),
            Some(32.0),
            Some(48.0),
        )),
        animation_scale: Some(1.0),
        ..expected(Scheme::Light, Some(colors))
    };
    assert_eq!(got, want);
}

/// The Window set `background` and `foreground` as both title bars, KWin's choice for a file
/// with neither a Header group nor `[WM]` (kde.md R1).
fn window_title_bars(background: Option<Color>, foreground: Option<Color>) -> OsSurfaceOverrides {
    let window = Some(SurfaceColors::new(background, foreground, None, None, None));
    OsSurfaceOverrides {
        title_bar: window,
        title_bar_inactive: window,
        ..OsSurfaceOverrides::default()
    }
}

/// `colors` with the client's defaults for the Window keys a Window group lacks (kde-more.md
/// K1231, probe Q73): the status colours, BackgroundAlternate, DecorationFocus and
/// DecorationHover; and the built-in close negative (K1225 to K1227).
fn with_window_defaults(colors: OsColors) -> OsColors {
    OsColors {
        status: Some([
            rgb(218, 68, 83),
            rgb(246, 116, 0),
            rgb(39, 174, 96),
            rgb(61, 174, 233),
        ]),
        kde_window_alternate_background: rgb(227, 229, 231),
        kde_window_decoration_focus: rgb(61, 174, 233),
        kde_window_decoration_hover: rgb(147, 206, 233),
        kde_title_bar_inactive_negative: rgb(218, 68, 83),
        ..colors
    }
}

/// The Window set `background` and `foreground`, its ForegroundInactive the client's default
/// (K1231).
fn window_set_of(background: Option<Color>, foreground: Option<Color>) -> Option<SurfaceColors> {
    Some(SurfaceColors::new(
        background,
        foreground,
        rgb(112, 125, 138),
        None,
        None,
    ))
}

#[test]
fn minimal() {
    let got = overrides_from_kdeglobals(&parsed(MINIMAL), None, None);
    let colors = with_window_defaults(OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: window_set_of(rgb(49, 54, 59), rgb(239, 240, 241)),
            ..window_title_bars(rgb(49, 54, 59), rgb(239, 240, 241))
        }),
        kde_no_header_group: true,
        // Review 89, S1: no View text where a scheme is stated, the window's outline unknown
        kde_view_foreground_unread: true,
        ..OsColors::default()
    });
    assert_eq!(got, expected(Scheme::Dark, Some(colors)));
}

#[test]
fn partial() {
    let got = overrides_from_kdeglobals(&parsed(MISSING_GROUPS), None, None);
    let colors = with_window_defaults(OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: window_set_of(rgb(49, 54, 59), rgb(239, 240, 241)),
            view: Some(SurfaceColors::new(
                rgb(35, 38, 41),
                rgb(252, 252, 252),
                None,
                None,
                None,
            )),
            button: Some(SurfaceColors::new(
                rgb(49, 54, 59),
                rgb(239, 240, 241),
                None,
                None,
                None,
            )),
            ..window_title_bars(rgb(49, 54, 59), rgb(239, 240, 241))
        }),
        kde_decoration_focus: rgb(61, 174, 233),
        kde_no_header_group: true,
        ..OsColors::default()
    });
    let want = SystemOverrides {
        theme_name: Some(Arc::from("MissingGroups")),
        ..expected(Scheme::Dark, Some(colors))
    };
    assert_eq!(got, want);
}

#[test]
fn malformed() {
    let got = overrides_from_kdeglobals(&parsed(MALFORMED), None, None);
    // `abc,def,ghi`, `252,252`, an empty value and `256,0,0` are no colours; `forceFontDPI`
    // is no kdeglobals setting the reader reads. The title bars are the Window set's; its text,
    // `abc,def,ghi`, a value with a comma of a shape not measured (kde-more.md K1234 and K1255
    // name the shapes that count as missing), is not read: no window text, the title text
    // unread in both states, and the Header set's, which is the Window set's here (review 88,
    // M1). The View text, `252,252`, is not read: the window's outline, which mixes it, unknown
    // (review 88, S3). Each colour not read as written is reported.
    let not_read = |key: &str, value: &str| {
        DiagnosticEntry::new(
            "kdeglobals",
            format!(
                "[{key} {value:?} is not a colour the reader reads (red, green and blue, each 0 \
                 to 255, comma-separated); it is not read"
            ),
        )
    };
    let colors = with_window_defaults(OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: window_set_of(rgb(49, 54, 59), None),
            view: Some(SurfaceColors::new(rgb(35, 38, 41), None, None, None, None)),
            ..window_title_bars(rgb(49, 54, 59), None)
        }),
        kde_decoration_focus: rgb(61, 174, 233),
        kde_no_header_group: true,
        kde_title_text_unread: [true; 2],
        kde_header_unread: [false, true],
        kde_header_inactive_foreground_unread: true,
        kde_view_foreground_unread: true,
        ..OsColors::default()
    });
    let want = SystemOverrides {
        theme_name: Some(Arc::from("Malformed")),
        diagnostics: vec![
            not_read("Colors:Window] ForegroundNormal", "abc,def,ghi"),
            not_read("Colors:View] ForegroundNormal", "252,252"),
            not_read("Colors:Button] BackgroundNormal", ""),
            not_read("Colors:Button] ForegroundNormal", "256,0,0"),
        ],
        ..expected(Scheme::Dark, Some(colors))
    };
    assert_eq!(got, want);
}

#[test]
fn icon_sizes_are_dropped_without_an_icon_theme() {
    let icon_sizes = parse_icon_sizes_from_content(&parsed(BREEZE_INDEX));
    let sized = |content: &str| overrides_from_kdeglobals(&parsed(content), Some(icon_sizes), None);
    assert_eq!(sized("").icon_theme, None);
    assert_eq!(sized("").icon_sizes, None);
    assert_eq!(sized("[Icons]\nTheme=\n").icon_sizes, None);
    let named = sized("[Icons]\nTheme=breeze\n");
    assert_eq!(named.icon_theme, Some(Arc::from("breeze")));
    assert_eq!(
        named.icon_sizes,
        Some(IconSizes::new(
            icon_sizes.toolbar,
            icon_sizes.small,
            icon_sizes.large,
            icon_sizes.dialog,
            icon_sizes.panel,
        ))
    );
    assert!(icon_sizes.toolbar.is_some());
}

#[test]
fn an_empty_file_states_only_the_scheme_the_font_dpi_and_the_name() {
    assert_eq!(
        overrides_from_kdeglobals(&parsed(""), None, None),
        expected(Scheme::Light, None)
    );
}

/// Each fixture's scheme and motion preference, read from the files by eye:
/// `[Colors:Window] BackgroundNormal` (49,54,59 and the like dark, 239,240,241
/// light, none light) and `[KDE] AnimationDurationFactor` (0 in the two dark
/// Breeze files).
const FIXTURE_CONTEXTS: &[(&str, Scheme, MotionPreference)] = &[
    ("BreezeDark.colors", Scheme::Dark, MotionPreference::Full),
    ("BreezeLight.colors", Scheme::Light, MotionPreference::Full),
    ("breeze-dark.ini", Scheme::Dark, MotionPreference::None),
    ("breeze-index.theme", Scheme::Light, MotionPreference::Full),
    ("breeze-light.ini", Scheme::Light, MotionPreference::Full),
    ("custom-accent.ini", Scheme::Dark, MotionPreference::None),
    ("font-rendering.ini", Scheme::Light, MotionPreference::Full),
    ("high-dpi.ini", Scheme::Dark, MotionPreference::Full),
    ("malformed-values.ini", Scheme::Dark, MotionPreference::Full),
    ("minimal.ini", Scheme::Dark, MotionPreference::Full),
    ("missing-groups.ini", Scheme::Dark, MotionPreference::Full),
];

#[test]
fn every_fixture_gives_its_context_and_snapshot() -> TestResult {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/kde");
    let mut files = 0_usize;
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("a fixture's name")?;
        let &(_, scheme, motion) = FIXTURE_CONTEXTS
            .iter()
            .find(|(file, _, _)| *file == name)
            .ok_or_else(|| format!("no expected context for {name}"))?;
        let content = std::fs::read_to_string(&path)?;
        let ini = parsed(&content);
        let context = context_from_kdeglobals(&ini);
        let mut want = ThemeContext::default().with_scheme(scheme);
        want.motion = motion;
        assert_eq!(context, want, "{name}");
        // What the 0.7.2 reader's `accessibility` block stated of the same
        // file: reduced motion as `kde::reduce_motion` reads it, no high
        // contrast, text scale 1.0, no reduced transparency.
        assert_eq!(
            context.motion != MotionPreference::Full,
            crate::kde::reduce_motion(&ini),
            "{name}"
        );
        assert_eq!(context.contrast, Contrast::Normal, "{name}");
        assert_eq!(context.text_scale, 1.0, "{name}");
        assert!(!context.reduced_transparency, "{name}");
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        assert_eq!(snapshot.preset, Preset::KdeBreeze, "{name}");
        assert_eq!(snapshot.context, context, "{name}");
        assert_eq!(
            snapshot.overrides,
            overrides_from_kdeglobals(&ini, None, None),
            "{name}"
        );
        assert_eq!(snapshot.overrides.scheme, Some(scheme), "{name}");
        // Every value of the fixtures reads as written, Breeze's own scheme files' among them;
        // only the malformed one's do not.
        assert_eq!(
            snapshot.overrides.diagnostics.is_empty(),
            name != "malformed-values.ini",
            "{name}: {:?}",
            snapshot.overrides.diagnostics
        );
        files = files.saturating_add(1);
    }
    assert_eq!(
        files,
        FIXTURE_CONTEXTS.len(),
        "the fixtures of tests/fixtures/kde/"
    );
    Ok(())
}

/// A factor of 0 or below means no motion (K511, K528; `-inf` as -1), for the reader's
/// context and for `detect_reduced_motion`'s `kde::reduce_motion` alike.
#[test]
fn a_zero_or_negative_animation_factor_means_no_motion() {
    let motion = |content: &str| {
        let ini = parsed(content);
        let motion = context_from_kdeglobals(&ini).motion;
        assert_eq!(
            crate::kde::reduce_motion(&ini),
            motion == MotionPreference::None,
            "{content:?}"
        );
        motion
    };
    for factor in ["0", " 0.0 ", "-1", "-0.5", "-inf"] {
        let content = format!("[KDE]\nAnimationDurationFactor={factor}\n");
        assert_eq!(motion(&content), MotionPreference::None, "{factor}");
    }
    for factor in ["0.5", "1", "inf", "NaN", "none", ""] {
        let content = format!("[KDE]\nAnimationDurationFactor={factor}\n");
        assert_eq!(motion(&content), MotionPreference::Full, "{factor}");
    }
    assert_eq!(motion(""), MotionPreference::Full);
}

/// Probe Q7 (K511): a factor below 0 Breeze takes as 0, no fade: the reader reads it as 0 and
/// reports it; a factor written empty or not a number is reported as before and states nothing,
/// as Breeze takes it as no key.
#[test]
fn a_negative_animation_factor_is_read_as_zero() {
    for factor in ["-1", "-0.5"] {
        let overrides = overrides_from_kdeglobals(
            &parsed(&format!("[KDE]\nAnimationDurationFactor={factor}\n")),
            None,
            None,
        );
        assert_eq!(overrides.animation_scale, Some(0.0), "{factor}");
        assert_eq!(
            overrides
                .diagnostics
                .iter()
                .map(|entry| entry.message.clone())
                .collect::<Vec<_>>(),
            [format!(
                "[KDE] AnimationDurationFactor \"{factor}\" is below 0, which Breeze takes as 0 \
                 (measured); it is read as 0"
            )]
        );
    }
    for factor in ["", "abc"] {
        let overrides = overrides_from_kdeglobals(
            &parsed(&format!("[KDE]\nAnimationDurationFactor={factor}\n")),
            None,
            None,
        );
        assert_eq!(overrides.animation_scale, None, "{factor}");
        assert_eq!(overrides.diagnostics.len(), 1, "{factor}");
    }
}

/// Probe Q3 (K481 to K483): KWin Wayland and X11 place a submenu differently, so the reader
/// carries which of the two the session is; any other session type, or none, states nothing and
/// is reported.
#[test]
fn the_session_type_tells_where_a_submenu_opens() {
    for (session, displays, x11) in [
        (Some("x11"), [false, false], Some(true)),
        (Some("wayland"), [false, false], Some(false)),
        (Some("x11"), [true, false], Some(true)),
        (Some("wayland"), [false, true], Some(false)),
        // A `startx` session: logind's `tty`, the X display decides.
        (Some("tty"), [false, true], Some(true)),
        (None, [false, true], Some(true)),
        (Some("tty"), [true, false], Some(false)),
        (None, [true, true], Some(false)),
        // Empty as not set; logind's `unspecified` as `tty`.
        (Some(""), [false, true], Some(true)),
        (Some("unspecified"), [true, false], Some(false)),
        (Some("unspecified"), [false, true], Some(true)),
    ] {
        let mut overrides = SystemOverrides::default();
        let [wayland, x] = displays;
        lay_session(&mut overrides, session, wayland, x);
        assert_eq!(overrides.kde_x11_session, x11, "{session:?} {displays:?}");
        assert!(overrides.diagnostics.is_empty(), "{session:?} {displays:?}");
    }
    for (session, displays, message) in [
        (
            None,
            [false, false],
            "$XDG_SESSION_TYPE is not set, nor $WAYLAND_DISPLAY or $DISPLAY: a submenu opens \
             where KWin Wayland places it (measured)",
        ),
        (
            Some(""),
            [false, false],
            "$XDG_SESSION_TYPE is not set, nor $WAYLAND_DISPLAY or $DISPLAY: a submenu opens \
             where KWin Wayland places it (measured)",
        ),
        (
            Some("tty"),
            [false, false],
            "$XDG_SESSION_TYPE \"tty\" is neither x11 nor wayland, and neither $WAYLAND_DISPLAY \
             nor $DISPLAY is set: a submenu opens where KWin Wayland places it (measured)",
        ),
        (
            Some("X11"),
            [false, true],
            "$XDG_SESSION_TYPE \"X11\" is neither x11 nor wayland: a submenu opens where KWin \
             Wayland places it (measured)",
        ),
    ] {
        let mut overrides = SystemOverrides::default();
        let [wayland, x] = displays;
        lay_session(&mut overrides, session, wayland, x);
        assert_eq!(overrides.kde_x11_session, None, "{session:?}");
        assert_eq!(
            overrides.diagnostics,
            [DiagnosticEntry::new(SESSION_SOURCE, message.to_owned())],
            "{session:?}"
        );
    }
}

/// Probes Q10, Q12 and Q13 (K543, K545, K561): `QT_DBL_CLICK_DIST` sets Qt's double-click
/// distance under Plasma, read as Qt reads it, a C integer literal (hexadecimal after `0x`, octal
/// after a leading 0) with an optional sign and spaces about it, in logical pixels; not set states
/// nothing (the preset's 5); a value Qt does not take (not a number in its base, or outside an
/// `i32`) states nothing and is reported, as is one not Unicode. Probe Q29 (K725): a negative
/// distance acts on input as 0, only a press at the same point a double click, so it is stated 0.
#[test]
fn qt_s_double_click_distance_variable_is_read() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    for (value, want) in [
        (None, None),
        (Some("12"), Some(12.0)),
        (Some("2"), Some(2.0)),
        (Some("0"), Some(0.0)),
        (Some("1"), Some(1.0)),
        (Some("1000"), Some(1000.0)),
        (Some("+5"), Some(5.0)),
        (Some(" 5"), Some(5.0)),
        (Some(" 7"), Some(7.0)),
        (Some("7 "), Some(7.0)),
        (Some("+7"), Some(7.0)),
        (Some("-3"), Some(0.0)),
        (Some("-1"), Some(0.0)),
        (Some("2147483647"), Some(2_147_483_647.0)),
        (Some("-2147483648"), Some(0.0)),
        (Some("07"), Some(7.0)),
        (Some("0000000000005"), Some(5.0)),
        (Some("0000000000007"), Some(7.0)),
        (Some("-0"), Some(0.0)),
        (Some("010"), Some(8.0)),
        (Some("0010"), Some(8.0)),
        (Some("-010"), Some(0.0)),
        (Some("0x7"), Some(7.0)),
        (Some("0x10"), Some(16.0)),
        (Some("0X1f"), Some(31.0)),
    ] {
        assert_eq!(
            qt_double_click_distance(value.map(OsStr::new)),
            Ok(want),
            "{value:?}"
        );
    }
    let reported = |value: &OsStr, why: &str| {
        Err(DiagnosticEntry::new(
            ENVIRONMENT_SOURCE,
            format!("$QT_DBL_CLICK_DIST {value:?} {why}; the double-click distance is not read"),
        ))
    };
    let not_a_number = [
        "5.5", "abc", "7.5", "7abc", "", " ", "+", "-", "+-5", "5 5", "08", "0x", "0xg", "0x-5",
    ];
    for value in not_a_number {
        assert_eq!(
            qt_double_click_distance(Some(OsStr::new(value))),
            reported(
                OsStr::new(value),
                "is not a whole number in its base, which Qt does not take: the double-click \
                 distance stays Qt's 5 (K545, K561)"
            ),
            "{value:?}"
        );
    }
    let outside = [
        "2147483648",
        "-2147483649",
        "0x80000000",
        "99999999999999999999999999999999999999999",
    ];
    for value in outside {
        assert_eq!(
            qt_double_click_distance(Some(OsStr::new(value))),
            reported(
                OsStr::new(value),
                "is outside -2147483648 to 2147483647, which Qt does not take: the double-click \
                 distance stays Qt's 5 (K561)"
            ),
            "{value:?}"
        );
    }
    let bytes = OsStr::from_bytes(&[0xff]);
    assert_eq!(
        qt_double_click_distance(Some(bytes)),
        reported(
            bytes,
            "is not Unicode, a value whose effect was not measured"
        )
    );
    let resolved = |distance: Option<f32>| {
        let overrides = SystemOverrides {
            double_click_distance_px: distance,
            ..SystemOverrides::default()
        };
        crate::preset::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(overrides)
            .resolve(&ThemeContext::light())
            .timings
            .double_click_distance_px
    };
    assert_eq!(resolved(Some(12.0)), Some(12.0));
    assert_eq!(resolved(None), Some(5.0));
}

/// `read()`'s environment: the session type and its displays, and `QT_DBL_CLICK_DIST`, each by
/// its name; an empty display is not set, a session type that is not Unicode is not set, a
/// distance it cannot read is reported.
#[test]
fn the_environment_is_laid_by_its_names() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let laid = |vars: &[(&str, OsString)]| {
        let mut overrides = SystemOverrides::default();
        lay_environment(&mut overrides, |name| {
            vars.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.clone())
        });
        overrides
    };
    let all = laid(&[
        ("XDG_SESSION_TYPE", "wayland".into()),
        ("DISPLAY", ":0".into()),
        (QT_DBL_CLICK_DIST, "12".into()),
    ]);
    assert_eq!(all.kde_x11_session, Some(false));
    assert_eq!(all.double_click_distance_px, Some(12.0));
    assert!(all.diagnostics.is_empty());
    let displays = laid(&[
        ("XDG_SESSION_TYPE", OsString::from_vec(vec![0xff])),
        ("WAYLAND_DISPLAY", "".into()),
        ("DISPLAY", ":0".into()),
    ]);
    assert_eq!(displays.kde_x11_session, Some(true));
    assert_eq!(displays.double_click_distance_px, None);
    assert!(displays.diagnostics.is_empty());
    let unread = laid(&[
        ("WAYLAND_DISPLAY", "wayland-0".into()),
        (QT_DBL_CLICK_DIST, "far".into()),
    ]);
    assert_eq!(unread.kde_x11_session, Some(false));
    assert_eq!(unread.double_click_distance_px, None);
    let reported: Vec<Result<Option<f32>, DiagnosticEntry>> =
        unread.diagnostics.into_iter().map(Err).collect();
    assert_eq!(
        reported,
        [qt_double_click_distance(Some(std::ffi::OsStr::new("far")))]
    );
}

#[test]
fn the_portal_accent_is_the_scheme_independent_accent() {
    let got = overrides_from_kdeglobals(
        &parsed(BREEZE_LIGHT),
        None,
        Some(Color::from_srgb8(246, 116, 0, 255)),
    );
    assert_eq!(got.accent, rgb(246, 116, 0));
    let os = got.colors_for(Scheme::Light, Contrast::Normal);
    assert_eq!(os.map(|c| c.accent), Some(None));
    assert_eq!(os.and_then(|c| c.kde_decoration_focus), rgb(61, 174, 233));
}

#[test]
fn scalars_as_the_0_7_2_reader_parses_them() {
    let read = |content: &str| overrides_from_kdeglobals(&parsed(content), None, None);
    let os = |o: &SystemOverrides| o.color_schemes.first().map(|(_, c)| c.clone());

    // frameContrast: a number clamped to 0..=1; contrast: an integer.
    let o = read("[KDE]\nframeContrast=0.5\ncontrast=4\n");
    assert_eq!(os(&o).and_then(|c| c.kde_frame_contrast), Some(0.5));
    assert_eq!(os(&o).and_then(|c| c.kde_contrast), Some(4));
    let o = read("[KDE]\nframeContrast=2\ncontrast=4.5\n");
    assert_eq!(os(&o).and_then(|c| c.kde_frame_contrast), Some(1.0));
    assert_eq!(os(&o).and_then(|c| c.kde_contrast), None);
    let o = read("[KDE]\nframeContrast=high\n");
    assert_eq!(os(&o), None);

    // ChangeSelectionColor, else Enable, else true.
    let change = |content: &str| {
        os(&read(content))
            .and_then(|c| c.kde_effects)
            .map(|e| e.change_selection_color)
    };
    assert_eq!(
        change("[ColorEffects:Inactive]\nChangeSelectionColor=false\nEnable=true\n"),
        Some(false)
    );
    assert_eq!(
        change("[ColorEffects:Inactive]\nEnable=FALSE\n"),
        Some(false)
    );
    assert_eq!(
        change("[ColorEffects:Inactive]\nChangeSelectionColor=true\n"),
        Some(true)
    );
    assert_eq!(
        change("[ColorEffects:Inactive]\nEnable=maybe\n"),
        Some(true)
    );

    // CursorBlinkRate: bounded to 200..=2000 and halved; 0 or less: off 0 alone.
    let blink = |content: &str| {
        let o = read(content);
        (o.caret_blink_on_ms, o.caret_blink_off_ms)
    };
    assert_eq!(
        blink("[KDE]\nCursorBlinkRate=1000\n"),
        (Some(500), Some(500))
    );
    assert_eq!(
        blink("[KDE]\nCursorBlinkRate=5000\n"),
        (Some(1000), Some(1000))
    );
    assert_eq!(
        blink("[KDE]\nCursorBlinkRate=100\n"),
        (Some(100), Some(100))
    );
    assert_eq!(blink("[KDE]\nCursorBlinkRate=0\n"), (None, Some(0)));
    assert_eq!(blink("[KDE]\nCursorBlinkRate=fast\n"), (None, None));

    // DoubleClickInterval (kde-more.md K361, K83; P20): read as written from 0 to 2147483647, as
    // Qt reads it; no key states nothing; any other value states nothing and is reported: no
    // whole number (Qt takes it as no key), negative (Qt holds it), past 2147483647 (Qt wraps it).
    for (content, want) in [
        ("[KDE]\nDoubleClickInterval=250\n", Some(250)),
        ("[KDE]\nDoubleClickInterval=900\n", Some(900)),
        ("[KDE]\nDoubleClickInterval= 400 \n", Some(400)),
        ("[KDE]\nDoubleClickInterval=+250\n", Some(250)),
        ("[KDE]\nDoubleClickInterval=0\n", Some(0)),
        ("[KDE]\nDoubleClickInterval=1\n", Some(1)),
        ("[KDE]\nDoubleClickInterval=100000\n", Some(100_000)),
        (
            "[KDE]\nDoubleClickInterval=2147483647\n",
            Some(2_147_483_647),
        ),
        ("[KDE]\nCursorBlinkRate=1000\n", None),
    ] {
        let o = read(content);
        assert_eq!(o.double_click_ms, want, "{content:?}");
        assert!(o.diagnostics.is_empty(), "{content:?}");
    }
    let (no_number, negative, past) = (
        "is not a whole number of milliseconds",
        "is negative, which Qt holds as an interval whose effect was not measured",
        "is past 2147483647, which Qt wraps into its 32-bit integer",
    );
    for (value, why) in [
        ("slow", no_number),
        ("250ms", no_number),
        ("2.5e2", no_number),
        ("0x10", no_number),
        ("250.5", no_number),
        ("", no_number),
        ("-1", negative),
        ("-250", negative),
        ("2147483648", past),
        ("4294967546", past),
    ] {
        let o = read(&format!("[KDE]\nDoubleClickInterval={value}\n"));
        assert_eq!(o.double_click_ms, None, "{value:?}");
        assert_eq!(
            o.diagnostics,
            [DiagnosticEntry::new(
                "kdeglobals",
                format!(
                    "[KDE] DoubleClickInterval {value:?} {why}; the double-click interval is not read"
                )
            )],
            "{value:?}"
        );
    }
    let interval = |content: &str| {
        crate::preset::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(read(content))
            .resolve(&ThemeContext::light())
            .timings
            .double_click_ms
    };
    assert_eq!(interval("[KDE]\nDoubleClickInterval=250\n"), Some(250));
    assert_eq!(interval(BREEZE_LIGHT), Some(400));
    assert_eq!(interval("[KDE]\nDoubleClickInterval=slow\n"), Some(400));

    // StartDragDist (probe Q8, K521): read as written from 0 to 2147483647; no key states
    // nothing, the preset's 10; any other value states nothing and is reported.
    for (content, want) in [
        ("[KDE]\nStartDragDist=2\n", Some(2.0)),
        ("[KDE]\nStartDragDist=5\n", Some(5.0)),
        ("[KDE]\nStartDragDist= 12 \n", Some(12.0)),
        ("[KDE]\nStartDragDist=0\n", Some(0.0)),
        ("[KDE]\nStartDragDistance=2\n", None),
        ("[KDE]\nDoubleClickInterval=250\n", None),
    ] {
        let o = read(content);
        assert_eq!(o.drag_threshold_px, want, "{content:?}");
        assert!(o.diagnostics.is_empty(), "{content:?}");
    }
    for (value, why) in [
        ("far", "is not a whole number of pixels"),
        ("2.5", "is not a whole number of pixels"),
        (
            "-1",
            "is negative, a distance whose effect was not measured",
        ),
        (
            "2147483648",
            "is past 2147483647, a distance whose effect was not measured",
        ),
    ] {
        let o = read(&format!("[KDE]\nStartDragDist={value}\n"));
        assert_eq!(o.drag_threshold_px, None, "{value:?}");
        assert_eq!(
            o.diagnostics,
            [DiagnosticEntry::new(
                "kdeglobals",
                format!("[KDE] StartDragDist {value:?} {why}; the drag distance is not read")
            )],
            "{value:?}"
        );
    }
    let distance = |content: &str| {
        crate::preset::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(read(content))
            .resolve(&ThemeContext::light())
            .timings
            .drag_threshold_px
    };
    assert_eq!(distance("[KDE]\nStartDragDist=5\n"), Some(5.0));
    assert_eq!(distance(BREEZE_LIGHT), Some(10.0));
    assert_eq!(distance("[KDE]\nStartDragDist=far\n"), Some(10.0));

    // AnimationDurationFactor: the value, a non-finite one refused.
    assert_eq!(
        read("[KDE]\nAnimationDurationFactor=0\n").animation_scale,
        Some(0.0)
    );
    assert_eq!(
        read("[KDE]\nAnimationDurationFactor=0.5\n").animation_scale,
        Some(0.5)
    );
    assert_eq!(
        read("[KDE]\nAnimationDurationFactor=inf\n").animation_scale,
        None
    );

    // [WM] activeFont, a Qt5 string: weight 75 is CSS 700.
    assert_eq!(
        read("[WM]\nactiveFont=Noto Sans,10,-1,5,75,0,0,0,0,0\n").title_bar_font,
        os_font("Noto Sans", FontSize::Pt(10.0), 700)
    );
    // An empty icon theme names none, and is read as written empty (K726); a name, or none
    // written, is not.
    assert_eq!(read("[Icons]\nTheme=\n").icon_theme, None);
    assert!(read("[Icons]\nTheme=\n").kde_icon_theme_empty);
    assert!(!read("[Icons]\nTheme=breeze\n").kde_icon_theme_empty);
    assert!(!read("[Icons]\n").kde_icon_theme_empty);
    assert!(!read("").kde_icon_theme_empty);
}

/// A value the reader does not read as written is reported, one entry each in `kdeglobals`'s
/// diagnostics, and dropped as before, of each kind of key: an integer (`CursorBlinkRate`), a
/// number (`AnimationDurationFactor`, an effect's amount), a colour, a KConfig boolean (read as
/// KConfig reads it, true), a font and a word of `XftHintStyle`; a value of its kind, an empty
/// hint style (the vendor default) and a key the reader reads only elsewhere are not reported.
#[test]
fn a_value_that_does_not_read_is_reported() {
    let read = |content: &str| overrides_from_kdeglobals(&parsed(content), None, None);
    let reported = |content: &str| {
        read(content)
            .diagnostics
            .into_iter()
            .map(|entry| {
                assert_eq!(entry.source, "kdeglobals", "{content:?}");
                entry.message
            })
            .collect::<Vec<_>>()
    };
    let o = read("[KDE]\nCursorBlinkRate=fast\n");
    assert_eq!((o.caret_blink_on_ms, o.caret_blink_off_ms), (None, None));
    assert_eq!(
        reported("[KDE]\nCursorBlinkRate=fast\n"),
        [
            "[KDE] CursorBlinkRate \"fast\" is not a whole number from -2147483648 to \
             2147483647; it is not read"
        ]
    );
    assert_eq!(
        reported("[KDE]\nCursorBlinkRate=2147483648\n"),
        [
            "[KDE] CursorBlinkRate \"2147483648\" is not a whole number from -2147483648 to \
             2147483647; it is not read"
        ]
    );
    let o = read("[Colors:View]\nBackgroundNormal=white\nForegroundNormal=35,38,41\n");
    assert_eq!(
        o.color_schemes.first().map(|(_, c)| surfaces(c).view),
        Some(Some(SurfaceColors::new(
            None,
            rgb(35, 38, 41),
            None,
            None,
            None
        )))
    );
    assert_eq!(
        reported("[Colors:View]\nBackgroundNormal=white\nForegroundNormal=35,38,41\n"),
        [
            "[Colors:View] BackgroundNormal \"white\" is not a colour the reader reads (red, \
             green and blue, each 0 to 255, comma-separated); it is not read"
        ]
    );
    let antialiased = |content: &str| read(content).text_rendering.and_then(|r| r.antialiasing);
    assert_eq!(
        antialiased("[General]\nXftAntialias=maybe\nXftSubPixel=rgb\n"),
        Some(Antialiasing::Subpixel)
    );
    assert_eq!(
        reported("[General]\nXftAntialias=maybe\nXftSubPixel=rgb\n"),
        [
            "[General] XftAntialias \"maybe\" is none of false, no, off, 0 nor their \
             counterparts true, yes, on, 1; it is read as true, as KConfig reads every value but \
             the four false words"
        ]
    );
    // Three fields: `QFont::fromString` refuses three to nine.
    assert_eq!(read("[General]\nfont=Noto Sans,10,-1\n").ui_font, None);
    assert_eq!(
        reported("[General]\nfont=Noto Sans,10,-1\n"),
        [
            "[General] font \"Noto Sans,10,-1\" is not a QFont string that states a font; it is \
             not read"
        ]
    );
    assert_eq!(
        reported(
            "[KDE]\nAnimationDurationFactor=inf\n[ColorEffects:Disabled]\nIntensityAmount=a \
             lot\n[General]\nXftHintStyle=hintsome\n"
        ),
        [
            "[KDE] AnimationDurationFactor \"inf\" is not a finite number; it is not read",
            "[General] XftHintStyle \"hintsome\" is not one of hintnone, hintslight, \
             hintmedium, hintfull; it is not read",
            "[ColorEffects:Disabled] IntensityAmount \"a lot\" is not a finite number; it is \
             not read",
        ]
    );
    for content in [
        "[KDE]\nCursorBlinkRate= 1000 \nAnimationDurationFactor=0.5\n",
        "[General]\nXftAntialias=TRUE\nXftHintStyle=\nfont=Noto Sans,10,-1,5,400,0,0,0,0,0\n",
        "[Colors:Window]\nBackgroundNormal=239, 240, 241\n",
        "[WM]\nactiveBackground=no colour\n[Colors:Header]\nBackgroundNormal=222,224,226\n",
        "[General]\nAccentColor=blue\n",
    ] {
        assert_eq!(reported(content), Vec::<String>::new(), "{content:?}");
    }
    assert_eq!(
        reported("[WM]\nactiveBackground=no colour\n"),
        [
            "[WM] activeBackground \"no colour\" is not a colour the reader reads (red, green \
             and blue, each 0 to 255, comma-separated); it is not read"
        ]
    );
}

/// Each colour key of the inventory ([`COLOUR_KEYS`]), alone in a file at a value that is no
/// colour, is reported once, naming it; so are a whole number of an `i64` (an effect), a finite
/// `f64` (`frameContrast`) and a word of `XftSubPixel` that are not of their kind (the review of
/// round 24, minor 5).
#[test]
fn each_key_s_value_that_does_not_read_is_reported_once() {
    let reported = |content: &str| {
        overrides_from_kdeglobals(&parsed(content), None, None)
            .diagnostics
            .into_iter()
            .map(|entry| entry.message)
            .collect::<Vec<_>>()
    };
    let not_a_colour = "is not a colour the reader reads (red, green and blue, each 0 to 255, \
                        comma-separated); it is not read";
    for (section, key, _) in COLOUR_KEYS {
        assert_eq!(
            reported(&format!("[{section}]\n{key}=no colour\n")),
            [format!("[{section}] {key} \"no colour\" {not_a_colour}")],
            "{section} {key}"
        );
    }
    assert_eq!(
        reported("[ColorEffects:Inactive]\nIntensityEffect=1.5\n"),
        ["[ColorEffects:Inactive] IntensityEffect \"1.5\" is not a whole number; it is not read"]
    );
    assert_eq!(
        reported("[KDE]\nframeContrast=NaN\n"),
        ["[KDE] frameContrast \"NaN\" is not a finite number; it is not read"]
    );
    assert_eq!(
        reported("[General]\nXftSubPixel=rbg\n"),
        ["[General] XftSubPixel \"rbg\" is not one of none, rgb, bgr, vrgb, vbgr; it is not read"]
    );
}

/// Every colour setting of the inventory (`[Colors:*]` and `[WM]`) and its
/// slot in the active entry's `OsColors`.
type Slot = fn(&OsColors) -> Option<Color>;

fn surfaces(c: &OsColors) -> OsSurfaceOverrides {
    c.surfaces.clone().unwrap_or_default()
}

const COLOUR_KEYS: &[(&str, &str, Slot)] = &[
    ("Colors:Window", "BackgroundNormal", |c| {
        surfaces(c).window.and_then(|s| s.background)
    }),
    ("Colors:Window", "ForegroundNormal", |c| {
        surfaces(c).window.and_then(|s| s.foreground)
    }),
    ("Colors:Window", "ForegroundInactive", |c| {
        surfaces(c).window.and_then(|s| s.foreground_muted)
    }),
    ("Colors:Window", "BackgroundAlternate", |c| {
        c.kde_window_alternate_background
    }),
    ("Colors:Window", "DecorationFocus", |c| {
        c.kde_window_decoration_focus
    }),
    ("Colors:Window", "DecorationHover", |c| {
        c.kde_window_decoration_hover
    }),
    ("Colors:Button", "DecorationHover", |c| {
        c.kde_button_decoration_hover
    }),
    ("Colors:View", "BackgroundNormal", |c| {
        surfaces(c).view.and_then(|s| s.background)
    }),
    ("Colors:View", "ForegroundNormal", |c| {
        surfaces(c).view.and_then(|s| s.foreground)
    }),
    ("Colors:View", "ForegroundInactive", |c| {
        surfaces(c).view.and_then(|s| s.foreground_muted)
    }),
    ("Colors:View", "DecorationFocus", |c| c.kde_decoration_focus),
    ("Colors:View", "DecorationHover", |c| c.kde_decoration_hover),
    ("Colors:View", "ForegroundLink", |c| c.link),
    ("Colors:View", "ForegroundVisited", |c| c.link_visited),
    ("Colors:Window", "ForegroundNegative", |c| {
        c.status.and_then(|[s, ..]| s)
    }),
    ("Colors:Window", "ForegroundNeutral", |c| {
        c.status.and_then(|[_, s, ..]| s)
    }),
    ("Colors:Window", "ForegroundPositive", |c| {
        c.status.and_then(|[_, _, s, _]| s)
    }),
    ("Colors:Window", "ForegroundActive", |c| {
        c.status.and_then(|[.., s]| s)
    }),
    ("Colors:View", "BackgroundAlternate", |c| {
        c.alternate_row_background
    }),
    ("Colors:Button", "BackgroundNormal", |c| {
        surfaces(c).button.and_then(|s| s.background)
    }),
    ("Colors:Button", "ForegroundNormal", |c| {
        surfaces(c).button.and_then(|s| s.foreground)
    }),
    ("Colors:Selection", "BackgroundNormal", |c| {
        c.selection.and_then(|s| s.background)
    }),
    ("Colors:Selection", "ForegroundNormal", |c| {
        c.selection.and_then(|s| s.foreground)
    }),
    ("Colors:Tooltip", "BackgroundNormal", |c| {
        surfaces(c).tooltip.and_then(|s| s.background)
    }),
    ("Colors:Tooltip", "ForegroundNormal", |c| {
        surfaces(c).tooltip.and_then(|s| s.foreground)
    }),
    ("Colors:Header", "BackgroundNormal", |c| {
        surfaces(c).header.and_then(|s| s.background)
    }),
    ("Colors:Header", "ForegroundNormal", |c| {
        surfaces(c).header.and_then(|s| s.foreground)
    }),
    ("WM", "activeBackground", |c| {
        surfaces(c).title_bar.and_then(|s| s.background)
    }),
    ("WM", "activeForeground", |c| {
        surfaces(c).title_bar.and_then(|s| s.foreground)
    }),
    ("WM", "inactiveBackground", |c| {
        surfaces(c).title_bar_inactive.and_then(|s| s.background)
    }),
    ("WM", "inactiveForeground", |c| {
        surfaces(c).title_bar_inactive.and_then(|s| s.foreground)
    }),
    ("WM", "frame", |c| c.kde_wm_frame),
    ("WM", "inactiveFrame", |c| c.kde_wm_inactive_frame),
    ("Colors:Header][Inactive", "ForegroundNegative", |c| {
        c.kde_title_bar_inactive_negative
    }),
];

/// A kdeglobals colour value, `R,G,B` of three bytes, as the test reads it.
fn stated_colour(value: &str) -> Option<Color> {
    let parts: Vec<&str> = value.split(',').collect();
    let [r, g, b] = parts.as_slice() else {
        return None;
    };
    Some(Color::from_srgb8(
        r.trim().parse().ok()?,
        g.trim().parse().ok()?,
        b.trim().parse().ok()?,
        u8::MAX,
    ))
}

#[test]
fn every_fixture_carries_every_colour_it_states() -> TestResult {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/kde");
    let mut files = 0_usize;
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        let ini = parsed(&std::fs::read_to_string(&path)?);
        let got = overrides_from_kdeglobals(&ini, None, None);
        let scheme = got.scheme.ok_or("every file states a scheme")?;
        let active = got.colors_for(scheme, Contrast::Normal).cloned();
        assert!(got.color_schemes.len() <= 1, "{path:?}");
        // kde.md R1: `[WM]` is read only where the file has no Header group but a `[WM]` one
        // (`the_title_bars_are_the_header_set_s_where_there_is_one`,
        // `without_a_header_group_or_wm_the_title_bars_are_the_window_set_s`).
        let wm_read = title_bar_source(&ini) == TitleBarSource::Wm;
        for (section, key, slot) in COLOUR_KEYS {
            if *section == "WM" && !wm_read {
                continue;
            }
            let want = ini.get(section, key).as_deref().and_then(stated_colour);
            // K1152: a file without the inactive Header's negative text states another's
            // (`the_close_button_s_negative_text_is_the_inactive_header_s`).
            if *section == HEADER_INACTIVE && want.is_none() {
                continue;
            }
            // K1231, K1234, K1235 (probe Q73): a Window key missing or not a colour is the
            // client's default or none (`missing_window_keys_are_the_client_s_defaults`,
            // `a_malformed_window_key_is_read_as_kde_reads_it`).
            if *section == WINDOW && want.is_none() {
                continue;
            }
            let have = active.as_ref().and_then(slot);
            assert_eq!(have, want, "{path:?}: [{section}] {key}");
        }
        files = files.saturating_add(1);
    }
    // BreezeDark.colors, BreezeLight.colors, breeze-dark, breeze-index.theme,
    // breeze-light, custom-accent, font-rendering, high-dpi, malformed-values,
    // minimal, missing-groups.
    assert_eq!(files, 11, "the fixtures of tests/fixtures/kde/");
    Ok(())
}

/// The status colours are the Window set's, on which Kirigami's message and badge stand, where the
/// View set states others; a Window group without them the client's defaults (kde-more.md K1231,
/// probe Q73); a scheme that states only the View set's the client's defaults too (K1240, probe
/// Q74: no Window group, the client's Window set Breeze Light's).
#[test]
fn the_status_colours_are_the_window_set_s() {
    let view = "[Colors:View]\nBackgroundNormal=255,255,255\nForegroundNegative=1,2,3\n\
        ForegroundNeutral=4,5,6\nForegroundPositive=7,8,9\nForegroundActive=10,11,12\n";
    let window = "[Colors:Window]\nBackgroundNormal=239,240,241\n";
    let own = "ForegroundNegative=200,10,20\nForegroundNeutral=210,120,30\n\
        ForegroundPositive=40,150,60\nForegroundActive=50,70,220\n";
    let status = |text: &str| os_colors(&parsed(text)).status;
    assert_eq!(
        status(&format!("{view}{window}{own}")),
        Some(
            [(200, 10, 20), (210, 120, 30), (40, 150, 60), (50, 70, 220)]
                .map(|(r, g, b)| Some(Color::from_srgb8(r, g, b, u8::MAX)))
        )
    );
    let defaults = Some(
        [(218, 68, 83), (246, 116, 0), (39, 174, 96), (61, 174, 233)]
            .map(|(r, g, b)| Some(Color::from_srgb8(r, g, b, u8::MAX))),
    );
    assert_eq!(status(&format!("{view}{window}")), defaults);
    assert_eq!(status(view), defaults);

    // The preset draws in them: the View set's are nowhere in the theme.
    let theme = |text: &str| {
        crate::preset::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(expected(Scheme::Light, Some(os_colors(&parsed(text)))))
            .resolve(&ThemeContext::light())
    };
    let drawn = theme(&format!("{view}{window}{own}"));
    let view_ground = "[Colors:View]\nBackgroundNormal=255,255,255\n";
    assert!(drawn == theme(&format!("{view_ground}{window}{own}")));
    for (kind, role, color) in [
        (StatusKind::Error, drawn.colors.error, rgb(200, 10, 20)),
        (StatusKind::Warning, drawn.colors.warning, rgb(210, 120, 30)),
        (StatusKind::Success, drawn.colors.success, rgb(40, 150, 60)),
        (StatusKind::Information, drawn.colors.info, rgb(50, 70, 220)),
    ] {
        assert_eq!(Some(role.fill), color, "{kind:?}");
        for part in [drawn.message.container(kind), drawn.badge.container(kind)] {
            let line = match part.stroke {
                Stroke::Uniform { color, .. } => Some(color),
                _ => None,
            };
            assert_eq!(line, color, "{kind:?}");
        }
    }
}

/// The fonts of `QFont` strings as the clean-room parser reads them and
/// [`font_of`] keeps them; what Qt sets is the row of
/// `tests/vectors/reader.qfont_from_string.tsv` for each string.
#[test]
fn fonts_as_qt_reads_them() {
    let read = |s: &str| qfont_from_string(s).and_then(|fields| font_of(&fields));
    let font = |size, weight, style| {
        Some(OsFont {
            family: Some(Arc::from("Noto Sans")),
            size,
            weight,
            style,
            width: None,
            line_metrics: None,
            bold_line_metrics: None,
        })
    };
    // Qt refuses a string of 3 to 9 fields.
    assert_eq!(read("Noto Sans,10,-1,5,400,0,0,0,0"), None);
    // Two fields set the family and the point size alone.
    assert_eq!(
        read("Noto Sans,11"),
        font(Some(FontSize::Pt(11.0)), None, None)
    );
    // A size that is not above 0 is not set.
    assert_eq!(
        read("Noto Sans,0,-1,5,400,0,0,0,0,0,0,0,0,0,0,1"),
        font(None, Some(400), Some(FontStyle::Normal))
    );
    // A pixel size replaces the point size; Qt 5's weight 5 is OpenType's
    // 100; the style is `QFont::Style` in 2 bits, 50 & 3 = 2, oblique.
    assert_eq!(
        read("Noto Sans,1,5,-1,5,50,0,0,0,0,0"),
        font(Some(FontSize::Px(5.0)), Some(100), Some(FontStyle::Oblique))
    );
    // A weight that is not an integer is 0, which Qt bounds to 1: CSS 100.
    assert_eq!(
        read("Noto Sans,10,-1,5,abc,0,0,0,0,0,0,0,0,0,0,1"),
        font(Some(FontSize::Pt(10.0)), Some(100), Some(FontStyle::Normal))
    );
}

/// Faces of Noto Sans by their style names, as [`crate::fonts::face_by_style_name`] finds them:
/// Regular at 400, Light at 300, Medium, Bold, Italic, Thin at 100, ExtraLight at 200,
/// ExtraBold at 800, and, for a weight no probe read an artificial bold over, a "Book" at 650
/// (Noto Sans has no such face: the test's own).
fn noto_sans_faces() -> Vec<crate::fonts::NamedFace> {
    [
        ("Thin", 100, FontStyle::Normal),
        ("Regular", 400, FontStyle::Normal),
        ("Light", 300, FontStyle::Normal),
        ("Medium", 500, FontStyle::Normal),
        ("SemiBold", 600, FontStyle::Normal),
        ("Bold", 700, FontStyle::Normal),
        ("Italic", 400, FontStyle::Italic),
        ("ExtraLight", 200, FontStyle::Normal),
        ("Book", 650, FontStyle::Normal),
        ("ExtraBold", 800, FontStyle::Normal),
    ]
    .into_iter()
    .map(|(name, weight, style)| crate::fonts::NamedFace {
        families: vec!["Noto Sans".to_owned()],
        style_name: name.to_owned(),
        own_names: Vec::new(),
        weight,
        style,
        width: 5,
    })
    .collect()
}

/// The overrides of a kdeglobals whose `[General] font` is `font`, with the
/// faces of [`noto_sans_faces`] looked up by style name ([`name_faces`]).
fn with_named_faces(font: &str) -> SystemOverrides {
    let ini = parsed(&format!("[General]\nfont={font}\n"));
    let mut overrides = overrides_from_kdeglobals(&ini, None, None);
    let faces = noto_sans_faces();
    name_faces(&ini, &mut overrides, &|family: &str, name: &str| {
        crate::fonts::face_named(&faces, family, name).cloned()
    });
    overrides
}

/// The UI font of [`with_named_faces`].
fn ui_font_with_named_faces(font: &str) -> Option<OsFont> {
    with_named_faces(font).ui_font
}

/// The messages of the diagnostics of [`with_named_faces`] from `source`.
fn named_face_reports(font: &str, source: &str) -> Vec<String> {
    with_named_faces(font)
        .diagnostics
        .into_iter()
        .filter(|entry| entry.source == source)
        .map(|entry| entry.message)
        .collect()
}

/// The design ruling on the class (d) items, item 2 (K480): a string that asks weight 700 of
/// the face "Regular" or "Light" is drawn by Qt as that face emboldened; the font states the
/// face's weight, and the reader reports what Qt adds. A weight the face has is not reported.
#[test]
fn an_artificial_bold_is_reported() {
    for (name, weight) in [("Regular", 400), ("Light", 300)] {
        let font = format!("Noto Sans,10,-1,5,700,0,0,0,0,0,0,0,0,0,0,1,{name}");
        assert_eq!(
            ui_font_with_named_faces(&font).and_then(|font| font.weight),
            Some(weight)
        );
        assert_eq!(
            named_face_reports(&font, FONT_FACE_SOURCE),
            [format!(
                "[General] font: Qt draws Noto Sans \"{name}\", weight {weight}, emboldened \
                 artificially, as the string asks weight 700; the font states the face as it is \
                 (K480)"
            )]
        );
    }
    assert_eq!(
        named_face_reports(
            "Noto Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1,Regular",
            FONT_FACE_SOURCE
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        named_face_reports(
            "Noto Sans,10,-1,5,600,0,0,0,0,0,0,0,0,0,0,1,Light",
            FONT_FACE_SOURCE
        ),
        Vec::<String>::new()
    );
}

/// The ruling's item 2 (K480): a string whose italic field asks a slant of an upright named
/// face is drawn by Qt as that face slanted; the font states the face's upright style, and the
/// reader reports the slant.
#[test]
fn an_artificial_slant_is_reported() {
    let font = "Noto Sans,10,-1,5,400,1,0,0,0,0,0,0,0,0,0,1,Regular";
    assert_eq!(
        ui_font_with_named_faces(font).and_then(|font| font.style),
        Some(FontStyle::Normal)
    );
    assert_eq!(
        named_face_reports(font, FONT_FACE_SOURCE),
        [
            "[General] font: Qt draws Noto Sans \"Regular\", weight 400, slanted artificially, \
             as the string asks italic; the font states the face as it is (K480)"
        ]
    );
}

/// Probes Q7, Q9 and Q29 (K518 to K520, K533 to K535, K723): weight 700, 800 or 900 over a
/// face below 700, Thin, ExtraLight, Light, Regular, Medium and SemiBold measured, is one
/// artificial bold; 500 to 699 over Regular, 600 over Light and Medium draw the face plain, 800
/// and 900 over Bold the Bold face plain, 700, 800 and 900 over ExtraBold the ExtraBold face
/// plain, and the italic or oblique field over the Italic face adds no slant: nothing reported.
/// Oblique over an upright face is italic's slant. An artificial bold over a face of a weight no
/// probe read it over (650) is marked not measured.
#[test]
fn an_unmeasured_artificial_bold_or_slant_is_marked() {
    let unread = " (not measured: faces of weight 100 to 600 were read, none of 601 to 699)";
    for (asked, name, weight, mark) in [
        (700, "Medium", 500, ""),
        (700, "SemiBold", 600, ""),
        (800, "Regular", 400, ""),
        (900, "Regular", 400, ""),
        (700, "Thin", 100, ""),
        (900, "Thin", 100, ""),
        (700, "ExtraLight", 200, ""),
        (900, "Book", 650, unread),
    ] {
        assert_eq!(
            named_face_reports(
                &format!("Noto Sans,10,-1,5,{asked},0,0,0,0,0,0,0,0,0,0,1,{name}"),
                FONT_FACE_SOURCE
            ),
            [format!(
                "[General] font: Qt draws Noto Sans \"{name}\", weight {weight}, emboldened \
                 artificially, as the string asks weight {asked}{mark}; the font states the face \
                 as it is (K480)"
            )],
            "{asked} {name}"
        );
    }
    for (asked, italic, name) in [
        (500, 0, "Regular"),
        (650, 0, "Regular"),
        (699, 0, "Regular"),
        (600, 0, "Light"),
        (600, 0, "Medium"),
        (700, 0, "Bold"),
        (800, 0, "Bold"),
        (900, 0, "Bold"),
        (700, 0, "ExtraBold"),
        (800, 0, "ExtraBold"),
        (900, 0, "ExtraBold"),
        (400, 0, "Thin"),
        (400, 1, "Italic"),
        (400, 2, "Italic"),
    ] {
        assert_eq!(
            named_face_reports(
                &format!("Noto Sans,10,-1,5,{asked},{italic},0,0,0,0,0,0,0,0,0,1,{name}"),
                FONT_FACE_SOURCE
            ),
            Vec::<String>::new(),
            "{asked} {italic} {name}"
        );
    }
    assert_eq!(
        named_face_reports(
            "Noto Sans,10,-1,5,400,2,0,0,0,0,0,0,0,0,0,1,Regular",
            FONT_FACE_SOURCE
        ),
        [
            "[General] font: Qt draws Noto Sans \"Regular\", weight 400, slanted artificially, \
             as the string asks oblique; the font states the face as it is (K480)"
        ]
    );
}

/// S §3.3 (backlog 1090, kde-more.md K100): a string's style name names the face Qt draws,
/// whatever weight the string holds: "Light" is Noto Sans' 300 where the string says 400.
#[test]
fn a_style_name_names_the_face_s_weight() {
    assert_eq!(
        ui_font_with_named_faces("Noto Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1,Light"),
        Some(OsFont {
            family: Some(Arc::from("Noto Sans")),
            size: Some(FontSize::Pt(10.0)),
            weight: Some(300),
            style: Some(FontStyle::Normal),
            width: Some(crate::style::FontWidth::new(5)),
            line_metrics: None,
            bold_line_metrics: None,
        })
    );
}

/// A style name no face of the family has leaves the string's own fields (K100).
#[test]
fn a_style_name_no_face_has_keeps_the_fields() {
    assert_eq!(
        ui_font_with_named_faces("Noto Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1,Black"),
        os_font("Noto Sans", FontSize::Pt(10.0), 400)
    );
}

/// The style name is compared with its case, as Qt compares it (K100).
#[test]
fn the_style_name_is_matched_with_its_case() {
    assert_eq!(
        ui_font_with_named_faces("Noto Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1,light"),
        os_font("Noto Sans", FontSize::Pt(10.0), 400)
    );
}

/// A `head` table of `units_per_em`: 54 bytes, `unitsPerEm` at 18.
fn head_table(units_per_em: u16) -> Vec<u8> {
    let mut table = vec![0; 54];
    table.splice(18..20, units_per_em.to_be_bytes());
    table
}

/// An `hhea` table: 36 bytes, `ascender`, `descender` and `lineGap` at 4, 6
/// and 8.
fn hhea_table(ascender: i16, descender: i16, line_gap: i16) -> Vec<u8> {
    let mut table = vec![0; 36];
    table.splice(
        4..10,
        [ascender, descender, line_gap]
            .into_iter()
            .flat_map(i16::to_be_bytes),
    );
    table
}

/// An OS/2 table of version 0's 78 bytes: `fsSelection` at 62,
/// `sTypoAscender`, `sTypoDescender` and `sTypoLineGap` at 68, 70 and 72,
/// `usWinAscent` and `usWinDescent` at 74 and 76.
fn os2_table(fs_selection: u16, typo: [i16; 3], win: [u16; 2]) -> Vec<u8> {
    let mut table = vec![0; 78];
    table.splice(62..64, fs_selection.to_be_bytes());
    table.splice(68..74, typo.into_iter().flat_map(i16::to_be_bytes));
    table.splice(74..78, win.into_iter().flat_map(u16::to_be_bytes));
    table
}

/// kde-more.md K175 (`kde-measure/design-run-4/tables_x1.txt`, the faces' raw
/// tables): Qt takes `hhea`, then OS/2's typo values where `USE_TYPO_METRICS`
/// is set and its win values where it is not. Noto Sans (typo), Hack (win
/// equal to `hhea`), Roboto (win 1946, 512 over `hhea` 1900, 500), Noto Sans
/// Mono (typo 1069, 293 over win 1229, 389), Cantarell (win 983, 217; typo
/// 739, 217, 244 not taken) and Liberation Sans (`hhea`'s line gap 67 dropped).
#[test]
fn a_face_s_line_metrics_are_the_tables_qt_takes() {
    let metrics = |upem, hhea: [i16; 3], fs_selection, typo, win| {
        let os2 = os2_table(fs_selection, typo, win);
        qt_line_metrics(
            Some(&head_table(upem)),
            Some(&hhea_table(hhea[0], hhea[1], hhea[2])),
            Some(&os2),
            &EmbeddedBitmaps::Absent,
        )
    };
    let faces = [
        (
            "Noto Sans",
            metrics(1000, [1069, -293, 0], 0xc0, [1069, -293, 0], [1124, 395]),
            (1000, 1069, 293),
        ),
        (
            "Hack",
            metrics(2048, [1901, -483, 0], 0x40, [1556, -492, 410], [1901, 483]),
            (2048, 1901, 483),
        ),
        (
            "Roboto",
            metrics(2048, [1900, -500, 0], 0x40, [1536, -512, 102], [1946, 512]),
            (2048, 1946, 512),
        ),
        (
            "Noto Sans Mono",
            metrics(1000, [1069, -293, 0], 0x1c0, [1069, -293, 0], [1229, 389]),
            (1000, 1069, 293),
        ),
        (
            "Cantarell",
            metrics(1000, [983, -217, 0], 0x40, [739, -217, 244], [983, 217]),
            (1000, 983, 217),
        ),
        (
            "Liberation Sans",
            metrics(2048, [1854, -434, 67], 0x40, [1491, -431, 307], [1854, 434]),
            (2048, 1854, 434),
        ),
    ];
    for (face, found, (upem, ascent, descent)) in faces {
        assert_eq!(
            found,
            Ok(FaceLineMetrics::new(upem, ascent, descent)),
            "{face}"
        );
    }
}

/// The line gap Qt takes is the one beside the pair it takes (kde-more.md K175, measured on
/// DejaVu Math TeX Gyre, typo 792, 208, 200 of 1000): the typo gap with `USE_TYPO_METRICS`,
/// nothing with the win pair, `hhea`'s where OS/2 gives no pair.
#[test]
fn a_face_s_line_gap_is_the_one_beside_the_pair_qt_takes() {
    let head = head_table(1000);
    let hhea = hhea_table(900, -300, 50);
    let read = |os2: Option<&[u8]>| {
        qt_line_metrics(Some(&head), Some(&hhea), os2, &EmbeddedBitmaps::Absent)
    };
    let gap = |os2: Option<&[u8]>| read(os2).map(|metrics| metrics.line_gap);
    let typo = os2_table(0x80, [792, -208, 200], [900, 300]);
    assert_eq!(
        read(Some(&typo)),
        Ok(FaceLineMetrics::new(1000, 792, 208).with_line_gap(200))
    );
    assert_eq!(gap(Some(&typo)), Ok(200));
    assert_eq!(
        gap(Some(&os2_table(0, [792, -208, 200], [900, 300]))),
        Ok(0)
    );
    assert_eq!(gap(Some(&os2_table(0x80, [0, 0, 200], [900, 300]))), Ok(50));
    assert_eq!(gap(None), Ok(50));
}

/// Where Qt does not take the tables (`QFontEngine::initializeHeightMetrics`,
/// `processHheaTable`, `processOS2Table` at qtbase v6.12.1): a pair of 0 and
/// 0 is skipped, an OS/2 table under 78 bytes is not read; and 0 units per
/// em, no pair or one that sums to 0 give no line.
#[test]
fn a_face_s_line_metrics_where_qt_does_not_take_the_tables() {
    const NO_UNITS: &str = "the face states no units per em";
    const NO_PAIR: &str = "the face's tables state no ascent and descent";
    let head = head_table(1000);
    let hhea = hhea_table(1069, -293, 0);
    let typo = os2_table(0x80, [1100, -300, 0], [1200, 400]);
    let win = os2_table(0, [1100, -300, 0], [1200, 400]);
    let read = |head: Option<&[u8]>, hhea: Option<&[u8]>, os2: Option<&[u8]>| {
        qt_line_metrics(head, hhea, os2, &EmbeddedBitmaps::Absent)
    };
    let with_hhea = |os2: Option<&[u8]>| read(Some(&head), Some(&hhea), os2);
    let expected = |ascent, descent| Ok(FaceLineMetrics::new(1000, ascent, descent));
    assert_eq!(read(Some(&head_table(0)), Some(&hhea), None), Err(NO_UNITS));
    assert_eq!(read(None, Some(&hhea), None), Err(NO_UNITS));
    assert_eq!(with_hhea(None), expected(1069, 293));
    assert_eq!(with_hhea(Some(&typo)), expected(1100, 300));
    assert_eq!(with_hhea(Some(&win)), expected(1200, 400));
    // OS/2 under 78 bytes is not read.
    assert_eq!(with_hhea(typo.get(..77)), expected(1069, 293));
    // A typo pair of 0 and 0 under the flag, a win pair of 0 and 0 without it: `hhea` stays.
    let zero_typo = os2_table(0x80, [0, 0, 0], [1200, 400]);
    let zero_win = os2_table(0, [1100, -300, 0], [0, 0]);
    for os2 in [&zero_typo, &zero_win] {
        assert_eq!(with_hhea(Some(os2)), expected(1069, 293));
    }
    // `hhea` of 0 and 0 is skipped: OS/2's values, else none of Qt's tables.
    let zero_hhea = hhea_table(0, 0, 0);
    assert_eq!(
        read(Some(&head), Some(&zero_hhea), Some(&win)),
        expected(1200, 400)
    );
    assert_eq!(
        read(Some(&head), Some(&zero_hhea), Some(&zero_win)),
        Err(NO_PAIR)
    );
    assert_eq!(read(Some(&head), None, None), Err(NO_PAIR));
    let flat_hhea = hhea_table(300, 300, 0);
    assert_eq!(read(Some(&head), Some(&flat_hhea), None), Err(NO_PAIR));
}

/// An `EBLC` table of one `BitmapSize` record for each of `strikes`: the
/// horizontal ascender and descender, and the sizes in x and y.
fn eblc_table(strikes: &[(i8, i8, u8, u8)]) -> Result<Vec<u8>, std::num::TryFromIntError> {
    let mut table = vec![0, 2, 0, 0];
    table.extend(u32::try_from(strikes.len())?.to_be_bytes());
    for (ascender, descender, ppem_x, ppem_y) in strikes {
        let mut record = vec![0; 48];
        record.splice(
            16..18,
            [ascender.cast_unsigned(), descender.cast_unsigned()],
        );
        record.splice(44..46, [*ppem_x, *ppem_y]);
        table.extend(record);
    }
    Ok(table)
}

/// Design run 15, Q1: a face with an `EBLC` table gives `hhea`'s values, whatever pair its OS/2
/// has without `USE_TYPO_METRICS` (AR PL New Sung: 1024; 900, -159, 6; win 900, 124), with the
/// strikes of one size in both directions and a height.
#[test]
fn a_bitmap_face_gives_hheas_values_and_its_strikes() -> TestResult {
    let head = head_table(1024);
    let hhea = hhea_table(900, -159, 6);
    let os2 = os2_table(0, [900, -124, 80], [900, 124]);
    let eblc = eblc_table(&[(10, -3, 13, 13), (10, -3, 13, 14), (0, 0, 15, 15)])?;
    let bitmaps = |eblc: &[u8]| embedded_bitmaps(|tag| (tag == b"EBLC").then_some(eblc));
    let strike = StrikeLineMetrics::new(13, 10, 3);
    let read = bitmaps(&eblc);
    assert_eq!(read, EmbeddedBitmaps::Strikes(vec![strike]));
    let hheas = FaceLineMetrics::new(1024, 900, 159).with_line_gap(6);
    for os2 in [Some(os2.as_slice()), None] {
        assert_eq!(
            qt_line_metrics(Some(&head), Some(&hhea), os2, &read),
            Ok(hheas.clone().with_freetype_strikes([strike]))
        );
    }
    // More strikes counted than held, and a header cut short.
    let mut short = eblc.clone();
    short.truncate(8 + 48 + 47);
    assert_eq!(bitmaps(&short), EmbeddedBitmaps::Strikes(vec![strike]));
    let mut none = eblc;
    none.truncate(6);
    assert_eq!(bitmaps(&none), EmbeddedBitmaps::Strikes(Vec::new()));
    assert_eq!(
        qt_line_metrics(Some(&head), Some(&hhea), None, &bitmaps(&none)),
        Ok(hheas.with_freetype_strikes([]))
    );
    Ok(())
}

/// The strikes of AR PL New Sung's `EBLC` table, which kde-more.md K321's faces have
/// (`kde-measure/k266-k267/out_a2a6_m43_x1.txt`, its `D` lines): ascender and descender at 11 to
/// 16 px per em.
const NEW_SUNG_STRIKES: [(i8, i8, u8, u8); 6] = [
    (9, -2, 11, 11),
    (10, -2, 12, 12),
    (10, -3, 13, 13),
    (11, -3, 14, 14),
    (12, -3, 15, 15),
    (13, -3, 16, 16),
];

/// kde-more.md K321 (measured, `kde-measure/k266-k267/out_a2a6_m43_x1.txt`): AR PL New Sung's
/// tables (1024; `hhea` 900, -159, 6; typo 900, -124, 80; win 900, 124) patched, and Noto Color
/// Emoji's (2048; `hhea` 1900, -500, 0; `fsSelection` 0x40; win 1900, 500; one `CBLC` strike of
/// 109 px per em, 101 and -27). With `USE_TYPO_METRICS`, and with `hhea` 0 and 0, FreeType takes
/// the typo pair and its gap with the strikes; `bdat` with `bloc` reads as `EBLC` with `EBDT`; a
/// `CBLC` table, beside `EBLC` or not, gives its strikes in order of size with the pair Qt takes
/// from the tables. Each of these is the line metrics the preset's test
/// `faces_with_embedded_bitmaps_lay_k321_s_lines` lays every measured row of from.
#[test]
fn bitmap_faces_of_the_kinds_k321_measured_give_their_line_metrics() -> TestResult {
    let head = head_table(1024);
    let hhea = hhea_table(900, -159, 6);
    let plain = os2_table(0, [900, -124, 80], [900, 124]);
    let typo = os2_table(0x80, [900, -124, 80], [900, 124]);
    let eblc = eblc_table(&NEW_SUNG_STRIKES)?;
    let strikes = NEW_SUNG_STRIKES.map(|(ascender, descender, ppem, _)| {
        StrikeLineMetrics::new(ppem, i32::from(ascender), -i32::from(descender))
    });
    let typo_metrics = FaceLineMetrics::new(1024, 900, 124).with_line_gap(80);
    let hhea_metrics = FaceLineMetrics::new(1024, 900, 159).with_line_gap(6);
    let with =
        |tags: &[&[u8; 4]]| embedded_bitmaps(|tag| tags.contains(&tag).then_some(eblc.as_slice()));
    let face = |hhea: &[u8], os2: &[u8], bitmaps: EmbeddedBitmaps| {
        qt_line_metrics(Some(&head), Some(hhea), Some(os2), &bitmaps)
    };
    let eblc_face = with(&[b"EBLC"]);
    assert_eq!(eblc_face, EmbeddedBitmaps::Strikes(strikes.to_vec()));
    assert_eq!(
        face(&hhea, &typo, eblc_face.clone()),
        Ok(typo_metrics.clone().with_freetype_strikes(strikes)),
        "typo"
    );
    assert_eq!(
        face(&hhea_table(0, 0, 6), &plain, eblc_face),
        Ok(typo_metrics.with_freetype_strikes(strikes)),
        "hhea0"
    );
    let bdat_face = with(&[b"bdat", b"bloc"]);
    assert_eq!(bdat_face, EmbeddedBitmaps::Strikes(strikes.to_vec()));
    assert_eq!(
        face(&hhea, &plain, bdat_face),
        Ok(hhea_metrics.with_freetype_strikes(strikes)),
        "bdat"
    );
    // The same records again as `CBLC`, beside `EBLC`.
    let cblc_face = with(&[b"CBLC", b"EBLC"]);
    assert_eq!(cblc_face, EmbeddedBitmaps::ColorStrikes(strikes.to_vec()));
    assert_eq!(
        face(&hhea, &plain, cblc_face),
        Ok(FaceLineMetrics::new(1024, 900, 124).with_color_strikes(strikes)),
        "cblc"
    );
    let emoji_cblc = eblc_table(&[(101, -27, 109, 109)])?;
    let emoji = embedded_bitmaps(|tag| (tag == b"CBLC").then_some(emoji_cblc.as_slice()));
    let emoji_strike = StrikeLineMetrics::new(109, 101, 27);
    assert_eq!(emoji, EmbeddedBitmaps::ColorStrikes(vec![emoji_strike]));
    assert_eq!(
        qt_line_metrics(
            Some(&head_table(2048)),
            Some(&hhea_table(1900, -500, 0)),
            Some(&os2_table(0x40, [1900, -500, 0], [1900, 500])),
            &emoji,
        ),
        Ok(FaceLineMetrics::new(2048, 1900, 500).with_color_strikes([emoji_strike])),
        "Noto Color Emoji"
    );
    // A `CBLC` table whose strikes are out of order was not measured.
    let reversed: Vec<_> = NEW_SUNG_STRIKES.into_iter().rev().collect();
    let reversed = eblc_table(&reversed)?;
    assert_eq!(
        embedded_bitmaps(|tag| (tag == b"CBLC").then_some(reversed.as_slice())),
        EmbeddedBitmaps::Unmeasured(
            "the face has colour bitmaps whose strikes are not in order of size"
        )
    );
    Ok(())
}

/// What FreeType gives the bitmap faces kde-more.md K321 did not measure, so such a face gives
/// none, with the cause (limits.md, the fonts' line metrics): a `bdat` table without `bloc` or
/// beside `EBLC`; an `EBLC` table whose face has `hhea` and the typo pair both 0 and 0, or
/// `USE_TYPO_METRICS` with a typo pair of 0 and 0; a `CBLC` table with no strike, with a strike
/// of two sizes or one whose ascender is not above 0 or whose descender is above 0 (a flat one
/// among others too), with two strikes of one size (where one of them would be dropped from an
/// `EBLC` table too), with its strikes out of order, or holding fewer whole records than it
/// counts (K352): a strike left out would change the strike taken at the sizes below it.
#[test]
fn an_unmeasured_bitmap_face_gives_no_line_metrics() -> TestResult {
    const NO_TYPO: &str = "the face has embedded bitmaps and no typo pair FreeType can take";
    const NO_STRIKE: &str = "the face has colour bitmaps with no strike";
    const TWO_SIZES: &str = "the face has colour bitmaps with a strike of two sizes";
    const OF_THE_OTHER_SIGN: &str = "the face has colour bitmaps with a strike whose ascender is \
                                     not above 0 or whose descender is above 0";
    const ONE_SIZE: &str = "the face has colour bitmaps with two strikes of one size";
    const OUT_OF_ORDER: &str = "the face has colour bitmaps whose strikes are not in order of size";
    const SHORT: &str =
        "the face has colour bitmaps whose table holds fewer strikes than it counts";
    let head = head_table(1024);
    let hhea = hhea_table(900, -159, 6);
    let zero_typo = os2_table(0, [0, 0, 0], [900, 124]);
    let read = |hhea: &[u8], os2: &[u8], bitmaps: &EmbeddedBitmaps| {
        qt_line_metrics(Some(&head), Some(hhea), Some(os2), bitmaps)
    };
    let strikes = EmbeddedBitmaps::Strikes(Vec::new());
    assert_eq!(
        read(&hhea_table(0, 0, 6), &zero_typo, &strikes),
        Err(NO_TYPO)
    );
    assert_eq!(
        read(&hhea, &os2_table(0x80, [0, 0, 0], [900, 124]), &strikes),
        Err(NO_TYPO)
    );
    let eblc = eblc_table(&NEW_SUNG_STRIKES)?;
    let of =
        |tags: &[&[u8; 4]]| embedded_bitmaps(|tag| tags.contains(&tag).then_some(eblc.as_slice()));
    for (tags, cause) in [
        (
            &[b"bdat"][..],
            "the face has embedded bitmaps in a `bdat` table without `bloc`",
        ),
        (
            &[b"bdat", b"bloc", b"EBLC"][..],
            "the face has embedded bitmaps in a `bdat` and an `EBLC` table",
        ),
    ] {
        let found = of(tags);
        assert_eq!(found, EmbeddedBitmaps::Unmeasured(cause), "{tags:?}");
        assert_eq!(read(&hhea, &zero_typo, &found), Err(cause), "{tags:?}");
    }
    let mut short = eblc_table(&[(9, -2, 11, 11), (10, -2, 12, 12)])?;
    short.splice(4..8, 6_u32.to_be_bytes());
    let mut cut = eblc_table(&[(9, -2, 11, 11), (10, -2, 12, 12)])?;
    cut.truncate(8 + 48 + 47);
    for (strikes, cause) in [
        (eblc_table(&[(9, -2, 11, 11), (10, -2, 11, 11)])?, ONE_SIZE),
        (
            eblc_table(&[(9, -2, 11, 11), (0, 0, 11, 11)])?,
            OF_THE_OTHER_SIGN,
        ),
        (eblc_table(&[(9, -2, 11, 11), (10, -2, 11, 12)])?, TWO_SIZES),
        (
            eblc_table(&[(9, -2, 11, 11), (0, 0, 12, 12), (10, -3, 13, 13)])?,
            OF_THE_OTHER_SIGN,
        ),
        (eblc_table(&[(0, 0, 11, 11)])?, OF_THE_OTHER_SIGN),
        (eblc_table(&[(9, 2, 11, 11)])?, OF_THE_OTHER_SIGN),
        (eblc_table(&[(-1, -9, 11, 11)])?, OF_THE_OTHER_SIGN),
        (
            eblc_table(&[(10, -3, 13, 13), (9, -2, 11, 11)])?,
            OUT_OF_ORDER,
        ),
        (short, SHORT),
        (cut, SHORT),
        (eblc_table(&[])?, NO_STRIKE),
    ] {
        assert_eq!(
            embedded_bitmaps(|tag| (tag == b"CBLC").then_some(strikes.as_slice())),
            EmbeddedBitmaps::Unmeasured(cause),
            "{strikes:?}"
        );
    }
    Ok(())
}

/// K352 (measured, `kde-measure/k266-k267/out_p5_m43cblc_x1.txt`): `CBLC` tables whose strikes
/// leave gaps between their sizes give their strikes, as a table of consecutive strikes does:
/// AR PL New Sung's strikes kept at 11 and 16 (9, -2; 13, -3), at 11, 13 and 16, and all six
/// with 11's ascender and descender 8 and -1 and 16's 15 and -5. The preset's test
/// `colour_strikes_with_gaps_lay_k352_s_lines` lays K352's figures from them. The same strikes
/// out of order were not measured, and are refused.
#[test]
fn colour_strikes_with_gaps_between_their_sizes_are_read() -> TestResult {
    let strike = |(ascender, descender, ppem, _): (i8, i8, u8, u8)| {
        StrikeLineMetrics::new(ppem, i32::from(ascender), -i32::from(descender))
    };
    let [s11, s12, s13, s14, s15, s16] = NEW_SUNG_STRIKES;
    let changed = [(8, -1, 11, 11), s12, s13, s14, s15, (15, -5, 16, 16)];
    // a descender of 0 is read by the same rule, not measured (every measured one is -1 to -27)
    let flat_below = vec![(9, 0, 11, 11)];
    for records in [
        vec![s11, s16],
        vec![s11, s13, s16],
        changed.to_vec(),
        flat_below,
    ] {
        let cblc = eblc_table(&records)?;
        let strikes: Vec<_> = records.into_iter().map(strike).collect();
        assert_eq!(
            embedded_bitmaps(|tag| (tag == b"CBLC").then_some(cblc.as_slice())),
            EmbeddedBitmaps::ColorStrikes(strikes)
        );
    }
    let out_of_order = eblc_table(&[s16, s13, s11])?;
    assert_eq!(
        embedded_bitmaps(|tag| (tag == b"CBLC").then_some(out_of_order.as_slice())),
        EmbeddedBitmaps::Unmeasured(
            "the face has colour bitmaps whose strikes are not in order of size"
        )
    );
    Ok(())
}

/// A face has embedded bitmaps where its `EBLC`, `CBLC` or `bdat` table has
/// bytes; a table of no bytes is absent, as Qt's `isEmpty()` test takes it
/// (`QFontEngine::initializeHeightMetrics` at qtbase v6.12.1).
#[test]
fn an_empty_bitmap_table_is_no_embedded_bitmap() {
    const NO_STRIKE: &str = "the face has colour bitmaps with no strike";
    let bytes: &[u8] = &[0, 2, 0, 0];
    let empty: &[u8] = &[];
    for (tag, found) in [
        (b"EBLC", EmbeddedBitmaps::Strikes(Vec::new())),
        (b"CBLC", EmbeddedBitmaps::Unmeasured(NO_STRIKE)),
        (
            b"bdat",
            EmbeddedBitmaps::Unmeasured(
                "the face has embedded bitmaps in a `bdat` table without `bloc`",
            ),
        ),
    ] {
        let of = |bytes| embedded_bitmaps(|t| (t == tag).then_some(bytes));
        assert_eq!(of(bytes), found, "{tag:?}");
        assert_eq!(of(empty), EmbeddedBitmaps::Absent, "{tag:?}");
    }
    assert_eq!(
        embedded_bitmaps(|t| (t == b"head").then_some(bytes)),
        EmbeddedBitmaps::Absent
    );
    // A `bloc` table alone is no bitmap Qt tells.
    assert_eq!(
        embedded_bitmaps(|t| (t == b"bloc").then_some(bytes)),
        EmbeddedBitmaps::Absent
    );
    // Both kinds: the `CBLC` table's, here none.
    assert_eq!(
        embedded_bitmaps(|t| (t == b"EBLC" || t == b"CBLC").then_some(bytes)),
        EmbeddedBitmaps::Unmeasured(NO_STRIKE)
    );
}

/// S §3.3: each font the reader reads gets the line metrics of the face found
/// for its family, weight and style; a font whose face is not found gets none.
/// The UI and the menu font also get their bold face's, found at weight 700
/// (core C8, extras items 1 and 3), a menu font whose regular face is not
/// found too; no other font does.
#[test]
fn each_font_gets_its_face_s_line_metrics() {
    let ini = parsed(
        "[General]\nfont=Noto Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\n\
fixed=Hack,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\nmenuFont=Unknown,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\n",
    );
    let mut overrides = overrides_from_kdeglobals(&ini, None, None);
    let noto = FaceLineMetrics::new(1000, 1069, 293);
    let noto_bold = FaceLineMetrics::new(1000, 1100, 300);
    let hack = FaceLineMetrics::new(2048, 1901, 483);
    let unknown_bold = FaceLineMetrics::new(1000, 900, 250);
    measure_faces(&mut overrides, &|family: &str, weight, style| {
        assert_eq!(style, FontStyle::Normal, "{family}");
        match (family, weight) {
            ("Noto Sans", 400) => Ok(noto.clone()),
            ("Noto Sans", 700) => Ok(noto_bold.clone()),
            // Found at every weight: the monospace font's bold is not asked for.
            ("Hack", _) => Ok(hack.clone()),
            ("Unknown", 700) => Ok(unknown_bold.clone()),
            _ => Err("no face was found"),
        }
    });
    let metrics = |font: &Option<OsFont>| font.as_ref().map(|f| f.line_metrics.clone());
    let bold = |font: &Option<OsFont>| font.as_ref().map(|f| f.bold_line_metrics.clone());
    assert_eq!(metrics(&overrides.ui_font), Some(Some(noto)));
    assert_eq!(bold(&overrides.ui_font), Some(Some(noto_bold)));
    assert_eq!(metrics(&overrides.monospace_font), Some(Some(hack)));
    assert_eq!(bold(&overrides.monospace_font), Some(None));
    assert_eq!(metrics(&overrides.menu_font), Some(None));
    assert_eq!(bold(&overrides.menu_font), Some(Some(unknown_bold)));
    assert_eq!(metrics(&overrides.toolbar_font), None);
    assert_eq!(
        overrides.diagnostics,
        [DiagnosticEntry::new(
            "font metrics",
            "Unknown: no line metrics, no face was found".to_owned()
        )]
    );
}

/// Design run 15, Q1: each font left without line metrics is reported with the cause, the same
/// one once, a bold face where only it is not read; a font of the family the preset has for the
/// slot is not, its line metrics being the preset's, but one of another slot's family is.
#[test]
fn a_font_without_line_metrics_is_reported() {
    let reported = |fonts: &str, metrics: &dyn Fn(u16) -> Result<FaceLineMetrics, &'static str>| {
        let ini = parsed(&format!("[General]\n{fonts}"));
        let mut overrides = overrides_from_kdeglobals(&ini, None, None);
        measure_faces(&mut overrides, &|_: &str, weight, _| metrics(weight));
        overrides
            .diagnostics
            .into_iter()
            .map(|entry| {
                assert_eq!(entry.source, "font metrics");
                entry.message
            })
            .collect::<Vec<_>>()
    };
    let font = |family: &str| format!("{family},10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1");
    let all = |family: &str| {
        [
            "font",
            "fixed",
            "smallestReadableFont",
            "menuFont",
            "toolBarFont",
        ]
        .map(|key| format!("{key}={}\n", font(family)))
        .concat()
    };
    let unread = |_| Err("the cause");
    assert_eq!(
        reported(&all("Inter"), &unread),
        ["Inter: no line metrics, the cause"]
    );
    assert_eq!(
        reported(&all("Noto Sans"), &unread),
        ["Noto Sans: no line metrics, the cause"],
        "the monospace font's, whose preset family is Hack"
    );
    assert_eq!(
        reported(
            &format!("font={}\nfixed={}\n", font("Noto Sans"), font("Hack")),
            &unread
        ),
        [""; 0]
    );
    let regular_only = |weight| {
        if weight == 400 {
            Ok(FaceLineMetrics::new(1000, 900, 250))
        } else {
            Err("the cause")
        }
    };
    assert_eq!(
        reported(&all("Inter"), &regular_only),
        ["Inter, bold: no line metrics, the cause"]
    );
    assert_eq!(reported("", &unread), [""; 0]);
}

/// The scheme of a `[Colors:Window] BackgroundNormal` by the clean-room
/// rule; each answer but the last is the row of
/// `tests/vectors/reader.kde_color_scheme.tsv` for the value.
#[test]
fn scheme_by_the_clean_room_rule() {
    let scheme_of = |value: &str| scheme(&parsed(&format!("[Colors:Window]\n{value}\n")));
    // Breeze's accent: its grey, 144, is below 192.
    assert_eq!(scheme_of("BackgroundNormal=61,174,233"), Scheme::Dark);
    assert_eq!(scheme_of("BackgroundNormal=35,38,41,255"), Scheme::Dark);
    // No entry: Breeze Light's window colour.
    assert_eq!(scheme_of("ForegroundNormal=35,38,41"), Scheme::Light);
    // `#rrggbb` and a colour name as the reader reads its colours: the
    // table's rows "#232629" dark and "red" dark.
    assert_eq!(scheme_of("BackgroundNormal=#232629"), Scheme::Dark);
    assert_eq!(scheme_of("BackgroundNormal=red"), Scheme::Dark);
    // A form the reader does not read: unset, Breeze Light's window colour
    // (Plasma's answer, dark, is among the values the table leaves out).
    assert_eq!(scheme_of("BackgroundNormal=#000"), Scheme::Light);
}

/// `[General] XftAntialias`, `XftHintStyle` and `XftSubPixel` in the
/// spellings Plasma's font settings write (plasma-workspace v6.8.4
/// `kcms/fonts/fontsaasettings.cpp` `FontAASettingsStore::save`,
/// `kcms/fonts/kxftconfig.cpp` `KXftConfig::toStr`); a key that is missing,
/// empty (the settings' "vendor default") or spelt otherwise states nothing.
#[test]
fn font_rendering_as_plasma_writes_it() {
    let rendering =
        |content: &str| overrides_from_kdeglobals(&parsed(content), None, None).text_rendering;
    let general = |keys: &str| rendering(&format!("[General]\n{keys}\n"));
    let stated = |antialiasing, hinting, subpixel_order| {
        Some(TextRendering::new(
            antialiasing,
            hinting,
            subpixel_order,
            None,
            None,
        ))
    };
    assert_eq!(
        rendering(FONT_RENDERING),
        stated(
            Some(Antialiasing::Subpixel),
            Some(FontHinting::Slight),
            Some(SubpixelOrder::Rgb)
        )
    );
    assert_eq!(
        general("XftAntialias=false\nXftHintStyle=hintnone\nXftSubPixel=vbgr"),
        stated(
            Some(Antialiasing::None),
            Some(FontHinting::None),
            Some(SubpixelOrder::Vbgr)
        )
    );
    assert_eq!(
        general("XftAntialias=true\nXftHintStyle=hintfull\nXftSubPixel=none"),
        stated(
            Some(Antialiasing::Grayscale),
            Some(FontHinting::Full),
            Some(SubpixelOrder::None)
        )
    );
    assert_eq!(
        general("XftAntialias=true\nXftHintStyle=hintmedium\nXftSubPixel=bgr"),
        stated(
            Some(Antialiasing::Subpixel),
            Some(FontHinting::Medium),
            Some(SubpixelOrder::Bgr)
        )
    );
    // Antialiased, but whether in grey or by subpixel is fontconfig's own
    // default where the subpixel key states none.
    assert_eq!(general("XftAntialias=true\nXftSubPixel="), None);
    assert_eq!(
        general("XftAntialias=true\nXftHintStyle=hintslight"),
        stated(None, Some(FontHinting::Slight), None)
    );
    assert_eq!(
        general("XftSubPixel=vrgb"),
        stated(None, None, Some(SubpixelOrder::Vrgb))
    );
    assert_eq!(
        general("XftAntialias=maybe\nXftHintStyle=hintsome\nXftSubPixel=RGB"),
        None
    );
    assert_eq!(rendering(BREEZE_LIGHT), None);
    assert_eq!(rendering(""), None);
}

/// Design run 15, Q2: the hint style is fontconfig's for the UI font's family, Noto Sans where
/// the system states none, over the `XftHintStyle` of kdeglobals; that one stays where fontconfig
/// is not asked or says nothing this reads (`kde-measure/design-run-15/fc_match_hintstyle.txt`).
#[test]
fn the_hint_style_is_fontconfigs() {
    for (value, style) in [
        ("0", Some(FontHinting::None)),
        ("1", Some(FontHinting::Slight)),
        ("2\n", Some(FontHinting::Medium)),
        ("3", Some(FontHinting::Full)),
        ("4", None),
        ("", None),
    ] {
        assert_eq!(hint_style(value), style, "{value:?}");
    }
    let laid = |content: &str, family: &str, style: Option<FontHinting>| {
        let mut overrides = overrides_from_kdeglobals(&parsed(content), None, None);
        lay_hinting(&mut overrides, &|asked| {
            (asked == family).then_some(style)?
        });
        overrides.text_rendering
    };
    let slight = "[General]\nXftHintStyle=hintslight\nfont=Inter,10,-1,5,400,0,0,0,0,0\n";
    let hinting = |style| Some(TextRendering::new(None, Some(style), None, None, None));
    let full = Some(FontHinting::Full);
    assert_eq!(laid(slight, "Inter", full), hinting(FontHinting::Full));
    assert_eq!(laid(slight, "Inter", None), hinting(FontHinting::Slight));
    assert_eq!(laid("", "Noto Sans", full), hinting(FontHinting::Full));
    assert_eq!(laid("", "Noto Sans", None), None);
}

/// Core round 78 (round 77's "Not settled"): the title bar font's hint style is merged as the UI
/// font's, fontconfig's for its own family (KWin's default Noto Sans where `[WM] activeFont` is
/// unset) over kdeglobals' `XftHintStyle`, apart from the UI font's.
#[test]
fn the_title_font_s_hint_style_is_fontconfig_s_for_its_own_family() {
    let laid = |content: &str| {
        let mut overrides = overrides_from_kdeglobals(&parsed(content), None, None);
        lay_hinting(&mut overrides, &|asked| match asked {
            "Inter" => Some(FontHinting::Full),
            "DejaVu Serif" => Some(FontHinting::Medium),
            _ => None,
        });
        (
            overrides.kde_title_font_hinting,
            overrides
                .text_rendering
                .and_then(|rendering| rendering.hinting),
        )
    };
    let ui = "font=Inter,10,-1,5,400,0,0,0,0,0\n";
    let title = "[WM]\nactiveFont=DejaVu Serif,10,-1,5,400,0,0,0,0,0\n";
    let slight = "XftHintStyle=hintslight\n";
    assert_eq!(
        laid(&format!("[General]\n{slight}{ui}{title}")),
        (Some(FontHinting::Medium), Some(FontHinting::Full))
    );
    assert_eq!(
        laid(&format!("[General]\n{slight}{ui}")),
        (Some(FontHinting::Slight), Some(FontHinting::Full))
    );
    assert_eq!(
        laid(&format!("[General]\n{ui}")),
        (None, Some(FontHinting::Full))
    );
    assert_eq!(
        laid(&format!("[General]\n{slight}{title}")),
        (Some(FontHinting::Medium), Some(FontHinting::Slight))
    );
    assert_eq!(laid(""), (None, None));
}

/// K1150 (probe Q60): the close button's colour is `[Colors:Header][Inactive]
/// ForegroundNegative` where the subgroup is there, not the Header group's or the Window set's;
/// K1152: without the subgroup the Header group's, without both Header groups (and a `[WM]`
/// one) the Window set's; K1167: without `[WM]` either, the Window set's; K1168: the subgroup
/// without the key, the Window set's, not the Header group's; K1169: the Header group without
/// the key and the subgroup, the Window set's, the inactive effects on too (K1233, probe Q73);
/// K1189, K1191: a `[Colors:Window][Inactive]` subgroup's key without the Header groups and
/// `[WM]`, the Window group's under `[WM]`; where the Window key read is missing, the built-in
/// 218,68,83 without both Header groups and `[WM]` (K1189, K1225 to K1227), the effects on too
/// (K1232), under both Header groups (K1237) and under the Header group alone, the effects on
/// (K1233) or off (K1238), 237,21,2 under `[WM]` (K1236); a Window key with a comma that
/// is no colour as a missing one (K1234), an empty one none (K1235).
#[test]
fn the_close_button_s_negative_text_is_the_inactive_header_s() {
    let read = |content: &str| {
        overrides_from_kdeglobals(&parsed(content), None, None)
            .colors_for(Scheme::Light, Contrast::Normal)
            .and_then(|colors| colors.kde_title_bar_inactive_negative)
    };
    let window = "[Colors:Window]\nBackgroundNormal=239,240,241\nForegroundNegative=1,2,3\n";
    let groups = format!("{window}[Colors:Header]\nForegroundNegative=4,5,6\n");
    assert_eq!(
        read(&format!(
            "{groups}[Colors:Header][Inactive]\nForegroundNegative=7,8,9\n"
        )),
        rgb(7, 8, 9)
    );
    assert_eq!(read(&groups), rgb(4, 5, 6));
    assert_eq!(
        read(&format!(
            "{window}[Colors:Header]\nBackgroundNormal=222,224,226\n"
        )),
        rgb(1, 2, 3)
    );
    // K1169 read that stand-in with the inactive effects off, K1233 (probe Q73) with them on
    for (enable, want) in [("false", rgb(1, 2, 3)), ("true", rgb(1, 2, 3))] {
        assert_eq!(
            read(&format!(
                "{window}[Colors:Header]\nBackgroundNormal=222,224,226\n\
                 [ColorEffects:Inactive]\nEnable={enable}\n"
            )),
            want,
            "{enable}"
        );
    }
    assert_eq!(
        read(&format!(
            "{groups}[ColorEffects:Inactive]\nEnable=true\nColorEffect=2\n"
        )),
        rgb(4, 5, 6)
    );
    assert_eq!(
        read(&format!(
            "{groups}[Colors:Header][Inactive]\nBackgroundNormal=239,240,241\n"
        )),
        rgb(1, 2, 3)
    );
    let wm = "[WM]\nactiveBackground=227,229,231\n";
    assert_eq!(read(&format!("{window}{wm}")), rgb(1, 2, 3));
    assert_eq!(read(window), rgb(1, 2, 3));
    // the Header sources with the Window set's key missing too: the built-in value with both
    // Header groups (K1237, the effects off and on), with the Header group alone, the effects on
    // (K1233) or off (K1238), without a Window group as with one (K1239)
    let keyless = "[Colors:Window]\nBackgroundNormal=239,240,241\n";
    let effects = "[ColorEffects:Inactive]\nEnable=true\n";
    let both = "[Colors:Header]\nBackgroundNormal=222,224,226\n\
                [Colors:Header][Inactive]\nBackgroundNormal=239,240,241\n";
    let alone = "[Colors:Header]\nBackgroundNormal=222,224,226\n";
    assert_eq!(read(&format!("{keyless}{both}")), rgb(218, 68, 83));
    assert_eq!(read(&format!("{keyless}{both}{effects}")), rgb(218, 68, 83));
    assert_eq!(
        read(&format!("{keyless}{alone}{effects}")),
        rgb(218, 68, 83)
    );
    assert_eq!(read(&format!("{keyless}{alone}")), rgb(218, 68, 83));
    assert_eq!(
        read(&format!(
            "{alone}{effects}[Colors:View]\nBackgroundNormal=252,252,252\n"
        )),
        rgb(218, 68, 83)
    );
    // K1189 (probe Q66): without both Header groups and `[WM]`, a `[Colors:Window][Inactive]`
    // subgroup's key; where the subgroup lacks it the built-in 218,68,83 (K1225, K1226), not the
    // Window group's; K1191: under `[WM]` the Window group's raw key, a subgroup or not
    let inactive = "[Colors:Window][Inactive]\nForegroundNegative=10,11,12\n";
    assert_eq!(read(&format!("{window}{inactive}")), rgb(10, 11, 12));
    let keyless_inactive = "[Colors:Window][Inactive]\nForegroundNormal=140,90,40\n";
    assert_eq!(
        read(&format!("{window}{keyless_inactive}")),
        rgb(218, 68, 83)
    );
    assert_eq!(read(&format!("{window}{inactive}{wm}")), rgb(1, 2, 3));
    // K1226, K1227: a Window group without the key, the subgroup absent, the built-in value too
    assert_eq!(read(keyless), rgb(218, 68, 83));
    // K1232 (probe Q73): the built-in value with the inactive effects on too, the preset taking
    // it through them; K1236: under `[WM]` 237,21,2, a subgroup's key or none, effects or none
    assert_eq!(read(&format!("{keyless}{effects}")), rgb(218, 68, 83));
    assert_eq!(
        read(&format!("{window}{keyless_inactive}{effects}")),
        rgb(218, 68, 83)
    );
    assert_eq!(read(&format!("{window}{effects}")), rgb(1, 2, 3));
    assert_eq!(
        read(&format!("{window}{inactive}{effects}")),
        rgb(10, 11, 12)
    );
    assert_eq!(read(&format!("{keyless}{wm}")), rgb(237, 21, 2));
    assert_eq!(
        read(&format!("{keyless}{inactive}{wm}{effects}")),
        rgb(237, 21, 2)
    );
    // K1234: a Window key with a comma that is no colour counts as missing; K1235: an empty one
    // is an invalid colour, which lights no close fill: none; a subgroup's key the reader does
    // not read, not measured, none
    for value in ["1,2", "300,x,12"] {
        let file = format!("{keyless}ForegroundNegative={value}\n");
        assert_eq!(read(&file), rgb(218, 68, 83), "{value}");
        assert_eq!(read(&format!("{file}{wm}")), rgb(237, 21, 2), "{value}");
    }
    // review 87, S2: a number past 255 was measured in BackgroundNormal alone (K1234)
    assert_eq!(
        read(&format!("{keyless}ForegroundNegative=300,40,12\n")),
        None
    );
    assert_eq!(read(&format!("{keyless}ForegroundNegative=\n")), None);
    assert_eq!(
        read(&format!(
            "{keyless}[Colors:Window][Inactive]\nForegroundNegative=no colour\n"
        )),
        None
    );
}

/// Review 84, S1, as probe Q73 measured it: a Window key the same wherever the reader takes the
/// Window set. A value with a comma that is no colour counts as missing, the default, in KWin
/// and the client (K1234); an empty or a word value is an invalid colour: KWin's title black,
/// the client's text no colour (K1235, the inactive effects off; with them on not read, none);
/// the title bars without both Header groups, the Header set's stand-in for a key the Header
/// group lacks (an invalid one not read there), and a scheme file's title bars without `[WM]`
/// give the same.
#[test]
fn a_malformed_window_key_is_read_as_kde_reads_it() {
    let default = (rgb(239, 240, 241), rgb(35, 38, 41));
    let black = rgb(0, 0, 0);
    let file_bars = |text: &str| {
        let file = scheme_file(&format!("{text}[Colors:View]\nBackgroundNormal=20,22,24\n"));
        let bars = file.colors.surfaces.unwrap_or_default();
        (
            [bars.title_bar, bars.title_bar_inactive].map(|bar| {
                let bar = bar.unwrap_or_default();
                (bar.background, bar.foreground)
            }),
            file.colors.kde_title_text_invalid,
        )
    };
    let invalid = |text: &str| {
        os_colors_of(text)
            .map(|c| c.kde_title_text_invalid)
            .unwrap_or_default()
    };
    let window_text = |text: &str| {
        os_colors_of(text)
            .and_then(|c| c.surfaces)
            .and_then(|s| s.window)
            .map(|w| (w.background, w.foreground))
    };
    // a comma shape not measured (review 86, MINOR 1): not read
    let unread = "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=abc,def,ghi\n";
    assert_eq!(title_bars_of(unread), [(rgb(32, 35, 38), None); 2]);
    assert_eq!(window_text(unread), Some((rgb(32, 35, 38), None)));
    // review 87, S2: a number past 255 counts as missing in BackgroundNormal alone (K1234)
    let past = "[Colors:Window]\nBackgroundNormal=300,40,12\nForegroundNormal=1,2,3\n";
    assert_eq!(title_bars_of(past), [(rgb(239, 240, 241), rgb(1, 2, 3)); 2]);
    let past = "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=300,40,12\n";
    assert_eq!(title_bars_of(past), [(rgb(32, 35, 38), None); 2]);
    assert_eq!(window_text(past), Some((rgb(32, 35, 38), None)));
    for value in ["1,2", "300,x,12"] {
        let file = format!("[Colors:Window]\nBackgroundNormal={value}\nForegroundNormal={value}\n");
        assert_eq!(title_bars_of(&file), [default; 2], "{value}");
        assert_eq!(file_bars(&file), ([default; 2], [false; 2]), "{value}");
        assert_eq!(window_text(&file), Some(default), "{value}");
        assert_eq!(
            title_bars_of(&format!(
                "{file}[Colors:Header]\nForegroundInactive=4,5,6\n"
            )),
            [(rgb(222, 224, 226), rgb(35, 38, 41)); 2],
            "{value}"
        );
    }
    for value in ["abc", ""] {
        let file =
            format!("[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal={value}\n");
        let bars = [(rgb(32, 35, 38), black); 2];
        assert_eq!(title_bars_of(&file), bars, "{value:?}");
        assert_eq!(invalid(&file), [true; 2], "{value:?}");
        assert_eq!(file_bars(&file), (bars, [true; 2]), "{value:?}");
        assert_eq!(
            window_text(&file),
            Some((rgb(32, 35, 38), None)),
            "{value:?}"
        );
        // the inactive title the subgroup's, whose values are never sorted invalid (review 85,
        // MINOR 1): K1235 had no subgroup, so the active flag here, and the inactive one's false,
        // are not measured
        let sub = format!("{file}[Colors:Window][Inactive]\nForegroundNormal=1,2,3\n");
        assert_eq!(invalid(&sub), [true, false], "{value:?}");
        let [_, inactive] = title_bars_of(&sub);
        assert_eq!(inactive, (rgb(239, 240, 241), rgb(1, 2, 3)), "{value:?}");
        // with the inactive effects on the text invalid alike, the title's colour not read
        // (review 85, S1), on both paths; under a Header group not read
        let effects = format!("{file}[ColorEffects:Inactive]\nEnable=true\n");
        assert_eq!(title_bars_of(&effects), [(rgb(32, 35, 38), None); 2]);
        assert_eq!(invalid(&effects), [true; 2]);
        assert_eq!(file_bars(&effects).1, [true; 2]);
        let header = format!("{file}[Colors:Header]\nBackgroundNormal=41,44,48\n");
        assert_eq!(title_bars_of(&header), [(rgb(41, 44, 48), None); 2]);
        assert_eq!(invalid(&header), [false; 2]);
    }
    // a subgroup's key the reader does not read: not measured, none
    let sub = "[Colors:Window]\nBackgroundNormal=32,35,38\n\
               [Colors:Window][Inactive]\nForegroundNormal=1,2\n";
    let [_, inactive] = title_bars_of(sub);
    assert_eq!(inactive, (rgb(239, 240, 241), None));
}

/// K1243 (probe Q74, light and dark): `[Colors:Window]` values in the other forms KWin and the
/// client read as the colour itself, `#ff0000`, `red`, `255, 0, 0`, and four numbers with the
/// fourth the alpha (#80ff0000); the title, the window text and the close negative so, `[WM]`
/// or not, the Header set's stand-in too; no invalid title.
#[test]
fn a_window_value_in_another_colour_form_is_its_colour() {
    let red = rgb(255, 0, 0);
    let half = Some(Color::from_srgb8(255, 0, 0, 128));
    for (value, colour) in [
        ("#ff0000", red),
        ("#FF0000", red),
        ("red", red),
        ("255, 0, 0", red),
        ("255,0,0,128", half),
    ] {
        let file = format!(
            "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal={value}\n\
             ForegroundNegative={value}\n"
        );
        assert_eq!(
            title_bars_of(&file),
            [(rgb(32, 35, 38), colour); 2],
            "{value}"
        );
        let colors = os_colors_of(&file).unwrap_or_default();
        assert_eq!(colors.kde_title_text_invalid, [false; 2], "{value}");
        assert_eq!(colors.kde_title_bar_inactive_negative, colour, "{value}");
        let window = colors.surfaces.and_then(|s| s.window).unwrap_or_default();
        assert_eq!(window.foreground, colour, "{value}");
        let wm = format!("{file}[WM]\nactiveBackground=1,2,3\n");
        let negative = os_colors_of(&wm).and_then(|c| c.kde_title_bar_inactive_negative);
        assert_eq!(negative, colour, "{value}");
        let header = format!("{file}[Colors:Header]\nBackgroundNormal=41,44,48\n");
        assert_eq!(
            title_bars_of(&header),
            [(rgb(41, 44, 48), colour); 2],
            "{value}"
        );
    }
}

/// K1235, K1242: a lower-case word that names no colour is an invalid colour, as "abc" was
/// measured, by the SVG keyword list doc.qt.io's `QColor` names: KWin's title black with the
/// effects off; no window text, no close negative.
#[test]
fn a_window_word_that_names_no_colour_is_invalid() {
    for value in ["abc", "xyz", "reddish"] {
        let file = format!(
            "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal={value}\n\
             ForegroundNegative={value}\n"
        );
        assert_eq!(
            title_bars_of(&file),
            [(rgb(32, 35, 38), rgb(0, 0, 0)); 2],
            "{value}"
        );
        let colors = os_colors_of(&file).unwrap_or_default();
        assert_eq!(colors.kde_title_text_invalid, [true; 2], "{value}");
        assert_eq!(colors.kde_title_bar_inactive_negative, None, "{value}");
    }
}

/// Review 85, M1: a `[Colors:Window]` value in a form neither probe Q73 nor Q74 wrote (K1234,
/// K1235, K1243) is read as neither missing nor invalid but not at all: a short `#rgb` form, an
/// upper-case word, `transparent`, two numbers with spaces, three with spaces round a letter, a
/// sign, an empty field, four with spaces or past 255. No title colour, black or default, no
/// window text, no close negative, `[WM]` or not, and no invalid title.
#[test]
fn a_window_value_in_a_form_not_measured_is_not_read() {
    for value in [
        "#f00",
        "#ff00001",
        "ABC",
        "transparent",
        "10, 20",
        "300, x, 12",
        "-5,0,0",
        "1,2,",
        "255, 0, 0, 128",
        "255,0,0,300",
    ] {
        let file = format!(
            "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal={value}\n\
             ForegroundNegative={value}\n"
        );
        assert_eq!(
            title_bars_of(&file),
            [(rgb(32, 35, 38), None); 2],
            "{value}"
        );
        let colors = os_colors_of(&file).unwrap_or_default();
        assert_eq!(colors.kde_title_text_invalid, [false; 2], "{value}");
        assert_eq!(colors.kde_title_bar_inactive_negative, None, "{value}");
        let window = colors.surfaces.and_then(|s| s.window).unwrap_or_default();
        assert_eq!(
            (window.background, window.foreground),
            (rgb(32, 35, 38), None)
        );
        let wm = format!("{file}[WM]\nactiveBackground=1,2,3\n");
        let negative = os_colors_of(&wm).and_then(|c| c.kde_title_bar_inactive_negative);
        assert_eq!(negative, None, "{value}");
        let header = format!("{file}[Colors:Header]\nBackgroundNormal=41,44,48\n");
        assert_eq!(
            title_bars_of(&header),
            [(rgb(41, 44, 48), None); 2],
            "{value}"
        );
    }
}

/// Review 85, M2, as probe Q74 measured it (light and dark): with both Header groups a Header
/// value with a comma in a form measured is Window's, the subgroup's too (K1241); an empty or
/// a word value an invalid colour, the title black and no close negative (K1242); another
/// colour form the colour under the Header group (K1244); probe Q76, the same for a lone Header
/// group's and the subgroup's ForegroundNormal (K1251, K1252). A form not measured is none, the
/// Window set's not standing in: under a lone Header group a comma shape not read there
/// ("10,20") or a malformed key other than ForegroundNormal, in the subgroup's
/// ForegroundNegative a colour form other than three numbers.
#[test]
fn a_header_value_is_read_as_kde_reads_it() {
    let window = "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=252,252,252\n\
                  ForegroundNegative=1,2,3\n";
    let read = |text: &str| {
        os_colors_of(text)
            .map(|c| {
                (
                    c.kde_header_unread,
                    c.kde_title_bar_inactive_negative,
                    c.kde_title_text_invalid,
                )
            })
            .unwrap_or_default()
    };
    let (black, white, negative) = (rgb(0, 0, 0), rgb(252, 252, 252), rgb(1, 2, 3));
    let red = rgb(255, 0, 0);
    let half = Some(Color::from_srgb8(255, 0, 0, 128));
    // (value; the lone Header's title, unread, negative, title invalid; the subgroup's title,
    // negative, inactive title invalid). K1251, K1252 (probe Q76): a lone Header's and the
    // subgroup's ForegroundNormal read as with both groups, the lone group's other keys and the
    // subgroup's ForegroundNegative in the forms measured before alone
    let cases = [
        ("abc", (black, true, None, true), (black, None, true)),
        ("", (black, true, None, true), (black, None, true)),
        // review 87, S2: a lower-case letter among numbers measured with both groups alone
        // (K1241), an upper-case one in ForegroundNormal alone (K1251, K1252)
        (
            "300,x,12",
            (None, true, None, false),
            (white, negative, false),
        ),
        (
            "300,X,12",
            (white, false, None, false),
            (white, None, false),
        ),
        ("10,20", (None, true, None, false), (white, negative, false)),
        ("#ff0000", (red, false, red, false), (red, None, false)),
        ("red", (red, false, red, false), (red, None, false)),
        (
            "255,0,0,128",
            (half, false, half, false),
            (half, None, false),
        ),
    ];
    for (
        value,
        (title, unread, lone_negative, lone_invalid),
        (sub_title, sub_negative, sub_invalid),
    ) in cases
    {
        let header = format!(
            "{window}[Colors:Header]\nBackgroundNormal=41,44,48\nForegroundNormal={value}\n\
             ForegroundNegative={value}\n"
        );
        assert_eq!(
            title_bars_of(&header),
            [(rgb(41, 44, 48), title); 2],
            "{value:?}"
        );
        assert_eq!(
            read(&header),
            ([false, unread], lone_negative, [lone_invalid; 2]),
            "{value:?}"
        );
        let sub = format!(
            "{window}[Colors:Header]\nBackgroundNormal=41,44,48\nForegroundNormal=7,8,9\n\
             [Colors:Header][Inactive]\nBackgroundNormal=5,6,7\nForegroundNormal={value}\n\
             ForegroundNegative={value}\n"
        );
        assert_eq!(
            title_bars_of(&sub),
            [(rgb(41, 44, 48), rgb(7, 8, 9)), (rgb(5, 6, 7), sub_title)],
            "{value:?}"
        );
        assert_eq!(
            read(&sub),
            ([false; 2], sub_negative, [false, sub_invalid]),
            "{value:?}"
        );
    }
    // with both groups the Header group's own: an invalid text the active title black, a
    // background the active bar black, a value with a comma Window's, a colour form its colour
    let both = |background: &str, foreground: &str| {
        title_bars_of(&format!(
            "{window}[Colors:Header]\nBackgroundNormal={background}\n\
             ForegroundNormal={foreground}\n[Colors:Header][Inactive]\n\
             BackgroundNormal=5,6,7\nForegroundNormal=4,4,4\n"
        ))
    };
    let inactive = (rgb(5, 6, 7), rgb(4, 4, 4));
    assert_eq!(
        both("41,44,48", "abc"),
        [(rgb(41, 44, 48), black), inactive]
    );
    assert_eq!(both("", "7,8,9"), [(black, rgb(7, 8, 9)), inactive]);
    assert_eq!(
        both("300,x,12", "7,8,9"),
        [(rgb(32, 35, 38), rgb(7, 8, 9)), inactive]
    );
    assert_eq!(
        both("41,44,48", "#ff0000"),
        [(rgb(41, 44, 48), red), inactive]
    );
    // a missing key the Window set's
    let header = format!("{window}[Colors:Header]\nBackgroundNormal=41,44,48\n");
    assert_eq!(title_bars_of(&header), [(rgb(41, 44, 48), white); 2]);
    assert_eq!(read(&header), ([false; 2], negative, [false; 2]));
}

/// Review 86, M1: a title bar's background or text that KWin reads from a colour set and the
/// reader does not know is flagged unread, by state: under the lone Header group a value of a
/// form not measured, four numbers in `BackgroundNormal` (K1254: KWin's capture at another alpha,
/// the screen not measured), and with the inactive effects on the inactive text over such a bar,
/// whose close colour is then none; with both Header groups the subgroup's for the inactive
/// state, and an invalid background with the effects on (not measured; off, the bar black,
/// K1242), an invalid text black either way (K1251 to K1253); under the Window set the same, an
/// invalid text with the effects on unread; under `[WM]` none.
#[test]
fn a_title_bar_colour_the_reader_does_not_know_is_flagged_unread() {
    let flags = |text: &str| {
        os_colors_of(text)
            .map(|c| (c.kde_title_bar_unread, c.kde_title_text_unread))
            .unwrap_or_default()
    };
    let window = "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=252,252,252\n";
    let effects = "[ColorEffects:Inactive]\nEnable=true\n";
    let lone = |background: &str, foreground: &str| {
        flags(&format!(
            "{window}[Colors:Header]\nBackgroundNormal={background}\n\
             ForegroundNormal={foreground}\n"
        ))
    };
    assert_eq!(lone("41,44,48", "1,2,3"), ([false; 2], [false; 2]));
    assert_eq!(lone("41,44,48", "abc"), ([false; 2], [false; 2]));
    assert_eq!(lone("41,44,48", "ABC"), ([false; 2], [true; 2]));
    assert_eq!(lone("41,44,48", "#f00"), ([false; 2], [true; 2]));
    assert_eq!(lone("#f00", "1,2,3"), ([true; 2], [false; 2]));
    assert_eq!(lone("41,44,48,128", "1,2,3"), ([true; 2], [false; 2]));
    assert_eq!(lone("41,44,48", "1,2,3,128"), ([false; 2], [false; 2]));
    let translucent = format!(
        "{window}ForegroundNegative=7,8,9\n[Colors:Header]\nBackgroundNormal=41,44,48,128\n\
         ForegroundNormal=1,2,3\n"
    );
    let negative = |text: &str| os_colors_of(text).and_then(|c| c.kde_title_bar_inactive_negative);
    assert_eq!(negative(&translucent), rgb(7, 8, 9));
    let translucent = format!("{translucent}{effects}");
    assert_eq!(flags(&translucent), ([true; 2], [false, true]));
    assert_eq!(negative(&translucent), None);
    let both = |header: &str, sub: &str, more: &str| {
        flags(&format!(
            "{window}[Colors:Header]\n{header}[Colors:Header][Inactive]\n{sub}{more}"
        ))
    };
    let (header, sub) = (
        "BackgroundNormal=41,44,48\nForegroundNormal=1,2,3\n",
        "BackgroundNormal=5,6,7\nForegroundNormal=4,4,4\n",
    );
    assert_eq!(both(header, sub, ""), ([false; 2], [false; 2]));
    assert_eq!(
        both(
            header,
            "BackgroundNormal=5,6,7\nForegroundNormal=#f00\n",
            ""
        ),
        ([false; 2], [false, true])
    );
    assert_eq!(
        both(
            header,
            "BackgroundNormal=5,6,7\nForegroundNormal=#ff0000\n",
            ""
        ),
        ([false; 2], [false; 2])
    );
    assert_eq!(
        both(header, "BackgroundNormal=red\nForegroundNormal=4,4,4\n", ""),
        ([false, true], [false; 2])
    );
    let invalid = "BackgroundNormal=\nForegroundNormal=abc\n";
    assert_eq!(both(invalid, sub, ""), ([false; 2], [false; 2]));
    assert_eq!(both(invalid, sub, effects), ([true, false], [false; 2]));
    let window_set = |foreground: &str, more: &str| {
        flags(&format!(
            "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal={foreground}\n{more}"
        ))
    };
    assert_eq!(window_set("1,2,3", ""), ([false; 2], [false; 2]));
    assert_eq!(window_set("#f00", ""), ([false; 2], [true; 2]));
    assert_eq!(window_set("abc", ""), ([false; 2], [false; 2]));
    assert_eq!(window_set("abc", effects), ([false; 2], [true; 2]));
    assert_eq!(
        window_set("#f00", "[WM]\nactiveBackground=1,2,3\n"),
        ([false; 2], [false; 2])
    );
}

/// Review 86, MINOR 1, review 87, S2, and probe Q76: of the values with a comma that are no
/// colour, only the shapes measured count as a missing key, each on the keys its row read: in
/// `[Colors:Window]` two numbers ("10,20") and a lower-case letter among two numbers
/// ("300,x,12") in every key, three numbers one past 255 ("300,40,12") in BackgroundNormal
/// (K1234), an upper-case letter among numbers ("300,X,12"), three single lower-case letters
/// ("a,b,c") and five numbers ("1,2,3,4,5") in ForegroundNormal and ForegroundNegative (K1255:
/// Breeze Light's #232629 and 218,68,83); with both Header groups the first two in
/// BackgroundNormal, ForegroundNormal and ForegroundNegative (K1241), the upper-case letter and
/// three letters in ForegroundNormal (K1252, K1253), as under a lone Header group (K1251). Every
/// other shape and key is not read.
#[test]
fn only_the_comma_forms_measured_count_as_missing() {
    const BG: &str = "BackgroundNormal";
    const FG: &str = "ForegroundNormal";
    const NEG: &str = "ForegroundNegative";
    const OTHER: &str = "DecorationFocus";
    // (value, the Window keys it counts as missing in)
    let window: [(&str, &[&str]); 9] = [
        ("10,20", &[BG, FG, NEG, OTHER]),
        ("300,x,12", &[BG, FG, NEG, OTHER]),
        ("x,300,12", &[BG, FG, NEG, OTHER]),
        ("1,2,z", &[BG, FG, NEG, OTHER]),
        ("300,40,12", &[BG]),
        ("1,2,999", &[BG]),
        ("300,X,12", &[FG, NEG]),
        ("a,b,c", &[FG, NEG]),
        ("1,2,3,4,5", &[FG, NEG]),
    ];
    for (value, keys) in window {
        for key in [BG, FG, NEG, OTHER] {
            assert_eq!(
                is_measured_comma_form(WINDOW, key, value, false),
                keys.contains(&key),
                "{key} {value}"
            );
        }
    }
    for value in [
        "A,B,C",
        "a,b,C",
        "300,xy,12",
        "x,y,12",
        "1,2,3",
        "10",
        "1,2,3,4",
        "1,2,3,4,5,6",
        "1,2,3,x,5",
        "10,x",
        ",1,2",
        "1,,2",
    ] {
        for key in [BG, FG, NEG, OTHER] {
            assert!(
                !is_measured_comma_form(WINDOW, key, value, false),
                "{key} {value}"
            );
        }
    }
    // (value, the Header keys it counts as missing in with both groups, with the group alone)
    let header: [(&str, &[&str], &[&str]); 6] = [
        ("10,20", &[BG, FG, NEG], &[]),
        ("300,x,12", &[BG, FG, NEG], &[]),
        ("300,X,12", &[FG], &[FG]),
        ("a,b,c", &[FG], &[FG]),
        ("300,40,12", &[], &[]),
        ("1,2,3,4,5", &[], &[]),
    ];
    for (value, both, lone) in header {
        for key in [BG, FG, NEG, OTHER] {
            for section in [HEADER, HEADER_INACTIVE] {
                assert_eq!(
                    is_measured_comma_form(section, key, value, true),
                    both.contains(&key),
                    "{section} {key} {value}"
                );
            }
            assert_eq!(
                is_measured_comma_form(HEADER, key, value, false),
                lone.contains(&key),
                "lone {key} {value}"
            );
        }
    }
    // Review 87, S2: "a,b,c" in the Window group's BackgroundNormal is not read: no window
    // background, the title bars' unknown, not Breeze Light's #eff0f1
    let background = os_colors_of(
        "[Colors:Window]\nBackgroundNormal=a,b,c\nForegroundNormal=1,2,3\n\
         ForegroundInactive=a,b,c\n",
    )
    .unwrap_or_default();
    let surfaces = background.surfaces.unwrap_or_default();
    let window_set = surfaces.window.unwrap_or_default();
    assert_eq!(window_set.background, None);
    assert_eq!(window_set.foreground_muted, None);
    assert_eq!(surfaces.title_bar.and_then(|bar| bar.background), None);
    assert_eq!(background.kde_title_bar_unread, [true; 2]);
    let window = |value: &str| {
        os_colors_of(&format!(
            "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal={value}\n\
             ForegroundNegative={value}\n"
        ))
        .map(|c| {
            let window = c.surfaces.and_then(|s| s.window).unwrap_or_default();
            (window.foreground, c.kde_title_bar_inactive_negative)
        })
        .unwrap_or_default()
    };
    for value in ["300,x,12", "a,b,c", "300,X,12", "1,2,3,4,5"] {
        assert_eq!(
            window(value),
            (rgb(35, 38, 41), rgb(218, 68, 83)),
            "{value}"
        );
    }
    assert_eq!(window("A,B,C"), (None, None));
}

/// K1256, K1257 (probe Q76, light and dark, the effects off and on): a scheme file with the
/// Header group alone is applied as it is, no subgroup written, and KWin draws the Header group:
/// the close Header's own negative, Window's where Header lacks it, as kdeglobals with that
/// group alone gives (K1213 to K1215); with both Header groups the scheme file's is the Window
/// set's (K1249, K1250).
#[test]
fn a_scheme_file_with_the_header_group_alone_keeps_header_s_close_colour() {
    let window = "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNegative=1,2,3\n\
                  [Colors:View]\nBackgroundNormal=20,22,24\n";
    let text =
        format!("{window}[Colors:Header]\nBackgroundNormal=41,44,48\nForegroundNegative=4,5,6\n");
    let file = scheme_file(&text);
    assert_eq!(file.colors.kde_title_bar_inactive_negative, rgb(4, 5, 6));
    assert!(!file.colors.kde_title_bars_from_wm);
    assert_eq!(
        os_colors_of(&text).and_then(|c| c.kde_title_bar_inactive_negative),
        rgb(4, 5, 6)
    );
    let without = format!("{window}[Colors:Header]\nBackgroundNormal=41,44,48\n");
    assert_eq!(
        scheme_file(&without).colors.kde_title_bar_inactive_negative,
        rgb(1, 2, 3)
    );
    let both = format!("{text}[Colors:Header][Inactive]\nForegroundNegative=7,8,9\n");
    assert_eq!(
        scheme_file(&both).colors.kde_title_bar_inactive_negative,
        rgb(1, 2, 3)
    );
}

/// Review 87, M2: a scheme file without a Header group and `[WM]` whose Window background is
/// unknown to KWin (four numbers, K1254, or a form the reader does not read) with the inactive
/// effects on keeps the inactive title text unread, as kdeglobals with the same groups does:
/// Plasma writes it through the effects against that background (K1245); with the effects off
/// the text is read in both states.
#[test]
fn a_scheme_file_keeps_the_inactive_title_text_unread_over_an_unknown_bar() {
    let effects = "[ColorEffects:Inactive]\nEnable=true\n";
    for background in ["0,0,255,128", "#f00"] {
        let window = format!(
            "[Colors:Window]\nBackgroundNormal={background}\nForegroundNormal=1,2,3\n\
             ForegroundNegative=7,8,9\n"
        );
        let on = format!("{window}{effects}");
        let file = scheme_file(&on);
        assert_eq!(file.colors.kde_title_bar_unread, [true; 2], "{background}");
        assert_eq!(
            file.colors.kde_title_text_unread,
            [false, true],
            "{background}"
        );
        let read = os_colors_of(&on).unwrap_or_default();
        assert_eq!(
            read.kde_title_text_unread, file.colors.kde_title_text_unread,
            "{background}"
        );
        let off = scheme_file(&window);
        assert_eq!(off.colors.kde_title_bar_unread, [true; 2], "{background}");
        assert_eq!(off.colors.kde_title_text_unread, [false; 2], "{background}");
    }
}

/// Review 87, S1: the report channel (`SystemOverrides::diagnostics`) names a Window or Header
/// colour the reader does not read, whose value the preset stands in for where the model
/// requires one (the window text), and not one it reads in a form measured there (`#rrggbb`,
/// a name, four numbers: K1243, K1244, K1254).
#[test]
fn only_the_window_and_header_colours_not_read_are_reported() {
    let reported = |section: &str, key: &str, value: &str| {
        let text = format!(
            "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=1,2,3\n\
             [Colors:Header]\nBackgroundNormal=41,44,48\nForegroundNormal=4,5,6\n\
             [{section}]\n{key}={value}\n"
        );
        overrides_from_kdeglobals(&parsed(&text), None, None)
            .diagnostics
            .iter()
            .any(|entry| entry.message.contains(&format!("[{section}] {key}")))
    };
    for value in ["#232629", "red", "0,0,255,128"] {
        assert!(
            !reported("Colors:Window", "ForegroundNormal", value),
            "{value}"
        );
        assert!(
            !reported("Colors:Header", "BackgroundNormal", value),
            "{value}"
        );
    }
    for value in ["#f00", "ABC", "abc,def,ghi"] {
        assert!(
            reported("Colors:Window", "ForegroundNormal", value),
            "{value}"
        );
        assert!(
            reported("Colors:Header", "BackgroundNormal", value),
            "{value}"
        );
    }
    assert!(reported("Colors:View", "ForegroundNormal", "#232629"));
    // Review 88, S1: a comma form measured as a missing key is read as KDE reads it (K1234)
    assert!(!reported("Colors:Window", "BackgroundNormal", "10,20"));
}

/// Review 87, M1: a title bar background of four numbers keeps its colour with its alpha in the
/// title bar surfaces the reader states, which the client's Header colours and tools area take
/// (K1254: Kirigami's Header `backgroundColor` #800000ff active and inactive, under the lone
/// Header group, the subgroup and the Window group), and is flagged unread for KWin's bar.
#[test]
fn a_four_number_title_bar_background_keeps_its_alpha_for_the_client() {
    let translucent = Color::from_srgb8(0, 0, 255, 128);
    let window = "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=1,2,3\n";
    let header = "[Colors:Header]\nBackgroundNormal=41,44,48\nForegroundNormal=4,5,6\n";
    let sub = "[Colors:Header][Inactive]\nBackgroundNormal=5,6,7\nForegroundNormal=4,4,4\n";
    let four = "BackgroundNormal=0,0,255,128\n";
    for (text, unread) in [
        (
            format!("[Colors:Window]\n{four}ForegroundNormal=1,2,3\n"),
            [true; 2],
        ),
        (
            format!("{window}[Colors:Header]\n{four}ForegroundNormal=4,5,6\n"),
            [true; 2],
        ),
        (
            format!("{window}{header}[Colors:Header][Inactive]\n{four}ForegroundNormal=4,4,4\n"),
            [false, true],
        ),
        (
            format!("{window}[Colors:Header]\n{four}ForegroundNormal=4,5,6\n{sub}"),
            [true, false],
        ),
    ] {
        let colors = os_colors_of(&text).unwrap_or_default();
        assert_eq!(colors.kde_title_bar_unread, unread, "{text}");
        let surfaces = colors.surfaces.unwrap_or_default();
        let bars = [surfaces.title_bar, surfaces.title_bar_inactive];
        for (bar, unread) in bars.into_iter().zip(unread) {
            let background = bar.and_then(|bar| bar.background);
            if unread {
                assert_eq!(background, Some(translucent), "{text}");
            } else {
                assert_ne!(background, Some(translucent), "{text}");
            }
        }
        assert!(!colors.kde_header_inactive_background_unread, "{text}");
    }
}

/// Review 87, S1: the Header set's inactive background the client does not have as read is
/// flagged: the subgroup's invalid (K1242: the client's Kirigami property invalid) or unread, the
/// lone group's alike, a missing one the Window set's; a read one, four numbers included, not.
#[test]
fn an_inactive_header_background_the_client_does_not_have_is_flagged() {
    let flag = |text: &str| {
        os_colors_of(text)
            .unwrap_or_default()
            .kde_header_inactive_background_unread
    };
    let window = "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=1,2,3\n";
    let header = "[Colors:Header]\nBackgroundNormal=41,44,48\n";
    for (sub, unread) in [
        ("BackgroundNormal=5,6,7\n", false),
        ("BackgroundNormal=0,0,255,128\n", false),
        ("BackgroundNormal=abc\n", true),
        ("BackgroundNormal=\n", true),
        ("BackgroundNormal=#f00\n", true),
        ("ForegroundNormal=4,4,4\n", false),
    ] {
        let text = format!("{window}{header}[Colors:Header][Inactive]\n{sub}");
        assert_eq!(flag(&text), unread, "{sub}");
    }
    for (background, unread) in [("41,44,48", false), ("ABC", true), ("abc", true)] {
        let text = format!("{window}[Colors:Header]\nBackgroundNormal={background}\n");
        assert_eq!(flag(&text), unread, "{background}");
    }
    assert!(flag(&format!(
        "[Colors:Window]\nBackgroundNormal=#f00\n{header}[Colors:Header][Inactive]\n\
         ForegroundNormal=4,4,4\n"
    )));
    assert!(flag("[Colors:Window]\nBackgroundNormal=#f00\n"));
    assert!(!flag(window));
}

/// Review 88, M1, M2, MINOR 2: the Header set as the client reads it, without the Header group
/// too (the Window source and `[WM]`), is flagged where the reader does not know it: the Window
/// group's value unread, a background it lacks (the client's Breeze Light's Header colour, K1240,
/// not the Window set's the preset lays); the inactive pair the active one's without the Header group, the
/// Window group's `[Inactive]` subgroup unknown with the effects off and not read with them on
/// (probe Q73, `fxpart_<s>`, `wmnn_fx_<s>`), the inactive text unknown with the effects on where
/// the inactive background is.
#[test]
fn the_header_set_the_client_reads_is_flagged_where_unknown() {
    let flags = |text: &str| {
        let colors = os_colors_of(text).unwrap_or_default();
        (
            colors.kde_header_unread,
            [
                colors.kde_header_inactive_background_unread,
                colors.kde_header_inactive_foreground_unread,
            ],
        )
    };
    let view = "[Colors:View]\nBackgroundNormal=1,1,1\nForegroundNormal=2,2,2\n";
    let wm = "[WM]\nactiveBackground=210,230,215\ninactiveBackground=235,215,225\n";
    let effects = "[ColorEffects:Inactive]\nEnable=true\nColorEffect=2\nColorAmount=0.4\n\
                   Color=200,0,0\n";
    for source in ["", wm] {
        for (window, unread) in [
            (
                "BackgroundNormal=32,35,38\nForegroundNormal=1,2,3\n",
                [false; 2],
            ),
            (
                "BackgroundNormal=#f00\nForegroundNormal=1,2,3\n",
                [true, false],
            ),
            (
                "BackgroundNormal=32,35,38\nForegroundNormal=abc,def,ghi\n",
                [false, true],
            ),
            ("ForegroundNormal=1,2,3\n", [true, false]),
        ] {
            let text = format!("{source}{view}[Colors:Window]\n{window}");
            assert_eq!(flags(&text), (unread, unread), "{text}");
            let fx = format!("{text}{effects}");
            let [background, foreground] = unread;
            assert_eq!(
                flags(&fx),
                (unread, [background, foreground || background]),
                "{fx}"
            );
            let sub = format!("{text}[Colors:Window][Inactive]\nBackgroundNormal=215,230,205\n");
            assert_eq!(flags(&sub), (unread, [true; 2]), "{sub}");
            let sub_fx = format!("{sub}{effects}");
            assert_eq!(
                flags(&sub_fx),
                (unread, [background, foreground || background]),
                "{sub_fx}"
            );
        }
    }
}

/// Review 88, MINOR 2: with the Header group, a background it and the Window group both lack is
/// KColorScheme's default, which no row measured there: KWin's bar and the client's Header set
/// unknown; with the Window group's, known.
#[test]
fn a_header_background_both_groups_lack_is_unknown() {
    let view = "[Colors:View]\nBackgroundNormal=1,1,1\nForegroundNormal=2,2,2\n";
    let header = "[Colors:Header]\nForegroundNormal=4,5,6\n";
    let window = "[Colors:Window]\nBackgroundNormal=32,35,38\n";
    for (text, unknown) in [
        (format!("{view}{header}"), true),
        (format!("{view}{window}{header}"), false),
    ] {
        let colors = os_colors_of(&text).unwrap_or_default();
        assert_eq!(colors.kde_title_bar_unread, [unknown; 2], "{text}");
        assert_eq!(colors.kde_header_unread, [unknown, false], "{text}");
        assert_eq!(
            [
                colors.kde_header_inactive_background_unread,
                colors.kde_header_inactive_foreground_unread,
            ],
            [unknown, false],
            "{text}"
        );
    }
}

/// Review 88, S3; review 89, S1: the View set's text the reader does not read is flagged, and
/// where the file states a scheme a missing one too (KColorScheme's default View text not
/// measured); one it reads not, nor a file that states no scheme.
#[test]
fn a_view_text_the_reader_does_not_read_is_flagged() {
    let flag = |value: &str| {
        os_colors_of(&format!(
            "[Colors:Window]\nBackgroundNormal=32,35,38\n[Colors:View]\n{value}"
        ))
        .unwrap_or_default()
        .kde_view_foreground_unread
    };
    assert!(flag("ForegroundNormal=252,252\n"));
    assert!(flag("ForegroundNormal=abc\n"));
    assert!(!flag("ForegroundNormal=252,252,252\n"));
    assert!(flag("BackgroundNormal=1,1,1\n"));
    let no_scheme = os_colors_of("[KDE]\ncontrast=4\n");
    assert!(no_scheme.is_some_and(|colors| !colors.kde_view_foreground_unread));
}

/// Review 88, S2: the other global theme's scheme file reports the values it states that the
/// reader does not read, under its own source, and not the forms it reads.
#[test]
fn a_scheme_file_reports_its_unread_values() {
    let mut ini = create_kde_parser();
    read_kconfig(&mut ini, "[Colors:Window]\nBackgroundNormal=239,240,241\n");
    let mut overrides = overrides_from_kdeglobals(&ini, None, None);
    let files = LookAndFeelFiles {
        colors: Some(
            "[Colors:Window]\nBackgroundNormal=10,20\nForegroundNormal=abc,def,ghi\n\
             [Colors:View]\nForegroundNormal=#232629\n"
                .to_owned(),
        ),
        icon_theme: None,
        icon_sizes: None,
    };
    lay_scheme_files(&mut overrides, &ini, None, Some((Scheme::Dark, files)));
    let reported: Vec<&str> = overrides
        .diagnostics
        .iter()
        .filter(|entry| entry.source == "colour scheme file")
        .map(|entry| entry.message.as_str())
        .collect();
    assert_eq!(reported.len(), 2, "{reported:?}");
    assert!(reported[0].starts_with("[Colors:Window] ForegroundNormal"));
    assert!(reported[1].starts_with("[Colors:View] ForegroundNormal"));
}

/// Review 89, S3: the scheme file in use reports the values it states that the reader does not
/// read, as an explicit accent is laid into its colours, not into kdeglobals'; a value
/// kdeglobals reports too, once, under kdeglobals.
#[test]
fn the_scheme_file_in_use_reports_its_unread_values_once() {
    let mut ini = create_kde_parser();
    read_kconfig(
        &mut ini,
        "[Colors:Window]\nBackgroundNormal=239,240,241\nForegroundNormal=abc,def,ghi\n",
    );
    let mut overrides = overrides_from_kdeglobals(&ini, None, None);
    let in_use = "[Colors:Window]\nBackgroundNormal=239,240,241\nForegroundNormal=abc,def,ghi\n\
                  [Colors:View]\nForegroundNormal=#232629\n";
    lay_scheme_files(&mut overrides, &ini, Some(in_use), None);
    let sources = |key: &str| {
        overrides
            .diagnostics
            .iter()
            .filter(|entry| entry.message.starts_with(key))
            .map(|entry| entry.source)
            .collect::<Vec<_>>()
    };
    assert_eq!(sources("[Colors:Window] ForegroundNormal"), ["kdeglobals"]);
    assert_eq!(
        sources("[Colors:View] ForegroundNormal"),
        ["colour scheme file"]
    );
    // Review 90, MINOR 2: the in-use file's entry says that it applies under an explicit accent
    // alone; kdeglobals' does not
    let under_an_accent = |key: &str| {
        overrides
            .diagnostics
            .iter()
            .filter(|entry| entry.message.starts_with(key))
            .map(|entry| entry.message.contains("only under an explicit accent"))
            .collect::<Vec<_>>()
    };
    assert_eq!(under_an_accent("[Colors:Window] ForegroundNormal"), [false]);
    assert_eq!(under_an_accent("[Colors:View] ForegroundNormal"), [true]);
}

/// Review 90, MINOR 1: with the Header group, no `[Colors:Header][Inactive]` subgroup,
/// `[Colors:Window][Inactive]` and the inactive effects off, KWin's inactive title bar and
/// title take a key the Header group lacks from the same fallback as the client (not
/// measured): unknown; a key the Header group has, the active ones, and the same file with the
/// effects on or with the Header subgroup, known.
#[test]
fn an_inactive_title_bar_key_from_the_window_subgroup_is_unknown() {
    let flags = |text: &str| {
        let colors = os_colors_of(text).unwrap_or_default();
        [colors.kde_title_bar_unread, colors.kde_title_text_unread]
    };
    let sets = "[Colors:View]\nBackgroundNormal=1,1,1\nForegroundNormal=2,2,2\n\
                [Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=1,2,3\n";
    let sub = "[Colors:Window][Inactive]\nBackgroundNormal=215,230,205\n";
    let effects = "[ColorEffects:Inactive]\nEnable=true\nColorEffect=2\nColorAmount=0.4\n\
                   Color=200,0,0\n";
    let header_sub = "[Colors:Header][Inactive]\nForegroundNormal=7,8,9\n";
    let no_background = "[Colors:Header]\nForegroundNormal=4,5,6\n";
    let no_text = "[Colors:Header]\nBackgroundNormal=41,44,48\n";
    assert_eq!(
        flags(&format!("{sets}{sub}{no_background}")),
        [[false, true], [false; 2]]
    );
    assert_eq!(
        flags(&format!("{sets}{sub}{no_text}")),
        [[false; 2], [false, true]]
    );
    for known in [
        format!("{sets}{no_background}"),
        format!("{sets}{sub}{effects}{no_background}"),
        format!("{sets}{sub}{no_background}{header_sub}"),
    ] {
        assert_eq!(flags(&known), [[false; 2]; 2], "{known}");
    }
}

/// The known open case of review 89: without a scheme, `[WM]`'s inactive title bar colours,
/// which the inactive Header set takes there and the client does not read for it (probe Q73),
/// unknown in the Inactive Header set, each where `[WM]` states it.
#[test]
fn wm_colours_without_a_scheme_are_unknown_in_the_inactive_header_set() {
    let flags = |text: &str| {
        let colors = os_colors_of(text).unwrap_or_default();
        [
            colors.kde_header_inactive_background_unread,
            colors.kde_header_inactive_foreground_unread,
        ]
    };
    let both = "inactiveBackground=235,215,225\ninactiveForeground=10,20,30\n";
    assert_eq!(flags(&format!("[WM]\n{both}")), [true; 2]);
    assert_eq!(
        flags("[WM]\ninactiveBackground=235,215,225\n"),
        [true, false]
    );
    assert_eq!(flags("[WM]\nactiveBackground=210,230,215\n"), [false; 2]);
    // Review 91, M1: with the inactive effects on, which `[WM]`'s title bars do not take, both
    // unknown, whatever `[WM]` states
    let effects = "[ColorEffects:Inactive]\nEnable=true\nColorEffect=2\nColorAmount=0.4\n\
                   Color=200,0,0\n";
    for wm in [
        "activeBackground=210,230,215\n",
        "inactiveForeground=10,20,30\n",
    ] {
        assert_eq!(flags(&format!("[WM]\n{wm}{effects}")), [true; 2], "{wm}");
    }
    // with a scheme the client's Header set is the Window set's (Q73), known
    assert_eq!(
        flags(&format!(
            "[WM]\n{both}[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=1,2,3\n"
        )),
        [false; 2]
    );
}

/// Review 89, MINOR 1: a scheme file reports only the values that reach the colours: with both
/// Header groups and no `TintFactor`, Plasma writes the Window keys over
/// `[Colors:Header][Inactive]`, whose own values are not reported, nor the Window values written
/// there, which the Window group reports; a `TintFactor` keeping and reporting them; without a
/// Header group and without `[WM]`, `[Colors:Window][Inactive]`, which is not read, is not
/// reported, kdeglobals reporting it.
#[test]
fn a_scheme_file_reports_only_values_that_reach_the_colours() {
    let reported = |text: &str, key: &str| {
        let (_, reports) = read_scheme_file(text);
        reports.iter().any(|entry| entry.message.starts_with(key))
    };
    let header_inactive = "[Colors:Header][Inactive] BackgroundNormal";
    let both = "[Colors:Window]\nBackgroundNormal=1,2,3,4,5\n\
                [Colors:Header]\nBackgroundNormal=41,44,48\n\
                [Colors:Header][Inactive]\nBackgroundNormal=1,2,3,4,6\n";
    assert!(reported(both, "[Colors:Window] BackgroundNormal"));
    assert!(!reported(both, header_inactive));
    let tinted = format!("{both}[General]\nTintFactor=0.2\n");
    assert!(reported(
        &tinted,
        "[Colors:Header][Inactive] BackgroundNormal \"1,2,3,4,6\""
    ));
    let window_inactive = "[Colors:Window][Inactive] BackgroundNormal";
    let window = "[Colors:Window]\nBackgroundNormal=32,35,38\n\
                  [Colors:Window][Inactive]\nBackgroundNormal=1,2,3,4,5\n";
    assert!(!reported(window, window_inactive));
    let kdeglobals = overrides_from_kdeglobals(&parsed(window), None, None);
    assert!(
        kdeglobals
            .diagnostics
            .iter()
            .any(|entry| entry.message.starts_with(window_inactive))
    );
}

/// Review 89, MINOR 4: with the Header group and without its `[Inactive]` subgroup, a key the
/// Header group lacks is the Window set's; with `[Colors:Window][Inactive]` and the inactive
/// effects off, which Window group the client reads then was not measured: that inactive Header
/// key unknown, a key the Header group has known; without the Window subgroup, with the effects
/// on or with the Header subgroup, known.
#[test]
fn an_inactive_header_key_from_the_window_subgroup_is_unknown() {
    let flags = |text: &str| {
        let colors = os_colors_of(text).unwrap_or_default();
        [
            colors.kde_header_inactive_background_unread,
            colors.kde_header_inactive_foreground_unread,
        ]
    };
    let sets = "[Colors:View]\nBackgroundNormal=1,1,1\nForegroundNormal=2,2,2\n\
                [Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=1,2,3\n";
    let sub = "[Colors:Window][Inactive]\nBackgroundNormal=215,230,205\n";
    let effects = "[ColorEffects:Inactive]\nEnable=true\nColorEffect=2\nColorAmount=0.4\n\
                   Color=200,0,0\n";
    let header_sub = "[Colors:Header][Inactive]\nBackgroundNormal=7,8,9\nForegroundNormal=1,1,1\n";
    for (header, unread) in [
        (
            "BackgroundNormal=41,44,48\nForegroundNormal=4,5,6\n",
            [false; 2],
        ),
        ("ForegroundNormal=4,5,6\n", [true, false]),
        ("BackgroundNormal=41,44,48\n", [false, true]),
    ] {
        let text = format!("{sets}[Colors:Header]\n{header}");
        assert_eq!(flags(&text), [false; 2], "{text}");
        let with_sub = format!("{text}{sub}");
        assert_eq!(flags(&with_sub), unread, "{with_sub}");
        assert_eq!(
            flags(&format!("{with_sub}{effects}")),
            [false; 2],
            "{with_sub}"
        );
        assert_eq!(
            flags(&format!("{with_sub}{header_sub}")),
            [false; 2],
            "{with_sub}"
        );
    }
}

/// K1245 (probe Q74, light and dark, the effects off and on): Q74's schemes without a Header
/// group, `[WM]` and Window's ForegroundNegative, read as a scheme file, give the title bars
/// `plasma-apply-colorscheme` wrote into `[WM]` for them, each within 1, and the 237,21,2 KWin
/// drew; read from what the tool wrote, the same.
#[test]
fn a_scheme_file_s_title_bars_are_what_plasma_writes_into_wm()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/kde-q74");
    let near = |got: Option<Color>, want: [u8; 3], at: &str| {
        let got = got.map(Color::to_srgb8).unwrap_or_default();
        for (got, want) in got.iter().zip(want) {
            assert!(got.abs_diff(want) <= 1, "{at}: {got} {want}");
        }
    };
    for (scheme, written) in [
        ("Q74NoNegOffLight", "apply_off_light"),
        ("Q74NoNegOnLight", "apply_on_light"),
        ("Q74NoNegOffDark", "apply_off_dark"),
        ("Q74NoNegOnDark", "apply_on_dark"),
    ] {
        let file = scheme_file(&std::fs::read_to_string(
            dir.join(format!("{scheme}.colors")),
        )?);
        let text = std::fs::read_to_string(dir.join(format!("{written}.kdeglobals")))?;
        let applied = parsed(&text);
        let wm = |key: &str| {
            crate::kde::parse_rgb(&applied.get("WM", key).unwrap_or_default())
                .map(|c| [c.r, c.g, c.b])
                .unwrap_or_default()
        };
        let bars = file.colors.surfaces.clone().unwrap_or_default();
        let [active, inactive] =
            [bars.title_bar, bars.title_bar_inactive].map(Option::unwrap_or_default);
        near(active.background, wm("activeBackground"), scheme);
        near(active.foreground, wm("activeForeground"), scheme);
        near(inactive.background, wm("inactiveBackground"), scheme);
        near(inactive.foreground, wm("inactiveForeground"), scheme);
        assert_eq!(
            file.colors.kde_title_bar_inactive_negative,
            rgb(237, 21, 2),
            "{scheme}"
        );
        assert_eq!(
            os_colors_of(&text).and_then(|c| c.kde_title_bar_inactive_negative),
            rgb(237, 21, 2),
            "{written}"
        );
    }
    Ok(())
}

/// K1249, K1250 (probe Q75, light and dark, the effects off and on): Q75's schemes with both
/// Header groups, Header's ForegroundNegative there (`HNeg`), not in Header (`HNn`), in no group
/// (`HNnW`), read as a scheme file, give the title bars and the close colour of what
/// `plasma-apply-colorscheme` wrote for them (`[Colors:Header][Inactive]` Window's, `[WM]` not
/// drawn), which `q75_s_title_bars_take_what_kwin_draws` checks against KWin: Window's negative,
/// 218,68,83 where no group has one, never 237,21,2.
#[test]
fn a_scheme_file_with_header_groups_is_what_plasma_writes() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/kde-q75");
    for (scheme, written) in [("HNeg", "hneg"), ("HNn", "hnn"), ("HNnW", "hnnw")] {
        for (effects, on) in [("Off", "off"), ("On", "on")] {
            for (scheme_name, name) in [("Light", "light"), ("Dark", "dark")] {
                let scheme = format!("Q75{scheme}{effects}{scheme_name}");
                let written = format!("apply_{written}_{on}_{name}");
                let file = scheme_file(&std::fs::read_to_string(
                    dir.join(format!("{scheme}.colors")),
                )?);
                let applied = os_colors_of(&std::fs::read_to_string(
                    dir.join(format!("{written}.kdeglobals")),
                )?)
                .unwrap_or_default();
                let bars = |colors: &OsColors| {
                    let surfaces = colors.surfaces.clone().unwrap_or_default();
                    (surfaces.title_bar, surfaces.title_bar_inactive)
                };
                assert_eq!(bars(&file.colors), bars(&applied), "{scheme}");
                assert_eq!(
                    file.colors.kde_title_bar_inactive_negative,
                    applied.kde_title_bar_inactive_negative,
                    "{scheme}"
                );
                let negative = if scheme.contains("HNnW") {
                    rgb(218, 68, 83)
                } else {
                    rgb(30, 140, 200)
                };
                assert_eq!(
                    file.colors.kde_title_bar_inactive_negative, negative,
                    "{scheme}"
                );
                assert!(!file.colors.kde_title_bars_from_wm, "{scheme}");
            }
        }
    }
    Ok(())
}

/// Review 85, S2, as probe Q74 measured it: a scheme file without a Header group and without
/// `[WM]`, for which `plasma-apply-colorscheme` writes `[WM]` from the Window set and no
/// negative (K1245): the close negative as under `[WM]`, the `[Colors:Window]` key as written,
/// a `[Colors:Window][Inactive]` subgroup's and the inactive effects changing nothing (K1152,
/// K1191); 237,21,2 where the key is missing, a value with a comma in a form measured too
/// (K1234, K1236); none where it is invalid or not read.
#[test]
fn a_scheme_file_without_wm_takes_the_window_negative_as_written() {
    let negative = |text: &str| {
        scheme_file(&format!(
            "[Colors:Window]\nBackgroundNormal=32,35,38\n{text}\
             [Colors:View]\nBackgroundNormal=20,22,24\n"
        ))
        .colors
        .kde_title_bar_inactive_negative
    };
    let effects = "[ColorEffects:Inactive]\nEnable=true\n";
    let sub = "[Colors:Window][Inactive]\nForegroundNegative=4,5,6\n";
    let wm = rgb(237, 21, 2);
    assert_eq!(negative(""), wm);
    assert_eq!(negative(effects), wm);
    assert_eq!(negative(sub), wm);
    assert_eq!(negative("ForegroundNegative=300,x,12\n"), wm);
    for value in ["", "abc", "#f00"] {
        assert_eq!(
            negative(&format!("ForegroundNegative={value}\n")),
            None,
            "{value:?}"
        );
    }
    let key = "ForegroundNegative=1,2,3\n";
    for text in [
        key.to_owned(),
        format!("{key}{effects}"),
        format!("{key}{sub}"),
    ] {
        assert_eq!(negative(&text), rgb(1, 2, 3), "{text}");
    }
}

/// K1231 (probe Q73, the client): a key the Window group lacks is the client's default, each of
/// the keys the reader reads from the Window set: the status colours, BackgroundAlternate,
/// ForegroundInactive, DecorationFocus Breeze Light's or both Breezes', DecorationHover
/// 147,206,233; the file's own keys where written (`dist`); the defaults without a Window group
/// too (K1239, K1240).
#[test]
fn missing_window_keys_are_the_client_s_defaults() -> TestResult {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/kde-q73");
    let read = |name: &str| -> Result<OsColors, Box<dyn std::error::Error>> {
        let text = std::fs::read_to_string(dir.join(format!("{name}.kdeglobals")))?;
        os_colors_of(&text).ok_or_else(|| format!("{name}: no colours").into())
    };
    let keys = |c: &OsColors| {
        (
            c.status,
            c.kde_window_alternate_background,
            c.kde_window_decoration_focus,
            c.kde_window_decoration_hover,
            c.surfaces
                .as_ref()
                .and_then(|s| s.window)
                .and_then(|w| w.foreground_muted),
        )
    };
    let defaults = (
        Some([
            rgb(218, 68, 83),
            rgb(246, 116, 0),
            rgb(39, 174, 96),
            rgb(61, 174, 233),
        ]),
        rgb(227, 229, 231),
        rgb(61, 174, 233),
        rgb(147, 206, 233),
        rgb(112, 125, 138),
    );
    let written = (
        Some([
            rgb(40, 170, 170),
            rgb(120, 60, 20),
            rgb(20, 120, 60),
            rgb(40, 40, 170),
        ]),
        rgb(170, 40, 40),
        rgb(60, 20, 120),
        rgb(120, 20, 60),
        rgb(40, 170, 40),
    );
    for scheme in ["light", "dark"] {
        assert_eq!(
            keys(&read(&format!("miss10_{scheme}"))?),
            defaults,
            "{scheme}"
        );
        assert_eq!(keys(&read(&format!("dist_{scheme}"))?), written, "{scheme}");
    }
    // without a Window group, in a file that states a scheme, the same (K1239, K1240, probe Q74)
    assert_eq!(
        os_colors_of("[Colors:View]\nBackgroundNormal=20,22,24\n").map(|c| keys(&c)),
        Some(defaults)
    );
    Ok(())
}

/// K1152: `[Colors:Header] ForegroundNegative`, read where the file has no
/// `[Colors:Header][Inactive]`, is reported where it does not read, and not where the subgroup
/// is there.
#[test]
fn the_header_group_s_negative_text_is_reported_where_it_is_read() {
    let reported = |content: &str| {
        overrides_from_kdeglobals(&parsed(content), None, None)
            .diagnostics
            .into_iter()
            .map(|entry| entry.message)
            .collect::<Vec<_>>()
    };
    let header = "[Colors:Header]\nForegroundNegative=no colour\n";
    assert_eq!(
        reported(header),
        [
            "[Colors:Header] ForegroundNegative \"no colour\" is not a colour the reader reads \
             (red, green and blue, each 0 to 255, comma-separated); it is not read"
        ]
    );
    assert_eq!(
        reported(&format!(
            "{header}[Colors:Header][Inactive]\nForegroundNegative=7,8,9\n"
        )),
        Vec::<String>::new()
    );
}

/// Core round 78: `kcmfonts` `[General] forceFontDPI` is read as written, trimmed.
#[test]
fn a_forced_font_dpi_is_read_as_written() {
    let read = |content: &str| forced_font_dpi(&parsed(content));
    assert_eq!(
        read("[General]\nforceFontDPI= 120 \n").as_deref(),
        Some("120")
    );
    assert_eq!(read("[General]\nforceFontDPI=96\n").as_deref(), Some("96"));
    assert_eq!(read("[General]\nforceFontDPIWayland=120\n"), None);
    assert_eq!(read(""), None);
}

/// kde-more.md K1291: `kcminputrc`'s `[Mouse]` states the pointer, its theme and its size each by
/// itself, and the resolved theme takes them over the preset's own.
#[test]
fn the_pointer_is_the_one_kcminputrc_states() {
    let read = |content: &str| {
        let mut overrides = SystemOverrides::default();
        pointer(&parsed(content), &mut overrides);
        overrides
    };
    let both = read(include_str!("../../../tests/fixtures/kde-kcminputrc.ini"));
    assert_eq!(both.cursor_theme.as_deref(), Some("Bibata-Modern-Ice"));
    assert_eq!(both.cursor_size_px, Some(36.0));
    assert!(both.diagnostics.is_empty(), "{:?}", both.diagnostics);
    let layout = crate::Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(both)
        .resolve(&ThemeContext::light())
        .layout;
    assert_eq!(layout.cursor_theme.as_deref(), Some("Bibata-Modern-Ice"));
    assert_eq!(layout.cursor_size_px, Some(36.0));
    let theme = read("[Mouse]\ncursorTheme=breeze_cursors\n");
    assert_eq!(theme.cursor_theme.as_deref(), Some("breeze_cursors"));
    assert_eq!(theme.cursor_size_px, None);
    let size = read("[Mouse]\ncursorSize= 48 \n");
    assert_eq!(size.cursor_theme, None);
    assert_eq!(size.cursor_size_px, Some(48.0));
    let neither = read("[Keyboard]\nNumLock=0\n");
    assert_eq!(neither.cursor_theme, None);
    assert_eq!(neither.cursor_size_px, None);
    assert!(neither.diagnostics.is_empty());
}

/// kde-more.md K1291: a pointer's theme without a name and a size that is no whole number above 0
/// state nothing and are reported.
#[test]
fn a_pointer_kcminputrc_does_not_name_is_reported() {
    for (content, key) in [
        ("[Mouse]\ncursorTheme=\n", "cursorTheme"),
        ("[Mouse]\ncursorSize=0\n", "cursorSize"),
        ("[Mouse]\ncursorSize=-24\n", "cursorSize"),
        ("[Mouse]\ncursorSize=24px\n", "cursorSize"),
        ("[Mouse]\ncursorSize=2147483648\n", "cursorSize"),
    ] {
        let mut overrides = SystemOverrides::default();
        pointer(&parsed(content), &mut overrides);
        assert_eq!(overrides.cursor_theme, None, "{content:?}");
        assert_eq!(overrides.cursor_size_px, None, "{content:?}");
        let [report] = overrides.diagnostics.as_slice() else {
            panic!("{content:?}: {:?}", overrides.diagnostics);
        };
        assert!(report.message.contains(key), "{report:?}");
    }
}

/// Review 77, S4: a face is counted emboldened where a bold request (700 or more) meets a face
/// lighter than bold, and the title font's face is fontconfig's substitute's where the family
/// has none.
#[test]
fn the_title_font_s_face_is_its_own_or_its_substitute_s_and_counted_emboldened_as_asked() {
    for (asked, own, want) in [
        (400, 400, false),
        (700, 400, true),
        (700, 699, true),
        (700, 700, false),
        (900, 700, false),
        (699, 400, false),
        (400, 700, false),
    ] {
        assert_eq!(emboldened(asked, own), want, "{asked} {own}");
    }
    let find = |family: &str| (family == "Noto Sans").then(|| family.to_owned());
    let substitute = |family: &str| (family == "Helvetica").then(|| "Noto Sans".to_owned());
    assert_eq!(
        face_or_substitute("Noto Sans", &find, &substitute).as_deref(),
        Some("Noto Sans")
    );
    assert_eq!(
        face_or_substitute("Helvetica", &find, &substitute).as_deref(),
        Some("Noto Sans")
    );
    assert_eq!(face_or_substitute("Courier", &find, &substitute), None);
}

/// The builder lays the font rendering the reader read over the preset's,
/// which states its coverage alone; no setting changes that one.
#[test]
fn the_theme_renders_text_as_the_fixture_says() {
    let coverage = Some(crate::typography::TextCoverage::Linear);
    let snapshot = snapshot_from_kdeglobals(&parsed(FONT_RENDERING), None, None);
    let theme = crate::preset::Theme::preset(snapshot.preset)
        .with_system_overrides(snapshot.overrides.clone())
        .resolve(&snapshot.context);
    assert_eq!(
        Some(theme.typography.rendering),
        snapshot
            .overrides
            .text_rendering
            .map(|read| TextRendering { coverage, ..read })
    );
    let preset = crate::preset::Theme::preset(Preset::KdeBreeze).resolve(&snapshot.context);
    assert_eq!(
        preset.typography.rendering,
        TextRendering::new(None, None, None, None, coverage)
    );
}

/// The colours of the file `content` for its scheme.
fn os_colors_of(content: &str) -> Option<OsColors> {
    overrides_from_kdeglobals(&parsed(content), None, None)
        .color_schemes
        .first()
        .map(|(_, colors)| colors.clone())
}

/// The active and the inactive title bar's background and foreground `content` states.
fn title_bars_of(content: &str) -> [(Option<Color>, Option<Color>); 2] {
    let surfaces = os_colors_of(content)
        .and_then(|c| c.surfaces)
        .unwrap_or_default();
    [surfaces.title_bar, surfaces.title_bar_inactive].map(|bar| {
        let bar = bar.unwrap_or_default();
        (bar.background, bar.foreground)
    })
}

/// K1227 (probe Q70): a Window group without BackgroundNormal and ForegroundNormal, in a dark
/// file, gives the client's Window and WindowText Breeze Light's #eff0f1 and #232629; a key
/// stated is kept; no Window group, no window colour.
#[test]
fn a_missing_window_key_is_breeze_light_s() {
    let window = |content: &str| {
        os_colors_of(content)
            .and_then(|c| c.surfaces)
            .and_then(|s| s.window)
            .map(|s| (s.background, s.foreground, s.foreground_muted))
    };
    let view = "[Colors:View]\nBackgroundNormal=20,22,24\n";
    assert_eq!(
        window(&format!(
            "[Colors:Window]\nForegroundInactive=1,2,3\n{view}"
        )),
        Some((rgb(239, 240, 241), rgb(35, 38, 41), rgb(1, 2, 3)))
    );
    // K1231 (probe Q73): a missing ForegroundInactive the client's #707d8a
    let muted = rgb(112, 125, 138);
    assert_eq!(
        window(&format!(
            "[Colors:Window]\nBackgroundNormal=32,35,38\n{view}"
        )),
        Some((rgb(32, 35, 38), rgb(35, 38, 41), muted))
    );
    // K1234: a value with a comma that is no colour counts as missing (reported); K1235: an
    // empty or a word value is an invalid colour, none
    assert_eq!(
        window(&format!("[Colors:Window]\nBackgroundNormal=1,2\n{view}")),
        Some((rgb(239, 240, 241), rgb(35, 38, 41), muted))
    );
    assert_eq!(
        window(&format!("[Colors:Window]\nBackgroundNormal=abc\n{view}")),
        Some((None, rgb(35, 38, 41), muted))
    );
    // K1239, K1240 (probe Q74): no Window group, Breeze Light's in a file that states a scheme
    assert_eq!(
        window(view),
        Some((rgb(239, 240, 241), rgb(35, 38, 41), muted))
    );
}

/// kde.md R1: where the file has a `[Colors:Header]` group the title bars are the Header set's
/// (kwin decorationpalette.cpp, `update`), the inactive one from `[Colors:Header][Inactive]`, a
/// key the subgroup lacks the Window set's, then KColorScheme's default; `[WM]` is not read.
#[test]
fn the_title_bars_are_the_header_set_s_where_there_is_one() {
    let wm = "[WM]\nactiveBackground=1,2,3\nactiveForeground=4,5,6\n\
              inactiveBackground=7,8,9\ninactiveForeground=10,11,12\n";
    let header = "[Colors:Header]\nBackgroundNormal=20,30,40\nForegroundNormal=200,210,220\n";
    let inactive = "[Colors:Header][Inactive]\nBackgroundNormal=50,60,70\n";
    let window = "[Colors:Window]\nBackgroundNormal=90,91,92\nForegroundNormal=93,94,95\n";
    let active = (rgb(20, 30, 40), rgb(200, 210, 220));
    // Without the subgroup the inactive title bar is the active one.
    assert_eq!(title_bars_of(&format!("{wm}{header}")), [active, active]);
    // The subgroup's key, and for the key it lacks the Window set's, not the active Header's.
    assert_eq!(
        title_bars_of(&format!("{wm}{header}{inactive}{window}")),
        [active, (rgb(50, 60, 70), rgb(93, 94, 95))]
    );
    // Neither the subgroup nor the Window set states it: KColorScheme's Header default.
    assert_eq!(
        title_bars_of(&format!("{header}{inactive}")),
        [active, (rgb(50, 60, 70), rgb(35, 38, 41))]
    );
    // A Header group without the keys: the Window set's.
    assert_eq!(
        title_bars_of(&format!(
            "[Colors:Header]\nBackgroundAlternate=1,1,1\n{window}"
        )),
        [(rgb(90, 91, 92), rgb(93, 94, 95)); 2]
    );
}

/// kde.md R1: a scheme without a Header group keeps `[WM]`'s four keys, which KWin takes through
/// no inactive effect.
#[test]
fn a_scheme_without_a_header_group_keeps_wm() {
    let wm = "[WM]\nactiveBackground=1,2,3\nactiveForeground=4,5,6\n\
              inactiveBackground=7,8,9\ninactiveForeground=10,11,12\n";
    let window = "[Colors:Window]\nBackgroundNormal=90,91,92\nForegroundNormal=93,94,95\n";
    assert_eq!(
        title_bars_of(&format!("{wm}{window}")),
        [
            (rgb(1, 2, 3), rgb(4, 5, 6)),
            (rgb(7, 8, 9), rgb(10, 11, 12))
        ]
    );
    assert_eq!(
        title_bars_of("[WM]\nactiveBackground=1,2,3\n")[1],
        (None, None)
    );
    let from_wm = |content: &str| os_colors_of(content).map(|c| c.kde_title_bars_from_wm);
    assert_eq!(from_wm(&format!("{wm}{window}")), Some(true));
    assert_eq!(
        from_wm(&format!("{wm}[Colors:Header]\nBackgroundNormal=20,30,40\n")),
        Some(false)
    );
    assert_eq!(from_wm(window), Some(false));
    let no_header = |content: &str| os_colors_of(content).map(|c| c.kde_no_header_group);
    assert_eq!(no_header(&format!("{wm}{window}")), Some(true));
    assert_eq!(no_header(window), Some(true));
    // Review 90, S2: a file that states no scheme keeps the preset's Header group
    assert_eq!(no_header("[KDE]\ncontrast=4\n"), Some(false));
    assert_eq!(no_header(wm), Some(false));
    assert_eq!(
        no_header(&format!(
            "{window}[Colors:Header][Inactive]\nBackgroundNormal=20,30,40\n"
        )),
        Some(false)
    );
    assert_eq!(
        no_header(&format!("{wm}[Colors:Header]\nBackgroundNormal=20,30,40\n")),
        Some(false)
    );
}

/// kde.md R1: a scheme with neither a Header group nor `[WM]` has the Window set's title bars in
/// both states, the inactive one from `[Colors:Window][Inactive]` where the file has it, a key
/// the subgroup lacks KColorScheme's Window default (kwin decorationpalette.cpp,
/// `DecorationPalette::update`; kcolorscheme.cpp `initFromConfig`).
#[test]
fn without_a_header_group_or_wm_the_title_bars_are_the_window_set_s() {
    let window = "[Colors:Window]\nBackgroundNormal=90,91,92\nForegroundNormal=93,94,95\n";
    let active = (rgb(90, 91, 92), rgb(93, 94, 95));
    assert_eq!(title_bars_of(window), [active, active]);
    assert_eq!(
        title_bars_of(&format!(
            "{window}[Colors:Window][Inactive]\nBackgroundNormal=60,61,62\n"
        )),
        [active, (rgb(60, 61, 62), rgb(35, 38, 41))]
    );
    // An empty `[WM]` is no group: KConfig counts a group by its keys.
    assert_eq!(title_bars_of(&format!("[WM]\n{window}")), [active, active]);
}

/// A KConfig boolean is true for every value but `false`, `no`, `off` and `0` in any case, an
/// empty value included (kconfiggroup.cpp `convertToQVariant` at kconfig v6.33.0): `Enable=`
/// turns the Inactive effects on, and `ChangeSelectionColor=` changes the selection beside
/// `Enable=false`.
#[test]
fn a_kconfig_boolean_is_false_only_for_its_four_negative_words() -> TestResult {
    let effects = |content: &str| {
        color_effects(&parsed(content)).ok_or_else(|| format!("no effects in {content:?}"))
    };
    let enabled = |value: &str| -> Result<bool, String> {
        effects(&format!("[ColorEffects:Inactive]\nEnable={value}\n"))?
            .inactive
            .map(|inactive| inactive.enabled)
            .ok_or_else(|| format!("no Inactive group for {value:?}"))
    };
    for value in ["", "true", "Yes", "ON", "1", "anything"] {
        assert!(enabled(value)?, "{value:?}");
    }
    for value in ["false", "FALSE", "No", "off", "0", " false "] {
        assert!(!enabled(value)?, "{value:?}");
    }
    let both = effects("[ColorEffects:Inactive]\nEnable=false\nChangeSelectionColor=\n")?;
    assert!(both.change_selection_color);
    assert_eq!(both.inactive.map(|inactive| inactive.enabled), Some(false));
    let off = effects("[ColorEffects:Inactive]\nEnable=\nChangeSelectionColor=off\n")?;
    assert!(!off.change_selection_color);
    Ok(())
}

/// KConfig counts a group by its keys and its subgroups' keys: an empty `[Colors:Header]` is no
/// group, a Header with only its `[Inactive]` subgroup is one (kconfig.cpp
/// `KConfigPrivate::hasNonDeletedEntries`).
#[test]
fn a_group_is_there_where_it_or_a_subgroup_has_a_key() {
    let wm = "[WM]\nactiveBackground=1,2,3\n";
    assert_eq!(
        title_bars_of(&format!("[Colors:Header]\n{wm}"))[0],
        (rgb(1, 2, 3), None)
    );
    let only_inactive = "[Colors:Header][Inactive]\nBackgroundNormal=50,60,70\n";
    assert_eq!(
        title_bars_of(&format!("{only_inactive}{wm}")),
        [
            (rgb(222, 224, 226), rgb(35, 38, 41)),
            (rgb(50, 60, 70), rgb(35, 38, 41))
        ]
    );
}

/// kde.md R3, R5, backlog 604: both `[ColorEffects:*]` groups are read, each key where stated,
/// else KColorScheme's default for the group; an effect number no member has is `None`; a
/// disabled group with `Enable=false` applies none; a group the file lacks is `None`.
#[test]
fn both_colour_effect_groups_are_read_with_kcolorscheme_s_defaults() {
    let effects = |content: &str| os_colors_of(content).and_then(|c| c.kde_effects);
    let grey = |v: u8| Color::from_srgb8(v, v, v, u8::MAX);
    // A full group, every key stated.
    let full = effects(
        "[ColorEffects:Inactive]\nEnable=true\nIntensityEffect=1\nIntensityAmount=0.1\n\
         ColorEffect=1\nColorAmount=0.5\nColor=1,2,3\nContrastEffect=1\nContrastAmount=0.2\n\
         ChangeSelectionColor=false\n",
    );
    assert_eq!(
        full,
        Some(KdeColorEffects::new(
            Some(KdeStateEffects::new(
                true,
                KdeIntensityEffect::Shade,
                0.1,
                KdeColorEffect::Desaturate,
                0.5,
                Color::from_srgb8(1, 2, 3, u8::MAX),
                KdeContrastEffect::Fade,
                0.2,
            )),
            None,
            false,
        ))
    );
    // Missing keys: KColorScheme's defaults of each group.
    let defaults = effects("[ColorEffects:Inactive]\nColor=x\n[ColorEffects:Disabled]\nColor=\n");
    assert_eq!(
        defaults,
        Some(KdeColorEffects::new(
            Some(KdeStateEffects::new(
                false,
                KdeIntensityEffect::None,
                0.0,
                KdeColorEffect::Desaturate,
                -0.9,
                Color::from_srgb8(112, 111, 110, u8::MAX),
                KdeContrastEffect::Tint,
                0.25,
            )),
            Some(KdeStateEffects::new(
                true,
                KdeIntensityEffect::Darken,
                0.1,
                KdeColorEffect::None,
                0.0,
                grey(56),
                KdeContrastEffect::Fade,
                0.65,
            )),
            true,
        ))
    );
    // A disabled group switched off applies no effect; its amounts stay as read.
    let off = effects("[ColorEffects:Disabled]\nEnable=false\nIntensityAmount=0.3\n")
        .and_then(|e| e.disabled);
    assert_eq!(
        off,
        Some(KdeStateEffects::new(
            false,
            KdeIntensityEffect::None,
            0.3,
            KdeColorEffect::None,
            0.0,
            grey(56),
            KdeContrastEffect::None,
            0.65,
        ))
    );
    // An effect number no member has: the `None` member.
    let seven =
        effects("[ColorEffects:Disabled]\nIntensityEffect=7\nColorEffect=7\nContrastEffect=7\n")
            .and_then(|e| e.disabled);
    assert_eq!(
        seven.map(|e| (e.intensity, e.color, e.contrast)),
        Some((
            KdeIntensityEffect::None,
            KdeColorEffect::None,
            KdeContrastEffect::None
        ))
    );
    assert_eq!(effects("[Colors:Window]\nBackgroundNormal=1,2,3\n"), None);
}

/// kde.md D39 and kde-more.md K21, K24: the Button set's DecorationHover, the Window set's
/// BackgroundAlternate and its two decorations are read, each where stated.
#[test]
fn the_button_set_s_hover_and_the_window_s_alternate_are_read() {
    let c = os_colors_of(
        "[Colors:Button]\nDecorationHover=1,2,3\n\
         [Colors:Window]\nBackgroundAlternate=4,5,6\nDecorationFocus=7,8,9\nDecorationHover=10,11,12\n",
    );
    let c = c.unwrap_or_default();
    assert_eq!(c.kde_button_decoration_hover, rgb(1, 2, 3));
    assert_eq!(c.kde_window_alternate_background, rgb(4, 5, 6));
    assert_eq!(c.kde_window_decoration_focus, rgb(7, 8, 9));
    assert_eq!(c.kde_window_decoration_hover, rgb(10, 11, 12));
    let none = os_colors_of("[Colors:Window]\nBackgroundNormal=1,2,3\n").unwrap_or_default();
    assert_eq!(none.kde_button_decoration_hover, None);
    // K1231 (probe Q73): a Window group without the key, the client's default
    assert_eq!(none.kde_window_alternate_background, rgb(227, 229, 231));
    // K1240 (probe Q74): a file with colour groups but no Window group, the same
    let none = os_colors_of("[Colors:Button]\nBackgroundNormal=1,2,3\n").unwrap_or_default();
    assert_eq!(none.kde_window_alternate_background, rgb(227, 229, 231));
}

const BREEZE_LIGHT_COLORS: &str = include_str!("../../../tests/fixtures/kde/BreezeLight.colors");
const BREEZE_DARK_COLORS: &str = include_str!("../../../tests/fixtures/kde/BreezeDark.colors");

/// S §3.2, test 1: Breeze's own colour schemes read as a kdeglobals file give the preset: every
/// colour the builder derives from a scheme is, on Breeze's, its constant (the theme's name is
/// the file's, which states none).
#[test]
fn breeze_s_own_scheme_through_the_reader_is_the_preset() {
    for (content, scheme) in [
        (BREEZE_LIGHT_COLORS, Scheme::Light),
        (BREEZE_DARK_COLORS, Scheme::Dark),
    ] {
        let overrides = overrides_from_kdeglobals(&parsed(content), None, None);
        assert_eq!(overrides.scheme, Some(scheme));
        let ctx = ThemeContext::default().with_scheme(scheme);
        let preset = crate::preset::Theme::preset(Preset::KdeBreeze);
        let plain = preset.clone().resolve(&ctx);
        let mut read = preset.with_system_overrides(overrides).resolve(&ctx);
        read.name = plain.name.clone();
        assert_eq!(read, plain, "{scheme:?}");
    }
}

/// kde-more.md K343 (measured 2026-12-23, scales 1 and 2): Breeze's own schemes with
/// `[ColorEffects:Inactive] Enable=true` (the probe's `cfg-lightie` and `cfg-darkie`, each its
/// scheme's file with that line alone changed): an inactive window's tool bar follows the effected
/// Inactive group, light / dark: its ground #ecedee / #222528, the auto-raised button's icon
/// recoloured in the window's text #28292a / #f6f6f6, hovered #606162 / #fafafa, the pressed fill
/// #b7d9ec / #2a4e62, the checked fill #d3d4d5 / #3d3f42 in a frame #cfcfcf / #545659, each within
/// one 8-bit step, a fill laid over the ground; the hover line, which the effects do not reach,
/// #3daee9 in both.
#[test]
fn an_inactive_window_s_tool_bar_follows_the_effected_inactive_group() -> TestResult {
    fn srgb(color: Color) -> u32 {
        let [r, g, b, _] = color.to_srgb8();
        u32::from_be_bytes([0, r, g, b])
    }
    // a fill over the bar's ground, blended in 8-bit sRGB as Qt's raster engine paints it
    fn paint(paint: &Paint, ground: Color) -> Option<u32> {
        let Paint::Solid(color) = paint else {
            return None;
        };
        let [r, g, b, a] = color.to_srgb8();
        let [gr, gg, gb, _] = ground.to_srgb8();
        let over = |own: u8, under: u8| {
            let mixed =
                (u32::from(own) * u32::from(a) + u32::from(under) * (255 - u32::from(a)) + 127)
                    / 255;
            u8::try_from(mixed).unwrap_or(u8::MAX)
        };
        Some(u32::from_be_bytes([
            0,
            over(r, gr),
            over(g, gg),
            over(b, gb),
        ]))
    }
    fn line(stroke: &Stroke) -> Option<u32> {
        match stroke {
            Stroke::Uniform { color, .. } => Some(srgb(*color)),
            _ => None,
        }
    }
    let off = "[ColorEffects:Inactive]\nChangeSelectionColor=true\nColor=112,111,110\n\
               ColorAmount=0.025\nColorEffect=2\nContrastAmount=0.1\nContrastEffect=2\n\
               Enable=false\n";
    let schemes: [(&str, Scheme, [u32; 7]); 2] = [
        (
            BREEZE_LIGHT_COLORS,
            Scheme::Light,
            [
                0xecedee, 0x28292a, 0x606162, 0xb7d9ec, 0xd3d4d5, 0xcfcfcf, 0x3daee9,
            ],
        ),
        (
            BREEZE_DARK_COLORS,
            Scheme::Dark,
            [
                0x222528, 0xf6f6f6, 0xfafafa, 0x2a4e62, 0x3d3f42, 0x545659, 0x3daee9,
            ],
        ),
    ];
    for (content, scheme, want) in schemes {
        assert_eq!(content.matches(off).count(), 1, "{scheme:?}");
        let on = content.replace(off, &off.replace("Enable=false", "Enable=true"));
        let overrides = overrides_from_kdeglobals(&parsed(&on), None, None);
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_window_active(false);
        let theme = crate::preset::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(overrides)
            .resolve(&ctx);
        let bar = &theme.toolbar;
        if bar.bar(WidgetState::NONE).fill != Paint::None {
            return Err("the bar paints a fill of its own".into());
        }
        // the tool bar paints no fill: its ground is the window's tools area (kde-more.md K950)
        let Paint::Solid(ground) = theme
            .window
            .tools_area(crate::window::WindowState::default())
            .fill
        else {
            return Err("the bar's ground is not one colour".into());
        };
        let got = [
            Some(srgb(ground)),
            theme.colors.window.foreground.map(srgb),
            Some(srgb(bar.button_icon(WidgetState::HOVER).color)),
            paint(
                &bar.button(WidgetState::HOVER | WidgetState::PRESSED).fill,
                ground,
            ),
            paint(&bar.button(WidgetState::CHECKED).fill, ground),
            line(&bar.button(WidgetState::CHECKED).stroke),
            line(&bar.button(WidgetState::HOVER).stroke),
        ];
        for (got, want) in got.into_iter().zip(want) {
            let near = got.is_some_and(|got| {
                let (got, want) = (got.to_be_bytes(), want.to_be_bytes());
                got.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= 1)
            });
            assert!(near, "{scheme:?}: {got:06x?}, measured {want:06x}");
        }
    }
    Ok(())
}

/// kde.md R9: `kwinrc`'s `[org.kde.kdecoration2]` `BorderSizeAuto` and `BorderSize`, as written,
/// each `None` where absent.
#[test]
fn kwinrc_s_border_size_is_read() {
    let read = |content: &str| decoration_border_size(&parsed(content));
    assert_eq!(
        read("[org.kde.kdecoration2]\nBorderSizeAuto=false\nBorderSize=NoSides\n"),
        (Some(false), Some(Arc::from("NoSides")))
    );
    assert_eq!(
        read("[org.kde.kdecoration2]\nBorderSize=Large\n"),
        (None, Some(Arc::from("Large")))
    );
    assert_eq!(read("[Windows]\nBorderSize=None\n"), (None, None));
}

/// kde-more.md K1133 (probe Q55): `breezerc`'s `[Windeco]` `ButtonSize` sizes the title bar's
/// buttons; the reader keeps it as written, trimmed, `None` where absent or in another group.
#[test]
fn breezerc_s_button_size_is_read() {
    let read = |content: &str| decoration_button_size(&parsed(content));
    assert_eq!(
        read("[Windeco]\nButtonSize= ButtonLarge \n"),
        Some(Arc::from("ButtonLarge"))
    );
    assert_eq!(read("[Windeco]\nDrawBorderOnMaximizedWindows=true\n"), None);
    assert_eq!(
        read("[org.kde.kdecoration2]\nButtonSize=ButtonLarge\n"),
        None
    );
}

/// kde-more.md K1119 to K1123 (probe Q54) with K1111: the title font's "M" height is asked for
/// the family, weight 400 and the size `[WM] activeFont` states, and given as the face gives it:
/// `None` where the face gives none (outside group A, or no face); a bold font only where its
/// T and weight 400's are one; nothing for a style name, a slant, an unread font or none.
#[test]
fn the_title_font_s_m_height_is_asked_of_its_face() {
    let asked = std::cell::RefCell::new(Vec::new());
    let m_height = |family: &str, weight: u16, size: FontSize| {
        asked.borrow_mut().push((family.to_owned(), weight, size));
        match (family, weight) {
            ("Noto Sans", _) => Some(14),
            ("DejaVu Sans", 400) => Some(10),
            ("DejaVu Sans", _) => Some(11),
            _ => None,
        }
    };
    let read = |kdeglobals: &str| {
        let ini = parsed(kdeglobals);
        let overrides = overrides_from_kdeglobals(&ini, None, None);
        title_m_height(&ini, &overrides, &m_height)
    };
    let active = |font: &str| format!("[WM]\nactiveFont={font}\n");
    assert_eq!(
        read(&active("Noto Sans,14,-1,5,400,0,0,0,0,0,0,0,0,0,0,1")),
        Some(14)
    );
    assert_eq!(
        asked.take(),
        [("Noto Sans".to_owned(), 400, FontSize::Pt(14.0))]
    );
    assert_eq!(
        read(&active("Noto Sans,-1,19,5,400,0,0,0,0,0,0,0,0,0,0,1")),
        Some(14)
    );
    assert_eq!(asked.take()[0].2, FontSize::Px(19.0));
    assert_eq!(
        read(&active("Noto Sans,14,-1,5,700,0,0,0,0,0,0,0,0,0,0,1")),
        Some(14)
    );
    assert_eq!(asked.take().len(), 2);
    assert_eq!(
        read(&active("DejaVu Sans,10,-1,5,700,0,0,0,0,0,0,0,0,0,0,1")),
        None
    );
    assert_eq!(
        read(&active("DejaVu Sans,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1")),
        Some(10)
    );
    assert_eq!(
        read(&active("Linux Biolinum,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1")),
        None
    );
    asked.take();
    for refused in [
        active("Noto Sans,14,-1,5,400,1,0,0,0,0,0,0,0,0,0,1"),
        active("Noto Sans,14,-1,5,400,0,0,0,0,0,0,0,0,0,0,1,Light"),
        active("Noto Sans,14,-1"),
        String::new(),
    ] {
        assert_eq!(read(&refused), None, "{refused:?}");
    }
    assert!(asked.take().is_empty());
}

/// kde-more.md K1119, K1120: the system's face for the title font is asked at the point size's
/// 96 DPI pixel size (10 pt at 13 px, as a 13 px font) and gives what `qt_tight_m_height` gives
/// for that face; a pixel size that is not whole gives none. Where the system has no face for
/// the family, there is nothing to compare.
#[cfg(feature = "system-fonts")]
#[test]
fn the_title_font_s_m_height_is_its_system_face_s() {
    let Some(face) = crate::fonts::system_face("Noto Sans", 400, FontStyle::Normal) else {
        return;
    };
    let want = crate::fonts::qt_tight_m::qt_tight_m_height(&face.data, face.index, 13, false);
    assert_eq!(system_m_height("Noto Sans", 400, FontSize::Pt(10.0)), want);
    assert_eq!(system_m_height("Noto Sans", 400, FontSize::Px(13.0)), want);
    assert_eq!(system_m_height("Noto Sans", 400, FontSize::Px(13.5)), None);
}

/// kde-more.md K986 (probe Q44): `kwinrc`'s `ButtonsOnLeft` and `ButtonsOnRight` laid letter by
/// letter, the cases KWin was read under; what the model cannot lay is reported, no layout stated
/// and the layout marked unread; a character K986 did not read is passed over and reported, one
/// report each.
#[test]
fn kwinrc_s_caption_layout_is_read_as_kwin_lays_it() {
    use CaptionButtonKind::{Close, Maximize, Minimize, WindowIcon};
    let read = |left: &str, right: &str| {
        caption_layout(&parsed(&format!(
            "[org.kde.kdecoration2]\nButtonsOnLeft={left}\nButtonsOnRight={right}\n"
        )))
    };
    let layout = |leading: &[CaptionButtonKind], trailing: &[CaptionButtonKind]| KwinLayout {
        layout: Some(CaptionLayout::new(Arc::from(leading), Arc::from(trailing))),
        unread: false,
        reports: Vec::new(),
    };
    assert_eq!(
        caption_layout(&parsed("[Windows]\nBorderSize=None\n")),
        KwinLayout::default()
    );
    assert_eq!(
        read("M", "IAX"),
        layout(&[WindowIcon], &[Minimize, Maximize, Close])
    );
    assert_eq!(
        read("XAI", "M"),
        layout(&[Close, Maximize, Minimize], &[WindowIcon])
    );
    assert_eq!(
        read("MM", "XX"),
        layout(&[WindowIcon, WindowIcon], &[Close, Close])
    );
    assert_eq!(read("QZ", "W"), layout(&[], &[]));
    assert_eq!(read("m", "x"), layout(&[], &[]));
    assert_eq!(read("", ""), layout(&[], &[]));
    for (left, right) in [("M_X", "I_A"), ("F", "B"), ("S", "H"), ("L", "N")] {
        let read = read(left, right);
        assert_eq!((read.layout, read.unread), (None, true), "{left} {right}");
        assert!(
            read.reports.len() == 1 && read.reports.iter().all(|r| r.source == "kwinrc"),
            "{left} {right}"
        );
    }
    let one_key = caption_layout(&parsed("[org.kde.kdecoration2]\nButtonsOnLeft=M\n"));
    assert_eq!((one_key.layout, one_key.unread), (None, true));
    assert_eq!(one_key.reports.len(), 1);
    let unmeasured = read("M1", "I-AX");
    assert_eq!(
        unmeasured.layout,
        layout(&[WindowIcon], &[Minimize, Maximize, Close]).layout
    );
    assert!(!unmeasured.unread);
    let messages: Vec<&str> = unmeasured
        .reports
        .iter()
        .map(|r| r.message.as_str())
        .collect();
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(
        messages[0].contains("'1'") && messages[1].contains("'-'"),
        "{messages:?}"
    );
}

/// The four settings [`breeze_style`] lays from `breezerc`, with kdeglobals `kdeglobals`, and the
/// messages of its reports.
#[allow(
    clippy::type_complexity,
    reason = "the four settings in the order of the reader's fields, beside the reports"
)]
fn breeze_settings(
    breezerc: &str,
    kdeglobals: &str,
) -> (
    (Option<bool>, Option<u32>, Option<bool>, Option<u32>),
    Vec<String>,
) {
    let mut overrides = SystemOverrides::default();
    breeze_style(&parsed(breezerc), &parsed(kdeglobals), &mut overrides);
    (
        (
            overrides.kde_style_animations_enabled,
            overrides.kde_style_animations_duration_ms,
            overrides.kde_progress_bar_animated,
            overrides.kde_progress_bar_busy_step_ms,
        ),
        overrides
            .diagnostics
            .into_iter()
            .map(|entry| format!("{}: {}", entry.source, entry.message))
            .collect(),
    )
}

/// Probe Q5 (K489, K495): `breezerc`'s `[Style]` `AnimationsEnabled`, `AnimationsDuration`,
/// `ProgressBarAnimated` and `ProgressBarBusyStepDuration`, as written, each `None` where absent;
/// `AnimationsDuration` not where kdeglobals states `[KDE] AnimationDurationFactor` as a number,
/// below 0 too (K499), and read where the factor is written empty or not a number, which Breeze
/// takes as no key (K511).
#[test]
fn breezerc_s_animations_and_busy_bar_are_read() {
    let all = "[Style]\nAnimationsEnabled=false\nAnimationsDuration=400\nAnimationSteps=5\n\
               ProgressBarAnimated=false\nProgressBarBusyStepDuration=1600\n";
    assert_eq!(
        breeze_settings(all, ""),
        (
            (Some(false), Some(400), Some(false), Some(1600)),
            Vec::new()
        )
    );
    for (factor, duration) in [
        ("1", None),
        ("0.5", None),
        ("0", None),
        ("-1", None),
        ("fast", Some(400)),
        ("", Some(400)),
    ] {
        let kdeglobals = format!("[KDE]\nAnimationDurationFactor={factor}\n");
        assert_eq!(
            breeze_settings(all, &kdeglobals).0,
            (Some(false), duration, Some(false), Some(1600)),
            "{factor}"
        );
    }
    assert_eq!(
        breeze_settings(
            "[Style]\nAnimationsDuration= 50 \nProgressBarAnimated=yes\n",
            ""
        ),
        ((None, Some(50), Some(true), None), Vec::new())
    );
    assert_eq!(
        breeze_settings("[Common]\nAnimationsDuration=400\n", ""),
        ((None, None, None, None), Vec::new())
    );
}

/// A `breezerc` value the reader does not read as written is reported: a value that is no whole
/// number or beyond KConfig's 32-bit integer states nothing; a boolean outside KConfig's words is
/// read as true, as KConfig reads it.
#[test]
fn breezerc_s_values_not_read_as_written_are_reported() {
    let (settings, reports) = breeze_settings(
        "[Style]\nAnimationsEnabled=maybe\nAnimationsDuration=100ms\n",
        "",
    );
    assert_eq!(settings, (Some(true), None, None, None));
    assert_eq!(
        reports,
        [
            "breezerc: [Style] AnimationsEnabled \"maybe\" is none of false, no, off, 0 nor their \
             counterparts true, yes, on, 1; it is read as true, as KConfig reads every value but \
             the four false words",
            "breezerc: [Style] AnimationsDuration \"100ms\" is not a whole number; it is not read",
        ]
    );
    let below = "is below -2147483648, beyond KConfig's 32-bit integer; it is not read";
    let past = "is past 2147483647, beyond KConfig's 32-bit integer; it is not read";
    for (value, why) in [
        ("-2147483649", below),
        ("-99999999999999999999", below),
        ("2147483648", past),
        ("99999999999999999999", past),
        ("+99999999999999999999", past),
        ("-", "is not a whole number; it is not read"),
    ] {
        let (settings, reports) = breeze_settings(
            &format!("[Style]\nProgressBarBusyStepDuration={value}\n"),
            "",
        );
        assert_eq!(
            (settings.3, reports),
            (
                None,
                vec![format!(
                    "breezerc: [Style] ProgressBarBusyStepDuration \"{value}\" {why}"
                )]
            ),
            "{value}"
        );
    }
}

/// Probe Q7 (K514, K515): Breeze's own odd durations, read as Breeze takes them.
/// `AnimationsDuration` 0 no fade, 1 the end at the first frame, both as written, and any
/// negative value a 250 ms fade; `ProgressBarBusyStepDuration` 0 the stripes still, 1 and the
/// other short periods as written (probe Q9, K532: the preset folds them as Breeze's frames
/// show them), any negative value 250 ms a period. A value read otherwise than written is
/// reported.
#[test]
fn breezerc_s_odd_durations_are_read_as_breeze_takes_them() {
    let fade = "is below 0, which Breeze fades in 250 ms (measured); it is read as 250";
    for (value, read, report) in [
        ("0", 0, None),
        ("1", 1, None),
        ("-1", 250, Some(fade)),
        ("-50", 250, Some(fade)),
        ("-1000", 250, Some(fade)),
    ] {
        let (settings, reports) =
            breeze_settings(&format!("[Style]\nAnimationsDuration={value}\n"), "");
        let want: Vec<String> = report
            .map(|why| format!("breezerc: [Style] AnimationsDuration \"{value}\" {why}"))
            .into_iter()
            .collect();
        assert_eq!((settings.1, reports), (Some(read), want), "{value}");
    }
    let period = "is below 0, with which Breeze moves the stripes one period in 250 ms \
                  (measured); it is read as 250";
    for (value, read, report) in [
        ("0", 0, None),
        ("1", 1, None),
        ("2", 2, None),
        ("17", 17, None),
        ("-1", 250, Some(period)),
        ("-100", 250, Some(period)),
        ("-1000", 250, Some(period)),
    ] {
        let (settings, reports) = breeze_settings(
            &format!("[Style]\nProgressBarBusyStepDuration={value}\n"),
            "",
        );
        let want: Vec<String> = report
            .map(|why| format!("breezerc: [Style] ProgressBarBusyStepDuration \"{value}\" {why}"))
            .into_iter()
            .collect();
        assert_eq!((settings.3, reports), (Some(read), want), "{value}");
    }
}

/// `AnimationSteps` and the reports of [`breeze_style`] from `breezerc`, with kdeglobals
/// `kdeglobals`.
fn breeze_steps_read(breezerc: &str, kdeglobals: &str) -> (Option<u16>, Vec<String>) {
    let mut overrides = SystemOverrides::default();
    breeze_style(&parsed(breezerc), &parsed(kdeglobals), &mut overrides);
    (
        overrides.kde_style_animation_steps,
        overrides
            .diagnostics
            .into_iter()
            .map(|entry| entry.message)
            .collect(),
    )
}

/// Probes Q7 and Q9 (K516, K526): `breezerc`'s `[Style] AnimationSteps` is read as written
/// from 0 to 65535, whatever the factor (5 steps at the factor 0.5 too), 0 not digitized; below 0
/// it is read as 0, as Breeze shows it, and reported; past 65535 or not a number (`abc`, which
/// Breeze takes as no key) it is reported and not read.
#[test]
fn breezerc_s_animation_steps_are_read() {
    for kdeglobals in ["", "[KDE]\nAnimationDurationFactor=0.5\n"] {
        for (value, read) in [
            ("5", 5),
            ("10", 10),
            ("20", 20),
            (" 1 ", 1),
            ("0", 0),
            ("65535", 65535),
        ] {
            assert_eq!(
                breeze_steps_read(&format!("[Style]\nAnimationSteps={value}\n"), kdeglobals),
                (Some(read), Vec::new()),
                "{value} {kdeglobals:?}"
            );
        }
    }
    let below = "is below 0, which Breeze does not digitize, as 0 (measured); it is read as 0";
    for (value, read, why) in [
        ("-3", Some(0), below),
        ("-5", Some(0), below),
        (
            "65536",
            None,
            "is past 65535, more steps than the model's `Timing::Steps` holds; it is not read",
        ),
        ("five", None, "is not a whole number; it is not read"),
        ("abc", None, "is not a whole number; it is not read"),
    ] {
        assert_eq!(
            breeze_steps_read(&format!("[Style]\nAnimationSteps={value}\n"), ""),
            (
                read,
                vec![format!("[Style] AnimationSteps \"{value}\" {why}")]
            ),
            "{value}"
        );
    }
    assert_eq!(breeze_steps_read("", ""), (None, Vec::new()));
}

/// When a mnemonic's line shows and the reports of [`breeze_style`] from `breezerc`.
fn breeze_mnemonics_read(breezerc: &str) -> (Option<MnemonicUnderline>, Vec<String>) {
    let mut overrides = SystemOverrides::default();
    breeze_style(&parsed(breezerc), &parsed(""), &mut overrides);
    (
        overrides.mnemonic_underline,
        overrides
            .diagnostics
            .into_iter()
            .map(|entry| entry.message)
            .collect(),
    )
}

/// Probe M (K593 to K595): `breezerc`'s `[Style] MnemonicsMode` `MN_ALWAYS` is always,
/// `MN_NEVER` never, `MN_AUTO` while Alt is held; a value Breeze does not know (`XYZ`
/// measured) is shown as `MN_AUTO`, so it is read so and reported; an absent key states nothing,
/// and the preset's own while Alt is held applies.
#[test]
fn breezerc_s_mnemonics_mode_is_read() {
    for (value, read) in [
        ("MN_ALWAYS", MnemonicUnderline::Always),
        ("MN_NEVER", MnemonicUnderline::Never),
        ("MN_AUTO", MnemonicUnderline::WhileAltHeld),
        (" MN_NEVER ", MnemonicUnderline::Never),
    ] {
        assert_eq!(
            breeze_mnemonics_read(&format!("[Style]\nMnemonicsMode={value}\n")),
            (Some(read), Vec::new()),
            "{value}"
        );
    }
    for value in ["XYZ", "mn_always", "1"] {
        assert_eq!(
            breeze_mnemonics_read(&format!("[Style]\nMnemonicsMode={value}\n")),
            (
                Some(MnemonicUnderline::WhileAltHeld),
                vec![format!(
                    "[Style] MnemonicsMode \"{value}\" is none of MN_AUTO, MN_ALWAYS and \
                     MN_NEVER, which Breeze shows as MN_AUTO (measured for XYZ); it is read as \
                     MN_AUTO"
                )]
            ),
            "{value}"
        );
    }
    assert_eq!(breeze_mnemonics_read(""), (None, Vec::new()));
    assert_eq!(
        breeze_mnemonics_read("[Style]\nAnimationSteps=5\n"),
        (None, Vec::new())
    );
}

/// A data folder of the test's own, removed when dropped.
struct TempDataDir(std::path::PathBuf);

impl Drop for TempDataDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl TempDataDir {
    fn new(tag: &str) -> Result<Self, std::io::Error> {
        let dir = std::env::temp_dir().join(format!(
            "native-theme-look-and-feel-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    /// `text` written to `path` inside the folder.
    fn write(&self, path: &str, text: &str) -> Result<(), std::io::Error> {
        let file = self.0.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, text)
    }
}

/// A light kdeglobals with the automatic switch `switch` (none where `None`).
fn light_kdeglobals(switch: Option<&str>, extra: &str) -> Ini {
    let switch = switch.map_or(String::new(), |value| {
        format!("[KDE]\nAutomaticLookAndFeel={value}\nDefaultDarkLookAndFeel=org.example.night\n")
    });
    parsed(&format!(
        "[Colors:Window]\nBackgroundNormal=239,240,241\n{switch}{extra}"
    ))
}

/// A dark scheme file's text.
const NIGHT_COLORS: &str = "[Colors:Window]\nBackgroundNormal=20,30,40\nForegroundNormal=200,210,220\n\
[Colors:View]\nBackgroundNormal=10,15,20\n\
[Colors:Selection]\nBackgroundNormal=1,2,3\nForegroundNormal=4,5,6\n\
[Colors:Header]\nBackgroundNormal=30,40,50\nForegroundNormal=210,220,230\n\
[Colors:Header][Inactive]\nBackgroundNormal=60,60,60\n";

/// The overrides of `ini` with the scheme files `data` holds, as `read` lays them.
fn with_scheme_files(ini: &Ini, data: &TempDataDir) -> SystemOverrides {
    let dirs = [data.0.clone()];
    let mut overrides = overrides_from_kdeglobals(ini, None, None);
    let other = other_look_and_feel(ini)
        .map(|(other, id)| (other, look_and_feel_files(&id, &dirs, |_| None)));
    lay_scheme_files(&mut overrides, ini, None, other);
    overrides
}

/// kde-more.md K102, K103: with `AutomaticLookAndFeel` on, the other scheme's colours are those
/// of the global theme the switch takes for it, its `contents/colors`, the Header's inactive
/// colours the Window set's as Plasma writes them; the scheme read stays the file's.
#[test]
fn with_automatic_switching_the_other_scheme_is_the_other_global_theme_s() -> TestResult {
    let data = TempDataDir::new("switch")?;
    data.write(
        "plasma/look-and-feel/org.example.night/contents/colors",
        NIGHT_COLORS,
    )?;
    let ini = light_kdeglobals(Some("true"), "");
    assert_eq!(
        other_look_and_feel(&ini),
        Some((Scheme::Dark, "org.example.night".to_owned()))
    );
    let overrides = with_scheme_files(&ini, &data);
    let dark = overrides
        .colors_for(Scheme::Dark, Contrast::Normal)
        .ok_or("no dark entry")?;
    let surfaces = dark.surfaces.clone().ok_or("no surfaces")?;
    let window = surfaces.window.ok_or("no window")?;
    assert_eq!(window.background, rgb(20, 30, 40));
    assert_eq!(window.foreground, rgb(200, 210, 220));
    let title = surfaces.title_bar.ok_or("no title bar")?;
    assert_eq!(title.background, rgb(30, 40, 50));
    let inactive = surfaces.title_bar_inactive.ok_or("no inactive title bar")?;
    assert_eq!(inactive.background, rgb(20, 30, 40));
    assert_eq!(inactive.foreground, rgb(200, 210, 220));
    assert!(overrides.kde_scheme_file(Scheme::Dark).is_some());
    assert_eq!(overrides.scheme, Some(Scheme::Light));
    assert_eq!(
        overrides
            .colors_for(Scheme::Light, Contrast::Normal)
            .and_then(|c| c.surfaces.clone())
            .and_then(|s| s.window)
            .and_then(|w| w.background),
        rgb(239, 240, 241)
    );
    Ok(())
}

/// kde-more.md K104 (1): with `AutomaticLookAndFeel` off or unset the default themes are only what
/// would be used, so the other scheme stays the preset's, Breeze's.
#[test]
fn without_it_the_other_scheme_stays_breeze_s() -> TestResult {
    let data = TempDataDir::new("off")?;
    data.write(
        "plasma/look-and-feel/org.example.night/contents/colors",
        NIGHT_COLORS,
    )?;
    for switch in [None, Some("false")] {
        let ini = light_kdeglobals(switch, "");
        assert_eq!(other_look_and_feel(&ini), None, "{switch:?}");
        let overrides = with_scheme_files(&ini, &data);
        assert!(
            overrides
                .colors_for(Scheme::Dark, Contrast::Normal)
                .is_none()
        );
        assert!(overrides.kde_scheme_files.is_empty());
        assert_eq!(overrides.other_scheme_icon_theme, None);
    }
    // Unset, the dark theme is Breeze Dark's.
    let ini = parsed("[KDE]\nAutomaticLookAndFeel=true\n");
    assert_eq!(
        other_look_and_feel(&ini),
        Some((Scheme::Dark, "org.kde.breezedark.desktop".to_owned()))
    );
    Ok(())
}

/// kde-more.md K103: a global theme without `contents/colors` names its scheme in
/// `contents/defaults`; the file is the first in the `color-schemes` folders whose name ends with
/// the name, `'` dropped and each other sign taken out with the next letter a capital; the same
/// file names the icon theme, which the other scheme takes (backlog 1671).
#[test]
fn a_package_without_colors_names_its_scheme_in_defaults() -> TestResult {
    let data = TempDataDir::new("defaults")?;
    data.write(
        "plasma/look-and-feel/org.example.night/contents/defaults",
        "[kdeglobals][General]\nColorScheme=night owl's-v2\n\n[kdeglobals][Icons]\nTheme=breeze-dark\n",
    )?;
    data.write(
        "color-schemes/Other.colors",
        "[Colors:Window]\nBackgroundNormal=1,1,1\n",
    )?;
    data.write("color-schemes/store-17-NightOwlsV2.colors", NIGHT_COLORS)?;
    assert_eq!(
        scheme_file_stem("night owl's-v2").as_deref(),
        Some("NightOwlsV2")
    );
    assert_eq!(scheme_file_stem("  .x").as_deref(), Some("X"));
    assert_eq!(scheme_file_stem("'"), None);
    let sizes = IconSizes::new(Some(22.0), None, None, None, None);
    let dirs = std::slice::from_ref(&data.0);
    let files = look_and_feel_files("org.example.night", dirs, |theme| {
        (theme == "breeze-dark").then_some(sizes)
    });
    assert_eq!(files.colors.as_deref(), Some(NIGHT_COLORS));
    assert_eq!(files.icon_theme.as_deref(), Some("breeze-dark"));
    let ini = light_kdeglobals(Some("true"), "");
    let mut overrides = overrides_from_kdeglobals(&ini, None, None);
    lay_scheme_files(&mut overrides, &ini, None, Some((Scheme::Dark, files)));
    assert_eq!(
        overrides.other_scheme_icon_theme.as_deref(),
        Some("breeze-dark")
    );
    assert_eq!(overrides.other_scheme_icon_sizes, Some(sizes));
    // A name that leaves the data folders names no package.
    assert_eq!(
        look_and_feel_files("../night", dirs, |_| None),
        LookAndFeelFiles::default()
    );
    Ok(())
}

/// The scheme in use is `color-schemes/<ColorScheme>.colors` exactly, the data home first
/// (colors.cpp, plasma-apply-colorscheme.cpp at plasma-workspace v6.8.4): a name with a space is
/// found, a file whose name only ends with the name is not taken; the global theme's name rule
/// (K103) leaves hidden files out, as Qt's listing does.
#[test]
fn the_scheme_in_use_is_its_name_s_own_file() -> TestResult {
    let home = TempDataDir::new("in-use-home")?;
    let system = TempDataDir::new("in-use-system")?;
    home.write("color-schemes/Catppuccin Mocha.colors", NIGHT_COLORS)?;
    system.write("color-schemes/Catppuccin Mocha.colors", NIGHT_COLORS)?;
    system.write("color-schemes/MyBreezeDark.colors", NIGHT_COLORS)?;
    system.write("color-schemes/.Hidden.colors", NIGHT_COLORS)?;
    let dirs = [home.0.clone(), system.0.clone()];
    assert_eq!(
        scheme_file_of("Catppuccin Mocha", &dirs),
        Some(home.0.join("color-schemes/Catppuccin Mocha.colors"))
    );
    assert_eq!(
        scheme_file_of("Catppuccin Mocha", &dirs[1..]),
        Some(system.0.join("color-schemes/Catppuccin Mocha.colors"))
    );
    assert_eq!(scheme_file_of("BreezeDark", &dirs), None);
    assert_eq!(scheme_file_of("", &dirs), None);
    assert_eq!(scheme_file_named("Hidden", &dirs), None);
    Ok(())
}

/// kde-more.md K104 (3), K156: kdeglobals' `[General] AccentColor` is laid into the other scheme
/// as Plasma lays it when it switches: the decorations and the active text are the accent, the
/// selection the accent over the View set's background; the scheme file itself keeps its colours.
#[test]
fn the_accent_is_laid_into_the_other_scheme() -> TestResult {
    let data = TempDataDir::new("accent")?;
    data.write(
        "plasma/look-and-feel/org.example.night/contents/colors",
        NIGHT_COLORS,
    )?;
    let ini = light_kdeglobals(Some("true"), "[General]\nAccentColor=233,100,50\n");
    let overrides = with_scheme_files(&ini, &data);
    let dark = overrides
        .colors_for(Scheme::Dark, Contrast::Normal)
        .ok_or("no dark entry")?;
    let accent = rgb(233, 100, 50);
    assert_eq!(dark.kde_decoration_focus, accent);
    assert_eq!(dark.kde_decoration_hover, accent);
    assert_eq!(dark.kde_window_decoration_focus, accent);
    assert_eq!(dark.status.and_then(|s| s[3]), accent);
    let selection = dark.selection.ok_or("no selection")?.background;
    assert_ne!(selection, rgb(1, 2, 3));
    assert_ne!(selection, accent);
    let file = overrides
        .kde_scheme_file(Scheme::Dark)
        .ok_or("no scheme file")?;
    assert_eq!(
        file.colors.selection.and_then(|s| s.background),
        rgb(1, 2, 3)
    );
    assert_eq!(file.tint_factor, None);
    assert!(!file.titlebar_is_accent_colored);
    Ok(())
}

/// kde-more.md K157, K158: a scheme file's `TintFactor` and `TitlebarIsAccentColored` (else
/// `accentActiveTitlebar`), read as KConfig reads them.
#[test]
fn a_scheme_file_s_accent_keys_are_read() -> TestResult {
    let file = scheme_file("[General]\nTintFactor=0.4\naccentActiveTitlebar=true\n");
    assert_eq!(file.tint_factor, Some(0.4));
    assert!(file.titlebar_is_accent_colored);
    let file = scheme_file(
        "[General]\nTintFactor=many\nTitlebarIsAccentColored=false\naccentActiveTitlebar=true\n",
    );
    assert_eq!(file.tint_factor, Some(0.15));
    assert!(!file.titlebar_is_accent_colored);
    let file = scheme_file("[Colors:Window]\nBackgroundNormal=1,2,3\n");
    assert_eq!(file.tint_factor, None);
    assert!(!file.titlebar_is_accent_colored);
    assert!(file.colors.kde_title_bars_from_wm);
    assert!(file.colors.kde_no_header_group);
    // K157: without `TintFactor` Plasma writes the Window keys into `[Colors:Header][Inactive]`;
    // with it, it tints the file's own, which the colours keep.
    let groups = "[Colors:Window]\nBackgroundNormal=1,2,3\n\n[Colors:Header]\nBackgroundNormal=4,5,6\n\n\
[Colors:Header][Inactive]\nBackgroundNormal=7,8,9\n";
    let inactive = |file: KdeSchemeFile| {
        file.colors
            .surfaces
            .and_then(|s| s.title_bar_inactive)
            .and_then(|t| t.background)
    };
    assert_eq!(inactive(scheme_file(groups)), rgb(1, 2, 3));
    assert!(!scheme_file(groups).colors.kde_no_header_group);
    // Neither a Header group nor `[WM]`: the title bars Plasma writes into `[WM]`, the Window
    // set's active keys, the inactive pair through the file's Inactive effects, not its
    // `[Colors:Window][Inactive]`.
    let window = "[Colors:Window]\nBackgroundNormal=200,180,160\nForegroundNormal=20,40,60\n\n\
[Colors:Window][Inactive]\nBackgroundNormal=7,8,9\n\n\
[ColorEffects:Inactive]\nEnable=true\nIntensityEffect=1\nIntensityAmount=0.1\n";
    let file = scheme_file(window);
    let surfaces = file.colors.surfaces.clone().unwrap_or_default();
    assert!(file.colors.kde_title_bars_from_wm);
    let title = surfaces.title_bar.unwrap_or_default();
    assert_eq!(title.background, rgb(200, 180, 160));
    assert_eq!(title.foreground, rgb(20, 40, 60));
    let effects = file
        .colors
        .kde_effects
        .and_then(|e| e.inactive)
        .ok_or("no Inactive effects")?;
    let background = Color::from_srgb8(200, 180, 160, u8::MAX);
    let effected = eight_bit(kde_effects(
        rgba(background),
        rgba(background),
        KdeGroup::Inactive,
        KdeRoleKind::Background,
        &effects,
    ));
    assert_ne!(Some(effected), rgb(200, 180, 160));
    assert_eq!(
        surfaces.title_bar_inactive.and_then(|t| t.background),
        Some(effected)
    );
    // The legacy palette's frame colours, which the decoration's outline mixes (kde.md B16).
    let wm = scheme_file("[WM]\nactiveBackground=1,2,3\nframe=10,20,30\ninactiveFrame=40,50,60\n");
    assert_eq!(wm.colors.kde_wm_frame, rgb(10, 20, 30));
    assert_eq!(wm.colors.kde_wm_inactive_frame, rgb(40, 50, 60));
    assert_eq!(
        inactive(scheme_file(&format!(
            "[General]\nTintFactor=0.4\n\n{groups}"
        ))),
        rgb(7, 8, 9)
    );
    Ok(())
}
