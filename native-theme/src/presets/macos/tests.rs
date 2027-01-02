use super::*;

use crate::paint::PaintLayer;
use crate::preset::Theme;
use crate::query::{ButtonQuery, CalendarQuery, InputQuery, ListQuery, ListVariant, StyleQuery};
use crate::style::{IconStated, PartStated};
use crate::window::WindowState;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The three presets, oldest first.
const PRESETS: [Preset; 3] = [
    Preset::MacosMonterey,
    Preset::MacosTahoe,
    Preset::MacosGoldenGate,
];

/// Half the part's height, in the continuous curve.
const CONTINUOUS_PILL: Corners = Corners {
    radius: CornerRadius::Pill,
    curve: CornerCurve::Continuous,
};

/// Every preset, each in both schemes.
fn every_theme() -> Vec<(Preset, ResolvedTheme)> {
    PRESETS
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

/// The padding stated on all four sides.
const EVERY_PADDING: PartStated = PartStated::PADDING_TOP
    .union(PartStated::PADDING_RIGHT)
    .union(PartStated::PADDING_BOTTOM)
    .union(PartStated::PADDING_LEFT);

/// A tool bar's buttons begin 6 after an expanded window does and end 6 before it on macOS 15, 8
/// and 8 on macOS 26 and 27 (MAC-60.60), which are above and below the buttons too; two bodies
/// stand 8 apart on all three (MAC-61.11).
#[test]
fn a_tool_bar_ends_before_the_window_does() {
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let bar = |ctx: &ThemeContext| {
            let theme = Theme::preset(preset).resolve(ctx);
            assert_eq!(theme.toolbar.item_gap, Some(8.0), "{preset:?}");
            let bar = theme.toolbar.bar(WidgetState::NONE);
            assert!(bar.stated.contains(EVERY_PADDING), "{preset:?}");
            bar.padding
        };
        let (start, end, above) = if preset == Preset::MacosMonterey {
            (6.0, 6.0, 0.0)
        } else {
            (8.0, 8.0, 8.0)
        };
        let want = Edges::new(above, end, above, start);
        assert_eq!(bar(&ctx), want, "{preset:?}");
        let rtl = ctx.with_direction(Direction::Rtl);
        let want = Edges::new(above, start, above, end);
        assert_eq!(bar(&rtl), want, "{preset:?}");
    }
}

/// Under Increase Contrast macOS 27 draws a line of one row under the title bar and one of two
/// under a table's header, in dark of two colours, the lighter one below (MAC-57.31).
#[test]
fn golden_gate_s_lines_under_increase_contrast() {
    for (scheme, title, header, above) in [
        (Scheme::Light, 0x0059_5959, (2.0, 0x0059_5959), None),
        (
            Scheme::Dark,
            0x00af_afaf,
            (1.0, 0x00af_afaf),
            Some(0x0086_8686),
        ),
    ] {
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_contrast(Contrast::Increased);
        let theme = Theme::preset(Preset::MacosGoldenGate).resolve(&ctx);
        let foot = |width: f32, color: u32, align: StrokeAlign| {
            let side = StrokeSide {
                width,
                paint: Paint::Solid(hex(color)),
            };
            let none = StrokeSide::default;
            Stroke::sides(none(), none(), side, none(), align)
        };
        assert_eq!(
            theme.window.title_bar(WindowState::default()).stroke,
            foot(1.0, title, StrokeAlign::Outside),
            "{scheme:?}"
        );
        let (width, color) = header;
        let header = theme.list.header(ListQuery::new(WidgetState::NONE));
        assert_eq!(
            header.stroke,
            foot(width, color, StrokeAlign::Inside),
            "{scheme:?}"
        );
        let row = above.map(|color| ShadowLayer {
            offset_x: 0.0,
            offset_y: -1.0,
            blur: 0.0,
            spread: 0.0,
            color: hex(color),
            inset: true,
        });
        assert_eq!(
            header.shadows.as_deref(),
            row.as_ref().map(std::slice::from_ref),
            "{scheme:?}"
        );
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
fn the_presets_define_the_normal_and_the_increased_contrast() {
    assert_eq!(CONTRAST_LEVELS, &[Contrast::Normal, Contrast::Increased]);
    for preset in PRESETS {
        let at = |contrast| {
            Theme::preset(preset).resolve(&ThemeContext::light().with_contrast(contrast))
        };
        let high = at(Contrast::High);
        assert_eq!(high.context.contrast, Contrast::Increased, "{preset:?}");
        assert_eq!(high, at(Contrast::Increased), "{preset:?}");
        assert_ne!(high.colors, at(Contrast::Normal).colors, "{preset:?}");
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
        [0xcc, 0xcc, 0xcc, 0xff]
    );
    assert_eq!(TAHOE_DARK.slider_track.to_srgb8(), [0xff, 0xff, 0xff, 0x19]);
}

/// What lies on a translucent track is stated as its own layer: with the
/// track's under it, it gives the colour read, which held both (macos.md 95,
/// 107, 108; macos-rows.md MAC-50.4, MAC-51.2, MAC-57.6, MAC-57.7, MAC-58.51;
/// platform-facts.md §2.9). Stated as read, each would hold the track twice:
/// the selected segment of macOS 15 in dark was #777777, not #707070, on the
/// window's #323232.
#[test]
fn a_part_on_a_translucent_track_gives_what_was_read_of_the_two() {
    for (preset, scheme, selected, pressed, separator, slider) in [
        (
            Preset::MacosMonterey,
            Scheme::Light,
            Some((0xffff_ffff, 0xf0f0_f0ff)),
            0xf0f0_f0ff,
            0x0000_0026,
            0x0000_0007,
        ),
        (
            Preset::MacosMonterey,
            Scheme::Dark,
            Some((0xe3e3_e35a, 0xfdfd_fd65)),
            0xffff_ff64,
            0x3636_3634,
            0xffff_ff0d,
        ),
        (
            Preset::MacosTahoe,
            Scheme::Light,
            None,
            0x0000_003f,
            0x0000_002a,
            0x0000_0020,
        ),
        (
            Preset::MacosTahoe,
            Scheme::Dark,
            None,
            0xffff_ff3f,
            0xffff_ff2a,
            0xffff_ff1f,
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Light,
            None,
            0x0000_003a,
            0x0000_004a,
            0x0000_0027,
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Dark,
            None,
            0xffff_ff3a,
            0xffff_ff4a,
            0xffff_ff22,
        ),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let (held, off) = (WidgetState::PRESSED, WidgetState::DISABLED);
        let control = &theme.segmented_control;
        let track = control.track(WidgetState::NONE).fill;
        let segment = |state| control.segment(state).fill;
        let mut layers = vec![
            ("pressed", &track, segment(held), pressed),
            (
                "separator",
                &track,
                control.separator(WidgetState::NONE).fill,
                separator,
            ),
        ];
        if let Some((rest, selected_held)) = selected {
            let on = WidgetState::SELECTED;
            layers.push(("selected", &track, segment(on), rest));
            layers.push(("selected, held", &track, segment(on | held), selected_held));
        }
        let groove = theme.slider.track(off).fill;
        layers.push((
            "slider",
            &groove,
            theme.slider.active_track(off).fill,
            slider,
        ));
        for (name, under, layer, want) in layers {
            let both = solid(&layer)
                .zip(solid(under))
                .map(|(layer, under)| layer.composite_over(under));
            assert!(
                within(both, want, 1),
                "{preset:?} {scheme:?} {name}: {both:?}"
            );
        }
    }
}

/// The switch's knob of macOS 26 and 27 in dark lets the track through: over
/// the off track, the disabled one and the one that is on it gives what was
/// read there (platform-facts.md §2.21, macos-rows.md MAC-60.29). Stated as
/// read over the off track, it held that track twice, #e4e4e4 for #e0e0e0 on
/// the window's #1e1e1e.
#[test]
fn a_dark_knob_gives_what_was_read_over_its_track() {
    for preset in [Preset::MacosTahoe, Preset::MacosGoldenGate] {
        let ctx = ThemeContext::default().with_scheme(Scheme::Dark);
        let theme = Theme::preset(preset).resolve(&ctx);
        let (off, disabled) = (WidgetState::NONE, WidgetState::DISABLED);
        let track = |state| solid(&theme.switch.track(state).fill);
        for (state, under, want) in [
            (off, track(off), 0xffff_ffdd),
            (disabled, track(disabled), 0xffff_ffdb),
            (WidgetState::CHECKED, Some(srgb8(0x077c_fdff)), 0xdaec_ffff),
        ] {
            let knob = solid(&theme.switch.thumb(state).fill);
            let both = knob
                .zip(under)
                .map(|(knob, under)| knob.composite_over(under));
            assert!(within(both, want, 1), "{preset:?} {state:?}: {both:?}");
        }
    }
}

/// macOS 15 draws no track under the switch's knob (macos-rows.md MAC-60.30):
/// off and on alike it has the colour its own layer has over the window, at
/// rest, pressed and disabled. Stated as that layer, it would take the track's
/// colour, the accent's when it is on.
#[test]
fn macos_15_s_knob_shows_the_window_and_not_the_track() {
    let layers = [
        (
            Scheme::Light,
            Contrast::Normal,
            [0xffff_ffff, 0xf0f0_f0ff, 0xffff_ff80],
        ),
        (
            Scheme::Dark,
            Contrast::Normal,
            [0xffff_ffbf, 0xffff_ffde, 0xffff_ff40],
        ),
        (
            Scheme::Light,
            Contrast::Increased,
            [0xffff_ffff, 0xd9d9_d9ff, 0xffff_ff80],
        ),
        (
            Scheme::Dark,
            Contrast::Increased,
            [0xffff_ffff, 0xe6e6_e6ff, 0xffff_ff20],
        ),
    ];
    for (scheme, contrast, read) in layers {
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_contrast(contrast);
        let theme = Theme::preset(Preset::MacosMonterey).resolve(&ctx);
        let window = theme.colors.window.background;
        let states = [
            WidgetState::NONE,
            WidgetState::PRESSED,
            WidgetState::DISABLED,
        ];
        for (state, layer) in states.into_iter().zip(read) {
            let want = window.map(|window| srgb8(layer).composite_over(window).to_srgb8());
            assert!(want.is_some(), "{scheme:?} {contrast:?}");
            for on in [WidgetState::NONE, WidgetState::CHECKED] {
                let knob = solid(&theme.switch.thumb(state | on).fill);
                assert_eq!(
                    knob.map(|knob| knob.to_srgb8()),
                    want,
                    "{scheme:?} {contrast:?} {state:?} {on:?}"
                );
            }
        }
    }
}

/// The same under Increase Contrast, for what was read there: the separators,
/// macOS 27's held segment and the disabled slider's filled part
/// (macos-rows.md MAC-57.28, MAC-57.30, MAC-58.51).
#[test]
fn a_part_on_a_translucent_track_gives_what_increase_contrast_was_read_to_give() {
    for (preset, scheme, separator, held, slider) in [
        (
            Preset::MacosTahoe,
            Scheme::Light,
            0x0000_00b5,
            None,
            0x0000_0068,
        ),
        (
            Preset::MacosTahoe,
            Scheme::Dark,
            0xffff_ffb6,
            None,
            0xffff_ff5b,
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Light,
            0x0000_00ff,
            Some(0x0000_008d),
            0x0000_0078,
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Dark,
            0xffff_ffff,
            Some(0xffff_ff85),
            0xffff_ff66,
        ),
    ] {
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_contrast(Contrast::Increased);
        let theme = Theme::preset(preset).resolve(&ctx);
        let control = &theme.segmented_control;
        let track = control.track(WidgetState::NONE).fill;
        let on = |layer: &Paint, under: &Paint| {
            solid(layer)
                .zip(solid(under))
                .map(|(layer, under)| layer.composite_over(under))
        };
        let line = control.separator(WidgetState::NONE).fill;
        let got = on(&line, &track);
        assert!(within(got, separator, 1), "{preset:?} {scheme:?}: {got:?}");
        if let Some(want) = held {
            let got = on(&control.segment(WidgetState::PRESSED).fill, &track);
            assert!(within(got, want, 1), "{preset:?} {scheme:?}: {got:?}");
        }
        let off = WidgetState::DISABLED;
        let groove = theme.slider.track(off).fill;
        let got = on(&theme.slider.active_track(off).fill, &groove);
        assert!(within(got, slider, 1), "{preset:?} {scheme:?}: {got:?}");
    }
}

/// The destructive button is lettered in its red until it is disabled, on
/// `macos-tahoe` and `macos-golden-gate` on its tint; where no fill of its
/// own is stated, it has the push button's (macos-rows.md MAC-27.1,
/// MAC-58.11).
#[test]
fn a_destructive_button_is_lettered_in_its_red_until_disabled() {
    for (preset, scheme, red_label, tint) in [
        (Preset::MacosMonterey, Scheme::Light, 0xff3b30, 0xffff_ffff),
        (Preset::MacosMonterey, Scheme::Dark, 0xf01e14, 0xffff_ff3f),
        (Preset::MacosTahoe, Scheme::Light, 0xff383c, 0xf5c3_c4ff),
        (Preset::MacosTahoe, Scheme::Dark, 0xf01e14, 0x4f20_20ff),
        (
            Preset::MacosGoldenGate,
            Scheme::Light,
            0xff383c,
            0xff38_3c40,
        ),
        (Preset::MacosGoldenGate, Scheme::Dark, 0xf01e14, 0x4f20_20ff),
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
        // Switched on, it is the plain toggle (macos-rows.md MAC-50.9): its red would stand on the
        // accent's fill, and its tint in the fill's place.
        let on = WidgetState::CHECKED;
        for state in [on, on | WidgetState::HOVER, on | WidgetState::PRESSED] {
            let (red, plain) = (red(state), plain(state));
            let at = format!("{preset:?} {scheme:?} {state:?}");
            assert_eq!(red.label.color, plain.label.color, "{at}");
            assert_eq!(red.body.fill, plain.body.fill, "{at}");
        }
    }
}

/// The token's fill, measured on the default accent, is stated on it alone
/// (macos-rows.md MAC-CTL-6.1, MAC-57.4); it has no line on any.
#[test]
fn the_token_s_tint_is_the_default_accent_s_alone() {
    for (preset, scheme, fill) in [
        (Preset::MacosMonterey, Scheme::Light, 0xb2d7_ffff),
        (Preset::MacosMonterey, Scheme::Dark, 0x2491_ff56),
        (Preset::MacosTahoe, Scheme::Light, 0xb2db_ffff),
        (Preset::MacosTahoe, Scheme::Dark, 0x133e_60ff),
        (Preset::MacosGoldenGate, Scheme::Light, 0xaad6_ffe5),
        (Preset::MacosGoldenGate, Scheme::Dark, 0x0f3f_65e4),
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
/// (macos.md 103 to 105; macos-rows.md MAC-CTL-4.1, 4.3, MAC-57.3): without the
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
        (
            Preset::MacosGoldenGate,
            Scheme::Light,
            [0x0000_0014; 3],
            [0x0000_0014; 3],
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Dark,
            [0xffff_ff0c; 3],
            [0xffff_ff0c; 3],
        ),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        for (state, colors) in [(WidgetState::NONE, rest), (WidgetState::DISABLED, disabled)] {
            let [top, side, bottom] = colors.map(srgb8);
            let line = FieldEdge { top, side, bottom }.stroke(1.0);
            let field = theme.input.field(state);
            assert_eq!(PartProp::Stroke(field.stroke), line, "{preset:?} {state:?}");
        }
    }
}

/// The segmented control's line and separators as read in each scheme
/// (macos.md 95, 107, 108), the separators with the track under them: unstated
/// in dark, the line would be the separator colour's and the segments would
/// run into each other.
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
        (Preset::MacosGoldenGate, Scheme::Light, None, 0x0000_004a),
        (Preset::MacosGoldenGate, Scheme::Dark, None, 0xffff_ff4a),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let control = &theme.segmented_control;
        let line = line.map_or(PartProp::Stroke(Stroke::None), |[top, side, bottom]| {
            let [top, side, bottom] = [top, side, bottom].map(srgb8);
            FieldEdge { top, side, bottom }.stroke(1.0)
        });
        let track = control.track(WidgetState::NONE);
        assert_eq!(PartProp::Stroke(track.stroke), line, "{preset:?}");
        let between = control.separator(WidgetState::NONE);
        let read = solid(&between.fill)
            .zip(solid(&track.fill))
            .map(|(line, track)| line.composite_over(track));
        assert!(within(read, separator, 1), "{preset:?} {read:?}");
    }
}

/// A line stands between two unselected segments alone, at either contrast
/// level (macos.md E28, E30, macos-rows.md MAC-60.31). Without the rule a line
/// stood at the selected segment's edge.
#[test]
fn no_separator_stands_beside_the_selected_segment() {
    for (preset, scheme) in every_scheme() {
        for contrast in [Contrast::Normal, Contrast::Increased] {
            let ctx = ThemeContext::default()
                .with_scheme(scheme)
                .with_contrast(contrast);
            let theme = Theme::preset(preset).resolve(&ctx);
            let separator = |state| theme.segmented_control.separator(state).fill;
            let at = format!("{preset:?} {scheme:?} {contrast:?}");
            assert_eq!(separator(WidgetState::SELECTED), Paint::None, "{at}");
            assert_ne!(separator(WidgetState::NONE), Paint::None, "{at}");
        }
    }
}

/// Hovering a segment draws no line round it, at either contrast level: the
/// capture is the one at rest (MAC-CTC-5.1), where the line is the track's.
/// Before, macOS 26's hovered segment got #000000d2 round it under Increase
/// Contrast and macOS 15's #00000018 without.
#[test]
fn a_hovered_segment_has_no_line_of_its_own() {
    for (preset, scheme) in every_scheme() {
        for contrast in [Contrast::Normal, Contrast::Increased] {
            let ctx = ThemeContext::default()
                .with_scheme(scheme)
                .with_contrast(contrast);
            let theme = Theme::preset(preset).resolve(&ctx);
            for state in [WidgetState::NONE, WidgetState::HOVER] {
                let segment = theme.segmented_control.segment(state);
                assert_eq!(
                    line_colours(&segment.stroke),
                    [None; 3],
                    "{preset:?} {scheme:?} {contrast:?} {state:?}"
                );
            }
        }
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
/// (MAC-42.1), which is 4 (MAC-60.13): without it the text would stand at the
/// panel's sides, or wrap 8 too soon.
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
        assert_eq!(panel.max_size, [Some(255.0), None], "{preset:?}");
        let beside = PartStated::PADDING_LEFT | PartStated::PADDING_RIGHT;
        assert!(panel.stated.contains(beside), "{preset:?}");
        let sides = (panel.padding.left, panel.padding.right);
        assert_eq!(sides, (4.0, 4.0), "{preset:?}");
    }
}

/// No text is lettered in its own antialiased ink, which a toolkit would
/// antialias once more: the token is in labelColor, whose coverage gives the
/// ink read (macos-rows.md MAC-CTL-6.1), and a tooltip in the colour of the
/// pixels its letters cover whole (MAC-62.1, MAC-64.15, MAC-65.10).
#[test]
fn no_text_takes_its_ink_for_its_colour() {
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let light = scheme == Scheme::Light;
        let label_color = srgb8(if light { 0x0000_00d8 } else { 0xffff_ffd8 });
        let token = theme.tag.label(WidgetState::NONE);
        assert_eq!(token.color, label_color, "{preset:?} {scheme:?}");
        let tip = &theme.tooltip.text;
        let want = Some(srgb8(if light { 0x0000_00b2 } else { 0xffff_ffe5 }));
        let stated = tip.stated.contains(TextStated::COLOR);
        assert_eq!(stated.then_some(tip.color), want, "{preset:?} {scheme:?}");
    }
}

/// The push button and the text field have their heights in every control
/// size, and the search field its own (macos.md E48; measured/macos-rows.md
/// MAC-RDS-1.1, 1.2, 1.6).
#[test]
fn the_control_sizes_state_their_heights() {
    for preset in PRESETS {
        let theme = Theme::preset(preset).resolve(&ThemeContext::light());
        let (button, input) = match preset {
            Preset::MacosMonterey => ([13.0, 16.0, 20.0, 28.0], [15.0, 19.0, 21.0, 21.0]),
            _ => ([16.0, 20.0, 24.0, 28.0], [19.0, 22.0, 24.0, 24.0]),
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
        // macos-rows.md MAC-CTL-5.1; fits.md C21.
        let (height, corners) = match preset {
            Preset::MacosMonterey => (22.0, Corners::uniform(5.0)),
            _ => (24.0, CONTINUOUS_PILL),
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
/// size (macos.md E48; macos-rows.md MAC-RDS-1.4, 1.5, 1.9, MAC-62.10, 62.11;
/// the corners, MAC-64.27 and fits.md C9): without the size rules every size is the
/// regular one. macOS 27's are macOS 26's (MAC-65.13, MAC-66.11); macOS 15 has
/// no extra large one.
#[test]
fn the_segments_and_the_switch_follow_the_control_size() {
    let sizes = [
        ControlSize::Mini,
        ControlSize::Small,
        ControlSize::Regular,
        ControlSize::Large,
        ControlSize::ExtraLarge,
    ];
    let monterey = [38.0, 22.0];
    let tahoe = (
        [16.0, 20.0, 24.0, 28.0, 36.0],
        [4.0, 5.0, 6.0, 14.0, 18.0].map(Corners::continuous),
        [
            [36.0, 16.0],
            [44.0, 20.0],
            [54.0, 24.0],
            [64.0, 28.0],
            [80.0, 36.0],
        ],
        [
            [21.0, 14.0],
            [26.0, 16.0],
            [32.0, 20.0],
            [38.0, 24.0],
            [47.0, 30.0],
        ],
    );
    for (preset, (heights, corners, tracks, knobs)) in [
        (
            Preset::MacosMonterey,
            (
                [15.0, 18.0, 22.0, 30.0, 22.0],
                [3.5, 4.25, 5.0, 6.0, 5.0].map(Corners::uniform),
                [[26.0, 15.0], [32.0, 18.0], monterey, monterey, monterey],
                [13.0, 16.0, 20.0, 20.0, 20.0].map(|knob| [knob; 2]),
            ),
        ),
        (Preset::MacosTahoe, tahoe),
        (Preset::MacosGoldenGate, tahoe),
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
                (Some(heights[i]), corners[i]),
                "{preset:?} {size:?}"
            );
            let on: StyleQuery = StyleQuery::new(WidgetState::CHECKED).size(size);
            let track = theme.switch.track(on);
            assert_eq!(track.min_size, tracks[i].map(Some), "{preset:?} {size:?}");
            assert_eq!(track.corners, Corners::uniform(tracks[i][1] / 2.0));
            for state in [WidgetState::NONE, WidgetState::CHECKED] {
                let knob = theme.switch.thumb(StyleQuery::<()>::new(state).size(size));
                let want = knobs[i].map(Some);
                assert_eq!(
                    [knob.min_size, knob.max_size],
                    [want; 2],
                    "{preset:?} {size:?}"
                );
            }
        }
    }
}

/// The rooms beside a push button's and a pop-up button's title, the labels,
/// the slider and the progress bar follow the control size as read on macOS
/// 15 (macos-rows.md MAC-64.26, MAC-64.27) and 26 (MAC-62.9, MAC-64.28), whose
/// are macOS 27's too (MAC-65.13, MAC-66.11). Without the size rules a mini
/// control had a regular one's knob and its letters.
#[test]
fn the_rooms_the_labels_and_the_grooves_follow_the_control_size() {
    let sizes = [
        ControlSize::Mini,
        ControlSize::Small,
        ControlSize::Regular,
        ControlSize::Large,
        ControlSize::ExtraLarge,
    ];
    let tahoe = (
        [8.0, 10.0, 12.0, 14.0, 18.0],
        [8.0, 10.0, 12.0, 14.0, 18.0],
        [9.0, 11.0, 13.0, 13.0, 13.0],
        [
            [16.0, 12.0],
            [18.0, 14.0],
            [20.0, 16.0],
            [24.0, 20.0],
            [24.0, 20.0],
        ],
        [4.0, 4.0, 6.0, 6.0, 6.0],
        [6.0, 6.0, 8.0, 8.0, 8.0],
    );
    for (preset, (buttons, combos, labels, knobs, grooves, bars)) in [
        (
            Preset::MacosMonterey,
            (
                [7.0, 8.0, 10.0, 10.0, 10.0],
                [5.0, 6.0, 8.0, 8.0, 8.0],
                [9.0, 11.0, 13.0, 13.0, 13.0],
                [13.0, 16.0, 20.0, 20.0, 20.0].map(|side| [side; 2]),
                [3.0, 4.0, 4.0, 4.0, 4.0],
                [3.0, 3.0, 6.0, 6.0, 6.0],
            ),
        ),
        (Preset::MacosTahoe, tahoe),
        (Preset::MacosGoldenGate, tahoe),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::light());
        for (i, size) in sizes.into_iter().enumerate() {
            let at = format!("{preset:?} {size:?}");
            let query: StyleQuery = StyleQuery::new(WidgetState::NONE).size(size);
            let button = theme
                .button
                .body(ButtonQuery::new(WidgetState::NONE).size(size));
            let beside = [button.padding.left, button.padding.right];
            assert_eq!(beside, [buttons[i]; 2], "{at}");
            let before = theme.combo_box.field(query).padding.left;
            assert_eq!(before, combos[i], "{at}");
            for label in [
                theme
                    .button
                    .label(ButtonQuery::new(WidgetState::NONE).size(size)),
                theme.combo_box.label(query),
                theme.checkbox.label(query),
                theme.segmented_control.label(query),
            ] {
                assert_eq!(label.size_px, labels[i], "{at}");
            }
            let knob = theme.slider.thumb(query);
            let want = knobs[i].map(Some);
            assert_eq!([knob.min_size, knob.max_size], [want; 2], "{at}");
            for (orientation, want) in [
                (Orientation::Horizontal, [None, Some(grooves[i])]),
                (Orientation::Vertical, [Some(grooves[i]), None]),
            ] {
                let groove = theme.slider.track(query.orientation(orientation));
                assert_eq!([groove.min_size, groove.max_size], [want; 2], "{at}");
            }
            let round = |corners: Corners| corners.radius;
            let end = CornerRadius::Uniform(grooves[i] / 2.0);
            assert_eq!(round(theme.slider.track(query).corners), end, "{at}");
            assert_eq!(round(theme.slider.active_track(query).corners), end, "{at}");
            for bar in [
                theme.progress_bar.track(query),
                theme.progress_bar.fill(query),
            ] {
                let heights = [bar.min_size[1], bar.max_size[1]];
                assert_eq!(heights, [Some(bars[i]); 2], "{at}");
                let end = CornerRadius::Uniform(bars[i] / 2.0);
                assert_eq!(round(bar.corners), end, "{at}");
            }
            // An empty bar's cap was read in the regular size and stays.
            let cap = theme.progress_bar.fill(query).min_size[0];
            let regular = theme.progress_bar.fill(WidgetState::NONE).min_size[0];
            assert!(cap.is_some() && cap == regular, "{at}");
        }
    }
}

/// Every look of the controls recorded changes at once (macos-rows.md MAC-64.2
/// to MAC-64.7, MAC-64.10 to MAC-64.12, MAC-65.26 to MAC-65.36, MAC-67.1 to
/// MAC-67.15) but macOS 15's legacy scroll bar knob, macOS 27's filled part of
/// a slider, its held toolbar button and its held window button, and everywhere
/// the progress bar's length, which takes 500 ms; an overlay scroll bar goes
/// some 500 ms after the last event, a tooltip some 260 after the pointer, both
/// fading, and a submenu closes at once (MAC-63.23, MAC-68.19). Under no motion
/// nothing takes a time.
#[test]
fn the_looks_of_the_controls_change_in_the_times_read() {
    let none = WidgetState::NONE;
    let linear = |duration_ms, delay_ms| Transition {
        duration_ms,
        delay_ms,
        timing: Timing::Linear,
    };
    for (preset, theme) in every_theme() {
        let close = CaptionButtonKind::Close;
        for (name, part) in [
            ("slider.track", theme.slider.track(none)),
            ("slider.active_track", theme.slider.active_track(none)),
            ("input.field", theme.input.field(none)),
            ("text_area.field", theme.text_area.field(none)),
            ("combo_box.field", theme.combo_box.field(none)),
            ("combo_box.item", theme.combo_box.item(none)),
            ("combo_box.list", theme.combo_box.list(none)),
            ("toolbar.button", theme.toolbar.button(none)),
            ("tab.tab", theme.tab.tab(none)),
            ("list.highlight", theme.list.highlight(none)),
            ("list.header", theme.list.header(none)),
            ("menu.item", theme.menu.item(none)),
            ("menu.panel", theme.menu.panel(none)),
            ("sidebar.item", theme.sidebar.item(none)),
            ("scrollbar.thumb", theme.scrollbar.thumb(none)),
            ("scrollbar.track", theme.scrollbar.track(none)),
            (
                "window.caption_button",
                theme.window.caption_button(close, none),
            ),
            ("tooltip.panel", theme.tooltip.panel.clone()),
        ] {
            let want = match (preset, name) {
                (Preset::MacosGoldenGate, "slider.active_track") => linear(90, 0),
                (Preset::MacosGoldenGate, "window.caption_button") => linear(130, 0),
                _ => AT_ONCE,
            };
            assert_eq!(part.transition, Some(want), "{preset:?} {name}");
        }
        let legacy = with_scrollers(preset, &theme.context, false);
        let want = match preset {
            Preset::MacosMonterey => linear(115, 0),
            _ => AT_ONCE,
        };
        let knob = legacy.scrollbar.thumb(none).transition;
        assert_eq!(knob, Some(want), "{preset:?}");
        // A connector takes the transition of the state a part goes to, so a button let go under
        // the pointer and one switched off there go by the hovered look's (MAC-65.29, limits.md).
        let hovered = theme.toolbar.button(WidgetState::HOVER).transition;
        assert_eq!(hovered, Some(AT_ONCE), "{preset:?}");
        let held = theme.toolbar.button(WidgetState::PRESSED).transition;
        let want = match (preset, theme.context.scheme) {
            (Preset::MacosGoldenGate, Scheme::Light) => 200,
            (Preset::MacosGoldenGate, Scheme::Dark) => 307,
            _ => 0,
        };
        let held = held.map(|transition| transition.duration_ms);
        assert_eq!(held, Some(want), "{preset:?}");
        // From macOS 26 on the held knob is a lens, which has no field (limits.md).
        let want = (preset == Preset::MacosMonterey).then_some(AT_ONCE);
        assert_eq!(theme.slider.thumb(none).transition, want, "{preset:?}");
        let timings = &theme.timings;
        let advances = theme.progress_bar.fill(none).transition;
        let (drag, rule) = match preset {
            Preset::MacosGoldenGate => (4.0, None),
            _ => (3.0, Some(DragRule::PerAxis)),
        };
        assert_eq!(timings.drag_threshold_px, Some(drag), "{preset:?}");
        assert_eq!(timings.drag_rule, rule, "{preset:?}");
        let got = [
            timings.scrollbar_auto_hide_ms,
            timings.tooltip_linger_ms,
            timings.menu_hover_close_ms,
            advances.map(|transition| transition.duration_ms),
            theme
                .tooltip
                .exit_transition
                .map(|transition| transition.duration_ms),
        ];
        let (stays, lingers) = match preset {
            Preset::MacosMonterey => (490, 265),
            Preset::MacosTahoe => (500, 265),
            _ => (493, 250),
        };
        let want = [stays, lingers, 0, 500, 500].map(Some);
        assert_eq!(got, want, "{preset:?}");
    }
    let still = ThemeContext::light().with_motion(MotionPreference::None);
    let theme = Theme::preset(Preset::MacosTahoe).resolve(&still);
    for transition in [
        theme.progress_bar.fill(none).transition,
        theme.tooltip.exit_transition,
        theme.scrollbar.hide_transition,
    ] {
        let times = transition.map(|transition| transition.duration_ms);
        assert_eq!(times, Some(0));
    }
}

/// On macOS 26 a window's buttons show black marks at 0.5 under the pointer
/// and none at rest, and a held close or minimize button's disc lies under
/// black at 0.2 (macos-rows.md MAC-64.12, MAC-64.13: #f7c000 to #c69900 in the
/// film, whose colours are not the disc's own); the zoom button's held disc
/// was not read, and of an inactive window nothing.
#[test]
fn macos_26_s_window_buttons_have_their_marks_under_the_pointer() {
    let (none, hover, pressed) = (WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED);
    let mark = srgb8(0x0000_0080);
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let window = Theme::preset(Preset::MacosTahoe).resolve(&ctx).window;
        let inactive = Theme::preset(Preset::MacosTahoe)
            .resolve(&ctx.with_window_active(false))
            .window;
        for (kind, size, disc, held) in [
            (CaptionButtonKind::Close, 8.0, 0xff5c_5fff, 0xcc4a_4cff),
            (CaptionButtonKind::Minimize, 8.0, 0xfac8_00ff, 0xc8a0_00ff),
            (CaptionButtonKind::Maximize, 6.0, 0x34c7_59ff, 0x34c7_59ff),
            (CaptionButtonKind::Restore, 6.0, 0x34c7_59ff, 0x34c7_59ff),
        ] {
            let at = format!("{scheme:?} {kind:?}");
            let icon = |state| window.caption_icon(kind, state);
            assert_eq!(icon(none).size, size, "{at}");
            let colours = [none, hover, pressed, hover | pressed].map(|state| icon(state).color);
            assert_eq!(colours, [Color::TRANSPARENT, mark, mark, mark], "{at}");
            let fill = |state| solid(&window.caption_button(kind, state).fill);
            for (state, want) in [(none, disc), (hover, disc), (pressed, held)] {
                assert!(within(fill(state), want, 1), "{at} {state:?}");
            }
            let off = |state| inactive.caption_icon(kind, state).color;
            assert_eq!([none, hover].map(off), [Color::TRANSPARENT; 2], "{at}");
        }
    }
}

/// A text view draws no ring, only its caret (macos-rows.md MAC-64.4,
/// MAC-65.28, MAC-67.4).
#[test]
fn a_text_view_has_no_ring() {
    for (preset, theme) in every_theme() {
        let field = theme.text_area.field(WidgetState::NONE);
        assert_eq!(field.focus, None, "{preset:?}");
        assert!(field.stated.contains(PartStated::FOCUS), "{preset:?}");
    }
}

/// A disabled legacy-style scroll bar has no knob, and its groove stays
/// (macos-rows.md MAC-62.8, MAC-64.25, MAC-65.12, MAC-66.9).
#[test]
fn a_disabled_legacy_scroll_bar_has_no_knob() {
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let bar = with_scrollers(preset, &ctx, false).scrollbar;
        let (none, off) = (WidgetState::NONE, WidgetState::DISABLED);
        assert_eq!(bar.thumb(off).fill, Paint::None, "{preset:?}");
        assert_ne!(bar.thumb(none).fill, Paint::None, "{preset:?}");
        assert_eq!(bar.track(off).fill, bar.track(none).fill, "{preset:?}");
    }
}

/// A disabled segmented control's labels are at a quarter of their strength,
/// the chosen one's too where it is not on the accent (macos-rows.md
/// MAC-62.7, MAC-64.24), and under Increase Contrast at 0.56 in light and
/// 0.50 in dark (MAC-64.21, MAC-65.12), where AppKit's chosen one is white on
/// white.
#[test]
fn a_disabled_segment_s_label_is_as_read() {
    let off = WidgetState::DISABLED;
    for (preset, scheme) in every_scheme() {
        let at = format!("{preset:?} {scheme:?}");
        let at_rest = ThemeContext::default().with_scheme(scheme);
        for (ctx, own) in [
            (at_rest, [0x0000_0040, 0xffff_ff40]),
            (increased(scheme), [0x0000_008e, 0xffff_ff7f]),
        ] {
            let theme = Theme::preset(preset).resolve(&ctx);
            let [light, dark] = own;
            let own = if scheme == Scheme::Light { light } else { dark };
            let label = |state| Some(theme.segmented_control.label(state).color);
            assert!(within(label(off), own, 2), "{at}: {:?}", label(off));
            if preset == Preset::MacosMonterey {
                assert_eq!(label(off | WidgetState::SELECTED), label(off), "{at}");
            }
        }
    }
}

/// Under Increase Contrast the text of a disabled button, field and menu item
/// and a menu's shortcuts are tertiaryLabelColor (macos-rows.md MAC-64.21,
/// MAC-64.22, MAC-65.12), in light a weaker black than the disabled text; a
/// tooltip's text is opaque (MAC-64.16, MAC-65.10).
#[test]
fn increase_contrast_letters_the_disabled_parts_as_read() {
    let off = WidgetState::DISABLED;
    for (preset, scheme) in every_scheme() {
        let at = format!("{preset:?} {scheme:?}");
        let theme = Theme::preset(preset).resolve(&increased(scheme));
        let want = match scheme {
            Scheme::Light => srgb8(0x0000_008e),
            Scheme::Dark => theme.colors.disabled_text,
        };
        for (name, got) in [
            ("button", theme.button.label(ButtonQuery::new(off)).color),
            ("combo box", theme.combo_box.label(off).color),
            ("its arrows", theme.combo_box.chevron(off).color),
            ("field", theme.input.text(off).color),
            ("menu item", theme.menu.item_label(off).color),
            ("menu icon", theme.menu.icon(off).color),
            ("shortcut", theme.menu.shortcut(WidgetState::NONE).color),
        ] {
            assert_eq!(got, want, "{at} {name}");
        }
        // macOS 15's placeholder is that too, macOS 26's its own at rest.
        let placeholder = |state| theme.input.placeholder(state).color;
        let want = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Light) => srgb8(0x0000_008e),
            _ => placeholder(WidgetState::NONE),
        };
        assert_eq!(placeholder(off), want, "{at}");
        let text = match scheme {
            Scheme::Light => hex(0x000000),
            Scheme::Dark => hex(0xffffff),
        };
        assert_eq!(theme.tooltip.text.color, text, "{at}");
        assert_eq!(theme.colors.tooltip.foreground, Some(text), "{at}");
    }
}

/// Under Increase Contrast macOS 15's tool buttons have a line of one pixel,
/// black or white at 0.65 (macos-rows.md MAC-65.19), which over the bar gives
/// #525252 and #b8b8b8, and its greys their own (MAC-64.23); hovered none was
/// read and none changes (MAC-CTC-5.2).
#[test]
fn increase_contrast_outlines_macos_15_s_tool_buttons() {
    let (none, held) = (WidgetState::NONE, WidgetState::PRESSED);
    let on = WidgetState::CHECKED;
    for (scheme, edge, fills, labels, icons) in [
        (
            Scheme::Light,
            0x0000_00a6,
            [0xcfcfcf, 0x525252, 0x3b3b3b],
            [0x383838, 0x000000, 0xffffff],
            [0x424242, 0x0b0b0b, 0xf6f6f6],
        ),
        (
            Scheme::Dark,
            0xffff_ffa6,
            [0x7d7d7d, 0xaeaeae, 0xc6c6c6],
            [0xc2c2c2, 0xffffff, 0x000000],
            [0xbbbbbb, 0xf8f8f8, 0x090909],
        ),
    ] {
        let theme = Theme::preset(Preset::MacosMonterey).resolve(&increased(scheme));
        let button = |state| theme.toolbar.button(state);
        for state in [none, held] {
            let got = line_colours(&button(state).stroke);
            assert_eq!(got, [Some(srgb8(edge)); 3], "{scheme:?} {state:?}");
        }
        let checked = (scheme == Scheme::Dark).then(|| hex(0xb8b8b8));
        assert_eq!(line_colours(&button(on).stroke), [checked; 3], "{scheme:?}");
        for (state, want) in [held, on, on | held].into_iter().zip(fills) {
            assert_eq!(solid(&button(state).fill), Some(hex(want)), "{scheme:?}");
        }
        for (i, state) in [none, held, on].into_iter().enumerate() {
            let label = theme.toolbar.button_label(state).color;
            assert_eq!(label, hex(labels[i]), "{scheme:?} {state:?}");
            let icon = theme.toolbar.button_icon(state).color;
            assert_eq!(icon, hex(icons[i]), "{scheme:?} {state:?}");
        }
    }
}

/// Under Increase Contrast a tooltip has a line inside its edge, light and
/// dark (macos-rows.md MAC-64.16: over its fill #f4f4f4f8 / #c7c7c7f1 and
/// #f6f6f6f7 / #c8c8c8f1, on 27 MAC-64.15), and with Reduce Transparency one
/// of its own over an opaque fill (MAC-65.15, MAC-65.16, MAC-68.6).
#[test]
fn increase_contrast_outlines_the_tooltip() {
    for ((preset, scheme), (blurred, opaque)) in every_scheme().into_iter().zip([
        (0xf4f4_f4f8, 0xfefe_feff),
        (0xc7c7_c7f1, 0xbebe_beff),
        (0xf6f6_f6f7, 0xfefe_feff),
        (0xc8c8_c8f1, 0xbfbf_bfff),
        (0xf6f6_f6f7, 0xfefe_feff),
        (0x5858_58da, 0x4f4f_4fff),
    ]) {
        for (blur, want) in [(true, blurred), (false, opaque)] {
            let ctx = increased(scheme).with_backdrop_blur(blur);
            let panel = Theme::preset(preset).resolve(&ctx).tooltip.panel;
            let line = Stroke::uniform_aligned(1.0, srgb8(want), StrokeAlign::Outside);
            assert_eq!(panel.stroke, line, "{preset:?} {scheme:?} {blur}");
        }
    }
}

#[test]
fn a_primary_button_keeps_the_accent_s_paint_until_disabled() {
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let paints =
            (generation(preset).accents)(theme.colors.accent.fill, scheme, Contrast::Normal);
        for (state, want) in [
            (WidgetState::NONE, &paints.button),
            (WidgetState::HOVER, &paints.button),
            (WidgetState::PRESSED, &paints.button_pressed),
        ] {
            let query = ButtonQuery::primary().state(state);
            assert_eq!(&theme.button.body(query).fill, want, "{preset:?} {state:?}");
            let label = theme.button.label(query).color;
            let want = white_on_accent(preset, scheme, state.contains(WidgetState::PRESSED));
            assert_eq!(label, want, "{preset:?} {scheme:?} {state:?}");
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

/// The default button's look is stated for its states too, hovered as at
/// rest, as hover draws nothing on a push button, and so is the hovered
/// destructive button's; a pressed destructive button was not read on the
/// alert's tint, so what its preset states of it at rest is not stated for
/// the press.
#[test]
fn the_accented_buttons_looks_are_stated_for_their_states() {
    for preset in PRESETS {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(preset).resolve(&ctx);
            let parts = |query: ButtonQuery, state| theme.button.parts(query.state(state));
            let rest = parts(ButtonQuery::primary(), WidgetState::NONE);
            assert!(!rest.body.from_state.contains(PartStated::FILL));
            for state in [
                WidgetState::HOVER,
                WidgetState::PRESSED,
                WidgetState::HOVER | WidgetState::PRESSED,
            ] {
                let button = parts(ButtonQuery::primary(), state);
                let at = format!("{preset:?} {:?} {state:?}", ctx.scheme);
                let look = PartStated::FILL | PartStated::STROKE;
                assert!(button.body.from_state.contains(look), "{at}");
                assert!(button.label.from_state.contains(TextStated::COLOR), "{at}");
                if state == WidgetState::HOVER {
                    assert_eq!(button.body.fill, rest.body.fill, "{at}");
                    assert_eq!(button.label.color, rest.label.color, "{at}");
                }
            }
            let hovered = parts(ButtonQuery::destructive(), WidgetState::HOVER);
            let pressed = parts(ButtonQuery::destructive(), WidgetState::PRESSED);
            assert!(hovered.body.from_state.contains(PartStated::FILL));
            assert!(hovered.label.from_state.contains(TextStated::COLOR));
            assert!(!pressed.label.from_state.contains(TextStated::COLOR));
            // macOS 15's has the push button's bezel, whose pressed fill was read.
            assert_eq!(
                pressed.body.from_state.contains(PartStated::FILL),
                preset == Preset::MacosMonterey,
                "{preset:?}"
            );
        }
    }
}

/// The on thumb's size is stated for the on switch in every control size, and
/// is the off one's.
#[test]
fn the_on_thumb_s_size_is_stated_in_every_control_size() {
    for preset in PRESETS {
        let theme = Theme::preset(preset).resolve(&ThemeContext::light());
        for size in [
            ControlSize::Mini,
            ControlSize::Small,
            ControlSize::Regular,
            ControlSize::Large,
        ] {
            let thumb = |state| {
                let query: StyleQuery = StyleQuery::new(state).size(size);
                theme.switch.thumb(query)
            };
            let on = thumb(WidgetState::CHECKED);
            assert!(
                on.from_state
                    .contains(PartStated::MIN_SIZE | PartStated::MAX_SIZE),
                "{preset:?} {size:?}"
            );
            assert_eq!(on.min_size, thumb(WidgetState::NONE).min_size);
        }
    }
}

/// The title bar has its three buttons, the third's restored too, and no
/// window icon: nothing is stated of one.
#[test]
fn no_window_icon_is_stated() {
    for preset in PRESETS {
        for active in [true, false] {
            let ctx = ThemeContext::light().with_window_active(active);
            let window = Theme::preset(preset).resolve(&ctx).window;
            let icon = CaptionButtonKind::WindowIcon;
            assert_eq!(
                window.caption_button(icon, WidgetState::NONE),
                PartStyle::default(),
                "{preset:?}"
            );
            assert_eq!(
                window.caption_icon(icon, WidgetState::NONE),
                IconStyle::default(),
                "{preset:?}"
            );
        }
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
/// circle has none, so no separator-coloured rim darkens its accent. A side
/// bar's is the one read: on macOS 15 a divider towards the content (MAC-66.18),
/// on 26 all round (MAC-62.13), on 27 none (MAC-66.17).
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
        let unchecked = theme.radio.indicator(WidgetState::NONE).stroke;
        assert_eq!(width(&unchecked), Some(1.0), "{preset:?}");
        assert_eq!(theme.layout.border_width, 1.0, "{preset:?}");
        let sidebar = theme.sidebar.container(WidgetState::NONE).stroke;
        let light = theme.context.scheme == Scheme::Light;
        let mirrored = Theme::preset(preset)
            .resolve(&theme.context.clone().with_direction(Direction::Rtl))
            .sidebar
            .container(WidgetState::NONE)
            .stroke;
        let none = StrokeSide::default;
        let divider = || StrokeSide {
            width: 1.0,
            paint: Paint::Solid(srgb8(if light { 0xd1d1_d1ff } else { 0x0000_00ff })),
        };
        let want = match preset {
            Preset::MacosTahoe => {
                let line = srgb8(if light { 0xffff_ffff } else { 0x3636_36ff });
                [Stroke::uniform(1.0, line), Stroke::uniform(1.0, line)]
            }
            Preset::MacosMonterey => [
                Stroke::sides(none(), divider(), none(), none(), StrokeAlign::Inside),
                Stroke::sides(none(), none(), none(), divider(), StrokeAlign::Inside),
            ],
            _ => [Stroke::None, Stroke::None],
        };
        assert_eq!([sidebar, mirrored], want, "{preset:?}");
    }
}

/// In dark the window and the tooltip have a light line just inside their
/// edge, the window's lighter at the top and weaker in a window that is not
/// key (macos-rows.md MAC-58.29, MAC-59, MAC-52.1); in light none shows. macOS 26's
/// menu, popover and alert have one in both schemes (MAC-58.5, MAC-58.14),
/// macOS 27's in dark alone, lighter at the top and the bottom (MAC-59.4),
/// where the window's is even; up to macOS 15 no row gives the dark ones, nor
/// the menu's in light: there it is not stated. Before, every theme claimed
/// there was none. The panels' are the opaque look's, which the default
/// context gives; the translucent one's are
/// [`the_panels_and_the_title_bar_have_two_looks`]'s.
#[test]
fn the_dark_panels_have_a_light_line_inside_their_edge() {
    let rim = |[top, side, bottom]: [u32; 3]| {
        let line = |color| StrokeSide {
            width: 1.0,
            paint: Paint::Solid(hex(color)),
        };
        Stroke::sides(
            line(top),
            line(side),
            line(bottom),
            line(side),
            StrokeAlign::Outside,
        )
    };
    let even = |line: u32| Stroke::uniform_aligned(1.0, hex(line), StrokeAlign::Outside);
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let [active, inactive] = [true, false].map(|active| {
            let ctx = ctx.clone().with_window_active(active);
            Theme::preset(preset).resolve(&ctx)
        });
        let want = match (preset, scheme) {
            (_, Scheme::Light) => [Stroke::None, Stroke::None],
            (Preset::MacosGoldenGate, _) => [0x353535, 0x303030].map(even),
            (Preset::MacosTahoe, _) => [
                [0x5d5d5d, 0x4b4b4b, 0x4b4b4b],
                [0x595959, 0x474747, 0x474747],
            ]
            .map(rim),
            _ => [
                [0x636363, 0x535353, 0x535353],
                [0x525252, 0x4f4f4f, 0x4f4f4f],
            ]
            .map(rim),
        };
        for (theme, want) in [&active, &inactive].into_iter().zip(want) {
            let frame = theme.window.frame(WindowState::default());
            assert_eq!(frame.stroke, want, "{preset:?} {scheme:?}");
            assert!(frame.stated.contains(PartStated::STROKE), "{preset:?}");
        }
        // macOS 27's is darker (MAC-66.2)
        let tooltip = match (preset, scheme) {
            (_, Scheme::Light) => Stroke::None,
            (Preset::MacosGoldenGate, Scheme::Dark) => even(0x484848),
            (_, Scheme::Dark) => even(0x565656),
        };
        assert_eq!(
            active.tooltip.panel.stroke, tooltip,
            "{preset:?} {scheme:?}"
        );
        // The menu's, the popover's and the alert's; `None` where it is not stated.
        let want = match (preset, scheme) {
            (Preset::MacosTahoe, Scheme::Light) => [0xfcfcfc; 3].map(even).map(Some),
            (Preset::MacosTahoe, Scheme::Dark) => {
                [0x545454, 0x545454, 0x555555].map(even).map(Some)
            }
            (Preset::MacosGoldenGate, Scheme::Light) => [(); 3].map(|()| Some(Stroke::None)),
            (Preset::MacosGoldenGate, Scheme::Dark) => [0x515151, 0x4f4f4f, 0x515151]
                .map(|end| rim([end, 0x2b2b2b, end]))
                .map(Some),
            _ => [None, None, None],
        };
        let panels = [
            active.menu.panel(WidgetState::NONE),
            active.popover.panel.clone(),
            active.dialog.panel.clone(),
        ];
        let absent = preset == Preset::MacosMonterey && scheme == Scheme::Light;
        for (part, (panel, want)) in panels.iter().zip(want).enumerate() {
            assert_eq!(
                panel.stated.contains(PartStated::STROKE),
                want.is_some() || (absent && part > 0),
                "{preset:?} {scheme:?}, part {part}"
            );
            let line = want.unwrap_or(Stroke::None);
            assert_eq!(panel.stroke, line, "{preset:?} {scheme:?}, part {part}");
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
    let [monterey, tahoe, golden_gate] = PRESETS;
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
        (
            golden_gate,
            Light,
            [0.15, 0.14, 0.14, 0.27, 0.18],
            [0.4, 0.214, 0.25, 0.25, 0.2],
        ),
        (
            golden_gate,
            Dark,
            [0.93, 0.83, 0.83, 0.85, 0.45],
            [0.7, 0.465, 0.31, 0.3, 0.25],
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
        // macOS 27's in a window that is not key: MAC-59.5.
        let away_falls = match (preset == golden_gate, scheme) {
            (false, _) => [24.0, 8.0],
            (true, Light) => [15.5, 7.0],
            (true, Dark) => [15.7, 6.6],
        };
        let falls = [
            [40.0, 18.0],
            away_falls,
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
        // The default button's and the toggle's own shadow on macOS 15 was read and not fitted
        // (MAC-50.9); disabled, it is the plain button's.
        let checked = ButtonQuery::new(WidgetState::CHECKED);
        for query in [ButtonQuery::primary(), checked] {
            let stated = theme.button.body(query).stated;
            assert_eq!(stated.contains(PartStated::SHADOWS), !monterey);
            let body = theme.button.body(query.state(disabled));
            assert_eq!(layers(&body), halves, "{preset:?} {scheme:?}");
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

/// The unchecked box of macOS 15: in light its line is darker at the top than
/// on the other sides, in every state (fits-accents.md, L192), in dark its
/// fill a white that grows denser downwards (L191). One colour for either
/// drew the top edge as light as the sides, and the dark box flat.
#[test]
fn monterey_s_unchecked_box_is_shaded() {
    let light = Theme::preset(Preset::MacosMonterey).resolve(&ThemeContext::light());
    for (state, top, side) in [
        (WidgetState::NONE, 0xbcbc_bcff, 0xd1d1_d1ff),
        (WidgetState::HOVER, 0xbcbc_bcff, 0xd1d1_d1ff),
        (WidgetState::PRESSED, 0xb3b3_b3ff, 0xc7c7_c7ff),
        (WidgetState::DISABLED, 0xbbbb_bb80, 0xd1d1_d180),
    ] {
        let edge = light.checkbox.indicator(state).stroke;
        let Stroke::Complex(sides) = &edge else {
            panic!("{state:?}: {edge:?}");
        };
        for (line, want) in [
            (&sides.top, top),
            (&sides.right, side),
            (&sides.bottom, side),
            (&sides.left, side),
        ] {
            assert_eq!(line.width, 1.0, "{state:?}");
            assert_eq!(solid(&line.paint), Some(srgb8(want)), "{state:?}");
        }
        let circle = stroke_color(&light.radio.indicator(state).stroke);
        let want = if state == WidgetState::PRESSED {
            0xc5c5_c5f8
        } else {
            side
        };
        assert_eq!(circle, Some(srgb8(want)), "{state:?}");
    }
    let dark = Theme::preset(Preset::MacosMonterey).resolve(&ThemeContext::dark());
    for state in [WidgetState::NONE, WidgetState::HOVER] {
        for fill in [
            dark.checkbox.indicator(state).fill,
            dark.radio.indicator(state).fill,
        ] {
            let Paint::Complex(complex) = &fill else {
                panic!("{state:?}: {fill:?}");
            };
            let [PaintLayer::LinearGradient { stops, .. }] = &*complex.layers else {
                panic!("{state:?}: {fill:?}");
            };
            let stops: Vec<_> = stops.iter().map(|s| (s.offset, s.color)).collect();
            let want = [(0.0, srgb8(0xffff_ff21)), (1.0, srgb8(0xffff_ff49))];
            assert_eq!(stops, want, "{state:?}");
        }
    }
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
        // A list dims nothing: its chosen row is one without the focus (MAC-62.6, MAC-66.8).
        let selected = ListQuery::new(disabled | WidgetState::SELECTED);
        let want = theme.colors.selection.unfocused_foreground;
        let label = theme.list.item_label(selected).color;
        assert_eq!(Some(label), want, "{preset:?}");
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
/// measured fills and labels, from macOS 26 on the accent at rest; checked,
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
            Preset::MacosMonterey => Corners::uniform(5.0),
            _ => CONTINUOUS_PILL,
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
        // On the accent, hovered as fitted to the default one and pressed the accent less 25 a
        // channel in light, plus 35 in dark (MAC-50.3), on macOS 27 less 20 and plus 20
        // (MAC-57.20).
        let (fill, hover, pressed) = c
            .toolbar_checked_off_accent
            .or_else(|| {
                let pressed = hex(match (preset, scheme) {
                    (Preset::MacosGoldenGate, Scheme::Light) => 0x0066eb,
                    (Preset::MacosGoldenGate, Scheme::Dark) => 0x148eff,
                    (_, Scheme::Light) => 0x0061e6,
                    (_, Scheme::Dark) => 0x239dff,
                });
                c.toolbar_checked_hover
                    .map(|hover| (c.accent, hover, pressed))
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
        // Read on macOS 15 and 27 (macos.md E24, MAC-57.19).
        let measured = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Light) => Some(hex(0x3c3c3c)),
            (Preset::MacosMonterey, Scheme::Dark) => Some(hex(0xe5e5e5)),
            (Preset::MacosGoldenGate, Scheme::Light) => Some(hex(0x000000)),
            (Preset::MacosGoldenGate, Scheme::Dark) => Some(hex(0xffffff)),
            _ => None,
        };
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

/// A toolbar button keeps its measured room beside its title (MAC-60.59), in
/// every state, and 0 above and below it: round the title "Button", 41 wide,
/// it is as wide as AppKit's (MAC-17.1, MAC-57.16).
#[test]
fn the_toolbar_button_keeps_its_room_beside_its_title() {
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let width = match preset {
            Preset::MacosMonterey => 55.0,
            Preset::MacosTahoe => 57.0,
            _ => 65.0,
        };
        for state in [
            WidgetState::NONE,
            WidgetState::PRESSED,
            WidgetState::CHECKED,
            WidgetState::DISABLED,
        ] {
            let button = theme.toolbar.button(state);
            let room = button.padding;
            assert_eq!(room.left, room.right, "{preset:?} {state:?}");
            assert_eq!(room.left + 41.0 + room.right, width, "{preset:?} {state:?}");
            let stated = button.stated;
            assert!(stated.contains(PartStated::PADDING_LEFT | PartStated::PADDING_RIGHT));
            // nothing above and below: the height is the least height, whatever it holds
            assert!(stated.contains(PartStated::PADDING_TOP | PartStated::PADDING_BOTTOM));
            assert_eq!([room.top, room.bottom], [0.0; 2], "{preset:?} {state:?}");
        }
    }
}

/// A toolbar button that holds an image alone is 40 wide on 15 and a circle
/// of 36 on 27, neither of them the image and the room beside a title; on 26
/// it is 36 at least, which the preset's own image and that room give too
/// (MAC-57.16, MAC-60.59, MAC-63.4).
#[test]
fn the_toolbar_button_with_an_image_alone_has_its_measured_width() {
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let button = theme.toolbar.button(WidgetState::NONE);
        let beside = button.padding.left + button.padding.right;
        let stated = theme.toolbar.image_button_width;
        match preset {
            Preset::MacosMonterey => {
                assert_eq!(stated, Some(40.0), "{scheme:?}");
                assert_eq!(17.0 + beside, 31.0, "{scheme:?}");
            }
            Preset::MacosTahoe => {
                assert_eq!(stated, Some(36.0), "{scheme:?}");
                let icon = theme.toolbar.button_icon(WidgetState::NONE).size;
                assert_eq!(stated, Some(icon + beside), "{scheme:?}");
            }
            _ => {
                assert_eq!(stated, Some(36.0), "{scheme:?}");
                assert_eq!(stated, button.min_size[1], "{scheme:?}");
                assert_eq!(23.0 + beside, 47.0, "{scheme:?}");
            }
        }
    }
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

/// The theme of `preset` for `ctx` with the scrollers of one style.
fn with_scrollers(preset: Preset, ctx: &ThemeContext, overlay: bool) -> ResolvedTheme {
    let system = SystemOverrides {
        overlay_scrollbars: Some(overlay),
        ..SystemOverrides::default()
    };
    Theme::preset(preset)
        .with_system_overrides(system)
        .resolve(ctx)
}

/// The overlay knob has one colour in every state, its groove shows only
/// under the pointer; the legacy knob has its rest fill and, hovered and
/// pressed, its active one, over its own groove (measured/macos-rows.md
/// MAC-CTL-10.1, MAC-60.45 to MAC-60.47), each as wide as its style's
/// (macos.md 22 to 24). The knob's colour as the capture shows it has the
/// groove in it: stated so, the groove would show twice; and with no fill at
/// rest a toolkit's own grey scrolled by.
#[test]
fn the_scroll_handle_follows_the_scroller_s_style() {
    for (preset, scheme, [overlay_knob, widened, rest, active, track], [idle, wide, legacy]) in [
        (
            Preset::MacosMonterey,
            Scheme::Light,
            [
                0x0000_0080_u32,
                0xfafa_fabf,
                0xc2c2_c2ff,
                0x7d7d_7dff,
                0xfafa_faff,
            ],
            [7.0_f32, 11.0, 8.0],
        ),
        (
            Preset::MacosMonterey,
            Scheme::Dark,
            [
                0xffff_ff80,
                0xc9c9_c926,
                0xffff_ff4d,
                0xffff_ff80,
                0xc9c9_c913,
            ],
            [7.0, 11.0, 8.0],
        ),
        (
            Preset::MacosTahoe,
            Scheme::Light,
            [
                0x0000_007f,
                0x0000_000c,
                0x0000_007f,
                0x0000_007f,
                0x0000_000c,
            ],
            [6.0, 11.0, 11.0],
        ),
        (
            Preset::MacosTahoe,
            Scheme::Dark,
            [
                0xffff_ff8c,
                0xffff_ff0c,
                0xffff_ff8c,
                0xffff_ff8c,
                0xffff_ff0c,
            ],
            [6.0, 11.0, 11.0],
        ),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        for (overlay, knobs, tracks, widths) in [
            (true, [overlay_knob; 2], [0, widened], [idle, wide]),
            (false, [rest, active], [track; 2], [legacy; 2]),
        ] {
            let theme = with_scrollers(preset, &ctx, overlay);
            for (state, at) in [
                (WidgetState::NONE, 0),
                (WidgetState::HOVER, 1),
                (WidgetState::PRESSED, 1),
            ] {
                assert_eq!(
                    (
                        solid(&theme.scrollbar.thumb(state).fill),
                        solid(&theme.scrollbar.track(state).fill)
                    ),
                    (Some(srgb8(knobs[at])), Some(srgb8(tracks[at]))),
                    "{preset:?} {scheme:?} overlay {overlay} {state:?}"
                );
            }
            // the pointer on the groove beside the knob
            assert_eq!(
                solid(&theme.scrollbar.track(WidgetState::HOVER_WITHIN).fill),
                Some(srgb8(tracks[1])),
                "{preset:?} {scheme:?} overlay {overlay}"
            );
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

/// The knob's two ends are round, its line lies outside it and it stands
/// nearer to its view's edge than to the content on macOS 15, 3 from that edge
/// on 26 (MAC-60.45, MAC-60.46, MAC-CTL-10.1): unstated, a toolkit's own
/// corners and the middle of the groove would stand; as a stroke, the line
/// would take its pixel from the knob. From right to left the bar stands at
/// the left, so the margin does. At either end of the bar 1 of macOS 15's
/// knob is not drawn, 18 of the shortest one's 20, and nothing of 26's is
/// missing (MAC-CTL-10.3): unstated on 15, the knob would be drawn 2 too long.
#[test]
fn the_scroll_handle_is_a_pill_at_its_distance_from_the_edge() {
    for (preset, scheme) in every_scheme() {
        let monterey = preset == Preset::MacosMonterey;
        let light = scheme == Scheme::Light;
        for (overlay, direction) in [
            (true, Direction::Ltr),
            (true, Direction::Rtl),
            (false, Direction::Ltr),
            (false, Direction::Rtl),
        ] {
            let ctx = ThemeContext::default()
                .with_scheme(scheme)
                .with_direction(direction);
            let bar = with_scrollers(preset, &ctx, overlay).scrollbar;
            let name = format!("{preset:?} {scheme:?} overlay {overlay} {direction:?}");
            let margin = if monterey && overlay { 2.0 } else { 3.0 };
            let end = if monterey { 1.0 } else { 0.0 };
            assert_eq!(bar.min_thumb_length, 20.0, "{name}");
            let line = match (monterey, overlay, light) {
                (false, _, _) | (true, false, true) => None,
                (true, true, true) => Some(srgb8(0xffff_ff25)),
                (true, _, false) => Some(srgb8(0x0000_002e)),
            };
            for state in [
                WidgetState::NONE,
                WidgetState::HOVER,
                WidgetState::PRESSED | WidgetState::HOVER_WITHIN,
            ] {
                let upright = bar.thumb(StyleQuery::from(state).orientation(Orientation::Vertical));
                let flat = bar.thumb(StyleQuery::from(state).orientation(Orientation::Horizontal));
                let (side, stated_side) = match direction {
                    Direction::Ltr => (Edges::new(end, margin, end, 0.0), PartStated::MARGIN_RIGHT),
                    Direction::Rtl => (Edges::new(end, 0.0, end, margin), PartStated::MARGIN_LEFT),
                };
                assert_eq!(upright.margin, side, "{name} {state:?}");
                assert_eq!(flat.margin, Edges::new(0.0, end, margin, end), "{name}");
                assert_eq!(upright.corners, Corners::pill(), "{name}");
                assert_eq!(upright.stroke, Stroke::None, "{name}");
                assert!(
                    upright
                        .stated
                        .contains(stated_side | PartStated::CORNERS | PartStated::STROKE),
                    "{name} {state:?}"
                );
                assert!(flat.stated.contains(PartStated::MARGIN_BOTTOM), "{name}");
                for (part, ends) in [
                    (
                        &upright,
                        [PartStated::MARGIN_TOP, PartStated::MARGIN_BOTTOM],
                    ),
                    (&flat, [PartStated::MARGIN_LEFT, PartStated::MARGIN_RIGHT]),
                ] {
                    for side in ends {
                        assert_eq!(part.stated.contains(side), monterey, "{name} {side:?}");
                    }
                }
                assert!(upright.stated.contains(PartStated::SHADOWS), "{name}");
                let drawn = upright.shadows.as_deref().map(|layers| {
                    layers
                        .iter()
                        .map(|layer| (layer.color, layer.spread, layer.blur))
                        .collect::<Vec<_>>()
                });
                let want = line.map(|color| vec![(color, 1.0, 0.0)]);
                assert_eq!(drawn, want, "{name} {state:?}");
            }
        }
    }
}

/// macOS 15's groove has square ends and a line of one pixel on either side,
/// the one towards the content the stronger; an overlay one's show with the
/// groove. On 26 and 27 the groove is 11 wide with round ends, each 3 from its
/// end of the view, and has no line (TEXT-1.2, MAC-60.47, MAC-60.52):
/// unstated, each toolkit rounds its own way and the groove fills its strip.
#[test]
fn the_scroll_groove_has_its_lines_and_ends() {
    let on = |state: WidgetState, orientation| -> StyleQuery {
        StyleQuery::new(state).orientation(orientation)
    };
    for (preset, scheme) in every_scheme() {
        let monterey = preset == Preset::MacosMonterey;
        let (legacy, overlaid) = match scheme {
            Scheme::Light => ([0xe8e8_e8ff, 0xeded_edff], [0xd9d9_d9c7, 0xf3f3_f3c0]),
            Scheme::Dark => ([0xdbdb_db2b, 0xc5c5_c516], [0xe6e6_e633, 0xc9c9_c926]),
        };
        for (overlay, state, lines) in [
            (false, WidgetState::NONE, legacy),
            (false, WidgetState::HOVER, legacy),
            (true, WidgetState::HOVER, overlaid),
            (true, WidgetState::PRESSED, overlaid),
        ] {
            for direction in [Direction::Ltr, Direction::Rtl] {
                let ctx = ThemeContext::default()
                    .with_scheme(scheme)
                    .with_direction(direction);
                let bar = with_scrollers(preset, &ctx, overlay).scrollbar;
                let name = format!("{preset:?} {scheme:?} overlay {overlay} {state:?}");
                let track = bar.track(on(state, Orientation::Vertical));
                let flat = bar.track(on(state, Orientation::Horizontal));
                if !monterey {
                    assert_eq!(track.stroke, Stroke::None, "{name}");
                    assert!(flat.stated.contains(PartStated::STROKE), "{name}");
                    assert_eq!(track.corners, Corners::pill(), "{name}");
                    assert_eq!(bar.track_painted_width, Some(11.0), "{name}");
                    assert_eq!(track.margin, Edges::symmetric(3.0, 0.0), "{name}");
                    assert_eq!(flat.margin, Edges::symmetric(0.0, 3.0), "{name}");
                    let ends = PartStated::MARGIN_TOP | PartStated::MARGIN_BOTTOM;
                    assert!(track.stated.contains(ends), "{name}");
                    assert!(!track.stated.contains(PartStated::MARGIN_RIGHT), "{name}");
                    continue;
                }
                // it reaches the ends of its view (MAC-60.51)
                assert!(!track.stated.contains(PartStated::MARGIN_TOP), "{name}");
                assert_eq!(track.corners, Corners::uniform(0.0), "{name}");
                assert!(track.stated.contains(PartStated::CORNERS), "{name}");
                assert_eq!(bar.track_painted_width, None, "{name}");
                // a flat bar's were not read
                assert!(!flat.stated.contains(PartStated::STROKE), "{name}");
                let side = |color| StrokeSide {
                    width: 1.0,
                    paint: Paint::Solid(srgb8(color)),
                };
                let [content, edge] = lines.map(side);
                let (right, left) = match direction {
                    Direction::Ltr => (edge, content),
                    Direction::Rtl => (content, edge),
                };
                let none = StrokeSide::default();
                let want = Stroke::sides(none.clone(), right, none, left, StrokeAlign::Outside);
                assert_eq!(track.stroke, want, "{name} {direction:?}");
            }
        }
        let at_rest = with_scrollers(preset, &ThemeContext::default().with_scheme(scheme), true)
            .scrollbar
            .track(WidgetState::NONE);
        assert!(at_rest.stated.contains(PartStated::STROKE), "{preset:?}");
        assert_eq!(at_rest.stroke, Stroke::None, "{preset:?}");
    }
}

/// Under Increase Contrast macOS 15's legacy groove has lines of its own
/// (TEXTC-1.6), and 26's knob is again its own colour without the groove's
/// (MAC-CTC-4.4): the normal level's lines would be paler than the platform's.
#[test]
fn increased_contrast_has_its_own_scroll_groove_lines() {
    for (preset, scheme, knob, lines) in [
        (
            Preset::MacosMonterey,
            Scheme::Light,
            0x9090_90ff_u32,
            Some([0xc8c8_c8ff_u32, 0xc8c8_c8ff]),
        ),
        (
            Preset::MacosMonterey,
            Scheme::Dark,
            0xc8c8_c8ff,
            Some([0x5454_54ff, 0x4d4d_4dff]),
        ),
        (Preset::MacosTahoe, Scheme::Light, 0x0000_00c1, None),
        (Preset::MacosTahoe, Scheme::Dark, 0xffff_ffb3, None),
    ] {
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_contrast(Contrast::Increased);
        let bar = with_scrollers(preset, &ctx, false).scrollbar;
        let upright: StyleQuery =
            StyleQuery::new(WidgetState::NONE).orientation(Orientation::Vertical);
        let thumb = bar.thumb(upright);
        assert_eq!(
            solid(&thumb.fill),
            Some(srgb8(knob)),
            "{preset:?} {scheme:?}"
        );
        let drawn = match bar.track(upright).stroke {
            Stroke::Complex(sides) => solid(&sides.left.paint).zip(solid(&sides.right.paint)),
            _ => None,
        };
        let want = lines.map(|[content, edge]| (srgb8(content), srgb8(edge)));
        assert_eq!(drawn, want, "{preset:?} {scheme:?}");
        // the line round the knob, in dark on macOS 15 (MAC-60.56)
        let round = thumb
            .shadows
            .as_deref()
            .and_then(|layers| layers.first().map(|layer| layer.color));
        let want =
            (preset == Preset::MacosMonterey && scheme == Scheme::Dark).then(|| srgb8(0x0000_001a));
        assert_eq!(round, want, "{preset:?} {scheme:?}");
    }
}

/// Under Increase Contrast the overlay bar of macOS 26 and 27 is drawn with
/// the pointer on it as the legacy one is, its groove and its knob stronger
/// than at the normal level (MAC-60.56): at that level's alphas the bar
/// would stay pale.
#[test]
fn increased_contrast_strengthens_both_scroll_bars() {
    for (preset, scheme) in every_scheme() {
        if preset == Preset::MacosMonterey {
            continue;
        }
        let (knob, groove) = match scheme {
            Scheme::Light => (0x0000_00c1, 0x0000_0026),
            Scheme::Dark => (0xffff_ffb3, 0xffff_ff26),
        };
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_contrast(Contrast::Increased);
        for overlay in [false, true] {
            let bar = with_scrollers(preset, &ctx, overlay).scrollbar;
            for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                assert_eq!(
                    (solid(&bar.thumb(state).fill), solid(&bar.track(state).fill)),
                    (Some(srgb8(knob)), Some(srgb8(groove))),
                    "{preset:?} {scheme:?} overlay {overlay} {state:?}"
                );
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
        // On macOS 15 in light both are #f0f0f0 (measured/macos-rows.md MAC-51.2 and the accents'
        // `segment_selected_pressed`).
        let alike = preset == Preset::MacosMonterey && theme.context.scheme == Scheme::Light;
        assert_eq!(
            theme.segmented_control.segment(pressed).fill
                == theme.segmented_control.segment(WidgetState::PRESSED).fill,
            alike,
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
/// takes its own fill and the on track the accent's disabled paint, pressed
/// or not; no state draws an outline; the disabled knob is one colour on and
/// off.
#[test]
fn the_switch_s_disabled_look_wins_and_no_track_has_an_outline() {
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let paints =
            (generation(preset).accents)(theme.colors.accent.fill, scheme, Contrast::Normal);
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
        for state in [
            on_disabled,
            on_disabled | WidgetState::HOVER,
            on_disabled | WidgetState::PRESSED,
        ] {
            assert_eq!(
                theme.switch.track(state).fill,
                paints.switch_disabled,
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
        for preset in [Preset::MacosTahoe, Preset::MacosGoldenGate] {
            assert_eq!(title_bar(preset, false), title_bar(preset, true));
        }
    }
}

/// The close, the minimize and the zoom button lead the title bar, circles of
/// their size, each in its colour in the key window and all in one in
/// another, the zoomed window's button the zoom button's; the title is
/// dimmed there, unless a palette states the text (macos.md E15; the colours
/// macos-rows.md F2W-2.3, 2.4, MAC-58.31, MAC-58.32).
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
            [0xdf3d35, 0xdf9b0b, 0x06a61d, 0xa6a6a6].map(Some),
        ),
        (
            Preset::MacosMonterey,
            Scheme::Dark,
            [12.0, 8.0],
            [0xff5f57, 0xfebc2e, 0x28c840, 0x484848],
            [None; 4],
        ),
        (
            Preset::MacosTahoe,
            Scheme::Light,
            [14.0, 9.0],
            [0xff5c5f, 0xfac800, 0x34c759, 0xdcdcdc],
            [0xff3337, 0xf8ba00, 0x01b930, 0xd3d3d3].map(Some),
        ),
        (
            Preset::MacosTahoe,
            Scheme::Dark,
            [14.0, 9.0],
            [0xff5c5f, 0xfac800, 0x34c759, 0x3e3e3e],
            [0xec2124, 0xe6a800, 0x00a61d, 0x474747].map(Some),
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Light,
            [14.0, 9.0],
            [0xfa7f78, 0xfeca3a, 0x86d960, 0xf3f4f5],
            [0xde4f48, 0xd08d06, 0x509f32, 0xc9c9cd].map(Some),
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Dark,
            [14.0, 9.0],
            [0xf26056, 0xfdc101, 0x39c101, 0x484848],
            [Some(0xee544a), Some(0xf9b901), Some(0x01b901), None],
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
                    (Some(hex(fills[at])), edges[at].map(hex)),
                    "{preset:?} {scheme:?} {kind:?} active {active}"
                );
            }
            assert_eq!(
                button(CaptionButtonKind::Restore),
                button(CaptionButtonKind::Maximize)
            );
            // In the key window labelColor; in another, the one drawn (macos-rows.md MAC-66.21).
            let title = match (active, preset, scheme) {
                (true, _, Scheme::Light) => srgb8(0x0000_00d8),
                (true, _, _) => srgb8(0xffff_ffd8),
                (false, Preset::MacosMonterey, Scheme::Light) => hex(0xa4a4a4),
                (false, Preset::MacosMonterey, _) => hex(0x656565),
                (false, _, Scheme::Light) => hex(0xb8b8b8),
                (false, Preset::MacosTahoe, _) => hex(0x5c5c5c),
                (false, ..) => hex(0x646464),
            };
            assert_eq!(window.title(state).color, title, "{preset:?} {scheme:?}");
            let p = distinct_palette(scheme);
            let recoloured = Theme::preset(preset).with_palette(p.clone()).resolve(&ctx);
            assert_eq!(recoloured.window.title(state).color, p.foreground);
        }
    }
}

/// The system's title colour letters the key window's title, but not on a
/// palette's title bar: there the title takes the palette's text, in the key
/// window and in another. The macOS reader always reads that colour, so under
/// every palette the title kept it, the Mac's own on the palette's fill.
#[test]
fn the_system_s_title_colour_gives_way_to_a_palette() {
    let read = hex(0x123456);
    let state = WindowState::default();
    for (preset, scheme) in every_scheme() {
        let colors = OsColors {
            surfaces: Some(crate::reader::OsSurfaceOverrides {
                title_bar: Some(SurfaceColors::new(None, Some(read), None, None, None)),
                ..crate::reader::OsSurfaceOverrides::default()
            }),
            ..OsColors::default()
        };
        let system = SystemOverrides {
            color_schemes: vec![((scheme, Contrast::Normal), colors)],
            ..SystemOverrides::default()
        };
        let theme = Theme::preset(preset).with_system_overrides(system);
        let ctx = ThemeContext::default().with_scheme(scheme);
        let title = theme.resolve(&ctx).window.title(state).color;
        assert_eq!(title, read, "{preset:?} {scheme:?}");
        let p = distinct_palette(scheme);
        let recoloured = theme.with_palette(p.clone());
        for active in [true, false] {
            let window = recoloured
                .resolve(&ctx.clone().with_window_active(active))
                .window;
            assert_eq!(
                window.title(state).color,
                p.foreground,
                "{preset:?} {scheme:?} active {active}"
            );
        }
    }
}

/// Right to left exchanges the pop-up button's padding at its two sides and,
/// as the title bar follows the whole context's direction, the margin of its
/// buttons likewise; the scroll bar's sides have tests of
/// their own ([`the_scroll_handle_is_a_pill_at_its_distance_from_the_edge`],
/// [`the_scroll_groove_has_its_lines_and_ends`]), a table's header too
/// ([`a_sorted_column_s_title_is_semibold`]). It changes nothing else.
#[test]
fn right_to_left_mirrors_the_pop_up_button_s_the_title_bar_s_and_the_scroll_bar_s_sides_alone() {
    for preset in PRESETS {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(preset);
            let ltr = theme.resolve(&ctx);
            let rtl = theme.resolve(&ctx.clone().with_direction(Direction::Rtl));
            let field = |t: &ResolvedTheme| t.combo_box.field(WidgetState::NONE);
            let (l, r) = (field(&ltr), field(&rtl));
            assert_eq!(r.padding.right, l.padding.left, "{preset:?}");
            assert_eq!(r.padding.left, l.padding.right, "{preset:?}");
            assert_eq!(r.padding.top, l.padding.top, "{preset:?}");
            assert_eq!(r.padding.bottom, l.padding.bottom, "{preset:?}");
            assert_eq!(r.stated, l.stated, "{preset:?}");
            // An editable one's arrow's box stands 2 from the field's trailing edge up to macOS 15
            // and 4 since (MAC-61.4).
            let boxed = |t: &ResolvedTheme| t.combo_box.edit_arrow_button(WidgetState::NONE).margin;
            let (l, r) = (boxed(&ltr), boxed(&rtl));
            let inset = if preset == Preset::MacosMonterey {
                2.0
            } else {
                4.0
            };
            assert_eq!([l.left, l.right], [0.0, inset], "{preset:?}");
            assert_eq!([r.left, r.right], [inset, 0.0], "{preset:?}");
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
            same.scrollbar.thumb = ltr.scrollbar.thumb.clone();
            same.scrollbar.track = ltr.scrollbar.track.clone();
            same.toolbar.bar = ltr.toolbar.bar.clone();
            // `the_one_pixel_line_is_the_controls_alone` reads this one.
            same.sidebar.container = ltr.sidebar.container.clone();
            same.list.header = ltr.list.header.clone();
            // `a_tree_s_first_arrow_is_mirrored` reads this one.
            same.tree.arrow_button = ltr.tree.arrow_button.clone();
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
    for preset in PRESETS {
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

/// An alert's message is 20 from its top and 10 over the informative text, its last text 16 over
/// its buttons, 16 from the other edges (measured/macos-rows.md F2D-2.3): the 16 over the buttons
/// are the footer's, so none stands below the text, or it would stand there twice.
#[test]
fn an_alert_s_areas_have_their_own_room() {
    for (preset, theme) in every_theme() {
        let dialog = &theme.dialog;
        assert_eq!(
            dialog.header_padding,
            Some(Edges::new(20.0, 16.0, 0.0, 16.0)),
            "{preset:?}"
        );
        assert_eq!(
            dialog.panel.padding,
            Edges::new(10.0, 16.0, 0.0, 16.0),
            "{preset:?}"
        );
        assert_eq!(dialog.footer_padding, Some(Edges::all(16.0)), "{preset:?}");
    }
}

/// An alert's two buttons share its row and three stand in a column
/// (measured/macos-rows.md F2D-2.1, F2D-2.2), its texts centred on macOS 15
/// and 27 (MAC-58.8) and leading with an informative text on 26 (F2D-3.3):
/// unstated, each button would be as wide as its label, three in one row, and
/// the texts where the toolkit puts them.
#[test]
fn an_alert_s_buttons_and_texts_stand_as_measured() {
    for (preset, theme) in every_theme() {
        let dialog = &theme.dialog;
        assert_eq!(
            dialog.button_row_shares,
            Some(DialogButtonShares::Equal { min_shares: 1 })
        );
        assert_eq!(dialog.button_row_max, Some(2));
        assert_eq!(dialog.button_stack_gap, Some(6.0));
        assert_eq!(dialog.button.min_size, [None, Some(28.0)]);
        // 26's large push button is a capsule (MAC-RDS-2.1), its ends the continuous curve
        // (fits.md C2); 15's alert button's corners are rounder than its push button's (MAC-60.49)
        let corners = match preset {
            Preset::MacosMonterey => Corners::uniform(5.8),
            _ => Corners::continuous(14.0),
        };
        assert!(dialog.button.stated.contains(PartStated::CORNERS));
        assert_eq!(dialog.button.corners, corners);
        // 15 sets its Cancel apart (F2D-2.4)
        let before_cancel = (preset == Preset::MacosMonterey).then_some(16.0);
        assert_eq!(dialog.button_stack_cancel_gap, before_cancel, "{preset:?}");
        let align = match preset {
            Preset::MacosMonterey => Some(DialogTextAlign::Center),
            Preset::MacosTahoe => Some(DialogTextAlign::StartWithBody),
            _ => continue,
        };
        assert_eq!(dialog.text_align, align, "{preset:?}");
    }
}

/// macOS 27's alert leads with a control of the application's, with the check box that keeps it
/// from being shown again and with an informative text of two lines or more, and is centred with
/// one of a line (measured/macos-rows.md MAC-58.8, MAC-65.40).
#[test]
fn golden_gates_alert_leads_with_content() {
    for (_, theme) in every_theme()
        .into_iter()
        .filter(|(preset, _)| *preset == Preset::MacosGoldenGate)
    {
        assert_eq!(
            theme.dialog.text_align,
            Some(DialogTextAlign::StartWithContent { body_lines: 2 })
        );
    }
}

/// A pop-up button's list is a menu (measured/macos-rows.md MENUS-5.1), so
/// its chosen row has the menu's check in the menu's column: unstated, no row
/// would be marked. The mark's ink begins 10 from the panel's edge, 5 from the
/// item's (MENUS-4.2), on macOS 27 13 and 8 (MAC-58.20), so its square begins
/// before it: with the ink's own distance as the square's the mark ran into
/// the label.
#[test]
fn a_pop_up_s_chosen_row_has_the_menu_s_check() {
    for (preset, theme) in every_theme() {
        let none = WidgetState::NONE;
        let (side, first, room, ink_at) = match preset {
            Preset::MacosGoldenGate => (16.0_f32, 0.25, 12.0, 8.0),
            Preset::MacosTahoe => (16.0, 0.25, 6.0, 5.0),
            _ => (14.0, 0.233, 8.0, 5.0_f32),
        };
        let check = theme.menu.check(none);
        assert_eq!((check.size, check.stroke_width), (side, Some(2.0)));
        assert!(check.stated.contains(IconStated::COLOR), "{preset:?}");
        assert_eq!(theme.combo_box.item_check(none), check, "{preset:?}");

        let column = theme.menu.check_column;
        let ink = column.map(|[inset, _]| inset + first * side - 1.0);
        assert!(
            ink.is_some_and(|ink| (ink - ink_at).abs() < 0.05),
            "{preset:?}: {ink:?}"
        );
        assert_eq!(column.map(|[_, room]| room), Some(room), "{preset:?}");
        let place = column.map(|[inset, room]| RowCheckPlacement::Leading { inset, room });
        assert_eq!(theme.combo_box.item_check_placement, place, "{preset:?}");
    }
}

/// An overlay knob comes with a scroll and with the pointer on its bar
/// (measured/macos-rows.md MAC-34.4, MAC-CTL-10.1): with the scroll alone, a
/// bar at the view's edge could not be grabbed but during one.
#[test]
fn the_pointer_on_the_bar_shows_the_overlay_knob() {
    for (preset, theme) in every_theme() {
        assert_eq!(
            theme.scrollbar.reveal,
            Some(ScrollbarReveal::ScrollOrBar),
            "{preset:?}"
        );
    }
}

/// The focus ring comes in 230 ms on easeIn and is gone in one frame, under
/// Reduce Motion too, on a control's part and on a text field alike
/// (MAC-60.41, MAC-16.1, RUNA-3.4). With one transition for both the ring
/// would fade out, which AppKit's never does.
#[test]
fn the_focus_ring_comes_slowly_and_goes_at_once() -> TestResult {
    for preset in PRESETS {
        for (motion, length) in [
            (MotionPreference::Full, 230),
            (MotionPreference::Reduced, 230),
            (MotionPreference::None, 0),
        ] {
            let theme = Theme::preset(preset).resolve(&ThemeContext::light().with_motion(motion));
            let name = format!("{preset:?} {motion:?}");
            let field = theme.input.field(WidgetState::NONE).focus;
            let switch = theme.switch.track(WidgetState::NONE).focus;
            for ring in [
                &theme.focus_ring,
                field.as_deref().ok_or("no field ring")?,
                switch.as_deref().ok_or("no switch ring")?,
            ] {
                let comes = Transition {
                    duration_ms: length,
                    delay_ms: 0,
                    timing: Timing::CubicBezier(0.42, 0.0, 1.0, 1.0),
                };
                assert_eq!(ring.transition, Some(comes), "{name}");
                let goes = ring.exit_transition.map(|goes| goes.duration_ms);
                assert_eq!(goes, Some(0), "{name}");
            }
        }
    }
    Ok(())
}

/// A popover grows out of its arrow's tip and shrinks back into it; under
/// Reduce Motion it keeps its size (RUNA-2.3, RUNA-2.4, MAC-60.34,
/// MAC-60.35). Without the scale it only fades.
#[test]
fn the_popover_grows_from_its_arrow_s_tip() {
    for preset in PRESETS {
        for (motion, scale) in [
            (MotionPreference::Full, 0.0),
            (MotionPreference::Reduced, 1.0),
        ] {
            let theme = Theme::preset(preset).resolve(&ThemeContext::light().with_motion(motion));
            assert_eq!(
                theme.popover.entrance_scale,
                Some(scale),
                "{preset:?} {motion:?}"
            );
        }
    }
}

/// The sheet grows from 0.9 of its size in its own place and shrinks as it
/// fades out, on macOS 15 too; its fade in is over before its growth
/// (MAC-60.36 to MAC-60.38), with one time for both it would lag; under
/// Reduce Motion it comes and goes in one frame (macos.md E49), and
/// `MotionPreference::None` sets `DialogEntranceStyle::None` as well: a
/// transition left at its length there would hold the sheet back. The presets
/// state no motion token.
#[test]
fn the_dialog_enters_as_its_generation_s_and_at_once_under_less_motion() {
    for preset in PRESETS {
        for (motion, entrance, want) in [
            (
                MotionPreference::Full,
                DialogEntranceStyle::ScaleFade,
                [183, 133, 260],
            ),
            (MotionPreference::Reduced, DialogEntranceStyle::None, [0; 3]),
            (MotionPreference::None, DialogEntranceStyle::None, [0; 3]),
        ] {
            let theme = Theme::preset(preset).resolve(&ThemeContext::light().with_motion(motion));
            let dialog = &theme.dialog;
            let name = format!("{preset:?} {motion:?}");
            assert_eq!(dialog.entrance, Some(entrance), "{name}");
            assert_eq!(dialog.entrance_scale, Some(0.9), "{name}");
            assert_eq!(dialog.entrance_distance, Some(0.0), "{name}");
            let lengths = [
                dialog.entrance_transition,
                dialog.entrance_fade_transition,
                dialog.exit_transition,
            ]
            .map(|change| change.map(|change| change.duration_ms));
            assert_eq!(lengths, want.map(Some), "{name}");
            assert_eq!(theme.motion_tokens, MotionTokens::default());
        }
    }
}

/// The menus close and the switch moves as on the full setting under Reduce
/// Motion, where a popover stops zooming: on macOS 15 it fades, from 26 on it
/// is there and gone at once (MAC-60.32, MAC-60.34, MAC-60.35, MAC-60.39,
/// MAC-60.40, MAC-60.55). Unstated, a connector draws its toolkit's own, which
/// shortens them all alike. `MotionPreference::None` collapses every one.
#[test]
fn the_menu_the_popover_and_the_switch_run_as_measured() {
    for preset in PRESETS {
        let (popover_reduced, knob, [to_off, to_on]) = match preset {
            Preset::MacosMonterey => ([250, 250], 311, [296, 296]),
            _ => ([0, 0], 283, [268, 248]),
        };
        for (motion, menu, popover, switch) in [
            (
                MotionPreference::Full,
                236,
                [449, 274],
                [knob, to_off, to_on],
            ),
            (
                MotionPreference::Reduced,
                236,
                popover_reduced,
                [knob, to_off, to_on],
            ),
            (MotionPreference::None, 0, [0, 0], [0, 0, 0]),
        ] {
            let theme = Theme::preset(preset).resolve(&ThemeContext::light().with_motion(motion));
            let name = format!("{preset:?} {motion:?}");
            let ms = |change: Option<Transition>| change.map(|change| change.duration_ms);
            assert_eq!(ms(theme.menu.exit_transition), Some(menu), "{name}");
            assert_eq!(
                theme.combo_box.list_exit_transition, theme.menu.exit_transition,
                "{name}"
            );
            assert_eq!(
                [
                    ms(theme.popover.panel.transition),
                    ms(theme.popover.exit_transition)
                ],
                popover.map(Some),
                "{name}"
            );
            let (off, on) = (WidgetState::NONE, WidgetState::CHECKED);
            assert_eq!(
                [
                    ms(theme.switch.thumb(on).transition),
                    ms(theme.switch.track(off).transition),
                    ms(theme.switch.track(on).transition)
                ],
                switch.map(Some),
                "{name}"
            );
            // a press changes the track's colour and the knob's in one frame, on and off
            for pressed in [WidgetState::PRESSED, on | WidgetState::PRESSED] {
                assert_eq!(
                    [
                        ms(theme.switch.track(pressed).transition),
                        ms(theme.switch.thumb(pressed).transition)
                    ],
                    [Some(0); 2],
                    "{name}"
                );
            }
            // off, the knob goes back as it came
            assert_eq!(
                theme.switch.thumb(off).transition,
                theme.switch.thumb(on).transition,
                "{name}"
            );
        }
    }
}

/// The knobs of the slider and the switch cast the shadows fitted on the
/// screen (MAC-60.42 to MAC-60.44), held too; unstated, a white knob has no
/// edge on a light track. macOS 15's light switch knob's was not settled. A
/// disabled one's is the enabled one's, on macOS 15 at half its strength
/// (MAC-63.9, MAC-65.46).
#[test]
fn the_knobs_cast_their_shadows() {
    let layers = |part: PartStyle| {
        part.shadows.map(|layers| {
            layers
                .iter()
                .map(|layer| [layer.color.a, layer.blur, layer.spread, layer.offset_y])
                .collect::<Vec<_>>()
        })
    };
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let near = [0.1_f32, 4.0, 0.0, 1.0];
        let wide = match (preset, scheme) {
            (Preset::MacosTahoe, Scheme::Dark) => [0.08, 20.0, 0.0, 3.0],
            (_, Scheme::Dark) => [0.12, 24.0, 0.0, 3.0],
            (_, Scheme::Light) => [0.1, 24.0, 0.0, 3.0],
        };
        let (slider, switch) = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Light) => (
                vec![[0.086, 0.48, 0.0, 0.67], [0.228, 1.72, 0.0, 0.27]],
                None,
            ),
            (Preset::MacosMonterey, Scheme::Dark) => (
                vec![[0.12, 0.69, 0.0, 1.05], [0.671, 0.63, 0.0, 0.0]],
                Some(vec![[0.523, 1.27, 0.0, 0.2]]),
            ),
            _ => (vec![near, wide], Some(vec![near, wide])),
        };
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
            let name = format!("{preset:?} {scheme:?} {state:?}");
            let knob = theme.slider.thumb(state);
            assert!(knob.stated.contains(PartStated::SHADOWS), "{name}");
            assert_eq!(layers(knob), Some(slider.clone()), "{name}");
            for state in [state, state | WidgetState::CHECKED] {
                let knob = theme.switch.thumb(state);
                assert_eq!(
                    knob.stated.contains(PartStated::SHADOWS),
                    switch.is_some(),
                    "{name}"
                );
                assert_eq!(layers(knob), switch, "{name}");
            }
        }
        let share = match preset {
            Preset::MacosMonterey => 0.5,
            _ => 1.0,
        };
        let faint = |layers: Vec<[f32; 4]>| {
            let layers = layers.into_iter();
            layers
                .map(|[alpha, blur, spread, down]| [alpha * share, blur, spread, down])
                .collect::<Vec<_>>()
        };
        for (knob, want) in [
            (theme.slider.thumb(WidgetState::DISABLED), Some(slider)),
            (theme.switch.thumb(WidgetState::DISABLED), switch),
        ] {
            let stated = knob.stated.contains(PartStated::SHADOWS);
            assert_eq!(stated, want.is_some(), "{preset:?}");
            assert_eq!(layers(knob), want.map(faint), "{preset:?}");
        }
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

/// The spinner at every control size (macos-rows.md MAC-63.1, MAC-65.37): of 15's extra large one,
/// which no run read, the preset states nothing and the regular one's stands; none is larger than
/// the greatest.
#[test]
fn the_spinner_has_a_diameter_of_its_own_at_each_control_size() {
    for (preset, theme) in every_theme() {
        let spinner = &theme.spinner;
        let drawn = [
            ControlSize::Mini,
            ControlSize::Small,
            ControlSize::Regular,
            ControlSize::Large,
            ControlSize::ExtraLarge,
        ]
        .map(|size| spinner.diameter_at(size));
        assert_eq!(
            drawn,
            [10.0, 16.0, 32.0, 32.0, 32.0].map(Some),
            "{preset:?}"
        );
        assert_eq!(spinner.max_diameter, Some(32.0), "{preset:?}");
        let extra_large = spinner.diameters.and_then(|sizes| sizes.extra_large);
        let read = preset != Preset::MacosMonterey;
        assert_eq!(extra_large, read.then_some(32.0), "{preset:?}");
    }
}

/// The busy bar's fill slides to and fro up to macOS 15 and grows and
/// shrinks on macOS 26 (macos.md E50); unstated, a connector draws its
/// toolkit's own run.
#[test]
fn the_busy_bar_moves_as_its_generation_s() {
    for (preset, theme) in every_theme() {
        let motion = theme.progress_bar.indeterminate_motion;
        if preset != Preset::MacosMonterey {
            assert_eq!(motion, Some(IndeterminateMotion::GrowShrink));
        } else {
            let slides =
                matches!(motion, Some(IndeterminateMotion::Slide { length }) if length < 0.5);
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
        // macOS 26's, which the boxes read on macOS 27 are (macos-rows.md, "What stayed the same
        // (MAC-57)").
        (
            Preset::MacosGoldenGate,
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
            assert_eq!(check.corners.radius, CornerRadius::Uniform(corners[i]));
            assert_eq!(theme.radio.indicator(on).min_size, side);
            let mark = theme.checkbox.checkmark(on);
            assert_eq!(mark.size, widths[i], "{preset:?} {size:?}");
            assert_eq!(mark.stroke_width, Some(strokes[i]));
            let dot = theme.radio.dot(on).min_size;
            assert_eq!(dot, [Some(dots[i]); 2], "{preset:?} {size:?}");
        }
    }
}

/// On macOS 26 and 27 the corners that fit the continuous curve better have it
/// (fits.md C1, C2, C4 to C11, C14, C16, C20 to C22), with the alert's buttons,
/// which are large push buttons, the pop-up button's list, which is a menu
/// (MENUS-5.1), and the text area, which is drawn as a text field; macOS 15's
/// are circles (macos.md 1, 44, 48, MAC-43.2, MAC-60.49, MAC-RDS-2.6). The
/// parts of the last list are circles in all three. The menu item, whose shape
/// the drop-down list's has, macOS 26's side bar item, the tag and the
/// progress bar's fill were fitted as such (C13, C15, C19, C23), and macOS
/// 26's tooltip is square (C17); macOS 27's tab and tooltip, the progress bar's track and the scroll
/// bar's handle do not tell the two apart (C12, C18, C23, MAC-60.46); macOS
/// 27's side bar item has no row, as no capture shows it. Without the curve
/// 26's would be circles of these radii, which lie further from the captures.
#[test]
fn the_corners_fitted_as_continuous_are_so_on_26_and_27_alone() {
    let none = WidgetState::NONE;
    let sizes = [
        ControlSize::Mini,
        ControlSize::Small,
        ControlSize::Regular,
        ControlSize::Large,
    ];
    for (preset, theme) in every_theme() {
        let circles = preset == Preset::MacosMonterey;
        let fitted: fn(f32) -> Corners = if circles {
            Corners::uniform
        } else {
            Corners::continuous
        };
        let (buttons, boxes, segments) = if circles {
            ([5.0; 4], [3.5; 4], [3.5, 4.25, 5.0, 6.0])
        } else {
            (
                [4.0, 5.0, 6.0, 14.0],
                [3.5, 4.5, 5.5, 6.5],
                [4.0, 5.0, 6.0, 14.0],
            )
        };
        // the text field's and the editable combo box's, by size (C8, MAC-RDS-2.6)
        let (inputs, edits) = match preset {
            Preset::MacosMonterey => ([0.0; 4], [3.0, 4.0, 5.0, 5.0]),
            Preset::MacosTahoe => ([4.0, 5.0, 6.0, 6.0], [6.0, 6.0, 6.0, 7.0]),
            _ => ([4.0, 5.0, 6.0, 7.0], [4.0, 5.0, 6.0, 7.0]),
        };
        let segmented = &theme.segmented_control;
        for (i, size) in sizes.into_iter().enumerate() {
            let query: StyleQuery = StyleQuery::new(none).size(size);
            let button = theme.button.body(ButtonQuery::new(none).size(size));
            let field = theme.input.field(InputQuery::new(none).size(size));
            for (part, corners, radius) in [
                ("button.body", button.corners, buttons[i]),
                (
                    "combo_box.field",
                    theme.combo_box.field(query).corners,
                    buttons[i],
                ),
                (
                    "checkbox.indicator",
                    theme.checkbox.indicator(query).corners,
                    boxes[i],
                ),
                ("input.field", field.corners, inputs[i]),
                (
                    "segmented_control.track",
                    segmented.track(query).corners,
                    segments[i],
                ),
                (
                    "segmented_control.segment",
                    segmented.segment(query).corners,
                    segments[i],
                ),
            ] {
                assert_eq!(corners, fitted(radius), "{preset:?} {part} {size:?}");
            }
            let edit = theme.combo_box.edit_field(query);
            assert!(
                edit.stated.contains(PartStated::CORNERS),
                "{preset:?} {size:?}"
            );
            assert_eq!(edit.corners, fitted(edits[i]), "{preset:?} {size:?}");
        }
        let [window, menu, dialog, button, popover] = if circles {
            [10.0, 5.0, 10.0, 5.8, 10.0]
        } else {
            [16.0, 12.0, 26.0, 14.0, 21.0]
        };
        let [highlight, boxed, groove, text_area] = if circles {
            [5.0, 5.0, 2.0, 0.0]
        } else {
            [8.0, 12.0, 3.0, 6.0]
        };
        let frame = theme.window.frame(WindowState::default());
        for (part, corners, radius) in [
            ("window.frame", frame.corners, window),
            ("menu.panel", theme.menu.panel(none).corners, menu),
            ("combo_box.list", theme.combo_box.list(none).corners, menu),
            ("dialog.panel", theme.dialog.panel.corners, dialog),
            ("dialog.button", theme.dialog.button.corners, button),
            ("popover.panel", theme.popover.panel.corners, popover),
            (
                "text_area.field",
                theme.text_area.field(none).corners,
                text_area,
            ),
            (
                "list.highlight",
                theme.list.highlight(none).corners,
                highlight,
            ),
            ("card.container", theme.card.container(none).corners, boxed),
            (
                "group_box.container",
                theme.group_box.container(none).corners,
                boxed,
            ),
            ("slider.track", theme.slider.track(none).corners, groove),
            (
                "slider.active_track",
                theme.slider.active_track(none).corners,
                groove,
            ),
        ] {
            assert_eq!(corners, fitted(radius), "{preset:?} {part}");
        }
        let capsule = if circles {
            Corners::uniform(5.0)
        } else {
            CONTINUOUS_PILL
        };
        let search = InputQuery::new(none).variant(InputVariant::Search);
        let tab = match preset {
            Preset::MacosMonterey => Corners::uniform(5.0),
            Preset::MacosTahoe => Corners::continuous(6.0),
            _ => Corners::uniform(4.0),
        };
        for (part, corners, expected) in [
            (
                "the search field",
                theme.input.field(search).corners,
                capsule,
            ),
            (
                "toolbar.button",
                theme.toolbar.button(none).corners,
                capsule,
            ),
            ("tab.tab", theme.tab.tab(none).corners, tab),
        ] {
            assert_eq!(corners, expected, "{preset:?} {part}");
        }

        for (part, corners) in [
            ("menu.item", theme.menu.item(none).corners),
            ("combo_box.item", theme.combo_box.item(none).corners),
            ("sidebar.item", theme.sidebar.item(none).corners),
            ("tag.container", theme.tag.container(none).corners),
            ("progress_bar.track", theme.progress_bar.track(none).corners),
            ("progress_bar.fill", theme.progress_bar.fill(none).corners),
            ("scrollbar.thumb", theme.scrollbar.thumb(none).corners),
            ("tooltip.panel", theme.tooltip.panel.corners),
        ] {
            assert_eq!(corners.curve, CornerCurve::Circular, "{preset:?} {part}");
        }
    }
}

/// The marks are AppKit's as fitted (fits.md M9 to M14), round at their ends
/// and corners; unstated, a toolkit draws its own.
#[test]
fn the_marks_are_the_fitted_ones() {
    for (preset, theme) in every_theme() {
        let tahoe = preset != Preset::MacosMonterey;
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
        // the arrow of an editable combo box, its points in the square its ink fills (MAC-60.50)
        let (arrow, size, stroke) = if tahoe {
            ([[0.102, 0.298], [0.501, 0.702], [0.898, 0.298]], 7.34, 1.5)
        } else {
            ([[0.108, 0.301], [0.501, 0.699], [0.892, 0.301]], 7.17, 1.55)
        };
        assert_eq!(theme.marks.arrow, Some(line(arrow)), "{preset:?}");
        let edit = theme.combo_box.edit_chevron(WidgetState::NONE);
        assert_eq!((edit.size, edit.stroke_width), (size, Some(stroke)));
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
        let tahoe = preset != Preset::MacosMonterey;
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
        // Each square's side and, as its column is 16 and ends 2 from the edge, its room before it,
        // so that every one ends there.
        for ((size, height), (side, before)) in [
            ControlSize::Mini,
            ControlSize::Small,
            ControlSize::Regular,
            ControlSize::Large,
        ]
        .into_iter()
        .zip(heights)
        .zip([(9.0, 7.0), (12.0, 4.0), (16.0, 0.0), (24.0, -8.0)])
        {
            let field = combo.field(sized(size));
            assert_eq!(field.min_size[1], Some(height), "{preset:?} {size:?}");
            let square = combo.arrow_button(sized(size));
            let side = (!tahoe).then_some(side);
            assert_eq!(square.min_size, [side; 2], "{preset:?} {size:?}");
            if !tahoe {
                let margin = Edges::new(0.0, 0.0, 0.0, before);
                assert_eq!(square.margin, margin, "{preset:?} {size:?}");
            }
        }
        // The room of the title and of the arrow's square (MAC-61.3).
        let (inset, room, beside) = if tahoe {
            (5.0, 36.0, 15.0)
        } else {
            (2.0, 24.0, 1.0)
        };
        assert_eq!(combo.arrow_area_width, Some(16.0), "{preset:?}");
        assert_eq!(combo.arrow_inset, Some(inset), "{preset:?}");
        assert_eq!(combo.text_end_room, Some(room), "{preset:?}");
        assert_eq!(combo.field(WidgetState::NONE).padding.right, beside);
        // The square is the default button's gradient (MAC-50.3).
        let square = |state| combo.arrow_button(state).fill;
        let accent = if tahoe {
            Paint::None
        } else {
            theme.button.body(ButtonQuery::primary()).fill
        };
        assert_eq!(square(WidgetState::NONE), accent, "{preset:?} {scheme:?}");
        assert_eq!(square(WidgetState::DISABLED), Paint::None, "{preset:?}");
        let chevron = |state| combo.chevron(state);
        let (rest, disabled) = (chevron(WidgetState::NONE), chevron(WidgetState::DISABLED));
        assert!(rest.stated.contains(IconStated::COLOR), "{preset:?}");
        assert_eq!(disabled.color, theme.colors.disabled_text, "{preset:?}");
        if tahoe {
            // Without an accent, as read over the button's fill under every accent (MAC-50.3).
            let fill = solid(&combo.field(WidgetState::NONE).fill);
            let drawn = fill.map(|fill| rest.color.composite_over(fill));
            let read = match scheme {
                Scheme::Light => 0x0000_00db,
                Scheme::Dark => 0xffff_ffdb,
            };
            assert!(within(drawn, read, 1), "{scheme:?} {drawn:?}");
        } else {
            assert_eq!(rest.color, white_on_accent(preset, scheme, false));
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
        assert_eq!(theme.toolbar.button_focus, Some(ToolbarButtonFocus::Never));
        let underline = theme.typography.mnemonic_underline;
        assert_eq!(
            underline,
            Some(MnemonicUnderline::NoMnemonics),
            "{preset:?}"
        );
        let align = if preset == Preset::MacosMonterey {
            TitleAlign::Center
        } else {
            TitleAlign::Start
        };
        assert_eq!(theme.window.title_align, Some(align), "{preset:?}");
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
fn every_scheme() -> [(Preset, Scheme); 6] {
    [
        (Preset::MacosMonterey, Scheme::Light),
        (Preset::MacosMonterey, Scheme::Dark),
        (Preset::MacosTahoe, Scheme::Light),
        (Preset::MacosTahoe, Scheme::Dark),
        (Preset::MacosGoldenGate, Scheme::Light),
        (Preset::MacosGoldenGate, Scheme::Dark),
    ]
}

/// The constants of `preset`'s generation.
fn generation(preset: Preset) -> Generation {
    match preset {
        Preset::MacosGoldenGate => GOLDEN_GATE,
        Preset::MacosTahoe => TAHOE,
        _ => MONTEREY,
    }
}

/// The constants of `preset` for `scheme` at the normal contrast level.
fn constants(preset: Preset, scheme: Scheme) -> SchemeColors {
    constants_at(preset, scheme, Contrast::Normal)
}

/// The constants of `preset` for `scheme` at `contrast`.
fn constants_at(preset: Preset, scheme: Scheme, contrast: Contrast) -> SchemeColors {
    let g = generation(preset);
    match (contrast, scheme) {
        (Contrast::Normal, Scheme::Light) => g.light,
        (Contrast::Normal, Scheme::Dark) => g.dark,
        (_, Scheme::Light) => g.light_increased,
        (_, Scheme::Dark) => g.dark_increased,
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

/// Every part `theme` paints from the accent, each by its name, with what it
/// draws and what `preset` paints there under `accent` in `scheme`
/// ([`AccentPaints`], whose own values
/// [`the_eight_accents_paint_what_app_kit_does`] and
/// [`monterey_s_accents_are_gradients`] check).
fn accent_fills(
    preset: Preset,
    scheme: Scheme,
    theme: &ResolvedTheme,
    accent: Color,
) -> Vec<(&'static str, Paint, Paint)> {
    let contrast = theme.context.contrast;
    let paints = (generation(preset).accents)(accent, scheme, contrast);
    let c = constants_at(preset, scheme, contrast);
    let (rest, pressed) = (WidgetState::NONE, WidgetState::PRESSED);
    let (checked, disabled) = (WidgetState::CHECKED, WidgetState::DISABLED);
    let button = |query| theme.button.body(query).fill;
    let track = |state| theme.switch.track(state).fill;
    let filled = |state| theme.slider.active_track(state).fill;
    let mut fills = vec![
        (
            "default button",
            button(ButtonQuery::primary()),
            paints.button,
        ),
        (
            "default button, pressed",
            button(ButtonQuery::primary().state(pressed)),
            paints.button_pressed,
        ),
        ("toggle", button(ButtonQuery::new(checked)), paints.toggle),
        (
            "toggle, pressed",
            button(ButtonQuery::new(checked | pressed)),
            paints.toggle_pressed,
        ),
        (
            "toggle, disabled",
            button(ButtonQuery::new(checked | disabled)),
            paints.toggle_disabled,
        ),
        ("switch", track(checked), paints.switch),
        (
            "switch, pressed",
            track(checked | pressed),
            paints.switch_pressed,
        ),
        (
            "switch, disabled",
            track(checked | disabled),
            paints.switch_disabled,
        ),
        (
            "slider, pressed",
            filled(pressed),
            paints
                .slider_pressed
                .unwrap_or_else(|| paints.slider.clone()),
        ),
        ("slider", filled(rest), paints.slider),
        (
            "progress",
            theme.progress_bar.fill(rest).fill,
            paints.progress,
        ),
    ];
    let disabled_check = c.checkbox_checked_disabled.map(Paint::Solid);
    let disabled_check = disabled_check.or(paints.check_disabled);
    for on in [checked, WidgetState::INDETERMINATE] {
        let box_of = |state| theme.checkbox.indicator(state).fill;
        fills.extend([
            ("check box", box_of(on), paints.check.clone()),
            (
                "check box, pressed",
                box_of(on | pressed),
                paints.check_pressed.clone(),
            ),
        ]);
        if let Some(want) = &disabled_check {
            fills.push(("check box, disabled", box_of(on | disabled), want.clone()));
        }
    }
    fills.push((
        "radio button",
        theme.radio.indicator(checked).fill,
        paints.check,
    ));
    if let Some(want) = paints.segment {
        let segment = theme.segmented_control.segment(WidgetState::SELECTED);
        fills.push(("selected segment", segment.fill, want));
    }
    if let Some([want, want_pressed]) = paints.toolbar {
        let fill = |state| theme.toolbar.button(state).fill;
        fills.push(("toolbar button", fill(checked), want));
        fills.push((
            "toolbar button, pressed",
            fill(checked | pressed),
            want_pressed,
        ));
    }
    if let Some(want) = paints.arrow_square {
        let square = theme.combo_box.arrow_button(rest).fill;
        fills.push(("pop-up button's square", square, want));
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

/// The selection's fill, the selected text's ground and the focus ring of
/// [`RED`] in `scheme`: in light it is an accent of System Settings, whose
/// three AppKit reports (macos-run-e-nscolors.toml, `macos-15.red.aqua`); in
/// dark it is not (there the red is #ff5257), and the three are the lines of
/// fits-accents.md, 2.1, worked out by hand.
fn red_reads(scheme: Scheme) -> [u32; 3] {
    match scheme {
        Scheme::Light => [0xc426_2bff, 0xf6c4_c5ff, 0xd321_277f],
        Scheme::Dark => [0xb51e_23ff, 0x8250_51ff, 0xff5e_657f],
    }
}

/// An explicit accent is the accent's role as given, and what AppKit makes
/// of one everywhere else: every part painted from it, the selection, the
/// selected text's ground, the focus ring and the caret; the link, the status
/// colours, the unfocused selection and the text in the text selection keep
/// the preset's, and the text on the red is white (contrast 4.4).
#[test]
fn an_explicit_accent_is_worked_out_as_app_kit_s() {
    let accent = hex(RED);
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let plain = Theme::preset(preset).resolve(&ctx);
        let theme = Theme::preset(preset).with_accent(accent).resolve(&ctx);
        for (name, got, want) in accent_fills(preset, scheme, &theme, accent) {
            assert_eq!(got, want, "{preset:?} {scheme:?} {name}");
        }
        let colors = &theme.colors;
        assert_eq!(
            [
                colors.selection.background,
                colors.text_selection.background,
                colors.focus_ring,
            ]
            .map(Color::to_srgb8),
            red_reads(scheme).map(u32::to_be_bytes),
            "{preset:?} {scheme:?}"
        );
        assert_eq!(
            stroke_color(&theme.focus_ring.stroke),
            Some(theme.colors.focus_ring),
            "{preset:?} {scheme:?}"
        );
        let mut want = plain.colors.clone();
        want.accent.fill = accent;
        want.selection.background = colors.selection.background;
        want.text_selection.background = colors.text_selection.background;
        want.focus_ring = colors.focus_ring;
        want.caret = accent;
        assert_eq!(theme.colors, want, "{preset:?} {scheme:?}");
        assert_eq!(colors.accent.foreground, hex(0xffffff));
        assert_eq!(
            solid(
                &theme
                    .list
                    .highlight(ListQuery::new(WidgetState::SELECTED))
                    .fill
            ),
            Some(colors.selection.background),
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
        for (name, got, want) in accent_fills(preset, scheme, &theme, accent) {
            assert_eq!(got, want, "{preset:?} {scheme:?} {name}");
        }
    }
}

/// A palette states the roles its slots name (spec §7), its accent's role
/// as given: the parts painted from it and the focus ring are AppKit's of
/// that accent (fits-accents.md, 2.1), the text selection its selection, the
/// caret its caret.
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
        // Without the focus a selection is the view's background as far towards the text as AppKit's
        // ([`a_palette_s_grooves_knobs_and_boxes_are_its_own`]), under the text.
        let unfocused: u32 = match scheme {
            Scheme::Light => 0xd7d1_ccff,
            Scheme::Dark => 0xccc7_c1ff,
        };
        for selection in [colors.selection, colors.text_selection] {
            let background = selection.unfocused_background;
            assert!(
                within(background, unfocused, 1),
                "{preset:?} {scheme:?} {background:?}"
            );
            assert_eq!(
                selection,
                SelectionColors::new(
                    p.selection_bg,
                    p.selection_fg,
                    background,
                    Some(p.foreground)
                )
            );
        }
        let ring: u32 = match scheme {
            Scheme::Light => 0x6d07_b17f,
            Scheme::Dark => 0xb241_fe7f,
        };
        assert_eq!(
            colors.focus_ring.to_srgb8(),
            ring.to_be_bytes(),
            "{preset:?} {scheme:?}"
        );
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
            assert_eq!(status.foreground, p.text_on(fill, foreground));
            assert!(theme.states(RequiredValue::StatusForeground(kind)));
            assert_eq!(status.origin, RoleOrigin::Custom);
        }
        assert_eq!(colors.disabled_text, c.disabled_text);
        assert_eq!(colors.shadow, c.shadow);
        assert_eq!(colors.link_visited, None);
        assert_eq!(colors.osd, SurfaceColors::default());
        for (name, got, want) in accent_fills(preset, scheme, &theme, p.accent) {
            // A fill without the accent is the palette's view's
            // ([`a_palette_s_grooves_knobs_and_boxes_are_its_own`]).
            if name == "check box, disabled" && c.checkbox_checked_disabled.is_some() {
                continue;
            }
            assert_eq!(got, want, "{preset:?} {scheme:?} {name}");
        }
        for (name, got) in on_accent(preset, scheme, &theme) {
            assert_eq!(got, Some(p.accent_fg), "{preset:?} {scheme:?} {name}");
        }
    }
}

/// Under a palette the controls take its surfaces and its text, in looks the
/// preset's own give: pressed and alternate fills as far towards the text as
/// the preset's from its fill, disabled ones at the preset's part of the
/// alpha, the placeholder and the borderless button's label at the preset's
/// alphas. They kept the preset's colours, light controls on any palette.
#[test]
fn a_palette_s_surfaces_are_the_controls() {
    let none = WidgetState::NONE;
    let (pressed, disabled) = (WidgetState::PRESSED, WidgetState::DISABLED);
    for (preset, scheme) in every_scheme() {
        let p = distinct_palette(scheme);
        let theme = Theme::preset(preset)
            .with_palette(p.clone())
            .resolve(&ThemeContext::default().with_scheme(scheme));
        let at = format!("{preset:?} {scheme:?}");
        let button = |state| theme.button.body(ButtonQuery::new(state)).fill;
        let combo = |state| theme.combo_box.field(state).fill;
        let input = |state| theme.input.field(state).fill;
        // The preset's shares from the fill to the text over its window: 15 of 216 levels and
        // 0.1783 on macOS 15, 0.1105 from macOS 26 on; the rows' 0.0478 in light, 0.0556 in dark.
        let pressed_fill = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Light) => 0xdae1_d9ff,
            (Preset::MacosMonterey, Scheme::Dark) => 0xc4c9_c1ff,
            _ => 0xd2d8_d0ff,
        };
        let row = match scheme {
            Scheme::Light => 0xf0ea_e5ff,
            Scheme::Dark => 0xeee9_e4ff,
        };
        let alternate = ListQuery::new(none).alternate(true);
        let window = WindowState::default();
        let inactive = Theme::preset(preset).with_palette(p.clone()).resolve(
            &ThemeContext::default()
                .with_scheme(scheme)
                .with_window_active(false),
        );
        for (name, got, want) in [
            ("button", button(none), 0xe8f0_e8ff),
            ("hovered button", button(WidgetState::HOVER), 0xe8f0_e8ff),
            ("pressed button", button(pressed), pressed_fill),
            ("pop-up button", combo(none), 0xe8f0_e8ff),
            ("pressed pop-up button", combo(pressed), pressed_fill),
            ("text field", input(none), 0xfaf5_f0ff),
            ("text area", theme.text_area.field(none).fill, 0xfaf5_f0ff),
            (
                "title bar",
                theme.window.title_bar(window).fill,
                0xd8d0_f0ff,
            ),
            (
                "inactive title bar",
                inactive.window.title_bar(window).fill,
                0xd8d0_f0ff,
            ),
            (
                "list's header",
                theme.list.header(ListQuery::new(none)).fill,
                0xfaf5_f0ff,
            ),
            ("alternate row", theme.list.row(alternate).fill, row),
        ] {
            assert!(
                within(solid(&got), want, 1),
                "{at} {name}: {got:?} against {want:08x}"
            );
        }
        let button_alpha = if (preset, scheme) == (Preset::MacosMonterey, Scheme::Dark) {
            32.0 / 63.0
        } else if preset == Preset::MacosMonterey {
            128.0 / 255.0
        } else {
            0.5
        };
        let input_alpha = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Dark) => 6.0 / 13.0,
            (Preset::MacosTahoe, Scheme::Dark) | (Preset::MacosGoldenGate, _) => 1.0,
            _ => 128.0 / 255.0,
        };
        for (name, got, surface, alpha) in [
            ("button", button(disabled), p.surface_bg, button_alpha),
            ("pop-up button", combo(disabled), p.surface_bg, button_alpha),
            ("text field", input(disabled), p.view_bg, input_alpha),
        ] {
            let got = solid(&got);
            assert!(
                got.is_some_and(
                    |got| got.with_alpha(1.0) == surface && (got.a - alpha).abs() < 0.001
                ),
                "{at} disabled {name}: {got:?}"
            );
        }
        let flat = |state| {
            let query = ButtonQuery::flat().state(state);
            theme.button.label(query).color
        };
        let (placeholder, flat_alpha) = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Light) => (0x3f, 0x80),
            (_, Scheme::Light) => (0x7f, 0x80),
            (Preset::MacosMonterey, Scheme::Dark) => (0x3f, 0x8c),
            (_, Scheme::Dark) => (0x8c, 0x8c),
        };
        for (name, got, alpha) in [
            (
                "button",
                theme.button.label(ButtonQuery::new(none)).color,
                0xff,
            ),
            (
                "pressed button",
                theme.button.label(ButtonQuery::new(pressed)).color,
                0xff,
            ),
            ("pop-up button", theme.combo_box.label(none).color, 0xff),
            ("text field", theme.input.text(none).color, 0xff),
            (
                "list's header",
                theme.list.header_label(ListQuery::new(none)).color,
                0xff,
            ),
            (
                "placeholder",
                theme.input.placeholder(none).color,
                placeholder,
            ),
            ("borderless button", flat(none), flat_alpha),
            ("pressed borderless button", flat(pressed), 0xd8),
        ] {
            assert_eq!(got.to_srgb8(), [0x20, 0x18, 0x10, alpha], "{at} {name}");
        }
    }
}

/// Under a palette a menu's shortcut and heading take its muted text, the
/// destructive button its red, at a quarter as the tint from macOS 26 on, and a
/// tab's and a segment's pressed or selected fill lies as far from the surface
/// towards the text as the preset's from its button's fill; a tab at rest and
/// the segmented control's track are the text at the preset's alpha. Kept, AppKit's
/// quarter-strength white and its greys would letter and fill another theme's
/// grounds. `macos-golden-gate` takes the palette as the other two do. Under
/// Increase Contrast all of these keep the looks measured there, whose texts a
/// palette's muted one would make fainter.
#[test]
fn a_palette_letters_the_menu_the_tabs_and_the_destructive_button() {
    let none = WidgetState::NONE;
    let (pressed, selected) = (WidgetState::PRESSED, WidgetState::SELECTED);
    for (preset, scheme) in every_scheme() {
        let p = distinct_palette(scheme);
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(preset).with_palette(p.clone()).resolve(&ctx);
        let at = format!("{preset:?} {scheme:?}");
        assert_eq!(theme.menu.shortcut(none).color, p.foreground_muted, "{at}");
        assert_eq!(
            theme.menu.shortcut(WidgetState::DISABLED).color,
            theme.colors.disabled_text,
            "{at}"
        );
        assert_eq!(theme.menu.section_label.color, p.foreground_muted, "{at}");
        let hover = WidgetState::HOVER;
        for (name, got) in [
            ("shortcut", theme.menu.shortcut(hover).color),
            ("label", theme.menu.item_label(hover).color),
            ("icon", theme.menu.icon(hover).color),
            ("check", theme.menu.check(hover).color),
        ] {
            assert_eq!(got, p.selection_fg, "{at} highlighted {name}");
        }
        assert_eq!(theme.menu.icon(none).color, p.foreground, "{at}");
        assert_eq!(theme.group_box.title(none).color, p.foreground, "{at}");
        assert_eq!(solid(&theme.popover.arrow.fill), Some(p.surface_bg), "{at}");
        let destructive = theme.button.parts(ButtonQuery::destructive());
        assert_eq!(destructive.label.color, p.error, "{at}");
        let tint = match preset {
            Preset::MacosMonterey => p.surface_bg.to_srgb8(),
            _ => [0xc0, 0x00, 0x20, 0x40],
        };
        assert_eq!(
            solid(&destructive.body.fill).map(Color::to_srgb8),
            Some(tint),
            "{at}"
        );
        let tab = |state| solid(&theme.tab.tab(state).fill);
        let segment = |state| solid(&theme.segmented_control.segment(state).fill);
        // The pressed tab and segment, the selected tab, the selected segment at rest and pressed;
        // `None` where the selected one is in the accent.
        let (pressed_tab, pressed_segment, tab_on, segment_on) = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Light) => (
                0xdae1_d9ff,
                0xdae1_d9ff,
                Some(0xe8f0_e8ff),
                Some((0xe8f0_e8ff, 0xdae1_d9ff)),
            ),
            (Preset::MacosMonterey, Scheme::Dark) => (
                0xbabf_b7ff,
                0xbabf_b7ff,
                Some(0xdce3_dbff),
                Some((0xd6dc_d4ff, 0xbabf_b7ff)),
            ),
            (Preset::MacosGoldenGate, Scheme::Light) => {
                (0xdfe6_deff, 0xc2c7_bfff, Some(0xe8f0_e8ff), None)
            }
            (Preset::MacosGoldenGate, Scheme::Dark) => {
                (0xe8f0_e8ff, 0xc2c7_bfff, Some(0xd2d9_d1ff), None)
            }
            _ => (0xbdc1_b9ff, 0xbdc1_b9ff, None, None),
        };
        for (name, got, want) in [
            ("pressed tab", tab(pressed), Some(pressed_tab)),
            ("pressed segment", segment(pressed), Some(pressed_segment)),
            ("selected tab", tab(selected), tab_on),
            (
                "selected segment",
                segment(selected),
                segment_on.map(|(rest, _)| rest),
            ),
            (
                "pressed selected segment",
                segment(pressed | selected),
                segment_on.map(|(_, pressed)| pressed),
            ),
        ] {
            if let Some(want) = want {
                assert!(within(got, want, 1), "{at} {name}: {got:?}");
            }
        }
        let layer = match preset {
            Preset::MacosMonterey => 0x0d,
            _ => 0x13,
        };
        for (name, got) in [
            ("tab", tab(none)),
            (
                "segmented track",
                solid(&theme.segmented_control.track(none).fill),
            ),
        ] {
            assert_eq!(
                got.map(Color::to_srgb8),
                Some([0x20, 0x18, 0x10, layer]),
                "{at} {name}"
            );
        }
        for (name, label, own) in [
            ("tab", theme.tab.label(selected).color, tab_on.is_some()),
            (
                "segment",
                theme.segmented_control.label(selected).color,
                segment_on.is_some(),
            ),
        ] {
            let want = if own { p.foreground } else { p.accent_fg };
            assert_eq!(label, want, "{at} selected {name}");
        }

        let ctx = ctx.with_contrast(Contrast::Increased);
        let measured = |theme: &ResolvedTheme| {
            let destructive = theme.button.parts(ButtonQuery::destructive());
            [
                solid(&theme.tab.tab(pressed).fill),
                solid(&theme.segmented_control.segment(pressed).fill),
                solid(&theme.toolbar.button(pressed).fill),
                Some(theme.toolbar.button_label(none).color),
                Some(theme.menu.shortcut(none).color),
                Some(theme.menu.section_label.color),
                Some(destructive.label.color),
            ]
        };
        let plain = Theme::preset(preset).resolve(&ctx);
        let theme = Theme::preset(preset).with_palette(p.clone()).resolve(&ctx);
        assert_eq!(measured(&theme), measured(&plain), "{at}");
        // The destructive button's own tint stays; without one it lies on the surface.
        let body = |theme: &ResolvedTheme| {
            solid(&theme.button.parts(ButtonQuery::destructive()).body.fill)
        };
        let want = match preset {
            Preset::MacosMonterey => Some(p.surface_bg),
            _ => body(&plain),
        };
        assert_eq!(body(&theme), want, "{at}");
    }
}

/// Under a palette a tool bar's first tile is the surface, the others lie as
/// far from it towards the text as the preset's do, and their labels and icons
/// are the text, but for a button on the accent. Kept, Tahoe's `#252525` tiles
/// and Monterey's `#606060` labels stood on another theme's window.
#[test]
fn a_palette_s_tool_bar_is_of_its_surface_and_its_text() {
    let (none, hover) = (WidgetState::NONE, WidgetState::HOVER);
    let (pressed, checked) = (WidgetState::PRESSED, WidgetState::CHECKED);
    for (preset, scheme) in every_scheme() {
        let p = distinct_palette(scheme);
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(preset).with_palette(p.clone()).resolve(&ctx);
        let at = format!("{preset:?} {scheme:?}");
        let bar = &theme.toolbar;
        let surface = 0xe8f0_e8ff;
        // Hovered and pressed, and checked at rest, hovered and pressed where that is not in the
        // accent.
        let (moved, on) = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Light) => (
                [surface, 0xdae1_d9ff],
                Some([surface, 0xced3_cbff, 0xc0c5_bdff]),
            ),
            (Preset::MacosMonterey, Scheme::Dark) => (
                [surface, 0xd8df_d7ff],
                Some([surface, 0xc9ce_c6ff, 0xb9bd_b5ff]),
            ),
            (Preset::MacosGoldenGate, Scheme::Light) => ([0xdfe6_deff, 0xd5dc_d4ff], None),
            (Preset::MacosGoldenGate, Scheme::Dark) => ([0xcfd5_cdff, 0xbabf_b7ff], None),
            (_, Scheme::Light) => ([0xdce3_dbff, 0xd1d7_cfff], None),
            (_, Scheme::Dark) => ([0xd2d9_d1ff, 0xc2c7_bfff], None),
        };
        let rest = solid(&bar.button(none).fill);
        let want = (preset != Preset::MacosMonterey).then_some(p.surface_bg);
        assert_eq!(rest, want, "{at}");
        for (state, want) in [hover, pressed].into_iter().zip(moved) {
            let got = solid(&bar.button(state).fill);
            assert!(within(got, want, 1), "{at} {state:?}: {got:?}");
        }
        let states = [checked, checked | hover, checked | pressed];
        for (state, want) in states.into_iter().zip(on.into_iter().flatten()) {
            let got = solid(&bar.button(state).fill);
            assert!(within(got, want, 1), "{at} {state:?}: {got:?}");
        }
        let text = |state| (bar.button_label(state).color, bar.button_icon(state).color);
        for state in [none, hover, pressed] {
            assert_eq!(text(state), (p.foreground, p.foreground), "{at}");
        }
        let lettered = if on.is_some() {
            p.foreground
        } else {
            p.accent_fg
        };
        for state in states {
            assert_eq!(text(state), (lettered, lettered), "{at} {state:?}");
        }
        let faint = theme.colors.disabled_text;
        assert_eq!(text(WidgetState::DISABLED), (faint, faint), "{at}");
    }
}

/// Under a palette the scroll bar's groove, its lines, the knob and the line
/// round it are the view's background as far towards the text as AppKit's, at
/// AppKit's alphas. Kept, macOS 15's grey groove and knob stood on a view of
/// another colour. Under Increase Contrast the bar stays as measured.
#[test]
fn a_palette_s_scroll_bar_lies_on_its_view_towards_its_text() {
    let upright = |state: WidgetState| -> StyleQuery {
        StyleQuery::new(state).orientation(Orientation::Vertical)
    };
    let looks = |theme: &ResolvedTheme| {
        let bar = &theme.scrollbar;
        let hovered = WidgetState::HOVER | WidgetState::HOVER_WITHIN;
        let (thumb, track) = (bar.thumb(upright(hovered)), bar.track(upright(hovered)));
        let lines = match &track.stroke {
            Stroke::Complex(sides) => [solid(&sides.left.paint), solid(&sides.right.paint)],
            _ => [None, None],
        };
        let round = thumb
            .shadows
            .as_deref()
            .and_then(|layers| layers.first().map(|layer| layer.color));
        [
            solid(&bar.thumb(upright(WidgetState::NONE)).fill),
            solid(&thumb.fill),
            solid(&track.fill),
            lines[0],
            lines[1],
            round,
        ]
    };
    for (preset, scheme) in every_scheme() {
        let p = distinct_palette(scheme);
        // The knob at rest and hovered, the hovered groove, its line towards the content and the one
        // at the view's edge, and the line round the knob; of the legacy and of the overlay bar.
        let wants: [[Option<u32>; 6]; 2] = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Light) => [
                [
                    Some(0xbcb7_b1ff),
                    Some(0x7770_69ff),
                    Some(0xf5f0_ebff),
                    Some(0xe3dd_d8ff),
                    Some(0xe8e3_ddff),
                    None,
                ],
                [
                    Some(0x2018_1080),
                    Some(0x2018_1080),
                    Some(0xf5f0_ebbf),
                    Some(0xd4ce_c9c7),
                    Some(0xeee9_e4c0),
                    Some(0xfaf5_f025),
                ],
            ],
            (Preset::MacosMonterey, Scheme::Dark) => [
                [
                    Some(0x2018_104d),
                    Some(0x2018_1080),
                    Some(0x362f_2713),
                    Some(0x221a_122b),
                    Some(0x3b33_2c16),
                    Some(0xfaf5_f02e),
                ],
                [
                    Some(0x2018_1080),
                    Some(0x2018_1080),
                    Some(0x362f_2726),
                    Some(0x2018_1033),
                    Some(0x362f_2726),
                    Some(0xfaf5_f02e),
                ],
            ],
            (_, Scheme::Light) => {
                [[
                    Some(0x2018_107f),
                    Some(0x2018_107f),
                    Some(0x2018_100c),
                    None,
                    None,
                    None,
                ]; 2]
            }
            (_, Scheme::Dark) => {
                [[
                    Some(0x2018_108c),
                    Some(0x2018_108c),
                    Some(0x2018_100c),
                    None,
                    None,
                    None,
                ]; 2]
            }
        };
        for (overlay, want) in [false, true].into_iter().zip(wants) {
            let at = format!("{preset:?} {scheme:?} overlay {overlay}");
            let system = SystemOverrides {
                overlay_scrollbars: Some(overlay),
                ..SystemOverrides::default()
            };
            let ctx = ThemeContext::default().with_scheme(scheme);
            let recoloured = Theme::preset(preset)
                .with_palette(p.clone())
                .with_system_overrides(system);
            for (part, (got, want)) in looks(&recoloured.resolve(&ctx))
                .into_iter()
                .zip(want)
                .enumerate()
            {
                match want {
                    Some(want) => assert!(within(got, want, 1), "{at} {part}: {got:?}"),
                    None => assert_eq!(got, None, "{at} {part}"),
                }
            }
            let ctx = ctx.with_contrast(Contrast::Increased);
            assert_eq!(
                looks(&recoloured.resolve(&ctx)),
                looks(&with_scrollers(preset, &ctx, overlay)),
                "{at}"
            );
        }
    }
}

/// Under a palette the grooves, the knobs, the slider's ticks, the fills of a
/// box that are not in the accent and the selections without the focus are the
/// view's background as far towards the text as AppKit's, at AppKit's alphas,
/// such a selection under the palette's text. Kept, AppKit's black and white
/// layers and greys lay on a ground of another colour. Under Increase Contrast
/// they stay as measured.
#[test]
fn a_palette_s_grooves_knobs_and_boxes_are_its_own() {
    use WidgetState as S;
    type Looks = Vec<(&'static str, Option<Color>)>;
    let looks = |theme: &ResolvedTheme| -> Looks {
        let (slider, switch, check) = (&theme.slider, &theme.switch, &theme.checkbox);
        let colors = &theme.colors;
        let off = |state| color_at(&check.indicator(state).fill, 1.0);
        vec![
            ("slider's groove", solid(&slider.track(S::NONE).fill)),
            ("tick", solid(&slider.tick(S::NONE).fill)),
            ("slider's knob", solid(&slider.thumb(S::NONE).fill)),
            ("slider's knob held", solid(&slider.thumb(S::PRESSED).fill)),
            (
                "slider's filled part disabled",
                solid(&slider.active_track(S::DISABLED).fill),
            ),
            (
                "progress bar's groove",
                solid(&theme.progress_bar.track(S::NONE).fill),
            ),
            ("switch off", solid(&switch.track(S::NONE).fill)),
            ("switch off held", solid(&switch.track(S::PRESSED).fill)),
            (
                "switch off disabled",
                solid(&switch.track(S::DISABLED).fill),
            ),
            ("switch's knob", solid(&switch.thumb(S::NONE).fill)),
            ("switch's knob held", solid(&switch.thumb(S::PRESSED).fill)),
            (
                "switch's knob disabled",
                solid(&switch.thumb(S::DISABLED).fill),
            ),
            ("box's top", color_at(&check.indicator(S::NONE).fill, 0.0)),
            ("box's foot", off(S::NONE)),
            ("box held", off(S::PRESSED)),
            ("box disabled", off(S::DISABLED)),
            ("selection", colors.selection.unfocused_background),
            ("text selection", colors.text_selection.unfocused_background),
        ]
    };
    // Where the generation draws a disabled control's parts in layers of their own.
    let disabled = |theme: &ResolvedTheme| {
        let on = S::DISABLED | S::CHECKED;
        [
            solid(&theme.slider.track(S::DISABLED).fill),
            solid(&theme.slider.thumb(S::DISABLED).fill),
            solid(&theme.checkbox.indicator(on).fill),
            solid(&theme.radio.indicator(on).fill),
            Some(theme.checkbox.checkmark(on).color),
            solid(&theme.radio.dot(on).fill),
        ]
    };
    for (preset, scheme) in every_scheme() {
        let at = format!("{preset:?} {scheme:?}");
        let p = distinct_palette(scheme);
        // In the order of `looks`, each from AppKit's own colour, the view's #ffffff or #1e1e1e and
        // the text's #000000d8 or #ffffffd8 to the palette's #faf5f0 and #201810.
        let filled = match (preset, scheme) {
            (Preset::MacosMonterey, _) => 0x0000_0000,
            (Preset::MacosGoldenGate, Scheme::Light) => 0x2018_100f,
            (Preset::MacosGoldenGate, Scheme::Dark) => 0x2018_100a,
            (_, Scheme::Light) => 0x2018_1008,
            (_, Scheme::Dark) => 0x2018_1007,
        };
        let want: [u32; 18] = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Light) => [
                0x2018_100d,
                0x2018_1026,
                0xfaf5_f0ff,
                0xebe6_e0ff,
                filled,
                0x2018_100d,
                0x2018_101a,
                0x2018_1029,
                0x2018_1007,
                0xfaf5_f0ff,
                0xebe6_e0ff,
                0xf1ec_e7ff,
                0xfaf5_f0ff,
                0xfaf5_f0ff,
                0xede8_e3ff,
                0xfaf5_f080,
                0xd7d1_ccff,
                0xd7d1_ccff,
            ],
            (Preset::MacosMonterey, Scheme::Dark) => [
                0x2018_101a,
                0x2018_1033,
                0x2018_1080,
                0x2018_109e,
                filled,
                0x2018_101a,
                0x2018_101a,
                0x2018_1029,
                0x2018_1007,
                0x332b_23ff,
                0x2018_10ff,
                0xa9a3_9dff,
                0x2018_1021,
                0x2018_1049,
                0x2018_105c,
                0x2018_1015,
                0xccc7_c1ff,
                0xccc7_c1ff,
            ],
            (_, Scheme::Light) => [
                0x2018_1019,
                0x2018_1042,
                0xfaf5_f0ff,
                0xfaf5_f0ff,
                filled,
                0x2018_100f,
                0x2018_1019,
                0x2018_1032,
                0x2018_100d,
                0xfaf5_f0ff,
                0xfaf5_f0ff,
                0xfaf5_f0ff,
                0x2018_1019,
                0x2018_1019,
                0x2018_1030,
                0x2018_100d,
                0xd7d1_ccff,
                0xd7d1_ccff,
            ],
            (_, Scheme::Dark) => [
                0x2018_1019,
                0x2018_103f,
                0x2018_10d9,
                0x2018_10d9,
                filled,
                0x2018_1014,
                0x2018_1019,
                0x2018_1031,
                0x2018_100d,
                0x2018_10d9,
                0x2018_10d9,
                0x2018_10d9,
                0x2018_1019,
                0x2018_1019,
                0x2018_1030,
                0x2018_100d,
                0xccc7_c1ff,
                0xccc7_c1ff,
            ],
        };
        let recoloured = Theme::preset(preset).with_palette(p.clone());
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = recoloured.resolve(&ctx);
        for ((name, got), want) in looks(&theme).into_iter().zip(want) {
            // Nothing is laid over the groove where the two were read as one: no colour shows.
            let clear = want == 0 && got.is_some_and(|got| got.a == 0.0);
            assert!(clear || within(got, want, 1), "{at} {name}: {got:?}");
        }
        let [groove, knob, boxed, circle, mark, dot] = disabled(&theme);
        if preset == Preset::MacosMonterey {
            let want = match scheme {
                Scheme::Light => [0x2018_1007, 0xfaf5_f080, 0xfaf5_f080],
                Scheme::Dark => [0x2018_100d, 0x2018_1020, 0x2018_1021],
            };
            for (got, want) in [groove, knob, boxed].into_iter().zip(want) {
                assert!(within(got, want, 1), "{at} disabled: {got:?}");
            }
        }
        if preset == Preset::MacosTahoe {
            // The box is on the accent, its mark AppKit's.
            let plain = disabled(&Theme::preset(preset).resolve(&ctx));
            assert_eq!([mark, dot], [plain[4], plain[5]], "{at}");
        } else {
            let (fill, ink) = match (preset, scheme) {
                (Preset::MacosMonterey, Scheme::Light) => (0xfaf5_f080, 0x2018_1040),
                (Preset::MacosMonterey, Scheme::Dark) => (0x2018_1021, 0x2018_1040),
                (_, Scheme::Light) => (0x2018_1013, 0x2018_1042),
                (_, Scheme::Dark) => (0x2018_1013, 0x2018_103f),
            };
            for (got, want) in [(boxed, fill), (circle, fill), (mark, ink), (dot, ink)] {
                assert!(within(got, want, 1), "{at} on and disabled: {got:?}");
            }
        }
        let colors = &theme.colors;
        for got in [
            colors.selection.unfocused_foreground,
            colors.text_selection.unfocused_foreground,
        ] {
            assert_eq!(got, Some(p.foreground), "{at}");
        }

        // Under Increase Contrast a knob without a colour of its own is the view's, as before.
        let ctx = ctx.with_contrast(Contrast::Increased);
        let kept = |theme: &ResolvedTheme| -> Looks {
            let mut kept = looks(theme);
            kept.retain(|(name, _)| !name.starts_with("slider's knob"));
            kept
        };
        let plain = Theme::preset(preset).resolve(&ctx);
        assert_eq!(kept(&recoloured.resolve(&ctx)), kept(&plain), "{at}");
    }
}

/// The widgets the preset draws in a colour a slot replaces take the slot's
/// colour; the outlines of their own, the disabled text, the spinner, the
/// shadow and the grid's lines keep the preset's.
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
                stroke_color(&t.radio.indicator(none).stroke),
                Some(t.list.grid_color),
                Some(t.spinner.color),
                Some(t.colors.disabled_text),
                Some(t.colors.shadow),
            ]
        };
        assert_eq!(
            unchanged(&theme),
            unchanged(&plain),
            "{preset:?} {scheme:?}"
        );
    }
}

/// The lines just inside the panels' edges take the palette's border on every
/// side, in the key window and in another; where the preset draws none or
/// states none, the palette brings none. They kept the Mac's greys, light
/// lines round a palette's panels.
#[test]
fn a_palette_s_border_is_the_panels_line_inside_their_edge() {
    let rims = |theme: &ResolvedTheme| {
        let panels = [
            theme.window.frame(WindowState::default()),
            theme.tooltip.panel.clone(),
            theme.menu.panel(WidgetState::NONE),
            theme.popover.panel.clone(),
            theme.dialog.panel.clone(),
        ];
        panels.map(|panel| (panel.stated.contains(PartStated::STROKE), panel.stroke))
    };
    for (preset, scheme) in every_scheme() {
        let p = distinct_palette(scheme);
        let line = Stroke::uniform_aligned(1.0, p.border, StrokeAlign::Inside);
        for (opaque, active) in [(true, true), (true, false), (false, true), (false, false)] {
            // The window's, the tooltip's, the menu's, the popover's and the alert's.
            let drawn = match (opaque, preset, scheme) {
                (false, _, Scheme::Light) => [false, false, true, true, true],
                (true, Preset::MacosMonterey, Scheme::Light) => [false; 5],
                (true, Preset::MacosMonterey, Scheme::Dark) => [true, true, false, false, false],
                (true, Preset::MacosGoldenGate, Scheme::Light) => [false; 5],
                (true, _, Scheme::Light) => [false, false, true, true, true],
                (_, _, Scheme::Dark) => [true; 5],
            };
            let ctx = ThemeContext::default()
                .with_scheme(scheme)
                .with_backdrop_blur(!opaque)
                .with_window_active(active);
            let plain = rims(&Theme::preset(preset).resolve(&ctx));
            let under = rims(&Theme::preset(preset).with_palette(p.clone()).resolve(&ctx));
            for (part, (plain, under)) in plain.into_iter().zip(under).enumerate() {
                let at =
                    format!("{preset:?} {scheme:?} opaque {opaque} active {active}, part {part}");
                assert_eq!(under.0, plain.0, "{at}");
                let want = if drawn[part] { &line } else { &Stroke::None };
                assert_eq!(&under.1, want, "{at}");
            }
        }
    }
}

/// An explicit accent over a palette replaces the palette's accent, its
/// text and its selection, whose texts are then white or black by their
/// contrast and the preset's in the text selection; every other slot of the
/// palette stands, its link, informational colour and caret with it.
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
            [
                colors.selection.background,
                colors.text_selection.background,
                colors.focus_ring,
            ]
            .map(Color::to_srgb8),
            red_reads(scheme).map(u32::to_be_bytes),
            "{preset:?} {scheme:?}"
        );
        assert_eq!(colors.selection.foreground, hex(0xffffff));
        assert_eq!(
            colors.text_selection.foreground,
            c.text_selection_foreground
        );
        let unfocused = |theme: &ResolvedTheme| {
            let colors = &theme.colors;
            [
                colors.selection.unfocused_background,
                colors.selection.unfocused_foreground,
                colors.text_selection.unfocused_background,
                colors.text_selection.unfocused_foreground,
            ]
        };
        assert_eq!(unfocused(&theme), unfocused(&palette_only));
        assert_eq!(colors.caret, p.caret);
        assert_eq!(colors.link, p.link);
        assert_eq!(colors.info, palette_only.colors.info);
        assert_eq!(colors.window, palette_only.colors.window);
        assert_eq!(colors.card, palette_only.colors.card);
        assert_eq!(colors.tooltip, palette_only.colors.tooltip);
        assert_eq!(colors.error, palette_only.colors.error);
        for (name, got, want) in accent_fills(preset, scheme, &theme, accent) {
            // A fill without the accent is the palette's view's
            // ([`a_palette_s_grooves_knobs_and_boxes_are_its_own`]).
            if name == "check box, disabled" && c.checkbox_checked_disabled.is_some() {
                continue;
            }
            assert_eq!(got, want, "{preset:?} {scheme:?} {name}");
        }
        assert_eq!(
            theme.menu.item_label(WidgetState::HOVER).color,
            c.menu_hover_foreground,
            "{preset:?} {scheme:?}"
        );
    }
}

/// `macos-tahoe`'s checked toggle mixes the accent in force with black
/// (light) or white (dark) by 0.025, which gives each
/// reading of the parked facts, under the default and the red accent, to
/// within one level per channel (os-probe run 41006842699,
/// `os-probe-macos-26/tiebreak-derivations.toml`,
/// `derivation.checked_fill_*`); its label is white. A hovered checked
/// toggle keeps the checked look, the primary look wins over it, the
/// checked and disabled look over the disabled one
/// ([`tahoe_s_pressed_and_disabled_checked_button_mix_the_accent_in_force`]).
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
}

/// The eight accents of System Settings in `scheme`, as AppKit reports them
/// (MAC-50.1): graphite, red, orange, yellow, green, blue, purple, pink.
fn system_accents(scheme: Scheme) -> [u32; 8] {
    match scheme {
        Scheme::Light => [
            0x989898, 0xe0383e, 0xf7821b, 0xffc726, 0x62ba46, 0x007aff, 0x953d96, 0xf74f9e,
        ],
        Scheme::Dark => [
            0x8c8c8c, 0xff5257, 0xf7821b, 0xffc600, 0x62ba46, 0x007aff, 0xa550a7, 0xf74f9e,
        ],
    }
}

/// Whether `got` is `want`, `0xRRGGBBAA`, to `levels` of 255 in each channel.
fn within(got: Option<Color>, want: u32, levels: u8) -> bool {
    let want = want.to_be_bytes();
    got.map(Color::to_srgb8)
        .is_some_and(|got| got.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= levels))
}

/// Under each accent of System Settings every preset answers the selection,
/// the selected text's ground and the focus ring AppKit reports
/// (macos-run-e-nscolors.toml, the same on 15 and 26). Before, the
/// accent itself stood for all three.
#[test]
fn the_eight_accents_give_app_kit_s_selection_and_ring() {
    // Each accent's selection, selected text's ground and focus ring.
    let light: [[u32; 3]; 8] = [
        [0x8080_80ff, 0xe0e0_e0ff, 0x9999_9eff],
        [0xc426_2bff, 0xf6c4_c5ff, 0xd321_277f],
        [0xd96b_0aff, 0xfdda_bbff, 0xec70_027f],
        [0xe1ac_15ff, 0xffee_beff, 0xf4b9_0e7f],
        [0x4da0_33ff, 0xd0ea_c8ff, 0x4eab_307f],
        [0x0064_e1ff, 0xb3d7_ffff, 0x0067_f47f],
        [0x7d2a_7eff, 0xdfc5_e0ff, 0x8426_857f],
        [0xd93b_86ff, 0xfdcb_e2ff, 0xec39_8d7f],
    ];
    let dark: [[u32; 3]; 8] = [
        [0x6969_69ff, 0x6969_69ff, 0xc3c3_c37f],
        [0xd135_39ff, 0x8b57_59ff, 0xff7a_807f],
        [0xc960_03ff, 0x8966_47ff, 0xffb3_3a7f],
        [0xd19e_00ff, 0x8b7a_3fff, 0xffff_1a7f],
        [0x4393_2aff, 0x5c76_54ff, 0x8df5_6c7f],
        [0x0059_d1ff, 0x3f63_8bff, 0x1aa9_ff7f],
        [0x8034_82ff, 0x7057_71ff, 0xdc78_de7f],
        [0xc933_79ff, 0x8957_6eff, 0xff77_d47f],
    ];
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let reported = match scheme {
            Scheme::Light => &light,
            Scheme::Dark => &dark,
        };
        for (accent, want) in system_accents(scheme).into_iter().zip(reported) {
            let theme = Theme::preset(preset).with_accent(hex(accent)).resolve(&ctx);
            let colors = &theme.colors;
            let got = [
                colors.selection.background,
                colors.text_selection.background,
                colors.focus_ring,
            ];
            for (got, want) in got.into_iter().zip(*want) {
                assert!(
                    within(Some(got), want, 2),
                    "{preset:?} {scheme:?} {accent:06x}: {got} against {want:08x}"
                );
            }
        }
    }
}

/// Under each accent of System Settings `macos-tahoe` paints what macOS 26
/// does, to 3 of 255 in a channel (macos-rows.md MAC-50.3; the disabled box,
/// drawn at 0x70 to 0x71, is the widest). Without the mixes every part is
/// the accent itself, up to 52 away.
#[test]
fn the_eight_accents_paint_what_app_kit_does() {
    // One row per part, one column per accent.
    let light: [[u32; 8]; 8] = [
        [
            0x8989_89ff,
            0xca32_38ff,
            0xdf75_18ff,
            0xe6b3_22ff,
            0x58a8_3fff,
            0x006e_e6ff,
            0x8637_87ff,
            0xdf47_8eff,
        ],
        [
            0x9494_94ff,
            0xdb37_3cff,
            0xf17f_1aff,
            0xf9c2_25ff,
            0x60b6_44ff,
            0x0077_f9ff,
            0x913c_92ff,
            0xf14d_9aff,
        ],
        [
            0x8585_85ff,
            0xc532_36ff,
            0xd973_17ff,
            0xe1af_21ff,
            0x57a4_3dff,
            0x006b_e1ff,
            0x8336_84ff,
            0xd945_8bff,
        ],
        [
            0x9090_9071,
            0xd636_3d71,
            0xec7d_1b70,
            0xf2be_2671,
            0x5db3_4671,
            0x0076_f470,
            0x8d3b_8f70,
            0xec4d_9870,
        ],
        [
            0x9393_93ff,
            0xda37_3cff,
            0xf07f_1aff,
            0xf8c1_25ff,
            0x60b5_44ff,
            0x0077_f8ff,
            0x903c_91ff,
            0xf04d_99ff,
        ],
        [
            0x8484_84ff,
            0xc432_36ff,
            0xd873_17ff,
            0xe0ae_21ff,
            0x57a3_3dff,
            0x006b_e0ff,
            0x8236_83ff,
            0xd845_8aff,
        ],
        [
            0x8f8f_8f72,
            0xd536_3c72,
            0xea7c_1b71,
            0xf0bc_2672,
            0x5cb1_4672,
            0x0075_f171,
            0x8c3b_8e71,
            0xea4d_9771,
        ],
        [
            0x7f7f_7fff,
            0xc71f_25ff,
            0xde69_02ff,
            0xe6ae_0dff,
            0x49a1_2dff,
            0x0061_e6ff,
            0x7c24_7dff,
            0xde36_85ff,
        ],
    ];
    let dark: [[u32; 8]; 8] = [
        [
            0x9797_97ff,
            0xff63_67ff,
            0xf88e_31ff,
            0xffcc_19ff,
            0x71c1_58ff,
            0x1987_ffff,
            0xae61_b0ff,
            0xf860_a7ff,
        ],
        [
            0x8e8e_8eff,
            0xff57_5bff,
            0xf885_20ff,
            0xffc7_06ff,
            0x65bc_4aff,
            0x077d_ffff,
            0xa755_a9ff,
            0xf854_a0ff,
        ],
        [
            0x9999_99ff,
            0xff67_6bff,
            0xf991_36ff,
            0xffcc_1eff,
            0x74c3_5cff,
            0x1f8a_ffff,
            0xb066_b1ff,
            0xf965_a9ff,
        ],
        [
            0x9090_9071,
            0xff5b_5d70,
            0xf887_2471,
            0xffcb_0970,
            0x68be_4f71,
            0x0982_ff70,
            0xa859_aa70,
            0xf858_a071,
        ],
        [
            0x8d8d_8dff,
            0xfe57_5bff,
            0xf784_20ff,
            0xfec6_06ff,
            0x65bb_4aff,
            0x077d_feff,
            0xa655_a8ff,
            0xf754_9fff,
        ],
        [
            0x9898_98ff,
            0xfe67_6bff,
            0xf890_36ff,
            0xfecb_1eff,
            0x74c2_5cff,
            0x1f89_feff,
            0xaf66_b0ff,
            0xf865_a8ff,
        ],
        [
            0x8f8f_8f72,
            0xfd5a_5d71,
            0xf686_2472,
            0xfdc9_0971,
            0x67bc_4e72,
            0x0981_fd71,
            0xa758_a971,
            0xf657_9f72,
        ],
        [
            0xafaf_afff,
            0xff75_7aff,
            0xffa5_3eff,
            0xffe9_23ff,
            0x85dd_69ff,
            0x239d_ffff,
            0xc873_caff,
            0xff72_c1ff,
        ],
    ];
    let (checked, pressed) = (WidgetState::CHECKED, WidgetState::PRESSED);
    let disabled = WidgetState::DISABLED;
    for (scheme, readings) in [(Scheme::Light, light), (Scheme::Dark, dark)] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        for (column, accent) in system_accents(scheme).into_iter().enumerate() {
            let theme = Theme::preset(Preset::MacosTahoe)
                .with_accent(hex(accent))
                .resolve(&ctx);
            let check = |state: WidgetState| theme.checkbox.indicator(state).fill;
            let track = |state: WidgetState| theme.switch.track(state).fill;
            let drawn = [
                theme
                    .button
                    .body(ButtonQuery::primary().state(pressed))
                    .fill,
                check(checked),
                check(checked | pressed),
                check(checked | disabled),
                track(checked),
                track(checked | pressed),
                track(checked | disabled),
                theme.toolbar.button(checked | pressed).fill,
            ];
            for (part, (got, row)) in drawn.iter().zip(&readings).enumerate() {
                let want = row[column];
                assert!(
                    within(solid(got), want, 3),
                    "{scheme:?} {accent:06x}, row {part}: {got:?} against {want:08x}"
                );
            }
        }
    }
}

/// On macOS 15 the accented parts are gradients of each accent's own
/// (fits-accents.md, 3.2), within 2 of 255 of the rows read: the default
/// button and the check box at rest and pressed, the switch at rest, pressed
/// and disabled (MAC-50.3, macos-run-e-accents.toml, `macos-15`, `column`);
/// graphite's in dark is a translucent white (MAC-50.5). An opaque gradient
/// keeps its middle colour under it for a renderer that draws none. Without
/// the tables each is the flat accent.
#[test]
fn monterey_s_accents_are_gradients() {
    // Per part its outermost row read whole from the top, the one above its middle and the
    // outermost from the bottom, one column per accent.
    let light: [[[u32; 8]; 3]; 7] = [
        [
            [
                0x8d8d8d, 0xe13b41, 0xf7821d, 0xf2bd20, 0x59b93b, 0x2790ff, 0xad37b0, 0xed66a4,
            ],
            [
                0x868686, 0xde2b31, 0xf6780b, 0xf1b80e, 0x4cb32b, 0x1687fe, 0xa727aa, 0xec5a9d,
            ],
            [
                0x7d7d7d, 0xdb1b20, 0xf56e00, 0xf0b300, 0x3dad1a, 0x037bfe, 0xa016a3, 0xea4d95,
            ],
        ],
        [
            [
                0x797979, 0xcd272d, 0xe36e09, 0xdea90c, 0x45a527, 0x137cea, 0x9a239c, 0xd95290,
            ],
            [
                0x727272, 0xca171d, 0xe26400, 0xdda400, 0x389f17, 0x0273ea, 0x931396, 0xd84689,
            ],
            [
                0x696969, 0xca161a, 0xe16500, 0xdda500, 0x359f15, 0x0067ea, 0x931195, 0xd74487,
            ],
        ],
        [
            [
                0x8c8c8c, 0xe0383e, 0xf77f1a, 0xf2bb1d, 0x57b738, 0x248eff, 0xac33af, 0xed63a3,
            ],
            [
                0x868686, 0xdf2e34, 0xf67a0e, 0xf1b911, 0x4db52e, 0x1888ff, 0xa829ab, 0xec5c9f,
            ],
            [
                0x7f7f7f, 0xdd1e25, 0xf66f00, 0xf1b300, 0x41ae1f, 0x087eff, 0xa219a5, 0xec4f98,
            ],
        ],
        [
            [
                0x787878, 0xcd242a, 0xe36b06, 0xdea709, 0x43a324, 0x107aeb, 0x981f9b, 0xd94f8f,
            ],
            [
                0x727272, 0xcb1a20, 0xe26600, 0xdda500, 0x39a01a, 0x0474eb, 0x941597, 0xd8488b,
            ],
            [
                0x6b6b6b, 0xcb151b, 0xe36400, 0xdea400, 0x379e16, 0x016aeb, 0x941196, 0xd84488,
            ],
        ],
        [
            [
                0x7d7d7d, 0xdb1b21, 0xf56e00, 0xefb200, 0x3fac1b, 0x057cfd, 0xa016a2, 0xea4d94,
            ],
            [
                0x838383, 0xde282f, 0xf67608, 0xf1b70b, 0x49b228, 0x1284ff, 0xa523a9, 0xeb579c,
            ],
            [
                0x8a8a8a, 0xe0353b, 0xf77e17, 0xf2bb19, 0x55b735, 0x218dfe, 0xab31ae, 0xed61a1,
            ],
        ],
        [
            [
                0x696969, 0xc9151a, 0xe16400, 0xdca400, 0x369d15, 0x0168e9, 0x931194, 0xd74486,
            ],
            [
                0x6f6f6f, 0xca161c, 0xe26300, 0xdda400, 0x369e16, 0x0070eb, 0x921196, 0xd84489,
            ],
            [
                0x767676, 0xcc2127, 0xe26a03, 0xdea705, 0x41a321, 0x0d79ea, 0x971d9a, 0xd94d8e,
            ],
        ],
        [
            [
                0x7d7d7d, 0xdd1c22, 0xf66e00, 0xf2b400, 0x3ead1c, 0x047cfd, 0xa116a3, 0xeb4e95,
            ],
            [
                0x838383, 0xdd282e, 0xf57608, 0xf1b70a, 0x48b128, 0x1283ff, 0xa524a9, 0xeb589b,
            ],
            [
                0x898989, 0xe1363c, 0xf78018, 0xf1bb1a, 0x56b736, 0x228dff, 0xab32ad, 0xed62a1,
            ],
        ],
    ];
    let dark: [[[u32; 8]; 3]; 7] = [
        [
            [
                0xffffff, 0xee4044, 0xf47300, 0xeab004, 0x4bb22c, 0x177ae4, 0xcc2ecb, 0xe64b91,
            ],
            [
                0xffffff, 0xe33d40, 0xe86d00, 0xdea703, 0x48a92a, 0x1675d9, 0xc22bc1, 0xdb478a,
            ],
            [
                0xffffff, 0xd63a3d, 0xdb6800, 0xd29f03, 0x44a028, 0x156ecd, 0xb72ab6, 0xce4482,
            ],
        ],
        [
            [
                0xffffff, 0xfd4e55, 0xff7c00, 0xf8ba11, 0x5cc03a, 0x247bf3, 0xd73bd9, 0xf559a2,
            ],
            [
                0xffffff, 0xf74b52, 0xfc7800, 0xf1b40f, 0x58ba37, 0x2277ed, 0xd238d3, 0xee559d,
            ],
            [
                0xffffff, 0xef484e, 0xf57500, 0xeab00d, 0x54b535, 0x2073e6, 0xcb36cd, 0xe75398,
            ],
        ],
        [
            [
                0xffffff, 0xec3f43, 0xf27100, 0xe8ae04, 0x4baf2c, 0x1768e4, 0xca2dc9, 0xe44a90,
            ],
            [
                0xffffff, 0xe43e41, 0xe96f00, 0xdfa904, 0x48aa2b, 0x1665dc, 0xc32cc2, 0xdc488b,
            ],
            [
                0xffffff, 0xd93a3e, 0xdf6800, 0xd5a004, 0x45a129, 0x1660d1, 0xba29b9, 0xd24484,
            ],
        ],
        [
            [
                0xffffff, 0xfc4d55, 0xff7b00, 0xf7b811, 0x5bbe3a, 0x247af3, 0xd73ad9, 0xf458a2,
            ],
            [
                0xffffff, 0xf84c53, 0xfd7900, 0xf3b610, 0x59bc38, 0x2278ef, 0xd339d5, 0xef579f,
            ],
            [
                0xffffff, 0xf24850, 0xf77500, 0xecb00e, 0x56b536, 0x2173e8, 0xce36cf, 0xe9529a,
            ],
        ],
        [
            [
                0xffffff, 0xd73a3d, 0xdc6700, 0xd39e03, 0x449f28, 0x155fce, 0xb829b6, 0xcf4382,
            ],
            [
                0xffffff, 0xdf3c40, 0xe56c00, 0xdba504, 0x47a72b, 0x1663d8, 0xbf2bbf, 0xd84789,
            ],
            [
                0xffffff, 0xea3e42, 0xf07000, 0xe5ac03, 0x4aae2b, 0x1667e1, 0xc82cc7, 0xe2498e,
            ],
        ],
        [
            [
                0xffffff, 0xf0484e, 0xf67400, 0xebaf0d, 0x55b535, 0x2072e6, 0xcc36cd, 0xe85298,
            ],
            [
                0xffffff, 0xf54b52, 0xfa7700, 0xefb310, 0x58b938, 0x2276ec, 0xd038d3, 0xec559d,
            ],
            [
                0xffffff, 0xfb4c53, 0xff7a00, 0xf6b70e, 0x5abd38, 0x2279f1, 0xd538d7, 0xf356a0,
            ],
        ],
        [
            [
                0xffffff, 0xd73a3e, 0xdd6800, 0xd39f04, 0x46a128, 0x1660cf, 0xb92ab7, 0xcf4483,
            ],
            [
                0xffffff, 0xdf3c40, 0xe56c00, 0xdba504, 0x48a72a, 0x1664d9, 0xbf2cbf, 0xd74689,
            ],
            [
                0xffffff, 0xeb3e42, 0xf17000, 0xe5ad02, 0x4aad2a, 0x1668e1, 0xc92cc7, 0xe14a8d,
            ],
        ],
    ];
    let (checked, pressed) = (WidgetState::CHECKED, WidgetState::PRESSED);
    for (scheme, readings) in [(Scheme::Light, light), (Scheme::Dark, dark)] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        for (column, accent) in system_accents(scheme).into_iter().enumerate() {
            let theme = Theme::preset(Preset::MacosMonterey)
                .with_accent(hex(accent))
                .resolve(&ctx);
            let button = |query| theme.button.body(query).fill;
            let check = |state: WidgetState| theme.checkbox.indicator(state).fill;
            let track = |state: WidgetState| theme.switch.track(state).fill;
            // Each part's height, the middles of the rows read in it, and its alpha, graphite's
            // in dark second.
            let push = (20.0, [1.5, 9.5, 18.5]);
            let square = (14.0, [2.5, 6.5, 11.5]);
            let slot = (22.0, [3.5, 10.5, 17.5]);
            let parts = [
                (button(ButtonQuery::primary()), push, [0xff, 0x80]),
                (
                    button(ButtonQuery::primary().state(pressed)),
                    push,
                    [0xff, 0x9e],
                ),
                (check(checked), square, [0xff, 0x80]),
                (check(checked | pressed), square, [0xff, 0x9e]),
                (track(checked), slot, [0xff, 0x80]),
                (track(checked | pressed), slot, [0xff, 0x9e]),
                (track(checked | WidgetState::DISABLED), slot, [0x80, 0x40]),
            ];
            let translucent = usize::from(scheme == Scheme::Dark && column == 0);
            for (part, ((paint, (height, rows), alphas), reads)) in
                parts.into_iter().zip(&readings).enumerate()
            {
                let alpha: u32 = alphas[translucent];
                let want = |read: &[u32; 8]| (read[column] << 8) | alpha;
                for (y, read) in rows.into_iter().zip(reads) {
                    let (got, want) = (color_at(&paint, y / height), want(read));
                    assert!(
                        within(got, want, 2),
                        "{scheme:?} {accent:06x}, part {part}, at {y}: {got:?} against {want:08x}"
                    );
                }
                // The middle lies half a row under the row read.
                let (middle, want) = (paint.fallback_color(), want(&reads[1]));
                assert!(
                    within(middle, want, 3) || alpha != 0xff,
                    "{scheme:?} {accent:06x}, part {part}, middle: {middle:?} against {want:08x}"
                );
            }
        }
    }
}

/// The colour a vertical gradient has at `offset` from its top, 0 to 1, or a
/// solid paint has throughout.
fn color_at(paint: &Paint, offset: f32) -> Option<Color> {
    let Paint::Complex(complex) = paint else {
        return solid(paint);
    };
    let stops = complex.layers.iter().find_map(|layer| match layer {
        PaintLayer::LinearGradient {
            stops, angle_deg, ..
        } if *angle_deg == 180.0 => Some(stops),
        _ => None,
    })?;
    let between = stops.windows(2).find_map(|pair| match pair {
        [a, b] if (a.offset..=b.offset).contains(&offset) => {
            let t = (offset - a.offset) / (b.offset - a.offset);
            Some(a.color.mix_srgb(b.color, t))
        }
        _ => None,
    });
    let first = stops.first().filter(|stop| offset < stop.offset);
    between.or(first.or(stops.last()).map(|stop| stop.color))
}

/// The parts painted in one colour have each accent's own: up to macOS 15 a
/// slider's and a progress bar's filled part, and graphite's pop-up square in
/// dark, on both the highlighted row of a menu (MAC-50.3), read over the
/// translucent menu. A mix of the accent misses them by up to 37 of 255
/// (fits-accents.md, 5).
#[test]
fn the_eight_accents_have_their_own_flat_colours() {
    for (preset, scheme) in every_scheme() {
        let dark = scheme == Scheme::Dark;
        let monterey = preset == Preset::MacosMonterey;
        // One column per accent, and the alpha of graphite's.
        let (filled, graphite_filled) = if dark {
            (
                [
                    0xffffff, 0xee4044, 0xf47300, 0xeab004, 0x4cb12d, 0x177be5, 0xcc2ecb, 0xe64b91,
                ],
                0x8d,
            )
        } else {
            (
                [
                    0x969696, 0xdd2128, 0xf67100, 0xf0b402, 0x43af21, 0x0a82ff, 0xa21ca6, 0xeb5199,
                ],
                0xff,
            )
        };
        let (menu, graphite_menu) = match (monterey, dark) {
            (true, false) => (
                [
                    0xa1a1a1, 0xdc2028, 0xf67100, 0xf0b403, 0x43af21, 0x0b82ff, 0xa31ca6, 0xeb5198,
                ],
                0xd8,
            ),
            (true, true) => (
                [
                    0x737373, 0xef4044, 0xf47300, 0xeab004, 0x4cb22d, 0x177be4, 0xcc2dcb, 0xe64b92,
                ],
                0xd2,
            ),
            (false, false) => (
                [
                    0xa2a2a2, 0xdc2028, 0xf67100, 0xf0b403, 0x43af21, 0x0b82ff, 0xa31ca6, 0xeb5198,
                ],
                0xd7,
            ),
            (false, true) => (
                [
                    0x757575, 0xef4044, 0xf47300, 0xeab004, 0x4cb22d, 0x1769e6, 0xcc2dcb, 0xe64b92,
                ],
                0xd2,
            ),
        };
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_backdrop_blur(true);
        for (column, accent) in system_accents(scheme).into_iter().enumerate() {
            let theme = Theme::preset(preset).with_accent(hex(accent)).resolve(&ctx);
            let graphite = column == 0;
            let want = if preset == Preset::MacosGoldenGate {
                // The reported accent, opaque (MAC-56.2).
                (accent << 8) | 0xff
            } else {
                (menu[column] << 8) | if graphite { graphite_menu } else { 0xbf }
            };
            let row = solid(&theme.menu.item(WidgetState::HOVER).fill);
            assert!(
                within(row, want, 0),
                "{preset:?} {scheme:?} {accent:06x}: {row:?}"
            );
            if !monterey {
                continue;
            }
            let want = (filled[column] << 8) | if graphite { graphite_filled } else { 0xff };
            let slider = |state| theme.slider.active_track(state).fill;
            // Graphite's white in dark was read with the groove under it.
            let on = |layer: &Paint, under: &Paint| {
                solid(layer)
                    .zip(solid(under))
                    .map(|(layer, under)| layer.composite_over(under))
            };
            let none = WidgetState::NONE;
            let (groove, bar) = (theme.slider.track(none), theme.progress_bar.track(none));
            for got in [
                on(&slider(none), &groove.fill),
                on(&slider(WidgetState::PRESSED), &groove.fill),
                on(&theme.progress_bar.fill(none).fill, &bar.fill),
            ] {
                assert!(within(got, want, 1), "{scheme:?} {accent:06x}: {got:?}");
            }
            if graphite && dark {
                let field = theme.combo_box.field(none);
                let square = on(&theme.combo_box.arrow_button(none).fill, &field.fill);
                assert!(within(square, 0xffff_ffa0, 1), "{square:?}");
            }
        }
    }
}

/// The white AppKit letters and marks an accented control with: #ffffff,
/// but up to macOS 15 labelColor's white in dark, and on a pressed button in
/// light too (MAC-50.9; the captures the preset's constants name).
fn white_on_accent(preset: Preset, scheme: Scheme, pressed_button: bool) -> Color {
    let dimmed = preset == Preset::MacosMonterey && (scheme == Scheme::Dark || pressed_button);
    srgb8(if dimmed { 0xffff_ffd8 } else { 0xffff_ffff })
}

/// Every mark and label on an accented control is AppKit's white, pressed as
/// at rest but for the pressed button's label. The preset gave #ffffff in
/// macOS 15's dark scheme, where the captures read it at alpha 0xd8.
#[test]
fn the_marks_on_the_accent_are_app_kit_s_white() {
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let want = white_on_accent(preset, scheme, false);
        for state in [
            WidgetState::CHECKED,
            WidgetState::CHECKED | WidgetState::PRESSED,
        ] {
            let mark = theme.checkbox.checkmark(state).color;
            assert_eq!(mark, want, "{preset:?} {scheme:?} {state:?}");
            let dot = solid(&theme.radio.dot(state).fill);
            assert_eq!(dot, Some(want), "{preset:?} {scheme:?} {state:?}");
        }
    }
}

/// The system's own text on the selection (`alternateSelectedControlTextColor`)
/// replaces that white only where it is another colour: AppKit reports
/// #ffffff there while it letters macOS 15's dark controls in its weaker
/// white. Kept always, a system's other colour would not show; replaced
/// always, every dark Mac would have marks too bright.
#[test]
fn the_system_s_own_text_on_the_selection_letters_the_accent() {
    let none = WidgetState::NONE;
    let (checked, pressed) = (WidgetState::CHECKED, WidgetState::PRESSED);
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let read = |text: Color| {
            let selection = crate::reader::OsSelectionColors::new(None, Some(text), None, None);
            let colors = OsColors {
                selection: Some(selection),
                ..OsColors::default()
            };
            let system = SystemOverrides {
                color_schemes: vec![((scheme, Contrast::Normal), colors)],
                ..SystemOverrides::default()
            };
            let theme = Theme::preset(preset)
                .with_system_overrides(system)
                .resolve(&ctx);
            let label = |state| {
                theme
                    .button
                    .label(ButtonQuery::primary().state(state))
                    .color
            };
            [
                theme.checkbox.checkmark(checked).color,
                label(none),
                label(pressed),
            ]
        };
        let [rest, held] = [false, true].map(|held| white_on_accent(preset, scheme, held));
        assert_eq!(
            read(Color::WHITE),
            [rest, rest, held],
            "{preset:?} {scheme:?}"
        );
        let other = hex(0x123456);
        assert_eq!(read(other), [other; 3], "{preset:?} {scheme:?}");
    }
}

/// A toggle that is on looks on in macOS 12 to 15 too: the default button's
/// gradient and its label, and disabled a fill and a label without the
/// accent (MAC-50.9). Without it a toggle looked the same on and off.
#[test]
fn monterey_s_toggle_is_drawn_on() {
    for (scheme, disabled) in [(Scheme::Light, 0xe5e5_e580), (Scheme::Dark, 0xffff_ff40)] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(Preset::MacosMonterey).resolve(&ctx);
        let on = ButtonQuery::new(WidgetState::CHECKED);
        assert_eq!(
            theme.button.body(on).fill,
            theme.button.body(ButtonQuery::primary()).fill
        );
        let pressed = ButtonQuery::new(WidgetState::CHECKED | WidgetState::PRESSED);
        for (query, pressed) in [(on, false), (pressed, true)] {
            let want = white_on_accent(Preset::MacosMonterey, scheme, pressed);
            assert_eq!(theme.button.label(query).color, want, "{scheme:?}");
        }
        let off = WidgetState::CHECKED | WidgetState::DISABLED;
        let fill = solid(&theme.button.body(ButtonQuery::new(off)).fill);
        assert!(within(fill, disabled, 0), "{scheme:?} {fill:?}");
        assert_eq!(
            theme.button.label(ButtonQuery::new(off)).color,
            theme.colors.disabled_text
        );
    }
}

/// An accent of the application's own is no accent of a table: `macos-monterey`
/// paints it flat, at half its alpha on a disabled switch, and the menu's
/// highlighted row in every preset is it, whole (spec §5, "Accent and
/// gradients"); a tint of the nearest accent would be a colour nobody chose.
#[test]
fn an_accent_no_table_holds_is_painted_flat() {
    let accent = hex(0x20a0a0);
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(preset).with_accent(accent).resolve(&ctx);
        let row = theme.menu.item(WidgetState::HOVER).fill;
        assert_eq!(solid(&row), Some(accent), "{preset:?} {scheme:?}");
        if preset != Preset::MacosMonterey {
            continue;
        }
        let pressed = ButtonQuery::primary().state(WidgetState::PRESSED);
        for paint in [
            theme.button.body(ButtonQuery::primary()).fill,
            theme.button.body(pressed).fill,
            theme.checkbox.indicator(WidgetState::CHECKED).fill,
            theme.slider.active_track(WidgetState::NONE).fill,
        ] {
            assert_eq!(solid(&paint), Some(accent), "{scheme:?}");
        }
        let disabled = WidgetState::CHECKED | WidgetState::DISABLED;
        let track = solid(&theme.switch.track(disabled).fill);
        assert!(within(track, 0x20a0_a080, 0), "{scheme:?} {track:?}");
    }
}

/// The highlighted row of a menu is not the selection's fill: it is the
/// accent's own shade, translucent over the menu's material up to macOS 26
/// (MAC-50.3, `menu_row_highlighted`), and on macOS 27 the accent itself
/// (MAC-56.2, MAC-68.5). In the opaque look, which the default context gives,
/// it is an opaque one on macOS 15 and 26 (MAC-58.16, MAC-60.5), of each
/// accent its own (MAC-65.23).
#[test]
fn the_highlighted_menu_item_has_its_own_fill() {
    for (preset, scheme) in every_scheme() {
        let opaque = ThemeContext::default().with_scheme(scheme);
        let translucent = opaque.clone().with_backdrop_blur(true);
        let row = |theme: Theme, ctx: &ThemeContext| {
            solid(&theme.resolve(ctx).menu.item(WidgetState::HOVER).fill)
        };
        let want = match (preset, scheme) {
            (Preset::MacosGoldenGate, _) => [0x007a_ffff; 2],
            (Preset::MacosTahoe, Scheme::Light) => [0x0b82_ffbf, 0x0064_e1ff],
            (Preset::MacosTahoe, Scheme::Dark) => [0x1769_e6bf, 0x0052_d2ff],
            (_, Scheme::Light) => [0x0b82_ffbf, 0x0064_e1ff],
            (_, Scheme::Dark) => [0x177b_e4bf, 0x0059_d1ff],
        };
        for (ctx, want) in [&translucent, &opaque].into_iter().zip(want) {
            let got = row(Theme::preset(preset), ctx);
            assert!(within(got, want, 0), "{preset:?} {scheme:?} {got:?}");
        }
        let red = || Theme::preset(preset).with_accent(hex(system_accents(scheme)[1]));
        let got = row(red(), &opaque);
        match (preset, scheme) {
            (Preset::MacosGoldenGate, _) => assert_eq!(got, row(red(), &translucent)),
            (_, Scheme::Light) => assert!(within(got, 0xc115_1aff, 0), "{preset:?} {got:?}"),
            (_, Scheme::Dark) => assert!(within(got, 0xda29_2cff, 0), "{preset:?} {got:?}"),
        }
    }
}

/// A menu, a popover, an alert and the title bar are translucent, or in
/// another fill, where the application blurs what lies behind them and Reduce
/// Transparency is off, and opaque in the other three cases of the two flags,
/// the default context's among them (macos.md E8 to E10; macos-rows.md
/// MAC-23.5, MAC-25.1, MAC-26.1, F2W-4.1, MAC-58.1 to MAC-58.25); the flags
/// change nothing else. By Reduce Transparency alone the content behind a
/// menu would be read through it: no toolkit blurs it.
#[test]
fn the_panels_and_the_title_bar_have_two_looks() {
    let state = WindowState::default();
    for ((preset, scheme), [translucent, opaque]) in every_scheme().into_iter().zip([
        // The translucent and the opaque look: the menu, the popover, the alert, the title bar
        // and an inactive window's.
        [
            [
                0xd8d8_d8c6,
                0xd7d7_d7a7,
                0xd7d7_d7a7,
                0xecec_ecff,
                0xe4e4_e4ff,
            ],
            [
                0xecec_ecff,
                0xf6f6_f6ff,
                0xeaea_eaff,
                0xffff_ffff,
                0xecec_ecff,
            ],
        ],
        [
            [
                0x2929_29ba,
                0x2b2b_2ba2,
                0x2b2b_2ba2,
                0x3434_34ff,
                0x2424_24ff,
            ],
            [
                0x3232_32ff,
                0x3737_37ff,
                0x2c2c_2cff,
                0x2626_26ff,
                0x1414_14ff,
            ],
        ],
        [
            [
                0xf8f8_f8b3,
                0xf9f9_f9b4,
                0xf7f7_f7b9,
                0xffff_ffff,
                0xffff_ffff,
            ],
            [
                0xf2f2_f2ff,
                0xf2f2_f2ff,
                0xf2f2_f2ff,
                0xffff_ffff,
                0xffff_ffff,
            ],
        ],
        [
            [
                0x2626_26c4,
                0x1f1f_1fbb,
                0x1616_16b1,
                0x1b1b_1bff,
                0x1b1b_1bff,
            ],
            [
                0x1414_14ff,
                0x1414_14ff,
                0x1414_14ff,
                0x1e1e_1eff,
                0x1e1e_1eff,
            ],
        ],
        [
            [
                0xfbfb_fb87,
                0xfdfd_fd87,
                0xfdfd_fd89,
                0xffff_ffff,
                0xffff_ffff,
            ],
            [
                0xffff_fffa,
                0xffff_fffa,
                0xffff_fffa,
                0xffff_ffff,
                0xffff_ffff,
            ],
        ],
        [
            [
                0x4848_4872,
                0x3131_31a6,
                0x3131_31a6,
                0x2323_23ff,
                0x2323_23ff,
            ],
            [
                0x1414_14ff,
                0x1414_14ff,
                0x1414_14ff,
                0x1e1e_1eff,
                0x1e1e_1eff,
            ],
        ],
    ]) {
        let at = format!("{preset:?} {scheme:?}");
        let default = ThemeContext::default().with_scheme(scheme);
        let blurred = default.clone().with_backdrop_blur(true);
        let themes = [
            blurred.clone(),
            default.clone(),
            default.with_reduced_transparency(true),
            blurred.with_reduced_transparency(true),
        ]
        .map(|ctx| {
            let away = ctx.clone().with_window_active(false);
            // Boxed: eight themes are more than a test thread's stack holds.
            [ctx, away].map(|ctx| Box::new(Theme::preset(preset).resolve(&ctx)))
        });
        let want = [translucent, opaque, opaque, opaque];
        for ([theme, away], want) in themes.iter().zip(want) {
            let at = format!(
                "{at}, blur {}, reduced {}",
                theme.context.backdrop_blur, theme.context.reduced_transparency
            );
            let fills = [
                solid(&theme.menu.panel(WidgetState::NONE).fill),
                solid(&theme.popover.panel.fill),
                solid(&theme.dialog.panel.fill),
                solid(&theme.window.title_bar(state).fill),
                solid(&away.window.title_bar(state).fill),
            ];
            for (part, (got, want)) in fills.into_iter().zip(want).enumerate() {
                assert!(within(got, want, 0), "{at}, part {part}: {got:?}");
            }
            assert_eq!(
                theme.combo_box.list(WidgetState::NONE),
                theme.menu.panel(WidgetState::NONE),
                "{at}"
            );
        }
        let [[theme, _], [other, _], [reduced, _], [both, _]] = themes;
        for mut same in [reduced, both] {
            same.context = other.context.clone();
            assert_eq!(same, other, "{at}");
        }
        // Every panel's line inside its edge was read in the translucent look.
        for panel in [
            theme.menu.panel(WidgetState::NONE),
            theme.popover.panel.clone(),
            theme.dialog.panel.clone(),
        ] {
            assert!(panel.stated.contains(PartStated::STROKE), "{at}");
            assert_ne!(panel.stroke, Stroke::None, "{at}");
        }
        let mut rest = other;
        rest.context = theme.context.clone();
        rest.menu = theme.menu.clone();
        rest.combo_box.list = theme.combo_box.list.clone();
        rest.combo_box.item = theme.combo_box.item.clone();
        rest.popover = theme.popover.clone();
        rest.dialog = theme.dialog.clone();
        rest.window = theme.window.clone();
        assert_eq!(rest, theme, "{at}");
    }
}

/// The context of `scheme` under Increase Contrast.
fn increased(scheme: Scheme) -> ThemeContext {
    ThemeContext::default()
        .with_scheme(scheme)
        .with_contrast(Contrast::Increased)
}

/// The colours of a line at its top, its left side and its bottom.
fn line_colours(stroke: &Stroke) -> [Option<Color>; 3] {
    match stroke {
        Stroke::None => [None; 3],
        Stroke::Uniform { color, .. } => [Some(*color); 3],
        Stroke::Complex(line) => {
            [&line.top, &line.left, &line.bottom].map(|side| solid(&side.paint))
        }
    }
}

/// What a part shows over `backdrop` in the first pixel inside its top, its
/// left side and its bottom: its line over the fill where the fill runs under
/// it, else its line alone.
fn edge_pixels(style: &PartStyle, backdrop: Color) -> [Option<Color>; 3] {
    let align = match &style.stroke {
        Stroke::None => None,
        Stroke::Uniform { align, .. } => Some(*align),
        Stroke::Complex(line) => Some(line.align),
    };
    let under = match align {
        Some(StrokeAlign::Inside) => solid(&style.fill).map(|fill| fill.composite_over(backdrop)),
        Some(StrokeAlign::Outside) => Some(backdrop),
        _ => None,
    };
    line_colours(&style.stroke).map(|line| Some(line?.composite_over(under?)))
}

/// At its edge a part shows the pixel that was read there, over black as over
/// white, at both contrast levels: the rows give the layer's pixels, which
/// hold the fill already. Drawn over the fill, macOS 15's menu in light had an
/// edge of alpha 0xf4 where 0xcc was read, and its progress bar under Increase
/// Contrast 0x62 where 0x46 was.
#[test]
fn a_part_s_edge_shows_the_pixels_read() {
    const NONE: WidgetState = WidgetState::NONE;
    const DISABLED: WidgetState = WidgetState::DISABLED;
    type Part = fn(&ResolvedTheme) -> PartStyle;
    let menu: Part = |theme| theme.menu.panel(NONE);
    let popover: Part = |theme| theme.popover.panel.clone();
    let alert: Part = |theme| theme.dialog.panel.clone();
    let field: Part = |theme| theme.input.field(NONE);
    let field_disabled: Part = |theme| theme.input.field(DISABLED);
    let box_off: Part = |theme| theme.checkbox.indicator(NONE);
    let box_disabled: Part = |theme| theme.checkbox.indicator(DISABLED);
    let circle_held: Part = |theme| theme.radio.indicator(WidgetState::PRESSED);
    let segments: Part = |theme| theme.segmented_control.track(NONE);
    let group: Part = |theme| theme.group_box.container(NONE);
    let button: Part = |theme| theme.button.body(ButtonQuery::new(NONE));
    let button_disabled: Part = |theme| theme.button.body(ButtonQuery::new(DISABLED));
    let switch: Part = |theme| theme.switch.track(NONE);
    let knob: Part = |theme| theme.slider.thumb(NONE);
    let slit: Part = |theme| theme.slider.track(NONE);
    let groove: Part = |theme| theme.progress_bar.track(NONE);
    let [monterey, tahoe, golden_gate] = PRESETS;
    let (normal, more) = (Contrast::Normal, Contrast::Increased);
    let (light, dark) = (Scheme::Light, Scheme::Dark);
    for (row, preset, scheme, contrast, part, want) in [
        // The top, the side and the bottom.
        ("MENUS-1.2", monterey, light, normal, menu, [0xdcdc_dccc; 3]),
        ("RUNA-1.2", monterey, dark, normal, menu, [0x6060_60c8; 3]),
        ("MENUS-1.2", tahoe, light, normal, menu, [0xffff_ffd7; 3]),
        (
            "MAC-58.13",
            golden_gate,
            light,
            normal,
            menu,
            [0xffff_ffab, 0xf3f3_f395, 0xffff_ffab],
        ),
        (
            "RUNA-1.10",
            monterey,
            light,
            normal,
            alert,
            [0xe9e9_e9c4, 0xe0e0_e0af, 0xe0e0_e0af],
        ),
        (
            "MAC-58.4",
            golden_gate,
            dark,
            normal,
            popover,
            [0x7b7b_7bb7, 0x4d4d_4daf, 0x7b7b_7bb7],
        ),
        (
            "macos.md 104",
            monterey,
            dark,
            normal,
            field,
            [0xa0a0_a03b, 0xe6e6_e61e, 0xffff_ff42],
        ),
        (
            "MAC-CTL-4.1",
            monterey,
            light,
            normal,
            field_disabled,
            [0x0000_0005, 0x0000_0005, 0x0000_001b],
        ),
        (
            "MAC-57.3",
            golden_gate,
            light,
            normal,
            field,
            [0x0000_0014; 3],
        ),
        (
            "os-probe run 45345116763",
            monterey,
            light,
            normal,
            box_disabled,
            [0xbbbb_bb80, 0xd1d1_d180, 0xd1d1_d180],
        ),
        (
            "os-probe run 45345116763",
            monterey,
            light,
            normal,
            circle_held,
            [0xc5c5_c5f8; 3],
        ),
        (
            "macos.md 107",
            monterey,
            light,
            normal,
            segments,
            [0x0000_0018; 3],
        ),
        (
            "MAC-CTL-13.1",
            monterey,
            dark,
            normal,
            group,
            [0xffff_ff26; 3],
        ),
        (
            "MAC-60.27",
            monterey,
            light,
            more,
            button,
            [0x0000_00a6, 0x0000_00a8, 0x0000_00af],
        ),
        (
            "MAC-60.27",
            monterey,
            dark,
            more,
            field_disabled,
            [0xefef_ef5f, 0xffff_ff5d, 0xffff_ff5f],
        ),
        (
            "MAC-60.27",
            tahoe,
            light,
            more,
            box_disabled,
            [0x0000_007d; 3],
        ),
        (
            "MAC-CTC-2.2",
            monterey,
            dark,
            more,
            box_off,
            [0xffff_ffbc; 3],
        ),
        ("MAC-60.28", monterey, light, more, switch, [0x0000_00ab; 3]),
        ("MAC-60.26", monterey, dark, more, knob, [0xffff_ffa6; 3]),
        ("MAC-60.26", tahoe, light, more, knob, [0x5959_59ff; 3]),
        ("MAC-60.26", tahoe, dark, more, slit, [0xffff_fff2; 3]),
        (
            "MAC-CTC-4.3",
            monterey,
            light,
            more,
            groove,
            [0x0000_0046, 0x0000_0026, 0x0000_0046],
        ),
        (
            "RUNA-1.2",
            monterey,
            dark,
            more,
            menu,
            [0xcbcb_cbeb, 0xcccc_ccea, 0xcccc_ccea],
        ),
        (
            "MAC-57.27",
            tahoe,
            light,
            more,
            button_disabled,
            [0x0000_006a; 3],
        ),
        ("MAC-57.27", tahoe, dark, more, segments, [0xffff_ffd3; 3]),
        ("MAC-57.27", tahoe, light, more, box_off, [0x0000_00f9; 3]),
        (
            "MAC-58.15",
            golden_gate,
            dark,
            more,
            menu,
            [0x7070_70f1, 0x4e4e_4ef0, 0x7070_70f1],
        ),
    ] {
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_contrast(contrast)
            .with_backdrop_blur(true);
        let style = part(&Theme::preset(preset).resolve(&ctx));
        for backdrop in [hex(0x000000), hex(0xffffff)] {
            let read = want.map(|pixel| Some(srgb8(pixel).composite_over(backdrop).to_srgb8()));
            let shown = edge_pixels(&style, backdrop).map(|pixel| pixel.map(Color::to_srgb8));
            assert_eq!(shown, read, "{row}: {preset:?} {scheme:?} {contrast:?}");
        }
    }
}

/// Under Increase Contrast the roles are the colours AppKit then reports
/// (the OS probe's `increase-contrast-on/probe.toml`), an accent, a selection
/// and a focus ring of their own among them, and the two fits worked out from
/// the accent give what was read of it. Before, the presets had the one
/// level, and the setting changed nothing.
#[test]
fn increase_contrast_gives_app_kit_s_colours() {
    for (preset, scheme) in every_scheme() {
        let at = format!("{preset:?} {scheme:?}");
        let ctx = increased(scheme);
        let theme = Theme::preset(preset).resolve(&ctx);
        let c = &theme.colors;
        let got = [
            c.accent.fill,
            c.selection.background,
            c.caret,
            c.text_selection.background,
            c.focus_ring,
            c.disabled_text,
        ]
        .map(Color::to_srgb8);
        let want = match scheme {
            Scheme::Light => [
                0x0040_ddff,
                0x0040_ddff,
                0x0040_ddff,
                0xb3c6_f5ff,
                0x0022_afff,
                0x0000_00c1,
            ],
            Scheme::Dark => [
                0x1774_daff,
                0x1774_daff,
                0x1774_daff,
                0x4662_80ff,
                0x469a_f5ff,
                0xffff_ff7f,
            ],
        };
        assert_eq!(got, want.map(u32::to_be_bytes), "{at}");
        // The same accent given by the application: the fits give the colours read, and the
        // theme is the one the constants give.
        let given = Theme::preset(preset)
            .with_accent(c.accent.fill)
            .resolve(&ctx);
        for (got, want) in [
            (given.colors.selection.background, want[1]),
            (given.colors.text_selection.background, want[3]),
            (given.colors.focus_ring, want[4]),
        ] {
            assert!(within(Some(got), want, 1), "{at}: {got:?}");
        }
        assert_eq!(given.menu, theme.menu, "{at}");
        assert_eq!(given.tab, theme.tab, "{at}");
    }
}

/// Under Increase Contrast macOS 15 and 26 draw a line round each control,
/// macOS 27 none (MAC-60.26 to MAC-60.28, MAC-CTC-3.4, MAC-57.27, MAC-58.53),
/// and at the normal level no generation does. Without the lines a push
/// button, whose fill is a faint grey, would have no edge; before, macOS 26's
/// knob had the line of the slider's filled part.
#[test]
fn increase_contrast_draws_a_line_round_the_controls() {
    let same = |line: u32| [line; 3];
    for ((preset, scheme), want) in every_scheme().into_iter().zip([
        // The push button and the pop-up button, the switch off and the slider's knob, each at its
        // top, its side and its bottom.
        Some([
            [0x0000_00a6, 0x0000_00a8, 0x0000_00af],
            same(0x0000_00ab),
            same(0x0000_00a6),
        ]),
        Some([same(0xffff_ffa6), same(0xffff_ff8a), same(0xffff_ffa6)]),
        Some([
            same(0x0000_00d2),
            [0x0000_00ff, 0x0000_00ee, 0x0000_00ee],
            same(0x5959_59ff),
        ]),
        Some([same(0xffff_ffd3), same(0xf3f3_f3e2), same(0xffff_ffff)]),
        None,
        None,
    ]) {
        let at = format!("{preset:?} {scheme:?}");
        let lines = |theme: &ResolvedTheme| {
            [
                theme.button.body(ButtonQuery::new(WidgetState::NONE)),
                theme.switch.track(WidgetState::NONE),
                theme.slider.thumb(WidgetState::NONE),
            ]
            .map(|part| line_colours(&part.stroke))
        };
        let normal = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        assert_eq!(lines(&normal), [[None; 3]; 3], "{at}");
        let theme = Theme::preset(preset).resolve(&increased(scheme));
        let want = want.map_or([[None; 3]; 3], |want| {
            want.map(|line| line.map(|color| Some(srgb8(color))))
        });
        assert_eq!(lines(&theme), want, "{at}");
        for state in [WidgetState::NONE, WidgetState::DISABLED] {
            assert_eq!(
                theme.combo_box.field(state).stroke,
                theme.button.body(ButtonQuery::new(state)).stroke,
                "{at} {state:?}"
            );
            let flat = ButtonQuery::flat().state(state);
            assert_eq!(theme.button.body(flat).stroke, Stroke::None, "{at}");
        }
        // Held, macOS 26's every line is opaque (MAC-62.14); hovered each is the one at rest.
        let rest = theme
            .button
            .body(ButtonQuery::new(WidgetState::NONE))
            .stroke;
        let held = match (preset, scheme) {
            (Preset::MacosTahoe, Scheme::Light) => Some(srgb8(0x0000_00ff)),
            (Preset::MacosTahoe, Scheme::Dark) => Some(srgb8(0xffff_ffff)),
            _ => None,
        };
        let hovered = theme.button.body(ButtonQuery::new(WidgetState::HOVER));
        assert_eq!(hovered.stroke, rest, "{at}");
        let pressed = WidgetState::PRESSED;
        let button = theme.button.body(ButtonQuery::new(pressed)).stroke;
        let flat = theme.button.body(ButtonQuery::flat().state(pressed)).stroke;
        assert_eq!(flat, Stroke::None, "{at}");
        let Some(held) = held else {
            assert_eq!(button, rest, "{at}");
            continue;
        };
        let held = [Some(held); 3];
        assert_eq!(line_colours(&button), held, "{at}");
        for state in [pressed, pressed | WidgetState::CHECKED] {
            for part in [
                theme.checkbox.indicator(state),
                theme.radio.indicator(state),
                theme.switch.track(state),
            ] {
                assert_eq!(line_colours(&part.stroke), held, "{at} {state:?}");
            }
        }
        for part in [
            theme.segmented_control.segment(pressed),
            theme.tab.tab(pressed),
            theme.slider.active_track(pressed),
        ] {
            assert_eq!(line_colours(&part.stroke), held, "{at}");
        }
    }
}

/// Under Increase Contrast the disabled controls of macOS 15 and 26 keep a
/// line, most of them at half its strength, macOS 27's have none (MAC-57.27,
/// MAC-60.26 to MAC-60.28), macOS 26's switch that is on a whole one
/// (MAC-64.20), and where it is off one lighter at its far end (MAC-65.21).
/// Before, macOS 15's had the normal level's looks,
/// and macOS 26's check boxes and switches the full line of an enabled one.
#[test]
fn increase_contrast_keeps_the_disabled_lines_as_read() {
    let disabled = WidgetState::DISABLED;
    let on = WidgetState::CHECKED | disabled;
    let same = |line: u32| Some([line; 3]);
    for ((preset, scheme), want) in every_scheme().into_iter().zip([
        // The push button, the switch off and its knob, the slider's groove, its filled part and
        // its knob, the box, the switch on and the box on, each at its top, its side and its bottom.
        Some([
            Some([0x0000_0053, 0x0000_0054, 0x0000_0058]),
            same(0x0000_0056),
            Some([0xffff_ff80, 0x0000_0053, 0xffff_ff80]),
            None,
            None,
            same(0x0000_0053),
            same(0x0000_0053),
            same(0x0000_0051),
            same(0x0000_0053),
        ]),
        Some([
            same(0xffff_ff53),
            same(0xffff_ff44),
            same(0xffff_ff4c),
            None,
            None,
            same(0xffff_ff53),
            same(0xffff_ff53),
            same(0xffff_ff3f),
            same(0xffff_ff53),
        ]),
        Some([
            same(0x0000_006a),
            Some([0x0000_007e, 0x0000_0078, 0x0000_007f]),
            same(0x5959_59ff),
            same(0x0000_00ff),
            same(0x0000_00ff),
            same(0x5959_59ff),
            same(0x0000_007d),
            same(0x000e_8cff),
            same(0x0000_5c8b),
        ]),
        Some([
            same(0xffff_ff6a),
            Some([0xfbfb_fb78, 0xffff_ff71, 0xf7f7_f779]),
            same(0xffff_ffff),
            same(0xffff_fff2),
            same(0xffff_fff2),
            same(0xffff_ffff),
            same(0xffff_ff77),
            same(0x5baa_ffff),
            same(0x80ce_ff7f),
        ]),
        None,
        None,
    ]) {
        let at = format!("{preset:?} {scheme:?}");
        let normal = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let theme = Theme::preset(preset).resolve(&increased(scheme));
        let parts = |theme: &ResolvedTheme| {
            [
                theme.button.body(ButtonQuery::new(disabled)),
                theme.switch.track(disabled),
                theme.switch.thumb(disabled),
                theme.slider.track(disabled),
                theme.slider.active_track(disabled),
                theme.slider.thumb(disabled),
                theme.checkbox.indicator(disabled),
                theme.switch.track(on),
                theme.checkbox.indicator(on),
            ]
            .map(|part| part.stroke)
        };
        // One look each: the two buttons, the box and the circle, a knob on and off.
        for (one, other) in [
            (
                theme.combo_box.field(disabled),
                theme.button.body(ButtonQuery::new(disabled)),
            ),
            (
                theme.radio.indicator(disabled),
                theme.checkbox.indicator(disabled),
            ),
            (theme.radio.indicator(on), theme.checkbox.indicator(on)),
            (theme.switch.thumb(on), theme.switch.thumb(disabled)),
        ] {
            assert_eq!(one.stroke, other.stroke, "{at}");
        }
        let Some(want) = want else {
            assert_eq!(parts(&theme), parts(&normal), "{at}");
            continue;
        };
        for (part, (stroke, want)) in parts(&theme).iter().zip(want).enumerate() {
            let Some(want) = want else {
                assert_eq!(*stroke, Stroke::None, "{at}, part {part}");
                continue;
            };
            for (got, want) in line_colours(stroke).into_iter().zip(want) {
                assert!(within(got, want, 2), "{at}, part {part}: {got:?}");
            }
        }
        // The segments' line was read disabled on macOS 26 alone, the buttons'.
        if preset == Preset::MacosTahoe {
            assert_eq!(
                theme.segmented_control.track(disabled).stroke,
                theme.button.body(ButtonQuery::new(disabled)).stroke,
                "{at}"
            );
        }
        // A button that is on holds the accent on macOS 26 alone.
        let toggle = theme.button.body(ButtonQuery::new(on)).stroke;
        let like = match preset {
            Preset::MacosTahoe => theme.checkbox.indicator(on).stroke,
            _ => theme.button.body(ButtonQuery::new(disabled)).stroke,
        };
        assert_eq!(toggle, like, "{at}");
    }
}

/// Under Increase Contrast macOS 15 paints its box, its circle and its switch
/// in gradients of the darker accent too, within 3 of 255 of the rows read,
/// and a slider's and a bar's filled part in one colour
/// (MAC-60.57, MAC-64.19), its default button, the square behind a pop-up
/// button's arrows and its disabled switch in gradients too (MAC-64.18 to
/// MAC-64.20). An accent of the application's own stays
/// flat. Without the fits each part would be the accent, #0040dd / #1774da.
#[test]
fn increase_contrast_paints_macos_15_s_accented_parts_as_read() {
    let preset = Preset::MacosMonterey;
    let (checked, pressed) = (WidgetState::CHECKED, WidgetState::PRESSED);
    let (square, slot) = ((14.0, [3.5, 11.5]), (22.0, [3.5, 18.5]));
    for (scheme, check, check_pressed, switch, switch_pressed) in [
        (
            Scheme::Light,
            [0x015c_b9ff, 0x0050_a0ff],
            [0x0137_6fff, 0x0030_60ff],
            [0x004f_9dff, 0x005d_baff],
            [0x0030_5eff, 0x0038_70ff],
        ),
        (
            Scheme::Dark,
            [0x1279_e3ff, 0x116f_d3ff],
            [0x208b_f3ff, 0x1b84_eaff],
            [0x106f_d0ff, 0x1279_e4ff],
            [0x1c84_e8ff, 0x1f8b_f4ff],
        ),
    ] {
        let theme = Theme::preset(preset).resolve(&increased(scheme));
        let track = |state: WidgetState| theme.switch.track(state).fill;
        for (part, paint, (height, rows), reads) in [
            ("box", theme.checkbox.indicator(checked).fill, square, check),
            ("circle", theme.radio.indicator(checked).fill, square, check),
            (
                "box, pressed",
                theme.checkbox.indicator(checked | pressed).fill,
                square,
                check_pressed,
            ),
            ("switch", track(checked), slot, switch),
            (
                "switch, pressed",
                track(checked | pressed),
                slot,
                switch_pressed,
            ),
        ] {
            for (y, want) in rows.into_iter().zip(reads) {
                let got = color_at(&paint, y / height);
                assert!(
                    within(got, want, 3),
                    "{scheme:?} {part} at {y}: {got:?} against {want:08x}"
                );
            }
        }
        let filled = [
            theme.slider.active_track(WidgetState::NONE).fill,
            theme.progress_bar.fill(WidgetState::NONE).fill,
        ]
        .map(|paint| solid(&paint));
        let want = match scheme {
            Scheme::Light => hex(0x001f98),
            Scheme::Dark => hex(0x127be7),
        };
        assert_eq!(filled, [Some(want); 2], "{scheme:?}");
        let off = WidgetState::CHECKED | WidgetState::DISABLED;
        let body = |state| theme.button.body(ButtonQuery::primary().state(state)).fill;
        let (button, held, switch) = match scheme {
            Scheme::Light => (
                [0x0022_a8ff, 0x001b_88ff],
                [0x003a_73ff, 0x002e_5cff],
                [0x001c_8980, 0x0022_a380],
            ),
            Scheme::Dark => (
                [0x127b_e8ff, 0x106e_d0ff],
                [0x1f8d_f6ff, 0x1b82_e8ff],
                [0x1270_cf80, 0x147c_e580],
            ),
        };
        for (part, paint, ends) in [
            ("button", body(WidgetState::NONE), button),
            ("button, held", body(pressed), held),
            (
                "arrows' square",
                theme.combo_box.arrow_button(WidgetState::NONE).fill,
                button,
            ),
            ("switch, disabled", track(off), switch),
        ] {
            for (offset, want) in [0.0, 1.0].into_iter().zip(ends) {
                let got = color_at(&paint, offset);
                assert!(
                    within(got, want, 3),
                    "{scheme:?} {part} at {offset}: {got:?} against {want:08x}"
                );
            }
        }
        // In dark the default button has a line of its own, in light none was read.
        let line = theme.button.body(ButtonQuery::primary()).stroke;
        let want = (scheme == Scheme::Dark).then(|| hex(0x6bb4ff));
        assert_eq!(line_colours(&line), [want; 3], "{scheme:?}");
        let own = hex(0x20a0a0);
        let theme = Theme::preset(preset)
            .with_accent(own)
            .resolve(&increased(scheme));
        let flat = solid(&theme.checkbox.indicator(checked).fill);
        assert_eq!(flat, Some(own), "{scheme:?}");
    }
}

/// The theme of `preset` under Increase Contrast with the system's accent
/// `accent`.
fn increased_with_system_accent(preset: Preset, ctx: &ThemeContext, accent: u32) -> ResolvedTheme {
    let colors = OsColors {
        accent: Some(hex(accent)),
        ..OsColors::default()
    };
    let system = SystemOverrides {
        color_schemes: vec![((ctx.scheme, Contrast::Increased), colors)],
        ..SystemOverrides::default()
    };
    Theme::preset(preset)
        .with_system_overrides(system)
        .resolve(ctx)
}

/// Under Increase Contrast each other accent of System Settings paints macOS
/// 15's parts in the gradients read under it, and in dark the line round them
/// (MAC-65.54 to MAC-65.56); blue's are
/// [`increase_contrast_paints_macos_15_s_accented_parts_as_read`]'s.
/// Graphite's button is white in dark, its label black, and its box and its
/// circle blue.
#[test]
fn increase_contrast_paints_macos_15_s_parts_from_each_accent_as_read() {
    let (none, checked) = (WidgetState::NONE, WidgetState::CHECKED);
    let (pressed, disabled) = (WidgetState::PRESSED, WidgetState::DISABLED);
    // The accent; the two ends of the button, of the one held and of the switch; the slider's
    // filled part; the line.
    type Row = (u32, [u32; 2], [u32; 2], [u32; 2], u32, Option<u32>);
    let light: [Row; 7] = [
        (
            0x6b6b6b,
            [0x686868, 0x4b4b4b],
            [0x3e3e3e, 0x2d2d2d],
            [0x4a4a4a, 0x676767],
            0x5959_59ff,
            None,
        ),
        (
            0xc4262b,
            [0xaa151a, 0x841015],
            [0x660c0f, 0x500a0d],
            [0x831014, 0xa8141a],
            0x9712_18ff,
            None,
        ),
        (
            0xbd5600,
            [0xd55e00, 0xa54900],
            [0x803900, 0x632c00],
            [0xa34800, 0xd25d00],
            0xbd53_00ff,
            None,
        ),
        (
            0x9c6b00,
            [0xb37900, 0x8b5e00],
            [0x6b4900, 0x533800],
            [0x895d00, 0xb17800],
            0x9f6b_00ff,
            None,
        ),
        (
            0x3a8524,
            [0x3f9520, 0x31741a],
            [0x265913, 0x1d4510],
            [0x307219, 0x3e9321],
            0x3884_1dff,
            None,
        ),
        (
            0x953d96,
            [0x822d81, 0x652265],
            [0x4e1b4d, 0x3d153c],
            [0x642363, 0x802c80],
            0x7428_73ff,
            None,
        ),
        (
            0xcf307a,
            [0xb91d6e, 0x8f1656],
            [0x6f1142, 0x560d34],
            [0x8e1655, 0xb61c6d],
            0xa41a_62ff,
            None,
        ),
    ];
    let dark: [Row; 7] = [
        (
            0x757575,
            [0xffffff, 0xffffff],
            [0xe6e6e6, 0xe6e6e6],
            [0xffffff, 0xffffff],
            0xffff_ffcc,
            Some(0xffffff),
        ),
        (
            0xdd363c,
            [0xd03339, 0xb62c32],
            [0xde4149, 0xce3a42],
            [0xb52c31, 0xcf3239],
            0xce32_38ff,
            Some(0xee8185),
        ),
        (
            0xb75e10,
            [0xce6100, 0xb55400],
            [0xdb6a0a, 0xcc6107],
            [0xb45400, 0xcd5f00],
            0xcc5f_00ff,
            Some(0xeda15c),
        ),
        (
            0x9b6d05,
            [0xa47609, 0x906809],
            [0xb18117, 0xa47613],
            [0x8f6809, 0xa3750a],
            0xa275_0aff,
            Some(0xcfb065),
        ),
        (
            0x3a8524,
            [0x498b35, 0x3f7a30],
            [0x589843, 0x508d3d],
            [0x3f792e, 0x488a36],
            0x4889_35ff,
            Some(0x90be83),
        ),
        (
            0xc131c3,
            [0xa548a6, 0x913f93],
            [0xaf55b3, 0xa34ca7],
            [0x903f91, 0xa447a6],
            0xa347_a5ff,
            Some(0xd190d2),
        ),
        (
            0xd4317d,
            [0xd83481, 0xbd2d72],
            [0xe54292, 0xd53b87],
            [0xbc2d71, 0xd73481],
            0xd534_80ff,
            Some(0xf382b8),
        ),
    ];
    for (scheme, rows) in [(Scheme::Light, light), (Scheme::Dark, dark)] {
        for (accent, button, held, switch, filled, line) in rows {
            let theme =
                increased_with_system_accent(Preset::MacosMonterey, &increased(scheme), accent);
            let graphite = scheme == Scheme::Dark && accent == 0x757575;
            let (check, check_held, check_line) = if graphite {
                let held = [0x25a2f5, 0x2093e4];
                ([0x177ce8, 0x166ecc], held, Some(0x6eb1ff))
            } else {
                (button, held, line)
            };
            let primary = |state| theme.button.body(ButtonQuery::primary().state(state));
            let toggle = |state| theme.button.body(ButtonQuery::new(checked | state));
            let mark = |state| theme.checkbox.indicator(checked | state);
            let circle = |state| theme.radio.indicator(checked | state);
            let half = if graphite { 0x4d } else { 0x80 };
            for (part, style, ends, alpha) in [
                ("button", primary(none), button, 0xff),
                ("button, held", primary(pressed), held, 0xff),
                ("toggle", toggle(none), button, 0xff),
                ("toggle, held", toggle(pressed), held, 0xff),
                ("box", mark(none), check, 0xff),
                ("box, held", mark(pressed), check_held, 0xff),
                ("circle", circle(none), check, 0xff),
                ("circle, held", circle(pressed), check_held, 0xff),
                (
                    "arrows' square",
                    theme.combo_box.arrow_button(none),
                    button,
                    0xff,
                ),
                ("switch", theme.switch.track(checked), switch, 0xff),
                (
                    "switch, disabled",
                    theme.switch.track(checked | disabled),
                    switch,
                    half,
                ),
            ] {
                for (offset, want) in [0.0, 1.0].into_iter().zip(ends) {
                    let want = (want << 8) | alpha;
                    let got = color_at(&style.fill, offset);
                    assert!(
                        within(got, want, 0),
                        "{scheme:?} {accent:06x} {part} at {offset}: {got:?} against {want:08x}"
                    );
                }
            }
            for (part, style, want) in [
                ("button", primary(none), line),
                ("button, held", primary(pressed), line),
                ("box", mark(none), check_line),
                ("circle", circle(none), check_line),
            ] {
                let [_, side, _] = line_colours(&style.stroke);
                assert_eq!(side, want.map(hex), "{scheme:?} {accent:06x} {part}");
            }
            let slider = solid(&theme.slider.active_track(none).fill);
            assert!(within(slider, filled, 0), "{accent:06x}: {slider:?}");
            let bar = solid(&theme.progress_bar.fill(none).fill);
            if graphite {
                // #ffffffa8 with the groove under it
                let groove = solid(&theme.progress_bar.track(none).fill);
                let both = bar
                    .zip(groove)
                    .map(|(bar, groove)| 1.0 - (1.0 - bar.a) * (1.0 - groove.a));
                let read = both.is_some_and(|both| (both * 255.0 - 168.0).abs() < 1.0);
                assert!(read, "{bar:?} {groove:?}");
                let label = theme.button.label(ButtonQuery::primary()).color;
                assert_eq!(label, Color::BLACK);
            } else {
                assert!(within(bar, filled, 0), "{accent:06x}: {bar:?}");
            }
        }
    }
}

/// A menu's highlighted row was read under each accent at the normal level
/// alone, and purple's accent in light is the same at both levels (MAC-50.1,
/// MAC-65.54): under Increase Contrast it is the accent, as it is for the
/// others, and not the normal level's row.
#[test]
fn increase_contrast_takes_no_menu_row_of_the_normal_level() {
    for (preset, accent) in PRESETS
        .into_iter()
        .flat_map(|preset| [0x953d96, 0xc4262b].map(|accent| (preset, accent)))
    {
        let ctx = increased(Scheme::Light);
        let blurred = ctx.clone().with_backdrop_blur(true);
        let both = blurred.clone().with_reduced_transparency(true);
        for ctx in [ctx, blurred, both] {
            let theme = increased_with_system_accent(preset, &ctx, accent);
            let row = solid(&theme.menu.item(WidgetState::HOVER).fill);
            assert_eq!(row, Some(hex(accent)), "{preset:?} {accent:06x}");
        }
    }
}

/// Under Increase Contrast the switch and the slider are filled as they were
/// read, the knob of macOS 26 and 27 in dark over its track (MAC-60.26,
/// MAC-60.28). Before, both had the normal level's grooves, a quarter as
/// strong, and macOS 15's knob in dark the normal level's grey.
#[test]
fn increase_contrast_fills_the_switch_and_the_slider_as_read() {
    let (none, disabled) = (WidgetState::NONE, WidgetState::DISABLED);
    let (on, held) = (WidgetState::CHECKED, WidgetState::PRESSED);
    for (
        (preset, scheme),
        [
            groove,
            switch,
            off_knob,
            disabled_knob,
            groove_off,
            switch_off,
        ],
    ) in every_scheme().into_iter().zip([
        [
            0x0000_0080,
            0x0000_001a,
            0xffff_ffff,
            0xfbfb_fbff,
            0x0000_0040,
            0x0000_0007,
        ],
        [
            0xffff_ff80,
            0xffff_ff1a,
            0xffff_ffff,
            0x4c4c_4cff,
            0xffff_ff40,
            0xffff_ff07,
        ],
        [
            0x0000_0059,
            0x0000_0059,
            0xffff_ffff,
            0xffff_ffff,
            0x0000_0059,
            0x0000_002d,
        ],
        [
            0xffff_ff4c,
            0xffff_ff4c,
            0xffff_ffe4,
            0xffff_ffdf,
            0xffff_ff4c,
            0xffff_ff26,
        ],
        [
            0x0000_0059,
            0x0000_0059,
            0xffff_ffff,
            0xffff_ffff,
            0x0000_0059,
            0x0000_002d,
        ],
        [
            0xffff_ff4c,
            0xffff_ff4c,
            0xffff_ffe4,
            0xffff_ffdf,
            0xffff_ff4c,
            0xffff_ff26,
        ],
    ]) {
        let theme = Theme::preset(preset).resolve(&increased(scheme));
        let track = |state| solid(&theme.switch.track(state).fill);
        let over_track = |state| {
            let knob = solid(&theme.switch.thumb(state).fill)?;
            Some(knob.composite_over(track(state)?))
        };
        for (part, got, want) in [
            ("groove", solid(&theme.slider.track(none).fill), groove),
            ("switch", track(none), switch),
            ("knob", over_track(none), off_knob),
            ("disabled knob", over_track(disabled), disabled_knob),
            (
                "disabled groove",
                solid(&theme.slider.track(disabled).fill),
                groove_off,
            ),
            ("disabled switch", track(disabled), switch_off),
        ] {
            assert!(
                within(got, want, 1),
                "{preset:?} {scheme:?} {part}: {got:?}"
            );
        }
        // On and held, macOS 26's and 27's accent.
        let accented = match (preset, scheme) {
            (Preset::MacosMonterey, _) => continue,
            (_, Scheme::Light) => [0x003a_c8ff, 0x0026_82ff],
            (_, Scheme::Dark) => [0x297e_dbff, 0x68a4_e5ff],
        };
        for (state, want) in [on, on | held].into_iter().zip(accented) {
            let got = track(state);
            assert!(
                within(got, want, 1),
                "{preset:?} {scheme:?} {state:?}: {got:?}"
            );
        }
    }
}

/// Under Increase Contrast the mark of a disabled box and circle, over its
/// fill, is the one read (MAC-60.27). Before, it was the normal level's, on
/// macOS 15 and 27 half as strong.
#[test]
fn increase_contrast_darkens_the_mark_of_a_disabled_box() {
    let off = WidgetState::CHECKED | WidgetState::DISABLED;
    for ((preset, scheme), want) in every_scheme().into_iter().zip([
        0x5555_55c0,
        0xffff_ff90,
        0xadbe_eabc,
        0xbed8_f5bc,
        0x0000_00a9,
        0xffff_ff9a,
    ]) {
        let theme = Theme::preset(preset).resolve(&increased(scheme));
        let on_fill = |fill: &Paint, mark: Option<Color>| {
            solid(fill)
                .zip(mark)
                .map(|(fill, mark)| mark.composite_over(fill))
        };
        for got in [
            on_fill(
                &theme.checkbox.indicator(off).fill,
                Some(theme.checkbox.checkmark(off).color),
            ),
            on_fill(
                &theme.radio.indicator(off).fill,
                solid(&theme.radio.dot(off).fill),
            ),
        ] {
            assert!(within(got, want, 2), "{preset:?} {scheme:?}: {got:?}");
        }
    }
}

/// What macOS 26 and 27 paint from the accent under Increase Contrast, the
/// accent read there and its own shades (MAC-CTC-3.5, MAC-57.27, MAC-57.28);
/// on 26 each part that holds it has a line of its own. At the normal
/// level's weights the checked fill would be #003ed7 and #1d77db.
#[test]
fn increase_contrast_mixes_the_accent_by_its_own_weights() {
    for (preset, scheme, [checked, slider, disabled], edge) in [
        (
            Preset::MacosTahoe,
            Scheme::Light,
            [0x003b_caff, 0x0039_c6ff, 0x0036_bd7a],
            Some(0x0000_24ff),
        ),
        (
            Preset::MacosTahoe,
            Scheme::Dark,
            [0x297f_ddff, 0x287b_d7ff, 0x3586_df78],
            Some(0xcfff_ffff),
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Light,
            [0x003a_caff, 0x0039_c6ff, 0x0036_bebe],
            None,
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Dark,
            [0x287f_ddff, 0x287b_d7ff, 0x3585_debc],
            None,
        ),
    ] {
        let at = format!("{preset:?} {scheme:?}");
        let theme = Theme::preset(preset).resolve(&increased(scheme));
        let on = WidgetState::CHECKED;
        let toggle = theme.button.body(ButtonQuery::new(on));
        let held = [
            &toggle,
            &theme.checkbox.indicator(on),
            &theme.radio.indicator(on),
            &theme.segmented_control.segment(WidgetState::SELECTED),
        ];
        for (part, style) in held.into_iter().enumerate() {
            let got = solid(&style.fill);
            assert!(within(got, checked, 1), "{at}, part {part}: {got:?}");
            let line = stroke_color(&style.stroke);
            match edge {
                Some(edge) => assert!(within(line, edge, 1), "{at}, part {part}: {line:?}"),
                None => assert_eq!(line, None, "{at}, part {part}"),
            }
        }
        let filled = solid(&theme.slider.active_track(WidgetState::NONE).fill);
        assert!(within(filled, slider, 1), "{at}: {filled:?}");
        let off = on | WidgetState::DISABLED;
        let got = solid(&theme.button.body(ButtonQuery::new(off)).fill);
        assert!(within(got, disabled, 1), "{at}: {got:?}");
        // The switch as it was read, over the window (MAC-58.50). With the button's mix macOS 27's
        // would be #416ace in light.
        let (window, switch) = match (preset, scheme) {
            (Preset::MacosTahoe, Scheme::Light) => (0xffffff, 0x849e_deff),
            (Preset::MacosTahoe, _) => (0x1b1b1b, 0x284d_77ff),
            (_, Scheme::Light) => (0xffffff, 0x4169_cbff),
            _ => (0x1b1b1b, 0x2e69_aaff),
        };
        let got = solid(&theme.switch.track(off).fill).map(|fill| fill.composite_over(hex(window)));
        assert!(within(got, switch, 1), "{at}: {got:?}");
    }
}

/// An accent the application gives is used at every level, its parts painted
/// by the level's own weights, and nothing measured on the default accent
/// stands beside it, nor the system's reads of its own accent filed under
/// that level (spec §5, "The contrast level").
#[test]
fn increase_contrast_keeps_an_accent_of_the_application_s() {
    let accent = hex(RED);
    for (preset, scheme) in every_scheme() {
        let at = format!("{preset:?} {scheme:?}");
        let ctx = increased(scheme);
        let (colors, reads) = blue_reads(preset, scheme);
        let system = SystemOverrides {
            color_schemes: vec![((scheme, Contrast::Increased), colors)],
            ..SystemOverrides::default()
        };
        let theme = Theme::preset(preset)
            .with_system_overrides(system)
            .with_accent(accent)
            .resolve(&ctx);
        assert_eq!(theme.context.contrast, Contrast::Increased, "{at}");
        assert_eq!(theme.colors.accent.fill, accent, "{at}");
        assert_eq!(theme.colors.selection.background, accent, "{at}");
        assert_eq!(theme.colors.caret, accent, "{at}");
        assert!(!reads.contains(&theme.colors.focus_ring), "{at}");
        for (name, got, want) in accent_fills(preset, scheme, &theme, accent) {
            assert_eq!(got, want, "{at} {name}");
        }
        assert_eq!(
            theme.tag.container(WidgetState::NONE).fill,
            Theme::preset(preset)
                .with_accent(accent)
                .resolve(&ThemeContext::default().with_scheme(scheme))
                .tag
                .container(WidgetState::NONE)
                .fill,
            "{at}"
        );
    }
}

/// Under Increase Contrast macOS 26's panels are nearly opaque and, as macOS
/// 15's, have a stronger line inside their edge and a darker one outside it;
/// macOS 27's line stays the glass's (RUNA-1.1 to RUNA-1.13, MAC-58.6,
/// MAC-58.7, MAC-58.15), all over the application's blur. In the opaque look,
/// Reduce Transparency's, macOS 15 and 26 have fills and lines of their own,
/// and macOS 27's panels are not opaque (MAC-65.15, MAC-65.16, MAC-68.2,
/// MAC-68.3).
#[test]
fn increase_contrast_strengthens_the_panels_edges() {
    for ((preset, scheme), looks) in every_scheme().into_iter().zip([
        // Over the blur and opaque: the menu's, the popover's and the alert's fills, and their
        // lines at the left.
        [
            (
                [0xd8d8_d8c6, 0xd7d7_d7a7, 0xd7d7_d7a7],
                [0xf6f6_f6ed, 0xf5f5_f5e5, 0xf6f6_f6e4],
            ),
            // the popover's the middle of its #fdfdfd to #ededed
            (
                [0xf0f0_f0ff, 0xf5f5_f5ff, 0xe6e6_e6ff],
                [0xfafa_faff, 0xfdfd_fdff, 0xf8f8_f8ff],
            ),
        ],
        [
            (
                [0x2929_29ba, 0x2b2b_2ba2, 0x2b2b_2ba2],
                [0xcccc_ccea, 0xd1d1_d1e3, 0xd2d2_d2e2],
            ),
            (
                [0x1414_14ff, 0x3737_37ff, 0x1414_14ff],
                [0xb8b8_b8ff, 0xc3c3_c3ff, 0xb8b8_b8ff],
            ),
        ],
        [
            (
                [0xf8f8_f8f1, 0xf8f8_f8ef, 0xf7f7_f7ed],
                [0xb6b6_b6ff, 0xb9b9_b9ff, 0xb6b6_b6ff],
            ),
            (
                [0xfefe_feff, 0xfefe_feff, 0xfefe_feff],
                [0xb6b6_b6ff, 0xb8b8_b8ff, 0xb6b6_b6ff],
            ),
        ],
        [
            (
                [0x1515_15f6, 0x1111_11db, 0x0b0b_0bbd],
                [0xf8f8_f8ff, 0xf6f6_f6fe, 0xfafa_fafd],
            ),
            (
                [0x1515_15ff, 0x1515_15ff, 0x1515_15ff],
                [0xf8f8_f8ff, 0xf8f8_f8ff, 0xf8f8_f8ff],
            ),
        ],
        [
            (
                [0xffff_ffb9, 0xffff_ffbc, 0xffff_ffbf],
                [0xfdfd_fdeb, 0xfdfd_fded, 0xfdfd_fded],
            ),
            (
                [0xffff_ffe5, 0xffff_ffe5, 0xffff_ffe5],
                [0xffff_fff7, 0xffff_fff6, 0xffff_fff7],
            ),
        ],
        [
            (
                [0x1e1e_1eec, 0x2020_20e4, 0x2424_24d3],
                [0x4e4e_4ef0, 0x5050_50e9, 0x5656_56dc],
            ),
            (
                [0x1e1e_1eef, 0x1d1d_1df5, 0x1d1d_1df5],
                [0x4d4d_4df2, 0x4b4b_4bf4, 0x4c4c_4cf6],
            ),
        ],
    ]) {
        let at = format!("{preset:?} {scheme:?}");
        let panels = |ctx: &ThemeContext| {
            let theme = Theme::preset(preset).resolve(ctx);
            [
                theme.menu.panel(WidgetState::NONE),
                theme.popover.panel.clone(),
                theme.dialog.panel.clone(),
            ]
        };
        let ctx = increased(scheme);
        let blurred = panels(&ctx.clone().with_backdrop_blur(true));
        for (got, (fills, lines)) in [blurred, panels(&ctx)].iter().zip(looks) {
            for (part, (got, (fill, line))) in
                got.iter().zip(fills.into_iter().zip(lines)).enumerate()
            {
                let [_, side, _] = line_colours(&got.stroke);
                let body = solid(&got.fill).or(got.fill.fallback_color());
                assert!(within(body, fill, 1), "{at}, part {part}: {body:?}");
                assert!(within(side, line, 0), "{at}, part {part}: {side:?}");
            }
        }
    }
}

/// Under Increase Contrast a palette recolours no line that macOS 15 and 26
/// draw stronger then; on macOS 27, which draws no such line, its border is the
/// field's and the toolbar button's as at the normal level. Before, the
/// fields', the panels' and the toolbar button's lines became the palette's
/// border, while the buttons and the boxes kept theirs.
#[test]
fn a_palette_keeps_the_lines_of_increase_contrast() {
    for ((preset, scheme), want) in every_scheme().into_iter().zip([
        // The push button's, the field's, the menu's and the toolbar button's at the left.
        Some([
            Some(0x0000_00a8),
            Some(0x0000_00a6),
            Some(0xfafa_faff),
            None,
        ]),
        Some([
            Some(0xffff_ffa6),
            Some(0xffff_ffcf),
            Some(0xb8b8_b8ff),
            None,
        ]),
        Some([
            Some(0x0000_00d2),
            Some(0x0000_00a7),
            Some(0xb6b6_b6ff),
            Some(0x0d0d_0dff),
        ]),
        Some([
            Some(0xffff_ffd3),
            Some(0xf2f2_f2af),
            Some(0xf8f8_f8ff),
            Some(0xe8e8_e8ff),
        ]),
        None,
        None,
    ]) {
        let at = format!("{preset:?} {scheme:?}");
        let p = distinct_palette(scheme);
        let border = p.border;
        let parts = |theme: &ResolvedTheme| {
            [
                theme.button.body(ButtonQuery::new(WidgetState::NONE)),
                theme.input.field(WidgetState::NONE),
                theme.menu.panel(WidgetState::NONE),
                theme.toolbar.button(WidgetState::NONE),
            ]
            .map(|part| part.stroke)
        };
        let ctx = increased(scheme);
        let plain = parts(&Theme::preset(preset).resolve(&ctx));
        let under = Theme::preset(preset).with_palette(p).resolve(&ctx);
        let separator = solid(&under.menu.separator(WidgetState::NONE).fill);
        let between = match scheme {
            Scheme::Light => 0x0000_00a6,
            Scheme::Dark => 0xffff_ff4c,
        };
        assert!(within(separator, between, 0), "{at}: {separator:?}");
        let lines = parts(&under);
        let Some(want) = want else {
            let [button, field, _, toolbar] = lines.each_ref().map(line_colours);
            assert_eq!(button, [None; 3], "{at}");
            assert_eq!(field, [Some(border); 3], "{at}");
            assert_eq!(toolbar[1], Some(border), "{at}");
            continue;
        };
        assert_eq!(lines, plain, "{at}");
        for (part, (line, want)) in lines.iter().zip(want).enumerate() {
            let Some(want) = want else { continue };
            let [_, side, _] = line_colours(line);
            assert!(within(side, want, 0), "{at}, part {part}: {side:?}");
        }
    }
}

/// The black line outside a panel's edge, the first layer of its shadow, under
/// Increase Contrast: with the shadow under it, it gives the pixels read
/// outside the left and the top edge (RUNA-1.2, RUNA-1.6, RUNA-1.10, RUNA-1.11,
/// RUNA-1.13, MAC-58.7, MAC-58.15). Before, macOS 15's dark alert had 0.67,
/// whose pixels are #000000c8 and #000000b5 where #000000ce and #000000be were
/// read, and macOS 27's dark popover 0.11, #0000003c where #0000006b was. With
/// Reduce Transparency on it is the same (MAC-65.16, MAC-68.3) but round macOS
/// 27's popover, where it is the menu's, 0.23 and 0.25 with the shadow.
#[test]
fn increase_contrast_darkens_the_line_outside_a_panel() {
    for ((preset, scheme), lines) in every_scheme().into_iter().zip([
        // The menu's, the popover's and the alert's.
        [0.70, 0.70, 0.70],
        [0.69, 0.69, 0.71],
        [0.69, 0.70, 0.67],
        [0.69, 0.70, 0.67],
        [0.12, 0.20, 0.12],
        [0.12, 0.32, 0.12],
    ]) {
        let at = format!("{preset:?} {scheme:?}");
        let shadows = |ctx: &ThemeContext| {
            let theme = Theme::preset(preset).resolve(ctx);
            [
                layers(&theme.menu.panel(WidgetState::NONE)),
                layers(&theme.popover.panel),
                layers(&theme.dialog.panel),
            ]
        };
        let normal = shadows(&ThemeContext::default().with_scheme(scheme));
        let with_lines = |lines: [f32; 3]| {
            let mut want = normal.clone();
            for (layers, line) in want.iter_mut().zip(lines) {
                if let Some([.., alpha]) = layers.first_mut() {
                    *alpha = line;
                }
            }
            want
        };
        let ctx = increased(scheme);
        let blurred = ctx.clone().with_backdrop_blur(true);
        assert_eq!(shadows(&blurred), with_lines(lines), "{at}");
        let [menu, popover, dialog] = lines;
        let popover = match preset {
            Preset::MacosGoldenGate => menu,
            _ => popover,
        };
        let want = with_lines([menu, popover, dialog]);
        assert_eq!(shadows(&ctx), want, "{at}");
        let opaque = blurred.with_reduced_transparency(true);
        assert_eq!(shadows(&opaque), want, "{at}");
    }
}

/// "Show borders" gives every control of macOS 27 a line, over a grey fill of
/// black or of white, over the accent's the fill moved by 0x20, under Increase
/// Contrast stronger ones (measured/macos-rows.md MAC-65.2 to MAC-65.8), and
/// changes no fill and no text; macOS 26 has no such switch.
#[test]
fn show_borders_gives_every_control_of_macos_27_a_line() {
    const NONE: WidgetState = WidgetState::NONE;
    const ON: WidgetState = WidgetState::CHECKED;
    const HELD: WidgetState = WidgetState::PRESSED;
    const DISABLED: WidgetState = WidgetState::DISABLED;
    let parts = |theme: &ResolvedTheme| {
        [
            (
                "push button",
                theme.button.body(ButtonQuery::new(NONE)).clone(),
            ),
            ("pop-up button", theme.combo_box.field(NONE)),
            ("disabled", theme.button.body(ButtonQuery::new(DISABLED))),
            ("segments", theme.segmented_control.track(NONE)),
            ("field", theme.input.field(NONE)),
            ("box", theme.checkbox.indicator(NONE)),
            ("switch", theme.switch.track(NONE)),
            ("groove", theme.slider.track(NONE)),
            ("held", theme.button.body(ButtonQuery::new(HELD))),
            ("box on", theme.checkbox.indicator(ON)),
            ("switch on", theme.switch.track(ON)),
            ("filled groove", theme.slider.active_track(NONE)),
            ("default button", theme.button.body(ButtonQuery::primary())),
            (
                "default button, held",
                theme.button.body(ButtonQuery::primary().state(HELD)),
            ),
            (
                "segment",
                theme.segmented_control.segment(WidgetState::SELECTED),
            ),
            ("disabled box on", theme.checkbox.indicator(ON | DISABLED)),
            ("disabled switch on", theme.switch.track(ON | DISABLED)),
            (
                "disabled segment",
                theme
                    .segmented_control
                    .segment(WidgetState::SELECTED | DISABLED),
            ),
        ]
    };
    for (scheme, contrast, want) in [
        (
            Scheme::Light,
            Contrast::Normal,
            [
                0x0000_0033,
                0x0000_0033,
                0x0000_001a,
                0x0000_0033,
                0x0000_0033,
                0x0000_0038,
                0x0000_0036,
                0x0000_0036,
                0x0000_004a,
                0x0058_d9ff,
                0x0059_d9ff,
                0x0057_d9ff,
                0x005a_dfff,
                0x004e_c6ff,
                0x003d_b6ff,
                0x0000_0021,
                0x005b_d7b3,
                0x002b_97d1,
            ],
        ),
        (
            Scheme::Dark,
            Contrast::Normal,
            [
                0xffff_ff33,
                0xffff_ff33,
                0xffff_ff1a,
                0xffff_ff33,
                0xffff_ff2b,
                0xffff_ff38,
                0xffff_ff36,
                0xffff_ff36,
                0xffff_ff4a,
                0x269c_ffff,
                0x2499_ffff,
                0x269d_ffff,
                0x209a_ffff,
                0x39a7_ffff,
                0x40ad_ffff,
                0xffff_ff22,
                0x2191_ffb3,
                0x56b9_ffd1,
            ],
        ),
        (
            Scheme::Light,
            Contrast::Increased,
            [
                0x0000_00d2,
                0x0000_00d2,
                0x0000_006a,
                0x0000_00d2,
                0x0000_00cc,
                0x0000_00f9,
                0x0000_00ee,
                0x0000_00f0,
                0x0000_00ff,
                0x0000_28ff,
                0x0000_2dff,
                0x0000_24ff,
                0x0000_37ff,
                0x0000_00ff,
                0x0000_00ff,
                0x0000_008d,
                0x0000_44dc,
                0x0000_00ff,
            ],
        ),
        (
            Scheme::Dark,
            Contrast::Increased,
            [
                0xffff_ffd3,
                0xffff_ffd3,
                0xffff_ff6a,
                0xffff_ffd3,
                0xffff_ffbf,
                0xffff_ffec,
                0xffff_ffe1,
                0xffff_ffe4,
                0xffff_ffff,
                0xcaff_ffff,
                0xc3ff_ffff,
                0xceff_ffff,
                0xbdff_ffff,
                0xffff_ffff,
                0xffff_ffff,
                0xffff_ff87,
                0x93da_ffc8,
                0xffff_ffff,
            ],
        ),
    ] {
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_contrast(contrast);
        let [plain, shown] = [false, true].map(|on| {
            Theme::preset(Preset::MacosGoldenGate)
                .resolve(&ctx.clone().with_backdrop_blur(true).with_button_shapes(on))
        });
        for (((name, plain), (_, shown)), want) in
            parts(&plain).into_iter().zip(parts(&shown)).zip(want)
        {
            let at = format!("{name} {scheme:?} {contrast:?}");
            assert_eq!(plain.fill, shown.fill, "{at}");
            let [_, side, _] = line_colours(&shown.stroke);
            // the chosen segment's line moves the two channels read by 58 and 67, stated as 62; the
            // dark switch's moves green by 28 where the rule has 32; the disabled chosen segment's
            // moves its channels by others still, and so do the lines on the darker accent; the
            // dark switch's that is off is macOS 26's reading there, #f3f3f3e2 (limits.md)
            let levels = match (name, contrast) {
                ("segment", Contrast::Normal) => 6,
                ("disabled segment", Contrast::Normal) => 16,
                ("switch on", Contrast::Normal) => 4,
                ("switch on", _) => 13,
                ("switch", Contrast::Increased) => 12,
                ("disabled switch on", Contrast::Increased) => 6,
                ("box on", Contrast::Increased) => 5,
                ("filled groove", Contrast::Increased) => 4,
                _ => 2,
            };
            assert!(within(side, want, levels), "{at}: {side:?}");
        }
        assert_eq!(plain.typography, shown.typography, "{scheme:?}");
    }
    for (preset, scheme) in every_scheme() {
        let shown = [false, true].map(|on| {
            let ctx = increased(scheme).with_button_shapes(on);
            parts(&Theme::preset(preset).resolve(&ctx)).map(|(_, part)| part)
        });
        if preset != Preset::MacosGoldenGate {
            assert_eq!(shown[0], shown[1], "{preset:?} {scheme:?}");
        }
    }
}

/// "Show borders" gives a tool button of macOS 27 and its panels the lines
/// read at their left edge, without and with Increase Contrast
/// (measured/macos-rows.md MAC-65.6, MAC-65.8 to MAC-65.10), and with both the
/// black outside a panel is macOS 26's: with what the shadow adds to it, which
/// the black read with Increase Contrast alone gives (MAC-58.7, MAC-58.15).
#[test]
fn show_borders_gives_macos_27_s_tool_button_and_panels_their_lines() {
    const ON: WidgetState = WidgetState::CHECKED;
    let panels = |theme: &ResolvedTheme| {
        [
            theme.menu.panel(WidgetState::NONE),
            theme.popover.panel.clone(),
            theme.dialog.panel.clone(),
            theme.tooltip.panel.clone(),
        ]
    };
    for (scheme, contrast, buttons, lines) in [
        (
            Scheme::Light,
            Contrast::Normal,
            [0xcbca_cbff, 0xcecd_ceff, 0x006d_eaff],
            [0xecec_ece3, 0xeeee_eee2, 0xecec_ece4, 0xf6f6_f6f7],
        ),
        (
            Scheme::Dark,
            Contrast::Normal,
            [0x8484_84ff, 0x7a7a_7aff, 0x3aac_f8ff],
            [0xc2c2_c2b8, 0xa8a8_a8d0, 0xacac_accf, 0x5858_58da],
        ),
        (
            Scheme::Light,
            Contrast::Increased,
            [0x0d0d_0dff, 0x0000_00ff, 0x0007_9aff],
            [0xb6b6_b6ff, 0xb9b9_b9ff, 0xb6b6_b6ff, 0xf6f6_f6f7],
        ),
        (
            Scheme::Dark,
            Contrast::Increased,
            [0xe9e9_e9ff, 0xffff_ffff, 0xa1f8_feff],
            [0xf9f9_f9ff, 0xf7f7_f7ff, 0xf9f9_f9ff, 0xc8c8_c8f1],
        ),
    ] {
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_contrast(contrast)
            .with_backdrop_blur(true);
        let [plain, shown] = [false, true].map(|on| {
            Theme::preset(Preset::MacosGoldenGate).resolve(&ctx.clone().with_button_shapes(on))
        });
        let at = format!("{scheme:?} {contrast:?}");
        for ((state, want), levels) in [WidgetState::NONE, WidgetState::PRESSED, ON]
            .into_iter()
            .zip(buttons)
            .zip([0, 10, 8])
        {
            let [_, side, _] = line_colours(&shown.toolbar.button(state).stroke);
            assert!(within(side, want, levels), "{at} {state:?}: {side:?}");
        }
        // The black outside at the left: with Increase Contrast alone, then with both.
        let outside = match scheme {
            Scheme::Light => [
                (58.0 / 255.0, 0.72),
                (75.0 / 255.0, 0.72),
                (75.0 / 255.0, 0.72),
                (0.20, 0.45),
            ],
            Scheme::Dark => [
                (64.0 / 255.0, 0.72),
                (107.0 / 255.0, 0.72),
                (107.0 / 255.0, 0.72),
                (0.22, 0.46),
            ],
        };
        let parts = panels(&plain).into_iter().zip(panels(&shown));
        for (part, (((plain, shown), line), (alone, both))) in
            parts.zip(lines).zip(outside).enumerate()
        {
            assert_eq!(plain.fill, shown.fill, "{at}, part {part}");
            let [_, side, _] = line_colours(&shown.stroke);
            assert!(within(side, line, 0), "{at}, part {part}: {side:?}");
            if contrast == Contrast::Normal {
                continue;
            }
            let [before, after] =
                [&plain, &shown].map(|panel| layers(panel).first().map(|[.., alpha]| *alpha));
            let got = before
                .zip(after)
                .map(|(before, after)| 1.0 - (1.0 - after) * (1.0 - alone) / (1.0 - before));
            assert!(
                got.is_some_and(|got: f32| (got - both).abs() < 0.01),
                "{at}, part {part}: {got:?}"
            );
        }
    }
}

/// "Show toolbar button shapes" draws macOS 15's button the line inside its
/// edge that a titled one has without it, and nothing in macOS 26's
/// (measured/macos-rows.md MAC-54.2, MAC-54.3); "Show borders" of macOS 27
/// gives its button a stronger line (MAC-65.6).
#[test]
fn the_shapes_of_toolbar_buttons_outline_macos_15_s() {
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let [plain, shapes] = [false, true].map(|on| {
            Theme::preset(preset)
                .resolve(&ctx.clone().with_button_shapes(on))
                .toolbar
                .button(WidgetState::NONE)
                .stroke
        });
        let line = |line: u32| Stroke::uniform_aligned(1.0, hex(line), StrokeAlign::Outside);
        let want = match (preset, scheme) {
            (Preset::MacosMonterey, Scheme::Light) => line(0xdfdfdf),
            (Preset::MacosMonterey, Scheme::Dark) => line(0x414141),
            (Preset::MacosTahoe, _) => plain,
            (_, Scheme::Light) => {
                assert!(within(line_colours(&shapes)[1], 0xcbca_cbff, 0));
                continue;
            }
            (_, Scheme::Dark) => {
                assert!(within(line_colours(&shapes)[1], 0x8484_84ff, 0));
                continue;
            }
        };
        assert_eq!(shapes, want, "{preset:?} {scheme:?}");
    }
}

/// An accent outside sRGB, as a Display P3 one is, keeps what the selection,
/// the focus ring and macOS 26's pressed toolbar button paint from it outside
/// sRGB too, no further out than the accent: its channels are 300, 100 and -20
/// of 255 here. Clamped to sRGB, each was a duller red than the accent's own.
#[test]
fn an_accent_outside_srgb_keeps_its_gamut() {
    let accent = Color::rgb(300.0 / 255.0, 100.0 / 255.0, -20.0 / 255.0);
    let theme = Theme::preset(Preset::MacosTahoe)
        .with_accent(accent)
        .resolve(&ThemeContext::light());
    let held = WidgetState::CHECKED | WidgetState::PRESSED;
    for (part, got, want) in [
        (
            "selection",
            Some(theme.colors.selection.background),
            [267.0, 79.0, -20.0],
        ),
        (
            "focus ring",
            Some(theme.colors.focus_ring),
            [292.0, 80.0, -20.0],
        ),
        (
            "toolbar button",
            solid(&theme.toolbar.button(held).fill),
            [275.0, 75.0, -20.0],
        ),
    ] {
        let near = got.is_some_and(|got| {
            let channels = [got.r, got.g, got.b].map(|v| v * 255.0);
            channels
                .iter()
                .zip(want)
                .all(|(v, want)| (v - want).abs() < 0.1)
        });
        assert!(near, "{part}: {got:?}");
    }
}

/// The text on an accent the application gives is white to a contrast of 3
/// and black below it (spec §5, "Accent and gradients"); the system's own
/// accent keeps AppKit's white, yellow too. White on yellow has a contrast
/// of 1.6.
#[test]
fn the_text_on_an_explicit_accent_is_readable() {
    let (white, black) = (hex(0xffffff), hex(0x000000));
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        for (accent, text) in [
            (0x007aff, white),
            (0xe0383e, white),
            (0xf74f9e, white),
            (0xffc726, black),
            (0xf7821b, black),
            (0x62ba46, black),
        ] {
            let theme = Theme::preset(preset).with_accent(hex(accent)).resolve(&ctx);
            assert_eq!(theme.colors.accent.foreground, text, "{accent:06x}");
            for (name, got) in on_accent(preset, scheme, &theme) {
                assert_eq!(got, Some(text), "{preset:?} {scheme:?} {accent:06x} {name}");
            }
            let row = theme.menu.item_label(WidgetState::HOVER).color;
            assert_eq!(row, text, "{preset:?} {scheme:?} {accent:06x}");
        }
        let system = SystemOverrides {
            color_schemes: vec![(
                (scheme, Contrast::Normal),
                OsColors {
                    accent: Some(hex(0xffc600)),
                    ..OsColors::default()
                },
            )],
            ..SystemOverrides::default()
        };
        let theme = Theme::preset(preset)
            .with_system_overrides(system)
            .resolve(&ctx);
        assert_eq!(theme.colors.accent.foreground, white, "{preset:?}");
    }
}

/// `macos-tahoe`'s pressed checked toggle mixes the accent in force with
/// black (light) or white (dark) by 0.12, its disabled checked toggle by
/// 0.04 at alpha 0x70, which give each reading of the parked facts, under
/// the default and the red accent, within the facts' own tolerance (2 levels pressed, 3 disabled; os-probe run 41006842699,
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
    let pressed = ButtonQuery::new(WidgetState::CHECKED | WidgetState::PRESSED);
    let disabled = ButtonQuery::new(WidgetState::CHECKED | WidgetState::DISABLED);
    for (scheme, accent, pressed_reading, disabled_reading) in readings {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(Preset::MacosTahoe)
            .with_accent(hex(accent))
            .resolve(&ctx);
        let body = theme.button.body(pressed);
        assert!(
            within(solid(&body.fill), pressed_reading, 2),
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
            within(solid(&body.fill), disabled_reading, 3),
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
            theme
                .button
                .body(ButtonQuery::primary().state(WidgetState::PRESSED))
                .fill,
            "{scheme:?}"
        );
    }
}

/// The source-list row's pressed fill and the checked toolbar button's
/// hovered one.
fn measured_on_the_default_accent(theme: &ResolvedTheme) -> [Option<Color>; 2] {
    let hovered = WidgetState::CHECKED | WidgetState::HOVER;
    [
        solid(&theme.sidebar.item(WidgetState::PRESSED).fill),
        solid(&theme.toolbar.button(hovered).fill),
    ]
}

/// The fills `macos-tahoe` measured on the default accent and no capture
/// shows under another (the pressed source-list row's, the hovered checked
/// toolbar button's) stand under that accent, given explicitly or by a
/// palette, but that a palette's row is in its selection's fill, and drop
/// under another, given either way ([`lay_accent_over`]): the toolbar button
/// then keeps its fill, the row takes the selection's.
#[test]
fn the_fills_measured_on_the_default_accent_drop_under_another() {
    let pressed = measured_on_the_default_accent;
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let c = constants(Preset::MacosTahoe, scheme);
        let measured = [c.sidebar_selected, c.toolbar_checked_hover];
        assert!(measured.iter().all(Option::is_some), "{scheme:?}");
        let preset = || Theme::preset(Preset::MacosTahoe);
        let default_palette = Palette {
            accent: c.accent,
            ..distinct_palette(scheme)
        };
        let of_palette = [Some(default_palette.selection_bg), c.toolbar_checked_hover];
        for (how, expected, theme) in [
            ("alone", measured, preset().resolve(&ctx)),
            (
                "explicit",
                measured,
                preset().with_accent(c.accent).resolve(&ctx),
            ),
            (
                "palette",
                of_palette,
                preset().with_palette(default_palette).resolve(&ctx),
            ),
        ] {
            assert_eq!(pressed(&theme), expected, "{scheme:?} {how}");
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
                    solid(&theme.sidebar.item(WidgetState::SELECTED).fill),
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
/// given explicitly or by a palette; on macos-monterey and macos-golden-gate,
/// off the accent, the measured fill and label stand under every accent; a
/// palette's are `a_palette_letters_the_menu_the_tabs_and_the_destructive_button`'s.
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
                for (how, other) in [("alone", &alone), ("explicit", &red)] {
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

/// The disabled checked box and circle of macOS 26 take the checked button's
/// disabled fill, the accent's mix at alpha 0x70; macOS 15's hold no accent
/// (MAC-50.4).
#[test]
fn the_disabled_checked_box_follows_the_accent_on_tahoe_alone() -> TestResult {
    let checked_disabled = WidgetState::CHECKED | WidgetState::DISABLED;
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let off_accent: u32 = match scheme {
            Scheme::Light => 0xffff_ff80,
            Scheme::Dark => 0xffff_ff21,
        };
        let tahoe_red = Theme::preset(Preset::MacosTahoe)
            .with_accent(hex(RED))
            .resolve(&ctx);
        let monterey_red = Theme::preset(Preset::MacosMonterey)
            .with_accent(hex(RED))
            .resolve(&ctx);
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
            let fill = solid(&indicator.fill).map(Color::to_srgb8);
            assert_eq!(fill, Some(off_accent.to_be_bytes()), "{scheme:?}");
        }
    }
    Ok(())
}

/// The same fills under a system accent ([`lay_system_over`]): a system that
/// reads the preset's own accent keeps them, one that reads another accent
/// drops them, so the toolbar button keeps its fill and the row takes the
/// selection's.
#[test]
fn the_fills_measured_on_the_default_accent_drop_under_a_system_accent() {
    let pressed = measured_on_the_default_accent;
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let c = constants(Preset::MacosTahoe, scheme);
        let measured = [c.sidebar_selected, c.toolbar_checked_hover];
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
                solid(&other.sidebar.item(WidgetState::SELECTED).fill),
                solid(&other.toolbar.button(WidgetState::CHECKED).fill),
            ],
            "{scheme:?} another accent"
        );
        assert_ne!(pressed(&other), measured, "{scheme:?} another accent");
    }
}

/// The single-line text field states its own focus ring, 4 px wide from
/// 2 px (monterey) or 1 px (the others) inside its frame, shown on any focus (the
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

/// A control's ring goes round one part of it, whose own it is: the box, the
/// circle, the track, the knob, the segment, 3 past its edge, and nothing
/// goes round the row that holds the box and the label (F2F-3.1, F2F-3.2).
/// Without the part's own a check box and a radio button, whose rows state
/// none, had no ring at all.
#[test]
fn the_ring_goes_round_the_part_app_kit_draws_it_round() {
    for (preset, theme) in every_theme() {
        let none = WidgetState::NONE;
        for (part, style) in [
            ("check box", theme.checkbox.indicator(none)),
            ("radio button", theme.radio.indicator(none)),
            ("switch", theme.switch.track(none)),
            ("slider", theme.slider.thumb(none)),
            ("segment", theme.segmented_control.segment(none)),
        ] {
            let ring = style.focus.as_deref();
            assert_eq!(ring, Some(&theme.focus_ring), "{preset:?}, {part}");
            assert!(
                style.stated.contains(PartStated::FOCUS),
                "{preset:?}, {part}"
            );
        }
        assert_eq!(theme.focus_ring.kind, FocusKind::Ring, "{preset:?}");
        assert_eq!(
            theme.focus_ring.stroke,
            Stroke::uniform(4.0, theme.colors.focus_ring),
            "{preset:?}"
        );
        for row in [theme.checkbox.container(none), theme.radio.container(none)] {
            assert_eq!(row.focus, None, "{preset:?}");
            assert!(row.stated.contains(PartStated::FOCUS), "{preset:?}");
        }
    }
}

/// A selected row of a list or a table in a view without the focus is drawn
/// unemphasized (platform-facts.md (§2.1.3), `selection_inactive_background`
/// and `selection_inactive_text_color`): its highlight and label take the
/// unfocused selection's pair, hovered too, while the focused view's
/// selection keeps the emphasized pair.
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
        // Disabled, a list dims nothing and its chosen row is such a row too (MAC-62.6, MAC-66.8).
        let disabled = ListQuery::new(unfocused.union(WidgetState::DISABLED));
        assert_eq!(
            theme.list.item_label(disabled).color,
            text,
            "{preset:?} {scheme:?}"
        );
        let chosen = ListQuery::new(WidgetState::SELECTED | WidgetState::DISABLED);
        let other = ListQuery::new(WidgetState::DISABLED);
        assert_eq!(solid(&theme.list.highlight(chosen).fill), Some(fill));
        for query in [chosen, other] {
            assert_eq!(theme.list.item_label(query).color, text, "{scheme:?}");
            let icon = theme.list.item_icon(query).color;
            assert_eq!(Some(icon), theme.colors.window.foreground_muted);
        }
    }
}

/// A pressed sidebar row is the source-list row's pressed fill over the
/// material's Reduce Transparency rendering, as the sidebar's own fill, not
/// the reading over the material on the black desktop (os-probe run
/// 45231684209, Reduce Transparency on, `*.pressed.source_list_row` `fill`):
/// #0064e1 / #0059d1 on macOS 15, #0076fb / #1c96ff on macOS 26, the first
/// four of the themes; macOS 27's is drawn as at rest
/// ([`golden_gate_s_held_row_is_as_at_rest`]).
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

/// Up to macOS 26 the press selects a list's row, whose label is then white
/// on the selection's fill (os-probe run 45198750893, `*.pressed.table_row`
/// `label` #ffffff); on macOS 27 the label stays labelColor (MAC-57.22).
/// Without a rule for the press the label would stay dark on the blue, and no
/// connector would know that the state wrote it.
#[test]
fn a_pressed_list_row_s_label_is_the_selection_s_where_the_press_selects() {
    for (preset, theme) in every_theme() {
        let scheme = theme.context.scheme;
        let want = match (preset, scheme) {
            (Preset::MacosGoldenGate, Scheme::Dark) => srgb8(0xffff_ffd8),
            (Preset::MacosGoldenGate, _) => srgb8(0x0000_00d8),
            _ => Color::WHITE,
        };
        for query in [
            ListQuery::new(WidgetState::PRESSED),
            ListQuery::new(WidgetState::PRESSED | WidgetState::HOVER),
        ] {
            let label = theme.list.item_label(query);
            assert_eq!(label.color, want, "{preset:?} {scheme:?}");
            assert!(
                label.from_state.contains(TextStated::COLOR),
                "{preset:?} {scheme:?}"
            );
        }
        // A list dims nothing (MAC-62.6, MAC-66.8).
        let disabled = ListQuery::new(WidgetState::PRESSED | WidgetState::DISABLED);
        let want = theme.colors.window.foreground;
        let label = theme.list.item_label(disabled).color;
        assert_eq!(Some(label), want, "{preset:?} {scheme:?}");
    }
}

/// Every text stands on the baseline AppKit draws it on, and several lines
/// follow with nothing between them (MAC-60.6, MAC-60.7): at 13 pt the line of
/// 16 has its baseline 13 down, so 5 below its middle; macOS 15 sets the texts
/// of its bars one higher, its fields' half a pixel and every token's too.
/// Unstated, each toolkit centres the text by its own rule.
#[test]
fn every_text_stands_on_app_kit_s_baseline() {
    let none = WidgetState::NONE;
    for (preset, theme) in every_theme() {
        let monterey = preset == Preset::MacosMonterey;
        let bar = if monterey { 4.0 } else { 5.0 };
        let text = &theme.typography;
        let input = InputQuery::new(none);
        let field = if monterey { 4.5 } else { 5.0 };
        let heading = if monterey { 5.0 } else { 6.0 };
        let list = ListQuery::new(none);
        let entry = |style: &Option<TextStyle>| style.clone().unwrap_or_default();
        let window_title = theme.window.title(WindowState::default());
        let texts = [
            ("body", text.body.clone(), 5.0),
            ("monospace", text.monospace.clone(), 5.0),
            ("headline", entry(&text.headline), 5.0),
            ("caption", entry(&text.caption), 3.5),
            ("title1", entry(&text.title1), 8.0),
            ("display", entry(&text.display), 9.0),
            ("button", theme.button.label(ButtonQuery::new(none)), 5.0),
            ("row", theme.list.item_label(list), 5.0),
            ("header", theme.list.header_label(list), 4.0),
            ("tooltip", theme.tooltip.text.clone(), 4.0),
            ("field", theme.input.text(input), field),
            ("placeholder", theme.input.placeholder(input), field),
            ("menu item", theme.menu.item_label(none), 5.0),
            ("shortcut", theme.menu.shortcut(none), 5.0),
            ("heading", theme.menu.section_label.clone(), heading),
            ("window title", window_title, bar),
            ("tab", theme.tab.label(none), bar),
            ("segment", theme.segmented_control.label(none), bar),
            ("toolbar button", theme.toolbar.button_label(none), bar),
            ("token", theme.tag.label(none), 4.5),
            ("path item", theme.breadcrumb.item_label(none), 5.0),
        ];
        for (name, style, baseline) in texts {
            assert_eq!(style.centre_baseline, Some(baseline), "{preset:?} {name}");
            assert_eq!(style.line_gap, Some(0.0), "{preset:?} {name}");
        }
    }
}

/// The baselines are the system font's: a system that names another family
/// for its UI font has none of them, nor has a size that was not read.
#[test]
fn a_font_of_another_face_or_size_has_no_baseline_of_app_kit_s() {
    let system = |family: &str, size| SystemOverrides {
        ui_font: Some(OsFont {
            family: Some(Arc::from(family)),
            size: Some(FontSize::Pt(size)),
            ..OsFont::default()
        }),
        ..SystemOverrides::default()
    };
    let ctx = ThemeContext::default();
    for (family, size, baseline) in [
        (".AppleSystemUIFont", 13.0, Some(5.0)),
        ("Avenir Next", 13.0, None),
        (".AppleSystemUIFont", 14.0, None),
    ] {
        let theme = Theme::preset(Preset::MacosTahoe)
            .with_system_overrides(system(family, size))
            .resolve(&ctx);
        let body = &theme.typography.body;
        assert_eq!(body.centre_baseline, baseline, "{family} {size}");
        assert_eq!(body.line_gap, baseline.map(|_| 0.0), "{family} {size}");
        let segment = theme.segmented_control.label(WidgetState::NONE);
        assert_eq!(segment.centre_baseline, baseline, "{family} {size}");
    }
}

/// A column's title is 11 pt in a table whose rows' labels are 13 (MAC-60.8);
/// without the size of its own it would be drawn as large as they are.
#[test]
fn a_column_s_title_is_smaller_than_the_rows_labels() {
    for (preset, theme) in every_theme() {
        let list = ListQuery::new(WidgetState::NONE);
        let header = theme.list.header_label(list);
        assert_eq!(header.size_px, 11.0, "{preset:?}");
        assert_eq!(header.defined_size, Some(FontSize::Pt(11.0)), "{preset:?}");
        assert_eq!(theme.list.item_label(list).size_px, 13.0, "{preset:?}");
    }
}

/// The path control's items and a token are in the system's 13 pt regular font
/// (MAC-60.21): without it a connector keeps its own text style, and with it
/// the item's own colour.
#[test]
fn a_path_s_item_and_a_token_are_in_the_system_font() {
    for (preset, theme) in every_theme() {
        let none = WidgetState::NONE;
        for text in [theme.breadcrumb.item_label(none), theme.tag.label(none)] {
            let font = TextStated::FAMILY | TextStated::SIZE_PX | TextStated::WEIGHT;
            assert!(text.stated.contains(font | TextStated::COLOR), "{preset:?}");
            assert_eq!((text.size_px, text.weight), (13.0, 400), "{preset:?}");
            assert_eq!(text.family, theme.typography.body.family, "{preset:?}");
        }
    }
}

/// A press and a release change a push button, a check box, a radio button and
/// a segment at once (MAC-60.9, MAC-60.10): unstated, a toolkit would fade
/// them in its own time.
#[test]
fn a_press_changes_a_control_at_once() {
    let none = WidgetState::NONE;
    let at_once = Some(Transition {
        duration_ms: 0,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    for (preset, theme) in every_theme() {
        for part in [
            theme.button.body(ButtonQuery::new(none)),
            theme.checkbox.indicator(none),
            theme.radio.indicator(none),
            theme.radio.dot(none),
            theme.segmented_control.segment(none),
        ] {
            assert!(part.stated.contains(PartStated::TRANSITION), "{preset:?}");
            assert_eq!(part.transition, at_once, "{preset:?}");
        }
    }
}

/// The caret is a bar 2 wide that a field no one can edit does not show
/// (MAC-60.11), the ring shows for the keyboard alone (F2F-2.1), and a press
/// outside a context menu closes it and nothing else (F2I-7.1): unstated,
/// each would be the toolkit's own.
#[test]
fn the_caret_the_ring_and_the_context_menu_are_app_kit_s() {
    for (preset, theme) in every_theme() {
        let caret = (theme.caret.width, theme.caret.shape);
        assert_eq!(caret, (Some(2.0), Some(CaretShape::Bar)), "{preset:?}");
        assert_eq!(theme.caret.shown_in_read_only, Some(false), "{preset:?}");
        let trigger = theme.focus_ring.trigger;
        assert_eq!(trigger, Some(FocusTrigger::KeyboardOnly), "{preset:?}");
        let dismissal = theme.layout.context_menu_dismissal;
        let consumed = Some(ContextMenuDismissal::OutsidePressConsumed);
        assert_eq!(dismissal, consumed, "{preset:?}");
    }
}

/// The line under the title bar, key or not (F2W-4.4, MAC-60.12, MAC-58.26,
/// MAC-58.27), stronger under Increase Contrast (MAC-57.31, MAC-60.25), lies
/// in row 31 of the window on macOS 26, the last of the bar's 32, and in the
/// first row below the bar on 15 and 27, rows 28 and 32, so the part is one
/// higher there than the bar; without it the bar would run into the content,
/// both of one colour on macOS 26, and at the bar's own height the line would
/// lie a row too high. A palette's border colours it.
#[test]
fn a_line_lies_under_the_title_bar() {
    let line = |color: Color, align| {
        Stroke::sides(
            StrokeSide::default(),
            StrokeSide::default(),
            StrokeSide {
                width: 1.0,
                paint: Paint::Solid(color),
            },
            StrokeSide::default(),
            align,
        )
    };
    // The line's row, and its colour with an opaque bar, with a translucent one and under Increase
    // Contrast.
    for (preset, scheme, row, [opaque, translucent, increased]) in [
        (
            Preset::MacosMonterey,
            Scheme::Light,
            28.0,
            [0xd0d0d0, 0xc4c4c4, 0x000000],
        ),
        (
            Preset::MacosMonterey,
            Scheme::Dark,
            28.0,
            [0x000000, 0x000000, 0x959595],
        ),
        (
            Preset::MacosTahoe,
            Scheme::Light,
            31.0,
            [0xe6e6e6, 0xe6e6e6, 0xa6a6a6],
        ),
        (
            Preset::MacosTahoe,
            Scheme::Dark,
            31.0,
            [0x232323, 0x232323, 0x5f5f5f],
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Light,
            32.0,
            [0xe5e5e5, 0xe5e5e5, 0x595959],
        ),
        (
            Preset::MacosGoldenGate,
            Scheme::Dark,
            32.0,
            [0x2e2e2e, 0x2b2b2b, 0xafafaf],
        ),
    ] {
        let align = if preset == Preset::MacosTahoe {
            StrokeAlign::Inside
        } else {
            StrokeAlign::Outside
        };
        for (blurred, contrast, color) in [
            (false, Contrast::Normal, opaque),
            (true, Contrast::Normal, translucent),
            (false, Contrast::Increased, increased),
            (true, Contrast::Increased, increased),
        ] {
            for active in [true, false] {
                let mut ctx = ThemeContext::default()
                    .with_scheme(scheme)
                    .with_contrast(contrast);
                ctx.backdrop_blur = blurred;
                ctx.window_active = active;
                let at = format!("{preset:?} {scheme:?} {blurred} {contrast:?} {active}");
                let theme = Theme::preset(preset).resolve(&ctx);
                let bar = theme.window.title_bar(WindowState::default());
                assert_eq!(bar.stroke, line(hex(color), align), "{at}");
                // The line is inside the part, its last row.
                assert_eq!(bar.min_size, [None, Some(row + 1.0)], "{at}");
                assert_eq!(bar.stroke_inset, None, "{at}");
            }
        }
        let p = distinct_palette(scheme);
        let under = Theme::preset(preset)
            .with_palette(p.clone())
            .resolve(&ThemeContext::default().with_scheme(scheme));
        let bar = under.window.title_bar(WindowState::default());
        assert_eq!(bar.stroke, line(p.border, align), "{preset:?} {scheme:?}");
    }
}

/// An alternate row's fill is square (MAC-60.58), unlike the selection's:
/// unstated, a toolkit would give the stripe corners of its own.
#[test]
fn a_stripe_s_ends_are_square() {
    for (preset, theme) in every_theme() {
        let row = theme
            .list
            .row(ListQuery::new(WidgetState::NONE).alternate(true));
        assert!(
            matches!(row.fill, Paint::Solid(fill) if fill.a > 0.0),
            "{preset:?}"
        );
        assert!(row.stated.contains(PartStated::CORNERS), "{preset:?}");
        assert_eq!(row.corners, Corners::NONE, "{preset:?}");
    }
}

/// A list's first row lies 10 below its top, at no room at the sides or below
/// the last (MAC-61.7), and a
/// table's header at its top: with the list's room it stood 10 too low. A side
/// bar's room is left unstated: only a source list's was read, and the part is
/// any side panel's. A source list's row is drawn as a table's selection is,
/// 10 in from the pane's sides, its label 8 inside (MAC-60.14), but 28 high,
/// 32 on macOS 26 and 27 (MAC-61.8): unstated, the rows would fill the pane
/// with square corners.
#[test]
fn a_source_list_s_rows_are_a_table_s() {
    let none = WidgetState::NONE;
    for (preset, theme) in every_theme() {
        let list = ListQuery::new(none);
        let table = theme.list.container(ListVariant::Table);
        for (container, above) in [(theme.list.container(list), 10.0), (table, 0.0)] {
            assert!(container.stated.contains(EVERY_PADDING), "{preset:?}");
            assert_eq!(container.padding, Edges::new(above, 0.0, 0.0, 0.0));
        }
        let pane = theme.sidebar.container(none);
        for side in [
            PartStated::PADDING_TOP,
            PartStated::PADDING_RIGHT,
            PartStated::PADDING_BOTTOM,
            PartStated::PADDING_LEFT,
        ] {
            assert!(!pane.stated.contains(side), "{preset:?}");
        }
        for container in [theme.list.container(list), pane] {
            assert!(container.stated.contains(PartStated::FOCUS), "{preset:?}");
            assert_eq!(container.focus, None, "{preset:?}");
        }
        let item = theme.sidebar.item(none);
        let highlight = theme.list.highlight(list);
        assert_eq!(item.margin, Edges::symmetric(0.0, 10.0), "{preset:?}");
        assert_eq!(item.margin, highlight.margin, "{preset:?}");
        // the radius alone: on macOS 26 the table's is the continuous curve's and the source list's
        // a circle's (fits.md C14, C15)
        let radii = [item.corners.radius, highlight.corners.radius];
        assert_eq!(radii[0], radii[1], "{preset:?}");
        assert_eq!(item.padding, Edges::symmetric(4.0, 8.0), "{preset:?}");
        let height = if preset == Preset::MacosMonterey {
            28.0
        } else {
            32.0
        };
        assert_eq!(item.min_size, [None, Some(height)], "{preset:?}");
        assert!(item.stated.contains(PartStated::FOCUS), "{preset:?}");
        assert_eq!(item.focus, None, "{preset:?}");
        assert_eq!(theme.sidebar.item_gap, Some(0.0), "{preset:?}");
    }
}

/// A menu item's image is in its label's colour, at rest and highlighted
/// (MAC-60.15): unstated, it would keep the toolkit's icon colour on the
/// accent.
#[test]
fn a_menu_item_s_image_is_in_its_label_s_colour() {
    for (preset, theme) in every_theme() {
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::DISABLED] {
            let label = theme.menu.item_label(state).color;
            let icon = theme.menu.icon(state);
            assert_eq!(icon.color, label, "{preset:?} {state:?}");
            assert_eq!(theme.menu.check(state).color, label, "{preset:?} {state:?}");
            assert_eq!(icon.opacity, 1.0, "{preset:?}");
        }
        let shortcut = theme.menu.shortcut(WidgetState::HOVER);
        assert_eq!(shortcut.size_px, 13.0, "{preset:?}");
    }
}

/// A shortcut is white on the highlighted item (MAC-60.22) and a box's title
/// labelColor (MAC-60.23): left out, the shortcut would keep a toolkit's own
/// colour on the accent, and the title its own on the window.
#[test]
fn a_highlighted_shortcut_is_white_and_a_box_s_title_the_label_s_colour() {
    for (preset, scheme, title) in [
        (Preset::MacosMonterey, Scheme::Light, 0x0000_00d8),
        (Preset::MacosMonterey, Scheme::Dark, 0xffff_ffd8),
        (Preset::MacosTahoe, Scheme::Light, 0x0000_00d8),
        (Preset::MacosTahoe, Scheme::Dark, 0xffff_ffd8),
        (Preset::MacosGoldenGate, Scheme::Light, 0x0000_00d8),
        (Preset::MacosGoldenGate, Scheme::Dark, 0xffff_ffd8),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let shortcut = theme.menu.shortcut(WidgetState::HOVER);
        assert!(shortcut.stated.contains(TextStated::COLOR), "{preset:?}");
        assert_eq!(shortcut.color, srgb8(0xffff_ffff), "{preset:?} {scheme:?}");
        let text = theme.group_box.title(WidgetState::NONE);
        assert!(text.stated.contains(TextStated::COLOR), "{preset:?}");
        assert_eq!(text.color, srgb8(title), "{preset:?} {scheme:?}");
    }
}

/// An item at rest shows the panel (MENUS-3.1), and the check box and the
/// radio button of macOS 26 and 27 cast no shadow (platform-facts.md §2.5):
/// left out, a toolkit's own fill and shadow would stay.
#[test]
fn an_item_at_rest_is_the_panel_and_a_check_box_casts_no_shadow() {
    let none = WidgetState::NONE;
    for (preset, theme) in every_theme() {
        for item in [theme.menu.item(none), theme.combo_box.item(none)] {
            let bare = PartStated::FILL | PartStated::STROKE | PartStated::SHADOWS;
            assert!(item.stated.contains(bare), "{preset:?}");
            assert_eq!(item.fill, Paint::None, "{preset:?}");
            assert_eq!((item.stroke, item.shadows), (Stroke::None, None));
        }
        if preset != Preset::MacosMonterey {
            for part in [theme.checkbox.indicator(none), theme.radio.indicator(none)] {
                assert!(part.stated.contains(PartStated::SHADOWS), "{preset:?}");
                assert_eq!(part.shadows, None, "{preset:?}");
            }
        }
    }
}

/// The slider's and the progress bar's ends are round and have no line, the
/// slider's tick marks their own colour (MAC-60.16, MAC-60.17), and an empty
/// progress bar shows its cap (MAC-CTL-9.4): unstated, a toolkit's square bar
/// or its own colour would stay.
#[test]
fn the_bars_end_round_and_the_ticks_have_their_colour() {
    let none = WidgetState::NONE;
    for (preset, scheme, tick) in [
        (Preset::MacosMonterey, Scheme::Light, 0x0000_0026),
        (Preset::MacosMonterey, Scheme::Dark, 0xffff_ff33),
        (Preset::MacosTahoe, Scheme::Light, 0x0000_0042),
        (Preset::MacosTahoe, Scheme::Dark, 0xffff_ff3f),
        (Preset::MacosGoldenGate, Scheme::Light, 0x0000_0042),
        (Preset::MacosGoldenGate, Scheme::Dark, 0xffff_ff3f),
    ] {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let (ends, bar, cap, height) = match preset {
            Preset::MacosMonterey => (Corners::uniform(2.0), 3.0, 6.0, 6.0),
            // the curve of the groove and of its filled part: fits.md C22
            _ => (Corners::continuous(3.0), 4.0, 4.0, 8.0),
        };
        let slider = &theme.slider;
        let groove = slider.track(none);
        assert_eq!(groove.corners, ends, "{preset:?}");
        let filled = slider.active_track(none);
        assert_eq!(filled.corners, ends, "{preset:?}");
        assert_eq!(slider.thumb(none).corners, Corners::pill(), "{preset:?}");
        assert_eq!(
            solid(&slider.tick(none).fill),
            Some(srgb8(tick)),
            "{preset:?} {scheme:?}"
        );
        let fill = theme.progress_bar.fill(none);
        assert_eq!(fill.corners, Corners::uniform(bar), "{preset:?}");
        assert_eq!(fill.min_size, [Some(cap), Some(height)], "{preset:?}");
        assert_eq!(fill.max_size, [None, Some(height)], "{preset:?}");
        for part in [groove, filled, slider.thumb(none), fill] {
            assert!(part.stated.contains(PartStated::STROKE), "{preset:?}");
            assert_eq!(part.stroke, Stroke::None, "{preset:?}");
        }
    }
}

/// The selected tab is the selected segment's shape, macOS 15's shadow with it
/// (MAC-60.19) and macOS 26's curve (fits.md C10, C11); macOS 27's corners are
/// 4, its segment's 6 (MAC-60.48). An
/// unselected one of either has no fill of a segment, no line and no shadow:
/// unstated, a toolkit's frames would part them.
#[test]
fn a_selected_tab_has_the_selected_segment_s_shape() {
    let (none, selected) = (WidgetState::NONE, WidgetState::SELECTED);
    for (preset, theme) in every_theme() {
        let (tab, segment) = (&theme.tab, &theme.segmented_control);
        let [segment_corners, tab_corners] = match preset {
            Preset::MacosMonterey => [Corners::uniform(5.0); 2],
            Preset::MacosTahoe => [Corners::continuous(6.0); 2],
            _ => [Corners::continuous(6.0), Corners::uniform(4.0)],
        };
        assert_eq!(
            segment.segment(selected).corners,
            segment_corners,
            "{preset:?}"
        );
        assert_eq!(tab.tab(selected).corners, tab_corners, "{preset:?}");
        assert!(tab.tab(none).stated.contains(PartStated::CORNERS));
        if preset != Preset::MacosGoldenGate {
            let cast = tab.tab(selected).shadows;
            assert_eq!(cast, segment.segment(selected).shadows, "{preset:?}");
        }
        for part in [tab.tab(none), segment.segment(none)] {
            assert_eq!((part.stroke, part.shadows), (Stroke::None, None));
            assert_eq!(part.margin, Edges::all(0.0), "{preset:?}");
        }
        assert_eq!(segment.segment(none).fill, Paint::None, "{preset:?}");
        assert_eq!(tab.item_gap, Some(0.0), "{preset:?}");
    }
}

/// The selected tab casts a shadow on macOS 15 in light and on macOS 27, there
/// in both schemes, under every accent and under Increase Contrast too, and
/// fades below it from 3 of 255 to nothing in nine rows (MAC-60.19,
/// MAC-60.24). Without its own, macOS 27's raised tab lay flat on its strip.
#[test]
fn a_raised_selected_tab_casts_its_shadow() {
    let selected = WidgetState::SELECTED;
    for (preset, scheme) in every_scheme() {
        let fallen = preset == Preset::MacosGoldenGate
            || (preset == Preset::MacosMonterey && scheme == Scheme::Light);
        let plain = ThemeContext::default().with_scheme(scheme);
        for ctx in [plain, increased(scheme)] {
            let theme = || Theme::preset(preset);
            for theme in [theme(), theme().with_accent(hex(RED))] {
                let tab = theme.resolve(&ctx).tab.tab(selected);
                let at = format!("{preset:?} {scheme:?} {:?}", ctx.contrast);
                assert_eq!(tab.shadows.is_some(), fallen, "{at}");
                if preset == Preset::MacosGoldenGate {
                    let layer = shadow_layer(3.0 / 255.0, 5.0, 0.0, 6.25);
                    assert_eq!(tab.shadows.as_deref(), Some(&[layer][..]), "{at}");
                }
            }
        }
    }
}

/// The popover's arrow is the panel's fill and line run on, and its content
/// fills the panel (MAC-60.18): unstated, the arrow would be the toolkit's
/// colour beside the panel's.
#[test]
fn a_popover_s_arrow_runs_on_from_its_panel() {
    for (preset, theme) in every_theme() {
        let (panel, arrow) = (&theme.popover.panel, &theme.popover.arrow);
        assert_eq!(arrow.fill, panel.fill, "{preset:?}");
        assert_eq!(arrow.stroke, panel.stroke, "{preset:?}");
        let stated = |part: &PartStyle| part.stated.contains(PartStated::STROKE);
        assert_eq!(stated(arrow), stated(panel), "{preset:?}");
        assert_eq!(arrow.shadows, None, "{preset:?}");
        assert!(panel.stated.contains(PartStated::PADDING_TOP));
        assert_eq!(panel.padding, Edges::all(0.0), "{preset:?}");
    }
}

/// The path control and the disclosure group have no frame, the box no shadow
/// and 5 of room round its content (MAC-60.20, macos.md 47 and 96): unstated,
/// a toolkit's card or bar would be drawn.
#[test]
fn a_path_and_a_disclosure_have_no_frame_and_a_box_no_shadow() {
    let none = WidgetState::NONE;
    for (preset, theme) in every_theme() {
        let frameless = PartStated::FILL | PartStated::STROKE | PartStated::SHADOWS;
        for part in [
            theme.breadcrumb.container(none),
            theme.breadcrumb.item(none),
            theme.expander.container(none),
        ] {
            assert!(part.stated.contains(frameless), "{preset:?}");
            assert_eq!(part.fill, Paint::None, "{preset:?}");
            assert_eq!((part.stroke, part.shadows), (Stroke::None, None));
        }
        for part in [theme.card.container(none), theme.group_box.container(none)] {
            assert!(part.stated.contains(PartStated::SHADOWS), "{preset:?}");
            assert_eq!(part.shadows, None, "{preset:?}");
        }
        let room = theme.group_box.container(none).padding;
        assert_eq!(room, Edges::all(5.0), "{preset:?}");
    }
}

/// On macOS 27 nothing of a list's or a sidebar's row changes while it is
/// held down; it is selected after the click (MAC-57.22). Up to macOS 26 the
/// mouse-down selects it (MAC-57.22, MAC-60.3); unstated, a toolkit that
/// selects at the release would keep doing so.
#[test]
fn golden_gate_s_held_row_is_as_at_rest() {
    let (none, pressed) = (WidgetState::NONE, WidgetState::PRESSED);
    for (preset, theme) in every_theme() {
        let golden_gate = preset == Preset::MacosGoldenGate;
        let want = Some(!golden_gate);
        assert_eq!(theme.list.selects_at_press, want, "{preset:?}");
        assert_eq!(theme.sidebar.selects_at_press, want, "{preset:?}");
        if !golden_gate {
            continue;
        }
        let scheme = theme.context.scheme;
        let held = [
            theme.list.highlight(ListQuery::new(pressed)),
            theme.sidebar.item(pressed),
        ];
        for part in held {
            assert_eq!(solid(&part.fill), Some(Color::TRANSPARENT), "{scheme:?}");
            assert!(part.from_state.contains(PartStated::FILL), "{scheme:?}");
        }
        let labels = |state| {
            [
                theme.list.item_label(ListQuery::new(state)),
                theme.sidebar.item_label(state),
            ]
        };
        for (held, rest) in labels(pressed).iter().zip(&labels(none)) {
            assert_eq!(held.color, rest.color, "{scheme:?}");
            assert!(held.from_state.contains(TextStated::COLOR), "{scheme:?}");
        }
        // A selected row that is held keeps the selection.
        let selected = pressed | WidgetState::SELECTED;
        let selection = Some(theme.colors.selection.background);
        let row = theme.list.highlight(ListQuery::new(selected));
        assert_eq!(solid(&row.fill), selection, "{scheme:?}");
        let item = |state| theme.sidebar.item(state).fill;
        assert_eq!(item(selected), item(WidgetState::SELECTED), "{scheme:?}");
    }
}

/// The selected tab of macOS 27 is a raised neutral shape with a line outside
/// it, strong at its two sides and in light faint above and below, its label
/// as the other tabs', under every accent, and a palette's border colours the
/// line where it shows (MAC-57.9, MAC-60.24); macOS 15 and 26 draw none.
#[test]
fn golden_gate_s_selected_tab_is_neutral_with_a_line_round_it() {
    let selected = WidgetState::SELECTED;
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = || Theme::preset(preset);
        let plain = theme().resolve(&ctx);
        if preset != Preset::MacosGoldenGate {
            assert_eq!(plain.tab.tab(selected).stroke, Stroke::None, "{preset:?}");
            continue;
        }
        let sides = |[top, side, bottom]: [Color; 3]| {
            let line = |color| StrokeSide {
                width: 1.0,
                paint: Paint::Solid(color),
            };
            Stroke::sides(
                line(top),
                line(side),
                line(bottom),
                line(side),
                StrokeAlign::Outside,
            )
        };
        let p = distinct_palette(scheme);
        let clear = srgb8(0x0000_0000);
        let (body, edge, recoloured, label) = match scheme {
            Scheme::Light => (
                0xeded_ed90,
                [0x0000_000b, 0x0000_0057, 0x0000_000e],
                Stroke::uniform_aligned(1.0, p.border, StrokeAlign::Outside),
                0x1818_18ec,
            ),
            Scheme::Dark => (
                0x6c6c_6c78,
                [0x0000_0000, 0x0909_0993, 0x0000_0000],
                sides([clear, p.border, clear]),
                0xf3f3_f3eb,
            ),
        };
        let red = theme().with_accent(hex(RED)).resolve(&ctx);
        for theme in [&plain, &red] {
            let tab = theme.tab.tab(selected);
            let fill = solid(&tab.fill);
            assert!(within(fill, body, 0), "{scheme:?} {fill:?}");
            assert_eq!(tab.stroke, sides(edge.map(srgb8)), "{scheme:?}");
            assert_eq!(theme.tab.tab(WidgetState::NONE).stroke, Stroke::None);
            let text = theme.tab.label(selected).color;
            let drawn = fill.map(|fill| text.composite_over(fill));
            assert!(within(drawn, label, 2), "{scheme:?} {drawn:?}");
        }
        let under = theme().with_palette(p).resolve(&ctx);
        assert_eq!(under.tab.tab(selected).stroke, recoloured);
    }
}

/// The toolbar button of macOS 27 has a line outside it, in dark at its sides
/// alone, off the accent, and a palette's border colours it where it shows
/// (MAC-57.17); macOS 15 and 26 draw none.
#[test]
fn golden_gate_s_toolbar_button_has_a_line() {
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let edge = |theme: &ResolvedTheme, state: WidgetState| theme.toolbar.button(state).stroke;
        let plain = Theme::preset(preset).resolve(&ctx);
        if preset != Preset::MacosGoldenGate {
            assert_eq!(edge(&plain, WidgetState::NONE), Stroke::None, "{preset:?}");
            continue;
        }
        let sides = |[top, side, bottom]: [Color; 3]| {
            let line = |color| StrokeSide {
                width: 1.0,
                paint: Paint::Solid(color),
            };
            Stroke::sides(
                line(top),
                line(side),
                line(bottom),
                line(side),
                StrokeAlign::Outside,
            )
        };
        let p = distinct_palette(scheme);
        let clear = srgb8(0x0000_0000);
        let (want, recoloured) = match scheme {
            Scheme::Light => (
                sides([0xededed, 0xc1c1c1, 0xeaeaea].map(hex)),
                Stroke::uniform_aligned(1.0, p.border, StrokeAlign::Outside),
            ),
            Scheme::Dark => (
                sides([clear, hex(0x0d0d0d), clear]),
                sides([clear, p.border, clear]),
            ),
        };
        let under = Theme::preset(preset).with_palette(p.clone()).resolve(&ctx);
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
            assert_eq!(edge(&plain, state), want, "{scheme:?} {state:?}");
            assert_eq!(edge(&under, state), recoloured, "{scheme:?} {state:?}");
        }
        assert_eq!(edge(&plain, WidgetState::CHECKED), Stroke::None);
    }
}

/// The fills macOS 27 was read to draw otherwise than macOS 26 (macos-rows.md,
/// MAC-57 and MAC-58), as they are written there; the disabled slider's as it
/// was read, over the offscreen sheet's #ffffff / #1e1e1e.
#[test]
fn golden_gate_s_fills_are_the_ones_read() {
    let (none, hover) = (WidgetState::NONE, WidgetState::HOVER);
    let (pressed, disabled) = (WidgetState::PRESSED, WidgetState::DISABLED);
    for (column, scheme) in [Scheme::Light, Scheme::Dark].into_iter().enumerate() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(Preset::MacosGoldenGate).resolve(&ctx);
        let bar = &theme.toolbar;
        for (row, got, want) in [
            (
                "MAC-58.42, text field",
                solid(&theme.input.field(none).fill),
                [0xffff_fff9, 0x1717_17f9],
            ),
            (
                "MAC-57.2, text field disabled",
                solid(&theme.input.field(disabled).fill),
                [0xffff_fff9, 0x1717_17f9],
            ),
            (
                "MAC-58.51, slider disabled",
                solid(&theme.slider.active_track(disabled).fill)
                    .zip(solid(&theme.slider.track(disabled).fill))
                    .map(|(fill, groove)| {
                        fill.composite_over(groove)
                            .composite_over(hex(match scheme {
                                Scheme::Light => 0xffffff,
                                Scheme::Dark => 0x1e1e1e,
                            }))
                    }),
                [0xd8d8_d8ff, 0x3c3c_3cff],
            ),
            (
                "MAC-57.7, segment held, the track under it",
                solid(&theme.segmented_control.segment(pressed).fill)
                    .zip(solid(&theme.segmented_control.track(none).fill))
                    .map(|(held, track)| held.composite_over(track)),
                [0x0000_003a, 0xffff_ff3a],
            ),
            (
                "MAC-57.10, tab held",
                solid(&theme.tab.tab(pressed).fill),
                [0x0000_001d, 0xa4a4_a41c],
            ),
            (
                "MAC-57.17, toolbar button",
                solid(&bar.button(none).fill),
                [0xf9f9_f9ff, 0x4040_40ff],
            ),
            (
                "MAC-57.18, toolbar button hovered",
                solid(&bar.button(hover).fill),
                [0xefef_efff, 0x5454_54ff],
            ),
            (
                "MAC-57.18, MAC-67.5, toolbar button held",
                solid(&bar.button(pressed).fill),
                [0xe5e5_e5ff, 0x6565_65ff],
            ),
            (
                "MAC-57.19, toolbar label",
                Some(bar.button_label(none).color),
                [0x0000_00ff, 0xffff_ffff],
            ),
            (
                "MAC-57.19, toolbar label disabled",
                Some(bar.button_label(disabled).color),
                [0xaeae_aeff, 0x7474_74ff],
            ),
            (
                "MAC-57.19, toolbar icon",
                Some(bar.button_icon(none).color),
                [0x0000_00ff, 0xffff_ffff],
            ),
            (
                "MAC-57.19, toolbar icon disabled",
                Some(bar.button_icon(disabled).color),
                [0xadad_adff, 0x7474_74ff],
            ),
            (
                "MAC-57.20, toolbar button switched on, hovered",
                solid(&bar.button(WidgetState::CHECKED | hover).fill),
                [0x0070_f5ff, 0x148e_ffff],
            ),
            (
                "MAC-58.14, menu",
                solid(&theme.menu.panel(none).fill),
                [0xffff_fffa, 0x1414_14ff],
            ),
            (
                "MAC-58.5, alert",
                solid(&theme.dialog.panel.fill),
                [0xffff_fffa, 0x1414_14ff],
            ),
            (
                "MAC-58.5, popover",
                solid(&theme.popover.panel.fill),
                [0xffff_fffa, 0x1414_14ff],
            ),
        ] {
            let want = want[column];
            assert!(within(got, want, 0), "{scheme:?} {row}: {got:?}");
        }
    }
}

/// The sizes macOS 27 was read to have otherwise than macOS 26.
#[test]
fn golden_gate_s_sizes_are_the_ones_read() {
    for (preset, theme) in every_theme() {
        if preset != Preset::MacosGoldenGate {
            continue;
        }
        // MAC-58.40, MAC-58.39.
        let tip = &theme.tooltip.panel;
        assert_eq!(tip.corners, Corners::uniform(5.0));
        assert_eq!((tip.padding.top, tip.padding.bottom), (3.0, 3.0));
        // MAC-58.20, MAC-57.16, MAC-57.8.
        assert_eq!(theme.menu.check_column, Some([5.0, 12.0]));
        assert_eq!(theme.toolbar.item_gap, Some(8.0));
        let tab = theme.tab.tab(WidgetState::NONE).padding;
        assert_eq!((tab.left, tab.right), (14.0, 14.0));
        // MAC-58.52: two rows, in dark #383838 and below it #2e2e2e.
        let (width, line, above) = match theme.context.scheme {
            Scheme::Dark => (1.0, 0x2e2e2e, Some(0x383838)),
            _ => (2.0, 0xe5e5e5, None),
        };
        let header = theme.list.header(ListQuery::new(WidgetState::NONE));
        assert_eq!(
            header.stroke,
            Stroke::sides(
                StrokeSide::default(),
                StrokeSide::default(),
                StrokeSide {
                    width,
                    paint: Paint::Solid(hex(line)),
                },
                StrokeSide::default(),
                StrokeAlign::Inside,
            )
        );
        let row = above.map(|color| ShadowLayer {
            offset_y: -1.0,
            color: hex(color),
            inset: true,
            ..ShadowLayer::default()
        });
        assert_eq!(
            header.shadows.as_deref(),
            row.as_ref().map(std::slice::from_ref)
        );
    }
}

/// Under each accent of System Settings `macos-golden-gate` paints what
/// macOS 27 does, to 2 of 255 in a channel (macos-run-e-accents.toml,
/// `macos-27`, `column`, its middle; MAC-56.2): the default button pressed,
/// the check box on, at rest and pressed, the switch on, at rest, pressed and
/// disabled, and the toolbar button switched on, pressed. The default button,
/// the filled progress bar and the toolbar button switched on are the accent
/// itself, and the disabled check box and circle hold none.
#[test]
fn the_eight_accents_paint_what_macos_27_does() {
    // One row per part, one column per accent.
    let light: [[u32; 8]; 7] = [
        [
            0x8989_89ff,
            0xca32_38ff,
            0xdf75_18ff,
            0xe6b3_22ff,
            0x58a8_3fff,
            0x006e_e6ff,
            0x8637_87ff,
            0xdf47_8eff,
        ],
        [
            0x9494_94ff,
            0xda37_3dff,
            0xf17f_1aff,
            0xf9c2_25ff,
            0x60b5_44ff,
            0x0077_f9ff,
            0x913c_92ff,
            0xf14d_9aff,
        ],
        [
            0x8585_85ff,
            0xc532_37ff,
            0xd973_17ff,
            0xe1af_21ff,
            0x57a3_3dff,
            0x006b_e1ff,
            0x8336_84ff,
            0xd945_8bff,
        ],
        [
            0x9393_93ff,
            0xd837_3dff,
            0xef7e_1aff,
            0xf7c0_25ff,
            0x5fb4_43ff,
            0x0076_f7ff,
            0x903c_91ff,
            0xef4c_99ff,
        ],
        [
            0x8484_84ff,
            0xc332_37ff,
            0xd772_17ff,
            0xdfad_21ff,
            0x56a2_3dff,
            0x006a_dfff,
            0x8236_83ff,
            0xd744_8aff,
        ],
        [
            0x9090_90b3,
            0xd336_3ab4,
            0xeb7d_19b4,
            0xf2bc_25b4,
            0x5daf_42b5,
            0x0074_f3b4,
            0x8d3a_8eb4,
            0xeb4b_96b4,
        ],
        [
            0x8484_84ff,
            0xcc24_2aff,
            0xe36e_07ff,
            0xebb3_12ff,
            0x4ea6_32ff,
            0x0066_ebff,
            0x8129_82ff,
            0xe33b_8aff,
        ],
    ];
    let dark: [[u32; 8]; 7] = [
        [
            0x9797_97ff,
            0xff63_67ff,
            0xf88e_31ff,
            0xffcc_19ff,
            0x71c1_58ff,
            0x1987_ffff,
            0xae61_b0ff,
            0xf860_a7ff,
        ],
        [
            0x8f8f_8fff,
            0xff56_5bff,
            0xf785_20ff,
            0xffc7_06ff,
            0x66bc_4aff,
            0x067d_ffff,
            0xa754_a9ff,
            0xf753_a0ff,
        ],
        [
            0x9a9a_9aff,
            0xff67_6bff,
            0xf891_36ff,
            0xffcc_1eff,
            0x75c3_5cff,
            0x1e8a_ffff,
            0xb065_b1ff,
            0xf864_a9ff,
        ],
        [
            0x8d8d_8dff,
            0xfc55_5aff,
            0xf483_20ff,
            0xfcc5_06ff,
            0x65ba_49ff,
            0x067c_fcff,
            0xa553_a7ff,
            0xf452_9eff,
        ],
        [
            0x9898_98ff,
            0xfc66_6aff,
            0xf58f_35ff,
            0xfcca_1eff,
            0x74c1_5bff,
            0x1e88_fcff,
            0xae64_afff,
            0xf563_a7ff,
        ],
        [
            0x8e8e_8eb5,
            0xfb58_5cb5,
            0xf385_25b4,
            0xfbc4_0bb5,
            0x67b9_4cb5,
            0x0b7d_fbb5,
            0xa756_a8b5,
            0xf256_9fb5,
        ],
        [
            0xa0a0_a0ff,
            0xff66_6bff,
            0xff96_2fff,
            0xffda_14ff,
            0x76ce_5aff,
            0x148e_ffff,
            0xb964_bbff,
            0xff63_b2ff,
        ],
    ];
    let (checked, pressed) = (WidgetState::CHECKED, WidgetState::PRESSED);
    let disabled = WidgetState::DISABLED;
    for (scheme, readings, off) in [
        (Scheme::Light, light, 0x0000_0013),
        (Scheme::Dark, dark, 0xffff_ff13),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        for (column, accent) in system_accents(scheme).into_iter().enumerate() {
            let theme = Theme::preset(Preset::MacosGoldenGate)
                .with_accent(hex(accent))
                .resolve(&ctx);
            let button = |state| theme.button.body(ButtonQuery::primary().state(state)).fill;
            let check = |state: WidgetState| theme.checkbox.indicator(state).fill;
            let track = |state: WidgetState| theme.switch.track(state).fill;
            let on = |state: WidgetState| theme.toolbar.button(checked | state).fill;
            let drawn = [
                button(pressed),
                check(checked),
                check(checked | pressed),
                track(checked),
                track(checked | pressed),
                track(checked | disabled),
                on(pressed),
            ];
            for (part, (got, row)) in drawn.iter().zip(&readings).enumerate() {
                let want = row[column];
                assert!(
                    within(solid(got), want, 2),
                    "{scheme:?} {accent:06x}, row {part}: {got:?} against {want:08x}"
                );
            }
            for whole in [
                button(WidgetState::NONE),
                theme.progress_bar.fill(WidgetState::NONE).fill,
                on(WidgetState::NONE),
            ] {
                assert_eq!(solid(&whole), Some(hex(accent)), "{scheme:?}");
            }
            for unaccented in [
                check(checked | disabled),
                theme.radio.indicator(checked | disabled).fill,
            ] {
                let got = solid(&unaccented);
                assert!(within(got, off, 0), "{scheme:?} {accent:06x}: {got:?}");
            }
        }
    }
}

/// A push button's image is in its label's colour in every look, in a box of
/// 16; macOS 15 has it nearer to the body's edge than a title and further
/// from the title than the others (MAC-61.1). A rule for the label alone
/// would leave the image in another colour.
#[test]
fn a_push_button_s_image_is_in_its_label_s_colour() {
    for (preset, theme) in every_theme() {
        let button = &theme.button;
        for variant in [
            ButtonVariant::Standard,
            ButtonVariant::Primary,
            ButtonVariant::Destructive,
            ButtonVariant::Flat,
        ] {
            for bits in 0..16_u8 {
                let state = [
                    WidgetState::HOVER,
                    WidgetState::PRESSED,
                    WidgetState::CHECKED,
                    WidgetState::DISABLED,
                ]
                .into_iter()
                .enumerate()
                .filter(|(bit, _)| bits & (1 << bit) != 0)
                .fold(WidgetState::NONE, |all, (_, flag)| all | flag);
                let query = ButtonQuery::from(variant).state(state);
                let (icon, label) = (button.icon(query), button.label(query));
                let at = format!("{preset:?} {:?} {query:?}", theme.context.scheme);
                assert_eq!(icon.stated, IconStated::SIZE | IconStated::COLOR, "{at}");
                assert_eq!((icon.color, icon.size), (label.color, 16.0), "{at}");
                let written = label.from_state.contains(TextStated::COLOR);
                assert_eq!(icon.from_state.contains(IconStated::COLOR), written, "{at}");
            }
        }
        let padding = button.body(ButtonQuery::new(WidgetState::NONE)).padding;
        let rooms = (padding.left, button.icon_inset, button.icon_text_gap);
        let want = match preset {
            Preset::MacosMonterey => (10.0, Some(8.0), 4.0),
            _ => (12.0, None, 2.0),
        };
        assert_eq!(rooms, want, "{preset:?}");
    }
}

/// A source list's rows at rest and chosen, with the focus and without, and
/// the heading over a group of them (MAC-61.8, MAC-61.10). Without the rule
/// for a list without the focus the row kept the selection's blue there.
#[test]
fn a_source_list_s_rows_are_the_ones_read() {
    let selected = WidgetState::SELECTED;
    let unfocused = selected | WidgetState::UNFOCUSED_VIEW;
    // the chosen row's fill, then without the focus its fill, its text and its icon, the icon at
    // rest and the heading
    let read = [
        [
            0x0064_e1ff_u32,
            0xdddd_ddff,
            0x4242_42ff,
            0x006d_f2ff,
            0x0a7a_ffff,
            0xb6b6_b6ff,
        ],
        [
            0x0059_d1ff,
            0x5151_51ff,
            0xeeee_eeff,
            0x27a1_ffff,
            0x1a94_ffff,
            0x7979_79ff,
        ],
        [
            0x0076_fbff,
            0xecec_ecff,
            0x0070_f5ff,
            0x0066_ebff,
            0x1919_19ff,
            0x7777_77ff,
        ],
        [
            0x1c96_ffff,
            0x4545_45ff,
            0x007a_ffff,
            0x229d_ffff,
            0xf5f5_f5ff,
            0xb4b4_b4ff,
        ],
        [
            0x0070_f5ff,
            0xdfdf_dfff,
            0x0000_00ff,
            0x0068_eaff,
            0x006e_f2ff,
            0x7777_77ff,
        ],
        [
            0x007a_ffff,
            0x5454_54ff,
            0xffff_ffff,
            0x33ad_ffff,
            0x229c_ffff,
            0xb4b4_b4ff,
        ],
    ];
    for ((preset, scheme), read) in every_scheme().into_iter().zip(read) {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let sidebar = &theme.sidebar;
        let heading = sidebar.section_header(WidgetState::NONE);
        let drawn = [
            solid(&sidebar.item(selected).fill),
            solid(&sidebar.item(unfocused).fill),
            Some(sidebar.item_label(unfocused).color),
            Some(sidebar.item_icon(unfocused).color),
            Some(sidebar.item_icon(WidgetState::NONE).color),
            Some(heading.color),
        ];
        assert_eq!(
            drawn,
            read.map(|rgba| Some(srgb8(rgba))),
            "{preset:?} {scheme:?}"
        );
        assert_eq!(sidebar.item_icon(selected).color, Color::WHITE);
        assert_eq!(sidebar.item_label(selected).color, Color::WHITE);
        assert_eq!((heading.size_px, heading.weight), (11.0, 600));
        let heading = (
            sidebar.section_header_height,
            sidebar.section_header_room_above,
            sidebar.section_header_inset,
        );
        assert_eq!(heading, (Some(19.0), Some(13.0), Some(16.0)));
        // the text at 46 from the pane's side on macOS 26 and 27, 10 of them outside the item
        let icon = (
            sidebar.icon_inset,
            sidebar.item_icon(WidgetState::NONE).size,
            sidebar.icon_text_gap,
        );
        let want = match preset {
            Preset::MacosMonterey => (None, 16.0, Some(6.0)),
            _ => (Some(9.0), 20.0, Some(7.0)),
        };
        assert_eq!(icon, want, "{preset:?}");
    }
}

/// What was read of a source list, of a held editable combo box and of the
/// calendar's today on the default accent does not stand under another, nor
/// under Increase Contrast, where nothing of it was read: the row is in the
/// selection's colours and its icon in its text's. A palette gives the list
/// its own.
#[test]
fn a_source_list_s_accents_drop_under_another() {
    let (none, selected) = (WidgetState::NONE, WidgetState::SELECTED);
    let unfocused = selected | WidgetState::UNFOCUSED_VIEW;
    let today = CalendarQuery::new(none).variant(CalendarDay::Today);
    for (preset, scheme) in every_scheme() {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let at = format!("{preset:?} {scheme:?}");
        let default = Theme::preset(preset).resolve(&ctx);
        let red = Theme::preset(preset).with_accent(hex(RED)).resolve(&ctx);
        let contrast = ctx.clone().with_contrast(Contrast::Increased);
        let contrast = Theme::preset(preset).resolve(&contrast);
        for theme in [&red, &contrast] {
            let (sidebar, selection) = (&theme.sidebar, &theme.colors.selection);
            let fill = solid(&sidebar.item(selected).fill);
            assert_eq!(fill, Some(selection.background), "{at}");
            let held = theme.combo_box.edit_arrow_button(WidgetState::PRESSED);
            let rest = theme.combo_box.edit_arrow_button(none);
            assert_eq!(held.fill, rest.fill, "{at}");
            assert_ne!(
                theme.calendar.day_label(today).color,
                default.calendar.day_label(today).color,
                "{at}"
            );
            let icon = sidebar.item_icon(unfocused).color;
            assert_eq!(icon, sidebar.item_label(unfocused).color, "{at}");
        }
        // nor was the calendar's ground read there, nor the numbers of another month
        let calendar = &contrast.calendar;
        assert!(calendar.container.stated.is_empty(), "{at}");
        let other = CalendarQuery::new(none).variant(CalendarDay::OtherMonth);
        assert_eq!(calendar.day_label(other), calendar.day_label(none), "{at}");
        // macOS 26's icon is no accent's; its text without the focus is
        let tahoe = preset == Preset::MacosTahoe;
        let rest = |theme: &ResolvedTheme| theme.sidebar.item_icon(none).color;
        assert_eq!(rest(&red) == rest(&default), tahoe, "{at}");
        let label = |theme: &ResolvedTheme| theme.sidebar.item_label(unfocused).color;
        assert_eq!(label(&red) == label(&default), !tahoe, "{at}");

        let p = distinct_palette(scheme);
        let recoloured = Theme::preset(preset).with_palette(p.clone()).resolve(&ctx);
        let sidebar = &recoloured.sidebar;
        assert_eq!(solid(&sidebar.item(selected).fill), Some(p.selection_bg));
        assert_eq!(sidebar.item_icon(none).color, p.foreground, "{at}");
        assert_eq!(sidebar.item_label(unfocused).color, {
            let own = if tahoe {
                recoloured.colors.selection.unfocused_foreground
            } else {
                Some(p.foreground)
            };
            own.unwrap_or(p.foreground)
        });
        assert_eq!(sidebar.section_header(none).color, p.foreground_muted);
        assert_eq!(
            solid(&recoloured.calendar.container.fill),
            Some(p.view_bg),
            "{at}"
        );
    }
}

/// The sorted column's title is semibold and the arrow beside it in
/// secondaryLabelColor, the titles 10 from their column's start and the arrow
/// 8 from its end (MAC-61.9), on the other sides from right to left; a row's
/// image is in that colour too, but on the selection (MAC-61.8).
#[test]
fn a_sorted_column_s_title_is_semibold() {
    let none = ListQuery::new(WidgetState::NONE);
    for (preset, theme) in every_theme() {
        let list = &theme.list;
        assert_eq!(list.sorted_header_weight, Some(600), "{preset:?}");
        assert_eq!(list.header_label(none).weight, 400, "{preset:?}");
        let arrow = list.sort_arrow(none);
        assert_eq!(Some(arrow.color), theme.colors.window.foreground_muted);
        assert_eq!(arrow.stroke_width, Some(1.07), "{preset:?}");
        let sides = |theme: &ResolvedTheme| {
            let header = theme.list.header(none);
            assert!(
                header
                    .stated
                    .contains(PartStated::PADDING_LEFT | PartStated::PADDING_RIGHT)
            );
            [header.padding.left, header.padding.right]
        };
        assert_eq!(sides(&theme), [10.0, 8.0], "{preset:?}");
        let rtl = theme.context.clone().with_direction(Direction::Rtl);
        let rtl = Theme::preset(preset).resolve(&rtl);
        assert_eq!(sides(&rtl), [8.0, 10.0], "{preset:?}");

        let selected = WidgetState::SELECTED;
        let icon = |state| list.item_icon(ListQuery::new(state)).color;
        assert_eq!(icon(WidgetState::NONE), arrow.color, "{preset:?}");
        assert_eq!(icon(selected), Color::WHITE, "{preset:?}");
        assert_eq!(icon(selected | WidgetState::UNFOCUSED_VIEW), arrow.color);
        let place = (list.icon_inset, list.icon_size, list.icon_text_gap);
        let want = match preset {
            Preset::MacosMonterey => (None, Some(16.0), Some(6.0)),
            _ => (Some(21.0), Some(16.0), Some(9.0)),
        };
        assert_eq!(place, want, "{preset:?}");
    }
}

/// The arrow of an editable combo box: up to macOS 15 on the accent square,
/// which a press changes and which a disabled push button's fill replaces;
/// since macOS 26 on a button of its own, in the middle of which the arrow's
/// column stands (MAC-61.4). Its placeholder is a text field's (MAC-61.5).
#[test]
fn an_editable_combo_box_s_arrow_has_its_box() {
    let [none, pressed, disabled] = [
        WidgetState::NONE,
        WidgetState::PRESSED,
        WidgetState::DISABLED,
    ];
    for (preset, scheme) in every_scheme() {
        let theme = Theme::preset(preset).resolve(&ThemeContext::default().with_scheme(scheme));
        let combo = &theme.combo_box;
        let at = format!("{preset:?} {scheme:?}");
        let light = scheme == Scheme::Light;
        let fill = |state| combo.edit_arrow_button(state).fill;
        let arrow = |state| combo.edit_chevron(state).color;
        let rest = combo.edit_arrow_button(none);
        let inset = combo.edit_arrow_inset;
        let [width, _] = rest.min_size;
        if preset == Preset::MacosMonterey {
            assert_eq!(rest.fill, combo.arrow_button(none).fill, "{at}");
            assert_eq!((rest.min_size, inset), ([Some(16.0); 2], Some(2.0)));
            let (held, off, ink) = if light {
                (
                    [0x137c_ebff, 0x0068_ebff],
                    0xffff_ff80,
                    [0xffff_ffff, 0xffff_ffff],
                )
            } else {
                (
                    [0x24a0_f3ff, 0x2094_e6ff],
                    0xffff_ff20,
                    [0xffff_ffd8, 0xdef0_fcff],
                )
            };
            assert_eq!(fill(pressed), accents::top_to_bottom(held.map(srgb8)));
            assert_eq!(solid(&fill(disabled)), Some(srgb8(off)), "{at}");
            assert_eq!([arrow(none), arrow(pressed)], ink.map(srgb8), "{at}");
        } else {
            let (own, off, ink) = if light {
                (0x0000_0014, 0x0000_000a, 0x0000_00d8)
            } else {
                (0xffff_ff14, 0xffff_ff0a, 0xffff_ffd8)
            };
            assert_eq!(solid(&rest.fill), Some(srgb8(own)), "{at}");
            assert_eq!(fill(pressed), rest.fill, "{at}");
            assert_eq!(solid(&fill(disabled)), Some(srgb8(off)), "{at}");
            assert_eq!([arrow(none), arrow(pressed)], [srgb8(ink); 2], "{at}");
            assert_eq!(rest.min_size, [Some(24.0), Some(19.0)], "{at}");
            assert_eq!(rest.corners, Corners::continuous(4.5), "{at}");
            assert_eq!(rest.margin, Edges::new(2.0, 4.0, 3.0, 0.0), "{at}");
            // both middles the same distance from the field's edge
            let middle = width.map(|width| rest.margin.right + width / 2.0);
            let column = inset.zip(combo.arrow_area_width);
            assert_eq!(middle, column.map(|(inset, wide)| inset + wide / 2.0));
        }
        let off = srgb8(if light { 0x0000_003f } else { 0xffff_ff3f });
        assert_eq!(arrow(disabled), off, "{at}");
        for state in [none, pressed, disabled] {
            let placeholder = combo.placeholder(state);
            assert!(placeholder.stated.contains(TextStated::COLOR), "{at}");
            assert_eq!(placeholder.color, theme.input.placeholder(state).color);
        }
    }
}

/// The rooms and the rest of what the run of 2 January 2027 read alike on the
/// three or by generation: a segment's text (MAC-61.6), the separator and the
/// slider's marks (MAC-61.13), the disclosure group with its ring round the
/// arrow (MAC-61.14) and the text's sizes (MAC-61.18); a view's text.
#[test]
fn the_rooms_are_the_ones_read() {
    let none = WidgetState::NONE;
    for (preset, theme) in every_theme() {
        let (segment, tick) = match preset {
            Preset::MacosMonterey => (Edges::symmetric(3.0, 6.0), None),
            Preset::MacosTahoe => (Edges::symmetric(4.0, 10.0), Some(3.0)),
            _ => (Edges::symmetric(4.0, 12.0), Some(3.0)),
        };
        let padding = theme.segmented_control.segment(none).padding;
        assert_eq!(padding, segment, "{preset:?}");
        let separator = (theme.separator.inset, theme.separator.margin);
        assert_eq!(separator, (Some(0.0), Some(0.0)), "{preset:?}");
        let mark = |orientation| {
            let query = StyleQuery::new(none).orientation(orientation);
            theme.slider.tick(query)
        };
        let (flat, upright) = (mark(Orientation::Horizontal), mark(Orientation::Vertical));
        let top = flat.stated.contains(PartStated::MARGIN_TOP);
        assert_eq!(top.then_some(flat.margin.top), tick, "{preset:?}");
        let left = upright.stated.contains(PartStated::MARGIN_LEFT);
        assert_eq!(left.then_some(upright.margin.left), tick, "{preset:?}");

        let expander = &theme.expander;
        let header = expander.header(none);
        assert_eq!(header.padding, Edges::symmetric(4.0, 0.0), "{preset:?}");
        assert_eq!(expander.content_indent, Some(0.0), "{preset:?}");
        let title = expander
            .arrow_gap
            .map(|gap| header.padding.left + expander.arrow(none).size + gap);
        assert_eq!(title, Some(12.0), "{preset:?}");
        // 5 and 25 from the arrow to the ring's outer edge, the line 4 wide
        let want = FocusIndicator {
            offset: 1.0,
            offset_sides: Some(21.0),
            corners: Some(Corners::NONE),
            ..theme.focus_ring.clone()
        };
        assert_eq!(expander.arrow_focus, Some(want), "{preset:?}");

        let typography = &theme.typography;
        assert_eq!(typography.font_whole_pixels, Some(false), "{preset:?}");
        assert_eq!(typography.rendering.hinting, Some(FontHinting::None));
        let view = &theme.colors.view;
        let text = match theme.context.scheme {
            Scheme::Light => Color::BLACK,
            Scheme::Dark => Color::WHITE,
        };
        assert_eq!(view.foreground, Some(text), "{preset:?}");
        let muted = theme.colors.window.foreground_muted;
        assert_eq!(view.foreground_muted, muted, "{preset:?}");
    }
}

/// Disabled on macOS 27: a button that is switched on holds the accent at
/// alpha 0xb3 (MAC-57.23), and the mark of a check box and of a circle, over
/// its fill, is the one read (MAC-57.38).
#[test]
fn golden_gate_s_disabled_controls_are_the_ones_read() {
    let off = WidgetState::CHECKED | WidgetState::DISABLED;
    for (scheme, toggle, mark) in [
        (Scheme::Light, 0x0075_f5b3, 0x0000_0050),
        (Scheme::Dark, 0x0b80_ffb4, 0xffff_ff4d),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(Preset::MacosGoldenGate).resolve(&ctx);
        let got = solid(&theme.button.body(ButtonQuery::new(off)).fill);
        assert!(within(got, toggle, 1), "{scheme:?} {got:?}");
        for (fill, over) in [
            (
                theme.checkbox.indicator(off).fill,
                Some(theme.checkbox.checkmark(off).color),
            ),
            (
                theme.radio.indicator(off).fill,
                solid(&theme.radio.dot(off).fill),
            ),
        ] {
            let drawn = solid(&fill)
                .zip(over)
                .map(|(fill, over)| over.composite_over(fill));
            assert!(within(drawn, mark, 1), "{scheme:?} {drawn:?}");
        }
    }
}
