//! A check box and a radio button the pointer holds pressed, under a theme
//! that states no `button.interaction`.

use native_theme::{
    CheckboxRule, Color as ModelColor, Paint, PartPatch, RadioRule, Stroke, ThemePatch,
};

use super::*;

const OFF: [u8; 3] = [0, 0, 0];
const ON: [u8; 3] = [255, 0, 0];
const HOVERED: [u8; 3] = [0, 0, 255];
const PRESSED: [u8; 3] = [0, 255, 0];
const PRESSED_ON: [u8; 3] = [255, 255, 0];

/// Adwaita with no interaction stated, its boxes and circles without a
/// line, of one fill in each of these states.
fn filled() -> ResolvedTheme {
    let fill = |[r, g, b]: [u8; 3]| {
        let channel = |v: u8| f32::from(v) / 255.0;
        PartPatch::new()
            .fill(Paint::solid(ModelColor::rgb(
                channel(r),
                channel(g),
                channel(b),
            )))
            .stroke(Stroke::None)
    };
    let mut patch = ThemePatch::new()
        .checkbox(CheckboxRule::new().indicator(fill(OFF)))
        .radio(RadioRule::new().indicator(fill(OFF)));
    for (state, color) in [
        (WidgetState::HOVER, HOVERED),
        (WidgetState::CHECKED, ON),
        (WidgetState::PRESSED, PRESSED),
        (WidgetState::PRESSED | WidgetState::CHECKED, PRESSED_ON),
    ] {
        patch = patch
            .checkbox(CheckboxRule::new().states(state).indicator(fill(color)))
            .radio(RadioRule::new().states(state).indicator(fill(color)));
    }
    let mut r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    r.button.interaction = None;
    r
}

/// Held, the box and the circle are filled as their `indicator(PRESSED)`
/// states it, and as `PRESSED` with `CHECKED` while on, though they act at
/// the press; away from the pointer and let go they are not, and the
/// release sends nothing. Without the code they keep the fill they have
/// under the pointer.
#[test]
fn a_held_toggle_is_drawn_pressed_without_an_interaction() -> TestResult {
    let r = filled();
    let away = mouse::Cursor::Available(Point::new(1.0, 1.0));
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    for which in [Control::Checkbox, Control::Radio] {
        for (on, rest, hovered, held) in
            [(false, OFF, HOVERED, PRESSED), (true, ON, ON, PRESSED_ON)]
        {
            let what = |state: &str| format!("{which:?}, on {on}, {state}");
            let mut t = Timed::new(control(&r, which, on, 1.0)?, SIZE)?;
            let (whole, b, _) = placed(&t.window).ok_or("no control")?;
            let over = mouse::Cursor::Available(whole.center());
            // Under the top edge, above the mark and the dot.
            let top = (b.center_x() as u32, (b.y + 2.0) as u32);
            // Two frames a second apart, so that no fade is on its way.
            let mut ms = 0;
            let mut shows = |t: &mut Timed<'_>, cursor, color, state: &str| {
                let _ = t.at(ms, cursor);
                let got = t.at(ms + 1000, cursor).px(top);
                ms += 2000;
                assert_between(got, color, color, 0.0, &what(state));
            };
            shows(&mut t, away, rest, "at rest");
            shows(&mut t, over, hovered, "hovered");
            let pressed = t.window.event(press.clone(), over);
            assert_eq!(pressed.published, 1, "{}", what("acts at the press"));
            shows(&mut t, over, held, "held");
            shows(&mut t, away, rest, "held, the pointer away");
            shows(&mut t, over, held, "held, back on it");
            let released = t.window.event(release.clone(), over);
            assert_eq!(released.published, 0, "{}", what("released"));
            shows(&mut t, over, hovered, "let go");
        }
    }
    Ok(())
}
