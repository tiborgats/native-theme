use super::*;

use crate::preset::Theme;
use crate::query::{ButtonQuery, InputQuery, ListQuery, ListVariant, StyleQuery};
use crate::style::{IconStated, PartStated};
use crate::window::WindowState;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Both presets, each in both schemes.
fn every_theme() -> Vec<(Preset, ResolvedTheme)> {
    [Preset::MacosMonterey, Preset::MacosTahoe]
        .into_iter()
        .flat_map(|preset| {
            [ThemeContext::light(), ThemeContext::dark()]
                .map(|ctx| (preset, Theme::preset(preset).resolve(&ctx)))
        })
        .collect()
}

/// The tool bar states no line and no corners: platform-facts.md §2.13 gives neither (its lower
/// edge is the title bar's separator, whose style the system chooses).
#[test]
fn the_tool_bar_states_no_line_and_no_corners() {
    for (preset, theme) in every_theme() {
        let bar = theme.toolbar.bar(WidgetState::NONE);
        assert!(!bar.stated.contains(PartStated::STROKE), "{preset:?}");
        assert!(!bar.stated.contains(PartStated::CORNERS), "{preset:?}");
        assert_eq!(bar.stroke, Stroke::None, "{preset:?}");
    }
}

/// The status bar states no line: macOS has no window status-bar widget (platform-facts.md
/// §2.14), so `← defaults.border` is no source for one, and the widget is synthesized.
#[test]
fn the_status_bar_states_no_line() {
    for (preset, theme) in every_theme() {
        assert_eq!(theme.status_bar.origin, WidgetOrigin::Synthesized);
        let bar = &theme.status_bar.bar;
        assert!(!bar.stated.contains(PartStated::STROKE), "{preset:?}");
        assert_eq!(bar.stroke, Stroke::None, "{preset:?}");
    }
}

#[test]
fn the_presets_define_the_normal_contrast_alone() {
    assert_eq!(CONTRAST_LEVELS, &[Contrast::Normal]);
    for preset in [Preset::MacosMonterey, Preset::MacosTahoe] {
        let ctx = ThemeContext::light().with_contrast(Contrast::High);
        let high = Theme::preset(preset).resolve(&ctx);
        assert_eq!(high.context.contrast, Contrast::Normal, "{preset:?}");
    }
}

#[test]
fn the_constant_colours_are_their_8_bit_channels() {
    assert_eq!(
        MONTEREY_LIGHT.foreground.to_srgb8(),
        [0x00, 0x00, 0x00, 0xd8]
    );
    assert_eq!(
        MONTEREY_DARK.switch_thumb.to_srgb8(),
        [0xff, 0xff, 0xff, 0xbf]
    );
    assert_eq!(
        TAHOE_DARK.slider_disabled_fill.to_srgb8(),
        [0xff, 0xff, 0xff, 0x1f]
    );
}

/// The destructive button is lettered in its red until it is disabled, on
/// `macos-tahoe` on its tint; where no fill of its own is stated, it has the
/// push button's (macos-rows.md MAC-27.1).
#[test]
fn a_destructive_button_is_lettered_in_its_red_until_disabled() {
    for (preset, scheme, red_label, tint) in [
        (Preset::MacosMonterey, Scheme::Light, 0xff3b30, 0xffff_ffff),
        (Preset::MacosMonterey, Scheme::Dark, 0xf01e14, 0xffff_ff3f),
        (Preset::MacosTahoe, Scheme::Light, 0xff383c, 0xf5c3_c4ff),
        (Preset::MacosTahoe, Scheme::Dark, 0xf01e14, 0x4f20_20ff),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let plain = |state| theme.button.parts(ButtonQuery::new(state));
        let red = |state| theme.button.parts(ButtonQuery::destructive().state(state));
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
            assert_eq!(
                red(state).label.color,
                hex(red_label),
                "{preset:?} {scheme:?} {state:?}"
            );
            // On macOS 15 pressed, the push button's own pressed fill.
            let fill = if preset == Preset::MacosMonterey && state == WidgetState::PRESSED {
                plain(state).body.fill
            } else {
                Paint::Solid(srgb8(tint))
            };
            assert_eq!(
                red(state).body.fill,
                fill,
                "{preset:?} {scheme:?} {state:?}"
            );
        }
        let disabled = WidgetState::DISABLED;
        assert_eq!(red(disabled).label.color, plain(disabled).label.color);
        assert_eq!(red(disabled).body.fill, plain(disabled).body.fill);
    }
}

/// The token's fill, measured on the default accent, is stated on it alone
/// (macos-rows.md MAC-CTL-6.1); it has no line on either.
#[test]
fn the_token_s_tint_is_the_default_accent_s_alone() {
    for (preset, scheme, fill) in [
        (Preset::MacosMonterey, Scheme::Light, 0xb2d7_ffff),
        (Preset::MacosMonterey, Scheme::Dark, 0x2491_ff56),
        (Preset::MacosTahoe, Scheme::Light, 0xb2db_ffff),
        (Preset::MacosTahoe, Scheme::Dark, 0x133e_60ff),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let token = |theme: &ResolvedTheme| theme.tag.container(WidgetState::NONE);
        let plain = token(&Theme::preset(preset).resolve(&ctx));
        assert_eq!(
            solid(&plain.fill),
            Some(srgb8(fill)),
            "{preset:?} {scheme:?}"
        );
        let red = token(&Theme::preset(preset).with_accent(hex(RED)).resolve(&ctx));
        assert!(
            !red.stated.contains(PartStated::FILL),
            "{preset:?} {scheme:?}"
        );
        for token in [&plain, &red] {
            assert!(token.stated.contains(PartStated::STROKE), "{preset:?}");
            assert_eq!(token.stroke, Stroke::None, "{preset:?} {scheme:?}");
        }
    }
}

/// The text field's line at rest and disabled, side by side as read
/// (macos.md 103 to 105; macos-rows.md MAC-CTL-4.1, 4.3): without the
/// disabled rule a disabled field keeps the rest line, twice as strong.
#[test]
fn the_text_field_s_line_halves_when_disabled() {
    for (preset, scheme, rest, disabled) in [
        (
            Preset::MacosMonterey,
            Scheme::Light,
            [0x0000_0014, 0x0000_0014, 0x0000_003d],
            [0x0000_0005, 0x0000_0005, 0x0000_001b],
        ),
        (
            Preset::MacosMonterey,
            Scheme::Dark,
            [0xa0a0_a03b, 0xe6e6_e61e, 0xffff_ff42],
            [0xa1a1_a11b, 0xeded_ed0e, 0xffff_ff1e],
        ),
        (
            Preset::MacosTahoe,
            Scheme::Light,
            [0x0000_000c; 3],
            [0x0000_000c; 3],
        ),
        (
            Preset::MacosTahoe,
            Scheme::Dark,
            [0xffff_ff0b; 3],
            [0xffff_ff0b; 3],
        ),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let align = if preset == Preset::MacosTahoe {
            StrokeAlign::Outside
        } else {
            StrokeAlign::Inside
        };
        for (state, colors) in [(WidgetState::NONE, rest), (WidgetState::DISABLED, disabled)] {
            let [top, side, bottom] = colors.map(srgb8);
            let line = FieldEdge { top, side, bottom }.stroke(1.0, align);
            let field = theme.input.field(state);
            assert_eq!(PartProp::Stroke(field.stroke), line, "{preset:?} {state:?}");
        }
    }
}

/// The segmented control's line and separators as read in each scheme
/// (macos.md 95, 107, 108): unstated in dark, the line would be the
/// separator colour's and the segments would run into each other.
#[test]
fn the_segmented_control_has_its_line_and_separators_in_both_schemes() {
    for (preset, scheme, line, separator) in [
        (
            Preset::MacosMonterey,
            Scheme::Light,
            Some([0x0000_0018, 0x0000_0018, 0x0000_0018]),
            0x0000_0026,
        ),
        (
            Preset::MacosMonterey,
            Scheme::Dark,
            Some([0xa0a0_a03b, 0xe6e6_e61e, 0xffff_ff42]),
            0x3636_3634,
        ),
        (Preset::MacosTahoe, Scheme::Light, None, 0x0000_002a),
        (Preset::MacosTahoe, Scheme::Dark, None, 0xffff_ff2a),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let control = &theme.segmented_control;
        let line = line.map_or(PartProp::Stroke(Stroke::None), |[top, side, bottom]| {
            let [top, side, bottom] = [top, side, bottom].map(srgb8);
            FieldEdge { top, side, bottom }.stroke(1.0, StrokeAlign::Inside)
        });
        let track = control.track(WidgetState::NONE);
        assert_eq!(PartProp::Stroke(track.stroke), line, "{preset:?}");
        let between = control.separator(WidgetState::NONE);
        assert_eq!(solid(&between.fill), Some(srgb8(separator)), "{preset:?}");
    }
}

/// The pop-up button casts what the push button casts (macos.md 25): stated
/// as no shadow on `macos-monterey`, it would lie flat beside the button.
#[test]
fn the_pop_up_button_casts_the_push_button_s_shadow() {
    for (preset, theme) in every_theme() {
        let push = theme.button.body(ButtonQuery::new(WidgetState::NONE));
        let pop_up = theme.combo_box.field(WidgetState::NONE);
        assert_eq!(pop_up.shadows, push.shadows, "{preset:?}");
        let stated = |style: &PartStyle| style.stated.contains(PartStated::SHADOWS);
        assert_eq!(stated(&pop_up), stated(&push), "{preset:?}");
    }
}

/// The tooltip is opaque as every other panel is (macos-rows.md MAC-52.1),
/// and as wide as the text at which it wraps, 247, with the padding beside it
/// (MAC-42.1), which `macos-tahoe` does not state.
#[test]
fn the_tooltip_is_opaque_and_its_text_wraps_at_its_width() {
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let panel = &theme.tooltip.panel;
        let fill = hex(if scheme == Scheme::Light {
            0xf6f6f6
        } else {
            0x383838
        });
        assert_eq!(solid(&panel.fill), Some(fill), "{preset:?} {scheme:?}");
        let width = if preset == Preset::MacosTahoe {
            247.0
        } else {
            255.0
        };
        assert_eq!(panel.max_size, [Some(width), None], "{preset:?}");
    }
}

/// No text is lettered in its own antialiased ink, which a toolkit would
/// antialias once more: the light tooltip and the token are in labelColor,
/// whose coverage gives the ink read (macos-rows.md MAC-52.1, MAC-CTL-6.1),
/// and the dark tooltip's colour, not known from its ink, is not stated, so
/// neither is the window's text laid in its place.
#[test]
fn no_text_takes_its_ink_for_its_colour() {
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let light = scheme == Scheme::Light;
        let label_color = srgb8(if light { 0x0000_00d8 } else { 0xffff_ffd8 });
        let token = theme.tag.label(WidgetState::NONE);
        assert_eq!(token.color, label_color, "{preset:?} {scheme:?}");
        let tip = &theme.tooltip.text;
        assert_eq!(tip.stated.contains(TextStated::COLOR), light, "{preset:?}");
        if light {
            assert_eq!(tip.color, label_color, "{preset:?}");
        }
    }
}

/// The push button and the text field have their heights in every control
/// size, and the search field its own (macos.md E48; measured/macos-rows.md
/// MAC-RDS-1.1, 1.2, 1.6).
#[test]
fn the_control_sizes_state_their_heights() {
    for preset in [Preset::MacosMonterey, Preset::MacosTahoe] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::light());
        let (button, input) = match preset {
            Preset::MacosTahoe => ([16.0, 20.0, 24.0, 28.0], [19.0, 22.0, 24.0, 24.0]),
            _ => ([13.0, 16.0, 20.0, 28.0], [15.0, 19.0, 21.0, 21.0]),
        };
        let sizes = [
            ControlSize::Mini,
            ControlSize::Small,
            ControlSize::Regular,
            ControlSize::Large,
        ];
        for ((size, button), input) in sizes.into_iter().zip(button).zip(input) {
            let body = theme
                .button
                .body(ButtonQuery::new(WidgetState::NONE).size(size));
            assert_eq!(body.min_size[1], Some(button), "{preset:?} {size:?}");
            let field = theme
                .input
                .field(InputQuery::new(WidgetState::NONE).size(size));
            assert_eq!(field.min_size[1], Some(input), "{preset:?} {size:?}");
        }
        // macos-rows.md MAC-CTL-5.1.
        let (height, corners) = match preset {
            Preset::MacosTahoe => (24.0, Corners::pill()),
            _ => (22.0, Corners::uniform(5.0)),
        };
        let search = theme
            .input
            .field(InputQuery::new(WidgetState::NONE).variant(InputVariant::Search));
        assert_eq!(
            (search.min_size[1], search.corners),
            (Some(height), corners),
            "{preset:?}"
        );
    }
}

/// The segments and, where its knob was read, the switch follow the control
/// size (macos.md E48; macos-rows.md MAC-RDS-1.4, 1.5, 1.9, 2.2): without the
/// size rules every size is the regular one.
#[test]
fn the_segments_and_the_switch_follow_the_control_size() {
    let sizes = [
        ControlSize::Mini,
        ControlSize::Small,
        ControlSize::Regular,
        ControlSize::Large,
    ];
    for (preset, heights, corners, tracks, knobs) in [
        (
            Preset::MacosMonterey,
            [15.0, 18.0, 22.0, 30.0],
            [5.0; 4],
            [[26.0, 15.0], [32.0, 18.0], [38.0, 22.0], [38.0, 22.0]],
            [13.0, 16.0, 20.0, 20.0],
        ),
        (
            Preset::MacosTahoe,
            [16.0, 20.0, 24.0, 28.0],
            [3.875, 4.875, 6.0, 14.0],
            [[54.0, 24.0]; 4],
            [20.0; 4],
        ),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::light());
        for (i, size) in sizes.into_iter().enumerate() {
            let query: StyleQuery = StyleQuery::new(WidgetState::NONE).size(size);
            let control = &theme.segmented_control;
            assert_eq!(
                (
                    control.segment(query).min_size[1],
                    control.track(query).corners
                ),
                (Some(heights[i]), Corners::uniform(corners[i])),
                "{preset:?} {size:?}"
            );
            let on: StyleQuery = StyleQuery::new(WidgetState::CHECKED).size(size);
            let track = theme.switch.track(on);
            assert_eq!(track.min_size, tracks[i].map(Some), "{preset:?} {size:?}");
            assert_eq!(track.corners, Corners::uniform(tracks[i][1] / 2.0));
            assert_eq!(
                theme.switch.thumb(on).min_size,
                [Some(knobs[i]); 2],
                "{preset:?} {size:?}"
            );
        }
    }
}

#[test]
fn a_primary_button_keeps_the_accent_fill_until_disabled() {
    for (preset, theme) in every_theme() {
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
            let query = ButtonQuery::primary().state(state);
            assert_eq!(
                theme.button.body(query).fill,
                Paint::Solid(theme.colors.accent.fill),
                "{preset:?} {state:?}"
            );
            assert_eq!(
                theme.button.label(query).color,
                theme.colors.accent.foreground,
                "{preset:?} {state:?}"
            );
        }
        let disabled = WidgetState::DISABLED;
        let primary = ButtonQuery::primary().state(disabled | WidgetState::HOVER);
        assert_eq!(
            theme.button.body(primary).fill,
            theme.button.body(ButtonQuery::new(disabled)).fill,
            "{preset:?}"
        );
        assert_eq!(
            theme.button.label(primary).color,
            theme.colors.disabled_text,
            "{preset:?}"
        );
        // Pressed and hovered, the body is the pressed one: hover draws nothing on a push button.
        let pressed_hover = theme
            .button
            .body(ButtonQuery::new(WidgetState::PRESSED | WidgetState::HOVER));
        let pressed = theme.button.body(ButtonQuery::new(WidgetState::PRESSED));
        assert_eq!(
            (pressed_hover.fill, pressed_hover.stroke),
            (pressed.fill, pressed.stroke),
            "{preset:?}"
        );
        let hovered = theme.button.body(ButtonQuery::new(WidgetState::HOVER));
        let rest = theme.button.body(ButtonQuery::new(WidgetState::NONE));
        assert_eq!(
            (hovered.fill, hovered.stroke),
            (rest.fill, rest.stroke),
            "{preset:?}"
        );
    }
}

/// The borderless button draws neither a fill nor an outline at rest,
/// hovered, pressed or disabled, each stated for its state.
#[test]
fn a_flat_button_has_no_fill_and_no_outline() {
    for (preset, theme) in every_theme() {
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::DISABLED,
            WidgetState::DISABLED | WidgetState::PRESSED,
        ] {
            let body = theme.button.body(ButtonQuery::flat().state(state));
            assert_eq!(
                (&body.fill, &body.stroke),
                (&Paint::None, &Stroke::None),
                "{preset:?} {state:?}"
            );
            assert!(
                body.stated.contains(PartStated::FILL),
                "{preset:?} {state:?}"
            );
            if state != WidgetState::NONE {
                assert!(
                    body.from_state.contains(PartStated::FILL),
                    "{preset:?} {state:?}"
                );
            }
        }
    }
}

/// The borderless button's label is the measured one, at rest and hovered
/// and pressed, and on macos-tahoe disabled, each stated for its state; on
/// macos-monterey, where the facts state no disabled label of its own, it is
/// the push button's disabled label.
#[test]
fn the_flat_button_takes_its_measured_labels() {
    use crate::style::TextStated;
    for (preset, scheme, [rest, pressed], disabled) in [
        (
            Preset::MacosTahoe,
            Scheme::Light,
            [0x0000_0080_u32, 0x0000_00d8],
            Some(0x0000_0040_u32),
        ),
        (
            Preset::MacosTahoe,
            Scheme::Dark,
            [0xffff_ff8c, 0xffff_ffd8],
            Some(0xffff_ff40),
        ),
        (
            Preset::MacosMonterey,
            Scheme::Light,
            [0x0000_0080, 0x0000_00d8],
            None,
        ),
        (
            Preset::MacosMonterey,
            Scheme::Dark,
            [0xffff_ff8c, 0xffff_ffd8],
            None,
        ),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(preset).resolve(&ctx);
        let push_disabled = theme
            .button
            .label(ButtonQuery::new(WidgetState::DISABLED))
            .color
            .to_srgb8();
        for (state, want) in [
            (WidgetState::NONE, rest.to_be_bytes()),
            (WidgetState::HOVER, rest.to_be_bytes()),
            (WidgetState::PRESSED, pressed.to_be_bytes()),
            (
                WidgetState::DISABLED,
                disabled.map_or(push_disabled, u32::to_be_bytes),
            ),
        ] {
            let label = theme.button.label(ButtonQuery::flat().state(state));
            assert_eq!(
                label.color.to_srgb8(),
                want,
                "{preset:?} {scheme:?} {state:?}"
            );
            if state != WidgetState::NONE {
                assert!(
                    label.from_state.contains(TextStated::COLOR),
                    "{preset:?} {scheme:?} {state:?}"
                );
            }
        }
    }
}

/// The one pixel of rows 41 and 42 is the controls' line: a checked box or
/// circle has none, so no separator-coloured rim darkens its accent, and the
/// panels' own line stays as thin as it was.
#[test]
fn the_one_pixel_line_is_the_controls_alone() {
    let width = |stroke: &Stroke| match stroke {
        Stroke::Uniform { width, .. } => Some(*width),
        _ => None,
    };
    for (preset, theme) in every_theme() {
        for state in [
            WidgetState::CHECKED,
            WidgetState::CHECKED | WidgetState::HOVER,
            WidgetState::CHECKED | WidgetState::PRESSED,
        ] {
            let edges = [
                theme.checkbox.indicator(state).stroke,
                theme.radio.indicator(state).stroke,
            ];
            assert_eq!(edges, [Stroke::None, Stroke::None], "{preset:?} {state:?}");
        }
        let unchecked = theme.checkbox.indicator(WidgetState::NONE).stroke;
        assert_eq!(width(&unchecked), Some(1.0), "{preset:?}");
        assert_eq!(theme.layout.border_width, 1.0, "{preset:?}");
        let sidebar = theme.sidebar.container(WidgetState::NONE).stroke;
        assert_eq!(width(&sidebar), Some(0.5), "{preset:?}");
        for panel in [
            theme.window.frame(WindowState::default()),
            theme.tooltip.panel,
            theme.popover.panel,
            theme.dialog.panel,
        ] {
            assert_eq!(panel.stroke, Stroke::None, "{preset:?}");
            assert!(panel.stated.contains(PartStated::STROKE), "{preset:?}");
        }
    }
}

/// Each layer of a part's shadow: blur, spread, how far down and how dark.
fn layers(style: &PartStyle) -> Vec<[f32; 4]> {
    let layers = style.shadows.iter().flat_map(|layers| layers.iter());
    layers
        .map(|l| [l.blur, l.spread, l.offset_y, l.color.a])
        .collect()
}

/// A panel's shadow is the line of one pixel round it and the shadow itself
/// (fits.md S9 to S20), the window's weaker where it is not active; without
/// them a light panel has no edge on a light window.
#[test]
fn every_panel_casts_its_fitted_shadow() {
    use Scheme::{Dark, Light};
    let (monterey, tahoe) = (Preset::MacosMonterey, Preset::MacosTahoe);
    for (preset, scheme, lines, alphas) in [
        (
            monterey,
            Light,
            [0.13, 0.12, 0.12, 0.12, 0.08],
            [0.4, 0.25, 0.25, 0.25, 0.2],
        ),
        (
            monterey,
            Dark,
            [0.94, 0.85, 0.84, 0.85, 0.45],
            [0.7, 0.45, 0.31, 0.3, 0.25],
        ),
        (
            tahoe,
            Light,
            [0.15, 0.14, 0.14, 0.27, 0.18],
            [0.4, 0.25, 0.25, 0.25, 0.2],
        ),
        (
            tahoe,
            Dark,
            [0.93, 0.83, 0.83, 0.85, 0.45],
            [0.7, 0.45, 0.31, 0.3, 0.25],
        ),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(preset).resolve(&ctx);
        let away = Theme::preset(preset).resolve(&ctx.with_window_active(false));
        let normal = WindowState::default();
        let panels = [
            theme.window.frame(normal),
            away.window.frame(normal),
            theme.menu.panel(WidgetState::NONE),
            theme.popover.panel.clone(),
            theme.tooltip.panel.clone(),
        ];
        let falls = [
            [40.0, 18.0],
            [24.0, 8.0],
            [16.0, 4.0],
            [16.0, 4.0],
            [8.0, 2.0],
        ];
        for (i, panel) in panels.iter().enumerate() {
            let [blur, down] = falls[i];
            assert_eq!(
                layers(panel),
                [[0.0, 1.0, 0.0, lines[i]], [blur, 0.0, down, alphas[i]]],
                "{preset:?} {scheme:?} {i}"
            );
        }
        assert_eq!(layers(&theme.dialog.panel), layers(&panels[0]));
        let list = theme.combo_box.list(WidgetState::NONE);
        assert_eq!(layers(&list), layers(&panels[2]), "{preset:?}");
    }
}

/// Up to macOS 15 a button's edge is its shadow (fits.md S21 to S23), half as
/// strong when disabled (macos-rows.md MAC-CTL-2.1, 3.1); from macOS 26 no
/// control casts one. With no line and no shadow the white button is lost on
/// a white window.
#[test]
fn a_control_s_shadow_is_macos_15_s_alone() {
    let (none, disabled) = (WidgetState::NONE, WidgetState::DISABLED);
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let monterey = preset == Preset::MacosMonterey;
        let button = |state| layers(&theme.button.body(ButtonQuery::new(state)));
        let rest = match (monterey, scheme) {
            (false, _) => vec![],
            (true, Scheme::Light) => {
                vec![[2.95, -2.44, -0.56, 0.96], [2.15, -3.16, 2.8, 1.0]]
            }
            (true, _) => vec![[2.54, -2.48, -0.86, 1.0], [2.08, -2.56, 1.94, 1.0]],
        };
        assert_eq!(button(none), rest, "{preset:?} {scheme:?}");
        let halves: Vec<[f32; 4]> = rest
            .iter()
            .map(|&[blur, spread, down, alpha]| [blur, spread, down, alpha / 2.0])
            .collect();
        assert_eq!(button(disabled), halves, "{preset:?} {scheme:?}");
        let pop_up = layers(&theme.combo_box.field(disabled));
        assert_eq!(pop_up, halves, "{preset:?} {scheme:?}");
        for state in [none, disabled] {
            let flat = theme.button.body(ButtonQuery::flat().state(state));
            assert!(flat.stated.contains(PartStated::SHADOWS), "{preset:?}");
            assert_eq!(flat.shadows, None, "{preset:?} {scheme:?} {state:?}");
        }

        let dark = monterey && scheme == Scheme::Dark;
        let unchecked = if dark {
            vec![[0.88, 0.16, 0.05, 0.26], [0.77, 0.04, 1.04, 0.1]]
        } else {
            vec![]
        };
        let check = theme.checkbox.indicator(none);
        assert_eq!(layers(&check), unchecked, "{preset:?} {scheme:?}");
        assert!(check.stated.contains(PartStated::SHADOWS), "{preset:?}");
        assert_eq!(layers(&theme.radio.indicator(none)), unchecked);
        // The checked one's glow on macOS 15 was read and not fitted.
        let checked = theme.checkbox.indicator(WidgetState::CHECKED).stated;
        assert_eq!(checked.contains(PartStated::SHADOWS), !monterey);

        let segment = theme.segmented_control.segment(WidgetState::SELECTED);
        let raised = if monterey && scheme == Scheme::Light {
            vec![[0.0, 1.0, 0.0, 0.15], [2.05, -1.46, 1.04, 1.0]]
        } else {
            vec![]
        };
        assert_eq!(layers(&segment), raised, "{preset:?} {scheme:?}");
    }
}

#[test]
fn a_checked_indicator_keeps_its_fill_under_the_pointer() {
    for (preset, theme) in every_theme() {
        let checked = WidgetState::CHECKED;
        let hovered = checked | WidgetState::HOVER;
        assert_eq!(
            theme.checkbox.indicator(hovered),
            theme.checkbox.indicator(checked),
            "{preset:?}"
        );
        assert_eq!(
            theme.radio.indicator(hovered),
            theme.radio.indicator(checked),
            "{preset:?}"
        );
    }
    let monterey = Theme::preset(Preset::MacosMonterey).resolve(&ThemeContext::light());
    assert_ne!(
        monterey.checkbox.indicator(WidgetState::HOVER),
        monterey.checkbox.indicator(WidgetState::NONE)
    );
}

/// The radio button takes the check box's measured fills: hovered as at
/// rest, pressed and checked pressed the check box's, stated.
#[test]
fn a_radio_takes_the_check_box_s_fills() {
    for (preset, theme) in every_theme() {
        let hovered = theme.radio.indicator(WidgetState::HOVER);
        assert!(hovered.from_state.contains(PartStated::FILL), "{preset:?}");
        assert_eq!(
            hovered.fill,
            theme.radio.indicator(WidgetState::NONE).fill,
            "{preset:?}"
        );
        for state in [
            WidgetState::PRESSED,
            WidgetState::CHECKED | WidgetState::PRESSED,
        ] {
            assert_eq!(
                theme.radio.indicator(state).fill,
                theme.checkbox.indicator(state).fill,
                "{preset:?} {state:?}"
            );
        }
        // Hovered and pressed, the chosen one's dot as at rest, stated (os-probe run 45345116763).
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            let dot = theme.radio.dot(state | WidgetState::CHECKED);
            assert!(dot.from_state.contains(PartStated::FILL), "{preset:?}");
            assert_eq!(
                dot.fill,
                theme.radio.dot(WidgetState::CHECKED).fill,
                "{preset:?} {state:?}"
            );
        }
        // Pressed, the circle's own measured edge where one was read, else the rest one.
        let edge = |state: WidgetState| stroke_color(&theme.radio.indicator(state).stroke);
        let expected = match (preset, theme.context.scheme) {
            (Preset::MacosMonterey, Scheme::Light) => {
                Some(Color::from_srgb8(0xc5, 0xc5, 0xc5, 0xf8))
            }
            _ => edge(WidgetState::NONE),
        };
        assert_eq!(edge(WidgetState::PRESSED), expected, "{preset:?}");
    }
}

#[test]
fn a_disabled_look_wins_over_the_pointer_and_the_selection() {
    for (preset, theme) in every_theme() {
        let disabled = WidgetState::DISABLED;
        let selected = ListQuery::new(disabled | WidgetState::SELECTED);
        assert_eq!(
            theme.list.item_label(selected).color,
            theme.colors.disabled_text,
            "{preset:?}"
        );
        for state in [disabled, disabled | WidgetState::HOVER] {
            assert_eq!(
                theme.menu.item_label(state).color,
                theme.colors.disabled_text,
                "{preset:?} {state:?}"
            );
            assert_eq!(
                theme.combo_box.label(state).color,
                theme.colors.disabled_text,
                "{preset:?} {state:?}"
            );
        }
        assert_eq!(
            theme.combo_box.field(disabled | WidgetState::HOVER),
            theme.combo_box.field(disabled),
            "{preset:?}"
        );
        assert_eq!(
            theme.slider.thumb(disabled | WidgetState::HOVER),
            theme.slider.thumb(disabled),
            "{preset:?}"
        );
    }
    let monterey = Theme::preset(Preset::MacosMonterey).resolve(&ThemeContext::light());
    assert_ne!(
        monterey.combo_box.field(WidgetState::DISABLED),
        monterey.combo_box.field(WidgetState::HOVER)
    );
    assert_ne!(
        monterey.slider.thumb(WidgetState::DISABLED),
        monterey.slider.thumb(WidgetState::HOVER)
    );
}

#[test]
fn a_pressed_scroll_handle_wins_over_the_pointer() {
    for (preset, theme) in every_theme() {
        assert_eq!(
            theme
                .scrollbar
                .thumb(WidgetState::PRESSED | WidgetState::HOVER),
            theme.scrollbar.thumb(WidgetState::PRESSED),
            "{preset:?}"
        );
    }
}

/// The toolbar button (os-probe run 45634379188, the toolbar states sheet):
/// its measured corners; at rest the measured fill where the scheme states
/// one, else no fill stated; checked, as an on toggle, no outline and the
/// measured fills and labels, on `macos-tahoe` the accent at rest; checked,
/// hovered and pressed, the pressed look; disabled, the rest fill or none
/// and the measured label, checked or not; the icon's measured colours at
/// rest and hovered, and checked in each state and disabled over every
/// other (os-probe run 45663039135).
#[test]
fn the_toolbar_button_takes_its_measured_states() -> TestResult {
    use crate::style::TextStated;
    let checked = WidgetState::CHECKED;
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(preset).resolve(&ctx);
        let c = constants(preset, scheme);
        let t = &theme.toolbar;
        let corners = match preset {
            Preset::MacosTahoe => Corners::pill(),
            _ => Corners::uniform(5.0),
        };
        for state in [WidgetState::NONE, WidgetState::HOVER, checked] {
            assert_eq!(t.button(state).corners, corners, "{preset:?} {scheme:?}");
        }
        let rest = t.button(WidgetState::NONE);
        assert_eq!(
            (rest.stated.contains(PartStated::FILL), &rest.fill),
            (
                true,
                &c.toolbar_button_rest.map_or(Paint::None, Paint::Solid)
            ),
            "{preset:?} {scheme:?}"
        );
        let (fill, hover, pressed) = c
            .toolbar_checked_off_accent
            .or_else(|| {
                c.toolbar_checked_on_accent
                    .map(|(hover, pressed)| (c.accent, hover, pressed))
            })
            .ok_or_else(|| format!("{preset:?} {scheme:?}: no checked fills"))?;
        let (label, hover_label, pressed_label) = c.toolbar_checked_label;
        for (state, fill, label) in [
            (checked, fill, label),
            (checked | WidgetState::HOVER, hover, hover_label),
            (checked | WidgetState::PRESSED, pressed, pressed_label),
            (
                checked | WidgetState::HOVER | WidgetState::PRESSED,
                pressed,
                pressed_label,
            ),
        ] {
            let body = t.button(state);
            assert_eq!(
                (solid(&body.fill), &body.stroke),
                (Some(fill), &Stroke::None),
                "{preset:?} {scheme:?} {state:?}"
            );
            assert_eq!(
                t.button_label(state).color,
                label,
                "{preset:?} {scheme:?} {state:?}"
            );
        }
        for state in [WidgetState::DISABLED, WidgetState::DISABLED | checked] {
            let body = t.button(state);
            assert_eq!(
                body.fill,
                c.toolbar_button_rest.map_or(Paint::None, Paint::Solid),
                "{preset:?} {scheme:?} {state:?}"
            );
            assert!(
                body.from_state.contains(PartStated::FILL),
                "{preset:?} {scheme:?} {state:?}"
            );
            let label = t.button_label(state);
            assert_eq!(
                label.color, c.toolbar_label_disabled,
                "{preset:?} {scheme:?} {state:?}"
            );
            assert!(label.stated.contains(TextStated::COLOR));
        }
        let (icon, icon_hover) = c.toolbar_icon;
        assert_eq!(
            [
                t.button_icon(WidgetState::NONE).color,
                t.button_icon(WidgetState::HOVER).color
            ],
            [icon, icon_hover],
            "{preset:?} {scheme:?}"
        );
        // Read on macOS 15 alone (macos.md E24).
        let measured = (preset == Preset::MacosMonterey).then(|| {
            hex(if scheme == Scheme::Light {
                0x3c3c3c
            } else {
                0xe5e5e5
            })
        });
        let pressed = t.button_icon(WidgetState::PRESSED);
        assert_eq!(
            pressed
                .from_state
                .contains(IconStated::COLOR)
                .then_some(pressed.color),
            measured,
            "{preset:?} {scheme:?}"
        );
        let (icon, hover_icon, pressed_icon) = c.toolbar_checked_icon;
        for (state, icon) in [
            (checked, icon),
            (checked | WidgetState::HOVER, hover_icon),
            (checked | WidgetState::PRESSED, pressed_icon),
            (
                checked | WidgetState::HOVER | WidgetState::PRESSED,
                pressed_icon,
            ),
            (WidgetState::DISABLED, c.toolbar_icon_disabled),
            (WidgetState::DISABLED | checked, c.toolbar_icon_disabled),
            (
                WidgetState::DISABLED | WidgetState::HOVER,
                c.toolbar_icon_disabled,
            ),
        ] {
            let style = t.button_icon(state);
            assert_eq!(style.color, icon, "{preset:?} {scheme:?} {state:?}");
            assert!(
                style.from_state.contains(IconStated::COLOR),
                "{preset:?} {scheme:?} {state:?}"
            );
        }
    }
    Ok(())
}

/// `macos-monterey`'s checked toolbar button keeps its grey fills, label and
/// icon under a custom accent the reader reads: under the red accent the
/// on toggle reads as under the default one (os-probe run 45663039135,
/// macOS 15, `os-probe-macos-15-controls-accent/controls-toolbar_states_sheet.toml`,
/// 48 of 48 entries equal), so the fills are not dropped with the ones
/// measured on the default accent ([`drop_accent_measurements`]).
#[test]
fn monterey_s_checked_toolbar_button_keeps_its_greys_under_a_custom_accent() -> TestResult {
    use crate::reader::cases::macos_cases;
    use crate::reader::macos::snapshot_from_settings;
    let checked = WidgetState::CHECKED;
    let cases = macos_cases();
    let (_, settings, _) = cases
        .iter()
        .find(|(name, ..)| *name == "a custom accent, light")
        .ok_or("no reader case \"a custom accent, light\"")?;
    let snapshot = snapshot_from_settings(settings);
    assert_eq!(snapshot.preset, Preset::MacosMonterey);
    let theme = Theme::preset(snapshot.preset)
        .with_system_overrides(snapshot.overrides)
        .resolve(&snapshot.context);
    let c = constants(Preset::MacosMonterey, Scheme::Light);
    assert_ne!(theme.colors.accent.fill, c.accent, "the custom accent");
    let (fill, hover, pressed) = c
        .toolbar_checked_off_accent
        .ok_or("macos-monterey states no grey checked fills")?;
    let (label, hover_label, pressed_label) = c.toolbar_checked_label;
    let (icon, hover_icon, pressed_icon) = c.toolbar_checked_icon;
    let t = &theme.toolbar;
    for (state, fill, label, icon) in [
        (checked, fill, label, icon),
        (checked | WidgetState::HOVER, hover, hover_label, hover_icon),
        (
            checked | WidgetState::PRESSED,
            pressed,
            pressed_label,
            pressed_icon,
        ),
    ] {
        assert_eq!(
            (
                solid(&t.button(state).fill),
                t.button_label(state).color,
                t.button_icon(state).color
            ),
            (Some(fill), label, icon),
            "{state:?}"
        );
    }
    Ok(())
}

/// The overlay knob states no fill at rest (no source states one) and the
/// measured one hovered and pressed; the legacy knob its measured rest fill,
/// hovered and pressed its active one, and the track each style's (os-probe
/// run 45252258079, `*.scroller_knob_*`), each as wide as its style's
/// (macos.md 22 to 24).
#[test]
fn the_scroll_handle_follows_the_scroller_s_style() {
    for (preset, scheme, [overlay_active, rest, active, track], [idle, wide, legacy]) in [
        (
            Preset::MacosMonterey,
            Scheme::Light,
            [0x6a6a_6adf_u32, 0xc2c2_c2ff, 0x7d7d_7dff, 0xfafa_faff],
            [7.0_f32, 11.0, 8.0],
        ),
        (
            Preset::MacosMonterey,
            Scheme::Dark,
            [0xf8f8_f893, 0xf7f7_f75a, 0xfbfb_fb89, 0xc9c9_c913],
            [7.0, 11.0, 8.0],
        ),
        (
            Preset::MacosTahoe,
            Scheme::Light,
            [0x0000_0085, 0x0000_0085, 0x0000_0085, 0x0000_000c],
            [6.0, 11.0, 11.0],
        ),
        (
            Preset::MacosTahoe,
            Scheme::Dark,
            [0xffff_ff91, 0xffff_ff91, 0xffff_ff91, 0xffff_ff0c],
            [6.0, 11.0, 11.0],
        ),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        for (overlay, rest, active, track, widths) in [
            (true, None, srgb8(overlay_active), srgb8(0), [idle, wide]),
            (
                false,
                Some(srgb8(rest)),
                srgb8(active),
                srgb8(track),
                [legacy; 2],
            ),
        ] {
            let system = SystemOverrides {
                overlay_scrollbars: Some(overlay),
                ..SystemOverrides::default()
            };
            let theme = Theme::preset(preset)
                .with_system_overrides(system)
                .resolve(&ctx);
            assert_eq!(
                solid(&theme.scrollbar.track(WidgetState::NONE).fill),
                Some(track),
                "{preset:?} {scheme:?} overlay {overlay}"
            );
            let at_rest = theme.scrollbar.thumb(WidgetState::NONE);
            assert_eq!(
                rest,
                at_rest
                    .stated
                    .contains(PartStated::FILL)
                    .then(|| solid(&at_rest.fill))
                    .flatten(),
                "{preset:?} {scheme:?} overlay {overlay}"
            );
            for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                assert_eq!(
                    solid(&theme.scrollbar.thumb(state).fill),
                    Some(active),
                    "{preset:?} {scheme:?} overlay {overlay} {state:?}"
                );
            }
            for (state, width) in [
                (WidgetState::NONE, widths[0]),
                (WidgetState::HOVER, widths[1]),
                (WidgetState::PRESSED, widths[1]),
            ] {
                for (orientation, size) in [
                    (Orientation::Vertical, [Some(width), None]),
                    (Orientation::Horizontal, [None, Some(width)]),
                ] {
                    let thumb = theme
                        .scrollbar
                        .thumb(StyleQuery::from(state).orientation(orientation));
                    assert_eq!(
                        (thumb.min_size, thumb.max_size),
                        (size, size),
                        "{preset:?} {scheme:?} overlay {overlay} {state:?} {orientation:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_selected_item_wins_over_the_pointer() {
    for (preset, theme) in every_theme() {
        let selected = WidgetState::SELECTED;
        let hovered = selected | WidgetState::HOVER;
        assert_eq!(
            theme.tab.tab(hovered),
            theme.tab.tab(selected),
            "{preset:?}"
        );
        assert_eq!(
            theme.sidebar.item(hovered),
            theme.sidebar.item(selected),
            "{preset:?}"
        );
        assert_eq!(
            theme.sidebar.item_label(hovered),
            theme.sidebar.item_label(selected),
            "{preset:?}"
        );
        assert_eq!(
            theme.segmented_control.segment(hovered),
            theme.segmented_control.segment(selected),
            "{preset:?}"
        );
        assert_eq!(
            theme.segmented_control.label(hovered),
            theme.segmented_control.label(selected),
            "{preset:?}"
        );
    }
    for (preset, theme) in every_theme() {
        let selected = WidgetState::SELECTED;
        let pressed = selected | WidgetState::PRESSED;
        assert_eq!(
            theme.tab.tab(pressed),
            theme.tab.tab(selected),
            "{preset:?}"
        );
        assert_eq!(
            theme.segmented_control.segment(pressed),
            theme.segmented_control.segment(selected),
            "{preset:?}"
        );
        assert_ne!(
            theme.tab.tab(WidgetState::PRESSED),
            theme.tab.tab(selected),
            "{preset:?}"
        );
        assert_ne!(
            theme.segmented_control.segment(WidgetState::PRESSED),
            theme.segmented_control.segment(selected),
            "{preset:?}"
        );
    }
}

/// The on track keeps the accent under the pointer; disabled, the off track
/// takes its own fill and the on track the accent at the preset's alpha
/// (0x80 on `macos-monterey`, 0x73 on `macos-tahoe`); no state draws an
/// outline; the disabled knob is one colour on and off.
#[test]
fn the_switch_s_disabled_look_wins_and_no_track_has_an_outline() {
    for (preset, theme) in every_theme() {
        let alpha = match preset {
            Preset::MacosTahoe => 0x73,
            _ => 0x80,
        };
        let on = WidgetState::CHECKED;
        let off_disabled = WidgetState::DISABLED;
        let on_disabled = off_disabled | on;
        assert_eq!(
            theme.switch.track(on | WidgetState::HOVER),
            theme.switch.track(on),
            "{preset:?}"
        );
        assert_eq!(
            theme.switch.track(off_disabled | WidgetState::HOVER),
            theme.switch.track(off_disabled),
            "{preset:?}"
        );
        let [r, g, b, _] = theme.colors.accent.fill.to_srgb8();
        for state in [on_disabled, on_disabled | WidgetState::HOVER] {
            assert_eq!(
                theme.switch.track(state).fill,
                Paint::Solid(Color::from_srgb8(r, g, b, alpha)),
                "{preset:?} {state:?}"
            );
        }
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            on,
            on | WidgetState::HOVER,
            off_disabled,
            on_disabled,
        ] {
            assert_eq!(
                theme.switch.track(state).stroke,
                Stroke::None,
                "{preset:?} {state:?}"
            );
            assert_eq!(
                theme.switch.thumb(state).stroke,
                Stroke::None,
                "{preset:?} {state:?}"
            );
        }
        // The same look; the on thumb's size is the `CHECKED` rule's, so its bits differ.
        let look = |state: WidgetState| PartStyle {
            from_state: PartStated::default(),
            ..theme.switch.thumb(state)
        };
        assert_eq!(look(on_disabled), look(off_disabled), "{preset:?}");
    }
}

#[test]
fn an_inactive_window_has_its_preset_s_inactive_title_bar() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let state = WindowState::default();
        let title_bar = |preset: Preset, active: bool| {
            Theme::preset(preset)
                .resolve(&ctx.clone().with_window_active(active))
                .window
                .title_bar(state)
        };
        assert_ne!(
            title_bar(Preset::MacosMonterey, false),
            title_bar(Preset::MacosMonterey, true)
        );
        assert_eq!(
            title_bar(Preset::MacosTahoe, false),
            title_bar(Preset::MacosTahoe, true)
        );
    }
}

/// The close, the minimize and the zoom button lead the title bar, circles of
/// their size, each in its colour in the key window and all in one in
/// another, the zoomed window's button the zoom button's; the title is
/// dimmed there, unless a palette states the text (macos.md E15; the colours
/// macos-rows.md F2W-2.3, 2.4).
#[test]
fn the_title_bar_holds_its_buttons_and_its_title() {
    const KINDS: [CaptionButtonKind; 3] = [
        CaptionButtonKind::Close,
        CaptionButtonKind::Minimize,
        CaptionButtonKind::Maximize,
    ];
    let state = WindowState::default();
    // Each fill and edge: close, minimize, zoom, then all three in a window that is not key.
    for (preset, scheme, [diameter, gap], fills, edges) in [
        (
            Preset::MacosMonterey,
            Scheme::Light,
            [12.0, 8.0],
            [0xff5f57, 0xfebc2e, 0x28c840, 0xcacaca],
            Some([0xdf3d35, 0xdf9b0b, 0x06a61d, 0xa6a6a6]),
        ),
        (
            Preset::MacosMonterey,
            Scheme::Dark,
            [12.0, 8.0],
            [0xff5f57, 0xfebc2e, 0x28c840, 0x484848],
            None,
        ),
        (
            Preset::MacosTahoe,
            Scheme::Light,
            [14.0, 9.0],
            [0xff5c5f, 0xfac800, 0x34c759, 0xdcdcdc],
            Some([0xff3337, 0xf8ba00, 0x01b930, 0xd3d3d3]),
        ),
        (
            Preset::MacosTahoe,
            Scheme::Dark,
            [14.0, 9.0],
            [0xff5c5f, 0xfac800, 0x34c759, 0x3e3e3e],
            Some([0xec2124, 0xe6a800, 0x00a61d, 0x474747]),
        ),
    ] {
        for active in [true, false] {
            let ctx = ThemeContext::default()
                .with_scheme(scheme)
                .with_window_active(active);
            let theme = Theme::preset(preset).resolve(&ctx);
            let window = &theme.window;
            assert_eq!(
                window.caption_layout,
                Some(CaptionLayout::new(Arc::from(KINDS), Arc::from([])))
            );
            let button = |kind| window.caption_button(kind, WidgetState::NONE);
            for (at, kind) in KINDS.into_iter().enumerate() {
                let style = button(kind);
                let size = [Some(diameter); 2];
                assert_eq!((style.min_size, style.max_size), (size, size));
                assert_eq!(style.corners, Corners::pill());
                assert_eq!(style.margin, Edges::new(gap, 0.0, 0.0, gap));
                let at = if active { at } else { 3 };
                assert_eq!(
                    (solid(&style.fill), stroke_color(&style.stroke)),
                    (Some(hex(fills[at])), edges.map(|edges| hex(edges[at]))),
                    "{preset:?} {scheme:?} {kind:?} active {active}"
                );
            }
            assert_eq!(
                button(CaptionButtonKind::Restore),
                button(CaptionButtonKind::Maximize)
            );
            // In the key window labelColor; in another, the colour derived from the ink, not the
            // ink itself (#a4a4a4, #656565, #b8b8b8, #5c5c5c; macos-rows.md F2W-3.4).
            let title = match (active, preset, scheme) {
                (true, _, Scheme::Light) => srgb8(0x0000_00d8),
                (true, _, _) => srgb8(0xffff_ffd8),
                (false, Preset::MacosMonterey, Scheme::Light) => hex(0x979797),
                (false, Preset::MacosMonterey, _) => hex(0x7e7e7e),
                (false, _, Scheme::Light) => hex(0xa3a3a3),
                (false, ..) => hex(0x808080),
            };
            assert_eq!(window.title(state).color, title, "{preset:?} {scheme:?}");
            let p = distinct_palette(scheme);
            let recoloured = Theme::preset(preset).with_palette(p.clone()).resolve(&ctx);
            assert_eq!(recoloured.window.title(state).color, p.foreground);
        }
    }
}

/// Right to left moves the pop-up button's padding from its left to its
/// right side, and, as the title bar follows the whole context's direction,
/// the margin of its buttons likewise; it changes nothing else.
#[test]
fn right_to_left_mirrors_the_pop_up_button_s_and_the_title_bar_s_sides_alone() {
    for preset in [Preset::MacosMonterey, Preset::MacosTahoe] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(preset);
            let ltr = theme.resolve(&ctx);
            let rtl = theme.resolve(&ctx.clone().with_direction(Direction::Rtl));
            let field = |t: &ResolvedTheme| t.combo_box.field(WidgetState::NONE);
            let (l, r) = (field(&ltr), field(&rtl));
            assert_eq!(r.padding.right, l.padding.left, "{preset:?}");
            assert_eq!(r.padding.top, l.padding.top, "{preset:?}");
            assert_eq!(r.padding.bottom, l.padding.bottom, "{preset:?}");
            assert_ne!(r.stated, l.stated, "{preset:?}");
            let close = |t: &ResolvedTheme| {
                t.window
                    .caption_button(CaptionButtonKind::Close, WidgetState::NONE)
            };
            let (l, r) = (close(&ltr).margin, close(&rtl).margin);
            assert_eq!(
                [r.top, r.right, r.bottom, r.left],
                [l.top, l.left, l.bottom, l.right],
                "{preset:?}"
            );
            let mut same = rtl.clone();
            same.context = ltr.context.clone();
            same.combo_box = ltr.combo_box.clone();
            same.window = ltr.window.clone();
            assert_eq!(same, ltr, "{preset:?}");
        }
    }
}

/// The text scale of the test below.
const TEXT_SCALE_TWO: f32 = 2.0;

/// The text scale is linear on macOS and not rounded: at 2.0 every font size
/// and line height is twice the one at 1.0, each `defined_size` stays the
/// unscaled size, and the layout, the icons and a widget's body do not change.
#[test]
fn at_text_scale_2_every_font_size_is_doubled() -> TestResult {
    for preset in [Preset::MacosMonterey, Preset::MacosTahoe] {
        for scheme in [Scheme::Light, Scheme::Dark] {
            let ctx = ThemeContext::default().with_scheme(scheme);
            let base = Theme::preset(preset).resolve(&ctx);
            let double = Theme::preset(preset).resolve(&ctx.with_text_scale(TEXT_SCALE_TWO));
            let slots = |t: &ResolvedTheme| -> Result<Vec<TextStyle>, String> {
                let entry = |slot: &Option<TextStyle>, name: &str| {
                    slot.clone().ok_or_else(|| format!("no {name}"))
                };
                Ok(vec![
                    t.typography.body.clone(),
                    t.typography.monospace.clone(),
                    entry(&t.typography.display, "display")?,
                    entry(&t.typography.title1, "title1")?,
                    entry(&t.typography.headline, "headline")?,
                    entry(&t.typography.caption, "caption")?,
                    t.button.label(ButtonQuery::new(WidgetState::NONE)),
                    t.tooltip.text.clone(),
                    t.dialog.title.clone(),
                    t.menu.item_label(WidgetState::NONE),
                    t.window.title(WindowState::default()),
                ])
            };
            for (one, two) in slots(&base)?.into_iter().zip(slots(&double)?) {
                let size = one.defined_size.ok_or("no defined size")?;
                assert_eq!(two.defined_size, Some(size), "{preset:?} {scheme:?}");
                assert_eq!(
                    two.size_px,
                    one.size_px * TEXT_SCALE_TWO,
                    "{preset:?} {scheme:?}"
                );
                assert_eq!(
                    two.line_height,
                    one.line_height * TEXT_SCALE_TWO,
                    "{preset:?} {scheme:?}"
                );
            }
            let rest = ButtonQuery::new(WidgetState::NONE);
            assert_eq!(double.button.body(rest), base.button.body(rest));
            assert_eq!(double.layout, base.layout);
            assert_eq!(double.icons, base.icons);
        }
    }
    Ok(())
}

/// The sheet fades in, on macOS 26 growing too (measured/macos.md R5); under
/// Reduce Motion it comes in one frame (macos.md E49), and
/// `MotionPreference::None` sets `DialogEntranceStyle::None` as well. The
/// presets state no motion token.
#[test]
fn the_dialog_enters_as_its_generation_s_and_at_once_under_less_motion() {
    for preset in [Preset::MacosMonterey, Preset::MacosTahoe] {
        let resolve = |motion: MotionPreference| {
            Theme::preset(preset).resolve(&ThemeContext::light().with_motion(motion))
        };
        let full = match preset {
            Preset::MacosTahoe => DialogEntranceStyle::ScaleFade,
            _ => DialogEntranceStyle::Fade,
        };
        for (motion, entrance) in [
            (MotionPreference::Full, full),
            (MotionPreference::Reduced, DialogEntranceStyle::None),
            (MotionPreference::None, DialogEntranceStyle::None),
        ] {
            let theme = resolve(motion);
            assert_eq!(
                theme.dialog.entrance,
                Some(entrance),
                "{preset:?} {motion:?}"
            );
            assert_eq!(theme.motion_tokens, MotionTokens::default());
        }
        let grows_from = resolve(MotionPreference::Full).dialog.entrance_scale;
        let measured = (preset == Preset::MacosTahoe).then_some(0.84);
        assert_eq!(grows_from, measured, "{preset:?}");
    }
}

/// The spinner is AppKit's wheel of eight spokes, each one paler than the
/// one before it against the turning direction (macos.md E29), and it turns
/// under less motion as the busy bar moves (macos.md E49). Without the
/// preset's spokes a connector draws the crate's arc; without
/// `ignores_motion` the wheel stands still under Reduce Motion.
#[test]
fn the_spinner_is_a_wheel_of_spokes_that_turns_under_reduced_motion() {
    for (preset, theme) in every_theme() {
        let spinner = &theme.spinner;
        assert_eq!(spinner.kind, Some(SpinnerKind::Spokes), "{preset:?}");
        assert_eq!(spinner.ignores_motion, Some(true), "{preset:?}");
        let opacities = spinner.spokes.as_ref().map(|s| s.opacities.to_vec());
        let opacities = opacities.unwrap_or_default();
        assert_eq!(opacities.len(), 8, "{preset:?}");
        assert!(opacities.is_sorted_by(|a, b| a > b), "{preset:?}");
    }
}

/// The busy bar's fill slides to and fro up to macOS 15 and grows and
/// shrinks on macOS 26 (macos.md E50); unstated, a connector draws its
/// toolkit's own run.
#[test]
fn the_busy_bar_moves_as_its_generation_s() {
    for (preset, theme) in every_theme() {
        let motion = theme.progress_bar.busy_motion;
        if preset == Preset::MacosTahoe {
            assert_eq!(motion, Some(BusyMotion::GrowShrink));
        } else {
            let slides = matches!(motion, Some(BusyMotion::Slide { length }) if length < 0.5);
            assert!(slides, "{motion:?}");
        }
    }
}

/// The check box and the radio button in every control size, the mark as
/// large as its box (macos.md E48, macos-rows.md MAC-RDS-1.8, fits.md C2):
/// without the size rules a small box holds the regular one's mark.
#[test]
fn the_check_box_and_its_mark_follow_the_control_size() {
    let sizes = [
        ControlSize::Mini,
        ControlSize::Small,
        ControlSize::Regular,
        ControlSize::Large,
    ];
    for (preset, widths, corners, strokes, dots) in [
        (
            Preset::MacosMonterey,
            [10.0, 12.0, 14.0, 16.0],
            [3.5; 4],
            [1.5, 1.7, 2.0, 2.4],
            [4.0, 4.5, 6.0, 6.0],
        ),
        (
            Preset::MacosTahoe,
            [12.0, 14.0, 16.0, 18.0],
            [3.5, 4.5, 5.5, 6.5],
            [1.55, 1.85, 2.0, 2.25],
            [4.0, 5.0, 5.0, 5.0],
        ),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::light());
        for (i, size) in sizes.into_iter().enumerate() {
            let on: StyleQuery = StyleQuery::new(WidgetState::CHECKED).size(size);
            let side = [Some(widths[i]); 2];
            let check = theme.checkbox.indicator(on);
            assert_eq!(check.min_size, side, "{preset:?} {size:?}");
            assert_eq!(check.corners, Corners::uniform(corners[i]));
            assert_eq!(theme.radio.indicator(on).min_size, side);
            let mark = theme.checkbox.checkmark(on);
            assert_eq!(mark.size, widths[i], "{preset:?} {size:?}");
            assert_eq!(mark.stroke_width, Some(strokes[i]));
            let dot = theme.radio.dot(on).min_size;
            assert_eq!(dot, [Some(dots[i]); 2], "{preset:?} {size:?}");
        }
    }
}

/// The marks are AppKit's as fitted (fits.md M9 to M14), round at their ends
/// and corners; unstated, a toolkit draws its own.
#[test]
fn the_marks_are_the_fitted_ones() {
    for (preset, theme) in every_theme() {
        let tahoe = preset == Preset::MacosTahoe;
        let line = |points: [[f32; 2]; 3]| MarkShape::Lines {
            lines: Arc::from([Arc::from(points)]),
            round: true,
        };
        let check = if tahoe {
            [[0.25, 0.545], [0.432, 0.755], [0.736, 0.293]]
        } else {
            [[0.233, 0.56], [0.429, 0.787], [0.76, 0.291]]
        };
        assert_eq!(theme.marks.check, Some(line(check)), "{preset:?}");
        assert!(matches!(theme.marks.mixed, Some(MarkShape::Boxes { .. })));
        assert_eq!(theme.marks.arrow.is_some(), tahoe, "{preset:?}");
        let triangle = [[0.089, 0.291], [0.491, 0.709], [0.911, 0.294]];
        assert_eq!(theme.expander.arrow_shape, Some(line(triangle)));
        let arrow = theme.expander.arrow(WidgetState::NONE);
        assert_eq!((arrow.size, arrow.stroke_width), (9.0, Some(1.44)));
    }
}

/// The pop-up button's double chevron, white on the accent square up to
/// macOS 15 and on the bezel after it, and the button's height in every
/// control size (macos.md 112; fits.md M15, M16; macos-rows.md MAC-RDS-1.3,
/// 1.4); disabled, the square is gone (MAC-CTL-3.1). Without the square the
/// white chevron lies on a white button.
#[test]
fn the_pop_up_button_s_chevron_lies_on_the_accent_square_up_to_macos_15() {
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let combo = &theme.combo_box;
        let tahoe = preset == Preset::MacosTahoe;
        let lines = match &combo.chevron_shape {
            Some(MarkShape::Lines { lines, round }) => Some((lines.len(), *round)),
            _ => None,
        };
        assert_eq!(lines, Some((2, tahoe)), "{preset:?}");
        let sized = |size| StyleQuery::new(WidgetState::NONE).size(size);
        let heights = if tahoe {
            [16.0, 20.0, 24.0, 28.0]
        } else {
            [13.0, 16.0, 20.0, 28.0]
        };
        for ((size, height), side) in [
            ControlSize::Mini,
            ControlSize::Small,
            ControlSize::Regular,
            ControlSize::Large,
        ]
        .into_iter()
        .zip(heights)
        .zip([9.0, 12.0, 16.0, 24.0])
        {
            let field = combo.field(sized(size));
            assert_eq!(field.min_size[1], Some(height), "{preset:?} {size:?}");
            let square = combo.arrow_area(sized(size));
            let side = (!tahoe).then_some(side);
            assert_eq!(square.min_size, [side; 2], "{preset:?} {size:?}");
        }
        let square = |state| solid(&combo.arrow_area(state).fill);
        let accent = (!tahoe).then_some(theme.colors.accent.fill);
        assert_eq!(square(WidgetState::NONE), accent, "{preset:?} {scheme:?}");
        assert_eq!(square(WidgetState::DISABLED), None, "{preset:?}");
        if !tahoe {
            let chevron = |state| combo.chevron(state).color;
            assert_eq!(chevron(WidgetState::NONE), hex(0xffffff));
            assert_ne!(chevron(WidgetState::DISABLED), hex(0xffffff));
            assert_eq!(combo.arrow_area(WidgetState::NONE).margin.right, 2.0);
        }
        assert_eq!(
            combo.item_icon(WidgetState::NONE).size,
            theme.menu.icon(WidgetState::NONE).size
        );
    }
}

/// The split view's divider, clear itself, shows a dot in its middle
/// (macos.md 77, E27); without it nothing says where to take hold.
#[test]
fn the_divider_holds_a_dot() {
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
            let grip = theme.splitter.grip(state);
            let color = srgb8(if scheme == Scheme::Light {
                0x0000_001a
            } else {
                0xffff_ff1a
            });
            assert_eq!(solid(&grip.fill), Some(color), "{preset:?} {scheme:?}");
            assert_eq!(grip.min_size, [Some(6.0); 2], "{preset:?}");
            assert_eq!(grip.corners, Corners::pill(), "{preset:?}");
        }
    }
}

/// The keys and presses are AppKit's (macos-rows.md F2I-1 to F2I-11, F2F-2,
/// MAC-30.1), the title stands where its generation puts it (macos.md E14)
/// and the sidebar follows the window (MAC-RDS-5.3); unstated, each is the
/// toolkit's own.
#[test]
fn the_controls_answer_as_app_kit_s() {
    for (preset, theme) in every_theme() {
        assert_eq!(
            theme.list.interaction,
            Some(ListInteraction::NsTableView),
            "{preset:?}"
        );
        assert_eq!(theme.list.takes_focus_at_press, Some(true), "{preset:?}");
        assert_eq!(
            theme.sidebar.interaction,
            Some(SidebarInteraction::NsOutlineView)
        );
        assert_eq!(theme.menu.interaction, Some(MenuInteraction::NsMenu));
        assert_eq!(
            theme.combo_box.interaction,
            Some(ComboBoxInteraction::NsPopUpButton)
        );
        for field in [&theme.input, &theme.text_area] {
            assert_eq!(field.interaction, Some(InputInteraction::NsTextField));
        }
        assert_eq!(theme.toolbar.button_focus, Some(ButtonFocus::Never));
        let underline = theme.typography.mnemonic_underline;
        assert_eq!(underline, Some(MnemonicUnderline::Off), "{preset:?}");
        let place = if preset == Preset::MacosTahoe {
            TitleAlign::Start
        } else {
            TitleAlign::Center
        };
        assert_eq!(theme.window.title_place, Some(place), "{preset:?}");
        let width = theme.sidebar.width;
        assert_eq!(width.map(|w| w.in_window(800.0)), Some(140.0));
        assert_eq!(width.map(|w| w.in_window(2000.0)), Some(300.0));
    }
}

// ---------------------------------------------------------------------------
// The palette and the explicit accent
// ---------------------------------------------------------------------------

/// The 8-bit opaque colour `0xRRGGBB`.
fn hex(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::from_srgb8(r, g, b, u8::MAX)
}

/// The red accent's `controlAccentColor` in light (`accent-decision.md`,
/// F8; the OS probe's `accent-red` reads).
const RED: u32 = 0xe0383e;

/// Every preset with each of its schemes.
fn every_scheme() -> [(Preset, Scheme); 4] {
    [
        (Preset::MacosMonterey, Scheme::Light),
        (Preset::MacosMonterey, Scheme::Dark),
        (Preset::MacosTahoe, Scheme::Light),
        (Preset::MacosTahoe, Scheme::Dark),
    ]
}

/// The constants of `preset`'s generation.
fn generation(preset: Preset) -> Generation {
    match preset {
        Preset::MacosTahoe => TAHOE,
        _ => MONTEREY,
    }
}

/// The constants of `preset` for `scheme`.
fn constants(preset: Preset, scheme: Scheme) -> SchemeColors {
    let g = generation(preset);
    match scheme {
        Scheme::Light => g.light,
        Scheme::Dark => g.dark,
    }
}

/// A palette for `scheme` whose every slot has a colour of its own.
fn distinct_palette(scheme: Scheme) -> Palette {
    Palette {
        name: Arc::from("distinct"),
        scheme,
        window_bg: hex(0xf0e0d0),
        view_bg: hex(0xfaf5f0),
        surface_bg: hex(0xe8f0e8),
        header_bg: hex(0xd8d0f0),
        sidebar_bg: hex(0xe0f0f8),
        tooltip_bg: hex(0xf8f0c0),
        foreground: hex(0x201810),
        foreground_muted: hex(0x605850),
        border: hex(0xa09080),
        divider: hex(0xb0a8a0),
        accent: hex(0x8020c0),
        accent_fg: hex(0xfff8e0),
        selection_bg: hex(0x40a060),
        selection_fg: hex(0x002010),
        link: hex(0x1040a0),
        caret: hex(0xc04010),
        error: hex(0xc00020),
        warning: hex(0xc08000),
        success: hex(0x208020),
        info: hex(0x2080c0),
    }
}

/// `accent` at the focus ring's alpha.
fn ring(accent: Color) -> Color {
    accent.with_alpha(f32::from(FOCUS_RING_ALPHA) / f32::from(u8::MAX))
}

/// The colour of a solid paint.
fn solid(paint: &Paint) -> Option<Color> {
    match paint {
        Paint::Solid(color) => Some(*color),
        _ => None,
    }
}

/// The colour of a uniform stroke.
fn stroke_color(stroke: &Stroke) -> Option<Color> {
    match stroke {
        Stroke::Uniform { color, .. } => Some(*color),
        _ => None,
    }
}

/// Every colour `preset`'s theme draws in the accent's fill, each by its
/// name: the checked fills, the slider's and the progress bar's fill, and
/// the selected segment where the scheme states no fill of its own for it.
fn accent_fills(
    preset: Preset,
    scheme: Scheme,
    theme: &ResolvedTheme,
) -> Vec<(&'static str, Option<Color>)> {
    let checked = WidgetState::CHECKED;
    let mut fills = vec![
        (
            "primary button",
            solid(&theme.button.body(ButtonQuery::primary()).fill),
        ),
        (
            "checked check box",
            solid(&theme.checkbox.indicator(checked).fill),
        ),
        (
            "checked radio button",
            solid(&theme.radio.indicator(checked).fill),
        ),
        ("on switch", solid(&theme.switch.track(checked).fill)),
        (
            "slider's filled part",
            solid(&theme.slider.active_track(WidgetState::NONE).fill),
        ),
        (
            "progress",
            solid(&theme.progress_bar.fill(WidgetState::NONE).fill),
        ),
    ];
    if constants(preset, scheme).segmented_active.is_none() {
        fills.push((
            "selected segment",
            solid(&theme.segmented_control.segment(WidgetState::SELECTED).fill),
        ));
    }
    if constants(preset, scheme)
        .toolbar_checked_off_accent
        .is_none()
    {
        fills.push((
            "checked toolbar button",
            solid(&theme.toolbar.button(checked).fill),
        ));
    }
    fills
}

/// Every text and mark `preset`'s theme draws on the accent's fill, each by
/// its name.
fn on_accent(
    preset: Preset,
    scheme: Scheme,
    theme: &ResolvedTheme,
) -> Vec<(&'static str, Option<Color>)> {
    let checked = WidgetState::CHECKED;
    let mut marks = vec![
        (
            "primary button's label",
            Some(theme.button.label(ButtonQuery::primary()).color),
        ),
        ("check mark", Some(theme.checkbox.checkmark(checked).color)),
        ("radio button's dot", solid(&theme.radio.dot(checked).fill)),
    ];
    if constants(preset, scheme)
        .segmented_active_foreground
        .is_none()
    {
        marks.push((
            "selected segment's label",
            Some(theme.segmented_control.label(WidgetState::SELECTED).color),
        ));
    }
    marks
}

/// The disabled on switch's track.
fn disabled_on_track(theme: &ResolvedTheme) -> Option<Color> {
    solid(
        &theme
            .switch
            .track(WidgetState::DISABLED | WidgetState::CHECKED)
            .fill,
    )
}

/// An explicit accent is written as given (`accent-decision.md`, M1-M6):
/// the accent's fill and every use of it, the disabled on switch's track at
/// the generation's alpha, the selection, the text selection with the
/// selection's text, the focus ring at alpha 0x7F and the caret; the link,
/// the status colours, the unfocused selection and the two texts keep the
/// preset's.
#[test]
fn an_explicit_accent_is_written_as_given() {
    let accent = hex(RED);
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let plain = Theme::preset(preset).resolve(&ctx);
        let theme = Theme::preset(preset).with_accent(accent).resolve(&ctx);
        for (name, got) in accent_fills(preset, scheme, &theme) {
            assert_eq!(got, Some(accent), "{preset:?} {scheme:?} {name}");
        }
        let alpha = match preset {
            Preset::MacosTahoe => 0x73,
            _ => 0x80,
        };
        assert_eq!(
            disabled_on_track(&theme).map(Color::to_srgb8),
            Some([0xe0, 0x38, 0x3e, alpha]),
            "{preset:?} {scheme:?}"
        );
        assert_eq!(
            theme.colors.focus_ring.to_srgb8(),
            [0xe0, 0x38, 0x3e, 0x7f],
            "{preset:?} {scheme:?}"
        );
        assert_eq!(
            stroke_color(&theme.focus_ring.stroke),
            Some(theme.colors.focus_ring),
            "{preset:?} {scheme:?}"
        );
        let mut want = plain.colors.clone();
        want.accent.fill = accent;
        want.selection.background = accent;
        want.text_selection = SelectionColors::new(
            accent,
            plain.colors.selection.foreground,
            plain.colors.text_selection.unfocused_background,
            plain.colors.text_selection.unfocused_foreground,
        );
        want.focus_ring = ring(accent);
        want.caret = accent;
        assert_eq!(theme.colors, want, "{preset:?} {scheme:?}");
        assert_eq!(
            solid(
                &theme
                    .list
                    .highlight(ListQuery::new(WidgetState::SELECTED))
                    .fill
            ),
            Some(accent),
            "{preset:?} {scheme:?}"
        );
        assert_eq!(
            theme.menu.item_label(WidgetState::HOVER).color,
            plain.menu.item_label(WidgetState::HOVER).color,
            "{preset:?} {scheme:?}"
        );
    }
}

/// The system's settings of `scheme` holding the default accent's reads of
/// macOS 14 (`accent-decision.md`, F8): the accent, the selection's
/// background, the text selection's background, the focus ring and the
/// caret; the two texts are the preset's.
fn blue_reads(preset: Preset, scheme: Scheme) -> (OsColors, [Color; 4]) {
    use crate::reader::OsSelectionColors;
    let c = constants(preset, scheme);
    let accent = hex(0x007aff);
    let (selection, text_selection, focus_ring) = match scheme {
        Scheme::Light => (
            hex(0x0064e1),
            hex(0xb3d7ff),
            Color::from_srgb8(0x00, 0x67, 0xf4, 0x7f),
        ),
        Scheme::Dark => (
            hex(0x0059d1),
            hex(0x3f638b),
            Color::from_srgb8(0x1a, 0xa9, 0xff, 0x7f),
        ),
    };
    let colors = OsColors {
        accent: Some(accent),
        selection: Some(OsSelectionColors::new(
            Some(selection),
            Some(c.selection_foreground),
            None,
            None,
        )),
        text_selection: Some(OsSelectionColors::new(
            Some(text_selection),
            Some(c.text_selection_foreground),
            None,
            None,
        )),
        focus_ring: Some(focus_ring),
        caret: Some(accent),
        ..OsColors::default()
    };
    (colors, [accent, selection, text_selection, focus_ring])
}

/// An explicit accent over a system snapshot holding the default accent's
/// reads replaces them (`accent-decision.md`, M7): the result is the one
/// without the snapshot, and none of the reads remains in the accent's
/// roles.
#[test]
fn an_explicit_accent_stands_over_the_system_s_accent_reads() {
    let accent = hex(RED);
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let (colors, reads) = blue_reads(preset, scheme);
        let system = SystemOverrides {
            color_schemes: vec![((scheme, Contrast::Normal), colors)],
            ..SystemOverrides::default()
        };
        let read = Theme::preset(preset)
            .with_system_overrides(system.clone())
            .resolve(&ctx);
        assert_eq!(read.colors.accent.fill, reads[0], "{preset:?} {scheme:?}");
        assert_eq!(read.colors.focus_ring, reads[3], "{preset:?} {scheme:?}");
        let theme = Theme::preset(preset)
            .with_system_overrides(system)
            .with_accent(accent)
            .resolve(&ctx);
        let alone = Theme::preset(preset).with_accent(accent).resolve(&ctx);
        let accent_roles = |t: &ResolvedTheme| {
            [
                t.colors.accent.fill,
                t.colors.selection.background,
                t.colors.text_selection.background,
                t.colors.text_selection.foreground,
                t.colors.focus_ring,
                t.colors.caret,
            ]
        };
        assert_eq!(
            accent_roles(&theme),
            accent_roles(&alone),
            "{preset:?} {scheme:?}"
        );
        for got in accent_roles(&theme) {
            assert!(!reads.contains(&got), "{preset:?} {scheme:?} {got}");
        }
        assert_eq!(
            disabled_on_track(&theme),
            disabled_on_track(&alone),
            "{preset:?} {scheme:?}"
        );
        for (name, got) in accent_fills(preset, scheme, &theme) {
            assert_eq!(got, Some(accent), "{preset:?} {scheme:?} {name}");
        }
    }
}

/// A palette states the roles its slots name (spec §7), its accent written
/// as given: the focus ring is its accent at alpha 0x7F, the text selection
/// its selection, the caret its caret.
#[test]
fn a_palette_states_its_roles() {
    for (preset, scheme) in every_scheme() {
        let p = distinct_palette(scheme);
        let theme = Theme::preset(preset)
            .with_palette(p.clone())
            .resolve(&ThemeContext::default().with_scheme(scheme));
        let colors = &theme.colors;
        for (name, surface, background) in [
            ("window", colors.window, p.window_bg),
            ("view", colors.view, p.view_bg),
            ("header", colors.header, p.header_bg),
            ("sidebar", colors.sidebar, p.sidebar_bg),
            ("card", colors.card, p.surface_bg),
            ("dialog", colors.dialog, p.surface_bg),
            ("popover", colors.popover, p.surface_bg),
            ("tooltip", colors.tooltip, p.tooltip_bg),
        ] {
            assert_eq!(
                surface.background,
                Some(background),
                "{preset:?} {scheme:?} {name}"
            );
            assert_eq!(
                surface.foreground,
                Some(p.foreground),
                "{preset:?} {scheme:?} {name}"
            );
        }
        let c = constants(preset, scheme);
        assert_eq!(colors.window.foreground_muted, Some(p.foreground_muted));
        assert_eq!(colors.window.border, Some(p.border));
        assert_eq!(colors.window.divider, Some(p.divider));
        assert_eq!(colors.accent.fill, p.accent);
        assert_eq!(colors.accent.foreground, p.accent_fg);
        assert_eq!(
            colors.selection,
            SelectionColors::new(
                p.selection_bg,
                p.selection_fg,
                Some(c.selection_inactive_background),
                Some(c.selection_inactive_foreground)
            )
        );
        assert_eq!(
            colors.text_selection,
            SelectionColors::new(
                p.selection_bg,
                p.selection_fg,
                Some(c.text_selection_inactive_background),
                Some(c.text_selection_inactive_foreground)
            )
        );
        assert_eq!(colors.focus_ring, ring(p.accent), "{preset:?} {scheme:?}");
        assert_eq!(colors.caret, p.caret);
        assert_eq!(colors.link, p.link);
        for (kind, status, fill, foreground) in [
            (
                StatusKind::Error,
                colors.error,
                p.error,
                RequiredValue::DEFAULT_ERROR_FOREGROUND,
            ),
            (
                StatusKind::Warning,
                colors.warning,
                p.warning,
                RequiredValue::DEFAULT_WARNING_FOREGROUND,
            ),
            (
                StatusKind::Success,
                colors.success,
                p.success,
                RequiredValue::DEFAULT_SUCCESS_FOREGROUND,
            ),
            (
                StatusKind::Information,
                colors.info,
                p.info,
                RequiredValue::DEFAULT_INFORMATION_FOREGROUND,
            ),
        ] {
            assert_eq!(status.fill, fill, "{preset:?} {scheme:?}");
            assert_eq!(status.foreground, foreground);
            assert!(!theme.states(RequiredValue::StatusForeground(kind)));
            assert_eq!(status.origin, RoleOrigin::Custom);
        }
        assert_eq!(colors.disabled_text, c.disabled_text);
        assert_eq!(colors.shadow, c.shadow);
        assert_eq!(colors.link_visited, None);
        assert_eq!(colors.osd, SurfaceColors::default());
        for (name, got) in accent_fills(preset, scheme, &theme) {
            assert_eq!(got, Some(p.accent), "{preset:?} {scheme:?} {name}");
        }
        for (name, got) in on_accent(preset, scheme, &theme) {
            assert_eq!(got, Some(p.accent_fg), "{preset:?} {scheme:?} {name}");
        }
    }
}

/// The widgets the preset draws in a colour a slot replaces take the slot's
/// colour; the control fills with their text, the hover fills, the outlines
/// of their own, the disabled colours, the title bar, the list's header and
/// alternate row keep the preset's.
#[test]
fn a_palette_recolours_what_it_states_and_nothing_else() {
    for (preset, scheme) in every_scheme() {
        let p = distinct_palette(scheme);
        let ctx = ThemeContext::default().with_scheme(scheme);
        let plain = Theme::preset(preset).resolve(&ctx);
        let theme = Theme::preset(preset).with_palette(p.clone()).resolve(&ctx);
        let normal = WindowState::default();
        let none = WidgetState::NONE;
        let selected = WidgetState::SELECTED;
        for (name, got, want) in [
            (
                "window frame",
                solid(&theme.window.frame(normal).fill),
                p.window_bg,
            ),
            ("menu", solid(&theme.menu.panel(none).fill), p.window_bg),
            (
                "menu bar",
                solid(&theme.menu_bar.bar(none).fill),
                p.window_bg,
            ),
            (
                "pop-up button's list",
                solid(&theme.combo_box.list(none).fill),
                p.window_bg,
            ),
            ("toolbar", solid(&theme.toolbar.bar(none).fill), p.window_bg),
            ("status bar", solid(&theme.status_bar.bar.fill), p.window_bg),
            (
                "list",
                solid(&theme.list.container(ListQuery::new(none)).fill),
                p.view_bg,
            ),
            (
                "sidebar",
                solid(&theme.sidebar.container(none).fill),
                p.sidebar_bg,
            ),
            (
                "card",
                solid(&theme.card.container(none).fill),
                p.surface_bg,
            ),
            ("popover", solid(&theme.popover.panel.fill), p.surface_bg),
            ("dialog", solid(&theme.dialog.panel.fill), p.surface_bg),
            ("tooltip", solid(&theme.tooltip.panel.fill), p.tooltip_bg),
            (
                "text field's outline",
                stroke_color(&theme.input.field(none).stroke),
                p.border,
            ),
            ("separator", Some(theme.separator.color), p.border),
            (
                "path control's item",
                Some(theme.breadcrumb.item_label(none).color),
                p.foreground_muted,
            ),
            (
                "selected row",
                solid(&theme.list.highlight(ListQuery::new(selected)).fill),
                p.selection_bg,
            ),
            (
                "hovered menu item",
                solid(&theme.menu.item(WidgetState::HOVER).fill),
                p.selection_bg,
            ),
        ] {
            assert_eq!(got, Some(want), "{preset:?} {scheme:?} {name}");
        }
        // No push button has an outline for the palette's border to colour.
        assert_eq!(
            stroke_color(&theme.button.body(ButtonQuery::new(none)).stroke),
            None,
            "{preset:?} {scheme:?} button's outline"
        );
        for (name, got, want) in [
            ("body", theme.typography.body.color, p.foreground),
            ("tooltip", theme.tooltip.text.color, p.foreground),
            ("popover", theme.popover.text.color, p.foreground),
            (
                "sidebar's item",
                theme.sidebar.item_label(none).color,
                p.foreground,
            ),
            (
                "list's item",
                theme.list.item_label(ListQuery::new(none)).color,
                p.foreground,
            ),
            (
                "selected row",
                theme.list.item_label(ListQuery::new(selected)).color,
                p.selection_fg,
            ),
            (
                "hovered menu item",
                theme.menu.item_label(WidgetState::HOVER).color,
                p.selection_fg,
            ),
            ("link", theme.link.label(none).color, p.link),
        ] {
            assert_eq!(got, want, "{preset:?} {scheme:?} {name}");
        }
        let unchanged = |t: &ResolvedTheme| {
            [
                solid(&t.button.body(ButtonQuery::new(none)).fill),
                solid(&t.button.body(ButtonQuery::new(WidgetState::HOVER)).fill),
                solid(&t.button.body(ButtonQuery::new(WidgetState::DISABLED)).fill),
                Some(t.button.label(ButtonQuery::new(none)).color),
                solid(&t.input.field(none).fill),
                Some(t.input.text(none).color),
                Some(t.input.placeholder(none).color),
                solid(&t.checkbox.indicator(none).fill),
                stroke_color(&t.checkbox.indicator(none).stroke),
                solid(&t.switch.track(none).fill),
                solid(&t.switch.track(WidgetState::DISABLED).fill),
                solid(&t.switch.thumb(none).fill),
                solid(&t.slider.track(none).fill),
                solid(&t.progress_bar.track(none).fill),
                solid(&t.segmented_control.track(none).fill),
                solid(&t.text_area.field(none).fill),
                solid(&t.slider.active_track(WidgetState::DISABLED).fill),
                solid(&t.combo_box.field(none).fill),
                Some(t.combo_box.label(none).color),
                solid(&t.window.title_bar(normal).fill),
                solid(&t.list.header(ListQuery::new(none)).fill),
                solid(&t.list.row(ListQuery::new(none).alternate(true)).fill),
                Some(t.list.grid_color),
                Some(t.spinner.color),
                Some(t.colors.disabled_text),
                Some(t.colors.shadow),
                t.scrollbar
                    .thumb(none)
                    .stated
                    .contains(PartStated::FILL)
                    .then(|| solid(&t.scrollbar.thumb(none).fill))
                    .flatten(),
                t.colors.selection.unfocused_background,
                t.colors.selection.unfocused_foreground,
            ]
        };
        assert_eq!(
            unchanged(&theme),
            unchanged(&plain),
            "{preset:?} {scheme:?}"
        );
    }
}

/// An explicit accent over a palette replaces the palette's accent, its
/// text and its selection, whose texts are then the preset's
/// (`accent-decision.md`, M7); every other slot of the palette stands, its
/// link, informational colour and caret with it.
#[test]
fn an_explicit_accent_replaces_the_palette_s_accent_slots() {
    let accent = hex(RED);
    for (preset, scheme) in every_scheme() {
        let p = distinct_palette(scheme);
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(preset)
            .with_palette(p.clone())
            .with_accent(accent)
            .resolve(&ctx);
        let palette_only = Theme::preset(preset).with_palette(p.clone()).resolve(&ctx);
        let c = constants(preset, scheme);
        let colors = &theme.colors;
        assert_eq!(colors.accent.fill, accent);
        assert_eq!(colors.accent.foreground, c.accent_foreground);
        assert_eq!(
            colors.selection,
            SelectionColors::new(
                accent,
                c.selection_foreground,
                Some(c.selection_inactive_background),
                Some(c.selection_inactive_foreground)
            )
        );
        assert_eq!(
            colors.text_selection,
            SelectionColors::new(
                accent,
                c.selection_foreground,
                Some(c.text_selection_inactive_background),
                Some(c.text_selection_inactive_foreground)
            )
        );
        assert_eq!(colors.focus_ring, ring(accent), "{preset:?} {scheme:?}");
        assert_eq!(colors.caret, p.caret);
        assert_eq!(colors.link, p.link);
        assert_eq!(colors.info, palette_only.colors.info);
        assert_eq!(colors.window, palette_only.colors.window);
        assert_eq!(colors.card, palette_only.colors.card);
        assert_eq!(colors.tooltip, palette_only.colors.tooltip);
        assert_eq!(colors.error, palette_only.colors.error);
        for (name, got) in accent_fills(preset, scheme, &theme) {
            assert_eq!(got, Some(accent), "{preset:?} {scheme:?} {name}");
        }
        assert_eq!(
            theme.menu.item_label(WidgetState::HOVER).color,
            c.menu_hover_foreground,
            "{preset:?} {scheme:?}"
        );
    }
}

/// `macos-tahoe`'s checked toggle mixes the accent in force with black
/// (light) or white (dark) by [`BUTTON_CHECKED_MIX`], which gives each
/// reading of the parked facts, under the default and the red accent, to
/// within one level per channel (os-probe run 41006842699,
/// `os-probe-macos-26/tiebreak-derivations.toml`,
/// `derivation.checked_fill_*`); its label is white. A hovered checked
/// toggle keeps the checked look, the primary look wins over it, the
/// checked and disabled look over the disabled one
/// ([`tahoe_s_pressed_and_disabled_checked_button_mix_the_accent_in_force`]),
/// and `macos-monterey` states no checked look.
#[test]
fn tahoe_s_checked_button_mixes_the_accent_in_force() {
    let readings = [
        (Scheme::Light, 0x007aff, 0x0077f9),
        (Scheme::Light, RED, 0xdb373c),
        (Scheme::Dark, 0x007aff, 0x077dff),
        (Scheme::Dark, 0xff5257, 0xff575b),
    ];
    let checked = ButtonQuery::new(WidgetState::CHECKED);
    for (scheme, accent, reading) in readings {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(Preset::MacosTahoe)
            .with_accent(hex(accent))
            .resolve(&ctx);
        let body = theme.button.body(checked);
        let got = solid(&body.fill).map(Color::to_srgb8);
        let want = hex(reading).to_srgb8();
        assert!(
            got.is_some_and(|got| got.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= 1)),
            "{scheme:?} {accent:06x}: {got:?} against {want:?}"
        );
        assert!(body.from_state.contains(PartStated::FILL), "{scheme:?}");
        assert_eq!(
            theme.button.label(checked).color,
            hex(0xffffff),
            "{scheme:?}"
        );
        assert_eq!(
            theme
                .button
                .body(ButtonQuery::new(WidgetState::CHECKED | WidgetState::HOVER))
                .fill,
            body.fill,
            "{scheme:?}"
        );
        assert_eq!(
            theme
                .button
                .body(ButtonQuery::primary().state(WidgetState::CHECKED))
                .fill,
            Paint::Solid(theme.colors.accent.fill),
            "{scheme:?}"
        );
    }
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::MacosMonterey).resolve(&ctx);
        let rest = ButtonQuery::new(WidgetState::NONE);
        assert_eq!(theme.button.body(checked), theme.button.body(rest));
        assert_eq!(theme.button.label(checked), theme.button.label(rest));
        for state in [WidgetState::PRESSED, WidgetState::DISABLED] {
            assert_eq!(
                theme
                    .button
                    .body(ButtonQuery::new(WidgetState::CHECKED | state)),
                theme.button.body(ButtonQuery::new(state)),
                "{state:?}"
            );
            assert_eq!(
                theme
                    .button
                    .label(ButtonQuery::new(WidgetState::CHECKED | state)),
                theme.button.label(ButtonQuery::new(state)),
                "{state:?}"
            );
        }
    }
}

/// `macos-tahoe`'s pressed checked toggle mixes the accent in force with
/// black (light) or white (dark) by [`BUTTON_CHECKED_PRESSED_MIX`], its
/// disabled checked toggle by [`BUTTON_CHECKED_DISABLED_MIX`] at
/// [`BUTTON_CHECKED_DISABLED_ALPHA`], which give each reading of the parked
/// facts, under the default and the red accent, within the facts' own
/// tolerance (2 levels pressed, 3 disabled; os-probe run 41006842699,
/// `os-probe-macos-26/tiebreak-derivations.toml`,
/// `derivation.checked_pressed_fill_*` and `derivation.checked_disabled_fill_*`).
/// The pressed toggle's label stays white, the disabled one's is #ffffff20
/// (`layers-key-push.toml`, `key.push.*.disabled.*-toggle_on.label`). The
/// disabled checked look wins over the pressed one and over the primary
/// variant; the primary look wins over the pressed checked one.
#[test]
fn tahoe_s_pressed_and_disabled_checked_button_mix_the_accent_in_force() {
    let readings = [
        (Scheme::Light, 0x007aff, 0x006b_e1ff, 0x0076_f470),
        (Scheme::Light, RED, 0xc532_36ff, 0xd636_3d71),
        (Scheme::Dark, 0x007aff, 0x1f8a_ffff, 0x0982_ff70),
        (Scheme::Dark, 0xff5257, 0xff67_6bff, 0xff5b_5d70),
    ];
    let near = |got: Option<Color>, want: u32, levels: u8| {
        let want = want.to_be_bytes();
        got.map(Color::to_srgb8)
            .is_some_and(|got| got.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= levels))
    };
    let pressed = ButtonQuery::new(WidgetState::CHECKED | WidgetState::PRESSED);
    let disabled = ButtonQuery::new(WidgetState::CHECKED | WidgetState::DISABLED);
    for (scheme, accent, pressed_reading, disabled_reading) in readings {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(Preset::MacosTahoe)
            .with_accent(hex(accent))
            .resolve(&ctx);
        let body = theme.button.body(pressed);
        assert!(
            near(solid(&body.fill), pressed_reading, 2),
            "{scheme:?} {accent:06x}: {:?} pressed",
            solid(&body.fill).map(Color::to_srgb8)
        );
        assert!(body.from_state.contains(PartStated::FILL), "{scheme:?}");
        assert_eq!(
            theme.button.label(pressed).color,
            hex(0xffffff),
            "{scheme:?}"
        );
        let body = theme.button.body(disabled);
        assert!(
            near(solid(&body.fill), disabled_reading, 3),
            "{scheme:?} {accent:06x}: {:?} disabled",
            solid(&body.fill).map(Color::to_srgb8)
        );
        let label = Color::from_srgb8(0xff, 0xff, 0xff, 0x20);
        assert_eq!(theme.button.label(disabled).color, label, "{scheme:?}");
        for query in [
            ButtonQuery::new(WidgetState::CHECKED | WidgetState::DISABLED | WidgetState::PRESSED),
            ButtonQuery::primary().state(WidgetState::CHECKED | WidgetState::DISABLED),
        ] {
            assert_eq!(theme.button.body(query).fill, body.fill, "{scheme:?}");
            assert_eq!(theme.button.label(query).color, label, "{scheme:?}");
        }
        assert_eq!(
            theme
                .button
                .body(ButtonQuery::primary().state(WidgetState::CHECKED | WidgetState::PRESSED))
                .fill,
            Paint::Solid(theme.colors.accent.fill),
            "{scheme:?}"
        );
    }
}

/// The pressed fills `macos-tahoe` measured on the default accent (the
/// checked box's, the slider's filled track's, the source-list row's, the
/// checked toolbar button's hovered and pressed) stand under that accent,
/// given explicitly or by a palette, and drop under another, given either
/// way ([`lay_accent_over`]): the checked box, the filled track and the
/// checked toolbar button then keep their fill, the row takes the
/// selection's.
#[test]
fn the_pressed_fills_measured_on_the_default_accent_drop_under_another() {
    let pressed = |theme: &ResolvedTheme| {
        [
            solid(
                &theme
                    .checkbox
                    .indicator(WidgetState::CHECKED | WidgetState::PRESSED)
                    .fill,
            ),
            solid(&theme.slider.active_track(WidgetState::PRESSED).fill),
            solid(&theme.sidebar.item(WidgetState::PRESSED).fill),
            solid(
                &theme
                    .toolbar
                    .button(WidgetState::CHECKED | WidgetState::HOVER)
                    .fill,
            ),
            solid(
                &theme
                    .toolbar
                    .button(WidgetState::CHECKED | WidgetState::PRESSED)
                    .fill,
            ),
        ]
    };
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let c = constants(Preset::MacosTahoe, scheme);
        let measured = [
            c.checkbox_checked_pressed,
            c.slider_fill_pressed,
            c.sidebar_pressed,
            c.toolbar_checked_on_accent.map(|(hover, _)| hover),
            c.toolbar_checked_on_accent.map(|(_, pressed)| pressed),
        ];
        assert!(measured.iter().all(Option::is_some), "{scheme:?}");
        let preset = || Theme::preset(Preset::MacosTahoe);
        let default_palette = Palette {
            accent: c.accent,
            ..distinct_palette(scheme)
        };
        for (how, theme) in [
            ("alone", preset().resolve(&ctx)),
            ("explicit", preset().with_accent(c.accent).resolve(&ctx)),
            (
                "palette",
                preset().with_palette(default_palette).resolve(&ctx),
            ),
        ] {
            assert_eq!(pressed(&theme), measured, "{scheme:?} {how}");
        }
        for (how, theme) in [
            ("explicit", preset().with_accent(hex(RED)).resolve(&ctx)),
            (
                "palette",
                preset()
                    .with_palette(distinct_palette(scheme))
                    .resolve(&ctx),
            ),
        ] {
            assert_eq!(
                pressed(&theme),
                [
                    solid(&theme.checkbox.indicator(WidgetState::CHECKED).fill),
                    solid(&theme.slider.active_track(WidgetState::NONE).fill),
                    solid(&theme.sidebar.item(WidgetState::SELECTED).fill),
                    solid(&theme.toolbar.button(WidgetState::CHECKED).fill),
                    solid(&theme.toolbar.button(WidgetState::CHECKED).fill),
                ],
                "{scheme:?} {how}"
            );
            assert_ne!(pressed(&theme), measured, "{scheme:?} {how}");
        }
    }
}

/// The selected tab: on macos-tahoe its fill measured on the default accent
/// stands under that accent and drops to the accent's fill under another,
/// given explicitly or by a palette; on macos-monterey, off the accent, the
/// measured fill and label stand under every accent.
#[test]
fn the_selected_tab_s_fill_follows_the_accent_where_it_is_drawn_on_it() {
    let selected = WidgetState::SELECTED;
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let c = constants(preset, scheme);
        let theme = || Theme::preset(preset);
        let alone = theme().resolve(&ctx);
        let red = theme().with_accent(hex(RED)).resolve(&ctx);
        let palette = theme().with_palette(distinct_palette(scheme)).resolve(&ctx);
        match preset {
            Preset::MacosTahoe => {
                assert!(c.tab_selected.is_some(), "{scheme:?}");
                assert_eq!(
                    solid(&alone.tab.tab(selected).fill),
                    c.tab_selected,
                    "{scheme:?}"
                );
                for (how, other) in [("explicit", &red), ("palette", &palette)] {
                    assert_eq!(
                        solid(&other.tab.tab(selected).fill),
                        Some(other.colors.accent.fill),
                        "{scheme:?} {how}"
                    );
                    assert_ne!(
                        solid(&other.tab.tab(selected).fill),
                        c.tab_selected,
                        "{scheme:?} {how}"
                    );
                }
            }
            _ => {
                let measured = c.tab_selected_off_accent;
                assert!(measured.is_some(), "{preset:?} {scheme:?}");
                for (how, other) in [("alone", &alone), ("explicit", &red), ("palette", &palette)] {
                    assert_eq!(
                        solid(&other.tab.tab(selected).fill)
                            .zip(Some(other.tab.label(selected).color)),
                        measured,
                        "{preset:?} {scheme:?} {how}"
                    );
                }
            }
        }
    }
}

/// The disabled checked box's and circle's fill measured on macOS 26's
/// default accent drops under another accent, and they then take the
/// checked button's disabled fill, the accent's mix at alpha 0x70; macOS
/// 15's, which is not on the accent, stays.
#[test]
fn the_disabled_checked_fill_measured_on_the_default_accent_drops_under_another() -> TestResult {
    let checked_disabled = WidgetState::CHECKED | WidgetState::DISABLED;
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let tahoe = constants(Preset::MacosTahoe, scheme);
        let monterey = constants(Preset::MacosMonterey, scheme);
        let on_accent = tahoe
            .checkbox_checked_disabled
            .ok_or("macos-tahoe states no disabled checked fill")?;
        let off_accent = monterey
            .checkbox_checked_disabled_off_accent
            .ok_or("macos-monterey states no disabled checked fill")?;
        let tahoe_alone = Theme::preset(Preset::MacosTahoe).resolve(&ctx);
        let tahoe_red = Theme::preset(Preset::MacosTahoe)
            .with_accent(hex(RED))
            .resolve(&ctx);
        let monterey_red = Theme::preset(Preset::MacosMonterey)
            .with_accent(hex(RED))
            .resolve(&ctx);
        assert_eq!(
            solid(&tahoe_alone.checkbox.indicator(checked_disabled).fill),
            Some(on_accent),
            "{scheme:?}"
        );
        let button = tahoe_red
            .button
            .body(ButtonQuery::new(checked_disabled))
            .fill;
        for indicator in [
            tahoe_red.checkbox.indicator(checked_disabled),
            tahoe_red.radio.indicator(checked_disabled),
        ] {
            assert_eq!(indicator.fill, button, "{scheme:?}");
            assert_eq!(
                solid(&indicator.fill).map(|c| c.to_srgb8()[3]),
                Some(0x70),
                "{scheme:?}"
            );
        }
        // Under the system's red accent (`controlAccentColor` #e0383e / #ff5257, os-probe run
        // 40348854007, `os-probe-macos-26/accent-red/probe.toml`), within 2
        // levels of what os-probe run 45345116763 reads (`controls-accent`, macOS 26,
        // `*.normal.checkbox_disabled_on` `fill` #d6363d71 / #ff5b5d70).
        let (accent, read) = match scheme {
            Scheme::Light => (0xe0383e, [0xd6, 0x36, 0x3d, 0x71]),
            _ => (0xff5257, [0xff, 0x5b, 0x5d, 0x70]),
        };
        let system_red = Theme::preset(Preset::MacosTahoe)
            .with_accent(hex(accent))
            .resolve(&ctx);
        let drawn = solid(&system_red.checkbox.indicator(checked_disabled).fill)
            .ok_or("no solid fill")?
            .to_srgb8();
        for (d, r) in drawn.iter().zip(read) {
            assert!(d.abs_diff(r) <= 2, "{scheme:?} {drawn:x?} {read:x?}");
        }
        for indicator in [
            monterey_red.checkbox.indicator(checked_disabled),
            monterey_red.radio.indicator(checked_disabled),
        ] {
            assert_eq!(solid(&indicator.fill), Some(off_accent), "{scheme:?}");
        }
    }
    Ok(())
}

/// The same pressed fills under a system accent ([`lay_system_over`]): a
/// system that reads the preset's own accent keeps them, one that reads
/// another accent drops them, so the checked box and the filled track keep
/// their fill pressed and the row takes the selection's.
#[test]
fn the_pressed_fills_measured_on_the_default_accent_drop_under_a_system_accent() {
    let pressed = |theme: &ResolvedTheme| {
        [
            solid(
                &theme
                    .checkbox
                    .indicator(WidgetState::CHECKED | WidgetState::PRESSED)
                    .fill,
            ),
            solid(&theme.slider.active_track(WidgetState::PRESSED).fill),
            solid(&theme.sidebar.item(WidgetState::PRESSED).fill),
            solid(
                &theme
                    .toolbar
                    .button(WidgetState::CHECKED | WidgetState::HOVER)
                    .fill,
            ),
            solid(
                &theme
                    .toolbar
                    .button(WidgetState::CHECKED | WidgetState::PRESSED)
                    .fill,
            ),
        ]
    };
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let c = constants(Preset::MacosTahoe, scheme);
        let measured = [
            c.checkbox_checked_pressed,
            c.slider_fill_pressed,
            c.sidebar_pressed,
            c.toolbar_checked_on_accent.map(|(hover, _)| hover),
            c.toolbar_checked_on_accent.map(|(_, pressed)| pressed),
        ];
        assert!(measured.iter().all(Option::is_some), "{scheme:?}");
        let with_system_accent = |accent| {
            let system = SystemOverrides {
                color_schemes: vec![(
                    (scheme, Contrast::Normal),
                    OsColors {
                        accent: Some(accent),
                        ..OsColors::default()
                    },
                )],
                ..SystemOverrides::default()
            };
            Theme::preset(Preset::MacosTahoe)
                .with_system_overrides(system)
                .resolve(&ctx)
        };
        let same = with_system_accent(c.accent);
        assert_eq!(pressed(&same), measured, "{scheme:?} same accent");
        let other = with_system_accent(hex(RED));
        assert_eq!(other.colors.accent.fill, hex(RED), "{scheme:?}");
        assert_eq!(
            pressed(&other),
            [
                solid(&other.checkbox.indicator(WidgetState::CHECKED).fill),
                solid(&other.slider.active_track(WidgetState::NONE).fill),
                solid(&other.sidebar.item(WidgetState::SELECTED).fill),
                solid(&other.toolbar.button(WidgetState::CHECKED).fill),
                solid(&other.toolbar.button(WidgetState::CHECKED).fill),
            ],
            "{scheme:?} another accent"
        );
        assert_ne!(pressed(&other), measured, "{scheme:?} another accent");
    }
}

/// The single-line text field states its own focus ring, 4 px wide from
/// 2 px (monterey) or 1 px (tahoe) inside its frame, shown on any focus (the
/// mouse-down brings it; os-probe run 45231684209, `*.pressed.text_field`);
/// the text area keeps the global ring, which states none.
#[test]
fn the_text_field_states_its_own_focus_ring() -> TestResult {
    for (preset, theme) in every_theme() {
        let field = theme.input.field(WidgetState::NONE);
        let Some(ring) = field.focus.as_deref() else {
            return Err(format!("{preset:?}: the text field states no focus ring").into());
        };
        let offset = if preset == Preset::MacosMonterey {
            -2.0
        } else {
            -1.0
        };
        assert_eq!(ring.kind, FocusKind::Ring, "{preset:?}");
        assert_eq!(
            ring.stroke,
            Stroke::uniform(4.0, theme.colors.focus_ring),
            "{preset:?}"
        );
        assert_eq!(ring.inner_stroke, Stroke::None, "{preset:?}");
        assert_eq!(ring.offset, offset, "{preset:?}");
        assert_eq!(ring.trigger, Some(FocusTrigger::Always), "{preset:?}");
        assert_eq!(
            theme.text_area.field(WidgetState::NONE).focus,
            None,
            "{preset:?}"
        );
        assert_eq!(theme.focus_ring.offset, -1.0, "{preset:?}");
    }
    Ok(())
}

/// A selected row of a list or a table in a view without the focus is drawn
/// unemphasized (platform-facts.md (§2.1.3), `selection_inactive_background`
/// and `selection_inactive_text_color`): its highlight and label take the
/// unfocused selection's pair, hovered too, while the focused view's
/// selection keeps the emphasized pair and a disabled row its disabled text.
#[test]
fn an_unfocused_views_selected_row_is_unemphasized() {
    let unfocused = WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW);
    for (preset, theme) in every_theme() {
        let scheme = theme.context.scheme;
        let (fill, text) = match scheme {
            Scheme::Dark => (srgb8(0x4646_46ff), srgb8(0xffff_ffd8)),
            _ => (srgb8(0xdcdc_dcff), srgb8(0x0000_00d8)),
        };
        assert_eq!(
            theme.colors.selection.unfocused_background,
            Some(fill),
            "{preset:?} {scheme:?}"
        );
        assert_eq!(
            theme.colors.selection.unfocused_foreground,
            Some(text),
            "{preset:?} {scheme:?}"
        );
        for query in [
            ListQuery::new(WidgetState::NONE),
            ListQuery::from(ListVariant::Table),
        ] {
            for state in [unfocused, unfocused.union(WidgetState::HOVER)] {
                let query = query.state(state);
                assert_eq!(
                    solid(&theme.list.highlight(query).fill),
                    Some(fill),
                    "{preset:?} {scheme:?} {state:?}"
                );
                assert_eq!(
                    theme.list.item_label(query).color,
                    text,
                    "{preset:?} {scheme:?} {state:?}"
                );
            }
        }
        let selected = ListQuery::new(WidgetState::SELECTED);
        assert_eq!(
            solid(&theme.list.highlight(selected).fill),
            Some(theme.colors.selection.background),
            "{preset:?} {scheme:?}"
        );
        assert_eq!(
            theme.list.item_label(selected).color,
            theme.colors.selection.foreground,
            "{preset:?} {scheme:?}"
        );
        assert_eq!(
            theme
                .list
                .item_label(ListQuery::new(unfocused.union(WidgetState::DISABLED)))
                .color,
            theme.colors.disabled_text,
            "{preset:?} {scheme:?}"
        );
    }
}

/// A pressed sidebar row is the source-list row's pressed fill over the
/// material's Reduce Transparency rendering, as the sidebar's own fill, not
/// the reading over the material on the black desktop (os-probe run
/// 45231684209, Reduce Transparency on, `*.pressed.source_list_row` `fill`):
/// #0064e1 / #0059d1 on macOS 15, #0076fb / #1c96ff on macOS 26.
#[test]
fn a_pressed_sidebar_row_is_read_over_the_reduce_transparency_rendering() {
    for ((preset, scheme), rgb) in every_scheme()
        .into_iter()
        .zip([0x0064e1, 0x0059d1, 0x0076fb, 0x1c96ff])
    {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        assert_eq!(
            solid(&theme.sidebar.item(WidgetState::PRESSED).fill),
            Some(hex(rgb)),
            "{preset:?} {scheme:?}"
        );
    }
}
