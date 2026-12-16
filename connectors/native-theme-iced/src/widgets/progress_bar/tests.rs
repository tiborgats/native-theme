use native_theme::{Preset, ThemeContext, Transition};

use super::*;
use crate::widgets::text_field::tests::{TestResult, Timed, assert_between, kde};

const WIDTH: f32 = 200.0;
const AWAY: mouse::Cursor = mouse::Cursor::Unavailable;

/// A bar of `r` at `value` in a window `WIDTH` wide.
fn shown(r: &ResolvedTheme, value: Option<f32>) -> Result<Timed<'static>, crate::Unmapped> {
    let bar = ProgressBar::new(r, value)?;
    Ok(Timed::new(bar.into(), Size::new(WIDTH, 20.0)).unwrap_or_else(|e| panic!("{e}")))
}

/// The colour of `look`'s fill on white.
fn fill(look: &Look) -> [u8; 3] {
    let white = iced_core::Color::WHITE;
    let fill = look.clone().filled_over(white).fill().unwrap_or(white);
    let [red, green, blue, _] = fill.into_rgba8();
    [red, green, blue]
}

/// The columns of the bar's middle row in the colour `of`, in the frame `ms`
/// ms in.
fn filled(window: &mut Timed<'_>, ms: u64, of: [u8; 3]) -> Vec<u32> {
    let frame = window.at(ms, AWAY);
    (0..WIDTH as u32)
        .filter(|x| {
            let px = frame.px((*x, 2));
            px.iter().zip(of).all(|(a, b)| a.abs_diff(b) <= 1)
        })
        .collect()
}

/// kde-breeze's bar is 6 high (kde.md U53), filled from the left by its
/// value's share within the fill's line, from the right under a theme read
/// from right to left.
#[test]
fn a_known_value_fills_its_share_from_the_leading_end() -> TestResult {
    let ltr = kde();
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    for (r, want) in [(&ltr, 1..59), (&rtl, 141..199)] {
        let colour = fill(&progress_bar_look(r)?.fill);
        let mut window = shown(r, Some(0.3))?;
        assert_eq!(window.window.node.size(), Size::new(WIDTH, 6.0));
        assert_eq!(filled(&mut window, 0, colour), want.collect::<Vec<_>>());
        assert!(!window.redraw);
    }
    Ok(())
}

/// A fill shorter than it is high is the end of one 6 long, cut at the value
/// (Breeze's `drawProgressBarContentsControl`): at 1 % of 200 the same 2
/// columns as at 3 %, the rest the groove alone, mirrored from right to left.
#[test]
fn a_fill_shorter_than_high_is_cut_at_its_value() -> TestResult {
    let ltr = kde();
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    for (r, mirrored) in [(&ltr, false), (&rtl, true)] {
        let column = |window: &Timed<'_>, at: u32| {
            let x = if mirrored { WIDTH as u32 - 1 - at } else { at };
            (0..6).map(|y| window.px((x, y))).collect::<Vec<_>>()
        };
        let mut empty = shown(r, Some(0.0))?;
        let mut short = shown(r, Some(0.01))?;
        let mut whole = shown(r, Some(0.03))?;
        for window in [&mut empty, &mut short, &mut whole] {
            let _ = window.at(0, AWAY);
        }
        for at in 0..8 {
            let like = if at < 2 { &whole } else { &empty };
            for (got, want) in column(&short, at).into_iter().zip(column(like, at)) {
                assert_between(got, want, want, 0.0, &format!("{mirrored} {at}"));
            }
        }
        assert_ne!(column(&short, 1), column(&empty, 1), "{mirrored}");
    }
    Ok(())
}

/// kde-breeze's fill states 0 ms: a new value is shown in the first frame
/// after it (kde-more.md K55).
#[test]
fn a_known_value_jumps() -> TestResult {
    let r = kde();
    let colour = fill(&progress_bar_look(&r)?.fill);
    let mut window = shown(&r, Some(0.3))?;
    let _ = window.at(0, AWAY);
    window
        .window
        .rebuild(ProgressBar::new(&r, Some(0.6))?.into());
    assert_eq!(
        filled(&mut window, 10, colour),
        (1..119).collect::<Vec<_>>()
    );
    assert!(!window.redraw);
    Ok(())
}

/// A fill that states a transition moves to its new value by it.
#[test]
fn a_stated_transition_moves_the_fill() -> TestResult {
    let mut look = progress_bar_look(&kde())?;
    let colour = fill(&look.fill);
    let hundred = Transition {
        duration_ms: 100,
        delay_ms: 0,
        timing: native_theme::Timing::Linear,
    };
    look.motion = Motion::of(&kde(), Some(hundred), "test")?;
    let bar = |value| ProgressBar {
        look: look.clone(),
        value: Some(value),
        width: Length::Fill,
    };
    let mut window = Timed::new(bar(0.2).into(), Size::new(WIDTH, 20.0))?;
    window.window.rebuild(bar(0.6).into());
    assert_eq!(filled(&mut window, 0, colour), (1..39).collect::<Vec<_>>());
    assert_eq!(filled(&mut window, 50, colour), (1..79).collect::<Vec<_>>());
    assert!(window.redraw);
    assert_eq!(
        filled(&mut window, 100, colour),
        (1..119).collect::<Vec<_>>()
    );
    assert!(!window.redraw);
    Ok(())
}

/// A share outside 0 to 1 is held to it, one that is not a number fills
/// nothing.
#[test]
fn a_share_is_held_to_the_bar() -> TestResult {
    let r = kde();
    let colour = fill(&progress_bar_look(&r)?.fill);
    for (value, whole) in [
        (7.0, true),
        (f32::INFINITY, true),
        (-1.0, false),
        (f32::NAN, false),
    ] {
        let columns = filled(&mut shown(&r, Some(value))?, 0, colour).len();
        assert_eq!(columns, if whole { 198 } else { 0 }, "{value}");
    }
    Ok(())
}

/// Every preset's bar can be drawn, its groove in the theme's colour.
#[test]
fn every_presets_bar_is_drawn() -> TestResult {
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            let look = progress_bar_look(&r)?;
            let track = r.progress_bar.track(WidgetState::NONE);
            let stated = crate::fill_of(&track, "progress_bar.track")?;
            assert_eq!(look.track.fill(), stated, "{preset:?}");
            let _ = shown(&r, Some(0.5))?.at(0, AWAY);
        }
    }
    Ok(())
}
