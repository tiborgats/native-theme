//! A switch whose track goes to its new look by a transition of its own
//! (`switch.track`), as GNOME's does in 200 ms while its thumb stands at its
//! new end at once (the 0.8.4 specification, GNOME's motion).

use native_theme::{
    Color as ModelColor, MotionPreference, Paint, PartPatch, SlideFill, Stroke, SwitchRule,
    ThemePatch, Timing, Transition,
};

use super::*;
use crate::Unmapped;

const OFF: [u8; 3] = [0, 0, 0];
const ON: [u8; 3] = [255, 0, 0];
const HOVERED: [u8; 3] = [0, 0, 255];

/// Adwaita with a track black off, red on and blue off under the pointer,
/// no line round it, its `timing` over 200 ms, and a white thumb that casts
/// no shadow on it.
fn blending(timing: Option<Timing>, motion: MotionPreference) -> ResolvedTheme {
    let fill = |[r, g, b]: [u8; 3]| {
        let channel = |v: u8| f32::from(v) / 255.0;
        PartPatch::new()
            .fill(Paint::solid(ModelColor::rgb(
                channel(r),
                channel(g),
                channel(b),
            )))
            .stroke(Stroke::None)
    };
    let rest = fill(OFF).transition(timing.map(|timing| Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing,
    }));
    let patch = ThemePatch::new()
        .switch(
            SwitchRule::new()
                .track(rest)
                .thumb(fill([255; 3]).shadows(None)),
        )
        .switch(
            SwitchRule::new()
                .states(WidgetState::HOVER)
                .track(fill(HOVERED)),
        )
        .switch(
            SwitchRule::new()
                .states(WidgetState::CHECKED)
                .track(fill(ON))
                .thumb(fill([255; 3])),
        );
    native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light().with_motion(motion))
}

/// The track a pixel and a half in from its left end, left of the thumb's
/// inset, and the middles of the thumb off and on.
fn places(t: &Timed<'_>, r: &ResolvedTheme) -> Result<[(u32, u32); 3], String> {
    let b = bounds(&t.window).ok_or("no switch")?;
    let y = b.center_y() as u32;
    let look = crate::mapping::switch_look(r);
    let parts = |across, on| crate::switch_parts(b, look.track_height, across, on).1;
    let off = parts(look.unchecked_thumb_diameter, false).center_x();
    let on = parts(look.thumb_diameter, true).center_x();
    Ok([((b.x + 1.5) as u32, y), (off as u32, y), (on as u32, y)])
}

/// Toggled, the track goes evenly from its fill off to its fill on in the
/// stated 200 ms, the thumb at its new end from the first frame, each frame
/// asked for until the last and none after it. Without the code the track
/// changes in the first frame.
#[test]
fn a_track_goes_to_its_new_fill_by_its_own_transition() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let r = blending(Some(Timing::Linear), MotionPreference::Full);
    let mut t = Timed::new(switch(&r, false)?, SIZE)?;
    let [track, off, on] = places(&t, &r)?;
    assert_between(t.at(0, none).px(track), OFF, ON, 0.0, "off");
    let thumb = t.px(off);
    assert_between(t.px(on), OFF, ON, 0.0, "no thumb at the on end yet");
    t.window.rebuild(switch(&r, true)?);
    for (ms, part) in [(0, 0.0), (50, 0.25), (100, 0.5), (150, 0.75), (200, 1.0)] {
        let what = format!("{ms} ms");
        let frame = t.at(100 + ms, none);
        assert_between(frame.px(track), OFF, ON, part, &what);
        assert_between(frame.px(off), OFF, ON, part, &what);
        assert_eq!(frame.px(on), thumb, "{what}: the thumb is there at once");
        assert_eq!(frame.redraw, ms < 200, "{what}");
    }
    Ok(())
}

/// The pointer leaving on the way turns the track round from where it
/// stands, and one that is toggled on the way goes on from there. Without
/// the shares the tree keeps, the second way starts at a settled fill.
#[test]
fn a_track_turns_round_and_goes_on_from_where_it_is() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let r = blending(Some(Timing::Linear), MotionPreference::Full);
    let mut t = Timed::new(switch(&r, false)?, SIZE)?;
    let [track, ..] = places(&t, &r)?;
    let over = mouse::Cursor::Available(Point::new(track.0 as f32, track.1 as f32));
    let _ = t.at(0, none);
    let _ = t.at(100, over);
    assert_between(t.at(200, over).px(track), OFF, HOVERED, 0.5, "half in");
    let _ = t.at(200, none);
    assert_between(t.at(250, none).px(track), OFF, HOVERED, 0.25, "going back");
    t.window.rebuild(switch(&r, true)?);
    let first = t.at(250, none).px(track);
    assert_between(first, OFF, HOVERED, 0.25, "toggled, from where it is");
    let [red, _, blue] = t.at(350, none).px(track);
    assert!(red.abs_diff(128) <= 2, "half-way to red: {red}");
    assert!(blue.abs_diff(32) <= 2, "half of the blue left: {blue}");
    assert_between(t.at(450, none).px(track), OFF, ON, 1.0, "there");
    assert!(!t.redraw);
    Ok(())
}

/// Under less motion, where the theme states no transition, and where it
/// states that the checked fill follows the thumb, the track has its new fill
/// in the first frame and no frame is asked for it.
#[test]
fn a_track_changes_at_once_where_the_theme_says_no_more() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let linear = Some(Timing::Linear);
    let mut follows = blending(linear, MotionPreference::Full);
    follows.switch.slide_fill = Some(SlideFill::BreezeTrack);
    for (what, r) in [
        ("reduced", blending(linear, MotionPreference::Reduced)),
        ("none", blending(linear, MotionPreference::None)),
        ("silent", blending(None, MotionPreference::Full)),
        ("follows", follows),
    ] {
        let mut t = Timed::new(switch(&r, false)?, SIZE)?;
        let [track, ..] = places(&t, &r)?;
        assert_between(t.at(0, none).px(track), OFF, ON, 0.0, what);
        t.window.rebuild(switch(&r, true)?);
        assert_between(t.at(100, none).px(track), OFF, ON, 1.0, what);
        assert!(!t.redraw, "{what}");
    }
    Ok(())
}

/// A transition no curve draws, and one the slide fill keeps from being
/// drawn, are named; one that is drawn is not.
#[test]
fn a_tracks_undrawn_transition_is_named() {
    let home = Unmapped(crate::switch_track::HOMES.0);
    let named = |r: &ResolvedTheme| crate::widgets::transitions_unmapped(r).contains(&home);
    let drawn = blending(Some(Timing::Linear), MotionPreference::Full);
    assert!(!named(&drawn));
    let mut follows = drawn;
    follows.switch.slide_fill = Some(SlideFill::BreezeTrack);
    assert!(named(&follows));
    let broken = Timing::CubicBezier(2.0, 0.0, 0.5, 1.0);
    assert!(named(&blending(Some(broken), MotionPreference::Full)));
}
