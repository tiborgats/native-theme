//! A toggle the pointer holds pressed.

use super::*;

/// Off and on, in light and in dark, a toggle the pointer holds is filled as
/// the theme states its pressed body, and not as its hovered one: on
/// adwaita, whose four fills all differ, over a grey, where its blacks and
/// its whites both show. A toggle drawn by its hovered fill
/// fails.
#[test]
fn a_held_toggle_is_filled_as_pressed_off_and_on_in_each_scheme() -> TestResult {
    const GRAY: Color = Color::from_rgb(0.5, 0.5, 0.5);
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&context);
        for (on, check) in [(false, WidgetState::NONE), (true, WidgetState::CHECKED)] {
            let what = format!("{:?}, on {on}", r.context.scheme);
            let fill = |state: WidgetState| {
                crate::fill_of(&r.button.body(state | check), "button.body.fill")
                    .map(|fill| fill.map(|fill| over(GRAY, fill)))
            };
            let pressed = fill(WidgetState::PRESSED)?.ok_or("no pressed fill")?;
            let hovered = fill(WidgetState::HOVER)?.ok_or("no hovered fill")?;
            let toggle = labelled(&r, ButtonKind::Plain, true)?.checked(on);
            let on_gray = iced_widget::container(Element::from(toggle))
                .padding(20.0)
                .style(|_| iced_widget::container::background(GRAY));
            let mut window = Window::new(on_gray.into(), SIZE)?;
            let b = into_status(&mut window, Status::Pressed).ok_or("no button")?;
            let shot = window.shot_under(1.0, mouse::Cursor::Available(b.center()));
            // Left of the label, half-way up.
            let got = window.pixel(&shot, 1.0, (b.x + 4.0) as u32, b.center_y() as u32);
            assert!(near(got, pressed), "{what}: {got:?}, not {pressed:?}");
            assert!(!near(got, hovered), "{what}: {got:?}, the hovered fill");
        }
    }
    Ok(())
}
