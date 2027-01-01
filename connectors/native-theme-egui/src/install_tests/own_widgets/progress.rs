//! egui's own `ProgressBar` in the progress bar's scope.

use super::*;

/// The open lines 2 points wide a pass painted.
fn lines(shapes: &Shapes) -> Vec<Vec<Pos2>> {
    shapes
        .flat()
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Path(path) if !path.closed && path.stroke.width == 2.0 => {
                Some(path.points.clone())
            }
            _ => None,
        })
        .collect()
}

/// An animated bar has no arc turning in the end of its fill, which no theme states, in a bar of
/// the theme's height and in a high one, while it goes on pulsing; a line the application draws
/// over the bar stays. Outside the scope egui's arc is there.
#[test]
fn an_animated_bar_has_no_arc_in_its_end() -> TestResult {
    for height in [None, Some(30.0)] {
        let bar = || {
            let bar = egui::ProgressBar::new(0.5).animate(true);
            match height {
                Some(height) => bar.desired_height(height),
                None => bar,
            }
        };
        let mut stage = Stage::of(&Theme::preset(Preset::KdeBreeze))?;
        let (_, shapes) = stage.rest(|ui| ui.add(bar()));
        assert_eq!(
            lines(&shapes).len(),
            1,
            "{height:?}: egui's own has its arc, or the test proves nothing"
        );
        let mut drawn = Vec::new();
        let ((), shapes) = stage.rest(|ui| {
            ui.native_scope(Role::ProgressBar, RoleVariant::Normal, |ui| {
                let place = ui.add(bar()).rect;
                let at = |step: u8| place.lerp_inside(vec2(f32::from(step) / 19.0, 0.5));
                drawn = (0..20).map(at).collect();
                ui.painter().add(egui::Shape::line(
                    drawn.clone(),
                    egui::Stroke::new(2.0, Color32::RED),
                ));
            });
        });
        assert_eq!(lines(&shapes), [drawn], "{height:?}");
        assert!(
            stage.ctx.requested_repaint_last_pass(),
            "{height:?}: the fill goes on pulsing"
        );
    }
    Ok(())
}
