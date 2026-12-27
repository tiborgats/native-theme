use super::*;
use crate::widgets::text_field::tests::{TestResult, Window, kde};

/// The window a row is laid in: as wide as the showcase's checkable list.
const SIZE: Size = Size::new(240.0, 26.0);

/// A point on the row's highlight, clear of its box, its text and the
/// highlight's line.
const GROUND: (u32, u32) = (230, 13);

/// The row made by `make` from a fresh one of kde-breeze, alone in a
/// window, its box `checked`.
fn window(
    checked: bool,
    make: impl FnOnce(CheckRow<'static, (), iced::Renderer>) -> CheckRow<'static, (), iced::Renderer>,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let row = CheckRow::new(&kde(), "Show hidden files", checked)?;
    Ok(Window::new(Element::from(make(row)), SIZE)?)
}

fn at(x: f32, y: f32) -> mouse::Cursor {
    mouse::Cursor::Available(Point::new(x, y))
}

/// The colour at [`GROUND`] with the pointer at `cursor`.
fn ground(window: &mut Window<'_>, cursor: mouse::Cursor) -> Result<[u8; 3], String> {
    if let Some(point) = cursor.position() {
        let _ = window.event(
            Event::Mouse(mouse::Event::CursorMoved { position: point }),
            cursor,
        );
    }
    let shot = window.shot_under(1.0, cursor);
    let (x, y) = GROUND;
    window.pixel(&shot, 1.0, x, y).ok_or("no pixel".to_owned())
}

/// `hex` as red, green and blue.
fn rgb(hex: u32) -> [u8; 3] {
    let [_, r, g, b] = hex.to_be_bytes();
    [r, g, b]
}

/// K822, K1007: under kde-breeze a checkable row is 26 high, its box 16 by
/// 16 at x 7 on rows 5 to 20, its text at 32.
#[test]
fn the_box_and_the_text_stand_where_kde_places_them() -> TestResult {
    let r = kde();
    let look = CheckLook::of(&r)?.ok_or("kde-breeze places the box")?;
    let window = window(false, |row| row)?;
    let bounds = window.node.bounds();
    assert_eq!(bounds.height, 26.0);
    assert_eq!(
        look.box_at(bounds),
        Rectangle::new(Point::new(7.0, 5.0), Size::new(16.0, 16.0))
    );
    assert_eq!(look.text_x(bounds, 100.0), 32.0);
    Ok(())
}

/// The box is centred with the odd pixel below it, as Qt's integer
/// division in the view's coordinates leaves it.
#[test]
fn the_box_takes_the_odd_pixel_below() -> TestResult {
    let look = CheckLook::of(&kde())?.ok_or("kde-breeze places the box")?;
    let odd = Rectangle::new(Point::new(0.0, -40.0), Size::new(240.0, 27.0));
    assert_eq!(look.box_at(odd).y, -35.0);
    Ok(())
}

/// K1007: a selected row in a view without the focus is #c2e0f5, the
/// showcase's case; with the focus #3daee9, hovered #44bfff.
#[test]
fn a_selected_row_is_drawn_as_its_views_focus_has_it() -> TestResult {
    let away = mouse::Cursor::Unavailable;
    let mut unfocused = window(false, |row| row.selected(true))?;
    assert_eq!(ground(&mut unfocused, away)?, rgb(0xc2e0f5));
    let mut focused = window(false, |row| row.selected(true).view_focused(true))?;
    assert_eq!(ground(&mut focused, away)?, rgb(0x3daee9));
    assert_eq!(ground(&mut focused, at(200.0, 13.0))?, rgb(0x44bfff));
    Ok(())
}

/// K1007: a hovered disabled row shows the grey hover, #f6f7f7 light; a
/// disabled row is never drawn selected.
#[test]
fn a_disabled_row_shows_the_grey_hover() -> TestResult {
    let mut disabled = window(true, |row| row.selected(true).enabled(false))?;
    assert_eq!(ground(&mut disabled, at(200.0, 13.0))?, rgb(0xf6f7f7));
    Ok(())
}

/// K1007: a click on an enabled box toggles it and is no press of the row;
/// a press on the text is the row's; on a disabled row nothing.
#[test]
fn a_click_on_the_box_toggles_without_pressing_the_row() -> TestResult {
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let on_box = at(15.0, 13.0);
    let on_text = at(100.0, 13.0);
    let mut toggling = window(false, |row| row.on_toggle(|_| ()))?;
    assert_eq!(toggling.event(press.clone(), on_box).published, 0);
    assert_eq!(
        toggling.event(release.clone(), on_box).published,
        1,
        "toggled"
    );
    assert_eq!(toggling.event(press.clone(), on_text).published, 0);
    assert_eq!(toggling.event(release.clone(), on_text).published, 0);
    let mut pressing = window(false, |row| row.on_press(()))?;
    assert_eq!(
        pressing.event(press.clone(), on_box).published,
        0,
        "the box's"
    );
    assert_eq!(pressing.event(release.clone(), on_box).published, 0);
    assert_eq!(
        pressing.event(press.clone(), on_text).published,
        1,
        "the row's"
    );
    let mut disabled = window(false, |row| {
        row.enabled(false).on_toggle(|_| ()).on_press(())
    })?;
    for (event, cursor) in [(press.clone(), on_box), (release, on_box), (press, on_text)] {
        assert_eq!(disabled.event(event, cursor).published, 0);
    }
    Ok(())
}
