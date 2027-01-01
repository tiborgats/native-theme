//! A focus ring that comes and goes along the transition its theme states
//! (`FocusIndicator::transition`), GNOME's 200 ms here (the 0.8.4 specification, *Motion*).

use super::*;

use native_theme::{MotionPreference, Theme, ThemeContext, Timing, Transition};

/// kde-breeze light whose buttons are ringed 3 wide in magenta, the ring coming and going by
/// `timing` in 200 ms, resolved with `motion` and installed.
fn ringed(
    timing: Timing,
    motion: MotionPreference,
) -> Result<(egui::Context, crate::ThemeAtlas), crate::Unmapped> {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(3.0, Color::new(1.0, 0.0, 1.0, 1.0)),
        Stroke::None,
        1.0,
        None,
        None,
    );
    ring.transition = Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing,
    });
    let patch = ThemePatch::new().button(
        ButtonRule::new()
            .states(WidgetState::FOCUSED)
            .body(PartPatch::new().focus(Some(Arc::new(ring)))),
    );
    let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
    let light = theme.resolve(&ThemeContext::light().with_motion(motion));
    let atlas = crate::to_theme(&light, &light, &light, &light)?;
    let ctx = super::super::bare_context();
    atlas.install(&ctx);
    Ok((ctx, atlas))
}

/// A pass of two buttons at `time` with `events`: the opacity of each ring in it, 0 to 255, and
/// how long until the repaint it asks for.
fn rings_at(ctx: &egui::Context, time: f64, events: Vec<egui::Event>) -> (Vec<u8>, Duration) {
    let input = egui::RawInput {
        time: Some(time),
        events,
        ..Default::default()
    };
    let out = pass(ctx, input, |ui| {
        let _ = ui.button("one");
        let _ = ui.button("two");
    });
    let rings = out.shapes.iter().filter_map(|s| match &s.shape {
        egui::Shape::Rect(r) if r.stroke.width == 3.0 => Some(r.stroke.color.a()),
        _ => None,
    });
    let delay = out
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map_or(Duration::MAX, |v| v.repaint_delay);
    (rings.collect(), delay)
}

/// Whether the rings `drawn` are as many as `want`, each at its opacity there.
fn near(drawn: &[u8], want: &[u8]) -> bool {
    drawn.len() == want.len() && drawn.iter().zip(want).all(|(a, b)| a.abs_diff(*b) <= 2)
}

/// The ring comes from nothing to its whole opacity in the stated 200 ms, goes from the button
/// the focus leaves as it comes round the one it goes to, and goes where nothing has the focus
/// any more; each frame asks for the next while one is on its way, and none is asked for after.
/// Without the code the ring is there and gone at once.
#[test]
fn a_ring_comes_and_goes_by_its_transition() -> TestResult {
    let (ctx, _) = ringed(Timing::Linear, MotionPreference::Full)?;
    let (drawn, _) = rings_at(&ctx, 0.0, vec![]);
    assert!(drawn.is_empty(), "no focus: {drawn:?}");
    let (drawn, _) = rings_at(&ctx, 1.0, press(egui::Key::Tab));
    assert!(near(&drawn, &[0]), "it sets off from nothing: {drawn:?}");
    for (time, want) in [(1.05, 64), (1.1, 128), (1.15, 191)] {
        let (drawn, delay) = rings_at(&ctx, time, vec![]);
        assert!(near(&drawn, &[want]), "{time}: {drawn:?}, not {want}");
        assert_eq!(delay, Duration::ZERO, "{time}: on its way");
    }
    let (drawn, _) = rings_at(&ctx, 1.2, vec![]);
    assert!(near(&drawn, &[255]), "arrived: {drawn:?}");
    let (_, delay) = rings_at(&ctx, 1.3, vec![]);
    assert_eq!(delay, Duration::MAX, "it stands");

    // egui moves the focus in the key's pass
    let _ = rings_at(&ctx, 2.0, press(egui::Key::Tab));
    let (drawn, _) = rings_at(&ctx, 2.05, vec![]);
    assert!(near(&drawn, &[191, 64]), "one goes, one comes: {drawn:?}");
    let (drawn, _) = rings_at(&ctx, 2.2, vec![]);
    assert!(near(&drawn, &[255]), "one left: {drawn:?}");

    let _ = rings_at(&ctx, 3.0, press(egui::Key::Escape));
    let (drawn, delay) = rings_at(&ctx, 3.1, vec![]);
    assert!(near(&drawn, &[128]), "on its way out: {drawn:?}");
    assert_eq!(delay, Duration::ZERO);
    let (drawn, _) = rings_at(&ctx, 3.2, vec![]);
    assert!(drawn.is_empty(), "gone: {drawn:?}");
    let (drawn, delay) = rings_at(&ctx, 3.3, vec![]);
    assert_eq!((drawn.len(), delay), (0, Duration::MAX), "nothing moves");
    Ok(())
}

/// Under less motion the ring is there and gone at once, and so it is where no curve can be
/// drawn of the transition, which is noted at its home. Without the preference's read the ring
/// would be seen half-way; without the note nothing says why it changes at once.
#[test]
fn a_ring_is_there_at_once_without_motion_or_a_curve() -> TestResult {
    let no_curve = Timing::CubicBezier(1.5, 0.0, 0.5, 1.0);
    for (timing, motion, noted) in [
        (Timing::Linear, MotionPreference::Reduced, false),
        (no_curve, MotionPreference::Full, true),
    ] {
        let (ctx, atlas) = ringed(timing, motion)?;
        let _ = rings_at(&ctx, 0.0, vec![]);
        let (drawn, _) = rings_at(&ctx, 1.0, press(egui::Key::Tab));
        assert!(near(&drawn, &[255]), "{motion:?}: {drawn:?}");
        let _ = rings_at(&ctx, 1.0, vec![]);
        let _ = rings_at(&ctx, 1.0, vec![]);
        let (_, delay) = rings_at(&ctx, 1.1, vec![]);
        assert_eq!(delay, Duration::MAX, "{motion:?}");
        let (drawn, _) = rings_at(&ctx, 2.0, press(egui::Key::Escape));
        assert!(drawn.is_empty(), "{motion:?}: {drawn:?}");
        for home in [
            "button.body(FOCUSED).focus.transition",
            "button.body(FOCUS_VISIBLE).focus.transition",
        ] {
            let has = atlas.notes().contains(&Note::Unmapped { path: home });
            assert_eq!(has, noted, "{motion:?}: {home}");
        }
    }
    Ok(())
}

/// A ring whose widget is no longer drawn goes with it. Kept, it would stand where nothing is.
#[test]
fn a_ring_goes_with_its_widget() -> TestResult {
    let (ctx, _) = ringed(Timing::Linear, MotionPreference::Full)?;
    let _ = rings_at(&ctx, 0.0, vec![]);
    let _ = rings_at(&ctx, 1.0, press(egui::Key::Tab));
    let (drawn, _) = rings_at(&ctx, 1.2, vec![]);
    assert!(near(&drawn, &[255]), "{drawn:?}");
    let input = egui::RawInput {
        time: Some(1.25),
        ..Default::default()
    };
    let out = pass(&ctx, input, |ui| {
        let _ = ui.label("none");
    });
    let ringed = |s: &egui::epaint::ClippedShape| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke.width == 3.0);
    assert!(!out.shapes.iter().any(ringed));
    Ok(())
}
