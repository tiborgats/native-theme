//! What gives a tool button the focus, which a theme states by
//! `toolbar.button_focus`: nothing (KDE, K140), the Tab key alone (Windows,
//! W-67), or a press too (GNOME, GN-83.18).

use super::*;

/// Whether the Tab key, and then whether a press, gives a tool button of
/// `r` the focus, each in a window of its own.
fn given(r: &ResolvedTheme, icon: bool) -> Result<(bool, bool, usize), Box<dyn std::error::Error>> {
    let window = || -> Result<Window<'static>, Box<dyn std::error::Error>> {
        let button = if icon {
            let svg = iced_core::svg::Handle::from_memory(
                b"<svg xmlns='http://www.w3.org/2000/svg' width='16' height='16'/>".as_slice(),
            );
            Button::icon_only(r, ButtonKind::Toolbar, Icon::in_text_color(svg))?
                .on_press_maybe(Some(()))
                .id(ID)
        } else {
            labelled(r, ButtonKind::Toolbar, true)?
        };
        Ok(Window::new(framed(button), SIZE)?)
    };
    let mut tabbed = window()?;
    tabbed.operate_chained(focusable::focus_next());
    let by_tab = tabbed.focused() == Some(widget::Id::new(ID));
    let mut pressed = window()?;
    let at = mouse::Cursor::Available(bounds(&pressed).ok_or("no button")?.center());
    let mut published = 0;
    for event in [
        mouse::Event::ButtonPressed(mouse::Button::Left),
        mouse::Event::ButtonReleased(mouse::Button::Left),
    ] {
        published += pressed.event(Event::Mouse(event), at).published;
    }
    let by_press = pressed.focused() == Some(widget::Id::new(ID));
    Ok((by_tab, by_press, published))
}

/// A tool button takes the focus as the theme states it, whether or not it
/// states `button.interaction`, with an icon or a text, a text drawn as a
/// push button too (adwaita); a press clicks it either way. Without the
/// reader `Tab` is as `TabAndClick`, and a theme that states no
/// `button.interaction` gives none at all.
#[test]
fn a_tool_button_takes_the_focus_as_the_theme_states_it() -> TestResult {
    use native_theme::ToolbarButtonFocus::{Never, Tab, TabAndClick};
    for preset in Preset::ALL {
        let mut r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        // macOS states that Tab passes every button by.
        r.button.takes_tab = None;
        for interaction in [None, kde().button.interaction] {
            r.button.interaction = interaction;
            for icon in [true, false] {
                for (focus, want) in [
                    (Never, (false, false, 1)),
                    (Tab, (true, false, 1)),
                    (TabAndClick, (true, true, 1)),
                ] {
                    r.toolbar.button_focus = Some(focus);
                    assert_eq!(
                        given(&r, icon)?,
                        want,
                        "{preset:?}, {interaction:?}, {focus:?}, an icon: {icon}"
                    );
                }
                // Silent: every button's rule, by `button.interaction`.
                r.toolbar.button_focus = None;
                let qt = interaction.is_some();
                assert_eq!(given(&r, icon)?, (qt, qt, 1), "{preset:?}, unstated");
            }
        }
    }
    Ok(())
}

/// Space, at its release, and Enter press a tool button that has the focus
/// by `toolbar.button_focus` where the theme states no `button.interaction`,
/// given it by the Tab key or by a press; where it states neither, or
/// `Never`, both go on to what lies behind. Without the keys the button is a
/// stop of Tab that no key presses.
#[test]
fn space_and_enter_press_the_tool_button_with_the_focus() -> TestResult {
    use native_theme::ToolbarButtonFocus::{Never, Tab, TabAndClick};
    let none = mouse::Cursor::Unavailable;
    let mut r = native_theme::Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    r.button.interaction = None;
    for (focus, by_press, pressed) in [
        (Some(Tab), false, true),
        (Some(TabAndClick), false, true),
        (Some(TabAndClick), true, true),
        (Some(Never), false, false),
        (None, false, false),
    ] {
        let what = format!("{focus:?}, by a press: {by_press}");
        r.toolbar.button_focus = focus;
        let mut window = Window::new(framed(labelled(&r, ButtonKind::Toolbar, true)?), SIZE)?;
        if by_press {
            let at = mouse::Cursor::Available(bounds(&window).ok_or("no button")?.center());
            for event in [
                mouse::Event::ButtonPressed(mouse::Button::Left),
                mouse::Event::ButtonReleased(mouse::Button::Left),
            ] {
                let _ = window.event(Event::Mouse(event), at);
            }
        } else {
            window.operate_chained(focusable::focus_next());
        }
        let space = window.event(key_press(key::Named::Space, false), none);
        assert_eq!(space.published, 0, "{what}: Space clicks at its release");
        assert_eq!(space.captured, pressed, "{what}: Space");
        let up = window.event(key_release(key::Named::Space), none);
        assert_eq!(up.published, usize::from(pressed), "{what}: Space");
        let enter = window.event(key_press(key::Named::Enter, false), none);
        assert_eq!(enter.published, usize::from(pressed), "{what}: Enter");
        assert_eq!(enter.captured, pressed, "{what}: Enter");
    }
    Ok(())
}

/// What a tool bar's buttons state is a tool button's alone: a push button
/// of the same theme takes the focus by its own rule.
#[test]
fn a_push_button_is_not_a_tool_button() -> TestResult {
    let mut r = kde();
    r.toolbar.button_focus = Some(native_theme::ToolbarButtonFocus::Tab);
    let mut window = Window::new(framed(labelled(&r, ButtonKind::Plain, true)?), SIZE)?;
    let at = mouse::Cursor::Available(bounds(&window).ok_or("no button")?.center());
    let _ = window.event(
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at,
    );
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    Ok(())
}
