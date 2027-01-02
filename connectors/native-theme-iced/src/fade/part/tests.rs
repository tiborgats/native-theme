use iced_core::Color;
use iced_core::time::Duration;
use native_theme::{
    FadeDrawn, FlagFade, MotionPreference, Paint, PartStated, Preset, Theme, ThemeContext, Timing,
    Transition,
};

use super::*;

const NONE: WidgetState = WidgetState::NONE;
const HOVER: WidgetState = WidgetState::HOVER;
const PRESSED: WidgetState = WidgetState::PRESSED;
const STATES: [WidgetState; 3] = [NONE, HOVER, PRESSED];

fn theme(motion: MotionPreference) -> ResolvedTheme {
    Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light().with_motion(motion))
}

/// A transition of `duration_ms`, evenly.
fn linear(duration_ms: u32) -> Transition {
    Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    }
}

/// A part black at rest, red under the pointer and white pressed, gone to by
/// `transition`.
fn part(transition: Option<Transition>) -> impl Fn(WidgetState) -> PartStyle {
    move |state| {
        let (red, other) = if state.contains(PRESSED) {
            (1.0, 1.0)
        } else if state.contains(HOVER) {
            (1.0, 0.0)
        } else {
            (0.0, 0.0)
        };
        let mut part = PartStyle::default();
        part.fill = Paint::Solid(native_theme::Color::rgb(red, other, other));
        part.transition = transition;
        part.stated |= PartStated::FILL | PartStated::TRANSITION;
        part
    }
}

/// That part with its fades `fades`, which draw it in place of its
/// transition.
fn fading(fades: &[FlagFade]) -> impl Fn(WidgetState) -> PartStyle {
    let of = part(None);
    let fades: Arc<[FlagFade]> = fades.into();
    move |state| {
        let mut part = of(state);
        part.fades = Some(Arc::clone(&fades));
        part.stated |= PartStated::FADES;
        part
    }
}

fn moves(part: impl Fn(WidgetState) -> PartStyle) -> Option<PartMoves> {
    let homes = ("test.transition", "test.fades");
    PartMoves::of(&theme(MotionPreference::Full), homes, STATES, part)
}

/// The looks of [`part`].
fn look(state: WidgetState) -> Look {
    Look::of(&part(None)(state), "test", None).unwrap_or_else(|unmapped| panic!("{unmapped:?}"))
}

/// The red of `look`'s fill, to a thousandth.
fn red(look: Option<Look>) -> Option<f32> {
    let fill: Color = look?.fill()?;
    Some((fill.r * 1000.0).round() / 1000.0)
}

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// A part that states a transition and no fades goes along it from the look
/// it leaves to the one it reaches, back from where it stands, each frame
/// asked for until it stands. Without the code nothing is on its way.
#[test]
fn a_part_goes_along_its_transition() {
    let moves = moves(part(Some(linear(100))));
    assert!(moves.is_some());
    let moves = moves.as_ref();
    let start = Instant::now();
    let mut fade = PartFade::default();
    assert!(
        !fade.frame(moves, NONE, start),
        "settled in its first frame"
    );
    assert_eq!(fade.look(moves, HOVER, look), None, "no frame took it yet");
    assert!(fade.frame(moves, HOVER, start));
    assert_eq!(red(fade.look(moves, HOVER, look)), Some(0.0));
    assert!(fade.frame(moves, HOVER, start + ms(25)));
    assert_eq!(red(fade.look(moves, HOVER, look)), Some(0.25));
    assert!(fade.frame(moves, NONE, start + ms(50)));
    assert_eq!(red(fade.look(moves, NONE, look)), Some(0.5));
    assert!(fade.frame(moves, NONE, start + ms(75)));
    assert_eq!(red(fade.look(moves, NONE, look)), Some(0.25));
    assert!(!fade.frame(moves, NONE, start + ms(100)));
    assert_eq!(fade.look(moves, NONE, look), None, "back at rest");
}

/// A part that states its fades is drawn by them, and its transition is not
/// read; one that states that it has none, one of 0 ms and one under less
/// motion change at once, so nothing is kept of them.
#[test]
fn a_parts_fades_stand_in_for_its_transition() {
    let hover = |transition| {
        FlagFade::new(
            HOVER,
            NONE,
            PartStated::FILL,
            FadeDrawn::Leaving,
            transition,
        )
    };
    let by_fade = moves(fading(&[hover(linear(100))]));
    assert!(matches!(by_fade, Some(PartMoves::Fades(_))));
    let start = Instant::now();
    let mut fade = PartFade::default();
    let _ = fade.frame(by_fade.as_ref(), NONE, start);
    assert!(!fade.frame(by_fade.as_ref(), HOVER, start), "drawn leaving");
    let _ = fade.frame(by_fade.as_ref(), HOVER, start + ms(100));
    assert!(fade.frame(by_fade.as_ref(), NONE, start + ms(100)));
    let _ = fade.frame(by_fade.as_ref(), NONE, start + ms(150));
    assert_eq!(red(fade.look(by_fade.as_ref(), NONE, look)), Some(0.5));

    assert_eq!(moves(fading(&[])), None);
    assert_eq!(moves(fading(&[hover(linear(0))])), None);
    assert_eq!(moves(part(None)), None);
    assert_eq!(moves(part(Some(linear(0)))), None);
    let homes = ("test.transition", "test.fades");
    let reduced = theme(MotionPreference::Reduced);
    assert_eq!(
        PartMoves::of(&reduced, homes, STATES, part(Some(linear(100)))),
        None
    );
}

/// A row in view as [`PartFades::frame`] takes it.
fn shown<'m>(rows: &[(usize, WidgetState)], moves: Option<&'m PartMoves>) -> Vec<ShownPart<'m>> {
    (rows.iter())
        .map(|(index, state)| ShownPart {
            index: *index,
            state: *state,
            moves,
        })
        .collect()
}

/// Of many rows only those not at rest are kept: the pointer from one to the
/// next keeps two while the first goes, and one after it; no frame is asked
/// for once both stand. Rows at rest keep nothing, also as the view loses the
/// focus and their look stays.
#[test]
fn rows_at_rest_are_not_kept() {
    let moves = moves(part(Some(linear(100))));
    let moves = moves.as_ref();
    let start = Instant::now();
    let mut rows = PartFades::default();
    let at = |over: Option<usize>| -> Vec<(usize, WidgetState)> {
        (10..20)
            .map(|i| (i, if over == Some(i) { HOVER } else { NONE }))
            .collect()
    };
    assert!(!rows.frame(NONE, shown(&at(None), moves), start));
    assert_eq!(rows.kept(), 0);
    assert!(rows.frame(NONE, shown(&at(Some(12)), moves), start));
    assert_eq!(rows.kept(), 1);
    assert!(rows.frame(NONE, shown(&at(Some(13)), moves), start + ms(50)));
    assert_eq!(rows.kept(), 2);
    assert!(rows.frame(NONE, shown(&at(Some(13)), moves), start + ms(75)));
    assert_eq!(red(rows.look(12, moves, NONE, look)), Some(0.25));
    assert_eq!(red(rows.look(13, moves, HOVER, look)), Some(0.25));
    assert_eq!(rows.look(14, moves, NONE, look), None);
    assert!(!rows.frame(NONE, shown(&at(Some(13)), moves), start + ms(150)));
    assert_eq!(rows.kept(), 1, "the hovered one");

    let view = WidgetState::UNFOCUSED_VIEW;
    let away: Vec<_> = (10..20).map(|i| (i, view)).collect();
    let _ = rows.frame(view, shown(&away, moves), start + ms(200));
    assert!(!rows.frame(view, shown(&away, moves), start + ms(400)));
    assert_eq!(rows.kept(), 0);
}

/// A row that comes into view, and every row after [`PartFades::clear`], is
/// in its state at once.
#[test]
fn a_row_first_seen_is_settled() {
    let moves = moves(part(Some(linear(100))));
    let moves = moves.as_ref();
    let start = Instant::now();
    let mut rows = PartFades::default();
    assert!(!rows.frame(NONE, shown(&[(0, NONE), (1, HOVER)], moves), start));
    assert_eq!(rows.look(1, moves, HOVER, look), None);
    assert!(!rows.frame(
        NONE,
        shown(&[(1, HOVER), (2, PRESSED)], moves),
        start + ms(10)
    ));
    assert_eq!(rows.look(2, moves, PRESSED, look), None);
    rows.clear();
    assert!(!rows.frame(NONE, shown(&[(1, NONE), (2, HOVER)], moves), start + ms(20)));
}
