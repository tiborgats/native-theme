use iced_core::{Size, mouse, window};
use native_theme::{
    Color, Corners, Direction, IndeterminateSegment, Paint, PartPatch, Preset, ProgressBarPatch,
    ProgressBarRule, Stroke, Theme, ThemeContext, ThemePatch, Timing, WidgetPatchMap,
};

use super::*;
use crate::widgets::ProgressBar;
use crate::widgets::text_field::tests::{El, TestResult, Timed};

const WIDTH: f32 = 200.0;
/// The cycle, in milliseconds. A window's first frame, in which the fill sets
/// off, is half a cycle before the times it counts.
const PERIOD: u32 = 2_000;
const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const WHITE: [u8; 3] = [255; 3];

/// kde-breeze's bar, its fill red and its groove `groove`, both square with
/// no line, and the busy one moving by `bar`, still under less motion.
fn stated(bar: ProgressBarPatch, groove: Paint, context: &ThemeContext) -> ResolvedTheme {
    shaped(bar, groove, 0.0, context)
}

/// [`stated`] with the fill and the groove on corners of `radius`.
fn shaped(
    bar: ProgressBarPatch,
    groove: Paint,
    radius: f32,
    context: &ThemeContext,
) -> ResolvedTheme {
    let part = |fill: Paint| {
        PartPatch::new()
            .fill(fill)
            .stroke(Stroke::uniform(0.0, Color::TRANSPARENT))
            .corners(Corners::uniform(radius))
    };
    let rule = || {
        ProgressBarRule::new()
            .track(part(groove.clone()))
            .fill(part(Paint::solid(Color::rgb(1.0, 0.0, 0.0))))
    };
    let bar = bar
        .indeterminate_period_ms(PERIOD)
        .indeterminate_ignores_motion(false);
    Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().widget_rules(WidgetPatchMap::new().progress_bar(bar)))
        .with_patch(
            ThemePatch::new()
                .progress_bar(rule())
                .progress_bar(rule().states(WidgetState::INDETERMINATE)),
        )
        .resolve(context)
}

fn blue() -> Paint {
    Paint::solid(Color::rgb(0.0, 0.0, 1.0))
}

fn busy(r: &ResolvedTheme) -> Result<Timed<'static>, Box<dyn std::error::Error>> {
    let bar = ProgressBar::new(r, None)?;
    Ok(Timed::new(bar.into(), Size::new(WIDTH, 20.0))?)
}

/// The columns in red of the frame `ms` into a cycle, every other one being
/// `ground`, as runs from their first to after their last.
fn pieces(window: &mut Timed<'_>, ms: u64, ground: [u8; 3]) -> Vec<(u32, u32)> {
    let frame = window.at(u64::from(PERIOD) / 2 + ms, mouse::Cursor::Unavailable);
    let like = |got: [u8; 3], want: [u8; 3]| {
        got.iter()
            .zip(want)
            .all(|(got, want)| got.abs_diff(want) <= 1)
    };
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for x in 0..WIDTH as u32 {
        let px = frame.px((x, 2));
        if like(px, ground) {
            continue;
        }
        assert!(like(px, RED), "{ms}: {px:?} at {x}");
        match runs.last_mut() {
            Some((_, end)) if *end == x => *end = x + 1,
            _ => runs.push((x, x + 1)),
        }
    }
    runs
}

/// A stated block a quarter of the bar long goes to the far end in half the
/// period and back in the other, in the groove, mirrored from right to left;
/// every frame asks for the next. Without the code the bar is its stripes.
#[test]
fn a_stated_block_slides_there_and_back() -> TestResult {
    let light = ThemeContext::light();
    let slide = || {
        ProgressBarPatch::new().indeterminate_motion(IndeterminateMotion::Slide { length: 0.25 })
    };
    let r = stated(slide(), blue(), &light);
    let mut window = busy(&r)?;
    let places = [
        (0, (0, 50)),
        (500, (75, 125)),
        (1_000, (150, 200)),
        (1_500, (75, 125)),
        (2_000, (0, 50)),
    ];
    for (ms, piece) in places {
        assert_eq!(pieces(&mut window, ms, BLUE), [piece], "{ms}");
        assert_eq!(window.asked, window::RedrawRequest::NextFrame, "{ms}");
    }
    let r = stated(slide(), blue(), &light.with_direction(Direction::Rtl));
    let mut window = busy(&r)?;
    for (ms, (start, end)) in places {
        let mirrored = (WIDTH as u32 - end, WIDTH as u32 - start);
        assert_eq!(pieces(&mut window, ms, BLUE), [mirrored], "{ms}, mirrored");
    }
    Ok(())
}

/// A stated fill that grows over the bar and shrinks into its other end, then
/// back, a quarter of the period each. Without the code the bar is its
/// stripes.
#[test]
fn a_stated_fill_grows_and_shrinks() -> TestResult {
    let patch = ProgressBarPatch::new().indeterminate_motion(IndeterminateMotion::GrowShrink);
    let mut window = busy(&stated(patch, blue(), &ThemeContext::light()))?;
    let places = [
        (250, (0, 100)),
        (500, (0, 200)),
        (750, (100, 200)),
        (1_250, (100, 200)),
        (1_750, (0, 100)),
    ];
    for (ms, piece) in places {
        assert_eq!(pieces(&mut window, ms, BLUE), [piece], "{ms}");
    }
    Ok(())
}

/// Where the theme states a rest at the ends (MAC-49.1), a block runs out of
/// the bar there and the fill's least length stays in sight while it rests,
/// mirrored from right to left. Without the least length the rest shows no
/// fill.
#[test]
fn a_block_rests_at_the_ends_as_its_least_length() -> TestResult {
    let slide = || {
        ProgressBarPatch::new()
            .indeterminate_motion(IndeterminateMotion::Slide { length: 0.25 })
            .indeterminate_rest_ms(250)
    };
    let least = PartPatch::new().min_size([Some(6.0), None]);
    let least = ThemePatch::new().progress_bar(ProgressBarRule::new().fill(least));
    let places = [
        (0, (0, 6)),
        (200, (0, 6)),
        (625, (75, 125)),
        (1_000, (194, 200)),
        (1_200, (194, 200)),
        (1_625, (75, 125)),
    ];
    for direction in [Direction::Ltr, Direction::Rtl] {
        let context = ThemeContext::light().with_direction(direction);
        let mut r = stated(slide(), blue(), &context);
        r.apply_patch(&least);
        let mut window = busy(&r)?;
        for (ms, (start, end)) in places {
            let want = match direction {
                Direction::Rtl => (WIDTH as u32 - end, WIDTH as u32 - start),
                _ => (start, end),
            };
            assert_eq!(pieces(&mut window, ms, BLUE), [want], "{direction:?}, {ms}");
        }
    }
    Ok(())
}

/// Two pieces, each in its own time, the second setting off half a second
/// after the first has gone.
fn two() -> ProgressBarPatch {
    ProgressBarPatch::new().indeterminate_motion(IndeterminateMotion::Segments(
        [
            IndeterminateSegment::new(0.4, -0.4, 1.0, 0, 1_000, Timing::Linear),
            IndeterminateSegment::new(0.2, 0.0, 0.8, 1_500, 2_000, Timing::Linear),
        ]
        .into(),
    ))
}

/// The stated pieces are drawn each in its own time, cut at the bar's ends,
/// in no groove where that has no fill, in one where it has. Between them one
/// frame is asked for, the one in which the next sets off. Without the code
/// the bar is its stripes, in its groove.
#[test]
fn stated_pieces_move_each_in_its_own_time() -> TestResult {
    for (groove, ground) in [(Paint::None, WHITE), (blue(), BLUE)] {
        let mut window = busy(&stated(two(), groove, &ThemeContext::light()))?;
        for (ms, piece) in [(250, (0, 70)), (500, (60, 140)), (1_750, (80, 120))] {
            assert_eq!(pieces(&mut window, ms, ground), [piece], "{ms}");
            assert_eq!(window.asked, window::RedrawRequest::NextFrame, "{ms}");
        }
        assert!(pieces(&mut window, 3_100, ground).is_empty());
        let first = window.asked;
        assert!(matches!(first, window::RedrawRequest::At(_)), "{first:?}");
        assert!(pieces(&mut window, 3_300, ground).is_empty());
        assert_eq!(window.asked, first, "the same frame");
    }
    Ok(())
}

/// In a round bar a short piece at an end, or just beside one, is drawn within
/// the bar's own curve: no pixel of it is redder than in the bar filled whole.
/// On corners of its own, held to half its length, it would reach out of the
/// round end.
#[test]
fn a_short_piece_stays_in_the_round_ends() -> TestResult {
    // tiny-skia covers a pixel in 16 steps of 16; a round end that is a whole
    // circle and one of a long bar fall one apart.
    const STEP: u8 = 16;
    let light = ThemeContext::light();
    let grow = || ProgressBarPatch::new().indeterminate_motion(IndeterminateMotion::GrowShrink);
    let beside = ProgressBarPatch::new().indeterminate_motion(IndeterminateMotion::Segments(
        [IndeterminateSegment::new(
            0.01,
            0.005,
            0.005,
            0,
            PERIOD,
            Timing::Linear,
        )]
        .into(),
    ));
    let bar = |patch| shaped(patch, Paint::None, 100.0, &light);
    let red = |window: &Timed<'_>, x, y| {
        let [_, green, _] = window.px((x, y));
        u8::MAX - green
    };
    let mut still = bar(grow());
    still.progress_bar.indeterminate_period_ms = Some(0);
    let mut whole = busy(&still)?;
    whole.at(0, mouse::Cursor::Unavailable);
    for (patch, ms) in [(grow(), 5), (grow(), 995), (beside, 500)] {
        let mut window = busy(&bar(patch))?;
        window.at(u64::from(PERIOD) / 2 + ms, mouse::Cursor::Unavailable);
        let mut drawn = false;
        for (x, y) in (0..WIDTH as u32).flat_map(|x| (0..20).map(move |y| (x, y))) {
            let (got, most) = (red(&window, x, y), red(&whole, x, y));
            drawn |= got > 0;
            assert!(
                got <= most.saturating_add(STEP),
                "{ms}: {got} at {x}, {y}, {most} in the whole bar"
            );
        }
        assert!(drawn, "{ms}: no piece");
    }
    Ok(())
}

/// The wait between two pieces ends when the next sets off, in this cycle or
/// the next one; none while one is on its way.
#[test]
fn the_next_piece_is_waited_for_to_its_start() -> TestResult {
    let mut r = stated(two(), blue(), &ThemeContext::light());
    let wait =
        |r: &ResolvedTheme, ms: u64| until_the_next(&r.progress_bar, Duration::from_millis(ms));
    assert_eq!(wait(&r, 0), None);
    assert_eq!(wait(&r, 999), None);
    assert_eq!(wait(&r, 1_000), Some(Duration::from_millis(500)));
    assert_eq!(wait(&r, 5_499), Some(Duration::from_millis(1)));
    assert_eq!(wait(&r, 1_500), None);
    r.progress_bar.indeterminate_motion = Some(IndeterminateMotion::Segments(
        [IndeterminateSegment::new(
            0.4,
            0.0,
            0.6,
            500,
            1_000,
            Timing::Linear,
        )]
        .into(),
    ));
    assert_eq!(wait(&r, 1_200), Some(Duration::from_millis(1_300)));
    Ok(())
}

/// Under less motion the bar is filled whole and asks no frame; where the
/// theme states that it ignores the preference it moves. So too with a period
/// of 0, whatever it ignores.
#[test]
fn less_motion_fills_the_bar_and_asks_no_frame() -> TestResult {
    for motion in [MotionPreference::Reduced, MotionPreference::None] {
        let mut r = stated(two(), blue(), &ThemeContext::light().with_motion(motion));
        let mut window = busy(&r)?;
        for ms in [0, 500, 1_100] {
            assert_eq!(pieces(&mut window, ms, BLUE), [(0, 200)], "{motion:?}");
            assert_eq!(window.asked, window::RedrawRequest::Wait, "{motion:?}");
        }
        r.progress_bar.indeterminate_ignores_motion = Some(true);
        let mut window = busy(&r)?;
        assert_eq!(pieces(&mut window, 500, BLUE), [(60, 140)], "{motion:?}");
        r.progress_bar.indeterminate_period_ms = Some(0);
        let mut window = busy(&r)?;
        assert_eq!(pieces(&mut window, 500, BLUE), [(0, 200)], "{motion:?}");
        assert_eq!(window.asked, window::RedrawRequest::Wait, "{motion:?}");
    }
    Ok(())
}

/// A list of no piece is no motion: the bar is filled whole and asks no
/// frame, where it would be empty and ask for each.
#[test]
fn a_list_of_no_piece_stands_still() -> TestResult {
    let mut r = stated(two(), blue(), &ThemeContext::light());
    r.progress_bar.indeterminate_motion = Some(IndeterminateMotion::Segments([].into()));
    let mut window = busy(&r)?;
    assert_eq!(pieces(&mut window, 500, BLUE), [(0, 200)]);
    assert_eq!(window.asked, window::RedrawRequest::Wait);
    Ok(())
}

/// A known value is no matter of the busy bar's motion, and one out of view
/// asks no frame.
#[test]
fn a_known_value_and_a_bar_out_of_view_ask_no_frame() -> TestResult {
    let r = stated(two(), Paint::None, &ThemeContext::light());
    let bar = ProgressBar::new(&r, Some(0.5))?;
    let mut window = Timed::new(bar.into(), Size::new(WIDTH, 20.0))?;
    assert_eq!(pieces(&mut window, 500, WHITE), [(0, 100)]);
    assert_eq!(window.asked, window::RedrawRequest::Wait);

    let below: El<'_> = iced_widget::container(ProgressBar::new(&r, None)?)
        .padding(iced_core::Padding {
            top: 100.0,
            ..iced_core::Padding::ZERO
        })
        .into();
    let mut window = Timed::new(below, Size::new(WIDTH, 20.0))?;
    window.at(0, mouse::Cursor::Unavailable);
    assert_eq!(window.asked, window::RedrawRequest::Wait);
    Ok(())
}

/// A piece on a curve that is no function of time costs the bar its motion
/// alone, which `transitions_unmapped` names; a theme that states no motion
/// has none to draw (ios-13, material-3).
#[test]
fn a_way_that_cannot_be_drawn_is_reported_and_a_silent_theme_has_none() -> TestResult {
    let light = ThemeContext::light();
    let mut r = stated(two(), blue(), &light);
    let curve = Timing::CubicBezier(2.0, 0.0, 0.5, 1.0);
    r.progress_bar.indeterminate_motion = Some(IndeterminateMotion::Segments(
        [IndeterminateSegment::new(0.4, 0.0, 0.6, 0, 1_000, curve)].into(),
    ));
    let mut window = busy(&r)?;
    assert_eq!(pieces(&mut window, 500, BLUE), [(0, 200)], "still");
    assert_eq!(window.asked, window::RedrawRequest::Wait);
    let home = crate::Unmapped("progress_bar.indeterminate_motion");
    assert!(crate::widgets::transitions_unmapped(&r).contains(&home));
    r.progress_bar.indeterminate_motion = Some(IndeterminateMotion::GrowShrink);
    assert!(!crate::widgets::transitions_unmapped(&r).contains(&home));
    for preset in &[Preset::Ios13, Preset::Material3] {
        for context in [&light, &ThemeContext::dark()] {
            let r = Theme::preset(*preset).resolve(context);
            assert_eq!(Moving::of(&r, WidgetState::NONE, 0.0)?, None, "{preset:?}");
        }
    }
    Ok(())
}
