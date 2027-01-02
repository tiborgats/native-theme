use super::*;

use crate::geometry::StrokeAlign;
use crate::preset::{Preset, Theme};
use crate::query::{ButtonQuery, InputQuery, ListQuery, StatusQuery, StyleQuery};
use crate::rules::RuleBuilder;
use crate::style::{DecorationKind, FACE_PROPS, FocusKind, PartStated};
use crate::window::WindowState;

const RED: Color = Color::rgb(1.0, 0.0, 0.0);
const GREEN: Color = Color::rgb(0.0, 1.0, 0.0);
const BLUE: Color = Color::rgb(0.0, 0.0, 1.0);

/// The factor the scale tests patch with: a test input, not a theme value.
const SCALE: f32 = 2.0;

fn breeze() -> ResolvedTheme {
    Theme::preset(Preset::KdeBreeze).resolve_current()
}

fn patched(patches: impl IntoIterator<Item = ThemePatch>) -> ResolvedTheme {
    patches
        .into_iter()
        .fold(Theme::preset(Preset::KdeBreeze), Theme::with_patch)
        .resolve_current()
}

/// `corners` with a uniform radius scaled by `k`; corners without a radius
/// as they are.
fn scaled(corners: Corners, k: f32) -> Result<Corners, String> {
    match corners.radius {
        CornerRadius::Uniform(r) => Ok(Corners {
            radius: CornerRadius::Uniform(r * k),
            ..corners
        }),
        CornerRadius::None => Ok(corners),
        other => Err(format!("a radius the test does not scale: {other:?}")),
    }
}

fn radius(corners: &Corners) -> Result<f32, String> {
    match corners.radius {
        CornerRadius::Uniform(r) => Ok(r),
        other => Err(format!("not a uniform radius: {other:?}")),
    }
}

/// `edges` with every side scaled by [`SCALE`].
fn scaled_edges(edges: Edges) -> Edges {
    Edges::new(
        edges.top * SCALE,
        edges.right * SCALE,
        edges.bottom * SCALE,
        edges.left * SCALE,
    )
}

fn hover_rule(part: PartPatch) -> ThemePatch {
    ThemePatch::new().button(ButtonRule::new().states(WidgetState::HOVER).body(part))
}

/// The path and reason `patch.validate()` rejects it with.
fn rejected(patch: &ThemePatch) -> Result<(String, String), String> {
    match patch.validate() {
        Err(Error::InvalidTheme { path, reason }) => Ok((path, reason)),
        other => Err(format!("expected InvalidTheme, got {other:?}")),
    }
}

fn assert_rejected(patch: &ThemePatch, path: &str, reason: &str) -> Result<(), String> {
    let (got_path, got_reason) = rejected(patch)?;
    assert_eq!((got_path.as_str(), got_reason.as_str()), (path, reason));
    Ok(())
}

fn body(part: PartPatch) -> ThemePatch {
    ThemePatch::new().button(ButtonRule::new().body(part))
}

#[test]
fn setters_fill_the_fields() -> Result<(), String> {
    let patch = ThemePatch::new()
        .corner_scale(1.25)
        .spacing_scale(0.5)
        .font_family("Inter")
        .monospace_family("Iosevka")
        .custom_color("gutter", RED)
        .custom_metric("rail", 3.0)
        .button(
            ButtonRule::new()
                .variant(ButtonVariant::Primary)
                .shape(ButtonShape::Pill)
                .states(WidgetState::HOVER)
                .not_states(WidgetState::DISABLED)
                .size(ControlSize::Small)
                .body(PartPatch::new().fill(Paint::Solid(RED))),
        );
    assert_eq!(patch.corner_scale, Some(1.25));
    assert_eq!(patch.spacing_scale, Some(0.5));
    assert_eq!(patch.font_family.as_deref(), Some("Inter"));
    assert_eq!(patch.monospace_family.as_deref(), Some("Iosevka"));
    assert_eq!(patch.custom_colors.get("gutter"), Some(&RED));
    assert_eq!(patch.custom_metrics.get("rail"), Some(&3.0));
    let rule = patch
        .widget_rules
        .button
        .rules
        .first()
        .ok_or("no rule appended")?;
    assert_eq!(
        rule.selector.matcher,
        ButtonMatcher {
            variant: Some(ButtonVariant::Primary),
            shape: Some(ButtonShape::Pill),
        }
    );
    assert_eq!(rule.selector.required_states, WidgetState::HOVER);
    assert_eq!(rule.selector.forbidden_states, WidgetState::DISABLED);
    assert_eq!(rule.selector.size, Some(ControlSize::Small));
    assert_eq!(rule.body.fill, Some(Paint::Solid(RED)));
    assert_eq!(rule.label, TextPatch::new());
    patch.validate().map_err(|e| e.to_string())
}

#[test]
fn scales_are_clamped() {
    assert_eq!(
        ThemePatch::new().corner_scale(f32::NAN).corner_scale,
        Some(1.0)
    );
    assert_eq!(ThemePatch::new().corner_scale(-2.0).corner_scale, Some(0.0));
    assert_eq!(
        ThemePatch::new().spacing_scale(f32::INFINITY).spacing_scale,
        Some(f32::MAX)
    );
    assert_eq!(
        ThemePatch::new()
            .spacing_scale(f32::NEG_INFINITY)
            .spacing_scale,
        Some(0.0)
    );
    let zero = ThemePatch::new().corner_scale(-0.0).corner_scale;
    assert_eq!(zero, Some(0.0));
    assert!(zero.is_some_and(f32::is_sign_positive));
}

/// Whether `theme` holds a number that is not a number anywhere.
fn has_nan(theme: &ResolvedTheme) -> bool {
    format!("{theme:?}").contains("NaN")
}

#[test]
fn a_scale_written_to_the_field_is_clamped_again() -> Result<(), String> {
    let base = breeze();
    let mut patch = ThemePatch::new();
    patch.corner_scale = Some(f32::NAN);
    patch.spacing_scale = Some(-1.0);
    let theme = patched([patch]);
    assert!(!has_nan(&theme));
    let rest = ButtonQuery::default();
    assert_eq!(
        theme.button.body(rest).corners,
        base.button.body(rest).corners
    );
    assert_eq!(theme.layout.corner_radius, base.layout.corner_radius);
    assert_eq!(theme.button.body(rest).padding, Edges::ZERO);
    assert_eq!(theme.button.icon_text_gap, 0.0);
    assert!(radius(&theme.button.body(rest).corners)? > 0.0);
    Ok(())
}

#[test]
fn a_scaled_value_stays_finite() -> Result<(), String> {
    let theme = patched([
        ThemePatch::new()
            .corner_scale(f32::INFINITY)
            .spacing_scale(f32::INFINITY),
        ThemePatch::new().corner_scale(0.0).spacing_scale(0.0),
    ]);
    assert!(!has_nan(&theme));
    let rest = ButtonQuery::default();
    assert_eq!(radius(&theme.button.body(rest).corners)?, 0.0);
    assert_eq!(theme.button.body(rest).padding, Edges::ZERO);
    assert_eq!(theme.layout.corner_radius, 0.0);
    assert_eq!(theme.layout.corner_radius_lg, 0.0);
    assert_eq!(theme.button.icon_text_gap, 0.0);
    let scaled = patched([ThemePatch::new().corner_scale(f32::INFINITY)]);
    assert_eq!(scaled.layout.corner_radius_lg, f32::MAX);
    Ok(())
}

#[test]
fn a_value_that_is_not_finite_is_not_applied() {
    let base = breeze();
    let hover = ButtonQuery::new(WidgetState::HOVER);
    let mut colors = ColorPatch::new();
    colors.window.background = Some(Color { r: f32::NAN, ..RED });
    colors.window.foreground = Some(RED);
    colors.error.fill = Some(Color {
        a: f32::INFINITY,
        ..RED
    });
    let theme = patched([ThemePatch::new()
        .color_overrides(colors)
        .widget_rules(
            WidgetPatchMap::new()
                .button(ButtonPatch::new().icon_text_gap(f32::NAN))
                .separator(SeparatorPatch::new().margin(f32::INFINITY)),
        )
        .button(
            ButtonRule::new().states(WidgetState::HOVER).body(
                PartPatch::new()
                    .opacity(f32::NAN)
                    .stroke(Stroke::uniform(f32::NAN, RED))
                    .fill(Paint::Solid(RED)),
            ),
        )
        .custom_metric("rail", f32::NAN)
        .custom_color("gutter", Color { g: f32::NAN, ..RED })
        .custom_color("ruler", BLUE)]);
    assert!(!has_nan(&theme));
    assert_eq!(
        theme.colors.window.background,
        base.colors.window.background
    );
    assert_eq!(theme.colors.window.foreground, Some(RED));
    assert_eq!(theme.colors.error, base.colors.error);
    assert_eq!(theme.button.body(hover).fill, Paint::Solid(RED));
    assert_eq!(
        theme.button.body(hover).opacity,
        base.button.body(hover).opacity
    );
    assert_eq!(
        theme.button.body(hover).stroke,
        base.button.body(hover).stroke
    );
    assert_eq!(theme.button.icon_text_gap, base.button.icon_text_gap);
    assert_eq!(theme.separator.margin, base.separator.margin);
    assert_eq!(theme.custom_metrics.get("rail"), None);
    assert_eq!(theme.custom_colors.get("gutter"), None);
    assert_eq!(theme.custom_colors.get("ruler"), Some(&BLUE));
}

#[test]
fn to_props_states_only_what_is_set() {
    let part = PartPatch::new()
        .fill(Paint::Solid(RED))
        .opacity(0.5)
        .shadows(None)
        .min_size([Some(4.0), None]);
    assert_eq!(
        part.to_props().collect::<Vec<_>>(),
        vec![
            PartProp::Fill(Paint::Solid(RED)),
            PartProp::Shadows(None),
            PartProp::Opacity(0.5),
            PartProp::MinSize([Some(4.0), None]),
        ]
    );
    assert_eq!(PartPatch::new().to_props().count(), 0);
    let text = TextPatch::new().family(Arc::from("Inter")).size_px(13.0);
    assert_eq!(
        text.to_props().collect::<Vec<_>>(),
        vec![TextProp::Family(Arc::from("Inter")), TextProp::SizePx(13.0)]
    );
    let icon = IconPatch::new().color(RED).stroke_width(None);
    assert_eq!(
        icon.to_props().collect::<Vec<_>>(),
        vec![IconProp::Color(RED), IconProp::StrokeWidth(None)]
    );
}

#[test]
fn a_patch_of_valid_values_validates() -> Result<(), String> {
    let mut colors = ColorPatch::new();
    colors.window.background = Some(RED);
    colors.disabled_opacity = Some(0.4);
    colors.error.fill = Some(RED);
    let patch = ThemePatch::new()
        .corner_scale(0.0)
        .color_overrides(colors)
        .widget_rules(
            WidgetPatchMap::new()
                .tooltip(TooltipPatch::new().panel(PartPatch::new().fill(Paint::Solid(RED)))),
        )
        .button(
            ButtonRule::new().body(
                PartPatch::new()
                    .stroke(Stroke::uniform_aligned(1.0, RED, StrokeAlign::Center))
                    .corners(Corners::uniform(0.0))
                    .opacity(1.0)
                    .padding(Edges::all(2.0))
                    .margin(Edges::all(-1.0)),
            ),
        )
        .custom_metric("offset", -3.0);
    let rule = patch
        .widget_rules
        .button
        .rules
        .first()
        .ok_or("the button rule was not kept")?;
    assert_eq!(rule.body.margin, Some(Edges::all(-1.0)));
    assert_eq!(
        patch.widget_rules.tooltip.panel.fill,
        Some(Paint::Solid(RED))
    );
    patch.validate().map_err(|e| e.to_string())?;
    ThemePatch::new().validate().map_err(|e| e.to_string())
}

#[test]
fn rejects_a_number_that_is_not_finite() -> Result<(), String> {
    let mut patch = ThemePatch::new();
    patch.corner_scale = Some(f32::NAN);
    assert_rejected(&patch, "metrics.corner_scale", "not a finite number")?;
    assert_rejected(
        &ThemePatch::new().custom_metric("rail", f32::INFINITY),
        "custom_metrics.rail",
        "not a finite number",
    )?;
    let mut transform = Transform::IDENTITY;
    transform.rotation_deg = f32::NAN;
    assert_rejected(
        &body(PartPatch::new().transform(transform)),
        "widgets.button.rules[0].body.transform.rotation_deg",
        "not a finite number",
    )
}

#[test]
fn rejects_a_negative_size() -> Result<(), String> {
    let mut patch = ThemePatch::new();
    patch.spacing_scale = Some(-1.0);
    assert_rejected(&patch, "metrics.spacing_scale", "negative")?;
    assert_rejected(
        &body(PartPatch::new().stroke(Stroke::uniform(-1.0, RED))),
        "widgets.button.rules[0].body.stroke.width",
        "negative",
    )?;
    assert_rejected(
        &body(PartPatch::new().corners(Corners::uniform(-2.0))),
        "widgets.button.rules[0].body.corners.radius",
        "negative",
    )?;
    let blurred = ShadowLayer {
        blur: -4.0,
        ..ShadowLayer::default()
    };
    assert_rejected(
        &body(PartPatch::new().shadows(Some(Arc::from([blurred])))),
        "widgets.button.rules[0].body.shadows[0].blur",
        "negative",
    )?;
    assert_rejected(
        &body(PartPatch::new().padding(Edges::new(0.0, -1.0, 0.0, 0.0))),
        "widgets.button.rules[0].body.padding.right",
        "negative",
    )?;
    assert_rejected(
        &ThemePatch::new().button(ButtonRule::new().label(TextPatch::new().size_px(-13.0))),
        "widgets.button.rules[0].label.size_px",
        "negative",
    )?;
    assert_rejected(
        &ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().button(ButtonPatch::new().icon_text_gap(-4.0))),
        "widgets.button.icon_text_gap",
        "negative",
    )?;
    assert_rejected(
        &ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().spinner(SpinnerPatch::new().diameter(-1.0))),
        "widgets.spinner.diameter",
        "negative",
    )
}

#[test]
fn rejects_an_opacity_outside_0_to_1() -> Result<(), String> {
    assert_rejected(
        &body(PartPatch::new().opacity(1.5)),
        "widgets.button.rules[0].body.opacity",
        "outside 0.0..=1.0",
    )?;
    assert_rejected(
        &ThemePatch::new().menu(MenuRule::new().icon(IconPatch::new().opacity(-0.1))),
        "widgets.menu.rules[0].icon.opacity",
        "outside 0.0..=1.0",
    )?;
    let translucent = Color { a: 2.0, ..RED };
    assert_rejected(
        &ThemePatch::new().custom_color("gutter", translucent),
        "custom_colors.gutter.a",
        "outside 0.0..=1.0",
    )?;
    let mut colors = ColorPatch::new();
    colors.disabled_opacity = Some(1.5);
    assert_rejected(
        &ThemePatch::new().color_overrides(colors),
        "colors.disabled_opacity",
        "outside 0.0..=1.0",
    )?;
    assert_rejected(
        &ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().switch(SwitchPatch::new().disabled_opacity(1.01))),
        "widgets.switch.disabled_opacity",
        "outside 0.0..=1.0",
    )?;
    assert_rejected(
        &ThemePatch::new().widget_rules(
            WidgetPatchMap::new()
                .tooltip(TooltipPatch::new().panel(PartPatch::new().opacity(-1.0))),
        ),
        "widgets.tooltip.panel.opacity",
        "outside 0.0..=1.0",
    )
}

// ---------------------------------------------------------------------------
// The application, on kde-breeze
// ---------------------------------------------------------------------------

#[test]
fn color_overrides_change_only_the_roles() {
    let base = breeze();
    assert_ne!(base.colors.window.background, Some(RED));
    let mut colors = ColorPatch::new();
    colors.window.background = Some(RED);
    colors.error.fill = Some(RED);
    let theme = patched([ThemePatch::new().color_overrides(colors)]);
    assert_eq!(theme.colors.window.background, Some(RED));
    assert_eq!(
        theme.colors.window.foreground,
        base.colors.window.foreground
    );
    assert_eq!(theme.colors.error.fill, RED);
    assert_eq!(theme.colors.error.foreground, base.colors.error.foreground);
    assert_eq!(theme.colors.error.origin, RoleOrigin::Custom);
    assert_eq!(theme.colors.warning, base.colors.warning);
    assert_eq!(theme.colors.view, base.colors.view);
    // The parts derived from the window's background keep their colours.
    let rest = WindowState::default();
    assert_eq!(theme.window.frame(rest), base.window.frame(rest));
    assert_eq!(theme.tooltip, base.tooltip);
    assert_eq!(
        theme.button.body(ButtonQuery::default()),
        base.button.body(ButtonQuery::default())
    );
}

#[test]
fn font_family_replaces_the_ui_family_wherever_it_stands() -> Result<(), String> {
    let base = breeze();
    let ui = base.typography.body.family.clone();
    assert!(!ui.is_empty());
    assert_ne!(base.typography.monospace.family, ui);
    // A rule of an earlier patch that names the UI family is rewritten too.
    let earlier = ThemePatch::new().button(
        ButtonRule::new()
            .states(WidgetState::HOVER)
            .label(TextPatch::new().family(ui.clone())),
    );
    let theme = patched([earlier, ThemePatch::new().font_family("Patch Sans")]);
    assert_eq!(&*theme.typography.body.family, "Patch Sans");
    let label = theme.button.label(ButtonQuery::default());
    assert_eq!(base.button.label(ButtonQuery::default()).family, ui);
    assert_eq!(&*label.family, "Patch Sans");
    let hovered = theme.button.label(ButtonQuery::new(WidgetState::HOVER));
    assert_eq!(&*hovered.family, "Patch Sans");
    assert_eq!(theme.typography.monospace, base.typography.monospace);
    // Everything but the family stays, and what belongs to the old face goes: the baseline offset
    // and the line gap.
    assert!(base.typography.body.centre_baseline.is_some());
    assert_eq!(theme.typography.body.centre_baseline, None);
    assert!(base.typography.body.line_gap.is_some());
    assert_eq!(theme.typography.body.line_gap, None);
    let mut expected = base.button.label(ButtonQuery::default());
    expected.family = Arc::from("Patch Sans");
    expected.centre_baseline = None;
    expected.line_gap = None;
    assert_eq!(label, expected);
    // The same family again keeps it.
    let same = patched([ThemePatch::new().font_family(ui.clone())]);
    assert_eq!(same.typography.body, base.typography.body);
    assert_eq!(
        same.button.label(ButtonQuery::default()),
        base.button.label(ButtonQuery::default())
    );
    Ok(())
}

#[test]
fn a_typography_slot_is_drawn_in_the_patched_ui_family() -> Result<(), String> {
    let theme = patched([ThemePatch::new().font_family("Patch Sans")]);
    let t = &theme.typography;
    let caption = t.caption.as_ref().ok_or("kde-breeze states a caption")?;
    assert!(!caption.stated.contains(TextStated::FAMILY));
    assert_eq!(&*t.over_body(Some(caption)).family, "Patch Sans");
    Ok(())
}

/// A text that states no family is drawn in the body's: a new UI family
/// clears its baseline offset, which belongs to the old face (S §2.6,
/// `TextStyle::centre_baseline`).
#[test]
fn font_family_clears_the_baseline_offset_of_a_text_in_the_body_family() -> Result<(), String> {
    let base = breeze();
    let theme = patched([ThemePatch::new().font_family("Inter")]);
    let badge = |theme: &ResolvedTheme| theme.badge.label(StatusQuery::default());
    let texts = |theme: &ResolvedTheme| -> Result<[TextStyle; 3], String> {
        let t = &theme.typography;
        Ok([
            t.title1.clone().ok_or("kde-breeze states a first title")?,
            t.caption.clone().ok_or("kde-breeze states a caption")?,
            badge(theme),
        ])
    };
    for (before, after) in texts(&base)?.iter().zip(texts(&theme)?.iter()) {
        assert!(!before.stated.contains(TextStated::FAMILY));
        assert!(before.centre_baseline.is_some());
        assert_eq!(after.centre_baseline, None);
        assert!(before.line_gap.is_some());
        assert_eq!(after.line_gap, None);
    }
    // The same family again keeps it.
    let ui = base.typography.body.family.clone();
    let same = patched([ThemePatch::new().font_family(ui)]);
    assert_eq!(texts(&same)?, texts(&base)?);
    // A new monospace family leaves the texts in the body's family alone.
    let mono = patched([ThemePatch::new().monospace_family("Patch Mono")]);
    assert_eq!(texts(&mono)?, texts(&base)?);
    Ok(())
}

/// A rule's `TextProp::CentreBaseline` belongs to the face it restates: a new UI family drops the
/// breadcrumb's bold label's, which is in the body's family; the same family or a new monospace
/// family keeps it (S §2.6, `TextStyle::centre_baseline`).
#[test]
fn font_family_drops_a_rule_s_restated_baseline_offset() {
    let last = |theme: &ResolvedTheme| theme.breadcrumb.item_label(WidgetState::SELECTED);
    let base = breeze();
    assert!(last(&base).centre_baseline.is_some());
    let theme = patched([ThemePatch::new().font_family("Inter")]);
    assert_eq!(&*last(&theme).family, "Inter");
    assert_eq!(last(&theme).weight, last(&base).weight);
    assert_eq!(last(&theme).centre_baseline, None);
    let ui = base.typography.body.family.clone();
    assert_eq!(
        last(&patched([ThemePatch::new().font_family(ui)])),
        last(&base)
    );
    assert_eq!(
        last(&patched([ThemePatch::new().monospace_family("Patch Mono")])),
        last(&base)
    );
}

/// A text patch's `centre_baseline` is applied after its weight, so a rule may restate the offset a
/// weight clears; a weight alone still clears it.
#[test]
fn a_text_patch_restates_the_baseline_offset_after_its_weight() {
    let rule = |text: TextPatch| {
        ThemePatch::new().button(ButtonRule::new().states(WidgetState::HOVER).label(text))
    };
    let hovered = |theme: &ResolvedTheme| theme.button.label(ButtonQuery::new(WidgetState::HOVER));
    assert!(hovered(&breeze()).centre_baseline.is_some());
    let weight = patched([rule(TextPatch::new().weight(700))]);
    assert_eq!(hovered(&weight).centre_baseline, None);
    let restated = patched([rule(TextPatch::new().weight(700).centre_baseline(4.25))]);
    assert_eq!(hovered(&restated).weight, 700);
    assert_eq!(hovered(&restated).centre_baseline, Some(4.25));
    assert_eq!(hovered(&restated).stated, hovered(&weight).stated);
}

/// A text patch's `line_gap` is applied as its `centre_baseline` is; a rule that restates it loses
/// it where a new family replaces the face it belongs to (`TextStyle::line_gap`).
#[test]
fn a_text_patch_restates_the_line_gap_after_its_weight() {
    let rule = |text: TextPatch| {
        ThemePatch::new().button(ButtonRule::new().states(WidgetState::HOVER).label(text))
    };
    let hovered = |theme: &ResolvedTheme| theme.button.label(ButtonQuery::new(WidgetState::HOVER));
    assert_eq!(
        hovered(&patched([rule(TextPatch::new().weight(700))])).line_gap,
        None
    );
    let restated = rule(TextPatch::new().weight(700).line_gap(-1.0));
    let theme = patched([restated.clone()]);
    assert_eq!(hovered(&theme).line_gap, Some(-1.0));
    let inter = patched([restated, ThemePatch::new().font_family("Inter")]);
    assert_eq!(&*hovered(&inter).family, "Inter");
    assert_eq!(hovered(&inter).line_gap, None);
}

/// `fades` are read at the part's base: a patch built in code whose rule requires a state and
/// states them is refused by `validate`, as a theme file is, and applied anyway it changes no
/// fades, while the rule's other properties apply; a rule that requires none states them.
#[test]
fn a_state_rule_s_fades_are_left_out_where_a_patch_applies() -> Result<(), String> {
    let fade = FlagFade::new(
        WidgetState::HOVER,
        WidgetState::NONE,
        PartStated::FILL,
        crate::style::FadeDrawn::Both,
        Transition {
            duration_ms: 250,
            delay_ms: 0,
            timing: Timing::Linear,
        },
    );
    let fades: Arc<[FlagFade]> = Arc::from([fade]);
    let hover = hover_rule(
        PartPatch::new()
            .fill(Paint::Solid(RED))
            .fades(Some(fades.clone())),
    );
    assert_rejected(
        &hover,
        "widgets.button.rules[0].body.fades",
        "read at the part's base: a rule that requires a state may not state it",
    )?;
    let theme = patched([hover]);
    let at = |theme: &ResolvedTheme, state: WidgetState| theme.button.body(ButtonQuery::new(state));
    assert_eq!(
        at(&theme, WidgetState::HOVER).fades,
        at(&theme, WidgetState::NONE).fades
    );
    assert_eq!(
        at(&theme, WidgetState::NONE).fades,
        at(&breeze(), WidgetState::NONE).fades
    );
    assert_eq!(at(&theme, WidgetState::HOVER).fill, Paint::Solid(RED));
    let base = patched([body(PartPatch::new().fades(Some(fades.clone())))]);
    for state in [WidgetState::NONE, WidgetState::HOVER] {
        assert_eq!(at(&base, state).fades, Some(fades.clone()), "{state:?}");
    }
    Ok(())
}

/// An icon part's `fades` as a part's: a patch built in code whose rule requires a state and
/// states them is refused by `validate`, and applied anyway it leaves the arrow's fades as
/// kde-breeze states them at its base, while the rule's colour applies.
#[test]
fn a_state_rule_s_icon_fades_are_left_out_where_a_patch_applies() -> Result<(), String> {
    let fades: Arc<[FlagFade<IconStated>]> = Arc::from([FlagFade::new(
        WidgetState::FOCUSED,
        WidgetState::NONE,
        IconStated::OPACITY,
        crate::style::FadeDrawn::Both,
        Transition {
            duration_ms: 250,
            delay_ms: 0,
            timing: Timing::Linear,
        },
    )]);
    let hover = ThemePatch::new().input(
        InputRule::new()
            .states(WidgetState::HOVER)
            .step_arrow(IconPatch::new().color(RED).fades(Some(fades))),
    );
    assert_rejected(
        &hover,
        "widgets.input.rules[0].step_arrow.fades",
        "read at the part's base: a rule that requires a state may not state it",
    )?;
    let theme = patched([hover]);
    let arrow = |theme: &ResolvedTheme, state| theme.input.step_arrow(state);
    let stated = arrow(&breeze(), WidgetState::NONE).fades;
    assert!(stated.is_some());
    for state in [WidgetState::NONE, WidgetState::HOVER] {
        assert_eq!(arrow(&theme, state).fades, stated, "{state:?}");
    }
    assert_eq!(arrow(&theme, WidgetState::HOVER).color, RED);
    Ok(())
}

#[test]
fn monospace_family_replaces_only_the_monospace_family() {
    let base = breeze();
    let theme = patched([ThemePatch::new().monospace_family("Patch Mono")]);
    assert_eq!(&*theme.typography.monospace.family, "Patch Mono");
    assert!(
        theme
            .typography
            .monospace
            .stated
            .contains(TextStated::FAMILY)
    );
    assert_eq!(theme.typography.body, base.typography.body);
    assert_eq!(
        theme.button.label(ButtonQuery::default()),
        base.button.label(ButtonQuery::default())
    );
}

#[test]
fn the_body_and_monospace_slots_never_take_each_others_family() {
    let same = ThemePatch::new()
        .font_family("Same Family")
        .monospace_family("Same Family");
    let theme = patched([same.clone()]);
    assert_eq!(&*theme.typography.body.family, "Same Family");
    assert_eq!(&*theme.typography.monospace.family, "Same Family");
    let mono = patched([
        same.clone(),
        ThemePatch::new().monospace_family("Patch Mono"),
    ]);
    assert_eq!(&*mono.typography.monospace.family, "Patch Mono");
    assert_eq!(&*mono.typography.body.family, "Same Family");
    let ui = patched([same.clone(), ThemePatch::new().font_family("Patch Sans")]);
    assert_eq!(&*ui.typography.body.family, "Patch Sans");
    assert_eq!(&*ui.typography.monospace.family, "Same Family");
    let both = patched([
        same,
        ThemePatch::new()
            .font_family("Patch Sans")
            .monospace_family("Patch Mono"),
    ]);
    assert_eq!(&*both.typography.body.family, "Patch Sans");
    assert_eq!(&*both.typography.monospace.family, "Patch Mono");
}

#[test]
fn corner_scale_scales_the_radii_and_nothing_else() -> Result<(), String> {
    let base = breeze();
    let theme = patched([ThemePatch::new().corner_scale(SCALE)]);
    let rest = ButtonQuery::default();
    let (before, after) = (base.button.body(rest), theme.button.body(rest));
    assert!(radius(&before.corners)? > 0.0);
    assert_eq!(after.corners, scaled(before.corners, SCALE)?);
    assert_eq!(after.padding, before.padding);
    assert_eq!(after.stroke, before.stroke);
    // A radius a rule states.
    let hover = ListQuery::new(WidgetState::HOVER);
    let (before, after) = (base.list.highlight(hover), theme.list.highlight(hover));
    assert!(radius(&before.corners)? > 0.0);
    assert_eq!(after.corners, scaled(before.corners, SCALE)?);
    assert_eq!(after.margin, before.margin);
    // A message's fill, stated beside its container.
    let fill = Corners::uniform(2.0);
    let earlier = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().message(MessagePatch::new().fill_corners(fill)));
    let message = patched([earlier, ThemePatch::new().corner_scale(SCALE)]).message;
    assert_eq!(message.fill_corners, Some(scaled(fill, SCALE)?));
    // The window chrome and the layout's radii.
    let window = WindowState::default();
    assert_eq!(
        theme.window.frame(window).corners,
        scaled(base.window.frame(window).corners, SCALE)?
    );
    assert_eq!(
        theme.layout.corner_radius,
        base.layout.corner_radius * SCALE
    );
    assert_eq!(
        theme.layout.corner_radius_lg,
        base.layout.corner_radius_lg * SCALE
    );
    assert_eq!(theme.layout.widget_gap, base.layout.widget_gap);
    Ok(())
}

#[test]
fn spacing_scale_scales_padding_margins_and_gaps() -> Result<(), String> {
    let base = breeze();
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]);
    let rest = ButtonQuery::default();
    let (before, after) = (base.button.body(rest), theme.button.body(rest));
    assert_ne!(before.padding, Edges::ZERO);
    assert_eq!(after.padding, scaled_edges(before.padding));
    assert_eq!(after.corners, before.corners);
    let hover = ListQuery::new(WidgetState::HOVER);
    let (before, after) = (base.list.highlight(hover), theme.list.highlight(hover));
    assert_ne!(before.margin, Edges::ZERO);
    assert_eq!(after.margin, scaled_edges(before.margin));
    assert_eq!(
        theme.button.icon_text_gap,
        base.button.icon_text_gap * SCALE
    );
    assert_eq!(theme.checkbox.label_gap, base.checkbox.label_gap * SCALE);
    assert_eq!(theme.dialog.button_gap, base.dialog.button_gap * SCALE);
    let gap = base
        .layout
        .widget_gap
        .ok_or("kde-breeze states no widget_gap")?;
    assert_eq!(theme.layout.widget_gap, Some(gap * SCALE));
    assert_eq!(theme.layout.corner_radius, base.layout.corner_radius);
    // Not a gap: the scroll bar's least thumb length.
    assert_eq!(
        theme.scrollbar.min_thumb_length,
        base.scrollbar.min_thumb_length
    );
    Ok(())
}

#[test]
fn corner_scale_scales_per_corner_and_concentric_radii() -> Result<(), String> {
    let per_corner = Corners {
        radius: CornerRadius::PerCorner {
            top_left: 1.0,
            top_right: 2.0,
            bottom_right: 3.0,
            bottom_left: 4.0,
        },
        ..Corners::NONE
    };
    let concentric = Corners {
        radius: CornerRadius::Concentric {
            inset: 2.0,
            min_radius: 3.0,
        },
        ..Corners::NONE
    };
    let rules = ThemePatch::new()
        .button(
            ButtonRule::new()
                .states(WidgetState::HOVER)
                .body(PartPatch::new().corners(per_corner)),
        )
        .button(
            ButtonRule::new()
                .states(WidgetState::PRESSED)
                .body(PartPatch::new().corners(concentric)),
        );
    let theme = patched([rules, ThemePatch::new().corner_scale(SCALE)]);
    assert_eq!(
        theme
            .button
            .body(ButtonQuery::new(WidgetState::HOVER))
            .corners,
        Corners {
            radius: CornerRadius::PerCorner {
                top_left: 1.0 * SCALE,
                top_right: 2.0 * SCALE,
                bottom_right: 3.0 * SCALE,
                bottom_left: 4.0 * SCALE,
            },
            ..Corners::NONE
        }
    );
    assert_eq!(
        theme
            .button
            .body(ButtonQuery::new(WidgetState::PRESSED))
            .corners,
        Corners {
            radius: CornerRadius::Concentric {
                inset: 2.0,
                min_radius: 3.0 * SCALE,
            },
            ..Corners::NONE
        }
    );
    Ok(())
}

#[test]
fn scales_reach_a_static_part() -> Result<(), String> {
    let base = breeze();
    let theme = patched([ThemePatch::new().corner_scale(SCALE).spacing_scale(SCALE)]);
    let (before, after) = (&base.tooltip.panel, &theme.tooltip.panel);
    assert_ne!(before.padding, Edges::ZERO);
    assert!(radius(&before.corners)? > 0.0);
    assert_eq!(after.padding, scaled_edges(before.padding));
    assert_eq!(after.corners, scaled(before.corners, SCALE)?);
    Ok(())
}

#[test]
fn spacing_scale_scales_the_separator_margin() {
    // kde-breeze states no margin of its separator: an earlier patch does.
    let margin = 3.0;
    let earlier = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().separator(SeparatorPatch::new().margin(margin)));
    let theme = patched([earlier, ThemePatch::new().spacing_scale(SCALE)]);
    assert_eq!(theme.separator.margin, Some(margin * SCALE));
}

#[test]
fn corner_scale_leaves_the_outward_radius_and_focus_corners_alone() -> Result<(), String> {
    let focus_corners = Corners::uniform(3.0);
    let focus = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(1.0, RED),
        Stroke::None,
        1.0,
        Some(focus_corners),
        None,
    );
    let earlier = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().tab(TabPatch::new().active_outward_corner_radius(5.0)))
        .button(
            ButtonRule::new()
                .states(WidgetState::FOCUSED)
                .body(PartPatch::new().focus(Some(Arc::new(focus)))),
        );
    let theme = patched([earlier, ThemePatch::new().corner_scale(SCALE)]);
    assert_eq!(theme.tab.active_outward_corner_radius, Some(5.0));
    let focused = theme.button.body(ButtonQuery::new(WidgetState::FOCUSED));
    let indicator = focused.focus.ok_or("no focus indicator")?;
    assert_eq!(indicator.corners, Some(focus_corners));
    Ok(())
}

#[test]
fn an_appended_rule_without_required_states_clears_from_state() {
    let base = breeze();
    let hover = ButtonQuery::new(WidgetState::HOVER);
    // kde-breeze's hover rule states the button's outline.
    assert!(
        base.button
            .body(hover)
            .from_state
            .contains(PartStated::STROKE)
    );
    let stroke = Stroke::uniform(1.0, RED);
    let theme =
        patched([ThemePatch::new()
            .button(ButtonRule::new().body(PartPatch::new().stroke(stroke.clone())))]);
    let body = theme.button.body(hover);
    assert_eq!(body.stroke, stroke);
    assert!(!body.from_state.contains(PartStated::STROKE));
}

#[test]
fn scales_leave_widths_and_min_size_alone() {
    let base = breeze();
    let theme = patched([ThemePatch::new().corner_scale(SCALE).spacing_scale(SCALE)]);
    assert_eq!(theme.layout.border_width, base.layout.border_width);
    assert_eq!(theme.layout.border_opacity, base.layout.border_opacity);
    for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
        let query = ButtonQuery::new(state);
        let (before, after) = (base.button.body(query), theme.button.body(query));
        assert_eq!(after.stroke, before.stroke, "{state:?}");
        assert_eq!(after.min_size, before.min_size, "{state:?}");
        assert_eq!(after.max_size, before.max_size, "{state:?}");
    }
    assert!(
        base.button.body(ButtonQuery::default()).min_size[0].is_some(),
        "kde-breeze states the button's least width"
    );
    for state in [WidgetState::NONE, WidgetState::HOVER] {
        let (before, after) = (base.scrollbar.thumb(state), theme.scrollbar.thumb(state));
        assert_eq!(after.min_size, before.min_size, "{state:?}");
        assert_eq!(after.max_size, before.max_size, "{state:?}");
        assert_eq!(after.stroke, before.stroke, "{state:?}");
    }
    assert_eq!(theme.separator.thickness, base.separator.thickness);
    assert_eq!(theme.spinner, base.spinner);
}

#[test]
fn widget_rules_append_rules_patch_static_parts_and_set_metrics() {
    let base = breeze();
    let gap = base.button.icon_text_gap + 1.0;
    let theme = patched([ThemePatch::new()
        .widget_rules(
            WidgetPatchMap::new()
                .button(ButtonPatch::new().icon_text_gap(gap))
                .tooltip(TooltipPatch::new().panel(PartPatch::new().fill(Paint::Solid(RED))))
                .spinner(SpinnerPatch::new().period_ms(500.5)),
        )
        .button(
            ButtonRule::new()
                .states(WidgetState::HOVER)
                .body(PartPatch::new().fill(Paint::Solid(RED))),
        )]);
    let hover = ButtonQuery::new(WidgetState::HOVER);
    assert_ne!(base.button.body(hover).fill, Paint::Solid(RED));
    assert_eq!(theme.button.body(hover).fill, Paint::Solid(RED));
    assert_eq!(
        theme.button.body(hover).stroke,
        base.button.body(hover).stroke
    );
    // A rule that states nothing of a part appends nothing to it.
    assert_eq!(theme.button.label(hover), base.button.label(hover));
    // The preset's exclusive group still decides: pressed wins over hover.
    let pressed = ButtonQuery::new(WidgetState::PRESSED | WidgetState::HOVER);
    assert_eq!(theme.button.body(pressed), base.button.body(pressed));
    let rest = ButtonQuery::default();
    assert_eq!(theme.button.body(rest), base.button.body(rest));
    assert_eq!(theme.button.icon_text_gap, gap);
    assert_eq!(theme.tooltip.panel.fill, Paint::Solid(RED));
    assert!(theme.tooltip.panel.stated.contains(PartStated::FILL));
    assert_eq!(theme.tooltip.text, base.tooltip.text);
    assert_eq!(theme.spinner.period_ms, Some(500.5));
    assert_eq!(theme.spinner.diameter, base.spinner.diameter);
    assert_eq!(theme.checkbox, base.checkbox);
    assert!(theme.dead_rules().iter().all(|(_, dead)| dead.is_empty()));
}

/// KDE spec §2.6: `checkbox.container` and `radio.container` take a rule's
/// padding as every part does, and the spacing scale scales it.
#[test]
fn a_patch_sets_the_check_box_s_and_the_radio_button_s_container() {
    let base = breeze();
    let padding = Edges::new(1.0, 2.0, 3.0, 4.0);
    let rest = StyleQuery::new(WidgetState::NONE);
    let theme = patched([ThemePatch::new()
        .checkbox(CheckboxRule::new().container(PartPatch::new().padding(padding)))
        .radio(RadioRule::new().container(PartPatch::new().padding(padding)))]);
    assert_eq!(theme.checkbox.container(rest).padding, padding);
    assert_eq!(theme.radio.container(rest).padding, padding);
    assert_eq!(
        theme.checkbox.container(rest).min_size,
        base.checkbox.container(rest).min_size
    );
    assert_eq!(
        theme.checkbox.indicator(rest),
        base.checkbox.indicator(rest)
    );
    assert_eq!(theme.radio.label(rest), base.radio.label(rest));
    let scaled = patched([ThemePatch::new().spacing_scale(SCALE)]);
    assert_eq!(
        scaled.checkbox.container(rest).padding,
        scaled_edges(base.checkbox.container(rest).padding)
    );
    assert_eq!(
        scaled.radio.container(rest).padding,
        scaled_edges(base.radio.container(rest).padding)
    );
}

#[test]
fn a_switch_patch_sets_the_label_side_and_stretch() {
    let base = breeze();
    let theme = patched([ThemePatch::new().widget_rules(
        WidgetPatchMap::new().switch(
            SwitchPatch::new()
                .label_side(LabelSide::Leading)
                .label_gap_stretches(true),
        ),
    )]);
    assert_eq!(theme.switch.label_side, Some(LabelSide::Leading));
    assert_eq!(theme.switch.label_gap_stretches, Some(true));
    assert_eq!(theme.switch.label_gap, base.switch.label_gap);
    assert_eq!(
        theme.switch.show_state_glyphs,
        base.switch.show_state_glyphs
    );
    assert_eq!(theme.switch.disabled_opacity, base.switch.disabled_opacity);
    let rest: StyleQuery = StyleQuery::default();
    assert_eq!(theme.switch.parts(rest), base.switch.parts(rest));
}

#[test]
fn custom_tokens_are_merged() {
    let theme = patched([
        ThemePatch::new()
            .custom_color("gutter", RED)
            .custom_metric("rail", 3.0),
        ThemePatch::new()
            .custom_color("gutter", GREEN)
            .custom_color("ruler", BLUE),
    ]);
    assert_eq!(theme.custom_colors.get("gutter"), Some(&GREEN));
    assert_eq!(theme.custom_colors.get("ruler"), Some(&BLUE));
    assert_eq!(theme.custom_metrics.get("rail"), Some(&3.0));
    assert_eq!(theme.custom_colors.len(), 2);
}

#[test]
fn patches_apply_in_the_order_given() -> Result<(), String> {
    let red = {
        let mut colors = ColorPatch::new();
        colors.window.background = Some(RED);
        ThemePatch::new().color_overrides(colors)
    };
    let green = {
        let mut colors = ColorPatch::new();
        colors.window.background = Some(GREEN);
        ThemePatch::new().color_overrides(colors)
    };
    assert_eq!(
        patched([red.clone(), green.clone()])
            .colors
            .window
            .background,
        Some(GREEN)
    );
    assert_eq!(patched([green, red]).colors.window.background, Some(RED));
    // A patch's scales leave the rules it appends as written; a later
    // patch's scales reach them.
    let hover = ButtonQuery::new(WidgetState::HOVER);
    let corners = Corners::uniform(3.0);
    let rule = hover_rule(PartPatch::new().corners(corners));
    let same = patched([rule.clone().corner_scale(SCALE)]);
    assert_eq!(same.button.body(hover).corners, corners);
    let later = patched([rule, ThemePatch::new().corner_scale(SCALE)]);
    assert_eq!(later.button.body(hover).corners, scaled(corners, SCALE)?);
    Ok(())
}

#[test]
fn apply_patch_in_a_transform_is_with_patch() {
    let patch = ThemePatch::new()
        .corner_scale(SCALE)
        .font_family("Patch Sans")
        .custom_color("gutter", RED);
    let with_patch = patched([patch.clone()]);
    let in_transform = Theme::preset(Preset::KdeBreeze)
        .with_transform(move |theme| theme.apply_patch(&patch))
        .resolve_current();
    assert_eq!(with_patch, in_transform);
    // The patches come before the transforms.
    let mut colors = ColorPatch::new();
    colors.window.background = Some(RED);
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_transform(|theme| theme.colors.window.background = Some(BLUE))
        .with_patch(ThemePatch::new().color_overrides(colors));
    assert_eq!(theme.resolve_current().colors.window.background, Some(BLUE));
    assert!(format!("{theme:?}").contains("patches: ["));
}

#[test]
fn the_spacing_scale_scales_the_new_lengths_but_not_a_negative_padding() {
    let padding = Edges::new(1.0, 2.0, 3.0, 4.0);
    let line = Edges::new(-1.0, 2.0, -1.0, 4.0);
    let stated = ThemePatch::new()
        .widget_rules(
            WidgetPatchMap::new()
                .dialog(
                    DialogPatch::new()
                        .header_padding(padding)
                        .footer_padding(padding),
                )
                .combo_box(
                    ComboBoxPatch::new()
                        .row_padding(padding)
                        .first_row_padding(padding),
                )
                .menu(MenuPatch::new().check_column([20.0, 4.0]))
                .toolbar(ToolbarPatch::new().button_label_spaces(2.0)),
        )
        .combo_box(ComboBoxRule::new().list(PartPatch::new().padding(line)))
        .button(ButtonRule::new().body(PartPatch::new().margin(padding)));
    let theme = patched([stated, ThemePatch::new().spacing_scale(SCALE)]);
    // A count of spaces, not a length: not scaled.
    assert_eq!(theme.toolbar.button_label_spaces, Some(2.0));
    assert_eq!(
        theme
            .button
            .body(ButtonQuery::new(WidgetState::NONE))
            .margin,
        scaled_edges(padding)
    );
    assert_eq!(theme.dialog.header_padding, Some(scaled_edges(padding)));
    assert_eq!(theme.dialog.footer_padding, Some(scaled_edges(padding)));
    assert_eq!(theme.combo_box.row_padding, Some(scaled_edges(padding)));
    assert_eq!(
        theme.combo_box.first_row_padding,
        Some(scaled_edges(padding))
    );
    assert_eq!(theme.menu.check_column, Some([20.0 * SCALE, 4.0 * SCALE]));
    assert_eq!(
        theme
            .combo_box
            .list(StyleQuery::new(WidgetState::NONE))
            .padding,
        Edges::new(-1.0, 2.0 * SCALE, -1.0, 4.0 * SCALE)
    );
}

/// Review 78, MINOR 4: the spacing scale scales the window's frame borders as it scales the
/// outermost caption item's margin, which holds the side border (K1134: b + 2s).
#[test]
fn the_spacing_scale_scales_the_frame_borders_with_the_caption_margin() {
    use crate::window::CaptionButtonKind;
    let normal = crate::SystemOverrides {
        kde_decoration_border_size_auto: Some(false),
        kde_decoration_border_size: Some(std::sync::Arc::from("Normal")),
        ..crate::SystemOverrides::default()
    };
    let of = |scaled: bool| {
        let theme = Theme::preset(Preset::KdeBreeze).with_system_overrides(normal.clone());
        let theme = if scaled {
            theme.with_patch(ThemePatch::new().spacing_scale(SCALE))
        } else {
            theme
        };
        let window = theme.resolve_current().window;
        let close = window
            .caption_button(CaptionButtonKind::Close, WidgetState::NONE)
            .margin;
        (window.frame_borders, close)
    };
    let (borders, close) = of(false);
    assert_eq!(borders, Some(Edges::new(0.0, 4.0, 4.0, 4.0)));
    assert_eq!(close.right, 8.0);
    let (borders, close) = of(true);
    assert_eq!(borders, Some(scaled_edges(Edges::new(0.0, 4.0, 4.0, 4.0))));
    assert_eq!(close.right, 8.0 * SCALE);
}

/// The spacing scale scales kde-breeze's gaps of probe Q37 (the status bar's items K811, the
/// menu's shortcut K816, the dialog's title K833), the menu's trailing padding without shortcuts
/// (K873, K902), the menu's width columns (K900: each an icon's or an indicator's size and the
/// spacing beside it, scaled as `check_column`) and a stated switch thumb's inset, and leaves the
/// menu's place under its title and the grid's width, which are no spacing.
#[test]
fn the_spacing_scale_scales_q37_s_gaps_but_not_the_menu_s_place_or_the_grid() {
    let unscaled = breeze();
    assert_eq!(unscaled.status_bar.item_gap, Some(6.0));
    assert_eq!(unscaled.menu.shortcut_gap, Some(3.0));
    assert_eq!(unscaled.menu.trailing_padding_without_shortcuts, Some(14.0));
    assert_eq!(unscaled.menu.width_columns, Some([22.0, 22.0]));
    assert_eq!(unscaled.dialog.title_close_gap, Some(4.0));
    let stated = ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .switch(SwitchPatch::new().thumb_inset(2.0))
            .menu_bar(MenuBarPatch::new().menu_offset([3.0, -1.0])),
    );
    let theme = patched([stated, ThemePatch::new().spacing_scale(SCALE)]);
    assert_eq!(theme.status_bar.item_gap, Some(6.0 * SCALE));
    assert_eq!(theme.menu.shortcut_gap, Some(3.0 * SCALE));
    assert_eq!(
        theme.menu.trailing_padding_without_shortcuts,
        Some(14.0 * SCALE)
    );
    assert_eq!(theme.menu.width_columns, Some([22.0 * SCALE, 22.0 * SCALE]));
    assert_eq!(theme.dialog.title_close_gap, Some(4.0 * SCALE));
    assert_eq!(theme.switch.thumb_inset, Some(2.0 * SCALE));
    assert_eq!(theme.menu_bar.menu_offset, Some([3.0, -1.0]));
    assert_eq!(unscaled.list.grid_width, Some(1.0));
    assert_eq!(theme.list.grid_width, Some(1.0));
}

/// A patch states the mnemonics' line mode over the preset's, and a
/// patch that states none keeps it.
#[test]
fn a_patch_states_the_mnemonics_line() {
    use crate::typography::MnemonicUnderline;
    assert_eq!(
        breeze().typography.mnemonic_underline,
        Some(MnemonicUnderline::WhileAltHeld)
    );
    for mode in [MnemonicUnderline::Always, MnemonicUnderline::Never] {
        let theme = patched([ThemePatch::new().mnemonic_underline(mode)]);
        assert_eq!(theme.typography.mnemonic_underline, Some(mode), "{mode:?}");
    }
    assert_eq!(
        patched([ThemePatch::new()]).typography.mnemonic_underline,
        Some(MnemonicUnderline::WhileAltHeld)
    );
}

/// `layout.popup_placement`: kde-breeze states it (K558, K559), a preset that states none takes
/// it from a patch, and a patch that states nothing leaves it.
#[test]
fn a_patch_states_the_popup_placement() {
    assert_eq!(
        patched([]).layout.popup_placement,
        Some(PopupPlacement::GlobalRounded)
    );
    let adwaita = |patch: ThemePatch| {
        Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve_current()
            .layout
            .popup_placement
    };
    for &preset in Preset::ALL {
        if preset != Preset::KdeBreeze {
            let theme = Theme::preset(preset).resolve_current();
            assert_eq!(theme.layout.popup_placement, None, "{preset:?}");
        }
    }
    assert_eq!(adwaita(ThemePatch::new()), None);
    assert_eq!(
        adwaita(
            ThemePatch::new()
                .layout(LayoutPatch::new().popup_placement(PopupPlacement::GlobalRounded))
        ),
        Some(PopupPlacement::GlobalRounded)
    );
}

/// `layout.context_menu_dismissal`: kde-breeze (K705, K706), adwaita (gnome.md E34), the macOS
/// presets (F2I-7.1) and windows-11 (W-148) state it, every other preset states none and takes it
/// from a patch, and a patch that states nothing leaves it.
#[test]
fn a_patch_states_the_context_menu_dismissal() {
    assert_eq!(
        patched([]).layout.context_menu_dismissal,
        Some(ContextMenuDismissal::OutsidePressConsumed)
    );
    for &preset in Preset::ALL {
        if matches!(preset, Preset::Ios13 | Preset::Material3) {
            let theme = Theme::preset(preset).resolve_current();
            assert_eq!(theme.layout.context_menu_dismissal, None, "{preset:?}");
            let patched = Theme::preset(preset)
                .with_patch(
                    ThemePatch::new().layout(
                        LayoutPatch::new()
                            .context_menu_dismissal(ContextMenuDismissal::OutsidePressConsumed),
                    ),
                )
                .resolve_current();
            assert_eq!(
                patched.layout.context_menu_dismissal,
                Some(ContextMenuDismissal::OutsidePressConsumed),
                "{preset:?}"
            );
        }
    }
    assert_eq!(
        patched([ThemePatch::new().layout(LayoutPatch::new())])
            .layout
            .context_menu_dismissal,
        Some(ContextMenuDismissal::OutsidePressConsumed)
    );
}

/// `layout.overlay_dialog_placement`: kde-breeze states it (K412, K269 (3)), a preset that
/// states none takes it from a patch, and a patch that states nothing leaves it.
#[test]
fn a_patch_states_the_overlay_dialog_placement() {
    assert_eq!(
        patched([]).layout.overlay_dialog_placement,
        Some(OverlayDialogPlacement::RoundedHalfUp)
    );
    let adwaita = |patch: ThemePatch| {
        Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve_current()
            .layout
            .overlay_dialog_placement
    };
    for &preset in Preset::ALL {
        if preset != Preset::KdeBreeze {
            let theme = Theme::preset(preset).resolve_current();
            assert_eq!(theme.layout.overlay_dialog_placement, None, "{preset:?}");
        }
    }
    assert_eq!(adwaita(ThemePatch::new()), None);
    assert_eq!(
        adwaita(ThemePatch::new().layout(
            LayoutPatch::new().overlay_dialog_placement(OverlayDialogPlacement::RoundedHalfUp)
        )),
        Some(OverlayDialogPlacement::RoundedHalfUp)
    );
}

/// `layout.raster_rule`: kde-breeze states it (K215, K448, K389, K393 to K398, K252), every
/// other preset states none, a preset that states none takes it from a patch, and a patch that
/// states nothing, or a stroke's width alone, leaves it.
#[test]
fn a_patch_states_the_raster_rule() {
    assert_eq!(patched([]).layout.raster_rule, Some(RasterRule::QtRaster));
    for &preset in Preset::ALL {
        if preset != Preset::KdeBreeze {
            let theme = Theme::preset(preset).resolve_current();
            assert_eq!(theme.layout.raster_rule, None, "{preset:?}");
        }
    }
    let adwaita = |patch: ThemePatch| {
        Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve_current()
            .layout
            .raster_rule
    };
    assert_eq!(adwaita(ThemePatch::new()), None);
    assert_eq!(adwaita(ThemePatch::new().layout(LayoutPatch::new())), None);
    assert_eq!(
        adwaita(
            ThemePatch::new().widget_rules(
                WidgetPatchMap::new().separator(SeparatorPatch::new().thickness(0.5))
            )
        ),
        None
    );
    assert_eq!(
        adwaita(ThemePatch::new().layout(LayoutPatch::new().raster_rule(RasterRule::QtRaster))),
        Some(RasterRule::QtRaster)
    );
}

/// `calendar.table_placement`: kde-breeze states it (K269 (1), K334 (1), K356, K357, K383 to
/// K387, K484 to K487), every other preset states none, a preset that states none takes it from a
/// patch, and a patch that states nothing, or the calendar's colours alone, leaves it.
#[test]
fn a_patch_states_the_calendar_table_placement() {
    use crate::widgets::DateTablePlacement;
    assert_eq!(
        patched([]).calendar.table_placement,
        Some(DateTablePlacement::KDateTable)
    );
    for &preset in Preset::ALL {
        if preset != Preset::KdeBreeze {
            let theme = Theme::preset(preset).resolve_current();
            assert_eq!(theme.calendar.table_placement, None, "{preset:?}");
        }
    }
    let adwaita = |patch: ThemePatch| {
        Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve_current()
            .calendar
            .table_placement
    };
    assert_eq!(adwaita(ThemePatch::new()), None);
    assert_eq!(
        adwaita(
            ThemePatch::new()
                .widget_rules(WidgetPatchMap::new().calendar(CalendarPatch::new().holiday(RED)))
        ),
        None
    );
    assert_eq!(
        adwaita(
            ThemePatch::new()
                .widget_rules(WidgetPatchMap::new().calendar(
                    CalendarPatch::new().table_placement(DateTablePlacement::KDateTable)
                ))
        ),
        Some(DateTablePlacement::KDateTable)
    );
}

/// `typography.mnemonic_line`: kde-breeze states it (K667 to K673), every other preset states
/// none, a preset that states none takes it from a patch, and a patch that states nothing, or
/// the mnemonics' mode alone, leaves it.
#[test]
fn a_patch_states_the_mnemonic_line() {
    use crate::typography::{MnemonicLinePlacement, MnemonicUnderline};
    assert_eq!(
        patched([]).typography.mnemonic_line,
        Some(MnemonicLinePlacement::QtBand)
    );
    for &preset in Preset::ALL {
        if preset != Preset::KdeBreeze {
            let theme = Theme::preset(preset).resolve_current();
            assert_eq!(theme.typography.mnemonic_line, None, "{preset:?}");
        }
    }
    let windows = |patch: ThemePatch| {
        Theme::preset(Preset::Windows11)
            .with_patch(patch)
            .resolve_current()
            .typography
            .mnemonic_line
    };
    assert_eq!(windows(ThemePatch::new()), None);
    assert_eq!(
        windows(ThemePatch::new().mnemonic_underline(MnemonicUnderline::WhileAltHeld)),
        None
    );
    assert_eq!(
        windows(ThemePatch::new().mnemonic_line(MnemonicLinePlacement::QtBand)),
        Some(MnemonicLinePlacement::QtBand)
    );
}

/// `typography.text_metrics`: kde-breeze states it (K251, K257, K258), every other preset
/// states none, a preset that states none takes it from a patch, and a patch that states
/// nothing, a combo box's text end room or a tool button's label spaces alone leaves it.
#[test]
fn a_patch_states_the_text_metrics() {
    assert_eq!(
        patched([]).typography.text_metrics,
        Some(TextMetrics::QtFontMetrics)
    );
    for &preset in Preset::ALL {
        if preset != Preset::KdeBreeze {
            let theme = Theme::preset(preset).resolve_current();
            assert_eq!(theme.typography.text_metrics, None, "{preset:?}");
        }
    }
    let windows = |patch: ThemePatch| {
        Theme::preset(Preset::Windows11)
            .with_patch(patch)
            .resolve_current()
            .typography
            .text_metrics
    };
    assert_eq!(windows(ThemePatch::new()), None);
    assert_eq!(
        windows(
            ThemePatch::new().widget_rules(
                WidgetPatchMap::new()
                    .combo_box(ComboBoxPatch::new().text_end_room(38.0))
                    .toolbar(ToolbarPatch::new().button_label_spaces(2.0))
            )
        ),
        None
    );
    assert_eq!(
        windows(ThemePatch::new().text_metrics(TextMetrics::QtFontMetrics)),
        Some(TextMetrics::QtFontMetrics)
    );
}

/// `dialog.title_placement`: kde-breeze states it (K269 (4), K334 (4)), every other preset
/// states none, a preset that states none takes it from a patch, and a patch that states nothing
/// leaves it.
#[test]
fn a_patch_states_the_dialog_title_placement() {
    use crate::layout::DialogTitlePlacement;
    assert_eq!(
        patched([]).dialog.title_placement,
        Some(DialogTitlePlacement::RoundedHalfUp)
    );
    for &preset in Preset::ALL {
        if preset != Preset::KdeBreeze {
            let theme = Theme::preset(preset).resolve_current();
            assert_eq!(theme.dialog.title_placement, None, "{preset:?}");
        }
    }
    let adwaita = |patch: ThemePatch| {
        Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve_current()
            .dialog
            .title_placement
    };
    assert_eq!(adwaita(ThemePatch::new()), None);
    assert_eq!(
        adwaita(
            ThemePatch::new().widget_rules(
                WidgetPatchMap::new().dialog(
                    DialogPatch::new().title_placement(DialogTitlePlacement::RoundedHalfUp)
                ),
            )
        ),
        Some(DialogTitlePlacement::RoundedHalfUp)
    );
}

/// A test that a datum is stated by kde-breeze, by no other preset but those `also` names, each
/// with its value, by a patch over a preset that states none (ios-13), and not by an empty patch or
/// by `$other`, a neighbouring field alone.
macro_rules! a_patch_states {
    ($(#[$doc:meta])* $name:ident: $($field:ident).+ = $value:expr; $other:expr; $stating:expr) => {
        a_patch_states! {
            $(#[$doc])*
            $name: $($field).+ = $value; $other; $stating; also: []
        }
    };
    (
        $(#[$doc:meta])* $name:ident: $($field:ident).+ = $value:expr; $other:expr; $stating:expr;
        also: [$($preset:ident => $also:expr),* $(,)?]
    ) => {
        $(#[$doc])*
        #[test]
        fn $name() {
            assert_eq!(patched([]).$($field).+, Some($value));
            for &preset in Preset::ALL {
                let want = match preset {
                    Preset::KdeBreeze => Some($value),
                    $(Preset::$preset => Some($also),)*
                    _ => None,
                };
                let theme = Theme::preset(preset).resolve_current();
                assert_eq!(theme.$($field).+, want, "{preset:?}");
            }
            let ios = |patch: ThemePatch| {
                Theme::preset(Preset::Ios13)
                    .with_patch(patch)
                    .resolve_current()
                    .$($field).+
            };
            assert_eq!(ios(ThemePatch::new()), None);
            assert_eq!(ios($other), None);
            assert_eq!(ios($stating), Some($value));
        }
    };
}

/// The widgets' patches of a test below: `ThemePatch::new().widget_rules(..)`.
fn widgets(map: WidgetPatchMap) -> ThemePatch {
    ThemePatch::new().widget_rules(map)
}

a_patch_states! {
    /// `list.interaction` (K267 to K569; Windows 11's E35 to E44): a view's stripes alone state no
    /// model.
    a_patch_states_the_list_interaction:
    list.interaction = crate::ListInteraction::QtItemView;
    widgets(WidgetPatchMap::new().list(ListPatch::new().alternate_rows(true)));
    widgets(WidgetPatchMap::new().list(
        ListPatch::new().interaction(crate::ListInteraction::QtItemView),
    ));
    also: [
        Windows11 => crate::ListInteraction::WinUiListView,
        // gnome.md E35
        Adwaita => crate::ListInteraction::GtkListBox,
        // macos-rows.md F2I-3.1
        MacosMonterey => crate::ListInteraction::NsTableView,
        MacosTahoe => crate::ListInteraction::NsTableView,
        MacosGoldenGate => crate::ListInteraction::NsTableView,
    ]
}

a_patch_states! {
    /// `sidebar.interaction` (K278, K301, K360; Windows 11's E45 to E49): a sidebar's width alone
    /// states no model.
    a_patch_states_the_sidebar_interaction:
    sidebar.interaction = crate::SidebarInteraction::KPageView;
    widgets(WidgetPatchMap::new().sidebar(SidebarPatch::new().width(SidebarWidth::Fixed(200.0))));
    widgets(WidgetPatchMap::new().sidebar(
        SidebarPatch::new().interaction(crate::SidebarInteraction::KPageView),
    ));
    also: [
        Windows11 => crate::SidebarInteraction::WinUiNavigationView,
        // gnome.md E35
        Adwaita => crate::SidebarInteraction::GtkListBox,
        // macos-rows.md F2I-3.1
        MacosMonterey => crate::SidebarInteraction::NsOutlineView,
        MacosTahoe => crate::SidebarInteraction::NsOutlineView,
        MacosGoldenGate => crate::SidebarInteraction::NsOutlineView,
    ]
}

a_patch_states! {
    /// `menu.interaction` (K555 to K578, K629 to K636, K642; Windows 11's E50 to E55): a label
    /// inset alone states no model.
    a_patch_states_the_menu_interaction:
    menu.interaction = crate::MenuInteraction::QMenu;
    widgets(WidgetPatchMap::new().menu(MenuPatch::new().label_inset(4.0)));
    widgets(WidgetPatchMap::new().menu(MenuPatch::new().interaction(crate::MenuInteraction::QMenu)));
    also: [
        Windows11 => crate::MenuInteraction::WinUiMenuFlyout,
        // gnome.md E35
        Adwaita => crate::MenuInteraction::GtkPopoverMenu,
        // macos-rows.md F2I-11.1
        MacosMonterey => crate::MenuInteraction::NsMenu,
        MacosTahoe => crate::MenuInteraction::NsMenu,
        MacosGoldenGate => crate::MenuInteraction::NsMenu,
    ]
}

a_patch_states! {
    /// `combo_box.interaction` (K185, K132; Windows 11's E56 to E61): a row limit alone states no
    /// model.
    a_patch_states_the_combo_box_interaction:
    combo_box.interaction = crate::ComboBoxInteraction::QComboBox;
    widgets(WidgetPatchMap::new().combo_box(ComboBoxPatch::new().max_rows(5)));
    widgets(WidgetPatchMap::new().combo_box(
        ComboBoxPatch::new().interaction(crate::ComboBoxInteraction::QComboBox),
    ));
    also: [
        Windows11 => crate::ComboBoxInteraction::WinUiComboBox,
        // gnome.md E35
        Adwaita => crate::ComboBoxInteraction::GtkDropDown,
        // macos-rows.md F2I-5.1
        MacosMonterey => crate::ComboBoxInteraction::NsPopUpButton,
        MacosTahoe => crate::ComboBoxInteraction::NsPopUpButton,
        MacosGoldenGate => crate::ComboBoxInteraction::NsPopUpButton,
    ]
}

a_patch_states! {
    /// `input.interaction` (K264, K270, K243, K246; Windows 11's E62 to E65, E67): a number
    /// field's wheel alone states no model.
    a_patch_states_the_input_interaction:
    input.interaction = crate::InputInteraction::QLineEdit;
    widgets(WidgetPatchMap::new().input(InputPatch::new().wheel_steps(true)));
    widgets(WidgetPatchMap::new().input(
        InputPatch::new().interaction(crate::InputInteraction::QLineEdit),
    ));
    also: [
        Windows11 => crate::InputInteraction::WinUiTextBox,
        // gnome.md E35
        Adwaita => crate::InputInteraction::GtkEntry,
        // macos-rows.md F2I-1.1
        MacosMonterey => crate::InputInteraction::NsTextField,
        MacosTahoe => crate::InputInteraction::NsTextField,
        MacosGoldenGate => crate::InputInteraction::NsTextField,
    ]
}

a_patch_states! {
    /// `combo_box.edit_list_as_plain` (K909): the list's Enter alone states no place.
    a_patch_states_the_combo_box_edit_list_as_plain:
    combo_box.edit_list_as_plain = true;
    widgets(WidgetPatchMap::new().combo_box(ComboBoxPatch::new().list_enter_reaches_parent(true)));
    widgets(WidgetPatchMap::new().combo_box(ComboBoxPatch::new().edit_list_as_plain(true)))
}

a_patch_states! {
    /// `radio.dot_reveal` (K179, K53): a hover line over the circle alone states no reveal.
    a_patch_states_the_radio_dot_reveal:
    radio.dot_reveal = crate::DotReveal::BreezeGrow;
    widgets(WidgetPatchMap::new().radio(RadioPatch::new().hover_line_over(true)));
    widgets(WidgetPatchMap::new().radio(RadioPatch::new().dot_reveal(crate::DotReveal::BreezeGrow)))
}

a_patch_states! {
    /// `switch.slide_fill` (K190, K337): a thumb's inset alone states no fill.
    a_patch_states_the_switch_slide_fill:
    switch.slide_fill = crate::SlideFill::BreezeTrack;
    widgets(WidgetPatchMap::new().switch(SwitchPatch::new().thumb_inset(0.0)));
    widgets(WidgetPatchMap::new().switch(
        SwitchPatch::new().slide_fill(crate::SlideFill::BreezeTrack),
    ))
}

a_patch_states! {
    /// `button.interaction` (K177, K234, K166, K205, K731): an even label box alone states no
    /// model.
    a_patch_states_the_button_interaction:
    button.interaction = crate::ButtonInteraction::QAbstractButton;
    widgets(WidgetPatchMap::new().button(ButtonPatch::new().even_label_box(true)));
    widgets(WidgetPatchMap::new().button(
        ButtonPatch::new().interaction(crate::ButtonInteraction::QAbstractButton),
    ));
    also: [
        // gnome-rows.md GN-89.25, GN-89.26
        Adwaita => crate::ButtonInteraction::GtkButton,
        // windows.md E144
        Windows11 => crate::ButtonInteraction::WinUiButton,
        // macos-rows.md F2F-2.1
        MacosMonterey => crate::ButtonInteraction::NsButton,
        MacosTahoe => crate::ButtonInteraction::NsButton,
        MacosGoldenGate => crate::ButtonInteraction::NsButton,
    ]
}

a_patch_states! {
    /// `dialog.interaction` (K377, K234, K189): kde-breeze's is Kirigami's; a stacking button
    /// row alone states no model.
    a_patch_states_the_dialog_interaction:
    dialog.interaction = crate::DialogInteraction::KirigamiDialog;
    widgets(WidgetPatchMap::new().dialog(DialogPatch::new().button_row_stacks(false)));
    widgets(WidgetPatchMap::new().dialog(
        DialogPatch::new().interaction(crate::DialogInteraction::KirigamiDialog),
    ))
}

/// `dialog.interaction` `QDialog` (K234, K584 to K586, K932 to K934) is stated by a patch alone,
/// in place of kde-breeze's Kirigami rule too.
#[test]
fn a_patch_states_the_qdialog_interaction() {
    let stating = || {
        widgets(
            WidgetPatchMap::new()
                .dialog(DialogPatch::new().interaction(crate::DialogInteraction::QDialog)),
        )
    };
    assert_eq!(
        patched([stating()]).dialog.interaction,
        Some(crate::DialogInteraction::QDialog)
    );
    let adwaita = Theme::preset(Preset::Adwaita)
        .with_patch(stating())
        .resolve_current();
    assert_eq!(
        adwaita.dialog.interaction,
        Some(crate::DialogInteraction::QDialog)
    );
}

a_patch_states! {
    /// `calendar.interaction` (K235, K272, K330): the popup's date actions alone state no
    /// model.
    a_patch_states_the_calendar_interaction:
    calendar.interaction = crate::CalendarInteraction::KDatePicker;
    widgets(WidgetPatchMap::new().calendar(CalendarPatch::new().popup_date_actions(true)));
    widgets(WidgetPatchMap::new().calendar(
        CalendarPatch::new().interaction(crate::CalendarInteraction::KDatePicker),
    ))
}

a_patch_states! {
    /// `tooltip.dismissal` (K98): a tooltip that glides alone states no dismissal.
    a_patch_states_the_tooltip_dismissal:
    tooltip.dismissal = crate::TooltipDismissal::QToolTip;
    widgets(WidgetPatchMap::new().tooltip(TooltipPatch::new().glides(false)));
    widgets(WidgetPatchMap::new().tooltip(
        TooltipPatch::new().dismissal(crate::TooltipDismissal::QToolTip),
    ));
    also: [
        // windows-rows.md W-125, W-126
        Windows11 => crate::TooltipDismissal::WinUiToolTip,
        // gnome-rows.md GN-92.19 to GN-92.21
        Adwaita => crate::TooltipDismissal::GtkTooltip,
    ]
}

a_patch_states! {
    /// `timings.tooltip_reshow_from` (K98, K931): the next tooltip's delay alone states no start.
    a_patch_states_where_the_reshow_window_starts:
    timings.tooltip_reshow_from = crate::TooltipReshowFrom::Shown;
    ThemePatch::new().timings(TimingsPatch::new().tooltip_reshow_delay_ms(20));
    ThemePatch::new().timings(
        TimingsPatch::new().tooltip_reshow_from(crate::TooltipReshowFrom::Shown),
    );
    also: [
        // windows.md W-17
        Windows11 => crate::TooltipReshowFrom::Closed,
        // gnome-rows.md GN-92.12
        Adwaita => crate::TooltipReshowFrom::Closed,
    ]
}

a_patch_states! {
    /// `dialog.area_line_placement` (K136): the line alone states no place.
    a_patch_states_which_lines_a_dialog_draws:
    dialog.area_line_placement = crate::DialogAreaLinePlacement::HeaderAndFooter;
    widgets(WidgetPatchMap::new().dialog(
        DialogPatch::new().area_line(Stroke::uniform(1.0, Color::BLACK)),
    ));
    widgets(WidgetPatchMap::new().dialog(
        DialogPatch::new().area_line_placement(crate::DialogAreaLinePlacement::HeaderAndFooter),
    ));
    also: [
        // windows-rows.md W-16, W-39
        Windows11 => crate::DialogAreaLinePlacement::FooterAlways,
        // gnome-rows.md GN-92.11
        Adwaita => crate::DialogAreaLinePlacement::FooterOverMore,
    ]
}

/// `tab.interaction` (K231, K164; GN-81): kde-breeze states `QTabBar` and adwaita `GtkNotebook`,
/// no other preset one; on Windows 11 a gap between the tabs alone states no model.
#[test]
fn a_patch_states_the_tab_interaction() {
    use crate::TabInteraction::{GtkNotebook, QTabBar};
    assert_eq!(patched([]).tab.interaction, Some(QTabBar));
    for &preset in Preset::ALL {
        let want = match preset {
            Preset::KdeBreeze => Some(QTabBar),
            Preset::Adwaita => Some(GtkNotebook),
            _ => None,
        };
        let theme = Theme::preset(preset).resolve_current();
        assert_eq!(theme.tab.interaction, want, "{preset:?}");
    }
    let windows = |patch: ThemePatch| {
        Theme::preset(Preset::Windows11)
            .with_patch(patch)
            .resolve_current()
            .tab
            .interaction
    };
    assert_eq!(windows(ThemePatch::new()), None);
    assert_eq!(
        windows(widgets(
            WidgetPatchMap::new().tab(TabPatch::new().item_gap(2.0))
        )),
        None
    );
    assert_eq!(
        windows(widgets(
            WidgetPatchMap::new().tab(TabPatch::new().interaction(QTabBar))
        )),
        Some(QTabBar)
    );
}

a_patch_states! {
    /// `scrollbar.interaction` (K299, K345, K212, K206, K238): an idle line weight alone states
    /// no model.
    a_patch_states_the_scrollbar_interaction:
    scrollbar.interaction = crate::ScrollbarInteraction::QScrollBar;
    widgets(WidgetPatchMap::new().scrollbar(ScrollbarPatch::new().idle_line_weight(0.5)));
    widgets(WidgetPatchMap::new().scrollbar(
        ScrollbarPatch::new().interaction(crate::ScrollbarInteraction::QScrollBar),
    ))
}

/// `combo_box.edit_focus` (K905, GN-92.28): kde-breeze and adwaita alone state it, adwaita alone an
/// `edit_arrow_focus`; a patch states it, the field's own focus alone states none, and a ring of no
/// finite offset is refused, the base's kept.
#[test]
fn a_patch_states_the_combo_box_edit_focus() {
    for &preset in Preset::ALL {
        let combo_box = Theme::preset(preset).resolve_current().combo_box;
        let adwaita = preset == Preset::Adwaita;
        let stated = combo_box.edit_focus.is_some();
        assert_eq!(stated, adwaita || preset == Preset::KdeBreeze, "{preset:?}");
        assert_eq!(combo_box.edit_arrow_focus.is_some(), adwaita, "{preset:?}");
    }
    let ring = |offset| {
        FocusIndicator::new(
            FocusKind::Ring,
            Stroke::uniform(1.0, RED),
            Stroke::None,
            offset,
            None,
            None,
        )
    };
    let windows = |patch: ThemePatch| {
        Theme::preset(Preset::Windows11)
            .with_patch(patch)
            .resolve_current()
            .combo_box
            .edit_focus
    };
    assert_eq!(windows(ThemePatch::new()), None);
    let field = PartPatch::new().focus(Some(Arc::new(ring(1.0))));
    assert_eq!(
        windows(ThemePatch::new().combo_box(ComboBoxRule::new().field(field))),
        None
    );
    assert_eq!(
        windows(widgets(
            WidgetPatchMap::new().combo_box(ComboBoxPatch::new().edit_focus(ring(1.0)))
        )),
        Some(ring(1.0))
    );
    assert_eq!(
        windows(widgets(
            WidgetPatchMap::new().combo_box(ComboBoxPatch::new().edit_focus(ring(f32::NAN)))
        )),
        None
    );
}

/// Three data macOS alone states and a heading's place, which KDE states too and Windows but for the
/// room above it (macos-rows.md MAC-61.1, 61.9, 61.10, 61.14, kde-more.md K1298, windows-rows.md
/// W-66): a patch states each of them on adwaita, which has none, a length that is no number and a
/// ring of no finite offset are refused, and `spacing_scale` scales the rooms, not the heading's
/// height, as no other height.
#[test]
fn a_patch_states_the_data_macos_alone_states() {
    let data = |theme: &ResolvedTheme| {
        let sidebar = &theme.sidebar;
        (
            theme.list.sorted_header_weight,
            [
                theme.button.icon_inset,
                sidebar.section_header_room_above,
                sidebar.section_header_inset,
                sidebar.section_header_height,
            ],
            theme.expander.arrow_focus.is_some(),
        )
    };
    for &preset in Preset::ALL {
        let stated = data(&Theme::preset(preset).resolve_current());
        let rooms = [Some(13.0), Some(16.0), Some(19.0)];
        let want = match preset {
            Preset::MacosMonterey => (Some(600), [Some(8.0), rooms[0], rooms[1], rooms[2]], true),
            Preset::MacosTahoe | Preset::MacosGoldenGate => {
                (Some(600), [None, rooms[0], rooms[1], rooms[2]], true)
            }
            Preset::KdeBreeze => (None, [None, Some(8.0), Some(10.0), Some(26.0)], false),
            Preset::Windows11 => (None, [None, None, Some(16.0), Some(40.0)], false),
            _ => (None, [None; 4], false),
        };
        assert_eq!(stated, want, "{preset:?}");
    }
    let adwaita = |length: f32, offset| {
        let ring = FocusIndicator::new(
            FocusKind::Ring,
            Stroke::uniform(1.0, RED),
            Stroke::None,
            offset,
            None,
            None,
        );
        let stated = widgets(
            WidgetPatchMap::new()
                .button(ButtonPatch::new().icon_inset(length))
                .list(ListPatch::new().sorted_header_weight(700))
                .sidebar(
                    SidebarPatch::new()
                        .section_header_room_above(length)
                        .section_header_inset(length)
                        .section_header_height(length),
                )
                .expander(ExpanderPatch::new().arrow_focus(ring)),
        );
        let theme = Theme::preset(Preset::Adwaita).with_patch(stated);
        data(
            &theme
                .with_patch(ThemePatch::new().spacing_scale(SCALE))
                .resolve_current(),
        )
    };
    let room = Some(4.0 * SCALE);
    assert_eq!(
        adwaita(4.0, 1.0),
        (Some(700), [room, room, room, Some(4.0)], true)
    );
    assert_eq!(adwaita(f32::NAN, f32::NAN), (Some(700), [None; 4], false));
}

/// A patch of a combo box's `field` focus and of its list's margin states neither
/// `combo_box.edit_focus` nor `edit_list_as_plain`: under windows-11, which leaves both `None`, the
/// two datums stay unstated and the patched focus and margin stand on `field` and `list`, which
/// an editable box takes under `None` (the datums' docs).
#[test]
fn a_patch_of_the_field_s_focus_and_the_list_s_margin_states_neither_edit_datum() {
    let ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(1.0, RED),
        Stroke::None,
        1.0,
        None,
        None,
    );
    let margin = Edges::all(-1.0);
    let theme = Theme::preset(Preset::Windows11)
        .with_patch(
            ThemePatch::new().combo_box(
                ComboBoxRule::new()
                    .field(PartPatch::new().focus(Some(Arc::new(ring.clone()))))
                    .list(PartPatch::new().margin(margin)),
            ),
        )
        .resolve_current();
    assert_eq!(theme.combo_box.edit_focus, None);
    assert_eq!(theme.combo_box.edit_list_as_plain, None);
    let field = theme.combo_box.field(WidgetState::NONE);
    assert_eq!(field.focus.as_deref(), Some(&ring));
    assert_eq!(theme.combo_box.list(WidgetState::NONE).margin, margin);
}

a_patch_states! {
    /// `slider.interaction` (K918 to K921, K246, K206): a tick length alone states no model.
    a_patch_states_the_slider_interaction:
    slider.interaction = crate::SliderInteraction::QSlider;
    widgets(WidgetPatchMap::new().slider(SliderPatch::new().tick_length(4.0)));
    widgets(WidgetPatchMap::new().slider(
        SliderPatch::new().interaction(crate::SliderInteraction::QSlider),
    ));
    also: [
        // gnome-rows.md GN-92.6
        Adwaita => crate::SliderInteraction::GtkScale,
        // windows.md E145
        Windows11 => crate::SliderInteraction::WinUiSlider,
        // macos-rows.md F2I-9.1, MAC-48.2
        MacosMonterey => crate::SliderInteraction::NsSlider,
        MacosTahoe => crate::SliderInteraction::NsSlider,
        MacosGoldenGate => crate::SliderInteraction::NsSlider,
    ]
}

a_patch_states! {
    /// `timings.row_reveal_extra_ms` (K503): a number field's repeat alone states no extra.
    a_patch_states_the_row_reveal_extra:
    timings.row_reveal_extra_ms = 100;
    ThemePatch::new().timings(TimingsPatch::new().spin_repeat_delay_ms(300));
    ThemePatch::new().timings(TimingsPatch::new().row_reveal_extra_ms(100))
}

a_patch_states! {
    /// `toolbar.item_centring` (K266): the items' gap alone states no centring.
    a_patch_states_the_toolbar_item_centring:
    toolbar.item_centring = crate::WholePixelCentring::OddPixelBelow;
    widgets(WidgetPatchMap::new().toolbar(ToolbarPatch::new().item_gap(2.0)));
    widgets(WidgetPatchMap::new().toolbar(
        ToolbarPatch::new().item_centring(crate::WholePixelCentring::OddPixelBelow),
    ))
}

a_patch_states! {
    /// `menu.label_centring` (K181): a label inset alone states no centring.
    a_patch_states_the_menu_label_centring:
    menu.label_centring = crate::WholePixelCentring::OddPixelBelow;
    widgets(WidgetPatchMap::new().menu(MenuPatch::new().label_inset(4.0)));
    widgets(WidgetPatchMap::new().menu(
        MenuPatch::new().label_centring(crate::WholePixelCentring::OddPixelBelow),
    ))
}

a_patch_states! {
    /// `menu.shortcut_gap` (K816, K902; on Windows 11 24, W-2): a label inset alone states no
    /// shortcut gap.
    a_patch_states_the_menu_shortcut_gap:
    menu.shortcut_gap = 3.0;
    widgets(WidgetPatchMap::new().menu(MenuPatch::new().label_inset(4.0)));
    widgets(WidgetPatchMap::new().menu(MenuPatch::new().shortcut_gap(3.0)));
    also: [
        Windows11 => 24.0,
        // gnome-rows.md GN-83.2
        Adwaita => 12.0,
    ]
}

a_patch_states! {
    /// `menu.trailing_padding_without_shortcuts` (K873, K902): a shortcut gap alone states no
    /// padding.
    a_patch_states_the_menu_trailing_padding_without_shortcuts:
    menu.trailing_padding_without_shortcuts = 14.0;
    widgets(WidgetPatchMap::new().menu(MenuPatch::new().shortcut_gap(4.0)));
    widgets(WidgetPatchMap::new().menu(
        MenuPatch::new().trailing_padding_without_shortcuts(14.0),
    ))
}

a_patch_states! {
    /// `menu.width_columns` (K900): a trailing room alone states no width columns.
    a_patch_states_the_menu_width_columns:
    menu.width_columns = [22.0, 22.0];
    widgets(WidgetPatchMap::new().menu(
        MenuPatch::new().trailing_padding_without_shortcuts(14.0),
    ));
    widgets(WidgetPatchMap::new().menu(MenuPatch::new().width_columns([22.0, 22.0])))
}

a_patch_states! {
    /// `calendar.popup_date_actions` (K859): a table placement alone states no actions.
    a_patch_states_the_calendar_popup_date_actions:
    calendar.popup_date_actions = true;
    widgets(WidgetPatchMap::new().calendar(
        CalendarPatch::new().table_placement(DateTablePlacement::KDateTable),
    ));
    widgets(WidgetPatchMap::new().calendar(CalendarPatch::new().popup_date_actions(true)))
}

/// `status_bar.item_gap`: kde-breeze (K811) and adwaita (GN-76) state it, no other preset; a
/// patch over a preset that states none states it, and a menu bar's gap alone states none.
#[test]
fn a_patch_states_the_status_bar_item_gap() {
    assert_eq!(patched([]).status_bar.item_gap, Some(6.0));
    for &preset in Preset::ALL {
        let gap = Theme::preset(preset).resolve_current().status_bar.item_gap;
        let stated = matches!(preset, Preset::KdeBreeze | Preset::Adwaita);
        assert_eq!(gap.is_some(), stated, "{preset:?}");
    }
    let windows = |patch: ThemePatch| {
        Theme::preset(Preset::Windows11)
            .with_patch(patch)
            .resolve_current()
            .status_bar
            .item_gap
    };
    assert_eq!(windows(ThemePatch::new()), None);
    let menu_bar = widgets(WidgetPatchMap::new().menu_bar(MenuBarPatch::new().item_gap(6.0)));
    assert_eq!(windows(menu_bar), None);
    let status_bar = widgets(WidgetPatchMap::new().status_bar(StatusBarPatch::new().item_gap(6.0)));
    assert_eq!(windows(status_bar), Some(6.0));
}

a_patch_states! {
    /// `menu_bar.menu_offset` (K810): the titles' gap alone states no offset.
    a_patch_states_the_menu_bar_menu_offset:
    menu_bar.menu_offset = [0.0, 0.0];
    widgets(WidgetPatchMap::new().menu_bar(MenuBarPatch::new().item_gap(0.0)));
    widgets(WidgetPatchMap::new().menu_bar(MenuBarPatch::new().menu_offset([0.0, 0.0])))
}

a_patch_states! {
    /// `list.grid_width` (K818): the grid shown alone states no width.
    a_patch_states_the_list_grid_width:
    list.grid_width = 1.0;
    widgets(WidgetPatchMap::new().list(ListPatch::new().grid_shown(true)));
    widgets(WidgetPatchMap::new().list(ListPatch::new().grid_width(1.0)))
}

/// `tab.layout`: kde-breeze (K249, K813, K815) and adwaita (GN-46, GN-77 to GN-80) state it, no
/// other preset; a patch over a preset that states none states it, and the tabs' gap alone states
/// none.
#[test]
fn a_patch_states_the_tab_layout() {
    use crate::widgets::TabLayout;
    assert_eq!(patched([]).tab.layout, Some(TabLayout::QTabBar));
    for &preset in Preset::ALL {
        let layout = Theme::preset(preset).resolve_current().tab.layout;
        let stated = matches!(preset, Preset::KdeBreeze | Preset::Adwaita);
        assert_eq!(layout.is_some(), stated, "{preset:?}");
    }
    let windows = |patch: ThemePatch| {
        Theme::preset(Preset::Windows11)
            .with_patch(patch)
            .resolve_current()
            .tab
            .layout
    };
    assert_eq!(windows(ThemePatch::new()), None);
    assert_eq!(
        windows(widgets(
            WidgetPatchMap::new().tab(TabPatch::new().item_gap(2.0))
        )),
        None
    );
    for layout in [TabLayout::QTabBar, TabLayout::GtkNotebook] {
        let stating = widgets(WidgetPatchMap::new().tab(TabPatch::new().layout(layout)));
        assert_eq!(windows(stating), Some(layout));
    }
}

a_patch_states! {
    /// `toolbar.layout` (K821): the items' gap alone states no layout.
    a_patch_states_the_toolbar_layout:
    toolbar.layout = crate::widgets::ToolbarLayout::QToolBar;
    widgets(WidgetPatchMap::new().toolbar(ToolbarPatch::new().item_gap(2.0)));
    widgets(WidgetPatchMap::new().toolbar(
        ToolbarPatch::new().layout(crate::widgets::ToolbarLayout::QToolBar)
    ))
}

a_patch_states! {
    /// `toolbar.menu_arrow_room` (K821): the layout alone states no room.
    a_patch_states_the_toolbar_menu_arrow_room:
    toolbar.menu_arrow_room = 20.0;
    widgets(WidgetPatchMap::new().toolbar(
        ToolbarPatch::new().layout(crate::widgets::ToolbarLayout::QToolBar)
    ));
    widgets(WidgetPatchMap::new().toolbar(ToolbarPatch::new().menu_arrow_room(20.0)))
}

/// `toolbar.image_button_width` (MAC-60.59, MAC-63.4): macOS' presets alone state it; a patch
/// states it on adwaita, where the arrow's room alone states none; it is a width, which the
/// spacing scale leaves as it is.
#[test]
fn a_patch_states_the_toolbar_image_button_width() {
    for &preset in Preset::ALL {
        let theme = Theme::preset(preset).resolve_current();
        let want = match preset {
            Preset::MacosMonterey => Some(40.0),
            Preset::MacosTahoe | Preset::MacosGoldenGate => Some(36.0),
            _ => None,
        };
        assert_eq!(theme.toolbar.image_button_width, want, "{preset:?}");
    }
    let adwaita = |patch: ThemePatch| {
        Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve_current()
            .toolbar
            .image_button_width
    };
    let room = ToolbarPatch::new().menu_arrow_room(20.0);
    assert_eq!(adwaita(widgets(WidgetPatchMap::new().toolbar(room))), None);
    let width = ToolbarPatch::new().image_button_width(44.0);
    assert_eq!(
        adwaita(widgets(WidgetPatchMap::new().toolbar(width))),
        Some(44.0)
    );
    let scaled = Theme::preset(Preset::MacosGoldenGate)
        .with_patch(ThemePatch::new().spacing_scale(SCALE))
        .resolve_current();
    assert_eq!(scaled.toolbar.image_button_width, Some(36.0));
}

/// `toolbar.text_button_as_push_button` (gnome-black-box.md GN-51): adwaita alone states it; a
/// patch states it on kde-breeze, where the arrow's room alone states none.
#[test]
fn a_patch_states_the_toolbar_text_button_as_push_button() {
    for &preset in Preset::ALL {
        let theme = Theme::preset(preset).resolve_current();
        assert_eq!(
            theme.toolbar.text_button_as_push_button,
            (preset == Preset::Adwaita).then_some(true),
            "{preset:?}"
        );
    }
    let kde = |patch: ThemePatch| {
        Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve_current()
            .toolbar
            .text_button_as_push_button
    };
    let room = ToolbarPatch::new().menu_arrow_room(20.0);
    assert_eq!(kde(widgets(WidgetPatchMap::new().toolbar(room))), None);
    let stated = ToolbarPatch::new().text_button_as_push_button(false);
    assert_eq!(
        kde(widgets(WidgetPatchMap::new().toolbar(stated))),
        Some(false)
    );
}

a_patch_states! {
    /// `input.password_mask` (K823): the reveal time alone states no mask.
    a_patch_states_the_input_password_mask:
    input.password_mask = '\u{25cf}';
    widgets(WidgetPatchMap::new().input(InputPatch::new().password_reveal_ms(0)));
    widgets(WidgetPatchMap::new().input(InputPatch::new().password_mask('\u{25cf}')))
}

a_patch_states! {
    /// `input.password_reveal_ms` (K823): the mask alone states no reveal time.
    a_patch_states_the_input_password_reveal_ms:
    input.password_reveal_ms = 0;
    widgets(WidgetPatchMap::new().input(InputPatch::new().password_mask('\u{25cf}')));
    widgets(WidgetPatchMap::new().input(InputPatch::new().password_reveal_ms(0)))
}

a_patch_states! {
    /// `dialog.title_close_gap` (K255, K833): a title placement alone states no gap.
    a_patch_states_the_dialog_title_close_gap:
    dialog.title_close_gap = 4.0;
    widgets(WidgetPatchMap::new().dialog(
        DialogPatch::new().title_placement(DialogTitlePlacement::RoundedHalfUp),
    ));
    widgets(WidgetPatchMap::new().dialog(DialogPatch::new().title_close_gap(4.0)));
    // gnome-rows.md GN-83.13
    also: [Adwaita => 6.0]
}

a_patch_states! {
    /// `dialog.button_row_stacks` (K833): a title's gap alone states no stacking.
    a_patch_states_the_dialog_button_row_stacks:
    dialog.button_row_stacks = false;
    widgets(WidgetPatchMap::new().dialog(DialogPatch::new().title_close_gap(4.0)));
    widgets(WidgetPatchMap::new().dialog(DialogPatch::new().button_row_stacks(false)))
}

a_patch_states! {
    /// `dialog.button_row_shares` (K1070): a button row kept in one row alone states no sharing.
    a_patch_states_the_dialog_button_row_shares:
    dialog.button_row_shares = crate::DialogButtonShares::EqualUpToNatural;
    widgets(WidgetPatchMap::new().dialog(DialogPatch::new().button_row_stacks(false)));
    widgets(WidgetPatchMap::new().dialog(
        DialogPatch::new().button_row_shares(crate::DialogButtonShares::EqualUpToNatural),
    ));
    also: [
        // windows-rows.md W-16, W-39
        Windows11 => crate::DialogButtonShares::Equal { min_shares:2 },
        // gnome-rows.md GN-56
        Adwaita => crate::DialogButtonShares::Equal { min_shares:1 },
        // macos-rows.md F2D-2.1, F2D-2.2
        MacosMonterey => crate::DialogButtonShares::Equal { min_shares:1 },
        MacosTahoe => crate::DialogButtonShares::Equal { min_shares:1 },
        MacosGoldenGate => crate::DialogButtonShares::Equal { min_shares:1 },
    ]
}

a_patch_states! {
    /// `segmented_control.wraps` (K829): square segments alone state no wrapping.
    a_patch_states_the_segmented_control_wraps:
    segmented_control.wraps = false;
    widgets(WidgetPatchMap::new().segmented_control(
        SegmentedControlPatch::new().segment_at_least_square(true),
    ));
    widgets(WidgetPatchMap::new().segmented_control(SegmentedControlPatch::new().wraps(false)))
}

a_patch_states! {
    /// `switch.thumb_inset` (K830): a label gap alone states no inset.
    a_patch_states_the_switch_thumb_inset:
    switch.thumb_inset = 0.0;
    widgets(WidgetPatchMap::new().switch(SwitchPatch::new().label_gap(4.0)));
    widgets(WidgetPatchMap::new().switch(SwitchPatch::new().thumb_inset(0.0)))
}

a_patch_states! {
    /// `badge.icon_text_gap` (K123): a message's gap alone states no badge's.
    a_patch_states_the_badge_icon_text_gap:
    badge.icon_text_gap = 4.0;
    widgets(WidgetPatchMap::new().message(MessagePatch::new().icon_text_gap(6.0)));
    widgets(WidgetPatchMap::new().badge(BadgePatch::new().icon_text_gap(4.0)))
}

a_patch_states! {
    /// `progress_bar.label_layout` (K237): the label's gap alone states no layout.
    a_patch_states_the_progress_label_layout:
    progress_bar.label_layout = crate::ProgressLabelLayout::QProgressBar;
    widgets(WidgetPatchMap::new().progress_bar(ProgressBarPatch::new().label_gap(4.0)));
    widgets(WidgetPatchMap::new().progress_bar(
        ProgressBarPatch::new().label_layout(crate::ProgressLabelLayout::QProgressBar),
    ));
    // gnome-rows.md GN-44
    also: [Adwaita => crate::ProgressLabelLayout::GtkProgressBar]
}

a_patch_states! {
    /// `progress_bar.short_fill` (K924): the label's layout alone states no short fill.
    a_patch_states_the_progress_short_fill:
    progress_bar.short_fill = crate::ProgressShortFill::BreezeCut;
    widgets(WidgetPatchMap::new().progress_bar(
        ProgressBarPatch::new().label_layout(crate::ProgressLabelLayout::QProgressBar),
    ));
    widgets(WidgetPatchMap::new().progress_bar(
        ProgressBarPatch::new().short_fill(crate::ProgressShortFill::BreezeCut),
    ))
}

a_patch_states! {
    /// `checkbox.check_reveal` (K178, K52): the hover line alone states no reveal.
    a_patch_states_the_check_reveal:
    checkbox.check_reveal = crate::MarkReveal::DrawnAlong;
    widgets(WidgetPatchMap::new().checkbox(CheckboxPatch::new().hover_line_over(true)));
    widgets(WidgetPatchMap::new().checkbox(
        CheckboxPatch::new().check_reveal(crate::MarkReveal::DrawnAlong),
    ));
    // windows.md E146
    also: [Windows11 => crate::MarkReveal::DrawnAlong]
}

a_patch_states! {
    /// `tag.remove_gap` (K756): the message's gap alone states no remove gap.
    a_patch_states_the_tag_remove_gap:
    tag.remove_gap = 4.0;
    widgets(WidgetPatchMap::new().message(MessagePatch::new().icon_text_gap(6.0)));
    widgets(WidgetPatchMap::new().tag(TagPatch::new().remove_gap(4.0)))
}

a_patch_states! {
    /// `rich_text.layout` (K792 to K796): the bullet's gap alone states no layout.
    a_patch_states_the_rich_text_layout:
    rich_text.layout = crate::RichTextLayout::QTextDocument;
    widgets(WidgetPatchMap::new().rich_text(RichTextPatch::new().bullet_gap(3.0)));
    widgets(WidgetPatchMap::new().rich_text(
        RichTextPatch::new().layout(crate::RichTextLayout::QTextDocument),
    ))
}

a_patch_states! {
    /// `rich_text.block_spacing` (K797, K798): the bullet's gap alone states no spacing.
    a_patch_states_the_rich_text_block_spacing:
    rich_text.block_spacing = 6.0;
    widgets(WidgetPatchMap::new().rich_text(RichTextPatch::new().bullet_gap(3.0)));
    widgets(WidgetPatchMap::new().rich_text(RichTextPatch::new().block_spacing(6.0)));
    // gnome.md E32
    also: [Adwaita => 0.0]
}

a_patch_states! {
    /// `input.caret_typing` (K806): the wheel's steps alone state no caret.
    a_patch_states_the_input_caret_typing:
    input.caret_typing = crate::CaretTyping::SolidUntilRelease;
    widgets(WidgetPatchMap::new().input(InputPatch::new().wheel_steps(true)));
    widgets(WidgetPatchMap::new().input(
        InputPatch::new().caret_typing(crate::CaretTyping::SolidUntilRelease),
    ));
    // gnome-rows.md GN-34, GN-74
    also: [Adwaita => crate::CaretTyping::Unaffected]
}

a_patch_states! {
    /// `message.icon_centred_up_to` (K757): the message's gap alone states no height.
    a_patch_states_the_message_icon_centred_up_to:
    message.icon_centred_up_to = 37.0;
    widgets(WidgetPatchMap::new().message(MessagePatch::new().icon_text_gap(6.0)));
    widgets(WidgetPatchMap::new().message(MessagePatch::new().icon_centred_up_to(37.0)))
}

a_patch_states! {
    /// `timings.long_press_clicks` (K759): the row reveal's extra alone states none.
    a_patch_states_the_long_press_clicks:
    timings.long_press_clicks = true;
    ThemePatch::new().timings(TimingsPatch::new().row_reveal_extra_ms(100));
    ThemePatch::new().timings(TimingsPatch::new().long_press_clicks(true));
    // gnome.md E25; macos.md E16
    also: [
        Adwaita => true,
        MacosMonterey => true,
        MacosTahoe => true,
        MacosGoldenGate => true,
    ]
}

a_patch_states! {
    /// `timings.tab_slide` (K1178, K1179): the long press alone states none.
    a_patch_states_the_tab_slide:
    timings.tab_slide = Transition {
        duration_ms: 250,
        delay_ms: 0,
        timing: Timing::QuadInOut,
    };
    ThemePatch::new().timings(TimingsPatch::new().long_press_clicks(true));
    ThemePatch::new().timings(TimingsPatch::new().tab_slide(Transition {
        duration_ms: 250,
        delay_ms: 0,
        timing: Timing::QuadInOut,
    }))
}

/// `list.header_line_placement`: kde-breeze states it (K721, K454, K429, K458), every other
/// preset states none, a preset that states none takes it from a patch, and a patch that states
/// nothing leaves it; a patch that states a header separator's fill alone does not state it.
#[test]
fn a_patch_states_the_header_line_placement() {
    use crate::layout::HeaderLinePlacement;
    assert_eq!(
        patched([]).list.header_line_placement,
        Some(HeaderLinePlacement::AliasedClipped)
    );
    for &preset in Preset::ALL {
        if preset != Preset::KdeBreeze {
            let theme = Theme::preset(preset).resolve_current();
            assert_eq!(theme.list.header_line_placement, None, "{preset:?}");
        }
    }
    let adwaita = |patch: ThemePatch| {
        Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve_current()
            .list
            .header_line_placement
    };
    assert_eq!(adwaita(ThemePatch::new()), None);
    assert_eq!(
        adwaita(ThemePatch::new().widget_rules(
            WidgetPatchMap::new().list(
                ListPatch::new().rule(
                    ListRule::new().header_separator(PartPatch::new().fill(Paint::Solid(RED)))
                )
            )
        )),
        None
    );
    assert_eq!(
        adwaita(
            ThemePatch::new().widget_rules(
                WidgetPatchMap::new().list(
                    ListPatch::new().header_line_placement(HeaderLinePlacement::AliasedClipped)
                )
            )
        ),
        Some(HeaderLinePlacement::AliasedClipped)
    );
}

#[test]
fn the_new_patches_apply_and_leave_out_what_is_not_finite() {
    let theme = patched([ThemePatch::new()
        .composition_underline(TextDecoration {
            kind: DecorationKind::WavyUnderline,
            color: Some(Color::rgb(f32::NAN, 0.0, 0.0)),
            thickness: None,
        })
        .layout(LayoutPatch::new().overscroll(true))
        .timings(TimingsPatch::new().tooltip_linger_ms(250))
        .marks(MarksPatch::new().arrow(MarkShape::Boxes {
            boxes: Arc::from([[0.0, 0.0, f32::INFINITY, 1.0]]),
            corner_radius: 0.0,
        }))
        .widget_rules(
            WidgetPatchMap::new()
                .tooltip(TooltipPatch::new().glides(true))
                .spinner(SpinnerPatch::new().room(f32::NAN)),
        )]);
    let preset = patched([]);
    assert_eq!(
        theme.typography.composition_underline,
        preset.typography.composition_underline
    );
    assert_eq!(theme.layout.overscroll, Some(true));
    assert_eq!(theme.layout.scroll_chaining, preset.layout.scroll_chaining);
    assert_eq!(theme.timings.tooltip_linger_ms, Some(250));
    assert_eq!(
        theme.timings.tooltip_reshow_delay_ms,
        preset.timings.tooltip_reshow_delay_ms
    );
    assert_eq!(theme.marks.arrow, preset.marks.arrow);
    assert_eq!(theme.tooltip.glides, Some(true));
    assert_eq!(theme.spinner.room, preset.spinner.room);
}

/// A selected edge fill whose cover is not a number: a patch stating it is refused by
/// `validate` at its cover and, applied, leaves the preset's edge fills.
#[test]
fn a_patch_with_a_nan_cover_leaves_the_edge_fills() {
    use crate::RowEdge;
    let nan: Arc<[SelectedEdgeFill]> = Arc::from([SelectedEdgeFill::new(
        0.75,
        RowEdge::Bottom,
        f32::NAN,
        GREEN,
        BLUE,
    )]);
    let patch = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().list(ListPatch::new().selected_edge_fills(nan)));
    let refused = patch.validate().err().map(|error| error.to_string());
    assert!(
        refused
            .as_deref()
            .is_some_and(|error| error.contains("selected_edge_fills[0].cover")),
        "{refused:?}"
    );
    let theme = patched([patch]);
    let preset = patched([]);
    assert!(preset.list.selected_edge_fills.is_some());
    assert_eq!(
        theme.list.selected_edge_fills,
        preset.list.selected_edge_fills
    );
}

/// The metrics of KDE spec §2.7's new widgets, set by a patch over a preset that states none of
/// them (`ios-13`).
#[test]
fn a_patch_states_each_new_widget_s_metric() {
    let theme = Theme::preset(Preset::Ios13)
        .with_patch(
            ThemePatch::new().widget_rules(
                WidgetPatchMap::new()
                    .group_box(
                        GroupBoxPatch::new()
                            .title_align(TitleAlign::End)
                            .title_padding(Edges::new(1.0, 2.0, 3.0, 4.0)),
                    )
                    .message(
                        MessagePatch::new()
                            .icon_text_gap(6.0)
                            .fill_corners(Corners::uniform(2.0)),
                    )
                    .breadcrumb(BreadcrumbPatch::new().arrow_room(12.0)),
            ),
        )
        .resolve_current();
    assert_eq!(theme.group_box.title_align, Some(TitleAlign::End));
    assert_eq!(
        theme.group_box.title_padding,
        Some(Edges::new(1.0, 2.0, 3.0, 4.0))
    );
    assert_eq!(theme.message.icon_text_gap, Some(6.0));
    assert_eq!(theme.message.fill_corners, Some(Corners::uniform(2.0)));
    assert_eq!(theme.breadcrumb.arrow_room, Some(12.0));

    let error = StatusQuery::from(StatusKind::Error);
    let theme = patched([ThemePatch::new()
        .message(
            MessageRule::new()
                .variant(StatusKind::Error)
                .container(PartPatch::new().fill(Paint::Solid(RED))),
        )
        .badge(
            BadgeRule::new()
                .variant(StatusKind::Error)
                .label(TextPatch::new().color(GREEN)),
        )
        .tag(
            TagRule::new()
                .states(WidgetState::HOVER)
                .container(PartPatch::new().fill(Paint::Solid(BLUE))),
        )]);
    assert_eq!(theme.message.container(error).fill, Paint::Solid(RED));
    assert_ne!(
        theme
            .message
            .container(StatusQuery::from(StatusKind::Warning))
            .fill,
        Paint::Solid(RED)
    );
    assert_eq!(theme.badge.label(error).color, GREEN);
    assert_eq!(
        theme.tag.container(WidgetState::HOVER).fill,
        Paint::Solid(BLUE)
    );
}

#[test]
fn a_negative_title_padding_is_refused() -> Result<(), String> {
    assert_rejected(
        &ThemePatch::new().widget_rules(
            WidgetPatchMap::new()
                .group_box(GroupBoxPatch::new().title_padding(Edges::new(0.0, 0.0, -2.0, -1.0))),
        ),
        "widgets.group_box.title_padding.left",
        "negative",
    )?;
    // Below the title it may be: a title above the frame that reaches over it.
    let over = Edges::new(0.0, 11.0, -2.0, 11.0);
    let theme = patched([ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().group_box(GroupBoxPatch::new().title_padding(over)))]);
    assert_eq!(theme.group_box.title_padding, Some(over));
    assert_rejected(
        &ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().message(MessagePatch::new().icon_text_gap(-1.0))),
        "widgets.message.icon_text_gap",
        "negative",
    )?;
    assert_rejected(
        &ThemePatch::new().widget_rules(
            WidgetPatchMap::new().message(MessagePatch::new().fill_corners(Corners::uniform(-1.0))),
        ),
        "widgets.message.fill_corners.radius",
        "negative",
    )?;
    assert_rejected(
        &ThemePatch::new().widget_rules(
            WidgetPatchMap::new().breadcrumb(BreadcrumbPatch::new().arrow_room(-1.0)),
        ),
        "widgets.breadcrumb.arrow_room",
        "negative",
    )
}

/// KDE spec §2: `spacing_scale` scales the group box's `title_padding` and the message's
/// `icon_text_gap`, as it scales the button's and the menu's gap, but not the breadcrumb's
/// `arrow_room`.
#[test]
fn spacing_scale_scales_the_title_padding_and_not_the_arrow_room() {
    let base = breeze();
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]);
    let (Some(padding), Some(gap), Some(room)) = (
        base.group_box.title_padding,
        base.message.icon_text_gap,
        base.breadcrumb.arrow_room,
    ) else {
        panic!(
            "kde-breeze states the group box's title padding, the message's gap and the arrow room"
        );
    };
    assert_eq!(theme.group_box.title_padding, Some(scaled_edges(padding)));
    assert_eq!(theme.message.icon_text_gap, Some(gap * SCALE));
    assert_eq!(theme.breadcrumb.arrow_room, Some(room));
}

/// Design run 6's metrics (C2, C3, C4, C6), set by a patch over a preset that states none of them
/// (`ios-13`); a calendar's negative size or margin and a transition's curve that is not finite
/// are refused.
#[test]
fn a_patch_states_the_exits_the_dialog_s_size_the_calendar_and_the_spinner_s_fade()
-> Result<(), String> {
    let quart = Transition {
        duration_ms: 300,
        delay_ms: 0,
        timing: Timing::QuartOut,
    };
    let theme = Theme::preset(Preset::Ios13)
        .with_patch(
            ThemePatch::new().widget_rules(
                WidgetPatchMap::new()
                    .menu(MenuPatch::new().exit_transition(quart))
                    .tooltip(TooltipPatch::new().exit_transition(quart))
                    .popover(PopoverPatch::new().exit_transition(quart))
                    .combo_box(ComboBoxPatch::new().list_exit_transition(quart))
                    .dialog(
                        DialogPatch::new()
                            .exit_transition(quart)
                            .window_margin(12.0)
                            .width_from_content(false),
                    )
                    .spinner(SpinnerPatch::new().fade(quart))
                    .calendar(
                        CalendarPatch::new()
                            .holiday(RED)
                            .title(TextPatch::new().color(BLUE).size_px(20.0))
                            .cell_min_height(30.0)
                            .cell_extra_width(4.0)
                            .highlight_margin(Edges::new(1.0, 3.0, 1.0, 3.0)),
                    ),
            ),
        )
        .resolve_current();
    assert_eq!(theme.menu.exit_transition, Some(quart));
    assert_eq!(theme.tooltip.exit_transition, Some(quart));
    assert_eq!(theme.popover.exit_transition, Some(quart));
    assert_eq!(theme.combo_box.list_exit_transition, Some(quart));
    assert_eq!(theme.dialog.exit_transition, Some(quart));
    assert_eq!(theme.dialog.window_margin, Some(12.0));
    assert_eq!(theme.dialog.width_from_content, Some(false));
    assert_eq!(theme.spinner.fade, Some(quart));
    let calendar = &theme.calendar;
    assert_eq!(calendar.holiday, Some(RED));
    assert_eq!((calendar.title.color, calendar.title.size_px), (BLUE, 20.0));
    assert_eq!(calendar.cell_min_height, Some(30.0));
    assert_eq!(calendar.cell_extra_width, Some(4.0));
    assert_eq!(
        calendar.highlight_margin,
        Some(Edges::new(1.0, 3.0, 1.0, 3.0))
    );

    let calendar = |patch: CalendarPatch| {
        ThemePatch::new().widget_rules(WidgetPatchMap::new().calendar(patch))
    };
    assert_rejected(
        &calendar(CalendarPatch::new().cell_min_height(-1.0)),
        "widgets.calendar.cell_min_height",
        "negative",
    )?;
    assert_rejected(
        &calendar(CalendarPatch::new().highlight_margin(Edges::new(1.0, -2.0, 1.0, 2.0))),
        "widgets.calendar.highlight_margin.right",
        "negative",
    )?;
    assert_rejected(
        &ThemePatch::new().widget_rules(WidgetPatchMap::new().spinner(SpinnerPatch::new().fade(
            Transition {
                duration_ms: 100,
                delay_ms: 0,
                timing: Timing::CubicBezier(f32::NAN, 1.0, 0.5, 1.0),
            },
        ))),
        "widgets.spinner.fade.timing",
        "not a finite number",
    )?;
    assert_rejected(
        &ThemePatch::new().widget_rules(WidgetPatchMap::new().spinner(SpinnerPatch::new().fade(
            Transition {
                duration_ms: 100,
                delay_ms: 0,
                timing: Timing::Steps(0),
            },
        ))),
        "widgets.spinner.fade.timing",
        "0 steps draw no curve",
    )
}

/// KDE spec §2: `spacing_scale` scales the dialog's `window_margin`, as the layout's window margin,
/// and the calendar's `highlight_margin`, a padding inside the cell; not the cell's least height
/// or its extra width, the control's own sizes, nor a transition.
#[test]
fn spacing_scale_scales_the_dialog_s_and_the_highlight_s_margin_and_not_the_cell() {
    let base = breeze();
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]);
    let (Some(margin), Some(highlight)) =
        (base.dialog.window_margin, base.calendar.highlight_margin)
    else {
        panic!("kde-breeze states the dialog's window margin and the calendar's highlight margin");
    };
    assert_eq!(theme.dialog.window_margin, Some(margin * SCALE));
    assert_eq!(
        theme.calendar.highlight_margin,
        Some(scaled_edges(highlight))
    );
    assert_eq!(
        theme.calendar.cell_min_height,
        base.calendar.cell_min_height
    );
    assert_eq!(
        theme.calendar.cell_extra_width,
        base.calendar.cell_extra_width
    );
    assert_eq!(theme.dialog.exit_transition, base.dialog.exit_transition);
    assert_eq!(theme.spinner.fade, base.spinner.fade);
}

/// Backlog 5481: a patch states rich text's parts and metrics over a preset that states none of
/// them (`adwaita`); a negative indent or gap is refused; `spacing_scale` scales the list's indent
/// and the bullet's gap.
#[test]
fn a_patch_states_rich_text() -> Result<(), String> {
    let theme = Theme::preset(Preset::Adwaita)
        .with_patch(
            ThemePatch::new().widget_rules(
                WidgetPatchMap::new().rich_text(
                    RichTextPatch::new()
                        .code(PartPatch::new().fill(Paint::Solid(RED)))
                        .code_label(TextPatch::new().color(BLUE))
                        .bullet(PartPatch::new().fill(Paint::Solid(GREEN)))
                        .number(TextPatch::new().color(RED))
                        .quote(PartPatch::new().margin(Edges::new(0.0, 8.0, 0.0, 8.0)))
                        .quote_label(TextPatch::new().color(GREEN))
                        .number_align(TitleAlign::End)
                        .list_indent(24.0)
                        .bullet_gap(2.0),
                ),
            ),
        )
        .resolve_current();
    let r = &theme.rich_text;
    assert_eq!(r.code.fill, Paint::Solid(RED));
    assert_eq!(r.code_label.color, BLUE);
    assert_eq!(r.bullet.fill, Paint::Solid(GREEN));
    assert_eq!(r.number.color, RED);
    assert_eq!(r.quote.margin, Edges::new(0.0, 8.0, 0.0, 8.0));
    assert_eq!(r.quote_label.color, GREEN);
    assert_eq!(r.number_align, Some(TitleAlign::End));
    assert_eq!((r.list_indent, r.bullet_gap), (Some(24.0), Some(2.0)));

    let rich_text = |patch: RichTextPatch| {
        ThemePatch::new().widget_rules(WidgetPatchMap::new().rich_text(patch))
    };
    assert_rejected(
        &rich_text(RichTextPatch::new().list_indent(-1.0)),
        "widgets.rich_text.list_indent",
        "negative",
    )?;
    assert_rejected(
        &rich_text(RichTextPatch::new().bullet_gap(-1.0)),
        "widgets.rich_text.bullet_gap",
        "negative",
    )?;

    let base = breeze();
    let scaled = patched([ThemePatch::new().spacing_scale(SCALE)]);
    assert_eq!(base.rich_text.list_indent, Some(40.0));
    assert_eq!(base.rich_text.bullet_gap, Some(3.0));
    assert_eq!(scaled.rich_text.list_indent, Some(40.0 * SCALE));
    assert_eq!(scaled.rich_text.bullet_gap, Some(3.0 * SCALE));
    Ok(())
}

/// A patch states rich text's headings, the six levels in order, and its rule, table, table cell,
/// table header, link and task box over a preset that states none of them (`adwaita`); a heading's
/// invalid value is refused at its level's index; a new UI family clears the headings' baseline
/// offset and line gap, which belong to the old face, and keeps their sizes: the walk's rescale of
/// each level, without which the six keep them.
#[test]
fn a_patch_states_rich_text_s_headings_and_blocks() -> Result<(), String> {
    let sizes = [30.0, 24.0, 20.0, 16.0, 14.0, 12.0];
    let theme = Theme::preset(Preset::Adwaita)
        .with_patch(
            ThemePatch::new().widget_rules(
                WidgetPatchMap::new().rich_text(
                    RichTextPatch::new()
                        .headings(sizes.map(|size| TextPatch::new().size_px(size)))
                        .rule(PartPatch::new().fill(Paint::Solid(RED)))
                        .table(PartPatch::new().margin(Edges::new(4.0, 0.0, 4.0, 0.0)))
                        .table_cell(PartPatch::new().padding(Edges::new(1.0, 2.0, 1.0, 2.0)))
                        .table_header(TextPatch::new().weight(700))
                        .link(TextPatch::new().color(BLUE))
                        .task_box(PartPatch::new().fill(Paint::Solid(GREEN))),
                ),
            ),
        )
        .resolve_current();
    let r = &theme.rich_text;
    let got: Vec<f32> = r.headings.iter().map(|heading| heading.size_px).collect();
    assert_eq!(got, sizes);
    assert_eq!(r.rule.fill, Paint::Solid(RED));
    assert_eq!(r.table.margin, Edges::new(4.0, 0.0, 4.0, 0.0));
    assert_eq!(r.table_cell.padding, Edges::new(1.0, 2.0, 1.0, 2.0));
    assert_eq!(r.table_header.weight, 700);
    assert_eq!(r.link.color, BLUE);
    assert_eq!(r.task_box.fill, Paint::Solid(GREEN));

    let bad = std::array::from_fn(|level| {
        if level == 2 {
            TextPatch::new().size_px(-1.0)
        } else {
            TextPatch::new()
        }
    });
    assert_rejected(
        &ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().rich_text(RichTextPatch::new().headings(bad))),
        "widgets.rich_text.headings[2].size_px",
        "negative",
    )?;

    let base = breeze();
    let renamed = patched([ThemePatch::new().font_family("Patch Sans")]);
    for (before, after) in base
        .rich_text
        .headings
        .iter()
        .zip(&renamed.rich_text.headings)
    {
        assert!(before.centre_baseline.is_some() && before.line_gap.is_some());
        assert_eq!((after.centre_baseline, after.line_gap), (None, None));
        assert_eq!(after.size_px, before.size_px);
    }
    Ok(())
}

/// `spacing_scale` scales a list row's icon inset, icon-to-text gap and the room the icon adds, as
/// it scales the row's padding, and not the icon's size.
#[test]
fn spacing_scale_scales_the_list_s_icon_inset_and_gap() {
    let base = breeze();
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]);
    let (Some(inset), Some(gap)) = (base.list.icon_inset, base.list.icon_text_gap) else {
        panic!("kde-breeze states the list's icon inset and gap");
    };
    assert_eq!(theme.list.icon_inset, Some(inset * SCALE));
    assert_eq!(theme.list.icon_text_gap, Some(gap * SCALE));
    assert_eq!(base.list.icon_room, Some(2.0));
    assert_eq!(theme.list.icon_room, Some(2.0 * SCALE));
    assert_eq!(theme.list.icon_size, base.list.icon_size);
}

/// `spacing_scale` scales the gap and the room of a combo box's row icon, as the list's.
#[test]
fn spacing_scale_scales_a_combo_box_s_row_icon_lengths() {
    let base = breeze();
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]);
    assert_eq!(base.combo_box.item_icon_text_gap, Some(6.0));
    assert_eq!(theme.combo_box.item_icon_text_gap, Some(6.0 * SCALE));
    assert_eq!(base.combo_box.item_icon_room, Some(2.0));
    assert_eq!(theme.combo_box.item_icon_room, Some(2.0 * SCALE));
}

/// `spacing_scale` scales a side bar item's icon inset, icon-to-text gap and icon room, as the
/// list's, and leaves a colour combo box's swatch, a control's own sizes (S §2).
#[test]
fn spacing_scale_scales_the_side_bar_s_icon_lengths_and_not_the_swatch() -> Result<(), String> {
    let base = breeze();
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]);
    let sidebar = &base.sidebar;
    for (before, after) in [
        (sidebar.icon_inset, theme.sidebar.icon_inset),
        (sidebar.icon_text_gap, theme.sidebar.icon_text_gap),
        (sidebar.icon_room, theme.sidebar.icon_room),
    ] {
        let before = before.ok_or("kde-breeze states the side bar's icon lengths")?;
        assert_eq!(after, Some(before * SCALE));
    }
    assert!(base.combo_box.swatch.is_some());
    assert_eq!(theme.combo_box.swatch, base.combo_box.swatch);
    Ok(())
}

/// `spacing_scale` scales the gap before a sorted header's arrow, as the list's other gaps, and
/// leaves the combo box list's negative margin as it is: it stands for a line's width, as a
/// negative padding does (S §2).
#[test]
fn spacing_scale_scales_the_sort_arrow_gap_and_not_a_negative_margin() {
    let base = breeze();
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]);
    assert_eq!(base.list.sort_arrow_gap, Some(4.0));
    assert_eq!(theme.list.sort_arrow_gap, Some(4.0 * SCALE));
    let query = StyleQuery::new(WidgetState::NONE);
    let margin = base.combo_box.list(query).margin;
    assert_eq!(margin, Edges::new(0.0, -1.0, 0.0, -1.0));
    assert_eq!(theme.combo_box.list(query).margin, margin);
    let padding = Edges::new(1.0, -1.0, 2.0, 3.0);
    let stated =
        ThemePatch::new().combo_box(ComboBoxRule::new().list(PartPatch::new().margin(padding)));
    let theme = patched([stated, ThemePatch::new().spacing_scale(SCALE)]);
    assert_eq!(
        theme.combo_box.list(query).margin,
        Edges::new(SCALE, -1.0, 2.0 * SCALE, 3.0 * SCALE)
    );
}

/// `spacing_scale` leaves a list container's padding as it is: kde-breeze's 1 is the frame's
/// blank pixel inside its line, part of the frame's width, and lines are not scaled (S §2); the
/// container's margin is scaled as any part's and its corners follow `corner_scale`.
#[test]
fn spacing_scale_leaves_the_list_container_s_padding() -> Result<(), String> {
    let base = breeze();
    let theme = patched([ThemePatch::new().corner_scale(SCALE).spacing_scale(SCALE)]);
    for state in [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::FOCUSED,
        WidgetState::DISABLED,
    ] {
        let query = ListQuery::new(state);
        let (before, after) = (base.list.container(query), theme.list.container(query));
        assert_eq!(before.padding, Edges::all(1.0), "{state:?}");
        assert_eq!(after.padding, before.padding, "{state:?}");
        assert_eq!(after.corners, scaled(before.corners, SCALE)?, "{state:?}");
    }
    let margin = Edges::new(1.0, 2.0, 3.0, 4.0);
    let stated = ThemePatch::new().list(ListRule::new().container(PartPatch::new().margin(margin)));
    let theme = patched([stated, ThemePatch::new().spacing_scale(SCALE)]);
    let container = theme.list.container(ListQuery::default());
    assert_eq!(container.margin, scaled_edges(margin));
    assert_eq!(container.padding, Edges::all(1.0));
    Ok(())
}

/// `spacing_scale` leaves a control's own sizes as they are: the spin box's step buttons,
/// the combo box's room after its text and its editable arrow's place, the slider's marks above
/// only and the spinner's icon sizes (S §2).
#[test]
fn spacing_scale_leaves_a_control_s_own_sizes() {
    let base = breeze();
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]);
    assert!(base.input.step_buttons.is_some());
    assert_eq!(theme.input.step_buttons, base.input.step_buttons);
    assert!(base.input.text_box_height.is_some());
    assert_eq!(theme.input.text_box_height, base.input.text_box_height);
    assert!(base.combo_box.text_end_room.is_some());
    assert_eq!(theme.combo_box.text_end_room, base.combo_box.text_end_room);
    assert!(base.combo_box.edit_arrow_inset.is_some());
    assert_eq!(
        theme.combo_box.edit_arrow_inset,
        base.combo_box.edit_arrow_inset
    );
    assert!(base.slider.tick_length_above_only.is_some());
    assert_eq!(
        theme.slider.tick_length_above_only,
        base.slider.tick_length_above_only
    );
    assert!(base.spinner.icon_sizes.is_some());
    assert_eq!(theme.spinner.icon_sizes, base.spinner.icon_sizes);
}

/// `spacing_scale` leaves the year entry's padding, which holds its raised frame's lines, and the
/// frame as they are; the box's margin is scaled as any part's and its corners follow
/// `corner_scale`.
#[test]
fn spacing_scale_leaves_the_year_entry_s_frame() -> Result<(), String> {
    let base = breeze().calendar;
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]).calendar;
    assert_ne!(base.year_popup.padding, Edges::ZERO);
    assert_eq!(theme.year_popup, base.year_popup);
    assert!(base.year_bevel.is_some());
    assert_eq!(theme.year_bevel, base.year_bevel);
    let margin = Edges::new(1.0, 2.0, 3.0, 4.0);
    let stated = ThemePatch::new().widget_rules(
        WidgetPatchMap::new().calendar(
            CalendarPatch::new().year_popup(
                PartPatch::new()
                    .margin(margin)
                    .corners(Corners::uniform(2.0)),
            ),
        ),
    );
    let scales = ThemePatch::new().corner_scale(SCALE).spacing_scale(SCALE);
    let popup = patched([stated, scales]).calendar.year_popup;
    assert_eq!(popup.margin, scaled_edges(margin));
    assert_eq!(popup.padding, base.year_popup.padding);
    assert_eq!(popup.corners, scaled(Corners::uniform(2.0), SCALE)?);
    Ok(())
}

/// The layout's section gap is scaled with the others.
#[test]
fn spacing_scale_scales_the_section_gap() {
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]);
    let gap = breeze().layout.section_gap;
    assert!(gap.is_some());
    assert_eq!(theme.layout.section_gap, gap.map(|gap| gap * SCALE));
}

/// `spacing_scale` scales a menu heading's padding and gap, the arrow's column and the label's
/// inset, but not the heading's least height, as it keeps every least size.
#[test]
fn spacing_scale_scales_the_menu_s_section_arrow_column_and_label_inset() {
    let base = breeze();
    let theme = patched([ThemePatch::new().spacing_scale(SCALE)]);
    let (Some(section), Some([from_end, width]), Some(inset)) = (
        base.menu.section,
        base.menu.arrow_column,
        base.menu.label_inset,
    ) else {
        panic!("kde-breeze states the menu's section, arrow column and label inset");
    };
    let scaled = theme.menu.section.unwrap_or(section);
    assert_eq!(scaled.padding, scaled_edges(section.padding));
    assert_eq!(scaled.gap, section.gap * SCALE);
    assert_eq!(scaled.min_height, section.min_height);
    assert_eq!(
        theme.menu.arrow_column,
        Some([from_end * SCALE, width * SCALE])
    );
    assert_eq!(theme.menu.label_inset, Some(inset * SCALE));
}

/// A combo box label patched to a larger font and a text line of `line`.
fn combo_box_label_line(line: f32) -> ThemePatch {
    ThemePatch::new()
        .combo_box(ComboBoxRule::new().label(TextPatch::new().size_px(20.0).line_height(line)))
}

/// kde-more.md K254: an editable combo box is max(text line + 2, 20) + 12 high, a length of the
/// label's line alone, so a patch that changes the line derives it again: 44 for a line of 30, 32
/// for one of 10; a patch that states the height keeps it, a later line too.
#[test]
fn an_editable_combo_box_s_height_follows_a_patched_label_line() {
    assert_eq!(breeze().combo_box.edit_height, Some(32.0));
    let theme = patched([combo_box_label_line(30.0)]);
    assert_eq!(theme.combo_box.label(WidgetState::NONE).line_height, 30.0);
    assert_eq!(theme.combo_box.edit_height, Some(44.0));
    assert_eq!(
        patched([combo_box_label_line(10.0)]).combo_box.edit_height,
        Some(32.0)
    );
    let stated = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().combo_box(ComboBoxPatch::new().edit_height(50.0)));
    for patches in [
        [stated.clone(), combo_box_label_line(40.0)],
        [combo_box_label_line(40.0), stated.clone()],
    ] {
        assert_eq!(patched(patches).combo_box.edit_height, Some(50.0));
    }
    let family = ThemePatch::new().font_family("Some Other Sans");
    assert_eq!(patched([family]).combo_box.edit_height, Some(32.0));
}

/// A length a patch states as a number that is not finite is ignored, as `apply_patch` ignores it
/// everywhere: it neither keeps the preset's length from following the text nor stands in its
/// place (round 7's model review, minor 1).
#[test]
fn a_length_stated_not_finite_is_not_stated() {
    let not_finite = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().combo_box(ComboBoxPatch::new().edit_height(f32::NAN)));
    let theme = patched([not_finite, combo_box_label_line(30.0)]);
    assert_eq!(theme.combo_box.edit_height, Some(44.0));
    let face = ThemePatch::new()
        .font_family("Some Other Sans")
        .widget_rules(
            WidgetPatchMap::new()
                .input(InputPatch::new().text_box_height(f32::INFINITY))
                .calendar(CalendarPatch::new().cell_min_height(f32::NAN)),
        );
    let theme = patched([face]);
    assert_eq!(theme.input.text_box_height, None);
    assert_eq!(theme.calendar.cell_min_height, None);
}

/// kde-more.md K182, K252: a tab's padding above and below its label comes from the tab's height,
/// which the face's font height gives, and the text line: in a tab of 30 with a line of 18, 4.999
/// above (6 less the selected tab's line, Breeze's pen 1.001, K440) and 6 below. A patch that
/// changes the label's line alone derives it again from the height and the new line: 2.999 and 4
/// for a line of 22. One that
/// changes the face, or a line that leaves no room above, takes it away (unstated), its sides
/// kept; a patch of the label's colour keeps it.
#[test]
fn a_tab_s_padding_above_and_below_goes_with_a_patched_label_face() {
    let rest = breeze().tab.tab(WidgetState::NONE);
    let vertical = PartStated::PADDING_TOP | PartStated::PADDING_BOTTOM;
    assert!(rest.stated.contains(vertical));
    assert_eq!((rest.padding.top, rest.padding.bottom), (6.0 - 1.001, 6.0));
    let label = |text: TextPatch| ThemePatch::new().tab(TabRule::new().label(text));
    let line = patched([label(TextPatch::new().line_height(22.0))])
        .tab
        .tab(WidgetState::NONE);
    assert!(line.stated.contains(vertical));
    assert_eq!((line.padding.top, line.padding.bottom), (4.0 - 1.001, 4.0));
    assert_eq!(
        (line.padding.left, line.padding.right),
        (rest.padding.left, rest.padding.right)
    );
    for patch in [
        label(TextPatch::new().size_px(20.0)),
        label(TextPatch::new().weight(700)),
        label(TextPatch::new().line_height(30.0)),
        label(TextPatch::new().line_height(22.0).weight(700)),
        ThemePatch::new().font_family("Some Other Sans"),
    ] {
        let tab = patched([patch.clone()]).tab.tab(WidgetState::NONE);
        assert!(!tab.stated.intersects(vertical), "{patch:?}");
        assert_eq!((tab.padding.top, tab.padding.bottom), (0.0, 0.0));
        assert_eq!(
            (tab.padding.left, tab.padding.right),
            (rest.padding.left, rest.padding.right)
        );
        assert!(
            tab.stated
                .contains(PartStated::PADDING_LEFT | PartStated::PADDING_RIGHT)
        );
    }
    let colour = patched([label(TextPatch::new().color(RED))]);
    assert_eq!(colour.tab.tab(WidgetState::NONE).padding, rest.padding);
    let own = Edges::new(2.0, 3.0, 4.0, 5.0);
    let stated = ThemePatch::new().tab(TabRule::new().tab(PartPatch::new().padding(own)));
    for patches in [
        [stated.clone(), label(TextPatch::new().line_height(22.0))],
        [stated.clone(), label(TextPatch::new().size_px(20.0))],
        [label(TextPatch::new().size_px(20.0)), stated.clone()],
    ] {
        let tab = patched(patches).tab.tab(WidgetState::NONE);
        assert_eq!(tab.padding, own);
        assert!(tab.stated.contains(vertical));
    }
}

/// kde-more.md K240, K187: a text field's text box and a calendar's least row height come from
/// the face's metrics, so a patch that changes that face takes them away; a patch that states
/// them keeps its own.
#[test]
fn a_text_box_and_a_calendar_row_go_with_a_patched_face() {
    let base = breeze();
    assert!(base.input.text_box_height.is_some());
    assert!(base.calendar.cell_min_height.is_some());
    let bigger = ThemePatch::new().input(InputRule::new().text(TextPatch::new().size_px(20.0)));
    let theme = patched([bigger.clone()]);
    assert_eq!(theme.input.text_box_height, None);
    assert_eq!(
        theme.calendar.cell_min_height,
        base.calendar.cell_min_height
    );
    let theme = patched([ThemePatch::new().font_family("Some Other Sans")]);
    assert_eq!(theme.input.text_box_height, None);
    assert_eq!(theme.calendar.cell_min_height, None);
    let same = patched([ThemePatch::new().font_family(base.typography.body.family.clone())]);
    assert_eq!(same.input.text_box_height, base.input.text_box_height);
    assert_eq!(same.calendar.cell_min_height, base.calendar.cell_min_height);
    let stated = ThemePatch::new()
        .font_family("Some Other Sans")
        .widget_rules(
            WidgetPatchMap::new()
                .input(InputPatch::new().text_box_height(21.0))
                .calendar(CalendarPatch::new().cell_min_height(28.0)),
        );
    let theme = patched([stated, bigger]);
    assert_eq!(theme.calendar.cell_min_height, Some(28.0));
    assert_eq!(theme.input.text_box_height, None);
}

/// A text field's text patched at rest.
fn field_text(text: TextPatch) -> ThemePatch {
    ThemePatch::new().input(InputRule::new().text(text))
}

/// kde-more.md K240: a text field's placeholder states no face, so it is drawn in the text's, and
/// its baseline offset belongs to that face: a patch that changes the text's family, size,
/// weight, slant or width at rest takes it away, unstated, in every state, as it takes the
/// text's; a colour, a line or the same family keeps it, and so does the placeholder's own offset
/// stated by the patch.
#[test]
fn a_placeholder_s_baseline_offset_goes_with_a_patched_text_face() {
    let base = breeze();
    let rest = |theme: &ResolvedTheme| theme.input.placeholder(WidgetState::NONE);
    assert!(rest(&base).centre_baseline.is_some());
    assert!(!rest(&base).stated.intersects(FACE_PROPS));
    for patch in [
        field_text(TextPatch::new().family(Arc::from("Some Other Sans"))),
        field_text(TextPatch::new().size_px(20.0)),
        field_text(TextPatch::new().weight(700)),
        field_text(TextPatch::new().style(FontStyle::Italic)),
        field_text(TextPatch::new().width(FontWidth::new(3))),
        ThemePatch::new().font_family("Some Other Sans"),
    ] {
        let theme = patched([patch.clone()]);
        assert_eq!(theme.input.text(WidgetState::NONE).centre_baseline, None);
        for state in [WidgetState::NONE, WidgetState::DISABLED] {
            let placeholder = theme.input.placeholder(state);
            assert_eq!(placeholder.centre_baseline, None, "{patch:?} {state:?}");
            assert_eq!(placeholder.line_gap, None, "{patch:?} {state:?}");
            assert_eq!(placeholder.color, base.input.placeholder(state).color);
        }
    }
    for patch in [
        field_text(TextPatch::new().color(RED)),
        field_text(TextPatch::new().line_height(22.0)),
        ThemePatch::new().font_family(base.typography.body.family.clone()),
        ThemePatch::new().monospace_family("Patch Mono"),
    ] {
        assert_eq!(rest(&patched([patch.clone()])), rest(&base), "{patch:?}");
    }
    let own = ThemePatch::new().input(
        InputRule::new()
            .text(TextPatch::new().size_px(20.0))
            .placeholder(TextPatch::new().centre_baseline(7.5)),
    );
    assert_eq!(rest(&patched([own])).centre_baseline, Some(7.5));
}

/// A rule of an earlier patch that restates the placeholder's baseline offset and line gap after a
/// weight belongs to the text's face with that weight: a later patch of the text's size takes
/// them away, and so does one of the text's weight, though the rule states its own (every offset
/// the placeholder had goes where the text's face changes).
#[test]
fn a_placeholder_rule_s_offset_goes_with_a_face_part_it_does_not_state() {
    let earlier = ThemePatch::new().input(
        InputRule::new().states(WidgetState::HOVER).placeholder(
            TextPatch::new()
                .weight(700)
                .centre_baseline(4.25)
                .line_gap(1.0),
        ),
    );
    let hovered = |theme: &ResolvedTheme| {
        let placeholder = theme.input.placeholder(WidgetState::HOVER);
        (
            placeholder.weight,
            placeholder.centre_baseline,
            placeholder.line_gap,
        )
    };
    assert_eq!(
        hovered(&patched([earlier.clone()])),
        (700, Some(4.25), Some(1.0))
    );
    let sized = patched([earlier.clone(), field_text(TextPatch::new().size_px(20.0))]);
    assert_eq!(hovered(&sized), (700, None, None));
    let bold = patched([earlier.clone(), field_text(TextPatch::new().weight(600))]);
    assert_eq!(hovered(&bold), (700, None, None));
    assert_eq!(
        bold.input.placeholder(WidgetState::NONE).centre_baseline,
        None
    );
}

/// A multi-line field's text box and its placeholder's offsets, stated by a patch, go with a
/// later patch of that field's text face as a single-line field's do; a patch of the single-line
/// field's text leaves them.
#[test]
fn a_text_area_s_text_box_and_placeholder_offsets_go_with_its_patched_text_face() {
    let area =
        |patch: InputPatch| ThemePatch::new().widget_rules(WidgetPatchMap::new().text_area(patch));
    let stated =
        area(InputPatch::new().text_box_height(21.0).rule(
            InputRule::new().placeholder(TextPatch::new().centre_baseline(5.0).line_gap(1.0)),
        ));
    let lengths = |theme: &ResolvedTheme| {
        let placeholder = theme.text_area.placeholder(WidgetState::NONE);
        (
            theme.text_area.text_box_height,
            placeholder.centre_baseline,
            placeholder.line_gap,
        )
    };
    let kept = (Some(21.0), Some(5.0), Some(1.0));
    assert_eq!(lengths(&patched([stated.clone()])), kept);
    let bigger =
        area(InputPatch::new().rule(InputRule::new().text(TextPatch::new().size_px(20.0))));
    assert_eq!(
        lengths(&patched([stated.clone(), bigger])),
        (None, None, None)
    );
    let single = field_text(TextPatch::new().size_px(20.0));
    assert_eq!(lengths(&patched([stated, single])), kept);
}

/// A placeholder that states no family is drawn in its field's text's: where an earlier patch
/// puts the text in another family and restates the placeholder's offsets, a new monospace family
/// keeps them; where it puts the text in the monospace family, a new monospace family takes them
/// away. A new UI family takes them away in both, as it renames the family the preset's text
/// states, which changes what decides the text's face (`Field::follow`). Both text fields alike.
#[test]
fn a_placeholder_s_offsets_follow_its_field_s_text_family() {
    let base = breeze();
    let mono = base.typography.monospace.family.clone();
    assert_ne!(mono, base.typography.body.family);
    type Field = fn(&ResolvedTheme) -> &InputWidget;
    type Patch = fn(InputRule) -> ThemePatch;
    let fields: [(Patch, Field); 2] = [
        (|rule| ThemePatch::new().input(rule), |theme| &theme.input),
        (
            |rule| {
                ThemePatch::new()
                    .widget_rules(WidgetPatchMap::new().text_area(InputPatch::new().rule(rule)))
            },
            |theme| &theme.text_area,
        ),
    ];
    for (rule, field) in fields {
        let earlier = |family: Arc<str>| {
            rule(
                InputRule::new()
                    .text(TextPatch::new().family(family))
                    .placeholder(TextPatch::new().centre_baseline(7.5).line_gap(1.0)),
            )
        };
        let offsets = |theme: &ResolvedTheme| {
            let placeholder = field(theme).placeholder(WidgetState::NONE);
            (placeholder.centre_baseline, placeholder.line_gap)
        };
        let kept = (Some(7.5), Some(1.0));
        let new_ui = ThemePatch::new().font_family("Patch Sans");
        let new_mono = ThemePatch::new().monospace_family("Patch Mono");
        let other = earlier(Arc::from("Field Sans"));
        assert_eq!(offsets(&patched([other.clone()])), kept);
        assert_eq!(offsets(&patched([other.clone(), new_mono.clone()])), kept);
        assert_eq!(offsets(&patched([other, new_ui.clone()])), (None, None));
        let monospace = earlier(mono.clone());
        assert_eq!(offsets(&patched([monospace.clone()])), kept);
        assert_eq!(offsets(&patched([monospace.clone(), new_ui])), (None, None));
        let theme = patched([monospace, new_mono]);
        assert_eq!(&*field(&theme).text(WidgetState::NONE).family, "Patch Mono");
        assert_eq!(offsets(&theme), (None, None));
    }
}

/// Where an earlier patch puts a field's text in the monospace family only in a state, or only in
/// a variant, and restates the placeholder's offsets there, a new monospace family takes them
/// away, and so does a new UI family, as it renames the family the preset's text states at rest,
/// which changes what decides the text's face (`Field::follow`). Both text fields alike.
#[test]
fn a_placeholder_rule_s_offsets_follow_its_field_s_text_family_where_it_applies() {
    let base = breeze();
    let mono = base.typography.monospace.family.clone();
    assert_ne!(mono, base.typography.body.family);
    type Field = fn(&ResolvedTheme) -> &InputWidget;
    type Patch = fn(InputRule) -> ThemePatch;
    let fields: [(Patch, Field); 2] = [
        (|rule| ThemePatch::new().input(rule), |theme| &theme.input),
        (
            |rule| {
                ThemePatch::new()
                    .widget_rules(WidgetPatchMap::new().text_area(InputPatch::new().rule(rule)))
            },
            |theme| &theme.text_area,
        ),
    ];
    type Limit = fn(InputRule) -> InputRule;
    let wheres: [(Limit, InputQuery); 2] = [
        (
            |rule| rule.states(WidgetState::FOCUSED),
            InputQuery::new(WidgetState::FOCUSED),
        ),
        (
            |rule| rule.variant(InputVariant::Search),
            InputQuery::from(InputVariant::Search),
        ),
    ];
    for (rule, field) in fields {
        for (limit, query) in wheres {
            let earlier = rule(limit(
                InputRule::new()
                    .text(TextPatch::new().family(mono.clone()))
                    .placeholder(TextPatch::new().centre_baseline(7.5).line_gap(1.0)),
            ));
            let offsets = |theme: &ResolvedTheme, query: InputQuery| {
                let placeholder = field(theme).placeholder(query);
                (placeholder.centre_baseline, placeholder.line_gap)
            };
            let kept = (Some(7.5), Some(1.0));
            assert_eq!(offsets(&patched([earlier.clone()]), query), kept);
            let ui = patched([earlier.clone(), ThemePatch::new().font_family("Patch Sans")]);
            assert_eq!(offsets(&ui, query), (None, None), "{query:?}");
            let new_mono = patched([earlier, ThemePatch::new().monospace_family("Patch Mono")]);
            assert_eq!(&*field(&new_mono).text(query).family, "Patch Mono");
            assert_eq!(offsets(&new_mono, query), (None, None), "{query:?}");
        }
    }
}

/// Where a field's text states no family, its placeholder is drawn in the body's, and nothing
/// that decides the text's face changes under a family patch: the walk over the families takes
/// the placeholder's offsets away where it replaces the body's family and keeps them where it
/// replaces only the monospace one, and a placeholder rule that states the monospace family loses
/// its own to a new monospace family. Both text fields alike.
#[test]
fn a_placeholder_s_offsets_follow_the_body_s_family_where_its_text_states_none() {
    let mut base = breeze();
    let mono = base.typography.monospace.family.clone();
    assert_ne!(mono, base.typography.body.family);
    for field in [&mut base.input, &mut base.text_area] {
        field.text = RuleBuilder::new(TextStyle::default()).build();
    }
    let apply = |patches: &[ThemePatch]| {
        let mut theme = base.clone();
        for patch in patches {
            theme.apply_patch(patch);
        }
        theme
    };
    let kept = (Some(RULE_OFFSETS.0), Some(RULE_OFFSETS.1));
    let new_ui = ThemePatch::new().font_family("Patch Sans");
    let new_mono = ThemePatch::new().monospace_family("Patch Mono");
    for (name, rule, field) in text_fields() {
        let text = field(&base).text(WidgetState::NONE);
        assert!(!text.stated.contains(TextStated::FAMILY), "{name}");
        let earlier = rule(InputRule::new().placeholder(rule_offsets()));
        let offsets =
            |patches: &[ThemePatch]| placeholder_offsets(field(&apply(patches)), WidgetState::NONE);
        assert_eq!(offsets(std::slice::from_ref(&earlier)), kept, "{name}");
        assert_eq!(
            offsets(&[earlier.clone(), new_ui.clone()]),
            (None, None),
            "{name}"
        );
        assert_eq!(offsets(&[earlier, new_mono.clone()]), kept, "{name}");
        let own = rule(
            InputRule::new().placeholder(
                TextPatch::new()
                    .family(mono.clone())
                    .centre_baseline(RULE_OFFSETS.0)
                    .line_gap(RULE_OFFSETS.1),
            ),
        );
        assert_eq!(offsets(std::slice::from_ref(&own)), kept, "{name}");
        let theme = apply(&[own, new_mono.clone()]);
        let placeholder = field(&theme).placeholder(WidgetState::NONE);
        assert_eq!(&*placeholder.family, "Patch Mono", "{name}");
        assert_eq!(
            placeholder_offsets(field(&theme), WidgetState::NONE),
            (None, None),
            "{name}"
        );
    }
}

/// A patch of one rule of a text field.
type FieldRule = fn(InputRule) -> ThemePatch;
/// A text field of a theme.
type FieldOf = fn(&ResolvedTheme) -> &InputWidget;
/// A text field's rule limited to where it applies.
type RuleLimit = fn(InputRule) -> InputRule;

/// The single-line and the multi-line text field, each its patch of a rule and the field.
fn text_fields() -> [(&'static str, FieldRule, FieldOf); 2] {
    [
        (
            "input",
            |rule| ThemePatch::new().input(rule),
            |theme| &theme.input,
        ),
        (
            "text_area",
            |rule| {
                ThemePatch::new()
                    .widget_rules(WidgetPatchMap::new().text_area(InputPatch::new().rule(rule)))
            },
            |theme| &theme.text_area,
        ),
    ]
}

/// A placeholder's baseline offset and line gap in `query`.
fn placeholder_offsets(
    field: &InputWidget,
    query: impl Into<InputQuery>,
) -> (Option<f32>, Option<f32>) {
    let placeholder = field.placeholder(query);
    (placeholder.centre_baseline, placeholder.line_gap)
}

/// The offsets the tests' earlier patch states on a placeholder at rest: test inputs.
const REST_OFFSETS: (f32, f32) = (5.25, 0.75);

/// The earlier patch that states a placeholder's offsets at rest, [`REST_OFFSETS`].
fn rest_offsets(rule: FieldRule) -> ThemePatch {
    rule(
        InputRule::new().placeholder(
            TextPatch::new()
                .centre_baseline(REST_OFFSETS.0)
                .line_gap(REST_OFFSETS.1),
        ),
    )
}

/// The patches of a text's face part, each one part.
fn face_parts() -> [TextPatch; 5] {
    [
        TextPatch::new().family(Arc::from("Field Sans")),
        TextPatch::new().weight(700),
        TextPatch::new().size_px(20.0),
        TextPatch::new().style(FontStyle::Italic),
        TextPatch::new().width(FontWidth::new(3)),
    ]
}

/// A rule limited to the focused state or to the search field, and the least query it applies
/// to.
fn limits() -> [(RuleLimit, InputQuery); 2] {
    [
        (
            |rule| rule.states(WidgetState::FOCUSED),
            InputQuery::new(WidgetState::FOCUSED),
        ),
        (
            |rule| rule.variant(InputVariant::Search),
            InputQuery::from(InputVariant::Search),
        ),
    ]
}

/// A patch that changes a field's text face only in a state or a variant takes away the
/// placeholder's offsets that were there before it, the preset's and an earlier patch's, also
/// where the patch applies: the placeholder is drawn in that changed face there.
#[test]
fn a_placeholder_s_offsets_go_with_its_text_s_face_patched_in_a_state_or_a_variant() {
    assert!(
        placeholder_offsets(&breeze().input, WidgetState::NONE)
            .0
            .is_some()
    );
    for (name, rule, field) in text_fields() {
        for (limit, query) in limits() {
            for part in face_parts() {
                let later = rule(limit(InputRule::new().text(part.clone())));
                let earlier = rest_offsets(rule);
                let before = placeholder_offsets(field(&patched([earlier.clone()])), query);
                assert_eq!(before, (Some(REST_OFFSETS.0), Some(REST_OFFSETS.1)));
                for theme in [patched([later.clone()]), patched([earlier, later])] {
                    assert_eq!(
                        placeholder_offsets(field(&theme), query),
                        (None, None),
                        "{name} {query:?} {part:?}"
                    );
                }
            }
        }
    }
}

/// The offsets the tests' patches state on a placeholder's rule: test inputs.
const RULE_OFFSETS: (f32, f32) = (7.5, 1.0);

/// A placeholder patch that states [`RULE_OFFSETS`].
fn rule_offsets() -> TextPatch {
    TextPatch::new()
        .centre_baseline(RULE_OFFSETS.0)
        .line_gap(RULE_OFFSETS.1)
}

/// The rule an earlier patch states: a focused field's text in the monospace family and the
/// placeholder's offsets there.
fn focused_monospace(rule: FieldRule, mono: &Arc<str>) -> ThemePatch {
    rule(
        InputRule::new()
            .states(WidgetState::FOCUSED)
            .text(TextPatch::new().family(mono.clone()))
            .placeholder(rule_offsets()),
    )
}

/// Where an earlier patch puts a focused field's text in the monospace family and states the
/// placeholder's offsets there, a new monospace family takes them away, and no offset from before
/// shows through in their place: not the preset's, not an earlier patch's at rest.
#[test]
fn a_new_monospace_family_leaves_a_focused_placeholder_no_offset() {
    let base = breeze();
    let mono = base.typography.monospace.family.clone();
    assert_ne!(mono, base.typography.body.family);
    let new_mono = ThemePatch::new().monospace_family("Patch Mono");
    for (name, rule, field) in text_fields() {
        let earlier = focused_monospace(rule, &mono);
        for before in [vec![earlier.clone()], vec![rest_offsets(rule), earlier]] {
            assert_eq!(
                placeholder_offsets(field(&patched(before.clone())), WidgetState::FOCUSED),
                (Some(RULE_OFFSETS.0), Some(RULE_OFFSETS.1))
            );
            let theme = patched(before.into_iter().chain([new_mono.clone()]));
            assert_eq!(
                &*field(&theme).text(WidgetState::FOCUSED).family,
                "Patch Mono"
            );
            assert_eq!(
                placeholder_offsets(field(&theme), WidgetState::FOCUSED),
                (None, None),
                "{name}"
            );
        }
    }
}

/// A placeholder rule's offsets go where a later patch changes its text's face in a query the
/// rule applies to, also one that needs more states than the rule.
#[test]
fn a_placeholder_rule_s_offsets_go_with_a_text_face_patched_in_more_states() {
    let both = WidgetState::FOCUSED | WidgetState::HOVER;
    for (name, rule, field) in text_fields() {
        let earlier = rule(
            InputRule::new()
                .states(WidgetState::FOCUSED)
                .placeholder(rule_offsets()),
        );
        assert_eq!(
            placeholder_offsets(field(&patched([earlier.clone()])), both),
            (Some(RULE_OFFSETS.0), Some(RULE_OFFSETS.1))
        );
        let later = rule(
            InputRule::new()
                .states(both)
                .text(TextPatch::new().weight(700)),
        );
        let theme = patched([earlier, later]);
        assert_eq!(field(&theme).text(both).weight, 700);
        assert_eq!(
            placeholder_offsets(field(&theme), both),
            (None, None),
            "{name}"
        );
    }
}

/// The face a placeholder is drawn in: the parts of the face it states, the others its text's,
/// the family the body's where neither states one.
fn placeholder_face(
    theme: &ResolvedTheme,
    field: &InputWidget,
    query: InputQuery,
) -> (Arc<str>, f32, u16, FontStyle, FontWidth) {
    let placeholder = field.placeholder(query);
    let text = field.text(query);
    let from = |part: TextStated| {
        if placeholder.stated.contains(part) {
            &placeholder
        } else {
            &text
        }
    };
    let family = [&placeholder, &text]
        .into_iter()
        .find(|style| style.stated.contains(TextStated::FAMILY))
        .map_or(&theme.typography.body.family, |style| &style.family)
        .clone();
    (
        family,
        from(TextStated::SIZE_PX).size_px,
        from(TextStated::WEIGHT).weight,
        from(TextStated::STYLE).style,
        from(TextStated::WIDTH).width,
    )
}

/// The patches a field's placeholder has its offsets at rest after: none where the preset states
/// them, and an earlier patch's ([`rest_offsets`]).
fn seeds(rule: FieldRule, field: FieldOf) -> Vec<Vec<ThemePatch>> {
    [vec![], vec![rest_offsets(rule)]]
        .into_iter()
        .filter(|seed| {
            placeholder_offsets(field(&patched(seed.clone())), WidgetState::NONE)
                .0
                .is_some()
        })
        .collect()
}

/// The queries the tests read a field in: states alone and together, in each variant.
fn field_queries() -> Vec<InputQuery> {
    let states = [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::FOCUSED,
        WidgetState::FOCUSED | WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::DISABLED,
    ];
    let variants = [
        InputVariant::Standard,
        InputVariant::Outlined,
        InputVariant::Filled,
        InputVariant::Search,
        InputVariant::Borderless,
    ];
    states
        .into_iter()
        .flat_map(|state| {
            variants
                .into_iter()
                .map(move |variant| InputQuery::new(state).variant(variant))
        })
        .collect()
}

/// Wherever a placeholder keeps the offsets it had at rest before a sequence of patches, it is
/// drawn in the face it was drawn in at rest then: over a grid of states and variants, for
/// patches of the text's face in a state or a variant, of the families, of a colour and a line,
/// and of the placeholder's own rules.
#[test]
fn a_placeholder_keeps_its_rest_offsets_only_where_it_keeps_its_rest_face() {
    let base = breeze();
    let mono = base.typography.monospace.family.clone();
    let new_mono = ThemePatch::new().monospace_family("Patch Mono");
    let mut matched = 0;
    for (name, rule, field) in text_fields() {
        let mut sequences: Vec<Vec<ThemePatch>> = limits()
            .into_iter()
            .flat_map(|(limit, _)| {
                face_parts()
                    .into_iter()
                    .map(move |part| vec![rule(limit(InputRule::new().text(part)))])
            })
            .collect();
        sequences.extend([
            vec![focused_monospace(rule, &mono), new_mono.clone()],
            vec![
                rule(
                    InputRule::new()
                        .states(WidgetState::FOCUSED)
                        .placeholder(rule_offsets()),
                ),
                rule(
                    InputRule::new()
                        .states(WidgetState::FOCUSED | WidgetState::HOVER)
                        .text(TextPatch::new().weight(700)),
                ),
            ],
            vec![
                rule(InputRule::new().text(TextPatch::new().family(mono.clone()))),
                new_mono.clone(),
            ],
            vec![ThemePatch::new().font_family("Patch Sans")],
            vec![new_mono.clone()],
            vec![rule(InputRule::new().text(TextPatch::new().color(RED)))],
            vec![rule(
                InputRule::new().text(TextPatch::new().line_height(22.0)),
            )],
            vec![rule(
                InputRule::new()
                    .states(WidgetState::HOVER)
                    .placeholder(TextPatch::new().style(FontStyle::Italic)),
            )],
        ]);
        for seed in seeds(rule, field) {
            let before = patched(seed.clone());
            let rest_query = InputQuery::new(WidgetState::NONE);
            let rest = placeholder_offsets(field(&before), rest_query);
            let rest_face = placeholder_face(&before, field(&before), rest_query);
            for (at, sequence) in sequences.iter().enumerate() {
                let theme = patched(seed.iter().chain(sequence).cloned());
                for query in field_queries() {
                    if placeholder_offsets(field(&theme), query) == rest {
                        matched += 1;
                        assert_eq!(
                            placeholder_face(&theme, field(&theme), query),
                            rest_face,
                            "{name}, {} seed patches, sequence {at}, {query:?}",
                            seed.len()
                        );
                    }
                }
            }
        }
    }
    assert!(matched > 0);
}

/// A patch that leaves a field's text face as it was keeps the placeholder's offsets in every
/// query: a colour, a line, the same UI family, a monospace family the text is not in, a patch
/// of the other field; and so do the offsets a patch's own rules state, and the rest offsets
/// beside a placeholder rule of the patch that changes its face where it applies.
#[test]
fn a_placeholder_keeps_its_offsets_where_its_text_s_face_stays() {
    let base = breeze();
    let fields = text_fields();
    for (name, rule, field) in fields {
        let others = fields
            .into_iter()
            .filter(|(other, ..)| *other != name)
            .map(|(_, other, _)| other(InputRule::new().text(TextPatch::new().size_px(20.0))));
        let patches: Vec<ThemePatch> = [
            rule(InputRule::new().text(TextPatch::new().color(RED))),
            rule(InputRule::new().text(TextPatch::new().line_height(22.0))),
            ThemePatch::new().font_family(base.typography.body.family.clone()),
            ThemePatch::new().monospace_family("Patch Mono"),
        ]
        .into_iter()
        .chain(others)
        .collect();
        for seed in seeds(rule, field) {
            let before = patched(seed.clone());
            for patch in &patches {
                let theme = patched(seed.iter().chain([patch]).cloned());
                for query in field_queries() {
                    assert_eq!(
                        placeholder_offsets(field(&theme), query),
                        placeholder_offsets(field(&before), query),
                        "{name} {patch:?} {query:?}"
                    );
                }
            }
            let own = |limit: RuleLimit| {
                rule(limit(
                    InputRule::new()
                        .text(TextPatch::new().size_px(20.0))
                        .placeholder(rule_offsets()),
                ))
            };
            let theme = patched(seed.iter().chain([&own(|rule| rule)]).cloned());
            assert_eq!(
                placeholder_offsets(field(&theme), WidgetState::NONE),
                (Some(RULE_OFFSETS.0), Some(RULE_OFFSETS.1))
            );
            let focused = |rule: InputRule| rule.states(WidgetState::FOCUSED);
            let theme = patched(seed.iter().chain([&own(focused)]).cloned());
            assert_eq!(
                placeholder_offsets(field(&theme), WidgetState::FOCUSED),
                (Some(RULE_OFFSETS.0), Some(RULE_OFFSETS.1))
            );
            let italic = rule(
                InputRule::new()
                    .states(WidgetState::HOVER)
                    .placeholder(TextPatch::new().style(FontStyle::Italic)),
            );
            let theme = patched(seed.iter().chain([&italic]).cloned());
            assert_eq!(
                placeholder_offsets(field(&theme), WidgetState::NONE),
                placeholder_offsets(field(&before), WidgetState::NONE)
            );
            assert_eq!(
                placeholder_offsets(field(&theme), WidgetState::HOVER),
                (None, None)
            );
        }
    }
}

/// A rule's offsets go with a family another rule of the same text states where both apply: an
/// earlier patch puts a hovered button's label in the monospace family in one rule and states
/// its offsets in another; a new monospace family takes the offsets away.
#[test]
fn a_rule_s_offsets_go_with_a_family_another_rule_of_its_text_states() {
    let base = breeze();
    let mono = base.typography.monospace.family.clone();
    let hover = |label: TextPatch| ButtonRule::new().states(WidgetState::HOVER).label(label);
    let earlier = ThemePatch::new()
        .button(hover(TextPatch::new().family(mono.clone())))
        .button(hover(rule_offsets()));
    let hovered = |theme: &ResolvedTheme| {
        let label = theme.button.label(ButtonQuery::new(WidgetState::HOVER));
        (label.family, label.centre_baseline, label.line_gap)
    };
    assert_eq!(
        hovered(&patched([earlier.clone()])),
        (mono, Some(RULE_OFFSETS.0), Some(RULE_OFFSETS.1))
    );
    assert_eq!(
        hovered(&patched([
            earlier,
            ThemePatch::new().monospace_family("Patch Mono")
        ])),
        (Arc::from("Patch Mono"), None, None)
    );
}

/// A rule that states its own family and its offsets after it keeps them where a family patch
/// replaces a family another rule of the same text states: wherever it applies its text is in
/// its own family, which the patch does not replace.
#[test]
fn a_rule_that_states_its_own_family_keeps_its_offsets_where_another_rule_s_family_goes() {
    let base = breeze();
    let mono = base.typography.monospace.family.clone();
    let earlier = ThemePatch::new()
        .button(
            ButtonRule::new()
                .states(WidgetState::HOVER)
                .label(TextPatch::new().family(mono.clone())),
        )
        .button(
            ButtonRule::new().states(WidgetState::SELECTED).label(
                TextPatch::new()
                    .family(Arc::from("Rule Sans"))
                    .centre_baseline(RULE_OFFSETS.0)
                    .line_gap(RULE_OFFSETS.1),
            ),
        );
    let label = |theme: &ResolvedTheme, states: WidgetState| {
        let label = theme.button.label(ButtonQuery::new(states));
        (label.family, label.centre_baseline, label.line_gap)
    };
    let own = (
        Arc::from("Rule Sans"),
        Some(RULE_OFFSETS.0),
        Some(RULE_OFFSETS.1),
    );
    let both = WidgetState::HOVER | WidgetState::SELECTED;
    assert_eq!(label(&patched([earlier.clone()]), both), own);
    let theme = patched([earlier, ThemePatch::new().monospace_family("Patch Mono")]);
    assert_eq!(label(&theme, WidgetState::HOVER).0, Arc::from("Patch Mono"));
    for states in [WidgetState::SELECTED, both] {
        assert_eq!(label(&theme, states), own, "{states:?}");
    }
}

/// A list's `selected_edge_fills` hold under the fills probes Q29 and Q32 read them under
/// (kde-more.md K715, K747; the reviews of core rounds 51, S2, and 52, M1): a patch whose list rule states a fill of
/// the view, a row or the highlight takes kde-breeze's away, under any state set of the view
/// (focused, hovered) and any axis (a surface), and the ones a patch stated itself where a later
/// patch states those fills again; a patch that states its own keeps them; one whose rule states
/// no such fill, requires a state of the row the edge fills are not read in, or names a variant
/// other than a table keeps kde-breeze's.
#[test]
fn a_patch_that_changes_a_table_s_fills_takes_the_edge_fills_away() {
    use crate::RowEdge;
    use crate::query::{ListKind, Surface};
    let base = breeze();
    let query = ListQuery::new(WidgetState::SELECTED).variant(ListKind {
        variant: ListVariant::Table,
        alternate: true,
    });
    let edge = |theme: &ResolvedTheme| {
        theme
            .list
            .selected_edge_fill(query, 0.75, RowEdge::Bottom, 0.75)
    };
    assert!(edge(&base).is_some());
    let fill = |color| PartPatch::new().fill(Paint::Solid(color));
    let changing = |color| {
        [
            ListRule::new()
                .states(WidgetState::SELECTED)
                .highlight(fill(color)),
            ListRule::new()
                .states(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW)
                .highlight(fill(color)),
            ListRule::new().alternate(true).row(fill(color)),
            ListRule::new()
                .variant(ListVariant::Table)
                .alternate(false)
                .row(fill(color)),
            ListRule::new().container(fill(color)),
            ListRule::new()
                .states(WidgetState::FOCUSED)
                .container(fill(color)),
            ListRule::new()
                .states(WidgetState::HOVER)
                .container(fill(color)),
            ListRule::new().surface(Surface::View).row(fill(color)),
        ]
    };
    let own: Arc<[SelectedEdgeFill]> = Arc::from([SelectedEdgeFill::new(
        0.75,
        RowEdge::Bottom,
        0.75,
        GREEN,
        BLUE,
    )]);
    for (index, (rule, later)) in changing(RED).into_iter().zip(changing(GREEN)).enumerate() {
        let theme = patched([ThemePatch::new().list(rule.clone())]);
        assert_eq!(theme.list.selected_edge_fills, None, "{index}");
        assert_eq!(edge(&theme), None, "{index}");
        let stated = ThemePatch::new().widget_rules(
            WidgetPatchMap::new()
                .list(ListPatch::new().selected_edge_fills(own.clone()).rule(rule)),
        );
        let theme = patched([stated.clone()]);
        assert_eq!(theme.list.selected_edge_fills, Some(own.clone()), "{index}");
        let theme = patched([stated, ThemePatch::new().list(later)]);
        assert_eq!(theme.list.selected_edge_fills, None, "{index}");
    }
    let leaving = [
        ListRule::new().header(fill(RED)),
        ListRule::new()
            .states(WidgetState::SELECTED | WidgetState::HOVER)
            .highlight(fill(RED)),
        ListRule::new()
            .variant(ListVariant::Plain)
            .highlight(fill(RED)),
        ListRule::new()
            .variant(ListVariant::Sidebar)
            .container(fill(RED)),
        ListRule::new()
            .states(WidgetState::SELECTED | WidgetState::DISABLED)
            .row(fill(RED)),
    ];
    for (index, rule) in leaving.into_iter().enumerate() {
        let theme = patched([ThemePatch::new().list(rule)]);
        assert_eq!(
            theme.list.selected_edge_fills, base.list.selected_edge_fills,
            "{index}"
        );
    }
}
