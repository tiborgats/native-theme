//! A focus ring whose edges come from outside their place (`FocusIndicator::travel`; the 0.8.4
//! specification, *Motion*).

use super::*;

use native_theme::{FocusTravel, Theme, ThemeContext, Timing, Transition};

/// A ring 2 wide, 1 past its part's edge, in magenta, coming and going in 200 ms by `travel`.
fn ring_of(travel: FocusTravel) -> FocusIndicator {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, Color::new(1.0, 0.0, 1.0, 1.0)),
        Stroke::None,
        1.0,
        None,
        None,
    );
    ring.transition = Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    ring.exit_transition = ring.transition;
    ring.travel = Some(travel);
    ring
}

/// kde-breeze light whose buttons have the ring [`ring_of`] `travel`, installed.
fn ringed(travel: FocusTravel) -> Result<(egui::Context, crate::ThemeAtlas), crate::Unmapped> {
    let patch = ThemePatch::new().button(
        ButtonRule::new()
            .states(WidgetState::FOCUSED)
            .body(PartPatch::new().focus(Some(Arc::new(ring_of(travel))))),
    );
    installed(&Theme::preset(Preset::KdeBreeze).with_patch(patch))
}

/// `theme`'s light scheme, installed.
fn installed(theme: &Theme) -> Result<(egui::Context, crate::ThemeAtlas), crate::Unmapped> {
    let light = theme.resolve(&ThemeContext::light());
    let atlas = crate::to_theme(&light, &light, &light, &light)?;
    let ctx = super::super::bare_context();
    atlas.install(&ctx);
    Ok((ctx, atlas))
}

/// A pass of a button at `time` with `events`: how far outside it the magenta ring's outer and
/// inner edges stand, each at every side; `None` where none is drawn.
fn edges(ctx: &egui::Context, time: f64, events: Vec<egui::Event>) -> Option<[egui::Vec2; 2]> {
    let input = egui::RawInput {
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut button = egui::Rect::NOTHING;
    let out = pass(ctx, input, |ui| {
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.add_space(20.0);
            button = ui.button("one").rect;
        });
    });
    out.shapes.iter().find_map(|s| match &s.shape {
        egui::Shape::Rect(r)
            if r.stroke.width > 0.0 && r.stroke.color.r() > 0 && r.stroke.color.g() == 0 =>
        {
            let over = |rect: egui::Rect| {
                assert!((rect.center() - button.center()).length() < 0.01);
                (rect.size() - button.size()) * 0.5
            };
            let whole = r.rect.expand(r.stroke.width);
            assert!(s.clip_rect.contains_rect(whole), "cut: {whole:?}");
            Some([over(whole), over(r.rect)])
        }
        _ => None,
    })
}

/// GNOME's line comes from nothing 4 outside its place, both edges there by the share of its
/// opacity, and goes back the same way; macOS' wash shrinks, its inner edge where it stays. Without
/// the code both stand in their place the whole way.
#[test]
fn a_rings_edges_come_from_outside() -> TestResult {
    for (travel, half) in [
        // the line between 4 x 0.5 and 6 x 0.5 outside is half as wide
        (FocusTravel::new(4.0, 6.0), [3.0 + 2.0, 1.0 + 3.0]),
        (FocusTravel::new(10.0, 0.0), [3.0 + 5.0, 1.0]),
    ] {
        let (ctx, _) = ringed(travel)?;
        assert_eq!(edges(&ctx, 0.0, vec![]), None, "no focus");
        // the share 0: nothing of it is seen
        assert_eq!(edges(&ctx, 1.0, press(egui::Key::Tab)), None, "{travel:?}");
        let near = |got: Option<[egui::Vec2; 2]>, want: [f32; 2]| {
            got.is_some_and(|got| {
                got.into_iter()
                    .zip(want)
                    .all(|(got, want)| (got - egui::Vec2::splat(want)).abs().max_elem() < 0.05)
            })
        };
        let coming = edges(&ctx, 1.1, vec![]);
        assert!(near(coming, half), "{travel:?}, coming: {coming:?}");
        let there = edges(&ctx, 1.3, vec![]);
        assert!(near(there, [3.0, 1.0]), "{travel:?}, there: {there:?}");
        let _ = edges(&ctx, 2.0, press(egui::Key::Escape));
        let going = edges(&ctx, 2.1, vec![]);
        assert!(near(going, half), "{travel:?}, going: {going:?}");
    }
    Ok(())
}

/// A way in that is not finite is none, and noted at its home. Without the check egui is handed a
/// rectangle with no place. A patch drops such a ring itself, a transform does not; material-3's
/// buttons have the theme's own ring.
#[test]
fn a_way_in_that_is_not_finite_is_none() -> TestResult {
    let theme = Theme::preset(Preset::Material3)
        .with_transform(|r| r.focus_ring = ring_of(FocusTravel::new(f32::INFINITY, 0.0)));
    let (ctx, atlas) = installed(&theme)?;
    let path = "focus_ring.travel";
    assert!(atlas.notes().contains(&Note::ValueSanitised { path }));
    let _ = edges(&ctx, 0.0, vec![]);
    let _ = edges(&ctx, 1.0, press(egui::Key::Tab));
    let there = edges(&ctx, 1.1, vec![]).ok_or("no ring")?;
    assert!((there[0].x - 3.0).abs() < 0.05, "{there:?}");
    Ok(())
}
