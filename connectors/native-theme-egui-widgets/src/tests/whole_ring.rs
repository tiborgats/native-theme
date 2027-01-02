//! A ring the theme states on `checkbox.container` and `radio.container` (the 0.8.4 spec, §6, "a
//! `Ring` round `container`"): round the whole control, its label included, at its two offsets.

use std::sync::Arc;

use super::focus_ring::{both_ways, ring_of, rings, row, tab_events};
use super::motion::Scene;
use super::*;

use crate::check_box::CheckBox;
use native_theme_egui::native_theme::{
    CheckboxRule, Color, Corners, FocusIndicator, FocusKind, PartPatch, RadioRule, Stroke,
    ThemePatch, WidgetState as S,
};

/// The ring of these tests, in a colour no part of kde-breeze has.
const RING: (f32, egui::Color32, f32) = (3.0, egui::Color32::from_rgb(255, 0, 255), 3.0);

/// kde-breeze with [`RING`], 3 above and below and `sides` at the sides where given, on both
/// containers, their corners 5 and the ring's own `corners`.
fn ringed_whole(sides: Option<f32>, corners: Option<Corners>) -> NtTheme {
    let (width, _, offset) = RING;
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(width, Color::new(1.0, 0.0, 1.0, 1.0)),
        Stroke::None,
        offset,
        corners,
        None,
    );
    ring.offset_sides = sides;
    let part = PartPatch::new()
        .corners(Corners::uniform(5.0))
        .focus(Some(Arc::new(ring)));
    NtTheme::preset(Preset::KdeBreeze).with_patch(
        ThemePatch::new()
            .checkbox(
                CheckboxRule::new()
                    .states(S::FOCUSED)
                    .container(part.clone()),
            )
            .radio(RadioRule::new().states(S::FOCUSED).container(part)),
    )
}

type Add = fn(&mut egui::Ui) -> egui::Response;

/// egui's and our check box and radio button, chosen and not.
const WAYS: [(&str, Add); 6] = [
    ("egui's check box", |ui| {
        ui.native_scope(Role::Checkbox, RoleVariant::Normal, |ui| {
            ui.checkbox(&mut false, "Label")
        })
        .inner
    }),
    ("our check box", |ui| {
        ui.add(CheckBox::new(&mut false, "Label"))
    }),
    ("our checked box", |ui| {
        ui.add(CheckBox::new(&mut true, "Label"))
    }),
    ("egui's radio button", |ui| {
        ui.native_scope(Role::Radio, RoleVariant::Selected, |ui| {
            ui.radio(true, "Label")
        })
        .inner
    }),
    ("our radio button", |ui| {
        ui.add(RadioButton::new(false, "Label"))
    }),
    ("our chosen radio button", |ui| {
        ui.add(RadioButton::new(true, "Label"))
    }),
];

/// The ring lies round the widget, 7 from its sides and 3 above and below it, with the
/// container's corners grown by 3, left to right and right to left, within its clip; and the
/// indicator has the ring the theme states on it beside that one, round its 16 px where it stands.
/// Without the container's read the ring is the indicator's alone; were the container's drawn in
/// its place, the indicator would have none; without the widgets' word of the indicator's place, from
/// right to left its ring is not round it; without `offset_sides` the container's lies 3 from the
/// sides.
#[test]
fn a_ring_on_the_container_goes_round_box_and_label() -> TestResult {
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    for (name, add) in WAYS {
        let own = ring_of(&if name.contains("radio") {
            r.radio.indicator(S::FOCUS_VISIBLE)
        } else {
            r.checkbox.indicator(S::FOCUS_VISIBLE)
        })?;
        // away from the window's edge, which cuts every ring
        let inside = move |ui: &mut egui::Ui| {
            ui.add_space(20.0);
            add(ui)
        };
        for (rtl, theme) in both_ways(&ringed_whole(Some(7.0), None)) {
            let mut scene = Scene::new(&theme, row(rtl, inside));
            let (out, widget) = scene.at(0.0, tab_events());
            assert!(widget.has_focus(), "{name}");
            let at = widget.rect.expand2(egui::vec2(7.0, 3.0));
            assert_eq!(
                rings(&out, RING),
                [(at, egui::CornerRadius::same(8))],
                "{name}, rtl {rtl}: {:?}",
                widget.rect
            );
            let beside = rings(&out, own);
            let [(ring, _)] = beside.as_slice() else {
                return Err(format!("{name}, rtl {rtl}: the indicator's ring: {beside:?}").into());
            };
            assert_eq!(ring.size(), egui::Vec2::splat(16.0), "{name}, rtl {rtl}");
            // ours mirrors its indicator to the right, which egui's own never does
            let right = rtl && name.starts_with("our");
            assert_eq!(
                ring.center().x > widget.rect.center().x,
                right,
                "{name}, rtl {rtl}: {ring:?} in {:?}",
                widget.rect
            );
            let drawn = at.expand(RING.0 - 0.01);
            let clips: Vec<_> = out
                .shapes
                .iter()
                .filter(|s| as_rect(&s.shape).is_some_and(|s| s.rect == at))
                .map(|s| s.clip_rect)
                .collect();
            assert!(
                clips.iter().all(|clip| clip.contains_rect(drawn)) && !clips.is_empty(),
                "{name}, rtl {rtl}: {drawn:?} cut to {clips:?}"
            );
        }
    }
    Ok(())
}

/// Where the theme states no offset of the sides, the one offset holds on all four; and the
/// ring's own corners, where it states them, are its inner edge's as they are.
#[test]
fn a_container_s_ring_of_one_offset_and_its_own_corners() {
    for (name, add) in WAYS {
        for (rtl, theme) in both_ways(&ringed_whole(None, Some(Corners::uniform(9.0)))) {
            let mut scene = Scene::new(&theme, row(rtl, add));
            let (out, widget) = scene.at(0.0, tab_events());
            assert_eq!(
                rings(&out, RING),
                [(widget.rect.expand(3.0), egui::CornerRadius::same(9))],
                "{name}, rtl {rtl}"
            );
        }
    }
}

/// windows-11 states such a ring on both containers: FocusVisualMargin -7,-3,-7,-3 and a line 2
/// wide, so 5 from the sides and 1 above and below (windows.md E6), its corners 8 where its two
/// lines meet (windows-rows.md W-119), and none on the indicators. Taken from the scheme's ring it
/// would lie 1 from the sides too.
#[test]
fn windows_ring_goes_round_the_whole_control() -> TestResult {
    let windows = NtTheme::preset(Preset::Windows11);
    let r = light(&windows);
    for (name, add) in WAYS {
        let (container, indicator) = if name.contains("radio") {
            (
                r.radio.container(S::FOCUS_VISIBLE),
                r.radio.indicator(S::FOCUS_VISIBLE),
            )
        } else {
            (
                r.checkbox.container(S::FOCUS_VISIBLE),
                r.checkbox.indicator(S::FOCUS_VISIBLE),
            )
        };
        assert_eq!(indicator.focus, None, "{name}");
        let ring = ring_of(&container)?;
        for (rtl, theme) in both_ways(&windows) {
            let mut scene = Scene::new(&theme, row(rtl, add));
            let (out, widget) = scene.at(0.0, tab_events());
            let at = widget.rect.expand2(egui::vec2(5.0, 1.0));
            assert_eq!(
                rings(&out, ring),
                [(at, egui::CornerRadius::same(8))],
                "{name}, rtl {rtl}"
            );
        }
    }
    Ok(())
}

/// A theme that states a ring neither on the indicator nor on the container (material-3) has its
/// one ring round the whole of our check box and radio button, from right to left too, where
/// they name the indicator's place only for a ring of the indicator's own.
#[test]
fn the_scheme_s_ring_goes_round_the_whole_control_both_ways() -> TestResult {
    let material = NtTheme::preset(Preset::Material3);
    let r = light(&material);
    for part in [
        r.checkbox.indicator(S::FOCUS_VISIBLE),
        r.checkbox.container(S::FOCUS_VISIBLE),
        r.radio.indicator(S::FOCUS_VISIBLE),
        r.radio.container(S::FOCUS_VISIBLE),
    ] {
        assert_eq!(part.focus, None, "the case");
    }
    let Stroke::Uniform { width, .. } = r.focus_ring.stroke else {
        return Err("material-3's ring is one line".into());
    };
    let colour = native_theme_egui::focus_ring_color(&r);
    let offset = r.focus_ring.offset;
    let ours: [(&str, Add); 2] = [
        ("our check box", |ui| {
            ui.add(CheckBox::new(&mut false, "Label"))
        }),
        ("our radio button", |ui| {
            ui.add(RadioButton::new(false, "Label"))
        }),
    ];
    for (name, add) in ours {
        for (rtl, theme) in both_ways(&material) {
            let mut scene = Scene::new(&theme, row(rtl, add));
            let (out, widget) = scene.at(0.0, tab_events());
            let at: Vec<_> = rings(&out, (width, colour, offset))
                .into_iter()
                .map(|(at, _)| at)
                .collect();
            assert_eq!(at, [widget.rect.expand(offset)], "{name}, rtl {rtl}");
        }
    }
    Ok(())
}
