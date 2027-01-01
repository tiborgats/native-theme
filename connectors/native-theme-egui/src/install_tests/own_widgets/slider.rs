//! egui's own `Slider` and `RangeSlider` with their numbers, in the slider's scope: the keyboard's
//! way through them.

use egui::{Id, WidgetRect};

use super::*;

mod shadows;
mod whole_ring;

/// The widgets laid so far on `ui`'s layer.
fn laid(ui: &Ui) -> Vec<WidgetRect> {
    let layer = ui.layer_id();
    ui.ctx()
        .viewport(|v| v.this_pass.widgets.get_layer(layer).copied().collect())
}

/// The slider among `widgets`: it senses drags alone.
fn rail(widgets: &[WidgetRect]) -> Option<WidgetRect> {
    let alone = |w: &&WidgetRect| w.sense.senses_drag() && !w.sense.senses_click();
    widgets.iter().find(alone).copied()
}

/// The boxes of the numbers among `widgets`.
fn numbers(widgets: &[WidgetRect]) -> Vec<WidgetRect> {
    let both = |w: &&WidgetRect| w.sense.senses_drag() && w.sense.senses_click();
    widgets.iter().filter(both).copied().collect()
}

/// Tab goes from a slider to its number and on to what follows, Shift+Tab back the same way, and a
/// `RangeSlider` has its numbers and its handles for stops and not its rail, which answers no key:
/// also where the slider is drawn lower than egui laid it. Were the slider registered a second
/// time after its number, Tab on the number would go back to it, for ever.
#[test]
fn tab_goes_through_a_slider_and_its_numbers_and_on() -> TestResult {
    let mut lowered = 0;
    for preset in [Preset::KdeBreeze, Preset::Material3] {
        for range in [false, true] {
            let mut stage = Stage::of(&Theme::preset(preset))?;
            let (mut low, mut high) = (20.0_f64, 60.0_f64);
            let mut show = |ui: &mut Ui| {
                let widgets = ui
                    .native_scope(Role::Slider, RoleVariant::Normal, |ui| {
                        if range {
                            ui.add(egui::RangeSlider::new(&mut low, &mut high, 0.0..=100.0));
                        } else {
                            ui.add(egui::Slider::new(&mut low, 0.0..=100.0));
                        }
                        laid(ui)
                    })
                    .inner;
                (widgets, ui.button("next").id)
            };
            let ((widgets, next), _) = stage.rest(&mut show);
            let rail = rail(&widgets).ok_or("no slider laid")?;
            let boxes = numbers(&widgets);
            let stops: Vec<Id> = match boxes.as_slice() {
                [number] if !range => vec![rail.id, number.id, next],
                [first, last] if range => vec![
                    first.id,
                    rail.id.with("low"),
                    rail.id.with("high"),
                    last.id,
                    next,
                ],
                _ => return Err(format!("{preset:?} {range}: {boxes:?}").into()),
            };
            let off = |w: &WidgetRect| w.rect.center().y - rail.rect.center().y;
            if boxes.iter().any(|number| off(number) >= 1.0) {
                lowered += 1;
            }
            let mut tab = |modifiers: egui::Modifiers| {
                stage.pass(
                    vec![super::super::key_event(egui::Key::Tab, modifiers)],
                    &mut show,
                );
                // Shift+Tab moves the focus a pass late
                stage.pass(Vec::new(), &mut show);
                stage.ctx.memory(|m| m.focused())
            };
            for stop in &stops {
                let focused = tab(egui::Modifiers::NONE);
                assert_eq!(focused, Some(*stop), "{preset:?} {range}: Tab, {stops:?}");
            }
            for stop in stops.iter().rev().skip(1) {
                let focused = tab(egui::Modifiers::SHIFT);
                assert_eq!(
                    focused,
                    Some(*stop),
                    "{preset:?} {range}: Shift+Tab, {stops:?}"
                );
            }
        }
    }
    assert!(lowered > 0, "no slider is drawn lower: nothing proved");
    Ok(())
}

/// The boxes of the groove and of its filled part: the lineless rectangles lower than `knob` that
/// reach under it.
fn grooves(shapes: &Shapes, knob: &egui::epaint::CircleShape) -> Vec<Rect> {
    shapes
        .flat()
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.stroke.is_empty()
                    && rect.rect.height() < 2.0 * knob.radius
                    && rect.rect.x_range().contains(knob.center.x) =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect()
}

/// A slider in a style of the application's own inside the scope, its handle's fill, its rail's
/// height or its opacity, is moved to the middle of its number as a whole, and its handle keeps
/// the application's fill, whether that was set in a `Ui` of its own or on the scope's. Were the
/// handle known by its colours alone, the first would leave it 5 points above its rail; were those
/// read after the contents, the last would have the theme's fill.
#[test]
fn a_slider_in_the_applications_own_style_is_moved_whole() -> TestResult {
    let own = Color32::from_rgb(255, 0, 0);
    let paint = |ui: &mut Ui| ui.visuals_mut().widgets.inactive.bg_fill = own;
    for (case, filled) in [("fill", true), ("height", false), ("faded", false)]
        .into_iter()
        .chain([("the scope's", true)])
    {
        let mut stage = Stage::of(&Theme::preset(Preset::Material3))?;
        let mut number = 20.0_f64;
        let (widgets, shapes) = stage.rest(|ui| {
            ui.native_scope(Role::Slider, RoleVariant::Normal, |ui| {
                let mut add = |ui: &mut Ui| {
                    ui.add(egui::Slider::new(&mut number, 0.0..=100.0));
                };
                match case {
                    "the scope's" => {
                        paint(ui);
                        add(ui);
                    }
                    "fill" => {
                        ui.scope(|ui| {
                            paint(ui);
                            add(ui);
                        });
                    }
                    "height" => {
                        ui.scope(|ui| {
                            ui.spacing_mut().slider_rail_height += 2.0;
                            add(ui);
                        });
                    }
                    _ => {
                        ui.scope(|ui| {
                            ui.set_opacity(0.5);
                            add(ui);
                        });
                    }
                }
                laid(ui)
            })
            .inner
        });
        let knob = handle(&shapes).ok_or("no handle painted")?;
        let rail = rail(&widgets).ok_or("no slider laid")?;
        let down = knob.center.y - rail.rect.center().y;
        assert!(down > 1.0, "{case}: the handle moved {down}");
        let grooves = grooves(&shapes, &knob);
        assert!(!grooves.is_empty(), "{case}: no rail painted");
        for groove in grooves {
            let off = groove.center().y - knob.center.y;
            assert!(off.abs() < 0.01, "{case}: the rail {off} off the handle");
        }
        if filled {
            assert_eq!(knob.fill, own, "{case}");
        }
    }
    Ok(())
}

/// The focus ring of a `RangeSlider` goes round the handle that has the focus, where the handle is
/// drawn. Were the slider's own place alone told lower, the ring would stand where egui laid the
/// handle, some points above it. The slider shows no numbers and has one after it: egui lays its
/// own rail between its numbers, in the middle of the first, where nothing is moved.
#[test]
fn a_range_sliders_ring_is_round_the_handle_it_draws() -> TestResult {
    let mut stage = Stage::of(&Theme::preset(Preset::Material3))?;
    let (mut low, mut high, mut number) = (20.0_f64, 60.0_f64, 5.0_f64);
    let mut show = |ui: &mut Ui| {
        ui.native_scope(Role::Slider, RoleVariant::Normal, |ui| {
            ui.horizontal(|ui| {
                let slider = egui::RangeSlider::new(&mut low, &mut high, 0.0..=100.0);
                ui.add(slider.show_value(false));
                ui.add(egui::DragValue::new(&mut number));
            });
            laid(ui)
        })
        .inner
    };
    let (widgets, _) = stage.rest(&mut show);
    let rail = rail(&widgets).ok_or("no slider laid")?;
    let tab = || {
        vec![super::super::key_event(
            egui::Key::Tab,
            egui::Modifiers::NONE,
        )]
    };
    for handle in ["low", "high"] {
        let (_, shapes) = stage.pass(tab(), &mut show);
        let focused = stage.ctx.memory(|m| m.focused());
        assert_eq!(focused, Some(rail.id.with(handle)));
        let rings: Vec<Rect> = shapes
            .flat()
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect)
                    if rect.stroke_kind == egui::StrokeKind::Outside
                        && rect.stroke.width > 0.0
                        && rect.fill == Color32::TRANSPARENT =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect();
        let [ring] = rings.as_slice() else {
            return Err(format!("{handle}: one ring wanted, {rings:?}").into());
        };
        let knobs: Vec<Pos2> = shapes
            .flat()
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Circle(circle) => Some(circle.center),
                _ => None,
            })
            .collect();
        let knob = if handle == "low" {
            knobs.first()
        } else {
            knobs.last()
        };
        let knob = knob.ok_or("no handle painted")?;
        assert!(
            knob.y - rail.rect.center().y > 1.0,
            "or the test proves nothing: {knobs:?}"
        );
        let off = ring.center() - *knob;
        assert!(off.abs().max_elem() < 0.5, "{handle}: {off:?} off");
    }
    Ok(())
}

/// While one handle of a `RangeSlider` is dragged, the other, which has the focus, looks focused
/// and not pressed: egui paints both from one entry of its style.
#[test]
fn a_focused_handle_is_not_pressed_while_the_other_is_dragged() -> TestResult {
    let theme = super::super::patched(
        Preset::KdeBreeze,
        "[[widgets.slider.rules]]\nstates = [\"focused\"]\nthumb.fill = \"#ff0000\"\n\n\
         [[widgets.slider.rules]]\nstates = [\"pressed\"]\nthumb.fill = \"#00ff00\"\n",
    )?;
    let mut stage = Stage::of(&theme)?;
    let (mut low, mut high) = (20.0_f64, 60.0_f64);
    let mut show = |ui: &mut Ui| {
        ui.native_scope(Role::Slider, RoleVariant::Normal, |ui| {
            let slider = egui::RangeSlider::new(&mut low, &mut high, 0.0..=100.0);
            ui.add(slider.show_value(false)).id
        })
        .inner
    };
    let fills = |shapes: &Shapes| -> Vec<(Color32, Pos2)> {
        shapes
            .flat()
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Circle(circle) => Some((circle.fill, circle.center)),
                _ => None,
            })
            .collect()
    };
    let (slider, shapes) = stage.rest(&mut show);
    let at = fills(&shapes).first().ok_or("no handle painted")?.1;
    stage.pass(vec![Event::PointerMoved(at)], &mut show);
    stage.pass(vec![button(at, true)], &mut show);
    stage
        .ctx
        .memory_mut(|m| m.request_focus(slider.with("high")));
    let (_, shapes) = stage.rest(&mut show);
    let fills: Vec<Color32> = fills(&shapes).into_iter().map(|(fill, _)| fill).collect();
    assert_eq!(fills, [Color32::GREEN, Color32::RED], "the low, the high");
    Ok(())
}

/// A slider scrolled out of its `ScrollArea`'s view is out of the pointer's reach: a press on the
/// button that stands where it would be leaves its value. Were the slider registered a second
/// time in its scope, outside the area's clip, the press would set it.
#[test]
fn a_slider_scrolled_out_of_view_is_not_dragged() -> TestResult {
    let mut stage = Stage::of(&Theme::preset(Preset::Material3))?;
    let mut number = 20.0_f64;
    let mut show = |ui: &mut Ui| {
        let widgets = ui
            .native_scope(Role::Slider, RoleVariant::Normal, |ui| {
                let slider = egui::ScrollArea::vertical()
                    .max_height(80.0)
                    .show(ui, |ui| {
                        ui.add_space(90.0);
                        ui.add(egui::Slider::new(&mut number, 0.0..=100.0)).id
                    })
                    .inner;
                let mut widgets = laid(ui);
                // without the area's own, which sense drags too
                widgets.retain(|w| w.id == slider);
                widgets
            })
            .inner;
        let over = ui.add(egui::Button::new("over it").min_size(vec2(400.0, 80.0)));
        (widgets, over.rect, number)
    };
    let ((widgets, over, _), _) = stage.rest(&mut show);
    let rail = rail(&widgets).ok_or("no slider laid")?;
    let at = rail.rect.right_center() - vec2(5.0, 0.0);
    assert!(over.contains(at), "or the test proves nothing: {over:?}");
    stage.pass(vec![Event::PointerMoved(at)], &mut show);
    stage.pass(vec![button(at, true)], &mut show);
    let ((_, _, pressed), _) = stage.pass(vec![Event::PointerMoved(at)], &mut show);
    assert_eq!(pressed, 20.0);
    Ok(())
}
