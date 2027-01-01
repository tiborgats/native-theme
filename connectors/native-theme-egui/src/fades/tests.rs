//! The motion's own tests, on a clock set by hand (`RawInput::time`): the 0.8.3 spec's E16 and
//! the shared specification's §2.5, R1 and R13.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use egui::{Color32, Context, Id, Stroke};
use native_theme::{
    FadeDrawn, FlagFade, MotionPreference, PartStated, Preset, ResolvedTheme, Theme, ThemeContext,
    Timing, Transition, WidgetState,
};

use super::{Blend, Curve, FlagFades, Motion, fade, fade_from};

/// kde-breeze light, resolved for `motion`.
fn kde(motion: MotionPreference) -> ResolvedTheme {
    Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light().with_motion(motion))
}

fn transition(duration_ms: u32, delay_ms: u32, timing: Timing) -> Transition {
    Transition {
        duration_ms,
        delay_ms,
        timing,
    }
}

fn motion(duration_ms: u32, delay_ms: u32, timing: Timing) -> Option<Motion> {
    Motion::of(
        &kde(MotionPreference::Full),
        Some(transition(duration_ms, delay_ms, timing)),
        "test",
    )
    .expect("the timing draws a curve")
}

/// One pass at `ms`, `draw`'s answer, and whether the next frame was asked for at once.
fn at<T>(ctx: &Context, ms: f64, mut draw: impl FnMut(&Context) -> T) -> (T, bool) {
    let mut got = None;
    let input = egui::RawInput {
        time: Some(ms / 1000.0),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| got = Some(draw(ui.ctx())));
    output.textures_delta.clear();
    let repaint = output
        .viewport_output
        .values()
        .any(|viewport| viewport.repaint_delay.is_zero());
    (got.expect("the pass ran"), repaint)
}

/// A context past its first passes, in which egui asks for the next one itself.
fn context() -> Context {
    let ctx = Context::default();
    for pass in 0..4 {
        at(&ctx, f64::from(pass), |_| ());
    }
    ctx
}

const CUBIC_OUT: Timing = Timing::CubicBezier(1.0 / 3.0, 1.0, 2.0 / 3.0, 1.0);
const CUBIC_IN: Timing = Timing::CubicBezier(1.0 / 3.0, 0.0, 2.0 / 3.0, 0.0);

/// Each curve at its quarters against the closed form of its definition, and the two Béziers
/// that are cubics exactly; emath's own where it has one.
#[test]
fn each_curve_matches_its_closed_form() {
    type Closed = fn(f32) -> f32;
    let curves: [(Timing, Closed); 8] = [
        (Timing::Linear, |t| t),
        (Timing::QuadInOut, egui::emath::easing::quadratic_in_out),
        (Timing::SineInOut, egui::emath::easing::sin_in_out),
        (Timing::QuartOut, |t| 1.0 - (1.0 - t).powi(4)),
        (Timing::ExpoOut, |t| {
            if t < 1.0 {
                1.0 - 2f32.powf(-10.0 * t)
            } else {
                1.0
            }
        }),
        (CUBIC_OUT, egui::emath::easing::cubic_out),
        (CUBIC_IN, egui::emath::easing::cubic_in),
        // 4 steps at the quarters
        (Timing::Steps(4), |t| t),
    ];
    for (timing, closed) in curves {
        let curve = Curve::of(timing).unwrap();
        for t in [0.0, 0.25, 0.5, 0.75, 1.0_f32] {
            let got = curve.at(f64::from(t), 100.0);
            assert!(
                (got - closed(t)).abs() < 1e-5,
                "{timing:?} at {t}: {got}, not {}",
                closed(t)
            );
        }
    }
    let quart = Curve::of(Timing::QuartOut).unwrap();
    assert_eq!(quart.at(0.5, 600.0), 0.9375);
    // a step lasts until the next one: Breeze's ten
    let tenths = Curve::of(Timing::Steps(10)).unwrap();
    for (t, want) in [
        (0.09, 0.0),
        (0.1, 0.1),
        (0.69, 0.6),
        (0.7, 0.7),
        (0.99, 0.9),
    ] {
        assert_eq!(tenths.at(t, 100.0), want, "{t}");
    }
}

/// A spring runs in seconds from its own numbers, never stretched to the duration: critically
/// damped, mass 1, stiffness 100 and damping 20, it stands at `1 - (1 + 10 s) e^(-10 s)`;
/// under that, damping 10, at `1 - e^(-5 s) (cos + 5/√75 sin)(√75 s)`; over, damping 40, at the
/// sum of two decays.
#[test]
fn a_spring_is_its_closed_form() {
    let of = |damping: f32| {
        Curve::of(Timing::Spring {
            mass: 1.0,
            stiffness: 100.0,
            damping,
        })
        .unwrap()
    };
    for s in [0.1_f64, 0.2, 0.3] {
        let close = |got: f32, want: f64| {
            assert!(
                (f64::from(got) - want).abs() < 1e-6,
                "at {s} s: {got}, {want}"
            );
        };
        let share = s / 0.4;
        let critical = 1.0 - (1.0 + 10.0 * s) * (-10.0 * s).exp();
        close(of(20.0).at(share, 400.0), critical);
        let damped = 75f64.sqrt();
        let under =
            1.0 - (-5.0 * s).exp() * ((damped * s).cos() + 5.0 / damped * (damped * s).sin());
        close(of(10.0).at(share, 400.0), under);
        let (r1, r2) = (-10.0 * (2.0 - 3f64.sqrt()), -10.0 * (2.0 + 3f64.sqrt()));
        let over = 1.0 - (r2 * (r1 * s).exp() - r1 * (r2 * s).exp()) / (r2 - r1);
        close(of(40.0).at(share, 400.0), over);
    }
    assert_eq!(of(0.0).at(1.0, 300.0), 1.0, "the run ends at its duration");
}

#[test]
fn an_undrawable_curve_is_unmapped_at_its_home() {
    let r = kde(MotionPreference::Full);
    let spring = |mass: f32, stiffness: f32, damping: f32| Timing::Spring {
        mass,
        stiffness,
        damping,
    };
    for timing in [
        Timing::CubicBezier(1.5, 0.0, 0.5, 1.0),
        Timing::CubicBezier(0.5, 0.0, -0.1, 1.0),
        Timing::CubicBezier(0.5, f32::NAN, 0.5, 1.0),
        Timing::Steps(0),
        spring(0.0, 100.0, 10.0),
        spring(1.0, -1.0, 10.0),
        spring(1.0, 100.0, -1.0),
    ] {
        let got = Motion::of(&r, Some(transition(100, 0, timing)), "a.home");
        assert_eq!(got.map_err(|e| e.home()), Err("a.home"), "{timing:?}");
    }
}

/// No motion where the theme states none or 0 ms, or where it was resolved for less motion.
#[test]
fn zero_ms_and_less_motion_have_no_motion() {
    let stated = Some(transition(100, 0, Timing::Linear));
    let full = kde(MotionPreference::Full);
    assert!(Motion::of(&full, stated, "").unwrap().is_some());
    assert_eq!(Motion::of(&full, None, ""), Ok(None));
    let none = transition(0, 0, Timing::Linear);
    assert_eq!(Motion::of(&full, Some(none), ""), Ok(None));
    for still in [MotionPreference::Reduced, MotionPreference::None] {
        assert_eq!(Motion::of(&kde(still), stated, ""), Ok(None), "{still:?}");
    }
}

/// A number's fade, asked at each time: `(ms, target)`, what it shows there.
fn numbers<const N: usize>(motion: Option<Motion>, asked: [(f64, f32); N]) -> [f32; N] {
    let ctx = context();
    asked.map(|(ms, target)| {
        let (shown, _) = at(&ctx, 100.0 + ms, |ctx| {
            fade(ctx, Id::unique("number"), target, motion)
        });
        shown
    })
}

#[track_caller]
fn assert_close<const N: usize>(got: [f32; N], want: [f32; N]) {
    for (got_one, want_one) in got.iter().zip(want) {
        assert!((got_one - want_one).abs() < 1e-4, "{got:?}, not {want:?}");
    }
}

/// Turned back half-way, a fade is back in the time it took so far, at the curve's own heights.
#[test]
fn turning_back_half_way_returns_in_half_the_time() {
    let linear = motion(100, 0, Timing::Linear);
    let got = numbers(
        linear,
        [
            (0.0, 0.0),
            (1.0, 1.0),
            (51.0, 0.0),
            (76.0, 0.0),
            (101.0, 0.0),
            (201.0, 0.0),
        ],
    );
    assert_close(got, [0.0, 0.0, 0.5, 0.25, 0.0, 0.0]);
    let quad = motion(100, 0, Timing::QuadInOut);
    let got = numbers(quad, [(0.0, 0.0), (1.0, 1.0), (26.0, 0.0), (38.5, 0.0)]);
    assert_close(got, [0.0, 0.0, 0.125, 0.03125]);
}

/// Turned back by another motion, a fade goes on from the look it shows, over the whole of that
/// motion. Without the rule it would jump to the look the other curve has at its place, from 7/8
/// to 1/2 here, and be back in half the time.
#[test]
fn turning_back_by_another_motion_starts_from_the_look_shown() {
    let ctx = context();
    let there = motion(100, 0, CUBIC_OUT);
    let back = motion(200, 0, Timing::Linear);
    let got = [
        (0.0, 0.0, there),
        (1.0, 1.0, there),
        (51.0, 0.0, back),
        (151.0, 0.0, back),
        (152.0, 1.0, there),
        (202.0, 1.0, there),
        (252.0, 1.0, there),
    ]
    .map(|(ms, target, motion)| {
        at(&ctx, 100.0 + ms, |ctx| {
            fade(ctx, Id::unique("other"), target, motion)
        })
        .0
    });
    // 7/8 x 99/200 is left where it turns again
    let left = 0.875 * 0.495;
    assert_close(
        got,
        [
            0.0,
            0.0,
            0.875,
            0.4375,
            left,
            left + 0.875 * (1.0 - left),
            1.0,
        ],
    );
}

#[test]
fn a_change_to_a_third_look_starts_from_the_look_shown() {
    let linear = motion(100, 0, Timing::Linear);
    let got = numbers(
        linear,
        [
            (0.0, 0.0),
            (1.0, 1.0),
            (51.0, 3.0),
            (101.0, 3.0),
            (151.0, 3.0),
        ],
    );
    assert_close(got, [0.0, 0.0, 0.5, 1.75, 3.0]);
}

#[test]
fn a_stated_delay_is_waited() {
    let delayed = motion(100, 40, Timing::Linear);
    let got = numbers(
        delayed,
        [
            (0.0, 0.0),
            (1.0, 1.0),
            (40.0, 1.0),
            (51.0, 1.0),
            (141.0, 1.0),
        ],
    );
    assert_close(got, [0.0, 0.0, 0.0, 0.1, 1.0]);
}

/// A part first shown, or shown again after a pass without it, stands at its look.
#[test]
fn a_part_first_drawn_or_drawn_again_is_not_faded() {
    let ctx = context();
    let linear = motion(100, 0, Timing::Linear);
    let ask = |ctx: &Context, look: f32| fade(ctx, Id::unique("part"), look, linear);
    assert_eq!(at(&ctx, 10.0, |ctx| ask(ctx, 1.0)), (1.0, false));
    at(&ctx, 20.0, |_| ());
    assert_eq!(at(&ctx, 30.0, |ctx| ask(ctx, 0.0)), (0.0, false));
}

/// A part that appears by its motion stands at its first look where it is first drawn, or drawn
/// again after a pass without it, goes on from there, and back; with no motion it is at its
/// look at once.
#[test]
fn a_part_that_appears_sets_off_from_its_first_look() {
    let ctx = context();
    let linear = motion(100, 0, Timing::Linear);
    let ask = |ms: f64, look: f32, motion| {
        at(&ctx, ms, |ctx| {
            fade_from(ctx, Id::unique("appears"), 0.0, look, motion)
        })
        .0
    };
    let got =
        [(10.0, 1.0), (60.0, 1.0), (110.0, 1.0), (120.0, 0.0)].map(|(ms, l)| ask(ms, l, linear));
    assert_close(got, [0.0, 0.5, 1.0, 1.0]);
    assert_close([ask(170.0, 0.0, linear)], [0.5]);
    at(&ctx, 180.0, |_| ());
    assert_close([190.0, 240.0].map(|ms| ask(ms, 1.0, linear)), [0.0, 0.5]);
    at(&ctx, 250.0, |_| ());
    assert_close([ask(260.0, 1.0, None)], [1.0]);
}

/// The next frame is asked for while the look changes, and not after; with no motion the new
/// look is there at once.
#[test]
fn it_asks_for_frames_while_it_runs() {
    let ctx = context();
    let linear = motion(100, 0, Timing::Linear);
    let ask = |ms: f64, look: f32, motion| {
        at(&ctx, ms, |ctx| {
            fade(ctx, Id::unique("frames"), look, motion)
        })
    };
    assert_eq!(ask(10.0, 0.0, linear), (0.0, false));
    assert_eq!(ask(20.0, 1.0, linear), (0.0, true));
    let (half, running) = ask(70.0, 1.0, linear);
    assert!((half - 0.5).abs() < 1e-4 && running, "{half}");
    // egui runs the pass a repaint was asked for in and one more (`Context::request_repaint`)
    assert_eq!(ask(120.0, 1.0, linear), (1.0, true));
    assert_eq!(ask(121.0, 1.0, linear), (1.0, false));
    assert_eq!(ask(130.0, 0.0, None), (0.0, false));
}

/// From transparent a colour keeps its channels, premultiplied as egui keeps them; past the end
/// each stays a colour's.
#[test]
fn a_colour_fades_premultiplied() {
    let white = Color32::WHITE;
    assert_eq!(
        Color32::TRANSPARENT.part_way(&white, 0.4),
        Color32::from_rgba_premultiplied(102, 102, 102, 102)
    );
    assert_eq!(Color32::TRANSPARENT.part_way(&white, 1.1), white);
}

const HOVER: WidgetState = WidgetState::HOVER;
const NONE: WidgetState = WidgetState::NONE;
const PRESSED: WidgetState = WidgetState::PRESSED;

/// A line that fades to none, and back, is the look it goes to once it is there. Were it the end
/// of its way, a transparent line 2 wide, the part would stand on its way for good (the widgets'
/// `motion::shown` compares the two).
#[test]
fn a_line_faded_to_none_is_none_at_its_end() {
    let ctx = context();
    let motion = motion(100, 0, Timing::Linear);
    let red = Stroke::new(2.0, Color32::RED);
    let id = Id::unique("line");
    for (ms, look, want) in [
        (100.0, red, red),
        (200.0, Stroke::NONE, red),
        (300.0, Stroke::NONE, Stroke::NONE),
        (400.0, red, Stroke::new(2.0, Color32::TRANSPARENT)),
        (500.0, red, red),
    ] {
        let (shown, _) = at(&ctx, ms, |ctx| fade(ctx, id, look, motion));
        assert_eq!(shown, want, "at {ms}");
    }
}

fn line_fade(drawn: FadeDrawn, transition: Transition) -> FlagFade {
    FlagFade::new(HOVER, NONE, PartStated::STROKE, drawn, transition)
}

/// The weight of the hovered line of the part `id` at `ms`, in `state`.
fn hovered(
    ctx: &Context,
    (ms, id, among): (f64, Id, Option<Id>),
    fades: &[FlagFade],
    state: WidgetState,
) -> f32 {
    let r = kde(MotionPreference::Full);
    let (weight, _) = at(ctx, ms, |ctx| {
        let fades = FlagFades::of(ctx, (id, among), &r, fades, state);
        let states = fades.states(PartStated::STROKE);
        states
            .iter()
            .filter(|(state, _)| state.contains(HOVER))
            .map(|(_, weight)| weight)
            .sum()
    });
    weight
}

/// Each `(ms, state, weight)`: the weight the hovered line has there.
fn assert_weights(fades: &[FlagFade], asked: &[(f64, WidgetState, f32)]) {
    let ctx = context();
    for &(ms, state, want) in asked {
        let got = hovered(&ctx, (100.0 + ms, Id::unique("flag"), None), fades, state);
        assert!((got - want).abs() < 1e-4, "at {ms}: {got}, not {want}");
    }
}

#[test]
fn a_flag_s_progress_turns_round_from_where_it_stands() {
    let linear = transition(100, 0, Timing::Linear);
    assert_weights(
        &[line_fade(FadeDrawn::Both, linear)],
        &[
            (0.0, NONE, 0.0),
            (1.0, HOVER, 0.0),
            (31.0, NONE, 0.3),
            (46.0, NONE, 0.15),
            (61.0, NONE, 0.0),
        ],
    );
    // the other way is at once, its progress going on unseen
    assert_weights(
        &[line_fade(FadeDrawn::Leaving, linear)],
        &[
            (0.0, NONE, 0.0),
            (1.0, HOVER, 1.0),
            (31.0, NONE, 0.3),
            (41.0, HOVER, 1.0),
            (200.0, NONE, 1.0),
            (250.0, NONE, 0.5),
        ],
    );
}

#[test]
fn a_flag_s_fade_waits_its_delay() {
    let delayed = transition(100, 40, Timing::Linear);
    assert_weights(
        &[line_fade(FadeDrawn::Both, delayed)],
        &[
            (0.0, NONE, 0.0),
            (1.0, HOVER, 0.0),
            (40.0, HOVER, 0.0),
            (51.0, HOVER, 0.1),
        ],
    );
}

#[test]
fn a_flag_s_fade_of_0_ms_is_at_once() {
    assert_weights(
        &[line_fade(FadeDrawn::Both, transition(0, 0, Timing::Linear))],
        &[(0.0, NONE, 0.0), (1.0, HOVER, 1.0), (2.0, NONE, 0.0)],
    );
    // a curve that cannot be drawn is none
    let broken = transition(100, 0, Timing::Steps(0));
    assert_weights(
        &[line_fade(FadeDrawn::Both, broken)],
        &[(0.0, NONE, 0.0), (1.0, HOVER, 1.0)],
    );
}

#[test]
fn a_part_s_fades_start_at_their_end_where_it_was_not_drawn() {
    let ctx = context();
    let linear = transition(100, 0, Timing::Linear);
    let fades = [line_fade(FadeDrawn::Both, linear)];
    let id = Id::unique("again");
    assert_eq!(hovered(&ctx, (10.0, id, None), &fades, NONE), 0.0);
    at(&ctx, 20.0, |_| ());
    assert_eq!(hovered(&ctx, (30.0, id, None), &fades, HOVER), 1.0);
    // a theme that states other fades starts them at their end too
    let others = [line_fade(FadeDrawn::Leaving, linear)];
    assert_eq!(hovered(&ctx, (31.0, id, None), &others, NONE), 0.0);
}

/// An indicator's check goes both ways by its transition, names the state it leaves while it goes
/// off, the one it was on in last also right after a change between the two, which is at once,
/// and has no way to go under less motion.
#[test]
fn a_check_names_the_state_it_leaves() {
    let full = kde(MotionPreference::Full);
    let linear = Some(transition(100, 0, Timing::Linear));
    let (checked, partial) = (WidgetState::CHECKED, WidgetState::INDETERMINATE);
    let check = |ctx: &Context, r: &ResolvedTheme, ms, state| {
        let id = Id::unique("check");
        at(ctx, ms, |ctx| FlagFades::check(ctx, id, r, linear, state)).0
    };
    let ctx = context();
    assert_eq!(check(&ctx, &full, 0.0, NONE), None);
    assert_eq!(check(&ctx, &full, 10.0, partial), Some((partial, 0.0)));
    let close = |got: Option<(WidgetState, f32)>, state, come: f32| {
        let (of, shown) = got.expect("on its way");
        assert_eq!(of, state);
        assert!((shown - come).abs() < 0.01, "{shown} {come}");
    };
    close(check(&ctx, &full, 40.0, partial), partial, 0.3);
    assert_eq!(check(&ctx, &full, 200.0, partial), None);
    // half checked, checked and unchecked within the 100 ms
    assert_eq!(check(&ctx, &full, 210.0, checked), None, "at once");
    close(check(&ctx, &full, 220.0, NONE), checked, 1.0);
    close(check(&ctx, &full, 260.0, NONE), checked, 0.6);
    // and back the other way, from where it stands
    close(check(&ctx, &full, 270.0, partial), partial, 0.5);
    close(check(&ctx, &full, 280.0, NONE), partial, 0.6);
    // checked to partial on the way: the running fade goes on with the new mark
    close(check(&ctx, &full, 500.0, checked), checked, 0.0);
    close(check(&ctx, &full, 530.0, checked), checked, 0.3);
    close(check(&ctx, &full, 540.0, partial), partial, 0.4);
    close(check(&ctx, &full, 570.0, partial), partial, 0.7);
    assert_eq!(check(&ctx, &full, 600.0, partial), None);
    assert_eq!(check(&ctx, &full, 700.0, NONE).map(|c| c.0), Some(partial));

    let still = kde(MotionPreference::Reduced);
    assert_eq!(check(&ctx, &still, 290.0, NONE), None);
    assert_eq!(check(&ctx, &still, 300.0, checked), None);
}

/// A transition stated where the indicator is on alone: the check comes by it, also the first
/// time, and goes at once.
#[test]
fn a_transition_of_the_checked_state_alone_draws_the_way_there() {
    let full = kde(MotionPreference::Full);
    let checked = WidgetState::CHECKED;
    let check = |ctx: &Context, ms, state| {
        let stated = transition(100, 0, Timing::Linear);
        let there = (state == checked).then_some(stated);
        let id = Id::unique("checked alone");
        at(ctx, ms, |ctx| {
            FlagFades::check(ctx, id, &full, there, state)
        })
        .0
    };
    let ctx = context();
    for start in [0.0, 1000.0] {
        assert_eq!(check(&ctx, start, NONE), None);
        assert_eq!(check(&ctx, start + 10.0, checked), Some((checked, 0.0)));
        let (_, shown) = check(&ctx, start + 60.0, checked).expect("on its way");
        assert!((shown - 0.5).abs() < 0.01, "{shown}");
        assert_eq!(check(&ctx, start + 70.0, NONE), None, "at once");
        assert_eq!(check(&ctx, start + 80.0, checked), Some((checked, 0.0)));
        assert_eq!(check(&ctx, start + 300.0, checked), None);
    }
}

/// A restarting fade starts again from its end, and of the parts of one widget only the one
/// that went off last is drawn going off by it; its other fades go on.
#[test]
fn of_two_parts_the_last_to_go_off_is_drawn() {
    let ctx = context();
    let linear = transition(100, 0, Timing::Linear);
    let focus = FlagFade::new(
        WidgetState::FOCUSED,
        NONE,
        PartStated::FOCUS,
        FadeDrawn::Both,
        linear,
    )
    .restarting();
    let fades = [line_fade(FadeDrawn::Both, linear).restarting(), focus];
    let (bar, a, b) = (Id::unique("bar"), Id::unique("a"), Id::unique("b"));
    let r = kde(MotionPreference::Full);
    let pass = |ms: f64, of_a: WidgetState, of_b: WidgetState| {
        let draw = |ctx: &Context| {
            [(b, of_b), (a, of_a)].map(|(id, state)| {
                let fades = FlagFades::of(ctx, (id, Some(bar)), &r, &fades, state);
                [
                    (PartStated::STROKE, HOVER),
                    (PartStated::FOCUS, WidgetState::FOCUSED),
                ]
                .map(|(property, flag)| {
                    fades
                        .states(property)
                        .iter()
                        .filter(|(state, _)| state.contains(flag))
                        .map(|(_, weight)| weight)
                        .sum::<f32>()
                })
            })
        };
        let ([[b_hover, _], [a_hover, a_focus]], _) = at(&ctx, 100.0 + ms, draw);
        [a_hover, a_focus, b_hover]
    };
    let focused = WidgetState::FOCUSED;
    pass(0.0, HOVER, NONE);
    assert_close(pass(10.0, NONE, HOVER), [1.0, 0.0, 0.0]);
    assert_close(pass(20.0, focused, HOVER), [0.9, 0.0, 0.1]);
    pass(120.0, focused, HOVER);
    // a's focus goes off, then b's hover: a's focus line fades on
    assert_close(pass(130.0, NONE, HOVER), [0.0, 1.0, 1.0]);
    assert_close(pass(140.0, NONE, NONE), [0.0, 0.9, 1.0]);
    assert_close(pass(150.0, NONE, NONE), [0.0, 0.8, 0.9]);
    // b's hover comes on again, from 0; then a's goes off and b's is gone at once
    assert_close(pass(160.0, HOVER, HOVER), [0.0, 0.7, 0.0]);
    pass(260.0, HOVER, NONE);
    // b, drawn before a, is gone in the very frame a goes off in, whose first pass is discarded
    assert_close(pass(270.0, NONE, NONE), [1.0, 0.0, 0.0]);
    let passes = ctx.cumulative_pass_nr();
    assert_close(pass(280.0, NONE, NONE), [0.9, 0.0, 0.0]);
    assert_eq!(ctx.cumulative_pass_nr(), passes + 1, "nothing to discard");
    // one that has come to its end is not waited for
    pass(390.0, NONE, HOVER);
    let passes = ctx.cumulative_pass_nr();
    assert_close(pass(400.0, NONE, NONE), [0.0, 0.0, 1.0]);
    assert_eq!(ctx.cumulative_pass_nr(), passes + 1, "nothing to discard");
}

/// The first fade of the list that runs and names a property draws it.
#[test]
fn the_first_running_fade_wins() {
    let ctx = context();
    let linear = transition(100, 0, Timing::Linear);
    let pressed = FlagFade::new(PRESSED, NONE, PartStated::STROKE, FadeDrawn::Both, linear);
    let fades = [line_fade(FadeDrawn::Both, linear), pressed];
    let r = kde(MotionPreference::Full);
    let ask = |ms: f64, state: WidgetState| {
        let (states, _) = at(&ctx, ms, |ctx| {
            FlagFades::of(ctx, (Id::unique("two"), None), &r, &fades, state)
                .states(PartStated::STROKE)
        });
        states
    };
    ask(10.0, NONE);
    ask(11.0, PRESSED | HOVER);
    let got = ask(41.0, PRESSED | HOVER);
    let [(a, at_a), (b, at_b)] = got.as_slice() else {
        panic!("{got:?}");
    };
    assert_eq!((*a, *b), (PRESSED, PRESSED | HOVER));
    assert!((at_a - 0.7).abs() < 1e-4 && (at_b - 0.3).abs() < 1e-4);
}

/// A line mixes its width as a number and its colour premultiplied; an end with no line is the
/// other's at alpha 0, at its width; an end the theme leaves unstated leaves the change at once.
#[test]
fn lines_mix_by_weight() {
    let red = |width: f32| Some(Stroke::new(width, Color32::RED));
    let mix = |at_rest: Option<Stroke>, hovered: Option<Stroke>| {
        FlagFades::mix_lines(&[(NONE, 0.5), (HOVER, 0.5)], |state| {
            if state == HOVER { hovered } else { at_rest }
        })
    };
    let half = Color32::from_rgba_unmultiplied(255, 0, 0, 128);
    assert_eq!(mix(red(1.0), red(2.0)), red(1.5));
    assert_eq!(
        mix(Some(Stroke::NONE), red(2.0)),
        Some(Stroke::new(2.0, half))
    );
    assert_eq!(mix(None, red(2.0)), None);
}
