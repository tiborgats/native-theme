//! Where a spinner's arc and a busy bar's pieces stand at a moment:
//! `SpinnerWidget::arc_ends` and `ProgressBarWidget::indeterminate_spans`.

use super::*;
use crate::motion::Timing;
use std::sync::Arc;
use std::time::Duration;

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// `drawn` within a ten-thousandth of `expected`.
fn close(drawn: &[[f32; 2]], expected: &[[f32; 2]]) -> bool {
    drawn.len() == expected.len()
        && drawn
            .iter()
            .flatten()
            .zip(expected.iter().flatten())
            .all(|(a, b)| (a - b).abs() < 1e-4)
}

fn spinner(motion: Option<ArcMotion>, period_ms: Option<f32>) -> SpinnerWidget {
    let mut spinner = SpinnerWidget::unstated(WidgetOrigin::Native);
    spinner.arc_motion = motion;
    spinner.period_ms = period_ms;
    spinner
}

/// An arc whose trailing end turns evenly, once in 1000 ms, while it grows from 10 to 110 degrees
/// in 400, shrinks in 500 and rests for 300: the trailing end goes on through each, and the next
/// round of the length starts at 1200 while the turn is at its 200.
#[test]
fn an_arc_s_trailing_end_turns_evenly() {
    let motion = ArcMotion::new(10.0, 110.0, 400, 500, 300, ArcTurns::TrailingEnd);
    let spinner = spinner(Some(motion), Some(1000.0));
    for (at, ends) in [
        (0, [0.0, 10.0]),
        (200, [72.0, 132.0]),
        (400, [144.0, 254.0]),
        (650, [234.0, 294.0]),
        (900, [324.0, 334.0]),
        (950, [342.0, 352.0]),
        (1000, [0.0, 10.0]),
        (1200, [72.0, 82.0]),
        (1400, [144.0, 204.0]),
        (6_000_000, [0.0, 10.0]),
    ] {
        let drawn = spinner.arc_ends(ms(at));
        assert!(
            drawn.is_some_and(|drawn| close(&[drawn], &[ends])),
            "{at}: {drawn:?}"
        );
    }
}

/// windows.md E71: an arc from 0 to 180 degrees and back, 1000 ms each way, whose middle turns
/// once in 2000 / 3 ms, 540 degrees in each half: its trailing end turns 450 while it grows and
/// 630 while it shrinks. Three turns are one round of the length, so the arc is where it was at
/// the start of every round, an hour later too.
#[test]
fn an_arc_s_middle_turns_evenly() {
    let motion = ArcMotion::new(0.0, 180.0, 1000, 1000, 0, ArcTurns::Middle);
    let spinner = spinner(Some(motion), Some(2000.0 / 3.0));
    let mut turned = 0.0_f32;
    let mut before: Option<f32> = None;
    let mut at_half: Option<f32> = None;
    for step in 0..=600 {
        let Some([trailing, leading]) =
            spinner.arc_ends(Duration::from_secs_f64(step as f64 / 300.0))
        else {
            panic!("no arc");
        };
        assert!((0.0..360.0).contains(&trailing));
        let middle = f64::from(trailing + leading) / 2.0;
        let even = 1080.0 * step as f64 / 600.0;
        let apart = (middle - even).rem_euclid(360.0);
        assert!(!(1e-3..=360.0 - 1e-3).contains(&apart), "{step}: {apart}");
        if let Some(before) = before {
            turned += (trailing - before + 360.0).rem_euclid(360.0);
        }
        before = Some(trailing);
        if step == 300 {
            assert!((leading - trailing - 180.0).abs() < 1e-3);
            at_half = Some(turned);
        }
    }
    assert!(at_half.is_some_and(|turned| (turned - 450.0).abs() < 0.1));
    assert!((turned - 1080.0).abs() < 0.1, "{turned}");
    for round in [1, 1800] {
        let ends = spinner.arc_ends(ms(round * 2000 + 500));
        let apart = ends.map(|[trailing, leading]| {
            (f64::from(trailing + leading) / 2.0 - 270.0 + 180.0).rem_euclid(360.0) - 180.0
        });
        assert!(
            apart.is_some_and(|apart| apart.abs() < 0.1),
            "{round}: {ends:?}"
        );
    }
}

/// A spinner whose arc's motion or period is unstated, or of no length, has no such arc.
#[test]
fn an_arc_without_a_motion_or_a_period_is_not_placed() {
    let motion = ArcMotion::new(0.0, 180.0, 1000, 1000, 0, ArcTurns::Middle);
    let still = ArcMotion::new(0.0, 180.0, 0, 0, 0, ArcTurns::Middle);
    for spinner in [
        spinner(None, Some(1000.0)),
        spinner(Some(motion), None),
        spinner(Some(motion), Some(0.0)),
        spinner(Some(motion), Some(f32::NAN)),
        spinner(Some(still), Some(1000.0)),
    ] {
        assert_eq!(spinner.arc_ends(ms(100)), None);
    }
    let shrinks_at_once = ArcMotion::new(20.0, 90.0, 100, 0, 100, ArcTurns::TrailingEnd);
    let spinner = spinner(Some(shrinks_at_once), Some(360.0));
    assert_eq!(spinner.arc_ends(ms(0)), Some([0.0, 20.0]));
    assert_eq!(spinner.arc_ends(ms(100)), Some([100.0, 120.0]));
}

fn bar(motion: Option<IndeterminateMotion>, period_ms: Option<u32>) -> ProgressBarWidget {
    let mut bar = ProgressBarWidget::unstated(WidgetOrigin::Native);
    bar.indeterminate_motion = motion;
    bar.indeterminate_period_ms = period_ms;
    bar
}

/// A sliding segment: to the far end in the first half of the cycle and back in the second, whole
/// at both ends.
#[test]
fn a_sliding_segment_goes_to_and_fro() {
    let bar = bar(Some(IndeterminateMotion::Slide { length: 0.2 }), Some(1000));
    for (at, span) in [
        (0, [0.0, 0.2]),
        (250, [0.4, 0.6]),
        (500, [0.8, 1.0]),
        (750, [0.4, 0.6]),
        (1000, [0.0, 0.2]),
        (1125, [0.2, 0.4]),
    ] {
        let drawn = bar.indeterminate_spans(ms(at));
        assert!(
            drawn.as_deref().is_some_and(|drawn| close(drawn, &[span])),
            "{at}: {drawn:?}"
        );
    }
}

/// A fill that grows from one end and shrinks into the other, there and back (macos-rows.md
/// MAC-49.1): four quarters, nothing at the start and at the half.
#[test]
fn a_growing_fill_shrinks_into_the_other_end_and_comes_back() {
    let bar = bar(Some(IndeterminateMotion::GrowShrink), Some(2000));
    for (at, spans) in [
        (0, vec![]),
        (125, vec![[0.0, 0.25]]),
        (500, vec![[0.0, 1.0]]),
        (625, vec![[0.25, 1.0]]),
        (1000, vec![]),
        (1125, vec![[0.75, 1.0]]),
        (1500, vec![[0.0, 1.0]]),
        (1625, vec![[0.0, 0.75]]),
        (2125, vec![[0.0, 0.25]]),
    ] {
        let drawn = bar.indeterminate_spans(ms(at));
        assert!(
            drawn.as_deref().is_some_and(|drawn| close(drawn, &spans)),
            "{at}: {drawn:?}"
        );
    }
}

/// With a rest at each end (macos-rows.md MAC-49.1) a sliding segment leaves the bar there, and the
/// piece without length stays in the list for the dot that is drawn: at 0, in the rest, half way, in
/// the second rest and on the way back. Without a rest the same list is empty or whole.
#[test]
fn a_busy_bar_rests_at_its_ends() {
    let mut slide = bar(Some(IndeterminateMotion::Slide { length: 0.2 }), Some(1000));
    let mut grow = bar(Some(IndeterminateMotion::GrowShrink), Some(1000));
    for bar in [&mut slide, &mut grow] {
        bar.indeterminate_rest_ms = Some(100);
    }
    for (bar, rows) in [
        (
            &slide,
            [
                (0, [0.0, 0.0]),
                (99, [0.0, 0.0]),
                (150, [0.0, 0.15]),
                (300, [0.4, 0.6]),
                (599, [1.0, 1.0]),
                (800, [0.4, 0.6]),
                (1050, [0.0, 0.0]),
            ],
        ),
        (
            &grow,
            [
                (0, [0.0, 0.0]),
                (99, [0.0, 0.0]),
                (150, [0.0, 0.25]),
                (300, [0.0, 1.0]),
                (599, [1.0, 1.0]),
                (650, [0.75, 1.0]),
                (1050, [0.0, 0.0]),
            ],
        ),
    ] {
        for (at, span) in rows {
            let drawn = bar.indeterminate_spans(ms(at));
            assert!(
                drawn.as_deref().is_some_and(|drawn| close(drawn, &[span])),
                "{at}: {drawn:?}"
            );
        }
    }
    for rest in [500, 501, u32::MAX] {
        for bar in [&mut slide, &mut grow] {
            bar.indeterminate_rest_ms = Some(rest);
            assert_eq!(bar.indeterminate_spans(ms(50)), None, "{rest}");
        }
    }
}

/// windows.md E69: two segments, 0.4 and 0.6 of the bar, in one cycle of 2000 ms, cut to the bar
/// and out of sight outside their times.
#[test]
fn segments_move_in_their_own_times_cut_to_the_bar() {
    let curve = Timing::CubicBezier(0.4, 0.0, 0.6, 1.0);
    let segments = IndeterminateMotion::Segments(Arc::from([
        IndeterminateSegment::new(0.4, -0.4, 1.2, 0, 1500, curve),
        IndeterminateSegment::new(0.6, -0.9, 0.996, 750, 2000, curve),
    ]));
    let bar = bar(Some(segments), Some(2000));
    for (at, spans) in [
        (0, vec![]),
        (750, vec![[0.4, 0.8]]),
        (1375, vec![[0.048, 0.648]]),
        (1999, vec![[0.996, 1.0]]),
        (2750, vec![[0.4, 0.8]]),
    ] {
        let drawn = bar.indeterminate_spans(ms(at));
        assert!(
            drawn.as_deref().is_some_and(|drawn| close(drawn, &spans)),
            "{at}: {drawn:?}"
        );
    }
}

/// Each segment along its own curve, in the segments' order; one that ends after the cycle is cut
/// short by the next round.
#[test]
fn segments_follow_their_own_curves() {
    let segments = IndeterminateMotion::Segments(Arc::from([
        IndeterminateSegment::new(0.1, 0.9, 0.0, 0, 1000, Timing::Linear),
        IndeterminateSegment::new(0.1, 0.0, 0.8, 0, 2000, Timing::QuadInOut),
    ]));
    let bar = bar(Some(segments), Some(1000));
    for (at, spans) in [
        (500, [[0.45, 0.55], [0.1, 0.2]]),
        (1500, [[0.45, 0.55], [0.1, 0.2]]),
    ] {
        let drawn = bar.indeterminate_spans(ms(at));
        assert!(
            drawn.as_deref().is_some_and(|drawn| close(drawn, &spans)),
            "{at}: {drawn:?}"
        );
    }
}

/// A bar whose motion or cycle is unstated, whose cycle has no length or whose segment's curve
/// draws none is not placed; a segment out of its time asks its curve for nothing.
#[test]
fn a_busy_bar_without_a_motion_or_a_cycle_is_not_placed() {
    let undrawn = Timing::CubicBezier(2.0, 0.0, 0.5, 1.0);
    let undrawn = IndeterminateMotion::Segments(Arc::from([
        IndeterminateSegment::new(0.1, 0.0, 0.9, 0, 400, Timing::Linear),
        IndeterminateSegment::new(0.1, 0.0, 0.9, 500, 900, undrawn),
    ]));
    for bar in [
        bar(None, Some(1000)),
        bar(Some(IndeterminateMotion::GrowShrink), None),
        bar(Some(IndeterminateMotion::GrowShrink), Some(0)),
        bar(Some(undrawn.clone()), Some(1000)),
    ] {
        assert_eq!(bar.indeterminate_spans(ms(600)), None);
    }
    // Out of that segment's time too, where the other one alone would stand.
    for at in [200, 450, 950] {
        assert_eq!(
            bar(Some(undrawn.clone()), Some(1000)).indeterminate_spans(ms(at)),
            None
        );
    }
}
