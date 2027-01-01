//! The ring a theme states on the whole slider (`slider.container`), as WinUI's does, round egui's
//! own `Slider` and `RangeSlider`.

use std::sync::Arc;

use native_theme::{FocusIndicator, FocusKind, PartPatch, SliderRule, Stroke, ThemePatch};

use super::*;

/// `preset` with a ring 4 round its whole slider and none round the handle.
fn ringed_whole(preset: Preset) -> Theme {
    let stroke = Stroke::uniform(3.0, native_theme::Color::new(1.0, 0.0, 1.0, 1.0));
    let ring = FocusIndicator::new(FocusKind::Ring, stroke, Stroke::None, 4.0, None, None);
    let rule = SliderRule::new()
        .states(native_theme::WidgetState::FOCUSED)
        .container(PartPatch::new().focus(Some(Arc::new(ring))))
        .thumb(PartPatch::new().focus(None));
    Theme::preset(preset).with_patch(ThemePatch::new().slider(rule))
}

/// Where the focus stands at each Tab through egui's own slider of `theme` in its scope, a
/// `RangeSlider` where `range`, with the widgets laid and what is painted there: the slider and its
/// number, or the first number, the two handles and the last number.
fn stops(theme: &Theme, range: bool) -> Result<Vec<(Id, Vec<WidgetRect>, Shapes)>, String> {
    let mut stage = Stage::of(theme).map_err(|unmapped| format!("{unmapped:?}"))?;
    let (mut low, mut high) = (20.0_f64, 60.0_f64);
    let mut show = |ui: &mut Ui| {
        ui.native_scope(Role::Slider, RoleVariant::Normal, |ui| {
            if range {
                ui.add(egui::RangeSlider::new(&mut low, &mut high, 0.0..=100.0));
            } else {
                ui.add(egui::Slider::new(&mut low, 0.0..=100.0));
            }
            laid(ui)
        })
        .inner
    };
    stage.rest(&mut show);
    let count = if range { 4 } else { 2 };
    let mut stops = Vec::new();
    for _ in 0..count {
        let tab = super::super::super::key_event(egui::Key::Tab, egui::Modifiers::NONE);
        stage.pass(vec![tab], &mut show);
        let (widgets, shapes) = stage.pass(Vec::new(), &mut show);
        let focused = stage.ctx.memory(|m| m.focused()).ok_or("no focus")?;
        stops.push((focused, widgets, shapes));
    }
    Ok(stops)
}

/// The rings of `stroke` in `shapes`, each its inner edge.
fn rings_of(shapes: &Shapes, stroke: egui::Stroke) -> Vec<Rect> {
    let flat = shapes.flat();
    let rings = flat.into_iter().filter_map(|shape| match shape {
        egui::Shape::Rect(rect)
            if rect.stroke_kind == egui::StrokeKind::Outside && rect.stroke == stroke =>
        {
            Some(rect.rect)
        }
        _ => None,
    });
    rings.collect()
}

/// windows-11 as it is: the ring of egui's own slider goes round the 32 `slider.container` states
/// across the rail, 2 in above and below and 5 out at the sides, and neither it nor its inner line
/// touches a handle. Round the height egui lays the slider at, both would cross the handle.
#[test]
fn windows_ring_clears_eguis_handles() -> TestResult {
    let theme = Theme::preset(Preset::Windows11);
    let atlas = theme_atlas(&theme)?;
    let rings = atlas
        .scheme(egui::Theme::Light)
        .part_rings(Role::Slider, RoleVariant::Normal);
    let [_, Some(ring)] = rings.whole else {
        return Err("the slider's container states a ring".into());
    };
    let inner = ring.inner.ok_or("the ring has an inner line")?;
    assert_eq!((ring.offset, ring.sides, inner.width), (-2.0, 5.0, 1.0));
    for range in [false, true] {
        let mut seen = 0;
        for (stop, widgets, shapes) in stops(&theme, range)? {
            if numbers(&widgets).iter().any(|number| number.id == stop) {
                continue;
            }
            let case = format!("{range} {stop:?}");
            let rail = rail(&widgets).ok_or("no slider laid")?;
            let rings = rings_of(&shapes, ring.stroke);
            let [at] = rings.as_slice() else {
                return Err(format!("{case}: one ring wanted, {rings:?}").into());
            };
            // the ring's two lines lie outside what is left
            let clear = at.shrink(inner.width);
            let flat = shapes.flat();
            let knobs: Vec<Rect> = flat
                .into_iter()
                .filter_map(|shape| match shape {
                    egui::Shape::Circle(circle) => {
                        let across = 2.0 * (circle.radius + circle.stroke.width);
                        Some(Rect::from_center_size(circle.center, vec2(across, across)))
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(knobs.len(), if range { 2 } else { 1 }, "{case}: {knobs:?}");
            for knob in knobs {
                let middle = egui::pos2(rail.rect.center().x, knob.center().y);
                let want = Rect::from_center_size(middle, vec2(rail.rect.width(), 32.0));
                let want = want.expand2(vec2(ring.sides, ring.offset));
                let off = (at.min - want.min).abs() + (at.max - want.max).abs();
                assert!(off.max_elem() < 0.1, "{case}: {at:?}, not {want:?}");
                assert!(
                    clear.top() < knob.top()
                        && knob.bottom() < clear.bottom()
                        && clear.contains_rect(knob),
                    "{case}: {knob:?} touches the ring {at:?}"
                );
            }
            seen += 1;
        }
        assert_eq!(seen, if range { 2 } else { 1 }, "{range}");
    }
    Ok(())
}

/// The one ring of `slider.container` goes round the whole slider where it is drawn, by its own
/// offset, from the slider and from either handle of a `RangeSlider`, and none round the handle,
/// whose part states none: under windows-11 and under material-3, which draws the slider lower
/// than egui laid it. Were the container not read, no ring would be drawn; were a handle not told
/// its slider, the ring would go round the handle.
#[test]
fn the_ring_of_a_whole_slider_goes_round_it() -> TestResult {
    let tab = || {
        vec![super::super::super::key_event(
            egui::Key::Tab,
            egui::Modifiers::NONE,
        )]
    };
    for preset in [Preset::Windows11, Preset::Material3] {
        for range in [false, true] {
            let mut stage = Stage::of(&ringed_whole(preset))?;
            let (mut low, mut high) = (20.0_f64, 60.0_f64);
            let mut show = |ui: &mut Ui| {
                ui.native_scope(Role::Slider, RoleVariant::Normal, |ui| {
                    if range {
                        ui.add(egui::RangeSlider::new(&mut low, &mut high, 0.0..=100.0));
                    } else {
                        ui.add(egui::Slider::new(&mut low, 0.0..=100.0));
                    }
                    laid(ui)
                })
                .inner
            };
            let (widgets, _) = stage.rest(&mut show);
            let rail = rail(&widgets).ok_or("no slider laid")?;
            let stops = if range {
                // past the first number
                stage.pass(tab(), &mut show);
                vec![rail.id.with("low"), rail.id.with("high")]
            } else {
                vec![rail.id]
            };
            for stop in stops {
                let (_, shapes) = stage.pass(tab(), &mut show);
                let case = format!("{preset:?} {range} {stop:?}");
                assert_eq!(stage.ctx.memory(|m| m.focused()), Some(stop), "{case}");
                let flat = shapes.flat();
                let rings: Vec<Rect> = flat
                    .iter()
                    .filter_map(|shape| match shape {
                        egui::Shape::Rect(rect)
                            if rect.stroke_kind == egui::StrokeKind::Outside
                                && rect.stroke.width == 3.0 =>
                        {
                            Some(rect.rect)
                        }
                        _ => None,
                    })
                    .collect();
                let [ring] = rings.as_slice() else {
                    return Err(format!("{case}: one ring wanted, {rings:?}").into());
                };
                let knob = flat.iter().find_map(|shape| match shape {
                    egui::Shape::Circle(circle) => Some(circle.center),
                    _ => None,
                });
                let knob = knob.ok_or("no handle painted")?;
                // the slider where it is drawn: its middle the handle's, windows-11's 32 thick
                let thick = match preset {
                    Preset::Windows11 => 32.0,
                    _ => rail.rect.height(),
                };
                assert!(rail.rect.height() <= thick, "{case}: {:?}", rail.rect);
                let middle = egui::pos2(rail.rect.center().x, knob.y);
                let want = Rect::from_center_size(middle, vec2(rail.rect.width(), thick));
                let want = want.expand(4.0);
                let off = (ring.min - want.min).abs() + (ring.max - want.max).abs();
                assert!(off.max_elem() < 0.1, "{case}: {ring:?}, not {want:?}");
            }
        }
    }
    Ok(())
}
