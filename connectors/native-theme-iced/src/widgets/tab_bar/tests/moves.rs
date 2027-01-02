//! A tab, its indicator and a scroll button that state no fades change their
//! look by their transitions.

use native_theme::{PartPatch, TabRule, ThemePatch, Timing, Transition};

use super::*;
use crate::widgets::text_field::tests::reddened;

/// The pixel `at` of `window` goes from white, the pointer away, to the red it
/// has with the pointer on it, evenly over 100 ms from the first frame there,
/// the bar asking for frames until it is there and no longer.
fn assert_reddens(window: &mut Window<'_>, pixel: Point, what: &str) -> TestResult {
    let start = Instant::now();
    for (ms, cursor, share, runs) in [
        (0, mouse::Cursor::Unavailable, 0.0, false),
        (1000, at(pixel), 0.0, true),
        (1050, at(pixel), 0.5, true),
        (1100, at(pixel), 1.0, false),
    ] {
        let handled = window.frame(start + Duration::from_millis(ms), cursor);
        let shot = shot_at(window, cursor);
        let got = px(window, &shot, pixel.x, pixel.y).ok_or("no pixel")?;
        assert_between(got, [255; 3], [255, 0, 0], share, &format!("{what}, {ms}"));
        assert_eq!(handled.redraw, runs, "{what}, {ms}");
    }
    Ok(())
}

/// At once, each is red at the first frame with the pointer on it.
#[test]
fn a_tab_its_indicator_and_a_scroll_button_go_along_their_transitions() -> TestResult {
    let hover = WidgetState::HOVER;
    let tab = reddened(Preset::Adwaita, hover, |patch, states, part| {
        patch.tab(TabRule::new().states(states).tab(part))
    });
    let (mut window, _) = three(&tab, 1)?;
    let first = *nodes(&window).1.first().ok_or("no tab")?;
    let inside = Point::new(first.x + 3.0, first.y + 2.0);
    assert_reddens(&mut window, inside, "the tab")?;

    let line = reddened(Preset::Adwaita, hover, |patch, states, part| {
        // A tab at rest may have no indicator: the red comes in over the tab,
        // white with the pointer on it too.
        let white = native_theme::Paint::Solid(native_theme::Color::rgb(1.0, 1.0, 1.0));
        let under = PartPatch::new().fill(white).transition(None);
        patch.tab(TabRule::new().states(states).tab(under).indicator(part))
    });
    let (mut window, _) = three(&line, 1)?;
    let first = *nodes(&window).1.first().ok_or("no tab")?;
    let foot = Point::new(first.x + 3.0, first.y + first.height - 3.0);
    assert_reddens(&mut window, foot, "the indicator")?;

    let button = reddened(Preset::Adwaita, hover, |patch, states, part| {
        patch.tab(TabRule::new().states(states).scroll_button(part))
    });
    let mut window = notebook_window(&button, 1, &Chosen::default())?;
    let [back, _] = notebook_buttons(&window)?;
    let corner = Point::new(back.x + 1.0, back.y + 1.0);
    assert_reddens(&mut window, corner, "the scroll button")
}

/// The selected last tab stays red as the first is closed, at the place of
/// one that was white: no tab is on its way. Told by their places alone, it
/// starts white there.
#[test]
fn a_closed_tab_sets_no_other_on_its_way() -> TestResult {
    let r = reddened(
        Preset::Adwaita,
        WidgetState::SELECTED,
        |patch, states, part| patch.tab(TabRule::new().states(states).tab(part)),
    );
    let (mut window, _) = three(&r, 2)?;
    let away = mouse::Cursor::Unavailable;
    let start = Instant::now();
    let _ = window.frame(start, away);
    let labels = LABELS.iter().skip(1).map(|t| label(t)).collect();
    let bar = TabBar::new(&r, labels, 1, |_| ())?
        .width(Length::Fixed(400.0))
        .id(widget::Id::new(ID));
    window.rebuild(framed(bar, None));
    let handled = window.frame(start + Duration::from_secs(1), away);
    let second = *nodes(&window).1.get(1).ok_or("no second tab")?;
    let shot = shot_at(&mut window, away);
    let got = px(&window, &shot, second.x + 3.0, second.y + 2.0).ok_or("no pixel")?;
    assert_between(got, [255, 0, 0], [255, 0, 0], 0.0, "the selected tab");
    assert!(!handled.redraw);
    Ok(())
}

/// The line of a tab that is no longer the selected one, which a tab at rest
/// has none of, goes out over its transition, as thick as it was: kde-breeze's
/// at half its strength half-way. At once, it is gone at the first frame.
#[test]
fn a_line_goes_out_over_its_transition() -> TestResult {
    let even = Transition {
        duration_ms: 100,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let part = PartPatch::new().transition(Some(even));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().tab(TabRule::new().indicator(part)))
        .resolve(&ThemeContext::light().with_motion(MotionPreference::Full));
    let look = tab_bar_look(&r, true)?;
    let moves = look.line_moves.as_ref();
    let (rest, chosen) = (WidgetState::NONE, WidgetState::SELECTED);
    let mut fade = PartFade::default();
    let start = Instant::now();
    let _ = fade.frame(moves, chosen, start);
    let whole = look.line_in(&fade, chosen).ok_or("no line")?;
    for (ms, share) in [(1000, 1.0), (1050, 0.5)] {
        assert!(fade.frame(moves, rest, start + Duration::from_millis(ms)));
        let line = look.line_in(&fade, rest).ok_or("the line is gone")?;
        assert_eq!(line.width, whole.width, "{ms}");
        let alpha = line.color.a - whole.color.a * share;
        assert!(alpha.abs() < 1e-3, "{ms}: {:?}", line.color);
    }
    assert!(!fade.frame(moves, rest, start + Duration::from_millis(1100)));
    assert_eq!(look.line_in(&fade, rest), None);
    Ok(())
}
