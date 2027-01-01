//! egui's own `Slider` and `RangeSlider` with their numbers, in the slider's scope: the keyboard's
//! way through them.

use egui::{Id, WidgetRect};

use super::*;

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
