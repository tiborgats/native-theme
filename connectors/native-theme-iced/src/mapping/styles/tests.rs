//! The 0.8.0 style functions on themes built for the case: a stated value
//! the presets do not show, or one they leave unstated.

use std::sync::Arc;

use iced_core::Background;
use iced_core::Color as IcedColor;
use native_theme::{
    ButtonRule, ButtonVariant, CheckboxRule, Color, ComboBoxRule, Corners, ExpanderRule,
    GradientStop, IconPatch, InputRule, LinkRule, MaterialKind, MaterialSpec, MenuRule, Paint,
    PaintLayer, PartPatch, PartStated, Preset, RadioRule, ResolvedTheme, ScrollbarRule,
    SegmentedControlRule, ShadowLayer, SliderRule, StatusKind, Stroke, StrokeAlign, SwitchRule,
    TextPatch, TextStated, Theme, ThemeContext, ThemePatch, ToolbarRule, WidgetState,
};

use super::super::borders::{line, line_or_none};
use super::super::{fill, text_color, to_color, to_theme};
use crate::toolkit::styles::ICED_DISABLED_BUTTON_ALPHA;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The presets, each scheme, each with `patch` laid over it.
fn every_preset_with(patch: &ThemePatch) -> Vec<(Preset, ResolvedTheme)> {
    Preset::ALL
        .iter()
        .flat_map(|&p| {
            [ThemeContext::light(), ThemeContext::dark()]
                .map(|ctx| (p, Theme::preset(p).with_patch(patch.clone()).resolve(&ctx)))
        })
        .collect()
}

const LABEL: Color = Color::new(0.1, 0.2, 0.3, 1.0);

/// A part patch that states a fill and a stroke for every state, which
/// leaves no state a rule of its own for either (spec §3, the rule engine: a
/// later matching rule with no required states clears the `from_state`
/// bit).
fn every_state() -> PartPatch {
    PartPatch::new()
        .fill(Paint::Solid(DISTINCT))
        .stroke(Stroke::uniform(1.0, LABEL))
}

/// The presets, each scheme.
fn every_preset() -> Vec<(Preset, ResolvedTheme)> {
    Preset::ALL
        .iter()
        .flat_map(|&p| {
            [ThemeContext::light(), ThemeContext::dark()]
                .map(|ctx| (p, Theme::preset(p).resolve(&ctx)))
        })
        .collect()
}

fn background_color(b: Option<Background>) -> Option<IcedColor> {
    match b {
        Some(Background::Color(c)) => Some(c),
        _ => None,
    }
}

/// A button whose theme states no disabled opacity draws each disabled
/// colour the theme states as stated, and fades only the ones it leaves to
/// iced, as iced's own classes do; its stroke, `button.body(DISABLED)`'s
/// where a rule states it for `DISABLED`, else the one at rest, is laid
/// over the fill so painted.
#[test]
fn a_button_with_no_disabled_opacity_halves_only_what_the_theme_leaves_to_iced() -> TestResult {
    let (mut stated, mut left) = (0, 0);
    for (preset, mut r) in every_preset() {
        r.button.disabled_opacity = None;
        let theme = to_theme(&r)?;
        let style = super::button(&r)?(&theme, iced_widget::button::Status::Disabled);

        let body = r.button.body(WidgetState::DISABLED);
        let expected_fill = if body.from_state.contains(PartStated::FILL) {
            stated += 1;
            fill(&body, "fill")?
        } else {
            left += 1;
            fill(&r.button.body(WidgetState::NONE), "fill")?.scale_alpha(ICED_DISABLED_BUTTON_ALPHA)
        };
        let label = r.button.label(WidgetState::DISABLED);
        let expected_label = if label.from_state.contains(TextStated::COLOR) {
            text_color(&label, "label")?
        } else {
            text_color(&r.button.label(WidgetState::NONE), "label")?
                .scale_alpha(ICED_DISABLED_BUTTON_ALPHA)
        };
        let stroke = if body.from_state.contains(PartStated::STROKE) {
            line_or_none(&body, "stroke")?
        } else {
            line_or_none(&r.button.body(WidgetState::NONE), "stroke")?
        };

        assert_eq!(
            background_color(style.background),
            Some(expected_fill),
            "{preset:?}"
        );
        assert_eq!(style.text_color, expected_label, "{preset:?}");
        assert_eq!(
            style.border.color,
            stroke.over(expected_fill),
            "{preset:?}: the stroke over the fill painted"
        );
    }
    assert!(
        stated > 0 && left > 0,
        "both cases covered: {stated} stated, {left} left to iced"
    );
    Ok(())
}

/// A disabled toolbar button whose theme states an opacity and no disabled
/// label fades the label at rest by that opacity, as the plain button does.
#[test]
fn a_toolbar_button_fades_its_label_by_a_stated_opacity() -> TestResult {
    const OPACITY: f32 = 0.5;
    for (preset, r) in every_preset() {
        let mut b = super::button_source(&r)?;
        b.disabled_opacity = Some(OPACITY);
        let mut t = super::toolbar_button_source(&r)?;
        let labels = &mut t.labels;
        labels.disabled = None;
        let rest = labels.rest;
        let theme = to_theme(&r)?;
        let rest = rest.unwrap_or(
            iced_widget::button::secondary(&theme, iced_widget::button::Status::Active).text_color,
        );
        let style = crate::toolkit::styles::toolbar_button_from(&b, &t, false)(
            &theme,
            iced_widget::button::Status::Disabled,
        );
        assert_eq!(
            style.text_color,
            crate::toolkit::styles::faded(rest, OPACITY),
            "{preset:?}"
        );
    }
    Ok(())
}

/// A toolbar button is lettered in `toolbar.button_label(<state>)`, the
/// label at rest iced's own where the toolbar states none (spec §10, rule
/// 0), never in the push button's labels.
#[test]
fn a_toolbar_button_reads_the_toolbar_labels() -> TestResult {
    use iced_widget::button::Status;
    let push = IcedColor::from_rgb8(0xf0, 0xa0, 0x14);
    let (mut stated, mut left) = (0, 0);
    for (preset, r) in every_preset() {
        let mut b = super::button_source(&r)?;
        b.label = Some(push);
        b.hover_label = Some(push);
        b.active_label = Some(push);
        b.checked_label = Some(push);
        b.disabled_label = Some(push);
        let t = super::toolbar_button_source(&r)?;
        let labels = t.labels;
        let theme = to_theme(&r)?;
        let style = crate::toolkit::styles::toolbar_button_from(&b, &t, false);
        let rest = style(&theme, Status::Active).text_color;
        match labels.rest {
            Some(label) => {
                stated += 1;
                assert_eq!(rest, label, "{preset:?}: the stated label at rest");
            }
            None => {
                left += 1;
                assert_eq!(
                    rest,
                    iced_widget::button::secondary(&theme, Status::Active).text_color,
                    "{preset:?}: iced's own label at rest"
                );
            }
        }
        for (status, label) in [
            (Status::Hovered, labels.hover),
            (Status::Pressed, labels.pressed),
            (Status::Disabled, labels.disabled),
        ] {
            let drawn = style(&theme, status).text_color;
            if let Some(label) = label {
                assert_eq!(drawn, label, "{preset:?} {status:?}: the stated label");
            }
            assert_ne!(drawn, push, "{preset:?} {status:?}: not the push button's");
        }
        assert_ne!(rest, push, "{preset:?}: not the push button's");
    }
    assert!(
        stated > 0,
        "a stated label at rest covered ({left} left to iced)"
    );
    Ok(())
}

/// A toolbar button is outlined as the toolbar's own button (spec §5, the
/// toolbar's `button` part), never as the push button: its corners
/// `toolbar.button(NONE)`'s, the push button's where unstated, as its
/// padding is, and a hovered stroke a rule states drawn at that stroke's
/// width, on every preset with the push button's corners and stroke patched
/// apart.
#[test]
fn a_toolbar_button_is_outlined_as_its_own_part() -> TestResult {
    use iced_widget::button::Status;
    const WIDTH: f32 = 3.0;
    const PUSH: f32 = 7.0;
    let patch = ThemePatch::new()
        .button(
            ButtonRule::new().body(
                PartPatch::new()
                    .corners(Corners::uniform(PUSH))
                    .stroke(Stroke::uniform(5.0, DISTINCT)),
            ),
        )
        .toolbar(
            ToolbarRule::new()
                .states(WidgetState::HOVER)
                .button(PartPatch::new().stroke(Stroke::uniform(WIDTH, LABEL))),
        );
    let (mut stated, mut left) = (0, 0);
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let style = super::toolbar_button(&r, false)?;
        let rest = r.toolbar.button(WidgetState::NONE);
        let expected = if rest.stated.contains(PartStated::CORNERS) {
            stated += 1;
            super::super::borders::part_radii(&rest, "corners")?
        } else {
            left += 1;
            iced_core::border::radius(PUSH)
        };
        for status in [Status::Active, Status::Hovered, Status::Pressed] {
            assert_eq!(
                style(&theme, status).border.radius,
                expected,
                "{preset:?} {status:?} corners"
            );
        }
        let hovered = style(&theme, Status::Hovered).border;
        assert_eq!(hovered.width, WIDTH, "{preset:?} hovered width");
        assert_eq!(hovered.color, to_color(LABEL), "{preset:?} hovered colour");
    }
    assert!(left > 0, "the push button's corners covered");
    assert!(stated > 0, "the tool button's own corners covered");
    Ok(())
}

/// A toolbar button whose toolbar states no hovered or pressed fill is drawn
/// in iced's own there (spec §10, rule 0), never in the push button's.
#[test]
fn a_toolbar_button_leaves_an_unstated_state_fill_to_iced() -> TestResult {
    use crate::toolkit::styles::Layer;
    use iced_widget::button::Status;
    let push = Some(Layer::Whole(IcedColor::from_rgb8(0xf0, 0xa0, 0x14)));
    for (preset, r) in every_preset() {
        let mut t = super::toolbar_button_source(&r)?;
        t.hover_background = None;
        t.active_background = None;
        let mut b = super::button_source(&r)?;
        let theme = to_theme(&r)?;
        let without = crate::toolkit::styles::toolbar_button_from(&b, &t, false);
        b.hover_background = push;
        b.active_background = push;
        let with = crate::toolkit::styles::toolbar_button_from(&b, &t, false);
        for status in [Status::Hovered, Status::Pressed] {
            assert_eq!(
                with(&theme, status).background,
                without(&theme, status).background,
                "{preset:?} {status:?}"
            );
        }
    }
    Ok(())
}

/// A disabled toolbar button is filled in the theme's answer for the state
/// it is in: `toolbar.button(DISABLED)`'s off, `(DISABLED | CHECKED)`'s
/// checked (spec §10, rule 0), on a theme whose two answers differ.
#[test]
fn a_disabled_checked_toolbar_button_takes_the_disabled_checked_fill() -> TestResult {
    use iced_widget::button::Status;
    let patch = ThemePatch::new()
        .toolbar(
            ToolbarRule::new()
                .states(WidgetState::DISABLED)
                .button(PartPatch::new().fill(Paint::Solid(DISTINCT))),
        )
        .toolbar(
            ToolbarRule::new()
                .states(WidgetState::DISABLED | WidgetState::CHECKED)
                .button(PartPatch::new().fill(Paint::Solid(LABEL))),
        );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        for (checked, fill) in [(false, DISTINCT), (true, LABEL)] {
            assert_eq!(
                super::toolbar_button(&r, checked)?(&theme, Status::Disabled).background,
                Some(Background::Color(to_color(fill))),
                "{preset:?} checked {checked}"
            );
        }
    }
    Ok(())
}

/// A disabled toolbar button is lettered in the theme's answer for the state
/// it is in: `toolbar.button_label(DISABLED)`'s off, `(DISABLED |
/// CHECKED)`'s checked, as windows-11 and adwaita state them apart. Without
/// the code both are `(DISABLED)`'s.
#[test]
fn a_disabled_checked_toolbar_button_takes_the_disabled_checked_label() -> TestResult {
    use iced_widget::button::Status;
    let patch = ThemePatch::new()
        .toolbar(
            ToolbarRule::new()
                .states(WidgetState::DISABLED)
                .button_label(TextPatch::new().color(DISTINCT)),
        )
        .toolbar(
            ToolbarRule::new()
                .states(WidgetState::DISABLED | WidgetState::CHECKED)
                .button_label(TextPatch::new().color(LABEL)),
        );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        for (checked, label) in [(false, DISTINCT), (true, LABEL)] {
            assert_eq!(
                super::toolbar_button(&r, checked)?(&theme, Status::Disabled).text_color,
                to_color(label),
                "{preset:?} checked {checked}"
            );
        }
    }
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let [off, on] = [false, true].map(|checked| {
            super::toolbar_button(&r, checked).map(|s| s(&theme, Status::Disabled).text_color)
        });
        let apart = matches!(preset, Preset::Adwaita | Preset::Windows11);
        assert_eq!(off? != on?, apart, "{preset:?}");
    }
    Ok(())
}

/// A disabled checked toolbar button is outlined in the theme's answer for
/// `DISABLED | CHECKED`, at its width, where the theme states the stroke for
/// `CHECKED` or for `DISABLED` by the spec's two queries (spec §2,
/// `from_state`; §10, rules 0 and 0a): here a rule for both flags, one for
/// `DISABLED` alone and one for `CHECKED` alone. Of the presets kde-breeze,
/// windows-11 and the macOS presets state it, by their checked outlines
/// (`toolbar.button(CHECKED)`'s stroke); on the others it keeps the outline
/// at rest, as a disabled button that is off.
#[test]
fn a_disabled_checked_toolbar_button_takes_the_disabled_checked_stroke() -> TestResult {
    use iced_widget::button::Status;
    const WIDTH: f32 = 3.0;
    for states in [
        WidgetState::DISABLED | WidgetState::CHECKED,
        WidgetState::DISABLED,
        WidgetState::CHECKED,
    ] {
        let patch = ThemePatch::new().toolbar(
            ToolbarRule::new()
                .states(states)
                .button(PartPatch::new().stroke(Stroke::uniform(WIDTH, LABEL))),
        );
        for (preset, r) in every_preset_with(&patch) {
            let theme = to_theme(&r)?;
            let rest = super::toolbar_button_undimmed(&r, true)?(&theme, Status::Disabled).border;
            assert_eq!(
                (rest.width, rest.color),
                (WIDTH, to_color(LABEL)),
                "{preset:?} {states:?}"
            );
        }
    }
    let mut stating = Vec::new();
    for (preset, r) in every_preset() {
        if super::toolbar_outline(&r)?.checked_disabled.is_some() {
            if !stating.contains(&preset) {
                stating.push(preset);
            }
            continue;
        }
        let theme = to_theme(&r)?;
        let [off, on] = [false, true].map(|checked| {
            super::toolbar_button(&r, checked).map(|s| s(&theme, Status::Disabled).border)
        });
        let (off, on) = (off?, on?);
        assert_eq!(
            (on.width, on.color, on.radius),
            (off.width, off.color, off.radius),
            "{preset:?}"
        );
    }
    assert_eq!(
        stating,
        [
            Preset::KdeBreeze,
            Preset::MacosMonterey,
            Preset::MacosTahoe,
            Preset::MacosGoldenGate,
            Preset::Windows11
        ]
    );
    Ok(())
}

/// A disabled toolbar button that is off is outlined in
/// `toolbar.button(DISABLED)`'s stroke, at its width, where a rule states it
/// for `DISABLED` (spec §2, `from_state`; §10, rule 0), as the checked one
/// is in `toolbar.button(DISABLED | CHECKED)`'s; where none does it keeps the
/// outline at rest, its width and corners.
#[test]
fn a_disabled_toolbar_button_takes_the_disabled_stroke() -> TestResult {
    use iced_widget::button::Status;
    const WIDTH: f32 = 3.0;
    let patch = ThemePatch::new().toolbar(
        ToolbarRule::new()
            .states(WidgetState::DISABLED)
            .button(PartPatch::new().stroke(Stroke::uniform(WIDTH, LABEL))),
    );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let border = super::toolbar_button(&r, false)?(&theme, Status::Disabled).border;
        assert_eq!(
            (border.width, border.color),
            (WIDTH, to_color(LABEL)),
            "{preset:?}"
        );
    }
    let mut stating = Vec::new();
    for (preset, r) in every_preset() {
        if super::toolbar_outline(&r)?.disabled.is_some() {
            if !stating.contains(&preset) {
                stating.push(preset);
            }
            continue;
        }
        let theme = to_theme(&r)?;
        let style = super::toolbar_button(&r, false)?;
        let [rest, disabled] = [Status::Active, Status::Disabled].map(|s| style(&theme, s).border);
        assert_eq!(
            (disabled.width, disabled.radius),
            (rest.width, rest.radius),
            "{preset:?}"
        );
    }
    // kde-more.md K122: Breeze's disabled tool button.
    assert_eq!(stating, [Preset::KdeBreeze]);
    Ok(())
}

/// A disabled toolbar button, off or checked, the theme draws as the
/// enabled one has its fill and its outline faded by
/// `colors.disabled_opacity`; one with a disabled look of its own is drawn
/// in it. Every preset, and adwaita with one look for every state, whose
/// fill is faded.
#[test]
fn a_disabled_toolbar_button_drawn_as_the_enabled_one_is_faded() -> TestResult {
    use iced_widget::button::Status;
    let alike = ThemePatch::new().toolbar(ToolbarRule::new().button(every_state()));
    let alike = Theme::preset(Preset::Adwaita)
        .with_patch(alike)
        .resolve(&ThemeContext::light());
    let mut faded = Vec::new();
    let themes = every_preset().into_iter();
    for (preset, r) in themes.chain([(Preset::Adwaita, alike)]) {
        let theme = to_theme(&r)?;
        for (checked, on) in [(false, WidgetState::NONE), (true, WidgetState::CHECKED)] {
            let [enabled, off] = [on, on | WidgetState::DISABLED].map(|s| r.toolbar.button(s));
            let opacity = if (enabled.fill, enabled.stroke) == (off.fill.clone(), off.stroke) {
                r.colors.disabled_opacity
            } else {
                1.0
            };
            let style = super::toolbar_button(&r, checked)?(&theme, Status::Disabled);
            let whole = super::toolbar_button_undimmed(&r, checked)?(&theme, Status::Disabled);
            let fill = background_color(whole.background).ok_or("no fill")?;
            let what = format!("{preset:?} checked {checked}");
            assert_eq!(
                background_color(style.background),
                Some(fill.scale_alpha(opacity)),
                "{what}"
            );
            assert_eq!(
                style.border.color,
                whole.border.color.scale_alpha(opacity),
                "{what}"
            );
            assert_eq!(style.text_color, whole.text_color, "{what}");
            if opacity < 1.0 && fill.a > 0.0 && !faded.contains(&(preset, checked)) {
                faded.push((preset, checked));
            }
        }
    }
    for checked in [false, true] {
        assert!(faded.contains(&(Preset::Adwaita, checked)), "{faded:?}");
    }
    Ok(())
}

/// A disabled checked toggle is filled in the theme's answer for the state
/// it is in, `button.body(DISABLED | CHECKED)`'s, not `(DISABLED)`'s (spec
/// §10, rule 0), as a disabled checked toolbar button is: on a theme whose
/// two answers differ, as an unchecked toggle disabled is on a theme that
/// states the first answer's colour for `DISABLED`, and not as one that is
/// off on the same theme.
#[test]
fn a_disabled_checked_toggle_takes_the_disabled_checked_fill() -> TestResult {
    use iced_widget::button::Status;
    fn disabled(
        r: &ResolvedTheme,
        checked: bool,
    ) -> Result<Option<Background>, Box<dyn std::error::Error>> {
        Ok(super::button_toggle(r, checked)?(&to_theme(r)?, Status::Disabled).background)
    }
    let in_disabled = |fill: Color| {
        ButtonRule::new()
            .states(WidgetState::DISABLED)
            .body(PartPatch::new().fill(Paint::Solid(fill)))
    };
    let patch = ThemePatch::new().button(in_disabled(DISTINCT)).button(
        ButtonRule::new()
            .states(WidgetState::DISABLED | WidgetState::CHECKED)
            .body(PartPatch::new().fill(Paint::Solid(LABEL))),
    );
    let in_label = every_preset_with(&ThemePatch::new().button(in_disabled(LABEL)));
    for ((preset, r), (_, in_label)) in every_preset_with(&patch).into_iter().zip(in_label) {
        let checked = disabled(&r, true)?;
        assert_eq!(checked, disabled(&in_label, false)?, "{preset:?}");
        assert_ne!(checked, disabled(&r, false)?, "{preset:?}");
    }
    Ok(())
}

/// A checked toggle whose theme states the checked fill and label for
/// `CHECKED` alone is filled and lettered under the pointer and pressed in
/// the theme's answers for `CHECKED | HOVER` and `CHECKED | PRESSED`, at
/// rest in `CHECKED`'s (spec §10, rule 0: "what the theme
/// states for the state is laid over"), as the toolbar button is; on a
/// theme whose three answers differ.
#[test]
fn a_checked_toggle_takes_the_checked_hovered_and_pressed_fill_and_label() -> TestResult {
    use iced_widget::button::Status;
    const HOVERED: Color = Color::new(0.6, 0.3, 0.1, 1.0);
    const PRESSED: Color = Color::new(0.2, 0.7, 0.4, 1.0);
    let state = |states: WidgetState, colour: Color| {
        ButtonRule::new()
            .states(states)
            .body(PartPatch::new().fill(Paint::Solid(colour)))
            .label(TextPatch::new().color(colour))
    };
    let patch = ThemePatch::new()
        .button(state(WidgetState::CHECKED, DISTINCT))
        .button(state(WidgetState::CHECKED | WidgetState::HOVER, HOVERED))
        .button(state(WidgetState::CHECKED | WidgetState::PRESSED, PRESSED));
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let toggle = super::button_toggle(&r, true)?;
        for (status, colour) in [
            (Status::Active, DISTINCT),
            (Status::Hovered, HOVERED),
            (Status::Pressed, PRESSED),
        ] {
            let drawn = toggle(&theme, status);
            assert_eq!(
                drawn.background,
                Some(Background::Color(to_color(colour))),
                "{preset:?} {status:?}"
            );
            assert_eq!(drawn.text_color, to_color(colour), "{preset:?} {status:?}");
        }
    }
    Ok(())
}

/// A field whose theme states no disabled opacity is drawn in the disabled
/// colours the theme states, not faded again.
#[test]
fn a_field_with_no_disabled_opacity_is_drawn_as_stated() -> TestResult {
    for (preset, mut r) in every_preset() {
        r.input.disabled_opacity = None;
        let theme = to_theme(&r)?;
        let style = super::text_input(&r)?(&theme, iced_widget::text_input::Status::Disabled);

        let field = r.input.field(WidgetState::DISABLED);
        let expected_fill = if field.from_state.contains(PartStated::FILL) {
            fill(&field, "fill")?
        } else {
            fill(&r.input.field(WidgetState::NONE), "fill")?
        };
        assert_eq!(
            style.background,
            Background::Color(expected_fill),
            "{preset:?}"
        );
        let text = r.input.text(WidgetState::DISABLED);
        if text.from_state.contains(TextStated::COLOR) {
            assert_eq!(style.value, text_color(&text, "text")?, "{preset:?}");
        }
    }
    Ok(())
}

/// A disabled field's value is the colour a rule for `DISABLED` states
/// (`input.text(DISABLED)`, `text_area.text(DISABLED)`); where none does,
/// iced's own disabled value, which `text_input::default` and
/// `text_editor::default` change from the value at rest (spec §2,
/// `from_state`; §10, rule 0), never the value at rest the query returns.
#[test]
fn a_disabled_fields_value_is_stated_for_the_state_else_iceds_own() -> TestResult {
    let rest = ThemePatch::new()
        .input(InputRule::new().text(TextPatch::new().color(DISTINCT)))
        .text_area(InputRule::new().text(TextPatch::new().color(DISTINCT)));
    let stated = rest
        .clone()
        .input(
            InputRule::new()
                .states(WidgetState::DISABLED)
                .text(TextPatch::new().color(LABEL)),
        )
        .text_area(
            InputRule::new()
                .states(WidgetState::DISABLED)
                .text(TextPatch::new().color(LABEL)),
        );
    for (patch, rule) in [(&rest, false), (&stated, true)] {
        for (preset, mut r) in every_preset_with(patch) {
            r.input.disabled_opacity = None;
            r.text_area.disabled_opacity = None;
            let theme = to_theme(&r)?;
            let what = format!("{preset:?} rule {rule}");
            let input = super::text_input(&r)?(&theme, iced_widget::text_input::Status::Disabled);
            let editor =
                super::text_editor(&r)?(&theme, iced_widget::text_editor::Status::Disabled);
            let (own_input, own_editor) = (
                iced_widget::text_input::default(&theme, iced_widget::text_input::Status::Disabled)
                    .value,
                iced_widget::text_editor::default(
                    &theme,
                    iced_widget::text_editor::Status::Disabled,
                )
                .value,
            );
            if rule {
                assert_eq!(input.value, to_color(LABEL), "{what} input");
                assert_eq!(editor.value, to_color(LABEL), "{what} editor");
            } else {
                assert_eq!(input.value, own_input, "{what} input");
                assert_eq!(editor.value, own_editor, "{what} editor");
                assert_ne!(input.value, to_color(DISTINCT), "{what} input");
            }
        }
    }
    Ok(())
}

const DISTINCT: Color = Color::new(0.25, 0.5, 0.75, 1.0);

/// A disabled field's line is the one the theme states for the disabled
/// state, as its fill is: on kde-breeze, at Breeze's disabled opacity 1,
/// a rule `disabled` with Breeze's disabled frame (kde.md B14, #d6d7d9
/// light and #2d3033 dark) draws it in both fields, where the line at rest
/// differs.
#[test]
fn a_disabled_fields_line_is_the_disabled_states() -> TestResult {
    for (ctx, hex) in [
        (ThemeContext::light(), "#d6d7d9"),
        (ThemeContext::dark(), "#2d3033"),
    ] {
        let frame = Color::from_hex(hex)?;
        let rule = || {
            InputRule::new()
                .states(WidgetState::DISABLED)
                .field(PartPatch::new().stroke(Stroke::uniform(1.0, frame)))
        };
        let r = Theme::preset(Preset::KdeBreeze)
            .with_patch(ThemePatch::new().input(rule()).text_area(rule()))
            .resolve(&ctx);
        let theme = to_theme(&r)?;
        let want = to_color(frame);
        assert_eq!(r.input.disabled_opacity, Some(1.0), "{ctx:?}");
        let disabled = super::text_input(&r)?(&theme, iced_widget::text_input::Status::Disabled);
        let active = super::text_input(&r)?(&theme, iced_widget::text_input::Status::Active);
        assert_eq!(disabled.border.color, want, "{ctx:?} input");
        assert_ne!(active.border.color, want, "{ctx:?} input at rest");
        let editor = super::text_editor(&r)?(&theme, iced_widget::text_editor::Status::Disabled);
        assert_eq!(editor.border.color, want, "{ctx:?} editor");
    }
    Ok(())
}

/// The editor reads the text area's own field, which may differ from the
/// single-line field's.
#[test]
fn the_text_editor_reads_the_text_area_not_the_input() -> TestResult {
    let patch = ThemePatch::new()
        .text_area(InputRule::new().field(PartPatch::new().fill(Paint::Solid(DISTINCT))));
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let editor = super::text_editor(&r)?(&theme, iced_widget::text_editor::Status::Active);
    let input = super::text_input(&r)?(&theme, iced_widget::text_input::Status::Active);
    assert_eq!(editor.background, Background::Color(to_color(DISTINCT)));
    assert_ne!(input.background, editor.background);
    Ok(())
}

/// A layered fill is drawn in the colour a one-colour toolkit renders in
/// its place: the topmost opaque layer.
#[test]
fn a_layered_fill_is_drawn_in_its_fallback() -> TestResult {
    let translucent = Color::new(1.0, 1.0, 1.0, 0.5);
    let layers = Paint::layers(vec![
        PaintLayer::Solid {
            color: DISTINCT,
            blend: Default::default(),
        },
        PaintLayer::Solid {
            color: translucent,
            blend: Default::default(),
        },
    ]);
    let patch = ThemePatch::new().input(InputRule::new().field(PartPatch::new().fill(layers)));
    let r = Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let style = super::text_input(&r)?(&theme, iced_widget::text_input::Status::Active);
    assert_eq!(style.background, Background::Color(to_color(DISTINCT)));
    Ok(())
}

/// A backdrop material of the case, `fallback` its colour for a toolkit
/// without backdrop blur.
fn material(fallback: Color) -> PaintLayer {
    PaintLayer::Material(MaterialSpec::new(
        MaterialKind::Acrylic,
        30.0,
        Color::TRANSPARENT,
        1.0,
        0.0,
        0.0,
        fallback,
    ))
}

/// A material is drawn in its fallback colour (spec §10, rule 2: "render
/// `material.fallback`"), on the surface it lies on whatever that is.
#[test]
fn a_material_fill_is_drawn_in_its_fallback() -> TestResult {
    let patch = ThemePatch::new().input(
        InputRule::new().field(PartPatch::new().fill(Paint::layers(vec![material(DISTINCT)]))),
    );
    let r = Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let style = super::text_input(&r)?(&theme, iced_widget::text_input::Status::Active);
    assert_eq!(style.background, Background::Color(to_color(DISTINCT)));
    Ok(())
}

/// A translucent solid over a material is drawn in the topmost opaque
/// layer's colour, the material's fallback, not flattened onto a surface.
#[test]
fn a_solid_over_a_material_is_drawn_in_the_topmost_opaque_layer() -> TestResult {
    use iced_widget::button::Status;
    let layers = Paint::layers(vec![
        material(DISTINCT),
        PaintLayer::Solid {
            color: Color::new(1.0, 1.0, 1.0, 0.5),
            blend: Default::default(),
        },
    ]);
    let patch = ThemePatch::new().button(ButtonRule::new().body(PartPatch::new().fill(layers)));
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let style = super::button(&r)?(&theme, Status::Active);
        assert_eq!(
            background_color(style.background),
            Some(to_color(DISTINCT)),
            "{preset:?}"
        );
    }
    Ok(())
}

/// Layers that are all gradients and no one linear gradient, here a radial
/// one, have no single colour: a style iced draws in one colour reports them
/// `Unmapped` at their home (spec §10, rule 4), never iced's own fill in
/// their place.
#[test]
fn an_all_gradient_fill_is_unmapped() -> TestResult {
    let gradient = Paint::layers(vec![PaintLayer::RadialGradient {
        center: [0.5, 0.5],
        radius: 0.5,
        stops: Arc::from(vec![
            GradientStop {
                offset: 0.0,
                color: DISTINCT,
            },
            GradientStop {
                offset: 1.0,
                color: LABEL,
            },
        ]),
        blend: Default::default(),
    }]);
    let fill = PartPatch::new().fill(gradient);
    let patch = ThemePatch::new()
        .button(ButtonRule::new().body(fill.clone()))
        .button(
            ButtonRule::new()
                .states(WidgetState::HOVER)
                .body(fill.clone()),
        )
        .toolbar(ToolbarRule::new().bar(fill.clone()))
        .input(InputRule::new().field(fill));
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    assert_eq!(
        super::super::fill_of(&r.button.body(WidgetState::NONE), "at rest"),
        Err(super::super::Unmapped("at rest"))
    );
    assert_eq!(
        super::super::state_fill_of(&r.button.body(WidgetState::HOVER), "hovered"),
        Err(super::super::Unmapped("hovered"))
    );
    assert_eq!(
        super::button(&r).err(),
        Some(super::super::Unmapped("button.body(NONE).fill"))
    );
    assert_eq!(
        super::text_input(&r).err(),
        Some(super::super::Unmapped("input.field(NONE).fill"))
    );
    assert_eq!(
        super::toolbar(&r).err(),
        Some(super::super::Unmapped("toolbar.bar(NONE).fill"))
    );
    Ok(())
}

/// One linear gradient, macOS 15's blue default button's (fits-accents.md
/// G1), reaches iced's own button, check box, radio button and toggler as
/// iced's gradient at its angle and stops, and the flat fill of a state that
/// states one stays flat. Without [`super::shown`] each had the gradient's
/// middle colour.
#[test]
fn a_linear_gradient_reaches_iceds_own_widgets() -> TestResult {
    use iced_widget::{button, checkbox, radio, toggler};
    let (top, foot) = (
        Color::from_srgb8(0x2c, 0x93, 0xff, 255),
        Color::from_srgb8(0x00, 0x79, 0xff, 255),
    );
    let fill = PartPatch::new().fill(Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 180.0,
        stops: Arc::from(
            [(0.0, top), (1.0, foot)].map(|(offset, color)| GradientStop { offset, color }),
        ),
        blend: Default::default(),
    }]));
    let on = WidgetState::CHECKED;
    let patch = ThemePatch::new()
        .button(
            ButtonRule::new()
                .states(WidgetState::DEFAULT)
                .body(fill.clone()),
        )
        .checkbox(CheckboxRule::new().states(on).indicator(fill.clone()))
        .radio(RadioRule::new().states(on).indicator(fill.clone()))
        .switch(SwitchRule::new().states(on).track(fill));
    let r = Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let drawn = [
        super::button_default(&r)?(&theme, button::Status::Active)
            .background
            .ok_or("no fill")?,
        super::checkbox(&r)?(&theme, checkbox::Status::Active { is_checked: true }).background,
        super::radio(&r)?(&theme, radio::Status::Active { is_selected: true }).background,
        super::toggler(&r)?(&theme, toggler::Status::Active { is_toggled: true }).background,
    ];
    for background in drawn {
        let Background::Gradient(iced_core::Gradient::Linear(linear)) = background else {
            return Err(format!("{background:?} is no gradient").into());
        };
        assert!((linear.angle.0 - std::f32::consts::PI).abs() < 1e-6);
        let stops: Vec<_> = (linear.stops.iter().flatten())
            .map(|stop| (stop.offset, stop.color))
            .collect();
        assert_eq!(stops, [(0.0, to_color(top)), (1.0, to_color(foot))]);
    }
    let off = super::checkbox(&r)?(&theme, checkbox::Status::Active { is_checked: false });
    assert!(matches!(off.background, Background::Color(_)));
    Ok(())
}

/// A stated `Paint::None` is no fill, not an unmapped one.
#[test]
fn a_stated_no_fill_is_drawn_as_nothing() -> TestResult {
    let patch = ThemePatch::new().input(InputRule::new().field(PartPatch::new().fill(Paint::None)));
    let r = Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let style = super::text_input(&r)?(&theme, iced_widget::text_input::Status::Active);
    assert_eq!(style.background, Background::Color(IcedColor::TRANSPARENT));
    Ok(())
}

/// A stated `Paint::None` for a state paints nothing in that state, not the
/// fill at rest under a transparent layer.
#[test]
fn a_stated_no_fill_for_a_state_paints_nothing() -> TestResult {
    use iced_widget::button::Status;
    let none = PartPatch::new().fill(Paint::None);
    let patch = ThemePatch::new()
        .button(
            ButtonRule::new()
                .states(WidgetState::HOVER)
                .body(none.clone()),
        )
        .link(LinkRule::new().container(PartPatch::new().fill(Paint::Solid(DISTINCT))))
        .link(LinkRule::new().states(WidgetState::HOVER).container(none));
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let rest = fill(&r.button.body(WidgetState::NONE), "fill")?;
        assert_ne!(rest, IcedColor::TRANSPARENT, "{preset:?}");
        let link_rest = fill(&r.link.container(WidgetState::NONE), "fill")?;
        assert_eq!(link_rest, to_color(DISTINCT), "{preset:?}");
        for style in [
            super::button(&r)?(&theme, Status::Hovered),
            super::button_link(&r)?(&theme, Status::Hovered),
        ] {
            assert_eq!(
                background_color(style.background),
                Some(IcedColor::TRANSPARENT),
                "{preset:?}"
            );
        }
    }
    Ok(())
}

/// A hovered or pressed button whose theme states no fill and no label for
/// the state takes, of iced's own neutral button, what iced changes for the
/// status (iced_widget 0.14.2 `button::secondary`: the hovered fill, and
/// nothing pressed), and keeps the theme's value at rest for the rest; a
/// checked toggle that states no checked look is the primary button in the
/// same status (spec §10, rule 0a), and a toolbar button with no hovered or
/// pressed look of its own or of the button's keeps its fill at rest where
/// iced makes no change.
#[test]
fn an_unstated_state_is_iceds_change_to_the_secondary_button() -> TestResult {
    use iced_widget::button::Status;
    let patch = ThemePatch::new()
        .button(
            ButtonRule::new()
                .body(every_state())
                .label(TextPatch::new().color(LABEL)),
        )
        .toolbar(
            ToolbarRule::new()
                .button(every_state())
                .button_label(TextPatch::new().color(LABEL)),
        );
    let fill = Some(Background::Color(to_color(DISTINCT)));
    let label = to_color(LABEL);
    let mut changed = 0;
    // The connector's iced theme gives the same strong and base secondary
    // fill on every preset; iced's own light theme does not.
    let themes = every_preset_with(&patch)
        .into_iter()
        .map(|(preset, r)| Ok((preset, to_theme(&r)?, r)))
        .chain(
            every_preset_with(&patch)
                .into_iter()
                .map(|(preset, r)| Ok((preset, iced_core::theme::Theme::Light, r))),
        )
        .collect::<Result<Vec<_>, super::super::Unmapped>>()?;
    for (preset, theme, r) in themes {
        let plain = super::button(&r)?;
        let toggle = super::button_toggle(&r, true)?;
        let toolbar = super::toolbar_button(&r, false)?;
        let rest = iced_widget::button::secondary(&theme, Status::Active);
        let hovered = iced_widget::button::secondary(&theme, Status::Hovered);
        let pressed = iced_widget::button::secondary(&theme, Status::Pressed);
        assert_eq!(pressed.background, rest.background, "{preset:?}");
        assert_eq!(hovered.text_color, rest.text_color, "{preset:?}");
        // Where iced's palette gives the same strong and base secondary
        // fill, iced makes no change under the pointer either.
        let iced_changes = hovered.background != rest.background;
        changed += usize::from(iced_changes);

        let style = plain(&theme, Status::Hovered);
        let expected = if iced_changes {
            hovered.background
        } else {
            fill
        };
        assert_eq!(style.background, expected, "{preset:?}");
        assert_eq!(style.text_color, label, "{preset:?}");
        let style = plain(&theme, Status::Pressed);
        assert_eq!(style.background, fill, "{preset:?}");
        assert_eq!(style.text_color, label, "{preset:?}");

        let style = toolbar(&theme, Status::Hovered);
        let expected = if iced_changes {
            hovered.background
        } else {
            fill
        };
        assert_eq!(style.background, expected, "{preset:?} toolbar");
        assert_eq!(style.text_color, label, "{preset:?} toolbar");
        let style = toolbar(&theme, Status::Pressed);
        assert_eq!(style.background, fill, "{preset:?} toolbar");
        assert_eq!(style.text_color, label, "{preset:?} toolbar");

        let primary = super::button_primary(&r)?;
        for status in [Status::Active, Status::Hovered, Status::Pressed] {
            let (style, shown) = (toggle(&theme, status), primary(&theme, status));
            assert_eq!(
                style.background, shown.background,
                "{preset:?} checked {status:?}"
            );
            assert_eq!(
                style.text_color, shown.text_color,
                "{preset:?} checked {status:?}"
            );
        }
    }
    assert!(changed > 0, "no preset shows iced's hovered change");
    Ok(())
}

/// A hovered or pressed link whose theme states no fill and no label for
/// the state keeps its own at rest: iced's own text button (iced_widget
/// 0.14.2 `button::text`) changes its label alone, to 80 % of the window's
/// under the pointer, which the link does not take.
#[test]
fn a_link_unstated_under_the_pointer_keeps_its_label() -> TestResult {
    use iced_widget::button::Status;
    let patch = ThemePatch::new().link(
        LinkRule::new()
            .container(PartPatch::new().fill(Paint::Solid(DISTINCT)))
            .label(TextPatch::new().color(LABEL)),
    );
    let fill = Some(Background::Color(to_color(DISTINCT)));
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let link = super::button_link(&r)?;
        let rest = iced_widget::button::text(&theme, Status::Active);
        let hovered = iced_widget::button::text(&theme, Status::Hovered);
        assert_ne!(hovered.text_color, rest.text_color, "{preset:?}");
        assert_eq!(hovered.background, rest.background, "{preset:?}");

        for status in [Status::Hovered, Status::Pressed] {
            let style = link(&theme, status);
            assert_eq!(style.background, fill, "{preset:?} {status:?}");
            assert_eq!(style.text_color, to_color(LABEL), "{preset:?} {status:?}");
        }
    }
    Ok(())
}

/// A flat button whose theme states a label at rest alone keeps it under the
/// pointer and pressed, where iced's own flat button dims its label to 80 %
/// under the pointer; what the theme states for a state stands.
#[test]
fn a_flat_label_unstated_in_a_state_is_the_one_at_rest() -> TestResult {
    use crate::toolkit::styles::flat_label;
    use iced_widget::button::{Status, text};
    let theme = iced_core::theme::Theme::Light;
    let (rest, stated) = (to_color(LABEL), to_color(DISTINCT));
    let own = |status| text(&theme, status).text_color;
    assert_ne!(own(Status::Hovered), own(Status::Active));
    for status in [Status::Active, Status::Hovered, Status::Pressed] {
        let kept = flat_label(None, Some(rest), &theme, status);
        assert_eq!(kept, rest, "{status:?}");
        let kept = flat_label(None, None, &theme, status);
        assert_eq!(kept, own(Status::Active), "{status:?}, none at rest");
    }
    let off = flat_label(None, Some(rest), &theme, Status::Disabled);
    assert_eq!(off, own(Status::Disabled));
    for status in [Status::Hovered, Status::Pressed, Status::Disabled] {
        let drawn = flat_label(Some(stated), Some(rest), &theme, status);
        assert_eq!(drawn, stated, "{status:?}");
    }
    Ok(())
}

/// A hovered check box or radio whose theme states no fill, stroke or label
/// for the state takes, of iced's own, what iced changes for the status
/// (iced_widget 0.14.2 `checkbox::primary`, `radio::default`: the
/// unchecked fill, and neither the unchecked border nor the label), and
/// keeps the theme's value at rest for the rest.
#[test]
fn an_unstated_hover_is_iceds_change_to_the_check_box_and_radio() -> TestResult {
    let label = TextPatch::new().color(LABEL);
    let patch = ThemePatch::new()
        .checkbox(
            CheckboxRule::new()
                .indicator(every_state())
                .label(label.clone()),
        )
        .radio(RadioRule::new().indicator(every_state()).label(label));
    let mut changed = 0;
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let rest = iced_widget::checkbox::primary(
            &theme,
            iced_widget::checkbox::Status::Active { is_checked: false },
        );
        let status = iced_widget::checkbox::Status::Hovered { is_checked: false };
        let own = iced_widget::checkbox::primary(&theme, status);
        assert_eq!(own.border.color, rest.border.color, "{preset:?}");
        // Where iced's palette gives the same weak and base background,
        // iced makes no change to the fill either.
        let iced_changes = own.background != rest.background;
        changed += usize::from(iced_changes);
        let style = super::checkbox(&r)?(&theme, status);
        let expected = if iced_changes {
            own.background
        } else {
            Background::Color(to_color(DISTINCT))
        };
        assert_eq!(style.background, expected, "{preset:?}");
        assert_eq!(style.border.color, to_color(LABEL), "{preset:?}");
        assert_eq!(style.text_color, Some(to_color(LABEL)), "{preset:?}");

        let rest = iced_widget::radio::default(
            &theme,
            iced_widget::radio::Status::Active { is_selected: false },
        );
        let status = iced_widget::radio::Status::Hovered { is_selected: false };
        let own = iced_widget::radio::default(&theme, status);
        assert_ne!(own.background, rest.background, "{preset:?}");
        assert_eq!(own.border_color, rest.border_color, "{preset:?}");
        let style = super::radio(&r)?(&theme, status);
        assert_eq!(style.background, own.background, "{preset:?}");
        assert_eq!(style.border_color, to_color(LABEL), "{preset:?}");
        assert_eq!(style.text_color, Some(to_color(LABEL)), "{preset:?}");
    }
    assert!(changed > 0, "no preset shows iced's hovered change");
    Ok(())
}

/// A rule for `CHECKED` alone states nothing for the hovered state: a
/// hovered checked box's fill and border are iced's own, which iced changes
/// under the pointer (iced_widget 0.14.2 `checkbox::primary`: `primary.base`
/// to `primary.strong`), and a hovered switch's on track is the checked
/// track the rule states, which iced's own toggler does not change.
#[test]
fn a_checked_rule_alone_leaves_the_hovered_state_to_iceds_change() -> TestResult {
    let checked = PartPatch::new()
        .fill(Paint::Solid(LABEL))
        .stroke(Stroke::uniform(1.0, LABEL));
    let patch = ThemePatch::new()
        .checkbox(CheckboxRule::new().indicator(every_state()))
        .checkbox(
            CheckboxRule::new()
                .states(WidgetState::CHECKED)
                .indicator(checked.clone()),
        )
        .switch(SwitchRule::new().track(every_state()))
        .switch(
            SwitchRule::new()
                .states(WidgetState::CHECKED)
                .track(checked),
        );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let rest = iced_widget::checkbox::primary(
            &theme,
            iced_widget::checkbox::Status::Active { is_checked: true },
        );
        let status = iced_widget::checkbox::Status::Hovered { is_checked: true };
        let own = iced_widget::checkbox::primary(&theme, status);
        assert_ne!(own.background, rest.background, "{preset:?}");
        assert_ne!(own.border.color, rest.border.color, "{preset:?}");
        let style = super::checkbox(&r)?(&theme, status);
        assert_eq!(style.background, own.background, "{preset:?}");
        assert_eq!(style.border.color, own.border.color, "{preset:?}");

        let status = iced_widget::toggler::Status::Hovered { is_toggled: true };
        let style = super::toggler(&r)?(&theme, status);
        assert_eq!(
            style.background,
            Background::Color(to_color(LABEL)),
            "{preset:?}"
        );
    }
    Ok(())
}

/// A disabled check box, checked or not, is stroked in what a rule for
/// `DISABLED` states (asked with that flag alone, spec §2, `from_state`);
/// where none does, its border colour is iced's own change, which iced's
/// own box makes when disabled (iced_widget 0.14.2 `checkbox::primary`:
/// `background.weak` unchecked, `background.strong` checked), the theme's
/// at rest where iced's palette makes none, and its width the theme's at
/// rest. The box is not faded here (no disabled opacity).
#[test]
fn a_disabled_check_box_is_stroked_as_stated_else_iceds_own() -> TestResult {
    use iced_widget::checkbox::{Status, primary};
    const DISABLED_STROKE: Color = Color::new(0.7, 0.1, 0.2, 1.0);
    let base = ThemePatch::new().checkbox(
        CheckboxRule::new().indicator(
            PartPatch::new()
                .fill(Paint::Solid(DISTINCT))
                .stroke(Stroke::uniform(2.0, LABEL)),
        ),
    );
    let stated = base.clone().checkbox(
        CheckboxRule::new()
            .states(WidgetState::DISABLED)
            .indicator(PartPatch::new().stroke(Stroke::uniform(2.0, DISABLED_STROKE))),
    );
    let mut iceds = 0;
    for (patch, rule) in [(&base, false), (&stated, true)] {
        for (preset, mut r) in every_preset_with(patch) {
            r.checkbox.disabled_opacity = None;
            let theme = to_theme(&r)?;
            let style = super::checkbox(&r)?;
            for is_checked in [false, true] {
                let what = format!("{preset:?} checked {is_checked} rule {rule}");
                let status = Status::Disabled { is_checked };
                let border = style(&theme, status).border;
                let own_rest = primary(&theme, Status::Active { is_checked }).border;
                let own = primary(&theme, status).border;
                let expected = if rule {
                    to_color(DISABLED_STROKE)
                } else if own.color != own_rest.color {
                    iceds += 1;
                    own.color
                } else {
                    to_color(LABEL)
                };
                assert_eq!(border.color, expected, "{what}");
                assert_eq!(border.width, 2.0, "{what}");
            }
        }
    }
    assert!(iceds > 0, "iced's own disabled border covered");
    Ok(())
}

/// A disabled checked box's label is the one a rule states for `DISABLED`
/// by spec §2's two queries (`checkbox.label(DISABLED)`, or
/// `checkbox.label(DISABLED|CHECKED)` asking `DISABLED`), read at
/// `DISABLED|CHECKED`; else the disabled box's, read at `DISABLED`. On
/// every preset with the label first stated with no state, so the query at
/// `DISABLED` alone lacks its bit: (i) a rule for `DISABLED|CHECKED` alone
/// letters the checked box and leaves the unchecked one, (ii) a rule for
/// `CHECKED` alone states nothing for `DISABLED`. The box is not faded here
/// (no disabled opacity).
#[test]
fn a_rule_for_disabled_and_checked_letters_the_disabled_checked_box() -> TestResult {
    use iced_widget::checkbox::Status;
    let base = ThemePatch::new().checkbox(CheckboxRule::new().label(TextPatch::new().color(LABEL)));
    let ruled = |states| {
        base.clone().checkbox(
            CheckboxRule::new()
                .states(states)
                .label(TextPatch::new().color(DISTINCT)),
        )
    };
    let both = ruled(WidgetState::DISABLED | WidgetState::CHECKED);
    let checked = ruled(WidgetState::CHECKED);
    for (patch, case, on) in [
        (&both, "(i)", to_color(DISTINCT)),
        (&checked, "(ii)", to_color(LABEL)),
    ] {
        for (preset, mut r) in every_preset_with(patch) {
            assert!(
                !r.checkbox
                    .label(WidgetState::DISABLED)
                    .from_state
                    .contains(TextStated::COLOR),
                "{case} {preset:?}: the bit at DISABLED alone stays set"
            );
            r.checkbox.disabled_opacity = None;
            let theme = to_theme(&r)?;
            let style = super::checkbox(&r)?;
            for (is_checked, expected) in [(false, to_color(LABEL)), (true, on)] {
                let label = style(&theme, Status::Disabled { is_checked }).text_color;
                assert_eq!(
                    label,
                    Some(expected),
                    "{case} {preset:?} checked {is_checked}"
                );
            }
        }
    }
    Ok(())
}

/// A disabled checked box's mark, on a disabled fill the theme states and
/// with no disabled mark stated, takes the disabled checked box's label
/// (`checkbox.label(DISABLED|CHECKED)` where a rule for `DISABLED` states it
/// by spec §2's two queries), as its label does, not the unchecked disabled
/// box's `checkbox.label(DISABLED)`. On every preset, with the mark and the
/// label first stated with no state, which leaves no state a mark of its
/// own, a disabled fill and a rule for `DISABLED|CHECKED` alone stating the
/// label. The box is not faded here (no disabled opacity).
#[test]
fn a_disabled_checked_marks_fallback_is_the_checked_disabled_label() -> TestResult {
    use iced_widget::checkbox::Status;
    let patch = ThemePatch::new()
        .checkbox(
            CheckboxRule::new()
                .checkmark(IconPatch::new().color(LABEL))
                .label(TextPatch::new().color(LABEL)),
        )
        .checkbox(
            CheckboxRule::new()
                .states(WidgetState::DISABLED)
                .indicator(PartPatch::new().fill(Paint::Solid(LABEL))),
        )
        .checkbox(
            CheckboxRule::new()
                .states(WidgetState::DISABLED | WidgetState::CHECKED)
                .label(TextPatch::new().color(DISTINCT)),
        );
    for (preset, mut r) in every_preset_with(&patch) {
        r.checkbox.disabled_opacity = None;
        let theme = to_theme(&r)?;
        let style = super::checkbox(&r)?(&theme, Status::Disabled { is_checked: true });
        assert_eq!(style.icon_color, to_color(DISTINCT), "{preset:?}");
        assert_eq!(style.text_color, Some(to_color(DISTINCT)), "{preset:?}");
    }
    Ok(())
}

/// A vertical slider's rail is as wide as the vertical track
/// (`slider.track(NONE; orientation=Vertical).min_size[0]`), a horizontal
/// one's as tall as the horizontal track (`min_size[1]`), each from its own
/// orientation's query.
#[test]
fn a_vertical_sliders_rail_is_the_vertical_tracks_width() -> TestResult {
    use iced_widget::slider::Status;
    use native_theme::Orientation;
    let patch = ThemePatch::new()
        .slider(
            SliderRule::new()
                .orientation(Orientation::Vertical)
                .track(PartPatch::new().min_size([Some(9.0), Some(31.0)])),
        )
        .slider(
            SliderRule::new()
                .orientation(Orientation::Horizontal)
                .track(PartPatch::new().min_size([Some(37.0), Some(5.0)])),
        );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let vertical = super::vertical_slider(&r)?(&theme, Status::Active);
        assert_eq!(vertical.rail.width, 9.0, "{preset:?}");
        let horizontal = super::slider(&r)?(&theme, Status::Active);
        assert_eq!(horizontal.rail.width, 5.0, "{preset:?}");
    }
    Ok(())
}

/// The disabled fill and label a button with no disabled opacity shows:
/// the disabled fill the theme states, its answer for `DISABLED | CHECKED`
/// where `checked`, with its disabled label or the label at rest faded as
/// iced fades it; or, where it states no disabled fill, `idle` and
/// `idle_label` faded as iced fades them.
fn disabled_without_opacity(
    r: &ResolvedTheme,
    checked: bool,
    idle: IcedColor,
    idle_label: IcedColor,
) -> Result<(IcedColor, IcedColor, bool), super::Unmapped> {
    let body = r.button.body(WidgetState::DISABLED);
    if !body.from_state.contains(PartStated::FILL) {
        return Ok((
            idle.scale_alpha(ICED_DISABLED_BUTTON_ALPHA),
            idle_label.scale_alpha(ICED_DISABLED_BUTTON_ALPHA),
            false,
        ));
    }
    let label = r.button.label(WidgetState::DISABLED);
    let label = if label.from_state.contains(TextStated::COLOR) {
        text_color(&label, "label")?
    } else {
        text_color(&r.button.label(WidgetState::NONE), "label")?
            .scale_alpha(ICED_DISABLED_BUTTON_ALPHA)
    };
    let body = if checked {
        r.button.body(WidgetState::DISABLED | WidgetState::CHECKED)
    } else {
        body
    };
    Ok((fill(&body, "fill")?, label, true))
}

/// A status button and a checked toggle whose theme states no disabled
/// opacity draw each disabled colour the theme states as stated, the
/// toggle's fill its answer for `DISABLED | CHECKED`, and fade only the ones
/// it leaves to iced, as iced's own classes do.
#[test]
fn a_class_button_and_a_checked_toggle_with_no_disabled_opacity_halve_what_is_left_to_iced()
-> TestResult {
    use iced_widget::button::Status;
    let (mut stated, mut left) = (0, 0);
    for (preset, mut r) in every_preset() {
        r.button.disabled_opacity = None;
        let theme = to_theme(&r)?;

        let own = iced_widget::button::success(&theme, Status::Active);
        let text = super::super::status_text(&r, StatusKind::Success).unwrap_or(own.text_color);
        let style = super::button_success(&r)?(&theme, Status::Disabled);
        let (fill, label, is_stated) =
            disabled_without_opacity(&r, false, to_color(r.colors.success.fill), text)?;
        assert_eq!(background_color(style.background), Some(fill), "{preset:?}");
        assert_eq!(style.text_color, label, "{preset:?}");

        let toggle = super::button_toggle(&r, true)?;
        let checked = toggle(&theme, Status::Active);
        // A gradient is the theme's own, whose disabled fill is stated too.
        let checked_fill = background_color(checked.background);
        let idle = checked_fill.unwrap_or(IcedColor::TRANSPARENT);
        let (fill, label, own) = disabled_without_opacity(&r, true, idle, checked.text_color)?;
        assert!(own || checked_fill.is_some(), "{preset:?} checked");
        let style = toggle(&theme, Status::Disabled);
        assert_eq!(
            background_color(style.background),
            Some(fill),
            "{preset:?} checked"
        );
        assert_eq!(style.text_color, label, "{preset:?} checked");

        if is_stated {
            stated += 1;
        } else {
            left += 1;
        }
    }
    assert!(
        stated > 0 && left > 0,
        "both cases covered: {stated} stated, {left} left to iced"
    );
    Ok(())
}

/// The menu's shadow is the panel's first outset layer, its spread and the
/// other layers dropped; a stated none is no shadow, and an unstated one
/// iced's own.
#[test]
fn a_menu_shadow_is_its_first_outset_layer() -> TestResult {
    use iced_core::{Shadow, Vector};
    let layer = |inset, offset_y, spread| ShadowLayer {
        offset_x: 1.0,
        offset_y,
        blur: 8.0,
        spread,
        color: LABEL,
        inset,
    };
    let shadow_of = |shadows: Option<Arc<[ShadowLayer]>>| -> Result<Shadow, super::Unmapped> {
        let patch =
            ThemePatch::new().menu(MenuRule::new().panel(PartPatch::new().shadows(shadows)));
        let r = Theme::preset(Preset::Material3)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        Ok(super::menu(&r)?(&to_theme(&r)?).shadow)
    };
    let expected = |offset_y| Shadow {
        color: to_color(LABEL),
        offset: Vector::new(1.0, offset_y),
        blur_radius: 8.0,
    };
    assert_eq!(
        shadow_of(Some(Arc::from([layer(false, 2.0, 0.0)])))?,
        expected(2.0)
    );
    assert_eq!(
        shadow_of(Some(Arc::from([
            layer(true, 1.0, 0.0),
            layer(false, 4.0, 3.0),
            layer(false, 6.0, 0.0),
        ])))?,
        expected(4.0)
    );
    assert_eq!(shadow_of(None)?, Shadow::default());

    let r = Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    assert_eq!(
        super::menu(&r)?(&theme).shadow,
        iced_widget::overlay::menu::default(&theme).shadow
    );
    Ok(())
}

/// The menu's own panel stroke frames the popup where the theme states one,
/// laid over the panel's fill; the popover's frames it where not.
#[test]
fn a_menu_is_framed_by_its_own_stroke_where_stated() -> TestResult {
    let translucent = Color::new(0.0, 0.0, 0.0, 0.25);
    let patch = ThemePatch::new().menu(MenuRule::new().panel(PartPatch::new().stroke(
        Stroke::uniform_aligned(2.0, translucent, StrokeAlign::Inside),
    )));
    for (preset, r) in every_preset_with(&patch) {
        let style = super::menu(&r)?(&to_theme(&r)?);
        let panel = fill(&r.menu.panel(WidgetState::NONE), "fill")?;
        assert_eq!(style.border.width, 2.0, "{preset:?}");
        assert_eq!(
            style.border.color,
            crate::toolkit::styles::composite_over(to_color(translucent), panel),
            "{preset:?}"
        );
    }
    Ok(())
}

/// A dragged thumb is the pressed fill the theme states, the state's whole
/// fill (spec §6, step 2); a translucent thumb stroke inside the thumb is laid over
/// the fill each status paints.
#[test]
fn the_slider_thumb_takes_its_pressed_fill_and_its_aligned_stroke() -> TestResult {
    use iced_widget::slider::Status;
    let layer = Color::new(0.0, 0.0, 0.0, 0.5);
    let translucent = Color::new(0.0, 0.0, 0.0, 0.25);
    let patch = ThemePatch::new()
        .slider(
            SliderRule::new().thumb(PartPatch::new().stroke(Stroke::uniform_aligned(
                1.0,
                translucent,
                StrokeAlign::Inside,
            ))),
        )
        .slider(
            SliderRule::new()
                .states(WidgetState::PRESSED)
                .thumb(PartPatch::new().fill(Paint::Solid(layer))),
        );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let slider = super::slider(&r)?;
        let thumb = fill(&r.slider.thumb(WidgetState::NONE), "fill")?;
        let pressed = to_color(layer);
        for (status, under) in [(Status::Active, thumb), (Status::Dragged, pressed)] {
            let style = slider(&theme, status);
            assert_eq!(
                style.handle.background,
                Background::Color(under),
                "{preset:?} {status:?}"
            );
            assert_eq!(style.handle.border_width, 1.0, "{preset:?} {status:?}");
            assert_eq!(
                style.handle.border_color,
                crate::toolkit::styles::composite_over(to_color(translucent), under),
                "{preset:?} {status:?}"
            );
        }
    }
    Ok(())
}

/// The primary button's hovered and pressed outline is read at the
/// variant's own query, not the plain button's.
#[test]
fn the_primary_button_reads_its_own_hovered_and_pressed_outline() -> TestResult {
    use iced_widget::button::Status;
    let opaque = Color::new(0.9, 0.1, 0.1, 1.0);
    for (flag, status) in [
        (WidgetState::HOVER, Status::Hovered),
        (WidgetState::PRESSED, Status::Pressed),
    ] {
        let patch = ThemePatch::new().button(
            ButtonRule::new()
                .variant(ButtonVariant::Primary)
                .states(flag)
                .body(PartPatch::new().stroke(Stroke::uniform(1.0, opaque))),
        );
        for (preset, r) in every_preset_with(&patch) {
            let theme = to_theme(&r)?;
            let primary = super::button_primary(&r)?(&theme, status);
            assert_eq!(
                primary.border.color,
                to_color(opaque),
                "{preset:?} {status:?}"
            );
            let plain = super::button(&r)?(&theme, status);
            assert_ne!(
                plain.border.color,
                to_color(opaque),
                "{preset:?} {status:?}"
            );
        }
    }
    Ok(())
}

/// The primary button's hovered and pressed fill and label are the ones a
/// rule on the primary variant states for that state, in every preset
/// (design run 7, ID1).
#[test]
fn the_primary_button_paints_its_stated_hovered_and_pressed_fill_and_label() -> TestResult {
    use iced_widget::button::Status;
    let fill = Color::new(0.2, 0.6, 0.3, 1.0);
    let label = Color::new(0.9, 0.9, 0.1, 1.0);
    for (flag, status) in [
        (WidgetState::HOVER, Status::Hovered),
        (WidgetState::PRESSED, Status::Pressed),
    ] {
        let patch = ThemePatch::new().button(
            ButtonRule::new()
                .variant(ButtonVariant::Primary)
                .states(flag)
                .body(PartPatch::new().fill(Paint::solid(fill)))
                .label(TextPatch::new().color(label)),
        );
        for (preset, r) in every_preset_with(&patch) {
            let theme = to_theme(&r)?;
            let primary = super::button_primary(&r)?(&theme, status);
            assert_eq!(
                primary.background,
                Some(Background::Color(to_color(fill))),
                "{preset:?} {status:?}"
            );
            assert_eq!(primary.text_color, to_color(label), "{preset:?} {status:?}");
        }
    }
    Ok(())
}

/// The disabled primary button is filled and lettered as windows-11 states
/// it, AccentFillColorDisabled and TextOnAccentFillColorDisabled, and the
/// disabled default button filled as kde-breeze states it, each another than
/// the plain button's disabled pair, which stood in their place.
#[test]
fn a_disabled_primary_and_default_button_take_their_own_fill() -> TestResult {
    use iced_widget::button::Status;
    use native_theme::ButtonQuery;
    let off = WidgetState::DISABLED;
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = Theme::preset(Preset::Windows11).resolve(&ctx);
        let primary = super::button_primary(&r)?(&to_theme(&r)?, Status::Disabled);
        let asked = ButtonQuery::primary().state(off);
        let (own, plain) = (r.button.body(asked), r.button.body(off));
        assert_ne!(own.fill, plain.fill, "{:?}", ctx.scheme);
        assert_eq!(
            primary.background,
            Some(Background::Color(fill(&own, "fill")?)),
            "{:?}",
            ctx.scheme
        );
        assert_eq!(
            primary.text_color,
            text_color(&r.button.label(asked), "label")?,
            "{:?}",
            ctx.scheme
        );

        let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let default = super::button_default(&r)?(&to_theme(&r)?, Status::Disabled);
        let (own, plain) = (
            r.button.body(off | WidgetState::DEFAULT),
            r.button.body(off),
        );
        assert_ne!(own.fill, plain.fill, "{:?}", ctx.scheme);
        assert_eq!(
            default.background,
            Some(Background::Color(fill(&own, "fill")?)),
            "{:?}",
            ctx.scheme
        );
    }
    Ok(())
}

/// kde-breeze states its accent fill at rest for the primary button hovered
/// and pressed too (kde.md D25; kde-more.md K193, K418: Breeze's hover
/// changes only the pen), so both states paint the fill at rest, not iced's
/// own `strong` from it (iced_widget 0.14.2 `button.rs` `primary`).
#[test]
fn kde_breezes_primary_button_keeps_its_fill_hovered_and_pressed() -> TestResult {
    use iced_widget::button::Status;
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let theme = to_theme(&r)?;
        let body = r.button.body(native_theme::ButtonQuery::primary());
        let rest = fill(&body, "button.body(NONE; variant=Primary).fill")?;
        let style = super::button_primary(&r)?;
        assert_eq!(
            style(&theme, Status::Hovered).background,
            Some(Background::Color(rest)),
            "{:?} hovered",
            ctx.scheme
        );
        assert_eq!(
            style(&theme, Status::Pressed).background,
            Some(Background::Color(rest)),
            "{:?} pressed",
            ctx.scheme
        );
    }
    Ok(())
}

/// windows-11's checked push button is outlined in the checked body's stroke
/// the preset states for each state, ToggleButtonBorderBrushChecked and
/// …CheckedPointerOver's three sides, ControlStrokeColorOnAccentDefault
/// #14FFFFFF inside the edge (`Stroke::prevailing`; the bottom edge is not
/// drawn), composited over the checked fill, and none
/// pressed or disabled (…CheckedPressed, …CheckedDisabled =
/// ControlFillColorTransparentBrush), not in the unchecked button's
/// outline; its primary button has no outline disabled
/// (AccentButtonBorderBrushDisabled), not the one at rest; and under high
/// contrast a disabled push button is outlined in the grey text
/// (ButtonBorderBrushDisabled, SystemColorGrayTextColor).
#[test]
fn a_windows_checked_or_disabled_button_takes_the_stated_outline() -> TestResult {
    use iced_widget::button::Status;
    use native_theme::{ButtonQuery, Contrast, OsColors, Scheme, SystemOverrides};
    let on_accent = Color::from_srgb8(0xff, 0xff, 0xff, 0x14);
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = Theme::preset(Preset::Windows11).resolve(&ctx);
        let theme = to_theme(&r)?;
        let toggle = super::button_toggle(&r, true)?;
        for (state, status) in [
            (WidgetState::CHECKED, Status::Active),
            (WidgetState::CHECKED | WidgetState::HOVER, Status::Hovered),
        ] {
            let part = r.button.body(state);
            assert_eq!(
                part.stroke.prevailing(),
                Stroke::uniform(1.0, on_accent),
                "{:?} {status:?}",
                ctx.scheme
            );
            let style = toggle(&theme, status);
            let under = match style.background {
                Some(Background::Color(color)) => color,
                _ => return Err(format!("{:?} {status:?}: no fill", ctx.scheme).into()),
            };
            assert_eq!(
                style.border.color,
                line(&part, "button.body(CHECKED…)")?.over(under),
                "{:?} {status:?}",
                ctx.scheme
            );
            assert_eq!(style.border.width, 1.0, "{:?} {status:?}", ctx.scheme);
        }
        for status in [Status::Pressed, Status::Disabled] {
            assert_eq!(
                toggle(&theme, status).border.width,
                0.0,
                "{:?} {status:?}",
                ctx.scheme
            );
        }
        assert_eq!(
            r.button
                .body(ButtonQuery::primary().state(WidgetState::DISABLED))
                .stroke,
            Stroke::None
        );
        assert_eq!(
            super::button_primary(&r)?(&theme, Status::Disabled)
                .border
                .width,
            0.0,
            "{:?}",
            ctx.scheme
        );
    }
    let gray = Color::from_srgb8(0, 0, 5, 0xff);
    let mut colors = OsColors::default();
    colors.disabled_text = Some(gray);
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Light, Contrast::High), colors)];
    let high = Theme::preset(Preset::Windows11)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light().with_contrast(Contrast::High));
    let theme = to_theme(&high)?;
    let disabled = super::button(&high)?(&theme, Status::Disabled);
    assert_eq!(disabled.border.color, to_color(gray));
    assert_eq!(disabled.border.width, 1.0);
    Ok(())
}

/// A checked stroke stated at a width other than the unchecked button's at
/// rest is drawn at its own width, at rest, hovered, pressed and disabled:
/// iced draws a button's border on its bounds and lays it out by its padding
/// alone (iced_widget 0.14.2 `src/button.rs`, `layout` and `draw`), so the
/// width moves no content; windows-11 patched with a 2 px checked stroke
/// over its 1 px rest one, the unchecked button kept at 1 px.
#[test]
fn a_checked_stroke_of_another_width_is_drawn_at_its_width() -> TestResult {
    use iced_widget::button::Status;
    const PATCHED_WIDTH: f32 = 2.0;
    let ctx = ThemeContext::light();
    let stock = Theme::preset(Preset::Windows11);
    let plain = stock.clone().resolve(&ctx);
    let rest_width = super::super::stroke_width_of(&plain.button.body(WidgetState::NONE));
    assert_eq!(rest_width, Some(1.0));
    let red = Color::new(1.0, 0.0, 0.0, 1.0);
    for (state, status) in [
        (WidgetState::CHECKED, Status::Active),
        (WidgetState::CHECKED | WidgetState::HOVER, Status::Hovered),
        (WidgetState::CHECKED | WidgetState::PRESSED, Status::Pressed),
        (
            WidgetState::CHECKED | WidgetState::DISABLED,
            Status::Disabled,
        ),
    ] {
        let patch = ThemePatch::new().button(
            ButtonRule::new()
                .states(state)
                .body(PartPatch::new().stroke(Stroke::uniform(PATCHED_WIDTH, red))),
        );
        let r = stock.clone().with_patch(patch).resolve(&ctx);
        let theme = to_theme(&r)?;
        assert_eq!(
            super::button_toggle(&r, true)?(&theme, status).border.width,
            PATCHED_WIDTH,
            "{state:?}"
        );
        assert_eq!(
            super::button_toggle(&r, false)?(&theme, Status::Active)
                .border
                .width,
            1.0,
            "{state:?}"
        );
    }
    Ok(())
}

/// A scroller under the pointer or dragged is iced's own where no rule
/// states the thumb's fill for the state, and the theme's where one does.
#[test]
fn a_scroller_no_state_rule_states_is_iceds_own() -> TestResult {
    use iced_widget::scrollable::Status;
    let hovered = Status::Hovered {
        is_horizontal_scrollbar_hovered: false,
        is_vertical_scrollbar_hovered: true,
        is_horizontal_scrollbar_disabled: false,
        is_vertical_scrollbar_disabled: false,
    };
    let dragged = Status::Dragged {
        is_horizontal_scrollbar_dragged: false,
        is_vertical_scrollbar_dragged: true,
        is_horizontal_scrollbar_disabled: false,
        is_vertical_scrollbar_disabled: false,
    };
    let base = ThemePatch::new()
        .scrollbar(ScrollbarRule::new().thumb(PartPatch::new().fill(Paint::Solid(DISTINCT))));
    for (preset, r) in every_preset_with(&base) {
        let theme = to_theme(&r)?;
        let style = super::scrollable(&r, WidgetState::NONE)?;
        for status in [hovered, dragged] {
            let own = iced_widget::scrollable::default(&theme, status);
            assert_eq!(
                style(&theme, status).vertical_rail.scroller.background,
                own.vertical_rail.scroller.background,
                "{preset:?} {status:?}"
            );
        }
    }
    let stated = base.scrollbar(
        ScrollbarRule::new()
            .states(WidgetState::HOVER)
            .thumb(PartPatch::new().fill(Paint::Solid(LABEL))),
    );
    for (preset, r) in every_preset_with(&stated) {
        let theme = to_theme(&r)?;
        assert_eq!(
            super::scrollable(&r, WidgetState::NONE)?(&theme, hovered)
                .vertical_rail
                .scroller
                .background,
            Background::Color(to_color(LABEL)),
            "{preset:?}"
        );
    }
    Ok(())
}

/// A scroller is outlined and rounded as the theme states, its stroke laid
/// over the fill each status paints and a state's own stroke where one is
/// stated; a floating bar hidden at rest draws no stroke; an outline or
/// corners the theme leaves unstated are iced's own, and a pill is iced's.
#[test]
fn a_scroller_is_outlined_and_rounded_as_stated_else_iceds_own() -> TestResult {
    use iced_widget::scrollable::Status;
    let active = Status::Active {
        is_horizontal_scrollbar_disabled: false,
        is_vertical_scrollbar_disabled: false,
    };
    let hovered = Status::Hovered {
        is_horizontal_scrollbar_hovered: false,
        is_vertical_scrollbar_hovered: true,
        is_horizontal_scrollbar_disabled: false,
        is_vertical_scrollbar_disabled: false,
    };
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let rest = r.scrollbar.thumb(WidgetState::NONE);
        let border = super::scrollable(&r, WidgetState::NONE)?(&theme, active)
            .vertical_rail
            .scroller
            .border;
        let own = iced_widget::scrollable::default(&theme, active)
            .vertical_rail
            .scroller
            .border;
        if rest.stated.contains(PartStated::CORNERS) {
            // kde-breeze's 4.5005, probe FP2's thumb path (cut on each axis
            // where Qt's path is drawn), the others' pills.
            let stated =
                crate::mapping::borders::corner_radii(&rest.corners, "scrollbar.thumb(NONE)")?;
            assert_eq!(border.radius, stated, "{preset:?}");
        } else {
            assert_eq!(border.radius, own.radius, "{preset:?}");
        }
        if !rest.stated.contains(PartStated::STROKE) {
            assert_eq!(
                (border.color, border.width),
                (own.color, own.width),
                "{preset:?}"
            );
        }
    }

    let translucent = Color::new(0.0, 0.0, 0.0, 0.25);
    let opaque = Color::new(0.9, 0.1, 0.1, 1.0);
    let patch = ThemePatch::new()
        .scrollbar(
            ScrollbarRule::new().thumb(
                PartPatch::new()
                    .fill(Paint::Solid(DISTINCT))
                    .stroke(Stroke::uniform_aligned(
                        2.0,
                        translucent,
                        StrokeAlign::Inside,
                    ))
                    .corners(Corners::uniform(3.0)),
            ),
        )
        .scrollbar(
            ScrollbarRule::new()
                .states(WidgetState::HOVER)
                .thumb(PartPatch::new().stroke(Stroke::uniform(2.0, opaque))),
        );
    for (preset, mut r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        r.scrollbar.overlay_mode = false;
        let style = super::scrollable(&r, WidgetState::NONE)?;
        let at_rest = style(&theme, active).vertical_rail.scroller.border;
        assert_eq!(
            at_rest.color,
            crate::toolkit::styles::composite_over(to_color(translucent), to_color(DISTINCT)),
            "{preset:?}"
        );
        assert_eq!(at_rest.width, 2.0, "{preset:?}");
        assert_eq!(
            at_rest.radius,
            iced_core::border::Radius::new(3.0),
            "{preset:?}"
        );
        let under = style(&theme, hovered);
        assert_eq!(
            under.vertical_rail.scroller.border.color,
            to_color(opaque),
            "{preset:?}"
        );
        assert_eq!(under.horizontal_rail.scroller.border, at_rest, "{preset:?}");

        r.scrollbar.overlay_mode = true;
        let hidden = super::scrollable(&r, WidgetState::NONE)?(&theme, active)
            .vertical_rail
            .scroller
            .border;
        assert_eq!(hidden.width, 0.0, "{preset:?}");
    }
    Ok(())
}

/// A scroller at rest in the view that has the focus is that view's handle,
/// `thumb(NONE)`: a rule stated for `UNFOCUSED_VIEW` alone does not paint it;
/// in a view without the focus it is `thumb(UNFOCUSED_VIEW)`, that rule's
/// (spec §3, `WidgetState`; spec §5, `S3`).
#[test]
fn a_scroller_at_rest_is_the_handle_of_its_views_focus() -> TestResult {
    use iced_widget::scrollable::Status;
    let active = Status::Active {
        is_horizontal_scrollbar_disabled: false,
        is_vertical_scrollbar_disabled: false,
    };
    let unfocused = Color::new(0.9, 0.1, 0.1, 1.0);
    let patch = ThemePatch::new()
        .scrollbar(ScrollbarRule::new().thumb(PartPatch::new().fill(Paint::Solid(DISTINCT))))
        .scrollbar(
            ScrollbarRule::new()
                .states(WidgetState::UNFOCUSED_VIEW)
                .thumb(PartPatch::new().fill(Paint::Solid(unfocused))),
        );
    for (preset, mut r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        r.scrollbar.overlay_mode = false;
        let scroller = super::scrollable(&r, WidgetState::NONE)?(&theme, active)
            .vertical_rail
            .scroller;
        assert_eq!(
            background_color(Some(scroller.background)),
            Some(to_color(DISTINCT)),
            "{preset:?}"
        );
        let unfocused_scroller =
            super::scrollable(&r, WidgetState::UNFOCUSED_VIEW)?(&theme, active)
                .vertical_rail
                .scroller;
        assert_eq!(
            background_color(Some(unfocused_scroller.background)),
            Some(to_color(unfocused)),
            "{preset:?}"
        );
    }
    Ok(())
}

/// The segmented control's track and the expander's frame cast the first
/// outset layer of the shadows the theme states, its spread dropped; a
/// disabled control's shadow fades with it, and the frame casts it only
/// where it is drawn.
#[test]
fn the_segmented_track_and_the_expander_frame_cast_their_first_outset_shadow() -> TestResult {
    use iced_core::{Shadow, Vector};
    let layer = |inset| ShadowLayer {
        offset_x: 1.0,
        offset_y: 2.0,
        blur: 8.0,
        spread: 3.0,
        color: LABEL,
        inset,
    };
    let shadows = || Some(Arc::from([layer(true), layer(false)]));
    let patch = ThemePatch::new()
        .segmented_control(SegmentedControlRule::new().track(PartPatch::new().shadows(shadows())))
        .expander(ExpanderRule::new().container(PartPatch::new().shadows(shadows())));
    let expected = Shadow {
        color: to_color(LABEL),
        offset: Vector::new(1.0, 2.0),
        blur_radius: 8.0,
    };
    for (preset, mut r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        r.segmented_control.disabled_opacity = Some(0.5);
        assert_eq!(
            super::segmented_control(&r, false)?(&theme).shadow,
            expected,
            "{preset:?}"
        );
        assert_eq!(
            super::segmented_control(&r, true)?(&theme).shadow,
            Shadow {
                color: IcedColor {
                    a: 0.5,
                    ..to_color(LABEL)
                },
                ..expected
            },
            "{preset:?}"
        );
        r.expander.frame_enabled = Some(true);
        assert_eq!(
            super::expander_frame(&r)?(&theme).shadow,
            expected,
            "{preset:?}"
        );
        r.expander.frame_enabled = Some(false);
        assert_eq!(
            super::expander_frame(&r)?(&theme).shadow,
            Shadow::default(),
            "{preset:?}"
        );
    }
    Ok(())
}

/// A press the theme states no fill or stroke for is as `in_state` gives
/// it, not the hovered look: the button's fill at rest (iced's secondary
/// button does not change it pressed) and an expander header's, and the
/// slider thumb's stroke at rest. A held segment alone is hovered too
/// ([`super::HELD`]), and keeps the hovered fill.
#[test]
fn an_unstated_press_is_not_the_hovered_look() -> TestResult {
    use iced_widget::button::Status;
    let layer = Color::new(0.0, 0.0, 0.0, 0.5);
    let fill = |color| PartPatch::new().fill(Paint::Solid(color));
    let patch = ThemePatch::new()
        .button(ButtonRule::new().body(fill(DISTINCT)))
        .button(
            ButtonRule::new()
                .states(WidgetState::HOVER)
                .body(fill(layer)),
        )
        .segmented_control(SegmentedControlRule::new().segment(fill(DISTINCT)))
        .segmented_control(
            SegmentedControlRule::new()
                .states(WidgetState::HOVER)
                .segment(fill(LABEL)),
        )
        .expander(ExpanderRule::new().header(fill(DISTINCT)))
        .expander(
            ExpanderRule::new()
                .states(WidgetState::HOVER)
                .header(fill(LABEL)),
        )
        .slider(SliderRule::new().thumb(PartPatch::new().stroke(Stroke::uniform(1.0, DISTINCT))))
        .slider(
            SliderRule::new()
                .states(WidgetState::HOVER)
                .thumb(PartPatch::new().stroke(Stroke::uniform(1.0, LABEL))),
        );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let button = super::button(&r)?;
        assert_eq!(
            background_color(button(&theme, Status::Hovered).background),
            Some(to_color(layer)),
            "{preset:?}"
        );
        assert_eq!(
            background_color(button(&theme, Status::Pressed).background),
            Some(to_color(DISTINCT)),
            "{preset:?}"
        );
        let segment = super::segment(&r, false, crate::toolkit::styles::SegmentPosition::Only)?;
        assert_eq!(
            background_color(segment(&theme, Status::Hovered).background),
            Some(to_color(LABEL)),
            "{preset:?}"
        );
        assert_eq!(
            background_color(segment(&theme, Status::Pressed).background),
            Some(to_color(LABEL)),
            "{preset:?}"
        );
        let header = super::expander(&r)?;
        assert_eq!(
            background_color(header(&theme, Status::Hovered).background),
            Some(to_color(LABEL)),
            "{preset:?}"
        );
        assert_eq!(
            background_color(header(&theme, Status::Pressed).background),
            Some(to_color(DISTINCT)),
            "{preset:?}"
        );
        let slider = super::slider(&r)?;
        let edge = |status| slider(&theme, status).handle.border_color;
        assert_eq!(
            edge(iced_widget::slider::Status::Hovered),
            to_color(LABEL),
            "{preset:?}"
        );
        assert_eq!(
            edge(iced_widget::slider::Status::Dragged),
            to_color(DISTINCT),
            "{preset:?}"
        );
    }

    let stated = patch
        .segmented_control(
            SegmentedControlRule::new()
                .states(WidgetState::PRESSED)
                .segment(fill(DISTINCT)),
        )
        .expander(
            ExpanderRule::new()
                .states(WidgetState::PRESSED)
                .header(fill(DISTINCT)),
        );
    for (preset, r) in every_preset_with(&stated) {
        let theme = to_theme(&r)?;
        let segment = super::segment(&r, false, crate::toolkit::styles::SegmentPosition::Only)?;
        assert_eq!(
            background_color(segment(&theme, Status::Pressed).background),
            Some(to_color(DISTINCT)),
            "{preset:?}"
        );
        assert_eq!(
            background_color(super::expander(&r)?(&theme, Status::Pressed).background),
            Some(to_color(DISTINCT)),
            "{preset:?}"
        );
    }
    Ok(())
}

/// The line between two segments is the separator part's fill where the
/// theme states one, and the outline's colour where it does not.
#[test]
fn a_segment_separator_is_the_separator_parts_fill_where_stated() -> TestResult {
    for (preset, r) in every_preset() {
        let style = super::segment_separator(&r, false)?(&to_theme(&r)?);
        let track = r.segmented_control.track(WidgetState::NONE);
        let separator = r.segmented_control.separator(WidgetState::NONE);
        // a track stated with no stroke gives no line (the test below)
        let expected = if separator.stated.contains(PartStated::FILL) {
            Some(fill(&separator, "separator(NONE).fill")?)
        } else if track.stated.contains(PartStated::STROKE) && matches!(track.stroke, Stroke::None)
        {
            None
        } else {
            Some(line(&track, "stroke")?.color)
        };
        assert_eq!(background_color(style.background), expected, "{preset:?}");
    }
    let patch = ThemePatch::new().segmented_control(
        SegmentedControlRule::new().separator(PartPatch::new().fill(Paint::Solid(DISTINCT))),
    );
    for (preset, r) in every_preset_with(&patch) {
        let style = super::segment_separator(&r, false)?(&to_theme(&r)?);
        assert_eq!(
            background_color(style.background),
            Some(to_color(DISTINCT)),
            "{preset:?}"
        );
    }
    Ok(())
}

/// A track stated with no stroke and no separator fill gives no line
/// between two segments, and the control and its segments are drawn.
#[test]
fn a_track_with_no_stroke_and_no_separator_fill_has_no_separator_line() -> TestResult {
    use iced_widget::button::Status;
    let patch = ThemePatch::new().segmented_control(
        SegmentedControlRule::new().track(PartPatch::new().stroke(Stroke::None)),
    );
    let mut tested = 0;
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        // a preset that states the separator's fill draws that line (the test above)
        if r.segmented_control
            .separator(WidgetState::NONE)
            .stated
            .contains(PartStated::FILL)
        {
            continue;
        }
        tested += 1;
        let separator = super::segment_separator(&r, false)?(&theme);
        assert_eq!(separator.background, None, "{preset:?}");
        assert_eq!(
            super::segmented_control(&r, false)?(&theme).border.width,
            0.0,
            "{preset:?}"
        );
        let segment = super::segment(&r, true, crate::toolkit::styles::SegmentPosition::Only)?;
        assert_eq!(
            background_color(segment(&theme, Status::Active).background),
            Some(fill(
                &r.segmented_control.segment(WidgetState::SELECTED),
                "segment(SELECTED).fill"
            )?),
            "{preset:?}"
        );
    }
    assert!(tested > 0, "no preset leaves the separator's fill unstated");
    Ok(())
}

/// A segmented control whose theme states no disabled opacity is drawn
/// disabled in the colours it states, but for its labels, which tell it from
/// an enabled one, the chosen one's aside where `colors.disabled_text` could
/// hardly be read on its fill.
#[test]
fn a_segmented_control_with_no_disabled_opacity_is_drawn_as_stated() -> TestResult {
    use iced_widget::button::Status;
    for (preset, mut r) in every_preset() {
        r.segmented_control.disabled_opacity = None;
        let theme = to_theme(&r)?;
        let [off, on] = [true, false].map(|disabled| super::segmented_control(&r, disabled));
        let (off, on) = (off?(&theme), on?(&theme));
        assert_ne!(off.text_color, on.text_color, "{preset:?}");
        let text_color = on.text_color;
        assert_eq!(
            iced_widget::container::Style { text_color, ..off },
            on,
            "{preset:?}"
        );
        assert_eq!(
            super::segment_separator(&r, true)?(&theme),
            super::segment_separator(&r, false)?(&theme),
            "{preset:?}"
        );
        for selected in [false, true] {
            let segment =
                super::segment(&r, selected, crate::toolkit::styles::SegmentPosition::Only)?;
            let disabled = segment(&theme, Status::Disabled);
            let active = segment(&theme, Status::Active);
            assert_eq!(disabled.background, active.background, "{preset:?}");
            let s = &r.segmented_control;
            let (chosen, off) = (WidgetState::SELECTED, WidgetState::DISABLED);
            let track = s.track(WidgetState::NONE);
            let keeps = super::keeps_chosen_label(&r, chosen, |q| [track.clone(), s.segment(q)]);
            if selected && keeps {
                let stated = crate::text_color_of(&s.label(chosen | off));
                assert_eq!(Some(disabled.text_color), stated, "{preset:?}");
            } else {
                assert_ne!(disabled.text_color, active.text_color, "{preset:?}");
            }
        }
    }
    Ok(())
}

/// Under a disabled opacity of 0.5 a label the theme states for the disabled
/// segmented control is drawn in exactly that colour, selected and not, and
/// the track fades; one stated in the enabled one's colour fades with it.
#[test]
fn a_stated_disabled_segments_label_is_not_faded() -> TestResult {
    use iced_widget::button::Status;
    let rule = |states, color| {
        SegmentedControlRule::new()
            .states(states)
            .label(TextPatch::new().color(color))
    };
    let position = crate::toolkit::styles::SegmentPosition::Only;
    for off in [DISTINCT, LABEL] {
        let patch = ThemePatch::new()
            .segmented_control(SegmentedControlRule::new().track(every_state()))
            .segmented_control(rule(WidgetState::NONE, LABEL))
            .segmented_control(rule(WidgetState::DISABLED, off));
        for (preset, mut r) in every_preset_with(&patch) {
            r.segmented_control.disabled_opacity = Some(0.5);
            let theme = to_theme(&r)?;
            let enabled = super::segmented_control(&r, false)?(&theme);
            let track = super::segmented_control(&r, true)?(&theme);
            assert_ne!(track.background, enabled.background, "{preset:?}");
            let segments = [false, true].map(|selected| {
                super::segment(&r, selected, position)
                    .map(|style| Some(style(&theme, Status::Disabled).text_color))
            });
            let [unselected, selected] = segments;
            for label in [track.text_color, unselected?, selected?] {
                assert_eq!(
                    label == Some(to_color(off)),
                    off == DISTINCT,
                    "{preset:?}: {label:?}"
                );
            }
        }
    }
    Ok(())
}

/// Under a disabled opacity of 0.5 a check box and a switch draw a part the
/// theme states in a colour of its own for the disabled control exactly so,
/// and fade each other one, over the stated one where it lies on that.
#[test]
fn a_stated_disabled_part_of_a_check_box_or_switch_is_not_faded() -> TestResult {
    use crate::toolkit::styles::{composite_over, faded_as_one};
    use iced_widget::{checkbox, toggler};
    let off = WidgetState::DISABLED;
    let fill = |color| {
        PartPatch::new()
            .fill(Paint::Solid(color))
            .stroke(Stroke::None)
    };
    let text = |color| TextPatch::new().color(color);
    // Every state's look, then the disabled one's.
    let patch = ThemePatch::new()
        .checkbox(
            CheckboxRule::new()
                .indicator(every_state())
                .label(text(LABEL)),
        )
        .checkbox(CheckboxRule::new().states(off).label(text(DISTINCT)))
        .switch(SwitchRule::new().track(fill(LABEL)).thumb(fill(LABEL)))
        .switch(SwitchRule::new().states(off).track(fill(DISTINCT)));
    let stated = to_color(DISTINCT);
    for (preset, mut r) in every_preset_with(&patch) {
        r.checkbox.disabled_opacity = Some(0.5);
        r.switch.disabled_opacity = Some(0.5);
        let window = to_color(r.colors.window.background.ok_or("no window")?);
        let theme = to_theme(&r)?;
        for on in [false, true] {
            let what = format!("{preset:?} {on}");
            let status = checkbox::Status::Disabled { is_checked: on };
            let style = super::checkbox(&r)?(&theme, status);
            assert_eq!(style.text_color, Some(stated), "{what}");
            let Background::Color(box_fill) = style.background else {
                return Err("a gradient".into());
            };
            let faded = faded_as_one(window, window, stated, 0.5);
            assert_eq!(box_fill, faded, "{what}: the box fades");

            let status = toggler::Status::Disabled { is_toggled: on };
            let style = super::toggler(&r)?(&theme, status);
            assert_eq!(style.background, Background::Color(stated), "{what}");
            let track = composite_over(stated, window);
            let thumb = faded_as_one(track, track, to_color(LABEL), 0.5);
            assert_eq!(style.foreground, Background::Color(thumb), "{what}");
        }
    }
    Ok(())
}

/// D15: a disabled windows-11 segmented control's group and edge, faded as
/// one by 0.55 over the window, are the values `docs/platform-facts.md`
/// §2.25 (`disabled_opacity`) composes: the group #f0f0f0 / #1e1e1e and the
/// edge, composed over the window as the track's outside stroke lays it,
/// #ebebeb / #292929.
#[test]
fn a_disabled_windows_11_segmented_control_fades_as_the_facts_compose() -> TestResult {
    for (ctx, group, edge) in [
        (
            ThemeContext::light(),
            [0xf0, 0xf0, 0xf0],
            [0xeb, 0xeb, 0xeb],
        ),
        (ThemeContext::dark(), [0x1e, 0x1e, 0x1e], [0x29, 0x29, 0x29]),
    ] {
        let r = Theme::preset(Preset::Windows11).resolve(&ctx);
        let theme = to_theme(&r)?;
        let style = super::segmented_control(&r, true)?(&theme);
        let rgb = |c: IcedColor| {
            let [r, g, b, _] = c.into_rgba8();
            [r, g, b]
        };
        assert_eq!(
            background_color(style.background).map(rgb),
            Some(group),
            "{:?}: the group",
            ctx.scheme
        );
        assert_eq!(rgb(style.border.color), edge, "{:?}: the edge", ctx.scheme);
    }
    Ok(())
}

/// The expected value of a property the theme states nothing for in a
/// status (spec §10, rule 0): iced's own in the status (`own`) where it
/// differs from iced's own at rest (`own_rest`), counted in `iceds`; else
/// the theme's at rest (`rest`).
fn unstated<T: PartialEq>(rest: T, own_rest: T, own: T, iceds: &mut usize) -> T {
    if own == own_rest {
        rest
    } else {
        *iceds += 1;
        own
    }
}

/// A switch's thumb under the pointer is iced's own where no rule states
/// the thumb's fill for the state and iced changes it (iced_widget 0.14.2
/// `toggler::default`: the toggled thumb at half alpha, the other
/// `background.weak`).
#[test]
fn a_switch_thumb_no_hover_rule_states_is_iceds_own() -> TestResult {
    use iced_widget::toggler::Status;
    let patch = ThemePatch::new()
        .switch(SwitchRule::new().thumb(PartPatch::new().fill(Paint::Solid(DISTINCT))));
    let mut iceds = 0;
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let style = super::toggler(&r)?;
        for is_toggled in [false, true] {
            let (active, hovered) = (
                Status::Active { is_toggled },
                Status::Hovered { is_toggled },
            );
            let expected = unstated(
                style(&theme, active).foreground,
                iced_widget::toggler::default(&theme, active).foreground,
                iced_widget::toggler::default(&theme, hovered).foreground,
                &mut iceds,
            );
            assert_eq!(
                style(&theme, hovered).foreground,
                expected,
                "{preset:?} {is_toggled}"
            );
        }
    }
    assert!(iceds > 0, "iced's own thumb covered");
    Ok(())
}

/// A pressed switch's thumb is filled as `switch.thumb(PRESSED)` states it,
/// or `PRESSED` with `CHECKED` while it is on, held by the pointer and by a
/// key, its track the hovered one and the one at rest where the theme states
/// none pressed. Without the code the thumb keeps the one at rest, and a
/// key shows no press.
#[test]
fn a_pressed_switchs_thumb_is_the_stated_one() -> TestResult {
    const TRACK: Color = Color::new(0.8, 0.9, 0.7, 1.0);
    let fill = |color| PartPatch::new().fill(Paint::Solid(color));
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    let rule = |states| SwitchRule::new().states(states);
    let patch = ThemePatch::new()
        .switch(SwitchRule::new().track(fill(TRACK)))
        .switch(rule(hover).track(fill(LABEL)))
        .switch(rule(pressed).thumb(fill(DISTINCT)))
        .switch(rule(pressed | WidgetState::CHECKED).thumb(fill(LABEL)));
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        for (also, track) in [(hover, LABEL), (WidgetState::FOCUS_VISIBLE, TRACK)] {
            let style = super::toggler_pressed_over(&r, IcedColor::WHITE, also)?;
            for (is_toggled, thumb) in [(false, DISTINCT), (true, LABEL)] {
                let drawn = style(&theme, is_toggled);
                assert_eq!(
                    [drawn.background, drawn.foreground].map(|fill| background_color(Some(fill))),
                    [track, thumb].map(|color| Some(to_color(color))),
                    "{preset:?} {also:?} {is_toggled}"
                );
            }
        }
    }
    Ok(())
}

/// A pressed switch whose theme states no fill for a pressed thumb has the
/// thumb at rest, held by the pointer and by a key, but the hovered one,
/// where the theme states it, under the pointer. Without the code a held one
/// is at rest where the theme states it hovered, and where the theme states
/// neither, toggled, iced's hovered one of half the alpha.
#[test]
fn a_pressed_thumb_the_theme_states_no_fill_for_is_the_one_at_rest() -> TestResult {
    use iced_widget::toggler::Status;
    let fill = |color| PartPatch::new().fill(Paint::Solid(color));
    let rule = SwitchRule::new()
        .states(WidgetState::HOVER)
        .thumb(fill(LABEL));
    for (patch, hovered) in [
        (ThemePatch::new(), None),
        (ThemePatch::new().switch(rule), Some(to_color(LABEL).into())),
    ] {
        for scheme in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(Preset::KdeBreeze)
                .with_patch(patch.clone())
                .resolve(&scheme);
            let theme = to_theme(&r)?;
            let at_rest = super::toggler(&r)?;
            for also in [WidgetState::HOVER, WidgetState::FOCUS_VISIBLE] {
                let held = super::toggler_pressed_over(&r, IcedColor::WHITE, also)?;
                for is_toggled in [false, true] {
                    let rest = at_rest(&theme, Status::Active { is_toggled }).foreground;
                    let pointed = hovered.filter(|_| also == WidgetState::HOVER);
                    assert_eq!(
                        held(&theme, is_toggled).foreground,
                        pointed.unwrap_or(rest),
                        "{:?}, {also:?}, {is_toggled}",
                        r.context.scheme
                    );
                }
            }
        }
    }
    Ok(())
}

/// A switch's thumb is outlined in the stroke its own state states, on and
/// off, at rest and under the pointer: a checked thumb's stated outline is
/// the checked one, not the off thumb's (spec §10, rule 0, per property).
#[test]
fn a_switch_thumb_is_outlined_in_its_own_states_stroke() -> TestResult {
    use iced_widget::toggler::Status;
    let off = Color::new(0.9, 0.1, 0.1, 1.0);
    let on = Color::new(0.1, 0.1, 0.9, 1.0);
    let patch = ThemePatch::new()
        .switch(SwitchRule::new().thumb(PartPatch::new().stroke(Stroke::uniform(1.0, off))))
        .switch(
            SwitchRule::new()
                .states(WidgetState::CHECKED)
                .thumb(PartPatch::new().stroke(Stroke::uniform(2.0, on))),
        );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let style = super::toggler(&r)?;
        for (is_toggled, colour, width) in [(false, off, 1.0), (true, on, 2.0)] {
            for status in [
                Status::Active { is_toggled },
                Status::Hovered { is_toggled },
            ] {
                let drawn = style(&theme, status);
                assert_eq!(
                    (drawn.foreground_border_color, drawn.foreground_border_width),
                    (to_color(colour), width),
                    "{preset:?} {status:?}"
                );
            }
        }
    }
    Ok(())
}

/// A slider's filled rail under the pointer and dragged is iced's own where
/// no rule states the filled rail's fill for the state (iced_widget 0.14.2
/// `slider::default`: `primary.strong` and `primary.weak`).
#[test]
fn a_slider_rail_no_state_rule_states_is_iceds_own() -> TestResult {
    use iced_widget::slider::Status;
    let patch = ThemePatch::new()
        .slider(SliderRule::new().active_track(PartPatch::new().fill(Paint::Solid(DISTINCT))));
    let mut iceds = 0;
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let style = super::slider(&r)?;
        let own_rest = iced_widget::slider::default(&theme, Status::Active);
        for status in [Status::Hovered, Status::Dragged] {
            let expected = unstated(
                style(&theme, Status::Active).rail.backgrounds.0,
                own_rest.rail.backgrounds.0,
                iced_widget::slider::default(&theme, status)
                    .rail
                    .backgrounds
                    .0,
                &mut iceds,
            );
            assert_eq!(
                style(&theme, status).rail.backgrounds.0,
                expected,
                "{preset:?} {status:?}"
            );
        }
    }
    assert!(iceds > 0, "iced's own rail covered");
    Ok(())
}

/// An open drop-down's border is iced's own colour where no rule states the
/// field's stroke for the state (iced_widget 0.14.2 `pick_list::default`:
/// `primary.strong`), its width and corners the theme's at rest, which
/// iced does not change.
#[test]
fn an_open_drop_down_no_open_rule_states_is_iceds_own() -> TestResult {
    use iced_widget::pick_list::Status;
    let patch = ThemePatch::new()
        .combo_box(ComboBoxRule::new().field(PartPatch::new().stroke(Stroke::uniform(1.0, LABEL))));
    let open = Status::Opened { is_hovered: false };
    let mut iceds = 0;
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let style = super::pick_list(&r)?;
        let rest = style(&theme, Status::Active).border;
        let color = unstated(
            rest.color,
            iced_widget::pick_list::default(&theme, Status::Active)
                .border
                .color,
            iced_widget::pick_list::default(&theme, open).border.color,
            &mut iceds,
        );
        assert_eq!(
            style(&theme, open).border,
            iced_core::Border { color, ..rest },
            "{preset:?}"
        );
    }
    assert!(iceds > 0, "iced's own open border covered");
    Ok(())
}

/// A menu's highlighted item is iced's own fill and label where no rule
/// states the item's fill or its label's colour for `HOVER` (iced_widget
/// 0.14.2 `overlay::menu::default`: `primary.strong`).
#[test]
fn a_menu_item_no_hover_rule_states_is_iceds_own() -> TestResult {
    let patch = ThemePatch::new().menu(
        MenuRule::new()
            .item(PartPatch::new().fill(Paint::Solid(DISTINCT)))
            .item_label(TextPatch::new().color(LABEL)),
    );
    let (mut fills, mut labels) = (0, 0);
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let own = iced_widget::overlay::menu::default(&theme);
        let style = super::menu(&r)?(&theme);
        let background = unstated(
            style.background,
            own.background,
            own.selected_background,
            &mut fills,
        );
        let label = unstated(
            style.text_color,
            own.text_color,
            own.selected_text_color,
            &mut labels,
        );
        assert_eq!(style.selected_background, background, "{preset:?}");
        assert_eq!(style.selected_text_color, label, "{preset:?}");
    }
    assert!(fills > 0 && labels > 0, "iced's own fill and label covered");
    Ok(())
}

/// An `iced_aw` tab, sidebar item and list row under the pointer take, of
/// `iced_aw`'s own, what it changes for the status where no rule states the
/// part's fill or label for `HOVER` (iced_aw 0.14.1 `tab_bar::primary` and
/// `sidebar::primary` against a tab at rest, which they style as
/// `Disabled`: the fill; `selection_list::primary` against `Active`: the
/// fill and the label), and keep the theme's value at rest for the rest.
#[cfg(feature = "iced_aw")]
#[test]
fn an_aw_tab_sidebar_and_list_no_hover_rule_states_are_iced_aws_own() -> TestResult {
    use iced_aw::style::Status;
    use native_theme::{ListRule, SidebarRule, TabRule};
    let patch = ThemePatch::new()
        .tab(
            TabRule::new()
                .tab(PartPatch::new().fill(Paint::Solid(DISTINCT)))
                .label(TextPatch::new().color(LABEL)),
        )
        .sidebar(SidebarRule::new().item(PartPatch::new().fill(Paint::Solid(DISTINCT))))
        .list(
            ListRule::new()
                .highlight(PartPatch::new().fill(Paint::Solid(DISTINCT)))
                .item_label(TextPatch::new().color(LABEL)),
        );
    let mut iceds = [0; 5];
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let [tab_fill, tab_label, sidebar_fill, list_fill, list_label] = &mut iceds;

        let tab = super::aw::tab_bar(&r)?;
        let (rest, now) = (tab(&theme, Status::Disabled), tab(&theme, Status::Hovered));
        let own_rest = iced_aw::style::tab_bar::primary(&theme, Status::Disabled);
        let own = iced_aw::style::tab_bar::primary(&theme, Status::Hovered);
        let fill = unstated(
            rest.tab_label_background,
            own_rest.tab_label_background,
            own.tab_label_background,
            tab_fill,
        );
        let label = unstated(
            rest.text_color,
            own_rest.text_color,
            own.text_color,
            tab_label,
        );
        assert_eq!(now.tab_label_background, fill, "{preset:?}");
        assert_eq!(now.text_color, label, "{preset:?}");

        let sidebar = super::aw::sidebar(&r)?;
        let fill = unstated(
            sidebar(&theme, Status::Disabled).tab_label_background,
            iced_aw::style::sidebar::primary(&theme, Status::Disabled).tab_label_background,
            iced_aw::style::sidebar::primary(&theme, Status::Hovered).tab_label_background,
            sidebar_fill,
        );
        assert_eq!(
            sidebar(&theme, Status::Hovered).tab_label_background,
            fill,
            "{preset:?}"
        );

        let list = super::aw::selection_list(&r)?;
        let (rest, now) = (list(&theme, Status::Active), list(&theme, Status::Hovered));
        let own_rest = iced_aw::style::selection_list::primary(&theme, Status::Active);
        let own = iced_aw::style::selection_list::primary(&theme, Status::Hovered);
        let fill = unstated(
            rest.background,
            own_rest.background,
            own.background,
            list_fill,
        );
        let label = unstated(
            rest.text_color,
            own_rest.text_color,
            own.text_color,
            list_label,
        );
        assert_eq!(now.background, fill, "{preset:?}");
        assert_eq!(now.text_color, label, "{preset:?}");
    }
    let [tab_fill, tab_label, sidebar_fill, list_fill, list_label] = iceds;
    assert!(
        tab_fill > 0 && sidebar_fill > 0 && list_fill > 0 && list_label > 0,
        "iced_aw's own hovered fills and list label covered: {iceds:?}"
    );
    assert_eq!(tab_label, 0, "iced_aw changes no hovered tab label");
    Ok(())
}

/// The card's border is not overdrawn by a section fill: `iced_aw` 0.14.1
/// paints the head, the body and the foot after the card's fill and border,
/// each across the card's whole width (`widget/card.rs`, `draw`,
/// `draw_head`, `draw_body`, `draw_foot`), so under every bundled preset in
/// both schemes the three section fills paint nothing, while the card's own
/// fill is `card.container(NONE)`'s solid fill and its border that part's
/// stroke: its width, and its colour laid over the fill by its alignment
/// (a stated `Stroke::None` 0 wide); each unstated value `iced_aw`'s own.
#[cfg(feature = "iced_aw")]
#[test]
fn no_section_fill_overdraws_the_cards_border() -> TestResult {
    use crate::toolkit::styles::Line;
    use iced_aw::style::Status;
    use native_theme::StrokeAlign;
    let mut checked = 0;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let style = super::aw::card(&r)?(&theme, Status::Active);
        let own = iced_aw::style::card::primary(&theme, Status::Active);
        for (section, fill) in [
            ("head", style.head_background),
            ("body", style.body_background),
            ("foot", style.foot_background),
        ] {
            let Background::Color(color) = fill else {
                return Err(format!("{preset:?}: the {section} fill is not a colour").into());
            };
            assert!(
                color.a == 0.0,
                "{preset:?}: the {section} fill {color:?} overdraws the border"
            );
        }
        let c = r.card.container(WidgetState::NONE);
        let fill = if c.stated.contains(PartStated::FILL) {
            let Paint::Solid(color) = c.fill else {
                return Err(format!("{preset:?}: the card's fill is not one colour").into());
            };
            Background::Color(to_color(color))
        } else {
            own.background
        };
        assert_eq!(style.background, fill, "{preset:?}: the card's fill");
        let Background::Color(under) = fill else {
            return Err(format!("{preset:?}: the card's fill is not a colour").into());
        };
        let (width, color) = if c.stated.contains(PartStated::STROKE) {
            match c.stroke.prevailing() {
                Stroke::None => (0.0, Line::none().over(under)),
                Stroke::Uniform {
                    width,
                    color,
                    align,
                } => {
                    let align = match align {
                        StrokeAlign::Inside => crate::LineAlign::Inside,
                        StrokeAlign::Center => crate::LineAlign::Center,
                        StrokeAlign::Outside => crate::LineAlign::Outside,
                        other => return Err(format!("{preset:?}: alignment {other:?}").into()),
                    };
                    let line = Line {
                        align,
                        ..Line::outside(to_color(color))
                    };
                    (width, line.over(under))
                }
                other => return Err(format!("{preset:?}: the card's stroke {other:?}").into()),
            }
        } else {
            (own.border_width, own.border_color)
        };
        assert_eq!(style.border_width, width, "{preset:?}: the border's width");
        assert_eq!(style.border_color, color, "{preset:?}: the border's colour");
        checked += 1;
    }
    assert!(checked > 0, "no preset was checked");
    Ok(())
}

/// A checked toggle and toolbar button whose theme states no checked fill
/// are the primary button's fill and label in the same status (spec §10,
/// rule 0a), which differ from the unchecked button at rest, a stated
/// checked label laid over, the outline the unchecked button's; a stated
/// checked fill wins.
#[test]
fn an_unstated_checked_fill_is_the_primary_buttons() -> TestResult {
    use iced_widget::button::Status;
    let mut unstated = (0, 0);
    // A fill for every state leaves the checked one no fill of its own.
    let cleared = ThemePatch::new()
        .button(ButtonRule::new().body(PartPatch::new().fill(Paint::Solid(LABEL))))
        .button(
            ButtonRule::new()
                .variant(ButtonVariant::Primary)
                .body(PartPatch::new().fill(Paint::Solid(DISTINCT))),
        )
        .toolbar(ToolbarRule::new().button(PartPatch::new().fill(Paint::Solid(LABEL))));
    for (preset, r) in every_preset()
        .into_iter()
        .chain(every_preset_with(&cleared))
    {
        let theme = to_theme(&r)?;
        let primary = super::button_primary(&r)?;
        let stated_label = |label: native_theme::TextStyle| {
            label
                .from_state
                .contains(TextStated::COLOR)
                .then(|| text_color(&label, "label"))
                .transpose()
        };
        // At rest, and where it is stated there hovered and held.
        let labels = |of: &dyn Fn(WidgetState) -> native_theme::TextStyle| -> crate::Mapped<_> {
            let on = WidgetState::CHECKED;
            let Some(rest) = stated_label(of(on))? else {
                return Ok([None; 3]);
            };
            Ok([
                Some(rest),
                stated_label(of(on | WidgetState::HOVER))?,
                stated_label(of(on | WidgetState::PRESSED))?,
            ])
        };
        type Styled = Box<dyn Fn(&iced_core::theme::Theme, Status) -> iced_widget::button::Style>;
        for (stated, checked_labels, style, unchecked, counted) in [
            (
                r.button.body(WidgetState::CHECKED),
                labels(&|state| r.button.label(state))?,
                Box::new(super::button_toggle(&r, true)?) as Styled,
                Box::new(super::button(&r)?) as Styled,
                &mut unstated.0,
            ),
            (
                r.toolbar.button(WidgetState::CHECKED),
                labels(&|state| r.toolbar.button_label(state))?,
                Box::new(super::toolbar_button(&r, true)?),
                Box::new(super::toolbar_button(&r, false)?),
                &mut unstated.1,
            ),
        ] {
            if stated.from_state.contains(PartStated::FILL) {
                continue;
            }
            *counted += 1;
            for status in [Status::Active, Status::Hovered, Status::Pressed] {
                let (checked, shown) = (style(&theme, status), primary(&theme, status));
                assert_eq!(
                    checked.background, shown.background,
                    "{preset:?} {status:?}"
                );
                let [at_rest, hovered, held] = checked_labels;
                let checked_label = match status {
                    Status::Hovered => hovered.or(at_rest),
                    Status::Pressed => held.or(at_rest),
                    _ => at_rest,
                };
                assert_eq!(
                    checked.text_color,
                    checked_label.unwrap_or(shown.text_color),
                    "{preset:?} {status:?}"
                );
                assert_eq!(
                    checked.border.radius,
                    unchecked(&theme, status).border.radius,
                    "{preset:?} {status:?}"
                );
            }
            assert_ne!(
                style(&theme, Status::Active).background,
                unchecked(&theme, Status::Active).background,
                "{preset:?}"
            );
        }
    }
    assert!(
        unstated.0 > 0 && unstated.1 > 0,
        "unstated checked fills covered: {unstated:?}"
    );

    let patch = ThemePatch::new()
        .button(
            ButtonRule::new()
                .states(WidgetState::CHECKED)
                .body(PartPatch::new().fill(Paint::Solid(DISTINCT))),
        )
        .toolbar(
            ToolbarRule::new()
                .states(WidgetState::CHECKED)
                .button(PartPatch::new().fill(Paint::Solid(DISTINCT))),
        );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        for status in [Status::Active, Status::Hovered, Status::Pressed] {
            assert_eq!(
                super::button_toggle(&r, true)?(&theme, status).background,
                Some(Background::Color(to_color(DISTINCT))),
                "{preset:?} {status:?}"
            );
            assert_eq!(
                super::toolbar_button(&r, true)?(&theme, status).background,
                Some(Background::Color(to_color(DISTINCT))),
                "{preset:?} {status:?}"
            );
        }
    }
    Ok(())
}

/// A stated checked fill the theme states no checked label for is lettered
/// in the label at rest, not in a stated pressed label (spec §10, rule 0a:
/// "a stated `CHECKED` fill is lettered in the stated `CHECKED` label, else
/// in the label at rest"), on the toggle and the toolbar button.
#[test]
fn a_stated_checked_fill_without_a_checked_label_is_lettered_at_rest() -> TestResult {
    use iced_widget::button::Status;
    const AT_REST: Color = Color::new(0.8, 0.9, 0.7, 1.0);
    let stating = |patch: ThemePatch| {
        patch
            .button(
                ButtonRule::new()
                    .states(WidgetState::CHECKED)
                    .body(PartPatch::new().fill(Paint::Solid(DISTINCT))),
            )
            .button(
                ButtonRule::new()
                    .states(WidgetState::PRESSED)
                    .label(TextPatch::new().color(LABEL)),
            )
            .toolbar(
                ToolbarRule::new()
                    .states(WidgetState::CHECKED)
                    .button(PartPatch::new().fill(Paint::Solid(DISTINCT))),
            )
            .toolbar(
                ToolbarRule::new()
                    .states(WidgetState::PRESSED)
                    .button_label(TextPatch::new().color(LABEL)),
            )
    };
    let stated = stating(ThemePatch::new());
    // A colour for every state leaves the checked label none of its own.
    let cleared = stating(
        ThemePatch::new()
            .button(ButtonRule::new().label(TextPatch::new().color(AT_REST)))
            .toolbar(ToolbarRule::new().button_label(TextPatch::new().color(AT_REST))),
    );
    let (mut covered, mut toolbars) = (0, 0);
    for (preset, r) in every_preset_with(&stated)
        .into_iter()
        .chain(every_preset_with(&cleared))
    {
        let theme = to_theme(&r)?;
        let pressed = r.toolbar.button_label(WidgetState::PRESSED);
        assert!(pressed.from_state.contains(TextStated::COLOR), "{preset:?}");
        // the toolbar button is lettered in the toolbar's own labels
        if !r
            .toolbar
            .button_label(WidgetState::CHECKED)
            .from_state
            .contains(TextStated::COLOR)
        {
            toolbars += 1;
            let at_rest = text_color(&r.toolbar.button_label(WidgetState::NONE), "label")?;
            assert_ne!(at_rest, to_color(LABEL), "{preset:?}");
            let toolbar = super::toolbar_button(&r, true)?;
            for status in [Status::Active, Status::Hovered, Status::Pressed] {
                assert_eq!(
                    toolbar(&theme, status).text_color,
                    at_rest,
                    "{preset:?} {status:?}"
                );
            }
        }
        let pressed = r.button.label(WidgetState::PRESSED);
        assert!(pressed.from_state.contains(TextStated::COLOR), "{preset:?}");
        assert_eq!(
            text_color(&pressed, "pressed label")?,
            to_color(LABEL),
            "{preset:?}"
        );
        if r.button
            .label(WidgetState::CHECKED)
            .from_state
            .contains(TextStated::COLOR)
        {
            continue;
        }
        covered += 1;
        let at_rest = text_color(&r.button.label(WidgetState::NONE), "label")?;
        assert_ne!(at_rest, to_color(LABEL), "{preset:?}");
        let toggle = super::button_toggle(&r, true)?;
        for status in [Status::Active, Status::Hovered, Status::Pressed] {
            assert_eq!(
                toggle(&theme, status).text_color,
                at_rest,
                "{preset:?} {status:?}"
            );
        }
    }
    assert!(covered > 0, "a theme with no checked label covered");
    assert!(
        toolbars > 0,
        "a theme with no checked toolbar label covered"
    );
    Ok(())
}

/// A border in a status no rule states the stroke for: each of its colour,
/// width and radius as [`unstated`] gives it against iced's own border at
/// rest (`own_rest`) and in the status (`own`).
fn unstated_border(
    rest: iced_core::Border,
    own_rest: iced_core::Border,
    own: iced_core::Border,
    iceds: &mut usize,
) -> iced_core::Border {
    iced_core::Border {
        color: unstated(rest.color, own_rest.color, own.color, iceds),
        width: unstated(rest.width, own_rest.width, own.width, iceds),
        radius: unstated(rest.radius, own_rest.radius, own.radius, iceds),
    }
}

/// A text input's and a text editor's border, hovered and focused, is
/// iced's own change where no rule states the field's stroke for the state
/// (iced_widget 0.14.2 `text_input::default` and `text_editor::default`:
/// `background.base.text` hovered, `primary.strong` focused), each value
/// iced leaves as at rest the theme's at rest. The focus ring is moved off
/// the field's edge, so no field draws it as its focused border.
#[test]
fn a_field_stroke_no_hover_or_focus_rule_states_is_iceds_own() -> TestResult {
    let stroke = || PartPatch::new().stroke(Stroke::uniform(1.0, LABEL));
    let patch = ThemePatch::new()
        .input(InputRule::new().field(stroke()))
        .text_area(InputRule::new().field(stroke()));
    let mut iceds = 0;
    for (preset, mut r) in every_preset_with(&patch) {
        r.focus_ring.offset = 0.0;
        let theme = to_theme(&r)?;
        {
            use iced_widget::text_input::{Status, default};
            let style = super::text_input(&r)?;
            let rest = style(&theme, Status::Active).border;
            let own_rest = default(&theme, Status::Active).border;
            for status in [Status::Hovered, Status::Focused { is_hovered: false }] {
                let own = default(&theme, status).border;
                assert_eq!(
                    style(&theme, status).border,
                    unstated_border(rest, own_rest, own, &mut iceds),
                    "text_input {preset:?} {status:?}"
                );
            }
        }
        {
            use iced_widget::text_editor::{Status, default};
            let style = super::text_editor(&r)?;
            let rest = style(&theme, Status::Active).border;
            let own_rest = default(&theme, Status::Active).border;
            for status in [Status::Hovered, Status::Focused { is_hovered: false }] {
                let own = default(&theme, status).border;
                assert_eq!(
                    style(&theme, status).border,
                    unstated_border(rest, own_rest, own, &mut iceds),
                    "text_editor {preset:?} {status:?}"
                );
            }
        }
    }
    assert!(iceds > 0, "iced's own field border covered");
    Ok(())
}

/// A focus ring inset at the field's edge (offset minus its width) is
/// painted over the field, not drawn as its border (spec §2,
/// `FocusIndicator`): the focused field's border is the one it has with
/// the ring off its edge, and the ring is the band over the field's
/// outermost width, its outer corners the field's, in the colour of the
/// ring's stroke (`focus_ring.stroke`), whatever `colors.focus_ring` is.
#[test]
fn an_inset_ring_is_the_band_over_the_field_not_its_border() -> TestResult {
    use iced_core::border::Radius;
    use iced_core::{Point, Rectangle, Size};
    use iced_widget::{text_editor, text_input};
    let opaque = Color::new(0.6, 0.1, 0.4, 1.0);
    let field = Rectangle::new(Point::new(10.0, 20.0), Size::new(100.0, 30.0));
    for (preset, mut r) in every_preset() {
        r.colors.focus_ring = DISTINCT;
        r.focus_ring.stroke = Stroke::uniform(2.0, opaque);
        let borders = |r: &ResolvedTheme| -> Result<_, super::super::Unmapped> {
            let theme = to_theme(r)?;
            let focused = |is_hovered| text_input::Status::Focused { is_hovered };
            let editor = |is_hovered| text_editor::Status::Focused { is_hovered };
            Ok([false, true].map(|hovered| {
                (
                    super::text_input(r).map(|s| s(&theme, focused(hovered)).border),
                    super::text_editor(r).map(|s| s(&theme, editor(hovered)).border),
                )
            }))
        };
        r.focus_ring.offset = 1.0;
        let off_the_edge = borders(&r)?;
        r.focus_ring.offset = -2.0;
        assert_eq!(borders(&r)?, off_the_edge, "{preset:?}");

        let look = super::super::ring_look(&r, 5.0)?.ok_or("the inset ring")?;
        let (ring, _) = look.quad(field).ok_or("the inset ring's quad")?;
        assert_eq!(ring.bounds, field, "{preset:?}");
        assert_eq!(ring.border.width, 2.0, "{preset:?}");
        assert_eq!(ring.border.color, to_color(opaque), "{preset:?}");
        assert_eq!(ring.border.radius, Radius::from(5.0), "{preset:?}");
    }
    Ok(())
}

/// A state's fill on the 0.8.0 model is the whole fill the part shows in
/// that state (spec §6, step 2), painted as given: a translucent hovered
/// fill a rule states is the style's, not composited over the resting
/// fill, and so is an opaque one.
#[test]
fn a_stated_hovered_fill_is_the_states_own() -> TestResult {
    use iced_widget::{button, checkbox, pick_list, slider, toggler};

    for (marker, color) in [
        (
            "#ff00ff80",
            IcedColor::from_rgba8(0xff, 0, 0xff, 128.0 / 255.0),
        ),
        ("#f0a014", IcedColor::from_rgb8(0xf0, 0xa0, 0x14)),
    ] {
        let rule = |widget: &str, part: &str| {
            format!(
                "[[widgets.{widget}.rules]]\nstates = [\"hover\"]\n{part}.fill = \"{marker}\"\n"
            )
        };
        let patch = [
            rule("button", "body"),
            rule("checkbox", "indicator"),
            rule("switch", "track"),
            rule("combo_box", "field"),
            rule("slider", "thumb"),
        ]
        .concat();
        let r = Theme::preset(Preset::KdeBreeze)
            .with_patch(ThemePatch::from_toml(&patch)?)
            .resolve(&ThemeContext::light());
        let theme = to_theme(&r)?;
        let fills = [
            (
                "button",
                background_color(super::button(&r)?(&theme, button::Status::Hovered).background),
            ),
            (
                "checkbox",
                background_color(Some(
                    super::checkbox(&r)?(&theme, checkbox::Status::Hovered { is_checked: false })
                        .background,
                )),
            ),
            (
                "toggler",
                background_color(Some(
                    super::toggler(&r)?(&theme, toggler::Status::Hovered { is_toggled: false })
                        .background,
                )),
            ),
            (
                "pick_list",
                background_color(Some(
                    super::pick_list(&r)?(&theme, pick_list::Status::Hovered).background,
                )),
            ),
            (
                "slider",
                background_color(Some(
                    super::slider(&r)?(&theme, slider::Status::Hovered)
                        .handle
                        .background,
                )),
            ),
        ];
        for (what, fill) in fills {
            assert_eq!(fill, Some(color), "{what} {marker}");
        }
    }
    Ok(())
}

/// On the macOS presets, whose button the pointer does not change
/// (`platform-facts.md` §2.3), the hovered button's fill is its resting
/// fill wherever the preset states it so: the state's own fill, not a layer
/// laid over the rest again.
#[test]
fn a_macos_buttons_hovered_fill_is_its_resting_one() -> TestResult {
    use iced_widget::button::Status;

    let mut tried = 0;
    let mut layered_would_differ = 0;
    for preset in [
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(preset).resolve(&ctx);
            let hover = r.button.body(WidgetState::HOVER);
            let rest = fill(&r.button.body(WidgetState::NONE), "fill")?;
            if !hover.from_state.contains(PartStated::FILL) || fill(&hover, "fill")? != rest {
                continue;
            }
            tried += 1;
            if crate::toolkit::styles::composite_over(rest, rest) != rest {
                layered_would_differ += 1;
            }
            let theme = to_theme(&r)?;
            let style = super::button(&r)?;
            assert_eq!(
                background_color(style(&theme, Status::Hovered).background),
                background_color(style(&theme, Status::Active).background),
                "{preset:?}"
            );
        }
    }
    assert!(tried > 0, "no macOS preset states its hover as rest");
    assert!(
        layered_would_differ > 0,
        "no macOS scheme's rest fill is translucent, so the test cannot tell a whole fill from a layered one"
    );
    Ok(())
}

/// iced's own container's look, which a panel keeps per property where the
/// theme leaves it unstated: no fill, the inherited text colour, no line
/// and square corners (`container::Style::default()`).
fn iced_container() -> iced_widget::container::Style {
    iced_widget::container::Style::default()
}

/// The tooltip and the dialog keep iced's own container's look per property
/// (spec §10, rule 0), not as a whole: with the panel's fill unstated, no
/// fill and the theme's text colour and border; with the text colour
/// unstated, the inherited one and the theme's fill; with the panel's
/// stroke and corners unstated, iced's own border and the theme's fill.
#[test]
fn a_tooltip_and_a_dialog_keep_iceds_own_per_property() -> TestResult {
    let unfilled = |part: &mut native_theme::PartStyle| {
        part.stated = part.stated.difference(PartStated::FILL);
    };
    let unlined = |part: &mut native_theme::PartStyle| {
        part.stated = part
            .stated
            .difference(PartStated::STROKE | PartStated::CORNERS);
    };
    let uncoloured = |text: &mut native_theme::TextStyle| {
        text.stated = text.stated.difference(TextStated::COLOR);
    };
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let tooltip = super::tooltip(&r)?(&theme);
        let dialog = super::dialog(&r)?(&theme);
        let iced = iced_container();

        let mut t = r.clone();
        unfilled(&mut t.tooltip.panel);
        unfilled(&mut t.dialog.panel);
        let (tip, dlg) = (super::tooltip(&t)?(&theme), super::dialog(&t)?(&theme));
        assert_eq!(tip.background, iced.background, "{preset:?} tooltip fill");
        assert_eq!(
            tip.text_color, tooltip.text_color,
            "{preset:?} tooltip text"
        );
        assert_eq!(dlg.background, iced.background, "{preset:?} dialog fill");
        assert_eq!(dlg.text_color, dialog.text_color, "{preset:?} dialog text");

        let mut t = r.clone();
        uncoloured(&mut t.tooltip.text);
        uncoloured(&mut t.dialog.body);
        let (tip, dlg) = (super::tooltip(&t)?(&theme), super::dialog(&t)?(&theme));
        assert_eq!(tip.text_color, iced.text_color, "{preset:?} tooltip text");
        assert_eq!(
            tip.background, tooltip.background,
            "{preset:?} tooltip fill"
        );
        assert_eq!(dlg.text_color, iced.text_color, "{preset:?} dialog text");
        assert_eq!(dlg.background, dialog.background, "{preset:?} dialog fill");

        let mut t = r.clone();
        unlined(&mut t.tooltip.panel);
        unlined(&mut t.dialog.panel);
        let (tip, dlg) = (super::tooltip(&t)?(&theme), super::dialog(&t)?(&theme));
        assert_eq!(tip.border, iced.border, "{preset:?} tooltip border");
        assert_eq!(
            tip.background, tooltip.background,
            "{preset:?} tooltip fill"
        );
        assert_eq!(dlg.border, iced.border, "{preset:?} dialog border");
        assert_eq!(dlg.background, dialog.background, "{preset:?} dialog fill");
    }
    Ok(())
}

/// The toolbar keeps iced's own container's look per property (spec §10,
/// rule 0): a stated bar fill is drawn whether or not the theme states the
/// button label's colour, and a stated label colour whether or not it
/// states the fill, each unstated one iced's own.
#[test]
fn a_toolbar_keeps_iceds_own_per_property() -> TestResult {
    let filled = ThemePatch::new()
        .toolbar(ToolbarRule::new().bar(PartPatch::new().fill(Paint::Solid(DISTINCT))));
    let lettered =
        ThemePatch::new().toolbar(ToolbarRule::new().button_label(TextPatch::new().color(LABEL)));
    let iced = iced_container();
    for (preset, r) in every_preset_with(&filled) {
        let theme = to_theme(&r)?;
        let bar = super::toolbar(&r)?(&theme);
        assert_eq!(
            background_color(bar.background),
            Some(to_color(DISTINCT)),
            "{preset:?}"
        );
        let label = super::text_color_of(&r.toolbar.button_label(WidgetState::NONE));
        assert_eq!(bar.text_color, label.or(iced.text_color), "{preset:?}");
    }
    for (preset, r) in every_preset_with(&lettered) {
        let theme = to_theme(&r)?;
        let bar = super::toolbar(&r)?(&theme);
        assert_eq!(bar.text_color, Some(to_color(LABEL)), "{preset:?}");
        let fill = super::super::fill_of(&r.toolbar.bar(WidgetState::NONE), "toolbar")?;
        assert_eq!(
            background_color(bar.background),
            fill.or(background_color(iced.background)),
            "{preset:?}"
        );
    }
    Ok(())
}

/// The card keeps iced's own container's look per property (spec §10,
/// rule 0): a stated fill is drawn with the theme's border, iced's own
/// where the theme states none, and a card whose border is iced's own still
/// draws its stated fill.
#[test]
fn a_card_keeps_iceds_own_per_property() -> TestResult {
    use native_theme::CardRule;
    let filled = ThemePatch::new()
        .card(CardRule::new().container(PartPatch::new().fill(Paint::Solid(DISTINCT))));
    for (preset, r) in every_preset_with(&filled) {
        let theme = to_theme(&r)?;
        let card = super::container_card(&r)?(&theme);
        assert_eq!(
            background_color(card.background),
            Some(to_color(DISTINCT)),
            "{preset:?}"
        );
        let container = r.card.container(WidgetState::NONE);
        if !container
            .stated
            .intersects(PartStated::STROKE | PartStated::CORNERS)
        {
            assert_eq!(card.border, iced_container().border, "{preset:?}");
        }
    }
    Ok(())
}

/// The plain and the primary button keep iced's own class's look at rest
/// per property (spec §10, rule 0), not as a whole: with the fill at rest
/// unstated, iced's own fill and the theme's label; with the label
/// unstated, iced's own label and the theme's fill; with the stroke and the
/// corners unstated, iced's own border and the theme's fill.
#[test]
fn a_button_keeps_iceds_own_per_property_at_rest() -> TestResult {
    use crate::toolkit::styles::{ButtonSource, PartOutline, button_from, button_primary_from};
    use iced_widget::button::{Status, primary, secondary};
    let unlined = PartOutline {
        stroke: None,
        radius: None,
    };
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let b = super::button_source(&r)?;
        let at_rest = |source: &ButtonSource| button_from(source)(&theme, Status::Active);
        let stated = at_rest(&b);
        let own = secondary(&theme, Status::Active);

        let s = at_rest(&ButtonSource {
            background: None,
            ..b
        });
        assert_eq!(s.background, own.background, "{preset:?} fill");
        assert_eq!(s.text_color, stated.text_color, "{preset:?} label");
        let s = at_rest(&ButtonSource { label: None, ..b });
        assert_eq!(s.text_color, own.text_color, "{preset:?} label");
        assert_eq!(s.background, stated.background, "{preset:?} fill");
        let s = at_rest(&ButtonSource {
            border: unlined,
            ..b
        });
        assert_eq!(s.border, own.border, "{preset:?} border");
        assert_eq!(s.background, stated.background, "{preset:?} fill");

        let at_rest = |source: &ButtonSource| button_primary_from(source)(&theme, Status::Active);
        let stated = at_rest(&b);
        let own = primary(&theme, Status::Active);
        let s = at_rest(&ButtonSource {
            primary_background: None,
            ..b
        });
        assert_eq!(s.background, own.background, "{preset:?} primary fill");
        assert_eq!(s.text_color, stated.text_color, "{preset:?} primary label");
        let s = at_rest(&ButtonSource {
            primary_label: None,
            ..b
        });
        assert_eq!(s.text_color, own.text_color, "{preset:?} primary label");
        assert_eq!(s.background, stated.background, "{preset:?} primary fill");
        let s = at_rest(&ButtonSource {
            primary_border: unlined,
            ..b
        });
        assert_eq!(s.border, own.border, "{preset:?} primary border");
        assert_eq!(s.background, stated.background, "{preset:?} primary fill");
    }
    Ok(())
}

/// The link keeps iced's own text button's look per property (spec §10,
/// rule 0): with the fill at rest unstated, iced's own fill and the
/// theme's label; with the label at rest unstated, iced's own label and
/// the theme's fill; with the disabled label unstated, iced's own disabled
/// label.
#[test]
fn a_link_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{LinkSource, button_link_from};
    use iced_widget::button::{Status, text};
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let l = super::link_source(&r, false)?;
        let at = |source: &LinkSource, status| button_link_from(source)(&theme, status);
        let stated = at(&l, Status::Active);
        let own = text(&theme, Status::Active);

        let s = at(
            &LinkSource {
                background: None,
                ..l
            },
            Status::Active,
        );
        assert_eq!(s.background, own.background, "{preset:?} fill");
        assert_eq!(s.text_color, stated.text_color, "{preset:?} label");
        let s = at(&LinkSource { label: None, ..l }, Status::Active);
        assert_eq!(s.text_color, own.text_color, "{preset:?} label");
        assert_eq!(s.background, stated.background, "{preset:?} fill");
        let s = at(
            &LinkSource {
                disabled_label: None,
                ..l
            },
            Status::Disabled,
        );
        assert_eq!(
            s.text_color,
            text(&theme, Status::Disabled).text_color,
            "{preset:?} disabled label"
        );
    }
    Ok(())
}

/// The box a link's fill is drawn in has the corners the theme states for
/// `link.container`, else those of a button of the link variant, in every
/// status; the link keeps no stroke.
#[test]
fn a_links_box_is_rounded_as_the_theme_states_it() -> TestResult {
    use iced_widget::button::Status;
    const RADIUS: f32 = 7.0;
    let patch = ThemePatch::new()
        .link(LinkRule::new().container(PartPatch::new().corners(Corners::uniform(RADIUS))));
    let themes = every_preset().into_iter().map(|theme| (theme, None));
    let patched = every_preset_with(&patch)
        .into_iter()
        .map(|theme| (theme, Some(RADIUS)));
    let mut borrowed = 0;
    for ((preset, r), stated) in themes.chain(patched) {
        let own = r.link.container(WidgetState::NONE);
        if stated.is_none() && own.stated.contains(PartStated::CORNERS) {
            continue;
        }
        let button = r.button.body(native_theme::ButtonQuery::link());
        let Some(radius) = stated.or(crate::radius_of(&button)) else {
            continue;
        };
        borrowed += usize::from(stated.is_none() && radius > 0.0);
        let theme = to_theme(&r)?;
        for visited in [false, true] {
            for status in [Status::Active, Status::Hovered, Status::Pressed] {
                let border = super::link(&r, visited)?(&theme, status).border;
                assert_eq!(
                    border.radius,
                    iced_core::border::radius(radius),
                    "{preset:?} {status:?}"
                );
                assert_eq!(border.width, 0.0, "{preset:?} {status:?}");
            }
        }
    }
    assert!(borrowed > 0, "no preset leaves the link's corners unstated");
    Ok(())
}

/// A disabled field's and a disabled area's placeholder is told from the
/// enabled one's in both style functions, as the theme tells a disabled
/// label: where the theme states one colour for both, by its opacity, or in
/// its disabled text's colour where the opacity dims nothing.
#[test]
fn a_disabled_placeholder_is_dimmed_in_both_styles() -> TestResult {
    let mut dimmed = (0, 0);
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let field = {
            use iced_widget::text_input::Status;
            let style = super::text_input(&r)?;
            [Status::Active, Status::Disabled].map(|s| style(&theme, s).placeholder)
        };
        let area = {
            use iced_widget::text_editor::Status;
            let style = super::text_editor(&r)?;
            [Status::Active, Status::Disabled].map(|s| style(&theme, s).placeholder)
        };
        let states = [WidgetState::NONE, WidgetState::DISABLED];
        let opacity = r.colors.disabled_opacity;
        for (what, [rest, off], [enabled, disabled]) in [
            ("field", field, states.map(|s| r.input.placeholder(s))),
            ("area", area, states.map(|s| r.text_area.placeholder(s))),
        ] {
            let color = super::super::text_color_of(&disabled).ok_or("no colour")?;
            let want = if Some(color) != super::super::text_color_of(&enabled) {
                color
            } else if opacity < 1.0 {
                dimmed.0 += 1;
                rest.scale_alpha(opacity)
            } else if disabled.from_state.contains(TextStated::COLOR) {
                rest
            } else {
                dimmed.1 += 1;
                to_color(r.colors.disabled_text)
            };
            assert_eq!(off, want, "{preset:?} {what}");
        }
    }
    assert!(
        dimmed.0 > 0 && dimmed.1 > 0,
        "both ways covered: {dimmed:?}"
    );
    Ok(())
}

/// An expander header's stated fill is drawn in every status: at rest
/// `expander.header(NONE)`'s, which a hovered and a pressed header keep
/// where no rule states theirs; disabled `expander.header(DISABLED)`'s as
/// stated, else the one at rest, faded.
#[test]
fn an_expander_header_is_filled_in_every_status() -> TestResult {
    use iced_widget::button::Status;
    let filled = |color| PartPatch::new().fill(Paint::Solid(color));
    let at_rest = ThemePatch::new().expander(ExpanderRule::new().header(filled(DISTINCT)));
    let off = at_rest.clone().expander(
        ExpanderRule::new()
            .states(WidgetState::DISABLED)
            .header(filled(LABEL)),
    );
    for (patch, stated) in [(at_rest, None), (off, Some(to_color(LABEL)))] {
        for (preset, r) in every_preset_with(&patch) {
            let theme = to_theme(&r)?;
            let style = super::expander(&r)?;
            let rest = to_color(DISTINCT);
            let disabled = match stated {
                Some(fill) => fill,
                None => rest.scale_alpha(r.colors.disabled_opacity),
            };
            for (status, fill) in [
                (Status::Active, rest),
                (Status::Hovered, rest),
                (Status::Pressed, rest),
                (Status::Disabled, disabled),
            ] {
                assert_eq!(
                    background_color(style(&theme, status).background),
                    Some(fill),
                    "{preset:?} {status:?}"
                );
            }
        }
    }
    Ok(())
}

/// An expander header under the pointer and pressed is lettered in
/// `expander.header_label`'s colour for the state, as iOS states a touched
/// header's. Without the code both keep the label at rest.
#[test]
fn an_expander_header_is_lettered_as_its_state() -> TestResult {
    use iced_widget::button::Status;
    const HELD: Color = Color::new(0.8, 0.9, 0.7, 1.0);
    let lettered = |rule: ExpanderRule, color| rule.header_label(TextPatch::new().color(color));
    let patch = ThemePatch::new()
        .expander(lettered(ExpanderRule::new(), LABEL))
        .expander(lettered(
            ExpanderRule::new().states(WidgetState::HOVER),
            DISTINCT,
        ))
        .expander(lettered(
            ExpanderRule::new().states(WidgetState::PRESSED),
            HELD,
        ));
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let style = super::expander(&r)?;
        for (status, color) in [
            (Status::Active, LABEL),
            (Status::Hovered, DISTINCT),
            (Status::Pressed, HELD),
        ] {
            assert_eq!(
                style(&theme, status).text_color,
                to_color(color),
                "{preset:?} {status:?}"
            );
        }
    }
    Ok(())
}

/// The rail of iced's own slider is rounded as the theme states its track,
/// else half-round at the track's thickness, as iced's own 4 thick is.
#[test]
fn a_sliders_rail_has_the_tracks_corners_or_round_ends() -> TestResult {
    use iced_widget::slider::Status;
    const THICK: f32 = 9.0;
    const RADIUS: f32 = 3.0;
    let thick = PartPatch::new().min_size([Some(THICK), Some(THICK)]);
    let cornered = thick.clone().corners(Corners::uniform(RADIUS));
    for (track, radius) in [(thick, THICK / 2.0), (cornered, RADIUS)] {
        let patch = ThemePatch::new().slider(SliderRule::new().track(track));
        for (preset, r) in every_preset_with(&patch) {
            let part = r.slider.track(WidgetState::NONE);
            if radius != RADIUS && part.stated.contains(PartStated::CORNERS) {
                continue;
            }
            let theme = to_theme(&r)?;
            for rail in [
                super::slider(&r)?(&theme, Status::Active).rail,
                super::vertical_slider(&r)?(&theme, Status::Active).rail,
            ] {
                assert_eq!(rail.width, THICK, "{preset:?}");
                assert_eq!(
                    rail.border.radius,
                    iced_core::border::radius(radius),
                    "{preset:?}"
                );
            }
        }
    }
    Ok(())
}

/// The check box keeps iced's own box's look per property (spec §10, rule
/// 0): with the fill at rest unstated, iced's own fill and the theme's
/// label; with the label unstated, iced's own and the theme's fill; with
/// the mark unstated, iced's own mark; with the stroke, its width and the
/// corners unstated, iced's own border and the theme's fill.
#[test]
fn a_check_box_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{CheckboxSource, checkbox_from};
    use iced_widget::checkbox::{Status, primary};
    let (off, on) = (
        Status::Active { is_checked: false },
        Status::Active { is_checked: true },
    );
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let c = super::checkbox_source(&r)?;
        let ground = IcedColor::WHITE;
        let at = |source: &CheckboxSource, status| checkbox_from(source, ground)(&theme, status);
        let stated = at(&c, off);

        let mut fills = c.fills;
        fills.unchecked = None;
        let s = at(&CheckboxSource { fills, ..c }, off);
        assert_eq!(
            s.background,
            primary(&theme, off).background,
            "{preset:?} fill"
        );
        assert_eq!(s.text_color, stated.text_color, "{preset:?} label");

        let s = at(&CheckboxSource { label: None, ..c }, off);
        assert_eq!(
            s.text_color,
            primary(&theme, off).text_color,
            "{preset:?} label"
        );
        assert_eq!(s.background, stated.background, "{preset:?} fill");

        let s = at(&CheckboxSource { mark: None, ..c }, on);
        assert_eq!(
            s.icon_color,
            primary(&theme, on).icon_color,
            "{preset:?} mark"
        );

        let mut fills = c.fills;
        fills.unchecked_border = None;
        let s = at(
            &CheckboxSource {
                fills,
                border_width: None,
                border_radius: None,
                ..c
            },
            off,
        );
        assert_eq!(s.border, primary(&theme, off).border, "{preset:?} border");
        assert_eq!(s.background, stated.background, "{preset:?} fill");
    }
    Ok(())
}

/// The radio keeps iced's own radio's look per property (spec §10, rule
/// 0): with the fill at rest unstated, iced's own fill and the theme's
/// label; with the label unstated, iced's own and the theme's fill; with
/// the dot unstated, iced's own dot; with the stroke and its width
/// unstated, iced's own border and the theme's fill.
#[test]
fn a_radio_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::radio_from;
    use iced_widget::radio::{Status, default};
    let off = Status::Active { is_selected: false };
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let (fills, dot, label, width) = super::radio_source(&r)?;
        let own = default(&theme, off);
        let stated = radio_from(fills, dot, label, width)(&theme, off);

        let mut unfilled = fills;
        unfilled.unchecked = None;
        let s = radio_from(unfilled, dot, label, width)(&theme, off);
        assert_eq!(s.background, own.background, "{preset:?} fill");
        assert_eq!(s.text_color, stated.text_color, "{preset:?} label");

        let s = radio_from(fills, dot, None, width)(&theme, off);
        assert_eq!(s.text_color, own.text_color, "{preset:?} label");
        assert_eq!(s.background, stated.background, "{preset:?} fill");

        let s = radio_from(fills, None, label, width)(&theme, off);
        assert_eq!(s.dot_color, own.dot_color, "{preset:?} dot");

        let mut unlined = fills;
        unlined.unchecked_border = None;
        let s = radio_from(unlined, dot, label, None)(&theme, off);
        assert_eq!(
            (s.border_color, s.border_width),
            (own.border_color, own.border_width),
            "{preset:?} border"
        );
        assert_eq!(s.background, stated.background, "{preset:?} fill");
    }
    Ok(())
}

/// The switch keeps iced's own switch's look per property (spec §10, rule
/// 0), on and off: with the track at rest unstated, iced's own track and
/// the theme's thumb; with the thumb at rest unstated, iced's own thumb and
/// the theme's track.
#[test]
fn a_switch_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{SwitchSource, toggler_from};
    use iced_widget::toggler::{Status, default};
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let source = super::switch_source(&r)?;
        for is_toggled in [false, true] {
            let status = Status::Active { is_toggled };
            let at = |source: &SwitchSource| toggler_from(source, IcedColor::WHITE)(&theme, status);
            let stated = at(&source);
            let own = default(&theme, status);

            let s = at(&SwitchSource {
                checked_background: None,
                unchecked_background: None,
                ..source
            });
            assert_eq!(
                s.background, own.background,
                "{preset:?} {is_toggled} track"
            );
            assert_eq!(
                s.foreground, stated.foreground,
                "{preset:?} {is_toggled} thumb"
            );

            let s = at(&SwitchSource {
                thumb_background: None,
                unchecked_thumb_background: None,
                ..source
            });
            assert_eq!(
                s.foreground, own.foreground,
                "{preset:?} {is_toggled} thumb"
            );
            assert_eq!(
                s.background, stated.background,
                "{preset:?} {is_toggled} track"
            );
        }
    }
    Ok(())
}

/// A switch whose track has no height, or whose thumb is taller than its
/// track, takes iced's own `padding_ratio` in every status, on and off: the
/// inset `(track_height - thumb) / (2 * track_height)` would divide by zero
/// or be negative there. windows-11 states a thumb that fits its track, so
/// its ratio is the platform's until the track's height is patched to 0;
/// kde-breeze's thumb is taller than its track (docs/platform-facts.md
/// §2.21).
#[test]
fn a_switch_whose_geometry_states_no_inset_takes_iceds_padding_ratio() -> TestResult {
    use iced_widget::toggler::Status;
    let statuses = [false, true].into_iter().flat_map(|is_toggled| {
        [
            Status::Active { is_toggled },
            Status::Hovered { is_toggled },
            Status::Disabled { is_toggled },
        ]
    });
    /// Per status, the ratio drawn and iced's own.
    type Ratios = Result<Vec<(Status, f32, f32)>, Box<dyn std::error::Error>>;
    let ratios = |r: &ResolvedTheme| -> Ratios {
        let theme = to_theme(r)?;
        let style = super::toggler(r)?;
        Ok(statuses
            .clone()
            .map(|status| {
                let own = iced_widget::toggler::default(&theme, status).padding_ratio;
                (status, style(&theme, status).padding_ratio, own)
            })
            .collect())
    };
    let geometry = |r: &ResolvedTheme| {
        let [_, track] = r.switch.track(WidgetState::NONE).min_size;
        let [on, _] = r.switch.thumb(WidgetState::CHECKED).min_size;
        let [off, _] = r.switch.thumb(WidgetState::NONE).min_size;
        (track, on, off)
    };

    let windows = Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let (track, on, off) = geometry(&windows);
    assert!(
        matches!((track, on, off), (Some(t), Some(on), Some(off)) if t > 0.0 && on <= t && off <= t),
        "windows-11 no longer states a thumb that fits its track ({track:?}, {on:?}, {off:?}), \
         so patching its track proves nothing"
    );
    for (status, ratio, own) in ratios(&windows)? {
        assert_ne!(ratio, own, "windows-11 {status:?}: the platform's ratio");
    }

    let patch = ThemePatch::new()
        .switch(SwitchRule::new().track(PartPatch::new().min_size([None, Some(0.0)])));
    let flat = Theme::preset(Preset::Windows11)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    assert_eq!(
        geometry(&flat).0,
        Some(0.0),
        "the patch states a track 0 high"
    );
    for (status, ratio, own) in ratios(&flat)? {
        assert_eq!(ratio, own, "a track 0 high, {status:?}");
    }

    let breeze = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let (track, on, off) = geometry(&breeze);
    assert!(
        matches!((track, on, off), (Some(t), Some(on), Some(off)) if on > t && off > t),
        "kde-breeze no longer states a thumb taller than its track ({track:?}, {on:?}, {off:?})"
    );
    for (status, ratio, own) in ratios(&breeze)? {
        assert_eq!(
            ratio, own,
            "kde-breeze {status:?}: a thumb taller than its track"
        );
    }
    Ok(())
}

/// Every preset states a switch whose thumb, on and off, fits its track,
/// and then draws the inset `(track_height - thumb) / (2 * track_height)`
/// the two state, computed here; or a thumb taller than its track, which
/// iced's toggler cannot draw (it gives the thumb what its padding leaves
/// inside the track, `toggler.rs:444-454`), and then iced's own ratio. A
/// preset that falls back for another reason (no track height, no thumb)
/// fails.
#[test]
fn every_preset_states_a_switch_thumb_that_fits_its_track_or_overhangs_it() -> TestResult {
    use iced_widget::toggler::Status;
    let (mut fits, mut overhangs) = (0, 0);
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let style = super::toggler(&r)?;
        let [_, track] = r.switch.track(WidgetState::NONE).min_size;
        for (is_toggled, state) in [(false, WidgetState::NONE), (true, WidgetState::CHECKED)] {
            let [thumb, _] = r.switch.thumb(state).min_size;
            let expected = match (track, thumb) {
                (Some(t), Some(d)) if t > 0.0 && (0.0..=t).contains(&d) => {
                    fits += 1;
                    Some((t - d) / (2.0 * t))
                }
                (Some(t), Some(d)) if t > 0.0 && d > t => {
                    overhangs += 1;
                    None
                }
                _ => {
                    return Err(format!(
                        "{preset:?} {is_toggled}: track {track:?} and thumb {thumb:?} state no \
                         inset and no overhang"
                    )
                    .into());
                }
            };
            for status in [
                Status::Active { is_toggled },
                Status::Hovered { is_toggled },
                Status::Disabled { is_toggled },
            ] {
                let own = iced_widget::toggler::default(&theme, status).padding_ratio;
                assert_eq!(
                    style(&theme, status).padding_ratio,
                    expected.unwrap_or(own),
                    "{preset:?} {status:?}"
                );
            }
        }
    }
    assert!(
        fits > 0 && overhangs > 0,
        "both branches run: {fits} thumbs fit, {overhangs} overhang"
    );
    Ok(())
}

/// The combo box's field keeps iced's own field's look per property (spec
/// §10, rule 0): with the fill at rest unstated, iced's own fill and the
/// theme's label; with the label unstated, iced's own and the theme's fill;
/// with the placeholder unstated, iced's own; with the stroke and the
/// corners unstated, iced's own border and the theme's fill.
#[test]
fn a_pick_list_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{PartOutline, PickListSource, pick_list_from};
    use iced_widget::pick_list::{Status, default};
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let c = super::pick_list_source(&r)?;
        let at = |source: &PickListSource| pick_list_from(source)(&theme, Status::Active);
        let stated = at(&c);
        let own = default(&theme, Status::Active);

        let s = at(&PickListSource {
            background: None,
            ..c
        });
        assert_eq!(s.background, own.background, "{preset:?} fill");
        assert_eq!(s.text_color, stated.text_color, "{preset:?} label");

        let s = at(&PickListSource { label: None, ..c });
        assert_eq!(s.text_color, own.text_color, "{preset:?} label");
        assert_eq!(s.background, stated.background, "{preset:?} fill");

        let s = at(&PickListSource {
            placeholder: None,
            ..c
        });
        assert_eq!(
            s.placeholder_color, own.placeholder_color,
            "{preset:?} placeholder"
        );

        let s = at(&PickListSource {
            border: PartOutline {
                stroke: None,
                radius: None,
            },
            ..c
        });
        assert_eq!(s.border, own.border, "{preset:?} border");
        assert_eq!(s.background, stated.background, "{preset:?} fill");
    }
    Ok(())
}

/// The drop-down menu keeps iced's own menu's look per property (spec §10,
/// rule 0): with the panel's fill unstated, iced's own fill and the theme's
/// label; with the label unstated, iced's own label and the theme's fill.
#[test]
fn a_menu_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{MenuSource, menu_from};
    use iced_widget::overlay::menu::default;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let m = super::menu_source(&r)?;
        let stated = menu_from(&m)(&theme);
        let own = default(&theme);

        let s = menu_from(&MenuSource {
            background: None,
            ..m
        })(&theme);
        assert_eq!(s.background, own.background, "{preset:?} fill");
        assert_eq!(s.text_color, stated.text_color, "{preset:?} label");

        let s = menu_from(&MenuSource { label: None, ..m })(&theme);
        assert_eq!(s.text_color, own.text_color, "{preset:?} label");
        assert_eq!(s.background, stated.background, "{preset:?} fill");
    }
    Ok(())
}

/// The text area and the text field keep iced's own field's look per
/// property (spec §10, rule 0): with the fill at rest unstated, iced's own
/// fill and the theme's value; with the value unstated, iced's own and the
/// theme's fill; with the disabled value or the placeholder unstated,
/// iced's own; with the stroke and the corners unstated, iced's own border
/// and the theme's fill.
#[test]
fn a_text_area_and_a_text_field_keep_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{InputSource, PartOutline, text_editor_from, text_input_from};
    macro_rules! per_property {
        ($preset:expr, $theme:expr, $source:expr, $from:ident, $widget:ident) => {{
            use iced_widget::$widget::{Status, default};
            let (preset, theme, i) = ($preset, $theme, $source);
            let at = |source: InputSource, status| $from(&source)(theme, status);
            let stated = at(i, Status::Active);
            let own = default(theme, Status::Active);
            let what = stringify!($widget);

            let s = at(
                InputSource {
                    background: None,
                    ..i
                },
                Status::Active,
            );
            assert_eq!(s.background, own.background, "{preset:?} {what} fill");
            assert_eq!(s.value, stated.value, "{preset:?} {what} value");

            let s = at(InputSource { text: None, ..i }, Status::Active);
            assert_eq!(s.value, own.value, "{preset:?} {what} value");
            assert_eq!(s.background, stated.background, "{preset:?} {what} fill");

            let s = at(
                InputSource {
                    placeholder: None,
                    ..i
                },
                Status::Active,
            );
            assert_eq!(
                s.placeholder, own.placeholder,
                "{preset:?} {what} placeholder"
            );

            let s = at(
                InputSource {
                    disabled_text: None,
                    ..i
                },
                Status::Disabled,
            );
            assert_eq!(
                s.value,
                default(theme, Status::Disabled).value,
                "{preset:?} {what} disabled value"
            );

            let s = at(
                InputSource {
                    border: PartOutline {
                        stroke: None,
                        radius: None,
                    },
                    ..i
                },
                Status::Active,
            );
            assert_eq!(s.border, own.border, "{preset:?} {what} border");
            assert_eq!(s.background, stated.background, "{preset:?} {what} fill");
        }};
    }
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        per_property!(
            preset,
            &theme,
            super::text_area_source(&r)?,
            text_editor_from,
            text_editor
        );
        per_property!(
            preset,
            &theme,
            super::text_input_source(&r)?,
            text_input_from,
            text_input
        );
    }
    Ok(())
}

/// The slider keeps iced's own slider's look per property (spec §10, rule
/// 0), along either axis: with the thumb's fill unstated, iced's own and
/// the theme's rail; with the filled rail unstated, iced's own and the
/// theme's thumb; with the rest of the rail unstated, iced's own.
#[test]
fn a_slider_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{SliderSource, slider_from};
    use iced_widget::slider::{Status, default};
    use native_theme::Orientation;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let own = default(&theme, Status::Active);
        for orientation in [Orientation::Horizontal, Orientation::Vertical] {
            let source = super::slider_source(&r, orientation)?;
            let at = |source: &SliderSource| slider_from(source)(&theme, Status::Active);
            let stated = at(&source);

            let s = at(&SliderSource {
                thumb_color: None,
                ..source
            });
            assert_eq!(
                s.handle.background, own.handle.background,
                "{preset:?} {orientation:?} thumb"
            );
            assert_eq!(
                s.rail.backgrounds, stated.rail.backgrounds,
                "{preset:?} {orientation:?} rail"
            );

            let s = at(&SliderSource {
                fill_color: None,
                ..source
            });
            assert_eq!(
                s.rail.backgrounds.0, own.rail.backgrounds.0,
                "{preset:?} {orientation:?} filled rail"
            );
            assert_eq!(
                s.handle.background, stated.handle.background,
                "{preset:?} {orientation:?} thumb"
            );

            let s = at(&SliderSource {
                track_color: None,
                ..source
            });
            assert_eq!(
                s.rail.backgrounds.1, own.rail.backgrounds.1,
                "{preset:?} {orientation:?} rail"
            );
        }
    }
    Ok(())
}

/// The progress bar keeps iced's own bar's look per property (spec §10,
/// rule 0): with the track's fill unstated, iced's own track and the
/// theme's bar; with the bar's fill unstated, iced's own bar and the
/// theme's track; with the stroke and the corners unstated, iced's own
/// border.
#[test]
fn a_progress_bar_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{PartOutline, progress_bar_from};
    use iced_widget::progress_bar::primary;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let (track, filled, border) = super::progress_bar_source(&r)?;
        let stated = progress_bar_from(track, filled, border)(&theme);
        let own = primary(&theme);

        let s = progress_bar_from(None, filled, border)(&theme);
        assert_eq!(s.background, own.background, "{preset:?} track");
        assert_eq!(s.bar, stated.bar, "{preset:?} bar");

        let s = progress_bar_from(track, None, border)(&theme);
        assert_eq!(s.bar, own.bar, "{preset:?} bar");
        assert_eq!(s.background, stated.background, "{preset:?} track");

        let unlined = PartOutline {
            stroke: None,
            radius: None,
        };
        let s = progress_bar_from(track, filled, unlined)(&theme);
        assert_eq!(s.border, own.border, "{preset:?} border");
    }
    Ok(())
}

/// The scrollable keeps iced's own scrollable's look per property (spec
/// §10, rule 0), in a view with the focus and in one without: with the
/// scroller's fill at rest unstated, iced's own scroller and the theme's
/// rail; with the rail's fill unstated, iced's own rail and the theme's
/// scroller. The pointer is over the view, not a scroller, which shows a
/// floating bar at rest.
#[test]
fn a_scrollable_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{ScrollbarSource, scrollable_from};
    use iced_widget::scrollable::{Status, default};
    let over_the_view = Status::Hovered {
        is_horizontal_scrollbar_hovered: false,
        is_vertical_scrollbar_hovered: false,
        is_horizontal_scrollbar_disabled: false,
        is_vertical_scrollbar_disabled: false,
    };
    let at_rest = Status::Active {
        is_horizontal_scrollbar_disabled: false,
        is_vertical_scrollbar_disabled: false,
    };
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let own = default(&theme, over_the_view);
        let own_scroller = default(&theme, at_rest).vertical_rail.scroller.background;
        for view in [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW] {
            let source = super::scrollbar_source(&r, view)?;
            let at = |source: &ScrollbarSource| scrollable_from(source)(&theme, over_the_view);
            let stated = at(&source);

            let s = at(&ScrollbarSource {
                thumb: None,
                ..source
            });
            assert_eq!(
                s.vertical_rail.scroller.background, own_scroller,
                "{preset:?} {view:?} scroller"
            );
            assert_eq!(
                s.vertical_rail.background, stated.vertical_rail.background,
                "{preset:?} {view:?} rail"
            );

            let s = at(&ScrollbarSource {
                track: None,
                ..source
            });
            assert_eq!(
                s.vertical_rail.background, own.vertical_rail.background,
                "{preset:?} {view:?} rail"
            );
            assert_eq!(
                s.vertical_rail.scroller.background, stated.vertical_rail.scroller.background,
                "{preset:?} {view:?} scroller"
            );
        }
    }
    Ok(())
}

/// The segmented control keeps iced's own look per property (spec §10,
/// rule 0), the group iced's own container's and a segment iced's own
/// button's (`button::Style::default()`): with the group fill unstated, no
/// fill and the theme's label; with the outline unstated, iced's own border
/// and the theme's fill; with an unselected segment's label unstated,
/// iced's own and the selected one's as stated; with the selected
/// segment's fill or label unstated, iced's own and the other as stated.
#[test]
fn a_segmented_control_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{
        PartOutline, SegmentPosition, SegmentedSource, segment_from, segmented_control_from,
    };
    use iced_widget::button::Status;
    let group = iced_container();
    let own = iced_widget::button::Style::default();
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let source = super::segmented_source(&r)?;
        let control = |s: &SegmentedSource| segmented_control_from(s, false)(&theme);
        let segment = |s: &SegmentedSource, selected: bool| {
            segment_from(s, selected, SegmentPosition::Middle)(&theme, Status::Active)
        };
        let stated = control(&source);
        let (stated_off, stated_on) = (segment(&source, false), segment(&source, true));

        let s = SegmentedSource {
            background: None,
            ..source
        };
        assert_eq!(control(&s).background, group.background, "{preset:?} fill");
        assert_eq!(
            control(&s).text_color,
            stated.text_color,
            "{preset:?} label"
        );

        let s = SegmentedSource {
            border: PartOutline {
                stroke: None,
                radius: None,
            },
            ..source
        };
        assert_eq!(control(&s).border, group.border, "{preset:?} border");
        assert_eq!(control(&s).background, stated.background, "{preset:?} fill");

        let s = SegmentedSource {
            label: None,
            ..source
        };
        assert_eq!(control(&s).text_color, group.text_color, "{preset:?} label");
        assert_eq!(
            segment(&s, false).text_color,
            own.text_color,
            "{preset:?} segment label"
        );
        assert_eq!(
            segment(&s, true).text_color,
            stated_on.text_color,
            "{preset:?} selected label"
        );

        let s = SegmentedSource {
            active_background: None,
            ..source
        };
        assert_eq!(
            segment(&s, true).background,
            own.background,
            "{preset:?} selected fill"
        );
        assert_eq!(
            segment(&s, true).text_color,
            stated_on.text_color,
            "{preset:?} selected label"
        );

        let s = SegmentedSource {
            active_text_color: None,
            ..source
        };
        assert_eq!(
            segment(&s, true).text_color,
            own.text_color,
            "{preset:?} selected label"
        );
        assert_eq!(
            segment(&s, true).background,
            stated_on.background,
            "{preset:?} selected fill"
        );
        assert_eq!(
            segment(&s, false).text_color,
            stated_off.text_color,
            "{preset:?} segment label"
        );
    }
    Ok(())
}

/// The expander keeps iced's own look per property (spec §10, rule 0):
/// with the header's label unstated, iced's own header's
/// (`button::Style::default()`), at rest and disabled, and the frame's
/// outline as stated; with the frame's stroke and corners unstated, iced's
/// own container's border and the header's label as stated.
#[test]
fn an_expander_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::{ExpanderSource, PartOutline, expander_frame_from, expander_from};
    use iced_widget::button::Status;
    let own = iced_widget::button::Style::default();
    let unlined = PartOutline {
        stroke: None,
        radius: None,
    };
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let x = ExpanderSource {
            frame_enabled: Some(true),
            ..super::expander_source(&r)?
        };
        let stated_frame = expander_frame_from(&x)(&theme);

        let s = ExpanderSource {
            label: None,
            disabled_label: None,
            ..x
        };
        for status in [Status::Active, Status::Disabled] {
            assert_eq!(
                expander_from(&s)(&theme, status).text_color,
                own.text_color,
                "{preset:?} {status:?} label"
            );
        }
        assert_eq!(
            expander_frame_from(&s)(&theme).border,
            stated_frame.border,
            "{preset:?} frame"
        );

        let s = ExpanderSource {
            border: unlined,
            ..x
        };
        assert_eq!(
            expander_frame_from(&s)(&theme).border,
            iced_container().border,
            "{preset:?} frame"
        );
        assert_eq!(
            expander_from(&s)(&theme, Status::Active).text_color,
            expander_from(&x)(&theme, Status::Active).text_color,
            "{preset:?} label"
        );
    }
    Ok(())
}

/// The pane grid keeps iced's own split per property (spec §10, rule 0):
/// with the hovered handle's fill unstated, iced's own hovered and picked
/// split colours at the theme's divider width; with it stated, that fill
/// at the same width; the drop region iced's own either way.
#[test]
fn a_pane_grid_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::pane_grid_from;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let own = iced_widget::pane_grid::default(&theme);
        let width = r.splitter.divider_width;
        let handle = r.splitter.handle(WidgetState::HOVER);
        let grid = super::pane_grid(&r)?(&theme);
        let expected = super::super::fill_of(&handle, "handle")?;
        assert_eq!(
            grid.hovered_split.color,
            expected.unwrap_or(own.hovered_split.color),
            "{preset:?}"
        );

        let s = pane_grid_from(None, None, width)(&theme);
        assert_eq!(s.hovered_split.color, own.hovered_split.color, "{preset:?}");
        assert_eq!(s.picked_split.color, own.picked_split.color, "{preset:?}");
        assert_eq!(s.hovered_split.width, width, "{preset:?}");
        assert_eq!(s.picked_split.width, width, "{preset:?}");
        assert_eq!(s.hovered_region, own.hovered_region, "{preset:?}");

        let s = pane_grid_from(None, Some(to_color(DISTINCT)), width)(&theme);
        assert_eq!(s.picked_split.color, to_color(DISTINCT), "{preset:?}");
        assert_eq!(s.hovered_split.color, own.hovered_split.color, "{preset:?}");
        assert_eq!(s.hovered_split.width, width, "{preset:?}");
    }
    Ok(())
}

/// A dragged split is filled as the handle pressed under the pointer:
/// material-3 and windows-11 state another fill for it than for the pointer
/// alone, which a split drawn hovered would show; ios-13 states none, so its
/// hover stays.
#[test]
fn a_dragged_split_is_the_pressed_handle() -> TestResult {
    for (preset, differs) in [
        (Preset::Material3, true),
        (Preset::Windows11, true),
        (Preset::Ios13, false),
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(preset).resolve(&ctx);
            let grid = super::pane_grid(&r)?(&to_theme(&r)?);
            let handle = |state| super::super::fill_of(&r.splitter.handle(state), "handle");
            let pressed = handle(WidgetState::HOVER | WidgetState::PRESSED)?;
            assert_eq!(Some(grid.picked_split.color), pressed, "{preset:?}");
            assert_eq!(
                Some(grid.hovered_split.color),
                handle(WidgetState::HOVER)?,
                "{preset:?}"
            );
            assert_eq!(
                grid.picked_split.color != grid.hovered_split.color,
                differs,
                "{preset:?}"
            );
        }
    }
    Ok(())
}

/// The application's style keeps the theme's base style per property
/// (spec §10, rule 0): with the window frame's fill unstated, the base
/// style's background; the text colour the base style's either way.
#[test]
fn an_application_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::application_from;
    use iced_core::theme::Base;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let base = theme.base();
        let frame = r.window.frame(native_theme::WindowState::default());
        let stated = super::application(&r)?(&theme);
        assert_eq!(
            stated.background_color,
            super::super::fill_of(&frame, "frame")?.unwrap_or(base.background_color),
            "{preset:?}"
        );
        assert_eq!(stated.text_color, base.text_color, "{preset:?}");

        let s = application_from(None)(&theme);
        assert_eq!(s.background_color, base.background_color, "{preset:?}");
        assert_eq!(s.text_color, base.text_color, "{preset:?}");
    }
    Ok(())
}

/// adwaita's translucent lines (GN-46: the window text at 50 % under
/// `Contrast::High`, #00000666 light and #ffffff80 dark; at normal contrast
/// the frame, the separators and the outlines #0000061f / #ffffff26) reach
/// iced as stated, to lie over whatever is under them, never flattened to an
/// opaque grey: the separator's rule and the hovered and picked split in the
/// separator's colour, under `High` the default border too; the unchecked
/// check box's outline, a line inside its box, is laid over the box's own
/// fill, which iced paints only inside the border, not over the window,
/// whose colour differs from the box's.
#[test]
fn adwaitas_translucent_lines_reach_iced_unflattened() -> TestResult {
    use iced_widget::checkbox::Status;
    use native_theme::Contrast;
    let hex = |value: &str| -> Result<IcedColor, Box<dyn std::error::Error>> {
        Ok(to_color(Color::from_hex(value)?))
    };
    let contexts = [
        (ThemeContext::light(), "#0000061f"),
        (ThemeContext::dark(), "#ffffff26"),
        (
            ThemeContext::light().with_contrast(Contrast::High),
            "#00000666",
        ),
        (
            ThemeContext::dark().with_contrast(Contrast::High),
            "#ffffff80",
        ),
    ];
    for (ctx, line) in contexts {
        let r = Theme::preset(Preset::Adwaita).resolve(&ctx);
        let theme = to_theme(&r)?;
        let line = hex(line)?;
        let at = format!("{ctx:?}");
        assert_eq!(to_color(r.separator.color), line, "{at}");
        assert_eq!(super::rule(&r)(&theme).color, line, "{at}");
        let grid = super::pane_grid(&r)?(&theme);
        assert_eq!(grid.hovered_split.color, line, "{at}");
        assert_eq!(grid.picked_split.color, line, "{at}");
        if ctx.contrast == Contrast::High {
            assert_eq!(crate::border_color(&r)?, line, "{at}");
        }
        let indicator = r.checkbox.indicator(WidgetState::NONE);
        let outline = match &indicator.stroke {
            Stroke::Uniform {
                color,
                align: StrokeAlign::Inside,
                ..
            } => to_color(*color),
            other => return Err(format!("{at}: the outline {other:?}").into()),
        };
        assert_eq!(outline, line, "{at}");
        let style = super::checkbox(&r)?(&theme, Status::Active { is_checked: false });
        let fill = background_color(Some(style.background)).ok_or("no box fill")?;
        let window = to_color(r.colors.window.background.ok_or("no window")?);
        assert_ne!(fill, window, "{at}: the box's fill tells the grounds apart");
        assert_eq!(
            style.border.color,
            crate::toolkit::styles::composite_over(line, fill),
            "{at}: the outline over the box's fill"
        );
    }
    Ok(())
}

/// The toolbar's rule keeps iced's own rule per property (spec §10, rule
/// 0): the colour of the bottom side of a stroke per side where it is
/// stated (transparent where that side draws no line, and for one line all
/// round, which the bar's container draws), else iced's own rule's
/// colour; the corners, the fill mode and the snapping iced's own either
/// way.
#[test]
fn a_toolbar_rule_keeps_iceds_own_per_property() -> TestResult {
    use crate::toolkit::styles::rule_from;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let own = iced_widget::rule::default(&theme);
        let bar = r.toolbar.bar(WidgetState::NONE);
        let stated = super::toolbar_rule(&r)?(&theme);
        let expected = if bar.stated.contains(PartStated::STROKE) {
            match (&bar.stroke, super::super::bottom_side(&bar.stroke)) {
                (Stroke::Complex(_), Stroke::Uniform { color, .. }) => to_color(color),
                _ => IcedColor::TRANSPARENT,
            }
        } else {
            own.color
        };
        assert_eq!(stated.color, expected, "{preset:?}");

        let s = rule_from(None)(&theme);
        assert_eq!(s.color, own.color, "{preset:?}");
        assert_eq!(s.radius, own.radius, "{preset:?}");
        assert_eq!(s.fill_mode, own.fill_mode, "{preset:?}");
        assert_eq!(s.snap, own.snap, "{preset:?}");
    }
    Ok(())
}

/// A toolbar stroke stated as none is drawn as none (spec §10, rule 0): the
/// rule under the bar is transparent, its corners, fill mode and snapping
/// iced's own rule's; on every preset with a rule stating no stroke.
#[test]
fn a_toolbar_stroke_stated_none_draws_no_rule() -> TestResult {
    let patch = ThemePatch::from_toml("[[widgets.toolbar.rules]]\nbar.stroke = \"none\"\n")?;
    for (preset, r) in every_preset_with(&patch) {
        let bar = r.toolbar.bar(WidgetState::NONE);
        assert!(bar.stated.contains(PartStated::STROKE), "{preset:?}");
        assert_eq!(bar.stroke, Stroke::None, "{preset:?}");
        let theme = to_theme(&r)?;
        let own = iced_widget::rule::default(&theme);
        let s = super::toolbar_rule(&r)?(&theme);
        assert_eq!(s.color, IcedColor::TRANSPARENT, "{preset:?}");
        assert_eq!(s.radius, own.radius, "{preset:?}");
        assert_eq!(s.fill_mode, own.fill_mode, "{preset:?}");
        assert_eq!(s.snap, own.snap, "{preset:?}");
    }
    Ok(())
}

/// The `iced_aw` card keeps `iced_aw`'s own card's look per property (spec
/// §10, rule 0): with the fill unstated, its own fill and the theme's
/// text; with the window's foreground unstated, its own text colours and
/// close icon and the theme's fill.
#[cfg(feature = "iced_aw")]
#[test]
fn an_aw_card_keeps_iced_aws_own_per_property() -> TestResult {
    use crate::toolkit::styles::aw::{CardSource, card_from};
    use iced_aw::style::Status;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let c = super::aw::card_source(&r)?;
        let at = |source: &CardSource| card_from(source)(&theme, Status::Active);
        let stated = at(&c);
        let own = iced_aw::style::card::primary(&theme, Status::Active);

        let s = at(&CardSource {
            background: None,
            ..c
        });
        assert_eq!(s.background, own.background, "{preset:?} fill");
        assert_eq!(s.body_text_color, stated.body_text_color, "{preset:?} text");

        let s = at(&CardSource { label: None, ..c });
        assert_eq!(
            (
                s.head_text_color,
                s.body_text_color,
                s.foot_text_color,
                s.close_color
            ),
            (
                own.head_text_color,
                own.body_text_color,
                own.foot_text_color,
                own.close_color
            ),
            "{preset:?} text"
        );
        assert_eq!(s.background, stated.background, "{preset:?} fill");
    }
    Ok(())
}

#[cfg(feature = "iced_aw")]
const AW_STATUSES: [iced_aw::style::Status; 6] = {
    use iced_aw::style::Status;
    [
        Status::Active,
        Status::Hovered,
        Status::Pressed,
        Status::Disabled,
        Status::Focused,
        Status::Selected,
    ]
};

/// kde-breeze's badge of each kind: the parts' fill, line and label colour,
/// a pill at any height, the same in every status (K123).
#[cfg(feature = "iced_aw")]
#[test]
fn badge_style_for_every_kind() -> TestResult {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let theme = to_theme(&r)?;
        let mut fills = Vec::new();
        for kind in [
            StatusKind::Error,
            StatusKind::Warning,
            StatusKind::Success,
            StatusKind::Information,
        ] {
            let part = r.badge.container(kind);
            let Stroke::Uniform { width, color, .. } = part.stroke else {
                return Err("no one line".into());
            };
            let style = super::aw::badge(&r, kind)?;
            for status in AW_STATUSES {
                let s = style(&theme, status);
                let at = format!("{kind:?} {status:?}");
                assert_eq!(
                    background_color(Some(s.background)),
                    super::super::fill_of(&part, "badge")?,
                    "{at}"
                );
                assert_eq!(s.border_color, Some(to_color(color)), "{at}");
                assert_eq!(s.border_width, width, "{at}");
                assert_eq!(s.text_color, to_color(r.badge.label(kind).color), "{at}");
                assert!(
                    s.border_radius.is_some_and(|radius| radius > 1000.0),
                    "{at}"
                );
            }
            fills.push(part.fill);
        }
        fills.dedup();
        assert_eq!(fills.len(), 4, "each kind its own fill");
    }
    Ok(())
}

/// Where the theme states no group box and no badge, as material-3 and
/// ios-13, the frame is `iced_aw`'s own, and the badge of each kind
/// `iced_aw`'s own of that kind in every status, under the pointer as at
/// rest: no two kinds are alike.
#[cfg(feature = "iced_aw")]
#[test]
fn every_function_with_the_parts_unstated() -> TestResult {
    use iced_aw::widget::labeled_frame::Catalog as _;
    let mut unstated = 0;
    for (preset, r) in every_preset() {
        let badge = r.badge.container(StatusKind::Error);
        let group = r.group_box.container(WidgetState::NONE);
        if [badge.stated, group.stated] != [PartStated::default(); 2] {
            continue;
        }
        unstated += 1;
        let theme = to_theme(&r)?;
        let own =
            theme.style(&<iced_core::Theme as iced_aw::widget::labeled_frame::Catalog>::default());
        let ours = super::aw::labeled_frame(&r)?(&theme);
        assert_eq!(
            (ours.color, ours.radius),
            (own.color, own.radius),
            "{preset:?}"
        );
        for status in AW_STATUSES {
            use iced_aw::style::{Status, badge};
            let at_rest = match status {
                Status::Hovered => Status::Active,
                status => status,
            };
            let mut fills = Vec::new();
            for (kind, own) in [
                (
                    StatusKind::Error,
                    badge::danger as fn(&iced_core::Theme, Status) -> badge::Style,
                ),
                (StatusKind::Warning, badge::warning),
                (StatusKind::Success, badge::success),
                (StatusKind::Information, badge::info),
            ] {
                let ours = super::aw::badge(&r, kind)?(&theme, status);
                let own = own(&theme, at_rest);
                assert_eq!(
                    format!("{ours:?}"),
                    format!("{own:?}"),
                    "{preset:?} {kind:?}"
                );
                fills.push(format!("{:?}", ours.background));
            }
            fills.sort();
            fills.dedup();
            assert_eq!(fills.len(), 4, "{preset:?} {status:?}: each kind its own");
        }
    }
    assert!(unstated > 0);
    Ok(())
}

/// A `calendar.popup` that states a fill is the date picker's panel
/// (kde-breeze's, the menu panel's, K859), a patched one too; where it
/// states none, the menu's panel.
#[cfg(feature = "iced_aw")]
#[test]
fn date_picker_panel_is_the_calendars_popup_where_stated() -> TestResult {
    use iced_aw::style::Status;
    let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    assert!(r.calendar.popup.stated.contains(PartStated::FILL));
    let background = |r: &ResolvedTheme| -> crate::Mapped<Option<IcedColor>> {
        let style = super::aw::date_picker(r)?;
        Ok(background_color(Some(
            style(&to_theme(r)?, Status::Active).background,
        )))
    };
    let popup = super::super::fill_of(&r.calendar.popup, "calendar.popup")?;
    assert_eq!(background(&r)?, popup);
    let fill = native_theme::Color::rgb(0.25, 0.5, 0.75);
    r.calendar.popup.fill = native_theme::Paint::Solid(fill);
    assert_eq!(background(&r)?, Some(to_color(fill)));
    r.calendar.popup.stated = PartStated::default();
    let menu = super::super::fill_of(&r.menu.panel(WidgetState::NONE), "menu")?;
    assert_eq!(background(&r)?, menu);
    Ok(())
}

/// The date picker's days are a list's rows on the menu's panel where
/// `calendar.popup` states none (kde-breeze, K241): the days in
/// its label's colour, those of other months in the disabled one's
/// (#aaabac in light, #606263 in dark, K187), the chosen and the hovered
/// day on its highlights; the focus keeps `iced_aw`'s own line.
#[cfg(feature = "iced_aw")]
#[test]
fn date_picker_days_as_list_rows() -> TestResult {
    use iced_aw::style::Status;
    for (ctx, attenuated) in [
        (ThemeContext::light(), [0xaa, 0xab, 0xac, 0xff]),
        (ThemeContext::dark(), [0x60, 0x62, 0x63, 0xff]),
    ] {
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let theme = to_theme(&r)?;
        let style = super::aw::date_picker(&r)?;
        let panel = r.menu.panel(WidgetState::NONE);
        let Stroke::Uniform { width, color, .. } = panel.stroke else {
            return Err("no one line".into());
        };
        let fill = super::super::fill_of(&panel, "menu")?.ok_or("no panel")?;
        let line = crate::toolkit::styles::composite_over(to_color(color), fill);
        for status in AW_STATUSES {
            let s = style(&theme, status);
            assert_eq!(background_color(Some(s.background)), Some(fill));
            assert_eq!(s.text_attenuated_color.into_rgba8(), attenuated);
            if status != Status::Focused {
                assert_eq!(
                    (s.border_width, s.border_color),
                    (width, line),
                    "{status:?}"
                );
            }
        }
        for (status, state) in [
            (Status::Selected, WidgetState::SELECTED),
            (Status::Hovered, WidgetState::HOVER),
        ] {
            let s = style(&theme, status);
            assert_eq!(
                background_color(Some(s.day_background)),
                super::super::fill_of(&r.list.highlight(state), "highlight")?,
                "{status:?}"
            );
            assert_eq!(s.text_color, to_color(r.list.item_label(state).color));
        }
        let rest = style(&theme, Status::Active);
        assert_eq!(
            background_color(Some(rest.day_background)),
            Some(IcedColor::TRANSPARENT)
        );
        assert_eq!(
            rest.text_color,
            to_color(r.list.item_label(WidgetState::NONE).color)
        );
        let own = iced_aw::style::date_picker::primary(&theme, Status::Focused);
        let focused = style(&theme, Status::Focused);
        assert_eq!(
            (focused.border_width, focused.border_color),
            (own.border_width, own.border_color)
        );
    }
    Ok(())
}

/// What `calendar.day` and `calendar.day_label` state is the picker's in
/// place of the list's, and the list's stays where they are silent; what
/// `iced_aw` has no field for is named, each home once, and a silent theme
/// names none. Without the reader the days are the list's rows.
#[cfg(feature = "iced_aw")]
#[test]
fn a_calendars_own_days_are_drawn_or_named() -> TestResult {
    use iced_aw::style::Status;
    let silent = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let unmapped = |r: &ResolvedTheme| -> Vec<&'static str> {
        (crate::widgets::calendar_days_unmapped(r).iter())
            .map(crate::Unmapped::home)
            .collect()
    };
    assert!(unmapped(&silent).is_empty());
    let mut r = silent.clone();
    r.apply_patch(&ThemePatch::from_toml(
        "[[widgets.calendar.rules]]\n\
         day.fill = \"#101010\"\nday_label.color = \"#202020\"\n\n\
         [[widgets.calendar.rules]]\nstates = [\"selected\"]\n\
         day.fill = \"#303030\"\nday_label.color = \"#404040\"\n\n\
         [[widgets.calendar.rules]]\nstates = [\"hover\"]\n\
         day.fill = \"#505050\"\n\n\
         [[widgets.calendar.rules]]\nvariant = \"other_month\"\n\
         day_label.color = \"#606060\"\n",
    )?);
    let grey = |v: u8| Some([v, v, v, 0xff]);
    let theme = to_theme(&r)?;
    let style = super::aw::date_picker(&r)?;
    for (status, fill, number) in [
        (Status::Active, 0x10, 0x20),
        (Status::Selected, 0x30, 0x40),
        (Status::Hovered, 0x50, 0x20),
    ] {
        let s = style(&theme, status);
        let day = background_color(Some(s.day_background)).map(IcedColor::into_rgba8);
        assert_eq!(day, grey(fill), "{status:?}");
        assert_eq!(Some(s.text_color.into_rgba8()), grey(number), "{status:?}");
        assert_eq!(Some(s.text_attenuated_color.into_rgba8()), grey(0x60));
    }
    assert!(unmapped(&r).is_empty());
    let mut r = silent;
    r.apply_patch(&ThemePatch::from_toml(
        "[widgets.calendar]\ncontainer.fill = \"#ffffff\"\n\n\
         [[widgets.calendar.rules]]\nday.min_size = [34.0, 34.0]\nday.corners = 17.0\n\n\
         [[widgets.calendar.rules]]\nstates = [\"pressed\"]\n\
         day.fill = \"#101010\"\nday_label.color = \"#202020\"\n\n\
         [[widgets.calendar.rules]]\nstates = [\"disabled\"]\nvariant = \"today\"\n\
         day.fill = \"#303030\"\n\n\
         [[widgets.calendar.rules]]\nstates = [\"disabled\"]\n\
         day_label.color = \"#404040\"\n\n\
         [[widgets.calendar.rules]]\nvariant = \"today\"\n\
         day_label.color = \"#ff0000\"\n",
    )?);
    assert_eq!(
        unmapped(&r),
        [
            "calendar.container",
            "calendar.day(NONE).min_size",
            "calendar.day(NONE).corners",
            "calendar.day(PRESSED).fill",
            "calendar.day(DISABLED).fill",
            "calendar.day_label(PRESSED).color",
            "calendar.day_label(DISABLED).color",
            "calendar.day(NONE; variant=Today)",
            "calendar.day_label(NONE; variant=Today)",
        ]
    );
    Ok(())
}

/// The weekdays' names are drawn as `iced_aw` draws a day's number, so a
/// colour of their own is named where it is not the day's, and their size,
/// their weight and the line over a day that cannot be chosen always.
/// Without the three the theme's names are lost in silence.
#[cfg(feature = "iced_aw")]
#[test]
fn a_calendars_own_names_are_named() -> TestResult {
    let of = |names: &str| -> Result<Vec<&'static str>, Box<dyn std::error::Error>> {
        let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        r.apply_patch(&ThemePatch::from_toml(&format!(
            "[widgets.calendar]\n{names}\n\n\
             [[widgets.calendar.rules]]\nday_label.color = \"#202020\"\n"
        ))?);
        Ok((crate::widgets::calendar_days_unmapped(&r).iter())
            .map(crate::Unmapped::home)
            .collect())
    };
    assert!(of("weekday_label.color = \"#202020\"")?.is_empty());
    assert_eq!(
        of(
            "weekday_label = { color = \"#303030\", size_px = 12.0, weight = 600 }\n\
            refused_day_strike = { color = \"#404040\", width = 1.0, side_em = 1.0 }"
        )?,
        [
            "calendar.weekday_label.color",
            "calendar.weekday_label.size_px",
            "calendar.weekday_label.weight",
            "calendar.refused_day_strike",
        ]
    );
    Ok(())
}

/// A chosen day a theme shows by a line of its own alone: `iced_aw` draws
/// no day's line, so it keeps the list's fill, its number the day's own, and
/// the list's where the day's is that fill's colour. A day with a fill of
/// its own, at rest too, has that, and one with neither none. Without the
/// code the chosen day is as transparent as the others.
#[cfg(feature = "iced_aw")]
#[test]
fn a_chosen_day_of_a_line_alone_keeps_the_lists_fill() -> TestResult {
    use iced_aw::style::Status;
    use native_theme::{CalendarRule, ListRule};
    let grey = |v: u8| Color::from_srgb8(v, v, v, 0xff);
    let bytes = |v: u8| [v, v, v, 0xff];
    let none = Paint::None;
    for (rest, line, number, fill, label) in [
        (none.clone(), true, 0x40, bytes(0x10), bytes(0x40)),
        (none.clone(), true, 0x10, bytes(0x10), bytes(0x20)),
        (
            Paint::solid(grey(0x30)),
            true,
            0x40,
            bytes(0x30),
            bytes(0x40),
        ),
        (none, false, 0x40, [0; 4], bytes(0x40)),
    ] {
        let what = format!("{rest:?}, {line}, {number:x}");
        let chosen = CalendarRule::new()
            .states(WidgetState::SELECTED)
            .day_label(TextPatch::new().color(grey(number)));
        let chosen = if line {
            chosen.day(PartPatch::new().stroke(Stroke::uniform(1.0, grey(0x50))))
        } else {
            chosen
        };
        let patch = ThemePatch::new()
            .list(
                ListRule::new()
                    .states(WidgetState::SELECTED)
                    .highlight(PartPatch::new().fill(Paint::solid(grey(0x10))))
                    .item_label(TextPatch::new().color(grey(0x20))),
            )
            .calendar(CalendarRule::new().day(PartPatch::new().fill(rest)))
            .calendar(chosen);
        let r = Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let s = super::aw::date_picker(&r)?(&to_theme(&r)?, Status::Selected);
        let day = background_color(Some(s.day_background)).map(IcedColor::into_rgba8);
        assert_eq!(day, Some(fill), "{what}");
        assert_eq!(s.text_color.into_rgba8(), label, "{what}");
    }
    Ok(())
}

/// The colour picker's bars are `iced_aw`'s own, as no part of the model is
/// theirs; its panel is the popover's.
#[cfg(feature = "iced_aw")]
#[test]
fn color_picker_bars_are_iced_aw_s() -> TestResult {
    use iced_aw::style::Status;
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let style = super::aw::color_picker(&r)?;
    let panel = super::super::fill_of(&r.popover.panel, "popover")?;
    for status in [Status::Active, Status::Hovered] {
        let s = style(&theme, status);
        let own = iced_aw::style::color_picker::primary(&theme, status);
        assert_eq!(
            (s.bar_border_width, s.bar_border_radius, s.bar_border_color),
            (
                own.bar_border_width,
                own.bar_border_radius,
                own.bar_border_color
            )
        );
        assert_eq!(background_color(Some(s.background)), panel);
    }
    Ok(())
}

/// Where the theme states none of a picker's parts each of the three looks
/// as `iced_aw`'s own in every status.
#[cfg(feature = "iced_aw")]
#[test]
fn pickers_of_unstated_parts_are_iced_aw_s() -> TestResult {
    use crate::toolkit::styles::aw::{
        DatePickerSource, color_picker_from, date_picker_from, time_picker_from,
    };
    use iced_aw::style;
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let none = super::aw::box_source(&native_theme::PartStyle::default(), [""; 4])?;
    let date = date_picker_from(&DatePickerSource {
        panel: none,
        day: None,
        label: None,
        attenuated: None,
        selected: (None, None),
        hovered: (None, None),
    });
    let colour = color_picker_from(&none);
    let time = time_picker_from(&none, None);
    for status in AW_STATUSES {
        assert_eq!(
            format!("{:?}", date(&theme, status)),
            format!("{:?}", style::date_picker::primary(&theme, status))
        );
        assert_eq!(
            format!("{:?}", colour(&theme, status)),
            format!("{:?}", style::color_picker::primary(&theme, status))
        );
        assert_eq!(
            format!("{:?}", time(&theme, status)),
            format!("{:?}", style::time_picker::primary(&theme, status))
        );
    }
    Ok(())
}

/// The clock's hand is `iced_aw`'s own, as no part of the model is a
/// clock's, and its numbers the popover's text; the number chosen keeps
/// `iced_aw`'s own pair.
#[cfg(feature = "iced_aw")]
#[test]
fn time_picker_hand_is_iced_aw_s() -> TestResult {
    use iced_aw::style::Status;
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let style = super::aw::time_picker(&r)?;
    let text = to_color(r.popover.text.color);
    let rest = style(&theme, Status::Active);
    let own = iced_aw::style::time_picker::primary(&theme, Status::Active);
    assert_eq!(
        (rest.clock_hand_color, rest.clock_hand_width),
        (own.clock_hand_color, own.clock_hand_width)
    );
    assert_eq!((rest.text_color, rest.clock_number_color), (text, text));
    let own = iced_aw::style::time_picker::primary(&theme, Status::Selected);
    let chosen = style(&theme, Status::Selected);
    assert_eq!(chosen.clock_number_color, own.clock_number_color);
    assert_eq!(chosen.clock_number_background, own.clock_number_background);
    Ok(())
}

/// The `iced_aw` menu bar keeps `iced_aw`'s own look per property (spec
/// §10, rule 0): with the bar's fill unstated, its own bar and the theme's
/// menu panel; with the panel's fill unstated, its own panel and the
/// theme's bar.
#[cfg(feature = "iced_aw")]
#[test]
fn an_aw_menu_keeps_iced_aws_own_per_property() -> TestResult {
    use crate::toolkit::styles::aw::{MenuSource, menu_from};
    use iced_aw::style::Status;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let m = super::aw::menu_source(&r)?;
        let at = |source: &MenuSource| menu_from(source)(&theme, Status::Active);
        let stated = at(&m);
        let own = iced_aw::style::menu_bar::primary(&theme, Status::Active);

        let s = at(&MenuSource { bar: None, ..m });
        assert_eq!(s.bar_background, own.bar_background, "{preset:?} bar");
        assert_eq!(
            s.menu_background, stated.menu_background,
            "{preset:?} panel"
        );

        let s = at(&MenuSource { panel: None, ..m });
        assert_eq!(s.menu_background, own.menu_background, "{preset:?} panel");
        assert_eq!(s.bar_background, stated.bar_background, "{preset:?} bar");
    }
    Ok(())
}

/// The `iced_aw` tab bar keeps `iced_aw`'s own look per property (spec
/// §10, rule 0), each in the status `iced_aw` draws it in (`Active` the
/// selected tab, `Disabled` one at rest): with the strip's fill unstated,
/// its own strip; with a tab's fill or label unstated, its own for that
/// tab, and the other tab's as stated.
#[cfg(feature = "iced_aw")]
#[test]
fn an_aw_tab_bar_keeps_iced_aws_own_per_property() -> TestResult {
    use crate::toolkit::styles::aw::{TabBarSource, tab_bar_from};
    use iced_aw::style::Status;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let t = super::aw::tab_bar_source(&r)?;
        let at = |source: &TabBarSource, status| tab_bar_from(source)(&theme, status);
        let (on, off) = (at(&t, Status::Active), at(&t, Status::Disabled));
        let own_on = iced_aw::style::tab_bar::primary(&theme, Status::Active);
        let own_off = iced_aw::style::tab_bar::primary(&theme, Status::Disabled);

        let s = TabBarSource {
            bar_background: None,
            ..t
        };
        assert_eq!(
            at(&s, Status::Active).background,
            own_on.background,
            "{preset:?} strip"
        );
        assert_eq!(
            at(&s, Status::Active).tab_label_background,
            on.tab_label_background,
            "{preset:?} selected fill"
        );

        let s = TabBarSource {
            background: None,
            ..t
        };
        assert_eq!(
            at(&s, Status::Disabled).tab_label_background,
            own_off.tab_label_background,
            "{preset:?} fill"
        );
        assert_eq!(
            at(&s, Status::Active).tab_label_background,
            on.tab_label_background,
            "{preset:?} selected fill"
        );

        let s = TabBarSource {
            active_background: None,
            ..t
        };
        assert_eq!(
            at(&s, Status::Active).tab_label_background,
            own_on.tab_label_background,
            "{preset:?} selected fill"
        );
        assert_eq!(
            at(&s, Status::Disabled).tab_label_background,
            off.tab_label_background,
            "{preset:?} fill"
        );

        let s = TabBarSource { label: None, ..t };
        let s_off = at(&s, Status::Disabled);
        assert_eq!(
            (s_off.text_color, s_off.icon_color),
            (own_off.text_color, own_off.icon_color),
            "{preset:?} label"
        );
        assert_eq!(
            at(&s, Status::Active).text_color,
            on.text_color,
            "{preset:?} selected label"
        );

        let s = TabBarSource {
            active_label: None,
            ..t
        };
        let s_on = at(&s, Status::Active);
        assert_eq!(
            (s_on.text_color, s_on.icon_color),
            (own_on.text_color, own_on.icon_color),
            "{preset:?} selected label"
        );
        assert_eq!(
            at(&s, Status::Disabled).text_color,
            off.text_color,
            "{preset:?} label"
        );
    }
    Ok(())
}

/// An `iced_aw` sidebar item under the pointer is lettered, its icon too, in
/// the label a rule for `HOVER` states (`sidebar.item_label(HOVER).color`),
/// on every preset; with no such rule, in the label at rest.
#[cfg(feature = "iced_aw")]
#[test]
fn a_hovered_aw_sidebar_item_takes_the_stated_hover_label() -> TestResult {
    use iced_aw::style::Status;
    use native_theme::SidebarRule;
    let patch = ThemePatch::new().sidebar(
        SidebarRule::new()
            .states(WidgetState::HOVER)
            .item_label(TextPatch::new().color(LABEL)),
    );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let hovered = super::aw::sidebar(&r)?(&theme, Status::Hovered);
        assert_eq!(hovered.text_color, to_color(LABEL), "{preset:?} label");
        assert_eq!(hovered.icon_color, to_color(LABEL), "{preset:?} icon");
    }
    for (preset, r) in every_preset() {
        if r.sidebar
            .item_label(WidgetState::HOVER)
            .from_state
            .contains(TextStated::COLOR)
        {
            continue;
        }
        let theme = to_theme(&r)?;
        let style = super::aw::sidebar(&r)?;
        let (hovered, rest) = (
            style(&theme, Status::Hovered),
            style(&theme, Status::Disabled),
        );
        assert_eq!(hovered.text_color, rest.text_color, "{preset:?} label");
    }
    Ok(())
}

/// The `iced_aw` sidebar keeps `iced_aw`'s own look per property (spec
/// §10, rule 0), each in the status `iced_aw` draws it in (`Active` the
/// selected item, `Disabled` one at rest): with the panel's fill unstated,
/// its own panel and item at rest; with the selected item's fill or a
/// label unstated, its own for that item, and the other's as stated.
#[cfg(feature = "iced_aw")]
#[test]
fn an_aw_sidebar_keeps_iced_aws_own_per_property() -> TestResult {
    use crate::toolkit::styles::aw::{ListSource, sidebar_from};
    use iced_aw::style::Status;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let l = super::aw::sidebar_source(&r)?;
        let at = |source: &ListSource, status| sidebar_from(source)(&theme, status);
        let (on, off) = (at(&l, Status::Active), at(&l, Status::Disabled));
        let own_on = iced_aw::style::sidebar::primary(&theme, Status::Active);
        let own_off = iced_aw::style::sidebar::primary(&theme, Status::Disabled);

        let s = ListSource {
            background: None,
            ..l
        };
        let s_off = at(&s, Status::Disabled);
        assert_eq!(
            (s_off.background, s_off.tab_label_background),
            (own_off.background, own_off.tab_label_background),
            "{preset:?} panel"
        );
        assert_eq!(
            at(&s, Status::Active).tab_label_background,
            on.tab_label_background,
            "{preset:?} selected fill"
        );

        let s = ListSource {
            selection_background: None,
            ..l
        };
        assert_eq!(
            at(&s, Status::Active).tab_label_background,
            own_on.tab_label_background,
            "{preset:?} selected fill"
        );
        assert_eq!(
            at(&s, Status::Disabled).background,
            off.background,
            "{preset:?} panel"
        );

        let s = ListSource { label: None, ..l };
        let s_off = at(&s, Status::Disabled);
        assert_eq!(
            (s_off.text_color, s_off.icon_color),
            (own_off.text_color, own_off.icon_color),
            "{preset:?} label"
        );
        assert_eq!(
            at(&s, Status::Active).text_color,
            on.text_color,
            "{preset:?} selected label"
        );

        let s = ListSource {
            selection_label: None,
            ..l
        };
        let s_on = at(&s, Status::Active);
        assert_eq!(
            (s_on.text_color, s_on.icon_color),
            (own_on.text_color, own_on.icon_color),
            "{preset:?} selected label"
        );
        assert_eq!(
            at(&s, Status::Disabled).text_color,
            off.text_color,
            "{preset:?} label"
        );
    }
    Ok(())
}

/// The `iced_aw` selection list keeps `iced_aw`'s own look per property
/// (spec §10, rule 0), each in the status `iced_aw` draws it in: with the
/// list's fill unstated, its own and the theme's label; with a row's label
/// unstated at rest, selected or disabled, its own in that status and the
/// other rows' as stated; with the selected row's fill unstated, its own
/// and the theme's list fill.
#[cfg(feature = "iced_aw")]
#[test]
fn an_aw_selection_list_keeps_iced_aws_own_per_property() -> TestResult {
    use crate::toolkit::styles::aw::{ListSource, selection_list_from};
    use iced_aw::style::Status;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let l = super::aw::list_source(&r)?;
        let at = |source: &ListSource, status| selection_list_from(source)(&theme, status);
        let own = |status| iced_aw::style::selection_list::primary(&theme, status);
        let stated = |status| at(&l, status);

        let s = ListSource {
            background: None,
            ..l
        };
        assert_eq!(
            at(&s, Status::Active).background,
            own(Status::Active).background,
            "{preset:?} fill"
        );
        assert_eq!(
            at(&s, Status::Active).text_color,
            stated(Status::Active).text_color,
            "{preset:?} label"
        );

        let s = ListSource {
            selection_background: None,
            ..l
        };
        assert_eq!(
            at(&s, Status::Selected).background,
            own(Status::Selected).background,
            "{preset:?} selected fill"
        );
        assert_eq!(
            at(&s, Status::Active).background,
            stated(Status::Active).background,
            "{preset:?} fill"
        );

        for (s, status, other) in [
            (
                ListSource { label: None, ..l },
                Status::Active,
                Status::Selected,
            ),
            (
                ListSource {
                    selection_label: None,
                    ..l
                },
                Status::Selected,
                Status::Active,
            ),
            (
                ListSource {
                    disabled_label: None,
                    ..l
                },
                Status::Disabled,
                Status::Active,
            ),
        ] {
            assert_eq!(
                at(&s, status).text_color,
                own(status).text_color,
                "{preset:?} {status:?} label"
            );
            assert_eq!(
                at(&s, other).text_color,
                stated(other).text_color,
                "{preset:?} {other:?} label"
            );
        }
    }
    Ok(())
}

/// A hovered thumb is the hover fill the theme states, the state's whole
/// fill (spec §6, step 2), a translucent one too: black at `0x40` here,
/// in place of every preset's thumb, not laid over it.
#[test]
fn a_hovered_slider_handle_is_the_stated_hover_fill() -> TestResult {
    use iced_widget::slider::Status;
    let hover = Color::from_srgb8(0, 0, 0, 0x40);
    let patch = ThemePatch::new().slider(
        SliderRule::new()
            .states(WidgetState::HOVER)
            .thumb(PartPatch::new().fill(Paint::Solid(hover))),
    );
    for (preset, r) in every_preset_with(&patch) {
        let theme = to_theme(&r)?;
        let handle = super::slider(&r)?(&theme, Status::Hovered).handle;
        assert_eq!(
            handle.background,
            Background::Color(to_color(hover)),
            "{preset:?}"
        );
    }
    Ok(())
}

/// A solid colour within one level of `want`, opaque.
fn near(fill: Background, want: [u8; 3]) -> bool {
    match fill {
        Background::Color(c) => {
            let rgb = c.into_rgba8();
            rgb.iter()
                .zip(want)
                .all(|(got, want)| got.abs_diff(want) <= 1)
                && rgb.get(3) == Some(&255)
        }
        Background::Gradient(_) => false,
    }
}

/// docs/platform-facts.md §2.1.6: libadwaita fades a disabled switch as
/// one widget (`_switch.scss:20-22`), so its white thumb stays white on
/// the track and the pair fades over the window at 0.5: light #fcfcfd,
/// dark #909092 -- where fading each colour on its own gave the thumb
/// through the faded track. Over another backdrop it fades over that.
#[test]
fn a_disabled_switch_fades_as_one_over_its_backdrop() -> TestResult {
    use iced_widget::toggler::Status;
    let disabled = Status::Disabled { is_toggled: true };
    for (ctx, want) in [
        (ThemeContext::light(), [0xfc, 0xfc, 0xfd]),
        (ThemeContext::dark(), [0x90, 0x90, 0x92]),
    ] {
        let r = Theme::preset(Preset::Adwaita).resolve(&ctx);
        let theme = to_theme(&r)?;
        let style = super::toggler(&r)?(&theme, disabled);
        assert!(near(style.foreground, want), "{:?}: {style:?}", ctx.scheme);
    }
    let r = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let style = super::toggler_over(&r, IcedColor::BLACK)?(&theme, disabled);
    assert!(
        near(style.foreground, [0x80, 0x80, 0x80]),
        "white at 0.5 over black: {style:?}"
    );
    Ok(())
}

/// docs/platform-facts.md §2.21: the track is outlined in the stroke the
/// theme states for its state (`switch.track(CHECKED)` on, `track(NONE)`
/// off, with `HOVER` or `DISABLED` too), composited over the track's fill,
/// which iced's quad paints the border in place of, and the thumb in its own
/// state's stroke (`switch.thumb` in the same states) over the thumb;
/// a part whose stroke is unstated keeps iced's own, one stated as none is
/// 0 wide in iced's own colour. Under kde-breeze
/// (both tracks and the thumb outlined), windows-11 and material-3 (the off
/// track only), on and off, at rest, hovered and disabled.
#[test]
fn the_switch_draws_the_stated_outlines() -> TestResult {
    use iced_widget::toggler::Status;
    let over = |part: &native_theme::PartStyle,
                under: Background,
                unset: (f32, IcedColor)|
     -> Result<(f32, IcedColor), String> {
        if !part.stated.contains(PartStated::STROKE) {
            return Ok(unset);
        }
        if part.stroke.prevailing() == Stroke::None {
            return Ok((0.0, unset.1));
        }
        let Background::Color(under) = under else {
            return Err(format!("not one colour under the stroke: {under:?}"));
        };
        let width = super::super::stroke_width_of(part).ok_or("no stroke width")?;
        let colour = super::super::stroke_color_of(part).ok_or("no stroke colour")?;
        Ok((width, crate::toolkit::styles::composite_over(colour, under)))
    };
    for preset in [Preset::KdeBreeze, Preset::Windows11, Preset::Material3] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(preset).resolve(&ctx);
            let s = &r.switch;
            let theme = to_theme(&r)?;
            let style = super::toggler(&r)?;
            assert!(
                s.disabled_opacity.is_none_or(|opacity| opacity == 1.0),
                "{preset:?}: drawn unfaded, {:?}",
                s.disabled_opacity
            );
            assert!(
                s.track(WidgetState::NONE)
                    .stated
                    .contains(PartStated::STROKE),
                "{preset:?} no longer states the off track's outline \
                 (docs/platform-facts.md §2.21)"
            );
            for is_toggled in [false, true] {
                let on = if is_toggled {
                    WidgetState::CHECKED
                } else {
                    WidgetState::NONE
                };
                for (status, flags) in [
                    (Status::Active { is_toggled }, WidgetState::NONE),
                    (Status::Hovered { is_toggled }, WidgetState::HOVER),
                    (Status::Disabled { is_toggled }, WidgetState::DISABLED),
                ] {
                    let state = format!("{preset:?} {:?} {status:?}", ctx.scheme);
                    let iced = iced_widget::toggler::default(&theme, status);
                    let got = style(&theme, status);
                    assert_eq!(
                        (got.background_border_width, got.background_border_color),
                        over(
                            &s.track(flags | on),
                            got.background,
                            (iced.background_border_width, iced.background_border_color),
                        )?,
                        "{state}: the track"
                    );
                    assert_eq!(
                        (got.foreground_border_width, got.foreground_border_color),
                        over(
                            &s.thumb(flags | on),
                            got.foreground,
                            (iced.foreground_border_width, iced.foreground_border_color),
                        )?,
                        "{state}: the thumb"
                    );
                }
            }
        }
    }
    Ok(())
}

/// A danger, success or warning button under the pointer or pressed takes,
/// of iced's own class it replaces, what iced changes for the status, and
/// keeps its role's fill and label (where stated, 1005) for the rest
/// (spec §2, `from_state`;
/// spec §10, rule 0): the model gives a role a fill and a label and no
/// state of either, and the neutral button's hovered and pressed fill and
/// label, which the patch states, are not theirs to borrow. A danger button
/// whose theme states a destructive one is that one
/// ([`a_stated_destructive_button_is_the_danger_button`]).
#[test]
fn a_class_button_takes_its_hovered_and_pressed_states_from_iced() -> TestResult {
    use iced_widget::button::{Status, Style};
    type Class = fn(&iced_core::theme::Theme, Status) -> Style;
    let patch = [WidgetState::HOVER, WidgetState::PRESSED].into_iter().fold(
        ThemePatch::new(),
        |patch, flag| {
            patch.button(
                ButtonRule::new()
                    .states(flag)
                    .body(PartPatch::new().fill(Paint::Solid(DISTINCT)))
                    .label(TextPatch::new().color(LABEL)),
            )
        },
    );
    let (mut fills, mut labels) = (0, 0);
    let themes = every_preset()
        .into_iter()
        .map(|p| (p, false))
        .chain(every_preset_with(&patch).into_iter().map(|p| (p, true)));
    for ((preset, r), patched) in themes {
        let theme = to_theme(&r)?;
        if patched {
            let plain = super::button(&r)?;
            for status in [Status::Hovered, Status::Pressed] {
                let style = plain(&theme, status);
                assert_eq!(
                    style.background,
                    Some(Background::Color(to_color(DISTINCT))),
                    "{preset:?} {status:?}: the patch states the neutral button's fill"
                );
                assert_eq!(
                    style.text_color,
                    to_color(LABEL),
                    "{preset:?} {status:?}: the patch states the neutral button's label"
                );
            }
        }
        let danger = super::button_danger(&r)?;
        let success = super::button_success(&r)?;
        let warning = super::button_warning(&r)?;
        for (what, ours, theirs, role) in [
            (
                "button_danger",
                &danger as &dyn Fn(&iced_core::theme::Theme, Status) -> Style,
                iced_widget::button::danger as Class,
                (&r.colors.error, StatusKind::Error),
            ),
            (
                "button_success",
                &success,
                iced_widget::button::success,
                (&r.colors.success, StatusKind::Success),
            ),
            (
                "button_warning",
                &warning,
                iced_widget::button::warning,
                (&r.colors.warning, StatusKind::Warning),
            ),
        ] {
            let (role, kind) = role;
            if kind == StatusKind::Error && super::destructive_source(&r)?.is_some() {
                continue;
            }
            let own_rest = theirs(&theme, Status::Active);
            for status in [Status::Hovered, Status::Pressed] {
                let (got, own) = (ours(&theme, status), theirs(&theme, status));
                let fill = unstated(
                    Some(Background::Color(to_color(role.fill))),
                    own_rest.background,
                    own.background,
                    &mut fills,
                );
                // The label at rest: the role's foreground where the theme
                // states one, else the text iced pairs with the state's fill.
                let stated = super::super::status_text(&r, kind);
                let label = match (stated, fill) {
                    (None, Some(Background::Color(fill))) if fill != to_color(role.fill) => {
                        iced_core::theme::palette::Pair::new(fill, theme.palette().text).text
                    }
                    _ => unstated(
                        stated.unwrap_or(own_rest.text_color),
                        own_rest.text_color,
                        own.text_color,
                        &mut labels,
                    ),
                };
                assert_eq!(got.background, fill, "{preset:?} {what} {status:?}");
                assert_eq!(got.text_color, label, "{preset:?} {what} {status:?}");
            }
        }
    }
    assert!(fills > 0, "no class button shows iced's hovered change");
    Ok(())
}

/// Under every preset that states a destructive button (adwaita's letters of
/// #c30000 on 15 %, the macOS presets' red ones), the danger button is it at
/// rest, under the pointer and pressed, its fill and its label, a fill it
/// leaves unstated for a state iced's own change of the one at rest (macOS
/// Tahoe's); under one that
/// states none (kde-breeze) it is the error role's fill. Without the code
/// every danger button is the role's, adwaita's solid #e01b24.
#[test]
fn a_stated_destructive_button_is_the_danger_button() -> TestResult {
    use iced_widget::button::Status;
    use native_theme::ButtonQuery;
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        let danger = super::button_danger(&r)?;
        let stated = super::destructive_source(&r)?.is_some();
        match preset {
            Preset::Adwaita => assert!(stated),
            Preset::KdeBreeze => assert!(!stated),
            _ => {}
        }
        if !stated {
            let drawn = background_color(danger(&theme, Status::Active).background);
            assert_eq!(drawn, Some(to_color(r.colors.error.fill)), "{preset:?}");
            continue;
        }
        for (status, state) in [
            (Status::Active, WidgetState::NONE),
            (Status::Hovered, WidgetState::HOVER),
            (Status::Pressed, WidgetState::PRESSED),
        ] {
            let query = ButtonQuery::destructive().state(state);
            let body = r.button.body(query);
            let drawn = danger(&theme, status);
            let expected = if status == Status::Hovered
                && !body.from_state.contains(PartStated::FILL)
            {
                let palette = theme.palette();
                let rest = fill(&r.button.body(ButtonQuery::destructive()), "fill")?;
                iced_core::theme::palette::Danger::generate(rest, palette.background, palette.text)
                    .strong
                    .color
            } else {
                fill(&body, "fill")?
            };
            assert_eq!(
                background_color(drawn.background),
                Some(expected),
                "{preset:?} {status:?}"
            );
            assert_eq!(
                drawn.text_color,
                text_color(&r.button.label(query), "label")?,
                "{preset:?} {status:?}"
            );
        }
    }
    Ok(())
}

/// Over all presets, light and dark, the letters of a danger, warning or
/// success button in each state are told from its fill as well as at rest,
/// or as well as the text iced's own palette pairs with that fill; a stated
/// destructive button's colours are the theme's.
#[test]
fn a_status_buttons_letters_are_read_in_every_state() -> TestResult {
    use iced_widget::button::{Status, Style};
    let contrast = |style: &Style| match style.background {
        Some(Background::Color(fill)) => Some(fill.relative_contrast(style.text_color)),
        _ => None,
    };
    for preset in native_theme::Preset::ALL {
        for context in [
            native_theme::ThemeContext::light(),
            native_theme::ThemeContext::dark(),
        ] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            let theme = to_theme(&r)?;
            let danger = super::button_danger(&r)?;
            let success = super::button_success(&r)?;
            let warning = super::button_warning(&r)?;
            for (what, kind, ours) in [
                (
                    "danger",
                    StatusKind::Error,
                    &danger as &dyn Fn(&iced_core::theme::Theme, Status) -> Style,
                ),
                ("success", StatusKind::Success, &success),
                ("warning", StatusKind::Warning, &warning),
            ] {
                let destructive =
                    kind == StatusKind::Error && super::destructive_source(&r)?.is_some();
                if destructive || super::super::status_text(&r, kind).is_some() {
                    continue;
                }
                let rest = contrast(&ours(&theme, Status::Active)).ok_or("no fill")?;
                for status in [Status::Hovered, Status::Pressed] {
                    let style = ours(&theme, status);
                    let got = contrast(&style).ok_or("no fill")?;
                    let Some(Background::Color(fill)) = style.background else {
                        continue;
                    };
                    let iced = iced_core::theme::palette::Pair::new(fill, theme.palette().text);
                    let least = rest.min(fill.relative_contrast(iced.text));
                    assert!(
                        got >= least - 0.01,
                        "{preset:?} {:?} {what} {status:?}: {got}, at rest {rest}",
                        context.scheme
                    );
                }
            }
        }
    }
    Ok(())
}

/// A tab bar, a sidebar and a selection list each read a subset of
/// `iced_aw`'s shared `Status`, and the model describes no tab, item or row
/// in the rest: a tab and a sidebar item `Pressed`, `Focused` and
/// `Selected`, a list row `Pressed` and `Focused` are `iced_aw`'s own
/// (iced_aw 0.14.1 `tab_bar::primary`, `sidebar::primary`,
/// `selection_list::primary`), under the presets and under a patch that
/// states every part those widgets read in every state.
#[cfg(feature = "iced_aw")]
#[test]
fn an_aw_widget_takes_the_statuses_it_never_receives_from_iced_aw() -> TestResult {
    use iced_aw::style::Status;
    use native_theme::{ListRule, SidebarRule, TabRule};
    let patch = ThemePatch::new()
        .tab(
            TabRule::new()
                .bar(every_state())
                .tab(every_state())
                .label(TextPatch::new().color(LABEL)),
        )
        .sidebar(
            SidebarRule::new()
                .container(every_state())
                .item(every_state())
                .item_label(TextPatch::new().color(LABEL)),
        )
        .list(
            ListRule::new()
                .container(every_state())
                .highlight(every_state())
                .item_label(TextPatch::new().color(LABEL)),
        );
    let mut checks = 0;
    for (preset, r) in every_preset().into_iter().chain(every_preset_with(&patch)) {
        let theme = to_theme(&r)?;
        let tab = super::aw::tab_bar(&r)?;
        let sidebar = super::aw::sidebar(&r)?;
        for status in [Status::Pressed, Status::Focused, Status::Selected] {
            let (got, own) = (
                tab(&theme, status),
                iced_aw::style::tab_bar::primary(&theme, status),
            );
            assert_eq!(
                got.tab_label_background, own.tab_label_background,
                "{preset:?} tab {status:?}"
            );
            assert_eq!(got.text_color, own.text_color, "{preset:?} tab {status:?}");
            assert_eq!(got.icon_color, own.icon_color, "{preset:?} tab {status:?}");
            let (got, own) = (
                sidebar(&theme, status),
                iced_aw::style::sidebar::primary(&theme, status),
            );
            assert_eq!(
                got.tab_label_background, own.tab_label_background,
                "{preset:?} sidebar {status:?}"
            );
            assert_eq!(
                got.text_color, own.text_color,
                "{preset:?} sidebar {status:?}"
            );
            assert_eq!(
                got.icon_color, own.icon_color,
                "{preset:?} sidebar {status:?}"
            );
            checks += 6;
        }
        let list = super::aw::selection_list(&r)?;
        for status in [Status::Pressed, Status::Focused] {
            let (got, own) = (
                list(&theme, status),
                iced_aw::style::selection_list::primary(&theme, status),
            );
            assert_eq!(got.background, own.background, "{preset:?} list {status:?}");
            assert_eq!(got.text_color, own.text_color, "{preset:?} list {status:?}");
            checks += 2;
        }
    }
    println!("iced_aw widgets vs iced_aw's own classes: {checks} field checks");
    Ok(())
}

/// The fill and the label iced's own `button::primary` paints in `status`
/// from the primary pair (spec §10, rule 0, and `button_primary`'s doc):
/// where the theme states the primary fill, under a theme whose primary
/// family iced generates from that fill against the window's background
/// and text, as it generates its palette's (iced_core 0.14.0
/// `theme/palette.rs`, `Extended::generate`, `Primary::generate`), lettered
/// in the primary label the theme states, else in `theme`'s; where it
/// states none, `button::primary` under `theme`, lettered in the stated
/// label where there is one.
fn primary_from_its_pair(
    theme: &iced_core::theme::Theme,
    r: &ResolvedTheme,
    status: iced_widget::button::Status,
) -> Result<(Option<Background>, IcedColor), Box<dyn std::error::Error>> {
    use native_theme::ButtonQuery;
    let label = super::super::text_color_of(&r.button.label(ButtonQuery::primary()));
    let Some(fill) = super::super::fill_color(&r.button.body(ButtonQuery::primary())) else {
        let own = iced_widget::button::primary(theme, status);
        return Ok((own.background, label.unwrap_or(own.text_color)));
    };
    let window = &r.colors.window;
    let (Some(background), Some(text)) = (window.background, window.foreground) else {
        return Err("the theme states no window background or foreground".into());
    };
    let palette = iced_core::theme::Palette {
        background: to_color(background),
        text: to_color(text),
        primary: fill,
        ..theme.palette()
    };
    let label = label.unwrap_or(theme.extended_palette().primary.base.text);
    let oracle = iced_core::theme::Theme::custom_with_fn("primary pair", palette, |palette| {
        let mut extended = iced_core::theme::palette::Extended::generate(palette);
        extended.primary.base.text = label;
        extended
    });
    assert_eq!(
        oracle.extended_palette().primary.base.color,
        fill,
        "the oracle's primary slot must hold the primary fill"
    );
    let own = iced_widget::button::primary(&oracle, status);
    Ok((own.background, own.text_color))
}

/// Where `button_primary(r)` under `theme` at rest, hovered and pressed
/// differs from [`primary_from_its_pair`], one line per field, and how many
/// fields were compared. A hovered or pressed field the theme states for
/// that state (kde-breeze's accent fill, K418) is not iced's to derive, and
/// is left to `the_primary_button_paints_its_stated_hovered_and_pressed_fill_and_label`.
fn primary_vs_iced(
    what: &str,
    theme: &iced_core::theme::Theme,
    r: &ResolvedTheme,
) -> Result<(Vec<String>, usize), Box<dyn std::error::Error>> {
    use iced_widget::button::Status;
    let style = super::button_primary(r)?;
    let source = super::button_source(r)?;
    let mut failures = Vec::new();
    let mut checks = 0;
    for status in [Status::Active, Status::Hovered, Status::Pressed] {
        let got = style(theme, status);
        let (background, text_color) = primary_from_its_pair(theme, r, status)?;
        let (fill_stated, label_stated) = match status {
            Status::Hovered => (
                source.primary_hover_background.is_some(),
                source.primary_hover_label.is_some(),
            ),
            Status::Pressed => (
                source.primary_active_background.is_some(),
                source.primary_active_label.is_some(),
            ),
            // The theme's gradient (macos-monterey, MAC-CTL-1.4), which the
            // pair holds as one colour.
            Status::Active => (
                matches!(got.background, Some(Background::Gradient(_))),
                false,
            ),
            Status::Disabled => (false, false),
        };
        if !fill_stated {
            checks += 1;
        }
        if !label_stated {
            checks += 1;
        }
        if !fill_stated && got.background != background {
            failures.push(format!(
                "{what}: button_primary.background ({status:?}) is {:?}, \
                 button::primary from the primary pair gives {background:?}",
                got.background
            ));
        }
        if !label_stated && got.text_color != text_color {
            failures.push(format!(
                "{what}: button_primary.text_color ({status:?}) is {:?}, \
                 button::primary from the primary pair gives {text_color:?}",
                got.text_color
            ));
        }
    }
    Ok((failures, checks))
}

/// A primary button whose fill is not the accent hovers and presses from
/// its own fill, not from the palette slot the accent fills, and is
/// lettered in its own label, not the accent's. windows-11 dark, its
/// primary pair stated as the error role's, whose label differs from the
/// accent's there.
#[test]
fn a_primary_button_that_is_not_the_accent_hovers_from_its_own_fill() -> TestResult {
    use iced_widget::button::Status;
    use native_theme::ButtonQuery;
    let ctx = ThemeContext::dark();
    let error = Theme::preset(Preset::Windows11).resolve(&ctx).colors.error;
    let patch = ThemePatch::new().button(
        ButtonRule::new()
            .variant(ButtonVariant::Primary)
            .body(PartPatch::new().fill(Paint::Solid(error.fill)))
            .label(TextPatch::new().color(error.foreground)),
    );
    let r = Theme::preset(Preset::Windows11)
        .with_patch(patch)
        .resolve(&ctx);
    let fill = super::super::fill_color(&r.button.body(ButtonQuery::primary()));
    let label = super::super::text_color_of(&r.button.label(ButtonQuery::primary()));
    assert_eq!(
        fill,
        Some(to_color(error.fill)),
        "the patch states the fill"
    );
    assert_eq!(
        label,
        Some(to_color(error.foreground)),
        "the patch states the label"
    );
    assert_ne!(
        fill,
        Some(to_color(r.colors.accent.fill)),
        "the primary fill must differ from the accent, or this proves nothing"
    );
    assert_ne!(
        label,
        Some(to_color(r.colors.accent.foreground)),
        "the primary label must differ from the accent's, or this proves nothing"
    );
    let theme = to_theme(&r)?;
    let (failures, checks) = primary_vs_iced("windows-11/dark, edited", &theme, &r)?;
    assert!(
        failures.is_empty(),
        "{} of {checks} primary-button fields differ from iced's own class \
         painted from the primary pair:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_ne!(
        super::button_primary(&r)?(&theme, Status::Hovered).background,
        iced_widget::button::primary(&theme, Status::Hovered).background,
        "the hovered fill must not be iced's strengthened accent"
    );
    Ok(())
}

/// Where the theme states no hovered or no pressed primary fill, that state
/// is iced's derivation applied to the primary pair, not to the
/// palette slot the accent fills: iced's own `button::primary` painted from
/// that pair ([`primary_from_its_pair`]), at rest as well, under every
/// preset in both schemes.
#[test]
fn a_primary_button_takes_its_hovered_and_pressed_states_from_its_own_fill() -> TestResult {
    use native_theme::ButtonQuery;
    let mut failures = Vec::new();
    let (mut checks, mut stated) = (0, 0);
    for (preset, r) in every_preset() {
        let theme = to_theme(&r)?;
        stated +=
            usize::from(super::super::fill_color(&r.button.body(ButtonQuery::primary())).is_some());
        let (failed, compared) =
            primary_vs_iced(&format!("{preset:?} {:?}", r.context.scheme), &theme, &r)?;
        failures.extend(failed);
        checks += compared;
    }
    assert!(stated > 0, "no preset states the primary fill");
    assert!(
        failures.is_empty(),
        "{} of {checks} primary-button fields differ from iced's own class \
         painted from the primary pair:\n{}",
        failures.len(),
        failures.join("\n")
    );
    Ok(())
}

/// The `Scrollbar` the theme asks for, built from its widths and its
/// overlay flag by the rule `scrollbar`'s doc states: the groove's
/// thickness across a vertical bar through `width`, the thumb's through
/// `scroller_width`, each iced's own where unstated, and a spacing where
/// the bar does not float.
fn native_scrollbar(r: &ResolvedTheme) -> iced_widget::scrollable::Scrollbar {
    use native_theme::{Orientation, StyleQuery};
    let s = &r.scrollbar;
    let vertical = StyleQuery::new(WidgetState::NONE).orientation(Orientation::Vertical);
    let mut bar = iced_widget::scrollable::Scrollbar::new();
    if let [Some(width), _] = s.track(vertical).min_size {
        bar = bar.width(width);
    }
    if let [Some(width), _] = s.thumb(vertical).min_size {
        bar = bar.scroller_width(width);
    }
    if s.overlay_mode {
        bar
    } else {
        bar.spacing(0.0)
    }
}

/// `scrollbar` is the platform's, as far as iced 0.14 lets it be read:
/// `scrollable::Scrollbar` keeps its fields private and offers no getters,
/// so the one handle is the `PartialEq` it derives, and the expected value
/// is [`native_scrollbar`]'s, compared whole. That catches a wrong width, a
/// wrong overlay mode, and the two width setters swapped where the two
/// widths differ, so the presets that can see a swap are counted and the
/// test fails the day none can.
#[test]
fn the_scrollbar_is_the_platforms() -> TestResult {
    use native_theme::{Orientation, StyleQuery};
    let mut failures = Vec::new();
    let mut distinguishing = Vec::new();
    let (mut embedded, mut floating) = (Vec::new(), Vec::new());
    for (preset, r) in every_preset() {
        let label = format!("{preset:?} {:?}", r.context.scheme);
        let expected = native_scrollbar(&r);
        let actual = super::scrollbar(&r);
        if actual != expected {
            failures.push(format!("{label}: {actual:?}, native gives {expected:?}"));
        }
        let s = &r.scrollbar;
        let vertical = StyleQuery::new(WidgetState::NONE).orientation(Orientation::Vertical);
        if let ([Some(groove), _], [Some(thumb), _]) =
            (s.track(vertical).min_size, s.thumb(vertical).min_size)
        {
            let swapped = iced_widget::scrollable::Scrollbar::new()
                .width(thumb)
                .scroller_width(groove);
            let swapped = if s.overlay_mode {
                swapped
            } else {
                swapped.spacing(0.0)
            };
            if swapped != expected {
                distinguishing.push(format!("{label}: groove {groove} thumb {thumb}"));
            }
        }
        if s.overlay_mode {
            floating.push(label);
        } else {
            embedded.push(label);
        }
    }
    println!(
        "scrollbar widths: {} combinations state a groove and a thumb of \
         different widths:\n{}",
        distinguishing.len(),
        distinguishing.join("\n")
    );
    println!(
        "scrollbar overlay mode: floating: {}\n  embedded: {}",
        floating.join(", "),
        embedded.join(", ")
    );
    assert!(
        !distinguishing.is_empty(),
        "every combination now states one width for both, so this test can no \
         longer tell `width` from `scroller_width`"
    );
    assert!(
        failures.is_empty(),
        "{} scrollbars are not the platform's:\n{}",
        failures.len(),
        failures.join("\n")
    );
    Ok(())
}

/// Both branches of the overlay flag, whatever the presets state: one
/// resolved theme, its flag set and then cleared, and the two answers
/// required to differ and to be exactly what the rule gives: iced's own
/// `Scrollbar` while it floats, and that same scrollbar with a spacing once
/// it does not (iced_widget 0.14.2 `src/scrollable.rs`,
/// `Scrollbar::spacing`).
#[test]
fn a_scrollbar_that_is_not_an_overlay_is_embedded() -> TestResult {
    use native_theme::{Orientation, StyleQuery};
    let mut r = Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let vertical = StyleQuery::new(WidgetState::NONE).orientation(Orientation::Vertical);
    let mut floating = iced_widget::scrollable::Scrollbar::new();
    if let [Some(width), _] = r.scrollbar.track(vertical).min_size {
        floating = floating.width(width);
    }
    if let [Some(width), _] = r.scrollbar.thumb(vertical).min_size {
        floating = floating.scroller_width(width);
    }
    let embedded = floating.spacing(0.0);
    assert_ne!(
        floating, embedded,
        "a spacing no longer changes a `Scrollbar`, so this test proves nothing"
    );
    r.scrollbar.overlay_mode = true;
    assert_eq!(
        super::scrollbar(&r),
        floating,
        "an overlay scrollbar keeps iced's floating default, which is no \
         spacing at all"
    );
    r.scrollbar.overlay_mode = false;
    assert_eq!(
        super::scrollbar(&r),
        embedded,
        "a scrollbar the platform does not overlay is embedded, which iced \
         spells as a spacing"
    );
    Ok(())
}

/// A floating scrollbar is hidden at rest: iced 0.14 has no auto-hide and
/// draws a floating bar in every status (iced_widget 0.14.2
/// `src/scrollable.rs`, `draw`), so where the theme says the bar floats
/// (macos-tahoe's), both rails and their scrollers are transparent while
/// the scrollable is `Active`, and shown once the pointer is over it: the
/// scroller in its stated hovered fill, the rails in the track's fill, here
/// a patch's opaque one, so that a rail shown at rest is seen. A bar that
/// does not float is shown at rest, its scroller in the fill the theme
/// states at rest, else iced's own.
#[test]
fn a_floating_scrollbar_is_hidden_at_rest() -> TestResult {
    use iced_widget::scrollable::Status;
    let patch = ThemePatch::new()
        .scrollbar(ScrollbarRule::new().track(PartPatch::new().fill(Paint::Solid(DISTINCT))));
    let mut r = Theme::preset(Preset::MacosTahoe)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    assert!(
        r.scrollbar.overlay_mode,
        "macos-tahoe's scrollbar no longer floats, so this test proves nothing"
    );
    let s = &r.scrollbar;
    let hover = s.thumb(WidgetState::HOVER);
    let Some(hovered) = hover
        .from_state
        .contains(PartStated::FILL)
        .then(|| super::super::fill_color(&hover))
        .flatten()
    else {
        return Err("macos-tahoe states no hovered thumb fill".into());
    };
    let track = to_color(DISTINCT);
    let stated_thumb = super::super::fill_color(&s.thumb(WidgetState::NONE));
    let theme = to_theme(&r)?;
    let rest = Status::Active {
        is_horizontal_scrollbar_disabled: false,
        is_vertical_scrollbar_disabled: false,
    };
    let thumb = match stated_thumb {
        Some(fill) => Background::Color(fill),
        None => {
            iced_widget::scrollable::default(&theme, rest)
                .vertical_rail
                .scroller
                .background
        }
    };
    let alpha = |b: Option<Background>| match b {
        Some(Background::Color(c)) => Some(c.a),
        _ => None,
    };
    let at_rest = super::scrollable(&r, WidgetState::NONE)?(&theme, rest);
    for (what, a) in [
        ("vertical rail", alpha(at_rest.vertical_rail.background)),
        (
            "vertical scroller",
            alpha(Some(at_rest.vertical_rail.scroller.background)),
        ),
        ("horizontal rail", alpha(at_rest.horizontal_rail.background)),
        (
            "horizontal scroller",
            alpha(Some(at_rest.horizontal_rail.scroller.background)),
        ),
    ] {
        assert_eq!(a, Some(0.0), "a floating bar at rest: the {what} shows");
    }
    let under_pointer = super::scrollable(&r, WidgetState::NONE)?(
        &theme,
        Status::Hovered {
            is_horizontal_scrollbar_hovered: false,
            is_vertical_scrollbar_hovered: true,
            is_horizontal_scrollbar_disabled: false,
            is_vertical_scrollbar_disabled: false,
        },
    );
    assert_eq!(
        under_pointer.vertical_rail.scroller.background,
        Background::Color(hovered),
        "a floating bar under the pointer shows its scroller"
    );
    assert_eq!(
        under_pointer.horizontal_rail.background,
        Some(Background::Color(track)),
        "a floating bar under the pointer shows its rails"
    );
    r.scrollbar.overlay_mode = false;
    let embedded = super::scrollable(&r, WidgetState::NONE)?(&theme, rest);
    assert_eq!(
        embedded.vertical_rail.scroller.background, thumb,
        "a bar that does not float shows at rest"
    );
    assert_ne!(
        alpha(Some(thumb)),
        Some(0.0),
        "the scroller at rest is transparent, so this test proves nothing"
    );
    Ok(())
}

/// kde-breeze states Breeze's highlight as the button's hovered and pressed
/// stroke in both schemes (`docs/platform-facts.md` §2.3,
/// `hover_border_color`): the plain and the primary button are outlined in
/// it under the pointer and pressed, and in their own stroke at rest.
#[test]
fn a_kde_breeze_button_hovers_and_presses_in_the_selection_border() -> TestResult {
    use iced_widget::button::Status;
    use native_theme::ButtonQuery;
    let selection = IcedColor::from_rgb8(0x3d, 0xae, 0xe9);
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let theme = to_theme(&r)?;
        let plain = super::button(&r)?;
        let primary = super::button_primary(&r)?;
        for (name, style, rest) in [
            (
                "button",
                plain(&theme, Status::Active),
                super::super::stroke_color_of(&r.button.body(WidgetState::NONE)),
            ),
            (
                "button_primary",
                primary(&theme, Status::Active),
                super::super::stroke_color_of(&r.button.body(ButtonQuery::primary())),
            ),
        ] {
            assert_eq!(
                Some(style.border.color),
                rest,
                "{name} at rest, {:?}",
                ctx.scheme
            );
        }
        for status in [Status::Hovered, Status::Pressed] {
            assert_eq!(
                plain(&theme, status).border.color,
                selection,
                "button {status:?}, {:?}",
                ctx.scheme
            );
            assert_eq!(
                primary(&theme, status).border.color,
                selection,
                "button_primary {status:?}, {:?}",
                ctx.scheme
            );
        }
    }
    Ok(())
}

/// The expander states no disabled opacity of its own, so a disabled header
/// fades by the theme's `colors.disabled_opacity`, which adwaita states
/// below 1: its label and the colour of an outline stated here, each alpha
/// multiplied.
#[test]
fn a_disabled_expander_header_fades_by_the_defaults_opacity() -> TestResult {
    let outlined = PartPatch::new().stroke(Stroke::uniform(1.0, DISTINCT));
    let r = Theme::preset(Preset::Adwaita)
        .with_patch(ThemePatch::new().expander(ExpanderRule::new().container(outlined)))
        .resolve(&ThemeContext::light());
    let opacity = r.colors.disabled_opacity;
    assert!(
        opacity < 1.0,
        "adwaita no longer fades a disabled widget, so this test proves nothing"
    );
    let dim = |c: IcedColor| IcedColor {
        a: c.a * opacity,
        ..c
    };
    let (Some(label), Some(edge)) = (
        super::super::text_color_of(&r.expander.header_label(WidgetState::NONE)),
        super::super::stroke_color_of(&r.expander.container(WidgetState::NONE)),
    ) else {
        return Err("adwaita states no expander label or frame stroke".into());
    };
    let theme = to_theme(&r)?;
    let style = super::expander(&r)?(&theme, iced_widget::button::Status::Disabled);
    assert_eq!(
        style.text_color,
        dim(label),
        "a disabled header's label is expander.header_label(NONE)'s colour \
         faded by colors.disabled_opacity"
    );
    assert_eq!(
        style.border.color,
        dim(edge),
        "a disabled header's outline is faded by colors.disabled_opacity"
    );
    Ok(())
}

/// An expander header draws no outline, whether the theme states the
/// expander unframed (kde-breeze, `frame_enabled = false`: KCollapsibleGroupBox
/// paints the arrow and the title and nothing else) or states nothing of
/// its frame: an outline round the header alone is no platform's
/// (`docs/platform-facts.md` §2.27), though a frame stroke is stated.
#[test]
fn an_expander_header_draws_no_border_unframed_or_with_no_stated_frame() -> TestResult {
    use iced_widget::button::Status;
    let preset = Preset::KdeBreeze;
    for frame in [Some(false), None] {
        let mut r = Theme::preset(preset).resolve(&ThemeContext::light());
        assert_eq!(r.expander.frame_enabled, Some(false));
        r.expander.frame_enabled = frame;
        assert!(
            matches!(
                super::super::stroke_width_of(&r.expander.container(WidgetState::NONE)),
                Some(width) if width > 0.0
            ),
            "{preset:?}'s expander frame has no width, so this test proves nothing"
        );
        let theme = to_theme(&r)?;
        let header = super::expander(&r)?;
        for status in [
            Status::Active,
            Status::Hovered,
            Status::Pressed,
            Status::Disabled,
        ] {
            assert_eq!(
                header(&theme, status).border.width,
                0.0,
                "frame {frame:?}: the header is outlined ({status:?})"
            );
        }
    }
    Ok(())
}

/// Where the theme states no fill of its own for the default button, it is
/// the primary button in every status, iced's derivation included.
#[test]
fn button_default_is_the_primary_where_no_fill_is_stated() -> TestResult {
    use iced_widget::button::Status;
    let mut checked = 0;
    for (preset, r) in every_preset() {
        let default = r.button.body(WidgetState::DEFAULT);
        if default.from_state.contains(PartStated::FILL) {
            continue;
        }
        let theme = to_theme(&r)?;
        let (default, primary) = (super::button_default(&r)?, super::button_primary(&r)?);
        for status in [
            Status::Active,
            Status::Hovered,
            Status::Pressed,
            Status::Disabled,
        ] {
            checked += 1;
            assert_eq!(
                format!("{:?}", default(&theme, status)),
                format!("{:?}", primary(&theme, status)),
                "{preset:?} {:?} {status:?}",
                r.context.scheme
            );
        }
    }
    assert!(
        checked > 0,
        "no bundled combination leaves button.body(DEFAULT)'s fill unstated"
    );
    Ok(())
}

/// Where the theme states the default button's fill, under the pointer the
/// button keeps its resting fill and label, and pressed it is the plain
/// button's pressed fill and label.
#[test]
fn button_default_hovers_and_presses_as_stated() -> TestResult {
    use iced_widget::button::Status;
    let mut checked = 0;
    for (preset, r) in every_preset() {
        if !r
            .button
            .body(WidgetState::DEFAULT)
            .from_state
            .contains(PartStated::FILL)
        {
            continue;
        }
        checked += 1;
        let theme = to_theme(&r)?;
        let (default, plain) = (super::button_default(&r)?, super::button(&r)?);
        let label = format!("{preset:?} {:?}", r.context.scheme);
        let active = default(&theme, Status::Active);
        let hovered = default(&theme, Status::Hovered);
        assert_eq!(
            (hovered.background, hovered.text_color),
            (active.background, active.text_color),
            "{label}: hovered"
        );
        let pressed = default(&theme, Status::Pressed);
        let plain_pressed = plain(&theme, Status::Pressed);
        assert_eq!(
            (pressed.background, pressed.text_color),
            (plain_pressed.background, plain_pressed.text_color),
            "{label}: pressed"
        );
    }
    assert!(
        checked > 0,
        "no bundled combination states button.body(DEFAULT)'s fill"
    );
    Ok(())
}

/// `iced_aw::SelectionList::new_with` takes `style: impl Fn(&Theme, Status)
/// -> Style + 'a + Clone` (iced_aw 0.14.1 `selection_list.rs`, `new_with`),
/// the only constructor that styles the rows as well as the list. An `impl
/// Trait` return type leaks only auto traits and `Clone` is not one, so
/// every style closure says `+ Clone` itself. Nothing is asserted at run
/// time: the bound is the test, and a closure that stopped being `Clone`
/// fails to compile on its own line here.
#[test]
fn every_style_closure_is_clone() -> TestResult {
    fn assert_clone<T: Clone>(_: &T) {}
    let r = &Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let backdrop = IcedColor::WHITE;

    assert_clone(&super::button(r)?);
    assert_clone(&super::button_toggle(r, true)?);
    assert_clone(&super::toolbar_button(r, true)?);
    assert_clone(&super::button_primary(r)?);
    assert_clone(&super::button_default(r)?);
    assert_clone(&super::button_danger(r)?);
    assert_clone(&super::button_success(r)?);
    assert_clone(&super::button_warning(r)?);
    assert_clone(&super::button_link(r)?);
    assert_clone(&super::text_input(r)?);
    assert_clone(&super::text_editor(r)?);
    assert_clone(&super::checkbox(r)?);
    assert_clone(&super::checkbox_over(r, backdrop)?);
    assert_clone(&super::radio(r)?);
    assert_clone(&super::toggler(r)?);
    assert_clone(&super::toggler_over(r, backdrop)?);
    assert_clone(&super::pick_list(r)?);
    assert_clone(&super::menu(r)?);
    assert_clone(&super::slider(r)?);
    assert_clone(&super::vertical_slider(r)?);
    assert_clone(&super::scrollable(r, WidgetState::NONE)?);
    assert_clone(&super::segmented_control(r, false)?);
    assert_clone(&super::segment_separator(r, false)?);
    assert_clone(&super::segment(
        r,
        true,
        crate::toolkit::styles::SegmentPosition::First,
    )?);
    assert_clone(&super::expander(r)?);
    assert_clone(&super::expander_frame(r)?);
    assert_clone(&super::progress_bar(r)?);
    assert_clone(&super::rule(r));
    assert_clone(&super::toolbar_rule(r)?);
    assert_clone(&super::pane_grid(r)?);
    assert_clone(&super::tooltip(r)?);
    assert_clone(&super::container_card(r)?);
    assert_clone(&super::dialog(r)?);
    assert_clone(&super::toolbar(r)?);
    assert_clone(&super::application(r)?);

    // `scrollbar` returns a value rather than a closure, and
    // `iced_widget::scrollable::Scrollbar` derives `Clone` and `Copy`
    // upstream, so it needs nothing from us.
    assert_clone(&super::scrollbar(r));

    #[cfg(feature = "iced_aw")]
    {
        assert_clone(&super::aw::card(r)?);
        assert_clone(&super::aw::menu(r)?);
        assert_clone(&super::aw::tab_bar(r)?);
        assert_clone(&super::aw::sidebar(r)?);
        assert_clone(&super::aw::selection_list(r)?);
        assert_clone(&super::aw::spinner(r));
    }
    Ok(())
}

/// The fill of `role` and the text on it under kde-breeze: the accent's
/// stated pair, a status's fill with iced's own text (kde-breeze states
/// none, K121), the muted text with the window's background on it.
fn kde_role(
    r: &ResolvedTheme,
    theme: &iced_core::theme::Theme,
    role: super::StatusRole,
) -> (IcedColor, IcedColor) {
    use super::StatusRole;
    let c = &r.colors;
    let p = theme.extended_palette();
    let muted = |color: Option<Color>| color.map(to_color).unwrap_or(IcedColor::TRANSPARENT);
    match role {
        StatusRole::Accent => (to_color(c.accent.fill), to_color(c.accent.foreground)),
        StatusRole::Secondary => (muted(c.window.foreground_muted), muted(c.window.background)),
        StatusRole::Success => (to_color(c.success.fill), p.success.base.text),
        StatusRole::Warning => (to_color(c.warning.fill), p.warning.base.text),
        StatusRole::Danger => (to_color(c.error.fill), p.danger.base.text),
    }
}

/// Each status class takes its role's fill and the text on it: a
/// container in the theme's corners and line where a part of the model is
/// its own (a status's `message.container` of its kind, never iced's
/// `rounded(2)` there), the accent's and the secondary role's iced's own
/// class's border, as no part is theirs; a checked box,
/// a progress bar's filled part; an unchecked or disabled box and the
/// bar's track stay `checkbox`'s and `progress_bar`'s.
#[test]
fn status_classes_take_the_role() -> TestResult {
    use super::StatusRole;
    use iced_widget::checkbox::Status;
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let plain_box = super::checkbox(&r)?;
    let plain_bar = super::progress_bar(&r)?(&theme);
    for role in [
        StatusRole::Accent,
        StatusRole::Secondary,
        StatusRole::Success,
        StatusRole::Warning,
        StatusRole::Danger,
    ] {
        let (fill, text) = kde_role(&r, &theme, role);
        let container = super::container_status(&r, role)?(&theme);
        assert_eq!(
            container.background,
            Some(Background::Color(fill)),
            "{role:?}"
        );
        assert_eq!(container.text_color, Some(text), "{role:?}");
        let part = match role {
            StatusRole::Accent => {
                let own = iced_widget::container::primary(&theme).border;
                assert_eq!(container.border, own, "{role:?}");
                None
            }
            StatusRole::Secondary => {
                let own = iced_widget::container::secondary(&theme).border;
                assert_eq!(container.border, own, "{role:?}");
                None
            }
            StatusRole::Success => Some(r.message.container(StatusKind::Success)),
            StatusRole::Warning => Some(r.message.container(StatusKind::Warning)),
            StatusRole::Danger => Some(r.message.container(StatusKind::Error)),
        };
        if let Some(part) = part {
            let radius = match part.corners.radius {
                native_theme::CornerRadius::Uniform(radius) => radius,
                other => return Err(format!("{role:?}: corners {other:?}").into()),
            };
            let (width, line) = match part.stroke {
                Stroke::Uniform { width, color, .. } => (width, color),
                other => return Err(format!("{role:?}: stroke {other:?}").into()),
            };
            assert!(radius > 0.0 && width > 0.0, "{role:?}: {part:?}");
            assert_eq!(
                container.border.radius,
                iced_core::border::Radius::from(radius),
                "{role:?}"
            );
            assert_eq!(container.border.width, width, "{role:?}");
            assert_eq!(
                container.border.color,
                super::composite_over(to_color(line), fill),
                "{role:?}"
            );
            assert_ne!(container.border, iced_core::border::rounded(2), "{role:?}");
        }
        let boxed = super::checkbox_status(&r, role)?;
        for status in [
            Status::Active { is_checked: true },
            Status::Hovered { is_checked: true },
        ] {
            let style = boxed(&theme, status);
            assert_eq!(style.background, Background::Color(fill), "{role:?}");
            assert_eq!(style.border.color, fill, "{role:?}");
            assert_eq!(style.icon_color, text, "{role:?}");
        }
        for status in [
            Status::Active { is_checked: false },
            Status::Hovered { is_checked: false },
            Status::Disabled { is_checked: true },
        ] {
            assert_eq!(boxed(&theme, status), plain_box(&theme, status), "{role:?}");
        }
        let bar = super::progress_bar_status(&r, role)?(&theme);
        assert_eq!(bar.bar, Background::Color(fill), "{role:?}");
        assert_eq!(bar.background, plain_bar.background, "{role:?}");
        assert_eq!(bar.border, plain_bar.border, "{role:?}");
    }
    Ok(())
}

/// The filled part of a status bar can be told from its groove under every
/// preset, light and dark, in every role: as drawn on the window, a channel
/// of the two is a tenth of its range apart at least.
#[test]
fn a_status_bars_filled_part_shows_on_its_groove() -> TestResult {
    use super::StatusRole;
    let mut wrong = Vec::new();
    for preset in Preset::ALL {
        for (scheme, ctx) in [
            ("light", ThemeContext::light()),
            ("dark", ThemeContext::dark()),
        ] {
            let r = Theme::preset(*preset).resolve(&ctx);
            let theme = to_theme(&r)?;
            let window = to_color(r.colors.window.background.ok_or("no window colour")?);
            for role in [
                StatusRole::Accent,
                StatusRole::Secondary,
                StatusRole::Success,
                StatusRole::Warning,
                StatusRole::Danger,
            ] {
                let bar = super::progress_bar_status(&r, role)?(&theme);
                let (Background::Color(fill), Background::Color(groove)) =
                    (bar.bar, bar.background)
                else {
                    return Err(format!("{preset:?} {scheme} {role:?}: a gradient").into());
                };
                let groove = super::composite_over(groove, window);
                let fill = super::composite_over(fill, groove);
                let apart = [fill.r - groove.r, fill.g - groove.g, fill.b - groove.b];
                if apart.iter().all(|apart| apart.abs() < 0.1) {
                    wrong.push(format!(
                        "{preset:?} {scheme} {role:?}: {fill:?} on {groove:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// `Secondary` is the muted text's colour with the window's background on
/// it; iced's own secondary class where the theme states either not.
#[test]
fn secondary_is_muted_on_window() -> TestResult {
    use super::StatusRole;
    let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let muted = r.colors.window.foreground_muted.ok_or("no muted text")?;
    let window = r.colors.window.background.ok_or("no window background")?;
    let style = super::container_status(&r, StatusRole::Secondary)?(&theme);
    assert_eq!(style.background, Some(Background::Color(to_color(muted))));
    assert_eq!(style.text_color, Some(to_color(window)));
    r.colors.window.foreground_muted = None;
    let style = super::container_status(&r, StatusRole::Secondary)?(&theme);
    let own = iced_widget::container::secondary(&theme);
    assert_eq!(style.background, own.background);
    assert_eq!(style.text_color, own.text_color);
    Ok(())
}

/// `button_background` is the flat button with each status's fill laid over
/// the opaque window background: the window itself at rest, the stated
/// hover and pressed fills over it, iced's own `button::background` fills
/// where a state's fill is unstated; label and border the flat button's.
#[test]
fn button_background_is_the_flat_button_on_the_window() -> TestResult {
    use iced_widget::button::Status;
    let half = Color::new(0.0, 0.0, 1.0, 0.5);
    let patch = ThemePatch::new().button(
        ButtonRule::new()
            .variant(ButtonVariant::Flat)
            .states(WidgetState::HOVER)
            .body(PartPatch::new().fill(Paint::Solid(half))),
    );
    for (r, hover_stated) in [
        (
            Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light()),
            false,
        ),
        (
            Theme::preset(Preset::KdeBreeze)
                .with_patch(patch)
                .resolve(&ThemeContext::light()),
            true,
        ),
    ] {
        let theme = to_theme(&r)?;
        let window = to_color(r.colors.window.background.ok_or("no window background")?);
        let ours = super::button_background(&r)?;
        let flat = super::button_flat(&r, false)?;
        let p = theme.extended_palette();
        let hovered = if hover_stated {
            crate::toolkit::styles::composite_over(to_color(half), window)
        } else {
            super::super::state_fill_of(
                &r.button.body(super::flat(WidgetState::HOVER)),
                "button.body(HOVER; variant=Flat).fill",
            )?
            .map_or(p.background.weak.color, |fill| {
                crate::toolkit::styles::composite_over(fill, window)
            })
        };
        let pressed = super::super::state_fill_of(
            &r.button.body(super::flat(WidgetState::PRESSED)),
            "button.body(PRESSED; variant=Flat).fill",
        )?
        .map_or(p.background.strong.color, |fill| {
            crate::toolkit::styles::composite_over(fill, window)
        });
        for (status, fill) in [
            (Status::Active, window),
            (Status::Hovered, hovered),
            (Status::Pressed, pressed),
            (Status::Disabled, window),
        ] {
            let style = ours(&theme, status);
            assert_eq!(
                style.background,
                Some(Background::Color(fill)),
                "{status:?}"
            );
            assert_eq!(
                style.text_color,
                flat(&theme, status).text_color,
                "{status:?}"
            );
            assert_eq!(style.border, flat(&theme, status).border, "{status:?}");
        }
        assert!(
            ours(&theme, Status::Hovered)
                .background
                .is_some_and(|b| matches!(b, Background::Color(c) if c.a >= 1.0)),
            "opaque"
        );
    }
    Ok(())
}

/// A disabled flat button is filled as the theme states it, material-3's in
/// its 10 % grey, over the window in `button_background` too; and one that is
/// on in the theme's own answer for the two states, kde-breeze's fill and
/// line, macOS' label on its fill. Each was the unchecked button without a
/// fill. Where no rule states a disabled flat fill (adwaita) it still is.
#[test]
fn a_disabled_flat_button_is_filled_as_stated() -> TestResult {
    use iced_widget::button::Status;
    let (off, on) = (WidgetState::DISABLED, WidgetState::CHECKED);
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let scheme = ctx.scheme;
        let r = Theme::preset(Preset::Material3).resolve(&ctx);
        let theme = to_theme(&r)?;
        let own = fill(&r.button.body(super::flat(off)), "fill")?;
        assert!(own.a > 0.0, "{scheme:?}");
        let flat = super::button_flat(&r, false)?(&theme, Status::Disabled);
        assert_eq!(flat.background, Some(Background::Color(own)), "{scheme:?}");
        let window = to_color(r.colors.window.background.ok_or("no window background")?);
        let over = crate::toolkit::styles::composite_over(own, window);
        let laid = super::button_background(&r)?(&theme, Status::Disabled);
        assert_eq!(laid.background, Some(Background::Color(over)), "{scheme:?}");

        for preset in [Preset::KdeBreeze, Preset::Ios13, Preset::MacosTahoe] {
            let r = Theme::preset(preset).resolve(&ctx);
            let theme = to_theme(&r)?;
            let asked = super::flat(off | on);
            let (own, label) = (r.button.body(asked), r.button.label(asked));
            let drawn = super::button_flat(&r, true)?(&theme, Status::Disabled);
            let own = fill(&own, "fill")?;
            assert!(own.a > 0.0, "{preset:?} {scheme:?}");
            assert_eq!(
                drawn.background,
                Some(Background::Color(own)),
                "{preset:?} {scheme:?}"
            );
            assert_eq!(
                drawn.text_color,
                text_color(&label, "label")?,
                "{preset:?} {scheme:?}"
            );
            let lined = drawn.border.width > 0.0 && drawn.border.color.a > 0.0;
            assert_eq!(lined, preset == Preset::KdeBreeze, "{preset:?} {scheme:?}");
        }

        let r = Theme::preset(Preset::Adwaita).resolve(&ctx);
        let theme = to_theme(&r)?;
        let [plain, checked] = [false, true].map(|is_on| super::button_flat(&r, is_on));
        let (plain, checked) = (plain?, checked?);
        let drawn = checked(&theme, Status::Disabled);
        assert_eq!(drawn.background, None, "{scheme:?}");
        assert_eq!(
            drawn.text_color,
            plain(&theme, Status::Disabled).text_color,
            "{scheme:?}"
        );
    }
    Ok(())
}

/// A visited link takes `link.label(VISITED)` at rest and the visited
/// hovered and pressed labels where stated; `button_link` is the unvisited
/// link.
#[test]
fn a_visited_link_takes_visited_label() -> TestResult {
    use iced_widget::button::Status;
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let theme = to_theme(&r)?;
    let visited = super::super::text_color_of(&r.link.label(WidgetState::VISITED));
    let unvisited = super::super::text_color_of(&r.link.label(WidgetState::NONE));
    assert_ne!(visited, unvisited, "kde-breeze states a visited colour");
    let ours = super::link(&r, true)?;
    assert_eq!(Some(ours(&theme, Status::Active).text_color), visited);
    let plain = super::link(&r, false)?;
    let link = super::button_link(&r)?;
    for status in [Status::Active, Status::Hovered, Status::Pressed] {
        assert_eq!(plain(&theme, status), link(&theme, status));
    }
    assert_eq!(Some(plain(&theme, Status::Active).text_color), unvisited);
    let patch = ThemePatch::new()
        .link(
            LinkRule::new()
                .states(WidgetState::VISITED | WidgetState::HOVER)
                .label(TextPatch::new().color(LABEL)),
        )
        .link(
            LinkRule::new()
                .states(WidgetState::VISITED | WidgetState::PRESSED)
                .label(TextPatch::new().color(DISTINCT)),
        );
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let ours = super::link(&r, true)?;
    assert_eq!(ours(&theme, Status::Hovered).text_color, to_color(LABEL));
    assert_eq!(ours(&theme, Status::Pressed).text_color, to_color(DISTINCT));
    assert_ne!(
        super::link(&r, false)?(&theme, Status::Hovered).text_color,
        to_color(LABEL)
    );
    Ok(())
}

/// 1005: the text on a status colour is the theme's where it states one
/// (`RequiredValue::StatusForeground`), and the text iced itself pairs with
/// that colour where it does not (kde-breeze states none, K121), in the
/// status buttons and in iced's own status classes alike.
#[test]
fn status_text_follows_states() -> TestResult {
    use iced_widget::button::{self, Status};
    use native_theme::{ColorPatch, StatusPatch};
    let ctx = ThemeContext::light();
    let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
    let theme = to_theme(&r)?;
    for (ours, iced) in [
        (
            super::button_danger(&r)?(&theme, Status::Active),
            button::danger(&theme, Status::Active),
        ),
        (
            super::button_success(&r)?(&theme, Status::Active),
            button::success(&theme, Status::Active),
        ),
        (
            super::button_warning(&r)?(&theme, Status::Active),
            button::warning(&theme, Status::Active),
        ),
    ] {
        assert_eq!(ours.text_color, iced.text_color);
    }
    assert_ne!(
        theme.extended_palette().danger.base.text,
        to_color(r.colors.error.foreground),
        "the model's default must differ from iced's pair, or this proves nothing"
    );
    let stated = Color::new(0.2, 0.4, 0.6, 1.0);
    let patch = ThemePatch::new().color_overrides(
        ColorPatch::new()
            .error(StatusPatch::new().foreground(stated))
            .success(StatusPatch::new().foreground(stated))
            .warning(StatusPatch::new().foreground(stated)),
    );
    let r = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ctx);
    let theme = to_theme(&r)?;
    for ours in [
        super::button_danger(&r)?(&theme, Status::Active),
        super::button_success(&r)?(&theme, Status::Active),
        super::button_warning(&r)?(&theme, Status::Active),
        button::danger(&theme, Status::Active),
    ] {
        assert_eq!(ours.text_color, to_color(stated));
    }
    Ok(())
}
