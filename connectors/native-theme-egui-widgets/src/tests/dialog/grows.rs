//! A dialog that grows in from `dialog.entrance_scale` (fits.md T1 to T3) and shrinks back.

use super::*;

use native_theme_egui::native_theme::{DialogEntranceStyle, MotionPreference, Timing, Transition};

/// kde-breeze, whose panel has a line, entering as GNOME's dialog does (fits.md T2), from `scale`
/// of its size, and leaving evenly in 100 ms.
fn grows(scale: Option<f32>) -> NtTheme {
    NtTheme::preset(Preset::KdeBreeze).with_transform(move |r| {
        let d = &mut r.dialog;
        d.entrance = Some(DialogEntranceStyle::ScaleFade);
        d.entrance_scale = scale;
        d.entrance_transition = Some(Transition {
            duration_ms: 333,
            delay_ms: 0,
            timing: Timing::Spring {
                mass: 1.0,
                stiffness: 505.0,
                damping: 28.0,
            },
        });
        d.exit_transition = Some(Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Linear,
        });
    })
}

/// The panel's alpha and its place as drawn, where the dialog paints one.
fn panel(shown: &Frame) -> Option<(f32, egui::Rect)> {
    let place = shown.panel?;
    shown.out.shapes.iter().find_map(|clipped| {
        flat_shape(clipped.shape.clone())
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Rect(r) if r.rect == place && r.stroke.width > 0.0 => {
                    let drawn = clipped.transform_after_tessellation * r.rect;
                    Some((f32::from(r.fill.a()) / 255.0, drawn))
                }
                _ => None,
            })
    })
}

/// Whether the panel of `shown` is drawn `scale` of its size, about its middle, at `alpha`.
fn check(shown: &Frame, scale: f32, alpha: f32) -> Result<(), String> {
    let place = shown.place()?;
    let (seen, drawn) = panel(shown).ok_or("no panel painted")?;
    let times = drawn.width() / place.width();
    let down = drawn.height() / place.height();
    let moved = (drawn.center() - place.center()).length();
    if (times - scale).abs() < 1e-3
        && (down - scale).abs() < 1e-3
        && moved < 0.01
        && (seen - alpha).abs() <= 1.0 / 255.0
    {
        return Ok(());
    }
    Err(format!(
        "{times} by {down} of its size, {moved} off, at {seen}; not {scale} at {alpha}"
    ))
}

/// GNOME's spring from 0.8 (fits.md T2): the panel grows about its middle, past its size and
/// back, its opacity on the same curve held at 1, while the scrim keeps its place; at 333 ms it
/// stands at its size and nothing asks for a frame. Without the code it fades at its full size.
#[test]
fn the_dialog_grows_in_on_gnomes_spring() -> TestResult {
    let stage = Stage::of(&grows(Some(0.8)));
    // the pass egui measures it in
    let _ = stage.pass(0.0, vec![]);
    // 1 - e^(-14 t) (cos wt + 14/w sin wt), w = sqrt(505 - 14^2): the spring's closed form
    for (ms, gone) in [
        (50.0, 0.378_635),
        (100.0, 0.852_884),
        (150.0, 1.060_01),
        (200.0, 1.074_302),
        (300.0, 1.002_132),
        (333.0, 1.0),
    ] {
        let shown = stage.pass(ms, vec![]);
        check(&shown, 0.8 + 0.2 * gone, f32::min(gone, 1.0)).map_err(|e| format!("{ms}: {e}"))?;
        let scrim = shown.out.shapes.iter().find(|clipped| {
            flat_shape(clipped.shape.clone()).iter().any(|shape| {
                matches!(shape, egui::Shape::Rect(r)
                    if r.rect.min == egui::Pos2::ZERO && r.fill.a() > 0 && r.fill.a() < 255)
            })
        });
        let moved = scrim.ok_or("no scrim")?.transform_after_tessellation;
        assert_eq!(moved, egui::emath::TSTransform::IDENTITY, "{ms}: the scrim");
        if ms < 333.0 {
            assert!(super::super::busy::repaint_delay(&shown.out)?.is_zero());
        }
    }
    // egui paints one frame more than it is asked for
    let _ = stage.pass(340.0, vec![]);
    let still = super::super::busy::repaint_delay(&stage.pass(350.0, vec![]).out)?;
    assert!(!still.is_zero(), "nothing changes any more");
    Ok(())
}

/// Closed, it shrinks to the same scale as it fades, over its own transition, and is gone.
/// Without the code it fades at its full size.
#[test]
fn the_dialog_shrinks_as_it_leaves() -> TestResult {
    let stage = Stage::of(&grows(Some(0.8)));
    let _ = stage.settled();
    stage.open.set(false);
    let _ = stage.pass(0.0, vec![]);
    for (ms, left) in [(25.0, 0.75), (50.0, 0.5), (75.0, 0.25)] {
        let shown = stage.pass(ms, vec![]);
        check(&shown, 0.8 + 0.2 * left, left).map_err(|e| format!("{ms}: {e}"))?;
    }
    let _ = stage.pass(100.0, vec![]);
    assert!(stage.pass(110.0, vec![]).panel.is_none(), "gone");
    Ok(())
}

/// The fade a theme states of its own runs beside the growth, both set off together: ahead of it,
/// as macOS's sheet, behind it, and over at once at 0 ms; the next frame is asked for until both
/// are over; closed, size and opacity go along the one exit from where each stands. Without the
/// code the opacity follows the growth.
#[test]
fn the_dialog_fades_in_by_its_own_transition() -> TestResult {
    let linear = |duration_ms| Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    for (grows_ms, fades_ms) in [(400, 100), (100, 400), (200, 0)] {
        let theme = grows(Some(0.8)).with_transform(move |r| {
            r.dialog.entrance_transition = Some(linear(grows_ms));
            r.dialog.entrance_fade_transition = Some(linear(fades_ms));
        });
        let stage = Stage::of(&theme);
        let _ = stage.pass(0.0, vec![]);
        let at = |ms: f32, whole: u32| (ms / whole.max(1) as f32).min(1.0);
        for ms in [50.0, 100.0, 200.0, 300.0] {
            let shown = stage.pass(f64::from(ms), vec![]);
            let (size, opacity) = (at(ms, grows_ms), at(ms, fades_ms));
            check(&shown, 0.8 + 0.2 * size, opacity)
                .map_err(|e| format!("{grows_ms}, {fades_ms}, {ms}: {e}"))?;
            if size < 1.0 || opacity < 1.0 {
                assert!(super::super::busy::repaint_delay(&shown.out)?.is_zero());
            }
        }
        // closed at 300 ms, half-way out at 350
        let (size, opacity) = (at(300.0, grows_ms), at(300.0, fades_ms));
        stage.open.set(false);
        let _ = stage.pass(300.0, vec![]);
        check(&stage.pass(350.0, vec![]), 0.8 + 0.1 * size, 0.5 * opacity)
            .map_err(|e| format!("{grows_ms}, {fades_ms}, leaving: {e}"))?;
    }
    Ok(())
}

/// The scrim comes by `dialog.scrim_transition`, half its alpha half way, whole after it, beside
/// the panel's own fade, and goes with the panel. Without the code it has the panel's opacity.
#[test]
fn the_scrim_comes_by_its_own_transition() -> TestResult {
    let linear = |duration_ms| Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let theme = grows(Some(0.8)).with_transform(move |r| {
        r.dialog.entrance_transition = Some(linear(100));
        r.dialog.scrim_transition = Some(linear(400));
    });
    let whole = light(&theme).colors.scrim.ok_or("no scrim stated")?;
    let whole = f32::from(crate::reads::to_color32(whole).a());
    let stage = Stage::of(&theme);
    let _ = stage.pass(0.0, vec![]);
    let near = |shown: &Frame, part: f32| -> Result<(), String> {
        let (scrim, _) = shown.scrim().ok_or("no scrim")?;
        let off = (f32::from(scrim.a()) - whole * part).abs();
        (off <= 1.0)
            .then_some(())
            .ok_or_else(|| format!("{scrim:?}, {part} of {whole}"))
    };
    let half = stage.pass(200.0, vec![]);
    near(&half, 0.5)?;
    check(&half, 1.0, 1.0)?;
    near(&stage.pass(400.0, vec![]), 1.0)?;
    stage.open.set(false);
    let _ = stage.pass(500.0, vec![]);
    let leaving = stage.pass(550.0, vec![]);
    near(&leaving, 0.5)?;
    check(&leaving, 0.9, 0.5)?;
    Ok(())
}

/// Closed half-way in, a panel whose way out is its way in turned round is gone after half of it,
/// its scrim, which came in another time, after the whole: the dialog waits for it. Without the
/// code the scrim vanishes with the panel.
#[test]
fn the_dialog_waits_for_its_scrim_as_it_leaves() -> TestResult {
    let linear = |duration_ms| Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let theme = grows(Some(0.8)).with_transform(move |r| {
        r.dialog.entrance_transition = Some(linear(100));
        r.dialog.scrim_transition = Some(linear(60));
    });
    let whole = light(&theme).colors.scrim.ok_or("no scrim stated")?;
    let whole = f32::from(crate::reads::to_color32(whole).a());
    let stage = Stage::of(&theme);
    let _ = stage.pass(0.0, vec![]);
    let _ = stage.pass(50.0, vec![]);
    stage.open.set(false);
    let _ = stage.pass(50.0, vec![]);
    let _ = stage.pass(100.0, vec![]);
    let (scrim, _) = stage.pass(125.0, vec![]).scrim().ok_or("no scrim left")?;
    // 50 of its 60 ms in, then 75 of the 100 out
    let stated = whole * (50.0 / 60.0) * 0.25;
    let off = (f32::from(scrim.a()) - stated).abs();
    assert!(off <= 1.0, "{scrim:?}, not {stated}");
    let _ = stage.pass(150.0, vec![]);
    assert!(stage.pass(160.0, vec![]).panel.is_none(), "gone");
    Ok(())
}

/// A fade of its own of which no curve can be drawn is noted at its home. Without the note nothing
/// says why the dialog is opaque at once.
#[test]
fn a_dialogs_undrawable_fade_is_noted() {
    let home = "dialog.entrance_fade_transition";
    for (timing, noted) in [
        (Timing::CubicBezier(1.5, 0.0, 0.5, 1.0), true),
        (Timing::Linear, false),
    ] {
        let theme = grows(Some(0.8)).with_transform(move |r| {
            r.dialog.entrance_fade_transition = Some(Transition {
                duration_ms: 100,
                delay_ms: 0,
                timing,
            });
        });
        let notes = crate::fills_unmapped(&light(&theme));
        let has = notes.contains(&native_theme_egui::Note::unmapped(home));
        assert_eq!(has, noted, "{notes:?}");
    }
}

/// Closed while it still grows, and opened again while it still shrinks, it goes on from the size
/// and the opacity it has, by the other transition. Without the rule it would jump where it turns:
/// at 100 ms from 0.853 of the way to 0.3, its place on the exit's curve.
#[test]
fn a_dialog_that_turns_goes_on_from_where_it_is() -> TestResult {
    let stage = Stage::of(&grows(Some(0.8)));
    let _ = stage.pass(0.0, vec![]);
    let reached = 0.852_884;
    // evenly in 100 ms, half of it done when it opens again
    let left = 0.5 * reached;
    for (ms, open, gone) in [
        (100.0, true, reached),
        (100.0, false, reached),
        (125.0, false, 0.75 * reached),
        (150.0, false, left),
        (150.0, true, left),
        (200.0, true, left + (1.0 - left) * 0.378_635),
        (250.0, true, left + (1.0 - left) * 0.852_884),
        (483.0, true, 1.0),
    ] {
        stage.open.set(open);
        let shown = stage.pass(ms, vec![]);
        check(&shown, 0.8 + 0.2 * gone, gone).map_err(|e| format!("{ms}, {open}: {e}"))?;
    }
    Ok(())
}

/// Past its size, at 200 ms, a press on the part of the panel that stands over its laid place is a
/// press on the dialog and its click does not close it, also where the button goes up when the
/// panel is back at its size; the same place pressed then is the window's, and there it does.
/// Without the code it closes in all three.
#[test]
fn a_click_on_the_grown_panel_does_not_close_it() -> TestResult {
    for (down, up, closes) in [
        (200.0, 200.0, false),
        (200.0, 340.0, false),
        (1000.0, 1000.0, true),
    ] {
        let mut stage = Stage::of(&grows(Some(0.8)));
        stage.body = egui::vec2(560.0, 60.0);
        let _ = stage.pass(0.0, vec![]);
        let place = stage.pass(150.0, vec![]).place()?;
        // it is drawn 0.2 x 0.0743 larger then
        let over = 0.5 * place.width() * 0.2 * 0.074_302;
        assert!(over > 3.0, "{place:?}");
        let at = place.right_center() + egui::vec2(3.0, 0.0);
        let _ = stage.pass(down, enter(at));
        let _ = stage.pass(down, press(at, true));
        let _ = stage.pass(up, press(at, false));
        assert_eq!(stage.closed.get(), closes, "{down}, {up}");
    }
    Ok(())
}

/// A start scale that is no size above 0 is noted at its home; one that is, and none, are not.
/// Without the note nothing says why the dialog only fades.
#[test]
fn a_scale_that_is_none_is_noted() {
    let bad = [0.0, -0.5, f32::NAN, f32::INFINITY].map(|scale| (Some(scale), 1));
    for (scale, want) in bad.into_iter().chain([(Some(0.8), 0), (None, 0)]) {
        let mut notes = Vec::new();
        crate::dialog::noted(&light(&grows(scale)), &mut notes);
        assert_eq!(notes.len(), want, "{scale:?}: {notes:?}");
    }
}

/// Under less motion the dialog is there at its size at once; where the theme states no scale it
/// fades at its size. Without the limit to what is stated it would shrink to nothing.
#[test]
fn the_dialog_keeps_its_size_without_motion_or_a_scale() -> TestResult {
    for motion in [MotionPreference::Reduced, MotionPreference::None] {
        let atlas = atlas_of(&grows(Some(0.8)), |c| c.with_motion(motion));
        let stage = Stage::on(installed_atlas(&atlas));
        let _ = stage.pass(0.0, vec![]);
        check(&stage.pass(50.0, vec![]), 1.0, 1.0).map_err(|e| format!("{motion:?}: {e}"))?;
    }
    let stage = Stage::of(&grows(None));
    let _ = stage.pass(0.0, vec![]);
    check(&stage.pass(50.0, vec![]), 1.0, 0.378_635)?;
    check(&stage.pass(150.0, vec![]), 1.0, 1.0)?;
    Ok(())
}
