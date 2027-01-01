//! The focus ring at the part that states it: round a whole slider (`slider.container`), round a
//! check box's and a radio button's indicator, and, in `list_models`, `table_current` and
//! `sidebar_models`, round a view's current row; one ring, and none at a part that states none.

use std::sync::Arc;

use super::focus_ring::{both_ways, ring_of, rings, row, tab_events};
use super::motion::Scene;
use super::*;

use crate::check_box::CheckBox;
use crate::slider::RangeSlider;
use native_theme_egui::native_theme::{
    CheckboxRule, Color, Corners, FocusIndicator, FocusKind, FocusTrigger, PartPatch, RadioRule,
    SliderRule, Stroke, ThemePatch, WidgetState as S,
};

/// The ring of these tests, in a colour no part of a preset has: its width and colour.
pub(super) const RING: (f32, egui::Color32) = (3.0, egui::Color32::from_rgb(255, 0, 255));

/// A part that states [`RING`], `offset` out of its box, for a focus by key.
pub(super) fn ringed(offset: f32) -> PartPatch {
    PartPatch::new().focus(Some(Arc::new(ring(offset))))
}

fn ring(offset: f32) -> FocusIndicator {
    FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(RING.0, Color::new(1.0, 0.0, 1.0, 1.0)),
        Stroke::None,
        offset,
        None,
        Some(FocusTrigger::KeyboardOnly),
    )
}

/// A part that states it has no ring.
pub(super) fn unringed() -> PartPatch {
    PartPatch::new().focus(None)
}

/// Every focus ring in `out`, [`RING`]s and the ones the theme `r` states for all controls.
pub(super) fn drawn(out: &egui::FullOutput, r: &Resolved) -> Result<Vec<egui::Rect>, String> {
    let Stroke::Uniform { width, .. } = r.focus_ring.stroke else {
        return Err("the theme's ring is one line".to_owned());
    };
    let global = (width, native_theme_egui::focus_ring_color(r), 0.0);
    let both = [(RING.0, RING.1, 0.0), global];
    let all = both.into_iter().flat_map(|ring| rings(out, ring));
    Ok(all.map(|(rect, _)| rect).collect())
}

/// The ring of `slider.container` goes round the whole slider, 7 from its sides and 4 above and
/// below it, its corners the container's 5 grown by the 4, from a slider's knob and from either
/// knob of a range slider, and the knob, whose part states none, has none. Without the
/// container's read there would be no ring at all, and without the knobs' word of their slider a
/// range slider's would go round the knob.
#[test]
fn a_whole_slider_s_ring_goes_round_it() -> TestResult {
    let mut whole = ring(4.0);
    whole.offset_sides = Some(7.0);
    let rule = SliderRule::new()
        .states(S::FOCUSED)
        .container(
            PartPatch::new()
                .corners(Corners::uniform(5.0))
                .focus(Some(Arc::new(whole))),
        )
        .thumb(unringed());
    let theme = NtTheme::preset(Preset::KdeBreeze).with_patch(ThemePatch::new().slider(rule));
    for (rtl, theme) in both_ways(&theme) {
        let r = light(&theme);
        type Add = fn(&mut egui::Ui) -> egui::Response;
        let ways: [(&str, Add, usize); 3] = [
            (
                "a slider",
                |ui| ui.add(Slider::new(&mut 30.0, 0.0..=100.0)),
                1,
            ),
            (
                "the low knob",
                |ui| ui.add(RangeSlider::new(&mut 20.0, &mut 70.0, 0.0..=100.0)),
                1,
            ),
            (
                "the high knob",
                |ui| ui.add(RangeSlider::new(&mut 20.0, &mut 70.0, 0.0..=100.0)),
                2,
            ),
        ];
        for (name, add, tabs) in ways {
            let mut scene = Scene::new(&theme, row(rtl, add));
            let mut shown = scene.at(0.0, vec![]);
            for i in 0..tabs {
                shown = scene.at(f64::from(u8::try_from(i)?), tab_events());
            }
            let (out, widget) = shown;
            let at = widget.rect.expand2(egui::vec2(7.0, 4.0));
            assert_eq!(drawn(&out, &r)?, [at], "{name}, rtl {rtl}");
            assert_eq!(
                rings(&out, (RING.0, RING.1, 0.0)),
                [(at, egui::CornerRadius::same(9))],
                "{name}, rtl {rtl}"
            );
        }
    }
    Ok(())
}

/// windows-11 as it is: a slider and a range slider are 32 across their rail, the least
/// `slider.container` states, a label beside them, a vertical one 32 wide, the knob in the middle
/// of it; and the ring of a horizontal one, 2 in above and below and 5 out at the sides with its
/// inner line within, goes round every knob and touches none. Were that least thickness not read,
/// the box would be the knob's 22 and the ring would cross the knob.
#[test]
fn windows_slider_ring_clears_the_knob() -> TestResult {
    let theme = NtTheme::preset(Preset::Windows11);
    let r = light(&theme);
    let part = r.slider.container(S::FOCUS_VISIBLE);
    let ring = ring_of(&part)?;
    let focus = part.focus.as_ref().ok_or("the slider states no ring")?;
    let sides = focus.offset_sides.ok_or("no offset at the sides")?;
    let Stroke::Uniform { width: inner, .. } = focus.inner_stroke else {
        return Err("the ring has an inner line".into());
    };
    assert_eq!((ring.0, ring.2, sides, inner), (2.0, -2.0, 5.0, 1.0));
    type Add = fn(&mut egui::Ui) -> egui::Response;
    let ways: [(&str, Add, usize, &[&str]); 3] = [
        (
            "a slider",
            |ui| ui.add(Slider::new(&mut 30.0, 0.0..=100.0)),
            1,
            &["thumb"],
        ),
        (
            "the low knob",
            |ui| ui.add(RangeSlider::new(&mut 20.0, &mut 70.0, 0.0..=100.0)),
            1,
            &["thumb_low", "thumb_high"],
        ),
        (
            "the high knob",
            |ui| ui.add(RangeSlider::new(&mut 20.0, &mut 70.0, 0.0..=100.0)),
            2,
            &["thumb_low", "thumb_high"],
        ),
    ];
    for (rtl, theme) in both_ways(&theme) {
        for (name, add, tabs, knobs) in ways {
            let case = format!("{name}, rtl {rtl}");
            let mut scene = Scene::new(&theme, row(rtl, add));
            let mut shown = scene.at(0.0, vec![]);
            for i in 0..tabs {
                shown = scene.at(f64::from(u8::try_from(i)?), tab_events());
            }
            let (out, widget) = shown;
            assert_eq!(widget.rect.height(), 32.0, "{case}");
            let at = widget.rect.expand2(egui::vec2(sides, ring.2));
            let drawn: Vec<_> = rings(&out, ring).into_iter().map(|(at, _)| at).collect();
            assert_eq!(drawn, [at], "{case}");
            let parts = Parts::of(&widget).ok_or("no parts")?;
            for &knob in knobs {
                let knob = parts.get(knob).ok_or("no knob")?;
                assert!(
                    (knob.center().y - widget.rect.center().y).abs() <= 0.5,
                    "{case}: {knob:?} in {:?}",
                    widget.rect
                );
                // the ring's two lines lie outside what is left
                let clear = at.shrink(inner);
                assert!(
                    clear.top() < knob.top()
                        && knob.bottom() < clear.bottom()
                        && clear.contains_rect(knob),
                    "{case}: {knob:?} touches the ring {at:?}"
                );
            }
        }
    }
    let upright: [(&str, Add, &str); 2] = [
        (
            "a vertical slider",
            |ui| ui.add(Slider::new(&mut 30.0, 0.0..=100.0).vertical()),
            "thumb",
        ),
        (
            "a vertical range slider",
            |ui| ui.add(RangeSlider::new(&mut 20.0, &mut 70.0, 0.0..=100.0).vertical()),
            "thumb_low",
        ),
    ];
    for (name, add, knob) in upright {
        let (_, widget) = Scene::new(&theme, add).at(0.0, vec![]);
        assert_eq!(widget.rect.width(), 32.0, "{name}");
        let knob = Parts::of(&widget).and_then(|parts| parts.get(knob));
        let knob = knob.ok_or("no knob")?;
        assert!(
            (knob.center().x - widget.rect.center().x).abs() <= 0.5,
            "{name}: {knob:?} in {:?}",
            widget.rect
        );
    }
    Ok(())
}

/// macos-tahoe with [`RING`] 3 out of the indicator of its check box and its radio button, as
/// AppKit draws it, and a `container` that states none or nothing: one ring, round the indicator,
/// of egui's widgets and ours. Were the indicator's ring not read, the theme's would go round box
/// and label.
#[test]
fn a_ring_on_the_indicator_is_the_one_ring() -> TestResult {
    type Add = fn(&mut egui::Ui) -> egui::Response;
    let ways: [(&str, Add); 4] = [
        ("egui's check box", |ui| {
            ui.native_scope(Role::Checkbox, RoleVariant::Normal, |ui| {
                ui.checkbox(&mut false, "Label")
            })
            .inner
        }),
        ("our check box", |ui| {
            ui.add(CheckBox::new(&mut false, "Label"))
        }),
        ("egui's radio button", |ui| {
            ui.native_scope(Role::Radio, RoleVariant::Normal, |ui| {
                ui.radio(false, "Label")
            })
            .inner
        }),
        ("our radio button", |ui| {
            ui.add(RadioButton::new(false, "Label"))
        }),
    ];
    for none in [false, true] {
        let mut check = CheckboxRule::new()
            .states(S::FOCUSED)
            .indicator(ringed(3.0));
        let mut radio = RadioRule::new().states(S::FOCUSED).indicator(ringed(3.0));
        if none {
            check = check.container(unringed());
            radio = radio.container(unringed());
        }
        // with full keyboard access, without which Tab passes them by (F2F-1.2)
        let theme = NtTheme::preset(Preset::MacosTahoe)
            .with_patch(ThemePatch::new().checkbox(check).radio(radio))
            .with_transform(|r| r.button.takes_tab = Some(true));
        let r = light(&theme);
        for (name, add) in ways {
            let mut scene = Scene::new(&theme, add);
            let (out, widget) = scene.at(0.0, tab_events());
            assert!(widget.has_focus(), "{name}");
            let case = format!("{name}, the container stating none: {none}");
            let rings = drawn(&out, &r)?;
            let [ring] = rings.as_slice() else {
                return Err(format!("{case}: one ring wanted, {rings:?}").into());
            };
            let inside = ring.shrink(3.0);
            assert!(
                (inside.width() - inside.height()).abs() < 0.1
                    && inside.width() < 0.6 * widget.rect.width(),
                "{case}: {inside:?} in {:?}",
                widget.rect
            );
            assert!(
                (inside.center().y - widget.rect.center().y).abs() <= 1.0
                    && inside.center().x < widget.rect.center().x,
                "{case}: {inside:?} in {:?}",
                widget.rect
            );
        }
    }
    Ok(())
}
