//! A switch whose track goes to its new look by a transition of its own, as GNOME's does in 200 ms
//! while its thumb stands at its new end at once (the 0.8.4 specification, GNOME's motion).

use super::motion::{Scene, undrawable};
use super::*;

use native_theme_egui::native_theme::{MotionPreference, SwitchRule, ThemePatch};
use native_theme_egui::{Blend as _, Note};

const TRACK: &str = "[[widgets.switch.rules]]\nstates = []\ntrack.fill = \"#000000\"\n\
    track.transition = { duration_ms = 200, delay_ms = 0, timing = \"linear\" }\n\n\
    [[widgets.switch.rules]]\nstates = [\"checked\"]\ntrack.fill = \"#ff0000\"\n";

/// The track's fill and the thumb's middle at each of `moments` after the switch was turned on at
/// 0 ms, under `theme`.
fn turned_on(ctx: egui::Context, moments: &[f64]) -> Result<Vec<(egui::Color32, f32)>, String> {
    let on = std::cell::Cell::new(false);
    let mut scene = Scene::new(&NtTheme::preset(Preset::Adwaita), |ui: &mut egui::Ui| {
        let mut shown = on.get();
        ui.add(Switch::new(&mut shown))
    });
    scene.ctx = ctx;
    let _ = scene.at(-500.0, vec![]);
    on.set(true);
    let mut drawn = Vec::new();
    for ms in [0.0].iter().chain(moments) {
        let (out, r) = scene.at(*ms, vec![]);
        let track = rects(&out)
            .into_iter()
            .rfind(|shape| shape.fill.a() > 0 && r.rect.expand(0.5).contains_rect(shape.rect))
            .ok_or("no track")?;
        let thumb = circles(&out).last().copied().ok_or("no thumb")?;
        drawn.push((track.fill, thumb.center.x));
    }
    Ok(drawn)
}

/// The whole track goes evenly from its fill off to its fill on in the stated 200 ms, the thumb
/// at its new end from the first frame on; under less motion the track is there at once too.
/// Without the code the track changes in the first frame.
#[test]
fn the_track_goes_to_its_new_fill_by_its_own_transition() -> TestResult {
    let theme = patched_theme(Preset::Adwaita, TRACK);
    let (off, on) = (egui::Color32::BLACK, egui::Color32::RED);
    let moments = [50.0, 100.0, 150.0, 200.0];
    let drawn = turned_on(installed(&theme), &moments)?;
    let end = drawn.last().ok_or("nothing drawn")?.1;
    for ((fill, thumb), part) in drawn.iter().zip([0.0, 0.25, 0.5, 0.75, 1.0]) {
        let want = off.part_way(&on, part);
        let red = i16::from(fill.r()).abs_diff(i16::from(want.r()));
        assert!(red <= 1, "{part}: {fill:?}, not {want:?}");
        assert_eq!(*thumb, end, "{part}: the thumb is there at once");
    }
    let still = atlas_of(&theme, |c| c.with_motion(MotionPreference::Reduced));
    for (fill, _) in turned_on(installed_atlas(&still), &moments)? {
        assert_eq!(fill, on, "under less motion");
    }
    Ok(())
}

/// Where the theme states that the checked fill follows the thumb (`BreezeTrack`), the track's
/// transition is not gone by: the fill is one of the two whole ones at once. Without the rule
/// the fill would pass through colours Breeze never shows.
#[test]
fn a_fill_that_follows_the_thumb_does_not_blend() -> TestResult {
    use native_theme_egui::native_theme::SlideFill;
    let theme = patched_theme(Preset::Adwaita, TRACK)
        .with_transform(|r| r.switch.slide_fill = Some(SlideFill::BreezeTrack));
    for (fill, _) in turned_on(installed(&theme), &[50.0, 100.0])? {
        assert_eq!(fill, egui::Color32::RED);
    }
    Ok(())
}

/// The switch held at rest, let go and pressed again while it is on its way, as macOS states it:
/// the press is there at once, the track goes from the pressed fill to the one of the state the
/// release gives over that state's transition and the thumb over its own, and a press on the way
/// has the whole track in its pressed fill, no part of it in the unchecked one. Without the code
/// the press on the way shows the track in two fills, parted at the thumb.
#[test]
fn a_press_is_there_at_once_and_each_way_has_its_own_time() -> TestResult {
    use super::motion::{enter, press};
    use native_theme_egui::native_theme::WidgetState as S;
    let theme = patched_theme(
        Preset::Adwaita,
        "[[widgets.switch.rules]]\nstates = []\ntrack.fill = \"#000000\"\n\
         track.transition = { duration_ms = 200, delay_ms = 0, timing = \"linear\" }\n\
         thumb.transition = { duration_ms = 300, delay_ms = 0, timing = \"linear\" }\n\n\
         [[widgets.switch.rules]]\nstates = [\"hover\"]\ntrack.fill = \"#000000\"\n\n\
         [[widgets.switch.rules]]\nstates = [\"checked\"]\ntrack.fill = \"#ff0000\"\n\
         track.transition = { duration_ms = 100, delay_ms = 0, timing = \"linear\" }\n\n\
         [[widgets.switch.rules]]\nstates = [\"checked\", \"hover\"]\ntrack.fill = \"#ff0000\"\n\n\
         [[widgets.switch.rules]]\nstates = [\"pressed\"]\ntrack.fill = \"#00ff00\"\n\
         track.transition = { duration_ms = 0, delay_ms = 0, timing = \"linear\" }\n\n\
         [[widgets.switch.rules]]\nstates = [\"checked\", \"pressed\"]\ntrack.fill = \"#0000ff\"\n\
         track.transition = { duration_ms = 0, delay_ms = 0, timing = \"linear\" }\n",
    );
    let r = light(&theme);
    let time = |state| r.switch.track(state).transition.map(|t| t.duration_ms);
    assert_eq!(time(S::HOVER | S::CHECKED), Some(100), "the theme's times");
    assert_eq!(time(S::HOVER | S::CHECKED | S::PRESSED), Some(0));
    let mut on = false;
    let mut scene = Scene::new(&theme, |ui: &mut egui::Ui| ui.add(Switch::new(&mut on)));
    let (_, r) = scene.at(-500.0, vec![]);
    let centre = r.rect.center();
    let _ = scene.at(-400.0, enter(centre));
    let mut drawn = |ms, events| -> Result<(Vec<egui::Color32>, f32), String> {
        let (out, r) = scene.at(ms, events);
        let fills = rects(&out)
            .into_iter()
            .filter(|shape| shape.fill.a() > 0 && r.rect.expand(0.5).contains_rect(shape.rect));
        let thumb = circles(&out).last().copied().ok_or("no thumb")?;
        Ok((fills.map(|shape| shape.fill).collect(), thumb.center.x))
    };
    let green = egui::Color32::from_rgb(0, 255, 0);
    let red = egui::Color32::from_rgb(255, 0, 0);
    let (held, off) = drawn(0.0, press(centre, true))?;
    assert_eq!(held, [green], "held, in the first frame");
    let (fills, thumb) = drawn(100.0, press(centre, false))?;
    assert_eq!((fills, thumb), (vec![green], off), "let go");
    let (fills, half_track) = drawn(150.0, vec![])?;
    let half = green.part_way(&red, 0.5);
    assert_eq!(fills, [half], "the track half-way in 50 of 100 ms");
    let (fills, half_thumb) = drawn(250.0, vec![])?;
    assert_eq!(fills, [red], "the track there, the thumb on its way");
    let (fills, same) = drawn(250.0, press(centre, true))?;
    let blue = egui::Color32::from_rgb(0, 0, 255);
    assert_eq!(fills, [blue], "the whole track pressed on the way");
    assert_eq!(same, half_thumb, "the thumb goes on");
    let (_, end) = drawn(400.0, vec![])?;
    for (at, part) in [(half_track, 50.0 / 300.0), (half_thumb, 0.5)] {
        let want = egui::lerp(off..=end, part);
        assert!((at - want).abs() < 0.01, "{part}: {at}, not {want}");
    }
    Ok(())
}

/// A track's transition whose timing draws no curve is noted at its home. Without the code
/// nothing says why the track changes at once.
#[test]
fn a_tracks_undrawable_transition_is_noted() {
    let broken = NtTheme::preset(Preset::Adwaita)
        .with_patch(ThemePatch::new().switch(SwitchRule::new().track(undrawable())));
    let mut notes = Vec::new();
    crate::motion::noted(&light(&broken), &mut notes);
    assert_eq!(notes, vec![Note::unmapped("switch.track(NONE).transition")]);
}
