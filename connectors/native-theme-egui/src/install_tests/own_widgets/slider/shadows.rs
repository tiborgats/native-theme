//! The layers `slider.thumb` states round the handle of egui's own `Slider` and `RangeSlider`.

use egui::epaint::CircleShape;

use super::*;

/// The place of the mesh `shape` is, `None` for any other.
fn mesh(shape: &egui::Shape) -> Option<Rect> {
    match shape {
        egui::Shape::Mesh(mesh) => Some(mesh.calc_bounds()),
        _ => None,
    }
}

/// Every handle of `shapes` with the place of the mesh painted right before it, and that of any
/// painted right after it which is not the next handle's.
fn handles(shapes: &Shapes) -> Vec<(CircleShape, [Option<Rect>; 2])> {
    let flat = shapes.flat();
    let circle = |n: usize| match flat.get(n) {
        Some(egui::Shape::Circle(circle)) => Some(*circle),
        _ => None,
    };
    let place = |n: usize| flat.get(n).and_then(|shape| mesh(shape));
    (0..flat.len())
        .filter_map(|n| {
            let under = n.checked_sub(1).and_then(place);
            let over = place(n + 1).filter(|_| circle(n + 2).is_none());
            Some((circle(n)?, [under, over]))
        })
        .collect()
}

/// Whether each handle of `shapes`, seen through `clip`, has the outer layers `r` states for it in
/// `state` right under it and nothing over it, and none where it states none.
fn cast_as_stated(
    r: &ResolvedTheme,
    state: S,
    (clip, shapes): &(Rect, Shapes),
    case: &str,
) -> TestResult {
    let part = r.slider.thumb(state);
    let layers = part.shadows.as_deref().unwrap_or_default();
    let handles = handles(shapes);
    assert!(!handles.is_empty(), "{case}: no handle painted");
    for (handle, [got, over]) in handles {
        let across = 2.0 * (handle.radius + handle.stroke.width);
        let place = Rect::from_center_size(handle.center, vec2(across, across));
        let under = crate::Under {
            pixels_per_point: 1.0,
            feather: 1.0,
            cover: crate::edge_cover(handle.fill, handle.stroke.width, handle.stroke, 1.0),
            clip: *clip,
        };
        let want = crate::shadow_shape(place, [f32::INFINITY; 4], layers, false, under);
        match (got, mesh(&want)) {
            (None, None) => {}
            (Some(got), Some(want)) => {
                let (low, high) = ((got.min - want.min).abs(), (got.max - want.max).abs());
                let off = low.max_elem().max(high.max_elem());
                assert!(off < 0.01, "{case}: {got:?}, not {want:?}");
            }
            (got, want) => return Err(format!("{case}: {got:?}, not {want:?}").into()),
        }
        assert_eq!(over, None, "{case}: no inner layer is stated");
    }
    Ok(())
}

/// The handle of egui's own slider, and both of a `RangeSlider`, cast the layers the theme states
/// at rest, under the pointer, held and disabled: kde-breeze's shade, to the right of the handle
/// and below it, in all of them but held (kde-more.md K8), macOS 26's shadow in all but disabled
/// (measured/macos-rows.md MAC-60.42). Without the code nothing lies under a handle but its rail.
#[test]
fn eguis_own_handle_casts_the_stated_layers() -> TestResult {
    for (preset, not_in) in [
        (Preset::KdeBreeze, S::HOVER | S::PRESSED),
        (Preset::MacosTahoe, S::DISABLED),
    ] {
        let r = light(preset);
        for state in [S::NONE, S::HOVER, S::HOVER | S::PRESSED, S::DISABLED] {
            let part = r.slider.thumb(state);
            let stated = part.shadows.as_deref().is_some_and(|l| !l.is_empty());
            assert_eq!(stated, state != not_in, "{preset:?} {state:?}: the premise");
        }
        for range in [false, true] {
            let (mut low, mut high) = (20.0_f64, 60.0_f64);
            let mut show = |ui: &mut Ui, variant: RoleVariant| {
                ui.native_scope(Role::Slider, variant, |ui| {
                    let on = variant != RoleVariant::Disabled;
                    if range {
                        let slider = egui::RangeSlider::new(&mut low, &mut high, 0.0..=100.0);
                        ui.add_enabled(on, slider.show_value(false));
                    } else {
                        ui.add_enabled(on, egui::Slider::new(&mut low, 0.0..=100.0));
                    }
                    ui.clip_rect()
                })
                .inner
            };
            let case = |what: &str| format!("{preset:?}, a range: {range}, {what}");
            let normal = RoleVariant::Normal;
            let mut stage = Stage::of(&Theme::preset(preset))?;
            let painted = stage.rest(|ui| show(ui, normal));
            cast_as_stated(&r, S::NONE, &painted, &case("at rest"))?;
            // of two handles the pointer is on one alone, and the other stays at rest
            if !range {
                let at = handle(&painted.1).ok_or("no handle painted")?.center;
                stage.pass(vec![Event::PointerMoved(at)], |ui| show(ui, normal));
                let painted = stage.rest(|ui| show(ui, normal));
                cast_as_stated(&r, S::HOVER, &painted, &case("hovered"))?;
                stage.pass(vec![button(at, true)], |ui| show(ui, normal));
                let painted = stage.rest(|ui| show(ui, normal));
                cast_as_stated(&r, S::HOVER | S::PRESSED, &painted, &case("held"))?;
            }
            let mut stage = Stage::of(&Theme::preset(preset))?;
            let painted = stage.rest(|ui| show(ui, RoleVariant::Disabled));
            cast_as_stated(&r, S::DISABLED, &painted, &case("disabled"))?;
        }
    }
    Ok(())
}

/// A handle in the application's own fill is the application's, and casts none. Were the layers
/// drawn whatever the handle's look, it would cast the theme's.
#[test]
fn a_handle_of_the_applications_own_casts_none() -> TestResult {
    let mut stage = Stage::of(&Theme::preset(Preset::KdeBreeze))?;
    let mut number = 20.0_f64;
    let (_, shapes) = stage.rest(|ui| {
        ui.native_scope(Role::Slider, RoleVariant::Normal, |ui| {
            ui.visuals_mut().widgets.inactive.bg_fill = Color32::from_rgb(255, 0, 0);
            ui.add(egui::Slider::new(&mut number, 0.0..=100.0));
        });
    });
    let handles = handles(&shapes);
    let [(_, around)] = handles.as_slice() else {
        return Err(format!("one handle wanted, {handles:?}").into());
    };
    assert_eq!(*around, [None, None]);
    Ok(())
}
