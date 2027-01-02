//! A switch held pressed: its track by the pointer, under a theme that states
//! no `button.interaction`, and its thumb by the pointer and by Space.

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

/// The middle of the thumb of a switch of `r`, on or off: before a press of
/// the pointer on it, or of Space while it has the focus and the pointer is
/// away, while that holds it, and let go.
fn thumb_held(
    r: &ResolvedTheme,
    on: bool,
    by_key: bool,
) -> Result<[[u8; 3]; 3], Box<dyn std::error::Error>> {
    let mut t = Timed::new(switch(r, on)?, SIZE)?;
    let b = bounds(&t.window).ok_or("no switch")?;
    let look = crate::mapping::switch_look(r);
    let across = if on {
        look.thumb_diameter
    } else {
        look.unchecked_thumb_diameter
    };
    let (_, thumb) = crate::switch_parts(b, look.track_height, across, on);
    let middle = (thumb.center_x() as u32, thumb.center_y() as u32);
    let (press, release, cursor) = if by_key {
        let none = mouse::Cursor::Unavailable;
        let _ = t.window.event(key_press(key::Named::Tab, false), none);
        t.window.operate_chained(focusable::focus_next());
        (
            key_press(key::Named::Space, false),
            key_release(key::Named::Space),
            mouse::Cursor::Available(Point::new(1.0, 1.0)),
        )
    } else {
        (
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            mouse::Cursor::Available(b.center()),
        )
    };
    // Each after the thumb's transition, whose first frame is `from`.
    let settled = |t: &mut Timed<'_>, from: u64| {
        let _ = t.at(from, cursor);
        t.at(from + 1000, cursor).px(middle)
    };
    let before = settled(&mut t, 0);
    let _ = t.window.event(press, cursor);
    let held = settled(&mut t, 2000);
    let _ = t.window.event(release, cursor);
    Ok([before, held, settled(&mut t, 4000)])
}

/// Held by the pointer and by Space the thumb is filled as
/// `switch.thumb(PRESSED)` states it, off, and as `PRESSED` with `CHECKED`,
/// on, and let go as at rest; macos-monterey's own held one is #f0f0f0 where
/// it is white at rest. Without the code it keeps the fill at rest.
#[test]
fn a_held_switchs_thumb_is_filled_as_stated() -> TestResult {
    let fill = |[r, g, b]: [u8; 3]| {
        let channel = |v: u8| f32::from(v) / 255.0;
        let color = ModelColor::rgb(channel(r), channel(g), channel(b));
        PartPatch::new().fill(Paint::solid(color))
    };
    let rule = |states, color| SwitchRule::new().states(states).thumb(fill(color));
    let (pressed, checked) = (WidgetState::PRESSED, WidgetState::CHECKED);
    let patch = ThemePatch::new()
        .switch(SwitchRule::new().thumb(fill(OFF)))
        .switch(rule(checked, ON))
        .switch(rule(pressed, PRESSED))
        .switch(rule(pressed | checked, PRESSED_ON));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    for by_key in [false, true] {
        for (on, rest, held) in [(false, OFF, PRESSED), (true, ON, PRESSED_ON)] {
            let drawn = thumb_held(&r, on, by_key)?;
            assert_eq!(drawn, [rest, held, rest], "on {on}, by a key {by_key}");
        }
    }
    let macos = native_theme::Theme::preset(Preset::MacosMonterey).resolve(&ThemeContext::light());
    for on in [false, true] {
        let [before, held, after] = thumb_held(&macos, on, false)?;
        assert_between(held, [0xf0; 3], [0xf0; 3], 1.0, "held");
        assert_eq!([before, after], [[255; 3]; 2], "on {on}");
    }
    Ok(())
}

/// Under `WinUiButton` Space holds a switch without drawing it pressed; the
/// pointer does draw it so. Without the rule Space would show the pressed
/// fill too.
#[test]
fn winuis_space_draws_no_switch_pressed() -> TestResult {
    let fill = |color: ModelColor| PartPatch::new().fill(Paint::solid(color));
    let (rest, pressed) = (
        ModelColor::rgb(0.0, 0.0, 0.0),
        ModelColor::rgb(0.0, 1.0, 0.0),
    );
    let patch = ThemePatch::new()
        .switch(SwitchRule::new().thumb(fill(rest)))
        .switch((SwitchRule::new().states(WidgetState::PRESSED)).thumb(fill(pressed)));
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    r.button.interaction = Some(native_theme::ButtonInteraction::WinUiButton);
    assert_eq!(thumb_held(&r, false, true)?, [OFF; 3], "by Space");
    assert_eq!(
        thumb_held(&r, false, false)?,
        [OFF, PRESSED, OFF],
        "by the pointer"
    );
    Ok(())
}

/// Under the pointer, held or not, the thumb is filled as
/// `switch.thumb(HOVER)` states it where the theme states none pressed:
/// adwaita's dark one, off, white where it is #d2d2d2 at rest; away from it,
/// held by Space too, as at rest. Without the code it is at rest throughout.
#[test]
fn a_thumb_under_the_pointer_is_filled_as_stated() -> TestResult {
    let adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::dark());
    assert_eq!(thumb_held(&adwaita, false, true)?, [[0xd2; 3]; 3], "away");
    assert_eq!(thumb_held(&adwaita, false, false)?, [[255; 3]; 3], "under");
    for by_key in [false, true] {
        assert_eq!(thumb_held(&adwaita, true, by_key)?, [[255; 3]; 3], "on");
    }
    let rule = |states, [r, g, b]: [u8; 3]| {
        let channel = |v: u8| f32::from(v) / 255.0;
        let color = ModelColor::rgb(channel(r), channel(g), channel(b));
        let fill = PartPatch::new().fill(Paint::solid(color));
        SwitchRule::new().states(states).thumb(fill)
    };
    let (hover, checked) = (WidgetState::HOVER, WidgetState::CHECKED);
    let patch = ThemePatch::new()
        .switch(rule(WidgetState::NONE, OFF))
        .switch(rule(checked, ON))
        .switch(rule(hover, HOVERED))
        .switch(rule(hover | checked, PRESSED_ON));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    for (on, rest, hovered) in [(false, OFF, HOVERED), (true, ON, PRESSED_ON)] {
        assert_eq!(thumb_held(&r, on, false)?, [hovered; 3], "on {on}, under");
        assert_eq!(thumb_held(&r, on, true)?, [rest; 3], "on {on}, by a key");
    }
    Ok(())
}

/// kde-breeze states no fill for a pressed thumb: held by the pointer and by
/// Space, off and on, it is the one at rest. Drawn by the pressed look alone
/// it is iced's hovered one while the switch is on, half transparent over the
/// track.
#[test]
fn a_thumb_without_a_pressed_fill_keeps_the_one_at_rest() -> TestResult {
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let fill = crate::fill_of(
            &r.switch.thumb(WidgetState::NONE),
            "switch.thumb(NONE).fill",
        )?;
        let [red, green, blue, _] = fill.ok_or("no fill at rest")?.into_rgba8();
        for by_key in [false, true] {
            for on in [false, true] {
                let [before, held, after] = thumb_held(&r, on, by_key)?;
                let what = format!("{:?}, on {on}, by a key {by_key}", context.scheme);
                let fill = [red, green, blue];
                assert_between(before, fill, fill, 1.0, &what);
                assert_eq!([held, after], [before; 2], "{what}");
            }
        }
    }
    Ok(())
}
