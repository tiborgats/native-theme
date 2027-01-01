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
    blending_with(timing, motion, ThemePatch::new())
}

/// [`blending`] with `more` laid over it.
fn blending_with(
    timing: Option<Timing>,
    motion: MotionPreference,
    more: ThemePatch,
) -> ResolvedTheme {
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
        .with_patch(more)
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

/// A track that is on in a gradient, as macOS 15's, goes to it by the same
/// transition, each of its rows from the fill off to its own, and back.
/// Without the code the gradient is there in the first frame.
#[test]
fn a_track_goes_to_a_gradient_by_its_transition() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let macos = native_theme::Theme::preset(Preset::MacosMonterey).resolve(&ThemeContext::light());
    let fill = macos.switch.track(WidgetState::CHECKED).fill;
    assert!(crate::mapping::ramp::Ramp::of(&fill).is_some(), "{fill:?}");
    let on = PartPatch::new().fill(fill);
    let r = blending_with(
        Some(Timing::Linear),
        MotionPreference::Full,
        ThemePatch::new().switch(SwitchRule::new().states(WidgetState::CHECKED).track(on)),
    );
    let shown = |on: bool| -> Result<_, Box<dyn std::error::Error>> {
        let mut t = Timed::new(switch(&r, on)?, SIZE)?;
        let b = bounds(&t.window).ok_or("no switch")?;
        // Left of the thumb's inset: under the middle the ends' arc cuts it.
        let rows = [-5.0, 0.0, 5.0].map(|by| ((b.x + 2.5) as u32, (b.center_y() + by) as u32));
        let _ = t.at(0, none);
        Ok((rows, rows.map(|at| t.px(at)), t))
    };
    let (rows, off, mut t) = shown(false)?;
    let (_, on, _) = shown(true)?;
    assert_ne!(on[0], on[2], "a gradient");
    for (start, is_on) in [(100, true), (1000, false)] {
        t.window.rebuild(switch(&r, is_on)?);
        for (ms, part) in [(0, 0.0), (100, 0.5), (200, 1.0)] {
            let frame = t.at(start + ms, none);
            let part = if is_on { part } else { 1.0 - part };
            for ((at, off), on) in rows.into_iter().zip(off).zip(on) {
                let what = format!("on {is_on}, {ms} ms, {at:?}");
                assert_between(frame.px(at), off, on, part, &what);
            }
        }
    }
    Ok(())
}

/// A thumb whose curve passes its end goes past it with it, 1.0752 of the
/// way at 200 of 266 ms, and stands at it from there on; never out of the
/// track. Without the code it is held to its end.
#[test]
fn a_thumb_passes_its_end_where_its_curve_does() -> TestResult {
    let none = mouse::Cursor::Unavailable;
    let bounces = PartPatch::new().transition(Some(Transition {
        duration_ms: 266,
        delay_ms: 0,
        timing: Timing::CubicBezier(0.33, 0.71, 0.27, 1.305),
    }));
    let r = blending_with(
        None,
        MotionPreference::Full,
        ThemePatch::new().switch(SwitchRule::new().thumb(bounces)),
    );
    let look = crate::mapping::switch_look(&r);
    let mut t = Timed::new(switch(&r, false)?, SIZE)?;
    let b = bounds(&t.window).ok_or("no switch")?;
    let ends = |across, on| crate::switch_parts(b, look.track_height, across, on).1;
    let (from, to) = (
        ends(look.unchecked_thumb_diameter, false),
        ends(look.thumb_diameter, true),
    );
    let past = (to.x - from.x) * 0.0752;
    assert!(past > 1.0, "a pixel past: {past}");
    // The thumb's last column past its end, on the thumb's axis.
    let edge = ((to.x + to.width) as u32, to.center_y() as u32);
    let _ = t.at(0, none);
    t.window.rebuild(switch(&r, true)?);
    let _ = t.at(100, none);
    assert_eq!(t.at(300, none).px(edge), [255; 3], "past its end");
    assert!(t.redraw);
    assert_eq!(t.at(366, none).px(edge), ON, "at its end");
    assert!(!t.redraw);
    Ok(())
}

/// macOS states a transition for a switch that goes on or off and one of
/// 0 ms for a pressed one: pressed, its track has its fill in the first
/// frame, and let go it goes to the one at rest in the stated time. Without
/// the state's own transition read the press would fade.
#[test]
fn a_press_is_at_once_where_the_theme_says_so() {
    use crate::switch_track::{Face, FaceMotions};
    for preset in [
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        let motions = FaceMotions::of_track(&r);
        for on in [false, true] {
            assert_eq!(motions.to((Face::PressedHovered, on)), None, "{preset:?}");
            assert!(motions.to((Face::Hovered, on)).is_some(), "{preset:?}");
            assert!(motions.to((Face::Rest, on)).is_some(), "{preset:?}");
        }
    }
}

/// The thumb's fill goes evenly to the hovered one in `switch.thumb`'s stated
/// 200 ms, and to the one on while the thumb slides, each frame asked for
/// until the last and none after it; at once under less motion, and where
/// the checked fill follows the thumb. Without the code it changes in the
/// first frame.
#[test]
fn a_thumbs_fill_goes_by_its_own_transition() -> TestResult {
    const ON_THUMB: [u8; 3] = [0, 255, 0];
    let none = mouse::Cursor::Unavailable;
    let fill = |r, g, b| PartPatch::new().fill(Paint::solid(ModelColor::rgb(r, g, b)));
    let rule = |states, thumb| SwitchRule::new().states(states).thumb(thumb);
    let themed = |motion| {
        let rest = fill(1.0, 1.0, 1.0).transition(Some(Transition {
            duration_ms: 200,
            delay_ms: 0,
            timing: Timing::Linear,
        }));
        let more = ThemePatch::new()
            .switch(rule(WidgetState::NONE, rest))
            .switch(rule(WidgetState::HOVER, fill(0.0, 0.0, 1.0)))
            .switch(rule(WidgetState::CHECKED, fill(0.0, 1.0, 0.0)));
        blending_with(None, motion, more)
    };
    let r = themed(MotionPreference::Full);
    let mut t = Timed::new(switch(&r, false)?, SIZE)?;
    let [_, off, on] = places(&t, &r)?;
    let over = mouse::Cursor::Available(Point::new(off.0 as f32, off.1 as f32));
    for (ms, part) in [(0, 0.0), (50, 0.25), (100, 0.5), (200, 1.0)] {
        let frame = t.at(ms, over);
        assert_between(frame.px(off), [255; 3], HOVERED, part, &format!("{ms} ms"));
        assert_eq!(frame.redraw, ms < 200, "{ms} ms");
    }
    let _ = t.at(1000, none);
    assert_between(t.at(2000, none).px(off), [255; 3], HOVERED, 0.0, "back");
    t.window.rebuild(switch(&r, true)?);
    let middle = (off.0.midpoint(on.0), off.1);
    for (ms, at, part) in [(0, off, 0.0), (100, middle, 0.5), (200, on, 1.0)] {
        let what = format!("toggled, {ms} ms");
        let frame = t.at(3000 + ms, none);
        assert_between(frame.px(at), [255; 3], ON_THUMB, part, &what);
        assert_eq!(frame.redraw, ms < 200, "{what}");
    }
    let mut follows = r;
    follows.switch.slide_fill = Some(SlideFill::BreezeTrack);
    for r in [themed(MotionPreference::Reduced), follows] {
        let mut t = Timed::new(switch(&r, false)?, SIZE)?;
        assert_eq!(t.at(0, over).px(off), HOVERED, "at once");
        assert!(!t.redraw, "no frame for it");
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
