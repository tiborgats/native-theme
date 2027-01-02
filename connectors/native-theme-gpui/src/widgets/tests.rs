//! Widget tests (docs/archive/todo_gpui-widgets-spec.md §4): every leaf a widget
//! paints is the one the spec names, the drawn boxes measure the stated
//! sizes, and the controls behave as gpui-component's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    AnyElement, AppContext as _, Bounds, Context, Element as _, Entity, InteractiveElement as _,
    IntoElement, Modifiers, ParentElement as _, Pixels, Render, Styled as _, TestAppContext,
    VisualTestContext, Window, accesskit, div, point, px,
};
use gpui_base::slider::SliderState;
use native_theme::{Preset, ThemeContext};

use super::*;

/// The painted scene, read as the showcase's tests read it. These read no
/// underline.
#[allow(dead_code)]
#[path = "scene_read.rs"]
mod scene_read;
use scene_read::{part_quads, scene_quads};

mod area_edge;
mod busy;
mod button;
mod caret;
mod cast;
mod cell_place;
mod code_editor;
mod container_ring;
mod dialog_motion;
mod diff_rem;
mod drop_down;
mod drop_rows;
mod edge_fade;
mod expander;
mod fades;
mod fill_ends;
mod gnome_buttons;
mod gradients;
mod gtk_scale;
mod icon_alpha;
#[cfg(all(target_os = "linux", feature = "system-icons", feature = "gpui-fast"))]
mod icon_on_fill;
mod inactive_bar;
mod input_token;
mod interaction;
mod item_rows;
mod keys;
mod line_height;
mod linger;
mod link;
mod list_keys;
mod lists;
mod lists_select;
mod long_press;
mod marks;
mod mask_pixels;
mod menu;
mod menu_keys;
mod menu_layers;
#[cfg(feature = "gpui-fast")]
mod message_place;
mod mnemonic_line;
mod mnemonics;
mod number_field;
mod off_place;
mod overlay;
mod pagination;
mod painted_groove;
mod part_rings;

mod date_field;
mod dimmed;
mod disabled;
mod disabled_icons;
mod disabled_looks;
mod part_frame;
mod part_shadows;
mod popover_leaves;
mod popover_sides;
mod popovers;
mod progress;
mod radio_ring;
mod ring_corners;
mod ring_fade;
mod ring_timeout;
mod root_text;
mod rounding;
mod scroll_bar_width;
mod scroll_bars;
#[cfg(feature = "gpui-fast")]
mod scroll_layers;
mod scroll_reveal;
mod second_homes;
mod segmented;
mod sidebar_keys;
mod sidebar_width;
mod silent;
mod sliders;
mod splitter;
mod spots;
mod stated_states;
mod status;
mod step_row;
mod switch_marks;
mod tab_corners;
mod tab_drag;
mod tab_flares;
mod tab_indicator;
mod tab_keys;
mod tab_line;
mod tab_scroll;
mod tab_underline;
mod tables;
mod tables_mirror;
mod tables_select;
mod text_field_press;
mod text_fields;
#[cfg(feature = "gpui-fast")]
mod text_fields_off;
mod thin_lines;
mod title_align;
mod toggles;
mod tool_focus;
mod toolkit_trials;
mod tooltips;
mod trees;
mod unroll;
mod view_frames;
#[cfg(all(target_os = "linux", feature = "gpui-fast"))]
mod window_shadow;
mod winui_mac_controls;

/// The two 0.8.0 presets the tests draw under: a light desktop theme and a
/// dark one whose sizes differ from it.
fn presets() -> [(native_theme::Preset, native_theme::ThemeContext); 2] {
    use native_theme::{Preset, ThemeContext};
    [
        (Preset::KdeBreeze, ThemeContext::light()),
        (Preset::Material3, ThemeContext::dark()),
    ]
}

/// `preset`'s 0.8.0 theme for `ctx`, resolved.
fn preset_resolved(
    preset: native_theme::Preset,
    ctx: &native_theme::ThemeContext,
) -> native_theme::ResolvedTheme {
    native_theme::Theme::preset(preset).resolve(ctx)
}

/// `look`, asserted mapped, for `what`; `None` only where the assertion has
/// failed.
fn mapped<T>(look: crate::Mapped<T>, what: &str) -> Option<T> {
    assert!(look.is_ok(), "{what}: {:?}", look.as_ref().err());
    look.ok()
}

/// The window's background of the 0.8.0 theme `r`, `colors.window.background`,
/// the ground a control is faded over where its caller gives none; `None`
/// where the theme states none.
fn ground_of(r: &native_theme::ResolvedTheme) -> Option<gpui::Hsla> {
    r.colors.window.background.map(crate::hsla)
}

// ---------------------------------------------------------------------------
// Looks: every colour and length is the leaf the spec names
// ---------------------------------------------------------------------------

/// The check mark fills the indicator inside `checkbox.indicator(NONE)
/// .padding` where the theme states it (adwaita's 3), and inside its border
/// where it does not (kde-breeze, the 16 box inside Breeze's 1.001 pen,
/// probe FP, K215).
#[test]
fn the_check_mark_fills_the_indicator_inside_its_padding() {
    use native_theme::{Preset, ThemeContext};
    let look = |preset| {
        CheckboxLook::of(
            &preset_resolved(preset, &ThemeContext::light()),
            true,
            false,
        )
        .map(|l| (l.mark_size, l.mark_padded))
    };
    assert_eq!(look(Preset::Adwaita), Ok((px(20. - 3. - 3.), true)));
    assert_eq!(
        look(Preset::KdeBreeze),
        Ok((px(16. - 1.001 - 1.001), false))
    );
}

/// Whether a rule states `bit` of the part `part` gives for `flag`, by spec
/// §2's two queries: at `flag` alone, or at `state` asking `flag`.
fn ruled_for(
    part: impl Fn(native_theme::StyleQuery) -> native_theme::PartStyle,
    flag: WidgetState,
    state: WidgetState,
    bit: native_theme::PartStated,
) -> bool {
    use native_theme::StyleQuery;
    [flag.into(), StyleQuery::new(flag | state).asking(flag)]
        .into_iter()
        .any(|query| part(query).from_state.contains(bit))
}

/// The opacity a control whose theme states `opacity` as its
/// `disabled_opacity` is drawn at, `disabled` or not: the stated one,
/// clamped, disabled; 1 enabled or where none is stated.
fn faded_by(disabled: bool, opacity: Option<f32>) -> f32 {
    match opacity {
        Some(opacity) if disabled => opacity.clamp(0., 1.),
        _ => 1.,
    }
}

/// Every colour and length a check box paints is read at its home in
/// `checkbox` ([`CheckboxLook::radio`] names them): at rest, checked,
/// and checked and disabled, where a fill, a stroke, a mark or a label a
/// rule states for `DISABLED` replaces gpui-component's own treatment
/// (`KitDisabled`), and the control fades by `checkbox.disabled_opacity`
/// (docs/platform-facts.md §2.1.6).
#[test]
fn a_checkbox_paints_checkbox_theme() -> crate::Mapped<()> {
    use crate::{
        fill, hsla, radius, state_fill_of, state_stroke_color, stroke_color, stroke_width,
        text_color,
    };
    use native_theme::{IconStated, PartStated, StyleQuery, TextStated};
    const DISABLED_CHECKED: WidgetState = WidgetState::DISABLED.union(WidgetState::CHECKED);
    for (preset, ctx) in presets() {
        let r = preset_resolved(preset, &ctx);
        let k = &r.checkbox;
        let indicator = |query: StyleQuery| k.indicator(query);
        let rest = k.indicator(WidgetState::NONE);
        let on = k.indicator(WidgetState::CHECKED);
        let mark = k.checkmark(WidgetState::CHECKED);
        assert!(
            mark.stated.contains(IconStated::COLOR),
            "{preset:?}: the check mark's colour is unstated"
        );

        let idle = CheckboxLook::of(&r, false, false)?;
        assert_eq!(Some(idle.indicator), rest.min_size[0].map(px), "{preset:?}");
        assert_eq!(
            idle.dot,
            r.radio.dot(WidgetState::NONE).min_size[0].map(px),
            "{preset:?}"
        );
        assert_eq!(
            idle.radius,
            px(radius(&rest, "checkbox.indicator(NONE).corners")?),
            "{preset:?}"
        );
        assert_eq!(
            idle.border_width,
            px(stroke_width(
                &rest,
                "checkbox.indicator(NONE).stroke.width"
            )?),
            "{preset:?}"
        );
        assert_eq!(idle.label_gap, px(k.label_gap), "{preset:?}");
        assert_eq!(
            idle.fill,
            fill(&rest, "checkbox.indicator(NONE).fill")?,
            "{preset:?}"
        );
        assert_eq!(
            idle.border,
            stroke_color(&rest, "checkbox.indicator(NONE).stroke.color")?,
            "{preset:?}"
        );
        assert_eq!(
            idle.hover_fill,
            Some(
                state_fill_of(
                    &k.indicator(WidgetState::HOVER),
                    "checkbox.indicator(HOVER).fill"
                )?
                .unwrap_or(idle.fill)
            ),
            "{preset:?}: the stated hover, else the box at rest"
        );
        assert_eq!(idle.mark, hsla(mark.color), "{preset:?}");
        assert_eq!(
            idle.label,
            text_color(&k.label(WidgetState::NONE), "checkbox.label(NONE).color")?,
            "{preset:?}"
        );
        assert_eq!(
            idle.hover_border,
            state_stroke_color(
                &k.indicator(WidgetState::HOVER),
                "checkbox.indicator(HOVER).stroke.color"
            ),
            "{preset:?}"
        );
        assert_eq!(idle.opacity, 1., "{preset:?}");

        let checked = CheckboxLook::of(&r, true, false)?;
        let hovered_on = k.indicator(WidgetState::HOVER | WidgetState::CHECKED);
        assert_eq!(
            checked.fill,
            fill(&on, "checkbox.indicator(CHECKED).fill")?,
            "{preset:?}"
        );
        assert_eq!(
            checked.border,
            stroke_color(&on, "checkbox.indicator(CHECKED).stroke.color")?,
            "{preset:?}"
        );
        assert_eq!(
            checked.hover_fill,
            state_fill_of(&hovered_on, "checkbox.indicator(HOVER|CHECKED).fill")?
                .filter(|hover| *hover != checked.fill),
            "{preset:?}: a checked hover only where stated, and other than the checked fill"
        );
        assert_eq!(
            checked.hover_border,
            if ruled_for(
                indicator,
                WidgetState::HOVER,
                WidgetState::CHECKED,
                PartStated::STROKE
            ) {
                Some(stroke_color(
                    &hovered_on,
                    "checkbox.indicator(HOVER|CHECKED).stroke.color",
                )?)
            } else {
                None
            },
            "{preset:?}: the hover border frames a checked box too"
        );

        let disabled = CheckboxLook::of(&r, true, true)?;
        let kit = super::KitDisabled::of(&r, k.disabled_opacity);
        let ruled = |bit| ruled_for(indicator, WidgetState::DISABLED, WidgetState::CHECKED, bit);
        assert_eq!(
            disabled.fill,
            if ruled(PartStated::FILL) {
                fill(
                    &k.indicator(DISABLED_CHECKED),
                    "checkbox.indicator(DISABLED|CHECKED).fill",
                )?
            } else {
                kit.part(checked.fill)
            },
            "{preset:?}"
        );
        assert_eq!(
            disabled.border,
            if ruled(PartStated::STROKE) {
                stroke_color(
                    &k.indicator(DISABLED_CHECKED),
                    "checkbox.indicator(DISABLED|CHECKED).stroke.color",
                )?
            } else {
                kit.line(checked.fill, checked.border)
            },
            "{preset:?}"
        );
        let asked = StyleQuery::new(DISABLED_CHECKED).asking(WidgetState::DISABLED);
        let disabled_mark = k.checkmark(asked);
        assert_eq!(
            disabled.mark,
            if [k.checkmark(WidgetState::DISABLED), disabled_mark.clone()]
                .iter()
                .any(|m| m.from_state.contains(IconStated::COLOR))
            {
                hsla(disabled_mark.color)
            } else {
                kit.on_fill(checked.fill, checked.mark)
            },
            "{preset:?}"
        );
        let disabled_label = k.label(asked);
        assert_eq!(
            disabled.label,
            if [k.label(WidgetState::DISABLED), disabled_label.clone()]
                .iter()
                .any(|l| l.from_state.contains(TextStated::COLOR))
            {
                text_color(&disabled_label, "checkbox.label(DISABLED|CHECKED).color")?
            } else {
                kit.part(checked.label)
            },
            "{preset:?}"
        );
        assert_eq!(disabled.hover_fill, None, "{preset:?}");
        assert_eq!(disabled.hover_border, None, "{preset:?}");
        assert_eq!(
            disabled.opacity,
            faded_by(true, k.disabled_opacity),
            "{preset:?}"
        );
    }
    Ok(())
}

/// M6-22, the twin of M5-07: a theme that states the unchecked box's fill
/// (here a translucent one, by a rule for no state, which clears the
/// preset's rules for `HOVER`) and no hover fill leaves the hovered box at
/// rest, a check box's and a radio's.
#[test]
fn an_unset_checkbox_hover_is_the_box_at_rest() -> crate::Mapped<()> {
    use native_theme::{CheckboxRule, Color, Paint, PartPatch, RadioRule, ThemePatch};
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let colour = Color::from_srgb8(0x12, 0x34, 0x56, 0x80);
    let unpatched = [
        CheckboxLook::of(&r, false, false)?,
        CheckboxLook::radio(&r, false, false)?,
    ];
    let box_fill = || PartPatch::new().fill(Paint::Solid(colour));
    r.apply_patch(
        &ThemePatch::new()
            .checkbox(CheckboxRule::new().indicator(box_fill()))
            .radio(RadioRule::new().indicator(box_fill())),
    );
    let patched = [
        CheckboxLook::of(&r, false, false)?,
        CheckboxLook::radio(&r, false, false)?,
    ];
    for (before, look) in unpatched.iter().zip(patched) {
        assert_ne!(
            before.hover_fill,
            Some(crate::hsla(colour)),
            "kde-breeze already hovers in the patched colour, so the patch proves nothing"
        );
        assert_eq!(look.fill, crate::hsla(colour));
        assert_eq!(look.hover_fill, Some(look.fill));
    }
    Ok(())
}

/// A theme that states no hover stroke for the indicator gives the look no
/// hover border, so the indicator keeps its border at rest under the
/// pointer: kde-breeze states one for a check box and a radio, which a rule
/// for no state, restating the stroke at rest, clears.
#[test]
fn an_unset_hover_border_keeps_the_border() -> crate::Mapped<()> {
    use native_theme::{CheckboxRule, PartPatch, RadioRule, ThemePatch};
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert!(
        CheckboxLook::of(&r, false, false)?.hover_border.is_some()
            && CheckboxLook::radio(&r, false, false)?
                .hover_border
                .is_some(),
        "kde-breeze states the indicator's hover stroke, so clearing it proves something"
    );
    let at_rest = |part: native_theme::PartStyle| PartPatch::new().stroke(part.stroke);
    let (check, radio) = (
        at_rest(r.checkbox.indicator(WidgetState::NONE)),
        at_rest(r.radio.indicator(WidgetState::NONE)),
    );
    r.apply_patch(
        &ThemePatch::new()
            .checkbox(CheckboxRule::new().indicator(check))
            .radio(RadioRule::new().indicator(radio)),
    );
    for look in [
        CheckboxLook::of(&r, false, false)?,
        CheckboxLook::radio(&r, false, false)?,
    ] {
        assert_eq!(look.hover_border, None);
    }
    Ok(())
}

/// The platforms each dim by one mechanism (docs/platform-facts.md §2.1.6):
/// kde-breeze by its disabled colours at an opacity of 1, adwaita by an
/// opacity of 0.5 over its colours, the check box's, the switch's and the
/// slider's alike; an enabled control is not faded.
#[test]
fn a_disabled_control_is_faded_by_its_disabled_opacity() -> crate::Mapped<()> {
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(CheckboxLook::of(&kde, true, true)?.opacity, 1.);
    let adw = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert_eq!(CheckboxLook::of(&adw, true, true)?.opacity, 0.5);
    assert_eq!(SwitchLook::of(&adw, true, true)?.opacity, 0.5);
    assert_eq!(SliderLook::of(&adw, true)?.opacity, 0.5);
    assert_eq!(SliderLook::of(&adw, false)?.opacity, 1.);
    Ok(())
}

/// The values the audit measured against (SC AUDIT-gpui, the dumps
/// kbl.flat / md.flat): the mapping reaches the stated numbers.
#[test]
fn the_checkbox_look_is_the_presets_values() -> crate::Mapped<()> {
    let kbl = CheckboxLook::of(
        &preset_resolved(Preset::KdeBreeze, &ThemeContext::light()),
        false,
        false,
    )?;
    // Breeze's box, 2 inside its 20 px cell (kde.md U35).
    assert_eq!(kbl.indicator, px(16.));
    assert_eq!(
        kbl.mark_stroke,
        Some(px(2.002)),
        "Breeze's check pen (docs/platform-facts.md §2.5)"
    );
    let md = CheckboxLook::of(
        &preset_resolved(Preset::Material3, &ThemeContext::dark()),
        false,
        false,
    )?;
    assert_eq!(md.indicator, px(18.));
    // The radio's indicator is its own where stated (material-3's 20,
    // docs/platform-facts.md §2.5), the check box's elsewhere.
    let radio = |preset| {
        CheckboxLook::radio(
            &preset_resolved(preset, &ThemeContext::dark()),
            false,
            false,
        )
        .map(|l| l.indicator)
    };
    assert_eq!(radio(Preset::Material3), Ok(px(20.)));
    assert_eq!(radio(Preset::KdeBreeze), Ok(kbl.indicator));
    assert_eq!(
        md.mark_stroke,
        Some(px(2.)),
        "material-web's $_mark-stroke (docs/platform-facts.md §2.5)"
    );
    Ok(())
}

/// The colour a switch of `r` letters its label in at `home`
/// ([`SwitchLook::label_home`]).
fn switch_label_at(
    r: &native_theme::ResolvedTheme,
    home: super::switch::SwitchLabelHome,
) -> crate::Mapped<gpui::Hsla> {
    use super::switch::SwitchLabelHome as H;
    use crate::{hsla, stated, text_color};
    let label = |state| text_color(&r.switch.label(state), "switch.label");
    match home {
        H::Rest => label(WidgetState::NONE),
        H::Checked => label(WidgetState::CHECKED),
        H::Disabled => label(WidgetState::DISABLED),
        H::DisabledChecked => label(WidgetState::DISABLED | WidgetState::CHECKED),
        H::WindowForeground => {
            stated(r.colors.window.foreground, "colors.window.foreground").map(hsla)
        }
    }
}

/// Every colour and length a switch paints is read at its home in `switch`:
/// the track's size and corners at rest, the track and the thumb at the
/// switch's state, the hover where a rule states it, else the track at
/// rest; disabled, the track a rule states for `DISABLED`, else
/// gpui-component's own treatment of the enabled one (`KitDisabled`), no
/// hover, and the fade of `switch.disabled_opacity`; the thumb centred on the
/// track, flush with its ends where it overhangs it.
#[test]
fn a_switch_paints_switch_theme() -> crate::Mapped<()> {
    use crate::{fill, radius, state_fill_of};
    use native_theme::{PartStated, StyleQuery};
    for (preset, ctx) in presets() {
        let r = preset_resolved(preset, &ctx);
        let s = &r.switch;
        let track = s.track(WidgetState::NONE);
        let inset = |thumb: native_theme::PartStyle| {
            track.min_size[1]
                .zip(thumb.min_size[0])
                .map(|(height, thumb)| px((height - thumb) / 2.))
        };
        let label =
            |checked, disabled| switch_label_at(&r, SwitchLook::label_home(&r, checked, disabled)?);

        let on = SwitchLook::of(&r, true, false)?;
        assert_eq!(
            Some(on.track_width),
            track.min_size[0].map(px),
            "{preset:?}"
        );
        assert_eq!(
            Some(on.track_height),
            track.min_size[1].map(px),
            "{preset:?}"
        );
        assert_eq!(
            on.track_radius,
            px(radius(&track, "switch.track(NONE).corners")?),
            "{preset:?}"
        );
        assert_eq!(
            Some(on.thumb),
            s.thumb(WidgetState::CHECKED).min_size[0].map(px),
            "{preset:?}"
        );
        assert_eq!(
            Some(on.inset),
            inset(s.thumb(WidgetState::CHECKED)),
            "{preset:?}"
        );
        assert_eq!(
            on.track,
            fill(&s.track(WidgetState::CHECKED), "switch.track(CHECKED).fill")?,
            "{preset:?}"
        );
        let hover_on =
            StyleQuery::new(WidgetState::HOVER | WidgetState::CHECKED).asking(WidgetState::HOVER);
        let hover = if ruled_for(
            |q| s.track(q),
            WidgetState::HOVER,
            WidgetState::CHECKED,
            PartStated::FILL,
        ) {
            Some(fill(
                &s.track(hover_on),
                "switch.track(HOVER|CHECKED).fill",
            )?)
        } else {
            None
        };
        assert_eq!(
            on.hover_track,
            Some(hover.unwrap_or(on.track)),
            "{preset:?}"
        );
        assert_eq!(
            on.thumb_color,
            fill(&s.thumb(WidgetState::CHECKED), "switch.thumb(CHECKED).fill")?,
            "{preset:?}"
        );
        assert_eq!(on.label, label(true, false)?, "{preset:?}");
        assert_eq!(on.end_inset, on.inset.max(px(0.)), "{preset:?}");
        assert_eq!(
            on.thumb_left(true),
            on.track_width - on.end_inset - on.thumb,
            "{preset:?}"
        );
        assert_eq!(on.thumb_left(false), on.end_inset, "{preset:?}");
        assert_eq!(on.opacity, 1., "{preset:?}");

        let off = SwitchLook::of(&r, false, false)?;
        assert_eq!(
            off.track,
            fill(&track, "switch.track(NONE).fill")?,
            "{preset:?}"
        );
        assert_eq!(
            off.hover_track,
            Some(
                state_fill_of(&s.track(WidgetState::HOVER), "switch.track(HOVER).fill")?
                    .unwrap_or(off.track)
            ),
            "{preset:?}"
        );
        assert_eq!(
            Some(off.thumb),
            s.thumb(WidgetState::NONE).min_size[0].map(px),
            "{preset:?}"
        );
        assert_eq!(
            Some(off.inset),
            inset(s.thumb(WidgetState::NONE)),
            "{preset:?}"
        );
        assert_eq!(
            off.thumb_color,
            fill(&s.thumb(WidgetState::NONE), "switch.thumb(NONE).fill")?,
            "{preset:?}"
        );
        assert_eq!(off.label, label(false, false)?, "{preset:?}");

        for (checked, enabled) in [(true, on), (false, off)] {
            let shown = if checked {
                WidgetState::CHECKED
            } else {
                WidgetState::NONE
            };
            let state = shown | WidgetState::DISABLED;
            let disabled = SwitchLook::of(&r, checked, true)?;
            let kit = super::KitDisabled::of(&r, s.disabled_opacity);
            let ruled = |part: &dyn Fn(StyleQuery) -> native_theme::PartStyle| {
                ruled_for(part, WidgetState::DISABLED, shown, PartStated::FILL)
            };
            let track_ruled = ruled(&|q| s.track(q));
            assert_eq!(
                disabled.track,
                if track_ruled {
                    fill(&s.track(state), "switch.track(DISABLED).fill")?
                } else {
                    kit.part(enabled.track)
                },
                "{preset:?} checked {checked}"
            );
            let thumb = fill(&s.thumb(state), "switch.thumb(DISABLED).fill")?;
            assert_eq!(
                disabled.thumb_color,
                if track_ruled || ruled(&|q| s.thumb(q)) {
                    thumb
                } else {
                    kit.on_fill(enabled.track, thumb)
                },
                "{preset:?} checked {checked}"
            );
            assert_eq!(disabled.hover_track, None, "{preset:?} checked {checked}");
            let stated = label(checked, true)?;
            assert_eq!(
                disabled.label,
                if SwitchLook::label_home(&r, checked, true)?.is_disabled() {
                    stated
                } else {
                    kit.part(stated)
                },
                "{preset:?} checked {checked}"
            );
            assert_eq!(
                disabled.opacity,
                faded_by(true, s.disabled_opacity),
                "{preset:?} checked {checked}"
            );
        }
    }
    Ok(())
}

/// An unset hover is the part at rest, also where the part is translucent:
/// a translucent colour laid over itself covers more than it does alone, so
/// copying the colour it covers would show a hover no source gives.
/// macos-tahoe's off track (both schemes) and its dark thumb are
/// translucent, each with a hover fill stated as its rest one: the stated
/// hover is drawn as stated, not laid over the part; and with the rest fill
/// restated by a rule for no state, which clears the preset's rules for
/// `HOVER`, the unset hover is the part at rest.
#[test]
fn an_unset_hover_leaves_a_translucent_part_at_rest() -> crate::Mapped<()> {
    use crate::{fill, state_fill_of};
    use native_theme::{PartPatch, SliderRule, SwitchRule, ThemePatch};
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let mut r = preset_resolved(Preset::MacosTahoe, &ctx);
        let track = r.switch.track(WidgetState::NONE);
        let hover = state_fill_of(
            &r.switch.track(WidgetState::HOVER),
            "switch.track(HOVER).fill",
        )?;
        let rest = fill(&track, "switch.track(NONE).fill")?;
        assert!(
            rest.a < 1.,
            "macos-tahoe {:?} no longer discriminates: its off track {rest:?} is opaque",
            ctx.scheme
        );
        let off = SwitchLook::of(&r, false, false)?;
        assert_eq!(
            off.hover_track,
            Some(hover.unwrap_or(off.track)),
            "{:?}: the off track's stated hover",
            ctx.scheme
        );
        r.apply_patch(
            &ThemePatch::new().switch(SwitchRule::new().track(PartPatch::new().fill(track.fill))),
        );
        let off = SwitchLook::of(&r, false, false)?;
        assert_eq!(off.track, rest, "{:?}: the restated track", ctx.scheme);
        assert_eq!(
            off.hover_track,
            Some(off.track),
            "{:?}: the off track's unset hover",
            ctx.scheme
        );
    }
    let mut r = preset_resolved(Preset::MacosTahoe, &ThemeContext::dark());
    let thumb = r.slider.thumb(WidgetState::NONE);
    let hover = state_fill_of(
        &r.slider.thumb(WidgetState::HOVER),
        "slider.thumb(HOVER).fill",
    )?;
    let rest = fill(&thumb, "slider.thumb(NONE).fill")?;
    assert!(
        rest.a < 1.,
        "macos-tahoe dark no longer discriminates: its thumb {rest:?} is opaque"
    );
    let look = SliderLook::of(&r, false)?;
    assert_eq!(
        look.hover_thumb,
        Some(hover.unwrap_or(look.thumb_color)),
        "the thumb's stated hover"
    );
    r.apply_patch(
        &ThemePatch::new().slider(SliderRule::new().thumb(PartPatch::new().fill(thumb.fill))),
    );
    let look = SliderLook::of(&r, false)?;
    assert_eq!(look.thumb_color, rest, "the restated thumb");
    assert_eq!(
        look.hover_thumb,
        Some(look.thumb_color),
        "the thumb's unset hover"
    );
    Ok(())
}

/// Every colour and length a slider paints is read at its home in
/// `slider`: the rail's thickness and the thumb's width at rest, the
/// rail, the filled stretch and the thumb at the slider's state (the
/// enabled part where no rule states the disabled one), the hovered
/// thumb's fill where a rule states it, else the thumb at rest.
#[test]
fn a_slider_paints_slider_theme() -> crate::Mapped<()> {
    use crate::{fill, state_fill_of};
    for (preset, ctx) in presets() {
        let r = preset_resolved(preset, &ctx);
        let s = &r.slider;
        let look = SliderLook::of(&r, false)?;
        let track_height = s.track(WidgetState::NONE).min_size[1];
        let thumb = s.thumb(WidgetState::NONE).min_size[0];
        assert_eq!(Some(look.track_height), track_height.map(px), "{preset:?}");
        assert_eq!(Some(look.thumb), thumb.map(px), "{preset:?}");
        assert_eq!(
            Some(look.height),
            thumb.zip(track_height).map(|(t, h)| px(t.max(h))),
            "{preset:?}"
        );
        for (disabled, state) in [(false, WidgetState::NONE), (true, WidgetState::DISABLED)] {
            let look = SliderLook::of(&r, disabled)?;
            let what = format!("{preset:?} disabled {disabled}");
            assert_eq!(look.track, fill(&s.track(state), "slider.track")?, "{what}");
            assert_eq!(
                look.fill,
                fill(&s.active_track(state), "slider.active_track")?,
                "{what}"
            );
            assert_eq!(
                look.thumb_color,
                fill(&s.thumb(state), "slider.thumb")?,
                "{what}"
            );
            assert_eq!(
                look.hover_thumb,
                (!disabled)
                    .then(|| {
                        state_fill_of(&s.thumb(WidgetState::HOVER), "slider.thumb(HOVER).fill")
                            .map(|hover| hover.unwrap_or(look.thumb_color))
                    })
                    .transpose()?,
                "{what}"
            );
            assert_eq!(
                look.opacity,
                faded_by(disabled, s.disabled_opacity),
                "{what}"
            );
        }
    }
    Ok(())
}

/// Every colour and length a progress bar and a spinner paint is read at
/// its home: `progress_bar.track(NONE)`'s height, width, corners, stroke and
/// fill and `progress_bar.fill(NONE)`'s fill; `spinner.diameter` (no less
/// than `min_diameter`), `stroke_width` and `color`, the arc's path its
/// stroke's width inside the diameter.
#[test]
fn a_progress_bar_and_a_spinner_paint_their_themes() -> crate::Mapped<()> {
    use crate::{fill, hsla, radius, stroke_color, stroke_width};
    for (preset, ctx) in presets() {
        let r = preset_resolved(preset, &ctx);
        let p = &r.progress_bar;
        let track = p.track(WidgetState::NONE);
        let bar = ProgressBarLook::of(&r)?;
        assert_eq!(Some(bar.height), track.min_size[1].map(px), "{preset:?}");
        assert_eq!(Some(bar.min_width), track.min_size[0].map(px), "{preset:?}");
        assert_eq!(
            bar.radius,
            px(radius(&track, "progress_bar.track(NONE).corners")?),
            "{preset:?}"
        );
        assert_eq!(
            bar.border_width,
            px(stroke_width(
                &track,
                "progress_bar.track(NONE).stroke.width"
            )?),
            "{preset:?}"
        );
        assert_eq!(
            bar.border,
            stroke_color(&track, "progress_bar.track(NONE).stroke.color")?,
            "{preset:?}"
        );
        assert_eq!(
            bar.track,
            fill(&track, "progress_bar.track(NONE).fill")?,
            "{preset:?}"
        );
        assert_eq!(
            bar.fill,
            fill(&p.fill(WidgetState::NONE), "progress_bar.fill(NONE).fill")?,
            "{preset:?}"
        );

        let s = &r.spinner;
        let spinner = SpinnerLook::of(&r)?;
        assert_eq!(
            spinner.diameter,
            px(s.diameter.max(s.min_diameter)),
            "{preset:?}"
        );
        assert_eq!(spinner.stroke, px(s.stroke_width), "{preset:?}");
        assert_eq!(spinner.color, hsla(s.color), "{preset:?}");
        assert_eq!(
            spinner.path_radius(),
            px(((s.diameter.max(s.min_diameter) - s.stroke_width) / 2.).max(0.)),
            "{preset:?}"
        );
    }
    Ok(())
}

/// Every colour and length a tab bar paints is read at its home in `tab`:
/// the bar's fill; an unselected tab's fill, label and size; the hovered
/// tab's fill a rule states, laid over the bar, and its label's colour (the
/// selected tab's where none is stated); the selected tab's fill, label,
/// stroke and corners (gpui-component's square ones where unstated); and
/// `tab.item_gap`. Breeze's unselected tab is darker than the bar, and the
/// hover replaces that fill (docs/platform-facts.md §2.11).
#[test]
fn a_tab_bar_paints_tab_theme() -> crate::Mapped<()> {
    use crate::{fill, radius, state_fill_of, state_text_color, stroke_color, text_color};
    use native_theme::{PartStated, Stroke};
    for (preset, ctx) in presets() {
        let r = preset_resolved(preset, &ctx);
        let t = &r.tab;
        let tab = t.tab(WidgetState::NONE);
        let selected = t.tab(WidgetState::SELECTED);
        let look = TabLook::of(&r)?;
        let bar = fill(&t.bar(WidgetState::NONE), "tab.bar(NONE).fill")?;
        assert_eq!(look.bar, bar, "{preset:?}");
        assert_eq!(look.idle, fill(&tab, "tab.tab(NONE).fill")?, "{preset:?}");
        assert_eq!(
            look.idle_text,
            text_color(&t.label(WidgetState::NONE), "tab.label(NONE).color")?,
            "{preset:?}"
        );
        let active_text = text_color(&t.label(WidgetState::SELECTED), "tab.label(SELECTED).color")?;
        assert_eq!(
            look.hover_text,
            state_text_color(&t.label(WidgetState::HOVER), "tab.label(HOVER).color")?
                .unwrap_or(active_text),
            "{preset:?}"
        );
        assert_eq!(
            look.active,
            fill(&selected, "tab.tab(SELECTED).fill")?,
            "{preset:?}"
        );
        assert_eq!(look.active_text, active_text, "{preset:?}");
        // One line all round, or, as kde-breeze's tab open to its page
        // (K249), a line of one colour on some sides, the widest side's
        // width the line's.
        let (border, width, sides) = match (
            selected.stated.contains(PartStated::STROKE),
            selected.stroke.prevailing(),
        ) {
            (true, Stroke::Uniform { width, .. }) => (
                stroke_color(&selected, "tab.tab(SELECTED).stroke.color")?,
                width,
                None,
            ),
            (true, Stroke::Complex(_)) => {
                let (color, widths) =
                    crate::control_line(&selected, "tab.tab(SELECTED).stroke.color")?;
                let widest = widths.into_iter().fold(0., f32::max);
                let even = widths.iter().all(|&w| w == widest);
                (color, widest, (!even).then(|| widths.map(px)))
            }
            _ => (gpui::transparent_black(), 0., None),
        };
        assert_eq!(look.border, border, "{preset:?}");
        assert_eq!(look.border_width, px(width), "{preset:?}");
        assert_eq!(look.border_sides, sides, "{preset:?}");
        // One radius for every corner, or the two upper corners' over two
        // square ones (K249): the bar rounds the upper corners alone.
        let corners = if !selected.stated.contains(PartStated::CORNERS) {
            0.
        } else if let native_theme::CornerRadius::PerCorner {
            top_left,
            bottom_right: 0.,
            bottom_left: 0.,
            ..
        } = selected.corners.radius
        {
            top_left
        } else {
            radius(&selected, "tab.tab(SELECTED).corners")?
        };
        assert_eq!(look.radius, px(corners), "{preset:?}");
        assert_eq!(look.min_width_stated, tab.min_size[0].map(px), "{preset:?}");
        assert_eq!(
            look.min_width,
            px(tab.min_size[0].unwrap_or_default()),
            "{preset:?}: 0.8.2's field, 0 where unstated"
        );
        assert_eq!(Some(look.min_height), tab.min_size[1].map(px), "{preset:?}");
        if let Some(gap) = t.item_gap {
            assert_eq!(look.gap, px(gap), "{preset:?}: tab.item_gap");
        }
        let hover = state_fill_of(&t.tab(WidgetState::HOVER), "tab.tab(HOVER).fill")?;
        assert!(
            hover.is_some(),
            "{preset:?}: both presets state a tab hover"
        );
        if let Some(hover) = hover {
            assert_eq!(look.hover, over(bar, hover), "{preset:?}");
        }
    }
    let look = TabLook::of(&preset_resolved(Preset::KdeBreeze, &ThemeContext::dark()))?;
    assert_ne!(look.idle, look.bar);
    assert_eq!(look.padding_left_stated, Some(px(6.999)));
    assert_eq!(look.padding_left, px(6.999), "0.8.2's field, as stated");
    Ok(())
}

/// M6-21: a check box's or a radio's label is drawn in its label's family
/// and style (`checkbox.label(NONE)`, `radio.label(NONE)`), as in its size
/// and weight, where the theme states them, one line
/// `typography.line_height_multiplier` tall; a style is gpui's of the same
/// name.
#[test]
fn the_checkbox_label_takes_the_stated_family_and_style() -> crate::Mapped<()> {
    use native_theme::{CheckboxRule, RadioRule, ThemePatch};
    for (style, drawn) in label_styles() {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        let label = serif(style);
        r.apply_patch(
            &ThemePatch::new()
                .checkbox(CheckboxRule::new().label(label.clone()))
                .radio(RadioRule::new().label(label)),
        );
        for (what, text) in [
            ("checkbox", r.checkbox.label(WidgetState::NONE)),
            ("radio", r.radio.label(WidgetState::NONE)),
        ] {
            assert_label_font(&r, &text, drawn, &format!("{what} {style:?}"))?;
        }
    }
    Ok(())
}

/// M6-21: a tab's label is drawn in `tab.label(NONE)`'s family and style, as
/// in its size and weight, where the theme states them.
#[test]
fn the_tab_label_takes_the_stated_family_and_style() -> crate::Mapped<()> {
    use native_theme::{TabRule, ThemePatch};
    for (style, drawn) in label_styles() {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        r.apply_patch(&ThemePatch::new().tab(TabRule::new().label(serif(style))));
        let text = r.tab.label(WidgetState::NONE);
        assert_label_font(&r, &text, drawn, &format!("tab {style:?}"))?;
    }
    Ok(())
}

/// Each slant of the model, and gpui's of the same name.
fn label_styles() -> [(native_theme::FontStyle, gpui::FontStyle); 3] {
    use native_theme::FontStyle;
    [
        (FontStyle::Normal, gpui::FontStyle::Normal),
        (FontStyle::Italic, gpui::FontStyle::Italic),
        (FontStyle::Oblique, gpui::FontStyle::Oblique),
    ]
}

/// The family the label tests state.
const SERIF: &str = "Noto Serif";

/// A label patched to [`SERIF`] in `style`.
fn serif(style: native_theme::FontStyle) -> native_theme::TextPatch {
    native_theme::TextPatch::new()
        .family(std::sync::Arc::from(SERIF))
        .style(style)
}

/// The label `text` of `r` is lettered in [`SERIF`], `drawn`, at its size
/// and weight, one line tall: the line it states, else
/// `typography.line_height_multiplier` times its size.
fn assert_label_font(
    r: &native_theme::ResolvedTheme,
    text: &native_theme::TextStyle,
    drawn: gpui::FontStyle,
    what: &str,
) -> crate::Mapped<()> {
    let line = r.typography.line_height_multiplier;
    let mut label = LabelFont::of(text, line, "label")?.text();
    let style = label.text_style();
    assert_eq!(
        style.font_family,
        Some(crate::font_family(&std::sync::Arc::from(SERIF))),
        "{what}"
    );
    assert_eq!(style.font_style, Some(drawn), "{what}");
    assert_eq!(style.font_size, Some(px(text.size_px).into()), "{what}");
    assert_eq!(
        style.font_weight,
        Some(gpui::FontWeight(f32::from(text.weight))),
        "{what}"
    );
    let want = crate::stated_line(text).map_or_else(|| gpui::relative(line), |l| px(l).into());
    assert_eq!(style.line_height, Some(want), "{what}");
    Ok(())
}

/// A length that is not a finite, non-negative number leaves the look
/// unmapped, and the widget is drawn as gpui-component's own: a part's size
/// patched negative (the check box's indicator, the switch's track, the
/// slider's thumb, the progress bar's track), and a widget's own metric set
/// not finite on the resolved theme (`checkbox.label_gap`,
/// `switch.label_gap`, `spinner.stroke_width`, every spinner size). A
/// `PartPatch` does not apply a `NaN` (`ResolvedTheme::apply_patch`): the
/// look then stays the preset's.
#[test]
fn a_length_that_is_not_finite_falls_back() -> crate::Mapped<()> {
    use crate::Unmapped;
    use native_theme::{
        CheckboxRule, PartPatch, ProgressBarRule, SliderRule, SwitchRule, ThemePatch,
    };
    let preset = || preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let patched = |patch: ThemePatch| {
        let mut r = preset();
        r.apply_patch(&patch);
        r
    };
    let r = patched(ThemePatch::new().checkbox(
        CheckboxRule::new().indicator(PartPatch::new().min_size([Some(f32::NAN), None])),
    ));
    assert_eq!(
        CheckboxLook::of(&r, false, false),
        CheckboxLook::of(&preset(), false, false),
        "a NaN patched in is not applied"
    );
    assert!(CheckboxLook::of(&r, false, false).is_ok());

    let width = |w: f32| PartPatch::new().min_size([Some(w), None]);
    let height = |h: f32| PartPatch::new().min_size([None, Some(h)]);
    let r = patched(ThemePatch::new().checkbox(CheckboxRule::new().indicator(width(-1.))));
    assert_eq!(
        CheckboxLook::of(&r, false, false),
        Err(Unmapped("checkbox.indicator(NONE)"))
    );
    let r = patched(ThemePatch::new().switch(SwitchRule::new().track(width(-1.))));
    assert_eq!(
        SwitchLook::of(&r, false, false),
        Err(Unmapped("switch.track(NONE).min_size"))
    );
    let r = patched(ThemePatch::new().slider(SliderRule::new().thumb(width(-1.))));
    assert_eq!(
        SliderLook::of(&r, false),
        Err(Unmapped("slider.track(NONE).min_size[1]"))
    );
    let r = patched(ThemePatch::new().progress_bar(ProgressBarRule::new().track(height(-1.))));
    assert_eq!(
        ProgressBarLook::of(&r),
        Err(Unmapped("progress_bar.track(NONE)"))
    );

    let mut r = preset();
    r.checkbox.label_gap = f32::NAN;
    assert_eq!(
        CheckboxLook::of(&r, false, false),
        Err(Unmapped("checkbox.indicator(NONE)"))
    );
    let mut r = preset();
    r.switch.label_gap = Some(f32::INFINITY);
    assert_eq!(
        SwitchLook::of(&r, false, false),
        Err(Unmapped("switch.label_gap"))
    );
    let mut r = preset();
    r.spinner.stroke_width = f32::NEG_INFINITY;
    assert_eq!(SpinnerLook::of(&r), Err(Unmapped("spinner.diameter")));
    for size in [
        gpui_component::Size::XSmall,
        gpui_component::Size::Small,
        gpui_component::Size::Medium,
        gpui_component::Size::Large,
        gpui_component::Size::Size(px(10.)),
    ] {
        assert_eq!(
            SpinnerLook::of_size(&r, size),
            Err(Unmapped("spinner.diameter")),
            "{size:?}"
        );
    }
    Ok(())
}

/// An icon resolver that records every path it is asked for and keeps it.
fn recording_resolver(cx: &mut VisualTestContext) -> Rc<RefCell<Vec<String>>> {
    let record = Rc::new(RefCell::new(Vec::new()));
    let sink = record.clone();
    cx.update(|_, cx| {
        gpui_component::set_icon_resolver(cx, move |path, _| {
            sink.borrow_mut().push(path.to_string());
            None
        });
    });
    record
}

/// Where the theme states no check-mark stroke, the connector draws
/// gpui-component's check glyph by its asset path, and asks the
/// application's icon resolver for it first, as gpui-component's check box
/// does (gpui-component checkbox.rs:258-261). A stroked mark asks nothing.
#[gpui::test]
fn the_check_mark_asks_the_applications_icon_resolver(cx: &mut TestAppContext) {
    use gpui_component::{IconName, IconNamed as _};
    use native_theme::{Preset, ThemeContext};
    let light = ThemeContext::light();
    let look = CheckboxLook::of(&preset_resolved(Preset::Ios13, &light), true, false);
    assert!(look.is_ok(), "ios-13 draws the connector's box");
    assert_eq!(look.ok().and_then(|l| l.mark_stroke), None);
    let check = IconName::Check.path().to_string();

    let window = window_with_next(
        cx,
        Preset::Ios13,
        &light,
        Box::new(|_, _| {
            Checkbox::new("c")
                .label("C")
                .checked(true)
                .into_any_element()
        }),
    );
    assert!(
        window.debug_bounds("native-checkbox-indicator").is_some(),
        "the connector's box, not gpui-component's"
    );
    let record = recording_resolver(window);
    redraw(window);
    assert!(
        record.borrow().contains(&check),
        "the resolver was asked for {check}: {:?}",
        record.borrow()
    );

    record.borrow_mut().clear();
    let window = window_with_next(
        cx,
        Preset::KdeBreeze,
        &light,
        Box::new(|_, _| {
            Checkbox::new("c")
                .label("C")
                .checked(true)
                .into_any_element()
        }),
    );
    assert!(window.debug_bounds("native-checkbox-indicator").is_some());
    assert!(
        window.debug_bounds("native-checkbox-mark").is_some(),
        "kde-breeze's mark is the stroked check"
    );
    assert!(
        !record.borrow().contains(&check),
        "kde-breeze's stroked mark asks nothing: {:?}",
        record.borrow()
    );
}

/// A radio whose theme states neither a dot nor a check-mark stroke draws
/// the same check glyph, and asks the resolver for it too.
#[gpui::test]
fn the_radio_mark_asks_the_applications_icon_resolver(cx: &mut TestAppContext) {
    use gpui_component::{IconName, IconNamed as _};
    use native_theme::{Preset, ThemeContext};
    let glyph = Preset::ALL.iter().find_map(|&preset| {
        [ThemeContext::light(), ThemeContext::dark()]
            .into_iter()
            .find(|ctx| {
                CheckboxLook::radio(&preset_resolved(preset, ctx), true, false)
                    .is_ok_and(|l| l.dot.is_none() && l.mark_stroke.is_none())
            })
            .map(|ctx| (preset, ctx))
    });
    assert!(glyph.is_some(), "a bundled preset draws the radio's glyph");
    let Some((preset, ctx)) = glyph else {
        return;
    };
    let check = IconName::Check.path().to_string();

    let window = window_with_next(
        cx,
        preset,
        &ctx,
        Box::new(|_, _| Radio::new("r").label("R").checked(true).into_any_element()),
    );
    assert!(window.debug_bounds("native-checkbox-indicator").is_some());
    assert!(window.debug_bounds("native-radio-dot").is_none());
    let record = recording_resolver(window);
    redraw(window);
    assert!(
        record.borrow().contains(&check),
        "the resolver was asked for {check}: {:?}",
        record.borrow()
    );
}

/// A colour as 8-bit sRGB channels, alpha dropped: what a capture reads.
fn rgb8(colour: gpui::Hsla) -> [u8; 3] {
    let rgba = gpui::Rgba::from(colour);
    let channel = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    [channel(rgba.r), channel(rgba.g), channel(rgba.b)]
}

/// docs/platform-facts.md §2.1.6: libadwaita fades a disabled switch as one
/// widget, `filter: Opacity(..)` (`_switch.scss:20-22`), so its white thumb
/// stays white on the track and the pair fades over the window at 0.5:
/// light #fcfcfd, dark #909092 -- where fading each part on its own gave
/// #cbdff7 and #95a9c2. The track, faded as one, is its own colour over the
/// window at half strength.
#[test]
fn a_disabled_switch_fades_as_one_over_its_backdrop() -> crate::Mapped<()> {
    use native_theme::{Preset, ThemeContext};
    for (ctx, thumb) in [
        (ThemeContext::light(), [0xfc, 0xfc, 0xfd]),
        (ThemeContext::dark(), [0x90, 0x90, 0x92]),
    ] {
        let r = preset_resolved(Preset::Adwaita, &ctx);
        let ground = ground_of(&r);
        let rest = SwitchLook::of(&r, true, true)?;
        let look = ground.map(|ground| rest.faded_over(ground));
        let mode = ctx.scheme;
        assert!(
            rest.opacity < 1.,
            "{mode:?}: adwaita fades a disabled switch"
        );
        assert_eq!(look.map(|l| l.opacity), Some(1.), "{mode:?}");
        let got = look.map(|l| rgb8(l.thumb_color));
        let near = got.is_some_and(|g| g.iter().zip(thumb).all(|(g, want)| g.abs_diff(want) <= 1));
        assert!(near, "{mode:?}: thumb {got:?}, want {thumb:?}");
        assert_eq!(
            look.map(|l| l.track),
            ground.map(|ground| over(ground, over(ground, rest.track).opacity(rest.opacity))),
            "{mode:?}: the track over the window"
        );
    }
    // An enabled switch, or one the platform dims by colour alone, is as it
    // was.
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let look = SwitchLook::of(&r, true, true)?;
    assert_eq!(
        ground_of(&r).map(|ground| look.faded_over(ground)),
        Some(look)
    );
    Ok(())
}

/// A disabled switch faded as one fades its track's outline over the track
/// it is drawn inside, not over the window: a translucent outline (windows-11's
/// `#00000037`, material-3's `#1d1b201f`) shows the track through it. On
/// adwaita, which fades by 0.5, its look given that outline.
#[test]
fn a_faded_switch_fades_its_outline_over_its_track() -> crate::Mapped<()> {
    use native_theme::{Preset, ThemeContext};
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let edge = crate::hsla(native_theme::Color::from_srgb8(0, 0, 0, 0x37));
    let mut rest = SwitchLook::of(&r, false, true)?;
    rest.track_border = Some(edge);
    rest.track_border_width = px(1.);
    let a = rest.opacity;
    assert!(a < 1., "adwaita no longer fades a disabled switch");
    let ground = ground_of(&r);
    assert_eq!(
        ground.and_then(|ground| rest.faded_over(ground).track_border),
        ground.map(|ground| over(ground, over(over(ground, rest.track), edge).opacity(a))),
        "the outline over the track, the pair faded over the window"
    );
    Ok(())
}

/// A line whose sides have colours of their own is held side by side, with
/// the left and the right one's for the round corners: the progress bar of
/// macOS 15 with more contrast (measured/macos-rows.md MAC-CTC-4.3), the
/// knob of its switch (MAC-60.28) and macOS 27's chosen tab (MAC-60.24).
/// Without the mend each of the three looks is refused and gpui-component's
/// own control is drawn; the last has one line of its own along every side.
#[test]
fn a_line_of_four_sides_keeps_each_ones_colour() -> crate::Mapped<()> {
    use native_theme::Contrast;
    let black = |alpha| crate::hsla(native_theme::Color::from_srgb8(0, 0, 0, alpha));
    let more = ThemeContext::light().with_contrast(Contrast::Increased);
    let monterey = preset_resolved(Preset::MacosMonterey, &more);
    let bar = ProgressBarLook::of(&monterey)?;
    assert_eq!(
        bar.border_colors,
        Some([0x46, 0x26, 0x46, 0x26].map(black)),
        "the progress bar"
    );
    assert_eq!(bar.border, black(0x26), "the progress bar's ends");

    for checked in [false, true] {
        let knob = SwitchLook::of(&monterey, checked, false)?;
        let sides = knob.thumb_border_colors;
        assert!(
            sides.is_some_and(|[top, right, bottom, left]| {
                right == left
                    && top != left
                    && bottom != left
                    && top != bottom
                    && knob.thumb_border == Some(left)
            }),
            "the knob, checked {checked}: {sides:?}, {:?}",
            knob.thumb_border
        );
    }

    let golden_gate = preset_resolved(Preset::MacosGoldenGate, &ThemeContext::light());
    let tab = TabLook::of(&golden_gate)?;
    assert_eq!(
        tab.border_colors,
        Some([0x0b, 0x57, 0x0e, 0x57].map(black)),
        "the chosen tab"
    );
    assert_eq!(tab.border, black(0x57), "the chosen tab's corners");

    let breeze = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(ProgressBarLook::of(&breeze)?.border_colors, None);
    Ok(())
}

/// The same rule for a checkbox: its mark on its fill, the pair faded over
/// the window.
#[test]
fn a_disabled_checkbox_fades_as_one_over_its_backdrop() -> crate::Mapped<()> {
    use native_theme::{Preset, ThemeContext};
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let look = CheckboxLook::of(&r, true, true)?;
    let a = look.opacity;
    assert!(a < 1., "adwaita dims a disabled checkbox by opacity");
    let ground = ground_of(&r);
    let faded = ground.map(|ground| look.faded_over(ground));
    let fill = ground.map(|ground| over(ground, look.fill));
    assert_eq!(faded.map(|l| l.opacity), Some(1.));
    assert_eq!(
        faded.map(|l| l.mark),
        ground
            .zip(fill)
            .map(|(ground, fill)| over(ground, over(fill, look.mark).opacity(a)))
    );
    assert_eq!(
        faded.map(|l| l.fill),
        ground
            .zip(fill)
            .map(|(ground, fill)| over(ground, fill.opacity(a)))
    );
    Ok(())
}

/// M6-19: the slider by the same rule, the rail over the window, the fill
/// over the rail, the outline and the thumb over the fill, each faded over
/// the window: the fill comes out opaque, and the opacity is then 1.
#[test]
fn a_disabled_slider_fades_as_one_over_its_backdrop() -> crate::Mapped<()> {
    use native_theme::{Preset, ThemeContext};
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let mode = ctx.scheme;
        let r = preset_resolved(Preset::Adwaita, &ctx);
        let rest = SliderLook::of(&r, true)?;
        let a = rest.opacity;
        assert!(
            a < 1.,
            "{mode:?}: adwaita dims a disabled slider by opacity"
        );
        let Some(ground) = ground_of(&r) else {
            assert!(ground_of(&r).is_some(), "{mode:?}: the window's background");
            return Ok(());
        };
        let rail = over(ground, rest.track);
        let filled = over(rail, rest.fill);
        let look = rest.faded_over(ground);
        assert_eq!(look.opacity, 1., "{mode:?}");
        assert_eq!(
            look.fill,
            faded(ground, rail, rest.fill, a),
            "{mode:?}: the fill over the rail"
        );
        assert_eq!(look.fill.a, 1., "{mode:?}: opaque");
        assert_eq!(
            look.track,
            faded(ground, ground, rest.track, a),
            "{mode:?}: the rail over the window"
        );
        assert_eq!(
            look.thumb_color,
            faded(ground, filled, rest.thumb_color, a),
            "{mode:?}: the thumb over the fill"
        );
        assert_eq!(
            look.outline,
            faded(ground, filled, rest.outline, a),
            "{mode:?}: the outline over the fill"
        );
    }
    // An enabled slider, or one the platform dims by colour alone, is as it
    // was.
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let ground = ground_of(&r);
    let look = SliderLook::of(&r, true)?;
    assert_eq!(ground.map(|ground| look.faded_over(ground)), Some(look));
    let enabled = SliderLook::of(
        &preset_resolved(Preset::Adwaita, &ThemeContext::light()),
        false,
    )?;
    assert_eq!(
        ground.map(|ground| enabled.faded_over(ground)),
        Some(enabled)
    );
    Ok(())
}

/// The thumb sits `end_inset` from the track's end it rests at: the inset,
/// floored at 0.
#[test]
fn a_switch_thumb_rests_its_inset_from_the_tracks_end() -> crate::Mapped<()> {
    for (preset, ctx) in presets() {
        let on = SwitchLook::of(&preset_resolved(preset, &ctx), true, false)?;
        assert_eq!(on.end_inset, on.inset.max(px(0.)), "{preset:?}");
        assert_eq!(
            on.thumb_left(true),
            on.track_width - on.end_inset - on.thumb,
            "{preset:?}"
        );
        assert_eq!(on.thumb_left(false), on.end_inset, "{preset:?}");
    }
    Ok(())
}

/// Every Size draws the platform's spinner: Medium at `spinner.diameter`,
/// the others on gpui-component's own ladder anchored there, none below
/// `spinner.min_diameter`.
#[test]
fn a_spinner_of_every_size_is_the_platforms() -> crate::Mapped<()> {
    use gpui_component::Size;
    for (preset, ctx) in presets() {
        let r = preset_resolved(preset, &ctx);
        let s = &r.spinner;
        let at = |size| SpinnerLook::of_size(&r, size);
        let (xsmall, small, medium, large) = (
            at(Size::XSmall)?,
            at(Size::Small)?,
            at(Size::Medium)?,
            at(Size::Large)?,
        );
        assert_eq!(Ok(medium), SpinnerLook::of(&r), "{preset:?}");
        assert_eq!(
            medium.diameter,
            px(s.diameter.max(s.min_diameter)),
            "{preset:?}"
        );
        assert!(xsmall.diameter <= small.diameter, "{preset:?}");
        assert!(small.diameter <= medium.diameter, "{preset:?}");
        assert!(medium.diameter <= large.diameter, "{preset:?}");
        for (look, ratio) in [
            (xsmall, spinner::XSMALL_RATIO),
            (small, spinner::SMALL_RATIO),
            (large, spinner::LARGE_RATIO),
        ] {
            assert_eq!(
                look.diameter,
                px((s.diameter * ratio).max(s.min_diameter)),
                "{preset:?}"
            );
        }
        assert_eq!(
            at(Size::Size(px(10.)))?.diameter,
            px(10_f32.max(s.min_diameter)),
            "{preset:?}"
        );
        for look in [xsmall, small, large] {
            assert!(look.diameter >= px(s.min_diameter), "{preset:?}");
            assert_eq!(look.stroke, px(s.stroke_width), "{preset:?}");
            assert_eq!(look.color, crate::hsla(s.color), "{preset:?}");
        }
    }
    Ok(())
}

/// The connector's tab bar and gpui-component's own, side by side inside
/// gpui-component's `Root`, which sets the window's rem to
/// `Theme::font_size`: each one tab, the connector's with an empty label.
struct TabPaddings;

impl Render for TabPaddings {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                TabBar::new("native-tabs")
                    .child(Tab::new("").debug_selector(|| "native-tab".into())),
            )
            .child(
                gpui_component::tab::TabBar::new("upstream-tabs").child(
                    gpui_component::tab::Tab::new()
                        .debug_selector(|| "upstream-tab".into())
                        .child(div().debug_selector(|| "upstream-child".into())),
                ),
            )
    }
}

/// gpui-component 1.0.0 pads a tab of its default size 0.75 rem on each
/// side (tab/tab.rs, `TabVariant::inner_paddings`), and `Root` sets the rem
/// to `Theme::font_size`: the connector's tab, where the theme states no
/// side padding, is padded the same. The theme is ios-13's light one,
/// which states no `tab.tab(NONE).padding` and whose font, 17 px, is not
/// gpui's 16 px rem, so a padding taken at 16 px would differ; its tab's
/// least width is set to 0 so it does not bind. Upstream's padding is its
/// child's offset in its tab less the tab's 1 px start border, which a tab
/// of the `Tab` variant keeps in a bar (tab/tab.rs:193-197,
/// `TabVariant::normal` and `TabVariant::selected`; tab/tab_bar.rs,
/// `TabBar::render`, `tab_bar_prefix`).
#[gpui::test]
fn an_unstated_tab_padding_is_three_quarters_of_a_rem(cx: &mut TestAppContext) {
    use native_theme::{PartPatch, TabRule, ThemePatch};
    let mut r = preset_resolved(Preset::Ios13, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new().tab(TabRule::new().tab(PartPatch::new().min_size([Some(0.), None]))),
    );
    let look = mapped(TabLook::of(&r), "ios-13's tab bar");
    let Some(look) = look else {
        return;
    };
    assert_eq!(
        (look.padding_left_stated, look.padding_right_stated),
        (None, None),
        "ios-13 states no tab side padding"
    );
    assert_eq!(
        (look.padding_left, look.padding_right),
        (px(12.), px(12.)),
        "0.8.2's fields keep its 12 px where the theme states none"
    );
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let handle = cx.add_window(|window, cx| {
        let view = cx.new(|_| TabPaddings);
        gpui_component::Root::new(view, window, cx)
    });
    let cx = &mut VisualTestContext::from_window(handle.into(), cx);
    redraw(cx);
    let font_size = cx.update(|_, cx| gpui_component::Theme::global(cx).font_size);
    assert!(
        (f32::from(font_size) - 16.).abs() >= 1.,
        "the font is not gpui's default rem: {font_size:?}"
    );
    let rem = 0.75 * f32::from(font_size);
    let upstream =
        f32::from(bounds(cx, "upstream-child").left() - bounds(cx, "upstream-tab").left()) - 1.;
    let tab = bounds(cx, "native-tab");
    let native = (f32::from(tab.size.width) - 2. * f32::from(look.border_width)) / 2.;
    let scale = cx.update(|window, _| window.scale_factor());
    let within = |a: f32, b: f32| (a - b).abs() * scale <= 0.5;
    assert!(
        within(upstream, rem),
        "upstream's: {upstream} against {rem}"
    );
    assert!(
        within(native, upstream),
        "the connector's: {native} against {upstream}"
    );
}

/// The tab bar draws a tab at least [`TabLook::min_width_stated`] wide: a
/// tab whose label is far narrower than a stated least width of 200 is
/// 200 wide (0.8.2's `min_width` holds the same 200 here, and 0 where the
/// theme states none, which the bar does not draw).
#[gpui::test]
fn the_tab_bar_draws_the_stated_least_width(cx: &mut TestAppContext) {
    use native_theme::{PartPatch, TabRule, ThemePatch};
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new().tab(TabRule::new().tab(PartPatch::new().min_size([Some(200.), None]))),
    );
    let look = mapped(TabLook::of(&r), "kde-breeze's tab bar");
    let Some(look) = look else {
        return;
    };
    assert_eq!(
        (look.min_width_stated, look.min_width),
        (Some(px(200.)), px(200.)),
        "both forms of the stated least width"
    );
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            div()
                .w(px(600.))
                .child(
                    TabBar::new("t")
                        .child(Tab::new("A").debug_selector(|| "a".into()))
                        .selected_index(0),
                )
                .into_any_element()
        }),
    );
    let tab = bounds(cx, "a");
    assert!(
        (f32::from(tab.size.width) - 200.).abs() <= 0.5,
        "the tab is {tab:?}, under a stated least width of 200"
    );
}

#[gpui::test]
fn the_tab_bar_outlines_only_the_selected_tab(cx: &mut TestAppContext) {
    use native_theme::{Preset, ThemeContext};
    let cx = window_with_next(
        cx,
        Preset::KdeBreeze,
        &ThemeContext::light(),
        Box::new(|_, _| {
            div()
                .child(
                    TabBar::new("t")
                        .child(Tab::new("One").debug_selector(|| "one".into()))
                        .child(Tab::new("Two").debug_selector(|| "two".into()))
                        .selected_index(1),
                )
                .into_any_element()
        }),
    );
    let look = TabLook::of(&preset_resolved(Preset::KdeBreeze, &ThemeContext::light()));
    assert!(look.is_ok(), "kde-breeze draws the connector's bar");
    let Ok(look) = look else {
        return;
    };
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let [min_width, min_height] = r.tab.tab(WidgetState::NONE).min_size;
    let (one, two) = (bounds(cx, "one"), bounds(cx, "two"));
    assert_eq!(Some(one.size.height), min_height.map(px));
    assert!(min_width.is_some_and(|w| one.size.width >= px(w)));
    assert_eq!(
        Some(two.origin.x - (one.origin.x + one.size.width)),
        r.tab.item_gap.map(px),
        "neighbouring tabs tab.item_gap apart"
    );
    // gpui paints a box's fill and its border as two quads.
    let painted = |cx: &mut VisualTestContext, b: Bounds<Pixels>| {
        cx.update(|window, _| {
            let b = b.scale(window.scale_factor());
            let quads = part_quads(window);
            // The indicator is the tab's own shape cut to its rows, and
            // GPUI Fast's scene is not in paint order.
            let fill = quads
                .iter()
                .find(|q| {
                    q.bounds == b
                        && !q.background.is_transparent()
                        && q.content_mask.bounds.contains(&b.center())
                })
                .and_then(|q| q.background.as_solid());
            let edge = quads
                .iter()
                .find(|q| q.bounds == b && q.border_widths.top.0 > 0.)
                .map(|q| q.border_color);
            (fill, edge)
        })
    };
    assert_eq!(
        painted(cx, two),
        (Some(look.active), Some(look.border)),
        "the selected tab: its fill outlined in its stroke"
    );
    // An unselected tab's fill is a frame over the bar that fades in and
    // out (K57): read after its fade, laid over the bar. The fade's next
    // frame is delivered as `fill_after` delivers it.
    let settled = |cx: &mut VisualTestContext| {
        redraw(cx);
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(200));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        redraw(cx);
    };
    let bits = |c: gpui::Hsla| {
        let c = c.to_rgb();
        [c.r, c.g, c.b, c.a].map(|v| (v * 255.0).round() as u8)
    };
    let on_bar = |fill: Option<gpui::Hsla>| bits(fill.map_or(look.bar, |f| over(look.bar, f)));
    cx.simulate_mouse_move(centre(one), None, Modifiers::default());
    settled(cx);
    assert_eq!(
        on_bar(painted(cx, one).0),
        bits(look.hover),
        "hovered: tab.tab(HOVER).fill"
    );
    cx.simulate_mouse_move(point(px(500.), px(400.)), None, Modifiers::default());
    settled(cx);
    let (fill, edge) = painted(cx, one);
    assert_eq!(on_bar(fill), bits(look.idle));
    assert!(
        edge.is_none_or(|e| e.is_transparent()),
        "the unselected tab has no outline"
    );
}

/// docs/platform-facts.md:1361-1363: the selected tab's line, as thick as
/// stated, across the tab's outer edge on the stated side -- Breeze's on top,
/// Material's at the bottom.
#[gpui::test]
fn the_selected_breeze_tab_carries_its_indicator(cx: &mut TestAppContext) {
    let [(preset, ctx), _] = presets();
    selected_tab_carries_the_stated_indicator(cx, preset, &ctx);
}

#[gpui::test]
fn the_selected_material_tab_carries_its_indicator(cx: &mut TestAppContext) {
    let [_, (preset, ctx)] = presets();
    selected_tab_carries_the_stated_indicator(cx, preset, &ctx);
}

fn selected_tab_carries_the_stated_indicator(
    cx: &mut TestAppContext,
    preset: native_theme::Preset,
    ctx: &native_theme::ThemeContext,
) {
    {
        let cx = window_with_next(
            cx,
            preset,
            ctx,
            Box::new(|_, _| {
                div()
                    .child(
                        TabBar::new("t")
                            .child(Tab::new("One"))
                            .child(Tab::new("Two").debug_selector(|| "two".into()))
                            .selected_index(1),
                    )
                    .into_any_element()
            }),
        );
        let indicator = TabLook::of(&preset_resolved(preset, ctx))
            .ok()
            .and_then(|l| l.indicator);
        assert!(
            indicator.is_some(),
            "{preset:?} states a selected tab's line"
        );
        let (two, line) = (bounds(cx, "two"), bounds(cx, "native-tab-indicator"));
        assert_eq!(
            line.size.width, two.size.width,
            "{preset:?}: across the tab"
        );
        assert_eq!(
            Some(line.size.height),
            indicator.map(|i| i.width),
            "{preset:?}"
        );
        let edge = match indicator.map(|i| i.side) {
            Some(native_theme::TabIndicatorSide::Top) => line.origin.y == two.origin.y,
            Some(native_theme::TabIndicatorSide::Bottom) => {
                line.origin.y + line.size.height == two.origin.y + two.size.height
            }
            None => false,
        };
        assert!(edge, "{preset:?}: along the stated edge");
    }
}

// ---------------------------------------------------------------------------
// The selected tab's outward corners: tab.active_outward_corner_radius
// ---------------------------------------------------------------------------

/// The light `windows-11` theme, resolved, with
/// `tab.active_outward_corner_radius` set on it to `radius` and `edit`
/// applied: the preset states 4 (G3 T15), and the tests set the radius on
/// the resolved theme, whose fields are public, to try it unstated and at
/// other values too. Its selected tab is drawn on its place, whatever margin
/// the preset states (`off_place` tries one).
fn windows_11(
    radius: Option<f32>,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> native_theme::ResolvedTheme {
    use native_theme::{Edges, PartPatch, Preset, TabRule, ThemeContext, ThemePatch};
    let mut r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    r.tab.active_outward_corner_radius = radius;
    let in_place = PartPatch::new().margin(Edges::ZERO);
    r.apply_patch(
        &ThemePatch::new().tab(TabRule::new().states(WidgetState::SELECTED).tab(in_place)),
    );
    edit(&mut r);
    r
}

/// `r` with a selected tab's line stated along the tab's bottom: 2 px of
/// the accent's fill.
fn bottom_indicator(r: &mut native_theme::ResolvedTheme) {
    use native_theme::{Paint, PartPatch, TabIndicatorSide, TabRule, ThemePatch};
    let line = PartPatch::new()
        .fill(Paint::Solid(r.colors.accent.fill))
        .min_size([None, Some(2.)]);
    r.apply_patch(
        &ThemePatch::new().tab(TabRule::new().states(WidgetState::SELECTED).indicator(line)),
    );
    r.tab.indicator_side = Some(TabIndicatorSide::Bottom);
}

/// Each part's bounds, as a bar hands them to its observer, in order.
type Reported = Rc<RefCell<Vec<(Part, Bounds<Pixels>)>>>;

/// A window drawing three tabs, `two` selected, in a 320px bar under
/// [`windows_11`]'s theme, installed as `crate::apply` installs one; the bar
/// hands `parts` each tab's bounds. With it, the bar's look.
fn folder_window(
    cx: &mut TestAppContext,
    radius: Option<f32>,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
    parts: Reported,
) -> (&mut VisualTestContext, crate::Mapped<TabLook>) {
    folder_window_counted(cx, radius, edit, parts, Rc::new(Cell::new(0)))
}

/// [`folder_window`], counting in `renders` each time the window's view
/// renders the bar.
fn folder_window_counted(
    cx: &mut TestAppContext,
    radius: Option<f32>,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
    parts: Reported,
    renders: Rc<Cell<usize>>,
) -> (&mut VisualTestContext, crate::Mapped<TabLook>) {
    let r = windows_11(radius, edit);
    let look = TabLook::of(&r);
    assert!(
        look.is_ok(),
        "windows-11 draws the connector's bar: {look:?}"
    );
    let build: Build = Box::new(move |_, _| {
        renders.set(renders.get() + 1);
        let parts = parts.clone();
        TabBar::new("t")
            .w(px(320.))
            .child(Tab::new("One").debug_selector(|| "one".into()))
            .child(Tab::new("Two").debug_selector(|| "two".into()))
            .child(Tab::new("Three").debug_selector(|| "three".into()))
            .selected_index(1)
            .on_part_bounds(Rc::new(move |part, b, _, _| {
                parts.borrow_mut().push((part, b))
            }))
            .into_any_element()
    });
    (window_with_preset_resolved(cx, &r, build), look)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

/// docs/platform-facts.md §2.11 `active_outward_corner_radius`: windows-11
/// with a radius of 4 and its outline of 1 gives the numbers every
/// connector's test shares -- the left curve about `(x0 - 3, y1 - 4)` in the
/// square `[x0 - 3, x0 + 1] x [y1 - 4, y1]`, the right one about
/// `(x1 + 3, y1 - 4)` in `[x1 - 1, x1 + 3] x [y1 - 4, y1]`; in each, the
/// fill an annulus from 3 to `4 * sqrt(2) + 1` in `tab.tab(SELECTED).fill`
/// and the outline one from 3 to 4 in `tab.tab(SELECTED).stroke.color`, painted over the
/// fill's inner band -- with the top corners at 8. Without an outline the
/// fill begins at 4.
#[test]
fn the_flares_are_the_shapes_geometry() -> crate::Mapped<()> {
    let look = TabLook::of(&windows_11(Some(4.), |_| {}))?;
    assert_eq!(look.border_width, px(1.), "windows-11's outline");
    assert_eq!(look.outward_radius, Some(px(4.)));
    assert_eq!(look.radius, px(8.), "the top corners");
    let (x0, x1, y1) = (20., 120., 42.);
    let tab = Bounds::new(point(px(x0), px(10.)), gpui::size(px(x1 - x0), px(32.)));
    let far = 4. * std::f32::consts::SQRT_2 + 1.;
    // (square's left edge, centre's x, outer radius, width, colour)
    let expected = [
        (x0 - 3., x0 - 3., far, far - 3., look.active),
        (x1 - 1., x1 + 3., far, far - 3., look.active),
        (x0 - 3., x0 - 3., 4., 1., look.border),
        (x1 - 1., x1 + 3., 4., 1., look.border),
    ];
    let quads = tab_bar::flare_quads(tab, &look);
    assert_eq!(quads.len(), expected.len(), "{quads:?}");
    for (q, (left, centre, outer, width, colour)) in quads.iter().zip(expected) {
        let at = |b: Bounds<Pixels>| {
            [
                f32::from(b.left()),
                f32::from(b.top()),
                f32::from(b.right()),
                f32::from(b.bottom()),
            ]
        };
        let square = [left, y1 - 4., left + 4., y1];
        let ring = [
            centre - outer,
            y1 - 4. - outer,
            centre + outer,
            y1 - 4. + outer,
        ];
        assert!(
            at(q.clip).iter().zip(square).all(|(a, b)| near(*a, b)),
            "{q:?}: the square {square:?}"
        );
        assert!(
            at(q.bounds).iter().zip(ring).all(|(a, b)| near(*a, b)),
            "{q:?}: the ring {ring:?}"
        );
        assert!(near(f32::from(q.radius), outer), "{q:?}");
        assert!(near(f32::from(q.width), width), "{q:?}");
        assert_eq!(q.color, colour, "{q:?}");
    }
    // No outline: the fills alone.
    let mut thin = look;
    thin.border_width = px(0.);
    let quads = tab_bar::flare_quads(tab, &thin);
    assert_eq!(quads.len(), 2, "{quads:?}");
    assert!(quads.iter().all(|q| q.color == thin.active));
    assert!(
        quads.iter().all(|q| near(f32::from(q.width), far - 4.)),
        "without an outline the fill begins at the radius: {quads:?}"
    );
    // Unstated or 0: today's shape, no flare.
    for radius in [None, Some(0.)] {
        let look = TabLook::of(&windows_11(radius, |_| {}))?;
        assert_eq!(look.outward_radius, None, "{radius:?}");
        assert!(tab_bar::flare_quads(tab, &look).is_empty(), "{radius:?}");
    }
    // Not finite: no look, so the bar is gpui-component's.
    for radius in [f32::NAN, f32::INFINITY, -1.] {
        assert!(
            TabLook::of(&windows_11(Some(radius), |_| {})).is_err(),
            "{radius}"
        );
    }
    Ok(())
}

/// The quads the last frame painted in `flare`'s colour clipped to its
/// square, which only the flare's own two quads are clipped to.
fn painted_in(cx: &mut VisualTestContext, flare: &tab_bar::FlareQuad) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let clip = flare.clip.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| q.content_mask.bounds == clip && q.border_color == flare.color)
            .collect()
    })
}

/// The corner radius, in device pixels, the engine paints `flare` with as the
/// quad `painted`: the flare's own on official GPUI; on GPUI Fast the
/// flare's clamped to half the shorter side of the painted bounds, which it
/// snaps to device pixels, as the flare's radius is half its own bounds' side
/// (gpui-fast 0.1.23 `src/window.rs:4127`, `snap_corner_radii`).
fn painted_radius(flare: &tab_bar::FlareQuad, painted: &gpui::Quad, s: f32) -> f32 {
    let stated = f32::from(flare.radius) * s;
    if cfg!(feature = "gpui-fast") {
        let side = painted
            .bounds
            .size
            .width
            .0
            .min(painted.bounds.size.height.0);
        stated.min(side / 2.)
    } else {
        stated
    }
}

/// Each of `flares` painted once, as `flare_quads` gives it: an annulus
/// drawn as a transparent quad's border in its colour, about its centre,
/// clipped to its square, with the radius the engine paints it with
/// ([`painted_radius`]).
fn assert_flares_painted(cx: &mut VisualTestContext, flares: &[tab_bar::FlareQuad], when: &str) {
    assert_eq!(
        flares.len(),
        4,
        "{when}: two flares, each a fill and an outline"
    );
    let s = cx.update(|window, _| window.scale_factor());
    for flare in flares {
        let painted = painted_in(cx, flare);
        assert_eq!(painted.len(), 1, "{when}: {flare:?} painted as {painted:?}");
        for q in painted {
            let centre = |b: Bounds<gpui::ScaledPixels>| {
                (
                    b.origin.x.0 + b.size.width.0 / 2.,
                    b.origin.y.0 + b.size.height.0 / 2.,
                )
            };
            let (want, got) = (centre(flare.bounds.scale(s)), centre(q.bounds));
            assert!(
                (want.0 - got.0).abs() <= 0.5 && (want.1 - got.1).abs() <= 0.5,
                "{when}: {flare:?} centred at {got:?}, not {want:?}"
            );
            assert!(q.background.is_transparent(), "{when}: {q:?}");
            assert_eq!(q.border_color, flare.color, "{when}: {q:?}");
            assert_eq!(
                q.corner_radii.top_left.0,
                painted_radius(flare, &q, s),
                "{when}"
            );
            let e = q.border_widths;
            let width = f32::from(flare.width) * s;
            assert!(
                [e.top.0, e.right.0, e.bottom.0, e.left.0]
                    .iter()
                    .all(|b| (b - width).abs() <= 0.5),
                "{when}: {q:?} is not {width} wide"
            );
        }
    }
}

/// The selected tab's outline quads, found by its bounds and colour: its
/// border widths, top, right, bottom and left, in scaled pixels.
fn selected_outline(
    cx: &mut VisualTestContext,
    tab: Bounds<Pixels>,
    look: &TabLook,
) -> Vec<[f32; 4]> {
    cx.update(|window, _| {
        let b = tab.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| q.bounds == b && q.border_color == look.border)
            .map(|q| {
                let e = q.border_widths;
                [e.top.0, e.right.0, e.bottom.0, e.left.0]
            })
            .collect()
    })
}

/// Under windows-11 with a radius of 4: the selected tab's two flares are
/// painted, each clipped to its square inside the row; the selected tab's
/// outline has no bottom edge and its other sides are `w`; the first tab
/// starts `r` inside the row, and the bar reports the selected tab's bounds
/// to its bottom edge, which has no border.
#[gpui::test]
fn the_selected_tab_curves_out_at_its_feet(cx: &mut TestAppContext) {
    let parts = Rc::new(RefCell::new(Vec::new()));
    let (cx, look) = folder_window(cx, Some(4.), |_| {}, parts.clone());
    let Ok(look) = look else { return };
    let (bar, one, two) = (
        bounds(cx, "native-tab-bar"),
        bounds(cx, "one"),
        bounds(cx, "two"),
    );
    assert_eq!(
        one.left() - bar.left(),
        px(4.),
        "the room at the row's start"
    );
    let flares = tab_bar::flare_quads(two, &look);
    assert_eq!(flares.len(), 4);
    assert!(
        flares.iter().all(|f| bar.contains(&f.clip.origin)
            && bar.contains(&point(f.clip.right() - px(0.5), f.clip.bottom() - px(0.5)))),
        "the squares lie inside the row"
    );
    assert_flares_painted(cx, &flares, "the first frame");
    let s = cx.update(|window, _| window.scale_factor());
    let w = f32::from(look.border_width) * s;
    let outline = selected_outline(cx, two, &look);
    assert!(!outline.is_empty(), "the selected tab's outline is painted");
    assert!(
        outline.iter().all(|e| *e == [w, w, 0., w]),
        "the outline has no bottom edge: {outline:?}"
    );
    assert_eq!(
        parts
            .borrow()
            .iter()
            .rev()
            .find(|(part, _)| *part == Part::Tab(1))
            .map(|(_, b)| *b),
        Some(two),
        "Part::Tab reaches the selected tab's bottom, which has no border"
    );
}

/// On official GPUI, whose `scene_quads` is the scene in paint order: every quad
/// of a tab, its indicator's included, comes before the flares' first.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn the_flares_are_painted_after_every_tab(cx: &mut TestAppContext) {
    let (cx, look) = folder_window(
        cx,
        Some(4.),
        bottom_indicator,
        Rc::new(RefCell::new(Vec::new())),
    );
    let Ok(look) = look else { return };
    let tabs = ["one", "two", "three", "native-tab-indicator"].map(|name| bounds(cx, name));
    let flares = tab_bar::flare_quads(tabs[1], &look);
    let order = cx.update(|window, _| {
        let s = window.scale_factor();
        let quads = scene_quads(window);
        let tabs = tabs.map(|b| b.scale(s));
        let clips: Vec<_> = flares.iter().map(|f| f.clip.scale(s)).collect();
        (
            quads.iter().rposition(|q| tabs.contains(&q.bounds)),
            quads
                .iter()
                .position(|q| clips.contains(&q.content_mask.bounds)),
        )
    });
    match order {
        (Some(last_tab), Some(first_flare)) => assert!(
            last_tab < first_flare,
            "a tab's quad at {last_tab} after a flare's at {first_flare}"
        ),
        _ => panic!("tabs and flares are not both painted: {order:?}"),
    }
}

/// A frame drawn after the first with nothing changed, without
/// `window.refresh()`, still paints the flares: GPUI Fast's reuse of an
/// unchanged view keeps them. On GPUI Fast the view does not render again
/// for that frame, so the frame is the reuse.
#[gpui::test]
fn the_flares_outlast_a_frame_with_nothing_changed(cx: &mut TestAppContext) {
    let renders = Rc::new(Cell::new(0));
    let (cx, look) = folder_window_counted(
        cx,
        Some(4.),
        |_| {},
        Rc::new(RefCell::new(Vec::new())),
        renders.clone(),
    );
    let Ok(look) = look else { return };
    let flares = tab_bar::flare_quads(bounds(cx, "two"), &look);
    assert_flares_painted(cx, &flares, "the first frame");
    let before = renders.get();
    assert!(before > 0, "the view rendered the bar");
    cx.update(|w, cx| w.draw(cx).clear(cx));
    #[cfg(feature = "gpui-fast")]
    assert_eq!(
        renders.get(),
        before,
        "the second frame rendered the view again, so it was no reuse"
    );
    assert_flares_painted(cx, &flares, "a second frame with nothing changed");
}

/// The selected tab's label does not move when the tab curves out: with
/// `tab.tab(NONE).min_size[1]` 0, so the label's line box and padding set the tab's
/// height, the selected tab is as tall with the radius stated as without,
/// its missing bottom edge made up in its bottom padding.
#[gpui::test]
fn a_tab_that_curves_out_keeps_its_labels_place(cx: &mut TestAppContext) {
    let height = |cx: &mut TestAppContext, radius| {
        let (cx, _) = folder_window(
            cx,
            radius,
            |r| {
                use native_theme::{PartPatch, TabRule, ThemePatch};
                r.apply_patch(
                    &ThemePatch::new()
                        .tab(TabRule::new().tab(PartPatch::new().min_size([None, Some(0.)]))),
                );
            },
            Rc::new(RefCell::new(Vec::new())),
        );
        bounds(cx, "two").size.height
    };
    let square = height(cx, None);
    let curved = height(cx, Some(4.));
    assert_eq!(curved, square, "the selected tab's height moved");
}

/// The quads the last frame painted in `flare`'s colour with its bounds,
/// each edge within the device pixel gpui may move it by, found without its
/// mask, which gpui widens to whole device pixels at a fractional scale; each
/// with the radius the engine paints it with ([`painted_radius`]).
fn painted_about(cx: &mut VisualTestContext, flare: &tab_bar::FlareQuad) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let s = window.scale_factor();
        let b = flare.bounds.scale(s);
        let edges = |b: Bounds<gpui::ScaledPixels>| {
            [
                b.origin.x.0,
                b.origin.y.0,
                b.origin.x.0 + b.size.width.0,
                b.origin.y.0 + b.size.height.0,
            ]
        };
        let want = edges(b);
        let quads: Vec<gpui::Quad> = scene_quads(window)
            .into_iter()
            .filter(|q| {
                q.border_color == flare.color
                    && q.background.is_transparent()
                    && edges(q.bounds)
                        .iter()
                        .zip(want)
                        .all(|(got, want)| (got - want).abs() <= 1.)
            })
            .collect();
        for q in &quads {
            assert_eq!(
                q.corner_radii.top_left.0,
                painted_radius(flare, q, s),
                "{flare:?} painted as {q:?}"
            );
        }
        quads
    })
}

/// The signed distance of the device point `p` from the border of `q`, a
/// quad of one corner radius and one border width all round, as gpui's quad
/// shader computes it (gpui-pre-wgpu 0.3.12 `src/shaders.wgsl`, `fs_quad`,
/// `quad_sdf_impl`): negative inside the border, so a pixel whose centre
/// lies at or below 0 is at least half painted in the border's colour.
fn border_sdf(q: &gpui::Quad, p: (f32, f32)) -> f32 {
    let half = (q.bounds.size.width.0 / 2., q.bounds.size.height.0 / 2.);
    let centre_to_point = (
        p.0 - q.bounds.origin.x.0 - half.0,
        p.1 - q.bounds.origin.y.0 - half.1,
    );
    let radius = q.corner_radii.top_left.0;
    let border = q.border_widths.top.0;
    let corner_to_point = (
        centre_to_point.0.abs() - half.0,
        centre_to_point.1.abs() - half.1,
    );
    let corner_centre_to_point = (corner_to_point.0 + radius, corner_to_point.1 + radius);
    let outer = if radius == 0. {
        corner_centre_to_point.0.max(corner_centre_to_point.1)
    } else {
        corner_centre_to_point
            .0
            .max(0.)
            .hypot(corner_centre_to_point.1.max(0.))
            + corner_centre_to_point
                .0
                .max(corner_centre_to_point.1)
                .min(0.)
            - radius
    };
    let inner = if corner_centre_to_point.0 <= 0. || corner_centre_to_point.1 <= 0. {
        -(corner_to_point.0 + border).max(corner_to_point.1 + border)
    } else if corner_to_point.0 + border > 0. || corner_to_point.1 + border > 0. {
        -1.
    } else {
        -(outer + border)
    };
    inner.max(outer)
}

/// At fractional scales, where gpui snaps each quad's bounds and border width
/// to device pixels but not its corner radius (which GPUI Fast clamps to the
/// snapped bounds, [`painted_radius`]), every device pixel of a
/// flare's square outside the curve, from a pixel beyond the outline's outer
/// edge at `r - w` on, is painted by the fill or the outline: no seam opens
/// between them. Read from the painted quads through the shader's distance.
#[gpui::test]
fn at_a_fractional_scale_no_seam_opens_between_fill_and_outline(cx: &mut TestAppContext) {
    let (cx, look) = folder_window(cx, Some(4.), |_| {}, Rc::new(RefCell::new(Vec::new())));
    let Ok(look) = look else { return };
    let (rr, w) = (4., f32::from(look.border_width));
    for scale in [1.25, 1.5, 1.75] {
        cx.simulate_scale_factor_change(scale);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let s = cx.update(|window, _| window.scale_factor());
        assert_eq!(s, scale, "the window took the scale");
        let flares = tab_bar::flare_quads(bounds(cx, "two"), &look);
        assert_eq!(flares.len(), 4, "{scale}");
        let (fills, outlines) = flares.split_at(2);
        for (fill, outline) in fills.iter().zip(outlines) {
            let painted: Vec<gpui::Quad> = [fill, outline]
                .into_iter()
                .flat_map(|f| {
                    let quads = painted_about(cx, f);
                    assert_eq!(quads.len(), 1, "{scale}: {f:?} painted as {quads:?}");
                    quads
                })
                .collect();
            for q in &painted {
                let e = q.border_widths;
                assert!(
                    e.top == e.right && e.top == e.bottom && e.top == e.left,
                    "{scale}: {q:?}"
                );
            }
            let square = fill.clip.scale(s);
            let b = fill.bounds.scale(s);
            let centre = (
                b.origin.x.0 + b.size.width.0 / 2.,
                b.origin.y.0 + b.size.height.0 / 2.,
            );
            let mut bare = Vec::new();
            let (x0, y0) = (square.origin.x.0.floor(), square.origin.y.0.floor());
            let (x1, y1) = (
                (square.origin.x.0 + square.size.width.0).ceil(),
                (square.origin.y.0 + square.size.height.0).ceil(),
            );
            let mut y = y0 + 0.5;
            while y < y1 {
                let mut x = x0 + 0.5;
                while x < x1 {
                    let inside = x > square.origin.x.0
                        && x < square.origin.x.0 + square.size.width.0
                        && y > square.origin.y.0
                        && y < square.origin.y.0 + square.size.height.0;
                    let d = (x - centre.0).hypot(y - centre.1);
                    if inside && d >= (rr - w) * s + 1. {
                        let painted_here = painted.iter().any(|q| {
                            q.content_mask
                                .bounds
                                .contains(&point(gpui::ScaledPixels(x), gpui::ScaledPixels(y)))
                                && border_sdf(q, (x, y)) <= 0.
                        });
                        if !painted_here {
                            bare.push((x, y, d / s));
                        }
                    }
                    x += 1.;
                }
                y += 1.;
            }
            assert!(
                bare.is_empty(),
                "{scale}: pixels of {fill:?} painted by neither ring (x, y, distance): {bare:?}"
            );
        }
    }
}

/// With a bottom indicator and the radius both stated: the line spans the
/// tab's outer width at its bottom, which has no border to inset it by, and
/// the flares are painted over its ends as without it.
#[gpui::test]
fn a_bottom_indicator_reaches_the_bottom_of_a_tab_that_curves_out(cx: &mut TestAppContext) {
    let (cx, look) = folder_window(
        cx,
        Some(4.),
        bottom_indicator,
        Rc::new(RefCell::new(Vec::new())),
    );
    let Ok(look) = look else { return };
    let (two, line) = (bounds(cx, "two"), bounds(cx, "native-tab-indicator"));
    assert_eq!(line.bottom(), two.bottom(), "along the tab's bottom edge");
    assert_eq!(
        (line.left(), line.right()),
        (two.left(), two.right()),
        "across the tab"
    );
    assert_flares_painted(cx, &tab_bar::flare_quads(two, &look), "with a bottom line");
}

/// With the radius unstated: no flare, the selected tab's outline has the
/// bottom edge the theme states, `w` wide as the others (windows-11 states
/// none there, so the line round the tab is patched whole), and the first tab
/// starts at the row's start.
#[gpui::test]
fn without_the_radius_the_selected_tab_keeps_its_bottom_edge(cx: &mut TestAppContext) {
    use native_theme::{Color, PartPatch, Stroke, TabRule, ThemePatch};
    let whole = |r: &mut native_theme::ResolvedTheme| {
        let line = Stroke::uniform(1.0, Color::from_srgb8(0x12, 0x34, 0x56, 0xff));
        let selected = TabRule::new()
            .states(WidgetState::SELECTED)
            .tab(PartPatch::new().stroke(line));
        r.apply_patch(&ThemePatch::new().tab(selected));
    };
    let (cx, look) = folder_window(cx, None, whole, Rc::new(RefCell::new(Vec::new())));
    let Ok(look) = look else { return };
    let (bar, one, two) = (
        bounds(cx, "native-tab-bar"),
        bounds(cx, "one"),
        bounds(cx, "two"),
    );
    assert_eq!(one.left(), bar.left(), "no room at the row's start");
    let mut stated = look;
    stated.outward_radius = Some(px(4.));
    for flare in tab_bar::flare_quads(two, &stated) {
        let painted = painted_in(cx, &flare);
        assert!(painted.is_empty(), "a flare painted: {painted:?}");
    }
    let s = cx.update(|window, _| window.scale_factor());
    let w = f32::from(look.border_width) * s;
    let outline = selected_outline(cx, two, &look);
    assert!(!outline.is_empty(), "the selected tab's outline is painted");
    assert!(
        outline.iter().all(|e| *e == [w, w, w, w]),
        "the outline keeps its bottom edge: {outline:?}"
    );
}

#[gpui::test]
fn the_separator_is_the_stated_thickness(cx: &mut TestAppContext) {
    use native_theme::{Preset, ThemeContext};
    let cx = window_with_next(
        cx,
        Preset::Material3,
        &ThemeContext::dark(),
        Box::new(|_, _| {
            div()
                .w(px(200.))
                .child(Separator::horizontal())
                .into_any_element()
        }),
    );
    let r = preset_resolved(Preset::Material3, &ThemeContext::dark());
    let line = bounds(cx, "native-separator");
    assert_eq!(line.size.height, px(r.separator.thickness));
    assert_eq!(line.size.width, px(200.));
    assert_eq!(
        SeparatorLook::of(&r).map(|l| l.color),
        Ok(crate::hsla(r.separator.color))
    );
}

/// Adwaita's lines are translucent, libadwaita's `$border_color`
/// (gnome-black-box.md GN-46's dumps: the window text at 15 % at normal
/// contrast, at 50 % under High): the separator's line and an unchecked
/// check box's outline are painted in the stated colour, its alpha kept,
/// so the renderer lays them over whatever lies under them, never a grey
/// made opaque over some ground first; and the colour gpui-component's own
/// widgets take for their borders (`ThemeColor::border`) is the stated
/// `colors.window.border`, its alpha kept too. Light and dark, at normal
/// contrast and High. A splitter's line is painted in its stated colour too,
/// and a list's frame, which GNOME's has not (gnome.md 1.24), in the
/// separator's, patched in.
#[gpui::test]
fn adwaitas_translucent_lines_are_painted_translucent(base: &mut TestAppContext) {
    use button::{quads_within, same};
    use gpui_component::ActiveTheme as _;
    use native_theme::{Contrast, ListRule, PartPatch, Stroke, ThemePatch};
    for scheme in [ThemeContext::light(), ThemeContext::dark()] {
        for contrast in [Contrast::Normal, Contrast::High] {
            let ctx = scheme.clone().with_contrast(contrast);
            let mut r = preset_resolved(Preset::Adwaita, &ctx);
            let framed = PartPatch::new().stroke(Stroke::uniform(1.0, r.separator.color));
            r.apply_patch(&ThemePatch::new().list(ListRule::new().container(framed)));
            let line = crate::hsla(r.separator.color);
            assert!(
                line.a > 0.0 && line.a < 1.0,
                "precondition: {ctx:?}: adwaita's separator is translucent: {line:?}"
            );
            let look = CheckboxLook::of(&r, false, false);
            assert!(look.is_ok(), "{ctx:?}: adwaita's check box maps");
            let Ok(CheckboxLook {
                border: outline, ..
            }) = look
            else {
                return;
            };
            assert!(
                outline.a < 1.0,
                "precondition: {ctx:?}: the unchecked outline is translucent: {outline:?}"
            );
            let frame_line = crate::stroke_color_of(&r.list.container(WidgetState::NONE));
            let handle = crate::fill_color(&r.splitter.handle(WidgetState::NONE));
            assert!(
                frame_line.is_some() && handle.is_some(),
                "precondition: {ctx:?}: the list frame's line and the splitter's are stated"
            );
            let mut app = base.clone();
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(|_, _| {
                    gpui_component::v_flex()
                        .w(px(200.))
                        .child(Separator::horizontal())
                        .child(Checkbox::new("c").label("C"))
                        .child(
                            div()
                                .debug_selector(|| "framed".into())
                                .child(ViewFrame::new("v").h(px(40.)).child(div().size_full())),
                        )
                        .child(
                            div().h(px(40.)).child(
                                crate::widgets::h_resizable("s")
                                    .child(
                                        gpui_base::resizable_panel()
                                            .size(px(100.))
                                            .child(div().size_full()),
                                    )
                                    .child(gpui_base::resizable_panel().child(div().size_full())),
                            ),
                        )
                        .into_any_element()
                }),
            );
            for (what, selector, stated) in [
                ("list frame's line", "framed", frame_line),
                ("splitter's line", "native-splitter-line", handle),
            ] {
                let Some(stated) = stated else {
                    return;
                };
                let laid = bounds(cx, selector);
                let quads = quads_within(cx, laid);
                let painted = |q: &gpui::Quad| {
                    (q.border_widths.top.0 > 0.0 && same(q.border_color, stated))
                        || q.background.as_solid().is_some_and(|c| same(c, stated))
                };
                assert!(
                    quads.iter().any(painted),
                    "{ctx:?}: the {what} is not {stated:?}: {quads:?}"
                );
            }
            // The frame's own line: every quad on the frame's box that draws
            // a line draws it in the stated colour, its alpha kept.
            let edge = bounds(cx, "v-frame");
            let scaled = cx.update(|window, _| edge.scale(window.scale_factor()));
            let lined: Vec<gpui::Quad> = quads_within(cx, edge)
                .into_iter()
                .filter(|q| {
                    let (s, e) = (q.bounds, scaled);
                    q.border_widths.top.0 > 0.0
                        && (s.origin.x.0 - e.origin.x.0).abs() <= 1.0
                        && (s.size.width.0 - e.size.width.0).abs() <= 2.0
                })
                .collect();
            assert!(
                !lined.is_empty()
                    && frame_line.is_some_and(|stated| {
                        lined.iter().all(|q| same(q.border_color, stated))
                    }),
                "{ctx:?}: the list frame's own line is not {frame_line:?}: {lined:?}"
            );
            let border = cx.update(|_, cx| cx.theme().border);
            assert!(
                r.colors
                    .window
                    .border
                    .is_some_and(|stated| same(border, crate::hsla(stated))),
                "{ctx:?}: ThemeColor::border {border:?}, stated {:?}",
                r.colors.window.border
            );
            let laid = bounds(cx, "native-separator");
            let separator = quads_within(cx, laid);
            assert!(
                separator
                    .iter()
                    .any(|q| q.background.as_solid().is_some_and(|c| same(c, line))),
                "{ctx:?}: the separator's line is not {line:?}: {separator:?}"
            );
            let laid = bounds(cx, "native-checkbox-indicator");
            let indicator = quads_within(cx, laid);
            let painted = |q: &gpui::Quad| {
                (q.border_widths.top.0 > 0.0 && same(q.border_color, outline))
                    || q.background.as_solid().is_some_and(|c| same(c, outline))
            };
            assert!(
                indicator.iter().any(painted),
                "{ctx:?}: the unchecked outline is not {outline:?}: {indicator:?}"
            );
        }
    }
}

/// 5420: a vertical line is as tall as its row, whatever the row's alignment
/// of its items, where gpui-component's `h_full` took no height in a row
/// whose height comes from its content: a row centring its items, a row
/// aligning them at the start, and a row 40 high from a sibling.
#[gpui::test]
fn a_vertical_separator_takes_its_rows_height(cx: &mut TestAppContext) {
    use native_theme::{Preset, ThemeContext};
    type Row = fn() -> gpui::Div;
    let rows: [(&str, Row); 3] = [
        ("centred", gpui_component::h_flex),
        ("start", || div().flex().flex_row().items_start()),
        ("plain", || div().flex()),
    ];
    for (what, row) in rows {
        let cx = window_with_next(
            cx,
            Preset::KdeBreeze,
            &ThemeContext::light(),
            Box::new(move |_, _| {
                row()
                    .debug_selector(|| "row".into())
                    .child(div().w(px(20.)).h(px(40.)))
                    .child(Separator::vertical())
                    .child(div().w(px(20.)).h(px(12.)))
                    .into_any_element()
            }),
        );
        assert_eq!(bounds(cx, "row").size.height, px(40.), "{what}: the row");
        assert_eq!(
            bounds(cx, "native-separator").size.height,
            px(40.),
            "{what}: the line takes the row's height"
        );
    }
}

/// A line thinner than a device pixel -- ios-13's `separator.thickness`
/// 0.5, on a 1x display -- is drawn one device pixel thick, where a box of
/// its height took no room (M9-165).
#[gpui::test]
fn a_separator_thinner_than_a_device_pixel_is_one_device_pixel(cx: &mut TestAppContext) {
    use native_theme::{Preset, ThemeContext};
    let r = preset_resolved(Preset::Ios13, &ThemeContext::light());
    assert!(
        r.separator.thickness > 0.0 && r.separator.thickness < 1.0,
        "ios-13's separator.thickness is {}, not under one pixel, so this case tests none",
        r.separator.thickness
    );
    let cx = window_with_next(
        cx,
        Preset::Ios13,
        &ThemeContext::light(),
        Box::new(|_, _| {
            div()
                .w(px(200.))
                .child(Separator::horizontal())
                .into_any_element()
        }),
    );
    let handle = cx.update(|window, _| window.window_handle());
    cx.simulate_window_scale_factor_change(handle, 1.0);
    redraw(cx);
    let line = bounds(cx, "native-separator");
    assert_eq!(
        (line.size.width, line.size.height),
        (px(200.), px(1.)),
        "the 0.5 px separator at scale 1 is not one device pixel thick"
    );
}

/// The trial of the limits row 'gpui lays each length on a device pixel'
/// (the ruling on scales below 1, part 2, section 4.1): below 1 gpui rounds
/// every stated length to whole device pixels before layout, halves toward
/// zero, where KDE's part spans r(s (x + w)) − r(s x), which changes with x:
/// a box 6 wide at 0.75 has 4 device pixels where r(4.5) is 5, one 23 high at
/// 0.5 has 11 where r(11.5) is 12, and three 6 wide in a row at 0.75 end on
/// 12 where r(13.5) is 14. No stated length mends it, since gpui asks for
/// the lengths before it gives the places.
#[gpui::test]
fn below_one_gpui_lays_each_length_on_a_device_pixel(cx: &mut TestAppContext) {
    use native_theme::{Preset, ThemeContext};
    let cx = window_with_next(
        cx,
        Preset::KdeBreeze,
        &ThemeContext::light(),
        Box::new(|_, _| {
            div()
                .flex()
                .items_start()
                .child(
                    div()
                        .w(px(6.))
                        .h(px(23.))
                        .debug_selector(|| "trial-0".into()),
                )
                .child(
                    div()
                        .w(px(6.))
                        .h(px(1.))
                        .debug_selector(|| "trial-1".into()),
                )
                .child(
                    div()
                        .w(px(6.))
                        .h(px(1.))
                        .debug_selector(|| "trial-2".into()),
                )
                .into_any_element()
        }),
    );
    let device = |cx: &mut VisualTestContext, scale: f32, name: &'static str| {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let b = bounds(cx, name);
        [b.left(), b.right(), b.top(), b.bottom()].map(|v| (f32::from(v) * scale).round())
    };
    let [left, right, ..] = device(cx, 0.75, "trial-0");
    assert_eq!((left, right - left), (0., 4.), "6 wide at 0.75");
    let [.., right, _, _] = device(cx, 0.75, "trial-2");
    assert_eq!(right, 12., "three 6 wide at 0.75");
    let [_, _, top, bottom] = device(cx, 0.5, "trial-0");
    assert_eq!((top, bottom - top), (0., 11.), "23 high at 0.5");
}

/// `device_scale` gives the shortest decimal of gpui's `f32` scale, as its
/// own shortest form read back as a double does (review 15, minor 5: with
/// no string): every scale of thousandths from 0.001 to 4 and some of
/// gpui's ratios.
#[test]
fn device_scale_is_the_scales_shortest_decimal() {
    let ratios = [2.0_f32 / 3.0, 1.0 / 3.0, 4.0 / 3.0, 0.1 + 0.2, 1.0 / 7.0];
    for scale in (1..=4000).map(|k| k as f32 / 1000.0).chain(ratios) {
        let read = scale.to_string().parse::<f64>().ok();
        assert_eq!(Some(super::frame::device_scale(scale)), read, "{scale}");
    }
}

/// The trial of the limits row 'gpui places a glyph on a whole device row'
/// (probe G3, K443): KDE places K269's title ink continuously, at s × its
/// logical place, where gpui lays the text's box on a device pixel and
/// rounds each glyph's device origin to a whole row (`Window::paint_glyph`,
/// `SUBPIXEL_VARIANTS_Y` 1): each glyph's top lies on a whole device row
/// (the `fract` check, the glyph rule itself). That the text laid at 10,
/// 10.25 and 10.5 at 0.8, 8, 8.2 and 8.4 device rows, lands on one row each
/// time shows gpui's rounding of the stated top before layout (the limits
/// row 'gpui lays each length on a device pixel'), not the glyph rule.
/// GPUI Fast only, whose test text system paints glyphs
/// ([`scene_read::PaintedGlyphs`]).
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn below_one_gpui_places_a_glyph_on_a_whole_device_row(base: &mut TestAppContext) {
    let mut tops = Vec::new();
    for top in [10.0_f32, 10.25, 10.5] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        );
        let cx = window_with_next(
            &mut app,
            Preset::KdeBreeze,
            &ThemeContext::light(),
            Box::new(move |_, _| {
                div()
                    .relative()
                    .size(px(200.))
                    .child(div().absolute().top(px(top)).left_0().child("Title"))
                    .into_any_element()
            }),
        );
        cx.simulate_scale_factor_change(0.8);
        redraw(cx);
        let rows: Vec<f32> = cx.update(|window, _| {
            scene_read::scene_glyphs(window)
                .into_iter()
                .map(|(g, _)| g.top().0)
                .collect()
        });
        assert!(!rows.is_empty(), "the text at {top} painted glyphs");
        assert!(
            rows.iter().all(|row| row.fract() == 0.0 && *row == rows[0]),
            "at {top}: {rows:?}"
        );
        tops.push(rows[0]);
    }
    assert_eq!(
        (tops[0], tops[1], tops[2]),
        (tops[0], tops[0], tops[0]),
        "one row for 8, 8.2 and 8.4 device rows, the tops rounded before layout"
    );
}

/// Below scale 1 kde-breeze's separator, 1 wide, is one device pixel at the
/// scale's share of its colour, as KDE's Qt draws a pen narrower than a
/// device pixel (kde-more.md K239; the ruling on scales below 1, rule A), at
/// 0.9, 0.75 and 0.5; at 1 its whole colour.
#[gpui::test]
fn below_scale_one_the_separator_is_one_device_pixel_at_the_scale(cx: &mut TestAppContext) {
    use native_theme::{Preset, ThemeContext};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.separator.thickness, 1.0, "kde-breeze's separator");
    let colour = crate::hsla(r.separator.color);
    for scale in [1.0_f32, 0.9, 0.75, 0.5] {
        let cx = window_with_next(
            cx,
            Preset::KdeBreeze,
            &ThemeContext::light(),
            Box::new(|_, _| {
                div()
                    .w(px(200.))
                    .child(Separator::horizontal())
                    .into_any_element()
            }),
        );
        let handle = cx.update(|window, _| window.window_handle());
        cx.simulate_window_scale_factor_change(handle, scale);
        redraw(cx);
        let line = bounds(cx, "native-separator").scale(scale);
        let want = Hsla {
            a: colour.a * scale,
            ..colour
        };
        let drawn = cx.update(|window, _| {
            scene_quads(window)
                .iter()
                .filter(|q| q.bounds.intersects(&line))
                .map(|q| (q.bounds.size.height.0.round(), q.background.as_solid()))
                .collect::<Vec<_>>()
        });
        assert_eq!(drawn, [(1.0, Some(want))], "at {scale}");
    }
}

/// M9x CI item 11 (M9-165 reopened): at scale 1 the separator is painted as
/// a filled quad of its colour over its whole box, which every gpui renderer
/// draws. A border-only quad one device pixel tall, what a line drawn as a
/// border is there, is drawn by none: the Metal, wgpu and DirectX quad
/// shaders take a pixel's border by the half of the quad its centre lies in,
/// the bottom border where it lies on the middle (gpui-pre-apple 0.3.12
/// `src/shaders.metal:133-137`, gpui-pre-wgpu 0.3.12 `src/shaders.wgsl:603-611`,
/// gpui-pre-windows 0.3.12 `src/shaders.hlsl:590-593`), so the one row of such
/// a quad takes the zero bottom border and paints nothing, as the Screenshots
/// run 40218601365 showed on macOS and Windows. Under macos-tahoe (0.5 px)
/// and windows-11 (1 px), light.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_separator_is_painted_as_a_filled_line_at_scale_one(cx: &mut TestAppContext) {
    use native_theme::{Preset, ThemeContext};
    for preset in [Preset::MacosTahoe, Preset::Windows11] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let colour = crate::hsla(r.separator.color);
        let cx = window_with_next(
            cx,
            preset,
            &ThemeContext::light(),
            Box::new(|_, _| {
                div()
                    .w(px(200.))
                    .child(Separator::horizontal())
                    .into_any_element()
            }),
        );
        let handle = cx.update(|window, _| window.window_handle());
        cx.simulate_window_scale_factor_change(handle, 1.0);
        redraw(cx);
        let line = bounds(cx, "native-separator");
        let filled = cx.update(|window, _| {
            let line = line.scale(window.scale_factor());
            scene_quads(window).iter().any(|q| {
                q.bounds == line
                    && line.size.height.0 >= 1.0
                    && q.background.as_solid() == Some(colour)
            })
        });
        assert!(
            filled,
            "{preset:?}: the separator at {line:?} is not painted as a filled quad of {colour:?}"
        );
    }
}

/// Part B's review, item 14(g): at scale 2 the 0.5 px separator of
/// ios-13 is its stated thickness, 0.5 logical px, one device pixel:
/// the device-pixel floor takes the line no thicker where the theme's
/// thickness is a whole device pixel already.
#[gpui::test]
fn a_hairline_separator_is_its_stated_thickness_at_scale_two(cx: &mut TestAppContext) {
    let cx = window_with_next(
        cx,
        native_theme::Preset::Ios13,
        &native_theme::ThemeContext::light(),
        Box::new(|_, _| {
            div()
                .w(px(200.))
                .child(Separator::horizontal())
                .into_any_element()
        }),
    );
    let handle = cx.update(|window, _| window.window_handle());
    cx.simulate_window_scale_factor_change(handle, 2.0);
    redraw(cx);
    let line = bounds(cx, "native-separator");
    assert_eq!(
        line.size.height,
        px(0.5),
        "the 0.5 px separator at scale 2 is not 0.5 logical px, one device pixel"
    );
}

/// The tabs of `tab_window`'s bar, each its own debug selector.
const TAB_NAMES: [&str; 8] = [
    "tab0", "tab1", "tab2", "tab3", "tab4", "tab5", "tab6", "tab7",
];

/// A window drawing a kde-breeze tab bar of [`TAB_NAMES`]' eight tabs,
/// across the harness's 200px column, `selected` selected and its scroll
/// tracked by `handle` where one is given; a click hands `on_click` the
/// tab's index.
fn tab_window(
    cx: &mut TestAppContext,
    selected: Rc<Cell<usize>>,
    on_click: Rc<dyn Fn(usize)>,
    handle: Option<gpui::ScrollHandle>,
) -> &mut VisualTestContext {
    let cx = window_with_next(
        cx,
        native_theme::Preset::KdeBreeze,
        &native_theme::ThemeContext::light(),
        Box::new(move |_, _| {
            use gpui::prelude::FluentBuilder as _;
            let on_click = on_click.clone();
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(selected.get())
                .on_click(move |ix, _, _| on_click(*ix))
                .when_some(handle.clone(), |bar, handle| bar.track_scroll(&handle))
                .into_any_element()
        }),
    );
    // The scroll buttons come in the frame after the one that finds the
    // tabs overflowing (`tab_bar::scroll::overflow_probe`).
    repaint(cx);
    cx
}

/// The first tab, of `tab_window`'s, that the strip's right edge cuts: the
/// bar's, less the scroll buttons kde-breeze's `QTabBar` layout lays
/// beside it where the tabs overflow (kde-more.md K815, K1000).
fn half_hidden_tab(cx: &mut VisualTestContext) -> (usize, &'static str) {
    let bar = bounds(cx, tab_bar::TAB_STRIP_SELECTOR);
    TAB_NAMES
        .into_iter()
        .enumerate()
        .find(|(_, name)| {
            let tab = bounds(cx, name);
            tab.left() < bar.right() && tab.right() > bar.right()
        })
        .expect("the bar's right edge cuts a tab")
}

/// M6-26: a click on a tab the bar's edge half hides scrolls it into view
/// on the next frame, with the bar's own handle where the caller tracks
/// none.
#[gpui::test]
fn a_clicked_half_hidden_tab_scrolls_into_view(cx: &mut TestAppContext) {
    let clicked = Rc::new(Cell::new(None));
    let c = clicked.clone();
    let cx = tab_window(
        cx,
        Rc::new(Cell::new(0)),
        Rc::new(move |ix| c.set(Some(ix))),
        None,
    );
    let bar = bounds(cx, tab_bar::TAB_STRIP_SELECTOR);
    let (ix, name) = half_hidden_tab(cx);
    let tab = bounds(cx, name);
    let visible = point((tab.left() + bar.right()) / 2., tab.center().y);
    cx.simulate_click(visible, Modifiers::default());
    redraw(cx);
    assert_eq!(clicked.get(), Some(ix), "the caller's handler ran");
    let shown = bounds(cx, name);
    assert_eq!(shown.right(), bar.right(), "scrolled just into view");
    assert!(shown.left() >= bar.left());
}

/// M6-26: a tracked handle is the one the bar scrolls, on a click.
#[gpui::test]
fn a_tracked_tab_bar_scrolls_its_handle_on_a_click(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let cx = tab_window(
        cx,
        Rc::new(Cell::new(0)),
        Rc::new(|_| {}),
        Some(handle.clone()),
    );
    let (_, name) = half_hidden_tab(cx);
    let bar = bounds(cx, tab_bar::TAB_STRIP_SELECTOR);
    let tab = bounds(cx, name);
    let visible = point((tab.left() + bar.right()) / 2., tab.center().y);
    cx.simulate_click(visible, Modifiers::default());
    redraw(cx);
    assert_eq!(
        handle.offset().x,
        bar.right() - tab.right(),
        "the tracked handle scrolled the tab just into view"
    );
}

/// A change of the selection from outside the bar, as a menu of the pages
/// makes it, scrolls the newly selected tab just into view, as `QTabBar`
/// does on every change of its current tab (not measured): a tab past
/// the strip's end ends at its end, a tab before its start starts there,
/// and a tab the strip shows whole moves nothing.
#[gpui::test]
fn a_newly_selected_tab_scrolls_into_view(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let selected = Rc::new(Cell::new(0));
    let cx = tab_window(cx, selected.clone(), Rc::new(|_| {}), Some(handle.clone()));
    let bar = bounds(cx, tab_bar::TAB_STRIP_SELECTOR);
    let last = TAB_NAMES.len() - 1;
    let tab = bounds(cx, TAB_NAMES[last]);
    assert!(
        tab.left() > bar.right(),
        "precondition: the last tab is hidden"
    );
    // The view renders the new index again: GPUI Fast reuses a view nothing
    // notified.
    let rerender = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
        redraw(cx);
    };
    selected.set(last);
    rerender(cx);
    assert_eq!(
        handle.offset().x,
        bar.right() - tab.right(),
        "the last tab ends at the strip's end"
    );
    let shown = bounds(cx, TAB_NAMES[last]);
    assert_eq!(shown.right(), bar.right(), "the last tab is shown");
    let before = handle.offset().x;
    selected.set(last - 1);
    rerender(cx);
    assert_eq!(handle.offset().x, before, "a tab shown whole moves nothing");
    selected.set(0);
    rerender(cx);
    assert_eq!(
        handle.offset().x,
        px(0.),
        "the first tab starts at the strip's start"
    );
}

/// The selected tab is scrolled just into view when the bar is first shown,
/// when its width changes and when its tabs change, as `QTabBar` keeps its
/// current tab visible (not measured); a frame that changes none of them
/// leaves the strip where it was scrolled.
#[gpui::test]
fn the_selected_tab_is_revealed_when_shown_resized_or_changed(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let width = Rc::new(Cell::new(200.0_f32));
    let renamed = Rc::new(Cell::new(false));
    let last = TAB_NAMES.len() - 1;
    let (h, w, n) = (handle.clone(), width.clone(), renamed.clone());
    let cx = window_with_next(
        cx,
        native_theme::Preset::KdeBreeze,
        &native_theme::ThemeContext::light(),
        Box::new(move |_, _| {
            let tabs = TAB_NAMES.map(|name| {
                let label = if n.get() && name == "tab3" {
                    "tab3, renamed"
                } else {
                    name
                };
                Tab::new(label).debug_selector(|| name.into())
            });
            div()
                .w(px(w.get()))
                .child(
                    TabBar::new("t")
                        .w_full()
                        .children(tabs)
                        .selected_index(last)
                        .track_scroll(&h),
                )
                .into_any_element()
        }),
    );
    let rerender = |cx: &mut VisualTestContext| {
        for _ in 0..2 {
            cx.update(|window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            });
        }
        redraw(cx);
    };
    let revealed = |cx: &mut VisualTestContext| {
        let bar = bounds(cx, tab_bar::TAB_STRIP_SELECTOR);
        bounds(cx, TAB_NAMES[last]).right() == bar.right()
    };
    rerender(cx);
    assert!(
        revealed(cx),
        "first shown: the selected tab is not revealed"
    );
    let away = |cx: &mut VisualTestContext| {
        handle.set_offset(point(px(0.), px(0.)));
        rerender(cx);
        let bar = bounds(cx, tab_bar::TAB_STRIP_SELECTOR);
        assert!(
            bounds(cx, TAB_NAMES[last]).left() >= bar.right(),
            "a frame that changes nothing scrolled the strip"
        );
    };
    away(cx);
    width.set(180.);
    rerender(cx);
    assert!(revealed(cx), "resized: the selected tab is not revealed");
    away(cx);
    renamed.set(true);
    rerender(cx);
    assert!(
        revealed(cx),
        "a tab renamed: the selected tab is not revealed"
    );
}

/// M6-26: under kde-breeze's `tab.interaction` `QTabBar` the caller's
/// handler runs at the press, before the focus the press gives the
/// half-hidden tab scrolls the strip: the handler sees the strip where it
/// was, and a reveal it asks for itself replaces the one
/// [`a_tracked_tab_bar_scrolls_its_handle_on_a_click`] sees.
#[gpui::test]
fn a_reveal_the_handler_asks_for_at_the_press_replaces_the_bars(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let seen = Rc::new(Cell::new(None));
    let (h, s) = (handle.clone(), seen.clone());
    let cx = tab_window(
        cx,
        Rc::new(Cell::new(0)),
        Rc::new(move |_| {
            s.set(Some(h.offset().x));
            h.scroll_to_item(0);
        }),
        Some(handle.clone()),
    );
    let bar = bounds(cx, tab_bar::TAB_STRIP_SELECTOR);
    let (_, name) = half_hidden_tab(cx);
    let tab = bounds(cx, name);
    let visible = point((tab.left() + bar.right()) / 2., tab.center().y);
    // kde-breeze's press focuses a tab only in a bar that has the focus
    // (kde-more.md K1009): Tab gives it the bar, on its current tab.
    focus_next(cx);
    redraw(cx);
    assert_eq!(handle.offset().x, px(0.), "the current tab is in view");
    cx.simulate_click(visible, Modifiers::default());
    redraw(cx);
    assert_eq!(
        seen.get(),
        Some(px(0.)),
        "the handler ran before the strip moved"
    );
    assert_eq!(handle.offset().x, px(0.), "the handler's reveal won");
}

// ---------------------------------------------------------------------------
// Rendered: geometry and behaviour on the headless platform
// ---------------------------------------------------------------------------

type Build = Box<dyn Fn(&mut Window, &mut Context<Harness>) -> AnyElement>;

struct Harness {
    build: Build,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("harness")
            .tab_group()
            .size(px(400.))
            .flex()
            .items_start()
            .child(
                div()
                    .flex_none()
                    .w(px(200.))
                    .child((self.build)(window, cx)),
            )
    }
}

/// A window drawing `build`, under `preset`'s 0.8.0 theme for its context
/// when one is given, installed through `crate::apply`, with no native theme
/// installed otherwise.
fn window_with(
    cx: &mut TestAppContext,
    theme: Option<(Preset, ThemeContext)>,
    build: Build,
) -> &mut VisualTestContext {
    match theme {
        Some((preset, ctx)) => window_with_next(cx, preset, &ctx, build),
        None => {
            cx.update(gpui_component::init);
            let (_, cx) = cx.add_window_view(|_, _| Harness { build });
            cx.update(|window, cx| window.draw(cx).clear(cx));
            cx
        }
    }
}

/// [`window_with`] under `preset`'s 0.8.0 theme for `ctx` with `edit`
/// applied to the resolved theme before it is installed.
fn window_with_resolved(
    cx: &mut TestAppContext,
    preset: Preset,
    ctx: ThemeContext,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
    build: Build,
) -> &mut VisualTestContext {
    let mut r = preset_resolved(preset, &ctx);
    edit(&mut r);
    window_with_preset_resolved(cx, &r, build)
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} was not laid out"))
}

fn centre(b: Bounds<Pixels>) -> gpui::Point<Pixels> {
    b.center()
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// Gives the window its next frame; how many callbacks waited for it, the
/// shadow meshes' own (`frame::paint_outer_shadows`), which asks for no
/// frame, not counted.
fn next_frame(cx: &mut VisualTestContext) -> usize {
    cx.update(|window, cx| {
        let meshes = crate::widgets::frame::frame_watched(window);
        window
            .simulate_next_frame(cx)
            .saturating_sub(usize::from(meshes))
    })
}

/// The frame drawn again with every element painted anew. GPUI Fast draws
/// an element that reads nothing changed since its last frame from that
/// frame, unpainted (gpui-fast 0.1.23 src/fast/retained.rs,
/// `reusable_record`, which `Window::refresh` turns off for one frame), so
/// what the connector records while painting (`frame::take_fill_paths`,
/// `frame::take_paths`) is read after this, not after [`redraw`], and so is
/// a page that reads what a test changed outside gpui's entities (an `Rc`
/// it holds), which gpui is not told of.
fn repaint(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

/// A key pressed and released, as gpui-component's own tests activate a
/// control (checkbox.rs, `activate_key`).
#[allow(clippy::unwrap_used)]
fn activate_key(cx: &mut VisualTestContext, key: &str) {
    let keystroke = cx
        .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
        .unwrap();
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
}

/// Focus moved to the next tab stop, which must exist.
fn focus_next(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus_next(cx));
    cx.update(|window, cx| assert!(window.focused(cx).is_some(), "nothing took focus"));
}

#[gpui::test]
fn the_indicator_is_the_stated_size(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| Checkbox::new("c").label("Label").into_any_element()),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let indicator = r.checkbox.indicator(WidgetState::NONE).min_size[0].map(px);
    assert!(
        indicator.is_some(),
        "kde-breeze states checkbox.indicator(NONE).min_size[0]"
    );
    let b = bounds(cx, "native-checkbox-indicator");
    assert_eq!(Some(b.size.width), indicator);
    assert_eq!(Some(b.size.height), indicator);
    let label = bounds(cx, "native-checkbox-label");
    assert_eq!(
        label.origin.x - b.origin.x - b.size.width,
        px(r.checkbox.label_gap),
        "the label sits checkbox.label_gap from the indicator"
    );
}

#[gpui::test]
fn the_radio_indicator_is_the_stated_size(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        Some((Preset::Material3, ThemeContext::dark())),
        Box::new(|_, _| Radio::new("r").label("A").into_any_element()),
    );
    let r = preset_resolved(Preset::Material3, &ThemeContext::dark());
    assert_eq!(
        CheckboxLook::radio(&r, false, false).map(|l| l.indicator),
        Ok(px(20.))
    );
    let b = bounds(cx, "native-checkbox-indicator");
    assert_eq!(b.size.width, px(20.));
    assert_eq!(b.size.height, px(20.));
}

/// docs/platform-facts.md:1241: Breeze's dot is 6px across, centred in the
/// 20px circle.
#[gpui::test]
fn a_selected_radio_draws_the_stated_dot(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| Radio::new("r").label("A").checked(true).into_any_element()),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        CheckboxLook::radio(&r, true, false).map(|l| l.dot),
        Ok(Some(px(6.)))
    );
    let circle = bounds(cx, "native-checkbox-indicator");
    let dot = bounds(cx, "native-radio-dot");
    assert_eq!(dot.size.width, px(6.));
    assert_eq!(dot.size.height, px(6.));
    assert_eq!(dot.center(), circle.center(), "centred in the circle");
}

/// The switch's stated sizes in `r`: the track's width and height,
/// `switch.track(NONE).min_size`, and the thumb's width at `state`,
/// `switch.thumb(state).min_size[0]`; asserted stated for `what`, `None`
/// only where the assertion has failed.
fn switch_sizes(
    r: &native_theme::ResolvedTheme,
    state: WidgetState,
    what: &str,
) -> Option<((Pixels, Pixels), Pixels)> {
    let [width, height] = r.switch.track(WidgetState::NONE).min_size;
    let sizes = width
        .zip(height)
        .zip(r.switch.thumb(state).min_size[0])
        .map(|((w, h), d)| ((px(w), px(h)), px(d)));
    assert!(
        sizes.is_some(),
        "{what} states the track's size and the thumb's width"
    );
    sizes
}

#[gpui::test]
fn the_switch_track_and_thumb_are_the_stated_sizes(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        Some((Preset::Material3, ThemeContext::dark())),
        Box::new(|_, _| {
            Switch::new("s")
                .label("On")
                .checked(true)
                .into_any_element()
        }),
    );
    let r = preset_resolved(Preset::Material3, &ThemeContext::dark());
    let Some(((width, height), diameter)) = switch_sizes(&r, WidgetState::CHECKED, "material-3")
    else {
        return;
    };
    let track = bounds(cx, "native-switch-track");
    assert_eq!(track.size.width, width);
    assert_eq!(track.size.height, height);
    let thumb = bounds(cx, "native-switch-thumb");
    assert_eq!(thumb.size.width, diameter);
    assert_eq!(thumb.size.height, diameter);
    let inset = (height - diameter) / 2.;
    assert_eq!(
        thumb.origin.y - track.origin.y,
        inset,
        "centred on the axis"
    );
    assert_eq!(
        track.origin.x + track.size.width - (thumb.origin.x + thumb.size.width),
        inset,
        "on: inset from the right end"
    );
}

/// docs/platform-facts.md §2.21: KDE's switch handle is the 18 of the
/// indicator on a 12-tall track, so it overhangs the track by 3 above and
/// below, flush with the track's ends (K1074).
#[gpui::test]
fn a_thumb_taller_than_its_track_sits_flush_with_its_ends(cx: &mut TestAppContext) {
    for checked in [false, true] {
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |_, _| Switch::new("s").checked(checked).into_any_element()),
        );
        let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        let state = if checked {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        };
        let Some(((_, height), diameter)) = switch_sizes(&r, state, "kde-breeze") else {
            return;
        };
        assert!(
            diameter > height,
            "kde-breeze's thumb no longer overhangs its track"
        );
        let track = bounds(cx, "native-switch-track");
        let thumb = bounds(cx, "native-switch-thumb");
        assert_eq!(track.size.height, height);
        assert_eq!(
            thumb.origin.y - track.origin.y,
            (height - diameter) / 2.,
            "checked {checked}: overhangs above and below alike"
        );
        if checked {
            assert_eq!(
                thumb.origin.x + thumb.size.width,
                track.origin.x + track.size.width,
                "on: flush with the right end"
            );
        } else {
            assert_eq!(
                thumb.origin.x, track.origin.x,
                "off: flush with the left end"
            );
        }
    }
}

/// docs/platform-facts.md §2.21: the track is outlined in the colour the
/// theme states for its state, `track_border_line_width` wide, and the thumb
/// in `thumb_border_color`, `thumb_border_line_width` wide; a part whose
/// colour or width is unset has no outline. Under kde-breeze (both tracks
/// and the thumb outlined), windows-11 and material-3 (the off track only).
#[gpui::test]
fn the_switch_draws_the_stated_outlines(cx: &mut TestAppContext) {
    for preset in [Preset::KdeBreeze, Preset::Windows11, Preset::Material3] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            for (checked, disabled) in [(false, false), (true, false), (false, true), (true, true)]
            {
                switch_draws_the_stated_outlines(cx, preset, &ctx, checked, disabled);
            }
        }
    }
}

fn switch_draws_the_stated_outlines(
    cx: &mut TestAppContext,
    preset: Preset,
    ctx: &ThemeContext,
    checked: bool,
    disabled: bool,
) {
    let cx = window_with_next(
        cx,
        preset,
        ctx,
        Box::new(move |_, _| {
            Switch::new("s")
                .checked(checked)
                .disabled(disabled)
                .into_any_element()
        }),
    );
    cx.simulate_mouse_move(point(px(500.), px(400.)), None, Modifiers::default());
    redraw(cx);
    let r = preset_resolved(preset, ctx);
    let state = format!(
        "{preset:?} {:?} checked {checked} disabled {disabled}",
        ctx.scheme
    );
    let Some(s) = mapped(SwitchLook::of(&r, checked, disabled), &state) else {
        return;
    };
    assert_eq!(s.opacity, 1., "{state}: drawn unfaded");
    assert!(
        SwitchLook::of(&r, false, false).is_ok_and(|off| off.track_border.is_some()),
        "{state}: no longer states the off track's outline (docs/platform-facts.md §2.21)"
    );
    let track_edge = s.track_border.map(|colour| (s.track_border_width, colour));
    let edge = |cx: &mut VisualTestContext, b: Bounds<Pixels>| {
        cx.update(|window, _| {
            let b = b.scale(window.scale_factor());
            scene_quads(window)
                .iter()
                .find(|q| q.bounds == b && q.border_widths.top.0 > 0.)
                .map(|q| {
                    (
                        px(q.border_widths.top.0 / window.scale_factor()),
                        q.border_color,
                    )
                })
        })
    };
    let track = bounds(cx, "native-switch-track");
    assert_eq!(edge(cx, track), track_edge, "{state}: the track");
    let shown = if checked {
        WidgetState::CHECKED
    } else {
        WidgetState::NONE
    };
    let Some(((_, height), diameter)) = switch_sizes(&r, shown, &state) else {
        return;
    };
    let thumb = bounds(cx, "native-switch-thumb");
    assert_eq!(thumb.size.width, diameter, "{state}: the thumb's box");
    // The thumb lies over the track's outline, as KDE's handle lies over
    // its track (K1074): gpui paints a
    // box's border after its children, so an outline on the track itself
    // would cross the thumb. Read from `scene_quads`, where a bordered
    // quad is one quad, not an interior piece with no border, by draw order
    // and, where that ties, the order the quads are read in.
    let order = cx.update(|window, _| {
        let quads = scene_quads(window);
        let at = |b: Bounds<Pixels>, edge: bool| {
            let b = b.scale(window.scale_factor());
            quads
                .iter()
                .enumerate()
                .find(|(_, q)| q.bounds == b && (q.border_widths.top.0 > 0.) == edge)
                .map(|(ix, q)| (q.order, ix))
        };
        (at(track, true), at(thumb, s.thumb_border.is_some()))
    });
    if track_edge.is_some() {
        assert!(
            matches!(order, (Some(edge), Some(fill)) if edge < fill),
            "{state}: the track's outline is not painted, under the thumb, before it: {order:?}"
        );
    }
    // Placed as without an outline.
    let inset = (height - diameter) / 2.;
    assert_eq!(
        thumb.origin.y - track.origin.y,
        inset,
        "{state}: on the axis"
    );
    let end = inset.max(px(0.));
    if checked {
        assert_eq!(
            track.origin.x + track.size.width - (thumb.origin.x + thumb.size.width),
            end,
            "{state}: at the right end"
        );
    } else {
        assert_eq!(
            thumb.origin.x - track.origin.x,
            end,
            "{state}: at the left end"
        );
    }
    assert_eq!(
        edge(cx, thumb),
        s.thumb_border.map(|colour| (s.thumb_border_width, colour)),
        "{state}: the thumb"
    );
}

/// The slider's stated sizes in `r`: the rail's thickness,
/// `slider.track(NONE).min_size[1]`, and the thumb's width,
/// `slider.thumb(NONE).min_size[0]`; asserted stated for `what`, `None` only
/// where the assertion has failed.
fn slider_sizes(r: &native_theme::ResolvedTheme, what: &str) -> Option<(Pixels, Pixels)> {
    let sizes = r.slider.track(WidgetState::NONE).min_size[1]
        .zip(r.slider.thumb(WidgetState::NONE).min_size[0])
        .map(|(h, d)| (px(h), px(d)));
    assert!(
        sizes.is_some(),
        "{what} states the rail's thickness and the thumb's width"
    );
    sizes
}

#[gpui::test]
fn the_slider_rail_and_thumb_are_the_stated_sizes(cx: &mut TestAppContext) {
    let state = cx.new(|_| SliderState::new().default_value(0.));
    let s2 = state.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| Slider::new(&s2).w(px(140.)).into_any_element()),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some((track_height, diameter)) = slider_sizes(&r, "kde-breeze") else {
        return;
    };
    let root = bounds(cx, "native-slider");
    assert_eq!(root.size.width, px(140.));
    // The thumb's margin round it, with marks or without (K130: 20).
    let margin = r.slider.thumb(WidgetState::NONE).margin;
    assert_eq!(
        root.size.height,
        diameter.max(track_height) + px(margin.top + margin.bottom)
    );
    let rail = bounds(cx, "native-slider-rail");
    assert_eq!(rail.size.height, track_height);
    assert_eq!(
        rail.size.width, root.size.width,
        "the rail spans the widget"
    );
    let thumb = bounds(cx, "native-slider-thumb");
    assert_eq!(thumb.size.width, diameter);
    assert_eq!(thumb.size.height, diameter);
    assert_eq!(
        thumb.origin.x, root.origin.x,
        "at 0 the thumb starts the widget"
    );
    assert_eq!(centre(thumb).y, centre(rail).y, "centred on the rail");
    drop(state);
}

#[gpui::test]
fn the_progress_bar_and_spinner_are_the_stated_sizes(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            div()
                .flex()
                .flex_col()
                .child(ProgressBar::new("p").value(40.))
                .child(Spinner::new("s"))
                .into_any_element()
        }),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let bar = bounds(cx, "native-progress");
    let height = r.progress_bar.track(WidgetState::NONE).min_size[1];
    assert!(
        height.is_some(),
        "kde-breeze states progress_bar.track(NONE).min_size[1]"
    );
    assert_eq!(Some(bar.size.height), height.map(px));
    let room = r.spinner.room.map(px);
    assert!(room.is_some(), "kde-breeze states spinner.room");
    let spinner = bounds(cx, "native-spinner");
    assert_eq!(Some(spinner.size.width), room);
    assert_eq!(Some(spinner.size.height), room);
}

/// A loading bar in a 200 px column, under material-3, which states no
/// stripes (kde-breeze's are `tests::progress`'s) and no motion
/// (`tests::busy`'s), and its look.
fn loading_window(
    cx: &mut TestAppContext,
) -> (&mut VisualTestContext, crate::Mapped<ProgressBarLook>) {
    let cx = window_with(
        cx,
        Some((Preset::Material3, ThemeContext::light())),
        Box::new(|_, _| ProgressBar::new("p").loading(true).into_any_element()),
    );
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    assert!(
        r.progress_bar.indeterminate_stripes.is_none()
            && r.progress_bar.indeterminate_motion.is_none(),
        "material-3 states no stripes and no motion"
    );
    let look = ProgressBarLook::of(&r);
    assert!(
        look.is_ok(),
        "material-3 draws the connector's bar: {look:?}"
    );
    (cx, look)
}

/// The fill's bounds after `ms` milliseconds more, on a frame drawn then.
/// The animation reads the executor's clock (gpui-pre 0.3.12
/// `src/elements/animation.rs:271`, gpui-fast 0.1.15 the same line), which a
/// test steps rather than waits out. Each draw that lays the running
/// animation out asks for its next frame (`Window::request_animation_frame`,
/// which queues a notify of its view), and `simulate_next_frame` delivers
/// that notify, which tests have no frame loop to deliver: a call delivers
/// the request the draw before it queued, the first call `window_with`'s.
fn fill_after(cx: &mut VisualTestContext, ms: u64) -> Bounds<Pixels> {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    bounds(cx, "native-progress-fill")
}

/// M6-28: a loading bar sweeps its fill across the track on
/// gpui-component's motion (progress/progress.rs:166-181), over the theme's
/// track. The fill's colour is checked still, under reduced motion: while it
/// sweeps, it is under a pixel wide for part of each turn, and gpui drops a
/// quad that empty.
#[gpui::test]
fn a_loading_progress_bar_sweeps_its_fill_in_the_theme(cx: &mut TestAppContext) {
    let (cx, look) = loading_window(cx);
    let Ok(look) = look else { return };
    let bar = bounds(cx, "native-progress");
    assert_eq!(bar.size.height, look.height);
    assert_eq!(
        painted_fill_or_path(cx, bar),
        Some(look.track),
        "the theme's track"
    );
    let first = fill_after(cx, 0);
    assert_eq!(first.size.height, bar.size.height, "the track's height");
    // Frames 20 ms apart on the test clock until one lays the fill out
    // elsewhere: the sweep takes a second (progress/progress.rs:169), so 100
    // frames, 2 s, cover two turns.
    let moved = (0..100).any(|_| fill_after(cx, 20) != first);
    assert!(moved, "the fill moves");
}

/// M6-28: under reduced motion the loading fill stands still in the middle,
/// gpui-component's `left(relative(0.325)).right(relative(0.325))`
/// (progress/progress.rs:182-185).
#[gpui::test]
fn a_loading_progress_bar_stands_still_under_reduced_motion(cx: &mut TestAppContext) {
    let (cx, look) = loading_window(cx);
    let Ok(look) = look else { return };
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let bar = bounds(cx, "native-progress");
    let first = fill_after(cx, 0);
    let inset = bar.size.width * 0.325;
    assert_eq!(first.origin.x, bar.origin.x + inset);
    assert_eq!(first.size.width, bar.size.width - inset * 2.);
    assert_eq!(
        painted_fill_or_path(cx, first),
        Some(look.fill),
        "the theme's fill"
    );
    assert_eq!(fill_after(cx, 150), first, "still");
}

/// K199's gate as a widget paints it (the review of round 28, S1): adwaita's
/// progress track, 8 high with corners of 9, is a quad of radii 4 and no
/// path, as gpui fits a quad's radii; the same theme stating Qt's painter
/// (`layout.raster_rule` `QtRaster`) paints it as a path of quarter
/// ellipses.
#[gpui::test]
fn the_tracks_long_corners_are_cut_per_axis_only_under_qts_painter(cx: &mut TestAppContext) {
    use native_theme::RasterRule;
    let adwaita = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert_ne!(adwaita.layout.raster_rule, Some(RasterRule::QtRaster));
    for qt in [false, true] {
        let mut r = adwaita.clone();
        if qt {
            r.layout.raster_rule = Some(RasterRule::QtRaster);
        }
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| ProgressBar::new("p").into_any_element()),
        );
        let bar = bounds(cx, "native-progress");
        assert_eq!(f32::from(bar.size.height), 8., "precondition: 8 high");
        crate::widgets::frame::take_paths();
        repaint(cx);
        let paths = crate::widgets::frame::take_paths();
        let (s, b) =
            cx.update(|window, _| (window.scale_factor(), bar.scale(window.scale_factor())));
        let near = |a: &Bounds<gpui::ScaledPixels>| {
            (a.left().0 - b.left().0).abs() <= 0.01
                && (a.top().0 - b.top().0).abs() <= 0.01
                && (a.size.width.0 - b.size.width.0).abs() <= 0.01
                && (a.size.height.0 - b.size.height.0).abs() <= 0.01
        };
        let path = paths
            .iter()
            .any(|(at, width, _)| width.is_none() && near(at));
        assert_eq!(path, qt, "qt {qt}: the track a path: {paths:?}");
        let quad = cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .find(|q| q.bounds == b && !q.background.is_transparent())
        });
        if qt {
            assert!(quad.is_none(), "no quad under Qt's painter: {quad:?}");
        } else {
            assert_eq!(
                quad.map(|q| q.corner_radii.top_left.0),
                Some(4. * s),
                "gpui's fit, a quarter circle"
            );
        }
    }
}

/// The spinner draws the icon set's indicator where the set has one, filling
/// `spinner.diameter`, and the arc for a set without one.
#[gpui::test]
fn the_spinner_is_the_icon_sets_indicator_or_an_arc(cx: &mut TestAppContext) {
    use native_theme::icons::IconSet;
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .debug_selector(|| "set".into())
                        .child(Spinner::new("set").icon_set(IconSet::Lucide)),
                )
                .child(
                    div()
                        .debug_selector(|| "none".into())
                        .child(Spinner::new("none").icon_set(None)),
                )
                .into_any_element()
        }),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let within = |outer: Bounds<Pixels>, inner: Bounds<Pixels>| {
        outer.origin.y <= inner.origin.y
            && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height
    };
    let arc = bounds(cx, "native-spinner-arc");
    assert!(within(bounds(cx, "none"), arc), "icon_set(None): the arc");
    assert_eq!(arc.size.width, px(r.spinner.diameter));
    #[cfg(feature = "lucide-icons")]
    {
        let indicator = bounds(cx, "native-spinner-indicator");
        assert!(
            within(bounds(cx, "set"), indicator),
            "Lucide: its indicator"
        );
        assert_eq!(indicator.size.width, px(r.spinner.diameter));
        assert_eq!(indicator.size.height, px(r.spinner.diameter));
    }
}

#[gpui::test]
fn without_a_native_theme_the_widgets_are_gpui_components(cx: &mut TestAppContext) {
    let state = cx.new(|_| SliderState::new());
    let cx = window_with(
        cx,
        None,
        Box::new(move |_, _| {
            div()
                .flex()
                .flex_col()
                .child(Checkbox::new("c").label("C"))
                .child(Radio::new("r").label("R"))
                .child(Switch::new("s").label("S"))
                .child(Slider::new(&state).w(px(100.)))
                .child(ProgressBar::new("p").value(10.))
                .child(Spinner::new("sp"))
                .into_any_element()
        }),
    );
    for selector in [
        "native-checkbox-indicator",
        "native-switch-track",
        "native-slider",
        "native-progress",
        "native-spinner",
    ] {
        assert!(
            cx.debug_bounds(selector).is_none(),
            "{selector}: drawn without a native theme"
        );
    }
}

/// A checkbox (or switch) wired as gpui-component's: controlled, the
/// requested value written back and the view notified.
fn toggler(
    cx: &mut TestAppContext,
    disabled: bool,
    switch: bool,
) -> (&mut VisualTestContext, Rc<Cell<bool>>, Rc<Cell<usize>>) {
    let value = Rc::new(Cell::new(false));
    let calls = Rc::new(Cell::new(0usize));
    let (v, n) = (value.clone(), calls.clone());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, cx| {
            let (v2, n2, harness) = (v.clone(), n.clone(), cx.entity_id());
            let on_change = move |checked: &bool, _: &mut Window, cx: &mut gpui::App| {
                v2.set(*checked);
                n2.set(n2.get() + 1);
                cx.notify(harness);
            };
            if switch {
                Switch::new("t")
                    .label("T")
                    .checked(v.get())
                    .disabled(disabled)
                    .on_change(on_change)
                    .into_any_element()
            } else {
                Checkbox::new("t")
                    .label("T")
                    .checked(v.get())
                    .disabled(disabled)
                    .on_change(on_change)
                    .into_any_element()
            }
        }),
    );
    (cx, value, calls)
}

#[gpui::test]
fn a_checkbox_toggles_on_click_and_space(cx: &mut TestAppContext) {
    let (cx, value, calls) = toggler(cx, false, false);
    let at = centre(bounds(cx, "native-checkbox-indicator"));
    cx.simulate_click(at, Modifiers::default());
    assert_eq!((value.get(), calls.get()), (true, 1));
    cx.update(|window, cx| assert!(window.focused(cx).is_some(), "a press focuses it (K205)"));
    redraw(cx);
    activate_key(cx, "enter");
    assert_eq!((value.get(), calls.get()), (true, 1), "Enter goes on");
    redraw(cx);
    activate_key(cx, "space");
    assert_eq!((value.get(), calls.get()), (false, 2));
}

#[gpui::test]
fn a_disabled_checkbox_is_inert(cx: &mut TestAppContext) {
    let (cx, value, calls) = toggler(cx, true, false);
    let at = centre(bounds(cx, "native-checkbox-indicator"));
    cx.simulate_click(at, Modifiers::default());
    cx.update(|window, cx| window.focus_next(cx));
    cx.update(|window, cx| assert!(window.focused(cx).is_none(), "not focusable"));
    assert_eq!((value.get(), calls.get()), (false, 0));
}

#[gpui::test]
fn a_switch_toggles_on_click_and_from_the_keyboard(cx: &mut TestAppContext) {
    let (cx, value, calls) = toggler(cx, false, true);
    let at = centre(bounds(cx, "native-switch-track"));
    cx.simulate_click(at, Modifiers::default());
    assert_eq!((value.get(), calls.get()), (true, 1));
    redraw(cx);
    focus_next(cx);
    activate_key(cx, "space");
    assert_eq!((value.get(), calls.get()), (false, 2));
}

/// K10: the switch's own focus handle is the base switch's one tab stop. In
/// this harness the switch is the only focusable element, so Tab from it
/// comes back to the same handle; a second tab stop would take the focus.
#[gpui::test]
fn a_switch_keeps_one_tab_stop(cx: &mut TestAppContext) {
    let (cx, value, calls) = toggler(cx, false, true);
    focus_next(cx);
    let first = cx.update(|window, cx| window.focused(cx));
    activate_key(cx, "space");
    assert_eq!((value.get(), calls.get()), (true, 1));
    redraw(cx);
    focus_next(cx);
    assert_eq!(
        cx.update(|window, cx| window.focused(cx)),
        first,
        "Tab from the only switch landed on a second tab stop"
    );
}

#[gpui::test]
fn a_disabled_switch_is_inert(cx: &mut TestAppContext) {
    let (cx, value, calls) = toggler(cx, true, true);
    let at = centre(bounds(cx, "native-switch-track"));
    cx.simulate_click(at, Modifiers::default());
    assert_eq!((value.get(), calls.get()), (false, 0));
}

#[gpui::test]
fn a_radio_group_reports_the_radio_clicked(cx: &mut TestAppContext) {
    let picked = Rc::new(Cell::new(None::<usize>));
    let p = picked.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let radio = |ix: usize| {
                let p = p.clone();
                Radio::new(("radio", ix))
                    .label("R")
                    .checked(p.get() == Some(ix))
                    .on_change(move |_, _, _| p.set(Some(ix)))
            };
            RadioGroup::new("g")
                .children([radio(0), radio(1)])
                .into_any_element()
        }),
    );
    // Both indicators share a selector; the one drawn last is the second.
    let second = centre(bounds(cx, "native-checkbox-indicator"));
    cx.simulate_click(second, Modifiers::default());
    assert_eq!(picked.get(), Some(1));
}

/// Right to left a row of radios runs from the group's right, the first at
/// it, where left to right it runs from the left: the arrow keys already go
/// that way.
#[gpui::test]
fn a_row_of_radios_begins_where_the_line_does(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            RadioGroup::new("g")
                .axis(gpui::Axis::Horizontal)
                .w(px(300.))
                .children([Radio::new("r").label("R"), Radio::new("s").label("S")])
                .into_any_element()
        }),
    );
    // Both indicators share a selector; the one drawn last is the second.
    let [group, second] =
        ["native-radio-group", "native-checkbox-indicator"].map(|part| bounds(cx, part));
    assert!(
        second.left() > group.left() + px(20.) && second.right() < group.center().x,
        "left to right, the second at {second:?} in {group:?}"
    );
    cx.update(|window, cx| {
        gpui_base::LayoutDirection::Rtl.set_global(cx);
        window.refresh();
    });
    cx.run_until_parked();
    let [group, second] =
        ["native-radio-group", "native-checkbox-indicator"].map(|part| bounds(cx, part));
    assert!(
        second.right() < group.right() - px(20.) && second.left() > group.center().x,
        "right to left, the second at {second:?} in {group:?}"
    );
}

/// M6-23: the caller's style is the group's own, so a layout style such as
/// `w_full()` reaches the element its parent lays out.
#[gpui::test]
fn a_radio_groups_style_reaches_its_root(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            div()
                .flex()
                .flex_row()
                .w(px(200.))
                .child(
                    RadioGroup::new("g")
                        .w_full()
                        .children([Radio::new("r").label("R")]),
                )
                .into_any_element()
        }),
    );
    assert_eq!(bounds(cx, "native-radio-group").size.width, px(200.));
}

/// What gpui writes into the accessibility node of each control `probe`
/// builds while a frame is laid out under kde-breeze, as gpui-base's own
/// tests read a control's node (checkbox.rs,
/// `accessibility_exposes_role_label_and_all_toggle_states`): the name each
/// announces.
fn announced(
    cx: &mut TestAppContext,
    probe: fn(&mut Window, &mut gpui::App) -> Vec<accesskit::Node>,
) -> Vec<Option<String>> {
    let captured = Rc::new(RefCell::new(Vec::new()));
    let c = captured.clone();
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let c = c.clone();
            gpui::canvas(
                move |_, window, cx| *c.borrow_mut() = probe(window, cx),
                |_, (), _, _| {},
            )
            .size_full()
            .into_any_element()
        }),
    );
    captured
        .take()
        .iter()
        .map(|node| node.label().map(str::to_owned))
        .collect()
}

/// The node `base`, a control's headless primitive, writes; an empty one
/// where the control is not theme-drawn (`None`).
fn a11y_node(
    role: accesskit::Role,
    base: Option<impl gpui::RenderOnce>,
    window: &mut Window,
    cx: &mut gpui::App,
) -> accesskit::Node {
    let mut node = accesskit::Node::new(role);
    if let Some(base) = base {
        base.render(window, cx)
            .into_element()
            .write_a11y_info(&mut node);
    }
    node
}

/// The `aria` part of each node of the window's accessibility tree, as a
/// screen reader gets it (`Window::debug_a11y_tree_json`); none where the
/// window built no tree.
fn a11y_tree(cx: &mut VisualTestContext) -> Vec<serde_json::Value> {
    cx.simulate_accessibility_activation();
    redraw(cx);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .and_then(|json| serde_json::from_str::<serde_json::Value>(&json).ok())
        .and_then(|tree| {
            let nodes = tree.get("nodes")?.as_object()?;
            Some(
                nodes
                    .values()
                    .filter_map(|n| n.get("aria").cloned())
                    .collect(),
            )
        })
        .unwrap_or_default()
}

/// The names a probe's three controls announce: the first labelled and
/// named apart, the second labelled only, the third named only.
fn three_names() -> Vec<Option<String>> {
    vec![
        Some("Announced".to_owned()),
        Some("Shown".to_owned()),
        Some("Only announced".to_owned()),
    ]
}

/// M6-27: a checkbox announces its `accessibility_label`, or else its label.
#[gpui::test]
fn a_checkbox_announces_its_accessibility_label(cx: &mut TestAppContext) {
    let announced = announced(cx, |window, cx| {
        [
            Checkbox::new("a")
                .label("Shown")
                .accessibility_label("Announced"),
            Checkbox::new("b").label("Shown"),
            Checkbox::new("c").accessibility_label("Only announced"),
        ]
        .map(|checkbox| {
            let base = checkbox.row(window, cx).ok();
            a11y_node(accesskit::Role::CheckBox, base, window, cx)
        })
        .to_vec()
    });
    assert_eq!(announced, three_names());
}

/// M6-27: a radio announces its `accessibility_label`, or else its label.
#[gpui::test]
fn a_radio_announces_its_accessibility_label(cx: &mut TestAppContext) {
    let announced = announced(cx, |window, cx| {
        [
            Radio::new("a")
                .label("Shown")
                .accessibility_label("Announced"),
            Radio::new("b").label("Shown"),
            Radio::new("c").accessibility_label("Only announced"),
        ]
        .map(|radio| {
            let base = radio.row(window, cx).ok();
            a11y_node(accesskit::Role::RadioButton, base, window, cx)
        })
        .to_vec()
    });
    assert_eq!(announced, three_names());
}

/// M6-27: a switch announces its `accessibility_label`, or else its label.
#[gpui::test]
fn a_switch_announces_its_accessibility_label(cx: &mut TestAppContext) {
    let announced = announced(cx, |window, cx| {
        [
            Switch::new("a")
                .label("Shown")
                .accessibility_label("Announced"),
            Switch::new("b").label("Shown"),
            Switch::new("c").accessibility_label("Only announced"),
        ]
        .map(|switch| {
            let base = switch.row(window, cx).ok();
            a11y_node(accesskit::Role::Switch, base, window, cx)
        })
        .to_vec()
    });
    assert_eq!(announced, three_names());
}

/// What gpui-kit's test API finds of sliders drawn one under another, each
/// over a state of its own and built by its `build`, under `theme` (with no
/// native theme where `None`): each looked up by gpui-base's slider id,
/// `("slider", entity_id)` (gpui-base slider.rs:793-795).
fn slider_snapshots(
    cx: &mut TestAppContext,
    theme: Option<(Preset, ThemeContext)>,
    builds: &[fn(Slider) -> Slider],
) -> Vec<Option<gpui_kit::test::ElementSnapshot>> {
    let themed = theme.is_some();
    let builds = builds.to_vec();
    let states: Vec<Entity<SliderState>> = builds
        .iter()
        .map(|_| cx.new(|_| SliderState::new()))
        .collect();
    let drawn = states.clone();
    let cx = window_with(
        cx,
        theme,
        Box::new(move |_, _| {
            div()
                .flex()
                .flex_col()
                .children(
                    drawn
                        .iter()
                        .zip(&builds)
                        .map(|(state, build)| build(Slider::new(state).w(px(100.)))),
                )
                .into_any_element()
        }),
    );
    // A query by id alone would find gpui-component's slider just as well.
    assert_eq!(
        cx.debug_bounds("native-slider").is_some(),
        themed,
        "the connector draws its slider exactly under a native theme"
    );
    cx.update(|window, _| {
        states
            .iter()
            .map(|state| {
                gpui_kit::test::TestWindowExt::try_find(window, ("slider", state.entity_id()))
            })
            .collect()
    })
}

/// G3 T7 fix round 1: a themed slider registers for gpui-kit's test API
/// under gpui-base's slider id, as gpui-component's slider does, so a test
/// finds it by id, role and label under a native theme too; an enabled one's
/// focus binding is observed (`focused()` does not panic).
#[gpui::test]
fn a_themed_slider_registers_for_gpui_kits_test_api(cx: &mut TestAppContext) {
    let found = slider_snapshots(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        &[|slider| slider.accessibility_label("Volume")],
    );
    let slider = found
        .into_iter()
        .next()
        .flatten()
        .expect("the themed slider is registered");
    assert_eq!(slider.role(), Some(accesskit::Role::Slider));
    assert_eq!(slider.label(), Some("Volume"));
    assert_eq!(slider.focused(), Some(false));
}

/// G3 T7: a themed slider announces its `accessibility_label`, as
/// gpui-component's does (slider.rs:155-159, :367-369), and no name without
/// one.
#[gpui::test]
fn a_slider_announces_its_accessibility_label(cx: &mut TestAppContext) {
    let found = slider_snapshots(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        &[
            |slider| slider.accessibility_label("Announced"),
            |slider| slider,
        ],
    );
    let labels: Vec<Option<String>> = found
        .iter()
        .map(|slider| {
            let slider = slider.as_ref().expect("the themed slider is registered");
            slider.label().map(str::to_owned)
        })
        .collect();
    assert_eq!(labels, vec![Some("Announced".to_owned()), None]);
}

/// G3 T7: a disabled themed slider's node is disabled, as gpui-base marks
/// its own slider's (a11y_disabled.rs:135-140, slider.rs:865); an enabled
/// one's is not.
#[gpui::test]
fn a_disabled_slider_reports_itself_disabled(cx: &mut TestAppContext) {
    let found = slider_snapshots(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        &[|slider| slider.disabled(true), |slider| slider],
    );
    let disabled: Vec<Option<bool>> = found
        .iter()
        .map(|slider| {
            slider
                .as_ref()
                .expect("the themed slider is registered")
                .disabled()
        })
        .collect();
    assert_eq!(disabled, [Some(true), None]);
}

/// G3 T7: without a native theme the slider passes its label and its
/// disabled state on to gpui-component's, whose gpui-base slider registers
/// them for gpui-kit's test API (gpui-base slider.rs:793-795,
/// test_support.rs:541-542).
#[gpui::test]
fn without_a_native_theme_a_slider_passes_on_its_label_and_disabled_state(cx: &mut TestAppContext) {
    let found = slider_snapshots(
        cx,
        None,
        &[
            |slider| slider.accessibility_label("Enabled"),
            |slider| slider.disabled(true).accessibility_label("Disabled"),
        ],
    );
    let found: Vec<(Option<String>, Option<bool>)> = found
        .iter()
        .map(|slider| {
            let slider = slider.as_ref().expect("gpui-base's slider is registered");
            (slider.label().map(str::to_owned), slider.disabled())
        })
        .collect();
    assert_eq!(
        found,
        [
            (Some("Enabled".to_owned()), None),
            (Some("Disabled".to_owned()), Some(true)),
        ]
    );
}

/// M6-27: `focus_ring(false)` keeps a focused switch's track free of the
/// ring: told to, the focused track draws the theme's ring
/// ([`FocusRing::draw`], material-3's, outside the track's edge), and told
/// not to, none.
#[gpui::test]
fn a_switch_told_not_to_draws_no_focus_ring(cx: &mut TestAppContext) {
    for (focus_ring, drawn) in [(true, true), (false, false)] {
        let cx = window_with(
            cx,
            Some((Preset::Material3, ThemeContext::light())),
            Box::new(move |_, _| Switch::new("s").focus_ring(focus_ring).into_any_element()),
        );
        a_key_that_moves_no_focus(cx);
        focus_next(cx);
        redraw(cx);
        assert_eq!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
            drawn,
            "focus_ring({focus_ring})"
        );
    }
}

/// A key no control in the window binds, pressed and released: the last
/// input is then a key, and the focus has not moved.
fn a_key_that_moves_no_focus(cx: &mut VisualTestContext) {
    let before = cx.update(|window, cx| window.focused(cx));
    activate_key(cx, "f1");
    let after = cx.update(|window, cx| window.focused(cx));
    assert_eq!(before, after, "the key moved the focus");
}

/// A preset whose theme rings the control `name` for keyboard focus only:
/// kde-breeze, but material-3 for the Switch, whose lines alone show the
/// focus under kde-breeze (kde-more.md K1294).
fn ringing(name: &str) -> Preset {
    if name == "switch" {
        Preset::Material3
    } else {
        Preset::KdeBreeze
    }
}

/// A focused Checkbox, Radio, Switch and Slider each draw the theme's ring
/// (C-06) after a key press: kde-breeze's (the Switch material-3's,
/// [`ringing`]), as the theme says keyboard only,
/// across the control's edge, from 1 px inside it to 1 px outside; adwaita's,
/// whose ring states no trigger, so the check box, the radio and the switch
/// ring for a focus that followed a key press only (`OwnTrigger`),
/// inset as a band inside the edge of the borderless row, track and thumb.
#[gpui::test]
fn every_focused_control_draws_the_ring(cx: &mut TestAppContext) {
    type Build = Box<dyn Fn() -> AnyElement>;
    for adwaita in [false, true] {
        let controls: [(&str, Build); 3] = [
            (
                "checkbox",
                Box::new(|| Checkbox::new("c").label("C").into_any_element()),
            ),
            (
                "radio",
                Box::new(|| Radio::new("r").label("R").into_any_element()),
            ),
            ("switch", Box::new(|| Switch::new("s").into_any_element())),
        ];
        for (name, build) in controls {
            let preset = if adwaita {
                Preset::Adwaita
            } else {
                ringing(name)
            };
            let cx = window_with(
                cx,
                Some((preset, ThemeContext::light())),
                Box::new(move |_, _| build()),
            );
            assert!(
                cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
                "{preset:?} {name}: a ring before the focus"
            );
            a_key_that_moves_no_focus(cx);
            focus_next(cx);
            redraw(cx);
            assert!(
                cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
                "{preset:?} {name}: no ring once focused"
            );
        }
    }
    let (cx, _state) = slider_window(cx, false);
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
    assert!(
        cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
        "kde-breeze slider: no ring once focused"
    );
}

/// The three theme-drawn controls the D4 tests focus, built in a window's
/// harness: a Checkbox, a Switch, and a Slider over `state`.
fn d4_controls(state: &Entity<SliderState>) -> [(&'static str, Build); 3] {
    let s = state.clone();
    [
        (
            "checkbox",
            Box::new(|_, _| Checkbox::new("c").label("C").into_any_element()),
        ),
        (
            "switch",
            Box::new(|_, _| Switch::new("s").into_any_element()),
        ),
        (
            "slider",
            Box::new(move |_, _| Slider::new(&s).w(px(140.)).into_any_element()),
        ),
    ]
}

fn d4_slider_state(cx: &mut TestAppContext) -> Entity<SliderState> {
    cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    })
}

/// D4: under kde-breeze, which says the platform shows its ring for keyboard
/// focus only, a Checkbox and a Slider the program focuses with no key before
/// draw no ring, nor does a Switch under material-3, which says the same
/// ([`ringing`]). The same theme with `focus_ring.trigger` and the
/// slider handle's own band's trigger unset
/// takes the trigger of gpui-component's own control (`OwnTrigger`): the
/// Checkbox and the Switch ring a focus that followed a key press only
/// (gpui-component's own ring while the last input was the keyboard since
/// 0.13.0), and the Slider any focus.
#[gpui::test]
fn a_control_focused_without_a_key_shows_no_ring_where_the_theme_says_keyboard_only(
    cx: &mut TestAppContext,
) {
    for preset in [Preset::KdeBreeze, Preset::Material3] {
        assert_eq!(
            preset_resolved(preset, &ThemeContext::light())
                .focus_ring
                .trigger,
            Some(FocusTrigger::KeyboardOnly)
        );
    }
    for unset in [false, true] {
        let state = d4_slider_state(cx);
        for (name, build) in d4_controls(&state) {
            let cx = window_with_resolved(
                cx,
                ringing(name),
                ThemeContext::light(),
                |r| {
                    if unset {
                        r.focus_ring.trigger = None;
                        // The handle's own band (kde-more.md K139) with its
                        // trigger unset as well.
                        let own = r.slider.thumb(WidgetState::FOCUS_VISIBLE).focus;
                        if let Some(own) = own.as_deref() {
                            let mut any = own.clone();
                            any.trigger = None;
                            r.apply_patch(
                                &native_theme::ThemePatch::new().slider(
                                    native_theme::SliderRule::new().thumb(
                                        native_theme::PartPatch::new()
                                            .focus(Some(std::sync::Arc::new(any))),
                                    ),
                                ),
                            );
                        }
                    }
                },
                build,
            );
            focus_next(cx);
            redraw(cx);
            assert_eq!(
                cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
                unset && name == "slider",
                "{name} without a key, focus_ring.trigger unset: {unset}"
            );
            if unset && name != "slider" {
                cx.update(|window, cx| window.blur(cx));
                redraw(cx);
                a_key_that_moves_no_focus(cx);
                focus_next(cx);
                redraw(cx);
                assert!(
                    cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
                    "{name} after a key, focus_ring.trigger unset: no ring"
                );
            }
        }
    }
}

/// D4: a ring that followed a key stays through a mouse move and ends with
/// the focus; the next focus, with no key before, draws none. The frame
/// between the blur and the refocus lets the control see itself unfocused
/// (`ring_shows` samples at render).
#[gpui::test]
fn the_ring_outlasts_a_mouse_move_and_ends_with_the_focus(cx: &mut TestAppContext) {
    let state = d4_slider_state(cx);
    for (name, build) in d4_controls(&state) {
        let cx = window_with(cx, Some((ringing(name), ThemeContext::light())), build);
        a_key_that_moves_no_focus(cx);
        focus_next(cx);
        redraw(cx);
        let ring = bounds(cx, FOCUS_RING_SELECTOR);
        assert!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
            "{name}: ringed after a key"
        );
        cx.simulate_mouse_move(centre(ring), None, Modifiers::default());
        redraw(cx);
        assert!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
            "{name}: the ring left at a mouse move"
        );
        cx.update(|window, cx| window.blur(cx));
        redraw(cx);
        assert!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
            "{name}: a ring without the focus"
        );
        focus_next(cx);
        redraw(cx);
        assert!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
            "{name}: a ring for a focus that followed no key"
        );
    }
}

/// A theme's stated ring, `width` wide `offset` off the element's edge,
/// drawn round a 40 px square with a 1 px border and 4 px corners; with it,
/// the ring's colour.
fn ringed(
    cx: &mut TestAppContext,
    width: f32,
    offset: f32,
) -> (&mut VisualTestContext, gpui::Hsla) {
    ringed_square(cx, width, offset, true)
}

/// kde-breeze's light ring, its stroke `width` wide and `offset` off the
/// element's edge.
fn breeze_ring(width: f32, offset: f32) -> native_theme::ResolvedTheme {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let uniform = matches!(r.focus_ring.stroke, native_theme::Stroke::Uniform { .. });
    assert!(
        uniform,
        "kde-breeze's ring is one stroke: {:?}",
        r.focus_ring.stroke
    );
    if let native_theme::Stroke::Uniform { width: w, .. } = &mut r.focus_ring.stroke {
        *w = width;
    }
    r.focus_ring.offset = offset;
    r
}

/// [`ringed`], the square with a 1 px border where `bordered`, and none
/// where not.
fn ringed_square(
    cx: &mut TestAppContext,
    width: f32,
    offset: f32,
    bordered: bool,
) -> (&mut VisualTestContext, gpui::Hsla) {
    let r = breeze_ring(width, offset);
    let colour = ring_stroke_color_of(&r.focus_ring.stroke);
    assert!(colour.is_some(), "kde-breeze's ring is one colour");
    let cx = ring_drawn(cx, FocusRing::of(&r).ok().flatten(), bordered, 4.0);
    (cx, colour.unwrap_or(SQUARE_BORDER))
}

/// `ring` drawn round a 40 px square with `radius` corners and a 1 px
/// border where `bordered`, and the square as it is where `ring` is `None`.
fn ring_drawn(
    cx: &mut TestAppContext,
    ring: Option<FocusRing>,
    bordered: bool,
    radius: f32,
) -> &mut VisualTestContext {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, _| {
            use gpui::prelude::FluentBuilder as _;
            let square = div()
                .debug_selector(|| "ringed".into())
                .relative()
                .size(px(40.))
                .when(bordered, |square| {
                    square.border(px(1.)).border_color(SQUARE_BORDER)
                })
                .rounded(px(radius));
            match ring {
                Some(ring) => ring.draw(square, window).into_any_element(),
                None => square.into_any_element(),
            }
        }),
    );
    redraw(cx);
    cx
}

/// The colour of [`ring_drawn`]'s square's border: opaque black, which no
/// ring of these tests is drawn in.
const SQUARE_BORDER: gpui::Hsla = gpui::Hsla {
    h: 0.0,
    s: 0.0,
    l: 0.0,
    a: 1.0,
};

/// The quads painted over `b` grown by `grow` on every side, scaled.
fn quads_round(cx: &mut VisualTestContext, b: Bounds<Pixels>, grow: f32) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let want = b.dilate(px(grow)).scale(scale);
        scene_quads(window)
            .into_iter()
            .filter(|q| q.bounds == want)
            .collect()
    })
}

/// The ring is the theme's (C-06): `focus_ring.stroke`'s colour as stated, a
/// band its width wide whose outer edge is the element's bounds
/// grown by `offset + width`, its corners the element's grown as much --
/// for a ring outside the edge and for one that straddles it; where it lies
/// inset at the edge the element's border takes the colour; where the width
/// is not positive there is none.
#[gpui::test]
fn the_focus_ring_is_the_themes(cx: &mut TestAppContext) {
    for (width, offset) in [(1.0_f32, 2.0_f32), (3.0, -1.0)] {
        let (cx, ring) = ringed(cx, width, offset);
        let square = bounds(cx, "ringed");
        let grow = offset + width;
        let band = quads_round(cx, square, grow);
        let scale = cx.update(|window, _| window.scale_factor());
        assert!(
            band.iter().any(|q| q.border_color == ring
                && (q.border_widths.top.0 - width * scale).abs() < 0.01
                && (q.corner_radii.top_left.0 - (4.0 + grow) * scale).abs() < 0.01),
            "width {width}, offset {offset}: no ring at {square:?} grown by {grow}: {band:?}"
        );
        assert_eq!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).map(|b| b.size),
            Some(square.dilate(px(grow)).size),
            "width {width}, offset {offset}"
        );
    }
    // Inset at the edge of a square with a border of its own: the band inside
    // the edge, painted after the square's border, which a child draws in its
    // colour, the square's own made transparent (0.8.0 spec §2, `FocusIndicator`:
    // the ring is painted over the part).
    let (cx, ring) = ringed(cx, 2.0, -2.0);
    let square = bounds(cx, "ringed");
    assert_eq!(
        cx.debug_bounds(FOCUS_RING_SELECTOR).map(|b| b.size),
        Some(square.size),
        "an inset ring is a band at the edge"
    );
    let at_edge = quads_round(cx, square, 0.0);
    let painted = |c: gpui::Hsla| {
        at_edge
            .iter()
            .position(|q| q.border_color == c && q.border_widths.top.0 > 0.0)
    };
    let (border, band) = (painted(SQUARE_BORDER), painted(ring));
    assert!(
        matches!((border, band), (Some(border), Some(band)) if border < band),
        "the border, then the band over it, at the edge: {border:?}, {band:?} in {at_edge:?}"
    );
    // Inset at the edge of an element with no border of its own (adwaita's
    // ring on the checkbox row, the switch track, the slider thumb): the band
    // inside the edge, at the element's corners.
    let (cx, ring) = ringed_square(cx, 2.0, -2.0, false);
    let square = bounds(cx, "ringed");
    let scale = cx.update(|window, _| window.scale_factor());
    assert_eq!(
        cx.debug_bounds(FOCUS_RING_SELECTOR).map(|b| b.size),
        Some(square.size),
        "a borderless inset ring is a band at the edge"
    );
    assert!(
        quads_round(cx, square, 0.0)
            .iter()
            .any(|q| q.border_color == ring
                && (q.border_widths.top.0 - 2.0 * scale).abs() < 0.01
                && (q.corner_radii.top_left.0 - 4.0 * scale).abs() < 0.01),
        "no 2 px band inside the borderless square's edge"
    );
    // No ring at all.
    for (width, offset) in [(0.0_f32, 1.0_f32), (f32::NAN, 1.0), (1.0, f32::INFINITY)] {
        let (cx, ring) = ringed(cx, width, offset);
        let square = bounds(cx, "ringed");
        assert!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
            "{width}, {offset}"
        );
        assert!(
            !quads_round(cx, square, 0.0)
                .iter()
                .any(|q| q.border_color == ring),
            "{width}, {offset}: the square's border took the ring's colour"
        );
    }
}

/// The 0.8.0 ring of FR2's tests: its own stroke, `outer` 2 px wide, the
/// second ring `inner` 1 px wide, 1 px out from the edge, the base line's
/// corners `corners`.
fn ring(
    outer: native_theme::Color,
    inner: native_theme::Stroke,
    corners: Option<native_theme::Corners>,
) -> native_theme::ResolvedTheme {
    use native_theme::{FocusIndicator, FocusKind, Preset, Stroke, ThemeContext};
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    r.focus_ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, outer),
        inner,
        1.0,
        corners,
        None,
    );
    r
}

/// Two colours no preset's ring is drawn in.
const OUTER: native_theme::Color = native_theme::Color::new(0.1, 0.2, 0.9, 1.0);
const INNER: native_theme::Color = native_theme::Color::new(0.9, 0.8, 0.1, 1.0);

/// A 0.8.0 ring is drawn as the spec places it (§2, `FocusIndicator`): in
/// its own stroke's colour, not `colors.focus_ring`; a band of its width
/// outward from the base line, the square's edge moved out by the offset,
/// and the second ring a band of its width inward from it; the base line's
/// corners the stated `corners`, else the square's grown by the offset,
/// floored at 0, each band's far edge concentric.
#[gpui::test]
fn a_next_ring_draws_its_stroke_inner_stroke_and_corners(cx: &mut TestAppContext) {
    use native_theme::{Corners, Stroke};
    for (corners, base) in [(Some(Corners::uniform(9.0)), 9.0), (None, 5.0)] {
        let r = ring(OUTER, Stroke::uniform(1.0, INNER), corners);
        assert_ne!(r.colors.focus_ring, OUTER);
        let ring = FocusRing::of(&r).ok().flatten();
        let cx = ring_drawn(cx, ring, false, 4.0);
        let square = bounds(cx, "ringed");
        let scale = cx.update(|window, _| window.scale_factor());
        let near = |a: f32, b: f32| (a - b * scale).abs() < 0.01;
        let outer = quads_round(cx, square, 3.0);
        assert!(
            outer.iter().any(|q| q.border_color == crate::hsla(OUTER)
                && near(q.border_widths.top.0, 2.0)
                && near(q.corner_radii.top_left.0, base + 2.0)),
            "{corners:?}: no 2 px ring outward from the base line: {outer:?}"
        );
        let inner = quads_round(cx, square, 1.0);
        assert!(
            inner.iter().any(|q| q.border_color == crate::hsla(INNER)
                && near(q.border_widths.top.0, 1.0)
                && near(q.corner_radii.top_left.0, base)),
            "{corners:?}: no 1 px ring inward from the base line: {inner:?}"
        );
        assert_eq!(
            cx.debug_bounds(FOCUS_RING_INNER_SELECTOR).map(|b| b.size),
            Some(square.dilate(px(1.0)).size),
            "{corners:?}"
        );
    }
    let r = ring(OUTER, Stroke::None, None);
    let cx = ring_drawn(cx, FocusRing::of(&r).ok().flatten(), false, 4.0);
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some());
    assert!(
        cx.debug_bounds(FOCUS_RING_INNER_SELECTOR).is_none(),
        "a second ring the theme states none of"
    );
}

/// A ring whose offset takes the base line past the square's corners rounds
/// it square, and the band's outer edge by the band's width (0.8.0 spec §2: the
/// part's radii plus the offset, floored at 0, the far edge concentric):
/// macOS's ring, 3 px at -1, round square corners is 3 px round outside.
#[gpui::test]
fn a_ring_inside_a_square_corner_is_rounded_by_its_width(cx: &mut TestAppContext) {
    let r = breeze_ring(3.0, -1.0);
    let cx = ring_drawn(cx, FocusRing::of(&r).ok().flatten(), false, 0.0);
    let square = bounds(cx, "ringed");
    let scale = cx.update(|window, _| window.scale_factor());
    let band = quads_round(cx, square, 2.0);
    assert!(
        band.iter()
            .any(|q| (q.corner_radii.top_left.0 - 3.0 * scale).abs() < 0.01),
        "no ring 3 px round outside: {band:?}"
    );
}

/// A focus indicator no theme-drawn control can draw is [`Unmapped`] at its
/// home, and no ring is drawn: a fill or an underline, a ring or second
/// ring stated per side, concentric corners; continuous corners are drawn
/// circular (0.8.0 spec §10, rule 2), a pill gpui-component's full radius.
#[test]
fn a_focus_indicator_gpui_cannot_draw_is_unmapped() {
    use crate::Unmapped;
    use native_theme::{CornerRadius, Corners, FocusKind, Paint, Stroke, StrokeAlign, StrokeSide};
    let side = || StrokeSide {
        width: 1.0,
        paint: Paint::Solid(INNER),
    };
    let sides = || Stroke::sides(side(), side(), side(), side(), StrokeAlign::Inside);
    let unmapped = |r: &native_theme::ResolvedTheme| super::focus_ring_unmapped(r);
    let mut r = ring(OUTER, Stroke::None, None);
    assert_eq!(unmapped(&r), None);
    for kind in [FocusKind::Fill, FocusKind::Underline] {
        r.focus_ring.kind = kind;
        assert_eq!(unmapped(&r), Some(Unmapped("focus_ring.kind")), "{kind:?}");
    }
    let mut r = ring(OUTER, sides(), None);
    assert_eq!(
        unmapped(&r),
        Some(Unmapped("focus_ring.inner_stroke.color"))
    );
    r.focus_ring.inner_stroke = Stroke::None;
    r.focus_ring.stroke = sides();
    assert_eq!(unmapped(&r), Some(Unmapped("focus_ring.stroke.color")));
    let corners = |radius| {
        let r = ring(
            OUTER,
            Stroke::None,
            Some(Corners {
                radius,
                curve: native_theme::CornerCurve::Continuous,
            }),
        );
        FocusRing::of(&r).map(|ring| ring.and_then(|ring| ring.corners))
    };
    assert_eq!(
        corners(CornerRadius::Concentric {
            inset: 2.0,
            min_radius: 1.0,
        }),
        Err(Unmapped("focus_ring.corners"))
    );
    assert_eq!(corners(CornerRadius::Uniform(4.0)), Ok(Some([4.0; 4])));
    assert_eq!(
        corners(CornerRadius::Pill),
        Ok(Some([crate::PILL_RADIUS; 4]))
    );
    assert_eq!(
        corners(CornerRadius::PerCorner {
            top_left: 1.0,
            top_right: 2.0,
            bottom_right: 3.0,
            bottom_left: 4.0,
        }),
        Ok(Some([1.0, 2.0, 3.0, 4.0]))
    );
}

#[derive(Clone, Copy)]
enum Control {
    Checkbox,
    Radio,
    Switch,
}

/// The controls activated, in order, by three rounds of Tab and Space over
/// a column of three `control`s: "late" at Tab index 2, "early" at 1, and
/// "skipped", which is no tab stop.
fn activated_in_tab_order(cx: &mut TestAppContext, control: Control) -> Vec<&'static str> {
    let fired = Rc::new(RefCell::new(Vec::new()));
    let f = fired.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let one = |id: &'static str, index: isize, stop: bool| {
                let f = f.clone();
                let on_change =
                    move |_: &bool, _: &mut Window, _: &mut gpui::App| f.borrow_mut().push(id);
                match control {
                    Control::Checkbox => Checkbox::new(id)
                        .label(id)
                        .tab_index(index)
                        .tab_stop(stop)
                        .on_change(on_change)
                        .into_any_element(),
                    Control::Radio => Radio::new(id)
                        .label(id)
                        .tab_index(index)
                        .tab_stop(stop)
                        .on_change(on_change)
                        .into_any_element(),
                    Control::Switch => Switch::new(id)
                        .label(id)
                        .tab_index(index)
                        .tab_stop(stop)
                        .on_change(on_change)
                        .into_any_element(),
                }
            };
            div()
                .flex()
                .flex_col()
                .child(one("late", 2, true))
                .child(one("early", 1, true))
                .child(one("skipped", 0, false))
                .into_any_element()
        }),
    );
    for _ in 0..3 {
        focus_next(cx);
        activate_key(cx, "space");
        redraw(cx);
    }
    fired.take()
}

/// M6-27: `tab_index` orders a control in its tab group, and
/// `tab_stop(false)` takes it out of the Tab order.
#[gpui::test]
fn a_checkbox_keeps_its_tab_order(cx: &mut TestAppContext) {
    assert_eq!(
        activated_in_tab_order(cx, Control::Checkbox),
        ["early", "late", "early"]
    );
}

#[gpui::test]
fn a_radio_keeps_its_tab_order(cx: &mut TestAppContext) {
    assert_eq!(
        activated_in_tab_order(cx, Control::Radio),
        ["early", "late", "early"]
    );
}

#[gpui::test]
fn a_switch_keeps_its_tab_order(cx: &mut TestAppContext) {
    assert_eq!(
        activated_in_tab_order(cx, Control::Switch),
        ["early", "late", "early"]
    );
}

/// M6-27: the caller's style refines the row after the widget's own, so
/// `w_full()` reaches it and a gap of the caller's replaces `label_gap`.
#[gpui::test]
fn the_callers_style_reaches_the_row(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .w(px(200.))
                        .child(Checkbox::new("c").label("C").w_full().gap(px(37.))),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .w(px(200.))
                        .child(Switch::new("s").label("S").w_full()),
                )
                .into_any_element()
        }),
    );
    assert_eq!(bounds(cx, "native-checkbox-row").size.width, px(200.));
    assert_eq!(bounds(cx, "native-switch-row").size.width, px(200.));
    let indicator = bounds(cx, "native-checkbox-indicator");
    let label = bounds(cx, "native-checkbox-label");
    assert_eq!(label.origin.x - indicator.right(), px(37.));
}

fn slider_window(
    cx: &mut TestAppContext,
    disabled: bool,
) -> (&mut VisualTestContext, Entity<SliderState>) {
    let state = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });
    let s = state.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            Slider::new(&s)
                .disabled(disabled)
                .w(px(140.))
                .into_any_element()
        }),
    );
    (cx, state)
}

fn slider_value(cx: &mut VisualTestContext, state: &Entity<SliderState>) -> f32 {
    cx.update(|_, cx| state.read(cx).value().end())
}

#[gpui::test]
fn a_slider_steps_from_the_keyboard(cx: &mut TestAppContext) {
    let (cx, state) = slider_window(cx, false);
    cx.update(|window, cx| window.focus_next(cx));
    cx.update(|window, cx| assert!(window.focused(cx).is_some(), "the slider takes focus"));
    cx.simulate_keystrokes("right");
    assert_eq!(slider_value(cx, &state), 51.);
    cx.simulate_keystrokes("left left");
    assert_eq!(slider_value(cx, &state), 49.);
    cx.simulate_keystrokes("end");
    assert_eq!(slider_value(cx, &state), 100.);
    cx.simulate_keystrokes("up");
    assert_eq!(slider_value(cx, &state), 100., "no step past the end");
    cx.simulate_keystrokes("home");
    assert_eq!(slider_value(cx, &state), 0.);
}

/// gpui-base's pointer, kde-breeze's look without its `slider.interaction`:
/// a press puts the thumb under it.
#[gpui::test]
fn a_slider_follows_the_pointer_over_its_travel(cx: &mut TestAppContext) {
    let state = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });
    let s = state.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.slider.interaction = None,
        Box::new(move |_, _| Slider::new(&s).w(px(140.)).into_any_element()),
    );
    let root = bounds(cx, "native-slider");
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(radius) = slider_sizes(&r, "kde-breeze").map(|(_, diameter)| diameter / 2.) else {
        return;
    };
    // A press at the travel's start is the minimum, one at its end the
    // maximum: the thumb's centre travels the width less a radius each end.
    let y = centre(root).y;
    cx.simulate_click(point(root.origin.x + radius, y), Modifiers::default());
    assert_eq!(slider_value(cx, &state), 0.);
    redraw(cx);
    cx.simulate_click(
        point(root.origin.x + root.size.width - radius, y),
        Modifiers::default(),
    );
    assert_eq!(slider_value(cx, &state), 100.);
}

/// Asserts `got` is `want` within the half pixel gpui's layout snaps an
/// edge by (scale 1): a thumb's centre lies at a fraction of the travel,
/// which kde-breeze's 18 px handle (kde.md U8) leaves off the pixel grid.
#[track_caller]
fn assert_on_pixel(got: Pixels, want: Pixels, what: &str) {
    assert!(
        (got - want).abs() <= px(0.5),
        "{what}: {got:?}, not {want:?} within half a pixel"
    );
}

fn range_window(cx: &mut TestAppContext) -> (&mut VisualTestContext, Entity<SliderState>) {
    let state = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(20.0..80.0)
    });
    let s = state.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| Slider::new(&s).w(px(140.)).into_any_element()),
    );
    (cx, state)
}

/// M6-20: a range state draws a thumb at each end, the fill between them,
/// as gpui-component's slider drew one (gpui-component 0.8.1 slider.rs:157-164, :316-319).
#[gpui::test]
fn a_range_slider_draws_a_thumb_at_each_end(cx: &mut TestAppContext) {
    let (cx, state) = range_window(cx);
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(radius) = slider_sizes(&r, "kde-breeze").map(|(_, diameter)| diameter / 2.) else {
        return;
    };
    let root = bounds(cx, "native-slider");
    // The travel the thumbs' centres cover: the width less a radius at each
    // end.
    let travel = root.size.width - radius * 2.;
    let at = |fraction: f32| root.origin.x + radius + travel * fraction;
    let start = bounds(cx, "native-slider-start-thumb");
    let end = bounds(cx, "native-slider-thumb");
    assert_on_pixel(centre(start).x, at(0.2), "the start thumb at 20");
    assert_on_pixel(centre(end).x, at(0.8), "the end thumb at 80");
    let fill = bounds(cx, "native-slider-fill");
    assert_on_pixel(fill.origin.x, at(0.2), "the fill from the start thumb");
    assert_on_pixel(fill.origin.x + fill.size.width, at(0.8), "to the end thumb");
    drop(state);
}

/// M6-20: the start of a range moves by pointer: a press on the rail nearer
/// the start moves the start, as gpui-base picks the nearer thumb
/// (slider.rs:993-1005), and the start thumb follows; dragging that thumb
/// moves the start, not the end.
#[gpui::test]
fn a_range_slider_moves_its_start_by_pointer(cx: &mut TestAppContext) {
    use gpui_base::slider::SliderValue;
    let (cx, state) = range_window(cx);
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(radius) = slider_sizes(&r, "kde-breeze").map(|(_, diameter)| diameter / 2.) else {
        return;
    };
    let root = bounds(cx, "native-slider");
    let travel = root.size.width - radius * 2.;
    let at = |fraction: f32| root.origin.x + radius + travel * fraction;
    let y = centre(root).y;
    let value = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).value());
    cx.simulate_click(point(at(0.05), y), Modifiers::default());
    assert_eq!(value(cx), SliderValue::Range(5., 80.), "the start moved");
    redraw(cx);
    let start = bounds(cx, "native-slider-start-thumb");
    assert_on_pixel(centre(start).x, at(0.05), "the start thumb follows");
    cx.simulate_mouse_down(centre(start), gpui::MouseButton::Left, Modifiers::default());
    // The first move starts the drag past gpui's threshold, the next moves
    // the dragged thumb.
    for x in [at(0.2), at(0.4)] {
        cx.simulate_mouse_move(
            point(x, y),
            Some(gpui::MouseButton::Left),
            Modifiers::default(),
        );
    }
    cx.simulate_mouse_up(
        point(at(0.4), y),
        gpui::MouseButton::Left,
        Modifiers::default(),
    );
    assert_eq!(
        value(cx),
        SliderValue::Range(40., 80.),
        "dragged, the start"
    );
}

/// M6-20: the keys move a range's end and keep its start, where a key turned
/// `Range(20, 80)` into `Single(81)`; the end never passes the start, as a
/// pointer keeps it (gpui-base slider.rs:481-485).
#[gpui::test]
fn a_range_slider_keeps_its_range_on_the_keys(cx: &mut TestAppContext) {
    use gpui_base::slider::SliderValue;
    let (cx, state) = range_window(cx);
    focus_next(cx);
    let value = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).value());
    cx.simulate_keystrokes("right");
    assert_eq!(value(cx), SliderValue::Range(20., 81.));
    cx.simulate_keystrokes("left left");
    assert_eq!(value(cx), SliderValue::Range(20., 79.));
    cx.simulate_keystrokes("end");
    assert_eq!(value(cx), SliderValue::Range(20., 100.));
    cx.simulate_keystrokes("home");
    assert_eq!(value(cx), SliderValue::Range(20., 20.), "down to the start");
}

/// M6-20: along the vertical axis the rail stands up the widget, its minimum
/// at the bottom, as gpui-base maps the pointer (slider.rs:567-575), and the
/// thumb travels it. kde-breeze's look without its `slider.interaction`,
/// under which a press on the rail is gpui-base's.
#[gpui::test]
fn a_vertical_slider_lays_its_rail_out_vertically(cx: &mut TestAppContext) {
    let state = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(25.)
    });
    let s = state.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.slider.interaction = None,
        Box::new(move |_, _| {
            Slider::new(&s)
                .axis(gpui::Axis::Vertical)
                .h(px(140.))
                .into_any_element()
        }),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(sl) = mapped(SliderLook::of(&r, false), "kde-breeze") else {
        return;
    };
    let radius = sl.thumb / 2.;
    let root = bounds(cx, "native-slider");
    assert_eq!(root.size.height, px(140.));
    let margin = r.slider.thumb(WidgetState::NONE).margin;
    assert_eq!(
        root.size.width,
        sl.thumb.max(sl.track_height) + px(margin.left + margin.right)
    );
    let rail = bounds(cx, "native-slider-rail");
    assert_eq!(rail.size.width, sl.track_height, "the rail's thickness");
    assert_eq!(
        rail.size.height, root.size.height,
        "the rail spans the widget"
    );
    let thumb = bounds(cx, "native-slider-thumb");
    assert_eq!(thumb.size.width, sl.thumb);
    assert_eq!(centre(thumb).x, centre(rail).x, "centred on the rail");
    let travel = root.size.height - radius * 2.;
    assert_eq!(
        centre(thumb).y,
        root.origin.y + root.size.height - radius - travel * 0.25,
        "at 25 a quarter up from the bottom"
    );
    let fill = bounds(cx, "native-slider-fill");
    assert_eq!(
        fill.origin.y + fill.size.height,
        root.origin.y + root.size.height
    );
    assert_eq!(fill.origin.y, centre(thumb).y, "filled up to the thumb");
    // A press at the top of the travel is the maximum.
    cx.simulate_click(
        point(centre(root).x, root.origin.y + radius),
        Modifiers::default(),
    );
    assert_eq!(slider_value(cx, &state), 100.);
    focus_next(cx);
    cx.simulate_keystrokes("down");
    assert_eq!(slider_value(cx, &state), 99.);
}

/// The solid fill of the quad painted at `b`, given in window pixels.
/// [`painted_fill`], or the fill the frame painted on `b` as a path where
/// a corner is a quarter ellipse (`frame::take_paths`, read off a frame
/// painted anew, [`repaint`]), as under Qt's painter (`layout.raster_rule`
/// `QtRaster`) an over-long radius is cut per axis.
fn painted_fill_or_path(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Option<gpui::Hsla> {
    crate::widgets::frame::take_paths();
    repaint(cx);
    let paths = crate::widgets::frame::take_paths();
    let d = cx.update(|window, _| b.scale(window.scale_factor()));
    let on = |at: &Bounds<gpui::ScaledPixels>| {
        [
            at.left().0 - d.left().0,
            at.top().0 - d.top().0,
            at.right().0 - d.right().0,
            at.bottom().0 - d.bottom().0,
        ]
        .iter()
        .all(|gap| gap.abs() <= 0.01)
    };
    paths
        .iter()
        .rev()
        .find(|(at, width, fill)| width.is_none() && fill.a > 0.0 && on(at))
        .map(|(_, _, fill)| *fill)
        .or_else(|| painted_fill(cx, b))
}

fn painted_fill(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Option<gpui::Hsla> {
    cx.update(|window, _| {
        let b = b.scale(window.scale_factor());
        scene_quads(window)
            .iter()
            .find(|q| q.bounds == b && !q.background.is_transparent())
            .and_then(|q| q.background.as_solid())
    })
}

/// M6-19: a disabled adwaita slider is drawn faded as one widget over the
/// window, as libadwaita's whole-widget `filter: Opacity(..)` fades it
/// (docs/platform-facts.md §2.1.6): its fill is the fill over the rail over
/// the window, faded by `disabled_opacity` over the window, and opaque, where
/// fading each quad on its own let the rail show through the fill.
#[gpui::test]
fn a_disabled_slider_is_painted_faded_as_one(cx: &mut TestAppContext) {
    let state = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(50.));
    let s = state.clone();
    let cx = window_with(
        cx,
        Some((Preset::Adwaita, ThemeContext::light())),
        Box::new(move |_, _| {
            Slider::new(&s)
                .disabled(true)
                .w(px(140.))
                .into_any_element()
        }),
    );
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let (Some(sl), Some(ground)) = (mapped(SliderLook::of(&r, true), "adwaita"), ground_of(&r))
    else {
        assert!(
            ground_of(&r).is_some(),
            "adwaita states the window's background"
        );
        return;
    };
    let a = sl.opacity;
    assert!(a < 1., "adwaita dims a disabled slider by opacity");
    let (track, fill) = (sl.track, sl.fill);
    let rail = over(ground, track);
    let want_fill = faded(ground, rail, fill, a);
    assert_eq!(want_fill.a, 1., "the fill is opaque over an opaque window");
    let (fill_at, rail_at) = (
        bounds(cx, "native-slider-fill"),
        bounds(cx, "native-slider-rail"),
    );
    assert_eq!(
        painted_fill(cx, fill_at),
        Some(want_fill),
        "the fill over the rail, faded over the window"
    );
    assert_eq!(
        painted_fill(cx, rail_at),
        Some(faded(ground, ground, track, a)),
        "the rail faded over the window"
    );
    drop(state);
}

#[gpui::test]
fn a_disabled_slider_is_inert(cx: &mut TestAppContext) {
    let (cx, state) = slider_window(cx, true);
    let root = bounds(cx, "native-slider");
    cx.simulate_click(root.origin + point(px(4.), px(4.)), Modifiers::default());
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("right");
    assert_eq!(slider_value(cx, &state), 50.);
}

/// E8: `ThumbOutline::of` follows the theme (S7): kde-breeze light
/// states the thumb's stroke at rest, 1.001 wide, and its colour for `HOVER` and
/// for `FOCUSED`, each a band colour, the disabled thumb keeping its rest
/// one alone; a hover or focus colour unset (a rule for no state restating
/// the stroke at rest clears the preset's state rules) is the rest one; a
/// width of 0, or a stroke stated as none, draws no band in any state;
/// adwaita states none (GN-43: its edge is a shadow), so no band is drawn
/// there; material-3 states no stroke, so its thumb keeps gpui-component's
/// ring.
#[test]
fn a_thumb_outline_follows_the_theme() -> crate::Mapped<()> {
    use crate::{stroke_color, stroke_width};
    use native_theme::{PartPatch, SliderRule, Stroke, ThemePatch};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let s = &r.slider;
    let rest = s.thumb(WidgetState::NONE);
    assert_eq!(
        stroke_width(&rest, "slider.thumb(NONE).stroke.width")?,
        1.001
    );
    let o = ThumbOutline::of(&r, false)?;
    assert_eq!(o.map(|o| o.width), Some(px(1.001)));
    assert_eq!(
        o.and_then(|o| o.rest),
        Some(stroke_color(&rest, "slider.thumb(NONE).stroke.color")?)
    );
    assert_eq!(
        o.and_then(|o| o.hover),
        Some(stroke_color(
            &s.thumb(WidgetState::HOVER),
            "slider.thumb(HOVER).stroke.color"
        )?)
    );
    assert_eq!(
        o.and_then(|o| o.focus),
        Some(stroke_color(
            &s.thumb(WidgetState::FOCUSED),
            "slider.thumb(FOCUSED).stroke.color"
        )?)
    );
    let disabled = ThumbOutline::of(&r, true)?;
    assert_eq!(
        disabled.map(|d| (d.rest, d.hover, d.focus)),
        o.map(|o| (o.rest, None, None)),
        "a disabled thumb keeps its rest colour alone"
    );
    let restated = |stroke: Stroke| {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        r.apply_patch(
            &ThemePatch::new().slider(SliderRule::new().thumb(PartPatch::new().stroke(stroke))),
        );
        ThumbOutline::of(&r, false)
    };
    let fallen = restated(rest.stroke.clone())?;
    assert_eq!(
        fallen.map(|f| (f.hover, f.focus)),
        o.map(|o| (o.rest, o.rest)),
        "an unset hover and focus colour is the rest one"
    );
    let band = |o: Option<ThumbOutline>| o.map(|o| (o.width, o.rest, o.hover, o.focus));
    let Stroke::Uniform { color, .. } = rest.stroke.prevailing() else {
        return Err(crate::Unmapped("slider.thumb(NONE).stroke"));
    };
    for stroke in [Stroke::uniform(0., color), Stroke::None] {
        assert_eq!(
            band(restated(stroke.clone())?),
            Some((px(0.), None, None, None)),
            "{stroke:?} draws no band"
        );
    }
    let adwaita = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert_eq!(
        band(ThumbOutline::of(&adwaita, false)?),
        Some((px(0.), None, None, None))
    );
    let material = preset_resolved(Preset::Material3, &ThemeContext::light());
    assert_eq!(ThumbOutline::of(&material, false), Ok(None));
    Ok(())
}

/// E8: `ThumbOutline::faded_over` fades the band as the look fades its
/// ring: kde-breeze light's disabled look at an opacity of 0.5, the rest
/// colour faded by it over the fill composited on the rail over the
/// window, the hover and focus colours as they were.
#[test]
fn a_faded_thumb_outline_fades_its_rest_colour() -> crate::Mapped<()> {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let mut look = SliderLook::of(&r, true)?;
    look.opacity = 0.5;
    let outline = ThumbOutline::of(&r, false)?;
    let ground = ground_of(&r);
    let rest = outline.and_then(|o| o.rest);
    assert!(
        ground.is_some() && rest.is_some(),
        "kde-breeze states the window's background and the outline's rest colour"
    );
    let (Some(ground), Some(o), Some(rest)) = (ground, outline, rest) else {
        return Ok(());
    };
    let f = o.faded_over(ground, &look);
    let fill = over(over(ground, look.track), look.fill);
    assert_eq!(f.rest, Some(faded(ground, fill, rest, 0.5)));
    assert_ne!(f.rest, o.rest, "the rest colour is faded");
    assert_eq!((f.width, f.hover, f.focus), (o.width, o.hover, o.focus));
    Ok(())
}

/// E8: the thumb's outline is the theme's (S7), read off the frame: under
/// kde-breeze light, with `thumb_focus_border_color` set to #f0a014 (the
/// preset's hover and focus colours are both #3daee9), the thumb at rest is
/// filled #d1d1d2 round an inner disc 1 px in, in its own colour; hovered
/// #3daee9; focused (`focus_next`) and not hovered #f0a014; focused and
/// hovered #3daee9, hover winning. Without `slider.interaction` a click on
/// the thumb gives the slider no focus: the thumb stops the mouse-down
/// (gpui-base 0.10.0 slider.rs, `SliderThumb::render`), before the slider's
/// root takes it; a click on the rail, which lets it pass, does. (Under
/// `QSlider` every press focuses it: `sliders.rs`,
/// `under_qslider_a_press_on_the_rail_pages_towards_the_pointer_and_repeats`.)
#[gpui::test]
fn the_thumb_outline_is_the_themes(cx: &mut TestAppContext) {
    let focus = native_theme::Color::from_srgb8(0xf0, 0xa0, 0x14, 0xff);
    let state = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });
    let s = state.clone();
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| {
            use native_theme::{PartPatch, SliderRule, Stroke, ThemePatch};
            r.slider.interaction = None;
            // kde-breeze's 1 px outline (asserted below), in the focus colour.
            let focused = PartPatch::new().stroke(Stroke::uniform(1., focus));
            // The preset's hover line, stated after it, which then wins.
            let hovered = r.slider.thumb(WidgetState::HOVER).stroke.clone();
            r.apply_patch(
                &ThemePatch::new()
                    .slider(
                        SliderRule::new()
                            .states(WidgetState::FOCUSED)
                            .thumb(focused),
                    )
                    .slider(
                        SliderRule::new()
                            .states(WidgetState::HOVER)
                            .thumb(PartPatch::new().stroke(hovered)),
                    ),
            );
        },
        Box::new(move |_, _| Slider::new(&s).w(px(140.)).into_any_element()),
    );
    let hex_of = |h: gpui::Hsla| {
        let rgba = gpui::Rgba::from(h);
        let byte = |v: f32| (v * 255.).round() as u8;
        hex([byte(rgba.r), byte(rgba.g), byte(rgba.b), byte(rgba.a)])
    };
    let outline = ThumbOutline::of(&r, false).ok().flatten();
    assert_eq!(
        (
            outline.and_then(|o| o.rest).map(hex_of),
            outline.and_then(|o| o.hover).map(hex_of),
            outline.map(|o| o.width),
        ),
        (
            Some("#d1d1d2ff".to_owned()),
            Some("#3daee9ff".to_owned()),
            Some(px(1.001))
        ),
        "kde-breeze light's thumb outline"
    );
    let away = point(px(390.), px(390.));
    let thumb = bounds(cx, "native-slider-thumb");
    let (rest, hover) = (outline.and_then(|o| o.rest), outline.and_then(|o| o.hover));
    // Whether the band is `colour`, once the thumb's fades have ended.
    let band = |cx: &mut VisualTestContext, colour: Option<gpui::Hsla>| {
        fades::pass(cx, 200);
        colour.is_some_and(|colour| fades::lined(cx, thumb, colour))
    };
    cx.simulate_mouse_move(away, None, Modifiers::default());
    redraw(cx);
    assert!(band(cx, rest), "at rest");
    let disc = SliderLook::of(&r, false).ok().map(|l| l.thumb_color);
    assert!(
        disc.is_some_and(|disc| fades::filled(cx, thumb.dilate(px(-1.)), disc)),
        "the disc inside a 1 px band"
    );
    cx.simulate_mouse_move(centre(thumb), None, Modifiers::default());
    redraw(cx);
    assert!(band(cx, hover), "hovered");
    cx.simulate_mouse_down(centre(thumb), gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(centre(thumb), gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert!(
        cx.update(|window, cx| window.focused(cx).is_none()),
        "a click on the thumb focused the slider"
    );
    let rail = bounds(cx, "native-slider-rail");
    let on_rail = point(rail.left() + px(12.), rail.center().y);
    cx.simulate_click(on_rail, Modifiers::default());
    redraw(cx);
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some()),
        "a click on the rail did not focus the slider"
    );
    cx.update(|window, cx| {
        window.blur(cx);
        state.update(cx, |s, cx| {
            s.set_value(gpui_base::slider::SliderValue::from(50.), window, cx)
        });
    });
    cx.simulate_mouse_move(away, None, Modifiers::default());
    redraw(cx);
    assert_eq!(
        bounds(cx, "native-slider-thumb"),
        thumb,
        "the thumb back at 50"
    );
    focus_next(cx);
    redraw(cx);
    assert!(band(cx, Some(crate::hsla(focus))), "focused");
    cx.simulate_mouse_move(centre(thumb), None, Modifiers::default());
    redraw(cx);
    assert!(band(cx, hover), "focused and hovered: hover wins");
    drop(state);
}

/// E8, S7: a thumb whose stroke is stated as none, which draws no band,
/// shows the thumb whole in every state: kde-breeze light with the thumb's
/// stroke stated as none and a hover fill of #f0a014 (not the preset's), the
/// thumb is its own colour at rest and the disc's hover colour,
/// #f0a014, under the pointer, so no ring of the resting colour shows round
/// the hovered disc.
#[gpui::test]
fn a_band_without_a_colour_takes_the_thumbs_hover(cx: &mut TestAppContext) {
    use native_theme::{Color, Paint, PartPatch, SliderRule, Stroke, ThemePatch};
    let hover = Color::from_srgb8(0xf0, 0xa0, 0x14, 0xff);
    let state = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(50.));
    let s = state.clone();
    let preset = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let stated = crate::state_fill_of(&preset.slider.thumb(WidgetState::HOVER), "hover");
    assert_eq!(
        ThumbOutline::of(&preset, false)
            .ok()
            .flatten()
            .map(|o| o.width),
        Some(px(1.001)),
        "kde-breeze light states the outline's width"
    );
    assert!(
        stated.is_ok_and(|fill| fill != Some(crate::hsla(hover))),
        "kde-breeze light already hovers its thumb in the patched colour, so the patch proves nothing"
    );
    let mut r = preset;
    r.apply_patch(
        &ThemePatch::new()
            .slider(SliderRule::new().thumb(PartPatch::new().stroke(Stroke::None)))
            .slider(
                SliderRule::new()
                    .states(WidgetState::HOVER)
                    .thumb(PartPatch::new().fill(Paint::Solid(hover))),
            ),
    );
    assert_eq!(
        ThumbOutline::of(&r, false)
            .ok()
            .flatten()
            .map(|o| (o.width, o.rest)),
        Some((px(0.), None)),
        "the patched stroke draws no band"
    );
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| Slider::new(&s).w(px(140.)).into_any_element()),
    );
    let thumb_color = SliderLook::of(&r, false).ok().map(|l| l.thumb_color);
    let away = point(px(390.), px(390.));
    let thumb = bounds(cx, "native-slider-thumb");
    cx.simulate_mouse_move(away, None, Modifiers::default());
    redraw(cx);
    assert_eq!(
        painted_fill(cx, thumb),
        thumb_color,
        "at rest: the thumb's colour"
    );
    cx.simulate_mouse_move(centre(thumb), None, Modifiers::default());
    redraw(cx);
    let hovered = Some(crate::hsla(hover));
    assert_eq!(
        painted_fill(cx, thumb),
        hovered,
        "hovered: the disc's hover colour"
    );
    // No band: every quad of the thumb's box is hovered.
    let fills = cx.update(|window, _| {
        let b = thumb.scale(window.scale_factor());
        scene_quads(window)
            .iter()
            .filter(|q| q.bounds == b && !q.background.is_transparent())
            .map(|q| q.background.as_solid())
            .collect::<Vec<_>>()
    });
    assert!(
        !fills.is_empty() && fills.iter().all(|f| *f == hovered),
        "hovered: the thumb whole in the hover colour, {fills:?}"
    );
    drop(state);
}

/// E8: under material-3, which states no thumb outline, the thumb keeps
/// gpui-component's ring: the fill colour at half alpha round the disc.
#[gpui::test]
fn without_a_stated_width_the_thumb_keeps_upstreams_ring(cx: &mut TestAppContext) {
    let state = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(50.));
    let s = state.clone();
    let cx = window_with(
        cx,
        Some((Preset::Material3, ThemeContext::light())),
        Box::new(move |_, _| Slider::new(&s).w(px(140.)).into_any_element()),
    );
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    let thumb = bounds(cx, "native-slider-thumb");
    assert_eq!(
        painted_fill(cx, thumb),
        SliderLook::of(&r, false).ok().map(|l| l.fill.opacity(0.5)),
        "material-3: gpui-component's ring"
    );
    drop(state);
}

// ---------------------------------------------------------------------------
// The tab bar's keyboard focus
// ---------------------------------------------------------------------------

/// A window drawing a kde-breeze tab bar of [`TAB_NAMES`]' eight tabs across
/// the harness's 200px column, the tab at `selected` selected; a click on a
/// tab, or Enter on the focused one, pushes its index onto `activated`.
fn keyboard_tab_window(
    cx: &mut TestAppContext,
    selected: usize,
    activated: Rc<RefCell<Vec<usize>>>,
) -> &mut VisualTestContext {
    edited_tab_window(cx, selected, activated, |_| {})
}

/// [`keyboard_tab_window`] under kde-breeze with `edit` applied to the
/// resolved theme ([`window_with_resolved`]), and then the tab's own focus
/// stated as the global ring: kde-breeze states the tab's Underline
/// (kde-more.md K164), which the tab bar draws under the label
/// (`tests::tab_underline`), and these tests read the ring the tab draws
/// round itself.
fn edited_tab_window(
    cx: &mut TestAppContext,
    selected: usize,
    activated: Rc<RefCell<Vec<usize>>>,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> &mut VisualTestContext {
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| {
            use native_theme::{PartPatch, TabRule, ThemePatch};
            // A theme whose unselected tab shows a ring is no `QTabBar`'s:
            // gpui-base's `Tabs` keys move the focus.
            r.tab.interaction = None;
            edit(r);
            let ring = std::sync::Arc::new(r.focus_ring.clone());
            r.apply_patch(
                &ThemePatch::new().tab(TabRule::new().tab(PartPatch::new().focus(Some(ring)))),
            );
        },
        Box::new(move |_, _| {
            let activated = activated.clone();
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(selected)
                .on_click(move |ix, _, _| activated.borrow_mut().push(*ix))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    // The scroll buttons come in the frame after the one that finds the
    // tabs overflowing (`tab_bar::scroll::overflow_probe`).
    repaint(cx);
    cx
}

/// [`edited_tab_window`] with the tab's own focus the global ring once
/// `edit` is applied: kde-breeze's tab states a line under its label
/// (kde-more.md K164), which the tab bar does not draw, and the ring's tests
/// need a ring.
fn ringed_tab_window(
    cx: &mut TestAppContext,
    selected: usize,
    activated: Rc<RefCell<Vec<usize>>>,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> &mut VisualTestContext {
    use native_theme::{PartPatch, TabRule, ThemePatch};
    edited_tab_window(cx, selected, activated, |r| {
        edit(r);
        let ring = std::sync::Arc::new(r.focus_ring.clone());
        r.apply_patch(
            &ThemePatch::new().tab(TabRule::new().tab(PartPatch::new().focus(Some(ring)))),
        );
    })
}

/// The tab Enter activates, which is the focused one, or none.
fn focused_tab(cx: &mut VisualTestContext, activated: &Rc<RefCell<Vec<usize>>>) -> Option<usize> {
    activated.borrow_mut().clear();
    activate_key(cx, "enter");
    redraw(cx);
    let tab = activated.borrow().last().copied();
    activated.borrow_mut().clear();
    tab
}

fn anything_focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| window.focused(cx).is_some())
}

/// T4: Tab enters the list on the selected tab; a click on a tab activates
/// and focuses it, as gpui-base's `Tab` does (gpui-base 0.12.0
/// `src/tabs.rs:196-207`); the arrow keys, Home and End move the focus from
/// the clicked tab to the next, previous, first and last tab; and a click on
/// a tab moves the focus to it from the one the keys focused.
#[gpui::test]
fn a_click_focuses_the_tab_and_the_keys_move_it(cx: &mut TestAppContext) {
    let activated: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = keyboard_tab_window(cx, 2, activated.clone());
    assert!(!anything_focused(cx));
    focus_next(cx);
    redraw(cx);
    assert_eq!(
        focused_tab(cx, &activated),
        Some(2),
        "Tab enters on the selected tab"
    );

    let tab1 = bounds(cx, "tab1");
    cx.simulate_click(centre(tab1), Modifiers::default());
    redraw(cx);
    assert_eq!(*activated.borrow(), [1], "the click activated tab 1");
    assert_eq!(
        focused_tab(cx, &activated),
        Some(1),
        "the click focused tab 1"
    );
    for (keys, tab) in [("right", 2), ("left", 1), ("end", 7), ("home", 0)] {
        cx.simulate_keystrokes(keys);
        redraw(cx);
        assert_eq!(focused_tab(cx, &activated), Some(tab), "{keys}");
    }

    let tab1 = bounds(cx, "tab1");
    cx.simulate_click(centre(tab1), Modifiers::default());
    redraw(cx);
    assert_eq!(*activated.borrow(), [1], "the click activated tab 1");
    assert_eq!(
        focused_tab(cx, &activated),
        Some(1),
        "the click moved the focus from tab 0 to tab 1"
    );
}

/// The bands in `color` the last frame painted over the bar `bar`: a tab's
/// focus ring, a border of that colour round a box with no fill.
fn rings_over(
    cx: &mut VisualTestContext,
    bar: Bounds<Pixels>,
    color: gpui::Hsla,
) -> Vec<gpui::Quad> {
    cx.update(|window, _| {
        let bar = bar.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                q.bounds.intersects(&bar)
                    && q.border_color == color
                    && q.border_widths.top.0 > 0.
                    && q.background.is_transparent()
            })
            .collect()
    })
}

/// kde-breeze's global focus ring, which [`ringed_tab_window`] gives the
/// tabs.
fn breeze_global_ring() -> Option<FocusRing> {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    FocusRing::of(&r).ok().flatten()
}

/// T4 (b'): no tab draws a ring at rest; the tab the keyboard focuses draws
/// the theme's, one band in `focus_ring.stroke`'s colour as wide as the
/// ring, inside the tab; a click on another tab moves the focus to it, and
/// under kde-breeze, which says keyboard only, no tab draws a ring after it
/// (D4).
#[gpui::test]
fn the_keyboard_focused_tab_draws_the_ring_inside(cx: &mut TestAppContext) {
    let global = breeze_global_ring();
    assert!(global.is_some(), "kde-breeze states a ring");
    let Some(global) = global else {
        return;
    };
    let activated: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = ringed_tab_window(cx, 0, activated.clone(), |_| {});
    let bar = bounds(cx, "native-tab-bar");
    let painted = rings_over(cx, bar, global.color);
    assert!(painted.is_empty(), "no ring at rest: {painted:?}");

    focus_next(cx);
    cx.simulate_keystrokes("right");
    redraw(cx);
    let tab = bounds(cx, "tab1");
    let painted = rings_over(cx, bar, global.color);
    assert_eq!(painted.len(), 1, "one ring on the focused tab: {painted:?}");
    let scale = cx.update(|window, _| window.scale_factor());
    for ring in painted {
        assert_eq!(ring.bounds, tab.scale(scale), "on the focused tab's edge");
        let w = ring.border_widths;
        assert_eq!(
            [w.top.0, w.right.0, w.bottom.0, w.left.0],
            [global.width * scale; 4],
            "as wide as the ring"
        );
    }

    // Tab 2 runs past the strip's right edge, before the scroll buttons
    // (K815): the click lands on its visible part.
    let tab2 = bounds(cx, "tab2");
    let strip = bounds(cx, crate::widgets::tab_bar::TAB_STRIP_SELECTOR);
    let visible = point((tab2.left() + strip.right()) / 2., tab2.center().y);
    cx.simulate_click(visible, Modifiers::default());
    redraw(cx);
    assert_eq!(
        *activated.borrow(),
        [2],
        "Right moved the focus alone, as an unselected tab shows it; the click selected tab 2"
    );
    let painted = rings_over(cx, bar, global.color);
    assert!(
        painted.is_empty(),
        "no ring after the click, keyboard only: {painted:?}"
    );
    assert_eq!(
        focused_tab(cx, &activated),
        Some(2),
        "the click moved the focus to tab 2"
    );
}

/// Under adwaita, whose selected tab has an opaque fill and whose tabs draw a
/// ring, the ring of the focused tab is painted after the tab's fill, so the
/// fill does not cover it: on the selected tab and on an unselected one.
#[gpui::test]
fn a_focused_tabs_ring_is_painted_over_its_fill(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let ring_color = |at: WidgetState| {
        let tab = r.tab.tab(at | WidgetState::FOCUS_VISIBLE);
        crate::widgets::part_focus(&r, &tab, crate::widgets::RingHomes::TAB)
            .and_then(|(f, homes)| FocusRing::indicator(f, &homes).ok().flatten())
            .map(|ring| ring.color)
    };
    let rings = (
        ring_color(WidgetState::SELECTED),
        ring_color(WidgetState::NONE),
    );
    assert!(
        rings.0.is_some() && rings.1.is_some(),
        "adwaita's tabs state a ring"
    );
    let (Some(selected_ring), Some(idle_ring)) = rings else {
        return;
    };
    let look = TabLook::of(&r);
    assert!(look.is_ok(), "adwaita's tab look: {look:?}");
    let Ok(look) = look else {
        return;
    };
    // Its notebook's keys taken away, so the arrows move the focus alone
    // (gpui-base's `Tabs`).
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |r| r.tab.interaction = None,
        Box::new(|_, _| {
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(0)
                .into_any_element()
        }),
    );
    redraw(cx);
    // Right then Left: tab 0, the selected one, focused by a key.
    focus_next(cx);
    cx.simulate_keystrokes("right");
    redraw(cx);
    cx.simulate_keystrokes("left");
    redraw(cx);
    for (name, ring, key) in [
        ("tab0", selected_ring, None),
        ("tab1", idle_ring, Some("right")),
    ] {
        if let Some(key) = key {
            cx.simulate_keystrokes(key);
            redraw(cx);
        }
        // The ring comes over 200 ms (gnome.md E28).
        overlay::later(cx, 250);
        let scale = cx.update(|window, _| window.scale_factor());
        let tab = bounds(cx, name).scale(scale);
        // The draw order: by the quads' `order`, as `scene_quads` is not in
        // paint order on GPUI Fast, and among equal orders as listed, as
        // official GPUI lists them painted.
        let mut quads = cx.update(|window, _| scene_quads(window));
        quads.sort_by_key(|q| q.order);
        let ring_at = quads.iter().position(|q| {
            q.bounds == tab && q.border_color == ring && q.background.is_transparent()
        });
        assert!(ring_at.is_some(), "{name}: the ring is drawn");
        let fills: Vec<_> = quads
            .iter()
            .enumerate()
            .filter(|(_, q)| {
                q.bounds.intersects(&tab)
                    && q.bounds.size.width.0 * 2. > tab.size.width.0
                    && q.background.as_solid().is_some_and(|c| c.a > 0.)
                    && q.background.as_solid() != Some(look.bar)
            })
            .map(|(at, _)| at)
            .collect();
        if name == "tab0" {
            assert!(!fills.is_empty(), "the selected tab's fill is drawn");
        }
        assert!(
            fills.iter().all(|&at| Some(at) < ring_at),
            "{name}: the ring at {ring_at:?} after every fill, at {fills:?}"
        );
    }
}

/// D4: under kde-breeze, which says keyboard only, the tab the program
/// focuses with no key before draws no ring; an arrow key's move rings the
/// tab it reaches, and a mouse move leaves that ring. With
/// `focus_ring.trigger` set to `Always`, the same focus rings the selected
/// tab, and a click on another tab focuses and rings that one.
#[gpui::test]
fn a_tab_focused_without_a_key_draws_no_ring_where_the_theme_says_keyboard_only(
    cx: &mut TestAppContext,
) {
    let Some(color) = breeze_global_ring().map(|g| g.color) else {
        return;
    };
    let one_ring_on = |cx: &mut VisualTestContext, bar: Bounds<Pixels>, name: &'static str| {
        let painted = rings_over(cx, bar, color);
        let scale = cx.update(|window, _| window.scale_factor());
        let tab = bounds(cx, name).scale(scale);
        painted.len() == 1 && painted.iter().all(|s| s.bounds.contains(&tab.center()))
    };
    let activated: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = ringed_tab_window(cx, 0, activated.clone(), |_| {});
    let bar = bounds(cx, "native-tab-bar");
    focus_next(cx);
    redraw(cx);
    let painted = rings_over(cx, bar, color);
    assert!(painted.is_empty(), "no ring without a key: {painted:?}");
    cx.simulate_keystrokes("right");
    redraw(cx);
    assert!(
        one_ring_on(cx, bar, "tab1"),
        "one ring on tab 1 after Right"
    );
    cx.simulate_mouse_move(centre(bar), None, Modifiers::default());
    redraw(cx);
    assert!(
        one_ring_on(cx, bar, "tab1"),
        "the ring on tab 1 after a mouse move"
    );

    let cx = ringed_tab_window(cx, 0, activated, |r| {
        r.focus_ring.trigger = Some(FocusTrigger::Always);
    });
    let bar = bounds(cx, "native-tab-bar");
    focus_next(cx);
    redraw(cx);
    assert!(
        one_ring_on(cx, bar, "tab0"),
        "always: one ring on the selected tab"
    );
    let tab1 = bounds(cx, "tab1");
    cx.simulate_click(centre(tab1), Modifiers::default());
    redraw(cx);
    assert!(
        one_ring_on(cx, bar, "tab1"),
        "always: one ring on the clicked tab"
    );
}

/// The strip scrolled to its last tab, an element round the bar takes the
/// focus: every tab's probe is then within the focus, and the strip stays
/// where it is (two frames).
#[gpui::test]
fn focusing_an_element_round_the_bar_keeps_the_strip_where_it_is(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let outer = cx.update(|cx| cx.focus_handle());
    let (s, o) = (handle.clone(), outer.clone());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            div()
                .w_full()
                .track_focus(&o)
                .child(
                    TabBar::new("t")
                        .w_full()
                        .children(
                            TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())),
                        )
                        .selected_index(3)
                        .track_scroll(&s),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    handle.scroll_to_item(TAB_NAMES.len() - 1);
    redraw(cx);
    redraw(cx);
    let before = handle.offset().x;
    assert!(before < px(0.), "the strip scrolled: {before:?}");
    cx.update(|window, cx| outer.focus(window, cx));
    redraw(cx);
    redraw(cx);
    assert!(
        cx.update(|window, _| outer.is_focused(window)),
        "the element round the bar has the focus"
    );
    assert_eq!(handle.offset().x, before, "the strip stayed where it was");
}

/// A window drawing [`keyboard_tab_window`]'s bar inside an element that
/// counts the right and the middle presses that reach it, as a context menu
/// round the bar would open on them.
fn pressed_tab_window(
    cx: &mut TestAppContext,
    activated: Rc<RefCell<Vec<usize>>>,
    right: Rc<Cell<usize>>,
    middle: Rc<Cell<usize>>,
) -> &mut VisualTestContext {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let activated = activated.clone();
            let (right, middle) = (right.clone(), middle.clone());
            div()
                .w_full()
                .on_mouse_down(gpui::MouseButton::Right, move |_, _, _| {
                    right.set(right.get() + 1)
                })
                .on_mouse_down(gpui::MouseButton::Middle, move |_, _, _| {
                    middle.set(middle.get() + 1)
                })
                .child(
                    TabBar::new("t")
                        .w_full()
                        .children(
                            TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())),
                        )
                        .on_click(move |ix, _, _| activated.borrow_mut().push(*ix)),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    cx
}

/// gpui-base's `Tab` focuses itself on a left press; the bar keeps a right
/// and a middle press from focusing it, neither activates a tab, and both
/// reach the element round the bar.
#[gpui::test]
fn a_right_or_a_middle_press_moves_no_focus(cx: &mut TestAppContext) {
    let activated: Rc<RefCell<Vec<usize>>> = Rc::default();
    let (right, middle): (Rc<Cell<usize>>, Rc<Cell<usize>>) = Default::default();
    let cx = pressed_tab_window(cx, activated.clone(), right.clone(), middle.clone());
    for (button, count) in [
        (gpui::MouseButton::Right, &right),
        (gpui::MouseButton::Middle, &middle),
    ] {
        let at = centre(bounds(cx, "tab1"));
        cx.simulate_mouse_down(at, button, Modifiers::default());
        cx.simulate_mouse_up(at, button, Modifiers::default());
        redraw(cx);
        assert!(
            !anything_focused(cx),
            "{button:?}: the press moved the focus"
        );
        assert!(
            activated.borrow().is_empty(),
            "{button:?}: the press activated {:?}",
            activated.borrow()
        );
        assert_eq!(
            count.get(),
            1,
            "{button:?}: the press reached the element round the bar"
        );
    }
}

/// A press at the top left corner of a tab's padding box, where its focus
/// probe sits, reaches the tab: the probe has no size, so it holds no
/// pointer. A right or a middle press there activates nothing and moves no
/// focus; a left click there activates and focuses the tab.
#[gpui::test]
fn a_press_at_a_tabs_focus_probe_reaches_the_tab(cx: &mut TestAppContext) {
    let look = TabLook::of(&preset_resolved(Preset::KdeBreeze, &ThemeContext::light()));
    let Some(look) = mapped(look, "kde-breeze's tab look") else {
        return;
    };
    let activated: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = keyboard_tab_window(cx, 0, activated.clone());
    let inset = f32::from(look.border_width) + 0.5;
    for button in [gpui::MouseButton::Right, gpui::MouseButton::Middle] {
        let at = bounds(cx, "tab1").origin + point(px(inset), px(inset));
        cx.simulate_mouse_down(at, button, Modifiers::default());
        cx.simulate_mouse_up(at, button, Modifiers::default());
        redraw(cx);
        assert!(
            !anything_focused(cx),
            "{button:?}: the press at the probe moved the focus"
        );
        assert!(
            activated.borrow().is_empty(),
            "{button:?}: the press activated {:?}",
            activated.borrow()
        );
    }
    let at = bounds(cx, "tab1").origin + point(px(inset), px(inset));
    cx.simulate_click(at, Modifiers::default());
    redraw(cx);
    assert_eq!(*activated.borrow(), [1], "the click activated tab 1");
    assert_eq!(
        focused_tab(cx, &activated),
        Some(1),
        "the click focused tab 1"
    );
}

/// T4: where the focus moves to a tab outside the strip, the strip scrolls
/// it in: the tab the bar's edge cuts, then by End the last, by Home the
/// first.
#[gpui::test]
fn the_strip_scrolls_the_focused_tab_into_view(cx: &mut TestAppContext) {
    let activated: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = keyboard_tab_window(cx, 0, activated.clone());
    let bar = bounds(cx, tab_bar::TAB_STRIP_SELECTOR);
    let inside = |b: Bounds<Pixels>| b.left() >= bar.left() && b.right() <= bar.right();
    let (ix, name) = half_hidden_tab(cx);
    assert!(
        !inside(bounds(cx, "tab7")),
        "the last tab starts out of view"
    );

    focus_next(cx);
    cx.simulate_keystrokes(&vec!["right"; ix].join(" "));
    redraw(cx);
    redraw(cx);
    // Read before Enter, which reveals the tab it activates by itself.
    assert!(inside(bounds(cx, name)), "tab {ix} scrolled into view");
    assert_eq!(focused_tab(cx, &activated), Some(ix));
    for (key, name) in [("end", "tab7"), ("home", "tab0")] {
        cx.simulate_keystrokes(key);
        redraw(cx);
        redraw(cx);
        assert!(inside(bounds(cx, name)), "{key}: {name} scrolled into view");
    }
}

/// T6: right to left, the tabs run from the bar's right edge, each the
/// stated gap to the left of the one before it, as
/// `the_tab_bar_outlines_only_the_selected_tab` finds them to the right left
/// to right; the arrow keys step as gpui-base's `Tabs` steps them, Left to
/// the next tab, which lies to the left; overflowing, the strip scrolls from
/// its origin, the last tab at its left edge, as gpui-component's tab bar
/// lays them out, and the focused tab scrolls into view; wrapped, each row
/// starts at the right.
#[gpui::test]
fn right_to_left_the_tab_bar_runs_from_the_right(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    {
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(|_, _| {
                TabBar::new("t")
                    .w_full()
                    .child(Tab::new("One").debug_selector(|| "one".into()))
                    .child(Tab::new("Two").debug_selector(|| "two".into()))
                    .selected_index(1)
                    .into_any_element()
            }),
        );
        let bar = bounds(cx, "native-tab-bar");
        let (one, two) = (bounds(cx, "one"), bounds(cx, "two"));
        assert_eq!(one.right(), bar.right(), "the first tab at the right edge");
        assert_eq!(
            Some(one.left() - two.right()),
            r.tab.item_gap.map(px),
            "the second tab tab.item_gap to the first's left"
        );
    }
    {
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(|_, _| {
                TabBar::new("t")
                    .w_full()
                    .wrap()
                    .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                    .into_any_element()
            }),
        );
        let bar = bounds(cx, "native-tab-bar");
        let (first, last) = (bounds(cx, "tab0"), bounds(cx, "tab7"));
        assert_eq!(
            first.right(),
            bar.right(),
            "wrapped, the first row from the right"
        );
        assert!(last.top() > first.top(), "the tabs wrapped");
    }

    let activated: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = keyboard_tab_window(cx, 0, activated.clone());
    let bar = bounds(cx, tab_bar::TAB_STRIP_SELECTOR);
    // The bar first shown reveals its current tab, the first, at the right.
    assert_eq!(
        bounds(cx, "tab0").right(),
        bar.right(),
        "the current tab not revealed at the right"
    );
    assert!(bounds(cx, "tab7").left() < bar.left());
    focus_next(cx);
    redraw(cx);
    redraw(cx);
    let tab0 = bounds(cx, "tab0");
    assert!(
        tab0.left() >= bar.left() && tab0.right() <= bar.right(),
        "the focused tab scrolled into view"
    );
    assert!(
        bounds(cx, "tab1").right() <= tab0.left(),
        "tab 1 to the left"
    );
    for (keys, tab) in [
        ("left", 1),
        ("left", 2),
        ("right", 1),
        ("end", 7),
        ("home", 0),
    ] {
        cx.simulate_keystrokes(keys);
        redraw(cx);
        assert_eq!(focused_tab(cx, &activated), Some(tab), "{keys}");
    }
}

// ---------------------------------------------------------------------------
// The check box's mixed state and right-to-left row
// ---------------------------------------------------------------------------

/// T3 row 3: an indeterminate checkbox, checked or not, is drawn in the
/// checked look with gpui-component's dash in place of the check: the box
/// is `checked_background` edged in `border.color`, and the dash, stroked at
/// `check_mark_stroke_width`, is `indicator_color`, its two round ends on the
/// box's middle line; disabled under adwaita, the box and the dash are
/// faded as one over the window ([`CheckboxLook::faded_over`]).
#[gpui::test]
fn an_indeterminate_checkbox_draws_the_checked_box_and_a_dash(cx: &mut TestAppContext) {
    for (preset, checked, disabled) in [
        (Preset::KdeBreeze, false, false),
        (Preset::KdeBreeze, true, false),
        (Preset::Adwaita, false, true),
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let at = format!("{preset:?} checked({checked}) disabled({disabled})");
        let look = mapped(CheckboxLook::mixed(&r, disabled), &at)
            .zip(ground_of(&r))
            .map(|(look, ground)| look.faded_over(ground));
        let stroke = look.and_then(|l| l.mark_stroke);
        assert!(
            stroke.is_some(),
            "{at}: a stated check-mark stroke over a stated window"
        );
        let (Some(look), Some(stroke)) = (look, stroke) else {
            return;
        };
        let cx = window_with(
            cx,
            Some((preset, ThemeContext::light())),
            Box::new(move |_, _| {
                Checkbox::new("m")
                    .label("M")
                    .checked(checked)
                    .indeterminate(true)
                    .disabled(disabled)
                    .into_any_element()
            }),
        );
        let indicator = bounds(cx, "native-checkbox-indicator");
        let mark = bounds(cx, "native-checkbox-mark");
        // A fill that ends within a device pixel is painted as a path, under
        // the line, at most two device pixels in from the box
        // (`frame::take_fill_paths`).
        crate::widgets::frame::take_fill_paths();
        repaint(cx);
        let paths = crate::widgets::frame::take_fill_paths();
        let (fill, edge, ends) = cx.update(|window, _| {
            let scale = window.scale_factor();
            let indicator = indicator.scale(scale);
            let quads = part_quads(window);
            let under_the_line = |at: &gpui::Bounds<gpui::ScaledPixels>| {
                [
                    at.left().0 - indicator.left().0,
                    at.top().0 - indicator.top().0,
                    indicator.right().0 - at.right().0,
                    indicator.bottom().0 - at.bottom().0,
                ]
                .iter()
                .all(|gap| (0.0..=2.0).contains(gap))
            };
            let fill = quads
                .iter()
                .find(|q| q.bounds == indicator && !q.background.is_transparent())
                .and_then(|q| q.background.as_solid())
                .or_else(|| {
                    paths
                        .iter()
                        .find(|(at, _)| under_the_line(at))
                        .map(|(_, colour)| *colour)
                });
            // A line of the fill's own colour is the fill, drawn to the edge.
            let edge = quads
                .iter()
                .find(|q| q.bounds == indicator && q.border_widths.top.0 > 0.)
                .map(|q| q.border_color)
                .or(fill);
            let ends: Vec<_> = quads
                .iter()
                .filter(|q| {
                    indicator.contains(&q.bounds.center())
                        && q.bounds.size != indicator.size
                        && (q.bounds.size.width.0 - f32::from(stroke) * scale).abs() <= 1.
                })
                .map(|q| (q.background.as_solid(), q.bounds.center()))
                .collect();
            (fill, edge, ends)
        });
        let bits = |c: Option<gpui::Hsla>| {
            c.map(|c| {
                let c = c.to_rgb();
                [c.r, c.g, c.b, c.a].map(|v| (v * 255.0).round() as u8)
            })
        };
        assert_eq!(
            (bits(fill), bits(edge)),
            (bits(Some(look.fill)), bits(Some(look.border))),
            "{at}: the checked box"
        );
        // A theme's own mixed mark is drawn as it states it
        // (`toggles::the_kde_mark_lies_where_breeze_draws_it`).
        if r.marks.mixed.is_some() {
            continue;
        }
        let [(left, a), (right, b)] = ends.as_slice() else {
            panic!("{at}: the dash's two round ends: {ends:?}");
        };
        assert_eq!((*left, *right), (Some(look.mark), Some(look.mark)), "{at}");
        let scale = cx.update(|window, _| window.scale_factor());
        let middle = mark.scale(scale).center().y.0;
        assert!(
            (a.y.0 - middle).abs() <= 1. && (b.y.0 - middle).abs() <= 1.,
            "{at}: on the middle line, {a:?} {b:?}, {middle}"
        );
        let length = f32::from(mark.size.width) * scale * (19. - 5.) / 24.;
        assert!(
            ((a.x.0 - b.x.0).abs() - length).abs() <= 1.,
            "{at}: {a:?} {b:?} {length}"
        );
    }
}

/// Where the theme states no check-mark stroke, an indeterminate checkbox's
/// dash is gpui-component's `IconName::Minus` by its asset path, which the
/// application's icon resolver is asked for in place of the check, as
/// gpui-component's check box asks it (gpui-component 0.10.0 checkbox.rs,
/// `an_indeterminate_checkbox_draws_a_dash`).
#[gpui::test]
fn the_dash_asks_the_applications_icon_resolver(cx: &mut TestAppContext) {
    use gpui_component::{IconName, IconNamed as _};
    let look = CheckboxLook::mixed(
        &preset_resolved(Preset::Ios13, &ThemeContext::light()),
        false,
    );
    assert_eq!(look.map(|l| l.mark_stroke), Ok(None));
    let window = window_with(
        cx,
        Some((Preset::Ios13, ThemeContext::light())),
        Box::new(|_, _| {
            Checkbox::new("m")
                .label("M")
                .checked(true)
                .indeterminate(true)
                .into_any_element()
        }),
    );
    assert!(window.debug_bounds("native-checkbox-indicator").is_some());
    let record = recording_resolver(window);
    redraw(window);
    let asked = record.borrow();
    assert!(
        asked.contains(&IconName::Minus.path().to_string()),
        "{asked:?}"
    );
    assert!(
        !asked.contains(&IconName::Check.path().to_string()),
        "the dash replaces the check: {asked:?}"
    );
}

/// T3 row 3: an indeterminate checkbox reports gpui-base's mixed state,
/// checked or not; one only checked reports checked.
#[gpui::test]
fn an_indeterminate_checkbox_reports_the_mixed_state(cx: &mut TestAppContext) {
    let captured = Rc::new(RefCell::new(Vec::new()));
    let sink = captured.clone();
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let sink = sink.clone();
            gpui::canvas(
                move |_, window, cx| {
                    *sink.borrow_mut() = [
                        Checkbox::new("a").checked(true).indeterminate(true),
                        Checkbox::new("b").indeterminate(true),
                        Checkbox::new("c").checked(true),
                    ]
                    .map(|checkbox| {
                        let base = checkbox.row(window, cx).ok();
                        a11y_node(accesskit::Role::CheckBox, base, window, cx).toggled()
                    })
                    .to_vec();
                },
                |_, (), _, _| {},
            )
            .size_full()
            .into_any_element()
        }),
    );
    assert_eq!(
        captured.take(),
        [
            Some(accesskit::Toggled::Mixed),
            Some(accesskit::Toggled::Mixed),
            Some(accesskit::Toggled::True),
        ]
    );
}

/// T3 row 3: activating an indeterminate checkbox requests `true`, even
/// where it is also checked: the mixed state wins.
#[gpui::test]
fn activating_an_indeterminate_checkbox_requests_checked(cx: &mut TestAppContext) {
    let requested = Rc::new(Cell::new(None));
    let sink = requested.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let sink = sink.clone();
            Checkbox::new("m")
                .label("M")
                .checked(true)
                .indeterminate(true)
                .on_change(move |checked, _, _| sink.set(Some(*checked)))
                .into_any_element()
        }),
    );
    let at = centre(bounds(cx, "native-checkbox-indicator"));
    cx.simulate_click(at, Modifiers::default());
    assert_eq!(requested.get(), Some(true));
}

/// T6: right to left, a checkbox's and a radio's indicator leads on the
/// right, the label `label_gap` to its left, as `the_indicator_is_the_stated_size`
/// finds it to the right left to right.
#[gpui::test]
fn right_to_left_the_indicator_leads_from_the_right(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let controls: [(&str, Build, Option<f32>, f32); 2] = [
        (
            "checkbox",
            Box::new(|_, _| Checkbox::new("c").label("Label").into_any_element()),
            r.checkbox.indicator(WidgetState::NONE).min_size[0],
            r.checkbox.label_gap,
        ),
        (
            "radio",
            Box::new(|_, _| Radio::new("r").label("Label").into_any_element()),
            r.radio.indicator(WidgetState::NONE).min_size[0],
            r.radio.label_gap,
        ),
    ];
    for (what, build, indicator, label_gap) in controls {
        assert!(
            indicator.is_some(),
            "kde-breeze states the {what}'s indicator(NONE).min_size[0]"
        );
        let cx = window_with(cx, Some((Preset::KdeBreeze, ThemeContext::light())), build);
        let b = bounds(cx, "native-checkbox-indicator");
        assert_eq!(Some(b.size.width), indicator.map(px), "{what}");
        let label = bounds(cx, "native-checkbox-label");
        assert_eq!(
            b.origin.x - label.right(),
            px(label_gap),
            "{what}: the label sits its label_gap to the indicator's left"
        );
    }
}

/// T6 (b): right to left, a horizontal slider runs from the right, where
/// gpui-base maps the pointer from (gpui-base 0.10.0 slider.rs,
/// `offset_along`): a range's thumbs and the fill between them stand where
/// its left-to-right test has them, mirrored, a press lands where it is
/// drawn, and Left and Right swap, as gpui-base's keys (`key_delta`); Up and
/// Down do not.
#[gpui::test]
fn right_to_left_the_slider_runs_from_the_right(cx: &mut TestAppContext) {
    use gpui_base::slider::SliderValue;
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let (cx, state) = range_window(cx);
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(radius) = slider_sizes(&r, "kde-breeze").map(|(_, diameter)| diameter / 2.) else {
        return;
    };
    let root = bounds(cx, "native-slider");
    let travel = root.size.width - radius * 2.;
    let at = |fraction: f32| root.right() - radius - travel * fraction;
    let start = bounds(cx, "native-slider-start-thumb");
    let end = bounds(cx, "native-slider-thumb");
    assert_on_pixel(centre(start).x, at(0.2), "the start thumb at 20");
    assert_on_pixel(centre(end).x, at(0.8), "the end thumb at 80");
    let fill = bounds(cx, "native-slider-fill");
    assert_on_pixel(fill.right(), at(0.2), "the fill from the start thumb");
    assert_on_pixel(fill.left(), at(0.8), "to the end thumb");

    let value = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).value());
    cx.simulate_click(point(at(0.05), centre(root).y), Modifiers::default());
    assert_eq!(value(cx), SliderValue::Range(5., 80.), "the start moved");
    redraw(cx);
    let start = bounds(cx, "native-slider-start-thumb");
    assert_on_pixel(centre(start).x, at(0.05), "the start thumb follows");

    focus_next(cx);
    cx.simulate_keystrokes("left");
    assert_eq!(value(cx), SliderValue::Range(5., 81.), "Left steps up");
    cx.simulate_keystrokes("right right");
    assert_eq!(value(cx), SliderValue::Range(5., 79.), "Right steps down");
    cx.simulate_keystrokes("up");
    assert_eq!(value(cx), SliderValue::Range(5., 80.), "Up steps up");
    cx.simulate_keystrokes("down");
    assert_eq!(value(cx), SliderValue::Range(5., 79.), "Down steps down");
}

/// T6 (b): right to left, the switch is laid out from the right, as
/// gpui-component's (gpui-component 0.10.0 switch.rs, `label_side`,
/// `inset_s`): the thumb where its left-to-right test has it, mirrored, off
/// flush with the track's right end and on with its left, and the label
/// the stated `switch.label_gap`, else `LABEL_GAP`, to the track's left.
#[gpui::test]
fn right_to_left_the_switch_runs_from_the_right(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    for checked in [false, true] {
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |_, _| {
                Switch::new("s")
                    .label("On")
                    .checked(checked)
                    .into_any_element()
            }),
        );
        let track = bounds(cx, "native-switch-track");
        let thumb = bounds(cx, "native-switch-thumb");
        if checked {
            assert_eq!(thumb.left(), track.left(), "on: flush with the left end");
        } else {
            assert_eq!(
                thumb.right(),
                track.right(),
                "off: flush with the right end"
            );
        }
        let Some(look) = mapped(
            SwitchLook::of(
                &preset_resolved(Preset::KdeBreeze, &ThemeContext::light()),
                checked,
                false,
            ),
            "kde-breeze",
        ) else {
            return;
        };
        let stated = look.label_gap;
        let gap = stated.unwrap_or_else(|| {
            cx.update(|window, _| super::switch::LABEL_GAP.to_pixels(window.rem_size()))
        });
        let label = bounds(cx, "native-switch-label");
        assert_eq!(
            track.left() - label.right(),
            gap,
            "checked {checked}: the label switch.label_gap, else LABEL_GAP, to the track's left"
        );
    }
}

/// T6 (b): right to left, the fill runs from the bar's right end, as
/// gpui-component's (gpui-component 0.10.0 progress/progress.rs, `inset_s`):
/// a value's fill as wide as the value from it, and a loading fill sweeping
/// from it, its start held at the right end over the first half turn
/// (`loading_span`).
#[gpui::test]
fn right_to_left_the_progress_bar_fills_from_the_right(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    {
        let value = 40.;
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |_, _| ProgressBar::new("p").value(value).into_any_element()),
        );
        let bar = bounds(cx, "native-progress");
        let fill = bounds(cx, "native-progress-fill");
        assert_eq!(fill.right(), bar.right(), "from the right end");
        assert_eq!(
            fill.size.width,
            bar.size.width * (value / 100.),
            "as wide as the value"
        );
    }
    let (cx, _) = loading_window(cx);
    let bar = bounds(cx, "native-progress");
    fill_after(cx, 0);
    let mut grown = false;
    for _ in 0..10 {
        let fill = fill_after(cx, 20);
        assert_eq!(
            fill.right(),
            bar.right(),
            "the sweep starts at the right end"
        );
        grown |= fill.left() < bar.right();
    }
    assert!(grown, "the fill grows leftward");
}

// ---------------------------------------------------------------------------
// gpui-component's own band under the connector's `Root` plugin (D4)
// ---------------------------------------------------------------------------

/// gpui-component's focus band: `FOCUS_RING_WIDTH` outside a focused
/// control, in `ring` with its alpha set to `FOCUS_RING_OPACITY`
/// (gpui-component 0.10.0 `src/styled.rs:11-12`).
#[cfg(feature = "gpui-fast")]
const UPSTREAM_BAND_WIDTH: f32 = 3.;
#[cfg(feature = "gpui-fast")]
const UPSTREAM_BAND_ALPHA: f32 = 0.5;

/// An upstream `Input`, `Button` and `Switch`, one under another; the view
/// calls nothing of the connector's but the button's geometry.
struct UpstreamControls {
    input: Entity<gpui_component::input::InputState>,
    button: gpui::FocusHandle,
}

impl Render for UpstreamControls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use crate::geometry;
        use gpui_component::StyledExt as _;
        let built = installed_next(cx).and_then(|r| {
            Some((
                mapped(geometry::button(&r), "button")?,
                mapped(geometry::button_label(&r), "button_label")?,
            ))
        });
        let Some((mut frame, label)) = built else {
            return div().into_any_element();
        };
        // The button's margin (`button.body`'s) laid round the box the band
        // is read by, which is then the button's frame.
        let mut boxed = div();
        boxed.style().margin = std::mem::take(&mut frame.margin);
        let button = gpui_component::button::Button::new("band-button")
            .track_focus(&self.button)
            .refine_style(&frame)
            .child(div().refine_style(&label).child("Apply"));
        div()
            .size_full()
            .p(px(40.))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(40.))
            .child(
                div()
                    .debug_selector(|| "band-field".into())
                    .w(px(160.))
                    .child(gpui_component::input::Input::new(&self.input)),
            )
            .child(boxed.child(div().debug_selector(|| "band-button".into()).child(button)))
            .child(
                div()
                    .debug_selector(|| "band-switch".into())
                    .child(gpui_component::switch::Switch::new("band-switch").checked(false)),
            )
            .into_any_element()
    }
}

/// A window of [`UpstreamControls`] inside gpui-component's `Root`, made
/// when this is called, and the field's and the button's focus handles.
struct BandWindow {
    window: gpui::AnyWindowHandle,
    field: gpui::FocusHandle,
    button: gpui::FocusHandle,
}

fn band_window(cx: &mut TestAppContext) -> Option<BandWindow> {
    let button = cx.update(|cx| cx.focus_handle());
    let b = button.clone();
    let field = Rc::new(RefCell::new(None));
    let f = field.clone();
    let handle = cx.add_window(move |window, cx| {
        let input = cx.new(|cx| gpui_component::input::InputState::new(window, cx));
        *f.borrow_mut() = Some(gpui::Focusable::focus_handle(input.read(cx), cx));
        let view = cx.new(|_| UpstreamControls { input, button: b });
        gpui_component::Root::new(view, window, cx)
    });
    let field = field.borrow_mut().take()?;
    Some(BandWindow {
        window: handle.into(),
        field,
        button,
    })
}

/// `preset`'s light 0.8.0 theme installed through `crate::apply`, as an
/// application installs it.
fn apply_light(cx: &mut TestAppContext, preset: Preset) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let r = preset_resolved(preset, &ThemeContext::light());
        assert_eq!(crate::apply(&r, cx), Ok(()), "{preset:?}");
    });
}

/// macos-tahoe light installed without its `focus_ring.trigger`, which says
/// keyboard only as every preset's but ios-13's (macos-rows.md F2F-2.1): a
/// theme with a ring that does not say when it shows.
fn apply_triggerless(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut r = preset_resolved(Preset::MacosTahoe, &ThemeContext::light());
        r.focus_ring.trigger = None;
        assert_eq!(crate::apply(&r, cx), Ok(()));
    });
}

/// The 0.8.0 theme `crate::apply` installed for the styled theme's mode, if
/// any.
fn installed_next(cx: &gpui::App) -> Option<native_theme::ResolvedTheme> {
    use crate::ActiveNativeTheme as _;
    cx.native_theme().and_then(|nt| nt.resolved(cx)).cloned()
}

fn activate(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
}

fn band_flag(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| gpui_component::Theme::global(cx).focus_ring)
}

/// The bounds, in logical pixels, of every quad the last frame painted as
/// gpui-component's band: bordered `UPSTREAM_BAND_WIDTH` on every side in
/// `ring` with its alpha set to `UPSTREAM_BAND_ALPHA`.
#[cfg(feature = "gpui-fast")]
fn painted_bands(cx: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    use gpui_component::ActiveTheme as _;
    cx.update(|window, cx| {
        let scale = window.scale_factor();
        let rgba8 = |colour: gpui::Hsla| {
            let rgba = gpui::Rgba::from(colour);
            let channel = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
            [
                channel(rgba.r),
                channel(rgba.g),
                channel(rgba.b),
                channel(rgba.a),
            ]
        };
        let band = rgba8(cx.theme().ring.alpha(UPSTREAM_BAND_ALPHA));
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                let w = &q.border_widths;
                [w.top, w.right, w.bottom, w.left]
                    .iter()
                    .all(|w| near(w.0 / scale, UPSTREAM_BAND_WIDTH))
                    && rgba8(q.border_color) == band
            })
            .map(|q| Bounds {
                origin: point(
                    px(q.bounds.origin.x.0 / scale),
                    px(q.bounds.origin.y.0 / scale),
                ),
                size: gpui::size(
                    px(q.bounds.size.width.0 / scale),
                    px(q.bounds.size.height.0 / scale),
                ),
            })
            .collect()
    })
}

/// After `step`: `Theme::focus_ring` is `on`, and the last frame painted
/// the band as [`assert_painted_band`] says.
fn assert_band(cx: &mut VisualTestContext, on: bool, round: Option<&'static str>, step: &str) {
    assert_eq!(band_flag(cx), on, "{step}: Theme::focus_ring");
    assert_painted_band(cx, round, step);
}

/// On GPUI Fast, whose scene holds the painted quads: the last frame painted
/// the band round the control `round` names and nowhere else, or none where
/// `round` is `None`.
fn assert_painted_band(cx: &mut VisualTestContext, round: Option<&'static str>, step: &str) {
    #[cfg(feature = "gpui-fast")]
    {
        let bands = painted_bands(cx);
        match round {
            None => assert!(bands.is_empty(), "{step}: a band: {bands:?}"),
            Some(selector) => {
                let want = bounds(cx, selector).dilate(px(UPSTREAM_BAND_WIDTH));
                let edges = |b: &Bounds<Pixels>| {
                    [b.origin.x, b.origin.y, b.size.width, b.size.height].map(f32::from)
                };
                let at = |b: &Bounds<Pixels>| {
                    edges(b)
                        .iter()
                        .zip(edges(&want))
                        .all(|(got, want)| near(*got, want))
                };
                assert!(
                    !bands.is_empty() && bands.iter().all(at),
                    "{step}: the band round {selector} ({want:?}): {bands:?}"
                );
            }
        }
    }
    #[cfg(not(feature = "gpui-fast"))]
    let _ = (cx, round, step);
}

fn focused_is(cx: &mut VisualTestContext, handle: &gpui::FocusHandle) -> bool {
    cx.update(|window, cx| window.focused(cx).as_ref() == Some(handle))
}

/// Tab and Shift+Tab, alone and with the secondary modifier, bound to
/// `action` where the focus is in `context`, as the keymap loads a key: it
/// reads `secondary` for the host, which `KeyBinding::new` does not know.
fn bind_tabs(cx: &mut gpui::App, action: &dyn gpui::Action, context: &str) {
    let context = gpui::KeyBindingContextPredicate::parse(context)
        .ok()
        .map(Rc::new);
    assert!(context.is_some(), "the context is read");
    let keys = ["tab", "shift-tab", "secondary-tab", "secondary-shift-tab"];
    let load = |keys| {
        let (action, context) = (action.boxed_clone(), context.clone());
        gpui::KeyBinding::load(keys, action, context, false, None, cx).ok()
    };
    let bindings: Vec<_> = keys.into_iter().filter_map(load).collect();
    assert_eq!(bindings.len(), 4, "the keys are read");
    cx.bind_keys(bindings);
}

/// The pointer moved onto the centre of `selector` and its left button
/// pressed there.
fn press(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Point<Pixels> {
    let at = centre(bounds(cx, selector));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
    at
}

fn release(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
}

fn click_on(cx: &mut VisualTestContext, selector: &'static str) {
    let at = press(cx, selector);
    release(cx, at);
}

/// D4, decision 18: under kde-breeze, which says keyboard only, the plugin
/// `apply` registers on gpui-base's `Root` turns gpui-component's band on
/// for a focus that followed a key and off for a click's, in a `Root` made
/// after `apply` whose view calls nothing; gpui-component's `Root` binds Tab
/// and Shift+Tab (gpui-base 0.10.0 `src/root.rs:44-45`). The plugin still
/// decides for the text field, which gpui-component bands on any focus; since
/// 0.13.0 its button and switch show their band only while the last input was
/// the keyboard, so a pointer move takes it off them, not off the field. Under a theme
/// that states no trigger ([`apply_triggerless`]) the plugin writes nothing: the band
/// stays as `apply` set it, or as the application wrote it after.
#[gpui::test]
fn upstreams_band_shows_after_a_key_only_where_the_theme_says_so(cx: &mut TestAppContext) {
    apply_light(cx, Preset::KdeBreeze);
    let opened = band_window(cx);
    assert!(opened.is_some(), "the field has a focus handle");
    let Some(w) = opened else {
        return;
    };
    let cx = &mut VisualTestContext::from_window(w.window, cx);
    activate(cx);
    assert_band(cx, false, None, "start");

    let at = press(cx, "band-field");
    assert_band(cx, false, None, "the mouse-down into the field");
    release(cx, at);
    assert!(focused_is(cx, &w.field), "the click focused the field");
    assert_band(cx, false, None, "a click into the field");

    cx.simulate_keystrokes("tab");
    assert!(focused_is(cx, &w.button), "Tab focused the button");
    assert_band(cx, true, Some("band-button"), "Tab");

    cx.simulate_keystrokes("tab");
    assert!(
        !focused_is(cx, &w.field) && !focused_is(cx, &w.button),
        "Tab moved the focus on to the switch"
    );
    assert_band(cx, true, Some("band-switch"), "Tab to the switch");

    // Upstream's rule for a switch: its focus look shows only while the last
    // input was the keyboard (gpui-component 0.13.0 `src/styled.rs:255-257`,
    // `is_focus_visible`), so a pointer move takes the band off it while the
    // flag stays on.
    let over_button = centre(bounds(cx, "band-button"));
    cx.simulate_mouse_move(over_button, None, Modifiers::default());
    assert_band(cx, true, None, "a mouse move with the switch focused");

    click_on(cx, "band-field");
    assert_band(cx, false, None, "a click into the field again");

    cx.simulate_keystrokes("tab");
    assert_band(cx, true, Some("band-button"), "Tab from the field");
    click_on(cx, "band-switch");
    assert_band(cx, false, None, "a click on the switch");

    cx.simulate_keystrokes("shift-tab");
    assert!(focused_is(cx, &w.button), "Shift+Tab focused the button");
    assert_band(cx, true, Some("band-button"), "Shift+Tab");

    cx.simulate_keystrokes("shift-tab");
    assert!(focused_is(cx, &w.field), "Shift+Tab focused the field");
    assert_band(cx, true, Some("band-field"), "Shift+Tab to the field");
    cx.simulate_mouse_move(over_button, None, Modifiers::default());
    assert_band(
        cx,
        true,
        Some("band-field"),
        "a mouse move with the field focused",
    );

    apply_triggerless(cx);
    let opened = band_window(cx);
    assert!(opened.is_some(), "the field has a focus handle");
    let Some(w) = opened else {
        return;
    };
    let cx = &mut VisualTestContext::from_window(w.window, cx);
    activate(cx);
    assert_band(cx, true, None, "no trigger: start");
    click_on(cx, "band-field");
    assert_band(
        cx,
        true,
        Some("band-field"),
        "no trigger: a click into the field",
    );
    cx.simulate_keystrokes("tab");
    assert_band(cx, true, Some("band-button"), "no trigger: Tab");

    apply_triggerless(cx);
    cx.update(|_, cx| gpui_component::Theme::global_mut(cx).focus_ring = false);
    let opened = band_window(cx);
    assert!(opened.is_some(), "the field has a focus handle");
    let Some(w) = opened else {
        return;
    };
    let cx = &mut VisualTestContext::from_window(w.window, cx);
    activate(cx);
    cx.simulate_keystrokes("tab");
    assert_band(
        cx,
        false,
        None,
        "no trigger, the band written off after apply: Tab",
    );
}

/// K949, K1009, K1010: under kde-breeze, whose trigger is keyboard only, a
/// window made inactive keeps the band a Tab put round the button; made
/// active again, it gives the focus back as no key's, so the plugin turns
/// gpui-component's band off while the button keeps the focus, until a key
/// moves the focus. Under a theme that states no trigger ([`apply_triggerless`])
/// the plugin writes nothing and the band stays as `apply` set it.
#[gpui::test]
fn a_window_made_active_again_takes_upstreams_band_off(cx: &mut TestAppContext) {
    apply_light(cx, Preset::KdeBreeze);
    let opened = band_window(cx);
    assert!(opened.is_some(), "the field has a focus handle");
    let Some(w) = opened else {
        return;
    };
    let cx = &mut VisualTestContext::from_window(w.window, cx);
    activate(cx);
    click_on(cx, "band-field");
    cx.simulate_keystrokes("tab");
    assert!(focused_is(cx, &w.button), "Tab focused the button");
    assert_band(cx, true, Some("band-button"), "Tab");
    cx.deactivate_window();
    redraw(cx);
    assert!(band_flag(cx), "the window made inactive: Theme::focus_ring");
    activate(cx);
    redraw(cx);
    assert!(focused_is(cx, &w.button), "the focus given back");
    assert_band(cx, false, None, "the window made active again");
    cx.simulate_keystrokes("shift-tab");
    assert!(focused_is(cx, &w.field), "Shift+Tab focused the field");
    assert_band(cx, true, Some("band-field"), "Shift+Tab after it");

    apply_triggerless(cx);
    let opened = band_window(cx);
    assert!(opened.is_some(), "the field has a focus handle");
    let Some(w) = opened else {
        return;
    };
    let cx = &mut VisualTestContext::from_window(w.window, cx);
    activate(cx);
    cx.simulate_keystrokes("tab");
    assert!(band_flag(cx), "no trigger: Tab");
    cx.deactivate_window();
    activate(cx);
    redraw(cx);
    assert!(band_flag(cx), "no trigger: the window made active again");
}

/// Decision 18: each window's `Root` sets `Theme::focus_ring` for its own
/// window when it renders, so two windows under kde-breeze paint each its
/// own answer. The flag, which is the window's whose `Root` rendered last, is
/// asserted only right after a window's own render, never between the two.
#[gpui::test]
fn each_windows_root_sets_the_band_for_its_window(cx: &mut TestAppContext) {
    apply_light(cx, Preset::KdeBreeze);
    let (one, two) = (band_window(cx), band_window(cx));
    assert!(
        one.is_some() && two.is_some(),
        "the fields have focus handles"
    );
    let (Some(one), Some(two)) = (one, two) else {
        return;
    };
    let mut v1 = VisualTestContext::from_window(one.window, cx);
    let mut v2 = VisualTestContext::from_window(two.window, cx);

    activate(&mut v1);
    click_on(&mut v1, "band-field");
    v1.simulate_keystrokes("tab");
    assert!(
        focused_is(&mut v1, &one.button),
        "window 1: Tab focused the button"
    );
    assert_band(
        &mut v1,
        true,
        Some("band-button"),
        "window 1: a click, then Tab",
    );

    activate(&mut v2);
    click_on(&mut v2, "band-field");
    assert!(
        focused_is(&mut v2, &two.field),
        "window 2: the click focused the field"
    );
    assert_band(&mut v2, false, None, "window 2: a click into the field");

    redraw(&mut v1);
    assert!(
        band_flag(&mut v1),
        "window 1 drawn again: Theme::focus_ring"
    );
    assert_painted_band(&mut v1, Some("band-button"), "window 1 drawn again");
    redraw(&mut v2);
    assert!(
        !band_flag(&mut v2),
        "window 2 drawn again: Theme::focus_ring"
    );
    assert_painted_band(&mut v2, None, "window 2 drawn again");
}

// ---------------------------------------------------------------------------
// The bordered button against the Default one
// ---------------------------------------------------------------------------

/// A colour as 8-bit sRGBA channels: the precision a frame is drawn in.
fn rgba8(colour: gpui::Hsla) -> [u8; 4] {
    let rgba = gpui::Rgba::from(colour);
    let channel = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    [
        channel(rgba.r),
        channel(rgba.g),
        channel(rgba.b),
        channel(rgba.a),
    ]
}

/// `line` laid over the opaque `fill` in 8 bits a channel, each channel
/// (line × a + fill × (255 − a) + 127) / 255, a the line's alpha in 8 bits:
/// the colour as `0xRRGGBB`.
fn laid_over(line: gpui::Hsla, fill: gpui::Hsla) -> u32 {
    let [lr, lg, lb, a] = rgba8(line).map(u32::from);
    let [fr, fg, fb] = rgb8(fill).map(u32::from);
    let channel = |l: u32, f: u32| (l * a + f * (255 - a) + 127) / 255;
    (channel(lr, fr) << 16) | (channel(lg, fg) << 8) | channel(lb, fb)
}

fn hex(c: [u8; 4]) -> String {
    format!("#{:02x}{:02x}{:02x}{:02x}", c[0], c[1], c[2], c[3])
}

/// What one quad paints, its bounds relative to the button's origin.
#[derive(Clone)]
struct QuadLook {
    at: [f32; 4],
    fill: String,
    raw_fill: Option<gpui::Hsla>,
    border: [u8; 4],
    raw_border: gpui::Hsla,
    widths: [f32; 4],
    radii: [f32; 4],
}

impl QuadLook {
    fn of(q: &gpui::Quad, origin: gpui::Point<gpui::ScaledPixels>) -> Self {
        let raw_fill = q.background.as_solid();
        Self {
            at: [
                q.bounds.origin.x.0 - origin.x.0,
                q.bounds.origin.y.0 - origin.y.0,
                q.bounds.size.width.0,
                q.bounds.size.height.0,
            ],
            fill: raw_fill.map_or_else(|| format!("{:?}", q.background), |f| hex(rgba8(f))),
            raw_fill,
            border: rgba8(q.border_color),
            raw_border: q.border_color,
            widths: [
                q.border_widths.top.0,
                q.border_widths.right.0,
                q.border_widths.bottom.0,
                q.border_widths.left.0,
            ],
            radii: [
                q.corner_radii.top_left.0,
                q.corner_radii.top_right.0,
                q.corner_radii.bottom_right.0,
                q.corner_radii.bottom_left.0,
            ],
        }
    }

    fn line(&self) -> String {
        format!(
            "at={:?} fill={} border={} widths={:?} radii={:?}",
            self.at,
            self.fill,
            hex(self.border),
            self.widths,
            self.radii
        )
    }
}

/// The quads of the last frame whose bounds are the button's, and those
/// inside its bounds grown by 12 px (a focus band, a focus line), each in
/// paint order.
type ButtonQuads = (Vec<QuadLook>, Vec<QuadLook>);

fn button_quads(cx: &mut VisualTestContext, selector: &'static str) -> ButtonQuads {
    let b = bounds(cx, selector);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let b = b.scale(scale);
        let pad = 12. * scale;
        let mut quads = scene_quads(window);
        quads.sort_by_key(|q| q.order);
        let (mut own, mut near) = (Vec::new(), Vec::new());
        for q in &quads {
            let look = QuadLook::of(q, b.origin);
            let inside = q.bounds.origin.x.0 >= b.origin.x.0 - pad
                && q.bounds.origin.y.0 >= b.origin.y.0 - pad
                && q.bounds.origin.x.0 + q.bounds.size.width.0
                    <= b.origin.x.0 + b.size.width.0 + pad
                && q.bounds.origin.y.0 + q.bounds.size.height.0
                    <= b.origin.y.0 + b.size.height.0 + pad;
            if q.bounds == b {
                own.push(look);
            } else if inside {
                near.push(look);
            }
        }
        (own, near)
    })
}

/// The button under `selector` hovered, then pressed, each frame read
/// before the pointer moves on; the pointer is left away from both.
fn hover_and_press(
    cx: &mut VisualTestContext,
    selector: &'static str,
    away: gpui::Point<Pixels>,
) -> (ButtonQuads, ButtonQuads) {
    let at = centre(bounds(cx, selector));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    redraw(cx);
    let hovered = button_quads(cx, selector);
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    let pressed = button_quads(cx, selector);
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(away, None, Modifiers::default());
    redraw(cx);
    (hovered, pressed)
}

/// `handle` given the focus by `focus_next`, at most four steps; whether it
/// took it.
fn focus_next_to(cx: &mut VisualTestContext, handle: &gpui::FocusHandle) -> bool {
    for _ in 0..4 {
        if cx.update(|window, _| handle.is_focused(window)) {
            return true;
        }
        focus_next(cx);
    }
    cx.update(|window, _| handle.is_focused(window))
}

/// Whether the quad has a border width above 0.
fn has_border(q: &QuadLook) -> bool {
    q.widths.iter().any(|w| *w > 0.)
}

/// Whether the quad's fill is its own border colour at alpha 0, as gpui
/// paints a border (gpui-pre 0.3.12 src/style.rs:746-756).
fn carries_border(q: &QuadLook) -> bool {
    q.fill == hex([q.border[0], q.border[1], q.border[2], 0])
}

/// How the two buttons are built: at rest (hovered, pressed and focused
/// from there), selected or disabled.
#[derive(Clone, Copy)]
enum BuiltAs {
    Rest,
    Selected,
    Disabled,
}

/// The `Default` button and the `bordered_button` one, both reading "Apply"
/// and refined by `geometry::button`, as `built` asks, 40 px apart. Nothing
/// is drawn where no native theme or no hover border is installed.
fn default_and_bordered(built: BuiltAs, handles: (gpui::FocusHandle, gpui::FocusHandle)) -> Build {
    use crate::geometry;
    use gpui_component::button::{Button, ButtonVariants as _};
    use gpui_component::{ActiveTheme as _, Disableable as _, Selectable as _, StyledExt as _};
    Box::new(move |_, cx| {
        let built_from = installed_next(cx).and_then(|r| {
            Some((
                mapped(crate::variants::bordered_button(&r, cx), "bordered_button")??,
                mapped(geometry::button(&r), "button")?,
                mapped(geometry::button_label(&r), "button_label")?,
                mapped(geometry::button_checked(&r), "button_checked")?,
                mapped(geometry::button_disabled(&r), "button_disabled")?,
            ))
        });
        let Some((variant, frame, label_style, checked, disabled)) = built_from else {
            return div().into_any_element();
        };
        let label = || {
            div()
                .min_w_0()
                .whitespace_nowrap()
                .text_ellipsis()
                .refine_style(&label_style)
                .child("Apply")
        };
        let default = Button::new("default")
            .debug_selector(|| "default-button".into())
            .track_focus(&handles.0)
            .refine_style(&frame);
        let bordered = Button::new("bordered")
            .debug_selector(|| "bordered-button".into())
            .track_focus(&handles.1)
            .custom(variant)
            .refine_style(&frame);
        let (default, bordered) = match built {
            BuiltAs::Rest => (default, bordered.bg(cx.theme().button)),
            BuiltAs::Selected => (
                default.selected(true).refine_style(&checked),
                bordered.selected(true).refine_style(&checked),
            ),
            BuiltAs::Disabled => (
                default.disabled(true).refine_style(&disabled),
                bordered
                    .bg(cx.theme().button)
                    .disabled(true)
                    .refine_style(&disabled),
            ),
        };
        div()
            .pt(px(40.))
            .pl(px(20.))
            .flex()
            .flex_col()
            .gap(px(40.))
            .child(default.child(label()).accessibility_label("Apply"))
            .child(bordered.child(label()).accessibility_label("Apply"))
            .into_any_element()
    })
}

/// docs/archive/todo_v0.7.2_kde-focus-ring-and-button-outlines-spec.md, 3F.2 and
/// 3F.3: in every state the `bordered_button` paints what the `Default`
/// button paints, but the hovered and pressed border, which is the theme's
/// `button.body(HOVER).stroke.color` where the `Default` one draws `input`.
#[gpui::test]
fn bordered_button_matches_the_default_button_but_its_hover_border(cx: &mut TestAppContext) {
    use gpui_component::ActiveTheme as _;
    use gpui_component::button::ButtonCustomVariant;
    use native_theme::{ButtonRule, Color, PartPatch, Stroke, ThemePatch, WidgetState};
    let red = Color::rgb(1.0, 0.0, 0.0);
    let away = point(px(500.), px(400.));
    let (default_sel, bordered_sel) = ("default-button", "bordered-button");
    let mut unexpected: Vec<String> = Vec::new();
    let mut expected_seen: Vec<String> = Vec::new();
    let mut vanished: Vec<String> = Vec::new();
    let mut border_fills_checked = 0usize;
    // The third field: whether gpui-component's band is on for any focus
    // (`Theme::focus_ring`); the presets say keyboard only, so outside a `Root`
    // the band stays off; where it is on the theme's trigger is taken away.
    // The fourth field: a stroke stated at rest. macos-tahoe states none, so a
    // hover border of its rest width would not show; it is given a 1 px one.
    let blue = Color::rgb(0.0, 0.0, 1.0);
    for (preset, set, band_on, rest) in [
        (Preset::KdeBreeze, None, false, None),
        (Preset::Windows11, Some(red), false, None),
        (
            Preset::MacosTahoe,
            Some(red),
            true,
            Some(Stroke::uniform(1.0, blue)),
        ),
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let combo = format!("{preset:?} {:?}", ctx.scheme);
            // Each state's (Default, bordered) quads.
            let mut states: Vec<(&str, ButtonQuads, ButtonQuads)> = Vec::new();
            let mut hover = None;
            let mut input = None;
            for built in [BuiltAs::Rest, BuiltAs::Selected, BuiltAs::Disabled] {
                let handles = cx.update(|cx| (cx.focus_handle(), cx.focus_handle()));
                // The rest stroke `rest`, then the hovered body's stroke in
                // `set`, at the width the body is stroked at rest.
                let rest = rest.clone();
                let edit = move |r: &mut native_theme::ResolvedTheme| {
                    if band_on {
                        r.focus_ring.trigger = None;
                    }
                    if let Some(stroke) = rest {
                        r.apply_patch(
                            &ThemePatch::new()
                                .button(ButtonRule::new().body(PartPatch::new().stroke(stroke))),
                        );
                    }
                    let width = crate::stroke_width_of(&r.button.body(WidgetState::NONE));
                    if let (Some(c), Some(width)) = (set, width) {
                        r.apply_patch(
                            &ThemePatch::new().button(
                                ButtonRule::new()
                                    .states(WidgetState::HOVER)
                                    .body(PartPatch::new().stroke(Stroke::uniform(width, c))),
                            ),
                        );
                    }
                };
                let vcx = window_with_resolved(
                    cx,
                    preset,
                    ctx.clone(),
                    edit,
                    default_and_bordered(built, handles.clone()),
                );
                vcx.simulate_mouse_move(away, None, Modifiers::default());
                redraw(vcx);
                let name = match built {
                    BuiltAs::Rest => "rest",
                    BuiltAs::Selected => "selected",
                    BuiltAs::Disabled => "disabled",
                };
                if !matches!(built, BuiltAs::Rest) {
                    let d = button_quads(vcx, default_sel);
                    let b = button_quads(vcx, bordered_sel);
                    states.push((name, d, b));
                    continue;
                }
                let read = vcx.update(|_, cx| {
                    let r = installed_next(cx)?;
                    let theme = cx.theme();
                    let h = crate::builders::hover_border(&r).ok()??;
                    let want = ButtonCustomVariant::new(cx)
                        .color(h)
                        .foreground(theme.button_foreground)
                        .hover(theme.button_hover)
                        .active(theme.button_active)
                        .shadow(false);
                    let label = crate::builders::hover_label(&r);
                    let want = match &label {
                        Ok(Some(label)) => want.hover_foreground(*label),
                        _ => want,
                    };
                    let got = crate::variants::bordered_button(&r, cx).ok().flatten();
                    let other_fg = want.foreground(theme.muted_foreground);
                    let distinct =
                        theme.muted_foreground == theme.button_foreground || got != Some(other_fg);
                    Some((
                        h,
                        theme.input,
                        got == Some(want),
                        distinct,
                        theme.focus_ring,
                        label.err(),
                    ))
                });
                let Some((h, i, text_ok, text_distinct, band, label_unmapped)) = read else {
                    unexpected.push(format!(
                        "{combo}: no native theme or no hover border on the resolved theme"
                    ));
                    continue;
                };
                if let Some(unmapped) = label_unmapped {
                    unexpected.push(format!(
                        "{combo}: the hovered label, button.label(HOVER).color, is stated in a form gpui cannot take: {unmapped:?}"
                    ));
                }
                hover = Some(h);
                input = Some(i);
                if band != band_on {
                    unexpected.push(format!(
                        "{combo}: Theme::focus_ring is {band}, the combination's band is {}",
                        if band_on { "on" } else { "off" }
                    ));
                }
                if !text_ok {
                    unexpected.push(format!(
                        "{combo}: the variant is not color(hover_border).foreground(button_foreground).hover(button_hover).active(button_active).shadow(false), with hover_foreground(button.label(HOVER).color) where a rule states it"
                    ));
                }
                if !text_distinct {
                    unexpected.push(format!(
                        "{combo}: the foreground is not part of the variant's equality"
                    ));
                }
                println!(
                    "{combo} | hover_border_color={} input={} button_foreground: {} | Theme::focus_ring={band}",
                    hex(rgba8(h)),
                    hex(rgba8(i)),
                    if text_ok { "equal" } else { "NOT equal" }
                );
                let d = button_quads(vcx, default_sel);
                let b = button_quads(vcx, bordered_sel);
                states.push(("rest", d, b));

                let (d_hovered, d_pressed) = hover_and_press(vcx, default_sel, away);
                let (b_hovered, b_pressed) = hover_and_press(vcx, bordered_sel, away);
                states.push(("hovered", d_hovered, b_hovered));
                states.push(("pressed", d_pressed, b_pressed));

                let before = vcx.update(|window, cx| window.focused(cx));
                activate_key(vcx, "x");
                let after = vcx.update(|window, cx| window.focused(cx));
                assert!(before == after, "{combo}: the key moved the focus");
                assert!(
                    focus_next_to(vcx, &handles.0),
                    "{combo}: focus_next never reached the Default button"
                );
                redraw(vcx);
                let d_focused = button_quads(vcx, default_sel);
                assert!(
                    focus_next_to(vcx, &handles.1),
                    "{combo}: focus_next never reached the bordered button"
                );
                redraw(vcx);
                let b_focused = button_quads(vcx, bordered_sel);
                states.push(("focused", d_focused, b_focused));
            }
            let hover8 = hover.map(rgba8);
            let input8 = input.map(rgba8);
            for (state, d, b) in &states {
                for (name, (own, near)) in [("default", d), ("bordered", b)] {
                    for (i, q) in own.iter().enumerate() {
                        println!("{combo} | {state:8} | {name:8} | own[{i}]  {}", q.line());
                    }
                    for (i, q) in near.iter().enumerate() {
                        println!("{combo} | {state:8} | {name:8} | near[{i}] {}", q.line());
                    }
                }
                let border_state = matches!(*state, "hovered" | "pressed");
                for (part, dq, bq) in [("own", &d.0, &b.0), ("near", &d.1, &b.1)] {
                    if dq.len() != bq.len() {
                        unexpected.push(format!(
                            "{combo} | {state} | {part}: Default paints {} quads, bordered {}",
                            dq.len(),
                            bq.len()
                        ));
                    }
                    if part == "own" && border_state {
                        let shown = bq
                            .iter()
                            .any(|q| Some(q.border) == hover8 && q.widths.iter().any(|w| *w > 0.));
                        if !shown {
                            unexpected.push(format!(
                                "{combo} | {state} | own: the bordered button does not draw hover_border_color"
                            ));
                        }
                    }
                    // Exception 2: a quad with a border is painted filled with
                    // its own border colour at alpha 0; asserted on every such
                    // quad of both buttons, and its fill is not compared.
                    for (name, quads) in [("Default", dq), ("bordered", bq)] {
                        for (i, q) in quads.iter().enumerate() {
                            if !has_border(q) {
                                continue;
                            }
                            border_fills_checked += 1;
                            if !carries_border(q) {
                                unexpected.push(format!(
                                    "{combo} | {state} | {part}[{i}] {name}: a quad with a border is filled {}, not its border colour {} at alpha 0",
                                    q.fill,
                                    hex(q.border)
                                ));
                            }
                        }
                    }
                    for (i, (x, y)) in dq.iter().zip(bq.iter()).enumerate() {
                        let at = format!("{combo} | {state} | {part}[{i}]");
                        let mut item = |what: &str, dv: String, bv: String| {
                            unexpected.push(format!("{at} {what}: Default {dv}, bordered {bv}"));
                        };
                        if x.at != y.at {
                            item("bounds", format!("{:?}", x.at), format!("{:?}", y.at));
                        }
                        let fill_compared = !(has_border(x) && has_border(y));
                        if fill_compared && x.fill != y.fill {
                            item("fill", x.fill.clone(), y.fill.clone());
                        }
                        if x.widths != y.widths {
                            item(
                                "border widths",
                                format!("{:?}", x.widths),
                                format!("{:?}", y.widths),
                            );
                        }
                        if x.radii != y.radii {
                            item("radii", format!("{:?}", x.radii), format!("{:?}", y.radii));
                        }
                        // Exception 1: hovered and pressed, the border quads'
                        // colour is asserted on both sides.
                        let designed =
                            part == "own" && border_state && has_border(x) && has_border(y);
                        if designed {
                            let default_ok = Some(x.border) == input8;
                            let bordered_ok = Some(y.border) == hover8;
                            if default_ok && bordered_ok {
                                expected_seen.push(format!(
                                    "{at} border: Default {} (input), bordered {} (hover_border_color)",
                                    hex(x.border),
                                    hex(y.border)
                                ));
                            } else {
                                item(
                                    "hover and press border (want Default input, bordered hover_border_color)",
                                    format!(
                                        "{} (input {})",
                                        hex(x.border),
                                        input8.map_or_else(|| "unread".into(), hex)
                                    ),
                                    format!(
                                        "{} (hover_border_color {})",
                                        hex(y.border),
                                        hover8.map_or_else(|| "unread".into(), hex)
                                    ),
                                );
                            }
                        } else if x.border != y.border {
                            item("border colour", hex(x.border), hex(y.border));
                        } else if x.raw_border != y.raw_border {
                            vanished.push(format!(
                                "{at} border: {:?} against {:?}, equal at 8 bits",
                                x.raw_border, y.raw_border
                            ));
                        }
                        if fill_compared && x.fill == y.fill && x.raw_fill != y.raw_fill {
                            vanished.push(format!(
                                "{at} fill: {:?} against {:?}, equal at 8 bits",
                                x.raw_fill, y.raw_fill
                            ));
                        }
                    }
                }
            }
        }
    }
    println!(
        "--- the hover and press border, as designed ({}):",
        expected_seen.len()
    );
    for line in &expected_seen {
        println!("{line}");
    }
    println!(
        "--- differences that vanish at 8 bits ({}):",
        vanished.len()
    );
    for line in &vanished {
        println!("{line}");
    }
    println!("--- other differences ({}):", unexpected.len());
    for line in &unexpected {
        println!("{line}");
    }
    println!(
        "--- quads with a border whose fill was asserted to be their border colour at alpha 0: {border_fills_checked}"
    );
    assert!(
        unexpected.is_empty(),
        "{} differences beyond the hover and press border:\n{}",
        unexpected.len(),
        unexpected.join("\n")
    );
}

/// A dialog's default button as `variants::default_button` says a caller
/// builds it, reading "OK": over `geometry::button`, enabled with
/// `geometry::default_button_rest` and disabled with
/// `geometry::button_disabled` in its place, beside a Default Button built
/// disabled the same way. Nothing is drawn where no native theme is
/// installed or it gives the default button no look of its own.
fn default_button_window(disabled: bool) -> Build {
    use crate::geometry;
    use gpui_component::button::{Button, ButtonVariants as _};
    use gpui_component::{Disableable as _, StyledExt as _};
    Box::new(move |_, cx| {
        let built_from = installed_next(cx).and_then(|r| {
            Some((
                mapped(crate::variants::default_button(&r, cx), "default_button")??,
                mapped(geometry::default_button_rest(&r), "default_button_rest")??,
                mapped(geometry::button(&r), "button")?,
                mapped(geometry::button_label(&r), "button_label")?,
                mapped(geometry::button_disabled(&r), "button_disabled")?,
            ))
        });
        let Some((variant, rest, frame, label_style, disabled_style)) = built_from else {
            return div().into_any_element();
        };
        let label = || {
            div()
                .min_w_0()
                .whitespace_nowrap()
                .text_ellipsis()
                .refine_style(&label_style)
                .child("OK")
        };
        let default = Button::new("dialog-default")
            .debug_selector(|| "dialog-default-button".into())
            .custom(variant)
            .refine_style(&frame);
        let root = div().pt(px(40.)).pl(px(20.)).flex().flex_col().gap(px(40.));
        if disabled {
            let plain = Button::new("plain")
                .debug_selector(|| "plain-button".into())
                .refine_style(&frame)
                .disabled(true)
                .refine_style(&disabled_style);
            let default = default.disabled(true).refine_style(&disabled_style);
            root.child(plain.child(label()).accessibility_label("OK"))
                .child(default.child(label()).accessibility_label("OK"))
                .into_any_element()
        } else {
            root.child(
                default
                    .refine_style(&rest)
                    .child(label())
                    .accessibility_label("OK"),
            )
            .into_any_element()
        }
    })
}

/// docs/archive/todo_v0.7.2_kde-open-items-steps6-7-spec.md, 6.D.4: the default
/// button built from `variants::default_button` and
/// `geometry::default_button_rest` draws Breeze's default button under
/// kde-breeze light and dark. At rest the stated fill and frame; hovered the
/// fill with `button.body(HOVER).stroke.color`; pressed the `button_active`
/// token, `button.body(PRESSED).fill`, with that frame; disabled what a Default
/// Button with `geometry::button_disabled` draws; the label by value. Every
/// compared item must be equal.
#[gpui::test]
fn default_button_matches_breezes_default_button(cx: &mut TestAppContext) {
    use crate::{state_fill_of, state_stroke_color_of, text_color_of};
    use gpui_component::ActiveTheme as _;
    use gpui_component::button::ButtonCustomVariant;
    use native_theme::WidgetState;
    // kde-breeze's default button as the preset states it, (fill, frame,
    // label), and its pressed fill, `button.body(PRESSED).fill`.
    let breeze = [
        (
            ThemeContext::light(),
            [
                [0xd6, 0xec, 0xf8, 0xff],
                [0x87, 0xc0, 0xdd, 0xff],
                [0x23, 0x26, 0x29, 0xff],
            ],
            [0xc3, 0xe5, 0xf6, 0xff],
        ),
        (
            ThemeContext::dark(),
            [
                [0x2d, 0x46, 0x55, 0xff],
                [0x48, 0x82, 0xa1, 0xff],
                [0xfc, 0xfc, 0xfc, 0xff],
            ],
            [0x2f, 0x53, 0x68, 0xff],
        ),
    ];
    let away = point(px(500.), px(400.));
    let (default_sel, plain_sel) = ("dialog-default-button", "plain-button");
    let mut unexpected: Vec<String> = Vec::new();
    for (ctx, look, pressed_fill) in breeze {
        let combo = format!("kde-breeze {:?}", ctx.scheme);
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let b = &r.button;
        let default = b.body(WidgetState::DEFAULT);
        let stated = [
            state_fill_of(&default, "button.body(DEFAULT).fill")
                .ok()
                .flatten(),
            state_stroke_color_of(&default),
            text_color_of(&b.label(WidgetState::DEFAULT)),
        ];
        let [Some(fill), Some(frame), Some(label)] = stated else {
            unexpected.push(format!(
                "{combo}: the preset leaves one of (button.body(DEFAULT).fill, .stroke.color, button.label(DEFAULT).color) unstated: {stated:?}"
            ));
            continue;
        };
        if [fill, frame, label].map(rgba8) != look {
            unexpected.push(format!(
                "{combo}: the preset's (button.body(DEFAULT).fill, .stroke.color, button.label(DEFAULT).color) are {:?}, not Breeze's {look:?}",
                [fill, frame, label].map(rgba8)
            ));
            continue;
        }
        let pressed = state_fill_of(&b.body(WidgetState::PRESSED), "button.body(PRESSED).fill")
            .ok()
            .flatten();
        let Some(pressed) = pressed.filter(|p| rgba8(*p) == pressed_fill) else {
            unexpected.push(format!(
                "{combo}: button.body(PRESSED).fill is {:?}, not Breeze's {pressed_fill:?}",
                pressed.map(rgba8)
            ));
            continue;
        };
        let Some(hover_frame) = state_stroke_color_of(&b.body(WidgetState::HOVER)) else {
            unexpected.push(format!(
                "{combo}: button.body(HOVER).stroke.color is not stated on the resolved theme"
            ));
            continue;
        };

        let vcx = window_with(
            cx,
            Some((Preset::KdeBreeze, ctx.clone())),
            default_button_window(false),
        );
        vcx.simulate_mouse_move(away, None, Modifiers::default());
        redraw(vcx);
        let read = vcx.update(|_, cx| {
            let r = installed_next(cx)?;
            let theme = cx.theme();
            let want = ButtonCustomVariant::new(cx)
                .color(hover_frame)
                .foreground(label)
                .hover(fill)
                .active(theme.button_active)
                .shadow(false);
            let got = crate::variants::default_button(&r, cx).ok().flatten();
            let other = want.foreground(theme.muted_foreground);
            Some((
                theme.button_active,
                got == Some(want),
                theme.muted_foreground == label || got != Some(other),
            ))
        });
        let Some((active, variant_ok, label_distinct)) = read else {
            unexpected.push(format!("{combo}: no native theme installed"));
            continue;
        };
        println!(
            "{combo} | fill={} frame={} label={} | hover_border_color={} | button_active={}",
            hex(rgba8(fill)),
            hex(rgba8(frame)),
            hex(rgba8(label)),
            hex(rgba8(hover_frame)),
            hex(rgba8(active))
        );
        if active != pressed {
            unexpected.push(format!(
                "{combo}: the button_active token is {}, not button.body(PRESSED).fill {}",
                hex(rgba8(active)),
                hex(rgba8(pressed))
            ));
        }
        if !variant_ok {
            unexpected.push(format!(
                "{combo}: the variant is not color(button.body(HOVER).stroke.color).foreground(button.label(DEFAULT).color).hover(button.body(DEFAULT).fill).active(button_active).shadow(false)"
            ));
        }
        if !label_distinct {
            unexpected.push(format!(
                "{combo}: the foreground is not part of the variant's equality"
            ));
        }
        let rest = button_quads(vcx, default_sel);
        let (hovered, pressed) = hover_and_press(vcx, default_sel, away);
        for (state, quads, want_fill, want_frame) in [
            ("rest", &rest, fill, frame),
            ("hovered", &hovered, fill, hover_frame),
            ("pressed", &pressed, active, hover_frame),
        ] {
            let (own, near) = quads;
            for (i, q) in own.iter().enumerate() {
                println!("{combo} | {state:8} | own[{i}]  {}", q.line());
            }
            for (i, q) in near.iter().enumerate() {
                println!("{combo} | {state:8} | near[{i}] {}", q.line());
            }
            let (want_fill, want_frame) = (hex(rgba8(want_fill)), hex(rgba8(want_frame)));
            if !own.iter().any(|q| !has_border(q)) {
                unexpected.push(format!(
                    "{combo} | {state} | fill: expected {want_fill}, found no quad without a border"
                ));
            }
            if !own.iter().any(has_border) {
                unexpected.push(format!(
                    "{combo} | {state} | border: expected {want_frame}, found no quad with a border"
                ));
            }
            for (i, q) in own.iter().enumerate() {
                if has_border(q) {
                    if hex(q.border) != want_frame {
                        unexpected.push(format!(
                            "{combo} | {state} | own[{i}] border: expected {want_frame}, found {}",
                            hex(q.border)
                        ));
                    }
                    if !carries_border(q) {
                        unexpected.push(format!(
                            "{combo} | {state} | own[{i}] border quad filled {}, not its border colour at alpha 0",
                            q.fill
                        ));
                    }
                } else if q.fill != want_fill {
                    unexpected.push(format!(
                        "{combo} | {state} | own[{i}] fill: expected {want_fill}, found {}",
                        q.fill
                    ));
                }
            }
        }

        let vcx = window_with(
            cx,
            Some((Preset::KdeBreeze, ctx.clone())),
            default_button_window(true),
        );
        vcx.simulate_mouse_move(away, None, Modifiers::default());
        redraw(vcx);
        let plain = button_quads(vcx, plain_sel);
        let default = button_quads(vcx, default_sel);
        for (name, (own, near)) in [("plain", &plain), ("default", &default)] {
            for (i, q) in own.iter().enumerate() {
                println!("{combo} | disabled | {name:7} | own[{i}]  {}", q.line());
            }
            for (i, q) in near.iter().enumerate() {
                println!("{combo} | disabled | {name:7} | near[{i}] {}", q.line());
            }
        }
        if plain.0.is_empty() {
            unexpected.push(format!(
                "{combo} | disabled | the Default Button paints no quad of its own"
            ));
        }
        for (part, pq, dq) in [
            ("own", &plain.0, &default.0),
            ("near", &plain.1, &default.1),
        ] {
            if pq.len() != dq.len() {
                unexpected.push(format!(
                    "{combo} | disabled | {part}: expected {} quads (Default), found {}",
                    pq.len(),
                    dq.len()
                ));
            }
            for (i, (x, y)) in pq.iter().zip(dq.iter()).enumerate() {
                let at = format!("{combo} | disabled | {part}[{i}]");
                let mut item = |what: &str, want: String, found: String| {
                    unexpected.push(format!(
                        "{at} {what}: expected {want} (Default), found {found}"
                    ));
                };
                if x.at != y.at {
                    item("bounds", format!("{:?}", x.at), format!("{:?}", y.at));
                }
                if !(has_border(x) && has_border(y)) && x.fill != y.fill {
                    item("fill", x.fill.clone(), y.fill.clone());
                }
                if x.widths != y.widths {
                    item(
                        "border widths",
                        format!("{:?}", x.widths),
                        format!("{:?}", y.widths),
                    );
                }
                if x.radii != y.radii {
                    item("radii", format!("{:?}", x.radii), format!("{:?}", y.radii));
                }
                if x.border != y.border {
                    item("border colour", hex(x.border), hex(y.border));
                }
            }
        }
    }
    println!("--- differing items ({}):", unexpected.len());
    for line in &unexpected {
        println!("{line}");
    }
    assert!(
        unexpected.is_empty(),
        "{} differing items:\n{}",
        unexpected.len(),
        unexpected.join("\n")
    );
}

/// A child that records `window.text_style().color` when it renders, which is
/// the moment gpui-component's `Icon` reads the colour it paints in where it
/// states none of its own (gpui-component 0.10.0 `icon.rs:260-266`, through
/// `into_svg`'s `self.text_color.unwrap_or(..)`, `:213-214`).
#[derive(IntoElement)]
struct TextColourProbe {
    rendered: Rc<RefCell<Vec<gpui::Hsla>>>,
}

impl gpui::RenderOnce for TextColourProbe {
    fn render(self, window: &mut Window, _: &mut gpui::App) -> impl IntoElement {
        self.rendered.borrow_mut().push(window.text_style().color);
        div().size(px(1.))
    }
}

/// A selected toolbar Button, `edit`, holding `children`, as the showcase's
/// Edit button is built: on `crate::variants::toolbar_button`, refined with
/// `crate::geometry::toolbar_button_rest` and then `toolbar_button_checked`,
/// each of the installed 0.8.0 theme; nothing is drawn without one.
fn checked_toolbar_button(children: impl Fn() -> Vec<AnyElement> + 'static) -> Build {
    use crate::geometry;
    use gpui_component::button::{Button, ButtonVariants as _};
    use gpui_component::{Selectable as _, StyledExt as _};
    Box::new(move |_, cx| {
        let built_from = installed_next(cx).and_then(|r| {
            Some((
                mapped(crate::variants::toolbar_button(&r, cx), "toolbar_button")?,
                mapped(geometry::toolbar_button_rest(&r), "toolbar_button_rest")?,
                mapped(
                    geometry::toolbar_button_checked(&r),
                    "toolbar_button_checked",
                )?,
            ))
        });
        let Some((variant, rest, checked)) = built_from else {
            return div().into_any_element();
        };
        Button::new("edit")
            .debug_selector(|| "checked-edit".into())
            .custom(variant)
            .selected(true)
            .refine_style(&rest)
            .refine_style(&checked)
            .children(children())
            .into_any_element()
    })
}

/// A checked toolbar Button's icon takes the checked text (decision 14 of the
/// steps 4–5 specification): a [`checked_toolbar_button`] holds an `Icon`
/// with no colour of its own and a probe that records the colour at render,
/// the one the icon is painted in (a test cannot read an icon's painted
/// colour: gpui's test API gives quads and underlines only). Under
/// windows-11 light and dark, each recorded colour is the checked label's,
/// `toolbar.button_label(CHECKED).color`, else `button.label(CHECKED).color`.
#[gpui::test]
fn a_checked_toolbar_buttons_icon_takes_the_checked_text(cx: &mut TestAppContext) {
    use crate::{state_text_color_of, text_color_of};
    use gpui_component::{Icon, IconName};
    use native_theme::WidgetState;

    let mut lines = Vec::new();
    let mut wrong = Vec::new();
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let mode = ctx.scheme;
        let r = preset_resolved(Preset::Windows11, &ctx);
        let checked_text = state_text_color_of(&r.toolbar.button_label(WidgetState::CHECKED))
            .or_else(|| state_text_color_of(&r.button.label(WidgetState::CHECKED)));
        assert_ne!(
            checked_text,
            text_color_of(&r.button.label(WidgetState::NONE)),
            "windows-11 {mode:?}: the checked text equals the variant's foreground \
             (button.label(NONE).color), so this case proves nothing"
        );
        let rendered = Rc::new(RefCell::new(Vec::new()));
        let into_render = rendered.clone();
        let build = checked_toolbar_button(move || {
            vec![
                Icon::new(IconName::Copy).into_any_element(),
                TextColourProbe {
                    rendered: into_render.clone(),
                }
                .into_any_element(),
            ]
        });
        let _ = window_with(cx, Some((Preset::Windows11, ctx)), build);
        let recorded = rendered.borrow().last().copied();
        let line = format!(
            "windows-11 {mode:?}: recorded {recorded:?}; checked text {checked_text:?}; renders {}",
            rendered.borrow().len()
        );
        if checked_text.is_none() || recorded != checked_text {
            wrong.push(line.clone());
        }
        lines.push(line);
    }
    for line in &lines {
        println!("{line}");
    }
    assert!(
        wrong.is_empty(),
        "the icon of a checked toolbar button is not lettered in the checked label's colour:\n{}",
        wrong.join("\n")
    );
}

/// E9: a checked toolbar Button takes the checked pen, a
/// [`checked_toolbar_button`] holding an `Icon`, under kde-breeze light and
/// dark: the box over the Button's bounds is edged in
/// `toolbar.button(CHECKED).stroke.color`, #d1d1d2 and #535659, Breeze's
/// 1.001 pen wide (probe FP, K215; `button.body(NONE).stroke.width`, which
/// `toolbar_button_rest` gives the border).
#[gpui::test]
fn a_checked_toolbar_button_takes_the_checked_pen(cx: &mut TestAppContext) {
    use crate::{state_stroke_color_of, stroke_width_of};
    use gpui_component::{Icon, IconName};
    use native_theme::WidgetState;

    for (ctx, pen) in [
        (ThemeContext::light(), [0xd1, 0xd1, 0xd2, 0xff]),
        (ThemeContext::dark(), [0x53, 0x56, 0x59, 0xff]),
    ] {
        let mode = ctx.scheme;
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let checked_pen = state_stroke_color_of(&r.toolbar.button(WidgetState::CHECKED));
        assert_eq!(
            checked_pen.map(rgba8),
            Some(pen),
            "kde-breeze {mode:?}: the checked pen"
        );
        assert_eq!(
            stroke_width_of(&r.button.body(WidgetState::NONE)),
            Some(1.001),
            "kde-breeze {mode:?}: the width"
        );
        let build = checked_toolbar_button(|| vec![Icon::new(IconName::Copy).into_any_element()]);
        let cx = window_with(cx, Some((Preset::KdeBreeze, ctx)), build);
        let button = bounds(cx, "checked-edit");
        let edges: Vec<(gpui::Hsla, f32, f32)> = cx.update(|window, _| {
            let scale = window.scale_factor();
            let at = button.scale(scale);
            scene_quads(window)
                .into_iter()
                .filter(|q| q.bounds == at && q.border_widths.top.0 > 0.)
                .map(|q| {
                    let laid = crate::widgets::frame::snapped_stroke(1.001, scale);
                    (q.border_color, q.border_widths.top.0 / scale, laid)
                })
                .collect()
        });
        assert!(
            !edges.is_empty()
                && edges
                    .iter()
                    .all(|&(colour, width, laid)| Some(colour) == checked_pen && width == laid),
            "kde-breeze {mode:?}: the checked button's edges {edges:?} are not the checked pen, 1.001 wide as gpui lays it"
        );
    }
}

// ---------------------------------------------------------------------------
// A 0.8.0 theme installed through `crate::apply`
// ---------------------------------------------------------------------------

/// A window drawing `build` under `preset`'s 0.8.0 theme for `ctx`, installed
/// through `crate::apply`.
fn window_with_next<'a>(
    cx: &'a mut TestAppContext,
    preset: native_theme::Preset,
    ctx: &native_theme::ThemeContext,
    build: Build,
) -> &'a mut VisualTestContext {
    let r = native_theme::Theme::preset(preset).resolve(ctx);
    window_with_preset_resolved(cx, &r, build)
}

/// The application called `gpui_component::init` itself, which the windows
/// of a test then leave out.
struct Started;

impl gpui::Global for Started {}

/// A window drawing `build` under the 0.8.0 theme `r`, installed through
/// `crate::apply`.
fn window_with_preset_resolved<'a>(
    cx: &'a mut TestAppContext,
    r: &native_theme::ResolvedTheme,
    build: Build,
) -> &'a mut VisualTestContext {
    let applied = cx.update(|cx| {
        if !cx.has_global::<Started>() {
            gpui_component::init(cx);
        }
        crate::apply(r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let (_, cx) = cx.add_window_view(|_, _| Harness { build });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx
}

/// What `Switch::render` draws under a 0.8.0 theme patched to state
/// `switch.label_gap` and `switch.label(NONE).size_px`, each unlike
/// gpui-component's own (`gap_2`, `text_sm`): the row spaces the track and
/// the label by the stated gap, and the label is one line of the stated
/// size, as tall as the line `switch.label(NONE).line_height` states.
#[gpui::test]
fn a_switch_draws_its_stated_label_gap_and_size(cx: &mut TestAppContext) {
    use native_theme::{
        Preset, SwitchPatch, SwitchRule, TextPatch, ThemeContext, ThemePatch, WidgetPatchMap,
    };
    let (gap, size, line) = (13.0, 23.0, 29.0);
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    assert_ne!(r.switch.label_gap, Some(gap));
    r.apply_patch(
        &ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().switch(SwitchPatch::new().label_gap(gap)))
            .switch(SwitchRule::new().label(TextPatch::new().size_px(size).line_height(line))),
    );
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| Switch::new("s").label("On").into_any_element()),
    );
    let track = bounds(cx, "native-switch-track");
    let label = bounds(cx, "native-switch-label");
    assert_eq!(
        label.origin.x - (track.origin.x + track.size.width),
        px(gap),
        "the row's gap"
    );
    let (sm, default_gap, scale) = cx.update(|window, _| {
        (
            gpui::rems(0.875).to_pixels(window.rem_size()),
            super::switch::LABEL_GAP.to_pixels(window.rem_size()),
            window.scale_factor(),
        )
    });
    // The layout rounds each box to whole device pixels.
    assert_eq!(
        label.size.height,
        px((line * scale).round() / scale),
        "one line, the stated line"
    );
    assert_ne!(px(size), sm, "unlike text_sm");
    assert_ne!(px(gap), default_gap, "unlike gap_2");
}

/// The switch's label lies on the side `switch.label_side` states: before
/// the track where leading, after it where trailing, and after it, as
/// gpui-component's, where the theme states none; `switch.label_gap` apart.
#[gpui::test]
fn a_switch_lays_its_label_on_the_side_the_theme_states(cx: &mut TestAppContext) {
    use native_theme::{LabelSide, Preset, ThemeContext};
    for side in [Some(LabelSide::Leading), Some(LabelSide::Trailing), None] {
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        r.switch.label_side = side;
        let gap = px(r.switch.label_gap.unwrap_or_default());
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(|_, _| Switch::new("s").label("On").into_any_element()),
        );
        let track = bounds(cx, "native-switch-track");
        let label = bounds(cx, "native-switch-label");
        if side == Some(LabelSide::Leading) {
            assert_eq!(
                track.left() - label.right(),
                gap,
                "{side:?}: before the track"
            );
        } else {
            assert_eq!(
                label.left() - track.right(),
                gap,
                "{side:?}: after the track"
            );
        }
    }
}

/// Right to left, `switch.label_side`'s leading and trailing are the reading
/// direction's, as gpui-component's switch flips its label side
/// (gpui-component 0.10.0 switch.rs:254): a leading label lies right of the
/// track, a trailing one, and one where the theme states none, left of it,
/// `switch.label_gap` apart.
#[gpui::test]
fn right_to_left_a_switch_lays_its_label_on_the_reading_sides(cx: &mut TestAppContext) {
    use native_theme::{LabelSide, Preset, ThemeContext};
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    for side in [Some(LabelSide::Leading), Some(LabelSide::Trailing), None] {
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        r.switch.label_side = side;
        let gap = px(r.switch.label_gap.unwrap_or_default());
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(|_, _| Switch::new("s").label("On").into_any_element()),
        );
        let track = bounds(cx, "native-switch-track");
        let label = bounds(cx, "native-switch-label");
        if side == Some(LabelSide::Leading) {
            assert_eq!(
                label.left() - track.right(),
                gap,
                "{side:?}: right of the track"
            );
        } else {
            assert_eq!(
                track.left() - label.right(),
                gap,
                "{side:?}: left of the track"
            );
        }
    }
}

/// A switch laid out wider than its content puts the width left over between
/// its label and its track where `switch.label_gap_stretches` is true, the
/// two at the row's ends; where it is false or unstated, the two stay
/// together at `switch.label_gap` at the row's start.
#[gpui::test]
fn a_wide_switch_stretches_its_gap_only_where_the_theme_says(cx: &mut TestAppContext) {
    use native_theme::{Preset, ThemeContext};
    for stretches in [Some(true), Some(false), None] {
        let mut r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        r.switch.label_gap_stretches = stretches;
        let gap = px(r.switch.label_gap.unwrap_or_default());
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(|_, _| Switch::new("s").label("On").w(px(180.)).into_any_element()),
        );
        let row = bounds(cx, "native-switch-row");
        let track = bounds(cx, "native-switch-track");
        let label = bounds(cx, "native-switch-label");
        assert_eq!(row.size.width, px(180.), "{stretches:?}: the row's width");
        assert_eq!(
            track.left(),
            row.left(),
            "{stretches:?}: the track at the start"
        );
        if stretches == Some(true) {
            assert_eq!(label.right(), row.right(), "the label at the row's end");
            assert!(
                label.left() - track.right() > gap,
                "the width left over between"
            );
        } else {
            assert_eq!(label.left() - track.right(), gap, "{stretches:?}: together");
        }
    }
}

/// Under a 0.8.0 theme installed through `crate::apply`, which leaves no 0.7.2
/// theme for `cx.native()`, every theme-drawn control is drawn from the theme,
/// not as gpui-component's own: each lays out the part only its theme-drawn
/// form has, on the presets the connector parity covers, light and dark.
#[gpui::test]
fn every_control_takes_its_look_from_a_next_theme(cx: &mut TestAppContext) {
    use native_theme::{Preset, ThemeContext};
    let state = cx.new(|_| SliderState::new().default_value(30.));
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Windows11] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let s = state.clone();
            let controls: [(&str, &str, Build); 9] = [
                (
                    "separator",
                    "native-separator",
                    Box::new(|_, _| Separator::horizontal().into_any_element()),
                ),
                (
                    "progress bar",
                    "native-progress",
                    Box::new(|_, _| ProgressBar::new("p").value(40.).into_any_element()),
                ),
                (
                    "spinner",
                    "native-spinner",
                    Box::new(|_, _| Spinner::new("s").into_any_element()),
                ),
                (
                    "slider",
                    "native-slider",
                    Box::new(move |_, _| Slider::new(&s).w(px(140.)).into_any_element()),
                ),
                (
                    "switch",
                    "native-switch-row",
                    Box::new(|_, _| Switch::new("w").label("W").into_any_element()),
                ),
                (
                    "checkbox",
                    "native-checkbox-row",
                    Box::new(|_, _| {
                        Checkbox::new("c")
                            .label("C")
                            .checked(true)
                            .into_any_element()
                    }),
                ),
                (
                    "radio",
                    "native-checkbox-row",
                    Box::new(|_, _| Radio::new("r").label("R").checked(true).into_any_element()),
                ),
                (
                    "radio group",
                    "native-checkbox-row",
                    Box::new(|_, _| {
                        RadioGroup::new("g")
                            .children([Radio::new("a").label("A"), Radio::new("b").label("B")])
                            .into_any_element()
                    }),
                ),
                (
                    "tab bar",
                    "native-tab-bar",
                    Box::new(|_, _| {
                        TabBar::new("t")
                            .children([Tab::new("A"), Tab::new("B")])
                            .selected_index(0)
                            .into_any_element()
                    }),
                ),
            ];
            for (name, selector, build) in controls {
                let cx = window_with_next(cx, preset, &ctx, build);
                let next =
                    cx.update(|_, cx| cx.native_theme().and_then(|nt| nt.resolved(cx)).is_some());
                assert!(next, "{preset:?} {:?} {name}: a 0.8.0 theme", ctx.scheme);
                assert!(
                    cx.debug_bounds(selector).is_some(),
                    "{preset:?} {:?} {name}: drawn as gpui-component's own",
                    ctx.scheme
                );
            }
        }
    }
}

/// A focused theme-drawn control draws the 0.8.0 theme's focus ring: adwaita
/// states no trigger, so the check box rings a focus that followed a key
/// press (`OwnTrigger`).
#[gpui::test]
fn a_focused_control_draws_a_next_themes_ring(cx: &mut TestAppContext) {
    let cx = window_with_next(
        cx,
        native_theme::Preset::Adwaita,
        &native_theme::ThemeContext::light(),
        Box::new(|_, _| Checkbox::new("c").label("C").into_any_element()),
    );
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none());
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
    assert!(
        cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
        "no ring once focused"
    );
}

/// FR4's ring of a part's own: 2 px of [`OUTER`], 1 px out from the part's
/// edge, the second ring 1 px of [`INNER`], unlike any preset's global ring.
fn own_ring() -> std::sync::Arc<native_theme::FocusIndicator> {
    use native_theme::{FocusIndicator, FocusKind, Stroke};
    std::sync::Arc::new(FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, OUTER),
        Stroke::uniform(1.0, INNER),
        1.0,
        None,
        None,
    ))
}

/// material-3, which states no part's ring, patched to state `focus` on the
/// check box's indicator, the switch's track and the slider's thumb: `own`
/// for each.
fn with_own_rings(
    own: Option<std::sync::Arc<native_theme::FocusIndicator>>,
) -> native_theme::ResolvedTheme {
    use native_theme::{
        CheckboxRule, PartPatch, Preset, SliderRule, SwitchRule, Theme as NtTheme, ThemeContext,
        ThemePatch,
    };
    let mut r = NtTheme::preset(Preset::Material3).resolve(&ThemeContext::light());
    let focus = || PartPatch::new().focus(own.clone());
    r.apply_patch(
        &ThemePatch::new()
            .checkbox(CheckboxRule::new().indicator(focus()))
            .switch(SwitchRule::new().track(focus()))
            .slider(SliderRule::new().thumb(focus())),
    );
    r
}

/// FR4: where a part states its own focus ring (0.8.0 spec §2, `FocusIndicator`:
/// `PartStyle.focus`), the focused theme-drawn control draws that ring round
/// the part, in place of the global one: the check box's round its
/// indicator, not its row, the switch's round its track, the slider's round
/// its thumb, each in its own stroke's colour, a band of its width outward
/// from the part's edge moved out by its offset, and its second ring inward
/// from that line. A part that states none keeps the global ring: the radio,
/// unpatched, rings its row in `focus_ring`'s colour.
#[gpui::test]
fn a_part_that_states_its_own_ring_draws_it(cx: &mut TestAppContext) {
    let r = with_own_rings(Some(own_ring()));
    let global = FocusRing::of(&r).ok().flatten();
    assert!(global.is_some(), "material-3 states a global ring");
    assert_ne!(
        global.map(|ring| ring.color),
        Some(crate::hsla(OUTER)),
        "the global ring is not the parts' own"
    );
    let state = d4_slider_state(cx);
    let parts = [
        "native-checkbox-indicator",
        "native-switch-track",
        "native-slider-thumb",
    ];
    for ((name, build), part) in d4_controls(&state).into_iter().zip(parts) {
        let cx = window_with_preset_resolved(cx, &r, build);
        a_key_that_moves_no_focus(cx);
        focus_next(cx);
        redraw(cx);
        let edge = bounds(cx, part);
        assert_eq!(
            cx.debug_bounds(FOCUS_RING_SELECTOR),
            Some(edge.dilate(px(3.0))),
            "{name}: the ring 1 px out plus its 2 px width round the {part}"
        );
        assert_eq!(
            cx.debug_bounds(FOCUS_RING_INNER_SELECTOR),
            Some(edge.dilate(px(1.0))),
            "{name}: the second ring inward from the base line"
        );
        let outer = quads_round(cx, edge, 3.0);
        assert!(
            outer.iter().any(|q| q.border_color == crate::hsla(OUTER)),
            "{name}: the part's own stroke colour: {outer:?}"
        );
    }
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| Radio::new("r").label("R").into_any_element()),
    );
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
    let row = cx.debug_bounds("native-checkbox-row");
    assert!(row.is_some(), "the radio's row");
    assert_eq!(
        cx.debug_bounds(FOCUS_RING_SELECTOR),
        row.zip(global)
            .map(|(row, ring)| row.dilate(px(ring.offset + ring.width))),
        "the radio keeps the global ring round its row"
    );
}

/// A mixed check box reads its indicator's focus ring at `INDETERMINATE` where
/// a rule for `INDETERMINATE` states one: material-3, which states no part's
/// ring (adwaita rings the row, gnome-rows.md GN-15), patched to state the
/// indicator's own ring for `INDETERMINATE` alone, the focused mixed box draws
/// it round the indicator, and a focused checked box keeps the global ring
/// round its row.
#[gpui::test]
fn a_mixed_box_draws_the_ring_stated_for_the_indeterminate_state(cx: &mut TestAppContext) {
    use native_theme::{
        CheckboxRule, PartPatch, Preset, Theme as NtTheme, ThemeContext, ThemePatch, WidgetState,
    };
    let mut r = NtTheme::preset(Preset::Material3).resolve(&ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new().checkbox(
            CheckboxRule::new()
                .states(WidgetState::INDETERMINATE)
                .indicator(PartPatch::new().focus(Some(own_ring()))),
        ),
    );
    let global = FocusRing::of(&r).ok().flatten();
    assert!(global.is_some(), "material-3 states a global ring");
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            Checkbox::new("c")
                .label("C")
                .indeterminate(true)
                .into_any_element()
        }),
    );
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
    let edge = bounds(cx, "native-checkbox-indicator");
    assert_eq!(
        cx.debug_bounds(FOCUS_RING_SELECTOR),
        Some(edge.dilate(px(3.0))),
        "mixed: the ring 1 px out plus its 2 px width round the indicator"
    );
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            Checkbox::new("c")
                .label("C")
                .checked(true)
                .into_any_element()
        }),
    );
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
    let row = cx.debug_bounds("native-checkbox-row");
    assert!(row.is_some(), "the check box's row");
    assert_eq!(
        cx.debug_bounds(FOCUS_RING_SELECTOR),
        row.zip(global)
            .map(|(row, ring)| row.dilate(px(ring.offset + ring.width))),
        "checked: the global ring round the row"
    );
}

/// FR4: a part whose rule states `focus` with no indicator draws none where
/// it has the focus; one stated in a form gpui cannot draw is [`Unmapped`]
/// at the part's own home, and none is drawn. Each is focused after a key
/// press, where the fallback trigger alone would draw the ring.
#[gpui::test]
fn a_part_that_states_no_ring_or_one_gpui_cannot_draw_draws_none(cx: &mut TestAppContext) {
    use native_theme::{FocusKind, WidgetState};
    let r = with_own_rings(None);
    let state = d4_slider_state(cx);
    for (name, build) in d4_controls(&state) {
        let cx = window_with_preset_resolved(cx, &r, build);
        a_key_that_moves_no_focus(cx);
        focus_next(cx);
        redraw(cx);
        assert!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
            "{name}: a ring the part states none of"
        );
    }
    let mut fill = (*own_ring()).clone();
    fill.kind = FocusKind::Fill;
    let r = with_own_rings(Some(std::sync::Arc::new(fill)));
    let track = r.switch.track(WidgetState::FOCUSED);
    assert_eq!(
        super::part_ring_unmapped(&r, &track, RingHomes::SWITCH),
        Some(Unmapped("switch.track(FOCUSED).focus.kind"))
    );
    let thumb = r.slider.thumb(WidgetState::FOCUSED);
    assert_eq!(
        super::part_ring_unmapped(&r, &thumb, RingHomes::SLIDER),
        Some(Unmapped("slider.thumb(FOCUSED).focus.kind"))
    );
    for (name, build) in d4_controls(&state) {
        let cx = window_with_preset_resolved(cx, &r, build);
        a_key_that_moves_no_focus(cx);
        focus_next(cx);
        redraw(cx);
        assert!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(),
            "{name}: a fill gpui cannot draw"
        );
    }
}

/// kde-breeze, patched to state `own` as the tab's own focus ring.
fn with_own_tab_ring(
    own: std::sync::Arc<native_theme::FocusIndicator>,
) -> native_theme::ResolvedTheme {
    use native_theme::{PartPatch, Preset, TabRule, Theme as NtTheme, ThemeContext, ThemePatch};
    let mut r = NtTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    r.apply_patch(&ThemePatch::new().tab(TabRule::new().tab(PartPatch::new().focus(Some(own)))));
    // Its unselected tab shows the ring, so its keys are gpui-base's.
    r.tab.interaction = None;
    r
}

/// The tab bar's ring, a band inside the tab, draws a stated second ring as a band
/// of its width inward from the first, on the tab the keyboard focuses only:
/// the tab's bounds less the first ring's width, in the second ring's colour.
#[gpui::test]
fn a_focused_tab_draws_the_second_ring_inward_from_the_first(cx: &mut TestAppContext) {
    let r = with_own_tab_ring(own_ring());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .into_any_element()
        }),
    );
    assert!(
        cx.debug_bounds(FOCUS_RING_INNER_SELECTOR).is_none(),
        "no second ring at rest"
    );
    focus_next(cx);
    cx.simulate_keystrokes("right");
    redraw(cx);
    let tab = bounds(cx, "tab1");
    let band = tab.dilate(px(-2.0));
    assert_eq!(
        cx.debug_bounds(FOCUS_RING_INNER_SELECTOR),
        Some(band),
        "the second ring inside the first, 2 px in from the tab's edge"
    );
    let inner = quads_round(cx, band, 0.0);
    assert!(
        inner.iter().any(|q| q.border_color == crate::hsla(INNER)),
        "in the second ring's colour: {inner:?}"
    );
}

/// A tab's ring whose trigger the theme leaves unstated follows the toolkit's
/// default trigger (0.8.0 spec §2, `FocusIndicator`), gpui-component's own tab's, a
/// focus that followed a key press only (gpui-component 0.10.0
/// tab/tab.rs:965, `focus_visible`): the tab the program focuses with no key
/// draws no ring, and an arrow key's move rings the tab it reaches.
#[gpui::test]
fn a_tab_ring_with_no_trigger_stated_rings_a_keyboard_focus_only(cx: &mut TestAppContext) {
    let r = with_own_tab_ring(own_ring());
    assert_eq!(
        r.tab
            .tab(native_theme::WidgetState::FOCUSED)
            .focus
            .as_deref()
            .map(|f| f.trigger),
        Some(None),
        "the tab's own ring states no trigger"
    );
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .into_any_element()
        }),
    );
    redraw(cx);
    let bar = bounds(cx, "native-tab-bar");
    focus_next(cx);
    redraw(cx);
    let painted = rings_over(cx, bar, crate::hsla(OUTER));
    assert!(painted.is_empty(), "no ring without a key: {painted:?}");
    cx.simulate_keystrokes("right");
    redraw(cx);
    let scale = cx.update(|window, _| window.scale_factor());
    let tab = bounds(cx, "tab1").scale(scale);
    let painted = rings_over(cx, bar, crate::hsla(OUTER));
    assert!(
        painted.len() == 1
            && painted
                .first()
                .is_some_and(|s| s.bounds.contains(&tab.center())),
        "one ring on tab 1 after Right: {painted:?}"
    );
}

/// What the tab bar's band ring cannot place is named at its home: an
/// offset other than minus the stroke's width, of the tab's own ring where
/// the theme states one, else of the global ring; nothing where the band
/// draws the ring as stated, stated corners too.
#[test]
fn a_tab_ring_offset_the_band_cannot_place_is_unmapped() {
    use native_theme::{
        Corners, FocusIndicator, FocusKind, Preset, Stroke, Theme as NtTheme, ThemeContext,
        WidgetState,
    };
    let unmapped = |r: &native_theme::ResolvedTheme| {
        TabLook::ring_unmapped(r, &r.tab.tab(WidgetState::FOCUSED))
    };
    let r = with_own_tab_ring(own_ring());
    assert_eq!(
        unmapped(&r),
        [Unmapped("tab.tab(FOCUSED).focus.offset")],
        "1 px out is not the inset's -2"
    );
    let against_the_edge = |corners: Option<Corners>| {
        std::sync::Arc::new(FocusIndicator::new(
            FocusKind::Ring,
            Stroke::uniform(2.0, OUTER),
            Stroke::None,
            -2.0,
            corners,
            None,
        ))
    };
    assert_eq!(unmapped(&with_own_tab_ring(against_the_edge(None))), []);
    assert_eq!(
        unmapped(&with_own_tab_ring(against_the_edge(Some(
            Corners::uniform(4.0)
        )))),
        []
    );
    // kde-breeze states the tab's own line (kde-more.md K164) and adwaita the
    // tab's own ring (gnome-rows.md GN-92.10), so the global ring is asked of
    // a preset that states none for the tab.
    let mut r = NtTheme::preset(Preset::Material3).resolve(&ThemeContext::light());
    assert!(
        !r.tab
            .tab(WidgetState::FOCUSED)
            .stated
            .contains(native_theme::PartStated::FOCUS),
        "material-3 states no ring of the tab's own"
    );
    let width = match r.focus_ring.stroke {
        Stroke::Uniform { width, .. } => width,
        _ => 0.0,
    };
    assert!(width > 0.0, "material-3 states a ring of one stroke");
    r.focus_ring.offset = -width;
    assert_eq!(unmapped(&r), []);
    r.focus_ring.offset = 0.0;
    r.focus_ring.corners = Some(Corners::uniform(3.0));
    assert_eq!(unmapped(&r), [Unmapped("focus_ring.offset")]);
}

/// A tab's ring that states its corners is drawn in them: they are its base
/// line's, between the two bands, so the first band's outer edge, the
/// tab's, is rounded by the corners and the ring's width, and the second
/// band's by the corners.
#[gpui::test]
fn a_tab_ring_is_drawn_in_its_stated_corners(cx: &mut TestAppContext) {
    use native_theme::{Corners, FocusIndicator, FocusKind, Stroke};
    let own = std::sync::Arc::new(FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, OUTER),
        Stroke::uniform(1.0, INNER),
        -2.0,
        Some(Corners::uniform(4.0)),
        None,
    ));
    let r = with_own_tab_ring(own);
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .into_any_element()
        }),
    );
    focus_next(cx);
    cx.simulate_keystrokes("right");
    redraw(cx);
    let tab = bounds(cx, "tab1");
    let scale = cx.update(|window, _| window.scale_factor());
    let radii = |q: &gpui::Quad| {
        [
            q.corner_radii.top_left,
            q.corner_radii.top_right,
            q.corner_radii.bottom_right,
            q.corner_radii.bottom_left,
        ]
        .map(|r| r.0 / scale)
    };
    let outer = quads_round(cx, tab, 0.0);
    assert!(
        outer
            .iter()
            .any(|q| q.border_color == crate::hsla(OUTER) && radii(q) == [6.0; 4]),
        "the first band's edge rounded by 4 + 2: {outer:?}"
    );
    let inner = quads_round(cx, tab, -2.0);
    assert!(
        inner
            .iter()
            .any(|q| q.border_color == crate::hsla(INNER) && radii(q) == [4.0; 4]),
        "the second band's edge rounded by 4: {inner:?}"
    );
}

/// A disabled checked box's mark is read at its own home where a rule states
/// it for `DISABLED` (material-3: surface, `_md-comp-checkbox.scss:50`;
/// kde-breeze: the Disabled View text; macos-tahoe and macos-golden-gate: the
/// measured mark), not in the label's disabled colour, and a radio button's
/// dot likewise; a theme that states none (macos-monterey dark, patched) gets
/// gpui-component's own disabled mark, the checked mark at half its opacity
/// (0.8.0 spec §10, rule 0). macOS 27 draws mark and label alike in dark
/// (measured/macos-rows.md MAC-57.38), so which home the mark follows is told
/// by a colour laid over its own.
#[test]
fn a_disabled_mark_is_read_at_its_own_home() -> crate::Mapped<()> {
    use native_theme::{
        CheckboxRule, Color, IconPatch, IconStated, Preset, Theme as NtTheme, ThemeContext,
        ThemePatch, WidgetState,
    };
    let disabled = WidgetState::DISABLED | WidgetState::CHECKED;
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for preset in [
            Preset::Material3,
            Preset::KdeBreeze,
            Preset::MacosTahoe,
            Preset::MacosGoldenGate,
        ] {
            let r = NtTheme::preset(preset).resolve(&ctx);
            let stated = crate::hsla(r.checkbox.checkmark(disabled).color);
            let look = CheckboxLook::of(&r, true, true)?;
            assert_eq!(look.mark, stated, "{preset:?} {ctx:?}");
            let apart = Color::rgb(1.0, 0.0, 0.0);
            let mut other = r.clone();
            other.apply_patch(
                &ThemePatch::new().checkbox(
                    CheckboxRule::new()
                        .states(WidgetState::DISABLED)
                        .checkmark(IconPatch::new().color(apart)),
                ),
            );
            let moved = CheckboxLook::of(&other, true, true)?;
            assert_eq!(moved.mark, crate::hsla(apart), "{preset:?} {ctx:?}");
            assert_eq!(moved.label, look.label, "{preset:?} {ctx:?}");
        }
        let kde = NtTheme::preset(Preset::KdeBreeze).resolve(&ctx);
        let dot = crate::fill(&kde.radio.dot(disabled), "radio.dot(DISABLED|CHECKED).fill")?;
        assert_eq!(CheckboxLook::radio(&kde, true, true)?.mark, dot, "{ctx:?}");
    }
    let mut mac = NtTheme::preset(Preset::MacosMonterey).resolve(&ThemeContext::dark());
    // A rule of no required state clears the `DISABLED` one's.
    let mark = mac.checkbox.checkmark(WidgetState::NONE).color;
    mac.apply_patch(
        &ThemePatch::new().checkbox(CheckboxRule::new().checkmark(IconPatch::new().color(mark))),
    );
    assert!(
        !mac.checkbox
            .checkmark(WidgetState::DISABLED)
            .from_state
            .contains(IconStated::COLOR)
    );
    let enabled = CheckboxLook::of(&mac, true, false)?;
    let look = CheckboxLook::of(&mac, true, true)?;
    let kit = super::KitDisabled::of(&mac, mac.checkbox.disabled_opacity);
    assert_eq!(look.mark, kit.on_fill(enabled.fill, enabled.mark));
    assert_ne!(look.mark, enabled.mark);
    Ok(())
}

/// The body text of a 0.8.0 theme: kde-breeze light states its size and
/// weight; with either left unstated, `crate::body_text_unmapped` names that
/// home.
#[test]
fn a_next_themes_body_text_is_none_where_its_size_or_weight_is_unstated() {
    use native_theme::{Preset, TextStated, ThemeContext};
    let theme = || native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let r = theme();
    assert_eq!(crate::body_text_unmapped(&r), None);
    for (unstated, home) in [
        (TextStated::SIZE_PX, "typography.body.size_px"),
        (TextStated::WEIGHT, "typography.body.weight"),
    ] {
        let mut r = theme();
        r.typography.body.stated = r.typography.body.stated.difference(unstated);
        assert_eq!(crate::body_text_unmapped(&r), Some(Unmapped(home)));
    }
}

/// A checked disabled box's mark is read where a rule states it for
/// `DISABLED` and its colour is stated at `DISABLED|CHECKED`, as the radio's
/// disabled dot is; a stated rule with the checked mark's colour unstated
/// names that home, and no rule for `DISABLED` is no disabled mark.
#[test]
fn a_checked_disabled_mark_is_read_only_where_stated() {
    use native_theme::{Color, IconStated, IconStyle};
    let red = Color::rgb(1.0, 0.0, 0.0);
    let mut checked = IconStyle::default();
    checked.color = red;
    checked.stated = IconStated::COLOR;
    let mut disabled = IconStyle::default();
    disabled.from_state = IconStated::COLOR;
    assert_eq!(
        checkbox::checked_disabled_mark(&disabled, &checked),
        Ok(Some(crate::hsla(red)))
    );
    assert_eq!(
        checkbox::checked_disabled_mark(&IconStyle::default(), &checked),
        Ok(None)
    );
    let mut unstated = checked.clone();
    unstated.stated = IconStated::default();
    assert_eq!(
        checkbox::checked_disabled_mark(&disabled, &unstated),
        Err(Unmapped("checkbox.checkmark(DISABLED|CHECKED).color"))
    );
}

/// A disabled check box and radio, checked or not, are edged in the stroke a
/// rule states for `DISABLED` (0.8.0 spec §2, `from_state`), read at the control's
/// checked state, and where no rule does in gpui-component's own disabled
/// border (`KitDisabled`), or as enabled where the theme's opacity dims the
/// control (0.8.0 spec §10, rule 0): every preset, kde-breeze
/// stating Breeze's disabled frame checked or not (kde.md B14, 0.8.0 spec §2's
/// two queries), and kde-breeze patched to
/// state one for each control, a sentinel colour at the rest stroke's width,
/// so the patch states no value the theme lacks but the colour under test.
#[test]
fn a_disabled_indicator_takes_the_stroke_stated_for_the_disabled_state() -> crate::Mapped<()> {
    use native_theme::{
        CheckboxRule, Color, PartPatch, Preset, RadioRule, Stroke, Theme as NtTheme, ThemeContext,
        ThemePatch, WidgetState,
    };
    let look = |r: &native_theme::ResolvedTheme, radio: bool, checked, disabled| {
        if radio {
            CheckboxLook::radio(r, checked, disabled)
        } else {
            CheckboxLook::of(r, checked, disabled)
        }
    };
    let (mut stated, mut own) = (0usize, 0usize);
    for &preset in Preset::ALL {
        let r = NtTheme::preset(preset).resolve(&ThemeContext::light());
        for (radio, checked) in [(false, false), (false, true), (true, false), (true, true)] {
            let enabled = look(&r, radio, checked, false)?.border;
            let shown = if checked {
                WidgetState::CHECKED
            } else {
                WidgetState::NONE
            };
            let indicator = |query: native_theme::StyleQuery| {
                if radio {
                    r.radio.indicator(query)
                } else {
                    r.checkbox.indicator(query)
                }
            };
            let ruled = [
                WidgetState::DISABLED.into(),
                native_theme::StyleQuery::new(WidgetState::DISABLED | shown)
                    .asking(WidgetState::DISABLED),
            ]
            .into_iter()
            .any(|query| {
                indicator(query)
                    .from_state
                    .contains(native_theme::PartStated::STROKE)
            });
            let expected = if ruled {
                stated += 1;
                crate::stroke_color(
                    &indicator((WidgetState::DISABLED | shown).into()),
                    "indicator(DISABLED).stroke.color",
                )?
            } else {
                let own_opacity = if radio {
                    r.radio.disabled_opacity
                } else {
                    r.checkbox.disabled_opacity
                };
                let kit = super::KitDisabled::of(&r, own_opacity);
                let expected = if checked {
                    kit.line(look(&r, radio, true, false)?.fill, enabled)
                } else {
                    kit.part(enabled)
                };
                // Counted where there is an edge to draw.
                if enabled.a > 0. {
                    own += 1;
                }
                expected
            };
            assert_eq!(
                look(&r, radio, checked, true)?.border,
                expected,
                "unpatched {preset:?}, radio {radio}, checked {checked}"
            );
        }
    }
    assert!(
        stated > 0 && own > 0,
        "no preset covers one of the two ways: {stated} stated, {own} upstream's own"
    );
    let mut r = NtTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let width = crate::stroke_width_of(&r.checkbox.indicator(WidgetState::NONE));
    let radio_width = crate::stroke_width_of(&r.radio.indicator(WidgetState::NONE));
    let (Some(width), Some(radio_width)) = (width, radio_width) else {
        return Err(Unmapped("checkbox.indicator(NONE).stroke.width"));
    };
    let sentinel = Color::from_srgb8(0x12, 0x34, 0x56, 0xff);
    r.apply_patch(
        &ThemePatch::new()
            .checkbox(
                CheckboxRule::new()
                    .states(WidgetState::DISABLED)
                    .indicator(PartPatch::new().stroke(Stroke::uniform(width, sentinel))),
            )
            .radio(
                RadioRule::new()
                    .states(WidgetState::DISABLED)
                    .indicator(PartPatch::new().stroke(Stroke::uniform(radio_width, sentinel))),
            ),
    );
    for (radio, checked) in [(false, false), (false, true), (true, false), (true, true)] {
        assert_eq!(
            look(&r, radio, checked, true)?.border,
            crate::hsla(sentinel),
            "patched, disabled, radio {radio}, checked {checked}"
        );
        assert_ne!(
            look(&r, radio, checked, false)?.border,
            crate::hsla(sentinel),
            "patched, enabled, radio {radio}, checked {checked}"
        );
    }
    Ok(())
}

/// `r` with its check box's and radio's indicator fill, and the check box's
/// mark colour, stated for no state at `DISABLED` and
/// `DISABLED|INDETERMINATE`: a rule of no required state, forbidding every
/// state but `DISABLED` and `INDETERMINATE` a rest query's look depends on,
/// restates them at rest, so they stay as `r` gives them at `DISABLED` and
/// the `from_state` bits of those queried at either state, asked or not, are
/// cleared (0.8.0 spec §2, `from_state`: a rule without required states clears
/// it). Every bundled preset states a disabled indicator's fill, adwaita its
/// rest fill and its mark as enabled, a mixed one's too (libadwaita fades a
/// disabled check and changes no colour, _checks.scss:62-64 at libadwaita
/// 1.10.0).
fn disabled_look_unstated(r: &mut native_theme::ResolvedTheme) {
    use native_theme::{CheckboxRule, IconPatch, PartPatch, RadioRule, ThemePatch, WidgetState};
    let others = WidgetState::CHECKED | WidgetState::HOVER | WidgetState::PRESSED;
    let boxed = r.checkbox.indicator(WidgetState::NONE).fill;
    let mark = r.checkbox.checkmark(WidgetState::NONE).color;
    let round = r.radio.indicator(WidgetState::NONE).fill;
    r.apply_patch(
        &ThemePatch::new()
            .checkbox(
                CheckboxRule::new()
                    .not_states(others)
                    .indicator(PartPatch::new().fill(boxed))
                    .checkmark(IconPatch::new().color(mark)),
            )
            .radio(
                RadioRule::new()
                    .not_states(others)
                    .indicator(PartPatch::new().fill(round)),
            ),
    );
}

/// `r` with the labels and marks of its check box and radio, its switch's
/// track and its tab's label stated for no state but the chosen one, by
/// rules of no required state that restate each as it is at rest, a mark as
/// it is checked ([`disabled_look_unstated`] says why that clears them).
fn soft_states_unstated(r: &mut native_theme::ResolvedTheme) {
    use native_theme::{
        CheckboxRule, IconPatch, PartPatch, RadioRule, SwitchRule, TabRule, TextPatch, ThemePatch,
        WidgetState,
    };
    let (rest, on) = (WidgetState::NONE, WidgetState::CHECKED);
    let patch = ThemePatch::new()
        .checkbox(
            CheckboxRule::new()
                .label(TextPatch::new().color(r.checkbox.label(rest).color))
                .checkmark(IconPatch::new().color(r.checkbox.checkmark(on).color)),
        )
        .radio(
            RadioRule::new()
                .label(TextPatch::new().color(r.radio.label(rest).color))
                .dot(PartPatch::new().fill(r.radio.dot(on).fill)),
        )
        .switch(SwitchRule::new().track(PartPatch::new().fill(r.switch.track(rest).fill)))
        .switch(
            SwitchRule::new()
                .states(on)
                .track(PartPatch::new().fill(r.switch.track(on).fill)),
        )
        .tab(TabRule::new().label(TextPatch::new().color(r.tab.label(rest).color)))
        .tab(
            TabRule::new()
                .states(WidgetState::SELECTED)
                .label(TextPatch::new().color(r.tab.label(WidgetState::SELECTED).color)),
        );
    r.apply_patch(&patch);
}

/// A disabled check box and radio, checked or not, are filled with the fill
/// a rule states for `DISABLED` (0.8.0 spec §2, `from_state`), read at the
/// control's checked state, and where no rule does with gpui-component's
/// own disabled fill (0.8.0 spec §10, rule 0), the enabled fill at half
/// alpha, or the enabled one where the theme's opacity dims the control, so
/// that it is dimmed once. Adwaita, its empty box given a fill, which GNOME's
/// has not (gnome-rows.md GN-13: an outline alone), and its disabled fill
/// unstated ([`disabled_look_unstated`]); patched to state a sentinel fill
/// for each control's `DISABLED`, that fill.
#[test]
fn a_disabled_indicator_takes_the_fill_stated_for_the_disabled_state() -> crate::Mapped<()> {
    use native_theme::{
        CheckboxRule, Color, Paint, PartPatch, PartStated, Preset, RadioRule, Theme as NtTheme,
        ThemeContext, ThemePatch, WidgetState,
    };
    let look = |r: &native_theme::ResolvedTheme, radio: bool, checked, disabled| {
        if radio {
            CheckboxLook::radio(r, checked, disabled)
        } else {
            CheckboxLook::of(r, checked, disabled)
        }
    };
    let mut r = NtTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let boxed = PartPatch::new().fill(Paint::Solid(Color::from_srgb8(0xee, 0xee, 0xee, 0xff)));
    r.apply_patch(
        &ThemePatch::new()
            .checkbox(
                CheckboxRule::new()
                    .not_states(WidgetState::CHECKED)
                    .indicator(boxed.clone()),
            )
            .radio(
                RadioRule::new()
                    .not_states(WidgetState::CHECKED)
                    .indicator(boxed),
            ),
    );
    disabled_look_unstated(&mut r);
    assert!(
        !r.checkbox
            .indicator(WidgetState::DISABLED)
            .from_state
            .contains(PartStated::FILL)
            && !r
                .radio
                .indicator(WidgetState::DISABLED)
                .from_state
                .contains(PartStated::FILL),
        "adwaita light, patched, states a disabled indicator fill, which this test needs \
         unstated"
    );
    for (radio, checked) in [(false, false), (false, true), (true, false), (true, true)] {
        let enabled = look(&r, radio, checked, false)?.fill;
        assert_eq!(
            look(&r, radio, checked, true)?.fill,
            enabled,
            "unpatched, dimmed by the theme's opacity, radio {radio}, checked {checked}"
        );
        let mut without = r.clone();
        without.checkbox.disabled_opacity = None;
        without.radio.disabled_opacity = None;
        assert_eq!(
            look(&without, radio, checked, true)?.fill,
            gpui::Hsla {
                a: enabled.a * 0.5,
                ..enabled
            },
            "no opacity stated, radio {radio}, checked {checked}"
        );
        assert!(enabled.a > 0., "radio {radio}, checked {checked}");
    }
    let sentinel = Color::from_srgb8(0x12, 0x34, 0x56, 0xff);
    r.apply_patch(
        &ThemePatch::new()
            .checkbox(
                CheckboxRule::new()
                    .states(WidgetState::DISABLED)
                    .indicator(PartPatch::new().fill(Paint::Solid(sentinel))),
            )
            .radio(
                RadioRule::new()
                    .states(WidgetState::DISABLED)
                    .indicator(PartPatch::new().fill(Paint::Solid(sentinel))),
            ),
    );
    for (radio, checked) in [(false, false), (false, true), (true, false), (true, true)] {
        assert_eq!(
            look(&r, radio, checked, true)?.fill,
            crate::hsla(sentinel),
            "patched, disabled, radio {radio}, checked {checked}"
        );
        assert_ne!(
            look(&r, radio, checked, false)?.fill,
            crate::hsla(sentinel),
            "patched, enabled, radio {radio}, checked {checked}"
        );
    }
    Ok(())
}

/// Where a 0.8.0 preset states no rule for a state of a property
/// gpui-component's own control changes in that state, the theme-drawn
/// control draws gpui-component's own treatment of it (0.8.0 spec §10, rule 0): a
/// disabled check box's and radio's label and mark and a disabled switch's
/// track the enabled ones at half strength (`KitDisabled`), or as they are
/// where the theme's opacity dims the control, and a hovered tab's label the
/// selected tab's (`tab_active_foreground`). Every preset states these states
/// now, so each is patched to state none ([`soft_states_unstated`]). At least
/// one case differs from the value at rest.
#[test]
fn an_unstated_state_takes_gpui_components_own_treatment() -> crate::Mapped<()> {
    use native_theme::{
        PartStated, Preset, TextStated, Theme as NtTheme, ThemeContext, WidgetState,
    };
    let (mut checked_cases, mut differing) = (0, 0);
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = NtTheme::preset(*preset).resolve(&ctx);
            soft_states_unstated(&mut r);
            let name = format!("{preset:?} {:?}", ctx.scheme);
            for radio in [false, true] {
                let look = |checked, disabled| {
                    if radio {
                        CheckboxLook::radio(&r, checked, disabled)
                    } else {
                        CheckboxLook::of(&r, checked, disabled)
                    }
                };
                let (Ok(enabled), Ok(off)) = (look(true, false), look(true, true)) else {
                    continue;
                };
                let (label, own_opacity) = if radio {
                    (
                        r.radio.label(WidgetState::DISABLED),
                        r.radio.disabled_opacity,
                    )
                } else {
                    (
                        r.checkbox.label(WidgetState::DISABLED),
                        r.checkbox.disabled_opacity,
                    )
                };
                let kit = super::KitDisabled::of(&r, own_opacity);
                if !label.from_state.contains(TextStated::COLOR) {
                    assert_eq!(
                        off.label,
                        kit.part(enabled.label),
                        "{name} radio {radio}: disabled label"
                    );
                    checked_cases += 1;
                    differing += usize::from(off.label != enabled.label);
                }
                let mark_ruled = if radio {
                    r.radio
                        .dot(WidgetState::DISABLED)
                        .from_state
                        .contains(PartStated::FILL)
                } else {
                    r.checkbox
                        .checkmark(WidgetState::DISABLED)
                        .from_state
                        .contains(native_theme::IconStated::COLOR)
                };
                if !mark_ruled {
                    assert_eq!(
                        off.mark,
                        kit.on_fill(enabled.fill, enabled.mark),
                        "{name} radio {radio}: mark"
                    );
                    checked_cases += 1;
                    differing += usize::from(off.mark != enabled.mark);
                }
            }
            if !r
                .switch
                .track(WidgetState::DISABLED)
                .from_state
                .contains(PartStated::FILL)
            {
                for checked in [false, true] {
                    let (Ok(enabled), Ok(off)) = (
                        SwitchLook::of(&r, checked, false),
                        SwitchLook::of(&r, checked, true),
                    ) else {
                        continue;
                    };
                    assert_eq!(
                        off.track,
                        super::KitDisabled::of(&r, r.switch.disabled_opacity).part(enabled.track),
                        "{name} {checked}: track"
                    );
                    checked_cases += 1;
                    differing += usize::from(off.track != enabled.track);
                }
            }
            if !r
                .tab
                .label(WidgetState::HOVER)
                .from_state
                .contains(TextStated::COLOR)
                && let Ok(tab) = TabLook::of(&r)
            {
                assert_eq!(tab.hover_text, tab.active_text, "{name}: hovered tab label");
                checked_cases += 1;
                differing += usize::from(tab.idle_text != tab.active_text);
            }
        }
    }
    assert!(
        checked_cases > 0 && differing > 0,
        "{checked_cases} cases, {differing} differing from rest"
    );
    Ok(())
}

/// A rule stated for the state is drawn in place of gpui-component's own
/// treatment: a patched hovered tab label and disabled switch track.
#[test]
fn a_stated_state_is_drawn_over_gpui_components_own_treatment() -> crate::Mapped<()> {
    use native_theme::{
        Color, Paint, PartPatch, Preset, SwitchRule, TabRule, TextPatch, Theme as NtTheme,
        ThemeContext, ThemePatch, WidgetState,
    };
    let sentinel = Color::from_srgb8(0x12, 0x34, 0x56, 0xff);
    let mut r = NtTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new()
            .tab(
                TabRule::new()
                    .states(WidgetState::HOVER)
                    .label(TextPatch::new().color(sentinel)),
            )
            .switch(
                SwitchRule::new()
                    .states(WidgetState::DISABLED)
                    .track(PartPatch::new().fill(Paint::Solid(sentinel))),
            ),
    );
    let colour = crate::hsla(sentinel);
    assert_eq!(TabLook::of(&r)?.hover_text, colour);
    for checked in [false, true] {
        assert_eq!(SwitchLook::of(&r, checked, true)?.track, colour);
        assert_ne!(SwitchLook::of(&r, checked, false)?.track, colour);
    }
    Ok(())
}

/// A mixed check box is drawn as a checked one where a 0.8.0 theme states no
/// rule for `INDETERMINATE`, as gpui-component draws it (gpui-component
/// 0.10.0 checkbox.rs:354-358; 0.8.0 spec §10, rule 0): so on every preset, each
/// of which that states one states the checked box's look for it. Adwaita
/// light, its disabled fill and mark unstated ([`disabled_look_unstated`]), which
/// then states no rule for a disabled indicator's fill or stroke or a
/// disabled mark, patched to state a fill, a
/// stroke and a mark colour for `INDETERMINATE`: the mixed box draws those,
/// a checked one does not, and disabled it draws them as they are, for the
/// theme's opacity to dim, and without that opacity at half strength; patched
/// further to state others for `DISABLED`, disabled it draws those, read at
/// `DISABLED|INDETERMINATE`.
#[test]
fn a_mixed_box_draws_the_look_stated_for_the_indeterminate_state() -> crate::Mapped<()> {
    use native_theme::{
        CheckboxRule, Color, IconPatch, IconStated, Paint, PartPatch, PartStated, Preset, Stroke,
        Theme as NtTheme, ThemeContext, ThemePatch, WidgetState,
    };
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = NtTheme::preset(*preset).resolve(&ctx);
            for disabled in [false, true] {
                assert_eq!(
                    CheckboxLook::mixed(&r, disabled),
                    CheckboxLook::of(&r, true, disabled),
                    "{preset:?} {:?}, disabled {disabled}",
                    ctx.scheme
                );
            }
        }
    }
    let mut r = NtTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    disabled_look_unstated(&mut r);
    let off = r.checkbox.indicator(WidgetState::DISABLED).from_state;
    assert!(
        !off.contains(PartStated::FILL)
            && !off.contains(PartStated::STROKE)
            && !r
                .checkbox
                .checkmark(WidgetState::DISABLED)
                .from_state
                .contains(IconStated::COLOR),
        "adwaita light, its disabled look unstated, states a disabled indicator fill, stroke or \
         mark, which this test needs unstated"
    );
    let Some(width) =
        crate::stroke_width_of(&r.checkbox.indicator(WidgetState::NONE)).filter(|w| *w > 0.)
    else {
        return Err(Unmapped("checkbox.indicator(NONE).stroke.width"));
    };
    let rule = |states, [fill, stroke, mark]: [Color; 3]| {
        CheckboxRule::new()
            .states(states)
            .indicator(
                PartPatch::new()
                    .fill(Paint::Solid(fill))
                    .stroke(Stroke::uniform(width, stroke)),
            )
            .checkmark(IconPatch::new().color(mark))
    };
    let mixed = [
        Color::from_srgb8(0x12, 0x34, 0x56, 0xff),
        Color::from_srgb8(0x23, 0x45, 0x67, 0xff),
        Color::from_srgb8(0x34, 0x56, 0x78, 0xff),
    ];
    r.apply_patch(&ThemePatch::new().checkbox(rule(WidgetState::INDETERMINATE, mixed)));
    let drawn = |look: &CheckboxLook| [look.fill, look.border, look.mark];
    let [fill, stroke, mark] = mixed.map(crate::hsla);
    assert_eq!(
        drawn(&CheckboxLook::mixed(&r, false)?),
        [fill, stroke, mark],
        "patched, enabled"
    );
    let checked = drawn(&CheckboxLook::of(&r, true, false)?);
    for (part, colour) in checked.iter().zip([fill, stroke, mark]) {
        assert_ne!(*part, colour, "patched, the checked box");
    }
    // libadwaita's opacity dims the whole control, so its parts are as enabled.
    assert!(r.checkbox.disabled_opacity.is_some_and(|o| o < 1.));
    assert_eq!(
        drawn(&CheckboxLook::mixed(&r, true)?),
        [fill, stroke, mark],
        "patched, disabled, dimmed by the theme's opacity"
    );
    r.checkbox.disabled_opacity = None;
    let kit = super::KitDisabled::of(&r, None);
    assert_eq!(
        drawn(&CheckboxLook::mixed(&r, true)?),
        [
            fill.opacity(0.5),
            kit.on_fill(fill, stroke),
            kit.on_fill(fill, mark)
        ],
        "patched, disabled, no opacity stated"
    );
    let disabled = [
        Color::from_srgb8(0x45, 0x67, 0x89, 0xff),
        Color::from_srgb8(0x56, 0x78, 0x9a, 0xff),
        Color::from_srgb8(0x67, 0x89, 0xab, 0xff),
    ];
    r.apply_patch(&ThemePatch::new().checkbox(rule(WidgetState::DISABLED, disabled)));
    assert_eq!(
        drawn(&CheckboxLook::mixed(&r, true)?),
        disabled.map(crate::hsla),
        "patched for DISABLED too, disabled"
    );
    assert_eq!(
        drawn(&CheckboxLook::mixed(&r, false)?),
        [fill, stroke, mark],
        "patched for DISABLED too, enabled"
    );
    Ok(())
}

/// A hovered checked check box or radio draws the fill the engine resolves at
/// `HOVER|CHECKED` (0.8.0 spec §3, rule order), none where that is the checked fill:
/// on every preset, in both schemes, and there that fill is never the
/// unchecked control's hover fill, which a `HOVER` rule states on some.
/// Adwaita light patched to state a fill for `HOVER|CHECKED`: the hovered
/// checked box draws it, a disabled one none, an unchecked one its own; patched
/// to state fills for `INDETERMINATE` and `HOVER|INDETERMINATE`, the hovered
/// mixed box draws the latter.
#[test]
fn a_hovered_checked_box_draws_the_fill_resolved_for_its_state() -> crate::Mapped<()> {
    use crate::state_fill_of;
    use native_theme::{
        CheckboxRule, Color, Paint, PartPatch, Preset, Theme as NtTheme, ThemeContext, ThemePatch,
        WidgetState,
    };
    const HOVERED_ON: WidgetState = WidgetState::HOVER.union(WidgetState::CHECKED);
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = NtTheme::preset(*preset).resolve(&ctx);
            for radio in [false, true] {
                let name = format!("{preset:?} {:?}, radio {radio}", ctx.scheme);
                let indicator = |state| {
                    if radio {
                        r.radio.indicator(state)
                    } else {
                        r.checkbox.indicator(state)
                    }
                };
                let look = if radio {
                    CheckboxLook::radio(&r, true, false)?
                } else {
                    CheckboxLook::of(&r, true, false)?
                };
                let resolved = state_fill_of(&indicator(HOVERED_ON), "indicator(HOVER|CHECKED)")?;
                let on = crate::fill(&indicator(WidgetState::CHECKED), "indicator(CHECKED)")?;
                assert_eq!(
                    look.hover_fill,
                    resolved.filter(|hover| *hover != on),
                    "{name}"
                );
                // macos-monterey's dark empty box is a gradient alone
                // (macos-rows.md), no colour the checked fill could be.
                if let Ok(Some(unchecked)) =
                    state_fill_of(&indicator(WidgetState::HOVER), "indicator(HOVER)")
                {
                    assert_ne!(
                        resolved,
                        Some(unchecked),
                        "{name}: the hovered checked control resolves to the unchecked hover fill"
                    );
                }
            }
        }
    }
    let mut r = NtTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let unchecked = CheckboxLook::of(&r, false, false)?.hover_fill;
    let fill_rule = |states, colour| {
        CheckboxRule::new()
            .states(states)
            .indicator(PartPatch::new().fill(Paint::Solid(colour)))
    };
    let hovered = Color::from_srgb8(0x12, 0x34, 0x56, 0xff);
    r.apply_patch(&ThemePatch::new().checkbox(fill_rule(HOVERED_ON, hovered)));
    assert_eq!(
        CheckboxLook::of(&r, true, false)?.hover_fill,
        Some(crate::hsla(hovered)),
        "patched, enabled"
    );
    assert_eq!(
        CheckboxLook::of(&r, true, true)?.hover_fill,
        None,
        "patched, disabled"
    );
    assert_eq!(
        CheckboxLook::of(&r, false, false)?.hover_fill,
        unchecked,
        "patched, unchecked"
    );
    let [mixed, hovered_mixed] = [
        Color::from_srgb8(0x23, 0x45, 0x67, 0xff),
        Color::from_srgb8(0x34, 0x56, 0x78, 0xff),
    ];
    r.apply_patch(&ThemePatch::new().checkbox(fill_rule(WidgetState::INDETERMINATE, mixed)));
    r.apply_patch(&ThemePatch::new().checkbox(fill_rule(
        WidgetState::HOVER | WidgetState::INDETERMINATE,
        hovered_mixed,
    )));
    let look = CheckboxLook::mixed(&r, false)?;
    assert_eq!(
        (look.fill, look.hover_fill),
        (crate::hsla(mixed), Some(crate::hsla(hovered_mixed))),
        "patched, mixed"
    );
    Ok(())
}

/// A site that keeps gpui-component's treatment of a flag `S` over a value
/// read at `S|T`, as the theme states it for `S` by 0.8.0 spec §2's two queries.
/// `clear` states the property with no state, so the query with `S` alone
/// lacks its bit; `both` is the rule for `S|T`, `other` the one for `T`.
struct TwoFlagSite {
    clear: &'static str,
    both: &'static str,
    other: &'static str,
    /// A home the theme of `other` also states, in a third colour, where
    /// gpui-component's own treatment reads a state a rule for `T` alone
    /// would give `other`'s colour too: the mixed box's checked look, read at
    /// `T|CHECKED`, against a site wrongly reading `T|INDETERMINATE`.
    also: Option<&'static str>,
    /// The bit at `S` alone.
    alone: fn(&native_theme::ResolvedTheme) -> bool,
    /// The value the site draws at `S|T`.
    drawn: fn(&native_theme::ResolvedTheme) -> crate::Mapped<Option<gpui::Hsla>>,
    /// gpui-component's own treatment of `S` at `S|T`, `other`'s colour given.
    own: fn(&native_theme::ResolvedTheme, gpui::Hsla) -> crate::Mapped<Option<gpui::Hsla>>,
}

/// The sites of 0.8.0 spec §2's two queries the check box, the radio and the
/// switch read ([`TwoFlagSite`]).
fn two_flag_sites() -> Vec<TwoFlagSite> {
    use native_theme::ResolvedTheme as R;
    use native_theme::{IconStated, PartStated, TextStated, WidgetState as S};
    const MIXED: S = S::INDETERMINATE;
    fn dimmed(_: &R, c: gpui::Hsla) -> crate::Mapped<Option<gpui::Hsla>> {
        Ok(Some(c.opacity(super::KIT_DISABLED)))
    }
    fn on_check(r: &R, c: gpui::Hsla) -> crate::Mapped<Option<gpui::Hsla>> {
        let fill = CheckboxLook::of(r, true, false)?.fill;
        Ok(Some(super::KitDisabled::of(r, None).on_fill(fill, c)))
    }
    fn on_radio(r: &R, c: gpui::Hsla) -> crate::Mapped<Option<gpui::Hsla>> {
        let fill = CheckboxLook::radio(r, true, false)?.fill;
        Ok(Some(super::KitDisabled::of(r, None).on_fill(fill, c)))
    }
    fn none(_: &R, _: gpui::Hsla) -> crate::Mapped<Option<gpui::Hsla>> {
        Ok(None)
    }
    vec![
        TwoFlagSite {
            clear: "checkbox.indicator(NONE).fill",
            both: "checkbox.indicator(DISABLED|CHECKED).fill",
            other: "checkbox.indicator(CHECKED).fill",
            also: None,
            alone: |r| {
                r.checkbox
                    .indicator(S::DISABLED)
                    .from_state
                    .contains(PartStated::FILL)
            },
            drawn: |r| Ok(Some(CheckboxLook::of(r, true, true)?.fill)),
            own: dimmed,
        },
        TwoFlagSite {
            clear: "radio.indicator(NONE).fill",
            both: "radio.indicator(DISABLED|CHECKED).fill",
            other: "radio.indicator(CHECKED).fill",
            also: None,
            alone: |r| {
                r.radio
                    .indicator(S::DISABLED)
                    .from_state
                    .contains(PartStated::FILL)
            },
            drawn: |r| Ok(Some(CheckboxLook::radio(r, true, true)?.fill)),
            own: dimmed,
        },
        TwoFlagSite {
            clear: "checkbox.indicator(NONE).stroke.color",
            both: "checkbox.indicator(HOVER|CHECKED).stroke.color",
            other: "checkbox.indicator(CHECKED).stroke.color",
            also: None,
            alone: |r| {
                r.checkbox
                    .indicator(S::HOVER)
                    .from_state
                    .contains(PartStated::STROKE)
            },
            drawn: |r| Ok(CheckboxLook::of(r, true, false)?.hover_border),
            own: none,
        },
        TwoFlagSite {
            clear: "radio.indicator(NONE).stroke.color",
            both: "radio.indicator(HOVER|CHECKED).stroke.color",
            other: "radio.indicator(CHECKED).stroke.color",
            also: None,
            alone: |r| {
                r.radio
                    .indicator(S::HOVER)
                    .from_state
                    .contains(PartStated::STROKE)
            },
            drawn: |r| Ok(CheckboxLook::radio(r, true, false)?.hover_border),
            own: none,
        },
        TwoFlagSite {
            clear: "checkbox.indicator(NONE).stroke.color",
            both: "checkbox.indicator(DISABLED|CHECKED).stroke.color",
            other: "checkbox.indicator(CHECKED).stroke.color",
            also: None,
            alone: |r| {
                r.checkbox
                    .indicator(S::DISABLED)
                    .from_state
                    .contains(PartStated::STROKE)
            },
            drawn: |r| Ok(Some(CheckboxLook::of(r, true, true)?.border)),
            own: on_check,
        },
        TwoFlagSite {
            clear: "radio.indicator(NONE).stroke.color",
            both: "radio.indicator(DISABLED|CHECKED).stroke.color",
            other: "radio.indicator(CHECKED).stroke.color",
            also: None,
            alone: |r| {
                r.radio
                    .indicator(S::DISABLED)
                    .from_state
                    .contains(PartStated::STROKE)
            },
            drawn: |r| Ok(Some(CheckboxLook::radio(r, true, true)?.border)),
            own: on_radio,
        },
        TwoFlagSite {
            clear: "checkbox.checkmark(NONE).color",
            both: "checkbox.checkmark(DISABLED|CHECKED).color",
            other: "checkbox.checkmark(CHECKED).color",
            also: None,
            alone: |r| {
                r.checkbox
                    .checkmark(S::DISABLED)
                    .from_state
                    .contains(IconStated::COLOR)
            },
            drawn: |r| Ok(Some(CheckboxLook::of(r, true, true)?.mark)),
            own: on_check,
        },
        TwoFlagSite {
            clear: "radio.dot(NONE).fill",
            both: "radio.dot(DISABLED|CHECKED).fill",
            other: "radio.dot(CHECKED).fill",
            also: None,
            alone: |r| {
                r.radio
                    .dot(S::DISABLED)
                    .from_state
                    .contains(PartStated::FILL)
            },
            drawn: |r| Ok(Some(CheckboxLook::radio(r, true, true)?.mark)),
            own: on_radio,
        },
        TwoFlagSite {
            clear: "checkbox.label(NONE).color",
            both: "checkbox.label(DISABLED|CHECKED).color",
            other: "checkbox.label(CHECKED).color",
            also: None,
            alone: |r| {
                r.checkbox
                    .label(S::DISABLED)
                    .from_state
                    .contains(TextStated::COLOR)
            },
            drawn: |r| Ok(Some(CheckboxLook::of(r, true, true)?.label)),
            own: dimmed,
        },
        TwoFlagSite {
            clear: "radio.label(NONE).color",
            both: "radio.label(DISABLED|CHECKED).color",
            other: "radio.label(CHECKED).color",
            also: None,
            alone: |r| {
                r.radio
                    .label(S::DISABLED)
                    .from_state
                    .contains(TextStated::COLOR)
            },
            drawn: |r| Ok(Some(CheckboxLook::radio(r, true, true)?.label)),
            own: dimmed,
        },
        // The mixed box: `INDETERMINATE` kept as `CHECKED` where no rule states it, and
        // `DISABLED` and `HOVER` with it.
        TwoFlagSite {
            clear: "checkbox.indicator(NONE).fill",
            both: "checkbox.indicator(DISABLED|INDETERMINATE).fill",
            other: "checkbox.indicator(DISABLED).fill",
            also: Some("checkbox.indicator(DISABLED|CHECKED).fill"),
            alone: |r| {
                r.checkbox
                    .indicator(MIXED)
                    .from_state
                    .contains(PartStated::FILL)
            },
            drawn: |r| Ok(Some(CheckboxLook::mixed(r, true)?.fill)),
            own: |r, _| Ok(Some(CheckboxLook::of(r, true, true)?.fill)),
        },
        TwoFlagSite {
            clear: "checkbox.indicator(NONE).fill",
            both: "checkbox.indicator(DISABLED|INDETERMINATE).fill",
            other: "checkbox.indicator(INDETERMINATE).fill",
            also: None,
            alone: |r| {
                r.checkbox
                    .indicator(S::DISABLED)
                    .from_state
                    .contains(PartStated::FILL)
            },
            drawn: |r| Ok(Some(CheckboxLook::mixed(r, true)?.fill)),
            own: dimmed,
        },
        TwoFlagSite {
            clear: "checkbox.indicator(NONE).stroke.color",
            both: "checkbox.indicator(DISABLED|INDETERMINATE).stroke.color",
            other: "checkbox.indicator(DISABLED).stroke.color",
            also: Some("checkbox.indicator(DISABLED|CHECKED).stroke.color"),
            alone: |r| {
                r.checkbox
                    .indicator(MIXED)
                    .from_state
                    .contains(PartStated::STROKE)
            },
            drawn: |r| Ok(Some(CheckboxLook::mixed(r, true)?.border)),
            own: |r, _| Ok(Some(CheckboxLook::of(r, true, true)?.border)),
        },
        TwoFlagSite {
            clear: "checkbox.indicator(NONE).stroke.color",
            both: "checkbox.indicator(DISABLED|INDETERMINATE).stroke.color",
            other: "checkbox.indicator(INDETERMINATE).stroke.color",
            also: None,
            alone: |r| {
                r.checkbox
                    .indicator(S::DISABLED)
                    .from_state
                    .contains(PartStated::STROKE)
            },
            drawn: |r| Ok(Some(CheckboxLook::mixed(r, true)?.border)),
            own: on_check,
        },
        TwoFlagSite {
            clear: "checkbox.indicator(NONE).fill",
            both: "checkbox.indicator(HOVER|INDETERMINATE).fill",
            other: "checkbox.indicator(HOVER).fill",
            also: Some("checkbox.indicator(HOVER|CHECKED).fill"),
            alone: |r| {
                r.checkbox
                    .indicator(MIXED)
                    .from_state
                    .contains(PartStated::FILL)
            },
            drawn: |r| Ok(CheckboxLook::mixed(r, false)?.hover_fill),
            own: |r, _| Ok(CheckboxLook::of(r, true, false)?.hover_fill),
        },
        TwoFlagSite {
            clear: "checkbox.indicator(NONE).stroke.color",
            both: "checkbox.indicator(HOVER|INDETERMINATE).stroke.color",
            other: "checkbox.indicator(HOVER).stroke.color",
            also: Some("checkbox.indicator(HOVER|CHECKED).stroke.color"),
            alone: |r| {
                r.checkbox
                    .indicator(MIXED)
                    .from_state
                    .contains(PartStated::STROKE)
            },
            drawn: |r| Ok(CheckboxLook::mixed(r, false)?.hover_border),
            own: |r, _| Ok(CheckboxLook::of(r, true, false)?.hover_border),
        },
        TwoFlagSite {
            clear: "checkbox.indicator(NONE).stroke.color",
            both: "checkbox.indicator(HOVER|INDETERMINATE).stroke.color",
            other: "checkbox.indicator(INDETERMINATE).stroke.color",
            also: None,
            alone: |r| {
                r.checkbox
                    .indicator(S::HOVER)
                    .from_state
                    .contains(PartStated::STROKE)
            },
            drawn: |r| Ok(CheckboxLook::mixed(r, false)?.hover_border),
            own: none,
        },
        TwoFlagSite {
            clear: "checkbox.checkmark(NONE).color",
            both: "checkbox.checkmark(DISABLED|INDETERMINATE).color",
            other: "checkbox.checkmark(DISABLED).color",
            also: Some("checkbox.checkmark(DISABLED|CHECKED).color"),
            alone: |r| {
                r.checkbox
                    .checkmark(MIXED)
                    .from_state
                    .contains(IconStated::COLOR)
            },
            drawn: |r| Ok(Some(CheckboxLook::mixed(r, true)?.mark)),
            own: |r, _| Ok(Some(CheckboxLook::of(r, true, true)?.mark)),
        },
        TwoFlagSite {
            clear: "checkbox.checkmark(NONE).color",
            both: "checkbox.checkmark(DISABLED|INDETERMINATE).color",
            other: "checkbox.checkmark(INDETERMINATE).color",
            also: None,
            alone: |r| {
                r.checkbox
                    .checkmark(S::DISABLED)
                    .from_state
                    .contains(IconStated::COLOR)
            },
            drawn: |r| Ok(Some(CheckboxLook::mixed(r, true)?.mark)),
            own: on_check,
        },
        TwoFlagSite {
            clear: "switch.track(NONE).fill",
            both: "switch.track(HOVER|CHECKED).fill",
            other: "switch.track(CHECKED).fill",
            also: None,
            alone: |r| {
                r.switch
                    .track(S::HOVER)
                    .from_state
                    .contains(PartStated::FILL)
            },
            drawn: |r| Ok(SwitchLook::of(r, true, false)?.hover_track),
            // The checked track without the pointer. (ii) checks nothing here:
            // the rule for `CHECKED` makes the hovered checked track the rest
            // one, so a site reading `HOVER|CHECKED` unasked draws it too.
            own: |_, c| Ok(Some(c)),
        },
        TwoFlagSite {
            clear: "switch.track(NONE).fill",
            both: "switch.track(DISABLED|CHECKED).fill",
            other: "switch.track(CHECKED).fill",
            also: None,
            alone: |r| {
                r.switch
                    .track(S::DISABLED)
                    .from_state
                    .contains(PartStated::FILL)
            },
            drawn: |r| Ok(Some(SwitchLook::of(r, true, true)?.track)),
            own: dimmed,
        },
        TwoFlagSite {
            clear: "switch.label(NONE).color",
            both: "switch.label(DISABLED|CHECKED).color",
            other: "switch.label(CHECKED).color",
            also: None,
            alone: |r| {
                r.switch
                    .label(S::DISABLED)
                    .from_state
                    .contains(TextStated::COLOR)
            },
            drawn: |r| Ok(Some(SwitchLook::of(r, true, true)?.label)),
            own: dimmed,
        },
    ]
}

/// 0.8.0 spec §2's two queries at each site of the check box, the radio and the
/// switch ([`two_flag_sites`]), on kde-breeze patched as showcase-support's
/// `home_patch_toml` states a home: the property first stated with no state,
/// so the query with `S` alone lacks its bit; then (i) a rule for `S|T` alone
/// is drawn at `S|T`, and (ii) a rule for `T` alone does not state the value
/// for `S`, and gpui-component's own treatment stays. Where that treatment
/// reads a state the rule for `T` reaches as well, the theme of (ii) also
/// states [`TwoFlagSite::also`] in a third colour, which the own treatment
/// draws and a site reading `S|T` unasked does not. The switch's hovered
/// checked track is the one site (ii) cannot tell apart: the rule for
/// `CHECKED` is its own treatment's colour too.
#[test]
fn a_rule_for_two_flags_states_the_value_for_the_flag_the_connector_treats() -> Result<(), String> {
    use native_theme::{Color, Preset, Theme as NtTheme, ThemeContext, ThemePatch};
    use native_theme_showcase_support::patch::home_patch_toml;
    // The property with no state: the patch of its `NONE` home without the
    // `not_states` that keeps that rule to the rest state, a rule that
    // requires no state.
    let unruled = |toml: String| {
        toml.lines()
            .filter(|line| !line.starts_with("not_states"))
            .map(|line| format!("{line}\n"))
            .collect::<String>()
    };
    let rest = "#102030";
    let patched = |clear: &str, rules: &[(&str, &str)]| {
        let mut r = NtTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let mut tomls = vec![
            home_patch_toml(clear, rest)
                .map(unruled)
                .ok_or(format!("no patch for {clear}"))?,
        ];
        for &(home, colour) in rules {
            tomls.push(home_patch_toml(home, colour).ok_or(format!("no patch for {home}"))?);
        }
        for toml in tomls {
            let patch = ThemePatch::from_toml(&toml).map_err(|e| format!("{toml}: {e:?}"))?;
            r.apply_patch(&patch);
        }
        Ok::<_, String>(r)
    };
    let ruled = Color::from_srgb8(0xa1, 0xb2, 0xc3, 0xff);
    let ruled_hex = "#a1b2c3";
    let third_hex = "#3c5a78";
    let mut faults = Vec::new();
    for site in two_flag_sites() {
        let both = patched(site.clear, &[(site.both, ruled_hex)])?;
        if (site.alone)(&both) {
            faults.push(format!(
                "{}: the bit at the flag alone stays set",
                site.both
            ));
        }
        let drawn = (site.drawn)(&both).map_err(|e| format!("{}: {e:?}", site.both))?;
        if drawn != Some(crate::hsla(ruled)) {
            faults.push(format!("(i) {}: drawn {drawn:?}", site.both));
        }
        let other = match site.also {
            Some(also) => patched(site.clear, &[(site.other, ruled_hex), (also, third_hex)])?,
            None => patched(site.clear, &[(site.other, ruled_hex)])?,
        };
        let drawn = (site.drawn)(&other).map_err(|e| format!("{}: {e:?}", site.other))?;
        let own =
            (site.own)(&other, crate::hsla(ruled)).map_err(|e| format!("{}: {e:?}", site.other))?;
        if site.also.is_some() && own == Some(crate::hsla(ruled)) {
            faults.push(format!(
                "(ii) {} under {}: gpui-component's own {own:?} is the rule's colour",
                site.both, site.other
            ));
        }
        if drawn != own {
            faults.push(format!(
                "(ii) {} under {}: drawn {drawn:?}, not gpui-component's own {own:?}",
                site.both, site.other
            ));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// The mixed box's focus ring by 0.8.0 spec §2's two queries ([`checkbox::mixed_state`]):
/// adwaita with the indicator's ring stated with no state, then (i) a rule
/// for `FOCUS_VISIBLE|INDETERMINATE` makes the mixed box read its ring at
/// `INDETERMINATE`, and (ii) one for `FOCUS_VISIBLE` alone leaves it the
/// checked box's.
#[test]
fn a_mixed_box_reads_its_ring_where_a_rule_for_two_flags_states_it() {
    use native_theme::{
        CheckboxRule, PartPatch, Preset, Theme as NtTheme, ThemeContext, ThemePatch, WidgetState,
    };
    let at = WidgetState::FOCUS_VISIBLE | WidgetState::CHECKED;
    let mixed = WidgetState::FOCUS_VISIBLE | WidgetState::INDETERMINATE;
    let patched = |states: WidgetState| {
        let mut r = NtTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        let ring = |rule: CheckboxRule| {
            ThemePatch::new().checkbox(rule.indicator(PartPatch::new().focus(Some(own_ring()))))
        };
        r.apply_patch(&ring(CheckboxRule::new()));
        r.apply_patch(&ring(CheckboxRule::new().states(states)));
        r
    };
    let both = patched(mixed);
    assert!(
        !both
            .checkbox
            .indicator(WidgetState::INDETERMINATE)
            .from_state
            .contains(native_theme::PartStated::FOCUS),
        "the bit at INDETERMINATE alone stays set"
    );
    assert_eq!(checkbox::mixed_state(&both, at, true), mixed, "(i)");
    let other = patched(WidgetState::FOCUS_VISIBLE);
    assert_eq!(checkbox::mixed_state(&other, at, true), at, "(ii)");
}

// ---------------------------------------------------------------------------
// Split quads, rebuilt from their pieces (`scene_read::rebuild_quads`)
// ---------------------------------------------------------------------------

/// Where the split-quad tests paint, in logical pixels.
fn split_at() -> Bounds<Pixels> {
    Bounds::new(point(px(20.), px(20.)), gpui::size(px(40.), px(30.)))
}

/// What a split-quad test reads: the pieces the last frame recorded at the
/// bounds it painted, the quads `rebuild_quads_checked` rebuilds from them,
/// those bounds in device pixels and the window's scale.
struct Split {
    pieces: Vec<gpui::Quad>,
    rebuilt: Vec<scene_read::Rebuilt>,
    at: Bounds<gpui::ScaledPixels>,
    scale: f32,
}

/// A window whose frame is what `paint` paints, read at `at`
/// ([`scene_read::scene_quad_pieces`]).
fn split_pieces(
    cx: &mut TestAppContext,
    at: Bounds<Pixels>,
    paint: impl Fn(&mut Window) + 'static,
) -> Split {
    split_pieces_at(cx, at, None, paint)
}

/// [`split_pieces`] with the window at `scale` where one is given.
fn split_pieces_at(
    cx: &mut TestAppContext,
    at: Bounds<Pixels>,
    scale: Option<f32>,
    paint: impl Fn(&mut Window) + 'static,
) -> Split {
    let paint: Rc<dyn Fn(&mut Window)> = Rc::new(paint);
    let cx = window_with(
        cx,
        None,
        Box::new(move |_, _| {
            let paint = paint.clone();
            gpui::canvas(|_, _, _| {}, move |_, (), window, _| paint(window))
                .size(px(200.))
                .into_any_element()
        }),
    );
    if let Some(scale) = scale {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let taken = cx.update(|window, _| window.scale_factor());
        assert_eq!(taken, scale, "the window took the scale");
    }
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let at = at.scale(scale);
        let pieces: Vec<gpui::Quad> = scene_read::scene_quad_pieces(window)
            .into_iter()
            .filter(|q| q.bounds == at)
            .collect();
        let rebuilt = scene_read::rebuild_quads_checked(&pieces);
        Split {
            pieces,
            rebuilt,
            at,
            scale,
        }
    })
}

/// The one quad `split` rebuilt, asserted one.
fn one_rebuilt(split: &Split) -> Option<scene_read::Rebuilt> {
    assert_eq!(split.rebuilt.len(), 1, "one quad: {:?}", split.rebuilt);
    split.rebuilt.first().copied()
}

/// A rebuilt quad's look: its fill, border colour, top-left corner radius
/// and border widths (top, right, bottom, left), in device pixels, and
/// whether a mask cut its plain border.
fn rebuilt_look(r: &scene_read::Rebuilt) -> (gpui::Background, gpui::Hsla, f32, [f32; 4], bool) {
    let (q, e) = (r.quad, r.quad.border_widths);
    (
        q.background,
        q.border_color,
        q.corner_radii.top_left.0,
        [e.top.0, e.right.0, e.bottom.0, e.left.0],
        r.clipped_plain_border,
    )
}

/// `paint_quad` of a quad at `at` with every corner `radius` round and
/// every side `width` wide.
fn paint_split(
    window: &mut Window,
    at: Bounds<Pixels>,
    radius: f32,
    fill: gpui::Hsla,
    width: f32,
    border: gpui::Hsla,
) {
    window.paint_quad(gpui::quad(
        at,
        px(radius),
        fill,
        px(width),
        border,
        gpui::BorderStyle::Solid,
    ));
}

/// The bounds and the mask of each rebuilt quad of `split` are its own.
fn assert_in_place(split: &Split, what: &str) {
    for r in &split.rebuilt {
        assert_eq!(r.quad.bounds, split.at, "{what}: {r:?}");
        assert_eq!(r.quad.content_mask.bounds, split.at, "{what}: {r:?}");
    }
}

/// A quad with neither a border nor a corner radius is recorded whole and
/// read as it is.
#[gpui::test]
fn an_unsplit_rectangle_is_read_as_it_is(cx: &mut TestAppContext) {
    let at = split_at();
    let split = split_pieces(cx, at, move |window| {
        window.paint_quad(gpui::fill(at, gpui::red()))
    });
    assert_eq!(split.pieces.len(), 1, "{:?}", split.pieces);
    let Some(r) = one_rebuilt(&split) else { return };
    assert_eq!(
        rebuilt_look(&r),
        (
            gpui::red().into(),
            gpui::transparent_black(),
            0.,
            [0.; 4],
            false
        )
    );
    assert_eq!(r.quad.bounds, split.at);
    assert_eq!(
        Some(r.quad.content_mask.bounds),
        split.pieces.first().map(|q| q.content_mask.bounds),
        "the mask as recorded"
    );
}

/// A rounded fill with no border, recorded as an interior and strips, is
/// read as one quad with its corners.
#[gpui::test]
fn a_rounded_fill_is_rebuilt_from_its_pieces(cx: &mut TestAppContext) {
    let at = split_at();
    let split = split_pieces(cx, at, move |window| {
        paint_split(window, at, 6., gpui::red(), 0., gpui::transparent_black())
    });
    assert!(split.pieces.len() > 1, "split: {:?}", split.pieces);
    let Some(r) = one_rebuilt(&split) else { return };
    assert_eq!(
        rebuilt_look(&r),
        (
            gpui::red().into(),
            gpui::transparent_black(),
            6. * split.scale,
            [0.; 4],
            false
        )
    );
    assert_in_place(&split, "the rounded fill");
}

/// A rounded fill with a border is read as one quad with its corners, its
/// border and its fill.
#[gpui::test]
fn a_rounded_fill_with_a_border_is_rebuilt(cx: &mut TestAppContext) {
    let at = split_at();
    let split = split_pieces(cx, at, move |window| {
        paint_split(window, at, 6., gpui::red(), 2., gpui::blue())
    });
    assert!(split.pieces.len() > 1, "split: {:?}", split.pieces);
    let Some(r) = one_rebuilt(&split) else { return };
    let (w, s) = (2. * split.scale, split.scale);
    assert_eq!(
        rebuilt_look(&r),
        (gpui::red().into(), gpui::blue(), 6. * s, [w; 4], false)
    );
    assert_in_place(&split, "the rounded bordered fill");
}

/// A plain border round a fill, recorded as the fill and four strips in the
/// border colour, is read as one quad with the border's widths.
#[gpui::test]
fn a_plain_border_with_a_fill_is_rebuilt(cx: &mut TestAppContext) {
    let at = split_at();
    let split = split_pieces(cx, at, move |window| {
        paint_split(window, at, 0., gpui::red(), 2., gpui::blue())
    });
    assert_eq!(split.pieces.len(), 5, "{:?}", split.pieces);
    let Some(r) = one_rebuilt(&split) else { return };
    let w = 2. * split.scale;
    assert_eq!(
        rebuilt_look(&r),
        (gpui::red().into(), gpui::blue(), 0., [w; 4], false)
    );
    assert_in_place(&split, "the plain border round a fill");
}

/// A plain border with no fill, recorded as four strips, is read as one
/// quad with no fill.
#[gpui::test]
fn a_plain_border_with_no_fill_is_rebuilt(cx: &mut TestAppContext) {
    let at = split_at();
    let split = split_pieces(cx, at, move |window| {
        paint_split(window, at, 0., gpui::transparent_black(), 2., gpui::blue())
    });
    assert_eq!(split.pieces.len(), 4, "{:?}", split.pieces);
    let Some(r) = one_rebuilt(&split) else { return };
    let w = 2. * split.scale;
    assert_eq!(
        rebuilt_look(&r),
        (gpui::Background::default(), gpui::blue(), 0., [w; 4], false)
    );
    assert_in_place(&split, "the plain border");
}

/// A plain border on one, two or three sides, with a fill or with none, is
/// read as one quad with those sides' widths and none on the others.
#[gpui::test]
fn plain_borders_on_one_two_and_three_sides_are_rebuilt(cx: &mut TestAppContext) {
    let at = split_at();
    // Top, right, bottom and left widths, and the fill.
    for (sides, fill) in [
        ([0., 0., 2., 0.], gpui::transparent_black()),
        ([0., 0., 2., 0.], gpui::red()),
        ([2., 0., 0., 2.], gpui::red()),
        ([2., 0., 0., 2.], gpui::transparent_black()),
        ([2., 2., 0., 2.], gpui::transparent_black()),
        ([2., 2., 0., 2.], gpui::red()),
    ] {
        let split = split_pieces(cx, at, move |window| {
            let [top, right, bottom, left] = sides.map(px);
            window.paint_quad(gpui::quad(
                at,
                px(0.),
                fill,
                gpui::Edges {
                    top,
                    right,
                    bottom,
                    left,
                },
                gpui::blue(),
                gpui::BorderStyle::Solid,
            ))
        });
        let drawn = sides.iter().filter(|w| **w > 0.).count() + usize::from(!fill.is_transparent());
        assert_eq!(split.pieces.len(), drawn, "{sides:?}: {:?}", split.pieces);
        let Some(r) = one_rebuilt(&split) else { return };
        let fill = if fill.is_transparent() {
            gpui::Background::default()
        } else {
            fill.into()
        };
        assert_eq!(
            rebuilt_look(&r),
            (
                fill,
                gpui::blue(),
                0.,
                sides.map(|w| w * split.scale),
                false
            ),
            "{sides:?}"
        );
        assert_eq!(r.quad.bounds, split.at, "{sides:?}");
        // The mask is what shows: with no fill, a bottom edge alone is its
        // strip.
        let shown = if fill.is_transparent() && sides == [0., 0., 2., 0.] {
            Bounds::from_corners(
                point(
                    split.at.left(),
                    split.at.bottom() - gpui::ScaledPixels(2. * split.scale),
                ),
                split.at.bottom_right(),
            )
        } else {
            split.at
        };
        assert_eq!(r.quad.content_mask.bounds, shown, "{sides:?}");
    }
}

/// A plain border an enclosing mask cuts is still one quad, flagged: each
/// side as wide as what shows of its strip, the side cut away none.
#[gpui::test]
fn a_plain_border_a_mask_cuts_is_flagged(cx: &mut TestAppContext) {
    let at = split_at();
    let around = |left: f32, top: f32| gpui::ContentMask {
        bounds: Bounds::from_corners(
            at.origin + point(px(left), px(top)),
            at.bottom_right() + point(px(10.), px(10.)),
        ),
    };
    // The left strip cut away, round a fill.
    let mask = around(10., -10.);
    let split = split_pieces(cx, at, move |window| {
        window.with_content_mask(Some(mask), |window| {
            paint_split(window, at, 0., gpui::red(), 2., gpui::blue())
        })
    });
    let Some(r) = one_rebuilt(&split) else { return };
    let w = 2. * split.scale;
    assert_eq!(
        rebuilt_look(&r),
        (gpui::red().into(), gpui::blue(), 0., [w, w, w, 0.], true),
        "the left strip cut away"
    );
    assert_eq!(
        r.quad.content_mask.bounds,
        Bounds::from_corners(
            point(
                split.at.left() + gpui::ScaledPixels(10. * split.scale),
                split.at.top()
            ),
            split.at.bottom_right()
        ),
        "the mask is what shows"
    );
    // Half the top strip cut away, with no fill.
    let mask = around(-10., 1.);
    let split = split_pieces(cx, at, move |window| {
        window.with_content_mask(Some(mask), |window| {
            paint_split(window, at, 0., gpui::transparent_black(), 2., gpui::blue())
        })
    });
    let Some(r) = one_rebuilt(&split) else { return };
    let s = split.scale;
    assert_eq!(
        rebuilt_look(&r),
        (
            gpui::Background::default(),
            gpui::blue(),
            0.,
            [s, 2. * s, 2. * s, 2. * s],
            true
        ),
        "half the top strip cut away"
    );
    // A mask round the whole quad cuts nothing.
    let mask = around(-10., -10.);
    let split = split_pieces(cx, at, move |window| {
        window.with_content_mask(Some(mask), |window| {
            paint_split(window, at, 0., gpui::red(), 2., gpui::blue())
        })
    });
    let Some(r) = one_rebuilt(&split) else { return };
    assert!(!r.clipped_plain_border, "nothing cut: {r:?}");
}

/// Two quads painted at one bounds with different fills stay two, each
/// with its own fill, the later read later.
#[gpui::test]
fn two_stacked_quads_at_one_bounds_stay_two(cx: &mut TestAppContext) {
    let at = split_at();
    let split = split_pieces(cx, at, move |window| {
        paint_split(window, at, 0., gpui::red(), 2., gpui::blue());
        paint_split(window, at, 0., gpui::green(), 2., gpui::blue());
    });
    assert_eq!(split.pieces.len(), 10, "{:?}", split.pieces);
    let w = 2. * split.scale;
    let looks: Vec<_> = split.rebuilt.iter().map(rebuilt_look).collect();
    assert_eq!(
        looks,
        [
            (gpui::red().into(), gpui::blue(), 0., [w; 4], false),
            (gpui::green().into(), gpui::blue(), 0., [w; 4], false),
        ]
    );
    assert_in_place(&split, "the stacked quads");
}

/// Two identical quads painted at one bounds, as a slider paints its box
/// and its disc, stay two.
#[gpui::test]
fn two_identical_paints_at_one_bounds_stay_two(cx: &mut TestAppContext) {
    let at = split_at();
    let split = split_pieces(cx, at, move |window| {
        for _ in 0..2 {
            paint_split(window, at, 6., gpui::red(), 2., gpui::blue());
        }
    });
    let one = split_pieces(cx, at, move |window| {
        paint_split(window, at, 6., gpui::red(), 2., gpui::blue())
    });
    assert!(one.pieces.len() > 1, "split: {:?}", one.pieces);
    assert_eq!(
        split.pieces.len(),
        2 * one.pieces.len(),
        "each paint split: {:?}",
        split.pieces
    );
    let (w, s) = (2. * split.scale, split.scale);
    let looks: Vec<_> = split.rebuilt.iter().map(rebuilt_look).collect();
    assert_eq!(
        looks,
        [(gpui::red().into(), gpui::blue(), 6. * s, [w; 4], false); 2]
    );
    assert_in_place(&split, "the identical quads");
}

/// A square translucent border over a fill is no plain border: its strips
/// keep the border, and it is read as one quad.
#[gpui::test]
fn a_square_translucent_border_over_a_fill_is_rebuilt(cx: &mut TestAppContext) {
    let at = split_at();
    let border = gpui::blue().opacity(0.5);
    let split = split_pieces(cx, at, move |window| {
        paint_split(window, at, 0., gpui::red(), 2., border)
    });
    assert!(split.pieces.len() > 1, "split: {:?}", split.pieces);
    assert!(
        split.pieces.iter().any(|q| q.border_widths.top.0 > 0.),
        "the strips keep the border: {:?}",
        split.pieces
    );
    let Some(r) = one_rebuilt(&split) else { return };
    let w = 2. * split.scale;
    assert_eq!(
        rebuilt_look(&r),
        (gpui::red().into(), border, 0., [w; 4], false)
    );
    assert_in_place(&split, "the translucent border");
}

/// A rounded border with no fill, recorded as strips alone, is read as one
/// quad with no fill.
#[gpui::test]
fn a_rounded_border_with_no_fill_is_rebuilt_from_its_strips(cx: &mut TestAppContext) {
    let at = split_at();
    let split = split_pieces(cx, at, move |window| {
        paint_split(window, at, 6., gpui::transparent_black(), 2., gpui::blue())
    });
    assert!(split.pieces.len() > 1, "split: {:?}", split.pieces);
    assert!(
        split.pieces.iter().all(|q| q.border_widths.top.0 > 0.),
        "strips alone: {:?}",
        split.pieces
    );
    let Some(r) = one_rebuilt(&split) else { return };
    let (w, s) = (2. * split.scale, split.scale);
    assert_eq!(
        rebuilt_look(&r),
        (
            gpui::transparent_black().into(),
            gpui::blue(),
            6. * s,
            [w; 4],
            false
        )
    );
    assert_in_place(&split, "the rounded border");
}

/// A rounded quad too small for an interior is recorded whole and read as
/// it is.
#[gpui::test]
fn a_quad_with_an_empty_interior_is_recorded_whole(cx: &mut TestAppContext) {
    let at = Bounds::new(point(px(20.), px(20.)), gpui::size(px(2.), px(2.)));
    let split = split_pieces(cx, at, move |window| {
        paint_split(window, at, 1., gpui::red(), 1., gpui::blue())
    });
    assert_eq!(split.pieces.len(), 1, "recorded whole: {:?}", split.pieces);
    let (Some(piece), Some(r)) = (split.pieces.first().copied(), one_rebuilt(&split)) else {
        return;
    };
    let s = split.scale;
    assert_eq!(
        rebuilt_look(&r),
        (gpui::red().into(), gpui::blue(), s, [s; 4], false)
    );
    assert_eq!(r.quad.content_mask.bounds, piece.content_mask.bounds);
    assert_eq!(r.quad.order, piece.order);
}

/// A plain border 2px wide whose strips a mask cuts inside their thickness
/// is one quad, flagged, with the fill it has or none: the left strip cut
/// 1px into it is 1px wide; then the top strip cut at its outer edge and
/// both its ends, with the left and the right strips, is 1px wide too.
#[gpui::test]
fn a_plain_border_a_mask_cuts_inside_its_strips_keeps_its_sides(cx: &mut TestAppContext) {
    let at = split_at();
    // The mask's left and top inset into the quad, its right inset (a
    // negative one lies outside), its bottom 10px outside; the widths each
    // leaves, top, right, bottom and left, in logical pixels.
    for (left, top, right, widths) in [
        (1., -10., -10., [2., 2., 2., 1.]),
        (1., 1., 1., [1., 1., 2., 1.]),
    ] {
        for fill in [gpui::red(), gpui::transparent_black()] {
            let mask = gpui::ContentMask {
                bounds: Bounds::from_corners(
                    at.origin + point(px(left), px(top)),
                    at.bottom_right() + point(px(-right), px(10.)),
                ),
            };
            let split = split_pieces(cx, at, move |window| {
                window.with_content_mask(Some(mask), |window| {
                    paint_split(window, at, 0., fill, 2., gpui::blue())
                })
            });
            let Some(r) = one_rebuilt(&split) else { return };
            let want_fill = if fill.is_transparent() {
                gpui::Background::default()
            } else {
                fill.into()
            };
            assert_eq!(
                rebuilt_look(&r),
                (
                    want_fill,
                    gpui::blue(),
                    0.,
                    widths.map(|w| w * split.scale),
                    true
                ),
                "mask inset {left}, {top}, {right}, fill {fill:?}"
            );
        }
    }
}

/// At a fractional scale a plain border round a fill is rebuilt to its
/// width within one of GPUI Fast's interior grid steps: 2.4px at 1.25 is
/// three device pixels, a width gpui's snapping to device pixels keeps,
/// on bounds that lie on device pixels there.
#[gpui::test]
fn a_plain_border_at_a_fractional_scale_is_rebuilt_to_its_width(cx: &mut TestAppContext) {
    let at = Bounds::new(point(px(20.), px(20.)), gpui::size(px(40.), px(32.)));
    let split = split_pieces_at(cx, at, Some(1.25), move |window| {
        paint_split(window, at, 0., gpui::red(), 2.4, gpui::blue())
    });
    assert_eq!(split.pieces.len(), 5, "{:?}", split.pieces);
    let Some(r) = one_rebuilt(&split) else { return };
    let (fill, border, _, widths, clipped) = rebuilt_look(&r);
    assert_eq!(
        (fill, border, clipped),
        (gpui::red().into(), gpui::blue(), false)
    );
    assert!(
        widths
            .iter()
            .all(|w| (w - 3.).abs() <= scene_read::GRID_STEP),
        "not 3 device pixels within a grid step: {widths:?}"
    );
}
