//! What grows in from `dialog.entrance_scale` (fits.md T1): a window that enters as a dialog
//! does, and a layer a caller draws larger or smaller.

use super::*;

use native_theme::{DialogEntranceStyle, Timing, Transition};

/// kde-breeze light, entering as GNOME's dialog does by its Bézier curve (fits.md T1), from
/// `scale` of its size, installed.
fn grows(motion: MotionPreference, scale: Option<f32>) -> Result<Context, crate::Unmapped> {
    let theme = Theme::preset(Preset::KdeBreeze).with_transform(move |r| {
        r.dialog.entrance = Some(DialogEntranceStyle::ScaleFade);
        r.dialog.entrance_scale = scale;
        r.dialog.entrance_transition = Some(Transition {
            duration_ms: 266,
            delay_ms: 0,
            timing: Timing::CubicBezier(0.33, 0.71, 0.27, 1.305),
        });
    });
    let light = theme.resolve(&ThemeContext::light().with_motion(motion));
    let ctx = Context::default();
    crate::to_theme(&light, &light, &light, &light)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    for n in 0..4 {
        pass(&ctx, f64::from(n) * STEP_MS, |_| {});
    }
    Ok(ctx)
}

/// A window of one mark that enters as the theme's dialogs do, and its middle.
fn window(ui: &egui::Ui, middle: &mut Option<Pos2>) {
    let shown = egui::Window::new("w").show(ui.ctx(), |ui| {
        ui.native_entrance();
        mark(ui, MARK);
    });
    *middle = shown.map(|shown| shown.response.rect.center());
}

/// The window grows from 0.8 of its size about its middle on GNOME's curve, past its size, and
/// fades in beside it; at its end it stands at its size. Under less motion, and with no scale
/// stated, it is never of another size. Without the code it is not in any case.
#[test]
fn a_window_grows_in_as_the_dialog_does() -> TestResult {
    let mut middle = None;
    for (motion, scale) in [
        (MotionPreference::Full, Some(0.8)),
        (MotionPreference::Full, None),
        (MotionPreference::Reduced, Some(0.8)),
    ] {
        let ctx = grows(motion, scale)?;
        // the pass egui measures the window in
        pass(&ctx, 1000.0, |ui| window(ui, &mut middle));
        let ends = pass(&ctx, 1000.0 + 400.0, |ui| window(ui, &mut middle));
        let rest = ends.rects(MARK)[0].1;
        assert!((rest.width() - 20.0).abs() < 1e-3, "{motion:?}: at rest");

        let ctx = grows(motion, scale)?;
        pass(&ctx, 1000.0, |ui| window(ui, &mut middle));
        // half a frame of 10 ms on, as egui counts an area's age: at 50, 130 and 200 of 266 ms
        for (ms, gone) in [(45.0, 0.484_669), (125.0, 1.033_508), (195.0, 1.075_18)] {
            let drawn = pass(&ctx, 1000.0 + ms, |ui| window(ui, &mut middle));
            let (_, at) = drawn.rects(MARK)[0];
            let moves = motion == MotionPreference::Full && scale.is_some();
            let want = if moves { 0.8 + 0.2 * gone } else { 1.0 };
            let times = at.width() / 20.0;
            assert!(
                (times - want).abs() < 1e-3,
                "{motion:?} {scale:?} {ms}: {times}, not {want}"
            );
            let about = middle.unwrap();
            let way = about + (rest.center() - about) * want;
            let off = (at.center() - way).length();
            assert!(off < 0.02, "{motion:?} {scale:?} {ms}: {off} off");
        }
    }
    Ok(())
}

/// Where the theme states a fade of its own, the window's opacity follows it while its size
/// follows the entrance, and the next frame is asked for until both are over; a fade of which no
/// curve can be drawn is noted at its home. Without the code it is opaque long before.
#[test]
fn a_window_fades_in_by_its_own_transition() -> TestResult {
    let light = |timing| {
        let theme = Theme::preset(Preset::KdeBreeze).with_transform(move |r| {
            let over = |duration_ms, timing| {
                Some(Transition {
                    duration_ms,
                    delay_ms: 0,
                    timing,
                })
            };
            r.dialog.entrance = Some(DialogEntranceStyle::ScaleFade);
            r.dialog.entrance_scale = Some(0.8);
            r.dialog.entrance_transition = over(200, Timing::Linear);
            r.dialog.entrance_fade_transition = over(1000, timing);
        });
        theme.resolve(&ThemeContext::light())
    };
    let r = light(Timing::Linear);
    let ctx = Context::default();
    crate::to_theme(&r, &r, &r, &r)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    for n in 0..4 {
        pass(&ctx, f64::from(n) * STEP_MS, |_| {});
    }
    let mut middle = None;
    pass(&ctx, 1000.0, |ui| window(ui, &mut middle));
    // half a frame of 10 ms on, as egui counts an area's age; at 95 and after, egui's own fade
    // is over
    for (ms, size, opacity) in [(95.0, 0.9, 0.1), (495.0, 1.0, 0.5), (895.0, 1.0, 0.9)] {
        let drawn = pass(&ctx, 1000.0 + ms, |ui| window(ui, &mut middle));
        let (seen, at) = drawn.rects(MARK)[0];
        assert!((at.width() / 20.0 - size).abs() < 1e-3, "{ms}: {at:?}");
        assert!((seen - opacity).abs() <= 2.0 / 255.0, "{ms}: {seen}");
        assert!(drawn.repaint, "{ms}: on its way");
    }
    let home = "dialog.entrance_fade_transition";
    for (timing, noted) in [
        (Timing::CubicBezier(1.5, 0.0, 0.5, 1.0), true),
        (Timing::Linear, false),
    ] {
        let r = light(timing);
        let atlas = crate::to_theme(&r, &r, &r, &r)?;
        let has = atlas.notes().contains(&crate::Note::unmapped(home));
        assert_eq!(has, noted, "{timing:?}");
    }
    Ok(())
}

/// A layer drawn larger about a point has that point where it was and every other as much
/// farther from it, and is moved after; with no size given it is as `draw_layer_at` draws it.
/// Without the code the shapes keep their size.
#[test]
fn a_layer_is_drawn_larger_about_a_point() -> TestResult {
    let ctx = settled(MotionPreference::Full)?;
    for (size, left, width) in [
        (Some((pos2(100.0, 50.0), 2.0)), 0.0, 40.0),
        (Some((pos2(100.0, 50.0), 0.5)), 75.0, 10.0),
        (None, 50.0, 20.0),
    ] {
        let drawn = pass(&ctx, 1000.0, |ui| {
            let layer = ui.layer_id();
            let from = ui.ctx().graphics_mut(|g| g.entry(layer).next_idx());
            let rect = Rect::from_min_size(pos2(50.0, 50.0), Vec2::splat(20.0));
            crate::draw_layer_scaled_at(ui.ctx(), (layer, from), 1.0, vec2(3.0, 5.0), size);
            ui.painter().rect_filled(rect, 0.0, MARK);
        });
        let want = Rect::from_min_size(pos2(left + 3.0, 55.0), Vec2::splat(width));
        let at = drawn.rects(MARK)[0].1;
        assert!((at.min - want.min).length() < 1e-3, "{size:?}: {at:?}");
        assert!((at.max - want.max).length() < 1e-3, "{size:?}: {at:?}");
    }
    Ok(())
}
