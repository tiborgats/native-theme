use iced_core::Color;
use native_theme::{Edges, ListRule, PartPatch, Preset, ThemeContext, ThemePatch};

use super::*;
use crate::widgets::drop_down::tests::{near, over};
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

/// A disabled row is dimmed once: under adwaita, given a place for the box
/// (kde-breeze's), its box and its text are an enabled row's at
/// `colors.disabled_opacity` over the window, pixel for pixel, checked or
/// not; under kde-breeze, whose disabled text has a colour of its own, no
/// opacity stands on top of it.
#[test]
fn a_disabled_row_is_dimmed_once() -> TestResult {
    let place = PartPatch::new()
        .min_size([Some(16.0); 2])
        .margin(Edges::new(5.0, 9.0, 5.0, 7.0));
    let r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(ThemePatch::new().list(ListRule::new().item_check(place)))
        .resolve(&ThemeContext::light());
    let window = r.colors.window.background.map(crate::to_color);
    let window = window.ok_or("no window colour")?;
    let dim = r.colors.disabled_opacity;
    assert!(dim < 1.0, "adwaita dims by its opacity");
    for checked in [false, true] {
        let mut shots = Vec::new();
        for enabled in [true, false] {
            let row = CheckRow::new(&r, "Show hidden files", checked)?.enabled(enabled);
            let ground = iced_widget::container(Element::from(row))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| iced_widget::container::background(window));
            let mut window = Window::new(ground.into(), SIZE)?;
            let shot = window.shot(1.0);
            let mut pixels = Vec::new();
            for (x, y) in
                (0..SIZE.height as u32).flat_map(|y| (0..SIZE.width as u32).map(move |x| (x, y)))
            {
                pixels.push(window.pixel(&shot, 1.0, x, y).ok_or("no pixel")?);
            }
            shots.push(pixels);
        }
        let [on, off] = shots.as_slice() else {
            return Err("not two shots".into());
        };
        let mut inked = 0;
        for (i, (on, off)) in on.iter().zip(off).enumerate() {
            let [red, green, blue] = *on;
            let on = Color::from_rgb8(red, green, blue);
            inked += usize::from(!near(Some([red, green, blue]), window, 2.0));
            assert!(
                near(Some(*off), over(window, on.scale_alpha(dim)), 3.0),
                "checked {checked}, pixel {i}: {off:?}, not {on:?} at {dim}"
            );
        }
        assert!(inked > 64, "{inked} pixels drawn");
    }
    let look = CheckLook::of(&kde())?.ok_or("kde-breeze places the box")?;
    assert!(look.disabled.iter().all(|row| row.dim.label.is_none()));
    Ok(())
}

/// Where the theme places no box, the row is a check box lettered in
/// `checkbox.label`'s font, size and line, its box and its label as large as
/// a check box's, in the middle of a row as high as a [`super::super::List`]'s of the same text: the boxes
/// of two rows do not touch.
#[test]
fn a_row_without_a_place_is_the_check_box_in_a_lists_row() -> TestResult {
    let mut without = 0;
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        if CheckLook::of(&r)?.is_some() {
            continue;
        }
        without += 1;
        let words = "Show hidden files";
        let row = CheckRow::new(&r, words, true)?.on_toggle(|_| ());
        let label = || TextLine::new(&r, &r.checkbox.label(WidgetState::NONE), words);
        let own = Checkbox::new(&r, label(), Checked::On)?.on_toggle_maybe(Some(|_| ()));
        let size = Size::new(240.0, 80.0);
        let got = Window::new(Element::from(row), size)?;
        let want = Window::new(Element::from(own), size)?;
        let (high, own_high) = (got.node.size().height, want.node.size().height);
        assert_eq!(got.node.size().width, want.node.size().width, "{preset:?}");
        let part = r.list.row(WidgetState::NONE);
        let pad = crate::padding_with(&part, 0.0, Padding::new(AW_ROW_PADDING));
        let least = part.min_size[1].unwrap_or_default();
        assert_eq!(high, least.max(own_high + pad.y()), "{preset:?}");
        assert!(high > own_high, "{preset:?}: the boxes would touch");
        let parts = |window: &Window<'_>| -> Vec<Rectangle> {
            (Layout::new(&window.node).children())
                .map(|part| part.bounds())
                .collect()
        };
        let (got, want) = (parts(&got), parts(&want));
        assert_eq!(got.len(), 2, "{preset:?}: a box and a label");
        for (got, want) in got.iter().zip(&want) {
            assert_eq!(got.size(), want.size(), "{preset:?}");
            assert_eq!(got.x, want.x, "{preset:?}");
            let middle = pad.top + (high - pad.y()) / 2.0;
            assert!(
                (got.center_y() - middle).abs() <= 1.0,
                "{preset:?}: {got:?}"
            );
        }
    }
    assert!(without > 0, "a preset that places no box");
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
