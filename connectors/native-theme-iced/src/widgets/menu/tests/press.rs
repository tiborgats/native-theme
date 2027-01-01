//! A press in an open menu whose application makes its view anew before the
//! button is let go of.

use iced_core::keyboard::key::Named;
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

/// Under each platform's menus the button let go of after an arrow key came
/// while it was down leaves no row pressed: without the press ended the next
/// row under the pointer would be drawn so until another release.
#[test]
fn a_press_an_arrow_key_came_into_ends_at_its_release() -> TestResult {
    fn down(tree: &Tree) -> Option<bool> {
        if tree.tag == tree::Tag::of::<Wait>() {
            return Some(tree.state.downcast_ref::<Wait>().press.is_down());
        }
        tree.children.iter().find_map(down)
    }
    for rule in [
        MenuInteraction::QMenu,
        MenuInteraction::GtkPopoverMenu,
        MenuInteraction::NsMenu,
        MenuInteraction::WinUiMenuFlyout,
    ] {
        let mut r = in_mode(kde(), Some(MnemonicUnderline::NoMnemonics));
        r.menu.interaction = Some(rule);
        let mut window = Window::new(view(&r, true)?, SIZE)?;
        let file = titles(&window).first().ok_or("no File")?.center();
        let _ = click(&mut window, file);
        let _ = shot(&mut window, mouse::Cursor::Unavailable);
        let menus = open(&mut window);
        let new = menus.first().and_then(|menu| menu.rows.first());
        let new = new.ok_or("no New")?.center();
        hover(&mut window, new);
        let _ = shot(&mut window, at(new));
        press_at(&mut window, new);
        assert_eq!(down(&window.tree), Some(true), "{rule:?}: precondition");
        let _ = key_at(&mut window, Named::ArrowDown, new);
        let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        let _ = send(&mut window, up, at(new));
        assert_eq!(down(&window.tree), Some(false), "{rule:?}");
    }
    Ok(())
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
        let mut r = in_mode(kde(), Some(MnemonicUnderline::NoMnemonics));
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
