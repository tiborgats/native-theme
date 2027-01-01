//! gpui-component's own disabled look beside the connector's: where a theme
//! states none the widgets take it, and where the theme dims, its opacity is
//! not laid over it.

use gpui::Hsla;
use gpui_component::input::{Input, InputState};
use gpui_component::{ActiveTheme as _, Disableable as _};
use native_theme::{Paint, PartPatch, ResolvedTheme, SliderRule, SwitchRule, TextPatch};

use super::dimmed::{Kind, drawn, laid_over, same};
use super::*;

/// The colours gpui-component's controls are drawn in under `r`.
#[derive(Clone, Copy)]
struct Tokens {
    text: Hsla,
    box_line: Hsla,
    box_fill: Hsla,
    checked: Hsla,
    track: Hsla,
    switch_thumb: Hsla,
    bar: Hsla,
    slider_thumb: Hsla,
}

fn tokens(cx: &TestAppContext, r: &ResolvedTheme) -> Tokens {
    let app = cx.clone();
    app.update(|cx| {
        gpui_component::init(cx);
        assert_eq!(crate::apply(r, cx), Ok(()), "the theme maps");
        let t = cx.theme();
        Tokens {
            text: t.foreground,
            box_line: t.muted_foreground,
            box_fill: t.input_background(),
            checked: t.primary,
            track: t.switch,
            switch_thumb: t.switch_thumb,
            bar: t.slider_bar,
            slider_thumb: t.slider_thumb,
        }
    })
}

/// The colours of `kind` in `scene` are those of `want` that are seen, no
/// other one.
fn assert_painted(scene: &[(Kind, Hsla)], kind: Kind, want: &[Hsla], what: &str) {
    let painted: Vec<Hsla> = scene
        .iter()
        .filter(|(k, _)| *k == kind)
        .map(|(_, c)| *c)
        .collect();
    let want: Vec<Hsla> = want.iter().copied().filter(|c| c.a > 0.0).collect();
    assert!(
        want.iter().all(|w| painted.iter().any(|p| same(*p, *w)))
            && painted.iter().all(|p| want.iter().any(|w| same(*p, *w))),
        "{what}, {kind:?}: painted {painted:?}, want {want:?}"
    );
}

/// gpui-component's disabled check box, radio, switch and slider, drawn
/// beside the look [`KitDisabled`] and the slider's fade make of their
/// enabled colours, which the connector's controls take where the theme
/// states none. A change of it upstream shows here. The check mark is not
/// among them: the test window has no icon to paint.
#[gpui::test]
fn gpui_components_disabled_controls_are_as_kit_disabled_has_them(cx: &mut TestAppContext) {
    use gpui_component::{checkbox, radio, slider, switch};
    for preset in [Preset::Adwaita, Preset::Material3] {
        let mut r = preset_resolved(preset, &ThemeContext::light());
        // Tall enough for the test font: it draws a glyph below the end of
        // adwaita's lines, where a label that cuts its text paints none.
        r.typography.line_height_multiplier = 1.5;
        let t = tokens(cx, &r);
        let kit = KitDisabled::of(&r, None);
        let ground = ground_of(&r).expect("a light preset states the window's background");
        for checked in [false, true] {
            let (fill, line) = if checked {
                (t.checked, kit.line(t.checked, t.checked))
            } else {
                (t.box_fill, kit.part(t.box_line))
            };
            let boxed: fn(bool, bool) -> AnyElement = |checked, off| {
                // Its label's box sets lines of 1.25 em of its own and cuts
                // what leaves it, the test font's glyph on a single line.
                checkbox::Checkbox::new("c")
                    .label("Label\nLabel")
                    .checked(checked)
                    .disabled(off)
                    .into_any_element()
            };
            let round: fn(bool, bool) -> AnyElement = |checked, off| {
                radio::Radio::new("r")
                    .label("Label")
                    .checked(checked)
                    .disabled(off)
                    .into_any_element()
            };
            for (name, control) in [("check box", boxed), ("radio", round)] {
                let what = format!("{preset:?}, {name}, checked {checked}");
                let scene = drawn(cx, &r, move |off, _, _| control(checked, off), true);
                assert_painted(&scene, Kind::Quad, &[kit.part(fill), line], &what);
                if cfg!(feature = "gpui-fast") {
                    assert_painted(&scene, Kind::Ink, &[kit.part(t.text)], &what);
                }
            }
            let what = format!("{preset:?}, switch, checked {checked}");
            let scene = drawn(
                cx,
                &r,
                move |off, _, _| {
                    // Its label states no colour and is lettered in the
                    // one of gpui-component's `Root` (1.2.0 `root.rs`).
                    div()
                        .text_color(t.text)
                        .child(
                            switch::Switch::new("s")
                                .label("Label")
                                .checked(checked)
                                .disabled(off),
                        )
                        .into_any_element()
                },
                true,
            );
            let track = if checked { t.checked } else { t.track };
            let thumb = t.switch_thumb.opacity(KIT_DISABLED);
            // The thumb lies on an opaque disc of the ground.
            assert_painted(
                &scene,
                Kind::Quad,
                &[kit.part(track), ground.alpha(1.), thumb],
                &what,
            );
            assert!(
                same(laid_over(ground, thumb), kit.on_fill(track, t.switch_thumb)),
                "{what}: the thumb over its disc"
            );
            if cfg!(feature = "gpui-fast") {
                assert_painted(&scene, Kind::Ink, &[kit.part(t.text)], &what);
            }
        }

        let scene = drawn(
            cx,
            &r,
            |off, window, cx| {
                let state = window.use_keyed_state("slider", cx, |_, _| {
                    SliderState::new().min(0.).max(100.).default_value(50.)
                });
                slider::Slider::new(&state).disabled(off).into_any_element()
            },
            true,
        );
        let enabled = SliderLook {
            track: t.bar.opacity(0.2),
            fill: t.bar,
            thumb_color: t.slider_thumb,
            opacity: KIT_DISABLED,
            ..SliderLook::of(&r, false).expect("the theme states its slider")
        };
        let faded = enabled.faded_over(ground);
        let shown: Vec<Hsla> = scene.iter().map(|(_, c)| *c).collect();
        let what = format!("{preset:?}, slider: {shown:?}");
        let over_any = |under: &[Hsla], want: Hsla| {
            under
                .iter()
                .any(|under| shown.iter().any(|c| same(laid_over(*under, *c), want)))
        };
        assert!(over_any(&[ground], faded.track), "the rail, {what}");
        assert!(over_any(&[faded.track], faded.fill), "the fill, {what}");
        assert!(over_any(&[ground], faded.thumb_color), "the thumb, {what}");
    }
}

/// kde-breeze light with its switch stated for no state and for `CHECKED`
/// alone, each part as it is enabled: no rule states a disabled look.
fn a_switch_without_a_disabled_look() -> ResolvedTheme {
    use native_theme::{PartStated, PartStyle, StyleQuery, ThemePatch};
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let s = r.switch.clone();
    let patch = |part: PartStyle| PartPatch::new().fill(part.fill).stroke(part.stroke);
    let rule = |state: WidgetState| {
        SwitchRule::new()
            .track(patch(s.track(state)))
            .thumb(patch(s.thumb(state)))
            .label(TextPatch::new().color(s.label(state).color))
    };
    r.apply_patch(
        &ThemePatch::new()
            .switch(rule(WidgetState::NONE))
            .switch(rule(WidgetState::CHECKED).states(WidgetState::CHECKED)),
    );
    let asked =
        StyleQuery::new(WidgetState::DISABLED | WidgetState::CHECKED).asking(WidgetState::DISABLED);
    for query in [WidgetState::DISABLED.into(), asked] {
        let track = r.switch.track(query);
        assert!(
            !track.from_state.contains(PartStated::FILL),
            "precondition: no rule for DISABLED is left"
        );
    }
    r
}

/// Where no rule states a switch's disabled look it is gpui-component's: the
/// whole enabled switch at half strength once, its thumb and its lines too,
/// in what it paints as in its look. Where the theme's own opacity dims it
/// each part is as enabled, for that opacity alone; without that the switch
/// would be dimmed twice.
#[gpui::test]
fn a_switch_with_no_disabled_look_is_halved_once(cx: &mut TestAppContext) {
    let r = a_switch_without_a_disabled_look();
    let mut dims = r.clone();
    dims.switch.disabled_opacity = Some(0.4);
    for checked in [false, true] {
        let on = SwitchLook::of(&r, checked, false).expect("the theme states its switch");
        let off = SwitchLook::of(&r, checked, true).expect("the theme states its switch");
        let kit = KitDisabled::of(&r, None);
        assert_eq!(off.opacity, 1., "checked {checked}");
        assert_eq!(off.track, on.track.opacity(0.5), "checked {checked}");
        assert_eq!(off.label, on.label.opacity(0.5), "checked {checked}");
        assert_eq!(off.thumb_color, kit.on_fill(on.track, on.thumb_color));
        assert_ne!(off.thumb_color, on.thumb_color, "checked {checked}");
        let scene = drawn(
            cx,
            &r,
            move |off, _, _| {
                Switch::new("s")
                    .checked(checked)
                    .disabled(off)
                    .into_any_element()
            },
            true,
        );
        let lines = [
            off.track_border.filter(|_| off.track_border_width > px(0.)),
            off.thumb_border.filter(|_| off.thumb_border_width > px(0.)),
        ];
        let lines = lines.into_iter().flatten();
        for want in [off.track, off.thumb_color].into_iter().chain(lines) {
            assert!(
                want.a <= 0.0 || scene.iter().any(|(_, c)| same(*c, want)),
                "checked {checked}: {want:?} is not painted: {scene:?}"
            );
        }

        let own = SwitchLook::of(&dims, checked, true).expect("the theme states its switch");
        assert_eq!(own.opacity, 0.4, "checked {checked}");
        assert_eq!(
            [own.track, own.thumb_color, own.label],
            [on.track, on.thumb_color, on.label],
            "checked {checked}"
        );
    }
}

/// A slider no rule states a disabled fill of is gpui-component's disabled
/// one, the enabled one at half strength; a theme's own opacity below 1 is
/// taken as it is, and a fill stated for one part is the theme's disabled
/// look, which nothing fades.
#[test]
fn a_slider_with_no_disabled_look_is_halved_once() -> crate::Mapped<()> {
    use native_theme::ThemePatch;
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let s = r.slider.clone();
    let fill = |part: native_theme::PartStyle| PartPatch::new().fill(part.fill);
    r.apply_patch(
        &ThemePatch::new().slider(
            SliderRule::new()
                .track(fill(s.track(WidgetState::NONE)))
                .active_track(fill(s.active_track(WidgetState::NONE)))
                .thumb(fill(s.thumb(WidgetState::NONE))),
        ),
    );
    assert_eq!(SliderLook::of(&r, true)?.opacity, 0.5);
    assert_eq!(SliderLook::of(&r, false)?.opacity, 1.);
    r.slider.disabled_opacity = Some(0.4);
    assert_eq!(SliderLook::of(&r, true)?.opacity, 0.4);
    r.slider.disabled_opacity = None;
    let sentinel = native_theme::Color::from_srgb8(0x12, 0x34, 0x56, 0xff);
    r.apply_patch(
        &ThemePatch::new().slider(
            SliderRule::new()
                .states(WidgetState::DISABLED)
                .track(PartPatch::new().fill(Paint::Solid(sentinel))),
        ),
    );
    assert_eq!(SliderLook::of(&r, true)?.opacity, 1.);
    Ok(())
}

/// A disabled `Input` styled by `geometry::input` and `input_fill` shows its
/// line faded once, by the theme's opacity. Without the line `input_fill`
/// carries it is gpui-component's, already halved, faded again.
#[gpui::test]
fn a_disabled_input_styled_by_the_builders_fades_its_line_once(cx: &mut TestAppContext) {
    use gpui_component::StyledExt as _;
    let opacity = 0.5;
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.input.disabled_opacity = Some(opacity);
    let (_, line) = crate::line_of(
        &r.input.field(WidgetState::DISABLED),
        "input.field(DISABLED).stroke.color",
    )
    .expect("precondition: kde-breeze states a disabled field's line");
    let theme = r.clone();
    let scene = drawn(
        cx,
        &r,
        move |off, window, cx| {
            let state = window.use_keyed_state("field", cx, |window, cx| {
                InputState::new(window, cx).default_value("Text")
            });
            let style = crate::geometry::input(&theme).expect("the builder applies");
            let fill = crate::geometry::input_fill(&theme, off).expect("the builder applies");
            Input::new(&state)
                .disabled(off)
                .refine_style(&style)
                .refine_style(&fill)
                .into_any_element()
        },
        true,
    );
    let shows = |want: gpui::Hsla| scene.iter().any(|(_, c)| same(*c, want));
    assert!(shows(line.opacity(opacity)), "{scene:?}");
    assert!(!shows(line.opacity(opacity * 0.5)), "faded twice");
}
