use super::*;
use crate::macos::NumberDefault::{Absent, NotANumber, Number};
use crate::macos::{AccessibilityOptions, Scrollbar, UnwatchedMacosSettings, WidgetFontData};
use crate::{Color, FontSize, ResolvedTheme, Theme, ToolbarButtonFocus};

/// A font as 0.7.2's macOS reader tests make one (`macos.rs`,
/// `sample_widget_fonts`, `sample_light_defaults`): a family, a size in
/// points and a weight where given.
fn spec(family: &str, size: f32, weight: Option<u16>) -> OsFont {
    OsFont::new(
        Some(family.into()),
        Some(FontSize::Pt(size)),
        weight,
        None,
        None,
    )
}

/// A distinct colour per read, `(n, n, n)` for the `n`th of the 23 reads in
/// the order of `AppearanceColors`, plus `offset`.
fn distinct_colors(offset: u8) -> AppearanceColors {
    let c = |n: u8| Some(Color::from_srgb8(n + offset, n + offset, n + offset, 255));
    AppearanceColors {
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

/// A read on macOS 15.7.9 in the light appearance with every colour read
/// under both appearances ([`distinct_colors`], the dark ones 100 higher),
/// 0.7.2's sample fonts, the overlay scroller of width 16 (legacy 15 and
/// overlay 16 on macOS 14.8.9, `docs/platform-facts.md` §2.8), no
/// accessibility flag set, and no user default of
/// [`UnwatchedMacosSettings`] set, as the image has none
/// (measured/macos-rows.md MAC-7.2, MAC-21.1, MAC-54.1).
fn read() -> MacosSettings {
    MacosSettings {
        light: Some(distinct_colors(0)),
        dark: Some(distinct_colors(100)),
        font: spec("SF Pro", 13.0, None),
        mono_font: spec("SF Mono", 13.0, None),
        widget_fonts: WidgetFontData {
            menu_font: spec("SF Pro", 14.0, Some(400)),
            tooltip_font: spec("SF Pro", 11.0, Some(400)),
            title_bar_font: spec("SF Pro", 13.0, Some(700)),
        },
        scrollbar: Some(Scrollbar {
            groove_width: 16.0,
            overlay_mode: true,
        }),
        accessibility: AccessibilityOptions {
            reduce_motion: Some(false),
            increase_contrast: Some(false),
            reduce_transparency: Some(false),
            differentiate_without_color: Some(false),
        },
        unwatched: UnwatchedMacosSettings::default(),
        is_dark: false,
        version: OsVersion::new(15, 7, 9),
    }
}

/// The colour `(n, n, n)`.
fn grey(n: u8) -> Option<Color> {
    Some(Color::from_srgb8(n, n, n, 255))
}

/// Each of the 23 colours reaches its slot of the appearance's entry, at
/// `Contrast::Normal`, the light one under Aqua and the dark one under Dark
/// Aqua; no colour reaches the grid's.
#[test]
fn every_colour_reaches_its_slot() {
    let overrides = overrides_from_settings(&read());
    assert_eq!(overrides.color_schemes.len(), 2);
    for (scheme, offset) in [(Scheme::Light, 0u8), (Scheme::Dark, 100)] {
        let c = |n: u8| grey(n + offset);
        let colors = overrides
            .colors_for(scheme, Contrast::Normal)
            .cloned()
            .unwrap_or_default();
        let expected = OsColors {
            surfaces: Some(OsSurfaceOverrides {
                window: Some(SurfaceColors::new(c(3), c(1), c(6), c(5), None)),
                view: Some(SurfaceColors::new(c(4), None, None, None, None)),
                title_bar: Some(SurfaceColors::new(None, c(23), None, None, None)),
                ..OsSurfaceOverrides::default()
            }),
            selection: Some(OsSelectionColors::new(c(12), c(7), c(13), None)),
            text_selection: Some(OsSelectionColors::new(c(14), c(15), None, None)),
            accent: c(2),
            focus_ring: c(17),
            link: c(16),
            status: Some([c(8), c(9), c(10), c(11)]),
            disabled_text: c(18),
            placeholder: c(19),
            caret: c(20),
            list_header_foreground: c(22),
            alternate_row_background: c(21),
            ..OsColors::default()
        };
        assert_eq!(colors, expected, "{scheme:?}");
    }
}

/// The scheme-independent settings: the scheme, the name, the font DPI 72,
/// the five fonts with 0.7.2's parse (family, points, weight, no style), the
/// scroller's style and width, and full keyboard access off, as macOS has it
/// where its user default is absent; no font smoothing.
#[test]
fn a_read_states_its_scheme_independent_settings() {
    let overrides = overrides_from_settings(&read());
    let os_font = |family: &str, size, weight| {
        Some(OsFont::new(
            Some(Arc::from(family)),
            Some(FontSize::Pt(size)),
            weight,
            None,
            None,
        ))
    };
    let expected = SystemOverrides {
        color_schemes: overrides.color_schemes.clone(),
        scheme: Some(Scheme::Light),
        theme_name: Some(Arc::from("macOS")),
        ui_font: os_font("SF Pro", 13.0, None),
        monospace_font: os_font("SF Mono", 13.0, None),
        menu_font: os_font("SF Pro", 14.0, Some(400)),
        tooltip_font: os_font("SF Pro", 11.0, Some(400)),
        title_bar_font: os_font("SF Pro", 13.0, Some(700)),
        font_dpi: Some(72.0),
        overlay_scrollbars: Some(true),
        scrollbar_width_px: Some(16.0),
        full_keyboard_access: Some(false),
        ..SystemOverrides::default()
    };
    assert_eq!(overrides, expected);
}

/// An appearance AppKit does not give has no entry; a scroller not read on
/// the main thread states neither its style nor its width.
#[test]
fn what_was_not_read_is_not_stated() {
    let overrides = overrides_from_settings(&MacosSettings {
        dark: None,
        scrollbar: None,
        ..read()
    });
    assert!(
        overrides
            .colors_for(Scheme::Dark, Contrast::Normal)
            .is_none()
    );
    assert!(
        overrides
            .colors_for(Scheme::Light, Contrast::Normal)
            .is_some()
    );
    assert_eq!(overrides.overlay_scrollbars, None);
    assert_eq!(overrides.scrollbar_width_px, None);
}

/// The context: the scheme of `AppleInterfaceStyle`, `Increased` contrast,
/// `Reduced` motion, reduced transparency, differentiate without colour and
/// the button shapes where their flags are set, the text scale 1.0; every
/// flag unset or false leaves the default.
#[test]
fn the_flags_reach_the_context() {
    assert_eq!(context_from_settings(&read()), ThemeContext::default());
    let context = context_from_settings(&MacosSettings {
        is_dark: true,
        accessibility: AccessibilityOptions {
            reduce_motion: Some(true),
            increase_contrast: Some(true),
            reduce_transparency: Some(true),
            differentiate_without_color: Some(true),
        },
        unwatched: UnwatchedMacosSettings {
            toolbar_button_shapes: Number(1),
            ..UnwatchedMacosSettings::default()
        },
        ..read()
    });
    let mut expected = ThemeContext::dark();
    expected.contrast = Contrast::Increased;
    expected.motion = MotionPreference::Reduced;
    expected.reduced_transparency = true;
    expected.differentiate_without_color = true;
    expected.button_shapes = true;
    assert_eq!(context, expected);
    assert_eq!(context.text_scale, 1.0);
    let unread = MacosSettings {
        accessibility: AccessibilityOptions::default(),
        ..read()
    };
    assert_eq!(context_from_settings(&unread), ThemeContext::default());
}

/// Spec §5, "The contrast level": the colours read while Increase Contrast is
/// on are filed under `Contrast::Increased` alone, so the theme takes the
/// accent the user chose from them; filed under `Normal`, as 0.8.3 did, no
/// theme would take them. An accent the application gives stands at both
/// levels.
#[test]
fn the_colours_are_filed_under_the_contrast_they_were_read_at() {
    let red = Color::from_srgb8(224, 56, 62, 255);
    let own = Color::from_srgb8(16, 124, 65, 255);
    for version in [
        OsVersion::new(15, 7, 9),
        OsVersion::new(26, 6, 2),
        OsVersion::new(27, 0, 1),
    ] {
        let mut settings = MacosSettings { version, ..read() };
        settings.accessibility.increase_contrast = Some(true);
        for colors in [&mut settings.light, &mut settings.dark]
            .into_iter()
            .flatten()
        {
            colors.control_accent = Some(red);
        }
        for is_dark in [false, true] {
            settings.is_dark = is_dark;
            let snapshot = snapshot_from_settings(&settings);
            for scheme in [Scheme::Light, Scheme::Dark] {
                let filed = |contrast| snapshot.overrides.colors_for(scheme, contrast);
                assert!(filed(Contrast::Increased).is_some(), "{version:?}");
                assert!(filed(Contrast::Normal).is_none(), "{version:?}");
            }
            let theme =
                Theme::preset(snapshot.preset).with_system_overrides(snapshot.overrides.clone());
            let resolved = theme.resolve(&snapshot.context);
            assert_eq!(resolved.context.contrast, Contrast::Increased);
            assert_eq!(resolved.colors.accent.fill, red, "{version:?}");
            let accented = theme.with_accent(own);
            for contrast in [Contrast::Normal, Contrast::Increased] {
                let resolved = accented.resolve(&snapshot.context.clone().with_contrast(contrast));
                assert_eq!(resolved.colors.accent.fill, own, "{version:?} {contrast:?}");
            }
        }
    }
}

/// The button shapes are the running version's own setting: macOS 26 writes
/// `ButtonShapesEnabled` with Increase Contrast and draws nothing by it
/// (measured/macos-rows.md MAC-64.14), and macOS 27 draws nothing by
/// `showToolbarButtonShapes` (MAC-68.12).
#[test]
fn the_button_shapes_are_read_from_the_version_s_own_setting() {
    for (major, toolbar, borders) in [(15, true, false), (26, true, false), (27, false, true)] {
        let shapes = |toolbar_button_shapes, show_borders| {
            context_from_settings(&MacosSettings {
                version: OsVersion {
                    major,
                    ..read().version
                },
                unwatched: UnwatchedMacosSettings {
                    toolbar_button_shapes,
                    show_borders,
                    ..UnwatchedMacosSettings::default()
                },
                ..read()
            })
            .button_shapes
        };
        assert_eq!(shapes(Number(1), Number(0)), toolbar, "macOS {major}");
        assert_eq!(shapes(Absent, Number(1)), borders, "macOS {major}");
    }
}

/// Full keyboard access is on at 2, off at 0 and where the default is absent
/// (measured/macos-rows.md MAC-21.1, MAC-30.1); any other value is not
/// stated, and a diagnostic names it. Font smoothing is stated where its
/// default is set, off at 0 and on at another number.
#[test]
fn the_user_defaults_reach_their_settings() {
    let overrides = |keyboard_ui_mode, font_smoothing| {
        overrides_from_settings(&MacosSettings {
            unwatched: UnwatchedMacosSettings {
                keyboard_ui_mode,
                font_smoothing,
                ..UnwatchedMacosSettings::default()
            },
            ..read()
        })
    };
    for (mode, want) in [(Absent, false), (Number(0), false), (Number(2), true)] {
        let read = overrides(mode, Absent);
        assert_eq!(read.full_keyboard_access, Some(want), "{mode:?}");
        assert!(read.diagnostics.is_empty(), "{mode:?}");
        assert_eq!(read.text_rendering, None);
    }
    let unknown = overrides(Number(7), Absent);
    assert_eq!(unknown.full_keyboard_access, None);
    let [diagnostic] = unknown.diagnostics.as_slice() else {
        panic!("one diagnostic, not {:?}", unknown.diagnostics);
    };
    assert!(diagnostic.message.contains('7'), "{diagnostic:?}");
    for (value, on) in [(0, false), (1, true), (2, true)] {
        let read = overrides(Absent, Number(value));
        assert_eq!(
            read.text_rendering,
            Some(TextRendering::new(None, None, None, Some(on), None)),
            "{value}"
        );
        assert!(read.diagnostics.is_empty(), "{value}");
    }
}

/// A user default that holds something else than a number, as
/// `defaults write -g AppleFontSmoothing 2` makes a text, states nothing, and
/// one diagnostic names it. Read as `boolForKey` and `integerForKey` read it,
/// it turned font smoothing and full keyboard access off, and nothing said so.
#[test]
fn a_user_default_that_is_no_number_is_reported() {
    let none = UnwatchedMacosSettings::default();
    for (name, unwatched) in [
        (
            "AppleKeyboardUIMode",
            UnwatchedMacosSettings {
                keyboard_ui_mode: NotANumber,
                ..none
            },
        ),
        (
            "AppleFontSmoothing",
            UnwatchedMacosSettings {
                font_smoothing: NotANumber,
                ..none
            },
        ),
        (
            "showToolbarButtonShapes",
            UnwatchedMacosSettings {
                toolbar_button_shapes: NotANumber,
                ..none
            },
        ),
        (
            "ButtonShapesEnabled",
            UnwatchedMacosSettings {
                show_borders: NotANumber,
                ..none
            },
        ),
    ] {
        let settings = MacosSettings {
            unwatched,
            ..read()
        };
        let overrides = overrides_from_settings(&settings);
        let [diagnostic] = overrides.diagnostics.as_slice() else {
            panic!("{name}: one diagnostic, not {:?}", overrides.diagnostics);
        };
        assert!(diagnostic.message.contains(name), "{diagnostic:?}");
        assert_eq!(overrides.text_rendering, None, "{name}");
        let want = (name != "AppleKeyboardUIMode").then_some(false);
        assert_eq!(overrides.full_keyboard_access, want, "{name}");
        assert!(!context_from_settings(&settings).button_shapes, "{name}");
    }
}

/// The settings as macOS comes: every flag off, no user default set, the
/// light appearance, and no colour, font or scroller of this machine's.
fn as_macos_comes(version: OsVersion) -> MacosSettings {
    MacosSettings {
        light: None,
        dark: None,
        font: OsFont::default(),
        mono_font: OsFont::default(),
        widget_fonts: WidgetFontData {
            menu_font: OsFont::default(),
            tooltip_font: OsFont::default(),
            title_bar_font: OsFont::default(),
        },
        scrollbar: None,
        version,
        ..read()
    }
}

/// The theme of a read of `settings`.
fn theme_of(settings: &MacosSettings) -> ResolvedTheme {
    let snapshot = snapshot_from_settings(settings);
    Theme::preset(snapshot.preset)
        .with_system_overrides(snapshot.overrides)
        .resolve(&snapshot.context)
}

/// Spec §5, "Settings that change nothing today": settings at their defaults
/// give the preset but for its name, and each setting changes the rows the
/// table names and no other: differentiate without colour the switch's marks,
/// full keyboard access the toolbar button's focus and a button's Tab stop
/// (F2F-1.1), font smoothing the text rendering's, and the shapes of toolbar buttons the toolbar's button on
/// macOS 15 alone (measured/macos-rows.md MAC-53.1, MAC-54.2, MAC-54.3,
/// MAC-56.3, MAC-56.4). Reduced transparency's rows are the presets' own test,
/// `the_panels_and_the_title_bar_have_two_looks`.
#[test]
fn each_setting_changes_its_own_rows_alone() {
    for version in [
        OsVersion::new(15, 7, 9),
        OsVersion::new(26, 6, 2),
        OsVersion::new(27, 0, 1),
    ] {
        for is_dark in [false, true] {
            let at = format!("{version:?}, dark {is_dark}");
            let settings = MacosSettings {
                is_dark,
                ..as_macos_comes(version)
            };
            let context = context_from_settings(&settings);
            let preset = Preset::on_macos(version);
            let default = theme_of(&settings);
            let mut alone = Theme::preset(preset).resolve(&context);
            alone.name = default.name.clone();
            assert_eq!(default, alone, "{at}");
            assert_eq!(default.switch.show_state_glyphs, Some(false), "{at}");
            assert_eq!(
                default.toolbar.button_focus,
                Some(ToolbarButtonFocus::Never),
                "{at}"
            );
            assert_eq!(default.typography.rendering.smoothing, None, "{at}");

            let mut glyphs = settings.clone();
            glyphs.accessibility.differentiate_without_color = Some(true);
            let mut glyphs = theme_of(&glyphs);
            assert_eq!(glyphs.switch.show_state_glyphs, Some(true), "{at}");
            glyphs.context.differentiate_without_color = false;
            glyphs.switch.show_state_glyphs = Some(false);
            assert_eq!(glyphs, default, "{at}");

            let mut keyboard = settings.clone();
            keyboard.unwatched.keyboard_ui_mode = Number(2);
            let mut keyboard = theme_of(&keyboard);
            assert_eq!(
                keyboard.toolbar.button_focus,
                Some(ToolbarButtonFocus::Tab),
                "{at}"
            );
            keyboard.toolbar.button_focus = Some(ToolbarButtonFocus::Never);
            assert_eq!(keyboard.button.takes_tab, Some(true), "{at}");
            keyboard.button.takes_tab = Some(false);
            assert_eq!(keyboard, default, "{at}");

            let mut smoothing = settings.clone();
            smoothing.unwatched.font_smoothing = Number(0);
            let mut smoothing = theme_of(&smoothing);
            assert_eq!(
                smoothing.typography.rendering.smoothing,
                Some(false),
                "{at}"
            );
            smoothing.typography.rendering.smoothing = None;
            assert_eq!(smoothing, default, "{at}");

            let mut shapes = settings.clone();
            shapes.unwatched.toolbar_button_shapes = Number(1);
            let mut shapes = theme_of(&shapes);
            assert_eq!(
                shapes.toolbar.button != default.toolbar.button,
                preset == Preset::MacosMonterey,
                "{at}"
            );
            shapes.context.button_shapes = false;
            shapes.toolbar.button = default.toolbar.button.clone();
            assert_eq!(shapes, default, "{at}");

            // macOS has no bold text setting (MAC-55.1, MAC-56.5).
            let mut bold = Theme::preset(preset).resolve(&context.with_bold_text(true));
            bold.context.bold_text = false;
            bold.name = default.name.clone();
            assert_eq!(bold, default, "{at}");
        }
    }
}

/// The snapshot's preset is the running version's generation, as 0.7.2's
/// generation table gives it (`macos.rs`,
/// `a_disabled_on_switch_is_the_accent_at_its_generations_alpha`).
#[test]
fn the_preset_is_the_running_generation() {
    for (version, preset) in [
        (OsVersion::new(12, 0, 0), Preset::MacosMonterey),
        (OsVersion::new(15, 7, 9), Preset::MacosMonterey),
        (OsVersion::new(16, 0, 0), Preset::MacosMonterey),
        (OsVersion::new(26, 6, 2), Preset::MacosTahoe),
        (OsVersion::new(27, 0, 1), Preset::MacosGoldenGate),
        (OsVersion::new(28, 0, 0), Preset::MacosGoldenGate),
    ] {
        let snapshot = snapshot_from_settings(&MacosSettings { version, ..read() });
        assert_eq!(snapshot.preset, preset, "{version:?}");
    }
}

/// A version outside its generation's verified versions is diagnosed with
/// the version, the preset and the match; a verified one is not (spec §8,
/// the comment above the readers; 0.7.2's
/// `the_diagnostic_names_the_version_and_its_preset` in `pipeline.rs`).
#[test]
fn a_version_outside_its_generation_is_diagnosed() {
    let diagnosed = |version| {
        snapshot_from_settings(&MacosSettings { version, ..read() })
            .overrides
            .diagnostics
            .iter()
            .filter(|d| d.source == "OS version")
            .map(|d| d.message.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        diagnosed(OsVersion::new(28, 0, 1)),
        ["28.0.1 (macos-golden-gate, preset older than the OS)"]
    );
    assert_eq!(
        diagnosed(OsVersion::new(11, 7, 10)),
        ["11.7.10 (macos-monterey, preset newer than the OS)"]
    );
    for verified in [
        OsVersion::new(27, 0, 1),
        OsVersion::new(26, 6, 2),
        OsVersion::new(15, 7, 9),
    ] {
        assert!(diagnosed(verified).is_empty(), "{verified:?}");
    }
}

/// The live read's scheme follows `AppleInterfaceStyle` (0.7.2's
/// `from_system_mode_is_the_os_appearance` in `macos.rs`).
#[cfg(all(target_os = "macos", feature = "macos"))]
#[test]
fn the_live_scheme_is_the_os_appearance() -> Result<(), crate::Error> {
    let snapshot = super::read()?;
    let expected = if crate::detect::detect_is_dark() {
        Scheme::Dark
    } else {
        Scheme::Light
    };
    assert_eq!(
        snapshot.context.scheme, expected,
        "the scheme must follow AppleInterfaceStyle"
    );
    Ok(())
}
