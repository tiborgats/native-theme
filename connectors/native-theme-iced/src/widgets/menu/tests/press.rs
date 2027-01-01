//! A press in an open menu whose application makes its view anew before the
//! button is let go of.

use native_theme::{MenuInteraction, MnemonicUnderline};

use super::*;

/// A bar with one title, File, or a context menu, of New and Close.
fn view(r: &ResolvedTheme, in_bar: bool) -> Result<El<'static>, Box<dyn std::error::Error>> {
    let rows = vec![
        Entry::new(r, "New").on_press_maybe(Some(())),
        Entry::new(r, "Close").on_press_maybe(Some(())),
    ];
    if in_bar {
        return Ok(framed(bar(r, vec![(title("File"), rows)])?, None));
    }
    let underlay = iced_widget::container(iced_widget::Space::new())
        .width(Length::Fill)
        .height(Length::Fill);
    Ok(Element::from(context(r, underlay, rows, Vec::new())?))
}

/// Under each platform's menus and under none stated, a click on a row acts
/// once and closes the menu where the view is made anew and drawn between
/// the press and the release, as a clock's tick makes it; and where it is
/// not. With the press kept in what the view makes, every click in a bar,
/// and WinUI's in a context menu, would be lost.
#[test]
fn a_press_outlives_the_view_it_began_in() -> TestResult {
    for rule in [
        None,
        Some(MenuInteraction::QMenu),
        Some(MenuInteraction::GtkPopoverMenu),
        Some(MenuInteraction::NsMenu),
        Some(MenuInteraction::WinUiMenuFlyout),
    ] {
        let mut r = in_mode(kde(), Some(MnemonicUnderline::Off));
        r.menu.interaction = rule;
        for (in_bar, anew) in [(true, false), (true, true), (false, false), (false, true)] {
            let what = format!("{rule:?}, in a bar {in_bar}, the view anew {anew}");
            let mut window = Window::new(view(&r, in_bar)?, SIZE)?;
            if in_bar {
                let file = titles(&window).first().ok_or("no File")?.center();
                let _ = click(&mut window, file);
            } else {
                right_click(&mut window, Point::new(100.0, 80.0));
            }
            let laid = |window: &mut Window<'_>| -> Vec<Rectangle> {
                if in_bar {
                    (open(window).into_iter()).flat_map(|m| m.rows).collect()
                } else {
                    context_open(window).map_or_else(Vec::new, |(_, rows)| rows)
                }
            };
            let _ = shot(&mut window, mouse::Cursor::Unavailable);
            let close = laid(&mut window).get(1).ok_or("no Close")?.center();
            hover(&mut window, close);
            let _ = shot(&mut window, at(close));
            press_at(&mut window, close);
            if anew {
                window.rebuild(view(&r, in_bar)?);
                let _ = shot(&mut window, at(close));
            }
            let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
            let (_, told) = send_told(&mut window, up, at(close));
            assert_eq!(told, 1, "{what}");
            assert!(laid(&mut window).is_empty(), "{what}: closed");
        }
    }
    Ok(())
}
