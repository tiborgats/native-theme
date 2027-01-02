use native_theme::icons::IconSet;
use native_theme::{
    ArcMotion, ArcTurns, Color as Stated, Preset, ResolvedTheme, SpinnerPatch, SpinnerSpokes,
    Theme, ThemeContext, ThemePatch, WidgetPatchMap,
};

use super::*;
use crate::Unmapped;
use crate::widgets::Timed;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The spinner's side, and the radius of its stroke's middle.
const SIDE: f32 = 36.0;
const MIDDLE: f32 = 15.0;

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const WHITE: [u8; 3] = [255; 3];

/// kde-breeze with `spinner` laid over it, [`SIDE`] across in no more room,
/// its stroke 6 wide and red.
fn stated(spinner: SpinnerPatch) -> ResolvedTheme {
    let sized = SpinnerPatch::new()
        .diameter(SIDE)
        .room(SIDE)
        .stroke_width(6.0)
        .color(Stated::rgb(1.0, 0.0, 0.0));
    let patched = |spinner| ThemePatch::new().widget_rules(WidgetPatchMap::new().spinner(spinner));
    Theme::preset(Preset::KdeBreeze)
        .with_patch(patched(sized))
        .with_patch(patched(spinner))
        .resolve(&ThemeContext::light())
}

/// The frame of `r`'s spinner `elapsed` ms into its animation, its fade done.
fn frame(
    r: &ResolvedTheme,
    elapsed: u64,
    reduce_motion: bool,
) -> Result<Timed<'static>, Box<dyn std::error::Error>> {
    let spinner = crate::spinner(r, IconSet::SfSymbols, None)?;
    let view = spinner.view(Duration::from_millis(elapsed), reduce_motion);
    let mut window = Timed::new(view, iced_core::Size::new(SIDE, SIDE))?;
    window.at(0, mouse::Cursor::Unavailable);
    Ok(window)
}

/// The pixel `radius` from the middle, `degrees` clockwise from the top.
fn px(frame: &Timed<'_>, degrees: f32, radius: f32) -> [u8; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = |along: f32| (SIDE / 2.0 + along).floor() as u32;
    frame.px((at(radius * sin), at(-radius * cos)))
}

#[track_caller]
fn assert_px(frame: &Timed<'_>, (degrees, radius): (f32, f32), want: [u8; 3], what: &str) {
    let got = px(frame, degrees, radius);
    assert!(
        got.iter()
            .zip(want)
            .all(|(got, want)| got.abs_diff(want) <= 2),
        "{what}: {got:?} at {degrees} degrees, {radius} out, expected {want:?}"
    );
}

/// An arc from nothing to 180 degrees in 1 s and back in 1 s, once round in
/// 4 s, over a green ring.
fn growing(turns: ArcTurns) -> SpinnerPatch {
    SpinnerPatch::new()
        .kind(SpinnerKind::Arc)
        .period_ms(4_000.0)
        .ring_color(Stated::rgb(0.0, 1.0, 0.0))
        .arc_motion(ArcMotion::new(0.0, 180.0, 1000, 1000, 0, turns))
}

/// A stated `spinner.arc_motion` is the arc's: a dot at the top as it
/// starts; a second in, a quarter round and half the ring long, centred on
/// that quarter or after it, as `ArcMotion::turns` has it, its ends round.
/// Without the code an arc of 240 degrees turns, and no ring shows.
#[test]
fn an_arc_grows_as_the_theme_states_over_its_ring() -> TestResult {
    let r = stated(growing(ArcTurns::Middle));
    let start = frame(&r, 0, false)?;
    assert_px(&start, (0.0, MIDDLE), RED, "a dot as it starts");
    for degrees in [90.0, 180.0, 270.0] {
        assert_px(&start, (degrees, MIDDLE), GREEN, "the ring as it starts");
    }
    assert_px(&start, (0.0, 0.0), WHITE, "the middle");

    let grown = frame(&r, 1_000, false)?;
    for degrees in [45.0, 90.0, 135.0] {
        assert_px(&grown, (degrees, MIDDLE), RED, "centred on the quarter");
    }
    for degrees in [225.0, 270.0, 315.0] {
        assert_px(&grown, (degrees, MIDDLE), GREEN, "the ring beside it");
    }
    for degrees in [-5.0, 185.0] {
        assert_px(&grown, (degrees, MIDDLE), RED, "a round end");
    }

    let after = frame(&stated(growing(ArcTurns::TrailingEnd)), 1_000, false)?;
    for degrees in [135.0, 180.0, 225.0] {
        assert_px(&after, (degrees, MIDDLE), RED, "after the quarter");
    }
    for degrees in [0.0, 45.0, 315.0] {
        assert_px(&after, (degrees, MIDDLE), GREEN, "the ring beside it");
    }
    Ok(())
}

/// Under reduced motion the arc stands as it is at its longest the first
/// time, whatever the time; where the theme states `spinner.ignores_motion`
/// it goes on. Without the code it stands at its start, where it has no
/// length, and goes on under no theme.
#[test]
fn a_still_arc_stands_at_its_longest_unless_it_ignores_motion() -> TestResult {
    let r = stated(growing(ArcTurns::Middle));
    for elapsed in [0, 2_000, 3_333] {
        let still = frame(&r, elapsed, true)?;
        assert_px(&still, (90.0, MIDDLE), RED, "held still");
        assert_px(&still, (270.0, MIDDLE), GREEN, "held still");
    }
    assert!(!crate::spinner(&r, IconSet::SfSymbols, None)?.is_moving(true));

    let r = stated(growing(ArcTurns::Middle).ignores_motion(true));
    assert!(crate::spinner(&r, IconSet::SfSymbols, None)?.is_moving(true));
    let on = frame(&r, 2_000, true)?;
    assert_px(&on, (180.0, MIDDLE), RED, "it goes on");
    assert_px(&on, (90.0, MIDDLE), GREEN, "it goes on");
    Ok(())
}

/// A spinner told that nothing runs needs no timer once it is gone: at once
/// where the theme states no fade, or under less motion; while it may still
/// fade it does.
#[test]
fn a_stopped_spinner_needs_no_timer() -> TestResult {
    let mut r = stated(SpinnerPatch::new().ignores_motion(true));
    for fades in [false, true] {
        r.spinner.fade = fades.then_some(native_theme::Transition {
            duration_ms: 200,
            delay_ms: 0,
            timing: native_theme::Timing::Linear,
        });
        let spinner = crate::spinner(&r, IconSet::SfSymbols, None)?;
        assert!(spinner.is_moving(false) && spinner.is_moving(true));
        let stopped = spinner.running(false);
        assert_eq!(stopped.is_moving(false), fades);
        assert!(!stopped.is_moving(true));
    }
    Ok(())
}

/// An arc with a rest and no time to shrink in is at its least length again
/// in the moment it has grown: the still one stands just before, half the
/// ring long. At that moment itself it would be the dot of its rest.
#[test]
fn a_still_arc_that_rests_at_once_stands_at_its_longest() -> TestResult {
    let motion = ArcMotion::new(0.0, 180.0, 1000, 0, 500, ArcTurns::Middle);
    let r = stated(growing(ArcTurns::Middle).arc_motion(motion));
    let still = frame(&r, 0, true)?;
    for degrees in [45.0, 90.0, 135.0] {
        assert_px(&still, (degrees, MIDDLE), RED, "held still");
    }
    assert_px(&still, (270.0, MIDDLE), GREEN, "the ring beside it");
    Ok(())
}

/// A wheel of four spokes 9 long and 6 wide: the first at the top, the next
/// ones counter-clockwise, each at its own opacity of the spinner's colour,
/// its ends round inside its length; turned clockwise once a period, still
/// at its start under reduced motion. Without the code the kind is reported
/// and nothing draws.
#[test]
fn a_wheel_of_spokes_turns_and_stands() -> TestResult {
    let wheel = SpinnerSpokes::new(0.25, 6.0 / SIDE, [1.0, 0.5, 0.25, 0.0]);
    let r = stated(
        SpinnerPatch::new()
            .kind(SpinnerKind::Spokes)
            .period_ms(1_000.0)
            .spokes(wheel),
    );
    let (half, quarter) = ([255, 128, 128], [255, 191, 191]);
    let start = [(0.0, RED), (270.0, half), (180.0, quarter), (90.0, WHITE)];
    for (elapsed, still) in [(0, false), (250, true)] {
        let drawn = frame(&r, elapsed, still)?;
        for (degrees, want) in start {
            assert_px(&drawn, (degrees, 13.0), want, "as it starts");
            assert_px(&drawn, (degrees, 5.0), WHITE, "inside the spokes");
        }
        let [_, corner, _] = drawn.px((15, 0));
        assert!(corner > 127, "a round end: {corner}");
    }
    let turned = frame(&r, 250, false)?;
    for (degrees, want) in start {
        assert_px(&turned, (degrees + 90.0, 13.0), want, "a quarter round");
    }
    Ok(())
}

/// In a place twice its size that it may fill, a wheel's spokes are twice as
/// long and as wide: it is drawn as one that size is. Without the scaling
/// its spokes ended 13.5 from the middle, and that was white.
#[test]
fn a_wheel_grows_with_its_place() -> TestResult {
    let wheel = SpinnerSpokes::new(0.25, 6.0 / SIDE, [1.0, 0.5, 0.25, 0.0]);
    let mut r = stated(
        SpinnerPatch::new()
            .kind(SpinnerKind::Spokes)
            .diameter(SIDE / 2.0)
            .spokes(wheel),
    );
    r.spinner.max_diameter = Some(64.0);
    let spinner = crate::spinner(&r, IconSet::SfSymbols, None)?.in_place(SIDE);
    let view = spinner.view(Duration::ZERO, true);
    let mut drawn = Timed::new(view, iced_core::Size::new(SIDE, SIDE))?;
    drawn.at(0, mouse::Cursor::Unavailable);
    for radius in [11.0, 12.0, 16.0] {
        assert_px(&drawn, (0.0, radius), RED, "the first spoke");
    }
    assert_px(&drawn, (0.0, 5.0), WHITE, "inside the spokes");
    Ok(())
}

/// An application's own canvas: a square of [`SIDE`] in blue.
struct Square;

impl canvas::Program<(), iced_core::Theme, iced::Renderer> for Square {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced_core::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), Color::from_rgb8(0, 0, 255));
        vec![frame.into_geometry()]
    }
}

/// A canvas of the application's, two arcs and two wheels in one layer are
/// all shown. On OpenGL, which the renderer `ICED_TEST_BACKEND` names `wgpu`
/// draws on under `WGPU_BACKEND=gl`, without [`whole_layer`] the last wheel
/// alone is.
#[test]
fn several_drawings_in_a_layer_are_all_shown() -> TestResult {
    let wheel = SpinnerSpokes::new(0.25, 6.0 / SIDE, [1.0]);
    let arc = stated(growing(ArcTurns::Middle));
    let wheel = stated(SpinnerPatch::new().kind(SpinnerKind::Spokes).spokes(wheel));
    let spinner = |r: &ResolvedTheme| -> Result<_, Unmapped> {
        Ok(crate::spinner(r, IconSet::SfSymbols, None)?.view(Duration::from_secs(1), false))
    };
    let drawings = iced_widget::row![
        iced_widget::canvas(Square).width(SIDE).height(SIDE),
        spinner(&arc)?,
        spinner(&wheel)?,
        spinner(&arc)?,
        spinner(&wheel)?,
    ];
    let mut window = Timed::new(drawings.into(), iced_core::Size::new(5.0 * SIDE, SIDE))?;
    window.at(0, mouse::Cursor::Unavailable);
    let coloured = |place: u32| {
        let left = place * SIDE as u32;
        (left..left + SIDE as u32)
            .flat_map(|x| (0..SIDE as u32).map(move |y| (x, y)))
            .filter(|at| window.px(*at) != WHITE)
            .count()
    };
    let shown: Vec<usize> = (0..5).map(coloured).collect();
    assert!(shown.iter().all(|count| *count > 0), "{shown:?}");
    Ok(())
}

/// The kind `Spokes` with no wheel, or with one that cannot be drawn, is
/// reported, never drawn as something else.
#[test]
fn a_wheel_that_cannot_be_drawn_is_reported() {
    let mut r = stated(SpinnerPatch::new().kind(SpinnerKind::Spokes));
    let wheels = [
        None,
        Some(SpinnerSpokes::new(0.0, 0.1, [1.0])),
        Some(SpinnerSpokes::new(0.3, f32::NAN, [1.0])),
        Some(SpinnerSpokes::new(0.3, 0.1, [0.0_f32; 0])),
        Some(SpinnerSpokes::new(0.3, 0.1, [f32::NAN])),
    ];
    for wheel in wheels {
        r.spinner.spokes = wheel;
        assert_eq!(
            crate::spinner(&r, IconSet::SfSymbols, None).err(),
            Some(Unmapped("spinner.spokes")),
            "{:?}",
            r.spinner.spokes
        );
    }
}

/// A theme that states none of them draws the arc it drew before: 240
/// degrees, flat at its ends, over no ring, from the right where it stands.
#[test]
fn a_silent_theme_keeps_its_arc() -> TestResult {
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = Theme::preset(*preset).resolve(&context);
            r.spinner.kind = None;
            r.spinner.ring_color = None;
            r.spinner.spokes = None;
            r.spinner.arc_motion = None;
            r.spinner.ignores_motion = None;
            let look = crate::spinner_look(&r)?;
            assert!(!look.ignores_motion, "{preset:?}");
            for (elapsed, turned) in [(None, 0.0), (Some(Duration::from_millis(250)), 1.5)] {
                let sweep = look
                    .arc
                    .at((look.color, look.stroke_width), elapsed, turned);
                let before = Sweep {
                    color: look.color,
                    ring: None,
                    stroke_width: look.stroke_width,
                    start: turned,
                    length: 240.0_f32.to_radians(),
                    round: false,
                };
                assert_eq!(sweep, before, "{preset:?}");
            }
        }
    }
    Ok(())
}
