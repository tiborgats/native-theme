//! A dialog that grows from a stated scale (`dialog.entrance_scale`) by the
//! stated curve.

use native_theme::{
    DialogPatch, Paint, PartPatch, Stroke as ModelStroke, ThemePatch, Transition, WidgetPatchMap,
};

use super::*;
use crate::widgets::dialog::stand::{Stand, Start};

/// GNOME's spring and its end (fits.md T2), and its curve (T1).
const SPRING: Transition = Transition {
    duration_ms: 333,
    delay_ms: 0,
    timing: Timing::Spring {
        mass: 1.0,
        stiffness: 505.0,
        damping: 28.0,
    },
};
const BEZIER: Transition = Transition {
    duration_ms: 266,
    delay_ms: 0,
    timing: Timing::CubicBezier(0.33, 0.71, 0.27, 1.305),
};

/// How far the spring and the curve have come, each at its milliseconds: the
/// solution of a damped spring let go, and the Bézier's height, computed
/// apart from this crate.
const SPRUNG: [(u64, f32); 5] = [
    (50, 0.3786),
    (80, 0.6902),
    (100, 0.8529),
    (180, 1.0819),
    (250, 1.0323),
];
const CURVED: [(u64, f32); 4] = [(50, 0.4847), (80, 0.7843), (133, 1.0402), (200, 1.0752)];

/// kde-breeze with `patch` over a dialog that grows from 0.8 by `transition`
/// and leaves by it, its panel red with no line and no shadow, over a window
/// it does not dim.
fn growing(transition: Transition, context: &ThemeContext) -> ResolvedTheme {
    let panel = PartPatch::new()
        .fill(Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0)))
        .stroke(ModelStroke::None)
        .shadows(None);
    let dialog = DialogPatch::new()
        .panel(panel)
        .entrance(DialogEntranceStyle::ScaleFade)
        .entrance_scale(0.8)
        .entrance_transition(transition)
        .exit_transition(transition);
    let mut r = Model::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().widget_rules(WidgetPatchMap::new().dialog(dialog)))
        .resolve(context);
    r.colors.scrim = None;
    r
}

/// The box of the pixels of the last frame that are not as in `closed`.
fn drawn(stage: &Stage, closed: &[u8]) -> Option<Rectangle> {
    let width = stage.app.size.width as usize;
    let changed = (stage.shot.as_chunks::<4>().0.iter())
        .zip(closed.as_chunks::<4>().0)
        .enumerate()
        .filter(|(_, (a, b))| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 40))
        .map(|(i, _)| (i % width, i / width));
    let (mut low, mut high) = ((usize::MAX, usize::MAX), (0, 0));
    for (x, y) in changed {
        low = (low.0.min(x), low.1.min(y));
        high = (high.0.max(x + 1), high.1.max(y + 1));
    }
    (low.0 < high.0).then(|| Rectangle {
        x: low.0 as f32,
        y: low.1 as f32,
        width: (high.0 - low.0) as f32,
        height: (high.1 - low.1) as f32,
    })
}

/// Asserts that `got` is `place` at `scale` about its middle, each side
/// within a pixel and a half.
#[track_caller]
fn assert_scaled(got: Option<Rectangle>, place: Rectangle, scale: f32, what: &str) {
    let Some(got) = got else {
        panic!("{what}: nothing is drawn");
    };
    let middle = place.center();
    let half = (place.width / 2.0 * scale, place.height / 2.0 * scale);
    let sides = [
        (got.x, middle.x - half.0),
        (got.y, middle.y - half.1),
        (got.x + got.width, middle.x + half.0),
        (got.y + got.height, middle.y + half.1),
    ];
    for (got, want) in sides {
        assert!(
            (got - want).abs() <= 1.5,
            "{what}: a side at {got}, expected {want} at the scale {scale}"
        );
    }
}

/// The frame of `r` with its dialog closed.
fn closed(r: &ResolvedTheme) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut app = App::new(r.clone(), Content::Box(200.0, 80.0));
    app.open = false;
    let mut stage = Stage::new(app)?;
    stage.frame(0)?;
    Ok(stage.shot)
}

/// The dialog grows from the stated 0.8 to its size about its middle by the
/// stated spring or curve, past it where the curve passes its end, asks for
/// each next frame until the stated duration is over, and stands in its
/// place from there on. Without the code it stands in its place in every
/// frame and only fades.
#[test]
fn a_dialog_grows_from_the_stated_scale_by_its_curve() -> TestResult {
    for (transition, samples) in [(SPRING, &SPRUNG[..]), (BEZIER, &CURVED[..])] {
        let r = growing(transition, &ThemeContext::light());
        let closed = closed(&r)?;
        let mut stage = Stage::new(App::new(r, Content::Box(200.0, 80.0)))?;
        let place = panel(&mut stage)?;
        stage.frame(0)?;
        assert_eq!(drawn(&stage, &closed), None, "it comes in from nothing");
        for (ms, progress) in samples {
            stage.frame(*ms)?;
            assert!(stage.redraw, "{ms} ms: the next frame");
            let scale = 0.8 + 0.2 * progress;
            assert_scaled(drawn(&stage, &closed), place, scale, &format!("{ms} ms"));
        }
        stage.frame(u64::from(transition.duration_ms))?;
        assert!(!stage.redraw, "no frame after its end");
        assert_scaled(drawn(&stage, &closed), place, 1.0, "at its end");
    }
    Ok(())
}

/// Closed on its way in, the dialog shrinks from the size it has, without a
/// jump, to the one it set off from, and is gone.
#[test]
fn a_dialog_closed_on_its_way_shrinks_from_where_it_is() -> TestResult {
    let r = growing(SPRING, &ThemeContext::light());
    let closed = closed(&r)?;
    let mut stage = Stage::new(App::new(r, Content::Box(200.0, 80.0)))?;
    let place = panel(&mut stage)?;
    stage.frame(0)?;
    // Past its size, where the spring is above its end.
    stage.frame(180)?;
    let scale = 0.8 + 0.2 * 1.0819;
    assert_scaled(drawn(&stage, &closed), place, scale, "on its way in");
    stage.app.open = false;
    stage.frame(180)?;
    assert_scaled(drawn(&stage, &closed), place, scale, "as it turns round");
    stage.frame(180 + 80)?;
    let left = 1.0819 * (1.0 - 0.6902);
    assert_scaled(
        drawn(&stage, &closed),
        place,
        0.8 + 0.2 * left,
        "on its way out",
    );
    stage.frame(180 + 333)?;
    assert_eq!(drawn(&stage, &closed), None, "gone");
    Ok(())
}

/// Under less motion the dialog has its size in its first frame and asks for
/// no other.
#[test]
fn a_dialog_does_not_grow_under_less_motion() -> TestResult {
    for motion in [MotionPreference::Reduced, MotionPreference::None] {
        let r = growing(SPRING, &ThemeContext::light().with_motion(motion));
        let closed = closed(&r)?;
        let mut stage = Stage::new(App::new(r, Content::Box(200.0, 80.0)))?;
        let place = panel(&mut stage)?;
        stage.frame(0)?;
        assert!(!stage.redraw, "{motion:?}");
        assert_scaled(drawn(&stage, &closed), place, 1.0, "at once");
    }
    Ok(())
}

/// While the dialog grows the pointer presses a button where it will stand,
/// at its corner there too, which is not drawn over yet. Without the code
/// the button is met where it is drawn and the corner's press is not its.
#[test]
fn the_pointer_meets_a_growing_dialog_where_it_will_stand() -> TestResult {
    let r = growing(SPRING, &ThemeContext::light());
    let mut stage = Stage::new(App::new(r, Content::Box(200.0, 80.0)))?;
    stage.frame(0)?;
    stage.frame(50)?;
    let ok = stage.bounds("ok")?;
    stage.click(Point::new(ok.x + 3.0, ok.y + ok.height - 1.0))?;
    assert!(stage.log().contains(&Msg::Ok));
    Ok(())
}

/// A dialog whose fade the theme times apart is opaque once that is over,
/// while it still grows by its own curve: after 50 ms of the spring's 333 its
/// panel has the theme's red, at the size the spring has it. Without the code
/// the red is as far in as the spring.
#[test]
fn a_growing_dialog_fades_by_its_own_transition() -> TestResult {
    let mut r = growing(SPRING, &ThemeContext::light());
    r.dialog.entrance_fade_transition = Some(Transition {
        duration_ms: 50,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    let closed = closed(&r)?;
    let mut stage = Stage::new(App::new(r, Content::Box(200.0, 80.0)))?;
    let place = panel(&mut stage)?;
    stage.frame(0)?;
    stage.frame(50)?;
    assert!(stage.redraw, "it still grows");
    let (x, y) = (place.center_x(), place.center_y());
    assert_eq!(stage.px(x, y), [255, 0, 0]);
    assert_scaled(drawn(&stage, &closed), place, 0.8 + 0.2 * 0.3786, "50 ms");
    Ok(())
}

/// The scrim comes along `dialog.scrim_transition` where the theme states it
/// (MAC-60.37), half there at 100 of its 200 ms while the panel's fade of 50
/// is over and its growth of 100 is at its end, and the window still asks for
/// frames until it is whole; it goes with the panel's exit. Without the code
/// it is whole at 50 ms.
#[test]
fn the_scrim_comes_by_its_own_transition() -> TestResult {
    let linear = |duration_ms| Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let mut r = growing(linear(100), &ThemeContext::light());
    r.colors.scrim = Some(native_theme::Color::BLACK.with_alpha(0.5));
    r.dialog.entrance_fade_transition = Some(linear(50));
    r.dialog.scrim_transition = Some(linear(200));
    let scrim = |stage: &Stage| stage.px(390.0, 2.0);
    let mut stage = Stage::new(App::new(r, Content::Box(200.0, 80.0)))?;
    let place = panel(&mut stage)?;
    for (ms, share) in [(0, 0.0), (100, 0.5), (200, 1.0)] {
        stage.frame(ms)?;
        assert_eq!(stage.redraw, ms < 200, "{ms} ms");
        let what = format!("{ms} ms");
        assert_between(scrim(&stage), [255; 3], [0; 3], 0.5 * share, &what);
        if ms == 100 {
            let middle = stage.px(place.center_x(), place.center_y());
            assert_eq!(middle, [255, 0, 0], "the panel is whole");
        }
    }
    stage.app.open = false;
    stage.frame(300)?;
    stage.frame(350)?;
    assert_between(scrim(&stage), [255; 3], [0; 3], 0.25, "half way out");
    stage.frame(400)?;
    assert_eq!(scrim(&stage), [255; 3], "gone");
    Ok(())
}

/// A scaled panel meets the pointer at its place at rest, and a moved one
/// where it is drawn; what is drawn of the scaled one in a view is the part of
/// its layout the view shows; and a curve far past its end turns no panel
/// over.
#[test]
fn a_stand_maps_the_pointer_back() {
    let place = Rectangle::new(Point::new(100.0, 50.0), Size::new(200.0, 100.0));
    let stand = Stand::of(Some(Start::Scale(0.5)), 0.0, place);
    let drawn = Point::new(150.0, 75.0);
    let met = stand.cursor(mouse::Cursor::Available(drawn)).position();
    assert_eq!(met, Some(drawn));
    let view = Rectangle::new(drawn, Size::new(100.0, 50.0));
    assert_eq!(stand.drawn_view(&view), place);
    assert_eq!(stand.view(&view), view);
    let whole = Stand::of(None, 0.3, place);
    assert_eq!(Stand::of(Some(Start::Scale(0.5)), 1.0, place), whole);
    let below = Stand::of(Some(Start::Below(36.0)), 0.5, place);
    let moved = Point::new(150.0, 57.0);
    let met = below.cursor(mouse::Cursor::Available(drawn)).position();
    assert_eq!(met, Some(moved));
    // A drag goes by the event's own place, the pointer's or a finger's.
    let id = iced_core::touch::Finger(0);
    let moves = |position| {
        [
            Event::Mouse(mouse::Event::CursorMoved { position }),
            Event::Touch(touch::Event::FingerMoved { id, position }),
        ]
    };
    for (event, met) in moves(drawn).into_iter().zip(moves(moved)) {
        assert_eq!(*stand.event(&event), event);
        assert_eq!(*below.event(&event), met);
    }
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    assert_eq!(*below.event(&release), release);
    let far = Stand::of(Some(Start::Scale(5.0)), 1.5, place);
    assert_eq!(far, whole, "never below nothing");
}

/// A start scale no panel can have is reported; one under another entrance is
/// not read.
#[test]
fn a_start_scale_is_read_for_a_scale_fade_alone() -> TestResult {
    let mut r = growing(SPRING, &ThemeContext::light());
    assert_eq!(Start::of(&r)?, Some(Start::Scale(0.8)));
    for scale in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        r.dialog.entrance_scale = Some(scale);
        assert_eq!(
            Start::of(&r),
            Err(Unmapped("dialog.entrance_scale")),
            "{scale}"
        );
    }
    r.dialog.entrance = Some(DialogEntranceStyle::Fade);
    assert_eq!(Start::of(&r)?, None);
    Ok(())
}
