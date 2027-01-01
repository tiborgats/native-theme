//! The button variants and the switch colour that read the native theme,
//! from the 0.8.0 model: each takes the 0.8.0 [`ResolvedTheme`] and returns
//! its value, or the [`Unmapped`](super::Unmapped) source it lacks;
//! [`ghost_button`] takes the place of [`crate::toolkit::variants`]' function of its
//! name, which reads the installed theme.
//!
//! [`ghost_button`] adds to [`crate::toolkit::variants::ghost_button`], which reads
//! only the installed theme, the flat button's hovered outline and label. Each
//! variant below takes, as its 0.7.2 counterpart does, its other colours from
//! that installed theme.

use gpui::{App, Hsla};
use gpui_component::ActiveTheme as _;
use gpui_component::button::ButtonCustomVariant;
use native_theme::ResolvedTheme;

use super::{Mapped, builders};
use crate::toolkit::variants::{
    ToolbarButtonStates, bordered_button_from, default_button_from, toolbar_button_from,
};

/// The colour for gpui-component's `Switch::color`, its checked track: the
/// checked switch's track fill, `switch.track(CHECKED).fill`.
///
/// Upstream fills a checked `Switch` with `tokens.primary` unless it is handed
/// a colour (`src/switch.rs:113-118`, `:193-196`), and `ThemeColor` has only
/// `switch` and `switch_thumb`, so no token carries this value. It is read
/// from the resolved theme, not from the installed one.
///
/// The connector's own `widgets::Switch` (feature `widgets`) draws the
/// checked track from the theme itself.
pub fn switch_color(r: &ResolvedTheme) -> Mapped<Hsla> {
    builders::switch_color(r)
}

/// A gpui-component `Button` with the platform's hover and press border,
/// `button.body(HOVER).stroke.color`, which the stock `Default` variant
/// cannot take: it draws the `input` token there (gpui-component 0.10.0
/// button/button.rs:1100-1102). `None` where no rule of the theme states a
/// hovered button's stroke (its `from_state` bit, 0.8.0 spec §2); the caller then
/// keeps the `Default` variant.
///
/// At rest the Button takes the Default Button's rest fill
/// (`cx.theme().button`), which the variant does not give; selected, no rest
/// fill, as upstream fills it with the variant's `active`; disabled,
/// [`geometry::button_disabled`](super::geometry::button_disabled)'s fill
/// replaces the rest fill.
///
/// Under the pointer the label is the push button's hovered label,
/// `button.label(HOVER).color`, where a rule states it for the state, else
/// the Default Button's text; pressed it keeps that text. A theme that
/// states the hovered label but no hovered stroke gets `None` all the same:
/// a custom variant draws its colour as a border, so a variant built for
/// the label alone would add an edge the theme does not state, and the
/// stock `Default` variant keeps its text colour.
pub fn bordered_button(r: &ResolvedTheme, cx: &App) -> Mapped<Option<ButtonCustomVariant>> {
    Ok(match builders::hover_border(r)? {
        Some(edge) => bordered_button_from(Some(edge), builders::hover_label(r)?, cx),
        None => None,
    })
}

/// A toolbar's flat button: the toolbar button states `r` states, over
/// [`crate::toolkit::variants::ghost_button`]; a hovered or pressed fill no rule
/// states is gpui-component's own toolbar button's (0.8.0 spec §10, rule 0), the
/// ghost's `accent` and `button_active`, not the flat button's.
///
/// A toolbar button is a variant of its own because the platform states a
/// toolbar button's hover, pressed and checked fills apart from a flat
/// button's (`toolbar.button(HOVER).fill`, `toolbar.button(PRESSED).fill`,
/// `toolbar.button(CHECKED).fill`).
///
/// Where the theme states the hover outline,
/// `toolbar.button(HOVER).stroke.color`, it is the variant's `color`, which
/// upstream draws as the border in every state. So the variant goes with its
/// companion [`geometry::toolbar_button_rest`](super::geometry::toolbar_button_rest):
/// without it upstream mixes that colour toward transparent into the
/// button's fill at rest (gpui-component 0.10.0 `button/button.rs:1044`) and
/// lays out no border width for a custom variant (0.10.0
/// `button/button.rs:727-732`), so the button is tinted at rest and no edge
/// shows under the pointer. The caller pads the Button with
/// `button.body(NONE)`'s padding, which that builder assumes, and then
/// refines it with the builder.
///
/// Under the pointer the label is the toolbar button's hovered label,
/// `toolbar.button_label(HOVER).color`, where a rule states it for the
/// state, else the variant's foreground; pressed it keeps the foreground.
///
/// A checked toolbar button (`Button::selected(true)`) takes
/// [`geometry::toolbar_button_checked`](super::geometry::toolbar_button_checked)
/// after the rest refinement: a custom variant fills a selected Button with
/// its pressed colour and has no checked colour of its own, and upstream
/// replays every refinement over the selected state, so the rest one applied
/// last would cover the checked fill.
///
/// Such a Button goes into gpui-component's `Toolbar` or `ToolbarGroup` by
/// `content(..)`, not `child(..)`: `child` prepares a Button for the toolbar
/// by `.ghost().compact()` (gpui-component 0.10.0 `toolbar.rs:17-22`,
/// `:71-74`; `button/button.rs:597-599`), which replaces the custom variant
/// (`with_variant`, 0.10.0 `button/button.rs:603-606`).
pub fn toolbar_button(r: &ResolvedTheme, cx: &App) -> Mapped<ButtonCustomVariant> {
    let stated = builders::toolbar_button_states(r)?;
    let own = own_toolbar_states(cx);
    Ok(toolbar_button_from(
        ToolbarButtonStates {
            hover: stated.hover.or(own.hover),
            hover_border: stated.hover_border,
            active: stated.active.or(own.active),
            hover_foreground: stated.hover_foreground,
        },
        cx,
    ))
}

/// gpui-component's own toolbar button's hovered and pressed fills, read
/// from the installed theme: a Button its `Toolbar` lays out by `child` is
/// made a ghost one (`Button::prepare_for_toolbar`, gpui-component 0.10.0
/// `button/button.rs:596-598`; `toolbar.rs:17-22`), hovered in
/// `tokens.accent`, at half its alpha in a dark theme (`:1226-1233`), and
/// pressed in `tokens.button_active` (`:1281`). Its label and its rest fill
/// and border are [`crate::toolkit::variants::ghost_button`]'s already: the ghost's
/// text is `secondary_foreground` (`:1065`), its fill and border
/// transparent (`:1043`, `:1133`). No outline and no hovered label is its
/// own.
fn own_toolbar_states(cx: &App) -> ToolbarButtonStates {
    let theme = cx.theme();
    let accent = Hsla::from(theme.tokens.accent);
    let hover = if theme.mode.is_dark() {
        accent.opacity(0.5)
    } else {
        accent
    };
    ToolbarButtonStates {
        hover: Some(hover),
        hover_border: None,
        active: Some(Hsla::from(theme.tokens.button_active)),
        hover_foreground: None,
    }
}

/// A dialog's default button where the theme gives it a look of its own
/// (`button.body(DEFAULT).fill`, KDE): `None` where no rule of the theme
/// states the default button's fill, and the caller builds the primary button
/// (`.primary()`), as macOS and Windows draw it. A theme that states the
/// default button's hovered label but not that fill gets `None` all the same:
/// a custom variant draws its colour as a border, so a variant built for the
/// label alone would add an edge the theme does not state.
///
/// The variant's `color` is the border hovered and pressed,
/// `button.body(HOVER).stroke.color` where a rule states it, else the default
/// button's frame (`button.body(DEFAULT).stroke.color`); its `hover` the
/// default fill, which Breeze keeps under the pointer; its `active` the plain
/// button's pressed fill, the installed `button_active` token; its
/// `foreground` `button.label(DEFAULT).color`; and its `hover_foreground` the
/// default button's own hovered label, `button.label(DEFAULT|HOVER).color`,
/// where a rule that requires both states it (asked for both,
/// `StyleQuery::asking`), else none, and the label keeps its foreground
/// under the pointer. A rule for `HOVER` alone does not count: the variant
/// keeps the default fill under the pointer, and a label stated for the
/// plain hovered button belongs to that button's hovered fill. Hovered it
/// takes the stated label, pressed it keeps the rest label (gpui-component
/// 0.12.0 `button/button.rs:1264`, `:1117`, `:1340`), where a plain pressed
/// button is lettered in its pressed label's colour: on a theme that states
/// the two apart, the pressed label differs.
///
/// The variant's own rest fill is a fifth of its `color` (0.10.0
/// `button/button.rs:1044`), so an enabled Button takes
/// [`geometry::default_button_rest`](super::geometry::default_button_rest),
/// the theme's fill and frame, after
/// [`geometry::button`](super::geometry::button). A disabled one takes
/// [`geometry::button_disabled`](super::geometry::button_disabled) in its
/// place and keeps `geometry::button`'s rest border colour: upstream replays
/// a refinement in the disabled state too (0.10.0 `button/button.rs:834-851`),
/// and `button_disabled` sets no border colour, so the rest frame would stand
/// there.
///
/// A plain `Dialog`'s footer is the application's (`Dialog::footer`), so
/// such a button goes there; an `AlertDialog`'s default footer builds its OK
/// button from a `ButtonVariant` alone (0.10.0 `dialog/dialog.rs:149-162`),
/// so that one stays the primary button.
pub fn default_button(r: &ResolvedTheme, cx: &App) -> Mapped<Option<ButtonCustomVariant>> {
    Ok(default_button_from(builders::default_button_states(r)?, cx))
}

/// [`crate::toolkit::variants::ghost_button`], from the 0.8.0 model, with the flat
/// button's hovered outline, `button.body(HOVER; variant=Flat).stroke.color`,
/// as its colour where a rule states it for the state, and the flat button's
/// hovered label, `button.label(HOVER; variant=Flat).color`, under the
/// pointer where a rule states it for the state; at rest and pressed its
/// label is the flat button's, `button.label(NONE; variant=Flat).color`,
/// where stated. What the theme leaves unstated is the 0.7.2 variant's.
///
/// Upstream draws a custom variant's colour as the border in every state and
/// mixes it toward transparent into the fill at rest, with no border width
/// (gpui-component 0.10.0 `button/button.rs:1044`, `:727-732`), so an
/// outlined variant goes with its companion
/// [`geometry::ghost_button_rest`](super::geometry::ghost_button_rest),
/// refined after [`geometry::button`](super::geometry::button): it hides both
/// at rest and lays the border out inside the button's padding. A Button
/// that keeps the toolkit's own padding takes
/// [`geometry::ghost_button_rest_own_padding`](super::geometry::ghost_button_rest_own_padding)
/// instead, which lays the border out around that padding. Until a
/// preset states a flat rule, a flat query returns the push button's rule
/// (0.8.0 spec §1, "Axis values without data"), so the outline is the push
/// button's hovered stroke.
pub fn ghost_button(r: &ResolvedTheme, cx: &App) -> Mapped<ButtonCustomVariant> {
    let variant = crate::toolkit::variants::ghost_button(cx);
    let flat = r.button.label(native_theme::ButtonQuery::flat());
    let variant = match super::text_color_of(&flat) {
        Some(label) => variant.foreground(label),
        None => variant,
    };
    let variant = match builders::ghost_hover_border(r)? {
        Some(edge) => variant.color(edge),
        None => variant,
    };
    Ok(match builders::ghost_hover_label(r)? {
        Some(label) => variant.hover_foreground(label),
        None => variant,
    })
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use native_theme::{Preset, Theme, ThemeContext};

    use super::*;

    /// Every public function returns what the internal mapping, which the
    /// parity test compares with 0.7.2's, gives the variant, in every
    /// bundled preset and scheme. It records which of them state a hovered
    /// label for which home, read as the readers read it: no value is
    /// assumed (docs/platform-facts.md §2.3, `hover_text_color`). Every one
    /// states the push and the flat button's, every one but ios-13 the
    /// toolbar button's, and none the default button's own.
    #[gpui::test]
    fn every_variant_is_built_from_the_internal_mappings_values(cx: &mut TestAppContext) {
        use native_theme::{ButtonQuery, WidgetState};
        cx.update(|cx| {
            gpui_component::init(cx);
            let both = WidgetState::DEFAULT | WidgetState::HOVER;
            for &preset in Preset::ALL {
                for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                    let r = Theme::preset(preset).resolve(&ctx);
                    let at = format!("{preset:?}/{:?}", ctx.scheme);
                    assert_eq!(switch_color(&r), builders::switch_color(&r), "{at}");
                    assert_eq!(
                        bordered_button(&r, cx),
                        builders::hover_border(&r).and_then(|edge| match edge {
                            Some(edge) => builders::hover_label(&r)
                                .map(|label| bordered_button_from(Some(edge), label, cx)),
                            None => Ok(None),
                        }),
                        "{at}"
                    );
                    let own = own_toolbar_states(cx);
                    assert_eq!(
                        toolbar_button(&r, cx),
                        builders::toolbar_button_states(&r).map(|s| toolbar_button_from(
                            ToolbarButtonStates {
                                hover: s.hover.or(own.hover),
                                hover_border: s.hover_border,
                                active: s.active.or(own.active),
                                hover_foreground: s.hover_foreground,
                            },
                            cx
                        )),
                        "{at}"
                    );
                    assert_eq!(
                        default_button(&r, cx),
                        builders::default_button_states(&r).map(|s| default_button_from(s, cx)),
                        "{at}"
                    );
                    let ghost = crate::toolkit::variants::ghost_button(cx);
                    let flat = r.button.label(ButtonQuery::flat());
                    let ghost = super::super::text_color_of(&flat)
                        .map_or(ghost, |label| ghost.foreground(label));
                    assert_eq!(
                        ghost_button(&r, cx),
                        builders::ghost_hover_border(&r).and_then(|edge| {
                            let ghost = edge.map_or(ghost, |edge| ghost.color(edge));
                            builders::ghost_hover_label(&r)
                                .map(|label| label.map_or(ghost, |l| ghost.hover_foreground(l)))
                        }),
                        "{at}"
                    );
                    let b = &r.button;
                    let states_one = |label| super::super::state_text_color_of(&label).is_some();
                    assert_eq!(
                        (
                            states_one(b.label(WidgetState::HOVER)),
                            states_one(b.label(ButtonQuery::flat().state(WidgetState::HOVER))),
                            states_one(b.label(ButtonQuery::new(both).asking(both))),
                            states_one(r.toolbar.button_label(WidgetState::HOVER)),
                        ),
                        (true, true, false, preset != Preset::Ios13),
                        "{at}: is a hovered label stated for (button.label(HOVER), \
                         button.label(HOVER; variant=Flat), button.label(DEFAULT|HOVER), \
                         toolbar.button_label(HOVER))"
                    );
                }
            }
        });
    }

    /// A toolbar button whose hovered and pressed fills no rule states
    /// (material-3 states no toolbar button state's fill or stroke) hovers
    /// and presses as gpui-component's own toolbar button, its ghost one:
    /// `tokens.accent`, at half its alpha in the dark scheme, and
    /// `tokens.button_active`, not the flat button's `secondary_hover` and
    /// `secondary_active`; its label at rest and its rest are the flat
    /// button's, which are the ghost's too, and its label under the pointer
    /// the toolbar's hovered label where a rule states it (material-3 does),
    /// which gpui-component's own toolbar button does not give. The flat
    /// button's pressed fill is patched to one of its own, so the pressed
    /// fills differ whatever the preset states for it.
    #[gpui::test]
    fn an_unstated_toolbar_state_is_gpui_components_own(cx: &mut TestAppContext) {
        use native_theme::{
            ButtonRule, ButtonVariant, Color, Paint, PartPatch, ThemePatch, WidgetState,
        };
        cx.update(|cx| {
            gpui_component::init(cx);
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let mut r = Theme::preset(Preset::Material3).resolve(&ctx);
                r.apply_patch(
                    &ThemePatch::new().button(
                        ButtonRule::new()
                            .variant(ButtonVariant::Flat)
                            .states(WidgetState::PRESSED)
                            .body(PartPatch::new().fill(Paint::Solid(Color::rgb(1.0, 0.0, 0.0)))),
                    ),
                );
                let label =
                    super::super::state_text_color_of(&r.toolbar.button_label(WidgetState::HOVER));
                assert!(
                    label.is_some(),
                    "material-3 {:?} states no hovered toolbar label",
                    ctx.scheme
                );
                assert_eq!(
                    builders::toolbar_button_states(&r),
                    Ok(ToolbarButtonStates {
                        hover: None,
                        hover_border: None,
                        active: None,
                        hover_foreground: label,
                    }),
                    "material-3 {:?} states a toolbar button state",
                    ctx.scheme
                );
                assert_eq!(super::super::apply(&r, cx), Ok(()));
                let theme = cx.theme();
                let accent = Hsla::from(theme.tokens.accent);
                let hover = if r.is_dark() {
                    accent.opacity(0.5)
                } else {
                    accent
                };
                let active = Hsla::from(theme.tokens.button_active);
                let flat = crate::toolkit::variants::ghost_button(cx);
                assert!(
                    hover != theme.secondary_hover && active != theme.secondary_active,
                    "material-3 {:?}: the ghost's own fills are the flat button's, so this \
                     proves nothing",
                    ctx.scheme
                );
                let own = flat.hover(hover).active(active);
                assert_eq!(
                    toolbar_button(&r, cx),
                    Ok(label.map_or(own, |label| own.hover_foreground(label))),
                    "material-3 {:?}",
                    ctx.scheme
                );
            }
        });
    }

    /// `toolbar_button` takes the toolbar's states where the theme states
    /// them: kde-breeze light hovers transparent, presses in
    /// `toolbar.button(PRESSED)`'s fill (core lays it as Qt's raster does),
    /// draws its outline, `toolbar.button(HOVER).stroke.color`, as the
    /// variant's colour and letters the hovered button in
    /// `toolbar.button_label(HOVER).color`. A theme that states none of the
    /// fills and no outline keeps gpui-component's own toolbar button
    /// (`an_unstated_toolbar_state_is_gpui_components_own`).
    #[gpui::test]
    fn toolbar_button_takes_the_toolbars_states(cx: &mut TestAppContext) {
        use native_theme::{Color, WidgetState};
        let built = cx.update(|cx| -> Mapped<()> {
            gpui_component::init(cx);
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
            super::super::apply(&r, cx)?;
            let edge = super::super::state_stroke_color_of(&r.toolbar.button(WidgetState::HOVER));
            let label =
                super::super::state_text_color_of(&r.toolbar.button_label(WidgetState::HOVER));
            let pressed = crate::fill_of(
                &r.toolbar.button(WidgetState::PRESSED),
                "toolbar.button(PRESSED)",
            )?;
            assert!(
                edge.is_some() && label.is_some() && pressed.is_some(),
                "kde-breeze states the toolbar's outline, hovered label and pressed fill"
            );
            let (Some(edge), Some(label), Some(pressed)) = (edge, label, pressed) else {
                return Ok(());
            };
            assert_eq!(
                toolbar_button(&r, cx)?,
                crate::toolkit::variants::ghost_button(cx)
                    .hover(super::super::hsla(Color::from_srgb8(0, 0, 0, 0)))
                    .active(pressed)
                    .color(edge)
                    .hover_foreground(label),
                "kde-breeze light"
            );
            Ok(())
        });
        assert_eq!(built, Ok(()));
    }

    /// A ghost button whose flat hovered outline a rule states (kde-breeze's
    /// flat button's Highlight pen, its push button's hovered outline too)
    /// takes it as its variant's colour, over 0.7.2's variant with the flat
    /// button's hovered label, which kde-breeze states too; a patched flat
    /// rule's outline replaces it; and the rest refinement lays out that
    /// rule's width inside the push button's padding, with a transparent fill
    /// and border.
    #[gpui::test]
    fn a_stated_flat_hover_outline_edges_the_ghost(cx: &mut TestAppContext) {
        use native_theme::{
            ButtonRule, ButtonVariant, Color, PartPatch, Stroke, ThemePatch, WidgetState,
        };
        const GREEN: Color = Color::rgb(0.0, 1.0, 0.0);
        cx.update(|cx| {
            gpui_component::init(cx);
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
                assert_eq!(super::super::apply(&r, cx), Ok(()));
                let push = builders::hover_border(&r);
                assert!(
                    matches!(push, Ok(Some(_))),
                    "kde-breeze {:?} states no hovered push button stroke, so this proves \
                     nothing",
                    ctx.scheme
                );
                assert_eq!(builders::ghost_hover_border(&r), push, "{:?}", ctx.scheme);
                let label = builders::ghost_hover_label(&r);
                assert!(
                    matches!(label, Ok(Some(_))),
                    "kde-breeze {:?} states no hovered flat label",
                    ctx.scheme
                );
                let Ok(Some(label)) = label else {
                    continue;
                };
                let ghost = crate::toolkit::variants::ghost_button(cx).hover_foreground(label);
                assert_eq!(
                    ghost_button(&r, cx),
                    push.map(|edge| match edge {
                        Some(edge) => ghost.color(edge),
                        None => ghost,
                    }),
                    "{:?}",
                    ctx.scheme
                );
                r.apply_patch(
                    &ThemePatch::new().button(
                        ButtonRule::new()
                            .variant(ButtonVariant::Flat)
                            .states(WidgetState::HOVER)
                            .body(PartPatch::new().stroke(Stroke::uniform(3.0, GREEN))),
                    ),
                );
                assert_eq!(super::super::apply(&r, cx), Ok(()));
                assert_eq!(
                    ghost_button(&r, cx),
                    Ok(crate::toolkit::variants::ghost_button(cx)
                        .color(super::super::hsla(GREEN))
                        .hover_foreground(label)),
                    "{:?}",
                    ctx.scheme
                );
                let padding = super::super::padding_of(&r.button.body(WidgetState::NONE));
                assert!(
                    padding.iter().all(|side| side.is_some_and(|v| v > 3.0)),
                    "kde-breeze {:?} pads its push button by no more than the patched width \
                     on some side, so the padding kept proves nothing",
                    ctx.scheme
                );
                assert_eq!(
                    super::super::geometry::ghost_button_rest(&r),
                    Ok(crate::toolkit::geometry::toolbar_button_rest_from(
                        true, 3.0, padding
                    )),
                    "{:?}",
                    ctx.scheme
                );
            }
        });
    }

    /// `switch_color` is the theme's `switch.track(CHECKED).fill` in every
    /// preset and scheme, and differs from the `primary` token upstream would
    /// have filled the track with somewhere, or it would be a second name for
    /// that token.
    #[test]
    fn switch_color_is_the_platforms_checked_track() -> Mapped<()> {
        use native_theme::WidgetState;
        let mut not_primary = Vec::new();
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let r = Theme::preset(preset).resolve(&ctx);
                let colour = switch_color(&r)?;
                assert_eq!(
                    Some(colour),
                    super::super::fill_of(
                        &r.switch.track(WidgetState::CHECKED),
                        "switch.track(CHECKED).fill"
                    )?,
                    "{preset:?}/{:?}",
                    ctx.scheme
                );
                if colour != super::super::to_theme(&r)?.primary {
                    not_primary.push(preset);
                }
            }
        }
        assert!(
            !not_primary.is_empty(),
            "every preset's checked switch is its primary token, so this proves nothing"
        );
        Ok(())
    }

    /// Where no rule of the theme states a hovered button's stroke,
    /// `bordered_button` builds no variant, so the caller keeps the stock
    /// `Default` button; a theme that states one (kde-breeze) gets a variant.
    /// Every bundled preset in both schemes; both sides occur.
    #[gpui::test]
    fn an_unset_hover_border_builds_no_bordered_button(cx: &mut TestAppContext) {
        use native_theme::WidgetState;
        let built = cx.update(|cx| -> Mapped<()> {
            gpui_component::init(cx);
            let (mut stated, mut unstated) = (Vec::new(), Vec::new());
            for &preset in Preset::ALL {
                for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                    let r = Theme::preset(preset).resolve(&ctx);
                    let at = format!("{preset:?}/{:?}", ctx.scheme);
                    let states_one =
                        super::super::state_stroke_color_of(&r.button.body(WidgetState::HOVER))
                            .is_some();
                    super::super::apply(&r, cx)?;
                    assert_eq!(
                        bordered_button(&r, cx)?.is_some(),
                        states_one,
                        "{at}: bordered_button"
                    );
                    if states_one {
                        stated.push(at);
                    } else {
                        unstated.push(at);
                    }
                }
            }
            assert!(
                stated.iter().any(|at| at.starts_with("KdeBreeze")),
                "kde-breeze states no hovered button stroke: {stated:?}"
            );
            // No bundled preset leaves the hovered stroke unstated (0.7.2's
            // adwaita did): the None side is the hover border that
            // `state_stroke_color_of` gives a part without the state's rule
            // (`a_hover_stroke_without_a_state_rule_is_unset`), here.
            if unstated.is_empty() {
                assert!(bordered_button_from(None, None, cx).is_none());
            }
            Ok(())
        });
        assert_eq!(built, Ok(()));
    }

    /// Where no rule of the theme states the default button's fill, every
    /// bundled preset but kde-breeze in both schemes, the default button is
    /// the primary one: `default_button_states`,
    /// `geometry::default_button_rest` and `default_button` are all `None`.
    /// kde-breeze, which states the fill, gets all three.
    #[gpui::test]
    fn default_button_is_none_where_no_fill_is_stated(cx: &mut TestAppContext) {
        let built = cx.update(|cx| -> Mapped<()> {
            gpui_component::init(cx);
            let mut stated = 0usize;
            let mut unstated = 0usize;
            for &preset in Preset::ALL {
                let states_one = preset == Preset::KdeBreeze;
                for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                    let r = Theme::preset(preset).resolve(&ctx);
                    super::super::apply(&r, cx)?;
                    let built = (
                        builders::default_button_states(&r)?.is_some(),
                        super::super::geometry::default_button_rest(&r)?.is_some(),
                        default_button(&r, cx)?.is_some(),
                    );
                    assert_eq!(
                        built,
                        (states_one, states_one, states_one),
                        "{preset:?}/{:?}: (default_button_states, default_button_rest, \
                         default_button)",
                        ctx.scheme
                    );
                    if states_one {
                        stated += 1;
                    } else {
                        unstated += 1;
                    }
                }
            }
            assert!(
                unstated > 0,
                "every preset states a default button fill, so this proves nothing"
            );
            assert_eq!(
                stated, 2,
                "kde-breeze's light and dark schemes, the Some side"
            );
            Ok(())
        });
        assert_eq!(built, Ok(()));
    }

    /// Built in `render`, the default button's variant follows a scheme
    /// switch: kde-breeze dark's fill, label and frame replace the light
    /// ones', with the installed theme's `button_active`.
    #[gpui::test]
    fn default_button_follows_the_installed_theme(cx: &mut TestAppContext) {
        use native_theme::WidgetState;
        let built = cx.update(|cx| -> Mapped<()> {
            gpui_component::init(cx);
            let light = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
            super::super::apply(&light, cx)?;
            let in_light = default_button(&light, cx)?;
            assert!(in_light.is_some(), "kde-breeze light states the fill");

            let dark = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
            super::super::apply(&dark, cx)?;
            let in_dark = default_button(&dark, cx)?;
            assert_ne!(in_dark, in_light);
            let b = &dark.button;
            let stated = (
                super::super::state_fill_of(
                    &b.body(WidgetState::DEFAULT),
                    "button.body(DEFAULT).fill",
                )?,
                super::super::state_stroke_color_of(&b.body(WidgetState::HOVER)),
                super::super::text_color_of(&b.label(WidgetState::DEFAULT)),
            );
            assert!(
                stated.0.is_some() && stated.1.is_some() && stated.2.is_some(),
                "kde-breeze dark states the fill, the hover border and the label: {stated:?}"
            );
            let (Some(fill), Some(frame), Some(label)) = stated else {
                return Ok(());
            };
            assert_eq!(
                in_dark,
                Some(
                    ButtonCustomVariant::new(cx)
                        .color(frame)
                        .foreground(label)
                        .hover(fill)
                        .active(cx.theme().button_active)
                        .shadow(false)
                )
            );
            Ok(())
        });
        assert_eq!(built, Ok(()));
    }

    /// The ghost's label at rest is the flat button's stated one, not the
    /// push button's, which the installed theme's `secondary_foreground`
    /// carries: a flat rule's colour is the variant's foreground, and a rule
    /// of the primary button's leaves the ghost as it was. Without the flat
    /// label read, the patched ghost is the unpatched one.
    #[gpui::test]
    fn a_ghosts_label_at_rest_is_the_flat_buttons(cx: &mut TestAppContext) {
        use native_theme::{ButtonRule, ButtonVariant, Color, TextPatch, ThemePatch};
        const LABEL: Color = Color::rgb(1.0, 0.0, 1.0);
        let built = cx.update(|cx| -> Mapped<()> {
            gpui_component::init(cx);
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
            super::super::apply(&r, cx)?;
            let ghost = ghost_button(&r, cx)?;
            for (variant, want) in [
                (
                    ButtonVariant::Flat,
                    ghost.foreground(super::super::hsla(LABEL)),
                ),
                (ButtonVariant::Primary, ghost),
            ] {
                let label = TextPatch::new().color(LABEL);
                let mut p = r.clone();
                p.apply_patch(
                    &ThemePatch::new().button(ButtonRule::new().variant(variant).label(label)),
                );
                // The patch names no state, so it is the hovered label too.
                let at_rest = |v: ButtonCustomVariant| v.hover_foreground(cx.theme().ring);
                let built = ghost_button(&p, cx)?;
                assert_eq!(at_rest(built), at_rest(want), "{variant:?}");
            }
            Ok(())
        });
        assert_eq!(built, Ok(()));
    }

    /// A hovered label a rule states, patched in a colour no rest label of
    /// kde-breeze's has, is the variant's `hover_foreground`, over the
    /// variant built before the patch, for each of the four variants and
    /// its home: `button.label(HOVER)`, `button.label(HOVER; variant=Flat)`,
    /// `toolbar.button_label(HOVER)` and `button.label(DEFAULT|HOVER)`. A
    /// rule that names no variant is the flat button's too, so the ghost
    /// takes the push button's patched label; a flat rule's label reaches
    /// neither the bordered nor the default button. The default button takes
    /// no label stated for `DEFAULT` alone, which is its rest label, nor one
    /// stated for the plain hovered button.
    #[gpui::test]
    fn a_stated_hovered_label_is_the_variants_hover_foreground(cx: &mut TestAppContext) {
        use native_theme::{
            ButtonQuery, ButtonRule, ButtonVariant, Color, TextPatch, ThemePatch, ToolbarRule,
            WidgetState,
        };
        const LABEL: Color = Color::rgb(1.0, 0.0, 1.0);
        let built = cx.update(|cx| -> Mapped<()> {
            gpui_component::init(cx);
            let hovered = super::super::hsla(LABEL);
            let label = || TextPatch::new().color(LABEL);
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
                super::super::apply(&r, cx)?;
                let rest = [
                    cx.theme().button_foreground,
                    cx.theme().secondary_foreground,
                    super::super::text_color(
                        &r.button.label(WidgetState::DEFAULT),
                        "button.label(DEFAULT).color",
                    )?,
                ];
                assert!(
                    !rest.contains(&hovered),
                    "kde-breeze {:?} letters a rest label in the patched colour",
                    ctx.scheme
                );
                let patched = |patch: ThemePatch| {
                    let mut p = r.clone();
                    p.apply_patch(&patch);
                    p
                };
                let (bordered, ghost, toolbar, default) = (
                    bordered_button(&r, cx)?,
                    ghost_button(&r, cx)?,
                    toolbar_button(&r, cx)?,
                    default_button(&r, cx)?,
                );
                assert!(
                    bordered.is_some() && default.is_some(),
                    "kde-breeze {:?} builds no bordered or default button, so this proves \
                     nothing",
                    ctx.scheme
                );
                let both = WidgetState::DEFAULT | WidgetState::HOVER;
                assert!(
                    super::super::state_text_color_of(
                        &r.button.label(ButtonQuery::new(both).asking(both))
                    )
                    .is_none(),
                    "kde-breeze {:?} states the default button's own hovered label, so the \
                     variant before the patch is not one without it",
                    ctx.scheme
                );

                let push = patched(
                    ThemePatch::new()
                        .button(ButtonRule::new().states(WidgetState::HOVER).label(label())),
                );
                assert_eq!(
                    bordered_button(&push, cx)?,
                    bordered.map(|v| v.hover_foreground(hovered)),
                    "{:?}: button.label(HOVER)",
                    ctx.scheme
                );
                assert_eq!(
                    default_button(&push, cx)?,
                    default,
                    "{:?}: the plain hovered label on the default button",
                    ctx.scheme
                );
                assert_eq!(
                    ghost_button(&push, cx)?,
                    ghost.hover_foreground(hovered),
                    "{:?}: a hovered label rule that names no variant is the flat button's too",
                    ctx.scheme
                );

                let flat = patched(
                    ThemePatch::new().button(
                        ButtonRule::new()
                            .variant(ButtonVariant::Flat)
                            .states(WidgetState::HOVER)
                            .label(label()),
                    ),
                );
                assert_eq!(
                    ghost_button(&flat, cx)?,
                    ghost.hover_foreground(hovered),
                    "{:?}: button.label(HOVER; variant=Flat)",
                    ctx.scheme
                );
                assert_eq!(
                    bordered_button(&flat, cx)?,
                    bordered,
                    "{:?}: the flat hovered label on the bordered button",
                    ctx.scheme
                );
                assert_eq!(
                    default_button(&flat, cx)?,
                    default,
                    "{:?}: the flat hovered label on the default button",
                    ctx.scheme
                );

                let tool = patched(
                    ThemePatch::new().toolbar(
                        ToolbarRule::new()
                            .states(WidgetState::HOVER)
                            .button_label(label()),
                    ),
                );
                assert_eq!(
                    toolbar_button(&tool, cx)?,
                    toolbar.hover_foreground(hovered),
                    "{:?}: toolbar.button_label(HOVER)",
                    ctx.scheme
                );

                let own = patched(
                    ThemePatch::new().button(
                        ButtonRule::new()
                            .states(WidgetState::DEFAULT | WidgetState::HOVER)
                            .label(label()),
                    ),
                );
                assert_eq!(
                    default_button(&own, cx)?,
                    default.map(|v| v.hover_foreground(hovered)),
                    "{:?}: button.label(DEFAULT|HOVER)",
                    ctx.scheme
                );

                let at_rest = patched(
                    ThemePatch::new().button(
                        ButtonRule::new()
                            .states(WidgetState::DEFAULT)
                            .label(label()),
                    ),
                );
                assert_eq!(
                    default_button(&at_rest, cx)?,
                    default.map(|v| v.foreground(hovered)),
                    "{:?}: button.label(DEFAULT) alone",
                    ctx.scheme
                );
            }
            Ok(())
        });
        assert_eq!(built, Ok(()));
    }
}
