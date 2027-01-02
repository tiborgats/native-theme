//! The shadows of the small parts: a button's, a check box's, a radio
//! button's, a switch's and a slider's handle's, a segment's
//! (`fits.md` S4, S21 to S23).

use native_theme::{
    ButtonRule, CheckboxRule, Color, PartPatch, RadioRule, SegmentedControlRule, ShadowLayer,
    SliderRule, SwitchRule, ThemePatch,
};

use super::scene_read::scene_quads;
use super::*;
use crate::widgets::{Button, Checkbox, Radio, Segment, SegmentedControl, Slider, Switch};

const INK: Color = Color::rgb(1.0, 0.0, 1.0);

/// A widget, of the slider's state where it is a slider.
type Widget = fn(&Entity<SliderState>) -> AnyElement;

/// How many quads of the shadow's ink `widget` paints under `theme`.
fn inked(cx: &TestAppContext, theme: &native_theme::ResolvedTheme, widget: Widget) -> usize {
    let mut app = cx.clone();
    let slider = app.new(|_| SliderState::new().default_value(50.));
    let cx = window_with_preset_resolved(
        &mut app,
        theme,
        Box::new(move |_, _| {
            div()
                .w(px(200.))
                .p(px(20.))
                .child(widget(&slider))
                .into_any_element()
        }),
    );
    repaint(cx);
    cx.update(|window, _| {
        scene_quads(window)
            .iter()
            .filter_map(|quad| quad.background.as_solid())
            .filter(|fill| {
                let fill = fill.to_rgb();
                fill.a > 0.0 && fill.r > 0.99 && fill.g < 0.01 && fill.b > 0.99
            })
            .count()
    })
}

/// Each part draws the shadow its theme states, windows-11's that state none
/// none. Without the slider's handle drawn as its part, a handle whose theme
/// states no line lost its shadow (backlog 226); judged by the radius a
/// pill is written as, a radio button's passed the mesh's bound and its
/// frame was not drawn.
#[gpui::test]
fn each_small_part_casts_the_shadow_its_theme_states(cx: &mut TestAppContext) {
    let shadow = || {
        PartPatch::new().shadows(Some(std::sync::Arc::from([ShadowLayer {
            offset_y: 4.0,
            color: INK,
            ..ShadowLayer::default()
        }])))
    };
    let widgets: [(&str, ThemePatch, Widget); 6] = [
        (
            "button",
            ThemePatch::new().button(ButtonRule::new().body(shadow())),
            |_| Button::new("w").label("Save").into_any_element(),
        ),
        (
            "check box",
            ThemePatch::new().checkbox(CheckboxRule::new().indicator(shadow())),
            |_| Checkbox::new("w").label("Save").into_any_element(),
        ),
        (
            "radio button",
            ThemePatch::new().radio(RadioRule::new().indicator(shadow())),
            |_| Radio::new("w").label("Save").into_any_element(),
        ),
        (
            "switch",
            ThemePatch::new().switch(SwitchRule::new().thumb(shadow())),
            |_| Switch::new("w").into_any_element(),
        ),
        (
            "slider",
            ThemePatch::new().slider(SliderRule::new().thumb(shadow())),
            |state| Slider::new(state).w(px(140.)).into_any_element(),
        ),
        (
            "segment",
            ThemePatch::new().segmented_control(SegmentedControlRule::new().segment(shadow())),
            |_| {
                SegmentedControl::new("w")
                    .segments([Segment::new("One"), Segment::new("Two")])
                    .into_any_element()
            },
        ),
    ];
    for (what, patch, widget) in widgets {
        let mut r = preset_resolved(Preset::Windows11, &ThemeContext::light());
        assert_eq!(inked(cx, &r, widget), 0, "{what}: no shadow stated");
        r.apply_patch(&patch);
        assert!(inked(cx, &r, widget) > 0, "{what}: the stated shadow");
    }
}

/// Whether `part` states a shadow outside its box.
fn casts(part: &native_theme::PartStyle) -> bool {
    part.shadows
        .as_deref()
        .is_some_and(|layers| layers.iter().any(|layer| !layer.inset))
}

/// macos-rows.md MAC-60.42 to MAC-60.44: a macOS slider's and switch's knob
/// casts the shadow its preset states, at rest and held, and none where it
/// states none, disabled or on macOS 12's light switch. Were the knobs
/// painted without their part's shadows, no ink lay below them.
#[gpui::test]
fn a_knob_casts_its_shadow_in_the_states_that_state_it(base: &mut TestAppContext) {
    use super::cast::cut_shadow;
    use gpui::{Modifiers, MouseButton};
    let mut seen = [false; 2];
    for preset in [
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            for (knob, disabled) in [
                ("native-slider-thumb", false),
                ("native-slider-thumb", true),
                ("native-switch-thumb", false),
                ("native-switch-thumb", true),
            ] {
                let slides = knob == "native-slider-thumb";
                let part = |state| {
                    if slides {
                        r.slider.thumb(state)
                    } else {
                        r.switch.thumb(state)
                    }
                };
                let what = format!("{preset:?} {:?} {knob} disabled {disabled}", ctx.scheme);
                let mut app = base.clone();
                let slider = app.new(|_| SliderState::new().default_value(50.));
                let cx = window_with_preset_resolved(
                    &mut app,
                    &r,
                    Box::new(move |_, _| {
                        let widget = if slides {
                            let slider = Slider::new(&slider).disabled(disabled);
                            slider.w(px(140.)).into_any_element()
                        } else {
                            Switch::new("w").disabled(disabled).into_any_element()
                        };
                        div()
                            .w(px(200.))
                            .p(px(40.))
                            .child(widget)
                            .into_any_element()
                    }),
                );
                repaint(cx);
                let b = bounds(cx, knob);
                let (below, _) = cut_shadow(cx, b);
                let at = crate::widgets::checked_disabled(false, disabled);
                let want = casts(&part(at));
                assert_eq!(below.is_some(), want, "{what}: at rest");
                seen[usize::from(want)] = true;
                if disabled {
                    continue;
                }
                cx.simulate_mouse_move(centre(b), None, Modifiers::default());
                cx.simulate_mouse_down(centre(b), MouseButton::Left, Modifiers::default());
                repaint(cx);
                let b = bounds(cx, knob);
                let (below, _) = cut_shadow(cx, b);
                let held = WidgetState::HOVER | WidgetState::PRESSED;
                assert_eq!(below.is_some(), casts(&part(held)), "{what}: held");
            }
        }
    }
    assert_eq!(seen, [true; 2], "precondition: both stated and not");
}
