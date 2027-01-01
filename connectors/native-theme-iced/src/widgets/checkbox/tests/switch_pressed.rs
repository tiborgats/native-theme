//! A switch the pointer holds pressed, under a theme that states no
//! `button.interaction`.

use native_theme::{Color as ModelColor, Paint, PartPatch, Stroke, SwitchRule, ThemePatch};

use super::*;

const OFF: [u8; 3] = [0, 0, 0];
const ON: [u8; 3] = [255, 0, 0];
const HOVERED: [u8; 3] = [0, 0, 255];
const PRESSED: [u8; 3] = [0, 255, 0];
const PRESSED_ON: [u8; 3] = [255, 255, 0];

/// Adwaita with no interaction stated, with a track of one fill in each
/// state of `states` after its fill at rest, no line round it, each at once.
fn filled(states: &[(WidgetState, [u8; 3])]) -> ResolvedTheme {
    let fill = |[r, g, b]: [u8; 3]| {
        let channel = |v: u8| f32::from(v) / 255.0;
        PartPatch::new()
            .fill(Paint::solid(ModelColor::rgb(
                channel(r),
                channel(g),
                channel(b),
            )))
            .stroke(Stroke::None)
            .transition(None)
    };
    // Its thumb without a shadow, which would lie on the track.
    let bare = PartPatch::new().shadows(None);
    let mut patch = ThemePatch::new().switch(SwitchRule::new().track(fill(OFF)).thumb(bare));
    for (state, color) in states {
        patch = patch.switch(SwitchRule::new().states(*state).track(fill(*color)));
    }
    let mut r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    r.button.interaction = None;
    r
}

/// Held, the track is filled as `switch.track(PRESSED)` states it, off, and
/// as `PRESSED` with `CHECKED` once it is on, whatever acts and when; away
/// from the pointer and let go it is not. Without the code the held track
/// keeps the fill it has under the pointer.
#[test]
fn a_held_switch_is_drawn_pressed_without_an_interaction() -> TestResult {
    let r = filled(&[
        (WidgetState::HOVER, HOVERED),
        (WidgetState::CHECKED, ON),
        (WidgetState::PRESSED, PRESSED),
        (WidgetState::PRESSED | WidgetState::CHECKED, PRESSED_ON),
    ]);
    let mut t = Timed::new(switch(&r, false)?, SIZE)?;
    let b = bounds(&t.window).ok_or("no switch")?;
    let track = ((b.x + 1.5) as u32, b.center_y() as u32);
    let over = mouse::Cursor::Available(b.center());
    let away = mouse::Cursor::Available(Point::new(1.0, 1.0));
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    assert_eq!(t.at(0, away).px(track), OFF);
    assert_eq!(t.at(10, over).px(track), HOVERED);
    let pressed = t.window.event(press, over);
    assert_eq!(pressed.published, 1, "toggled at the press");
    assert!(pressed.redraw, "the press asks for its look");
    assert_eq!(t.at(20, over).px(track), PRESSED, "held, off");
    t.window.rebuild(switch(&r, true)?);
    // On, its thumb at the right end once it has slid there.
    let _ = t.at(30, over);
    let free = ((b.x + b.width / 4.0) as u32, track.1);
    assert_eq!(t.at(2000, over).px(free), PRESSED_ON, "held, on");
    assert_eq!(t.at(2010, away).px(free), ON, "held, the pointer away");
    assert_eq!(t.at(2020, over).px(free), PRESSED_ON, "held, back on it");
    assert_eq!(t.window.event(release, over).published, 0);
    assert_eq!(t.at(2030, over).px(free), ON, "let go");
    Ok(())
}

/// Where the theme states nothing for a pressed track, a held one is as it
/// is under the pointer, off and on: no state's look is made up.
#[test]
fn a_track_without_a_pressed_look_keeps_the_hovered_one() -> TestResult {
    let r = filled(&[
        (WidgetState::CHECKED, ON),
        (WidgetState::HOVER, HOVERED),
        (WidgetState::HOVER | WidgetState::CHECKED, PRESSED_ON),
    ]);
    for (on, hovered) in [(false, HOVERED), (true, PRESSED_ON)] {
        let mut t = Timed::new(switch(&r, on)?, SIZE)?;
        let b = bounds(&t.window).ok_or("no switch")?;
        let end = if on { b.x + 1.5 } else { b.x + b.width - 1.5 };
        let track = (end as u32, b.center_y() as u32);
        let over = mouse::Cursor::Available(b.center());
        assert_eq!(t.at(0, over).px(track), hovered, "hovered, on {on}");
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let _ = t.window.event(press, over);
        assert_eq!(t.at(10, over).px(track), hovered, "held, on {on}");
    }
    Ok(())
}
