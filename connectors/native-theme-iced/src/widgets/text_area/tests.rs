use iced_core::Point;
use iced_core::time::Duration;
use iced_widget::text_editor::Action;

use super::*;
use crate::widgets::text_field::tests::{InputMethodShown, TestResult, Window, kde};

const SIZE: Size = Size::new(320.0, 120.0);
const ID: &str = "area";

fn area<'a>(
    r: &ResolvedTheme,
    content: &'a Content<iced::Renderer>,
) -> Mapped<Element<'a, (), Theme, iced::Renderer>> {
    Ok(Element::new(
        TextArea::new(r, content)?
            .on_action(|_| ())
            .id(ID)
            .size(14.0)
            .height(Length::Fixed(100.0)),
    ))
}

/// How many pixels of `shot`'s first text line, inside the area's
/// padding, are dark: drawn in the light theme's text colour.
fn dark_in_first_line(window: &Window<'_>, shot: &[u8]) -> Result<usize, String> {
    let text = window
        .node
        .bounds()
        .shrink(Padding::new(ICED_EDITOR_PADDING));
    let mut dark = 0;
    for y in (text.y as u32)..((text.y + 16.0) as u32) {
        for x in (text.x as u32)..((text.x + 120.0) as u32) {
            let pixel = window.pixel(shot, 1.0, x, y).ok_or("outside the shot")?;
            if pixel.iter().all(|&c| c < 100) {
                dark += 1;
            }
        }
    }
    Ok(dark)
}

/// Text selected while the area held the focus, then a click elsewhere:
/// iced paints no selection without the focus, and the text is drawn again
/// in the text's colour, not left white on the white field.
#[test]
fn selection_stays_readable_after_click_elsewhere() -> TestResult {
    let r = kde();
    let mut content = Content::with_text("Hello world\nsecond line");
    content.perform(Action::SelectAll);
    let mut window = Window::new(area(&r, &content)?, SIZE)?;
    window.focus(ID);
    window.relayout();
    let _ = window.redraw_at(Instant::now());
    let selected = window.shot(1.0);
    assert_eq!(
        dark_in_first_line(&window, &selected)?,
        0,
        "selected, the text is light on the selection's fill"
    );

    let elsewhere = mouse::Cursor::Available(Point::new(SIZE.width - 1.0, SIZE.height - 1.0));
    let handled = window.event(
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        elsewhere,
    );
    assert!(handled.layout_invalid, "the lost focus asks for a layout");
    window.relayout();
    let _ = window.redraw_at(Instant::now());
    let after = window.shot(1.0);
    assert!(!focused(&window.tree), "the click elsewhere took the focus");
    assert!(
        dark_in_first_line(&window, &after)? > 20,
        "the text is drawn in the text's colour again"
    );
    Ok(())
}

/// A redraw request after the window lost the focus hands iced's area no
/// `Focused`: it stays inactive, and asks for no input method.
#[test]
fn background_window_redraw_keeps_area_inactive() -> TestResult {
    let r = kde();
    let content = Content::with_text("Some text");
    let mut window = Window::new(area(&r, &content)?, SIZE)?;
    window.focus(ID);
    assert_eq!(
        window.redraw_at(Instant::now()).input_method,
        InputMethodShown::Enabled,
        "focused in a focused window, iced asks for the input method"
    );
    let _ = window.event(
        Event::Window(window::Event::Unfocused),
        mouse::Cursor::Unavailable,
    );
    assert_eq!(
        window.redraw_at(Instant::now()).input_method,
        InputMethodShown::Disabled
    );
    Ok(())
}

/// The area's caret by our clock: shown 250 ms after it gained the focus,
/// hidden at 750, shown at 1250, in `colors.caret`, though iced's own clock
/// is restarted before each redraw.
#[test]
fn area_caret_follows_blink_at_given_times() -> TestResult {
    let r = kde();
    let look = text_look(&r)?;
    let content = Content::with_text("");
    let mut window = Window::new(area(&r, &content)?, SIZE)?;
    window.focus(ID);
    let changed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
    let text = window
        .node
        .bounds()
        .shrink(Padding::new(ICED_EDITOR_PADDING));
    let (x, y) = (text.x as u32, (text.y + 7.0) as u32);
    let caret = look.caret.into_rgba8();
    for (ms, shown) in [(250, true), (750, false), (1250, true)] {
        let _ = window.redraw_at(changed + Duration::from_millis(ms));
        let shot = window.shot(1.0);
        let pixel = window.pixel(&shot, 1.0, x, y).ok_or("outside the shot")?;
        assert_eq!(
            pixel == [caret[0], caret[1], caret[2]],
            shown,
            "at {ms} ms: {pixel:?}"
        );
    }
    Ok(())
}
