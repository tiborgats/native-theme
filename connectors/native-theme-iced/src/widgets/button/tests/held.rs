//! A press held long (`timings.long_press_clicks`).

use native_theme::ButtonInteraction;

use super::*;

/// A button pressed for 0.1, 1 or 10 s clicks once, at its release inside
/// it (kde-more.md K759, GN-24, F2I-6.1), whatever the theme states: none
/// of its ways of a press has a time limit. With one, the long holds would
/// send nothing, or a message before the release.
#[test]
fn a_press_held_however_long_clicks_once() -> TestResult {
    let cases = [
        (Some(ButtonInteraction::QAbstractButton), Some(true)),
        (None, Some(true)),
        (None, None),
    ];
    for (interaction, clicks) in cases {
        let mut r = kde();
        r.button.interaction = interaction;
        r.timings.long_press_clicks = clicks;
        for held in [100, 1_000, 10_000] {
            let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
            let on = mouse::Cursor::Available(bounds(&window).ok_or("no button")?.center());
            let press = mouse::Event::ButtonPressed(mouse::Button::Left);
            let release = mouse::Event::ButtonReleased(mouse::Button::Left);
            let start = Instant::now();
            let before = window.frame(start, on).published
                + window.event(Event::Mouse(press), on).published
                + window.frame(start, on).published
                + window
                    .frame(start + Duration::from_millis(held), on)
                    .published;
            assert_eq!(before, 0, "{interaction:?}, {held} ms: before the release");
            let clicked = window.event(Event::Mouse(release), on).published;
            assert_eq!(clicked, 1, "{interaction:?}, {held} ms");
        }
    }
    Ok(())
}
