//! The look of gpui-component's `Toggle` that is on, alone and in a
//! segmented `ToggleGroup`. gpui-component has no colour of its own for it:
//! it fills the toggle with `accent`, its menus' highlight, and lays the
//! caller's refinement over that, on a disabled one over its halved look
//! (gpui-component 1.2.0 button/toggle.rs, `RenderOnce for Toggle`).

use gpui::{Hsla, StyleRefinement, Styled as _, px};
use native_theme::{
    ButtonQuery, Direction, GroupPosition, PartStyle, ResolvedTheme, StyleQuery, TextStated,
    TextStyle, WidgetState,
};

use super::readable::{filled_over, hardly_read};
use super::{
    Mapped, builders, hsla, state_fill_of, state_stroke_color, state_text_color, stroke_width_of,
};
use crate::colors::over;

/// The fill, the label colour and the line colour of a toggle that is on,
/// each `None` where no rule states it: gpui-component's own stands there.
struct OnLook {
    fill: Option<Hsla>,
    label: Option<Hsla>,
    line: Option<Hsla>,
}

impl OnLook {
    fn style(&self) -> StyleRefinement {
        let mut style = StyleRefinement::default();
        if let Some(fill) = self.fill {
            style = style.bg(fill);
        }
        if let Some(label) = self.label {
            style = style.text_color(label);
        }
        if let Some(line) = self.line {
            style = style.border_color(line);
        }
        style
    }
}

/// The homes of an [`OnLook`]'s fill, label colour and line colour.
type Homes = [&'static str; 3];

/// [`super::geometry::toggle_checked`].
pub(crate) fn toggle_checked(r: &ResolvedTheme, disabled: bool) -> Mapped<StyleRefinement> {
    if !disabled {
        return builders::button_checked(r);
    }
    let b = &r.button;
    let query = |state, asked| ButtonQuery::new(state).asking(asked);
    let look = disabled_look(
        r,
        b.disabled_opacity,
        WidgetState::CHECKED,
        |state, asked| b.body(query(state, asked)),
        |state, asked| b.label(query(state, asked)),
        [
            "button.body(DISABLED|CHECKED).fill",
            "button.label(DISABLED|CHECKED).color",
            "button.body(DISABLED|CHECKED).stroke.color",
        ],
    )?;
    Ok(look.style())
}

/// [`super::geometry::toggle_segment_checked`].
pub(crate) fn toggle_segment_checked(r: &ResolvedTheme, at: StyleQuery) -> Mapped<StyleRefinement> {
    let s = &r.segmented_control;
    let chosen = WidgetState::SELECTED;
    let disabled = at.state.contains(WidgetState::DISABLED);
    let part = |state, asked| s.segment(at.state(state).asking(asked));
    let label = |state, asked| s.label(at.state(state).asking(asked));
    let look = if disabled {
        disabled_look(
            r,
            s.disabled_opacity,
            chosen,
            part,
            label,
            [
                "segmented_control.segment(DISABLED|SELECTED).fill",
                "segmented_control.label(DISABLED|SELECTED).color",
                "segmented_control.segment(DISABLED|SELECTED).stroke.color",
            ],
        )?
    } else {
        let on = part(chosen, chosen);
        OnLook {
            fill: state_fill_of(&on, "segmented_control.segment(SELECTED).fill")?,
            label: state_text_color(
                &label(chosen, chosen),
                "segmented_control.label(SELECTED).color",
            )?,
            line: state_stroke_color(&on, "segmented_control.segment(SELECTED).stroke.color"),
        }
    };
    let state = if disabled {
        chosen | WidgetState::DISABLED
    } else {
        chosen
    };
    // A track with a line of its own outlines the whole control, and its
    // segments draw none (`widgets::SegmentedControl`).
    let outlined = stroke_width_of(&s.track(WidgetState::NONE)).is_some_and(|width| width > 0.0);
    let width = stroke_width_of(&part(state, chosen)).filter(|width| *width > 0.0 && !outlined);
    let line = look.line.filter(|line| !line.is_transparent());
    let (Some(width), Some(_)) = (width, line) else {
        return Ok(OnLook { line: None, ..look }.style());
    };
    let style = look.style().border(px(width));
    // Each toggle but the first has no leading edge in the kit's group: the
    // trailing edge of the one before stands there, which this line covers.
    Ok(match at.position {
        GroupPosition::Single | GroupPosition::First => style,
        _ if r.context.direction == Direction::Rtl => style.mr(px(-width)),
        _ => style.ml(px(-width)),
    })
}

/// The look of `part` and its `label` at `chosen` and disabled, each given
/// by its state and the state a rule is asked for. What the theme states
/// otherwise there than enabled and than at rest is final; what it states
/// the same is dimmed once by `opacity`, as the theme-drawn controls dim
/// it: a label on an opaque fill that is dimmed too is mixed with the
/// window's background, not with the faded fill. Where neither tells a
/// disabled label from an enabled one, it is the theme's disabled text's
/// colour, unless that could hardly be read on the fill.
fn disabled_look(
    r: &ResolvedTheme,
    opacity: Option<f32>,
    chosen: WidgetState,
    part: impl Fn(WidgetState, WidgetState) -> PartStyle,
    label: impl Fn(WidgetState, WidgetState) -> TextStyle,
    [fill_home, label_home, line_home]: Homes,
) -> Mapped<OnLook> {
    let opacity = opacity
        .filter(|opacity| opacity.is_finite())
        .map(|opacity| opacity.clamp(0.0, 1.0))
        .filter(|opacity| *opacity < 1.0);
    let dimmed = |same: bool| opacity.filter(|_| same);
    let faded = |color: Hsla, opacity: Option<f32>| match opacity {
        Some(opacity) => color.opacity(opacity),
        None => color,
    };
    let state = chosen | WidgetState::DISABLED;
    let window = r.colors.window.background;

    let off = part(state, chosen);
    let enabled = [chosen, WidgetState::NONE].map(|state| part(state, chosen));
    let fill = state_fill_of(&off, fill_home)?;
    let fill_fades = dimmed(enabled.iter().any(|look| look.fill == off.fill));
    let line_fades = dimmed(enabled.iter().any(|look| look.stroke == off.stroke));

    let text = label(state, chosen);
    let [on, rest] = [chosen, WidgetState::NONE].map(|state| label(state, chosen).color);
    let own = state_text_color(&text, label_home)?;
    let label_color = own.map(|own| {
        if let Some(opacity) = dimmed(text.color == on || text.color == rest) {
            let under = window.map(hsla).filter(|window| {
                window.is_opaque() && fill_fades.is_some() && fill.is_some_and(|f| f.is_opaque())
            });
            let faint = own.opacity(opacity);
            return under.map_or(faint, |window| over(window, faint));
        }
        let disabled = label(WidgetState::DISABLED, WidgetState::DISABLED);
        let told = opacity.is_some()
            || disabled.from_state.contains(TextStated::COLOR)
            || disabled.color != rest
            || (text.color != on && text.color != rest);
        if told {
            return own;
        }
        let gray = r.colors.disabled_text;
        let resting = part(WidgetState::DISABLED, chosen);
        let lost = window.is_some_and(|window| {
            hardly_read(
                gray,
                filled_over(window, &off),
                filled_over(window, &resting),
            )
        });
        if lost { own } else { hsla(gray) }
    });

    Ok(OnLook {
        fill: fill.map(|fill| faded(fill, fill_fades)),
        label: label_color,
        line: state_stroke_color(&off, line_home).map(|line| faded(line, line_fades)),
    })
}

#[cfg(test)]
mod tests {
    use native_theme::{Color, Preset, Theme, ThemeContext};

    use super::*;
    use crate::Unmapped;
    use crate::geometry::{button_checked, toggle_checked, toggle_segment_checked};

    fn light(preset: Preset) -> ResolvedTheme {
        Theme::preset(preset).resolve(&ThemeContext::light())
    }

    fn dark(preset: Preset) -> ResolvedTheme {
        Theme::preset(preset).resolve(&ThemeContext::dark())
    }

    /// `0xrrggbbaa` as gpui draws it.
    fn rgba(color: u32) -> Hsla {
        let [r, g, b, a] = color.to_be_bytes();
        hsla(Color::from_srgb8(r, g, b, a))
    }

    fn filled(fill: u32, label: u32) -> StyleRefinement {
        StyleRefinement::default()
            .bg(rgba(fill))
            .text_color(rgba(label))
    }

    fn disabled_at(position: GroupPosition) -> StyleQuery {
        StyleQuery::new(WidgetState::DISABLED).position(position)
    }

    /// A toggle that is on takes the preset's own checked push button, its
    /// fill and its label, each preset's as its docs state it, and the same
    /// refinement a checked `Button` takes. Without it gpui-component's
    /// `accent`, the menu's highlight, fills it.
    #[test]
    fn a_toggle_that_is_on_is_the_themes_checked_button() {
        for (r, want) in [
            (light(Preset::KdeBreeze), filled(0xe1e1e2ff, 0x232629ff)),
            (dark(Preset::KdeBreeze), filled(0x43464aff, 0xfcfcfcff)),
            (light(Preset::Material3), filled(0x625b71ff, 0xffffffff)),
            (light(Preset::Ios13), filled(0x007aff2e, 0x007affff)),
        ] {
            assert_eq!(toggle_checked(&r, false), Ok(want), "{}", r.name);
            assert_eq!(toggle_checked(&r, false), button_checked(&r), "{}", r.name);
        }
    }

    /// A disabled toggle that is on takes what the preset states for a
    /// checked push button that is disabled, as stated: no opacity of the
    /// preset dims a colour it states for `DISABLED`. Without the disabled
    /// look the enabled one, laid over gpui-component's halved fill, draws it
    /// as an enabled toggle.
    #[test]
    fn a_disabled_toggle_that_is_on_takes_the_stated_disabled_look() {
        for (r, want) in [
            (
                light(Preset::KdeBreeze),
                filled(0xe7e7e7ff, 0xa8a9aaff).border_color(rgba(0xe2e2e2ff)),
            ),
            (
                dark(Preset::KdeBreeze),
                filled(0x303336ff, 0x6d6f72ff).border_color(rgba(0x35383bff)),
            ),
            (light(Preset::Material3), filled(0x1d1b201f, 0x1d1b2061)),
            (light(Preset::Ios13), filled(0xe5e5ea80, 0x3c3c434c)),
            (light(Preset::MacosMonterey), filled(0xe5e5e580, 0x0000003f)),
        ] {
            assert_eq!(toggle_checked(&r, true), Ok(want), "{}", r.name);
        }
    }

    /// adwaita states a disabled button no colours but an opacity, 0.5: a
    /// disabled toggle that is on has its checked fill and label at half
    /// their strength, each once. Not at a quarter, as gpui-component's own
    /// halving under the opacity would give.
    #[test]
    fn an_opacity_dims_a_disabled_toggle_that_is_on_once() -> Mapped<()> {
        let r = light(Preset::Adwaita);
        let (on, off) = (toggle_checked(&r, false)?, toggle_checked(&r, true)?);
        let label = on.text.color.map(|label| label.opacity(0.5));
        assert_eq!(off.text.color, label);
        assert_eq!(label, Some(rgba(0x000006cc).opacity(0.5)));
        let on_fill = state_fill_of(&r.button.body(WidgetState::CHECKED), "checked")?;
        assert!(on_fill.is_some(), "adwaita states no checked button's fill");
        assert_eq!(
            off.background,
            StyleRefinement::default()
                .bg(on_fill.unwrap_or_default().opacity(0.5))
                .background
        );
        Ok(())
    }

    /// kde-breeze's segmented control states its chosen segment a fill, a
    /// label and a 1 px line in the highlight colour, enabled and disabled;
    /// a toggle that is on in a segmented group takes all three, and its
    /// line covers the trailing edge of the toggle before it. Without the
    /// margin that edge stood beside the line, 2 px in two colours.
    #[test]
    fn a_segment_that_is_on_is_the_themes_selected_segment() {
        let r = light(Preset::KdeBreeze);
        let lined =
            |fill, label, line| filled(fill, label).border(px(1.0)).border_color(rgba(line));
        let on = || lined(0xe3e5e7ff, 0x232629ff, 0x3daee9ff);
        let off = || lined(0xd8daddff, 0xb8bfc5ff, 0x9cd1ebff);
        for (position, covers) in [
            (GroupPosition::Single, false),
            (GroupPosition::First, false),
            (GroupPosition::Middle, true),
            (GroupPosition::Last, true),
        ] {
            let placed = |style: StyleRefinement| {
                if covers { style.ml(px(-1.0)) } else { style }
            };
            assert_eq!(
                toggle_segment_checked(&r, StyleQuery::default().position(position)),
                Ok(placed(on())),
                "{position:?}"
            );
            assert_eq!(
                toggle_segment_checked(&r, disabled_at(position)),
                Ok(placed(off())),
                "{position:?}, disabled"
            );
        }
    }

    /// Right to left the toggle before stands on the right, and its trailing
    /// edge with it: the line reaches over that side.
    #[test]
    fn right_to_left_the_line_covers_the_edge_on_the_right() {
        let mut ctx = ThemeContext::light();
        ctx.direction = Direction::Rtl;
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let margin =
            toggle_segment_checked(&r, StyleQuery::default().position(GroupPosition::Middle))
                .map(|style| (style.margin.left, style.margin.right));
        let want = StyleRefinement::default().mr(px(-1.0)).margin;
        assert_eq!(margin, Ok((None, want.right)));
    }

    /// Where the theme lines the whole control, windows-11, or states its
    /// segments no line, adwaita, a segment that is on takes its fill and
    /// label alone, and the group's own edges stay: a line drawn all the
    /// same, or a transparent one, would take them.
    #[test]
    fn a_segment_without_a_line_of_its_own_keeps_the_groups_edge() {
        for (r, want) in [
            (light(Preset::Windows11), filled(0xffffffb3, 0x000000e4)),
            (light(Preset::Adwaita), filled(0xffffffff, 0x000006cc)),
            (light(Preset::MacosMonterey), filled(0xffffffff, 0x000000d8)),
        ] {
            let at = StyleQuery::default().position(GroupPosition::Middle);
            assert_eq!(toggle_segment_checked(&r, at), Ok(want), "{}", r.name);
        }
    }

    /// A disabled segment that is on: adwaita's label as stated for it and
    /// its fill at the control's 0.5; windows-11's translucent fill and its
    /// label each at 0.55; and ios-13's opaque fill at 0.3 in dark, its white
    /// label faded with it as one over the black window, so opaque.
    #[test]
    fn a_disabled_segment_that_is_on_is_dimmed_once() {
        let at = disabled_at(GroupPosition::Last);
        let want = StyleRefinement::default()
            .bg(rgba(0xffffffff).opacity(0.5))
            .text_color(rgba(0x0000063d));
        let r = light(Preset::Adwaita);
        assert_eq!(toggle_segment_checked(&r, at), Ok(want));

        let want = StyleRefinement::default()
            .bg(rgba(0xffffffb3).opacity(0.55))
            .text_color(rgba(0x000000e4).opacity(0.55));
        let r = light(Preset::Windows11);
        assert_eq!(toggle_segment_checked(&r, at), Ok(want));

        let label = over(rgba(0x000000ff), rgba(0xffffffff).opacity(0.3));
        assert!(label.is_opaque(), "a label faded with its fill is opaque");
        let want = StyleRefinement::default()
            .bg(rgba(0x0a84ffff).opacity(0.3))
            .text_color(label);
        let r = dark(Preset::Ios13);
        assert_eq!(toggle_segment_checked(&r, at), Ok(want));
    }

    /// macos-monterey states a disabled segment no look and no opacity: its
    /// label is the theme's disabled text, which can be read on the white
    /// segment, not gpui-component's halved label of a menu's highlight,
    /// white on white.
    #[test]
    fn a_disabled_segment_the_theme_states_no_look_for_has_the_disabled_text() {
        let r = light(Preset::MacosMonterey);
        let style = toggle_segment_checked(&r, disabled_at(GroupPosition::Last));
        assert_eq!(
            style.map(|style| style.text.color),
            Ok(Some(hsla(r.colors.disabled_text)))
        );
    }

    /// A checked fill all in gradients has no single colour for gpui: the
    /// builder names its home, and nothing of the look is half applied.
    #[test]
    fn a_fill_all_in_gradients_is_unmapped() {
        use native_theme::{
            BlendMode, ButtonRule, Paint, PaintLayer, PartPatch, SegmentedControlRule, ThemePatch,
        };
        let fill = Paint::layers(vec![PaintLayer::LinearGradient {
            angle_deg: 90.0,
            stops: Vec::new().into(),
            blend: BlendMode::Normal,
        }]);
        let patch = ThemePatch::new()
            .button(
                ButtonRule::new()
                    .states(WidgetState::CHECKED | WidgetState::DISABLED)
                    .body(PartPatch::new().fill(fill.clone())),
            )
            .segmented_control(
                SegmentedControlRule::new()
                    .states(WidgetState::SELECTED)
                    .segment(PartPatch::new().fill(fill)),
            );
        let r = Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        assert_eq!(
            toggle_checked(&r, true),
            Err(Unmapped("button.body(DISABLED|CHECKED).fill"))
        );
        assert_eq!(
            toggle_segment_checked(&r, StyleQuery::default()),
            Err(Unmapped("segmented_control.segment(SELECTED).fill"))
        );
    }
}
