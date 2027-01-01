use iced_core::Color;
use iced_core::time::Duration;
use iced_core::widget::operation::Focusable as _;
use iced_core::window::RedrawRequest;
use native_theme::{
    MotionPreference, Preset, ResolvedTheme, Theme, ThemeContext, Timing, Transition,
};

use super::super::{lines_stay, ring_look_from, rings_stay};
use super::*;

type Rings = (Option<RingLook>, Option<RingLook>);
type TestResult = Result<(), Box<dyn std::error::Error>>;

/// adwaita under `motion`, its global ring coming and going in 200 ms, as
/// GNOME's (the 0.8.4 specification, GNOME's motion), by `timing`; at once
/// where `None`.
fn theme(motion: MotionPreference, timing: Option<Timing>) -> ResolvedTheme {
    let context = ThemeContext::light().with_motion(motion);
    let mut r = Theme::preset(Preset::Adwaita).resolve(&context);
    let both = timing.map(|timing| Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing,
    });
    r.focus_ring.transition = both;
    r.focus_ring.exit_transition = both;
    r
}

/// A black ring that comes and goes as `r`'s global one, gone `timeout_ms`
/// after the last key.
fn ring(
    r: &ResolvedTheme,
    timeout_ms: Option<u32>,
) -> Result<RingLook, Box<dyn std::error::Error>> {
    let own = crate::ring_look(r, 4.0)?.ok_or("no ring")?;
    let ring = ring_look_from(Color::BLACK, 2.0, 1.0, 4.0, false).ok_or("no ring")?;
    Ok(RingLook {
        timeout_ms,
        motion: own.motion,
        exit: own.exit,
        ..ring
    })
}

/// The frame `focus` takes at `now` under `rings`: the alpha of the ring it
/// draws, `None` where it draws none, and the frame it asks for.
fn frame(focus: &mut Focus, rings: Rings, now: Instant) -> (Option<f32>, RedrawRequest) {
    let mut messages: Vec<()> = Vec::new();
    let mut shell = Shell::new(&mut messages);
    let event = Event::Window(window::Event::RedrawRequested(now));
    focus.see(&event, &[rings_stay(rings)], &mut shell);
    focus.come_and_go(&event, &[rings_stay(rings)], &mut shell);
    let drawn = focus.shown(rings.0, rings.1);
    (drawn.map(|ring| ring.color.a), shell.redraw_request())
}

/// Asserts that a frame drew the ring at `alpha`, or none, and asked for the
/// next one where `moves`, else for none.
#[track_caller]
fn assert_frame(got: (Option<f32>, RedrawRequest), alpha: Option<f32>, moves: bool) {
    let near = match (got.0, alpha) {
        (Some(got), Some(want)) => (got - want).abs() < 1e-3,
        (got, want) => got == want,
    };
    assert!(near, "{got:?}, expected {alpha:?}");
    let asked = if moves {
        RedrawRequest::NextFrame
    } else {
        RedrawRequest::Wait
    };
    assert_eq!(got.1, asked, "at the alpha {alpha:?}");
}

/// The ring comes and goes evenly in the stated 200 ms, turned round from
/// where it stands, each frame asked for until it stands and none after.
/// Without the code it is there, and gone, in the first frame.
#[test]
fn a_ring_comes_and_goes_along_its_transition() -> TestResult {
    let own = ring(&theme(MotionPreference::Full, Some(Timing::Linear)), None)?;
    let rings = (Some(own), Some(own));
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut focus = Focus::default();
    assert_frame(frame(&mut focus, rings, at(0)), None, false);
    focus.focus();
    assert_frame(frame(&mut focus, rings, at(100)), None, true);
    assert_frame(frame(&mut focus, rings, at(200)), Some(0.5), true);
    assert_frame(frame(&mut focus, rings, at(300)), Some(1.0), false);
    focus.unfocus();
    assert_frame(frame(&mut focus, rings, at(400)), Some(1.0), true);
    assert_frame(frame(&mut focus, rings, at(450)), Some(0.75), true);
    focus.focus();
    assert_frame(frame(&mut focus, rings, at(450)), Some(0.75), true);
    assert_frame(frame(&mut focus, rings, at(500)), Some(1.0), false);
    focus.window_event(&window::Event::Unfocused);
    assert_frame(frame(&mut focus, rings, at(600)), Some(1.0), true);
    assert_frame(frame(&mut focus, rings, at(800)), None, false);
    Ok(())
}

/// The ring goes by its exit transition, not by the one it comes by: 100 ms
/// out after 200 ms in; gone in one frame where the exit is 0 ms or unstated,
/// while it still comes in 200 ms, and out along its exit where it is there at
/// once. Without the code it goes by the transition it came by.
#[test]
fn a_ring_goes_by_its_exit_transition() -> TestResult {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let linear = |duration_ms| {
        Some(Transition {
            duration_ms,
            delay_ms: 0,
            timing: Timing::Linear,
        })
    };
    let ring_of = |comes: Option<Transition>, goes: Option<Transition>| {
        let mut r = theme(MotionPreference::Full, None);
        r.focus_ring.transition = comes;
        r.focus_ring.exit_transition = goes;
        ring(&r, None)
    };

    let own = ring_of(linear(200), linear(100))?;
    let rings = (Some(own), Some(own));
    let mut focus = Focus::default();
    focus.focus();
    assert_frame(frame(&mut focus, rings, at(0)), Some(1.0), false);
    focus.unfocus();
    assert_frame(frame(&mut focus, rings, at(100)), Some(1.0), true);
    assert_frame(frame(&mut focus, rings, at(150)), Some(0.5), true);
    assert_frame(frame(&mut focus, rings, at(200)), None, false);

    for goes in [linear(0), None] {
        let own = ring_of(linear(200), goes)?;
        let rings = (Some(own), Some(own));
        let mut focus = Focus::default();
        assert_frame(frame(&mut focus, rings, at(0)), None, false);
        focus.focus();
        assert_frame(frame(&mut focus, rings, at(0)), None, true);
        assert_frame(frame(&mut focus, rings, at(100)), Some(0.5), true);
        focus.unfocus();
        assert_frame(frame(&mut focus, rings, at(150)), None, false);
    }

    let own = ring_of(None, linear(100))?;
    let rings = (Some(own), Some(own));
    let mut focus = Focus::default();
    assert_frame(frame(&mut focus, rings, at(0)), None, false);
    focus.focus();
    assert_frame(frame(&mut focus, rings, at(0)), Some(1.0), false);
    focus.unfocus();
    assert_frame(frame(&mut focus, rings, at(10)), Some(1.0), true);
    assert_frame(frame(&mut focus, rings, at(60)), Some(0.5), true);
    assert_frame(frame(&mut focus, rings, at(110)), None, false);
    Ok(())
}

/// A part's own ring goes by its own exit transition: the editable combo
/// box's at once where it states none, while the global ring states one.
/// Without the code the part's own goes by what it comes by.
#[test]
fn a_parts_own_ring_goes_by_its_own() -> TestResult {
    let mut r = theme(MotionPreference::Full, Some(Timing::Linear));
    let own = native_theme::FocusIndicator {
        exit_transition: None,
        ..r.focus_ring.clone()
    };
    r.combo_box.edit_focus = Some(own);
    let (own, _) = crate::mapping::edit_focus_rings(&r, 4.0)?.ok_or("no rings")?;
    let own = own.ok_or("no ring")?;
    assert!(own.motion.is_some() && own.exit.is_none(), "{own:?}");
    let global = crate::ring_look(&r, 4.0)?.ok_or("no ring")?;
    assert!(global.exit.is_some(), "{global:?}");
    Ok(())
}

/// The ring leaves along its curve read forward, fast first where the curve
/// is: half-way through a quart-out 1/16 of it is left, as 15/16 of it was
/// there half-way in. Read backwards 15/16 would be left.
#[test]
fn a_ring_leaves_along_its_curve_read_forward() -> TestResult {
    let own = ring(&theme(MotionPreference::Full, Some(Timing::QuartOut)), None)?;
    let rings = (Some(own), Some(own));
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut focus = Focus::default();
    let _ = frame(&mut focus, rings, at(0));
    focus.focus();
    let _ = frame(&mut focus, rings, at(0));
    assert_frame(frame(&mut focus, rings, at(100)), Some(0.9375), true);
    assert_frame(frame(&mut focus, rings, at(200)), Some(1.0), false);
    focus.unfocus();
    let _ = frame(&mut focus, rings, at(300));
    assert_frame(frame(&mut focus, rings, at(400)), Some(0.0625), true);
    assert_frame(frame(&mut focus, rings, at(500)), None, false);
    Ok(())
}

/// The ring that leaves is the one the focus showed: a key's, where the
/// theme shows none for a click; and one that is gone by its time without a
/// key leaves along its transition too.
#[test]
fn the_ring_that_leaves_is_the_one_that_showed() -> TestResult {
    let r = theme(MotionPreference::Full, Some(Timing::Linear));
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let rings = (None, Some(ring(&r, None)?));
    let mut focus = Focus::default();
    focus.key_last = true;
    focus.focus();
    assert_frame(frame(&mut focus, rings, at(0)), Some(1.0), false);
    focus.unfocus();
    assert!(!focus.by_key);
    assert_frame(frame(&mut focus, rings, at(100)), Some(1.0), true);
    assert_frame(frame(&mut focus, rings, at(200)), Some(0.5), true);
    assert_frame(frame(&mut focus, rings, at(300)), None, false);

    let rings = (None, Some(ring(&r, Some(1000))?));
    let mut focus = Focus::default();
    let mut messages: Vec<()> = Vec::new();
    let tab = crate::widgets::key_event(
        iced_core::keyboard::Key::Named(iced_core::keyboard::key::Named::Tab),
        None,
        false,
    );
    focus.see(&tab, &[rings_stay(rings)], &mut Shell::new(&mut messages));
    focus.focus();
    let pressed = Instant::now();
    assert_eq!(frame(&mut focus, rings, pressed).0, Some(1.0));
    let gone = pressed + Duration::from_millis(1000);
    assert_frame(frame(&mut focus, rings, gone), Some(1.0), true);
    let half = gone + Duration::from_millis(100);
    assert_frame(frame(&mut focus, rings, half), Some(0.5), true);
    Ok(())
}

/// A ring whose curve passes its end is never more than whole.
#[test]
fn a_ring_is_never_more_than_whole() -> TestResult {
    let timing = Timing::CubicBezier(0.33, 0.71, 0.27, 1.305);
    let own = ring(&theme(MotionPreference::Full, Some(timing)), None)?;
    let rings = (Some(own), Some(own));
    let start = Instant::now();
    let mut focus = Focus::default();
    let _ = frame(&mut focus, rings, start);
    focus.focus();
    let _ = frame(&mut focus, rings, start);
    let late = start + Duration::from_millis(150);
    assert_frame(frame(&mut focus, rings, late), Some(1.0), true);
    Ok(())
}

/// Under less motion, and where the theme states no transition, the ring is
/// there and gone at once, nothing is kept and no frame asked for.
#[test]
fn a_ring_comes_at_once_where_the_theme_says_no_more() -> TestResult {
    let linear = Some(Timing::Linear);
    for r in [
        theme(MotionPreference::Reduced, linear),
        theme(MotionPreference::None, linear),
        theme(MotionPreference::Full, None),
    ] {
        let own = ring(&r, None)?;
        assert_eq!((own.motion, own.exit), (None, None));
        let rings = (Some(own), Some(own));
        let now = Instant::now();
        let mut focus = Focus::default();
        assert_frame(frame(&mut focus, rings, now), None, false);
        focus.focus();
        assert_frame(frame(&mut focus, rings, now), Some(1.0), false);
        focus.unfocus();
        assert_frame(frame(&mut focus, rings, now), None, false);
        assert_eq!(focus.turn, None);
    }
    Ok(())
}

/// A line under a label goes along its transition too, asked with the flags
/// of its part, which no longer hold the focus.
#[test]
fn a_line_leaves_along_its_transition() -> TestResult {
    let r = theme(MotionPreference::Full, Some(Timing::Linear));
    let line = UnderlineLook {
        color: Color::BLACK,
        width: 1.0,
        offset: 0.0,
        keyboard_only: false,
        timeout_ms: None,
        motion: None,
        exit: ring(&r, None)?.exit,
    };
    let start = Instant::now();
    let mut focus = Focus::default();
    focus.focus();
    let mut messages: Vec<()> = Vec::new();
    let mut shell = Shell::new(&mut messages);
    for ms in [0, 100, 200] {
        if ms == 100 {
            focus.unfocus();
        }
        let now = start + Duration::from_millis(ms);
        let event = Event::Window(window::Event::RedrawRequested(now));
        focus.come_and_go(&event, &[lines_stay([Some(line); 2])], &mut shell);
    }
    let drawn = focus
        .shown_as(native_theme::WidgetState::NONE)
        .underlined([Some(line); 2])
        .ok_or("no line")?;
    assert!((drawn.color.a - 0.5).abs() < 1e-3, "{drawn:?}");
    Ok(())
}

/// A transition no curve draws is named at the indicator's home, the global
/// ring's and a part's own.
#[test]
fn a_rings_undrawn_transition_is_named() {
    let broken = Timing::CubicBezier(2.0, 0.0, 0.5, 1.0);
    let mut r = theme(MotionPreference::Full, Some(broken));
    let named = |r: &ResolvedTheme, home| {
        crate::widgets::transitions_unmapped(r).contains(&crate::Unmapped(home))
    };
    assert!(named(&r, "focus_ring.transition"));
    assert!(named(&r, "focus_ring.exit_transition"));
    let edit = r.focus_ring.clone();
    r.focus_ring.transition = None;
    r.focus_ring.exit_transition = None;
    assert!(!named(&r, "focus_ring.transition"));
    assert!(!named(&r, "focus_ring.exit_transition"));
    r.combo_box.edit_focus = Some(edit);
    assert!(named(&r, "combo_box.edit_focus.transition"));
    assert!(named(&r, "combo_box.edit_focus.exit_transition"));
}
