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
                // the slider where it is drawn: its middle the handle's
                let down = egui::vec2(0.0, knob.y - rail.rect.center().y);
                let want = rail.rect.translate(down).expand(4.0);
                let off = (ring.min - want.min).abs() + (ring.max - want.max).abs();
                assert!(off.max_elem() < 0.1, "{case}: {ring:?}, not {want:?}");
            }
        }
    }
    Ok(())
}
