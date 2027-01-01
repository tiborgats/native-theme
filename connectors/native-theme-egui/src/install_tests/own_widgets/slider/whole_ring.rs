//! The ring a theme states on the whole slider (`slider.container`), as WinUI's does, round egui's
//! own `Slider` and `RangeSlider`.

use std::sync::Arc;

use native_theme::{
    FocusIndicator, FocusKind, InputRule, PartPatch, SliderRule, Stroke, ThemePatch,
};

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

/// Where the focus stands at each Tab through egui's own slider on `stage` in its scope, a
/// `RangeSlider` where `range`, with the widgets laid and what is painted there: the slider and its
/// number, or the first number, the two handles and the last number.
fn stops(mut stage: Stage, range: bool) -> Result<Vec<(Id, Vec<WidgetRect>, Shapes)>, String> {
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

/// The number beside egui's own slider, and either one of a `RangeSlider`, has the ring of
/// `input.field` round its box and not the slider's, and the slider and its handles the slider's
/// alone. Were the scope's word enough for a ring of `slider.container`, it would go round the
/// number too.
#[test]
fn a_number_beside_a_slider_has_a_fields_ring() -> TestResult {
    let magenta = native_theme::Color::new(1.0, 0.0, 1.0, 1.0);
    let stroke = Stroke::uniform(5.0, magenta);
    let ring = FocusIndicator::new(FocusKind::Ring, stroke, Stroke::None, 1.0, None, None);
    let field = InputRule::new()
        .states(native_theme::WidgetState::FOCUSED)
        .field(PartPatch::new().focus(Some(Arc::new(ring))));
    let line = |width| egui::Stroke::new(width, Color32::from_rgb(255, 0, 255));
    for preset in [Preset::Windows11, Preset::Material3] {
        let theme = ringed_whole(preset).with_patch(ThemePatch::new().input(field.clone()));
        for range in [false, true] {
            let mut beside = 0;
            for (stop, widgets, shapes) in stops(Stage::of(&theme)?, range)? {
                let case = format!("{preset:?} {range} {stop:?}");
                let (whole, field) = (rings_of(&shapes, line(3.0)), rings_of(&shapes, line(5.0)));
                let all = numbers(&widgets);
                let Some(number) = all.iter().find(|number| number.id == stop) else {
                    assert_eq!((whole.len(), field.len()), (1, 0), "{case}: the slider");
                    continue;
                };
                assert_eq!(whole, [], "{case}: the number");
                let [at] = field.as_slice() else {
                    return Err(format!("{case}: one ring wanted, {field:?}").into());
                };
                let want = number.rect.expand(1.0);
                let off = (at.min - want.min).abs() + (at.max - want.max).abs();
                assert!(off.max_elem() < 0.1, "{case}: {at:?}, not {want:?}");
                beside += 1;
            }
            assert_eq!(beside, if range { 2 } else { 1 }, "{preset:?} {range}");
        }
    }
    Ok(())
}

/// kde-breeze and adwaita as they are, whose handle states a ring of its own: the number beside
/// egui's slider shows the focus as `input.field` states it, by its ring and by its line, which
/// adwaita has none of. Were the handle's ring the number's, it would stand where the handle's
/// offset puts it; were egui's line left, it would be the scope's `selection.stroke`.
#[test]
fn a_number_shows_the_focus_as_a_field() -> TestResult {
    use super::super::super::{ring_harness, rings_on, seen, watch};
    use crate::plugin::PartRing;
    let layer = egui::LayerId::background();
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let (ctx, atlas, probe) = ring_harness(preset)?;
        ctx.set_theme(egui::Theme::Light);
        watch(&probe, &[layer]);
        let scheme = atlas.scheme(egui::Theme::Light);
        let ring_of = |role| match scheme.part_rings(role, RoleVariant::Normal).get(true) {
            PartRing::Own(Some(ring)) => Ok(ring),
            other => Err(format!(
                "{preset:?} {role:?}: no ring of its own, {other:?}"
            )),
        };
        let (thumb, field) = (ring_of(Role::Slider)?, ring_of(Role::Input)?);
        assert_ne!(thumb.offset, field.offset, "{preset:?}: nothing proved");
        // the last stop is the number, and what the probe saw last is painted there
        let stops = stops(Stage { ctx, time: 0.0 }, false)?;
        let (stop, widgets, _) = stops.last().ok_or("no stop")?;
        let all = numbers(widgets);
        let number = all.iter().find(|number| number.id == *stop);
        let number = number.ok_or("the number has no focus")?.rect;
        let painted = seen(&probe);

        let rings = rings_on(&painted, layer, field.stroke);
        let [ring] = rings.as_slice() else {
            return Err(format!("{preset:?}: one ring wanted, {rings:?}").into());
        };
        let want = number.expand2(vec2(field.sides, field.offset));
        let off = (ring.rect.min - want.min).abs() + (ring.rect.max - want.max).abs();
        assert!(off.max_elem() < 0.1, "{preset:?}: {ring:?}, not {want:?}");

        let line = painted.iter().find_map(|(_, shape)| match shape {
            egui::Shape::Rect(rect)
                if rect.stroke_kind == egui::StrokeKind::Inside
                    && (rect.rect.center() - number.center()).length() < 1.0 =>
            {
                Some(rect.stroke)
            }
            _ => None,
        });
        let part = light(preset).input.field(S::FOCUSED);
        let want = match (stroke_width_of(&part), stroke_color_of(&part)) {
            (Some(width), Some(color)) if width > 0.0 => egui::Stroke::new(width, color),
            _ => egui::Stroke::NONE,
        };
        let egui = scheme
            .cell(Role::Slider, RoleVariant::Normal)
            .visuals
            .selection
            .stroke;
        assert_ne!(want, egui, "{preset:?}: nothing proved");
        assert_eq!(line, Some(want), "{preset:?}: the number's line");
    }
    Ok(())
}

/// windows-11 as it is: the ring of egui's own slider goes round the 32 `slider.container` states
/// across the rail, 2 in above and below and 5 out at the sides, and neither it nor its inner line
/// touches a handle; the number has none, as no text field there has. Round the height egui lays
/// the slider at, both lines would cross the handle.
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
        for (stop, widgets, shapes) in stops(Stage::of(&theme)?, range)? {
            let case = format!("{range} {stop:?}");
            if numbers(&widgets).iter().any(|number| number.id == stop) {
                // a text field, which has no ring there (windows.md E91, W-51)
                assert_eq!(rings_of(&shapes, ring.stroke), [], "{case}: the number");
                continue;
            }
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
