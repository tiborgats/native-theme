//! The public part reads on themes built for the case.

use native_theme::{
    Color, Paint, PartPatch, Preset, Stroke, StrokeAlign, StrokeSide, Theme, ThemeContext,
    ThemePatch, WidgetState,
};

/// The presets the tests run on, each by its key.
const PRESETS: &[(&str, Preset)] = &[
    ("kde-breeze", Preset::KdeBreeze),
    ("adwaita", Preset::Adwaita),
    ("windows-11", Preset::Windows11),
    ("macos-monterey", Preset::MacosMonterey),
    ("macos-tahoe", Preset::MacosTahoe),
    ("macos-golden-gate", Preset::MacosGoldenGate),
    ("material-3", Preset::Material3),
    ("ios-13", Preset::Ios13),
];

const STROKE: Color = Color::new(0.1, 0.2, 0.9, 0.5);

/// Each public read gives what the mapping's own read of the part gives,
/// `None` where that read has no value, on every preset and a button's
/// states.
#[test]
fn the_public_part_reads_are_the_mappings_own() {
    let states = [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::DISABLED,
        WidgetState::CHECKED,
    ];
    for &(key, preset) in PRESETS {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(preset).resolve(&ctx);
            for state in states {
                let part = r.button.body(state);
                let text = r.button.label(state);
                let at = format!("{key} {state:?}");
                assert_eq!(
                    super::fill_of(&part, "h"),
                    Ok(super::build::fill(&part, "h", &mut Vec::new())
                        .map(crate::convert::to_color32)),
                    "{at}"
                );
                assert_eq!(
                    super::state_fill_of(&part, "h"),
                    Ok(super::build::state_fill(&part, "h", &mut Vec::new())
                        .map(crate::convert::to_color32)),
                    "{at}"
                );
                assert_eq!(
                    super::text_color_of(&text),
                    super::text_color(&text, "h").ok(),
                    "{at}"
                );
                assert_eq!(
                    super::state_text_color_of(&text),
                    text.from_state
                        .contains(native_theme::TextStated::COLOR)
                        .then(|| super::text_color_of(&text))
                        .flatten(),
                    "{at}"
                );
            }
        }
    }
}

/// A checked toolbar button on each macOS preset takes the checked fill
/// the preset states, `toolbar.button(CHECKED).fill`, the toolbar-bezel
/// button's as an on toggle: macos-monterey #dfdfdf / #414141, macos-tahoe
/// the accent, #007aff (os-probe run 45634379188, toolbar states sheet,
/// `*.normal.toolbar_toggle_on` `fill`), and macos-golden-gate the same
/// (macos-rows.md MAC-57.20).
#[test]
fn a_checked_macos_toolbar_button_takes_the_stated_checked_fill() {
    for (preset, light, dark) in [
        (
            Preset::MacosMonterey,
            [0xdf, 0xdf, 0xdf],
            [0x41, 0x41, 0x41],
        ),
        (Preset::MacosTahoe, [0x00, 0x7a, 0xff], [0x00, 0x7a, 0xff]),
        (
            Preset::MacosGoldenGate,
            [0x00, 0x7a, 0xff],
            [0x00, 0x7a, 0xff],
        ),
    ] {
        for (ctx, [r, g, b]) in [(ThemeContext::light(), light), (ThemeContext::dark(), dark)] {
            let theme = Theme::preset(preset).resolve(&ctx);
            assert_eq!(
                super::toolbar_button_checked_background(&theme),
                Ok(Some(egui::Color32::from_rgb(r, g, b))),
                "{preset:?} {:?}",
                ctx.scheme
            );
        }
    }
}

/// A checked toolbar button on each macOS preset takes, at rest, under the pointer and
/// pressed, the fills and labels the preset states for `toolbar.button(CHECKED)`,
/// `(HOVER|CHECKED)` and `(PRESSED|CHECKED)` and their labels, the toolbar-bezel button's as an
/// on toggle (os-probe run 45634379188, `controls-toolbar_states_sheet.toml`,
/// `*.{normal,hovered,pressed}.toolbar_toggle_on` `fill`, `label`; macos-golden-gate's,
/// macos-rows.md MAC-57.20, in dark pressed as hovered;
/// native-theme/src/presets/macos.rs, `toolbar_checked_off_accent`,
/// `toolbar_checked_on_accent`, `toolbar_checked_label`), picked by the previous response's
/// state; ios-13, which states neither for `CHECKED`, none, and egui's own selected look stays.
#[test]
fn a_checked_macos_toolbar_button_takes_its_stated_hovered_and_pressed_looks()
-> Result<(), super::Unmapped> {
    let rgb = |[r, g, b]: [u8; 3]| egui::Color32::from_rgb(r, g, b);
    let white = [0xff; 3];
    for (preset, ctx, fill, text) in [
        (
            Preset::MacosMonterey,
            ThemeContext::light(),
            [[0xdf; 3], [0xc6; 3], [0xb9; 3]],
            [[0x42; 3], [0x34; 3], [0x34; 3]],
        ),
        (
            Preset::MacosMonterey,
            ThemeContext::dark(),
            [[0x41; 3], [0x5a; 3], [0x67; 3]],
            [[0xec; 3], [0xef; 3], [0xf0; 3]],
        ),
        (
            Preset::MacosTahoe,
            ThemeContext::light(),
            [[0x00, 0x7a, 0xff], [0x00, 0x6d, 0xf2], [0x00, 0x61, 0xe6]],
            [white; 3],
        ),
        (
            Preset::MacosTahoe,
            ThemeContext::dark(),
            [[0x00, 0x7a, 0xff], [0x14, 0x8e, 0xff], [0x23, 0x9d, 0xff]],
            [white; 3],
        ),
        (
            Preset::MacosGoldenGate,
            ThemeContext::light(),
            [[0x00, 0x7a, 0xff], [0x00, 0x70, 0xf5], [0x00, 0x66, 0xeb]],
            [white; 3],
        ),
        (
            Preset::MacosGoldenGate,
            ThemeContext::dark(),
            [[0x00, 0x7a, 0xff], [0x14, 0x8e, 0xff], [0x14, 0x8e, 0xff]],
            [white; 3],
        ),
    ] {
        let at = format!("{preset:?} {:?}", ctx.scheme);
        let look = super::toolbar_button_checked(&Theme::preset(preset).resolve(&ctx));
        assert_eq!(look.fill, fill.map(|c| Ok(Some(rgb(c)))), "{at}");
        assert_eq!(look.text, text.map(|c| Ok(Some(rgb(c)))), "{at}");
        let [rest, hover, press] = [0, 1, 2].map(|i| {
            (
                Ok(fill.get(i).copied().map(rgb)),
                Ok(text.get(i).copied().map(rgb)),
            )
        });
        assert_eq!(look.at(false, false), rest, "{at} at rest");
        assert_eq!(look.at(true, false), hover, "{at} hovered");
        assert_eq!(look.at(true, true), press, "{at} pressed");
        assert_eq!(look.at(false, true), press, "{at} pressed off the pointer");
    }
    let ios = super::toolbar_button_checked(
        &Theme::preset(Preset::Ios13).resolve(&ThemeContext::light()),
    );
    assert_eq!(
        (ios.fill, ios.text),
        ([Ok(None); 3], [Ok(None); 3]),
        "ios-13"
    );
    assert_eq!(ios.at(true, true), (Ok(None), Ok(None)), "ios-13 pressed");
    Ok(())
}

/// The toolbar's Disabled cell letters a disabled tool button in
/// `toolbar.button_label(DISABLED).color`, `inactive.fg_stroke` and `noninteractive.fg_stroke`
/// (the label, and the scope's text colour an icon loads in), where a rule states it for
/// `DISABLED`, which kde-breeze, material-3 and windows-11 do (N47); on a preset that states
/// none the cell keeps the Normal cell's labels.
#[test]
fn a_disabled_tool_button_is_lettered_in_the_disabled_label() {
    use native_theme::TextStated;
    for &(key, preset) in PRESETS {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(preset).resolve(&ctx);
            let label = r.toolbar.button_label(WidgetState::DISABLED);
            let stated = label.from_state.contains(TextStated::COLOR);
            if matches!(key, "kde-breeze" | "material-3" | "windows-11") {
                assert!(stated, "{key} {:?} states no disabled label", ctx.scheme);
            }
            let mut notes = Vec::new();
            let source = super::build::variant_source(&r, &mut notes);
            let normal = egui::Style::default();
            let cell = crate::style::variants::disabled_cell(
                crate::Role::Toolbar,
                &normal,
                &source,
                &mut notes,
            );
            let w = cell.map(|c| {
                let w = &c.visuals.widgets;
                [w.inactive.fg_stroke.color, w.noninteractive.fg_stroke.color]
            });
            let own = &normal.visuals.widgets;
            let want = if stated {
                [super::to_color32(label.color); 2]
            } else {
                [
                    own.inactive.fg_stroke.color,
                    own.noninteractive.fg_stroke.color,
                ]
            };
            assert_eq!(w, Some(want), "{key} {:?}", ctx.scheme);
        }
    }
}

/// A checked toolbar button's fill stated as layers that are all gradients for `CHECKED |
/// HOVER` alone, over macos-tahoe light, is `Unmapped` at that home under the pointer, and the
/// resting and pressed fills and every label stay as the preset states them: each value is read
/// on its own (0.8.0 spec §10, rule 0, per property; rule 4).
#[test]
fn a_checked_tool_buttons_gradient_fill_leaves_its_other_values() {
    use native_theme::{GradientStop, Paint, PaintLayer, ToolbarRule};
    let gradient = Paint::layers(vec![PaintLayer::RadialGradient {
        center: [0.5, 0.5],
        radius: 0.5,
        stops: std::sync::Arc::from(vec![
            GradientStop {
                offset: 0.0,
                color: Color::new(0.1, 0.2, 0.9, 1.0),
            },
            GradientStop {
                offset: 1.0,
                color: Color::TRANSPARENT,
            },
        ]),
        blend: Default::default(),
    }]);
    let ctx = ThemeContext::light();
    let stock = super::toolbar_button_checked(&Theme::preset(Preset::MacosTahoe).resolve(&ctx));
    let patch = ThemePatch::new().toolbar(
        ToolbarRule::new()
            .states(WidgetState::CHECKED | WidgetState::HOVER)
            .button(PartPatch::new().fill(gradient)),
    );
    let r = Theme::preset(Preset::MacosTahoe)
        .with_patch(patch)
        .resolve(&ctx);
    let look = super::toolbar_button_checked(&r);
    let [rest, _, press] = stock.fill;
    assert_eq!(
        look.fill,
        [
            rest,
            Err(super::Unmapped("toolbar.button(HOVER|CHECKED).fill")),
            press
        ]
    );
    assert!(matches!(rest, Ok(Some(_))) && matches!(press, Ok(Some(_))));
    assert_eq!(look.text, stock.text);
}

/// A stated uniform stroke gives its colour and width in every alignment; a
/// per-side stroke `Stroke::prevailing` does not reduce (two colours on two
/// sides each) gives neither, which egui cannot draw as one stroke.
#[test]
fn a_stroke_is_read_as_stated_and_a_per_side_one_not_at_all() {
    let ctx = ThemeContext::light();
    for align in [
        StrokeAlign::Outside,
        StrokeAlign::Inside,
        StrokeAlign::Center,
    ] {
        let patch = ThemePatch::new().button(
            native_theme::ButtonRule::new()
                .body(PartPatch::new().stroke(Stroke::uniform_aligned(2.0, STROKE, align))),
        );
        let r = Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ctx);
        let part = r.button.body(WidgetState::NONE);
        assert_eq!(
            super::stroke_color_of(&part),
            Some(super::to_color32(STROKE)),
            "{align:?}"
        );
        assert_eq!(super::stroke_width_of(&part), Some(2.0), "{align:?}");
    }
    let patch = ThemePatch::new()
        .button(native_theme::ButtonRule::new().body(PartPatch::new().stroke(two_and_two())));
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ctx);
    let part = r.button.body(WidgetState::NONE);
    assert_eq!(super::stroke_color_of(&part), None);
    assert_eq!(super::stroke_width_of(&part), None);
}

/// A solid side 1 wide in `color`.
fn solid_side(color: Color) -> StrokeSide {
    StrokeSide {
        width: 1.0,
        paint: Paint::Solid(color),
    }
}

/// The colour of the other sides of [`three_and_one`]'s and [`two_and_two`]'s strokes.
const EDGE: Color = Color::new(0.0, 0.0, 0.0, 0.25);

/// A per-side stroke 1 wide `Stroke::prevailing` reduces: [`STROKE`] on three sides, [`EDGE`]
/// on the bottom.
fn three_and_one() -> Stroke {
    Stroke::sides(
        solid_side(STROKE),
        solid_side(STROKE),
        solid_side(EDGE),
        solid_side(STROKE),
        StrokeAlign::Inside,
    )
}

/// A per-side stroke 1 wide `Stroke::prevailing` does not reduce: [`STROKE`] on the top and
/// the bottom, [`EDGE`] on the right and the left.
fn two_and_two() -> Stroke {
    Stroke::sides(
        solid_side(STROKE),
        solid_side(EDGE),
        solid_side(STROKE),
        solid_side(EDGE),
        StrokeAlign::Inside,
    )
}

/// A button body's stroke stated 3 + 1 is drawn as the uniform stroke of the three sides'
/// colour (0.8.0 spec §10, rule 2): every cell of the atlas, light and dark, is the one a uniform
/// stroke of that colour, width and alignment builds, and nothing is noted unmapped; the part
/// reads give that colour and width.
#[test]
fn a_three_and_one_stroke_draws_as_its_prevailing_colour() -> Result<(), Box<dyn std::error::Error>>
{
    let body = |stroke: Stroke| {
        ThemePatch::new()
            .button(native_theme::ButtonRule::new().body(PartPatch::new().stroke(stroke)))
    };
    // An `egui::Style` compares its number formatter's `Arc` by address, so two builds of one
    // theme are told apart by their printed cells.
    let cells = |stroke, scheme| -> Result<String, Box<dyn std::error::Error>> {
        let atlas = atlas_of(&Theme::preset(Preset::KdeBreeze).with_patch(body(stroke)))?;
        Ok(format!("{:?}", atlas.scheme(scheme).cells))
    };
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let uniform = cells(
            Stroke::uniform_aligned(1.0, STROKE, StrokeAlign::Inside),
            scheme,
        )?;
        assert!(
            cells(three_and_one(), scheme)? == uniform,
            "{scheme:?}: the 3 + 1 stroke's cells are not the uniform stroke's"
        );
        assert!(
            cells(two_and_two(), scheme)? != uniform,
            "{scheme:?}: the 2 + 2 stroke's cells are the uniform stroke's"
        );
    }
    assert_eq!(
        unmapped_paths(PartPatch::new().stroke(three_and_one()))?,
        Vec::<&str>::new()
    );
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(body(three_and_one()))
        .resolve(&ThemeContext::light());
    let part = r.button.body(WidgetState::NONE);
    assert_eq!(
        super::stroke_color_of(&part),
        Some(super::to_color32(STROKE))
    );
    assert_eq!(super::stroke_width_of(&part), Some(1.0));
    Ok(())
}

/// A stroke read is handed to egui over the fill under it by its alignment: windows-11's primary
/// button outline, `#14FFFFFF` laid `Inside`, composited over the primary fill; the same colour
/// laid `Outside`, or over no fill, as stated.
#[test]
fn a_translucent_inside_stroke_is_handed_over_the_fill() -> Result<(), String> {
    let r = Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let part = r
        .button
        .body(native_theme::ButtonQuery::primary().with_state(WidgetState::NONE));
    let (Some(color), Some(fill)) = (super::stroke_color_of(&part), super::fill_color(&part))
    else {
        return Err(format!(
            "windows-11 states no primary button outline and fill: {part:?}"
        ));
    };
    assert!(
        matches!(
            part.stroke.prevailing(),
            Stroke::Uniform {
                align: StrokeAlign::Inside,
                ..
            }
        ) && color.a() < u8::MAX,
        "{part:?}"
    );
    assert_eq!(
        super::stroke_color_over(&part, color, Some(fill)),
        fill.blend(color)
    );
    assert_ne!(fill.blend(color), color);
    assert_eq!(super::stroke_color_over(&part, color, None), color);
    let patch = ThemePatch::new().button(
        native_theme::ButtonRule::new()
            .variant(native_theme::ButtonVariant::Primary)
            .body(PartPatch::new().stroke(Stroke::uniform_aligned(
                1.0,
                STROKE,
                StrokeAlign::Outside,
            ))),
    );
    let r = Theme::preset(Preset::Windows11)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let part = r
        .button
        .body(native_theme::ButtonQuery::primary().with_state(WidgetState::NONE));
    let outside = super::to_color32(STROKE);
    assert_eq!(
        super::stroke_color_over(&part, outside, Some(fill)),
        outside
    );
    Ok(())
}

/// Linear gradients alone give the colour halfway along them, the one
/// [`crate::part_box()`] draws them over: a grey between black and white.
#[test]
fn a_linear_gradients_fill_is_its_colour_halfway() -> Result<(), Box<dyn std::error::Error>> {
    let patch = ThemePatch::from_toml(
        "[[widgets.button.rules]]\nstates = []\nbody.fill = { kind = \"linear_gradient\", angle_deg = 180.0, stops = [{ offset = 0.0, color = \"#000000\" }, { offset = 1.0, color = \"#ffffff\" }] }\n",
    )?;
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    assert_eq!(
        super::fill_of(&r.button.body(WidgetState::NONE), "at rest"),
        Ok(Some(egui::Color32::from_gray(128)))
    );
    Ok(())
}

/// Layers that are all radial gradients have no single colour: the fill reads
/// report them `Unmapped` at the home they are given (0.8.0 spec §10, rule 4),
/// never `None`, egui's own fill, in their place.
#[test]
fn an_all_gradient_fill_is_unmapped_at_its_home() {
    use native_theme::{ButtonRule, GradientStop, PaintLayer};
    let gradient = Paint::layers(vec![PaintLayer::RadialGradient {
        center: [0.5, 0.5],
        radius: 0.5,
        stops: std::sync::Arc::from(vec![
            GradientStop {
                offset: 0.0,
                color: STROKE,
            },
            GradientStop {
                offset: 1.0,
                color: Color::TRANSPARENT,
            },
        ]),
        blend: Default::default(),
    }]);
    let fill = PartPatch::new().fill(gradient);
    let patch = ThemePatch::new()
        .button(ButtonRule::new().body(fill.clone()))
        .button(ButtonRule::new().states(WidgetState::HOVER).body(fill));
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    assert_eq!(
        super::fill_of(&r.button.body(WidgetState::NONE), "at rest"),
        Err(super::Unmapped("at rest"))
    );
    assert_eq!(
        super::state_fill_of(&r.button.body(WidgetState::HOVER), "hovered"),
        Err(super::Unmapped("hovered"))
    );
}

/// A fill the atlas builds from, stated as layers that are all gradients, is a
/// `Note::Unmapped` at its home in the atlas's notes (0.8.0 spec §10, rule 4), at rest, for a
/// state, and for a checked box's hovered fill a rule states for `HOVER` alone; the preset's
/// own fills give no such note (its own values' notes, `known_notes`, left aside).
#[test]
fn the_atlas_notes_an_all_gradient_fill_at_its_home() -> Result<(), Box<dyn std::error::Error>> {
    let unmapped = |patch: &str| -> Result<Vec<&'static str>, Box<dyn std::error::Error>> {
        let atlas = patched_light(Preset::KdeBreeze, patch)?;
        Ok(
            crate::known_notes::unknown(Preset::KdeBreeze, atlas.notes())
                .into_iter()
                .filter_map(|note| match note {
                    crate::Note::Unmapped { path } => Some(*path),
                    _ => None,
                })
                .collect(),
        )
    };
    assert_eq!(unmapped("")?, Vec::<&str>::new());
    let gradient = "{ kind = \"radial_gradient\", center = [0.5, 0.5], radius = 0.5, stops = [{ offset = 0.0, color = \"#ff0000\" }, { offset = 1.0, color = \"#0000ff\" }] }";
    let notes = unmapped(&format!(
        "[[widgets.menu.rules]]\nstates = []\npanel.fill = {gradient}\n\
         [[widgets.toolbar.rules]]\nstates = [\"hover\"]\nbutton.fill = {gradient}\n\
         [[widgets.checkbox.rules]]\nstates = [\"hover\"]\nindicator.fill = {gradient}\n"
    ))?;
    for home in [
        "menu.panel(NONE).fill",
        "toolbar.button(HOVER).fill",
        "checkbox.indicator(HOVER).fill",
        "checkbox.indicator(HOVER|CHECKED).fill",
    ] {
        assert!(notes.contains(&home), "{home}: {notes:?}");
    }
    Ok(())
}

/// A field's fades this connector cannot draw are noted at their home: one of a property other
/// than the line, or whose timing draws no curve; kde-breeze's own, the line's, are not.
#[test]
fn a_fields_fade_no_frame_draws_is_noted() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{FadeDrawn, FlagFade, InputRule, PartStated, Timing, Transition};
    // a curve that draws none, which a theme file may not state
    let no_curve = Transition {
        duration_ms: 100,
        delay_ms: 0,
        timing: Timing::CubicBezier(1.5, 0.0, 0.5, 1.0),
    };
    let stated = |widget: &str, field: PartPatch| {
        let rule = InputRule::new().field(field);
        match widget {
            "input" => ThemePatch::new().input(rule),
            _ => ThemePatch::new().text_area(rule),
        }
    };
    let noted = |patch: ThemePatch, home: &str| -> Result<usize, Box<dyn std::error::Error>> {
        let atlas = atlas_of(&Theme::preset(Preset::KdeBreeze).with_patch(patch))?;
        let at =
            |note: &&crate::Note| matches!(note, crate::Note::Unmapped { path } if *path == home);
        Ok(atlas.notes().iter().filter(at).count())
    };
    for (widget, home) in [
        ("input", "input.field(NONE).fades"),
        ("text_area", "text_area.field(NONE).fades"),
    ] {
        let own = noted(ThemePatch::new(), home)?;
        assert_eq!(own, 0, "{home}: kde-breeze's own");
        for (property, timing, count) in [
            (PartStated::STROKE, Timing::Linear, 0),
            (PartStated::FILL, Timing::Linear, 1),
            (PartStated::STROKE, no_curve.timing, 1),
        ] {
            let fade = FlagFade::new(
                WidgetState::HOVER,
                WidgetState::NONE,
                property,
                FadeDrawn::Both,
                Transition { timing, ..no_curve },
            );
            let field = PartPatch::new().fades(Some(std::sync::Arc::from([fade])));
            let got = noted(stated(widget, field), home)?;
            assert_eq!(got, count, "{home}: {property:?}, {timing:?}");
        }
    }
    let undrawable = PartPatch::new().transition(Some(no_curve));
    let none = undrawable.clone().fades(Some(std::sync::Arc::from([])));
    for (field, count) in [(undrawable, 1), (none, 0)] {
        for widget in ["input", "text_area"] {
            let patch = stated(widget, field.clone());
            let atlas = atlas_of(&Theme::preset(Preset::Adwaita).with_patch(patch))?;
            let notes = atlas.notes().iter().filter(|note| {
                matches!(note, crate::Note::Unmapped { path }
                    if path.starts_with(&format!("{widget}.field(")) && path.ends_with("transition"))
            });
            assert_eq!(notes.count(), count, "{widget}");
        }
    }
    Ok(())
}

/// The line and the fill of a field that states a transition and no fades go over it to the
/// focused look and back; one that states it has no fades (`"none"`, `[]`) changes them at once,
/// its transition not read (R13). Each for a field of one line and of several.
#[test]
fn a_field_without_fades_goes_by_its_transition_unless_it_states_none()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::{NativeThemeUiExt as _, Role, RoleVariant};
    use egui::Color32;
    for (fades, whole) in [
        ("", false),
        ("field.fades = \"none\"", true),
        ("field.fades = []", true),
    ] {
        for widget in ["input", "text_area"] {
            let case = format!("{widget} {fades}");
            let atlas = patched_light(
                Preset::Adwaita,
                &format!(
                    "[[widgets.{widget}.rules]]\nstates = []\n\
                     field.stroke = {{ width = 1, color = \"#000000\" }}\n\
                     field.fill = \"#000000\"\n\
                     field.transition = {{ duration_ms = 100, delay_ms = 0, timing = \"linear\" }}\n\
                     {fades}\n[[widgets.{widget}.rules]]\nstates = [\"focused\"]\n\
                     field.stroke = {{ width = 1, color = \"#c80000\" }}\n\
                     field.fill = \"#c80000\"\n"
                ),
            )?;
            let ctx = egui::Context::default();
            atlas.install(&ctx);
            ctx.set_theme(egui::Theme::Light);
            let r = atlas.resolved_for(egui::Theme::Light).ok_or("no theme")?;
            let id = egui::Id::unique("field");
            let line = |ms: f64, focused: bool| {
                let input = egui::RawInput {
                    time: Some(1.0 + ms / 1000.0),
                    focused: true,
                    ..Default::default()
                };
                let mut color = None;
                let mut out = ctx.run_ui(input, |ui| {
                    ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                        ui.ctx().memory_mut(|memory| {
                            if focused {
                                memory.request_focus(id);
                            } else {
                                memory.surrender_focus(id);
                            }
                        });
                        let frame = match widget {
                            "input" => super::input_frame(ui, id, r).ok(),
                            _ => super::text_area_frame(ui, id, r)
                                .ok()
                                .map(|(frame, _)| frame),
                        };
                        color = frame.map(|frame| {
                            assert_eq!(frame.fill, frame.stroke.color, "{case} {ms}");
                            frame.stroke.color
                        });
                        ui.add(egui::TextEdit::singleline(&mut String::new()).id(id));
                    });
                });
                out.textures_delta.clear();
                color.ok_or("no frame")
            };
            let (rest, full) = (Color32::BLACK, Color32::from_rgb(200, 0, 0));
            line(0.0, false)?;
            assert_eq!(line(10.0, false)?, rest, "{case}");
            let first = line(100.0, true)?;
            assert_eq!(first, if whole { full } else { rest }, "{case}");
            let half = line(150.0, true)?;
            assert_eq!(half == full, whole, "{case}: {half:?}");
            assert_eq!(line(210.0, true)?, full, "{case}");
            let left = line(300.0, false)?;
            assert_eq!(left, if whole { rest } else { full }, "{case}");
            assert_eq!(line(410.0, false)?, rest, "{case}");
        }
    }
    Ok(())
}

/// The highlight of egui's own scroll bars: over the handle's transition, at once where the
/// handle states that it has no fades (R13).
#[test]
fn eguis_own_scroll_bar_reads_no_transition_where_no_fades_are_stated()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::{NativeThemeUiExt as _, Role, RoleVariant};
    for (fades, time) in [("", 0.2), ("thumb.fades = \"none\"", 0.0)] {
        let atlas = patched_light(
            Preset::Adwaita,
            &format!(
                "[[widgets.scrollbar.rules]]\nstates = []\n\
                 thumb.transition = {{ duration_ms = 200, delay_ms = 0, timing = \"linear\" }}\n\
                 {fades}\n"
            ),
        )?;
        let ctx = egui::Context::default();
        atlas.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        let mut shown = None;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.native_scope(Role::Scrollbar, RoleVariant::Normal, |ui| {
                shown = Some(ui.style().animation_time);
            });
        });
        out.textures_delta.clear();
        assert_eq!(shown, Some(time), "{fades}");
    }
    Ok(())
}

/// `to_theme` builds each scheme from its own theme, which the atlas then holds
/// (`resolved_for`; `resolved_for` is `None`): the scheme's focus ring is
/// the one its theme's ring source builds, and its title bar frame fills from
/// the theme resolved for a window that is not active, where that theme states
/// a fill. The atlas's preferences are the light theme's context's, and a
/// reduced motion stops egui's animations.
#[test]
fn to_theme_builds_each_scheme_from_its_own_theme() -> Result<(), super::Unmapped> {
    use native_theme::{MotionPreference, WindowState};

    for &(key, preset) in PRESETS {
        let theme = Theme::preset(preset);
        let mut light_ctx = ThemeContext::light();
        light_ctx.motion = MotionPreference::Reduced;
        let contexts = [light_ctx, ThemeContext::dark()];
        let [light, dark] = contexts.clone().map(|ctx| theme.resolve(&ctx));
        let [light_inactive, dark_inactive] =
            contexts.map(|ctx| theme.resolve(&ctx.with_window_active(false)));
        let atlas = super::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
        assert!(atlas.accessibility().reduce_motion, "{key}");
        for (scheme, r, inactive) in [
            (egui::Theme::Light, &light, &light_inactive),
            (egui::Theme::Dark, &dark, &dark_inactive),
        ] {
            let at = format!("{key} {scheme:?}");
            assert_eq!(atlas.resolved_for(scheme), Some(r), "{at}");
            let ring = crate::plugin::build_focus_ring_from(
                &super::build::focus_ring_source(r)?,
                &mut Vec::new(),
            );
            assert_eq!(atlas.scheme(scheme).focus_ring, ring, "{at}");
            if let Some(fill) = super::build::fill(
                &inactive.window.title_bar(WindowState::default()),
                "window.title_bar(normal).fill",
                &mut Vec::new(),
            ) {
                assert_eq!(
                    atlas
                        .surface_frame(scheme, crate::Surface::WindowTitleBar)
                        .fill,
                    crate::convert::to_color32(fill),
                    "{at}"
                );
            }
            let animation_time = atlas.scheme(scheme).base.animation_time;
            match scheme {
                egui::Theme::Light => assert_eq!(animation_time, 0.0, "{at}"),
                egui::Theme::Dark => assert_eq!(
                    animation_time,
                    r.motion_tokens
                        .fast
                        .map_or(egui::Style::default().animation_time, |fast| {
                            fast.duration_ms as f32 / 1000.0
                        }),
                    "{at}"
                ),
            }
        }
    }
    Ok(())
}

/// A palette that locks the scheme (`Theme::with_palette`, catppuccin-mocha's dark) puts a
/// dark theme in the light slot: the slot's style starts from egui's own dark style, the
/// scheme the theme was resolved in (`context.scheme`), so egui draws it as dark
/// (`Visuals::dark_mode`, and the dark text transfer function, egui-0.37.0 `src/style.rs`,
/// `Visuals::dark`), not as the light slot's own; a theme of its own scheme keeps the slot's.
/// Where the theme states a coverage, the function is its curve under the theme's own text colour,
/// in either slot.
#[test]
fn a_slot_is_styled_in_the_scheme_its_theme_was_resolved_in()
-> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{Palette, ResolvedTheme, Scheme};
    let curve = |r: &ResolvedTheme, own: &egui::Visuals| {
        let stated = r.typography.rendering.coverage;
        stated
            .zip(r.colors.window.foreground)
            .and_then(|(coverage, text)| {
                let [red, green, blue, _] = text.to_srgb8();
                crate::style::coverage::transfer(coverage, [red, green, blue])
            })
            .unwrap_or(own.text_options.color_transfer_function)
    };
    let mocha = Palette::from_name("catppuccin-mocha").ok_or("catppuccin-mocha is bundled")?;
    assert_eq!(mocha.scheme, Scheme::Dark, "catppuccin-mocha is not dark");
    let dark_own = egui::Theme::Dark.default_style().visuals;
    let light_own = egui::Theme::Light.default_style().visuals;
    for &(key, preset) in PRESETS {
        let [light, light_inactive, dark, dark_inactive] =
            schemes(&Theme::preset(preset).with_palette(mocha.clone()));
        assert_eq!(
            light.scheme(),
            Scheme::Dark,
            "{key}: the palette did not lock dark"
        );
        let atlas = super::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
        for (slot, resolved) in [(egui::Theme::Light, &light), (egui::Theme::Dark, &dark)] {
            let visuals = &atlas.scheme(slot).base.visuals;
            assert!(visuals.dark_mode, "{key} {slot:?}: not drawn as dark");
            assert_eq!(
                visuals.text_options.color_transfer_function,
                curve(resolved, &dark_own),
                "{key} {slot:?}: not the dark text transfer function"
            );
        }
        let [light, light_inactive, dark, dark_inactive] = schemes(&Theme::preset(preset));
        let atlas = super::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
        let visuals = &atlas.scheme(egui::Theme::Light).base.visuals;
        assert!(
            !visuals.dark_mode,
            "{key}: its own light theme drawn as dark"
        );
        assert_eq!(
            visuals.text_options.color_transfer_function,
            curve(&light, &light_own),
            "{key}: its own light theme not in the light text transfer function"
        );
    }
    Ok(())
}

/// The atlas `to_theme` builds from `preset` with `patch` laid over it.
fn patched_light(
    preset: Preset,
    patch: &str,
) -> Result<crate::ThemeAtlas, Box<dyn std::error::Error>> {
    atlas_of(&Theme::preset(preset).with_patch(ThemePatch::from_toml(patch)?))
}

/// A row of a drop-down's open list whose theme states no `combo_box.row_padding` is padded by the
/// margin and the padding `combo_box.item(NONE)` states, 14 each side across and 3 and 7 above and
/// below, 5 by the pair rule; one stated goes before them, and the list row's own padding is taken
/// where the item states neither. Without the item's the list row's 20 is taken in the first case.
#[test]
fn a_drop_downs_row_takes_its_items_margin_and_padding() -> Result<(), Box<dyn std::error::Error>> {
    let list = "[[widgets.list.rules]]\n\
                row.padding = { top = 20.0, right = 20.0, bottom = 20.0, left = 20.0 }\n";
    let item = "[[widgets.combo_box.rules]]\n\
                item.margin = { top = 1.0, right = 3.0, bottom = 3.0, left = 5.0 }\n\
                item.padding = { top = 2.0, right = 11.0, bottom = 4.0, left = 9.0 }\n";
    let row = "[widgets.combo_box]\n\
               row_padding = { top = 8.0, right = 8.0, bottom = 8.0, left = 8.0 }\n";
    for (patch, want) in [
        (format!("{list}{item}"), egui::vec2(14.0, 5.0)),
        (format!("{row}{list}{item}"), egui::Vec2::splat(8.0)),
        (list.to_owned(), egui::Vec2::splat(20.0)),
    ] {
        let atlas = patched_light(Preset::Ios13, &patch)?;
        let cell = atlas
            .scheme(egui::Theme::Light)
            .cell(crate::Role::ComboBoxList, crate::RoleVariant::Normal);
        assert_eq!(cell.spacing.button_padding, want, "{patch}");
    }
    Ok(())
}

/// The atlas `to_theme` builds from `theme`, light and dark.
fn atlas_of(theme: &Theme) -> Result<crate::ThemeAtlas, Box<dyn std::error::Error>> {
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let atlas = super::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
    Ok(atlas)
}

/// The paths of the `Note::Unmapped` notes of the atlas built from kde-breeze with `body` laid
/// over the button's body, beyond kde-breeze's own (`known_notes`).
fn unmapped_paths(body: PartPatch) -> Result<Vec<&'static str>, Box<dyn std::error::Error>> {
    let patch = ThemePatch::new().button(native_theme::ButtonRule::new().body(body));
    let atlas = atlas_of(&Theme::preset(Preset::KdeBreeze).with_patch(patch))?;
    Ok(
        crate::known_notes::unknown(Preset::KdeBreeze, atlas.notes())
            .into_iter()
            .filter_map(|note| match note {
                crate::Note::Unmapped { path } => Some(*path),
                _ => None,
            })
            .collect(),
    )
}

/// Corners whose radii differ corner by corner are noted unmapped at their home, egui
/// rounding a widget by one radius; equal ones, and the preset's own, are not.
#[test]
fn per_corner_radii_that_differ_are_noted_unmapped() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{CornerCurve, CornerRadius, Corners};

    let per_corner = |top_left: f32, others: f32| Corners {
        radius: CornerRadius::PerCorner {
            top_left,
            top_right: others,
            bottom_right: others,
            bottom_left: others,
        },
        curve: CornerCurve::Circular,
    };
    assert_eq!(unmapped_paths(PartPatch::new())?, Vec::<&str>::new());
    assert_eq!(
        unmapped_paths(PartPatch::new().corners(per_corner(2.0, 6.0)))?,
        ["button.body(NONE).corners"]
    );
    assert_eq!(
        unmapped_paths(PartPatch::new().corners(per_corner(4.0, 4.0)))?,
        Vec::<&str>::new()
    );
    Ok(())
}

/// Concentric corners are noted unmapped at their home: egui knows no container radius to
/// take the inset from.
#[test]
fn concentric_corners_are_noted_unmapped() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{CornerCurve, CornerRadius, Corners};

    let concentric = Corners {
        radius: CornerRadius::Concentric {
            inset: 2.0,
            min_radius: 1.0,
        },
        curve: CornerCurve::Circular,
    };
    assert_eq!(
        unmapped_paths(PartPatch::new().corners(concentric))?,
        ["button.body(NONE).corners"]
    );
    Ok(())
}

/// A stroke stated per side that `Stroke::prevailing` does not reduce is noted unmapped at its
/// width's home, egui outlining a widget by one stroke.
#[test]
fn a_per_side_stroke_is_noted_unmapped() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        unmapped_paths(PartPatch::new().stroke(two_and_two()))?,
        ["button.body(NONE).stroke.width"]
    );
    Ok(())
}

/// Each form of a stated radius as the one-radius read takes it: a continuous curve drawn as
/// the circular corner of its radius (0.8.0 spec §10, rule 2), a pill as the largest radius egui
/// holds, which epaint clamps to half the shorter side, per-corner radii where the four are
/// one; per-corner radii that differ and a concentric radius, which needs the container's,
/// not. On a patched theme a continuous panel's radius reaches material-3's menu outline.
#[test]
fn every_radius_form_is_read_as_egui_rounds_it() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{CornerCurve, CornerRadius, Corners, PartStated, PartStyle};

    let part = |radius: CornerRadius, curve: CornerCurve| {
        let mut part = PartStyle::default();
        part.corners = Corners { radius, curve };
        part.stated |= PartStated::CORNERS;
        part
    };
    let per_corner = |top_left, top_right, bottom_right, bottom_left| CornerRadius::PerCorner {
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    };
    for curve in [CornerCurve::Circular, CornerCurve::Continuous] {
        let read = |radius| super::radius_of(&part(radius, curve));
        assert_eq!(read(CornerRadius::Uniform(4.0)), Some(4.0));
        assert_eq!(read(CornerRadius::None), Some(0.0));
        assert_eq!(read(CornerRadius::Pill), Some(255.0));
        assert_eq!(read(per_corner(3.0, 3.0, 3.0, 3.0)), Some(3.0));
        assert_eq!(read(per_corner(1.0, 2.0, 3.0, 4.0)), None);
        assert_eq!(
            read(CornerRadius::Concentric {
                inset: 2.0,
                min_radius: 1.0,
            }),
            None
        );
    }
    assert_eq!(super::radius_of(&PartStyle::default()), None);

    let panel =
        "[[widgets.menu.rules]]\npanel.corners = { radius = 4.0, curve = \"continuous\" }\n";
    let r = Theme::preset(Preset::Material3)
        .with_patch(ThemePatch::from_toml(panel)?)
        .resolve(&ThemeContext::light());
    assert_eq!(
        super::build::cell_source(&r, &mut Vec::new())
            .menu
            .outline
            .edge
            .radius,
        Some(4.0)
    );
    Ok(())
}

/// The atlas rounds the button by each form of its body's corners egui can draw, and notes
/// none of them: a pill by the largest radius egui holds (epaint clamps it to half the
/// shorter side), a continuous curve as the circular corner of its radius, per-corner radii
/// that are one by that radius.
#[test]
fn the_atlas_rounds_a_pill_a_continuous_curve_and_equal_corners()
-> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{ButtonRule, CornerCurve, CornerRadius, Corners};

    let rounded = |corners: Corners| -> Result<_, Box<dyn std::error::Error>> {
        let patch =
            ThemePatch::new().button(ButtonRule::new().body(PartPatch::new().corners(corners)));
        let atlas = atlas_of(&Theme::preset(Preset::KdeBreeze).with_patch(patch))?;
        let mut style = egui::Style::default();
        atlas
            .role_modifier(
                egui::Theme::Light,
                crate::Role::Button,
                crate::RoleVariant::Normal,
            )
            .apply(&mut style);
        let unmapped = crate::known_notes::unknown(Preset::KdeBreeze, atlas.notes())
            .into_iter()
            .any(|note| matches!(note, crate::Note::Unmapped { .. }));
        Ok((style.visuals.widgets.inactive.corner_radius, unmapped))
    };
    let equal = Corners {
        radius: CornerRadius::PerCorner {
            top_left: 3.0,
            top_right: 3.0,
            bottom_right: 3.0,
            bottom_left: 3.0,
        },
        curve: CornerCurve::Circular,
    };
    for (corners, want) in [
        (Corners::pill(), u8::MAX),
        (Corners::continuous(6.0), 6),
        (equal, 3),
    ] {
        assert_eq!(
            rounded(corners)?,
            (egui::CornerRadius::same(want), false),
            "{corners:?}"
        );
    }
    Ok(())
}

/// `text_area_frame` rounds the field by the corners egui can draw, a pill and per-corner radii
/// that are one, and returns a `Note::Unmapped` at `text_area.field(NONE).corners` for
/// per-corner radii that differ, which keep the scope's radius.
#[test]
fn the_text_area_frame_notes_the_corners_it_cannot_draw() -> Result<(), Box<dyn std::error::Error>>
{
    use native_theme::{CornerCurve, CornerRadius, Corners, InputRule};

    let per_corner = |top_left: f32, others: f32| Corners {
        radius: CornerRadius::PerCorner {
            top_left,
            top_right: others,
            bottom_right: others,
            bottom_left: others,
        },
        curve: CornerCurve::Circular,
    };
    let ctx = egui::Context::default();
    let id = egui::Id::unique("text-area-corners");
    let mut frames = Vec::new();
    for corners in [per_corner(4.0, 4.0), Corners::pill(), per_corner(2.0, 6.0)] {
        let patch =
            ThemePatch::new().text_area(InputRule::new().field(PartPatch::new().corners(corners)));
        let r = Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let _ = crate::install_tests::pass(&ctx, egui::RawInput::default(), |ui| {
            frames.push(super::text_area_frame(ui, id, &r));
        });
    }
    let [equal, pill, differ] = <[_; 3]>::try_from(frames).map_err(|_| "three frames")?;
    let (equal, pill, (_, differ)) = (equal?, pill?, differ?);
    assert_eq!(
        (equal.0.corner_radius, equal.1),
        (egui::CornerRadius::same(4), Vec::new())
    );
    assert_eq!(
        (pill.0.corner_radius, pill.1),
        (egui::CornerRadius::same(u8::MAX), Vec::new())
    );
    assert_eq!(
        differ,
        [crate::Note::unmapped("text_area.field(NONE).corners")]
    );
    Ok(())
}

/// The primary button in a disabled scope takes the fill and the label a rule states for the
/// primary button's disabled state (`button.body(primary + DISABLED)`,
/// `button.label(primary + DISABLED)`), not the plain button's.
#[test]
fn the_disabled_primary_button_reads_its_own_state() -> Result<(), Box<dyn std::error::Error>> {
    let rule = "[[widgets.button.rules]]\nstates = [\"disabled\"]\n";
    let plain = patched_light(
        Preset::KdeBreeze,
        &format!("{rule}body.fill = \"#ff00ff\"\nlabel.color = \"#00ff00\"\n"),
    )?;
    let primary = patched_light(
        Preset::KdeBreeze,
        &format!(
            "{rule}variant = \"primary\"\nbody.fill = \"#0000ff\"\nlabel.color = \"#ffff00\"\n"
        ),
    )?;
    let cell = primary
        .scheme(egui::Theme::Light)
        .cell(crate::Role::Button, crate::RoleVariant::Disabled);
    assert_eq!(cell.visuals.selection.bg_fill, egui::Color32::BLUE);
    assert_eq!(cell.visuals.selection.stroke.color, egui::Color32::YELLOW);
    let plain_primary = &plain
        .scheme(egui::Theme::Light)
        .cell(crate::Role::Button, crate::RoleVariant::Disabled)
        .visuals
        .selection;
    // a rule for every button's disabled state holds for the primary one too
    assert_eq!(
        plain_primary.bg_fill,
        egui::Color32::from_rgb(0xff, 0, 0xff)
    );
    Ok(())
}

/// A tool button's pressed outline is the one a rule states for `toolbar.button(PRESSED)`;
/// unstated, egui's own pressed outline (0.8.0 spec §10, rule 0), never the hovered one.
#[test]
fn a_tool_buttons_pressed_outline_is_its_own() -> Result<(), Box<dyn std::error::Error>> {
    let hover = "[[widgets.toolbar.rules]]\nstates = [\"hover\"]\n\
                 button.stroke = { width = 1.0, color = \"#ff00ff\" }\n";
    // a preset that states no pressed tool-button outline
    let (_, preset) = PRESETS
        .iter()
        .find(|(_, p)| {
            !Theme::preset(*p)
                .resolve(&ThemeContext::light())
                .toolbar
                .button(WidgetState::PRESSED)
                .from_state
                .contains(native_theme::PartStated::STROKE)
        })
        .ok_or("every preset states a pressed tool-button outline")?;
    let styles = patched_light(*preset, hover)?;
    let w = &styles
        .scheme(egui::Theme::Light)
        .cell(crate::Role::Toolbar, crate::RoleVariant::Normal)
        .visuals
        .widgets;
    let magenta = egui::Color32::from_rgb(0xff, 0, 0xff);
    assert_eq!(w.hovered.bg_stroke.color, magenta);
    let own = egui::Theme::Light.default_style().visuals.widgets;
    assert_eq!(w.active.bg_stroke.color, own.active.bg_stroke.color);
    let pressed = format!(
        "{hover}[[widgets.toolbar.rules]]\nstates = [\"pressed\"]\n\
         button.stroke = {{ width = 1.0, color = \"#00ff00\" }}\n"
    );
    let styles = patched_light(Preset::KdeBreeze, &pressed)?;
    let w = &styles
        .scheme(egui::Theme::Light)
        .cell(crate::Role::Toolbar, crate::RoleVariant::Normal)
        .visuals
        .widgets;
    assert_eq!(w.active.bg_stroke.color, egui::Color32::GREEN);
    Ok(())
}

/// The flat button `super::flat_button` lays over the light `Role::Button` `Normal` cell takes
/// under the pointer the outline a rule for the flat variant states for `HOVER`, pressed the one
/// it states for `PRESSED`, never the one for `FOCUS_VISIBLE` (a keyboard focus is the install
/// plugin's ring), and its stated fills, never the push button's
/// cell's; a flat button stating none of them is egui's own hovered and pressed outline, fill
/// and label (0.8.0 spec §10, rule 0).
#[test]
fn a_flat_buttons_states_are_its_own() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{ButtonRule, ButtonVariant};

    let [magenta, green, blue] = [[0xff, 0, 0xff], [0, 0xff, 0], [0, 0, 0xff]]
        .map(|[r, g, b]| egui::Color32::from_rgb(r, g, b));
    let flat = |state: WidgetState, body: PartPatch| {
        ButtonRule::new()
            .variant(ButtonVariant::Flat)
            .states(state)
            .body(body)
    };
    let pen = |width: f32, [r, g, b]: [f32; 3]| Stroke::uniform(width, Color::new(r, g, b, 1.0));
    let patch = ThemePatch::new()
        .button(flat(
            WidgetState::HOVER,
            PartPatch::new()
                .stroke(pen(3.0, [1.0, 0.0, 1.0]))
                .fill(Paint::Solid(Color::new(0.0, 0.0, 1.0, 1.0))),
        ))
        .button(flat(
            WidgetState::PRESSED,
            PartPatch::new().stroke(pen(4.0, [0.0, 1.0, 0.0])),
        ))
        .button(flat(
            WidgetState::FOCUS_VISIBLE,
            PartPatch::new().stroke(pen(5.0, [1.0, 0.0, 0.0])),
        ));
    let own = egui::Theme::Light.default_style().visuals.widgets;
    for &(key, preset) in PRESETS {
        let theme = Theme::preset(preset).with_patch(patch.clone());
        let r = theme.resolve(&ThemeContext::light());
        let mut visuals = atlas_of(&theme)?
            .scheme(egui::Theme::Light)
            .cell(crate::Role::Button, crate::RoleVariant::Normal)
            .visuals
            .clone();
        let cell = visuals.widgets.clone();
        let notes = super::flat_button(&r, egui::Theme::Light, &mut visuals);
        assert!(notes.is_empty(), "{key}: {notes:?}");
        let w = &visuals.widgets;
        assert_eq!(
            w.hovered.bg_stroke,
            egui::Stroke::new(3.0, magenta),
            "{key}"
        );
        assert_eq!(w.hovered.weak_bg_fill, blue, "{key}");
        assert_eq!(w.active.bg_stroke, egui::Stroke::new(4.0, green), "{key}");
        assert_eq!(
            w.inactive, cell.inactive,
            "{key}: the resting entry is the scope's"
        );
        assert_ne!(
            cell.hovered.bg_stroke, w.hovered.bg_stroke,
            "{key}: the push button's cell has the flat outline, so this proves nothing"
        );

        // Every preset states the flat button's states (a rule that names no variant is the
        // flat button's too), so the unstated case is a flat button stating none.
        let mut bare = cell.clone();
        let mut notes = Vec::new();
        crate::style::variants::flat_cell(
            &mut bare,
            &crate::style::variants::FlatButton {
                fill: [None; 2],
                label: [None; 2],
                state_border: [None; 2],
                align: crate::style::line::LineAlign::Outside,
            },
            crate::style::states::Unstated::Egui(&own),
            &mut notes,
        );
        assert!(notes.is_empty(), "{key}: {notes:?}");
        for (entry, stock, state) in [
            (&bare.hovered, &own.hovered, "hovered"),
            (&bare.active, &own.active, "pressed"),
        ] {
            assert_eq!(
                (entry.bg_stroke, entry.weak_bg_fill, entry.fg_stroke.color),
                (stock.bg_stroke, stock.weak_bg_fill, stock.fg_stroke.color),
                "{key}: a flat button stating nothing {state} is egui's own there"
            );
        }
    }
    Ok(())
}

/// A focus indicator that is not a ring is none the plugin's ring can draw: `to_theme` is
/// `Unmapped` at `focus_ring.kind`, as iced's ring is.
#[test]
fn a_focus_indicator_that_is_not_a_ring_is_unmapped() -> Result<(), super::Unmapped> {
    use native_theme::FocusKind;

    for &(key, preset) in PRESETS {
        let theme = Theme::preset(preset);
        let [mut light, light_inactive, dark, dark_inactive] = [
            ThemeContext::light(),
            ThemeContext::light().with_window_active(false),
            ThemeContext::dark(),
            ThemeContext::dark().with_window_active(false),
        ]
        .map(|ctx| theme.resolve(&ctx));
        super::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
        for kind in [FocusKind::Fill, FocusKind::Underline] {
            light.focus_ring.kind = kind;
            assert_eq!(
                super::to_theme(&light, &light_inactive, &dark, &dark_inactive).err(),
                Some(super::Unmapped("focus_ring.kind")),
                "{key} {kind:?}"
            );
        }
    }
    Ok(())
}

/// Audit m3: a pressed default button takes what the theme states for `button.body(DEFAULT |
/// PRESSED)`: under kde-breeze, whose pressed rule comes after its default one, the plain
/// button's pressed fill, as Breeze draws it; a patch stating a pressed default fill of its own
/// gives that one.
#[test]
fn a_pressed_default_button_takes_its_stated_look() -> Result<(), Box<dyn std::error::Error>> {
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let button = super::default_button(&r)?.ok_or("kde-breeze's default button")?;
    let pressed = super::state_fill_of(&r.button.body(WidgetState::PRESSED), "pressed")?;
    assert!(pressed.is_some());
    assert_eq!(button.pressed_fill, pressed, "the plain pressed fill");
    assert_ne!(Some(button.fill), pressed, "the default fill differs");
    let patch = ThemePatch::from_toml(
        "[[widgets.button.rules]]\nstates = [\"default\", \"pressed\"]\nbody.fill = \"#ff00ff\"\n",
    )?;
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let button = super::default_button(&r)?.ok_or("kde-breeze's default button")?;
    assert_eq!(
        button.pressed_fill,
        Some(egui::Color32::from_rgb(0xff, 0, 0xff))
    );
    Ok(())
}

/// A default button whose fill a rule states is mapped on every preset: each property the
/// theme states is its own, each it leaves unstated egui's own resting button's, a hovered or
/// focused frame colour egui's own hovered or `active` one's (0.8.0 spec §10, rule 0), never an
/// `Unmapped`.
#[test]
fn a_default_buttons_unstated_properties_are_eguis_own() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::PartStated;

    let fill = "[[widgets.button.rules]]\nstates = [\"default\"]\nbody.fill = \"#ff00ff\"\n";
    // a DEFAULT rule stating no frame: no frame at rest (0.8.0 spec §10, rule 2)
    let none = format!("{fill}body.stroke = \"none\"\n");
    let [
        mut own_text,
        mut own_frame,
        mut own_width,
        mut own_hover,
        mut own_hover_width,
    ] = [0; 5];
    for patch in [fill, none.as_str()] {
        let patch = ThemePatch::from_toml(patch)?;
        for &(key, preset) in PRESETS {
            for (ctx, scheme) in [
                (ThemeContext::light(), egui::Theme::Light),
                (ThemeContext::dark(), egui::Theme::Dark),
            ] {
                let r = Theme::preset(preset)
                    .with_patch(patch.clone())
                    .resolve(&ctx);
                let at = format!("{key} {scheme:?}");
                let button = super::default_button(&r)?.ok_or(at.clone())?;
                let stock = scheme.default_style().visuals.widgets;
                let b = &r.button;
                assert_eq!(button.fill, egui::Color32::from_rgb(0xff, 0, 0xff), "{at}");
                let text = super::text_color_of(&b.label(WidgetState::DEFAULT));
                own_text += usize::from(text.is_none());
                assert_eq!(
                    button.text,
                    text.unwrap_or(stock.inactive.fg_stroke.color),
                    "{at}"
                );
                let body = b.body(WidgetState::DEFAULT);
                let frame = if body.stated.contains(PartStated::STROKE) {
                    super::stroke_color_of(&body).unwrap_or(egui::Color32::TRANSPARENT)
                } else {
                    own_frame += 1;
                    stock.inactive.bg_stroke.color
                };
                assert_eq!(button.stroke.color, frame, "{at}");
                let width = super::stroke_width_of(&body);
                own_width += usize::from(width.is_none());
                let width = width.unwrap_or(stock.inactive.bg_stroke.width);
                assert_eq!(button.stroke.width, width, "{at}");
                // a hovered frame stated as none is no line (0.8.0 spec §10, rule 2)
                let hover = b.body(WidgetState::HOVER);
                if hover.from_state.contains(PartStated::STROKE) {
                    let stated =
                        super::state_stroke_color_of(&hover).unwrap_or(egui::Color32::TRANSPARENT);
                    assert_eq!(button.hover_stroke.color, stated, "{at}");
                } else {
                    own_hover += 1;
                    assert_eq!(
                        button.hover_stroke.color, stock.hovered.bg_stroke.color,
                        "{at}"
                    );
                }
                // the hovered width is its own state's, egui's own where the theme states none
                if hover.from_state.contains(PartStated::STROKE) {
                    let stated = super::stroke_width_of(&hover).ok_or(at.clone())?;
                    assert_eq!(button.hover_stroke.width, stated, "{at}");
                } else {
                    own_hover_width += 1;
                    assert_eq!(
                        button.hover_stroke.width, stock.hovered.bg_stroke.width,
                        "{at}"
                    );
                }
            }
        }
    }
    // the presets' and patches' cases, both kinds of hovered frame among them where a preset
    // gives each; each unstated value alone is `each_unstated_default_button_value_is_eguis_own`'s
    assert!(
        own_hover < 4 * PRESETS.len(),
        "no preset states the hovered frame"
    );
    let fallbacks = [own_text, own_frame, own_width, own_hover, own_hover_width];
    println!("label, frame, width, hovered frame, hovered width fallbacks: {fallbacks:?}");
    Ok(())
}

/// No bundled preset leaves the default button's label colour, frame colour or frame width
/// unstated, and a patch cannot unstate one: with each of them unstated, the default button
/// takes egui's own resting button's, and its hovered and focused frames egui's own hovered and
/// `active` ones (0.8.0 spec §10, rule 0).
#[test]
fn each_unstated_default_button_value_is_eguis_own() {
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let stock = scheme.default_style().visuals.widgets;
        let reads = super::DefaultButtonReads {
            fill: egui::Color32::BLUE,
            text: None,
            width: None,
            frame: None,
            hover: None,
            focus: None,
            hover_width: None,
            focus_width: None,
            pressed_fill: None,
            pressed_text: None,
        };
        let button = super::default_button_of(&reads, &stock);
        assert_eq!(button.fill, egui::Color32::BLUE);
        assert_eq!(button.text, stock.inactive.fg_stroke.color, "{scheme:?}");
        assert_eq!(button.stroke, stock.inactive.bg_stroke, "{scheme:?}");
        assert_eq!(button.hover_stroke, stock.hovered.bg_stroke, "{scheme:?}");
        assert_eq!(button.focus_stroke, stock.active.bg_stroke, "{scheme:?}");
    }
}

/// A DEFAULT rule stating the frame as none draws no frame at rest, whatever the resting
/// button's width (0.8.0 spec §10, rule 2), and leaves the hovered and focused frames to their own
/// states.
#[test]
fn a_default_button_stated_without_a_frame_has_none_at_rest()
-> Result<(), Box<dyn std::error::Error>> {
    let patch = "[[widgets.button.rules]]\nstates = [\"default\"]\n\
                 body.fill = \"#ff00ff\"\nbody.stroke = \"none\"\n";
    for &(key, preset) in PRESETS {
        let r = Theme::preset(preset)
            .with_patch(ThemePatch::from_toml(patch)?)
            .resolve(&ThemeContext::light());
        let button = super::default_button(&r)?.ok_or(key)?;
        assert_eq!(
            button.stroke,
            egui::Stroke::new(0.0, egui::Color32::TRANSPARENT),
            "{key}"
        );
    }
    Ok(())
}

/// A rule stating the checked box's hovered outline as none (`indicator(HOVER).stroke`) draws
/// the hovered checked box with no outline: width 0, not egui's own 1.0 (0.8.0 spec §10,
/// rules 0, 2).
#[test]
fn a_checked_boxs_hovered_outline_stated_as_none_is_no_line()
-> Result<(), Box<dyn std::error::Error>> {
    let hover = "[[widgets.checkbox.rules]]\nstates = [\"hover\"]\nindicator.stroke = \"none\"\n";
    for &(key, preset) in PRESETS {
        let atlas = patched_light(preset, hover)?;
        let w = &atlas
            .scheme(egui::Theme::Light)
            .cell(crate::Role::Checkbox, crate::RoleVariant::Selected)
            .visuals
            .widgets;
        assert_eq!(w.hovered.bg_stroke.width, 0.0, "{key}");
    }
    Ok(())
}

/// The atlas of `preset` with its check box's indicator fill and stroke stated for no state at
/// `DISABLED`, in each of the four contexts: a rule of no required state, forbidding every state
/// but `DISABLED` a rest query's look depends on, restates that context's fill and stroke at
/// rest, so they stay as the preset gives them and the `from_state` bits of those queried at
/// `DISABLED` are cleared (0.8.0 spec §2, `from_state`: a rule without required states clears it).
fn disabled_unstated_atlas(
    preset: Preset,
) -> Result<(crate::ThemeAtlas, native_theme::ResolvedTheme), Box<dyn std::error::Error>> {
    use native_theme::CheckboxRule;
    let others = WidgetState::CHECKED
        | WidgetState::INDETERMINATE
        | WidgetState::HOVER
        | WidgetState::PRESSED;
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| {
        let mut r = Theme::preset(preset).resolve(&ctx);
        let rest = r.checkbox.indicator(WidgetState::NONE);
        r.apply_patch(
            &ThemePatch::new().checkbox(
                CheckboxRule::new()
                    .not_states(others)
                    .indicator(PartPatch::new().fill(rest.fill).stroke(rest.stroke)),
            ),
        );
        r
    });
    let atlas = super::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
    Ok((atlas, light))
}

/// A disabled button draws the outline a rule states for the disabled state
/// (`button.body(DISABLED).stroke`), as gpui and iced do (0.8.0 spec §10, rule 0): windows-11 under
/// high contrast, the grey text (`ButtonBorderBrushDisabled`, SystemColorGrayTextColor,
/// Button_themeresources.xaml:89 at microsoft-ui-xaml 8463f45); outside it, where no rule states
/// one, the resting outline, which egui dims by `disabled_alpha` alone.
#[test]
fn a_disabled_buttons_stated_outline_is_drawn() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{Contrast, OsColors, Scheme, SystemOverrides};
    let gray = Color::from_srgb8(0, 0, 5, 0xff);
    let mut colors = OsColors::default();
    colors.disabled_text = Some(gray);
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Light, Contrast::High), colors)];
    let theme = Theme::preset(Preset::Windows11).with_system_overrides(system);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx.with_contrast(Contrast::High)));
    assert_eq!(light.context.contrast, Contrast::High);
    let atlas = super::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
    let entry = |atlas: &crate::ThemeAtlas, variant| {
        atlas
            .scheme(egui::Theme::Light)
            .cell(crate::Role::Button, variant)
            .visuals
            .widgets
            .inactive
    };
    assert_eq!(
        entry(&atlas, crate::RoleVariant::Disabled).bg_stroke,
        egui::Stroke::new(light.layout.border_width, super::to_color32(gray))
    );
    let stock = atlas_of(&Theme::preset(Preset::Windows11))?;
    assert_eq!(
        entry(&stock, crate::RoleVariant::Disabled).bg_stroke,
        entry(&stock, crate::RoleVariant::Normal).bg_stroke
    );
    Ok(())
}

/// A disabled check box, checked or not, draws the outline a rule states for the disabled
/// state (`indicator(DISABLED).stroke`), its width and colour; where none does, it keeps its
/// resting outline, which egui dims by `disabled_alpha` alone (0.8.0 spec §2, `from_state`; §10,
/// rule 0): on every preset, each patched to state neither the disabled indicator's fill nor
/// its stroke ([`disabled_unstated_atlas`]), as every bundled preset states one; the checked box
/// still draws the outline a rule for `DISABLED | CHECKED` states, which the query at that state
/// asking `DISABLED` says (0.8.0 spec §2, `from_state`, the two queries), as the unpatched preset
/// draws it (kde-breeze's frame, windows-11's outline).
#[test]
fn a_disabled_boxs_stated_outline_is_drawn() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::PartStated;

    let rule = "[[widgets.checkbox.rules]]\nstates = [\"disabled\"]\n\
                indicator.stroke = { width = 3.0, color = \"#ff00ff\" }\n";
    let magenta = egui::Color32::from_rgb(0xff, 0x00, 0xff);
    let mut asked = 0;
    for &(key, preset) in PRESETS {
        let cells = |atlas: &crate::ThemeAtlas| {
            let styles = atlas.scheme(egui::Theme::Light);
            [
                crate::RoleVariant::Normal,
                crate::RoleVariant::Selected,
                crate::RoleVariant::Disabled,
                crate::RoleVariant::SelectedDisabled,
            ]
            .map(|variant| {
                styles
                    .cell(crate::Role::Checkbox, variant)
                    .visuals
                    .widgets
                    .inactive
            })
        };
        let [_, _, disabled, checked] = cells(&patched_light(preset, rule)?);
        for (name, entry) in [("unchecked", disabled), ("checked", checked)] {
            assert_eq!(
                entry.bg_stroke,
                egui::Stroke::new(3.0, magenta),
                "{key}: the {name} disabled box"
            );
        }
        let (atlas, r) = disabled_unstated_atlas(preset)?;
        let stated = r.checkbox.indicator(WidgetState::DISABLED);
        assert!(
            !stated
                .from_state
                .intersects(PartStated::STROKE | PartStated::FILL),
            "{key}: patched, it still states a disabled indicator's stroke or fill"
        );
        let [normal, selected, disabled, checked] = cells(&atlas);
        assert_eq!(disabled.bg_stroke, normal.bg_stroke, "{key}: unchecked");
        let own = r.checkbox.indicator(
            native_theme::StyleQuery::new(WidgetState::DISABLED | WidgetState::CHECKED)
                .asking(WidgetState::DISABLED),
        );
        if own.from_state.contains(PartStated::STROKE) {
            asked += 1;
            let [_, _, _, stock] = cells(&patched_light(preset, "")?);
            assert_eq!(
                checked.bg_stroke, stock.bg_stroke,
                "{key}: checked, its rule for DISABLED | CHECKED"
            );
        } else {
            assert_eq!(checked.bg_stroke, selected.bg_stroke, "{key}: checked");
        }
    }
    assert!(
        asked > 0 && asked < PRESETS.len(),
        "{asked} presets state the disabled checked box's outline by a rule for DISABLED | CHECKED: \
         the test reaches one branch only"
    );
    Ok(())
}

/// A disabled checked box is lettered in `checkbox.label(DISABLED|CHECKED)` where a rule for
/// `DISABLED` states it by 0.8.0 spec §2's two queries (`label(DISABLED)`, or
/// `label(DISABLED|CHECKED)` asking `DISABLED`), else as the unchecked disabled box, and its mark,
/// falling back to the label on a disabled fill the theme states, with it
/// (`style::variants::selected_disabled_cell`). On every preset with the label and the mark first
/// stated with no state, and a disabled fill: (i) a rule for `DISABLED | CHECKED` alone letters the
/// checked box and its mark, and leaves the unchecked one; (ii) a rule for `CHECKED` alone states
/// nothing for `DISABLED`, and the checked box is lettered as with no such rule.
#[test]
fn a_rule_for_disabled_and_checked_letters_the_disabled_checked_box()
-> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{IconStated, StyleQuery};
    let magenta = egui::Color32::from_rgb(0xff, 0x00, 0xff);
    let base = "[[widgets.checkbox.rules]]\nstates = []\nlabel.color = \"#101010\"\n\
                checkmark.color = \"#303030\"\n\
                [[widgets.checkbox.rules]]\nstates = [\"disabled\"]\n\
                indicator.fill = \"#202020\"\n";
    let ruled = |states: &str| {
        format!(
            "{base}[[widgets.checkbox.rules]]\nstates = [{states}]\nlabel.color = \"#ff00ff\"\n"
        )
    };
    let cell = |atlas: &crate::ThemeAtlas, variant| {
        atlas
            .scheme(egui::Theme::Light)
            .cell(crate::Role::Checkbox, variant)
            .visuals
            .clone()
    };
    for &(key, preset) in PRESETS {
        let both = patched_light(preset, &ruled("\"disabled\", \"checked\""))?;
        let checked = cell(&both, crate::RoleVariant::SelectedDisabled);
        assert_eq!(
            checked.override_text_color,
            Some(magenta),
            "(i) {key}: checked"
        );
        let unchecked = cell(&both, crate::RoleVariant::Disabled);
        assert_ne!(
            unchecked.override_text_color,
            Some(magenta),
            "(i) {key}: unchecked"
        );
        let r = Theme::preset(preset)
            .with_patch(ThemePatch::from_toml(&ruled("\"disabled\", \"checked\""))?)
            .resolve(&ThemeContext::light());
        let off_on = StyleQuery::new(WidgetState::DISABLED | WidgetState::CHECKED)
            .asking(WidgetState::DISABLED);
        assert!(
            ![
                r.checkbox.checkmark(WidgetState::DISABLED),
                r.checkbox.checkmark(off_on),
            ]
            .iter()
            .any(|mark| mark.from_state.contains(IconStated::COLOR)),
            "(i) {key}: patched, it still states a disabled mark"
        );
        assert_eq!(
            checked.widgets.inactive.fg_stroke.color, magenta,
            "(i) {key}: the mark"
        );
        let alone = cell(
            &patched_light(preset, &ruled("\"checked\""))?,
            crate::RoleVariant::SelectedDisabled,
        );
        let stock = cell(
            &patched_light(preset, base)?,
            crate::RoleVariant::SelectedDisabled,
        );
        assert_eq!(
            alone.override_text_color, stock.override_text_color,
            "(ii) {key}: checked"
        );
    }
    Ok(())
}

/// The mixed box `super::mixed_checkbox` lays over the light `Role::Checkbox` `Normal` cell of
/// `preset` with `patch` laid over it, with the 0.8.0 light theme it lays it from.
fn mixed_over_normal(
    preset: Preset,
    patch: &str,
) -> Result<(egui::Visuals, egui::Visuals, native_theme::ResolvedTheme), Box<dyn std::error::Error>>
{
    let atlas = patched_light(preset, patch)?;
    let normal = atlas
        .scheme(egui::Theme::Light)
        .cell(crate::Role::Checkbox, crate::RoleVariant::Normal)
        .visuals
        .clone();
    let r = Theme::preset(preset)
        .with_patch(ThemePatch::from_toml(patch)?)
        .resolve(&ThemeContext::light());
    let mut mixed = normal.clone();
    let notes = super::mixed_checkbox(&r, egui::Theme::Light, &mut mixed);
    assert!(notes.is_empty(), "{preset:?}: {notes:?}");
    Ok((normal, mixed, r))
}

/// The mixed box takes what a rule states for `INDETERMINATE` at rest, and under the pointer and
/// pressed what a rule states for `HOVER` or `PRESSED` asked alone, the combined state's value;
/// where none does, egui's own treatment of the hover or the press, as the checked box takes it
/// (0.8.0 spec §2, `from_state`, the first of its two queries, the flag alone; the second, the
/// combined state asking it, is [`a_rule_for_two_flags_states_the_value_for_the_flag_asked`]'s;
/// §10, rule 0): on every preset with the same fill and outline stated for `CHECKED` and for
/// `INDETERMINATE`, the mixed box's hovered and pressed fill and outline colour are the checked
/// cell's, and where `indicator(HOVER)` states no fill, egui's own hovered one where egui's
/// changes between rest and hover, else the mixed fill. A rule for `HOVER` and one for `HOVER`
/// with `INDETERMINATE` give the latter.
#[test]
fn the_mixed_box_under_the_pointer_asks_the_state_alone() -> Result<(), Box<dyn std::error::Error>>
{
    use native_theme::{IconStated, PartStated};

    let [magenta, green, blue, cyan] =
        [[0xff, 0, 0xff], [0, 0xff, 0], [0, 0, 0xff], [0, 0xff, 0xff]]
            .map(|[r, g, b]| egui::Color32::from_rgb(r, g, b));
    let look = "indicator.fill = \"#ff00ff\"\n\
                indicator.stroke = { width = 3.0, color = \"#00ff00\" }\n";
    let rules = format!(
        "[[widgets.checkbox.rules]]\nstates = [\"indeterminate\"]\n{look}checkmark.color = \"#0000ff\"\n\
         [[widgets.checkbox.rules]]\nstates = [\"checked\"]\n{look}"
    );
    let stock = egui::Theme::Light.default_style().visuals.widgets;
    let mut unstated_hover = 0;
    for &(key, preset) in PRESETS {
        let (_, mixed, r) = mixed_over_normal(preset, &rules)?;
        let w = &mixed.widgets;
        assert_eq!(w.inactive.bg_fill, magenta, "{key}: the mixed fill");
        assert_eq!(
            w.inactive.bg_stroke,
            egui::Stroke::new(3.0, green),
            "{key}: the mixed outline"
        );
        assert_eq!(w.inactive.fg_stroke.color, blue, "{key}: the mixed mark");
        let checked = patched_light(preset, &rules)?;
        let checked = &checked
            .scheme(egui::Theme::Light)
            .cell(crate::Role::Checkbox, crate::RoleVariant::Selected)
            .visuals
            .widgets;
        for (name, state, m, c) in [
            ("hovered", WidgetState::HOVER, w.hovered, checked.hovered),
            ("pressed", WidgetState::PRESSED, w.active, checked.active),
        ] {
            let alone = r.checkbox.indicator(state).from_state;
            if alone.contains(PartStated::FILL) {
                let combined = r.checkbox.indicator(state | WidgetState::INDETERMINATE);
                assert_eq!(
                    Some(m.bg_fill),
                    super::fill_of(&combined, "combined")?,
                    "{key}: the {name} fill stated for the state"
                );
            } else {
                assert_eq!(m.bg_fill, c.bg_fill, "{key}: the {name} fill");
            }
            if !alone.contains(PartStated::STROKE) {
                assert_eq!(
                    m.bg_stroke.color, c.bg_stroke.color,
                    "{key}: the {name} outline"
                );
            }
        }
        if !r
            .checkbox
            .indicator(WidgetState::HOVER)
            .from_state
            .contains(PartStated::FILL)
        {
            unstated_hover += 1;
            let own = if stock.hovered.bg_fill == stock.inactive.bg_fill {
                magenta
            } else {
                stock.hovered.bg_fill
            };
            assert_eq!(w.hovered.bg_fill, own, "{key}: egui's own hover");
        }
        if !r
            .checkbox
            .checkmark(WidgetState::HOVER)
            .from_state
            .contains(IconStated::COLOR)
        {
            let own = if stock.hovered.fg_stroke.color == stock.inactive.fg_stroke.color {
                blue
            } else {
                stock.hovered.fg_stroke.color
            };
            assert_eq!(w.hovered.fg_stroke.color, own, "{key}: the hovered mark");
        }

        let hover = format!(
            "{rules}[[widgets.checkbox.rules]]\nstates = [\"hover\"]\nindicator.fill = \"#ffff00\"\n\
             [[widgets.checkbox.rules]]\nstates = [\"hover\", \"indeterminate\"]\n\
             indicator.fill = \"#00ffff\"\n"
        );
        let (_, mixed, _) = mixed_over_normal(preset, &hover)?;
        assert_eq!(
            mixed.widgets.hovered.bg_fill, cyan,
            "{key}: the fill stated for the hover and the mixed state"
        );
    }
    assert!(
        unstated_hover > 0,
        "no preset leaves the hovered indicator's fill unstated"
    );
    Ok(())
}

/// On every preset that states nothing for `INDETERMINATE`, the mixed box is the checked cell's
/// in every entry, its mark in the checked mark's colour ([`super::mixed_checkbox_state`]); a rule
/// that states the mixed box's fill alone makes the mixed state the one asked.
#[test]
fn a_mixed_box_no_rule_states_is_the_checked_box() -> Result<(), Box<dyn std::error::Error>> {
    let mut silent = 0;
    for &(key, preset) in PRESETS {
        let (_, mixed, r) = mixed_over_normal(preset, "")?;
        if super::mixed_checkbox_state(&r) == WidgetState::INDETERMINATE {
            continue;
        }
        silent += 1;
        let checked = patched_light(preset, "")?;
        let checked = &checked
            .scheme(egui::Theme::Light)
            .cell(crate::Role::Checkbox, crate::RoleVariant::Selected)
            .visuals
            .widgets;
        let w = &mixed.widgets;
        for (name, m, c) in [
            ("resting", w.inactive, checked.inactive),
            ("hovered", w.hovered, checked.hovered),
            ("pressed", w.active, checked.active),
        ] {
            assert_eq!(m.bg_fill, c.bg_fill, "{key}: the {name} fill");
            assert_eq!(m.bg_stroke, c.bg_stroke, "{key}: the {name} outline");
        }
        assert_eq!(
            w.inactive.fg_stroke.color, checked.inactive.fg_stroke.color,
            "{key}: the mark"
        );
        let rule = "[[widgets.checkbox.rules]]\nstates = [\"indeterminate\"]\nindicator.fill = \"#ff00ff\"\n";
        let (_, mixed, r) = mixed_over_normal(preset, rule)?;
        assert_eq!(
            super::mixed_checkbox_state(&r),
            WidgetState::INDETERMINATE,
            "{key}"
        );
        let magenta = egui::Color32::from_rgb(0xff, 0, 0xff);
        assert_eq!(mixed.widgets.inactive.bg_fill, magenta, "{key}: stated");
    }
    assert!(silent > 0, "every preset states a mixed box");
    Ok(())
}

/// Over every preset, light and dark, the disabled text on the fill of each chosen part whose
/// label nothing else dims either reads there as on the part not chosen or is clearly lost, no
/// case near the two tolerances of [`super::disabled_label`]; only where it is lost, both macOS
/// presets' fills, does the part keep its selected label.
#[test]
fn the_disabled_text_is_clearly_read_or_lost_on_a_chosen_fill()
-> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{ListQuery, StyleQuery, TabQuery, TextStated};
    type Part<'a> = &'a dyn Fn(StyleQuery) -> native_theme::PartStyle;
    type Label<'a> = &'a dyn Fn(StyleQuery) -> native_theme::TextStyle;
    let off = WidgetState::SELECTED | WidgetState::DISABLED;
    let (mut table, mut near, mut kept) = (Vec::new(), Vec::new(), Vec::new());
    for &(key, preset) in PRESETS {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(preset).resolve(&ctx);
            let tab = |q: StyleQuery| TabQuery::new(q.state).asking(q.asked);
            let list = |q: StyleQuery| ListQuery::new(q.state).asking(q.asked);
            let (dim, sc) = (r.colors.disabled_opacity, &r.segmented_control);
            let segments = sc.disabled_opacity.unwrap_or(dim);
            let dead = StyleQuery::new(WidgetState::DISABLED);
            let parts: [(&str, f32, native_theme::PartStyle, Part<'_>, Label<'_>); 4] = [
                (
                    "tab",
                    dim,
                    r.tab.bar(tab(dead)),
                    &|q| r.tab.tab(tab(q)),
                    &|q| r.tab.label(tab(q)),
                ),
                (
                    "side bar item",
                    dim,
                    r.sidebar.container(dead),
                    &|q| r.sidebar.item(q),
                    &|q| r.sidebar.item_label(q),
                ),
                (
                    "column title",
                    dim,
                    r.list.header(list(dead)),
                    &|q| r.list.header(list(q)),
                    &|q| r.list.header_label(list(q)),
                ),
                (
                    "segment",
                    segments,
                    sc.track(dead),
                    &|q| sc.segment(q),
                    &|q| sc.label(q),
                ),
            ];
            for (name, alpha, under, part, label) in parts {
                let ruled = label(StyleQuery::new(off).asking(WidgetState::DISABLED)).from_state;
                if alpha < 1.0 || ruled.contains(TextStated::COLOR) {
                    continue;
                }
                let ground = super::fill_of(&under, "the ground")?.unwrap_or_default();
                let [on, rest] = super::disabled_contrast(&r, off, ground, part);
                let quotient = on / rest;
                let ink = super::disabled_label(&r, off, alpha, ground, part, label).color;
                let selected = label(StyleQuery::new(WidgetState::SELECTED)).color;
                let at = (key, r.scheme(), name);
                let stays = ink == selected;
                if stays {
                    kept.push(at);
                }
                assert!(
                    stays || ink == r.colors.disabled_text,
                    "{at:?}: another colour"
                );
                let line = format!("{at:?}: {on:.2} on the fill, {rest:.2} at rest, {quotient:.3}");
                let lost = quotient >= 0.95 || quotient <= 0.885;
                let reads = on <= 1.8 || on >= 2.2;
                if on < 2.0 && !lost || quotient < 0.9 && !reads {
                    near.push(line.clone());
                }
                table.push(format!("{line}, its own {stays}"));
            }
        }
    }
    let table = table.join("\n");
    assert!(near.is_empty(), "near a tolerance: {near:#?}");
    let (light, dark) = (native_theme::Scheme::Light, native_theme::Scheme::Dark);
    let want = [
        ("macos-monterey", light, "side bar item"),
        ("macos-monterey", dark, "tab"),
        ("macos-monterey", dark, "side bar item"),
        ("macos-monterey", dark, "segment"),
        ("macos-tahoe", light, "tab"),
        ("macos-tahoe", light, "side bar item"),
        ("macos-tahoe", light, "segment"),
        ("macos-tahoe", dark, "tab"),
        ("macos-tahoe", dark, "side bar item"),
        ("macos-tahoe", dark, "segment"),
        // its chosen tab is neutral, where the disabled text is read
        ("macos-golden-gate", light, "side bar item"),
        ("macos-golden-gate", light, "segment"),
        ("macos-golden-gate", dark, "side bar item"),
        ("macos-golden-gate", dark, "segment"),
    ];
    assert_eq!(kept, want, "keep their selected label:\n{table}");
    Ok(())
}

/// Over every preset a label is lettered, disabled, in `colors.disabled_text` where no rule for
/// `DISABLED` colours it and nothing fades it, a chosen tab's but where that text is lost on its
/// fill, and in the theme's own answer in any other case: faded, enabled, or with a rule of its
/// own.
#[test]
fn a_disabled_label_nothing_dims_is_the_disabled_text() -> Result<(), Box<dyn std::error::Error>> {
    let rule = "[[widgets.tab.rules]]\nstates = [\"disabled\"]\nlabel.color = \"#ff00ff\"\n";
    let own = ThemePatch::from_toml(rule)?;
    let mut silent = 0;
    for &(key, preset) in PRESETS {
        let r = Theme::preset(preset).resolve(&ThemeContext::light());
        let bar = super::fill_of(&r.tab.bar(WidgetState::DISABLED), "tab.bar")?;
        let bar = bar.unwrap_or_default();
        let label = |r: &native_theme::ResolvedTheme, state, alpha| {
            let query =
                |q: native_theme::StyleQuery| native_theme::TabQuery::new(q.state).asking(q.asked);
            super::disabled_label(
                r,
                state,
                alpha,
                bar,
                |q| r.tab.tab(query(q)),
                |q| r.tab.label(query(q)),
            )
            .color
        };
        let theirs = |state| r.tab.label(native_theme::TabQuery::new(state)).color;
        let patched = Theme::preset(preset)
            .with_patch(own.clone())
            .resolve(&ThemeContext::light());
        for held in [WidgetState::NONE, WidgetState::SELECTED] {
            let off = held | WidgetState::DISABLED;
            let asked = native_theme::TabQuery::new(off).asking(WidgetState::DISABLED);
            let ruled = r.tab.label(asked).from_state;
            // light, of the presets only macos-tahoe's chosen tab has an accent fill
            let lost = key == "macos-tahoe" && held == WidgetState::SELECTED;
            let want = if ruled.contains(native_theme::TextStated::COLOR) || lost {
                theirs(off)
            } else {
                silent += 1;
                r.colors.disabled_text
            };
            assert_eq!(label(&r, off, 1.0), want, "{key} {held:?}");
            assert_eq!(label(&r, off, 0.5), theirs(off), "{key} {held:?}: faded");
            assert_eq!(label(&r, held, 1.0), theirs(held), "{key} {held:?}: on");
            assert_eq!(
                label(&patched, off, 1.0),
                Color::rgb(1.0, 0.0, 1.0),
                "{key} {held:?}: ruled"
            );
        }
    }
    assert!(silent > 0, "every preset states a disabled tab's label");
    Ok(())
}

/// A see-through outline stated for the mixed state is drawn over the fill under it, as the
/// connector's cells draw one ([`crate::style::line::Line::over`]): one inside the box's edge
/// is composited over the box's fill (egui fills a rect up to the stroke's inner edge, epaint
/// 0.37.0 `src/tessellator.rs`, `stroke_and_fill_path`), one outside it is handed to egui as
/// stated. Where a rule states a mark, the label keeps the colour it has at rest.
#[test]
fn a_translucent_mixed_outline_is_drawn_over_its_fill() -> Result<(), Box<dyn std::error::Error>> {
    let magenta = egui::Color32::from_rgb(0xff, 0x00, 0xff);
    let half_green = egui::Color32::from_rgba_unmultiplied(0x00, 0xff, 0x00, 0x80);
    let rule = |align: &str| {
        format!(
            "[[widgets.checkbox.rules]]\nstates = [\"indeterminate\"]\n\
             indicator.fill = \"#ff00ff\"\n\
             indicator.stroke = {{ width = 2.0, color = \"#00ff0080\", align = \"{align}\" }}\n\
             checkmark.color = \"#0000ff\"\n"
        )
    };
    for &(key, preset) in PRESETS {
        let (normal, inside, r) = mixed_over_normal(preset, &rule("inside"))?;
        assert_eq!(
            inside.widgets.inactive.bg_stroke.color,
            magenta.blend(half_green),
            "{key}: inside"
        );
        let (_, outside, _) = mixed_over_normal(preset, &rule("outside"))?;
        assert_eq!(
            outside.widgets.inactive.bg_stroke.color, half_green,
            "{key}: outside"
        );
        let label = normal
            .override_text_color
            .unwrap_or(normal.widgets.inactive.fg_stroke.color);
        assert_eq!(inside.override_text_color, Some(label), "{key}: the label");
        // a scope whose label egui letters in the mark's colour
        let mut bare = normal.clone();
        bare.override_text_color = None;
        let notes = super::mixed_checkbox(&r, egui::Theme::Light, &mut bare);
        assert!(notes.is_empty(), "{key}: {notes:?}");
        assert_eq!(
            bare.override_text_color,
            Some(normal.widgets.inactive.fg_stroke.color),
            "{key}: the label held to its resting colour"
        );
    }
    Ok(())
}

/// The checked box's outline is drawn at the width a rule states for `CHECKED`, not the
/// unchecked box's, in every entry at rest, and under the pointer where a rule states the
/// outline for `HOVER` asked alone, the first of 0.8.0 spec §2's two queries (the combined state's,
/// the `CHECKED` rule's here).
#[test]
fn the_checked_boxs_stated_outline_width_is_drawn() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::PartStated;

    let green = egui::Color32::from_rgb(0, 0xff, 0);
    let rule = "[[widgets.checkbox.rules]]\nstates = [\"checked\"]\n\
                indicator.stroke = { width = 3.0, color = \"#00ff00\" }\n";
    for &(key, preset) in PRESETS {
        let atlas = patched_light(preset, rule)?;
        let w = &atlas
            .scheme(egui::Theme::Light)
            .cell(crate::Role::Checkbox, crate::RoleVariant::Selected)
            .visuals
            .widgets;
        for (name, e) in [
            ("noninteractive", &w.noninteractive),
            ("inactive", &w.inactive),
            ("open", &w.open),
        ] {
            assert_eq!(e.bg_stroke.width, 3.0, "{key}: the {name} outline's width");
            assert_eq!(
                e.bg_stroke.color, green,
                "{key}: the {name} outline's colour"
            );
        }
        let r = Theme::preset(preset)
            .with_patch(ThemePatch::from_toml(rule)?)
            .resolve(&ThemeContext::light());
        if r.checkbox
            .indicator(WidgetState::HOVER)
            .from_state
            .contains(PartStated::STROKE)
        {
            assert_eq!(
                w.hovered.bg_stroke.width, 3.0,
                "{key}: the hovered outline's width"
            );
        }
    }
    Ok(())
}

/// The checked box's and the mixed box's mark take the width a rule states for their flag at
/// rest, and under the pointer the width a rule states for `HOVER` asked alone, the combined
/// state's (0.8.0 spec §2, `from_state`, the first of its two queries); with no rule for `HOVER` or
/// `PRESSED`, egui's own
/// width for the state where egui's changes between rest and that state, else the resting width
/// (§10, rule 0): egui strokes the mark in the state's `fg_stroke` (egui 0.37.0
/// `src/theme/default_style.rs`, `StyleProvider<CheckboxStyle>`), and its own entries widen
/// that stroke under the pointer and on a press (`src/style.rs`, `Widgets::light`).
#[test]
fn a_marks_stated_width_is_read_per_state() -> Result<(), Box<dyn std::error::Error>> {
    let stock = egui::Theme::Light.default_style().visuals.widgets;
    let own = |e: &egui::style::WidgetVisuals, rest: f32| {
        if e.fg_stroke.width == stock.inactive.fg_stroke.width {
            rest
        } else {
            e.fg_stroke.width
        }
    };
    for flag in ["checked", "indeterminate"] {
        let rest = format!(
            "[[widgets.checkbox.rules]]\nstates = [\"{flag}\"]\ncheckmark.stroke_width = 3.0\n"
        );
        let hover = format!(
            "{rest}[[widgets.checkbox.rules]]\nstates = [\"hover\"]\ncheckmark.stroke_width = 4.0\n\
             [[widgets.checkbox.rules]]\nstates = [\"hover\", \"{flag}\"]\n\
             checkmark.stroke_width = 5.0\n"
        );
        for &(key, preset) in PRESETS {
            let marks = |patch: &str| -> Result<egui::style::Widgets, Box<dyn std::error::Error>> {
                Ok(if flag == "checked" {
                    patched_light(preset, patch)?
                        .scheme(egui::Theme::Light)
                        .cell(crate::Role::Checkbox, crate::RoleVariant::Selected)
                        .visuals
                        .widgets
                        .clone()
                } else {
                    mixed_over_normal(preset, patch)?.1.widgets
                })
            };
            let w = marks(&rest)?;
            for (name, e) in [
                ("noninteractive", &w.noninteractive),
                ("inactive", &w.inactive),
                ("open", &w.open),
            ] {
                assert_eq!(e.fg_stroke.width, 3.0, "{key} {flag}: the {name} mark");
            }
            assert_eq!(
                w.hovered.fg_stroke.width,
                own(&stock.hovered, 3.0),
                "{key} {flag}: egui's own hovered mark"
            );
            assert_eq!(
                w.active.fg_stroke.width,
                own(&stock.active, 3.0),
                "{key} {flag}: egui's own pressed mark"
            );
            let w = marks(&hover)?;
            assert_eq!(w.inactive.fg_stroke.width, 3.0, "{key} {flag}: at rest");
            assert_eq!(w.hovered.fg_stroke.width, 5.0, "{key} {flag}: hovered");
            assert_eq!(
                w.active.fg_stroke.width,
                own(&stock.active, 3.0),
                "{key} {flag}: pressed"
            );
        }
    }
    // The unchecked box's cell, which the checked one starts from: the width a rule states for
    // `PRESSED`, and under the pointer egui's own where the preset states one at rest.
    let press =
        "[[widgets.checkbox.rules]]\nstates = [\"pressed\"]\ncheckmark.stroke_width = 4.0\n";
    for &(key, preset) in PRESETS {
        let atlas = patched_light(preset, press)?;
        let w = &atlas
            .scheme(egui::Theme::Light)
            .cell(crate::Role::Checkbox, crate::RoleVariant::Normal)
            .visuals
            .widgets;
        assert_eq!(w.active.fg_stroke.width, 4.0, "{key}: the pressed mark");
        let r = Theme::preset(preset).resolve(&ThemeContext::light());
        if let Some(rest) = r.checkbox.checkmark(WidgetState::NONE).stroke_width {
            assert_eq!(w.inactive.fg_stroke.width, rest, "{key}: the resting mark");
            assert_eq!(
                w.hovered.fg_stroke.width,
                own(&stock.hovered, rest),
                "{key}: egui's own hovered mark"
            );
        }
    }
    Ok(())
}

/// A tool button's and a menu item's hovered and pressed outline widths are the ones a rule
/// states for the state.
#[test]
fn a_tool_button_and_a_menu_item_draw_their_stated_widths() -> Result<(), Box<dyn std::error::Error>>
{
    let magenta = egui::Color32::from_rgb(0xff, 0, 0xff);
    let rules = "[[widgets.toolbar.rules]]\nstates = [\"hover\"]\n\
                 button.stroke = { width = 2.0, color = \"#ff00ff\" }\n\
                 [[widgets.toolbar.rules]]\nstates = [\"pressed\"]\n\
                 button.stroke = { width = 3.0, color = \"#ff00ff\" }\n\
                 [[widgets.menu.rules]]\nstates = [\"hover\"]\n\
                 item.stroke = { width = 2.0, color = \"#ff00ff\" }\n";
    let atlas = patched_light(Preset::KdeBreeze, rules)?;
    let styles = atlas.scheme(egui::Theme::Light);
    let tool = &styles
        .cell(crate::Role::Toolbar, crate::RoleVariant::Normal)
        .visuals
        .widgets;
    assert_eq!(tool.hovered.bg_stroke, egui::Stroke::new(2.0, magenta));
    assert_eq!(tool.active.bg_stroke, egui::Stroke::new(3.0, magenta));
    let menu = &styles
        .cell(crate::Role::Menu, crate::RoleVariant::Normal)
        .visuals
        .widgets;
    assert_eq!(menu.hovered.bg_stroke, egui::Stroke::new(2.0, magenta));
    assert_eq!(menu.open.bg_stroke, egui::Stroke::new(2.0, magenta));
    Ok(())
}

/// A tool button at rest is filled and rounded as `toolbar.button(NONE)` states, in the
/// toolbar's `Normal` cell, and disabled filled as a rule states `toolbar.button(DISABLED)`'s
/// fill, in its `Disabled` cell: macos-tahoe's rest capsule, #ffffff light and #252525 dark, and
/// macos-golden-gate's, #f9f9f9 and #404040 (macos-rows.md MAC-57.17), each a
/// pill, disabled unchanged; macos-monterey's none at rest and disabled, transparent, stated as
/// no fill and drawn so (0.8.0 spec §10, rule 0), not the base style's resting fill. Measured,
/// os-probe run 45634379188, toolbar states sheet, `*.normal.toolbar_button` and
/// `*.normal.toolbar_button_disabled` `fill`, `*.normal.toolbar_toggle_on` `box`
/// (native-theme/src/presets/macos.rs, `toolbar_button_rest`, `toolbar_button_corners`).
#[test]
fn a_tool_buttons_rest_and_disabled_capsule_is_drawn_as_stated()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::{Role, RoleVariant};
    for (preset, scheme, grey) in [
        (Preset::MacosTahoe, egui::Theme::Light, 0xff),
        (Preset::MacosTahoe, egui::Theme::Dark, 0x25),
        (Preset::MacosGoldenGate, egui::Theme::Light, 0xf9),
        (Preset::MacosGoldenGate, egui::Theme::Dark, 0x40),
    ] {
        let fill = egui::Color32::from_gray(grey);
        let atlas = atlas_of(&Theme::preset(preset))?;
        let styles = atlas.scheme(scheme);
        let w = &styles
            .cell(Role::Toolbar, RoleVariant::Normal)
            .visuals
            .widgets;
        assert_eq!(
            w.inactive.weak_bg_fill, fill,
            "{preset:?} {scheme:?} at rest"
        );
        for e in [&w.inactive, &w.hovered, &w.active, &w.open] {
            assert_eq!(
                e.corner_radius,
                egui::CornerRadius::same(u8::MAX),
                "{preset:?} {scheme:?}"
            );
        }
        let d = &styles
            .cell(Role::Toolbar, RoleVariant::Disabled)
            .visuals
            .widgets;
        assert_eq!(
            d.inactive.weak_bg_fill, fill,
            "{preset:?} {scheme:?} disabled"
        );
    }
    let monterey = atlas_of(&Theme::preset(Preset::MacosMonterey))?;
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let styles = monterey.scheme(scheme);
        assert_eq!(
            styles
                .cell(Role::Toolbar, RoleVariant::Normal)
                .visuals
                .widgets
                .inactive
                .weak_bg_fill,
            egui::Color32::TRANSPARENT,
            "macos-monterey {scheme:?} at rest"
        );
        assert_ne!(
            styles.base.visuals.widgets.inactive.weak_bg_fill,
            egui::Color32::TRANSPARENT,
            "macos-monterey {scheme:?}: the base style's resting fill"
        );
        assert_eq!(
            styles
                .cell(Role::Toolbar, RoleVariant::Disabled)
                .visuals
                .widgets
                .inactive
                .weak_bg_fill,
            egui::Color32::TRANSPARENT,
            "macos-monterey {scheme:?} disabled"
        );
    }
    Ok(())
}

/// A popup's stated shadow is drawn as stated, its first outset layer's offset, blur, spread
/// and colour (0.8.0 spec §10, rule 2), on the popover's frame and, the menu's panel stating none
/// (ios-13's), on egui's popups; an inset layer alone casts no shadow. The card, another box, has
/// a blur of its own: two boxes of one shadow are told apart by it (the 0.8.3 spec, E10).
#[test]
fn a_stated_drop_shadow_is_drawn_as_stated() -> Result<(), Box<dyn std::error::Error>> {
    let r = Theme::preset(Preset::Ios13).resolve(&ThemeContext::light());
    assert!(
        !r.menu
            .panel(WidgetState::NONE)
            .stated
            .contains(native_theme::PartStated::SHADOWS)
    );
    let layers = |blur: u8| {
        format!(
            "[{{ offset_x = 1.0, offset_y = 3.0, blur = 2.0, spread = 1.0, color = \"#ff00ff\", inset = true }}, \
              {{ offset_x = 2.0, offset_y = 4.0, blur = {blur}.0, spread = 3.0, color = \"#00ff00\" }}]"
        )
    };
    let want = |blur: u8| egui::Shadow {
        offset: [2, 4],
        blur,
        spread: 3,
        color: egui::Color32::GREEN,
    };
    let atlas = patched_light(
        Preset::Ios13,
        &format!(
            "[widgets.popover]\npanel.shadows = {}\n\
             [[widgets.card.rules]]\ncontainer.shadows = {}\n",
            layers(18),
            layers(12)
        ),
    )?;
    let styles = atlas.scheme(egui::Theme::Light);
    assert_eq!(styles.frame(crate::Surface::Popover).shadow, want(18));
    assert_eq!(styles.base.visuals.popup_shadow, want(18));
    assert_eq!(styles.frame(crate::Surface::Card).shadow, want(12));
    let inset = "[{ blur = 2.0, color = \"#ff00ff\", inset = true }]";
    let atlas = patched_light(
        Preset::Ios13,
        &format!("[widgets.popover]\npanel.shadows = {inset}\n"),
    )?;
    assert_eq!(
        atlas
            .scheme(egui::Theme::Light)
            .frame(crate::Surface::Popover)
            .shadow,
        crate::shadow::carrier::transparent(crate::shadow::carrier::Part::Popover, 0),
        "an inset layer alone: the popover's transparent carrier (the 0.8.3 spec, E10)"
    );
    Ok(())
}

/// The ring's second stroke and its own corners are drawn where the theme states them: the
/// plugin's ring holds the inner stroke and the stated corners as its rect's, the line the
/// offset places, between the two rings (a continuous curve drawn circular); unstated,
/// neither; concentric corners are unmapped.
#[test]
fn the_focus_rings_inner_stroke_and_corners_are_drawn() -> Result<(), Box<dyn std::error::Error>> {
    use crate::plugin::RingCorners;
    use native_theme::{CornerRadius, Corners};

    let theme = Theme::preset(Preset::Windows11);
    let [mut light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let ring = |light: &native_theme::ResolvedTheme| {
        super::to_theme(light, &light_inactive, &dark, &dark_inactive)
            .map(|atlas| atlas.focus_ring(egui::Theme::Light).copied())
    };
    let stated = ring(&light)?.ok_or("windows-11 states a ring")?;
    assert_eq!(
        (stated.inner.map(|inner| inner.width), stated.corners),
        (Some(1.0), None),
        "windows-11 states the inner ring, FocusStrokeColorInner"
    );
    light.focus_ring.inner_stroke = Stroke::None;
    let plain = ring(&light)?.ok_or("the ring")?;
    assert_eq!((plain.inner, plain.corners), (None, None));
    light.focus_ring.inner_stroke = Stroke::uniform(1.0, Color::new(1.0, 1.0, 1.0, 1.0));
    light.focus_ring.corners = Some(Corners::uniform(4.0));
    let drawn = ring(&light)?.ok_or("the ring")?;
    assert_eq!(
        drawn.inner,
        Some(egui::Stroke::new(1.0, egui::Color32::WHITE))
    );
    assert_eq!(drawn.corners, Some(RingCorners::Radii([4.0; 4])));
    light.focus_ring.corners = Some(Corners::continuous(4.0));
    let drawn = ring(&light)?.ok_or("the ring")?;
    assert_eq!(drawn.corners, Some(RingCorners::Radii([4.0; 4])));
    let on = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(20.0, 10.0));
    assert_eq!(
        crate::plugin::ring_corners(RingCorners::Radii([4.0; 4]), on),
        egui::CornerRadius::same(4)
    );
    // half the shorter side, to 1/1024 px, and a pill: epaint's pill (K139)
    for c in [RingCorners::Radii([5.0004; 4]), RingCorners::Pill] {
        assert_eq!(
            crate::plugin::ring_corners(c, on),
            egui::CornerRadius::same(u8::MAX)
        );
    }
    light.focus_ring.corners = Some(Corners {
        radius: CornerRadius::Concentric {
            inset: 2.0,
            min_radius: 1.0,
        },
        ..Corners::default()
    });
    assert_eq!(
        ring(&light).err(),
        Some(super::Unmapped("focus_ring.corners"))
    );
    light.focus_ring.corners = None;
    light.focus_ring.inner_stroke = Stroke::sides(
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeAlign::Inside,
    );
    assert_eq!(
        ring(&light).err(),
        Some(super::Unmapped("focus_ring.inner_stroke"))
    );
    Ok(())
}

/// The 0.8.0 atlas's builder takes what the 0.8.0 theme does not carry: the application's own
/// font plan (installed; none leaves the `Context`'s fonts alone across installs), the OS
/// colour mode and the style patch, applied to every style.
#[test]
fn the_next_builder_takes_fonts_os_mode_and_a_style_patch() -> Result<(), Box<dyn std::error::Error>>
{
    use crate::fonts::FontPlan;
    use crate::install_tests::pass;

    let theme = Theme::preset(Preset::KdeBreeze);
    let [light, light_inactive, dark, dark_inactive] = [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx));
    let builder = || crate::ThemeAtlas::builder(&light, &light_inactive, &dark, &dark_inactive);

    // a given plan: its definitions are the atlas's and `install` sets them
    let plan = FontPlan::default();
    let (want, _) = super::font_definitions(&light, &plan);
    let atlas = builder().fonts(plan).build()?;
    assert_eq!(atlas.fonts(), Some(&want));
    let mut own = egui::FontDefinitions::default();
    own.families
        .insert(egui::FontFamily::Name("mine".into()), Vec::new());
    assert_ne!(own, want);
    let ctx = egui::Context::default();
    ctx.set_fonts(own.clone());
    let _ = pass(&ctx, egui::RawInput::default(), |_| {});
    atlas.install(&ctx);
    let _ = pass(&ctx, egui::RawInput::default(), |_| {});
    assert!(ctx.fonts(|f| f.definitions() == &want));

    // no plan: the `Context`'s own fonts stay, across two installs
    let ctx = egui::Context::default();
    ctx.set_fonts(own.clone());
    let _ = pass(&ctx, egui::RawInput::default(), |_| {});
    for _ in 0..2 {
        builder().build()?.install(&ctx);
        let _ = pass(&ctx, egui::RawInput::default(), |_| {});
        assert!(ctx.fonts(|f| f.definitions() == &own));
    }

    // the OS colour mode is reported; the style patch reaches every style
    let atlas = builder()
        .os_mode(native_theme::Scheme::Dark)
        .style_patch(|s| s.spacing.indent = 77.0)
        .build()?;
    assert_eq!(atlas.os_mode(), Some(native_theme::Scheme::Dark));
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let styles = atlas.scheme(scheme);
        assert_eq!(styles.base.spacing.indent, 77.0);
        for role in crate::roles::ROLES {
            for variant in crate::roles::VARIANTS {
                assert_eq!(styles.cell(role, variant).spacing.indent, 77.0, "{role:?}");
            }
        }
    }
    Ok(())
}

/// A tab's and a segment's hovered and pressed outline are the ones a rule states for the
/// state; unstated, egui's own where egui's entries change it from rest (0.8.0 spec §10, rule 0);
/// and a role that states no outline at rest, hover or press keeps the base style's.
#[test]
fn a_tab_and_a_segment_outline_each_state_by_rule_0() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{PartStated, PartStyle, ResolvedTheme};

    let own = egui::Theme::Light.default_style().visuals.widgets;
    let tab: fn(&ResolvedTheme, WidgetState) -> PartStyle = |r, s| r.tab.tab(s);
    let segment: fn(&ResolvedTheme, WidgetState) -> PartStyle =
        |r, s| r.segmented_control.segment(s);
    for (role, widget, part, of) in [
        (crate::Role::Tab, "tab", "tab", tab),
        (
            crate::Role::SegmentedControl,
            "segmented_control",
            "segment",
            segment,
        ),
    ] {
        // a preset with no rule for a pressed outline, one stating the outline at rest where
        // a preset does
        let unpressed = |rest_stated: bool| {
            PRESETS.iter().find(|(_, p)| {
                let r = Theme::preset(*p).resolve(&ThemeContext::light());
                (!rest_stated
                    || of(&r, WidgetState::NONE)
                        .stated
                        .contains(PartStated::STROKE))
                    && !of(&r, WidgetState::PRESSED)
                        .from_state
                        .contains(PartStated::STROKE)
            })
        };
        let (key, preset) = unpressed(true)
            .or_else(|| unpressed(false))
            .ok_or_else(|| format!("{role:?}: every preset states a pressed {part}'s outline"))?;
        let rules = format!(
            "[[widgets.{widget}.rules]]\nstates = [\"hover\"]\n\
             {part}.stroke = {{ width = 3.0, color = \"#ff00ff\" }}\n"
        );
        let atlas = patched_light(*preset, &rules)?;
        let w = &atlas
            .scheme(egui::Theme::Light)
            .cell(role, crate::RoleVariant::Normal)
            .visuals
            .widgets;
        assert_eq!(
            w.hovered.bg_stroke,
            egui::Stroke::new(3.0, egui::Color32::from_rgb(0xff, 0, 0xff)),
            "{role:?} on {key}"
        );
        // no pressed outline stated: egui's own pressed colour and width, both of which egui's
        // stock entries change from rest
        assert_eq!(
            w.active.bg_stroke, own.active.bg_stroke,
            "{role:?} on {key}"
        );
    }
    // a preset stating no tab outline at rest, hover or press: the tab keeps the base's in
    // every state
    let (key, preset) = PRESETS
        .iter()
        .find(|(_, p)| {
            let r = Theme::preset(*p).resolve(&ThemeContext::light());
            [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED]
                .into_iter()
                .all(|s| {
                    !r.tab
                        .tab(s)
                        .stated
                        .contains(native_theme::PartStated::STROKE)
                })
        })
        .ok_or("every preset states a tab outline at rest, hover or press")?;
    let atlas = patched_light(*preset, "")?;
    let styles = atlas.scheme(egui::Theme::Light);
    let tab = &styles
        .cell(crate::Role::Tab, crate::RoleVariant::Normal)
        .visuals
        .widgets;
    let base = &styles.base.visuals.widgets;
    assert_eq!(tab.hovered.bg_stroke, base.hovered.bg_stroke, "{key}");
    assert_eq!(tab.active.bg_stroke, base.active.bg_stroke, "{key}");
    Ok(())
}

/// A tab whose outline a rule states only under the pointer: the hovered outline is the
/// stated one, and the pressed one egui's own by rule 0, not the base style's (0.8.0 spec §10).
#[test]
fn a_tab_outline_stated_only_hovered_leaves_the_press_to_rule_0()
-> Result<(), Box<dyn std::error::Error>> {
    let own = egui::Theme::Light.default_style().visuals.widgets;
    // a preset stating no tab outline at rest or pressed
    let (_, preset) = PRESETS
        .iter()
        .find(|(_, p)| {
            let r = Theme::preset(*p).resolve(&ThemeContext::light());
            [WidgetState::NONE, WidgetState::PRESSED]
                .into_iter()
                .all(|s| {
                    !r.tab
                        .tab(s)
                        .stated
                        .contains(native_theme::PartStated::STROKE)
                })
        })
        .ok_or("every preset states a tab outline at rest or pressed")?;
    let rules = "[[widgets.tab.rules]]\nstates = [\"hover\"]\n\
                 tab.stroke = { width = 3.0, color = \"#ff00ff\" }\n";
    let atlas = patched_light(*preset, rules)?;
    let w = &atlas
        .scheme(egui::Theme::Light)
        .cell(crate::Role::Tab, crate::RoleVariant::Normal)
        .visuals
        .widgets;
    assert_eq!(
        w.hovered.bg_stroke,
        egui::Stroke::new(3.0, egui::Color32::from_rgb(0xff, 0, 0xff))
    );
    assert_eq!(w.active.bg_stroke, own.active.bg_stroke);
    Ok(())
}

/// A checked box whose outline the theme states as none draws none: the checked cell's outline
/// is transparent, not the unchecked box's it is copied from (0.8.0 spec §10, rule 2).
#[test]
fn a_checked_outline_stated_as_none_is_transparent() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::PartStated;

    let (key, preset) = PRESETS
        .iter()
        .find(|(_, p)| {
            let r = Theme::preset(*p).resolve(&ThemeContext::light());
            let checked = r.checkbox.indicator(WidgetState::CHECKED);
            let rest = r.checkbox.indicator(WidgetState::NONE);
            checked.stated.contains(PartStated::STROKE)
                && matches!(checked.stroke, Stroke::None)
                && matches!(rest.stroke, Stroke::Uniform { .. })
        })
        .ok_or("no preset states a checked box's outline as none and an unchecked one's")?;
    let atlas = patched_light(*preset, "")?;
    let styles = atlas.scheme(egui::Theme::Light);
    let cell = |variant| {
        styles
            .cell(crate::Role::Checkbox, variant)
            .visuals
            .widgets
            .clone()
    };
    let (normal, selected) = (
        cell(crate::RoleVariant::Normal),
        cell(crate::RoleVariant::Selected),
    );
    assert_ne!(
        normal.inactive.bg_stroke.color,
        egui::Color32::TRANSPARENT,
        "{key}"
    );
    for (name, entry) in [
        ("noninteractive", &selected.noninteractive),
        ("inactive", &selected.inactive),
        ("open", &selected.open),
    ] {
        assert_eq!(
            entry.bg_stroke.color,
            egui::Color32::TRANSPARENT,
            "{key}: {name}"
        );
    }
    Ok(())
}

/// The menu item takes the panel's corners where it states none of its own on material-3,
/// whose table of homes row names the panel's corners, and on no other preset.
#[test]
fn the_menu_item_takes_the_panels_corners_on_material_3_alone()
-> Result<(), Box<dyn std::error::Error>> {
    let panel = "[[widgets.menu.rules]]\npanel.corners = 7.0\n";
    let mut unstated = Vec::new();
    for &(key, preset) in PRESETS {
        let r = Theme::preset(preset)
            .with_patch(ThemePatch::from_toml(panel)?)
            .resolve(&ThemeContext::light());
        if super::radius_of(&r.menu.item(WidgetState::NONE)).is_some() {
            continue;
        }
        unstated.push(preset);
        let outline = &super::build::cell_source(&r, &mut Vec::new()).menu.outline;
        let want = (preset == Preset::Material3).then_some(7.0);
        assert_eq!(outline.edge.radius, want, "{key}");
    }
    assert!(unstated.contains(&Preset::Material3), "{unstated:?}");
    assert!(unstated.len() > 1, "{unstated:?}");
    Ok(())
}

/// A text that leaves its family, weight or style unstated asks its chain for no face: the
/// chain keeps the plan's base, egui's own, and no note names it; the other chain takes the
/// plan's face.
#[test]
fn an_unstated_family_keeps_eguis_own_face() -> Result<(), super::Unmapped> {
    use crate::fonts::{FontBytes, FontPlan};
    use native_theme::TextStated;

    let own = egui::FontDefinitions::default();
    let chain = |defs: &egui::FontDefinitions, family| defs.families.get(&family).cloned();
    for unstated in [TextStated::FAMILY, TextStated::WEIGHT, TextStated::STYLE] {
        for &(key, preset) in PRESETS {
            let mut r = Theme::preset(preset).resolve(&ThemeContext::light());
            let (body, mono) = (&r.typography.body, &r.typography.monospace);
            let face = |text: &native_theme::TextStyle| {
                let style = match text.style {
                    native_theme::FontStyle::Italic => crate::FontStyle::Italic,
                    native_theme::FontStyle::Oblique => crate::FontStyle::Oblique,
                    _ => crate::FontStyle::Normal,
                };
                (text.family.clone(), text.weight, style)
            };
            let plan = [face(body), face(mono)].into_iter().fold(
                FontPlan::new(),
                |plan, (family, weight, style)| {
                    plan.face(
                        &family,
                        weight,
                        style,
                        FontBytes::Static(epaint_default_fonts::HACK_REGULAR),
                    )
                },
            );
            let (stated, _) = super::font_definitions(&r, &plan);
            assert_ne!(
                chain(&stated, egui::FontFamily::Proportional),
                chain(&own, egui::FontFamily::Proportional),
                "{key}: the stated body takes the plan's face, or the check proves nothing"
            );
            r.typography.body.stated = r.typography.body.stated.difference(unstated);
            let (defs, notes) = super::font_definitions(&r, &plan);
            assert_eq!(
                chain(&defs, egui::FontFamily::Proportional),
                chain(&own, egui::FontFamily::Proportional),
                "{key} {unstated:?}"
            );
            assert_eq!(
                chain(&defs, egui::FontFamily::Monospace),
                chain(&stated, egui::FontFamily::Monospace),
                "{key} {unstated:?}"
            );
            assert!(notes.is_empty(), "{key} {unstated:?}: {notes:?}");
        }
    }
    Ok(())
}

/// Each scheme's theme and the same theme for a window that is not active, light then dark.
fn schemes(theme: &Theme) -> [native_theme::ResolvedTheme; 4] {
    [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| theme.resolve(&ctx))
}

/// The text colour of a scheme of a 0.8.0 atlas is its theme's `colors.window.foreground`,
/// and none where that theme states none.
#[test]
fn a_next_atlas_text_colour_is_the_window_foreground() -> Result<(), super::Unmapped> {
    for &(key, preset) in PRESETS {
        let [light, light_inactive, dark, dark_inactive] = schemes(&Theme::preset(preset));
        let atlas = super::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
        for (scheme, r) in [(egui::Theme::Light, &light), (egui::Theme::Dark, &dark)] {
            let want = r.colors.window.foreground.map(super::build::rgba);
            assert!(want.is_some(), "{key} {scheme:?}: the preset states it");
            assert_eq!(atlas.text_color(scheme), want, "{key} {scheme:?}");
        }
        let mut unstated = light.clone();
        unstated.colors.window.foreground = None;
        let atlas = super::to_theme(&unstated, &light_inactive, &dark, &dark_inactive)?;
        assert_eq!(atlas.text_color(egui::Theme::Light), None, "{key}");
    }
    Ok(())
}

/// `menu_bar_modifier` of a 0.8.0 atlas is the `Role::Menu` cell with the menu bar's titles:
/// the hovered and pressed titles in `menu_bar.item(HOVER)`'s fill and `item_label(HOVER)`'s
/// colour, the open one in `(OPEN)`'s, each where a rule states it, what is not stated egui's
/// own; where no look of a title is stated, the cell as it is.
#[test]
fn a_next_atlas_menu_bar_modifier_is_the_menu_cell_with_its_titles()
-> Result<(), Box<dyn std::error::Error>> {
    let rgb = egui::Color32::from_rgb;
    let titles = "[[widgets.menu_bar.rules]]\nstates = [\"hover\"]\nitem.fill = \"#f0a014\"\n\
                  item_label.color = \"#102030\"\n\
                  [[widgets.menu_bar.rules]]\nstates = [\"open\"]\nitem.fill = \"#14a0f0\"\n";
    let atlas = patched_light(Preset::Adwaita, titles)?;
    let mut bar = egui::Style::default();
    atlas.menu_bar_modifier(egui::Theme::Light).apply(&mut bar);
    let mut cell = egui::Style::default();
    atlas
        .role_modifier(
            egui::Theme::Light,
            crate::Role::Menu,
            crate::RoleVariant::Normal,
        )
        .apply(&mut cell);
    let w = &bar.visuals.widgets;
    assert_eq!(w.hovered.weak_bg_fill, rgb(0xf0, 0xa0, 0x14));
    assert_eq!(w.active.weak_bg_fill, rgb(0xf0, 0xa0, 0x14));
    assert_eq!(w.open.weak_bg_fill, rgb(0x14, 0xa0, 0xf0));
    assert_eq!(w.hovered.fg_stroke.color, rgb(0x10, 0x20, 0x30));
    assert_eq!(w.active.fg_stroke.color, rgb(0x10, 0x20, 0x30));
    for e in [&w.hovered, &w.active, &w.open] {
        assert_eq!(e.bg_stroke, w.inactive.bg_stroke);
    }
    let mut own = egui::Style::clone(&atlas.scheme(egui::Theme::Light).base);
    egui::containers::menu::menu_style(&mut own);
    assert_eq!(w.inactive, own.visuals.widgets.inactive);
    assert_eq!(w.noninteractive, cell.visuals.widgets.noninteractive);
    assert_eq!(bar.text_styles, cell.text_styles);

    for &(key, preset) in PRESETS {
        let [light, light_inactive, dark, dark_inactive] = schemes(&Theme::preset(preset));
        let atlas = super::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
        for (scheme, r) in [(egui::Theme::Light, &light), (egui::Theme::Dark, &dark)] {
            let mb = &r.menu_bar;
            let stated = [WidgetState::HOVER, WidgetState::OPEN].iter().any(|&s| {
                super::build::state_fill(&mb.item(s), "menu_bar.item", &mut Vec::new()).is_some()
                    || super::state_text_color_of(&mb.item_label(s)).is_some()
            });
            if stated {
                continue;
            }
            let mut bar = egui::Style::default();
            atlas.menu_bar_modifier(scheme).apply(&mut bar);
            let mut cell = egui::Style::default();
            atlas
                .role_modifier(scheme, crate::Role::Menu, crate::RoleVariant::Normal)
                .apply(&mut cell);
            crate::style::menu_bar_titles(&atlas.scheme(scheme).menu_bar, &mut cell);
            assert_eq!(bar, cell, "{key} {scheme:?}");
        }
    }
    Ok(())
}

/// The checked box's hovered fill by rule 0 per property (0.8.0 spec §10): where a rule states
/// `checkbox.indicator(HOVER).fill` alone, the combined state's fill; where none does, egui's
/// own hovered fill where egui's stock entries change it from rest, else the checked fill. The
/// pressed fill follows the same rule.
#[test]
fn the_checked_boxs_state_fills_follow_rule_0() -> Result<(), Box<dyn std::error::Error>> {
    let own = egui::Theme::Light.default_style();
    let own = &own.visuals.widgets;
    let by_rule_0 = |state: &egui::style::WidgetVisuals, checked: egui::Color32| {
        if state.bg_fill == own.inactive.bg_fill {
            checked
        } else {
            state.bg_fill
        }
    };
    let hover = "[[widgets.checkbox.rules]]\nstates = [\"hover\"]\nindicator.fill = \"#f0a014\"\n";
    let mut tried = Vec::new();
    for &(key, preset) in PRESETS {
        let plain = Theme::preset(preset).resolve(&ThemeContext::light());
        let k = &plain.checkbox;
        let unstated = |r: &native_theme::ResolvedTheme, s: WidgetState| {
            super::build::state_fill(&r.checkbox.indicator(s), "indicator", &mut Vec::new())
                .is_none()
        };
        let Some(checked) = super::build::fill(
            &k.indicator(WidgetState::CHECKED),
            "checkbox.indicator(CHECKED).fill",
            &mut Vec::new(),
        ) else {
            continue;
        };
        let checked = crate::convert::to_color32(checked);
        let cell = |atlas: &crate::ThemeAtlas| {
            atlas
                .scheme(egui::Theme::Light)
                .cell(crate::Role::Checkbox, crate::RoleVariant::Selected)
                .visuals
                .widgets
                .clone()
        };
        let w = cell(&patched_light(preset, "")?);
        assert_eq!(w.inactive.bg_fill, checked, "{key}");
        // Every bundled preset states its pressed box (M2.FS4): where a state's fill is stated,
        // the combined state's; where it is unstated, rule 0.
        let expected = |state: WidgetState, own: &egui::style::WidgetVisuals| {
            if unstated(&plain, state) {
                Some(by_rule_0(own, checked))
            } else {
                super::build::fill(
                    &k.indicator(state | WidgetState::CHECKED),
                    "indicator",
                    &mut Vec::new(),
                )
                .map(crate::convert::to_color32)
            }
        };
        assert_eq!(
            Some(w.hovered.bg_fill),
            expected(WidgetState::HOVER, &own.hovered),
            "{key}"
        );
        assert_eq!(
            Some(w.active.bg_fill),
            expected(WidgetState::PRESSED, &own.active),
            "{key}"
        );
        tried.push(key);

        let patched = Theme::preset(preset)
            .with_patch(ThemePatch::from_toml(hover)?)
            .resolve(&ThemeContext::light());
        let both = super::build::fill(
            &patched
                .checkbox
                .indicator(WidgetState::HOVER | WidgetState::CHECKED),
            "checkbox.indicator(HOVER|CHECKED).fill",
            &mut Vec::new(),
        )
        .ok_or("the combined state has a fill")?;
        let w = cell(&patched_light(preset, hover)?);
        assert_eq!(w.hovered.bg_fill, crate::convert::to_color32(both), "{key}");
        assert_eq!(
            Some(w.active.bg_fill),
            expected(WidgetState::PRESSED, &own.active),
            "{key}"
        );
    }
    assert!(!tried.is_empty(), "no preset states a checked fill");
    Ok(())
}

/// The controls whose hovered and pressed fills the 0.7.2 model states as layers over the idle
/// fill, each with the role whose cell draws it, the widget and part whose hovered fill a rule
/// states, and whether the entry paints `weak_bg_fill` (else `bg_fill`).
const STATE_FILLS: [(crate::Role, &str, &str, bool); 5] = [
    (crate::Role::Button, "button", "body", true),
    (crate::Role::Checkbox, "checkbox", "indicator", false),
    (crate::Role::Switch, "switch", "track", true),
    (crate::Role::ComboBox, "combo_box", "field", true),
    (
        crate::Role::SegmentedControl,
        "segmented_control",
        "segment",
        true,
    ),
];

/// A state's fill on the 0.8.0 model is the whole fill the part shows in that state (0.8.0 spec §6,
/// step 2), written as given: a translucent hovered fill a rule states is the entry's, not
/// composited over the resting fill, and so is an opaque one.
#[test]
fn a_stated_hovered_fill_is_the_states_own() -> Result<(), Box<dyn std::error::Error>> {
    for (marker, color) in [
        (
            "#ff00ff80",
            egui::Color32::from_rgba_unmultiplied(0xff, 0, 0xff, 0x80),
        ),
        ("#f0a014", egui::Color32::from_rgb(0xf0, 0xa0, 0x14)),
    ] {
        for (role, widget, part, weak) in STATE_FILLS {
            let patch = format!(
                "[[widgets.{widget}.rules]]\nstates = [\"hover\"]\n{part}.fill = \"{marker}\"\n"
            );
            let atlas = patched_light(Preset::KdeBreeze, &patch)?;
            let cell = atlas
                .scheme(egui::Theme::Light)
                .cell(role, crate::RoleVariant::Normal);
            let hovered = &cell.visuals.widgets.hovered;
            let fill = if weak {
                hovered.weak_bg_fill
            } else {
                hovered.bg_fill
            };
            assert_eq!(fill, color, "{role:?} {marker}");
        }
    }
    Ok(())
}

/// The rows and items whose hovered and pressed fills the cells read as given, each as
/// [`STATE_FILLS`] names it.
const ROW_FILLS: [(crate::Role, &str, &str, bool); 3] = [
    (crate::Role::List, "list", "highlight", false),
    (crate::Role::Sidebar, "sidebar", "item", true),
    (crate::Role::Tab, "tab", "tab", true),
];

/// A hovered or pressed fill a rule states as none is transparent (0.8.0 spec §10, rule 2), not
/// unstated: the entry draws no fill, where an unstated one would keep egui's own or the base's.
#[test]
fn a_state_fill_stated_as_none_is_transparent() -> Result<(), Box<dyn std::error::Error>> {
    let plain = patched_light(Preset::KdeBreeze, "")?;
    for (state, pressed) in [("hover", false), ("pressed", true)] {
        for (role, widget, part, weak) in STATE_FILLS.into_iter().chain(ROW_FILLS) {
            let fill = |atlas: &crate::ThemeAtlas| {
                let cell = atlas
                    .scheme(egui::Theme::Light)
                    .cell(role, crate::RoleVariant::Normal);
                let w = &cell.visuals.widgets;
                let entry = if pressed { &w.active } else { &w.hovered };
                if weak {
                    entry.weak_bg_fill
                } else {
                    entry.bg_fill
                }
            };
            let patch = format!(
                "[[widgets.{widget}.rules]]\nstates = [\"{state}\"]\n{part}.fill = \"none\"\n"
            );
            let atlas = patched_light(Preset::KdeBreeze, &patch)?;
            assert_ne!(
                fill(&plain),
                egui::Color32::TRANSPARENT,
                "{role:?} {state}: the preset's own fill proves nothing"
            );
            assert_eq!(fill(&atlas), egui::Color32::TRANSPARENT, "{role:?} {state}");
        }
    }
    Ok(())
}

/// On the macOS presets, whose button the pointer does not change (`platform-facts.md` §2.3),
/// the hovered button's fill is its resting fill wherever the preset states it so: the state's
/// own fill, not a layer laid over the rest again.
#[test]
fn a_macos_buttons_hovered_fill_is_its_resting_one() -> Result<(), Box<dyn std::error::Error>> {
    let mut tried = Vec::new();
    let mut layered_would_differ = 0;
    for preset in [
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        for (scheme, ctx) in [
            (egui::Theme::Light, ThemeContext::light()),
            (egui::Theme::Dark, ThemeContext::dark()),
        ] {
            let r = Theme::preset(preset).resolve(&ctx);
            let body = |s| super::build::state_fill(&r.button.body(s), "body", &mut Vec::new());
            let rest = super::build::fill(
                &r.button.body(WidgetState::NONE),
                "button.body(NONE).fill",
                &mut Vec::new(),
            );
            let Some(rest_fill) = rest else { continue };
            if body(WidgetState::HOVER).is_none() || body(WidgetState::HOVER) != rest {
                continue;
            }
            if crate::convert::composite_over(rest_fill, rest_fill)
                != crate::convert::to_color32(rest_fill)
            {
                layered_would_differ += 1;
            }
            tried.push((preset, scheme));
            let atlas = patched_light(preset, "")?;
            let widgets = &atlas.scheme(scheme).base.visuals.widgets;
            assert_eq!(
                widgets.hovered.weak_bg_fill, widgets.inactive.weak_bg_fill,
                "{preset:?} {scheme:?}"
            );
        }
    }
    assert!(
        !tried.is_empty(),
        "no macOS preset states its hover as rest"
    );
    assert!(
        layered_would_differ > 0,
        "no macOS scheme's rest fill is translucent, so the test cannot tell a whole fill from a layered one"
    );
    Ok(())
}

/// A site that keeps egui's own treatment of the flag `s` on a part it draws at `s | t`, `read`
/// from the theme, takes the theme's value where the theme states it for `s` by either of 0.8.0
/// spec §2's two queries (`from_state`), on every preset with `widget`'s `property` first stated by
/// a rule of no state (`base`), which clears the bit of the query at `s` alone, and then a rule as
/// `home_patch_toml` (`tools/showcase-support`) states a home: a rule for `s | t` alone, stating `value`, is drawn
/// at `s | t` (`drawn`), and a rule for `t` alone leaves egui's own treatment (`None`). Each
/// preset and rule that reads otherwise is pushed to `misses`.
fn two_flag_site<T: PartialEq + std::fmt::Debug>(
    misses: &mut Vec<String>,
    site: &str,
    (widget, property): (&str, &str),
    [s, t]: [&str; 2],
    [base, value]: [&str; 2],
    drawn: T,
    read: impl Fn(&native_theme::ResolvedTheme) -> Option<T>,
) -> Result<(), Box<dyn std::error::Error>> {
    let base = format!("[[widgets.{widget}.rules]]\nstates = []\n{property} = {base}\n");
    for (states, expected) in [
        (format!("\"{s}\", \"{t}\""), Some(drawn)),
        (format!("\"{t}\""), None),
    ] {
        let patch = format!(
            "{base}[[widgets.{widget}.rules]]\nstates = [{states}]\n{property} = {value}\n"
        );
        for &(key, preset) in PRESETS {
            let r = Theme::preset(preset)
                .with_patch(ThemePatch::from_toml(&patch)?)
                .resolve(&ThemeContext::light());
            let got = read(&r);
            if got != expected {
                misses.push(format!(
                    "{site}, {key}: a rule for [{states}] reads {got:?}, not {expected:?}"
                ));
            }
        }
    }
    Ok(())
}

/// The check box's, the mixed box's, the switch's and the radio's sources keep egui's own treatment of a
/// flag over a value stated for a state with another flag only where the theme states nothing
/// for the flag by either of the two queries ([`two_flag_site`]).
#[test]
fn a_rule_for_two_flags_states_the_value_for_the_flag_asked()
-> Result<(), Box<dyn std::error::Error>> {
    let magenta = egui::Color32::from_rgb(0xff, 0, 0xff);
    let [base, value] = ["\"#101010\"", "\"#ff00ff\""];
    let [base_line, line] = [
        "{ width = 1.0, color = \"#101010\" }",
        "{ width = 2.0, color = \"#ff00ff\" }",
    ];
    let colour = |c: (crate::convert::Rgba, &str)| crate::convert::to_color32(c.0);
    let source = |r: &native_theme::ResolvedTheme| super::build::variant_source(r, &mut Vec::new());
    let mixed = |r: &native_theme::ResolvedTheme| super::build::mixed_box(r, &mut Vec::new());
    let fill = ("checkbox", "indicator.fill");
    let stroke = ("checkbox", "indicator.stroke");
    let mark = ("checkbox", "checkmark.color");
    let (hover_checked, press_checked) = (["hover", "checked"], ["pressed", "checked"]);
    let disabled_checked = ["disabled", "checked"];
    let mut misses = Vec::new();
    two_flag_site(
        &mut misses,
        "checked hovered fill",
        fill,
        hover_checked,
        [base, value],
        magenta,
        |r| source(r).checked.look.state_fill[0].map(colour),
    )?;
    two_flag_site(
        &mut misses,
        "checked pressed fill",
        fill,
        press_checked,
        [base, value],
        magenta,
        |r| source(r).checked.look.state_fill[1].map(colour),
    )?;
    two_flag_site(
        &mut misses,
        "checked hovered outline",
        stroke,
        hover_checked,
        [base_line, line],
        magenta,
        |r| {
            source(r).checked.look.state_border[0]
                .and_then(|l| l.color)
                .map(crate::convert::to_color32)
        },
    )?;
    two_flag_site(
        &mut misses,
        "checked hovered mark width",
        ("checkbox", "checkmark.stroke_width"),
        hover_checked,
        ["1.0", "4.0"],
        4.0,
        |r| source(r).checked.look.mark_width[1].map(|w| w.0),
    )?;
    two_flag_site(
        &mut misses,
        "mixed hovered fill",
        fill,
        ["hover", "indeterminate"],
        [base, value],
        magenta,
        |r| mixed(r).look.state_fill[0].map(colour),
    )?;
    two_flag_site(
        &mut misses,
        "mixed pressed mark",
        mark,
        ["pressed", "indeterminate"],
        [base, value],
        magenta,
        |r| mixed(r).mark[2].map(crate::convert::to_color32),
    )?;
    two_flag_site(
        &mut misses,
        "checked disabled fill",
        fill,
        disabled_checked,
        [base, value],
        magenta,
        |r| source(r).checked.disabled_fill.map(colour),
    )?;
    two_flag_site(
        &mut misses,
        "checked disabled mark",
        mark,
        disabled_checked,
        [base, value],
        magenta,
        |r| {
            source(r)
                .checked
                .disabled_mark
                .map(crate::convert::to_color32)
        },
    )?;
    two_flag_site(
        &mut misses,
        "checked disabled outline",
        stroke,
        disabled_checked,
        [base_line, line],
        magenta,
        |r| {
            source(r)
                .checked
                .disabled_border
                .and_then(|(l, _)| l.color)
                .map(crate::convert::to_color32)
        },
    )?;
    two_flag_site(
        &mut misses,
        "checked disabled switch track",
        ("switch", "track.fill"),
        disabled_checked,
        [base, value],
        magenta,
        |r| source(r).switch[1].map(crate::convert::to_color32),
    )?;
    for (i, name, states) in [(0, "hovered", hover_checked), (1, "pressed", press_checked)] {
        let of = |entries: [Option<crate::convert::Rgba>; 2]| {
            let [hovered, pressed] = entries;
            [hovered, pressed].into_iter().nth(i).flatten()
        };
        two_flag_site(
            &mut misses,
            &format!("radio {name} checked fill"),
            ("radio", "indicator.fill"),
            states,
            [base, value],
            magenta,
            |r| {
                of(source(r)
                    .radio_checked
                    .look
                    .state_fill
                    .map(|f| f.map(|(c, _)| c)))
                .map(crate::convert::to_color32)
            },
        )?;
        two_flag_site(
            &mut misses,
            &format!("radio {name} checked dot"),
            ("radio", "dot.fill"),
            states,
            [base, value],
            magenta,
            |r| {
                // with no rule for the flag the dot keeps the colour it has at rest
                let [rest, hovered, pressed] = source(r).radio_checked.mark;
                of([hovered, pressed])
                    .filter(|dot| Some(*dot) != rest)
                    .map(crate::convert::to_color32)
            },
        )?;
    }
    two_flag_site(
        &mut misses,
        "radio disabled checked outline",
        ("radio", "indicator.stroke"),
        disabled_checked,
        [base_line, line],
        magenta,
        |r| {
            source(r)
                .radio_checked
                .disabled_border
                .and_then(|(l, _)| l.color)
                .map(crate::convert::to_color32)
        },
    )?;
    two_flag_site(
        &mut misses,
        "radio disabled checked dot",
        ("radio", "dot.fill"),
        disabled_checked,
        [base, value],
        magenta,
        |r| {
            source(r)
                .radio_checked
                .disabled_mark
                .map(crate::convert::to_color32)
        },
    )?;
    two_flag_site(
        &mut misses,
        "radio disabled checked label",
        ("radio", "label.color"),
        disabled_checked,
        [base, value],
        magenta,
        |r| {
            source(r)
                .radio_checked
                .disabled_label
                .map(crate::convert::to_color32)
        },
    )?;
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// Over every preset, light and dark, the chosen radio's dot hovered and pressed is the colour
/// the theme states for that state, alone or with `CHECKED`, else the one it has at rest, never
/// egui's own text colour, black or white on the theme's fill.
#[test]
fn a_chosen_radios_dot_is_the_themes_in_every_state() -> Result<(), Box<dyn std::error::Error>> {
    use crate::{Role, RoleVariant};
    use native_theme::PartStated;
    let (mut silent, mut stated) = (Vec::new(), Vec::new());
    for &(key, preset) in PRESETS {
        let atlas = patched_light(preset, "")?;
        for (scheme, ctx) in [
            (egui::Theme::Light, ThemeContext::light()),
            (egui::Theme::Dark, ThemeContext::dark()),
        ] {
            let r = Theme::preset(preset).resolve(&ctx);
            let dot = |state: WidgetState| {
                let query = native_theme::StyleQuery::new(state | WidgetState::CHECKED);
                let part = r.radio.dot(query.asking(state));
                Ok::<_, super::Unmapped>((part.from_state, super::fill_of(&part, "radio.dot")?))
            };
            let Some(rest) = dot(WidgetState::NONE)?.1 else {
                continue;
            };
            let on = &atlas
                .scheme(scheme)
                .cell(Role::Radio, RoleVariant::Selected);
            let w = &on.visuals.widgets;
            assert_eq!(
                w.inactive.fg_stroke.color, rest,
                "{key} {scheme:?}: at rest"
            );
            for (state, drawn) in [
                (WidgetState::HOVER, w.hovered.fg_stroke.color),
                (WidgetState::PRESSED, w.active.fg_stroke.color),
            ] {
                let (from_state, own) = dot(state)?;
                let own = own.filter(|_| from_state.contains(PartStated::FILL));
                match own {
                    Some(_) => stated.push(key),
                    None => silent.push(key),
                }
                assert_eq!(drawn, own.unwrap_or(rest), "{key} {scheme:?} {state:?}");
            }
        }
    }
    assert!(!silent.is_empty(), "every preset states the dot's states");
    for key in ["adwaita", "windows-11"] {
        assert!(stated.contains(&key), "{key} states no dot: {stated:?}");
    }
    Ok(())
}

/// An unchosen radio button pressed is the theme's own circle, `radio.indicator(PRESSED)`'s fill,
/// not egui's mid grey for a pressed widget: over every preset, light and dark; under the
/// pointer likewise where the theme states one.
#[test]
fn an_unchosen_radio_pressed_takes_the_themes_fill() -> Result<(), Box<dyn std::error::Error>> {
    use crate::{Role, RoleVariant};
    use native_theme::PartStated;
    let grey = egui::Visuals::light().widgets.active.bg_fill;
    for &(key, preset) in PRESETS {
        let atlas = patched_light(preset, "")?;
        for (scheme, ctx) in [
            (egui::Theme::Light, ThemeContext::light()),
            (egui::Theme::Dark, ThemeContext::dark()),
        ] {
            let r = Theme::preset(preset).resolve(&ctx);
            let off = &atlas.scheme(scheme).cell(Role::Radio, RoleVariant::Normal);
            let w = &off.visuals.widgets;
            for (state, drawn) in [
                (WidgetState::HOVER, w.hovered.bg_fill),
                (WidgetState::PRESSED, w.active.bg_fill),
            ] {
                let part = r.radio.indicator(state);
                let own = super::fill_of(&part, "radio.indicator")?
                    .filter(|_| part.from_state.contains(PartStated::FILL));
                if state == WidgetState::PRESSED {
                    assert!(own.is_some(), "{key} {scheme:?}: no pressed circle stated");
                    assert_ne!(drawn, grey, "{key} {scheme:?}: egui's own grey");
                }
                if let Some(own) = own {
                    assert_eq!(drawn, own, "{key} {scheme:?} {state:?}");
                }
            }
        }
    }
    Ok(())
}

/// The unchecked radio's cells hold no dot colour, which egui would letter a label with no
/// colour of its own in: on windows-11, whose rules for `HOVER | CHECKED` and
/// `PRESSED | CHECKED` state the dot, the checked radio's cell holds those at each state, and the
/// label's own colour is what its checked cell letters.
#[test]
fn an_unchecked_radio_takes_no_dot_colour() -> Result<(), Box<dyn std::error::Error>> {
    use crate::{Role, RoleVariant};
    let atlas = patched_light(Preset::Windows11, "")?;
    let r = Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let styles = atlas.scheme(egui::Theme::Light);
    let cell = |variant| &styles.cell(Role::Radio, variant).visuals;
    let (on, off) = (cell(RoleVariant::Selected), cell(RoleVariant::Normal));
    let base = &styles.cell(Role::Window, RoleVariant::Normal).visuals;
    for (name, state, on, off, base) in [
        (
            "rest",
            WidgetState::NONE,
            on.widgets.inactive,
            off.widgets.inactive,
            base.widgets.inactive,
        ),
        (
            "hovered",
            WidgetState::HOVER,
            on.widgets.hovered,
            off.widgets.hovered,
            base.widgets.hovered,
        ),
        (
            "pressed",
            WidgetState::PRESSED,
            on.widgets.active,
            off.widgets.active,
            base.widgets.active,
        ),
    ] {
        let dot = super::fill_of(&r.radio.dot(state | WidgetState::CHECKED), "radio.dot")?
            .ok_or("no checked dot")?;
        assert_eq!(on.fg_stroke.color, dot, "{name}: the checked dot");
        assert_ne!(base.fg_stroke.color, dot, "{name}: the test proves nothing");
        assert_eq!(
            off.fg_stroke.color, base.fg_stroke.color,
            "{name}: the unchecked radio"
        );
    }
    assert_eq!(on.override_text_color, off.override_text_color, "the label");
    Ok(())
}

/// A checked toolbar button keeps egui's selected look under the pointer and pressed only where
/// the theme states its fill or label colour for `CHECKED` by neither of the two queries
/// ([`two_flag_site`]): a rule for `CHECKED | HOVER` (`CHECKED | PRESSED`) alone gives
/// [`super::toolbar_button_checked`] the hovered (pressed) value, a rule for `HOVER` (`PRESSED`)
/// alone none.
#[test]
fn a_checked_tool_buttons_states_take_a_rule_for_their_state_with_checked()
-> Result<(), Box<dyn std::error::Error>> {
    let magenta = egui::Color32::from_rgb(0xff, 0, 0xff);
    let [base, value] = ["\"#101010\"", "\"#ff00ff\""];
    let checked = |r: &native_theme::ResolvedTheme| Some(super::toolbar_button_checked(r));
    let mut misses = Vec::new();
    for (i, flag) in [(1, "hover"), (2, "pressed")] {
        two_flag_site(
            &mut misses,
            &format!("checked tool button's {flag} fill"),
            ("toolbar", "button.fill"),
            ["checked", flag],
            [base, value],
            magenta,
            |r| checked(r).and_then(|c| c.fill.get(i).copied().and_then(Result::ok).flatten()),
        )?;
        two_flag_site(
            &mut misses,
            &format!("checked tool button's {flag} label"),
            ("toolbar", "button_label.color"),
            ["checked", flag],
            [base, value],
            magenta,
            |r| checked(r).and_then(|c| c.text.get(i).copied().and_then(Result::ok).flatten()),
        )?;
    }
    assert!(misses.is_empty(), "{misses:#?}");
    Ok(())
}

/// `icon_size` is the size the theme states for each context, as it is, and `Unmapped` at
/// the context's home where the theme states none, on every
/// preset in both schemes; one context stated apart from the others moves its own size alone.
#[test]
fn icon_size_is_each_contexts_stated_size() -> Result<(), Box<dyn std::error::Error>> {
    use crate::icons::IconContext as C;
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(preset).resolve(&ctx);
            let s = &r.icons.sizes;
            for (context, size, home) in [
                (C::Small, s.small, "icons.sizes.small"),
                (C::Toolbar, s.toolbar, "icons.sizes.toolbar"),
                (C::Panel, s.panel, "icons.sizes.panel"),
                (C::Dialog, s.dialog, "icons.sizes.dialog"),
                (C::Large, s.large, "icons.sizes.large"),
            ] {
                assert_eq!(
                    super::icon_size(&r, context),
                    size.ok_or(super::Unmapped(home)),
                    "{preset:?} {context:?}"
                );
            }
        }
    }
    let r = Theme::preset(Preset::Windows11)
        .with_transform(|r| {
            r.icons.sizes.small = Some(13.5);
            r.icons.sizes.large = None;
        })
        .resolve(&ThemeContext::dark());
    assert_eq!(super::icon_size(&r, C::Small), Ok(13.5));
    assert_eq!(
        super::icon_size(&r, C::Large),
        Err(super::Unmapped("icons.sizes.large"))
    );
    assert_eq!(
        super::icon_size(&r, C::Toolbar),
        r.icons
            .sizes
            .toolbar
            .ok_or(super::Unmapped("icons.sizes.toolbar"))
    );
    Ok(())
}

/// E1 (the egui part of the 0.8.3 spec; C10): a least width the theme does not state and a
/// window shadow of two layers never fail the theme. Neither has a public route
/// (`tests/every_theme_maps.rs` says why), so the atlas's own sources are changed here, on
/// every preset in both schemes: with the six reads of the five least widths the atlas takes
/// unstated (`checkbox.indicator(NONE)`, read for the base style and the check box's cell,
/// `combo_box.field(NONE)`, the vertical scroll bar's track and thumb, `slider.thumb(NONE)`),
/// egui's own widths stand, with no note; the window frame's shadows, two outset layers, the
/// first with a negative spread, which egui's `Shadow` cannot hold, give the base style's
/// carrier their first layer with the spread saturated, and no note, as the install plugin draws
/// the list (the 0.8.3 spec, E10). Test data, no platform's value.
#[test]
fn unstated_least_widths_and_a_two_layer_window_shadow_map()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::{Note, Role, RoleVariant};
    use native_theme::{PartStated, PartStyle, ShadowLayer};

    let layer = |offset_y, blur, spread, alpha| ShadowLayer {
        offset_x: 0.0,
        offset_y,
        blur,
        spread,
        color: Color::new(0.0, 0.0, 0.0, alpha),
        inset: false,
    };
    let mut frame = PartStyle::default();
    frame.shadows = Some(std::sync::Arc::from([
        layer(0.71, 3.0, -2.0, 0.3),
        layer(4.0, 12.0, 0.0, 0.15),
    ]));
    frame.stated |= PartStated::SHADOWS;
    let home = "window.frame(normal).shadows";
    for &(key, preset) in PRESETS {
        for (ctx, scheme) in [
            (ThemeContext::light(), egui::Theme::Light),
            (ThemeContext::dark(), egui::Theme::Dark),
        ] {
            let r = Theme::preset(preset).resolve(&ctx);
            let mut src = super::build::sources(&r, &r, &mut Vec::new())?;
            src.base.indicator_width = None;
            src.base.combo_width = None;
            src.base.groove_width = None;
            src.base.thumb_width = None;
            src.cells.checkbox.indicator = None;
            src.cells.slider.thumb_diameter = None;
            src.base.window_shadow = true;
            src.base.window_drop = super::build::drop_shadow(&frame, home);
            let defs = egui::FontDefinitions::default();
            let prefs = crate::accessibility_of(&r);
            let input = crate::style::SchemeInput {
                scheme,
                prefs: &prefs,
                row_height: crate::atlas::row_height(scheme, &src, &defs, None),
                defs: Some(&defs),
                families: None,
                patch: None,
            };
            let mut notes = Vec::new();
            let styles = crate::style::compile_from(&input, &src, &mut notes);
            let at = format!("{key} {scheme:?}");
            for note in crate::known_notes::unknown(preset, &notes) {
                assert!(
                    matches!(note, Note::TransparentFill { .. }),
                    "{at}: {note:?}"
                );
            }
            let carrier = styles.base.visuals.window_shadow;
            assert_eq!(
                (carrier.offset, carrier.spread),
                ([0, 1], 0),
                "{at}: the first layer, its spread saturated"
            );
            let own = scheme.default_style();
            let base = &styles.base;
            assert_eq!(base.spacing.icon_width, own.spacing.icon_width, "{at}");
            assert_eq!(base.spacing.combo_width, own.spacing.combo_width, "{at}");
            assert_eq!(
                base.spacing.scroll.bar_width, own.spacing.scroll.bar_width,
                "{at}"
            );
            let check = styles.cell(Role::Checkbox, RoleVariant::Normal);
            assert_eq!(check.spacing.icon_width, own.spacing.icon_width, "{at}");
            let slider = styles.cell(Role::Slider, RoleVariant::Normal);
            assert_eq!(
                slider.spacing.interact_size.y, base.spacing.interact_size.y,
                "{at}"
            );
            assert_eq!(base.visuals.window_shadow.spread, 0, "{at}: saturated");
            assert_eq!(base.visuals.window_shadow.blur, 3, "{at}");
        }
    }
    Ok(())
}

/// A stroke `width` wide on side `side` (top, right, bottom, left) alone, in [`LINE`], laid
/// `align`. Test data, no platform's value.
fn one_side(side: usize, width: f32, align: StrokeAlign) -> Stroke {
    let line = |i: usize| {
        if i == side {
            StrokeSide {
                width,
                paint: Paint::Solid(LINE),
            }
        } else {
            StrokeSide::default()
        }
    };
    Stroke::sides(line(0), line(1), line(2), line(3), align)
}

/// The colour of [`one_side`]'s line: opaque, so egui takes it as stated.
const LINE: Color = Color::rgb(0.5, 0.25, 0.75);

/// A line on one side of a panel (0.8.3 spec, the egui part, E8), 1 and 2 px wide: on the side
/// egui paints the panel's separator on, the edge that faces the content (the status bar's top,
/// the toolbar's bottom, the sidebar's right or left), it is that separator, in its width and
/// colour, noted nowhere, and the panel's frame strokes no other side; on another side it is
/// noted at its home and egui's own separator stays, but for a bar whose corners the theme
/// states too (kde-breeze's toolbar: square): its frame draws the line where it stands, and
/// nothing is left to note.
#[test]
fn a_panel_line_on_the_side_facing_the_content_is_its_separator()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::{Note, PanelSide, Role, RoleVariant, Surface};
    use native_theme::{
        PartStated, SidebarPatch, SidebarRule, StatusBarPatch, ToolbarPatch, ToolbarRule,
        WidgetPatchMap,
    };
    let panels: [(Role, PanelSide, &str, &[usize]); 3] = [
        (
            Role::StatusBar,
            PanelSide::Bottom,
            "status_bar.bar.stroke.width",
            &[0],
        ),
        (
            Role::Toolbar,
            PanelSide::Top,
            "toolbar.bar(NONE).stroke.width",
            &[2],
        ),
        (
            Role::Sidebar,
            PanelSide::Left,
            "sidebar.container(NONE).stroke.width",
            &[1, 3],
        ),
    ];
    let drawn = egui::Stroke::new(1.0, super::to_color32(LINE));
    for side in 0..4 {
        for width in [1.0, 2.0] {
            let line = || PartPatch::new().stroke(one_side(side, width, StrokeAlign::Inside));
            let patch = ThemePatch::new().widget_rules(
                WidgetPatchMap::new()
                    .status_bar(StatusBarPatch::new().bar(line()))
                    .toolbar(ToolbarPatch::new().rule(ToolbarRule::new().bar(line())))
                    .sidebar(SidebarPatch::new().rule(SidebarRule::new().container(line()))),
            );
            let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
            let r = theme.resolve(&ThemeContext::light());
            let (toolbar, status_bar) = (r.toolbar.bar(WidgetState::NONE), &r.status_bar.bar);
            assert!(toolbar.stated.contains(PartStated::CORNERS), "the case");
            assert!(!status_bar.stated.contains(PartStated::CORNERS), "the case");
            assert_eq!(
                super::build::bar_frame_draws_stroke(&toolbar, "toolbar"),
                side != 2,
                "{width} px on the toolbar's side {side}"
            );
            let atlas = atlas_of(&theme)?;
            for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                for &(role, panel, home, facing) in &panels {
                    let at = format!("{role:?}, {width} px on side {side}, {scheme:?}");
                    let noted = atlas
                        .notes()
                        .iter()
                        .any(|n| matches!(n, Note::Unmapped { path } if *path == home));
                    let mut cell = egui::Style::default();
                    atlas
                        .role_modifier(scheme, role, RoleVariant::Normal)
                        .apply(&mut cell);
                    let separator = cell.visuals.widgets.noninteractive.bg_stroke;
                    if facing.contains(&side) {
                        assert!(!noted, "{at}: noted");
                        assert_eq!(separator, egui::Stroke { width, ..drawn }, "{at}");
                        assert_eq!(
                            atlas.surface_frame(scheme, Surface::Panel(panel)).stroke,
                            egui::Stroke::NONE,
                            "{at}: the frame strokes a side"
                        );
                    } else {
                        assert_eq!(noted, role != Role::Toolbar, "{at}: noted or not");
                        assert_ne!(separator.color, drawn.color, "{at}");
                    }
                }
            }
        }
    }
    Ok(())
}

/// `paint_edges` on a field of square corners (0.8.3 spec, the egui part, E8): a line on one side
/// at a time, 1 and 2 px wide, is one rectangle of the line's colour along the inside of that
/// side, on whole pixels, whatever the stroke's alignment, and nothing is painted on the other
/// three; `edge_strokes_of` gives that side alone, and `fill_insets_of` ends the fill there at the
/// line's outer edge, its centre line or its inner edge, as the alignment says.
#[test]
fn paint_edges_paints_the_one_side_a_field_states() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{Corners, InputRule, WidgetPatchMap};
    let field = egui::Rect::from_min_max(egui::pos2(10.0, 20.0), egui::pos2(110.0, 50.0));
    let colour = super::to_color32(LINE);
    for side in 0..4 {
        for width in [1.0_f32, 2.0] {
            for align in [
                StrokeAlign::Inside,
                StrokeAlign::Center,
                StrokeAlign::Outside,
            ] {
                let at = format!("{width} px on side {side}, {align:?}");
                let stated = PartPatch::new()
                    .stroke(one_side(side, width, align))
                    .corners(Corners::uniform(0.0));
                let patch =
                    ThemePatch::new().widget_rules(WidgetPatchMap::new().input(
                        native_theme::InputPatch::new().rule(InputRule::new().field(stated)),
                    ));
                let r = Theme::preset(Preset::KdeBreeze)
                    .with_patch(patch)
                    .resolve(&ThemeContext::light());
                let part = r.input.field(WidgetState::NONE);
                let strokes = super::edge_strokes_of(&part);
                for (i, stroke) in strokes.iter().enumerate() {
                    let expected = (i == side).then(|| egui::Stroke::new(width, colour));
                    assert_eq!(*stroke, expected, "{at}: side {i}");
                }
                let end = match align {
                    StrokeAlign::Inside => 0.0,
                    StrokeAlign::Center => 0.5 * width,
                    _ => width,
                };
                for (i, inset) in super::fill_insets_of(&part).into_iter().enumerate() {
                    let expected = if i == side { end } else { 0.0 };
                    assert_eq!(inset, expected, "{at}: side {i}");
                }
                let (x, y) = (field.x_range(), field.y_range());
                let band = match side {
                    0 => egui::Rect::from_x_y_ranges(x, field.top()..=field.top() + width),
                    1 => egui::Rect::from_x_y_ranges(field.right() - width..=field.right(), y),
                    2 => egui::Rect::from_x_y_ranges(x, field.bottom() - width..=field.bottom()),
                    _ => egui::Rect::from_x_y_ranges(field.left()..=field.left() + width, y),
                };
                let ctx = egui::Context::default();
                let out = crate::install_tests::pass(&ctx, egui::RawInput::default(), |ui| {
                    super::paint_edges(ui.painter(), field, &part);
                });
                let painted: Vec<&egui::epaint::RectShape> = out
                    .shapes
                    .iter()
                    .filter_map(|clipped| match &clipped.shape {
                        egui::Shape::Rect(rect) => Some(rect),
                        _ => None,
                    })
                    .collect();
                assert_eq!(painted.len(), 1, "{at}: {painted:?}");
                let rect = painted.first().ok_or("nothing painted")?;
                assert_eq!(rect.rect, band, "{at}");
                assert_eq!(rect.fill, colour, "{at}");
                assert_eq!(rect.stroke, egui::Stroke::NONE, "{at}");
            }
        }
    }
    Ok(())
}

/// Review AG, minor 1 (K252): a side line narrower than a device pixel is one pixel at Qt's thin
/// pen's share of its alpha only where the theme states `layout.raster_rule` `QtRaster`, else at
/// its width times the scale: a 1-point top line at 0.7, the two shares apart.
#[test]
fn a_thin_side_line_takes_qts_share_where_the_theme_states_the_raster_rule()
-> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{InputRule, RasterRule, WidgetPatchMap};
    let field = egui::Rect::from_min_max(egui::pos2(10.0, 20.0), egui::pos2(110.0, 50.0));
    let colour = super::to_color32(LINE);
    let patch = ThemePatch::new().widget_rules(WidgetPatchMap::new().input(
        native_theme::InputPatch::new().rule(
            InputRule::new().field(PartPatch::new().stroke(one_side(0, 1.0, StrokeAlign::Inside))),
        ),
    ));
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let part = r.input.field(WidgetState::NONE);
    let s = 0.7_f32;
    let pen = crate::pixels::ThinPen::at(0.0, 1.0, s).ok_or("a thin pen at 0.7")?;
    let fill = |raster| {
        let shapes = super::edge_shapes(field, &part, (s, raster));
        match shapes.as_slice() {
            [egui::Shape::Rect(rect)] => Ok(rect.fill),
            other => Err(format!("{raster:?}: {other:?}")),
        }
    };
    let (qt, own) = (colour.gamma_multiply(pen.share), colour.gamma_multiply(s));
    assert_ne!(qt, own, "else this proves nothing");
    assert_eq!(fill(Some(RasterRule::QtRaster))?, qt, "QtRaster");
    assert_eq!(fill(None)?, own, "unstated");
    Ok(())
}

/// `input_frame` on a field whose line is on one side, which no one `egui::Stroke` holds: a
/// frame with no stroke, as egui's frame would draw the line on every side, whose margin is the
/// field's padding on each side plus that side's line, so the caller paints the line with
/// `paint_edges` inside it; `input_margin` the same margin. A line on one side, 1 and 2 px.
#[test]
fn input_frame_leaves_a_line_on_one_side_to_paint_edges() -> Result<(), Box<dyn std::error::Error>>
{
    use crate::{NativeThemeUiExt as _, Role, RoleVariant};
    use native_theme::{InputRule, WidgetPatchMap};
    for side in 0..4 {
        for width in [1.0_f32, 2.0] {
            let at = format!("{width} px on side {side}");
            let patch =
                ThemePatch::new().widget_rules(WidgetPatchMap::new().input(
                    native_theme::InputPatch::new().rule(InputRule::new().field(
                        PartPatch::new().stroke(one_side(side, width, StrokeAlign::Inside)),
                    )),
                ));
            let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
            let atlas = atlas_of(&theme)?;
            let r = theme.resolve(&ThemeContext::light());
            let field = r.input.field(WidgetState::NONE);
            let padding = super::padding_of(&field);
            let margin = super::input_margin(&r).map_err(|e| format!("{at}: {e:?}"))?;
            let got = [margin.top, margin.right, margin.bottom, margin.left];
            for (i, (got, pad)) in got.into_iter().zip(padding).enumerate() {
                let pad = pad.ok_or("kde-breeze states the field's padding")?;
                let line = if i == side { width } else { 0.0 };
                assert_eq!(f32::from(got), (pad + line).round(), "{at}: side {i}");
            }
            let ctx = egui::Context::default();
            ctx.set_theme(egui::Theme::Light);
            atlas.install(&ctx);
            let id = egui::Id::unique("field");
            let mut frame = None;
            let _ = crate::install_tests::pass(&ctx, egui::RawInput::default(), |ui| {
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    frame = Some(super::input_frame(ui, id, &r));
                });
            });
            let frame = frame
                .ok_or("no pass")?
                .map_err(|e| format!("{at}: {e:?}"))?;
            assert_eq!(frame.stroke, egui::Stroke::NONE, "{at}");
            assert_eq!(
                frame.total_margin(),
                egui::epaint::MarginF32::from(margin),
                "{at}"
            );
        }
    }
    Ok(())
}

/// K194: a field's line fades to the focused colour and back over 100 ms by the fade its part
/// states, whatever draws the field inside the frame; its width stays.
#[test]
fn input_frames_line_fades_with_the_focus() -> Result<(), Box<dyn std::error::Error>> {
    use crate::{NativeThemeUiExt as _, Role, RoleVariant};
    let theme = Theme::preset(Preset::KdeBreeze);
    let r = theme.resolve(&ThemeContext::light());
    let ctx = egui::Context::default();
    ctx.set_theme(egui::Theme::Light);
    atlas_of(&theme)?.install(&ctx);
    let id = egui::Id::unique("field");
    // two passes at one moment: the frame reads the field's response of the pass before
    let stroke = |ms: f64| -> Result<egui::Stroke, Box<dyn std::error::Error>> {
        let mut frame = None;
        for _ in 0..2 {
            let input = egui::RawInput {
                time: Some(2.0 + ms / 1000.0),
                focused: true,
                ..Default::default()
            };
            let _ = crate::install_tests::pass(&ctx, input, |ui| {
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    frame = Some(super::input_frame(ui, id, &r));
                    let _ = ui.interact(
                        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(80.0, 20.0)),
                        id,
                        egui::Sense::click(),
                    );
                });
            });
        }
        let frame = frame.ok_or("no pass")?.map_err(|e| format!("{e:?}"))?;
        Ok(frame.stroke)
    };
    let rest = stroke(0.0)?;
    ctx.memory_mut(|m| m.request_focus(id));
    assert_eq!(stroke(0.0)?, rest, "it sets off from the resting line");
    let half = stroke(50.0)?;
    let focused = stroke(100.0)?;
    let want = super::state_line_color(&r.input.field(WidgetState::FOCUSED), "test")
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(Some(focused.color), want);
    assert_ne!(focused.color, rest.color, "else this proves nothing");
    let halfway = |a: u8, b: u8, got: u8| (i32::from(a) + i32::from(b) - 2 * i32::from(got)).abs();
    for ((a, b), got) in rest
        .color
        .to_array()
        .into_iter()
        .zip(focused.color.to_array())
        .zip(half.color.to_array())
    {
        assert!(halfway(a, b, got) <= 2, "{rest:?} {half:?} {focused:?}");
    }
    ctx.memory_mut(|m| m.surrender_focus(id));
    assert_eq!(stroke(200.0)?, focused);
    assert_eq!(stroke(250.0)?, half);
    assert_eq!(stroke(300.0)?, rest);
    assert_eq!([half.width, focused.width], [rest.width; 2]);
    Ok(())
}

/// `text_area_frame` on a multi-line field whose line is on one side, as `input_frame` on a
/// single-line one: a frame with no stroke, whose margin is the field's padding on each side
/// plus that side's line, so the caller paints the line with `paint_edges` inside it;
/// `text_area_margin` the same margin. A line on one side, 1 and 2 px.
#[test]
fn text_area_frame_leaves_a_line_on_one_side_to_paint_edges()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::{NativeThemeUiExt as _, Role, RoleVariant};
    use native_theme::{InputRule, WidgetPatchMap};
    for side in 0..4 {
        for width in [1.0_f32, 2.0] {
            let at = format!("{width} px on side {side}");
            let patch =
                ThemePatch::new().widget_rules(WidgetPatchMap::new().text_area(
                    native_theme::InputPatch::new().rule(InputRule::new().field(
                        PartPatch::new().stroke(one_side(side, width, StrokeAlign::Inside)),
                    )),
                ));
            let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
            let atlas = atlas_of(&theme)?;
            let r = theme.resolve(&ThemeContext::light());
            let field = r.text_area.field(WidgetState::NONE);
            let padding = super::padding_of(&field);
            let margin = super::text_area_margin(&r).map_err(|e| format!("{at}: {e:?}"))?;
            let got = [margin.top, margin.right, margin.bottom, margin.left];
            for (i, (got, pad)) in got.into_iter().zip(padding).enumerate() {
                let pad = pad.ok_or("kde-breeze states the text area's padding")?;
                let line = if i == side { width } else { 0.0 };
                assert_eq!(f32::from(got), (pad + line).round(), "{at}: side {i}");
            }
            let ctx = egui::Context::default();
            ctx.set_theme(egui::Theme::Light);
            atlas.install(&ctx);
            let id = egui::Id::unique("field");
            let mut frame = None;
            let _ = crate::install_tests::pass(&ctx, egui::RawInput::default(), |ui| {
                ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                    frame = Some(super::text_area_frame(ui, id, &r));
                });
            });
            let (frame, _) = frame
                .ok_or("no pass")?
                .map_err(|e| format!("{at}: {e:?}"))?;
            assert_eq!(frame.stroke, egui::Stroke::NONE, "{at}");
            assert_eq!(
                frame.total_margin(),
                egui::epaint::MarginF32::from(margin),
                "{at}"
            );
        }
    }
    Ok(())
}

/// windows-11's focused field and text area, the accent line 2 wide below and the grey one 1 wide
/// on the other sides (windows.md D22), which no one `egui::Stroke` holds: `input_frame` and
/// `text_area_frame` give a frame all the same, without a stroke and with the resting frame's
/// margins, so that neither the box nor its text moves with the focus; and the caller's
/// `paint_edges` puts each side's line there once, the install plugin adding none.
#[test]
fn a_focused_fields_wider_lower_line_leaves_its_frame_and_is_painted_once()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::{NativeThemeUiExt as _, Role, RoleVariant};
    use egui::emath::GuiRounding as _;
    let theme = Theme::preset(Preset::Windows11);
    let r = theme.resolve(&ThemeContext::light());
    let grey = egui::Stroke::new(1.0, egui::Color32::from_black_alpha(0x0f));
    let accent = egui::Stroke::new(2.0, egui::Color32::from_rgb(0x00, 0x67, 0xc0));
    for area in [false, true] {
        let at = if area { "the text area" } else { "the field" };
        let focused = if area {
            r.text_area.field(WidgetState::FOCUSED)
        } else {
            r.input.field(WidgetState::FOCUSED)
        };
        let lines = super::edge_strokes_of(&focused);
        assert_eq!(lines, [grey, grey, accent, grey].map(Some), "{at}");
        let ctx = egui::Context::default();
        ctx.set_theme(egui::Theme::Light);
        atlas_of(&theme)?.install(&ctx);
        let id = egui::Id::unique("field");
        let mut text = String::from("Text");
        // the second of two passes, as the frame reads the field's response of the pass before
        let mut shown = || -> Result<_, Box<dyn std::error::Error>> {
            let mut laid = None;
            let mut shapes = Vec::new();
            for _ in 0..2 {
                let input = egui::RawInput {
                    focused: true,
                    ..Default::default()
                };
                let out = crate::install_tests::pass(&ctx, input, |ui| {
                    let field = ui.native_scope(
                        Role::Input,
                        RoleVariant::Normal,
                        |ui| -> Result<_, crate::Unmapped> {
                            let (frame, edit) = if area {
                                let (frame, _) = super::text_area_frame(ui, id, &r)?;
                                (frame, egui::TextEdit::multiline(&mut text))
                            } else {
                                let frame = super::input_frame(ui, id, &r)?;
                                (frame, egui::TextEdit::singleline(&mut text))
                            };
                            let edit = edit.id(id).desired_width(120.0).frame(frame).show(ui);
                            let field = edit.response.response.rect;
                            if ui.memory(|m| m.has_focus(id)) {
                                super::paint_edges(ui.painter(), field, &focused);
                            }
                            Ok((frame, field, edit.galley_pos))
                        },
                    );
                    laid = Some(field.inner);
                });
                shapes = out.shapes.into_iter().map(|c| c.shape).collect();
            }
            let (frame, field, words) = laid.ok_or("no pass")??;
            Ok((frame, field, words, shapes))
        };
        let (rest, resting, rest_words, _) = shown()?;
        ctx.memory_mut(|m| m.request_focus(id));
        let (frame, field, words, shapes) = shown()?;
        assert_eq!(rest.stroke.width, 1.0, "{at}: the frame's own line at rest");
        assert_eq!(frame.stroke, egui::Stroke::NONE, "{at}");
        assert_eq!(frame.total_margin(), rest.total_margin(), "{at}");
        assert_eq!((field, words), (resting, rest_words), "{at}");
        if area {
            // 5, 6, 6 and 10 as stated, and the resting line's 1
            let stated = egui::epaint::MarginF32 {
                left: 11.0,
                right: 7.0,
                top: 6.0,
                bottom: 7.0,
            };
            assert_eq!(frame.total_margin(), stated, "{at}");
        }
        let mut stack = shapes;
        let mut meshes = Vec::new();
        while let Some(shape) = stack.pop() {
            match shape {
                egui::Shape::Vec(inner) => stack.extend(inner),
                egui::Shape::Mesh(mesh) => meshes.push(mesh),
                egui::Shape::Rect(b) => assert!(b.stroke.is_empty(), "{at}: another line, {b:?}"),
                _ => {}
            }
        }
        let [mesh] = meshes.as_slice() else {
            return Err(format!("{at}: the lines are painted {} times", meshes.len()).into());
        };
        // each straight side is eight vertices: nothing, the line, the line and nothing across it
        // at either end, the soft edges half in the line and half out
        let field = field.round_to_pixels(1.0);
        let mut drawn = [None; 4];
        for quad in mesh.vertices.chunks_exact(8) {
            let [outer, near, far, inner, to, ..] = quad else {
                continue;
            };
            if outer.pos.distance(to.pos) < 10.0 {
                continue;
            }
            let width = 0.5 * (outer.pos.distance(inner.pos) + near.pos.distance(far.pos));
            let middle = outer.pos.lerp(to.pos, 0.5);
            let inside = [
                middle.y - field.top(),
                field.right() - middle.x,
                field.bottom() - middle.y,
                middle.x - field.left(),
            ];
            for (side, inside) in drawn.iter_mut().zip(inside) {
                if inside < 0.0 {
                    assert_eq!(*side, None, "{at}: a side drawn twice");
                    *side = Some((width, near.color));
                }
            }
        }
        for (drawn, line) in drawn.into_iter().zip([grey, grey, accent, grey]) {
            let (width, color) = drawn.ok_or_else(|| format!("{at}: no line on a side"))?;
            assert!((width - line.width).abs() < 1e-3, "{at}: {width}, {line:?}");
            assert_eq!(color, line.color, "{at}");
        }
    }
    Ok(())
}

/// `paint_edges` at 1.5 pixels per point, on a box off the pixel grid: each side's band lies on
/// whole physical pixels, so no band ends a fraction of a pixel into its neighbour's or leaves
/// a sliver beside it, and a 1 px line is still painted on every side.
#[test]
fn paint_edges_puts_each_band_on_whole_pixels() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{InputRule, WidgetPatchMap};
    let ppp = 1.5_f32;
    let field = egui::Rect::from_min_max(egui::pos2(10.2, 20.1), egui::pos2(110.4, 50.3));
    let line = Stroke::uniform(1.0, LINE);
    let patch = ThemePatch::new().widget_rules(WidgetPatchMap::new().input(
        native_theme::InputPatch::new().rule(InputRule::new().field(PartPatch::new().stroke(line))),
    ));
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let part = r.input.field(WidgetState::NONE);
    let ctx = egui::Context::default();
    let mut input = egui::RawInput::default();
    if let Some(viewport) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
        viewport.native_pixels_per_point = Some(ppp);
    }
    let out = crate::install_tests::pass(&ctx, input, |ui| {
        super::paint_edges(ui.painter(), field, &part);
    });
    let painted: Vec<egui::Rect> = out
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => Some(rect.rect),
            _ => None,
        })
        .collect();
    assert_eq!(painted.len(), 4, "{painted:?}");
    for band in painted {
        for edge in [band.min.x, band.min.y, band.max.x, band.max.y] {
            let px = edge * ppp;
            assert!(
                (px - px.round()).abs() < 1e-3,
                "{band:?}: {edge} off the grid"
            );
        }
        // each as wide as the others: with every edge rounded by itself the bottom's is one
        let wide = band.width().min(band.height()) * ppp;
        assert!((wide - 2.0).abs() < 1e-3, "{band:?}: {wide} pixels");
    }
    Ok(())
}

/// `paint_edges` at 1 pixel per point draws a line narrower than a pixel one physical pixel
/// wide at Qt's whole pass of the pen, ⌊255 × ⌊256 × 0.4⌋ / 256⌋ = 101 of 255 (K416): each
/// side of a 0.4 px line of a box on the grid lies along the edge's inner side, the left and
/// right ones between the others. Test data, no platform's value.
#[test]
fn paint_edges_keeps_a_line_thinner_than_a_pixel() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{InputRule, WidgetPatchMap};
    let field = egui::Rect::from_min_max(egui::pos2(10.0, 20.0), egui::pos2(110.0, 50.0));
    let line = Stroke::uniform(0.4, LINE);
    let patch = ThemePatch::new().widget_rules(WidgetPatchMap::new().input(
        native_theme::InputPatch::new().rule(InputRule::new().field(PartPatch::new().stroke(line))),
    ));
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let part = r.input.field(WidgetState::NONE);
    let ctx = egui::Context::default();
    // Qt's pass where the installed theme states `layout.raster_rule` `QtRaster`, as kde-breeze
    crate::install_tests::preset_atlas(Preset::KdeBreeze)?.install(&ctx);
    let mut input = egui::RawInput::default();
    if let Some(viewport) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
        viewport.native_pixels_per_point = Some(1.0);
    }
    let out = crate::install_tests::pass(&ctx, input, |ui| {
        super::paint_edges(ui.painter(), field, &part);
    });
    let mut painted: Vec<[f32; 4]> = out
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => Some(rect),
            _ => None,
        })
        .inspect(|shape| {
            assert_eq!(
                shape.fill,
                super::to_color32(LINE).gamma_multiply(101.0 / 255.0)
            );
        })
        .map(|shape| shape.rect)
        .map(|b| [b.min.x, b.min.y, b.max.x, b.max.y])
        .collect();
    painted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut want = vec![
        [10.0, 20.0, 110.0, 21.0],
        [10.0, 49.0, 110.0, 50.0],
        [10.0, 21.0, 11.0, 49.0],
        [109.0, 21.0, 110.0, 49.0],
    ];
    want.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    assert_eq!(painted, want);
    Ok(())
}

/// A disabled text field is outlined in the line a rule states for `input.field(DISABLED)`, not
/// in the resting field's: the `Input` role's `Disabled` cell writes it into the entry a disabled
/// `TextEdit` outlines from, `inactive.bg_stroke`, at the width the rule states. kde-breeze with
/// the rule laid over it, and kde-breeze's own (its disabled field's frame, N3) unpatched.
#[test]
fn a_disabled_field_takes_the_disabled_line() -> Result<(), Box<dyn std::error::Error>> {
    use native_theme::{InputRule, RuleSelector, WidgetPatchMap};
    let mut disabled = RuleSelector::default();
    disabled.required_states = WidgetState::DISABLED;
    let patch = ThemePatch::new().widget_rules(
        WidgetPatchMap::new().input(
            native_theme::InputPatch::new().rule(
                InputRule::new()
                    .selector(disabled)
                    .field(PartPatch::new().stroke(Stroke::uniform(2.0, LINE))),
            ),
        ),
    );
    disabled_line_holds(&Theme::preset(Preset::KdeBreeze).with_patch(patch))?;
    disabled_line_holds(&Theme::preset(Preset::KdeBreeze))
}

/// [`a_disabled_field_takes_the_disabled_line`] on `theme`, in both schemes.
fn disabled_line_holds(theme: &Theme) -> Result<(), Box<dyn std::error::Error>> {
    use crate::{Role, RoleVariant};
    let atlas = atlas_of(theme)?;
    for (scheme, ctx) in [
        (egui::Theme::Light, ThemeContext::light()),
        (egui::Theme::Dark, ThemeContext::dark()),
    ] {
        let r = theme.resolve(&ctx);
        let disabled = r.input.field(WidgetState::DISABLED);
        assert!(
            disabled
                .from_state
                .contains(native_theme::PartStated::STROKE),
            "{scheme:?}: a rule states the disabled field's line"
        );
        let line = super::stroke_color_of(&disabled).ok_or("no disabled line colour")?;
        let width = super::stroke_width_of(&disabled).ok_or("no disabled line width")?;
        let rest = super::stroke_color_of(&r.input.field(WidgetState::NONE))
            .ok_or("no resting line colour")?;
        assert_ne!(line, rest, "{scheme:?}: the two lines differ");
        let mut cell = egui::Style::default();
        atlas
            .role_modifier(scheme, Role::Input, RoleVariant::Disabled)
            .apply(&mut cell);
        assert_eq!(
            cell.visuals.widgets.inactive.bg_stroke,
            egui::Stroke::new(width, line),
            "{scheme:?}"
        );
    }
    Ok(())
}

/// adwaita's lines (core round 77, item 2; gnome-black-box.md GN-46): under
/// `Contrast::High` the default border, the separator and the splitter's line are the window
/// text at half its alpha (#00000666 light, #ffffff80 dark), at normal contrast the separator at
/// 0.12 / 0.15 (#0000061f, #ffffff26), all translucent, laid over what lies under them. The atlas
/// hands each to egui as stated, its alpha kept: the base style's frame and separator line
/// (`noninteractive.bg_stroke`), the `Role::Separator` cell's line and the `Role::Splitter`
/// cell's resting line, never flattened to an opaque grey over a ground it does not know, so
/// egui composites each over the pixels it is drawn on. Under `Contrast::High` so is the unchecked
/// box's outline (`Role::Checkbox`), whose box has no fill (gnome.md, row 1.16); with an opaque
/// one patched under it, the outline, laid inside it, is over that fill alone.
#[test]
fn adwaitas_translucent_lines_reach_egui_unflattened() -> Result<(), Box<dyn std::error::Error>> {
    use crate::{Role, RoleVariant};
    use native_theme::Contrast;
    let own = Theme::preset(Preset::Adwaita);
    let filled = own.clone().with_patch(ThemePatch::from_toml(
        "[[widgets.checkbox.rules]]\nstates = []\nindicator.fill = \"#4080c0\"\n",
    )?);
    for (theme, contrast, box_alpha) in [
        (&own, Contrast::Normal, 0),
        (&own, Contrast::High, 0),
        (&filled, Contrast::High, u8::MAX),
    ] {
        let [light, light_inactive, dark, dark_inactive] = [
            ThemeContext::light(),
            ThemeContext::light().with_window_active(false),
            ThemeContext::dark(),
            ThemeContext::dark().with_window_active(false),
        ]
        .map(|ctx| theme.resolve(&ctx.with_contrast(contrast)));
        let atlas = super::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
        for (scheme, r) in [(egui::Theme::Light, &light), (egui::Theme::Dark, &dark)] {
            let case = format!("{contrast:?} {scheme:?}, a box of alpha {box_alpha}");
            let styles = atlas.scheme(scheme);
            let separator = super::to_color32(r.separator.color);
            assert!(separator.a() < u8::MAX, "{case}: the separator translucent");
            let drawn = styles
                .cell(Role::Separator, RoleVariant::Normal)
                .visuals
                .widgets
                .noninteractive
                .bg_stroke
                .color;
            assert_eq!(drawn, separator, "{case}: the separator as stated");
            if contrast != Contrast::High {
                continue;
            }
            let border = r
                .colors
                .window
                .border
                .map(super::to_color32)
                .ok_or("colors.window.border")?;
            assert!(border.a() < u8::MAX, "{case}: the border translucent");
            assert_eq!(border, separator, "{case}: one line, the text at half");
            let base = &styles.base.visuals;
            assert_eq!(
                base.widgets.noninteractive.bg_stroke.color, border,
                "{case}"
            );
            let splitter = super::fill_color(&r.splitter.handle(WidgetState::NONE))
                .ok_or("splitter.handle(NONE).fill")?;
            assert!(
                splitter.a() < u8::MAX,
                "{case}: the splitter line translucent"
            );
            let drawn = styles
                .cell(Role::Splitter, RoleVariant::Normal)
                .visuals
                .widgets
                .noninteractive
                .bg_stroke
                .color;
            assert_eq!(drawn, splitter, "{case}: the splitter line as stated");
            // the unchecked box's outline, as stated over no fill; inside an opaque fill over that
            // fill alone (`stroke_color_over`), egui ending the fill at the stroke's inner edge,
            // never over a guessed ground
            let part = r.checkbox.indicator(WidgetState::NONE);
            let stated = crate::stroke_color_of(&part)
                .ok_or_else(|| format!("{case}: the unchecked outline states a line"))?;
            assert!(
                stated.a() < u8::MAX,
                "{case}: the unchecked outline translucent"
            );
            let fill = super::fill_color(&part);
            assert_eq!(
                fill.map(|fill| fill.a()),
                Some(box_alpha),
                "{case}: the unchecked box's fill"
            );
            let drawn = styles
                .cell(Role::Checkbox, RoleVariant::Normal)
                .visuals
                .widgets
                .inactive
                .bg_stroke
                .color;
            let want = crate::stroke_color_over(&part, stated, fill);
            assert_eq!(drawn, want, "{case}: the unchecked outline");
            assert_eq!(want == stated, box_alpha == 0, "{case}: {want:?}");
        }
    }
    Ok(())
}
