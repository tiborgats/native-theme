//! What grows in from `dialog.entrance_scale` (fits.md T1), a window that enters as a dialog
//! does, or from `popover.entrance_scale`, and a layer a caller draws larger or smaller.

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

/// kde-breeze light whose popovers grow from `scale` of their size on GNOME's Bézier curve (past
/// its end, fits.md T1) and go back evenly in 100 ms, resolved with `motion`.
fn growing(motion: MotionPreference, scale: Option<f32>) -> native_theme::ResolvedTheme {
    let theme = Theme::preset(Preset::KdeBreeze).with_transform(move |r| {
        r.popover.entrance_scale = scale;
        r.popover.panel.transition = Some(Transition {
            duration_ms: 266,
            delay_ms: 0,
            timing: Timing::CubicBezier(0.33, 0.71, 0.27, 1.305),
        });
        r.popover.exit_transition = Some(Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Linear,
        });
    });
    theme.resolve(&ThemeContext::light().with_motion(motion))
}

/// Where the arrow's tip of a test's popover is.
const TIP: Pos2 = pos2(60.0, 40.0);

/// A popup of `role` holding one mark, `told` where its arrow's tip is.
fn tipped(ui: &egui::Ui, role: Role, told: bool) {
    Popup::new(
        Id::unique("tipped"),
        ui.ctx().clone(),
        pos2(50.0, 50.0),
        ui.layer_id(),
    )
    .kind(PopupKind::Popup)
    .show(|ui| {
        ui.native_set_style(role, RoleVariant::Normal);
        mark(ui, MARK);
        if told {
            crate::grow_popup_from(ui.ctx(), ui.layer_id(), TIP);
        }
    });
}

/// A popover grows from the size the theme states, nothing included, to its own and past it where
/// the curve is, the arrow's tip where it is, and goes back to that size as it vanishes, also
/// from the size it has where it is closed on its way in. Without the code it fades at its size.
#[test]
fn a_popover_grows_out_of_its_arrows_tip() -> TestResult {
    let installed = |r: &native_theme::ResolvedTheme| -> Result<Context, crate::Unmapped> {
        let ctx = Context::default();
        crate::to_theme(r, r, r, r)?.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        for n in 0..4 {
            pass(&ctx, f64::from(n) * STEP_MS, |_| {});
        }
        Ok(ctx)
    };
    // half a frame of 10 ms on, as egui counts an area's age: at 50, 130 and 200 of 266 ms
    let way = [(45.0, 0.484_669), (125.0, 1.033_508), (195.0, 1.075_18)];
    for first in [0.0_f32, 0.5] {
        for closes_at in [45.0, 400.0] {
            let ctx = installed(&growing(MotionPreference::Full, Some(first)))?;
            let popover = |ui: &mut egui::Ui| tipped(ui, Role::Popover, true);
            // the pass egui measures it in
            pass(&ctx, 1000.0, popover);
            let (_, rest) = pass(&ctx, 2000.0, popover).rects(MARK)[0];
            assert!((rest.width() - 20.0).abs() < 1e-3, "{first}: at rest");

            let ctx = installed(&growing(MotionPreference::Full, Some(first)))?;
            pass(&ctx, 1000.0, popover);
            let check = |drawn: &Pass, size: f32, opacity: f32, what: &str| {
                let (seen, at) = drawn.rects(MARK)[0];
                let times = at.width() / 20.0;
                assert!((times - size).abs() < 1e-3, "{first} {what}: {times}");
                let off = at.center() - (TIP + (rest.center() - TIP) * size);
                assert!(off.length() < 0.02, "{first} {what}: {off} off");
                assert!((seen - opacity).abs() < 0.015, "{first} {what}: {seen}");
                assert!(drawn.repaint, "{first} {what}: on its way");
            };
            let mut from = (1.0, 1.0);
            for (ms, gone) in way.into_iter().filter(|(ms, _)| *ms <= closes_at) {
                let drawn = pass(&ctx, 1000.0 + ms, popover);
                from = (first + (1.0 - first) * gone, f32::min(gone, 1.0));
                check(&drawn, from.0, from.1, &format!("{ms} ms in"));
            }
            if closes_at > 266.0 {
                let (seen, at) = pass(&ctx, 1000.0 + closes_at, popover).rects(MARK)[0];
                assert_eq!((seen, at), (1.0, rest), "{first}: it stands");
                from = (1.0, 1.0);
            }
            for (ms, left) in [(0.0, 1.0), (25.0, 0.75), (50.0, 0.5), (75.0, 0.25)] {
                let drawn = pass(&ctx, 1010.0 + closes_at + ms, |_| {});
                let size = first + (from.0 - first) * left;
                check(&drawn, size, from.1 * left, &format!("{ms} ms out"));
            }
            let gone = pass(&ctx, 1110.0 + closes_at, |_| {});
            assert_eq!(gone.rects(MARK), [], "{first}: gone");
        }
    }

    // nothing grows with no tip told, no size stated, another role, or less motion
    for (role, told, scale, motion) in [
        (Role::Popover, false, Some(0.5), MotionPreference::Full),
        (Role::Popover, true, None, MotionPreference::Full),
        (Role::Popover, true, Some(1.0), MotionPreference::Full),
        (Role::ComboBoxList, true, Some(0.5), MotionPreference::Full),
        (Role::Popover, true, Some(0.5), MotionPreference::Reduced),
    ] {
        let ctx = installed(&growing(motion, scale))?;
        pass(&ctx, 1000.0, |ui| tipped(ui, role, told));
        let drawn = pass(&ctx, 1045.0, |ui| tipped(ui, role, told));
        let (seen, at) = drawn.rects(MARK)[0];
        let what = format!("{role:?} {told} {scale:?} {motion:?}");
        assert_eq!(at.width(), 20.0, "{what}");
        if motion == MotionPreference::Reduced {
            assert_eq!(seen, 1.0, "{what}");
        }
    }
    Ok(())
}

/// A popover opened again on its way back into its arrow's tip grows on from the size and the
/// opacity it has there, above egui's own fade of a popup that appears, to its size. Without the
/// code it starts again from the theme's size and from nothing.
#[test]
fn a_popover_opened_again_on_its_way_out_grows_on() -> TestResult {
    for first in [0.0_f32, 0.5] {
        let r = growing(MotionPreference::Full, Some(first));
        let ctx = Context::default();
        crate::to_theme(&r, &r, &r, &r)?.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        for n in 0..4 {
            pass(&ctx, f64::from(n) * STEP_MS, |_| {});
        }
        let popover = |ui: &mut egui::Ui| tipped(ui, Role::Popover, true);
        pass(&ctx, 1000.0, popover);
        let (_, rest) = pass(&ctx, 2000.0, popover).rects(MARK)[0];
        pass(&ctx, 2010.0, |_| {});
        pass(&ctx, 2050.0, |_| {});
        // the pass egui measures it in, its picture still there, and the one it is drawn in: 55
        // of its 100 ms out
        pass(&ctx, 2060.0, popover);
        let left = 0.45_f32;
        let size = first + (1.0 - first) * left;
        let (seen, at) = pass(&ctx, 2065.0, popover).rects(MARK)[0];
        let times = at.width() / 20.0;
        assert!(seen > left - 0.01 && times > size - 1e-3, "{first}: {at:?}");
        // half a frame of 10 ms on, 50 of the 266 ms in
        let gone = 0.484_669;
        let drawn = pass(&ctx, 2105.0, popover);
        let (seen, at) = drawn.rects(MARK)[0];
        let want = size + (1.0 - size) * gone;
        let times = at.width() / 20.0;
        assert!((times - want).abs() < 1e-3, "{first}: {times}, not {want}");
        let off = at.center() - (TIP + (rest.center() - TIP) * want);
        assert!(off.length() < 0.02, "{first}: {off} off");
        let opacity = left + (1.0 - left) * gone;
        assert!((seen - opacity).abs() < 0.015, "{first}: {seen}");
        assert!(drawn.repaint, "{first}: on its way");
        let (seen, at) = pass(&ctx, 2500.0, popover).rects(MARK)[0];
        assert_eq!((seen, at), (1.0, rest), "{first}: it stands");
    }
    Ok(())
}

/// The bounds of the red mesh among `drawn`'s shapes, in its own space, and the clip it is seen
/// through, in the window's.
fn red_mesh(drawn: &Pass) -> Option<(Rect, Rect)> {
    fn bounds(shape: &egui::Shape) -> Option<Rect> {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().find_map(bounds),
            egui::Shape::Mesh(mesh) => mesh
                .vertices
                .iter()
                .any(|v| v.color.r() > 0 && v.color.g() == 0 && v.color.b() == 0)
                .then(|| mesh.calc_bounds()),
            _ => None,
        }
    }
    drawn
        .shapes
        .iter()
        .find_map(|clipped| Some((bounds(&clipped.shape)?, clipped.clip_rect)))
}

/// A popover that grows and goes back has the whole of its shadow, here a line of 1 round its
/// frame, also where that reaches farther in its own space than the window, drawn as small, does.
/// Without the code the line ends where the window's clip does, its foot and the lower part of its
/// sides missing.
#[test]
fn a_growing_popovers_shadow_is_whole() -> TestResult {
    let mut r = growing(MotionPreference::Full, Some(0.5));
    r.popover.panel.shadows = Some(std::sync::Arc::from([native_theme::ShadowLayer {
        spread: 1.0,
        color: native_theme::Color::new(1.0, 0.0, 0.0, 1.0),
        ..Default::default()
    }]));
    let ctx = Context::default();
    crate::to_theme(&r, &r, &r, &r)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    for n in 0..4 {
        pass(&ctx, f64::from(n) * STEP_MS, |_| {});
    }
    let popover = |ui: &mut egui::Ui| {
        Popup::new(
            Id::unique("tall"),
            ui.ctx().clone(),
            pos2(50.0, 50.0),
            ui.layer_id(),
        )
        .kind(PopupKind::Popup)
        .show(|ui| {
            ui.native_set_style(Role::Popover, RoleVariant::Normal);
            ui.native_frame(crate::Surface::Popover)
                .show(ui, |ui| ui.allocate_space(vec2(60.0, 195.0)));
            crate::grow_popup_from(ui.ctx(), ui.layer_id(), TIP);
        });
    };
    pass(&ctx, 1000.0, popover);
    let on_its_way = pass(&ctx, 1045.0, popover);
    let (rest, window) = red_mesh(&pass(&ctx, 2000.0, popover)).expect("a line");
    assert!(window.contains_rect(rest), "the premise: {rest:?}");
    let leaves = pass(&ctx, 2010.0, |_| {});
    let left = pass(&ctx, 2060.0, |_| {});
    assert!(red_mesh(&leaves).is_some(), "the premise: it vanishes");
    for (drawn, what) in [(&on_its_way, "on its way in"), (&left, "on its way out")] {
        let (line, clip) = red_mesh(drawn).expect("a line");
        assert!(
            rest.bottom() > clip.bottom(),
            "{what}, the premise: {clip:?}"
        );
        let off = (line.min - rest.min).abs() + (line.max - rest.max).abs();
        assert!(off.max_elem() < 1e-3, "{what}: {line:?}, not {rest:?}");
    }
    Ok(())
}

/// A size a popover cannot grow from is noted at its home; nothing, a part and the whole are not,
/// nor is none. Without the note nothing says why the popover only fades.
#[test]
fn a_popovers_scale_that_is_none_is_noted() -> TestResult {
    for (scale, noted) in [
        (Some(-0.5), true),
        (Some(f32::NAN), true),
        (Some(f32::INFINITY), true),
        (Some(0.0), false),
        (Some(0.5), false),
        (Some(1.0), false),
        (None, false),
    ] {
        let r = growing(MotionPreference::Full, scale);
        let atlas = crate::to_theme(&r, &r, &r, &r)?;
        let home = crate::Note::unmapped("popover.entrance_scale");
        assert_eq!(atlas.notes().contains(&home), noted, "{scale:?}");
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
